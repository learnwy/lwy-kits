//! Real registered leaf factories. Every body calls its own scope-resolved port.
use crate::semantic::render::typescript::factory::factory_source::checks::signatures::Signatures;
use crate::semantic::render::typescript::factory::factory_source::{model::*, syntax::rejected};
use crate::semantic::render::typescript::{actual_role::*, role_ir::*, text::*};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::{ByteRange, GeneratedMapping, MappingRole},
    symbol::*,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};
pub(in crate::semantic::render::typescript::factory::factory_source) fn collect<'a, 'f: 'a>(
    input: &FactoryInput<'a, 'f>,
    roles: &[RoleIr<'a>],
    text: TypeScriptDeclarationTextV1,
    type_label: u32,
    hashes: &[super::private_hash::Node<'_, 'f>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ActualFactory<'f>, SourceTypeRenderErrorV1> {
    let request = owner.request();
    let private_hash_calls =
        super::private_hash::retain_calls(input, hashes, &text.marked_spans, owner)?;
    let content = owner.digest(&text.bytes)?;
    let declaration = actual_declaration(
        input.export,
        input.path,
        input.origin,
        GeneratedBodyDeclarationKindV1::FactoryExport,
        0,
        &text.marked_spans,
        owner,
    )?;
    owner.admit_items(input.entries.len() as u64)?;
    let mut entries = Vec::new();
    if entries.try_reserve_exact(input.entries.len()).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    let mut signatures = Signatures::reserve(input.entries, roles.len(), owner)?;
    for (index, (entry, role)) in input.entries.iter().zip(roles).enumerate() {
        owner.unit()?;
        let Ok(index) = u32::try_from(index) else {
            return owner.reject(rejected(E::Limit));
        };
        let Some(registration_label) = index.checked_mul(2).and_then(|n| n.checked_add(2)) else {
            return owner.reject(rejected(E::Limit));
        };
        let implementation = actual_declaration(
            entry.implementation,
            input.path,
            entry.origin,
            GeneratedBodyDeclarationKindV1::Implementation,
            registration_label - 1,
            &text.marked_spans,
            owner,
        )?;
        let registration = span(registration_label, &text.marked_spans, owner)?;
        let (identity, signature, compiler_module, compiler_name) = match entry.basis {
            FactoryEntryBasis::Binding {
                operation,
                compiler,
            } => {
                let actual = actual_role(role, &compiler.target, &compiler.abi, owner)?;
                (
                    ActualFactoryIdentity::Binding {
                        leaf: operation.leaf,
                        key: operation.key,
                        role: BindingRoleKindV1::Call,
                    },
                    signatures.push_binding(actual),
                    &compiler.target.module,
                    &compiler.target.name,
                )
            }
            FactoryEntryBasis::TypeOperation(operation) => {
                let member = owner.with_wire(request, |k| k.copy(&operation.member), rejected)?;
                let actual = crate::semantic::render::typescript::actual_signature::materialize(
                    role, owner,
                )?;
                (
                    ActualFactoryIdentity::TypeOperation {
                        type_id: operation.type_id,
                        role: operation.role,
                        member,
                    },
                    signatures.push_type_operation(actual),
                    &operation.target.module,
                    &operation.target.name,
                )
            }
            FactoryEntryBasis::CodecOperation(operation, identity) => {
                let actual = crate::semantic::render::typescript::actual_signature::materialize(
                    role, owner,
                )?;
                (
                    ActualFactoryIdentity::CodecOperation {
                        type_id: operation.type_id,
                        role: operation.role,
                        identity,
                    },
                    signatures.push_type_operation(actual),
                    &operation.target.module,
                    &operation.target.name,
                )
            }
        };
        let (compiler_symbol, member_path) = owner.with_wire(
            request,
            |k| {
                let mut member_path = Vec::new();
                k.admit_items(2).map_err(|_| E::Limit)?;
                member_path.try_reserve_exact(2).map_err(|_| E::Limit)?;
                member_path.push(copy_text(entry.member, k)?);
                member_path.push(copy_text("compiler", k)?);
                Ok((
                    EmittedSymbol {
                        module: k.copy(compiler_module)?,
                        name: k.copy(compiler_name)?,
                        artifact: k.copy(input.path)?,
                    },
                    member_path,
                ))
            },
            rejected,
        )?;
        let mut private_hash = None;
        for node in hashes {
            owner.unit()?;
            if node.entry != index as usize {
                continue;
            }
            owner.admit_items(node.consumers.len() as u64)?;
            let mut consumers = Vec::new();
            if consumers.try_reserve_exact(node.consumers.len()).is_err() {
                return owner.reject(rejected(E::Limit));
            }
            for consumer in &node.consumers {
                owner.unit()?;
                consumers.push(ActualPrivateHashConsumer {
                    collection: consumer.family.source.id,
                    kind: consumer.kind,
                    attachment: consumer.attachment,
                    span: span(consumer.label, &text.marked_spans, owner)?,
                });
            }
            private_hash = Some(ActualPrivateHash {
                registration: node.registration,
                receiver: node.receiver,
                issuer: node.issuer,
                contribution: node.contribution,
                registration_span: registration.clone(),
                consumers,
            });
        }
        let mut codec_calls = Vec::new();
        let calls = text
            .codec_calls
            .iter()
            .filter(|call| call.entry == Some(index))
            .count();
        owner.admit_items(calls as u64)?;
        codec_calls
            .try_reserve_exact(calls)
            .map_err(|_| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
        for call in &text.codec_calls {
            owner.unit()?;
            if call.entry != Some(index) {
                continue;
            }
            codec_calls.push(crate::semantic::target_resource::CodecRuntimeCallSiteV1 {
                export: call.export,
                artifact: owner.with_wire(request, |k| copy_text(input.path, k), rejected)?,
                span: ByteRange {
                    start: call.span.start,
                    end: call.span.end,
                },
            });
        }
        entries.push(ActualFactoryEntry {
            identity,
            signature,
            compiler_symbol,
            compiler_span: registration,
            implementation,
            member_path,
            adapters: entry.adapters,
            private_hash,
            codec_calls,
        });
    }
    let file = owner.with_wire(
        request,
        |k| {
            let origin_count = input
                .entries
                .len()
                .checked_add(input.families.types.len())
                .and_then(|count| count.checked_add(1))
                .ok_or(E::Limit)?;
            let mut origins = Vec::new();
            k.admit_items(origin_count as u64).map_err(|_| E::Limit)?;
            origins
                .try_reserve_exact(origin_count)
                .map_err(|_| E::Limit)?;
            origins.push(input.origin);
            for entry in input.entries {
                k.unit()?;
                let mut seen = false;
                for old in &origins {
                    k.unit()?;
                    seen |= *old == entry.origin;
                }
                if !seen {
                    origins.push(entry.origin);
                }
            }
            for ty in input.families.types {
                k.unit()?;
                let mut seen = false;
                for old in &origins {
                    k.unit()?;
                    seen |= *old == ty.source.origin;
                }
                if !seen {
                    origins.push(ty.source.origin);
                }
            }
            Ok(ArtifactFile {
                path: k.copy(input.path)?,
                kind: ArtifactKind::TargetSource,
                bytes: text.bytes,
                content,
                media_type: copy_text("text/typescript", k)?,
                origin_ids: origins,
            })
        },
        rejected,
    )?;
    owner.admit_items(input.families.types.len() as u64)?;
    let mut native_spans = Vec::new();
    if native_spans
        .try_reserve_exact(input.families.types.len())
        .is_err()
    {
        return owner.reject(rejected(E::Limit));
    }
    for (index, _) in input
        .families
        .types
        .iter()
        .enumerate()
        .filter(|_| input.shared_types.is_none())
    {
        owner.unit()?;
        let Some(label) = u32::try_from(index)
            .ok()
            .and_then(|index| type_label.checked_add(index))
        else {
            return owner.reject(rejected(E::Limit));
        };
        native_spans.push(span(label, &text.marked_spans, owner)?);
    }
    #[cfg(test)]
    let mut symbols = Vec::new();
    let bindings = owner.with_wire(
        request,
        |k| {
            let count = input.families.types.len();
            #[cfg(test)]
            k.admit_items(count as u64).map_err(|_| E::Limit)?;
            k.admit_items(count as u64).map_err(|_| E::Limit)?;
            let mut bindings = Vec::new();
            #[cfg(test)]
            symbols.try_reserve_exact(count).map_err(|_| E::Limit)?;
            bindings.try_reserve_exact(count).map_err(|_| E::Limit)?;
            for (ty, span) in input.families.types.iter().zip(&native_spans) {
                k.unit()?;
                let target = EmittedSymbol {
                    module: k.copy(&input.export.module)?,
                    name: copy_text(ty.name, k)?,
                    artifact: k.copy(input.path)?,
                };
                #[cfg(test)]
                symbols.push(TypeSymbol {
                    key: SymbolKey {
                        ty: ty.source.id,
                        role: SymbolRole::Type,
                        member: None,
                    },
                    target: k.copy(&target)?,
                });
                bindings.push(crate::semantic::target_resource::SymbolBindingV1 {
                    target,
                    declaration_start: span.start,
                    declaration_end: span.end,
                    origin: ty.source.origin,
                    helpers: vec![],
                });
            }
            Ok(bindings)
        },
        rejected,
    )?;
    let mappings = owner.with_wire(
        request,
        |k| {
            let count = entries
                .len()
                .checked_mul(2)
                .and_then(|n| n.checked_add(2))
                .and_then(|n| n.checked_add(input.families.types.len()))
                .ok_or(E::Limit)?;
            k.admit_items(count as u64).map_err(|_| E::Limit)?;
            let mut maps = Vec::new();
            maps.try_reserve_exact(count).map_err(|_| E::Limit)?;
            let mut add =
                |span: &ByteRange,
                 origin: OriginId,
                 role: MappingRole,
                 k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>|
                 -> Result<(), E> {
                    k.unit()?;
                    if span.start == span.end {
                        return Ok(());
                    }
                    let mut origins = Vec::new();
                    k.admit_items(1).map_err(|_| E::Limit)?;
                    origins.try_reserve_exact(1).map_err(|_| E::Limit)?;
                    origins.push(origin);
                    maps.push(GeneratedMapping {
                        artifact: k.copy(&file.path)?,
                        artifact_content: k.copy(&file.content)?,
                        generated: k.copy(span)?,
                        origins,
                        role,
                    });
                    Ok(())
                };
            add(
                &ByteRange {
                    start: 0,
                    end: declaration.span.start,
                },
                input.origin,
                MappingRole::GeneratedGlue,
                k,
            )?;
            add(&declaration.span, input.origin, MappingRole::Declaration, k)?;
            for (ty, span) in input.families.types.iter().zip(&native_spans) {
                add(span, ty.source.origin, MappingRole::Declaration, k)?;
            }
            for entry in &entries {
                add(
                    &entry.implementation.span,
                    entry.implementation.origin,
                    MappingRole::Declaration,
                    k,
                )?;
                add(
                    &entry.compiler_span,
                    entry.implementation.origin,
                    MappingRole::GeneratedGlue,
                    k,
                )?;
            }
            Ok(maps)
        },
        rejected,
    )?;
    owner.poll()?;
    let registration_contract =
        owner.with_wire(request, |k| k.copy(input.registration_contract), rejected)?;
    if text.codec_imports.len() > 1 {
        return owner.reject(rejected(E::DuplicateKey));
    }
    let codec_import = text.codec_imports.first().map(|span| ByteRange {
        start: span.start,
        end: span.end,
    });
    Ok(ActualFactory {
        codec_import,
        private_hash_calls,
        file,
        declaration,
        entries,
        signatures,
        mappings,
        #[cfg(test)]
        symbols,
        bindings,
        registration_contract,
    })
}
mod declarations;
pub(in crate::semantic::render::typescript::factory::factory_source) use declarations::{
    actual_declaration, span,
};
mod text;
pub(in crate::semantic::render::typescript::factory::factory_source) use text::copy_text;
