use super::{family::Operation, protocols};
use crate::semantic::render::kotlin::{shape, text};
use crate::semantic::{
    graph::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

pub(in crate::semantic::render::kotlin::emission) struct Index {
    pub(in crate::semantic::render::kotlin::emission) symbols: Vec<TypeSymbol>,
    pub(in crate::semantic::render::kotlin::emission) operations: Vec<TypeOperationV1>,
}

pub(in crate::semantic::render::kotlin::emission) struct Location<'a> {
    pub(in crate::semantic::render::kotlin::emission) path: &'a str,
    pub(in crate::semantic::render::kotlin::emission) module_suffix: Option<&'a str>,
    pub(in crate::semantic::render::kotlin::emission) plan: &'a TargetPackagePlanV1,
}

impl Index {
    pub(in crate::semantic::render::kotlin::emission) fn new() -> Self {
        Self {
            symbols: Vec::new(),
            operations: Vec::new(),
        }
    }

    pub(in crate::semantic::render::kotlin::emission) fn record(
        &mut self,
        node: &TypeNode,
        nodes: &[TypeNode],
        unit: Option<TypeId>,
        operations: &[Option<Operation>; 6],
        location: Location<'_>,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        let Location {
            path,
            module_suffix,
            plan,
        } = location;
        let type_target = target(node.id, "", path, module_suffix, plan, k)?;
        self.symbol(node.id, SymbolRole::Type, type_target, k)?;
        if shape::owned(&node.shape) {
            let release = unit.ok_or(E::MissingReference)?;
            for (suffix, symbol, role, result, ownership) in [
                (
                    "_clone",
                    SymbolRole::Clone,
                    ValueOperationRoleV1::Clone,
                    node.id,
                    Ownership::Borrow,
                ),
                (
                    "_release",
                    SymbolRole::Release,
                    ValueOperationRoleV1::Release,
                    release,
                    Ownership::Own,
                ),
            ] {
                let emitted = target(node.id, suffix, path, module_suffix, plan, k)?;
                self.symbol(node.id, symbol, k.copy(&emitted)?, k)?;
                self.operation(
                    node.id,
                    emitted,
                    role,
                    None,
                    [(node.id, ownership)].into_iter(),
                    result,
                    TargetContextV1::None,
                    if ownership == Ownership::Own {
                        ReturnOwnership::Value
                    } else {
                        ReturnOwnership::Owned
                    },
                    k,
                )?;
            }
        }
        for op in operations.iter().flatten() {
            let emitted = target(node.id, op.suffix, path, module_suffix, plan, k)?;
            if let Some(role) = op.symbol {
                self.symbol(node.id, role, k.copy(&emitted)?, k)?;
            }
            let mut args = Vec::new();
            for arg in op.args.types() {
                let child = shape::find(nodes, arg, k)?;
                let ownership = if shape::owned(&child.shape) {
                    Ownership::Borrow
                } else {
                    Ownership::Value
                };
                k.admit_items(1)?;
                args.try_reserve(1).map_err(|_| E::Limit)?;
                args.push((arg, ownership));
            }
            let returned = shape::find(nodes, op.result, k)?;
            let return_ownership = if shape::owned(&returned.shape) {
                ReturnOwnership::Owned
            } else {
                ReturnOwnership::Value
            };
            self.operation(
                node.id,
                emitted,
                op.role,
                op.member,
                args.into_iter(),
                op.result,
                if op.store {
                    TargetContextV1::Call
                } else {
                    TargetContextV1::None
                },
                return_ownership,
                k,
            )?;
        }
        for protocol in protocols::selected(nodes, node, k)?.into_iter().flatten() {
            let emitted = target(node.id, protocol.suffix, path, module_suffix, plan, k)?;
            let ownership = if shape::owned(&node.shape) {
                Ownership::Borrow
            } else {
                Ownership::Value
            };
            self.operation(
                node.id,
                emitted,
                protocol.role,
                None,
                [(node.id, ownership), (node.id, ownership)].into_iter(),
                protocol.result,
                TargetContextV1::Call,
                ReturnOwnership::Value,
                k,
            )?;
        }
        Ok(())
    }

    fn symbol(
        &mut self,
        ty: TypeId,
        role: SymbolRole,
        target: EmittedSymbol,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        k.admit_items(1)?;
        self.symbols.try_reserve(1).map_err(|_| E::Limit)?;
        self.symbols.push(TypeSymbol {
            key: SymbolKey {
                ty,
                role,
                member: None,
            },
            target,
        });
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn operation(
        &mut self,
        type_id: TypeId,
        target: EmittedSymbol,
        role: ValueOperationRoleV1,
        member: Option<&str>,
        args: impl ExactSizeIterator<Item = (TypeId, Ownership)>,
        result: TypeId,
        context: TargetContextV1,
        return_ownership: ReturnOwnership,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        k.admit_items(1 + args.len() as u64 * 2)?;
        let mut parameters = Vec::new();
        let mut ownership = Vec::new();
        parameters
            .try_reserve_exact(args.len())
            .map_err(|_| E::Limit)?;
        ownership
            .try_reserve_exact(args.len())
            .map_err(|_| E::Limit)?;
        for (id, own) in args {
            k.unit()?;
            parameters.push(TargetParameterV1 {
                r#type: TargetTypeRefV1::Graph(id),
                ownership: own,
            });
            ownership.push(own);
        }
        self.operations.try_reserve(1).map_err(|_| E::Limit)?;
        self.operations.push(TypeOperationV1 {
            type_id,
            role,
            member: member
                .map(|member| text::string(k, |out, k| out.push(member, k)))
                .transpose()?,
            target,
            signature: ConcreteTargetSignatureV1 {
                context,
                parameters,
                returns: TargetTypeRefV1::Graph(result),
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

pub(in crate::semantic::render::kotlin::emission) fn target(
    id: TypeId,
    suffix: &str,
    path: &str,
    module_suffix: Option<&str>,
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<EmittedSymbol, E> {
    // Decimal TypeId plus the fixed role suffix is injective within the admitted package.
    let name = text::string(k, |out, k| {
        shape::ty(out, id, k)?;
        out.push(suffix, k)
    })?;
    k.ident(&name)?;
    if name.len() > plan.symbol_limit as usize {
        return Err(E::SymbolMismatch);
    }
    let parts = if module_suffix.is_some() { 2 } else { 1 };
    k.admit_items(parts as u64)?;
    let mut module = Vec::new();
    module.try_reserve_exact(parts).map_err(|_| E::Limit)?;
    module.push(k.copy(&plan.package.public_entry)?);
    if let Some(suffix) = module_suffix {
        module.push(text::string(k, |out, k| out.push(suffix, k))?);
    }
    Ok(EmittedSymbol {
        module,
        name,
        artifact: text::string(k, |out, k| out.push(path, k))?,
    })
}
