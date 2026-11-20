//! Kotlin source through the original-owner bounded output port.
use crate::semantic::{
    render_control::RenderBufferV1,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) struct Text {
    output: Option<RenderBufferV1>,
    position: u64,
}

impl Text {
    pub(super) fn sizing() -> Self {
        Self {
            output: None,
            position: 0,
        }
    }

    pub(super) fn writing(size: u64, k: &mut Kernel<'_, '_>) -> Result<Self, E> {
        Ok(Self {
            output: Some(k.buffer(size)?),
            position: 0,
        })
    }

    pub(super) fn position(&self) -> u64 {
        self.position
    }

    pub(super) fn push(&mut self, value: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
        let next = self
            .position
            .checked_add(value.len() as u64)
            .ok_or(E::Limit)?;
        if next > k.byte_limit() {
            return Err(E::Limit);
        }
        if let Some(buffer) = &mut self.output {
            k.append(buffer, value.as_bytes())?;
        } else {
            for _ in value.bytes() {
                k.unit()?;
            }
        }
        self.position = next;
        Ok(())
    }

    pub(super) fn unsigned(&mut self, mut value: u64, k: &mut Kernel<'_, '_>) -> Result<(), E> {
        let mut digits = [0u8; 20];
        let mut start = digits.len();
        loop {
            k.unit()?;
            start -= 1;
            digits[start] = b'0' + (value % 10) as u8;
            value /= 10;
            if value == 0 {
                break;
            }
        }
        self.push(
            std::str::from_utf8(&digits[start..]).map_err(|_| E::Encoding)?,
            k,
        )
    }

    pub(super) fn finish(self, k: &mut Kernel<'_, '_>) -> Result<Vec<u8>, E> {
        k.finish(self.output.ok_or(E::Encoding)?)
    }
}

pub(super) fn encode(
    k: &mut Kernel<'_, '_>,
    mut emit: impl FnMut(&mut Text, &mut Kernel<'_, '_>) -> Result<(), E>,
) -> Result<Vec<u8>, E> {
    let mut sizing = Text::sizing();
    emit(&mut sizing, k)?;
    let mut writing = Text::writing(sizing.position(), k)?;
    emit(&mut writing, k)?;
    writing.finish(k)
}

pub(super) fn string(
    k: &mut Kernel<'_, '_>,
    emit: impl FnMut(&mut Text, &mut Kernel<'_, '_>) -> Result<(), E>,
) -> Result<String, E> {
    let bytes = encode(k, emit)?;
    for _ in &bytes {
        k.unit()?;
    }
    String::from_utf8(bytes).map_err(|_| E::Encoding)
}
