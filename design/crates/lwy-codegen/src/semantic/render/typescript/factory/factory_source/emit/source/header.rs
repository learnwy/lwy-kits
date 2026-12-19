//! Shared imports for all factories emitted into the same source file.
use super::*;
pub(in crate::semantic::render::typescript::factory::factory_source) fn emit<'a, 'f: 'a>(
    tokens: &mut Tokens<'a>,
    input: &FactoryInput<'a, 'f>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if !input.omit_imports {
        imports(tokens, input, owner)?;
        let mut private_types = false;
        for plan in input.native_members {
            owner.unit()?;
            private_types |= matches!(
                plan.recipe,
                crate::semantic::render::typescript::native_members::NativeRecipe::Hash { .. }
            );
        }
        if private_types {
            tokens.syntax("type LwyInternalHasher=", owner)?;
            ids(
                tokens,
                input.imports.runtime_namespace,
                "InternalHasherV1",
                owner,
            )?;
            tokens.syntax(";\n", owner)?;
        }
    }
    Ok(())
}
