mod members;
mod private_construction;
mod aggregate;
mod builtin_sum;
use super::super::registered_factory::{Constructor, Form};
use crate::semantic::render::rust::{names, representation as rep, text};
use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

struct Output {
    symbols: Vec<TypeSymbol>,
    operations: Vec<TypeOperationV1>,
}
impl Output {
    fn target(
        &self,
        o: &TargetRenderOptionsV1,
        name: &str,
        path: &str,
        entry: bool,
        k: &mut Kernel<'_, '_>,
    ) -> Result<EmittedSymbol, E> {
        names::checked(name, o.package.symbol_limit, k)?;
        k.admit_items(if entry { 2 } else { 1 })?;
        let mut module = Vec::new();
        module
            .try_reserve_exact(if entry { 2 } else { 1 })
            .map_err(|_| E::Limit)?;
        module.push(k.copy(&o.package.package.public_entry)?);
        if entry {
            module.push(k.copy(&"Entries".to_owned())?);
        }
        Ok(EmittedSymbol {
            module,
            name: k.copy(&name.to_owned())?,
            artifact: k.copy(&path.to_owned())?,
        })
    }
    fn symbol(
        &mut self,
        id: TypeId,
        role: SymbolRole,
        member: Option<&str>,
        target: &EmittedSymbol,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        k.admit_items(1)?;
        self.symbols.try_reserve(1).map_err(|_| E::Limit)?;
        self.symbols.push(TypeSymbol {
            key: SymbolKey {
                ty: id,
                role,
                member: member.map(|s| k.copy(&s.to_owned())).transpose()?,
            },
            target: k.copy(target)?,
        });
        Ok(())
    }
    fn operation(
        &mut self,
        id: TypeId,
        role: ValueOperationRoleV1,
        member: Option<&str>,
        target: EmittedSymbol,
        parameters: &[(TypeId, Ownership)],
        returns: TypeId,
        owned: bool,
        context: TargetContextV1,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        k.admit_items(1 + parameters.len() as u64 * 2)?;
        let mut args = Vec::new();
        let mut ownership = Vec::new();
        args.try_reserve_exact(parameters.len())
            .map_err(|_| E::Limit)?;
        ownership
            .try_reserve_exact(parameters.len())
            .map_err(|_| E::Limit)?;
        for (ty, own) in parameters {
            k.unit()?;
            args.push(TargetParameterV1 {
                r#type: TargetTypeRefV1::Graph(*ty),
                ownership: *own,
            });
            ownership.push(*own);
        }
        let return_ownership = if owned {
            ReturnOwnership::Owned
        } else {
            ReturnOwnership::Value
        };
        self.operations.try_reserve(1).map_err(|_| E::Limit)?;
        self.operations.push(TypeOperationV1 {
            type_id: id,
            role,
            member: member.map(|s| k.copy(&s.to_owned())).transpose()?,
            target,
            signature: ConcreteTargetSignatureV1 {
                context,
                parameters: args,
                returns: TargetTypeRefV1::Graph(returns),
                return_ownership,
                convention: TargetConventionV1::Leaf,
            },
            visibility: TargetVisibilityV1::Public,
            ownership,
            return_ownership,
        });
        Ok(())
    }
}
pub(super) fn plan(
    r: &TypeEmissionRequest,
    o: &TargetRenderOptionsV1,
    constructors: &[Constructor<'_>],
    nominal: &[crate::semantic::render::rust::RustConstructionV1],
    aggregates: &[crate::semantic::render::rust::RustConstructionV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(Vec<TypeSymbol>, Vec<TypeOperationV1>), E> {
    let mut out = Output {
        symbols: Vec::new(),
        operations: Vec::new(),
    };
    let unit = rep::scalar(r, ScalarKind::Unit, k)?;
    for n in &r.graph.nodes {
        k.unit()?;
        let path = rep::path(n.id, k)?;
        let target = out.target(o, &names::ty(n.id, k)?, &path, false, k)?;
        out.symbol(n.id, SymbolRole::Type, None, &target, k)?;
        for clone in [true, false] {
            let target = out.target(
                o,
                &names::operation(n.id, if clone { "clone" } else { "release" }, None, k)?,
                &path,
                false,
                k,
            )?;
            out.symbol(
                n.id,
                if clone {
                    SymbolRole::Clone
                } else {
                    SymbolRole::Release
                },
                None,
                &target,
                k,
            )?;
            out.operation(
                n.id,
                if clone {
                    ValueOperationRoleV1::Clone
                } else {
                    ValueOperationRoleV1::Release
                },
                None,
                target,
                &[(
                    n.id,
                    if clone {
                        Ownership::Borrow
                    } else {
                        Ownership::Own
                    },
                )],
                if clone { n.id } else { unit },
                clone && rep::stored(n),
                TargetContextV1::None,
                k,
            )?;
        }
        builtin_sum::plan(r, o, n, &path, &mut out, k)?;
        match &n.shape {
            TypeShape::Newtype { underlying, .. } => {
                let target = out.target(
                    o,
                    &names::operation(n.id, "unwrap", None, k)?,
                    &path,
                    false,
                    k,
                )?;
                out.operation(
                    n.id,
                    ValueOperationRoleV1::Project,
                    None,
                    target,
                    &[(n.id, Ownership::Borrow)],
                    *underlying,
                    rep::stored(rep::node(r, *underlying, k)?),
                    TargetContextV1::None,
                    k,
                )?;
                out.operations
                    .last_mut()
                    .ok_or(E::MissingReference)?
                    .visibility = TargetVisibilityV1::CompilerPrivate;
            }
            TypeShape::Tuple(items) => {
                for (index, child) in items.iter().enumerate() {
                    let member = text::string(k, |out, k| out.unsigned(index as u64, k))?;
                    let target = out.target(
                        o,
                        &names::operation(n.id, "project", Some(index), k)?,
                        &path,
                        false,
                        k,
                    )?;
                    out.symbol(n.id, SymbolRole::Accessor, Some(&member), &target, k)?;
                    out.operation(
                        n.id,
                        ValueOperationRoleV1::Project,
                        Some(&member),
                        target,
                        &[(n.id, Ownership::Borrow)],
                        *child,
                        rep::stored(rep::node(r, *child, k)?),
                        TargetContextV1::None,
                        k,
                    )?;
                }
            }
            TypeShape::Record { fields, .. } => {
                for (i, f) in fields.iter().enumerate() {
                    members::field(r, o, n, f, &f.name, i, None, &path, &mut out, k)?;
                    let target = out.target(
                        o,
                        &names::operation(n.id, "update", Some(i), k)?,
                        &path,
                        false,
                        k,
                    )?;
                    let replacement = rep::field_reference(r, f, k)?;
                    let ownership = if rep::stored(rep::node(r, replacement, k)?) {
                        Ownership::Borrow
                    } else {
                        Ownership::Value
                    };
                    out.operation(
                        n.id,
                        ValueOperationRoleV1::Update,
                        Some(&f.name),
                        target,
                        &[(n.id, Ownership::Borrow), (replacement, ownership)],
                        n.id,
                        true,
                        TargetContextV1::None,
                        k,
                    )?;
                    if f.visibility == Visibility::Private {
                        out.operations
                            .last_mut()
                            .ok_or(E::MissingReference)?
                            .visibility = TargetVisibilityV1::CompilerPrivate;
                    }
                }
            }
            TypeShape::Union { cases, .. } => {
                for (i, c) in cases.iter().enumerate() {
                    members::matches(r, o, n, &c.name, i, &path, &mut out, k)?;
                    for (field_index, f) in c.fields.iter().enumerate() {
                        {
                            let member = text::string(k, |o, k| {
                                o.push(&c.name, k)?;
                                o.push(".", k)?;
                                o.push(&f.name, k)
                            })?;
                            members::field(
                                r,
                                o,
                                n,
                                f,
                                &member,
                                i,
                                Some(field_index),
                                &path,
                                &mut out,
                                k,
                            )?;
                            if field_index == 0
                                && !crate::semantic::render::rust::nominal::union::general(
                                    r, n, i, k,
                                )?
                                && matches!(rep::node(r, f.ty, k)?.shape, TypeShape::List(t) if t == n.id)
                            {
                                let child_member = text::string(k, |o, k| {
                                    o.push(&member, k)?;
                                    o.push(".at", k)
                                })?;
                                let target = out.target(
                                    o,
                                    &names::operation(n.id, "child", Some(i), k)?,
                                    &path,
                                    false,
                                    k,
                                )?;
                                out.operation(
                                    n.id,
                                    ValueOperationRoleV1::Project,
                                    Some(&child_member),
                                    target,
                                    &[
                                        (n.id, Ownership::Borrow),
                                        (rep::scalar(r, ScalarKind::UInt64, k)?, Ownership::Value),
                                    ],
                                    n.id,
                                    true,
                                    TargetContextV1::None,
                                    k,
                                )?;
                            }
                        }
                    }
                }
            }
            TypeShape::Enum { cases, .. } => {
                for (i, c) in cases.iter().enumerate() {
                    members::matches(r, o, n, &c.name, i, &path, &mut out, k)?;
                }
            }
            _ => {}
        }
    }
    for c in constructors {
        let target = out.target(o, &c.name, "src/bindings.rs", true, k)?;
        out.symbol(c.node.id, SymbolRole::Constructor, c.member, &target, k)?;
        let mut parameters = Vec::new();
        k.admit_items(3)?;
        parameters.try_reserve_exact(3).map_err(|_| E::Limit)?;
        match c.form {
            Form::Fields => {
                let fields = super::super::registered_factory::product::fields(c)?;
                k.admit_items(fields.len() as u64)?;
                parameters.try_reserve(fields.len()).map_err(|_| E::Limit)?;
                for f in fields {
                    parameters.push((rep::field_reference(r, f, k)?, Ownership::Borrow));
                }
            }
            Form::Empty => {}
            Form::UInt64 => {
                parameters.push((rep::scalar(r, ScalarKind::UInt64, k)?, Ownership::Value))
            }
            Form::List(id) => parameters.push((id, Ownership::Borrow)),
            Form::Patch => {
                let TypeShape::Record { fields, .. } = &c.node.shape else {
                    return Err(E::GraphInvalid);
                };
                for (i, f) in fields.iter().enumerate() {
                    parameters.push((
                        rep::field_reference(r, f, k)?,
                        if i == 0 {
                            Ownership::Value
                        } else {
                            Ownership::Borrow
                        },
                    ));
                }
            }
        }
        out.operation(
            c.node.id,
            if c.member.is_some() {
                ValueOperationRoleV1::CaseMake
            } else {
                ValueOperationRoleV1::Make
            },
            c.member,
            target,
            &parameters,
            c.node.id,
            true,
            TargetContextV1::Call,
            k,
        )?;
    }
    private_construction::plan(nominal, &mut out, k)?;
    aggregate::plan(r, aggregates, &mut out, k)?;
    Ok((out.symbols, out.operations))
}
