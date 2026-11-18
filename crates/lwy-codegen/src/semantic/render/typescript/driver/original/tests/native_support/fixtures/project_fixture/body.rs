//! Typed expected tables are borrowed from the independent original fixture selections.
use super::*;
pub(super) fn emit(
    request: &TypeEmissionRequest,
    bound: &TargetBoundRenderOptionsV1<'_>,
    base: &GeneratedBodyPreInputsV1<'_>,
    signatures: &[ConcreteTargetSignatureV1],
    selections: &[(
        TargetHelperBindingV1,
        TargetHelperBindingV1,
        TargetHelperBindingV1,
    )],
    container: &TargetHelperBindingV1,
    keys: &[(ValueOperationRoleV1, Option<&str>, &str)],
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetGeneratedBoundRenderOptionsV1<'_>,
        &RenderValidationContext,
    ),
    validation: &RenderValidationContext,
) {
    let positions: Vec<Vec<_>> = signatures
        .iter()
        .zip(selections)
        .enumerate()
        .map(|(index, (signature, (_, _, binding)))| {
            let mut positions: Vec<_> = signature
                .parameters
                .iter()
                .map(|parameter| GeneratedBodyRepresentationInputV1 {
                    value: GeneratedBodyValueV1::TypeParameter(parameter),
                    revision: if keys[index].0 == ValueOperationRoleV1::Project {
                        &container.contract
                    } else {
                        &binding.contract
                    },
                    binding: if keys[index].0 == ValueOperationRoleV1::Project {
                        &container
                    } else {
                        binding
                    },
                })
                .collect();
            positions.push(GeneratedBodyRepresentationInputV1 {
                value: GeneratedBodyValueV1::TypeReturn {
                    r#type: &signature.returns,
                    ownership: signature.return_ownership,
                },
                revision: &binding.contract,
                binding,
            });
            positions
        })
        .collect();
    let wrappers: Vec<_> = signatures
        .iter()
        .zip(&positions)
        .zip(selections)
        .map(
            |((signature, positions), (binding, _, _))| GeneratedBodyAdapterInputV1 {
                binding,
                signature: GeneratedBodySignatureV1::TypeOperation(signature),
                representations: positions,
            },
        )
        .collect();
    let helpers: Vec<_> = wrappers
        .iter()
        .zip(selections)
        .map(|(wrapper, (_, binding, _))| GeneratedBodyAdapterInputV1 {
            binding,
            ..*wrapper
        })
        .collect();
    let representations: Vec<_> = positions.iter().flatten().copied().collect();
    let implementations: Vec<_> = keys
        .iter()
        .map(|(_, _, name)| TargetSymbol {
            name: format!("{name}Body"),
            ..base.factories[0].export.clone()
        })
        .collect();
    let paths: Vec<Vec<String>> = keys
        .iter()
        .map(|(_, _, name)| vec![(*name).into(), "compiler".into()])
        .collect();
    let definitions: Vec<_> = keys
        .iter()
        .enumerate()
        .map(|(index, (role, member, _))| GeneratedBodyDefinitionV1 {
            entry: GeneratedBodyEntryV1::TypeOperation {
                type_id: TypeId(19),
                role: *role,
                member: *member,
            },
            signature: GeneratedBodySignatureV1::TypeOperation(&signatures[index]),
            factory: base.factories[0].export,
            implementation: &implementations[index],
            member_path: &paths[index],
            wrapper: wrappers[index],
            helpers: &helpers[index..index + 1],
            control: None,
            origin: OriginId(1),
        })
        .collect();
    let body = GeneratedBodyPreInputsV1 {
        definitions: &definitions,
        wrappers: &wrappers,
        helpers: &helpers,
        representations: &representations,
        contracts: &request.helper_contracts,
        ..*base
    };
    run(
        request,
        &TargetGeneratedBoundRenderOptionsV1 { bound, body: &body },
        validation,
    );
}
