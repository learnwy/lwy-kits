//! Comparison-only schema grouping removes redundant queue tasks, not payload work.
use super::super::TargetResourceReadErrorV1 as E;
use super::{
    codec::wire_write::{Task, Writer},
    wire::Wire,
};
impl<'a> Writer<'a, '_, '_> {
    pub(in crate::semantic) fn record_sequence(
        &mut self,
        fields: &[(&'static str, u64, &'a dyn Wire)],
    ) -> Result<(), E> {
        self.raw(b"{")?;
        for (index, (name, bytes, value)) in fields.iter().enumerate() {
            self.work.unit().map_err(|_| E::Limit)?;
            self.pending.push(Task::RecordField {
                name: name.strip_prefix("r#").unwrap_or(name),
                bytes: *bytes,
                comma: index != 0,
            });
            self.value(*value)?;
        }
        self.raw(b"}")
    }
}
