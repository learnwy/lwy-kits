//! Exact ordinary operation positions; native cleanup status is not a stored root.
use super::*;
use crate::semantic::render::cpp::{CppArgumentsV1, CppRequiredOperationV1, CppResultV1};
impl CppValueRootSelectionV1<'_> {
    fn ordinary_binding(
        &self,
        operation: &CppRequiredOperationV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&TargetHelperBindingV1, SourceTypeRenderErrorV1> {
        let selected = work.with_wire(
            self.request,
            |k| {
                if !std::ptr::eq(self.request, operation.request)
                    || !matches!(
                        (operation.operation.role, operation.arguments),
                        (ValueOperationRoleV1::Compare, CppArgumentsV1::Order)
                            | (
                                ValueOperationRoleV1::Clone
                                    | ValueOperationRoleV1::Equal
                                    | ValueOperationRoleV1::Release
                                    | ValueOperationRoleV1::Update
                                    | ValueOperationRoleV1::Make
                                    | ValueOperationRoleV1::CaseMake
                                    | ValueOperationRoleV1::Project
                                    | ValueOperationRoleV1::MatchView,
                                CppArgumentsV1::Values
                            )
                            | (
                                ValueOperationRoleV1::Make,
                                CppArgumentsV1::Literal(_)
                                    | CppArgumentsV1::Range
                                    | CppArgumentsV1::Sequence
                                    | CppArgumentsV1::Map
                                    | CppArgumentsV1::Set
                            )
                    )
                {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                let s = &operation.operation.signature;
                if s.context != TargetContextV1::Call || s.convention != TargetConventionV1::Leaf {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                match operation.operation.role {
                    ValueOperationRoleV1::Clone => {
                        self.check_clone(operation)
                            .map_err(|_| TargetResourceReadErrorV1::HelperMismatch)?;
                        Ok(&self.binding)
                    }
                    ValueOperationRoleV1::Equal | ValueOperationRoleV1::Compare => {
                        let [left, right] = s.parameters.as_slice() else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        let compare = operation.operation.role == ValueOperationRoleV1::Compare;
                        if operation.result
                            != if compare {
                                CppResultV1::OrderCall
                            } else {
                                CppResultV1::ValueCall
                            }
                            || left.ownership != Ownership::Borrow
                            || right.ownership != Ownership::Borrow
                            || !k.equal(&left.r#type, &right.r#type)?
                        {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        let TargetTypeRefV1::Graph(result) = s.returns else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        let node = k
                            .find(&self.request.graph.nodes, &result, |n| &n.id)?
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        if node.shape
                            != TypeShape::Scalar(if compare {
                                ScalarKind::Int32
                            } else {
                                ScalarKind::Bool
                            })
                        {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        Ok(if compare {
                            &self.compare_binding
                        } else {
                            &self.equal_binding
                        })
                    }
                    ValueOperationRoleV1::Release => {
                        let [input] = s.parameters.as_slice() else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        let TargetTypeRefV1::Graph(result) = s.returns else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        let node = k
                            .find(&self.request.graph.nodes, &result, |n| &n.id)?
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        if input.ownership != Ownership::Own
                            || operation.result != CppResultV1::Release
                            || s.return_ownership != ReturnOwnership::Value
                            || node.shape != TypeShape::Scalar(ScalarKind::Unit)
                        {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        Ok(&self.release_binding)
                    }
                    ValueOperationRoleV1::Update => {
                        let [receiver, replacement] = s.parameters.as_slice() else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        let TargetTypeRefV1::Graph(result) = s.returns else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        if result != operation.operation.type_id
                            || receiver.r#type != TargetTypeRefV1::Graph(result)
                            || receiver.ownership != Ownership::Borrow
                            || replacement.ownership != Ownership::Borrow
                            || operation.result != CppResultV1::ValueCall
                        {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        let node = k
                            .find(&self.request.graph.nodes, &result, |n| &n.id)?
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        let TypeShape::Record { fields, .. } = &node.shape else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        let name = operation
                            .operation
                            .member
                            .as_ref()
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        let field = k
                            .find(fields, name, |f| &f.name)?
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        let expected = crate::semantic::render::cpp::graph::graph_model::field(
                            self.request,
                            field,
                            k,
                        )?;
                        if replacement.r#type != TargetTypeRefV1::Graph(expected) {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        Ok(&self.update_binding)
                    }
                    ValueOperationRoleV1::Project | ValueOperationRoleV1::MatchView => {
                        let [receiver] = s.parameters.as_slice() else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        if receiver.r#type != TargetTypeRefV1::Graph(operation.operation.type_id)
                            || receiver.ownership != Ownership::Borrow
                            || operation.result != CppResultV1::ValueCall
                        {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        let TargetTypeRefV1::Graph(result) = s.returns else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        let node = k
                            .find(&self.request.graph.nodes, &result, |n| &n.id)?
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        if operation.operation.role == ValueOperationRoleV1::MatchView {
                            if node.shape != TypeShape::Scalar(ScalarKind::Bool) {
                                return Err(TargetResourceReadErrorV1::HelperMismatch);
                            }
                            Ok(&self.match_binding)
                        } else {
                            Ok(&self.project_binding)
                        }
                    }
                    ValueOperationRoleV1::Make | ValueOperationRoleV1::CaseMake
                        if operation.arguments == CppArgumentsV1::Values =>
                    {
                        let TargetTypeRefV1::Graph(result) = s.returns else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        if result != operation.operation.type_id
                            || operation.result != CppResultV1::ValueCall
                            || s.parameters
                                .iter()
                                .any(|p| p.ownership != Ownership::Borrow)
                        {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        k.admit_items(s.parameters.len() as u64)?;
                        let node = k
                            .find(&self.request.graph.nodes, &result, |n| &n.id)?
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        let kind = if operation.operation.role == ValueOperationRoleV1::CaseMake
                            && matches!(node.shape, TypeShape::Union { .. })
                        {
                            super::construction::ConstructionKind::Case
                        } else {
                            super::construction::ConstructionKind::Plain
                        };
                        for binding in &self.constructions {
                            k.unit()?;
                            if binding.kind == kind && binding.arity == s.parameters.len() {
                                return Ok(&binding.binding);
                            }
                        }
                        Err(TargetResourceReadErrorV1::MissingReference)
                    }
                    ValueOperationRoleV1::Make
                        if matches!(
                            operation.arguments,
                            CppArgumentsV1::Sequence | CppArgumentsV1::Map | CppArgumentsV1::Set
                        ) =>
                    {
                        let TargetTypeRefV1::Graph(result) = s.returns else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        if result != operation.operation.type_id
                            || operation.result != CppResultV1::ValueCall
                        {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        let node = k
                            .find(&self.request.graph.nodes, &result, |n| &n.id)?
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        let (binding, expected) = match (&node.shape, operation.arguments) {
                            (
                                TypeShape::List(element) | TypeShape::Array { element, .. },
                                CppArgumentsV1::Sequence,
                            ) => (&self.sequence_binding, [Some(*element), None]),
                            (TypeShape::Map { key, value }, CppArgumentsV1::Map) => {
                                (&self.map_binding, [Some(*key), Some(*value)])
                            }
                            (TypeShape::Set(element), CppArgumentsV1::Set) => {
                                (&self.set_binding, [Some(*element), None])
                            }
                            _ => return Err(TargetResourceReadErrorV1::HelperMismatch),
                        };
                        let count = expected.iter().flatten().count();
                        if s.parameters.len() != count {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        for (parameter, ty) in
                            s.parameters.iter().zip(expected.into_iter().flatten())
                        {
                            k.unit()?;
                            if parameter.r#type != TargetTypeRefV1::Graph(ty)
                                || parameter.ownership != Ownership::Borrow
                            {
                                return Err(TargetResourceReadErrorV1::HelperMismatch);
                            }
                        }
                        Ok(binding)
                    }
                    ValueOperationRoleV1::Make => {
                        if !s.parameters.is_empty() || operation.result != CppResultV1::ValueCall {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        let TargetTypeRefV1::Graph(result) = s.returns else {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        };
                        if result != operation.operation.type_id {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        let node = k
                            .find(&self.request.graph.nodes, &result, |n| &n.id)?
                            .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        match (&node.shape, operation.arguments) {
                            (TypeShape::Scalar(actual), CppArgumentsV1::Literal(selected))
                                if *actual == selected =>
                            {
                                Ok(match selected {
                                    ScalarKind::Unit => &self.unit_binding,
                                    ScalarKind::Bool => &self.bool_binding,
                                    ScalarKind::Scalar
                                    | ScalarKind::String
                                    | ScalarKind::Bytes
                                    | ScalarKind::Regex => &self.leaf_binding,
                                    numeric
                                        if crate::semantic::render::cpp::graph::graph_model::numeric(
                                            numeric,
                                        )
                                        .is_some() =>
                                    {
                                        &self.numeric_binding
                                    }
                                    _ => return Err(TargetResourceReadErrorV1::HelperMismatch),
                                })
                            }
                            (TypeShape::Range(_), CppArgumentsV1::Range) => Ok(&self.range_binding),
                            _ => Err(TargetResourceReadErrorV1::HelperMismatch),
                        }
                    }
                    _ => Err(TargetResourceReadErrorV1::HelperMismatch),
                }
            },
            wire_error,
        )?;
        let planned = self.binding_for_port(operation.port, work)?;
        work.with_wire(
            self.request,
            |k| {
                if k.equal(selected, planned)? {
                    Ok(())
                } else {
                    Err(TargetResourceReadErrorV1::HelperMismatch)
                }
            },
            wire_error,
        )?;
        Ok(selected)
    }
    /// Select physical representations for the original ordinary operation signature.
    pub fn ordinary_representations<'s>(
        &'s self,
        operation: &'s CppRequiredOperationV1<'s>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<GeneratedBodyRepresentationInputV1<'s>>, SourceTypeRenderErrorV1> {
        let port = self.ordinary_binding(operation, work)?;
        let signature = &operation.operation.signature;
        let count = signature
            .parameters
            .len()
            .checked_add(1)
            .ok_or_else(allocation)?;
        work.admit_items(count as u64)?;
        let mut output = Vec::new();
        output.try_reserve_exact(count).map_err(|_| allocation())?;
        for parameter in &signature.parameters {
            let value = GeneratedBodyValueV1::TypeParameter(parameter);
            output.push(
                if matches!(
                    operation.arguments,
                    CppArgumentsV1::Sequence | CppArgumentsV1::Map | CppArgumentsV1::Set
                ) {
                    GeneratedBodyRepresentationInputV1 {
                        value,
                        revision: &self.revision,
                        binding: port,
                    }
                } else {
                    self.representation(value, work)?
                },
            );
        }
        let value = GeneratedBodyValueV1::TypeReturn {
            r#type: &signature.returns,
            ownership: signature.return_ownership,
        };
        output.push(
            if matches!(
                operation.operation.role,
                ValueOperationRoleV1::Release | ValueOperationRoleV1::Compare
            ) {
                GeneratedBodyRepresentationInputV1 {
                    value,
                    revision: &self.revision,
                    binding: if operation.operation.role == ValueOperationRoleV1::Release {
                        &self.release_binding
                    } else {
                        &self.compare_binding
                    },
                }
            } else {
                self.representation(value, work)?
            },
        );
        Ok(output)
    }
    /// Actual typed port selection for an original ordinary lifecycle, comparison, scalar or Range operation.
    pub fn ordinary_adapter<'s>(
        &'s self,
        operation: &'s CppRequiredOperationV1<'s>,
        representations: &'s [GeneratedBodyRepresentationInputV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyAdapterInputV1<'s>, SourceTypeRenderErrorV1> {
        let binding = self.ordinary_binding(operation, work)?;
        Ok(GeneratedBodyAdapterInputV1 {
            binding,
            signature: GeneratedBodySignatureV1::TypeOperation(&operation.operation.signature),
            representations,
        })
    }
}
