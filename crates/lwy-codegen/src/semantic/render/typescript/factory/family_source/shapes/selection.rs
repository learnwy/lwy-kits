//! Generated selection calls genuine public binder families in dependency order.
use crate::semantic::render::typescript::{
    native_types::*, representation::*, text::TypeScriptTokenV1 as T, tokens::Tokens,
};
use crate::semantic::{
    graph::*, render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};

use crate::semantic::render::typescript::family_source::syntax::*;
fn fields<'a>(
    tokens: &mut Tokens<'a>,
    fields: &[RenderedField],
    earlier: &'a [NativeType<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("[", owner)?;
    for (index, field) in fields.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        if field.optional {
            temporary(tokens, index, owner)?;
            tokens.syntax(".value.representation", owner)?;
        } else {
            representation(tokens, field.ty, earlier, owner)?;
        }
    }
    tokens.syntax("]", owner)
}

pub(in crate::semantic::render::typescript) fn select<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    earlier: &'a [NativeType<'a>],
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    match &ty.source.storage {
        StorageIr::Scalar(storage) => {
            return crate::semantic::render::typescript::family_source::scalar::select(
                tokens, ty.name, storage, ports, owner,
            );
        }
        StorageIr::Root(RootPayload::Record {
            fields: members, ..
        }) => {
            tokens.syntax("(()=>{", owner)?;
            for (index, field) in members.iter().enumerate() {
                owner.unit()?;
                if !field.optional {
                    continue;
                }
                tokens.syntax("const ", owner)?;
                temporary(tokens, index, owner)?;
                tokens.syntax("=binder.absence({type:profile.optionalFields[", owner)?;
                tokens.string(ty.name, owner)?;
                tokens.syntax("][", owner)?;
                tokens.string(&field.name, owner)?;
                tokens.syntax("],kind:\"presence\",element:", owner)?;
                representation(tokens, field.ty, earlier, owner)?;
                tokens.syntax("});if(", owner)?;
                temporary(tokens, index, owner)?;
                tokens.syntax(".kind===\"err\")return ", owner)?;
                temporary(tokens, index, owner)?;
                tokens.syntax(";", owner)?;
            }
            tokens.syntax("return binder.record<", owner)?;
            tokens.identifier(ty.name, owner)?;
            tokens.syntax(",", owner)?;
            field_types(tokens, members, earlier, ports, owner)?;
            tokens.syntax(">({type:", owner)?;
            profile_type(tokens, ty, owner)?;
            tokens.syntax(",names:[", owner)?;
            for (index, field) in members.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.syntax(",", owner)?;
                }
                tokens.string(&field.name, owner)?;
            }
            tokens.syntax("],fields:", owner)?;
            fields(tokens, members, earlier, owner)?;
            tokens.syntax(",wrapper:", owner)?;
            tokens.identifier(ty.wrapper, owner)?;
            return tokens.syntax("});})()", owner);
        }
        StorageIr::Root(RootPayload::Tuple(children)) => {
            tokens.syntax("binder.tuple<", owner)?;
            tuple(tokens, children, earlier, owner)?;
            tokens.syntax(">({type:", owner)?;
            profile_type(tokens, ty, owner)?;
            // Tuple names belong to the original Store schema; the profile supplies
            // them separately rather than inventing spelling from graph indices.
            tokens.syntax(",names:profile.tupleNames[", owner)?;
            tokens.string(ty.name, owner)?;
            tokens.syntax("],fields:[", owner)?;
            for (index, id) in children.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.syntax(",", owner)?;
                }
                representation(tokens, *id, earlier, owner)?;
            }
            tokens.syntax("]}", owner)?;
        }
        StorageIr::Root(RootPayload::Newtype { underlying, .. }) => {
            tokens.syntax("binder.newtype<", owner)?;
            tokens.identifier(ty.name, owner)?;
            tokens.syntax(",", owner)?;
            child(tokens, *underlying, earlier, owner)?;
            tokens.syntax(">({type:", owner)?;
            profile_type(tokens, ty, owner)?;
            tokens.syntax(",underlying:", owner)?;
            representation(tokens, *underlying, earlier, owner)?;
            tokens.syntax(",wrapper:", owner)?;
            tokens.identifier(ty.wrapper, owner)?;
            tokens.syntax("}", owner)?;
        }
        StorageIr::Root(RootPayload::List(element) | RootPayload::Set(element)) => {
            tokens.syntax(
                if matches!(&ty.source.storage, StorageIr::Root(RootPayload::List(_))) {
                    "binder.list({type:"
                } else {
                    "binder.set({type:"
                },
                owner,
            )?;
            profile_type(tokens, ty, owner)?;
            tokens.syntax(".type,maximum:", owner)?;
            profile_type(tokens, ty, owner)?;
            tokens.syntax(".maximum,element:", owner)?;
            representation(tokens, *element, earlier, owner)?;
            if matches!(&ty.source.storage, StorageIr::Root(RootPayload::Set(_))) {
                tokens.syntax(",hashKey:", owner)?;
                profile_type(tokens, ty, owner)?;
                tokens.syntax(".key", owner)?;
            }
            tokens.syntax("}", owner)?;
        }
        StorageIr::Root(RootPayload::Map { key, value }) => {
            tokens.syntax("binder.map({type:", owner)?;
            profile_type(tokens, ty, owner)?;
            tokens.syntax(".type,maximum:", owner)?;
            profile_type(tokens, ty, owner)?;
            tokens.syntax(".maximum,key:", owner)?;
            representation(tokens, *key, earlier, owner)?;
            tokens.syntax(",value:", owner)?;
            representation(tokens, *value, earlier, owner)?;
            tokens.syntax(",hashKey:", owner)?;
            profile_type(tokens, ty, owner)?;
            tokens.syntax(".key}", owner)?;
        }
        StorageIr::Root(RootPayload::Array { element, length }) => {
            tokens.syntax("binder.array({type:", owner)?;
            profile_type(tokens, ty, owner)?;
            tokens.syntax(",length:", owner)?;
            tokens.push(T::Unsigned(*length), owner)?;
            tokens.syntax("n,element:", owner)?;
            representation(tokens, *element, earlier, owner)?;
            tokens.syntax("}", owner)?;
        }
        StorageIr::Root(RootPayload::Enum { .. } | RootPayload::Union { .. }) => {
            return super::sums::select(tokens, ty, earlier, ports, owner);
        }
        // Codec families require the checked, independently supplied selection input.
        // They are selected in the second canonical phase, after base owners exist.
        StorageIr::Codec { .. } => return owner.reject(mismatch()),
        StorageIr::Range { integer } => {
            let integer = find(*integer, earlier, owner)?;
            let StorageIr::Scalar(storage) = &integer.source.storage else {
                return owner.reject(mismatch());
            };
            let Some(kind) = integer_kind(storage) else {
                return owner.reject(mismatch());
            };
            tokens.syntax("binder.range({type:", owner)?;
            source_type(tokens, ty, owner)?;
            tokens.syntax(",kind:", owner)?;
            tokens.string(kind, owner)?;
            tokens.syntax("}", owner)?;
        }
        StorageIr::Root(RootPayload::Sum(sum)) => {
            let (value, kind) = match sum {
                SumStorage::Option { value } => (*value, "option"),
                SumStorage::Nullable { value } => (*value, "nullable"),
                SumStorage::Presence { value } => (*value, "presence"),
                SumStorage::Result { value, error } => {
                    tokens.syntax("binder.result({type:", owner)?;
                    profile_type(tokens, ty, owner)?;
                    tokens.syntax(",success:", owner)?;
                    representation(tokens, *value, earlier, owner)?;
                    tokens.syntax(",failure:", owner)?;
                    representation(tokens, *error, earlier, owner)?;
                    return tokens.syntax("})", owner);
                }
                SumStorage::Outcome { value, error } => {
                    return super::outcome::select(tokens, ty, *value, *error, earlier, owner);
                }
            };
            tokens.syntax("binder.absence({type:", owner)?;
            profile_type(tokens, ty, owner)?;
            tokens.syntax(",kind:", owner)?;
            tokens.string(kind, owner)?;
            tokens.syntax(",element:", owner)?;
            representation(tokens, value, earlier, owner)?;
            tokens.syntax("}", owner)?;
        }
        _ => return owner.reject(mismatch()),
    }
    tokens.syntax(")", owner)
}
