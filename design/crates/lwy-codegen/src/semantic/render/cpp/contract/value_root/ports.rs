//! Public SDK port identities selected independently of candidate names.
use super::construction::ConstructionKind;
use super::*;
use crate::semantic::render::cpp::CppValuePortV1 as P;
impl CppValueRootSelectionV1<'_> {
    pub(in crate::semantic::render::cpp) fn binding_for_port(
        &self,
        port: P,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&TargetHelperBindingV1, SourceTypeRenderErrorV1> {
        work.with_wire(
            self.request,
            |k| {
                Ok(match port {
                    P::Clone => &self.binding,
                    P::Equal => &self.equal_binding,
                    P::Compare => &self.compare_binding,
                    P::Release => &self.release_binding,
                    P::MakeUnit => &self.unit_binding,
                    P::MakeBool => &self.bool_binding,
                    P::MakeLeaf => &self.leaf_binding,
                    P::MakeNumeric => &self.numeric_binding,
                    P::MakeRange => &self.range_binding,
                    P::Project => &self.project_binding,
                    P::Match => &self.match_binding,
                    P::Update => &self.update_binding,
                    P::Sequence => &self.sequence_binding,
                    P::Map => &self.map_binding,
                    P::Set => &self.set_binding,
                    P::Construct { arguments } | P::ConstructCase { arguments } => {
                        let kind = if matches!(port, P::Construct { .. }) {
                            ConstructionKind::Plain
                        } else {
                            ConstructionKind::Case
                        };
                        let mut selected = None;
                        for binding in &self.constructions {
                            k.unit()?;
                            if binding.kind == kind && binding.arity == arguments {
                                if selected.is_some() {
                                    return Err(TargetResourceReadErrorV1::DuplicateKey);
                                }
                                selected = Some(&binding.binding);
                            }
                        }
                        selected.ok_or(TargetResourceReadErrorV1::MissingReference)?
                    }
                    P::CompiledCode => return Err(TargetResourceReadErrorV1::HelperMismatch),
                })
            },
            wire_error,
        )
    }
    /// Only the real C++ declaration join uses this actual writer port record.
    pub(in crate::semantic::render::cpp) fn actual_adapter<'s>(
        &'s self,
        port: P,
        signature: &'s ConcreteTargetSignatureV1,
        representations: &'s [GeneratedBodyRepresentationInputV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyAdapterInputV1<'s>, SourceTypeRenderErrorV1> {
        Ok(GeneratedBodyAdapterInputV1 {
            binding: self.binding_for_port(port, work)?,
            signature: GeneratedBodySignatureV1::TypeOperation(signature),
            representations,
        })
    }
}
