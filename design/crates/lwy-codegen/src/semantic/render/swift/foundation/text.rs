//! Two-pass Swift text encoding through the shared original-owner output port.
use crate::semantic::{
    render_control::RenderBufferV1,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(in crate::semantic::render::swift) struct Text {
    output: Option<RenderBufferV1>,
    position: u64,
}

impl Text {
    pub(in crate::semantic::render::swift) fn sizing() -> Self {
        Self {
            output: None,
            position: 0,
        }
    }

    pub(in crate::semantic::render::swift) fn writing(
        size: u64,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        Ok(Self {
            output: Some(k.buffer(size)?),
            position: 0,
        })
    }

    pub(in crate::semantic::render::swift) fn position(&self) -> u64 {
        self.position
    }

    pub(in crate::semantic::render::swift) fn push(
        &mut self,
        value: &str,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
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

    pub(in crate::semantic::render::swift) fn unsigned(
        &mut self,
        mut value: u64,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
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

    // Normal Swift literals also need to escape backslash before interpolation.
    // This encoder preserves scalars exactly and never goes through Swift String equality.
    pub(in crate::semantic::render::swift) fn literal(
        &mut self,
        value: &str,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        self.push("\"", k)?;
        for scalar in value.chars() {
            k.unit()?;
            match scalar {
                '"' => self.push("\\\"", k)?,
                '\\' => self.push("\\\\", k)?,
                '\n' => self.push("\\n", k)?,
                '\r' => self.push("\\r", k)?,
                '\t' => self.push("\\t", k)?,
                scalar if scalar.is_control() => {
                    self.push("\\u{", k)?;
                    let mut digits = [0u8; 6];
                    let mut start = digits.len();
                    let mut value = u32::from(scalar);
                    loop {
                        k.unit()?;
                        start -= 1;
                        digits[start] = b"0123456789abcdef"[(value & 15) as usize];
                        value >>= 4;
                        if value == 0 {
                            break;
                        }
                    }
                    self.push(
                        std::str::from_utf8(&digits[start..]).map_err(|_| E::Encoding)?,
                        k,
                    )?;
                    self.push("}", k)?;
                }
                scalar => {
                    let mut bytes = [0; 4];
                    self.push(scalar.encode_utf8(&mut bytes), k)?;
                }
            }
        }
        self.push("\"", k)
    }

    pub(in crate::semantic::render::swift) fn finish(
        self,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Vec<u8>, E> {
        k.finish(self.output.ok_or(E::Encoding)?)
    }
}

pub(in crate::semantic::render::swift) fn encode(
    k: &mut Kernel<'_, '_>,
    mut emit: impl FnMut(&mut Text, &mut Kernel<'_, '_>) -> Result<(), E>,
) -> Result<Vec<u8>, E> {
    let mut sizing = Text::sizing();
    emit(&mut sizing, k)?;
    let mut writing = Text::writing(sizing.position(), k)?;
    emit(&mut writing, k)?;
    writing.finish(k)
}

pub(in crate::semantic::render::swift) fn string(
    k: &mut Kernel<'_, '_>,
    emit: impl FnMut(&mut Text, &mut Kernel<'_, '_>) -> Result<(), E>,
) -> Result<String, E> {
    let bytes = encode(k, emit)?;
    // SAFETY: Text has no raw-byte append operation. Every fragment originates
    // in a complete valid str and is copied byte-for-byte through the shared
    // counted buffer. Finishing also checks the exact preplanned extent. A
    // second uninterruptible UTF-8 scan would add no validation at this boundary.
    Ok(unsafe { String::from_utf8_unchecked(bytes) })
}
