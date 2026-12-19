//! Counted C++ output on the original target meter.
use crate::semantic::{
    render_control::RenderBufferV1,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
pub(in crate::semantic::render::cpp) struct Text {
    buffer: Option<RenderBufferV1>,
    position: u64,
}
impl Text {
    pub(in crate::semantic::render::cpp) fn sizing() -> Self {
        Self {
            buffer: None,
            position: 0,
        }
    }
    pub(in crate::semantic::render::cpp) fn writing(
        size: u64,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        Ok(Self {
            buffer: Some(k.buffer(size)?),
            position: 0,
        })
    }
    pub(in crate::semantic::render::cpp) fn position(&self) -> u64 {
        self.position
    }
    pub(in crate::semantic::render::cpp) fn is_writing(&self) -> bool {
        self.buffer.is_some()
    }
    pub(in crate::semantic::render::cpp) fn push(
        &mut self,
        s: &str,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        self.position = self.position.checked_add(s.len() as u64).ok_or(E::Limit)?;
        if self.position > k.byte_limit() {
            return Err(E::Limit);
        }
        if let Some(b) = &mut self.buffer {
            k.append(b, s.as_bytes())?;
        } else {
            k.admit_items(s.len() as u64)?;
        }
        Ok(())
    }
    pub(in crate::semantic::render::cpp) fn number(
        &mut self,
        n: u64,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        self.push(&n.to_string(), k)
    }
    pub(in crate::semantic::render::cpp) fn finish(
        self,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Vec<u8>, E> {
        k.finish(self.buffer.ok_or(E::Encoding)?)
    }
}
pub(in crate::semantic::render::cpp) fn encode(
    k: &mut Kernel<'_, '_>,
    mut emit: impl FnMut(&mut Text, &mut Kernel<'_, '_>) -> Result<(), E>,
) -> Result<Vec<u8>, E> {
    let mut size = Text::sizing();
    emit(&mut size, k)?;
    let mut out = Text::writing(size.position(), k)?;
    emit(&mut out, k)?;
    out.finish(k)
}
