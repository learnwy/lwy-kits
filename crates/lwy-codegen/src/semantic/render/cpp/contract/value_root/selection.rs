use super::construction::{ConstructionBinding, ConstructionKind};
use super::*;
impl<'a> PreparedCppLibraryV1<'a, '_> {
    /// Select the frozen root contract against this original request and public package.
    pub fn select_value_roots_with_work_v1(
        &self,
        contract: &HelperContract,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppValueRootSelectionV1<'a>, SourceTypeRenderErrorV1> {
        let request = self.original_request();
        work.with_wire(
            request,
            |k| {
                let frozen = k
                    .find(&request.helper_contracts, &contract.id, |c| &c.id)?
                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                let [body] = contract.data_revisions.as_slice() else {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                };
                let body = k.copy(body)?;
                let expected = cpp_value_root_contract_v1(
                    body,
                    &contract.catalogue_leaves,
                    &request.graph,
                    &mut |n| {
                        k.admit_items(n)
                            .map_err(|e| SourceTypeRenderErrorV1::Rejected(wire_error(e)))
                    },
                )
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                let [app] = self.package().dependencies.as_slice() else {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                };
                if !k.equal(contract, frozen)?
                    || !k.equal(contract, &expected)?
                    || app.identity != "LwyAppCpp"
                    || app.public_entry != "LwyApp::Cpp"
                {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                let (
                    mut clone,
                    mut equal,
                    mut compare,
                    mut release,
                    mut unit,
                    mut boolean,
                    mut leaf,
                    mut numeric,
                    mut range,
                    mut update,
                    mut project,
                    mut matched,
                ) = (
                    None, None, None, None, None, None, None, None, None, None, None, None,
                );
                let (mut sequence, mut map, mut set) = (None, None, None);
                let (mut numeric_unary, mut numeric_binary) = (None, None);
                let (mut result_unary, mut result_binary, mut result_pair) = (None, None, None);
                let mut constructions = Vec::new();
                k.admit_items(expected.symbols.len() as u64)?;
                constructions
                    .try_reserve_exact(expected.symbols.len())
                    .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                for symbol in &expected.symbols {
                    let constructor = if let Some(n) = symbol.id.strip_prefix("construct_") {
                        Some((ConstructionKind::Plain, n))
                    } else {
                        symbol
                            .id
                            .strip_prefix("case_")
                            .map(|n| (ConstructionKind::Case, n))
                    };
                    let (module, target) = match symbol.id.as_str() {
                        "numeric_result_unary" => ("source_numeric_ports", "unary"),
                        "numeric_result_binary" => ("source_numeric_ports", "binary"),
                        "numeric_result_pair" => ("source_numeric_ports", "div_rem"),
                        _ => (
                            "source_value_ports",
                            match constructor {
                                Some((ConstructionKind::Plain, _)) => "construct",
                                Some((ConstructionKind::Case, _)) => "construct_case",
                                None => symbol.id.as_str(),
                            },
                        ),
                    };
                    k.admit_items(32 + target.len() as u64)?;
                    let binding = TargetHelperBindingV1 {
                        requirement: HelperRequirement {
                            contract_id: k.copy(&contract.id)?,
                            revision: k.copy(&contract.revision)?,
                            symbols: vec![k.copy(&symbol.id)?],
                        },
                        symbol_id: k.copy(&symbol.id)?,
                        declaration: k.copy(&symbol.signature)?,
                        target: TargetSymbol {
                            package: k.copy(app)?,
                            module: vec!["lwy".into(), "app".into(), module.into()],
                            name: target.into(),
                            kind: TargetSymbolKindV1::StaticFunction,
                        },
                        abi: BoundaryAbi::LanguageModule {
                            contract: k.copy(&contract.revision)?,
                        },
                        convention: TargetConventionV1::Leaf,
                        contract: k.copy(&contract.revision)?,
                    };
                    if let Some((kind, n)) = constructor {
                        constructions.push(ConstructionBinding {
                            kind,
                            arity: n
                                .parse()
                                .map_err(|_| TargetResourceReadErrorV1::HelperMismatch)?,
                            binding,
                        });
                        continue;
                    }
                    match symbol.id.as_str() {
                        "clone" => clone = Some(binding),
                        "equal" => equal = Some(binding),
                        "compare" => compare = Some(binding),
                        "release" => release = Some(binding),
                        "make_unit" => unit = Some(binding),
                        "make_bool" => boolean = Some(binding),
                        "make_leaf" => leaf = Some(binding),
                        "make_numeric" => numeric = Some(binding),
                        "numeric_unary" => numeric_unary = Some(binding),
                        "numeric_binary" => numeric_binary = Some(binding),
                        "numeric_result_unary" => result_unary = Some(binding),
                        "numeric_result_binary" => result_binary = Some(binding),
                        "numeric_result_pair" => result_pair = Some(binding),
                        "make_range" => range = Some(binding),
                        "make_sequence" => sequence = Some(binding),
                        "make_map" => map = Some(binding),
                        "make_set" => set = Some(binding),
                        "update" => update = Some(binding),
                        "project" => project = Some(binding),
                        "match" => matched = Some(binding),
                        _ => return Err(TargetResourceReadErrorV1::HelperMismatch),
                    }
                }
                Ok(CppValueRootSelectionV1 {
                    request,
                    revision: k.copy(&contract.revision)?,
                    binding: required(clone)?,
                    equal_binding: required(equal)?,
                    compare_binding: required(compare)?,
                    release_binding: required(release)?,
                    unit_binding: required(unit)?,
                    bool_binding: required(boolean)?,
                    leaf_binding: required(leaf)?,
                    numeric_binding: required(numeric)?,
                    numeric_unary_binding: required(numeric_unary)?,
                    numeric_binary_binding: required(numeric_binary)?,
                    numeric_result_unary_binding: required(result_unary)?,
                    numeric_result_binary_binding: required(result_binary)?,
                    numeric_result_pair_binding: required(result_pair)?,
                    range_binding: required(range)?,
                    update_binding: required(update)?,
                    project_binding: required(project)?,
                    match_binding: required(matched)?,
                    constructions,
                    sequence_binding: required(sequence)?,
                    map_binding: required(map)?,
                    set_binding: required(set)?,
                })
            },
            wire_error,
        )
    }
}
fn required<T>(value: Option<T>) -> Result<T, TargetResourceReadErrorV1> {
    value.ok_or(TargetResourceReadErrorV1::HelperMismatch)
}
