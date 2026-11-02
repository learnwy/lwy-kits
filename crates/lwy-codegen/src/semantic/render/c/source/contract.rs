//! Closed structural checks. Source facts remain the producer's responsibility.
use super::{metadata::c_source_key_inventory, model::*, search};
use crate::semantic::native_declarations::admission::{
    mapped, same, unit, validate_digest, wire_rejection,
};
use crate::semantic::{
    graph::*, native_declarations::*, request::*, symbol::EmittedSymbol,
    target_resource::SourceTargetWorkV1,
};
use CNativeDeclarationErrorV1 as E;
pub(super) fn symbol(
    s: &EmittedSymbol,
    header: &str,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), E> {
    same(
        w,
        s.artifact.as_bytes(),
        header.as_bytes(),
        E::SourceAssociationMismatch,
    )?;
    if s.name.len() > 31 || s.name.is_empty() {
        return Err(E::SourceAssociationMismatch);
    }
    for (i, b) in s.name.bytes().enumerate() {
        unit(w)?;
        if !(b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit())) {
            return Err(E::SourceAssociationMismatch);
        }
    }
    Ok(())
}
fn key(
    d: &CSourceDeclarations,
    key: CSourceSymbolKey,
    kind: CSourceKeyCategoryV1,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), E> {
    unit(w)?;
    if key.category != kind || key.id == 0 {
        return Err(E::SourceAssociationMismatch);
    }
    for row in &d.keys {
        unit(w)?;
        if row.key == key {
            return Ok(());
        }
    }
    Err(E::MissingDeclaration)
}
pub(super) fn selection(
    o: &CSourceRenderOptions<'_, '_, '_>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), E> {
    o.helpers.native.check(o.helpers.requirements, w)?;
    let request = w.request();
    let equal = w
        .with_wire(
            request,
            |k| k.equal(&o.c.abi, &o.helpers.native.expected().original.build.abi),
            wire_rejection,
        )
        .map_err(mapped)?;
    if !equal {
        return Err(E::ProfileMismatch);
    }
    Ok(())
}
pub(super) fn validate(
    d: &CSourceDeclarations,
    o: &CSourceRenderOptions<'_, '_, '_>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), E> {
    selection(o, w)?;
    let request = w.request();
    if request.dialect != Dialect::C || d.schema != "lwy.c.source-declarations.v1" {
        return Err(E::UnknownSchema);
    }
    for needed in [
        NativeTypeId::lwy_value,
        NativeTypeId::lwy_value_type,
        NativeTypeId::lwy_value_work_schema_v1,
        NativeTypeId::lwy_value_link_schema,
        NativeTypeId::lwy_call_key,
        NativeTypeId::lwy_call_context,
    ] {
        o.helpers
            .native
            .type_declaration(needed, o.helpers.requirements, w)?;
    }
    validate_digest(&d.input_identity.0, w)?;
    same(
        w,
        d.input_identity.0.as_bytes(),
        o.helpers.requirements.input_identity.0.as_bytes(),
        E::SourceAssociationMismatch,
    )?;
    let agree = w
        .with_wire(
            request,
            |k| {
                Ok::<_, crate::semantic::target_resource::TargetResourceReadErrorV1>(
                    k.equal(&d.origins, &request.origins)?
                        && k.equal(&o.c.abi, &o.helpers.native.expected().original.build.abi)?,
                )
            },
            wire_rejection,
        )
        .map_err(mapped)?;
    if !agree {
        return Err(E::SourceAssociationMismatch);
    }
    let inventory = c_source_key_inventory(d, w)?;
    same(
        w,
        inventory.0.as_bytes(),
        o.helpers.requirements.key_inventory.0.as_bytes(),
        E::SourceAssociationMismatch,
    )?;
    let mut prev = None;
    for row in &d.keys {
        unit(w)?;
        if row.key.id == 0 || row.native_revision == 0 || row.owner.major == 0 {
            return Err(E::Malformed);
        }
        validate_digest(&row.owner.content.0, w)?;
        if prev.is_some_and(|p| p >= row.key) {
            return Err(E::Duplicate);
        }
        prev = Some(row.key);
        let mut origin = false;
        for r in &request.origins.entries {
            unit(w)?;
            origin |= r.id == row.origin;
        }
        if !origin {
            return Err(E::SourceAssociationMismatch);
        }
        for t in &row.type_arguments {
            node(*t, w)?;
        }
        if let Some(parent) = row.parent {
            key(d, parent, parent.category, w)?;
            if parent == row.key {
                return Err(E::SourceAssociationMismatch);
            }
        }
    }
    for (i, row) in d.keys.iter().enumerate() {
        for other in &d.keys[..i] {
            unit(w)?;
            if other.key.id == row.key.id {
                return Err(E::Duplicate);
            }
        }
    }
    if d.types.len() != request.graph.nodes.len() {
        return Err(E::MissingDeclaration);
    }
    let mut ids = Vec::new();
    for ty in &d.types {
        unit(w)?;
        key(d, ty.shape, CSourceKeyCategoryV1::Shape, w)?;
        if ty.value_id == 0 || ty.revision == 0 {
            return Err(E::Duplicate);
        }
        for prior in &ids {
            unit(w)?;
            if *prior == ty.ty {
                return Err(E::Duplicate);
            }
        }
        ids.push(ty.ty);
        for other in &d.types {
            unit(w)?;
            if other.ty != ty.ty && (other.shape == ty.shape || other.value_id == ty.value_id) {
                return Err(E::Duplicate);
            }
        }
        let n = node(ty.ty, w)?;
        match &n.shape {
            TypeShape::Scalar(ScalarKind::Bool | ScalarKind::String) => {
                if ty.signature.is_some() || !ty.widen_to.is_empty() {
                    return Err(E::SourceAssociationMismatch);
                }
                if matches!(n.shape, TypeShape::Scalar(ScalarKind::String)) {
                    o.helpers.native.function(
                        FunctionId::lwy_text_string_leaf_work_port_v1,
                        o.helpers.requirements,
                        w,
                    )?;
                }
            }
            TypeShape::Callable(call) => {
                if call.mode != CallMode::Sync
                    || !call.effects.is_empty()
                    || call.return_ownership != ReturnOwnership::Value
                    || search::find(&call.parameters, w, |p, w| {
                        Ok(!search::scalar(p.ownership, Ownership::Value, w)?)
                    })?
                    .is_some()
                {
                    return Err(E::UnsupportedSelection);
                }
                key(
                    d,
                    ty.signature.ok_or(E::MissingDeclaration)?,
                    CSourceKeyCategoryV1::Signature,
                    w,
                )?;
                for target in &ty.widen_to {
                    unit(w)?;
                    let target = node(*target, w)?;
                    let equal = w
                        .with_wire(
                            request,
                            |k| k.equal(&target.shape, &n.shape),
                            wire_rejection,
                        )
                        .map_err(mapped)?;
                    if !equal {
                        return Err(E::SourceAssociationMismatch);
                    }
                }
            }
            _ => return Err(E::UnsupportedSelection),
        }
    }
    for frame in &d.frames {
        key(d, frame.code, CSourceKeyCategoryV1::Code, w)?;
        key(d, frame.signature, CSourceKeyCategoryV1::Signature, w)?;
        key(d, frame.frame_layout, CSourceKeyCategoryV1::FrameLayout, w)?;
        key(
            d,
            frame.charge_schedule,
            CSourceKeyCategoryV1::ChargeSchedule,
            w,
        )?;
        key(d, frame.entry, CSourceKeyCategoryV1::Code, w)?;
        key(d, frame.resume, CSourceKeyCategoryV1::Code, w)?;
        if frame.entry == frame.resume || frame.fields.is_empty() {
            return Err(E::SourceAssociationMismatch);
        }
        let mut signature = false;
        for t in &d.types {
            unit(w)?;
            signature |= t.signature == Some(frame.signature);
        }
        if !signature {
            return Err(E::MissingDeclaration);
        }
        for t in &frame.captures {
            node(*t, w)?;
        }
        for local in &frame.locals {
            key(d, *local, CSourceKeyCategoryV1::Shape, w)?;
        }
        let mut previous = 0;
        for field in &frame.fields {
            unit(w)?;
            if field.id <= previous || field.length == 0 {
                return Err(E::Malformed);
            }
            previous = field.id;
        }
    }
    for (i, frame) in d.frames.iter().enumerate() {
        for previous in &d.frames[..i] {
            unit(w)?;
            if previous.code == frame.code
                || previous.frame_layout == frame.frame_layout
                || [previous.entry, previous.resume].contains(&frame.entry)
                || [previous.entry, previous.resume].contains(&frame.resume)
            {
                return Err(E::Duplicate);
            }
        }
    }
    for use_site in &o.helpers.requirements.uses {
        unit(w)?;
        if let CNativeUseSiteV1::SourceOperation { code, operation } = &use_site.site {
            key(d, *code, CSourceKeyCategoryV1::Code, w)?;
            key(d, *operation, CSourceKeyCategoryV1::Operation, w)?;
        }
    }
    o.helpers
        .native
        .callback(CallbackId::Resume, o.helpers.requirements, w)?;
    w.poll().map_err(mapped)
}
pub(super) fn node<'r>(id: TypeId, w: &mut SourceTargetWorkV1<'r, '_>) -> Result<&'r TypeNode, E> {
    let request = w.request();
    for n in &request.graph.nodes {
        unit(w)?;
        if n.id == id {
            return Ok(n);
        }
    }
    Err(E::MissingDeclaration)
}
