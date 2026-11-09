use super::*;
impl<'a> PreparedCppLibraryV1<'a, '_> {
    /// Select the frozen compiled-entry contract for this original request and package.
    pub fn select_compiled_code_with_work_v1(
        &self,
        contract: &HelperContract,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppCompiledCodeSelectionV1<'a>, SourceTypeRenderErrorV1> {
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
                let expected = cpp_compiled_code_contract_v1(
                    body,
                    &contract.catalogue_leaves,
                    &request.graph,
                    &mut |n| {
                        k.admit_items(n)
                            .map_err(|e| SourceTypeRenderErrorV1::Rejected(wire_error(e)))
                    },
                )
                .map_err(|_| TargetResourceReadErrorV1::Limit)?
                .ok_or(TargetResourceReadErrorV1::MissingReference)?;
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
                k.admit_items(request.graph.nodes.len() as u64)?;
                let mut bindings = Vec::new();
                bindings
                    .try_reserve_exact(expected.symbols.len())
                    .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                for node in &request.graph.nodes {
                    let TypeShape::Callable(call) = &node.shape else {
                        continue;
                    };
                    if call.mode != CallMode::Sync {
                        continue;
                    }
                    let id = name(node.id, &mut |n| {
                        k.admit_items(n)
                            .map_err(|e| SourceTypeRenderErrorV1::Rejected(wire_error(e)))
                    })
                    .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                    let symbol = k
                        .find(&expected.symbols, &id, |s| &s.id)?
                        .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                    k.admit_items(32)?;
                    bindings.push(Binding {
                        ty: node.id,
                        binding: TargetHelperBindingV1 {
                            requirement: HelperRequirement {
                                contract_id: k.copy(&contract.id)?,
                                revision: k.copy(&contract.revision)?,
                                symbols: vec![k.copy(&symbol.id)?],
                            },
                            symbol_id: k.copy(&symbol.id)?,
                            declaration: k.copy(&symbol.signature)?,
                            target: TargetSymbol {
                                package: k.copy(app)?,
                                module: vec![
                                    "lwy".into(),
                                    "app".into(),
                                    "source_code_ports".into(),
                                ],
                                name: "invoke".into(),
                                kind: TargetSymbolKindV1::StaticFunction,
                            },
                            abi: BoundaryAbi::LanguageModule {
                                contract: k.copy(&contract.revision)?,
                            },
                            convention: TargetConventionV1::Leaf,
                            contract: k.copy(&contract.revision)?,
                        },
                    });
                }
                Ok(CppCompiledCodeSelectionV1 {
                    request,
                    revision: k.copy(&contract.revision)?,
                    bindings,
                })
            },
            wire_error,
        )
    }
}
