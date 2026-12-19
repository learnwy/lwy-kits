use super::*;
pub(in crate::semantic::render::typescript::factory::factory_source) fn build<'a, 'f: 'a>(
    input: &FactoryInput<'a, 'f>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<RoleIr<'a>>, SourceTypeRenderErrorV1> {
    owner.admit_items(input.entries.len() as u64)?;
    let mut roles = Vec::new();
    if roles.try_reserve_exact(input.entries.len()).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    for entry in input.entries {
        owner.unit()?;
        roles.push(match entry.basis {
            FactoryEntryBasis::Binding { operation, .. } => {
                let mut actual = role_ir(operation, TargetConventionV1::Leaf, owner)?;
                actual.remove(0)
            }
            FactoryEntryBasis::TypeOperation(operation)
            | FactoryEntryBasis::CodecOperation(operation, _) => {
                type_operation_ir(&operation.signature, owner)?
            }
        });
    }
    Ok(roles)
}
