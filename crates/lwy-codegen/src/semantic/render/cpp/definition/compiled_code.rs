//! Real compiled-entry helper selections; no stored Callable or callback authority.
mod selection;
mod definition;
use crate::semantic::render::cpp::{
    contract::helper_metadata as m,
    graph::ports::CppValuePortV1,
    pipeline::{
        driver::wire_error,
        emission_ir::{CppArgumentsV1, CppResultV1},
        planning::{CppRequiredOperationV1, PreparedCppLibraryV1},
    },
};
use crate::semantic::{
    graph::*, render_control::*, request::*, target_binding_plan::*, target_resource::*,
    target_types::*,
};
pub use definition::CppCompiledCodeDefinitionV1;
const ID: &str = "H-CPP-COMPILED-CODE";
const COMPONENT: &str = "lwy.app.cpp-compiled-code";
const SPEC: &[u8] = include_bytes!("compiled-code-v1.md");
fn name(
    id: TypeId,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<String, SourceTypeRenderErrorV1> {
    charge(32)?;
    let mut text = String::new();
    text.try_reserve_exact(32).map_err(|_| m::allocation())?;
    use std::fmt::Write as _;
    write!(&mut text, "callable_{}", id.0).map_err(|_| m::allocation())?;
    Ok(text)
}
fn signature(
    call: &Callable,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<DeclSignature, SourceTypeRenderErrorV1> {
    let count = call
        .parameters
        .len()
        .checked_add(4)
        .ok_or_else(m::allocation)?;
    let _ = u32::try_from(count).map_err(|_| m::allocation())?;
    charge(count as u64 + call.parameters.len() as u64 + 1 + call.effects.len() as u64)?;
    let mut type_parameters = Vec::new();
    type_parameters
        .try_reserve_exact(count)
        .map_err(|_| m::allocation())?;
    for label in ["R", "Code", "Family", "Providers"] {
        type_parameters.push(TypeParameterDecl {
            name: m::text(label, charge)?,
            bounds: vec![],
        });
    }
    let mut parameters = Vec::new();
    parameters
        .try_reserve_exact(call.parameters.len() + 1)
        .map_err(|_| m::allocation())?;
    parameters.push(ParameterDecl {
        name: m::text("code", charge)?,
        ty: DeclType::Parameter(1),
        ownership: Ownership::Borrow,
    });
    for (i, parameter) in call.parameters.iter().enumerate() {
        let label = name(
            TypeId(u32::try_from(i).map_err(|_| m::allocation())?),
            charge,
        )?;
        type_parameters.push(TypeParameterDecl {
            name: m::text(&label, charge)?,
            bounds: vec![],
        });
        parameters.push(ParameterDecl {
            name: label,
            ty: DeclType::Parameter(u32::try_from(i + 4).map_err(|_| m::allocation())?),
            ownership: parameter.ownership,
        });
    }
    let mut effects = Vec::new();
    effects
        .try_reserve_exact(call.effects.len())
        .map_err(|_| m::allocation())?;
    for effect in &call.effects {
        effects.push(OperationRef {
            interface_id: m::text(&effect.interface_id, charge)?,
            version: effect.version,
            operation: m::text(&effect.operation, charge)?,
        });
    }
    Ok(DeclSignature {
        type_parameters,
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters,
        returns: DeclType::Parameter(0),
        return_ownership: call.return_ownership,
        call_mode: DeclCallMode::Sync,
        effects,
    })
}
/// Freeze only actual synchronous Code obligations from the original graph.
/// None means this original graph requires no compiled-entry helper contract.
pub fn cpp_compiled_code_contract_v1(
    body: Revision,
    catalogue: &[String],
    graph: &SemanticTypeGraph,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<Option<HelperContract>, SourceTypeRenderErrorV1> {
    charge(graph.nodes.len() as u64)?;
    let mut symbols = Vec::new();
    for node in &graph.nodes {
        let TypeShape::Callable(call) = &node.shape else {
            continue;
        };
        if call.mode != CallMode::Sync {
            continue;
        }
        charge(1)?;
        symbols.try_reserve(1).map_err(|_| m::allocation())?;
        symbols.push(HelperSymbol {
            id: name(node.id, charge)?,
            signature: signature(call, charge)?,
            abi: None,
        });
    }
    if symbols.is_empty() {
        return Ok(None);
    }
    // Graph IDs need not be lexicographic decimal strings. Use the same bounded
    // canonical source metadata insertion, never an emitted-name scan.
    let mut ordered = Vec::new();
    for symbol in symbols {
        m::insert_helper_symbol(&mut ordered, symbol, charge)?;
    }
    Ok(Some(m::contract(
        ID,
        COMPONENT,
        SPEC,
        body,
        catalogue,
        |_| Ok(ordered),
        charge,
    )?))
}
struct Binding {
    ty: TypeId,
    binding: TargetHelperBindingV1,
}
/// Frozen public SDK selection for genuine synchronous compiled Source entries.
pub struct CppCompiledCodeSelectionV1<'a> {
    request: &'a TypeEmissionRequest,
    revision: Revision,
    bindings: Vec<Binding>,
}
impl CppCompiledCodeSelectionV1<'_> {
    fn binding(
        &self,
        operation: &CppRequiredOperationV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&TargetHelperBindingV1, SourceTypeRenderErrorV1> {
        work.with_wire(
            self.request,
            |k| {
                let op = operation.operation;
                if !std::ptr::eq(self.request, operation.request)
                    || op.role != ValueOperationRoleV1::CallableEntry
                    || operation.arguments != CppArgumentsV1::Code
                    || operation.result != CppResultV1::SourceCall
                    || operation.port != CppValuePortV1::CompiledCode
                    || op.signature.context != TargetContextV1::Call
                    || op.signature.convention != TargetConventionV1::Leaf
                {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                let node = k
                    .find(&self.request.graph.nodes, &op.type_id, |n| &n.id)?
                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                let TypeShape::Callable(call) = &node.shape else {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                };
                if call.mode != CallMode::Sync
                    || op.signature.parameters.len() != call.parameters.len() + 1
                    || op.signature.returns != TargetTypeRefV1::Graph(call.returns)
                    || op.signature.return_ownership != call.return_ownership
                {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                let receiver = &op.signature.parameters[0];
                if receiver.r#type != TargetTypeRefV1::Graph(op.type_id)
                    || receiver.ownership != Ownership::Borrow
                {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                for (actual, original) in
                    op.signature.parameters.iter().skip(1).zip(&call.parameters)
                {
                    k.unit()?;
                    if actual.r#type != TargetTypeRefV1::Graph(original.ty)
                        || actual.ownership != original.ownership
                    {
                        return Err(TargetResourceReadErrorV1::HelperMismatch);
                    }
                }
                for binding in &self.bindings {
                    k.unit()?;
                    if binding.ty == op.type_id {
                        return Ok(&binding.binding);
                    }
                }
                Err(TargetResourceReadErrorV1::MissingReference)
            },
            wire_error,
        )
    }
    /// Select typed value and Code representations for the original call operation.
    pub fn representations<'s>(
        &'s self,
        operation: &'s CppRequiredOperationV1<'s>,
        values: &'s crate::semantic::render::cpp::contract::value_root::CppValueRootSelectionV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<GeneratedBodyRepresentationInputV1<'s>>, SourceTypeRenderErrorV1> {
        let binding = self.binding(operation, work)?;
        let signature = &operation.operation.signature;
        work.admit_items(signature.parameters.len() as u64 + 1)?;
        let mut output = Vec::new();
        output
            .try_reserve_exact(signature.parameters.len() + 1)
            .map_err(|_| m::allocation())?;
        output.push(GeneratedBodyRepresentationInputV1 {
            value: GeneratedBodyValueV1::TypeParameter(&signature.parameters[0]),
            revision: &self.revision,
            binding,
        });
        for parameter in signature.parameters.iter().skip(1) {
            output
                .push(values.representation(GeneratedBodyValueV1::TypeParameter(parameter), work)?);
        }
        output.push(values.representation(
            GeneratedBodyValueV1::TypeReturn {
                r#type: &signature.returns,
                ownership: signature.return_ownership,
            },
            work,
        )?);
        Ok(output)
    }
    /// Select the compiled-entry adapter against the original operation and representations.
    pub fn adapter<'s>(
        &'s self,
        operation: &'s CppRequiredOperationV1<'s>,
        representations: &'s [GeneratedBodyRepresentationInputV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyAdapterInputV1<'s>, SourceTypeRenderErrorV1> {
        Ok(GeneratedBodyAdapterInputV1 {
            binding: self.binding(operation, work)?,
            signature: GeneratedBodySignatureV1::TypeOperation(&operation.operation.signature),
            representations,
        })
    }
}
