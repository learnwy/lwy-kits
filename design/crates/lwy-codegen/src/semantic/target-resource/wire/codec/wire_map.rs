//! Descriptor-local keyed definitions preserve their existing numeric index order.
use super::super::super::TargetResourceReadErrorV1 as E;
use super::super::wire::*;
use super::{wire_read::Reader, wire_stack::Stack, wire_write::Writer};
use crate::semantic::codec_plan::*;
use std::collections::BTreeMap;
impl Wire for BTreeMap<SchemaId, SchemaNode> {
    fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
        writer.raw(b"{")?;
        for (index, (key, value)) in self.iter().enumerate() {
            if index != 0 {
                writer.raw(b",")?;
            }
            writer.unsigned(u64::from(key.0))?;
            writer.raw(b":")?;
            writer.value(value)?;
        }
        writer.raw(b"}")
    }
    fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
        let children = reader.children(node, true)?;
        if children.len() % 2 != 0 {
            return Err(E::Encoding);
        }
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(children.len() / 2)
            .map_err(|_| E::Limit)?;
        let mut pending = Stack::new();
        let mut previous = None;
        for pair in children.chunks_exact(2) {
            let key = SchemaId(reader.unsigned(pair[0], u64::from(u32::MAX))? as u32);
            if previous.is_some_and(|old| old >= key) {
                return Err(E::Encoding);
            }
            previous = Some(key);
            entries.push((key, reader.schedule::<SchemaNode>(pair[1], &mut pending)?));
        }
        reader.group(&mut pending, move |reader| {
            let mut values = BTreeMap::new();
            for (key, child) in entries {
                if reader.work.unit().is_err() {
                    values.discard(&mut reader.cleanup);
                    return Err(E::Limit);
                }
                values.insert(key, reader.take::<SchemaNode>(child)?);
            }
            reader.store(slot, values)
        })
    }
    fn discard(self, cleanup: &mut Cleanup) {
        for (_, value) in self {
            value.discard(cleanup);
        }
    }
}
wire_record!(SchemaDescriptor; root:SchemaId,definitions:BTreeMap<SchemaId,SchemaNode>);
