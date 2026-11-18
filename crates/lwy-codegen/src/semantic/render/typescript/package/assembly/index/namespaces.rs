//! A flat traversal emits nested module objects without recursive Rust owners.
use super::super::super::super::tokens::Tokens;
use super::{Module, rejected, reserve};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
};

enum Event {
    Node(usize, usize),
    Property(usize, usize, bool),
    Close,
}
fn prefix(
    a: &Module<'_>,
    b: &Module<'_>,
    depth: usize,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    if a.parts.len() < depth || b.parts.len() < depth {
        return Ok(false);
    }
    for (a, b) in a.parts[..depth].iter().zip(&b.parts[..depth]) {
        if !owner.compare_bytes(a.as_bytes(), b.as_bytes())?.is_eq() {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(super) fn emit<'a>(
    modules: &'a [Module<'a>],
    body: crate::semantic::render::typescript::package::core::body::Body<'_, '_>,
    tokens: &mut Tokens<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for (index, module) in modules.iter().enumerate() {
        owner.unit()?;
        let Some(root) = module.parts.first() else {
            return owner.reject(rejected(E::SymbolMismatch));
        };
        let mut earlier = false;
        for previous in &modules[..index] {
            owner.unit()?;
            earlier |= prefix(previous, module, 1, owner)?;
        }
        if earlier {
            continue;
        }
        for reserved in [
            "lwyTypes",
            "createLwyTypes",
            "LwyTypeOwners",
            "LwyTypeProfile",
            "LwyRepresentations",
        ] {
            if owner
                .compare_bytes(root.as_bytes(), reserved.as_bytes())?
                .is_eq()
            {
                return owner.reject(rejected(E::SymbolMismatch));
            }
        }
        let mut leaf = module.parts.len() == 1;
        for candidate in modules {
            owner.unit()?;
            if prefix(candidate, module, 1, owner)? && candidate.parts.len() != 1 {
                leaf = false;
            }
        }
        if leaf {
            tokens.syntax("export * as ", owner)?;
            tokens.identifier(root, owner)?;
            tokens.syntax(" from ", owner)?;
            tokens.string(&module.import, owner)?;
            tokens.syntax(";\n", owner)?;
        } else {
            // This declaration would shadow the immutable namespace constructor
            // used in its own initializer; preserve a precise name rejection.
            if owner.compare_bytes(root.as_bytes(), b"Object")?.is_eq() {
                return owner.reject(rejected(E::SymbolMismatch));
            }
            for imported in modules {
                if owner
                    .compare_bytes(root.as_bytes(), imported.local.as_bytes())?
                    .is_eq()
                {
                    return owner.reject(rejected(E::SymbolMismatch));
                }
            }
            tokens.syntax("export const ", owner)?;
            tokens.identifier(root, owner)?;
            tokens.syntax("=", owner)?;
            node(index, modules, body, tokens, owner)?;
            tokens.syntax(";\n", owner)?;
        }
    }
    Ok(())
}
fn node<'a>(
    root: usize,
    modules: &'a [Module<'a>],
    body: crate::semantic::render::typescript::package::core::body::Body<'_, '_>,
    tokens: &mut Tokens<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let mut count = 1usize;
    for module in modules {
        owner.unit()?;
        count = count
            .checked_add(
                module
                    .parts
                    .len()
                    .checked_mul(2)
                    .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?,
            )
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
    }
    let mut pending = reserve(count, owner)?;
    pending.push(Event::Node(root, 1));
    while let Some(event) = pending.pop() {
        owner.unit()?;
        match event {
            Event::Close => tokens.syntax("})", owner)?,
            Event::Property(index, depth, comma) => {
                if comma {
                    tokens.syntax(",", owner)?;
                }
                tokens.string(&modules[index].parts[depth - 1], owner)?;
                tokens.syntax(":", owner)?;
                pending.push(Event::Node(index, depth));
            }
            Event::Node(index, depth) => {
                tokens.syntax("Object.freeze({", owner)?;
                let mut base = None;
                let mut children = reserve(modules.len(), owner)?;
                for (position, candidate) in modules.iter().enumerate() {
                    owner.unit()?;
                    if !prefix(candidate, &modules[index], depth, owner)? {
                        continue;
                    }
                    if candidate.parts.len() == depth {
                        base = Some(position);
                        continue;
                    }
                    let mut seen = false;
                    for previous in &children {
                        owner.unit()?;
                        seen |= prefix(&modules[*previous], candidate, depth + 1, owner)?;
                    }
                    if !seen {
                        children.push(position);
                    }
                }
                if let Some(base) = base {
                    tokens.syntax("...", owner)?;
                    tokens.identifier(&modules[base].local, owner)?;
                }
                if let Some(base) = base {
                    for factory in body.factories() {
                        let mut same = factory.export.module.len() == depth;
                        if same {
                            for (a, b) in factory.export.module.iter().zip(modules[base].parts) {
                                same &= owner.compare_bytes(a.as_bytes(), b.as_bytes())?.is_eq();
                            }
                        }
                        if !same {
                            continue;
                        }
                        for child in &children {
                            if owner
                                .compare_bytes(
                                    factory.export.name.as_bytes(),
                                    modules[*child].parts[depth].as_bytes(),
                                )?
                                .is_eq()
                            {
                                return owner.reject(rejected(E::SymbolMismatch));
                            }
                        }
                    }
                }
                pending.push(Event::Close);
                for (position, child) in children.into_iter().enumerate().rev() {
                    pending.push(Event::Property(
                        child,
                        depth + 1,
                        base.is_some() || position != 0,
                    ));
                }
            }
        }
    }
    Ok(())
}
