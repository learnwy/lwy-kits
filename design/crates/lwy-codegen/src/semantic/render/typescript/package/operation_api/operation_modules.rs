//! Actual ordinary API declarations join checked module roots and existing type files.
use super::super::super::{names::GraphName, role_text::TypeName};
use super::operation_declarations::{self, OperationDeclaration};
use crate::semantic::render::typescript::package::assembly::{collect, module_imports};
use crate::semantic::render::typescript::package::core::{model::*, placements};
use crate::semantic::{
    graph::OriginId,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};

pub(in crate::semantic::render::typescript::package) use
    crate::semantic::render::typescript::package::assembly::module_imports::RUNTIME;
struct Group {
    path: String,
    module: Vec<String>,
}

pub(in crate::semantic::render::typescript::package) fn emit(
    options: &TargetRenderOptionsV1,
    graph: &[GraphName],
    types: &[TypeName<'_>],
    support: &[String],
    support_path: Option<&String>,
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let request = owner.request();
    let mut groups: Vec<Group> = reserve(draft.types().api.operations.len(), owner)?;
    for operation in &draft.types().api.operations {
        owner.unit()?;
        let actual = placements::module_path(
            &options.package.package,
            &operation.target.module,
            options,
            owner,
        )?;
        let duplicate = owner.with_wire(
            request,
            |k| {
                if !k.equal(&actual, &operation.target.artifact)? {
                    return Err(E::SymbolMismatch);
                }
                let mut duplicate = false;
                for group in &groups {
                    k.unit()?;
                    let left = k.path_key(&group.path)?;
                    let right = k.path_key(&actual)?;
                    if k.compare_bytes(&left, &right)?.is_eq() {
                        if !k.equal(&group.path, &actual)?
                            || !k.equal(&group.module, &operation.target.module)?
                        {
                            return Err(E::SymbolMismatch);
                        }
                        duplicate = true;
                    }
                }
                Ok(duplicate)
            },
            rejected,
        )?;
        if !duplicate {
            groups.push(Group {
                path: actual,
                module: owner.with_wire(request, |k| k.copy(&operation.target.module), rejected)?,
            });
        }
    }
    for group in &groups {
        let batch = {
            let mut declarations = reserve(draft.types().api.operations.len(), owner)?;
            let mut private_hasher = false;
            for operation in &draft.types().api.operations {
                owner.unit()?;
                if owner
                    .compare_bytes(group.path.as_bytes(), operation.target.artifact.as_bytes())?
                    .is_eq()
                {
                    private_hasher |= operation.role == ValueOperationRoleV1::HashInternal;
                    declarations.push(OperationDeclaration {
                        operation,
                        origin: origin(operation, owner)?,
                    });
                }
            }
            let prefixes = module_imports::plan(
                options,
                &group.module,
                &group.path,
                graph,
                support,
                support_path,
                draft.types(),
                &draft
                    .projection
                    .as_ref()
                    .expect("live projection")
                    .symbol_bindings,
                owner,
            )?;
            let mut imports = prefixes.tokens(owner)?;
            if private_hasher {
                owner.admit_items(1)?;
                imports
                    .try_reserve_exact(1)
                    .map_err(|_| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
                imports.push(super::super::super::text::TypeScriptTokenV1::CompilerSyntax("type LwyInternalHasher=import(\"@learnwy/app-core/runtime\").InternalHasherV1;\n"));
            }
            operation_declarations::emit(&declarations, types, &RUNTIME, &imports, owner)?
        };
        let bindings = operation_declarations::adopt(batch, &mut draft.output, owner)?;
        let count = bindings.len();
        collect::append(&mut draft.parts().1.symbol_bindings, bindings, count, owner)?;
    }
    owner.poll()
}

fn origin(
    operation: &TypeOperationV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<OriginId, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let node = k
                .find(&request.graph.nodes, &operation.type_id, |node| &node.id)?
                .ok_or(E::MissingReference)?;
            if let (crate::semantic::graph::TypeShape::Record { fields, .. }, Some(member)) =
                (&node.shape, &operation.member)
            {
                if matches!(
                    operation.role,
                    ValueOperationRoleV1::Project | ValueOperationRoleV1::Update
                ) {
                    return Ok(k
                        .find(fields, member, |field| &field.name)?
                        .ok_or(E::MissingReference)?
                        .origin);
                }
            }
            Ok(node.origin)
        },
        rejected,
    )
}
