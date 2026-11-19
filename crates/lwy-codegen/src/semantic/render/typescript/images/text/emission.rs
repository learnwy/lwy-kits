//! Flat borrowed syntax IR avoids recursive disposal and unmetered text copies.
use super::{
    encoding::{error, token_bytes},
    model::*,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    validate::{RenderRejectCode, ValidationIssue},
};
/// Size, allocate and emit flat typed IR without creating a replacement work meter.
///
/// Both passes charge actual visits/bytes. The output retains no input or probe.
/// Callers must complete type/resource/binding admission before publishing it.
pub(in crate::semantic::render::typescript) fn emit_typescript_declaration_text_with_work_v1<'r>(
    declarations: &[TypeScriptDeclarationV1<'_>],
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<TypeScriptDeclarationTextV1, SourceTypeRenderErrorV1> {
    owner.poll()?;
    let mut size = 0u64;
    let mut markers = 0usize;
    let mut call_count = 0usize;
    let mut import_count = 0usize;
    for declaration in declarations {
        owner.unit()?;
        if declaration.tokens.is_empty() {
            return owner.reject(error(
                RenderRejectCode::ContractMismatch,
                ValidationIssue::Symbol,
            ));
        }
        for token in declaration.tokens {
            if matches!(token, TypeScriptTokenV1::CodecImport { .. }) {
                import_count = import_count.checked_add(1).ok_or_else(|| {
                    SourceTypeRenderErrorV1::Rejected(error(
                        RenderRejectCode::Limit,
                        ValidationIssue::Limits,
                    ))
                })?;
            }
            if matches!(token, TypeScriptTokenV1::CodecCall { .. }) {
                call_count = call_count.checked_add(1).ok_or_else(|| {
                    SourceTypeRenderErrorV1::Rejected(error(
                        RenderRejectCode::Limit,
                        ValidationIssue::Limits,
                    ))
                })?;
            }
            if matches!(token, TypeScriptTokenV1::SpanStart { .. }) {
                let Some(next) = markers.checked_add(1) else {
                    return owner.reject(error(RenderRejectCode::Limit, ValidationIssue::Limits));
                };
                markers = next;
            }
            token_bytes(*token, owner, &mut |bytes, work| {
                for _ in bytes {
                    work.unit()?;
                    let Some(next) = size.checked_add(1) else {
                        return work
                            .reject(error(RenderRejectCode::Limit, ValidationIssue::Limits));
                    };
                    size = next;
                    if size > work.request().limits.artifact_bytes {
                        return work
                            .reject(error(RenderRejectCode::Limit, ValidationIssue::Limits));
                    }
                }
                Ok(())
            })?;
        }
    }
    #[cfg(test)]
    let mut spans = {
        owner.admit_items(declarations.len() as u64)?;
        let mut spans = Vec::new();
        if spans.try_reserve_exact(declarations.len()).is_err() {
            return owner.reject(error(RenderRejectCode::Limit, ValidationIssue::Limits));
        }
        spans
    };
    let mut buffer = owner.buffer(size)?;
    owner.admit_items(markers as u64)?;
    owner.admit_items(markers as u64)?;
    let mut pending = Vec::new();
    let mut marked_spans: Vec<TypeScriptMarkedSpanV1> = Vec::new();
    if pending.try_reserve_exact(markers).is_err()
        || marked_spans.try_reserve_exact(markers).is_err()
    {
        return owner.reject(error(RenderRejectCode::Limit, ValidationIssue::Limits));
    }
    if call_count != 0 {
        owner.admit_items(call_count as u64)?;
    }
    let mut codec_calls = Vec::new();
    if codec_calls.try_reserve_exact(call_count).is_err() {
        return owner.reject(error(RenderRejectCode::Limit, ValidationIssue::Limits));
    }
    if import_count != 0 {
        owner.admit_items(import_count as u64)?;
    }
    let mut codec_imports = Vec::new();
    if codec_imports.try_reserve_exact(import_count).is_err() {
        return owner.reject(error(RenderRejectCode::Limit, ValidationIssue::Limits));
    }
    let mut position = 0u64;
    for declaration in declarations {
        owner.unit()?;
        #[cfg(test)]
        let start = position;
        for token in declaration.tokens {
            match *token {
                TypeScriptTokenV1::SpanStart { label, origin } => {
                    owner.unit()?;
                    for (old, _, _) in &pending {
                        owner.unit()?;
                        if *old == label {
                            return owner.reject(error(
                                RenderRejectCode::ContractMismatch,
                                ValidationIssue::Symbol,
                            ));
                        }
                    }
                    for old in &marked_spans {
                        owner.unit()?;
                        if old.label == label {
                            return owner.reject(error(
                                RenderRejectCode::ContractMismatch,
                                ValidationIssue::Symbol,
                            ));
                        }
                    }
                    pending.push((label, position, origin));
                    continue;
                }
                TypeScriptTokenV1::SpanEnd(label) => {
                    owner.unit()?;
                    let Some((opened, start, origin)) = pending.pop() else {
                        return owner.reject(error(
                            RenderRejectCode::ContractMismatch,
                            ValidationIssue::Symbol,
                        ));
                    };
                    if opened != label || start == position {
                        return owner.reject(error(
                            RenderRejectCode::ContractMismatch,
                            ValidationIssue::Symbol,
                        ));
                    }
                    marked_spans.push(TypeScriptMarkedSpanV1 {
                        label,
                        span: TypeScriptDeclarationSpanV1 {
                            start,
                            end: position,
                            origin,
                        },
                    });
                    continue;
                }
                _ => {}
            }
            let token_start = position;
            token_bytes(*token, owner, &mut |bytes, work| {
                work.append(&mut buffer, bytes)?;
                position += bytes.len() as u64;
                Ok(())
            })?;
            if let TypeScriptTokenV1::CodecCall { export, entry, .. } = *token {
                codec_calls.push(TypeScriptCodecCallV1 {
                    entry,
                    export,
                    span: TypeScriptDeclarationSpanV1 {
                        start: token_start,
                        end: position,
                        origin: pending
                            .last()
                            .map_or(declaration.origin, |(_, _, origin)| *origin),
                    },
                });
            }
            if matches!(token, TypeScriptTokenV1::CodecImport { .. }) {
                codec_imports.push(TypeScriptDeclarationSpanV1 {
                    start: token_start,
                    end: position,
                    origin: declaration.origin,
                });
            }
        }
        #[cfg(test)]
        spans.push(TypeScriptDeclarationSpanV1 {
            start,
            end: position,
            origin: declaration.origin,
        });
        if !pending.is_empty() {
            return owner.reject(error(
                RenderRejectCode::ContractMismatch,
                ValidationIssue::Symbol,
            ));
        }
    }
    let bytes = owner.finish(buffer)?;
    owner.poll()?;
    Ok(TypeScriptDeclarationTextV1 {
        bytes,
        #[cfg(test)]
        spans,
        marked_spans,
        codec_calls,
        codec_imports,
    })
}
