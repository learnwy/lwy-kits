//! Source-owned ordinary storage contract and its independent public SDK selection.
use super::helper_metadata::{allocation, text};
use crate::semantic::render::cpp::pipeline::{driver::wire_error, planning::PreparedCppLibraryV1};
use crate::semantic::{
    graph::*,
    render_control::*,
    request::*,
    target_binding_plan::{
        GeneratedBodyAdapterInputV1, GeneratedBodyRepresentationInputV1, GeneratedBodySignatureV1,
        GeneratedBodyValueV1,
    },
    target_resource::*,
    target_types::*,
};
use sha2::{Digest as _, Sha256};
use signatures::signature;
mod signatures;
const SPEC: &[u8] = include_bytes!("value-root-v1.md");
const ID: &str = "H-CPP-VALUE-ROOT";
const COMPONENT: &str = "lwy.app.cpp-value-root";
fn revision(
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<Revision, SourceTypeRenderErrorV1> {
    charge(SPEC.len() as u64 + 64)?;
    let hash = Sha256::digest(SPEC);
    let mut hex = String::new();
    hex.try_reserve_exact(64).map_err(|_| allocation())?;
    let digits = b"0123456789abcdef";
    for byte in hash {
        hex.push(digits[usize::from(byte >> 4)] as char);
        hex.push(digits[usize::from(byte & 15)] as char);
    }
    Ok(Revision {
        component: text(COMPONENT, charge)?,
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest(hex),
    })
}
/// Build the fixed SDK storage declaration before freezing the target request.
/// The caller lends its original projection charge; this starts no work allowance.
pub fn cpp_value_root_contract_v1(
    body: Revision,
    catalogue: &[String],
    graph: &SemanticTypeGraph,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<HelperContract, SourceTypeRenderErrorV1> {
    charge(body.component.len() as u64 + body.content.0.len() as u64)?;
    if body.component != "lwy.app.cpp-body-runtime-abi"
        || (body.major, body.minor, body.patch) != (1, 0, 0)
        || body.content.0.len() != 64
        || !body.content.0.bytes().all(|b| b.is_ascii_hexdigit())
        || catalogue.is_empty()
    {
        return Err(SourceTypeRenderErrorV1::Rejected(wire_error(
            TargetResourceReadErrorV1::HelperMismatch,
        )));
    }
    let mut leaves = Vec::new();
    charge(catalogue.len() as u64 + 2)?;
    leaves
        .try_reserve_exact(catalogue.len())
        .map_err(|_| allocation())?;
    for leaf in catalogue {
        leaves.push(text(leaf, charge)?);
    }
    charge(20)?;
    let mut symbols = Vec::new();
    symbols.try_reserve_exact(20).map_err(|_| allocation())?;
    for port in [
        "clone",
        "compare",
        "equal",
        "make_bool",
        "make_leaf",
        "make_map",
        "make_numeric",
        "make_range",
        "make_sequence",
        "make_set",
        "make_unit",
        "match",
        "numeric_binary",
        "numeric_result_binary",
        "numeric_result_pair",
        "numeric_result_unary",
        "numeric_unary",
        "project",
        "release",
        "update",
    ] {
        symbols.push(HelperSymbol {
            id: text(port, charge)?,
            signature: signature(port, charge)?,
            abi: None,
        });
    }
    for symbol in construction::symbols(graph, charge)? {
        super::helper_metadata::insert_helper_symbol(&mut symbols, symbol, charge)?;
    }
    Ok(HelperContract {
        id: text(ID, charge)?,
        revision: revision(charge)?,
        public_entry: text("LwyApp::Cpp", charge)?,
        symbols,
        algorithm_revision: revision(charge)?,
        data_revisions: vec![body],
        catalogue_leaves: leaves,
        transitive: vec![],
    })
}
/// Actual SDK selection from the original requested contract/package, before emission.
pub struct CppValueRootSelectionV1<'a> {
    pub(in crate::semantic::render::cpp) request: &'a TypeEmissionRequest,
    binding: TargetHelperBindingV1,
    equal_binding: TargetHelperBindingV1,
    compare_binding: TargetHelperBindingV1,
    release_binding: TargetHelperBindingV1,
    unit_binding: TargetHelperBindingV1,
    bool_binding: TargetHelperBindingV1,
    leaf_binding: TargetHelperBindingV1,
    numeric_binding: TargetHelperBindingV1,
    numeric_unary_binding: TargetHelperBindingV1,
    numeric_binary_binding: TargetHelperBindingV1,
    numeric_result_unary_binding: TargetHelperBindingV1,
    numeric_result_binary_binding: TargetHelperBindingV1,
    numeric_result_pair_binding: TargetHelperBindingV1,
    range_binding: TargetHelperBindingV1,
    update_binding: TargetHelperBindingV1,
    project_binding: TargetHelperBindingV1,
    match_binding: TargetHelperBindingV1,
    constructions: Vec<construction::ConstructionBinding>,
    sequence_binding: TargetHelperBindingV1,
    map_binding: TargetHelperBindingV1,
    set_binding: TargetHelperBindingV1,
    revision: Revision,
}
impl CppValueRootSelectionV1<'_> {
    /// Selected ordinary stored-root Clone binding.
    pub fn binding(&self) -> &TargetHelperBindingV1 {
        &self.binding
    }
    /// Ordinary root evidence only; Code/control/affine/opaque need their own ports.
    pub fn representation<'s>(
        &'s self,
        value: GeneratedBodyValueV1<'s>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyRepresentationInputV1<'s>, SourceTypeRenderErrorV1> {
        work.with_wire(
            self.request,
            |k| {
                let reference = match value {
                    GeneratedBodyValueV1::TypeParameter(p) => &p.r#type,
                    GeneratedBodyValueV1::TypeReturn { r#type, .. } => r#type,
                    GeneratedBodyValueV1::BindingParameter(
                        crate::semantic::target_binding_plan::BindingParameterV1::Source {
                            r#type,
                            ..
                        },
                    ) => r#type,
                    GeneratedBodyValueV1::BindingReturn(
                        crate::semantic::target_binding_plan::BindingReturnV1::Call {
                            result, ..
                        },
                    ) => result,
                    _ => return Err(TargetResourceReadErrorV1::HelperMismatch),
                };
                let TargetTypeRefV1::Graph(ty) = reference else {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                };
                let node = k
                    .find(&self.request.graph.nodes, ty, |n| &n.id)?
                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                if matches!(
                    node.shape,
                    TypeShape::Task { .. }
                        | TypeShape::Resource(_)
                        | TypeShape::Stream { .. }
                        | TypeShape::RuntimeToken { .. }
                        | TypeShape::LibraryOpaque { .. }
                        | TypeShape::Codec { .. }
                ) {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                Ok(GeneratedBodyRepresentationInputV1 {
                    value,
                    revision: &self.revision,
                    binding: &self.binding,
                })
            },
            wire_error,
        )
    }
    /// Select both original Clone positions in signature order on the original Work.
    pub fn clone_representations<'s>(
        &'s self,
        operation: &'s crate::semantic::render::cpp::pipeline::planning::CppRequiredOperationV1<'s>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<GeneratedBodyRepresentationInputV1<'s>>, SourceTypeRenderErrorV1> {
        self.check_clone(operation)?;
        work.admit_items(2)?;
        let mut out = Vec::new();
        out.try_reserve_exact(2).map_err(|_| allocation())?;
        out.push(self.representation(
            GeneratedBodyValueV1::TypeParameter(&operation.operation.signature.parameters[0]),
            work,
        )?);
        out.push(self.representation(
            GeneratedBodyValueV1::TypeReturn {
                r#type: &operation.operation.signature.returns,
                ownership: operation.operation.signature.return_ownership,
            },
            work,
        )?);
        Ok(out)
    }
    fn check_clone(
        &self,
        operation: &crate::semantic::render::cpp::pipeline::planning::CppRequiredOperationV1<'_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        let op = operation.operation;
        let [input] = op.signature.parameters.as_slice() else {
            return Err(SourceTypeRenderErrorV1::Rejected(wire_error(
                TargetResourceReadErrorV1::HelperMismatch,
            )));
        };
        if !std::ptr::eq(self.request, operation.request)
            || op.role != ValueOperationRoleV1::Clone
            || operation.arguments != crate::semantic::render::cpp::CppArgumentsV1::Values
            || operation.result != crate::semantic::render::cpp::CppResultV1::ValueCall
            || input.ownership != Ownership::Borrow
            || !matches!((&input.r#type,&op.signature.returns),(TargetTypeRefV1::Graph(a),TargetTypeRefV1::Graph(b)) if a==b)
            || op.signature.return_ownership != ReturnOwnership::Owned
            || op.signature.context != TargetContextV1::Call
            || op.signature.convention != TargetConventionV1::Leaf
        {
            return Err(SourceTypeRenderErrorV1::Rejected(wire_error(
                TargetResourceReadErrorV1::HelperMismatch,
            )));
        }
        Ok(())
    }
    /// The clone wrapper keeps the original pre-emission Clone signature/ownership.
    pub fn clone_adapter<'s>(
        &'s self,
        operation: &'s crate::semantic::render::cpp::pipeline::planning::CppRequiredOperationV1<'s>,
        representations: &'s [GeneratedBodyRepresentationInputV1<'s>],
    ) -> Result<GeneratedBodyAdapterInputV1<'s>, SourceTypeRenderErrorV1> {
        self.check_clone(operation)?;
        let op = operation.operation;
        Ok(GeneratedBodyAdapterInputV1 {
            binding: &self.binding,
            signature: GeneratedBodySignatureV1::TypeOperation(&op.signature),
            representations,
        })
    }
}
mod construction;
mod selection;
mod ordinary;
mod ports;

mod numeric_constant;
mod numeric_call;
mod native_binding_plan;
pub use native_binding_plan::CppNativeBindingChoiceV1;
pub use numeric_call::CppNativeNumericPortV1;
