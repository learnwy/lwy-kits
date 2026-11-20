//! Metered exact keys for immutable final association tables.
use super::{super::super::semantic_inputs::Origins, *};
use crate::semantic::{
    symbol::EmittedSymbol,
    target_resource::{ArtifactRefV1, SymbolBindingV1},
};

pub(in crate::semantic::target_binding_plan) struct Index {
    keys: Vec<Vec<u8>>,
    rows: Vec<usize>,
}
impl Index {
    pub(in crate::semantic::target_binding_plan) fn new<T>(
        values: &[T],
        k: &mut Kernel<'_, '_>,
        mut key: impl FnMut(&T, &mut Kernel<'_, '_>) -> Result<Vec<u8>, E>,
    ) -> Result<Self, E> {
        k.admit_items(values.len() as u64)?;
        let mut keys = Vec::new();
        let mut rows = Vec::new();
        keys.try_reserve_exact(values.len()).map_err(|_| R::Limit)?;
        rows.try_reserve_exact(values.len()).map_err(|_| R::Limit)?;
        for (ordinal, value) in values.iter().enumerate() {
            k.unit()?;
            keys.push(key(value, k)?);
            rows.push(ordinal);
        }
        k.sort_keyed_rows(&mut rows, &mut keys)?;
        Ok(Self { keys, rows })
    }

    pub(in crate::semantic::target_binding_plan) fn matching(
        &self,
        key: &[u8],
        k: &mut Kernel<'_, '_>,
    ) -> Result<&[usize], E> {
        let start = lower_bound(&self.keys, key, k, Vec::as_slice)?;
        let mut end = start;
        while end < self.keys.len() && k.compare_bytes(&self.keys[end], key)?.is_eq() {
            end += 1;
        }
        Ok(&self.rows[start..end])
    }
}

pub(in crate::semantic::target_binding_plan) fn lower_bound<T>(
    rows: &[T],
    expected: &[u8],
    k: &mut Kernel<'_, '_>,
    key: impl Fn(&T) -> &[u8],
) -> Result<usize, E> {
    let mut low = 0;
    let mut high = rows.len();
    while low < high {
        k.unit()?;
        let middle = low + (high - low) / 2;
        if k.compare_bytes(key(&rows[middle]), expected)?.is_lt() {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    Ok(low)
}

pub(in crate::semantic::target_binding_plan) fn component(
    key: &mut Vec<u8>,
    value: &[u8],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let length = (value.len() as u64).to_be_bytes();
    let additional = value.len().checked_add(length.len()).ok_or(R::Limit)?;
    k.admit_items(additional as u64)?;
    if additional > key.capacity() - key.len() {
        for _ in &*key {
            k.unit()?;
        }
    }
    key.try_reserve(additional).map_err(|_| R::Limit)?;
    for byte in length.iter().chain(value) {
        k.unit()?;
        key.push(*byte);
    }
    Ok(())
}

fn declaration_key(
    package: &NativePackageRef,
    module: &[String],
    name: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<u8>, E> {
    // Compare the usually distinct token before the common package and modules.
    let mut key = Vec::new();
    component(&mut key, name.as_bytes(), k)?;
    component(&mut key, &k.key(package)?, k)?;
    for part in module {
        component(&mut key, part.as_bytes(), k)?;
    }
    Ok(key)
}

fn import_key(contract: &str, symbol: &str, k: &mut Kernel<'_, '_>) -> Result<Vec<u8>, E> {
    let mut key = Vec::new();
    component(&mut key, contract.as_bytes(), k)?;
    component(&mut key, symbol.as_bytes(), k)?;
    Ok(key)
}

pub(in crate::semantic::target_binding_plan) struct Lookups<'a> {
    declarations: Index,
    files: Index,
    symbols: Index,
    imports: Index,
    pub(in crate::semantic::target_binding_plan) origins: Origins<'a>,
}
impl<'a> Lookups<'a> {
    pub(in crate::semantic::target_binding_plan) fn new(
        inputs: &TargetBindingInputsV1<'a>,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        let resource = inputs.resource.admitted_data();
        Ok(Self {
            declarations: Index::new(inputs.declarations_in_artifacts, k, |row, k| {
                declaration_key(row.package, &row.symbol.module, &row.symbol.name, k)
            })?,
            files: Index::new(&resource.artifacts, k, |row, k| Ok(k.key(&row.path)?))?,
            symbols: Index::new(&resource.symbol_bindings, k, |row, k| {
                Ok(k.key(&row.target)?)
            })?,
            imports: Index::new(&resource.helper_imports, k, |row, k| {
                import_key(&row.key.contract_id, &row.key.symbol, k)
            })?,
            origins: Origins::new(&resource.origins),
        })
    }

    pub(in crate::semantic::target_binding_plan) fn declaration(
        &self,
        inputs: &TargetBindingInputsV1<'a>,
        package: &NativePackageRef,
        module: &[String],
        name: &str,
        k: &mut Kernel<'_, '_>,
    ) -> Result<&'a BindingArtifactInputV1<'a>, E> {
        let key = declaration_key(package, module, name, k)?;
        match self.declarations.matching(&key, k)? {
            [ordinal] => Ok(&inputs.declarations_in_artifacts[*ordinal]),
            [] => Err(R::SymbolMismatch.into()),
            _ => Err(R::DuplicateKey.into()),
        }
    }

    pub(in crate::semantic::target_binding_plan) fn file(
        &self,
        inputs: &TargetBindingInputsV1<'a>,
        symbol: &EmittedSymbol,
        k: &mut Kernel<'_, '_>,
    ) -> Result<&'a ArtifactRefV1, E> {
        let key = k.key(&symbol.artifact)?;
        let [ordinal] = self.files.matching(&key, k)? else {
            return Err(R::Integrity.into());
        };
        Ok(&inputs.resource.admitted_data().artifacts[*ordinal])
    }

    pub(in crate::semantic::target_binding_plan) fn symbol(
        &self,
        inputs: &TargetBindingInputsV1<'a>,
        symbol: &EmittedSymbol,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Option<&'a SymbolBindingV1>, E> {
        let key = k.key(symbol)?;
        match self.symbols.matching(&key, k)? {
            [ordinal] => Ok(Some(
                &inputs.resource.admitted_data().symbol_bindings[*ordinal],
            )),
            [] => Ok(None),
            _ => Err(R::DuplicateKey.into()),
        }
    }

    pub(in crate::semantic::target_binding_plan) fn imports(
        &self,
        contract: &str,
        symbol: &str,
        k: &mut Kernel<'_, '_>,
    ) -> Result<&[usize], E> {
        self.imports.matching(&import_key(contract, symbol, k)?, k)
    }
}
