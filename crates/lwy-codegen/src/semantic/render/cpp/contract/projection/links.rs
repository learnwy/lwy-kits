//! Join actual writer targets and spans by complete canonical Wire keys.
use super::*;
use crate::semantic::{graph::TypeId, target_resource::wire::closed_wire::Kernel};
use TargetResourceReadErrorV1 as E;

#[derive(Clone, Copy)]
enum TargetUse {
    Writer,
    Operation(usize),
    Span(usize),
}

#[derive(Clone, Copy)]
enum SpanMatch {
    Missing,
    One(usize),
    Ambiguous,
}

#[derive(Clone, Copy)]
enum SpanSlot {
    Unused,
    Referenced,
    Projected(usize),
}

impl CppTargetEmissionV1<'_> {
    pub(in crate::semantic::render::cpp) fn projection_links(
        &self,
        closure: &TargetDefinitionClosureV1,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(Vec<OperationLinkV1>, Vec<SymbolBindingV1>), E> {
        let types = self.types();
        let operations = &types.api.operations;
        let total = types
            .rendered
            .symbols
            .len()
            .checked_add(types.rendered.alias_symbols.len())
            .and_then(|count| count.checked_add(operations.len()))
            .and_then(|count| count.checked_add(self.spans.len()))
            .ok_or(E::Limit)?;
        let mut keys = reserve(total, k)?;
        let mut uses = reserve(total, k)?;
        let writers = types
            .rendered
            .symbols
            .iter()
            .map(|symbol| (&symbol.target, TargetUse::Writer))
            .chain(
                types
                    .rendered
                    .alias_symbols
                    .iter()
                    .map(|alias| (&alias.emitted, TargetUse::Writer)),
            );
        let calls = operations
            .iter()
            .enumerate()
            .map(|(index, operation)| (&operation.target, TargetUse::Operation(index)));
        let spans = self
            .spans
            .iter()
            .enumerate()
            .map(|(index, span)| (&span.target, TargetUse::Span(index)));
        for (target, role) in writers.chain(calls).chain(spans) {
            k.unit()?;
            keys.push(k.key(target)?);
            uses.push(role);
        }
        k.sort_keyed_rows(&mut uses, &mut keys)?;
        let mut slots = initialize(self.spans.len(), SpanSlot::Unused, k)?;
        let mut matches = initialize(operations.len(), SpanMatch::Missing, k)?;
        let mut start = 0;
        while start < keys.len() {
            k.unit()?;
            let mut end = start + 1;
            while end < keys.len() && k.compare_bytes(&keys[start], &keys[end])?.is_eq() {
                end += 1;
            }
            mark_group(&uses[start..end], &mut slots, &mut matches, k)?;
            start = end;
        }
        drop(keys);
        drop(uses);

        let mut spans = reserve(self.spans.len(), k)?;
        for (slot, span) in slots.iter_mut().zip(&self.spans) {
            k.unit()?;
            if matches!(*slot, SpanSlot::Referenced) {
                *slot = SpanSlot::Projected(spans.len());
                spans.push(k.copy(span)?);
            }
        }

        let mut links = reserve(operations.len(), k)?;
        for (index, (operation, matched)) in operations.iter().zip(matches).enumerate() {
            k.unit()?;
            let definition = definition_for(closure, operation.type_id, k)?;
            let span = match matched {
                SpanMatch::Missing => return Err(E::SymbolMismatch),
                SpanMatch::Ambiguous => return Err(E::DuplicateKey),
                SpanMatch::One(span) => span,
            };
            let SpanSlot::Projected(symbol) = slots[span] else {
                return Err(E::SymbolMismatch);
            };
            links.push(OperationLinkV1 {
                operation: u32::try_from(index).map_err(|_| E::Limit)?,
                definition,
                codec_identity: None,
                symbol: u32::try_from(symbol).map_err(|_| E::Limit)?,
            });
        }
        Ok((links, spans))
    }
}

fn mark_group(
    group: &[TargetUse],
    slots: &mut [SpanSlot],
    matches: &mut [SpanMatch],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut referenced = false;
    let mut span = SpanMatch::Missing;
    for role in group {
        k.unit()?;
        match *role {
            TargetUse::Writer | TargetUse::Operation(_) => referenced = true,
            TargetUse::Span(index) => {
                span = match span {
                    SpanMatch::Missing => SpanMatch::One(index),
                    _ => SpanMatch::Ambiguous,
                }
            }
        }
    }
    if referenced {
        for role in group {
            k.unit()?;
            match *role {
                TargetUse::Span(index) => slots[index] = SpanSlot::Referenced,
                TargetUse::Operation(index) => matches[index] = span,
                TargetUse::Writer => {}
            }
        }
    }
    Ok(())
}

fn definition_for(
    closure: &TargetDefinitionClosureV1,
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<DefinitionIdV1, E> {
    // TypeId is quoted u32 on Wire. At a smaller ceiling keep the original
    // metered Wire comparison, including its bounds on each visited value.
    if k.byte_limit() < 12 {
        return k
            .find(&closure.type_map, &id, |entry| &entry.type_id)?
            .map(|entry| entry.definition)
            .ok_or(E::MissingReference);
    }
    // The original closure builds this prefix in strict numeric TypeId order.
    let mut entries = closure.type_map.as_slice();
    while !entries.is_empty() {
        k.unit()?;
        let middle = entries.len() / 2;
        let entry = &entries[middle];
        match entry.type_id.cmp(&id) {
            std::cmp::Ordering::Less => entries = &entries[middle + 1..],
            std::cmp::Ordering::Greater => entries = &entries[..middle],
            std::cmp::Ordering::Equal => return Ok(entry.definition),
        }
    }
    Err(E::MissingReference)
}

fn reserve<T>(count: usize, k: &mut Kernel<'_, '_>) -> Result<Vec<T>, E> {
    k.admit_items(count as u64)?;
    let mut values = Vec::new();
    values.try_reserve_exact(count).map_err(|_| E::Limit)?;
    Ok(values)
}

fn initialize<T: Copy>(count: usize, initial: T, k: &mut Kernel<'_, '_>) -> Result<Vec<T>, E> {
    let mut values = reserve(count, k)?;
    for _ in 0..count {
        k.unit()?;
        values.push(initial);
    }
    Ok(values)
}
