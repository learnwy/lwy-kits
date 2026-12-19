//! Two-pass Rust text encoding through the shared original-owner output port.
use crate::semantic::{
    render_control::RenderBufferV1,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) struct Text {
    output: Option<RenderBufferV1>,
    position: u64,
    declarations: Vec<crate::semantic::render::rust::emission::emission_ir::DeclarationDraft>,
}

impl Text {
    pub(super) fn sizing() -> Self {
        Self {
            output: None,
            position: 0,
            declarations: Vec::new(),
        }
    }

    pub(super) fn writing(size: u64, k: &mut Kernel<'_, '_>) -> Result<Self, E> {
        Ok(Self {
            output: Some(k.buffer(size)?),
            position: 0,
            declarations: Vec::new(),
        })
    }

    pub(super) fn declaration(
        &mut self,
        ty: crate::semantic::graph::TypeId,
        role: crate::semantic::target_types::ValueOperationRoleV1,
        member: Option<&str>,
        start: u64,
        result: crate::semantic::render::rust::emission::emission_ir::RustResultV1,
        context: crate::semantic::render::rust::emission::emission_ir::RustContextV1,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        if self.output.is_some() {
            k.admit_items(1)?;
            self.declarations.try_reserve(1).map_err(|_| E::Limit)?;
            self.declarations.push(
                crate::semantic::render::rust::emission::emission_ir::DeclarationDraft {
                    ty,
                    role,
                    member: member.map(|m| k.copy(&m.to_owned())).transpose()?,
                    span: crate::semantic::request::ByteRange {
                        start,
                        end: self.position,
                    },
                    result,
                    context,
                },
            );
        }
        Ok(())
    }

    pub(super) fn is_writing(&self) -> bool {
        self.output.is_some()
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

    // Rust literals preserve Unicode scalars without normalization.
    // This encoder preserves scalars exactly and never normalizes a tag.
    pub(super) fn literal(&mut self, value: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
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

pub(super) fn encode_recorded(
    k: &mut Kernel<'_, '_>,
    mut emit: impl FnMut(&mut Text, &mut Kernel<'_, '_>) -> Result<(), E>,
) -> Result<
    (
        Vec<u8>,
        Vec<crate::semantic::render::rust::emission::emission_ir::DeclarationDraft>,
    ),
    E,
> {
    let mut sizing = Text::sizing();
    emit(&mut sizing, k)?;
    let mut writing = Text::writing(sizing.position(), k)?;
    emit(&mut writing, k)?;
    let declarations = std::mem::take(&mut writing.declarations);
    Ok((writing.finish(k)?, declarations))
}
