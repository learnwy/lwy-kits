//! Metered joins to privately admitted factory/body output, never caller DTO approval.
use super::super::*;
use super::generated_body::checks::compare;
use crate::semantic::{render_control::*, target_resource::*};
use TargetResourceReadErrorV1 as R;

/// Actual admitted factory and entry for one independently selected definition.
/// This borrowed metadata establishes neither compiled code nor a live runtime issuer.
pub struct GeneratedDefinitionViewV1<'a> {
    /// Actual retained factory, including its declaration and request binding.
    pub factory: &'a GeneratedBodyLinkV1,
    /// Actual retained implementation and its complete helper/control associations.
    pub entry: &'a GeneratedBodyEntryLinkV1,
}

impl FinalizedTargetBoundTypesV1 {
    /// Resolve an independent original definition against actual admitted emission.
    /// The exact key, signature, declarations, member path, helpers, representations
    /// and control must agree. The original assembly and ledger are revalidated.
    pub fn generated_definition_with_work_v1<'a>(
        &'a self,
        assembly: &PreparedTargetTypesV1,
        expected: &GeneratedBodyDefinitionV1<'_>,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedDefinitionViewV1<'a>, SourceTypeRenderErrorV1> {
        let output = self.read_with_work(assembly, owner)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| {
                for factory in output.body_links() {
                    k.unit()?;
                    for entry in factory.entries() {
                        if !compare::entry(expected.entry, entry.entry(), k)? {
                            continue;
                        }
                        if !k.equal(expected.factory, &factory.factory().target)?
                            || !k.equal(expected.implementation, &entry.implementation().target)?
                            || expected.origin != entry.implementation().origin
                            || !compare::signature(expected.signature, entry.signature(), k)?
                            || !compare::path(expected.member_path, entry.member_path(), k)?
                            || !compare::control(expected.control, entry.control(), k)?
                            || !adapter(expected.wrapper, entry.wrapper(), k)?
                            || expected.helpers.len() != entry.helpers().len()
                        {
                            return Err(R::SymbolMismatch.into());
                        }
                        for (expected, actual) in expected.helpers.iter().zip(entry.helpers()) {
                            if !adapter(*expected, actual, k)? {
                                return Err(R::HelperMismatch.into());
                            }
                        }
                        return Ok(GeneratedDefinitionViewV1 { factory, entry });
                    }
                }
                Err(super::super::TargetBindingReadErrorV1::Resource(
                    R::MissingReference,
                ))
            },
            super::super::error::rejected,
        )
    }
}

fn adapter(
    expected: GeneratedBodyAdapterInputV1<'_>,
    actual: &GeneratedBodyAdapterV1,
    k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>,
) -> Result<bool, TargetBindingReadErrorV1> {
    if !k.equal(expected.binding, actual.binding())?
        || !compare::signature(expected.signature, actual.signature(), k)?
        || expected.representations.len() != actual.representations().len()
    {
        return Ok(false);
    }
    for (expected, actual) in expected
        .representations
        .iter()
        .zip(actual.representations())
    {
        if !compare::representation(
            *expected,
            GeneratedBodyRepresentationInputV1 {
                value: actual.value(),
                revision: actual.revision(),
                binding: actual.binding(),
            },
            k,
        )? {
            return Ok(false);
        }
    }
    Ok(true)
}
