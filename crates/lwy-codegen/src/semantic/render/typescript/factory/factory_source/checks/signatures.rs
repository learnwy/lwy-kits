//! Retain the actual role and type signatures beside their ordered factory rows.
use crate::semantic::render::typescript::factory::factory_source::{model::*, syntax::rejected};
use crate::semantic::render::typescript::{
    actual_role::ActualRole, actual_signature::ActualSignature,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
};

#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript::factory::factory_source) enum SignatureIndex {
    Binding(usize),
    TypeOperation(usize),
}

pub(in crate::semantic::render::typescript::factory::factory_source) struct Signatures {
    binding: Vec<ActualRole>,
    type_operation: Vec<ActualSignature>,
}

impl Signatures {
    pub(in crate::semantic::render::typescript::factory::factory_source) fn reserve(
        entries: &[LeafFactoryEntry<'_, '_>],
        role_count: usize,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        let count = entries.len().min(role_count);
        let mut bindings = 0;
        for entry in &entries[..count] {
            owner.unit()?;
            if matches!(entry.basis, FactoryEntryBasis::Binding { .. }) {
                bindings += 1;
            }
        }
        Ok(Self {
            binding: reserve(bindings, owner)?,
            type_operation: reserve(count - bindings, owner)?,
        })
    }

    pub(in crate::semantic::render::typescript::factory::factory_source) fn push_binding(
        &mut self,
        value: ActualRole,
    ) -> SignatureIndex {
        let index = self.binding.len();
        self.binding.push(value);
        SignatureIndex::Binding(index)
    }

    pub(in crate::semantic::render::typescript::factory::factory_source) fn push_type_operation(
        &mut self,
        value: ActualSignature,
    ) -> SignatureIndex {
        let index = self.type_operation.len();
        self.type_operation.push(value);
        SignatureIndex::TypeOperation(index)
    }

    pub(in crate::semantic::render::typescript::factory::factory_source) fn view(
        &self,
        index: SignatureIndex,
    ) -> ActualFactorySignature<'_> {
        match index {
            SignatureIndex::Binding(index) => ActualFactorySignature::Binding(&self.binding[index]),
            SignatureIndex::TypeOperation(index) => {
                ActualFactorySignature::TypeOperation(&self.type_operation[index])
            }
        }
    }
}

fn reserve<T>(
    count: usize,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<T>, SourceTypeRenderErrorV1> {
    owner.admit_items(count as u64)?;
    let mut values = Vec::new();
    if values.try_reserve_exact(count).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    Ok(values)
}
