//! Distinct ordinary handles and explicit nested affine envelope layouts.
use crate::semantic::render::c::{context::*, emission::emit::Emitter};
use crate::semantic::{graph::*, symbol::SymbolRole, validate::*};
use std::collections::{BTreeMap, BTreeSet};
impl Emitter<'_, '_> {
    pub(in crate::semantic::render::c) fn declarations(&mut self) -> Result<(), RenderRejected> {
        let mut names = BTreeMap::new();
        for node in &self.valid.request().graph.nodes {
            self.ledger.charge(1)?;
            let name = self.symbol(node.id, SymbolRole::Type, None, "value")?;
            self.decl(format_args!(
                "typedef struct {name} {name};\ntypedef {name} {};\n",
                self.type_name(node.id)
            ))?;
            names.insert(node.id, name);
        }
        let mut complete = BTreeSet::new();
        for node in &self.valid.request().graph.nodes {
            let layout = match &node.shape {
                TypeShape::Task { .. }
                | TypeShape::RuntimeToken {
                    kind: RuntimeTokenKind::Scope,
                    ..
                } => "lwy_runtime_id id",
                TypeShape::Resource(_) | TypeShape::Stream { .. } => "lwy_runtime_resource guard",
                TypeShape::RuntimeToken { .. } => return Err(missing()),
                _ if self.layouts.affine.contains(&node.id) => continue,
                _ => "lwy_value handle",
            };
            self.decl(format_args!(
                "struct {} {{ {layout}; }};\n",
                names[&node.id]
            ))?;
            complete.insert(node.id);
        }
        while complete.len() < names.len() {
            let before = complete.len();
            for node in &self.valid.request().graph.nodes {
                self.ledger.charge(1)?;
                if complete.contains(&node.id) {
                    continue;
                }
                let (success, error) = match node.shape {
                    TypeShape::Option(t) => (t, None),
                    TypeShape::Result { ok, error } => (ok, Some(error)),
                    TypeShape::Outcome { success, error } => (success, Some(error)),
                    _ => return Err(missing()),
                };
                if error.is_some_and(|e| self.layouts.affine.contains(&e)) {
                    return Err(failure(
                        RenderRejectCode::GraphInvalid,
                        ValidationIssue::Kind,
                    ));
                }
                if !complete.contains(&success) {
                    continue;
                }
                let child = self.type_name(success);
                self.decl(format_args!("/* Source tags: Option none/some=0/1; Result ok/err=0/1; Outcome success/failure/denied/cancelled/deadline/unavailable=0..5. Move-only; LOWER owns guarded slot transfer. */\nstruct {} {{ uint32_t tag; union {{ {child} success; lwy_value error; }} payload; }};\n",names[&node.id]))?;
                complete.insert(node.id);
            }
            if complete.len() == before {
                return Err(missing());
            }
        }
        Ok(())
    }
}
