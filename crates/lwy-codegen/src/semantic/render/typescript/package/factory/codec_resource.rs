//! Associate actual measured factory calls with independently selected Codec recipes.
use super::super::super::factory_source::EmittedPorts;
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_binding_plan::*, target_resource::*,
};

pub(in crate::semantic::render::typescript::package) fn prepare(
    body: &GeneratedBodyPreInputsV2<'_>,
    emission: &Emission<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(PreparedCodecRuntimeResourceV1, Vec<CodecRuntimeImportV1>), SourceTypeRenderErrorV1> {
    let request = owner.request();
    let (_, projection) = emission.output.read();
    let (symbols, imports, static_helpers) = owner.with_wire(
        request,
        |k| {
            let mut entries = 0usize;
            let mut calls = 0usize;
            for factory in &emission.factories {
                for entry in &factory.actual.entries {
                    k.unit()?;
                    entries = entries
                        .checked_add(1)
                        .ok_or(TargetResourceReadErrorV1::Limit)?;
                    calls = calls
                        .checked_add(entry.codec_calls.len())
                        .ok_or(TargetResourceReadErrorV1::Limit)?;
                }
            }
            k.admit_items(entries as u64)?;
            let mut symbols = Vec::new();
            symbols
                .try_reserve_exact(entries)
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            k.admit_items(calls as u64)?;
            let mut imports = Vec::new();
            imports
                .try_reserve_exact(calls)
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            for factory in &emission.factories {
                for entry in &factory.actual.entries {
                    k.unit()?;
                    let EmittedPorts::V2 {
                        wrapper: GeneratedBodyAdapterInputV2::CodecV1(selected),
                        ..
                    } = entry.adapters
                    else {
                        continue;
                    };
                    let mut binding = None;
                    for (index, candidate) in body.codec_runtime.bindings.iter().enumerate() {
                        k.unit()?;
                        if k.equal(selected, candidate)? && binding.replace(index).is_some() {
                            return Err(TargetResourceReadErrorV1::DuplicateKey);
                        }
                    }
                    let binding = binding.ok_or(TargetResourceReadErrorV1::MissingReference)?;
                    let mut symbol = None;
                    for (index, candidate) in projection.symbol_bindings.iter().enumerate() {
                        k.unit()?;
                        if k.equal(&entry.compiler_symbol, &candidate.target)?
                            && symbol.replace(index).is_some()
                        {
                            return Err(TargetResourceReadErrorV1::DuplicateKey);
                        }
                    }
                    let symbol = symbol.ok_or(TargetResourceReadErrorV1::MissingReference)?;
                    if entry.codec_calls.len() != selected.exports.len() {
                        return Err(TargetResourceReadErrorV1::HelperMismatch);
                    }
                    for (call, expected) in entry.codec_calls.iter().zip(&selected.exports) {
                        k.unit()?;
                        if call.export != *expected
                            || !k.equal(&call.artifact, &factory.actual.file.path)?
                        {
                            return Err(TargetResourceReadErrorV1::SymbolMismatch);
                        }
                        let mut imported = None;
                        for source in &emission.factories {
                            k.unit()?;
                            if !k.equal(&source.actual.file.path, &call.artifact)? {
                                continue;
                            }
                            if let Some(span) = &source.actual.codec_import {
                                if imported.replace(span).is_some() {
                                    return Err(TargetResourceReadErrorV1::DuplicateKey);
                                }
                            }
                        }
                        let span = imported.ok_or(TargetResourceReadErrorV1::MissingReference)?;
                        let mut present = false;
                        for previous in &imports {
                            let previous: &CodecRuntimeImportV1 = previous;
                            k.unit()?;
                            present |= previous.export == call.export
                                && k.equal(&previous.artifact, &call.artifact)?;
                        }
                        if !present {
                            imports.push(CodecRuntimeImportV1 {
                                export: call.export,
                                artifact: k.copy(&call.artifact)?,
                                span: k.copy(span)?,
                            });
                        }
                    }
                    symbols.push(CodecRuntimeSymbolBindingV1 {
                        symbol: u32::try_from(symbol)
                            .map_err(|_| TargetResourceReadErrorV1::Limit)?,
                        binding: u32::try_from(binding)
                            .map_err(|_| TargetResourceReadErrorV1::Limit)?,
                        calls: k.copy(&entry.codec_calls)?,
                    });
                }
            }
            // Symbol indices refer to the original emitted symbol table, which canonical encoding preserves.
            for index in 1..symbols.len() {
                let mut at = index;
                while at > 0 {
                    k.unit()?;
                    if (symbols[at - 1].symbol, symbols[at - 1].binding)
                        < (symbols[at].symbol, symbols[at].binding)
                    {
                        break;
                    }
                    if (symbols[at - 1].symbol, symbols[at - 1].binding)
                        == (symbols[at].symbol, symbols[at].binding)
                    {
                        return Err(TargetResourceReadErrorV1::DuplicateKey);
                    }
                    symbols.swap(at - 1, at);
                    at -= 1;
                }
            }
            let mut static_helpers = Vec::new();
            for required in body.requirements {
                k.unit()?;
                if k.compare_bytes(required.contract_id.as_bytes(), b"H-WIRE")?
                    .is_eq()
                {
                    for symbol in &required.symbols {
                        k.unit()?;
                        if k.compare_bytes(symbol.as_bytes(), b"C/derive")?.is_eq() {
                            k.admit_items(1)?;
                            static_helpers
                                .try_reserve_exact(1)
                                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                            static_helpers.push(HelperKeyV1 {
                                contract_id: k.copy(&required.contract_id)?,
                                revision: k.copy(&required.revision)?,
                                symbol: k.copy(symbol)?,
                            });
                        }
                    }
                }
            }
            Ok((symbols, imports, static_helpers))
        },
        rejected,
    )?;
    let resource = prepare_codec_runtime_resource_with_work_v1(
        body.codec_runtime,
        &symbols,
        &imports,
        &static_helpers,
        owner,
    )?;
    Ok((resource, imports))
}
