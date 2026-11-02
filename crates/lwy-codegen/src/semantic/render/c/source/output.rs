//! Two controlled passes, exact capacity, no unmetered variable output buffer.
use crate::semantic::native_declarations::admission::mapped;
use crate::semantic::{
    native_declarations::CNativeDeclarationErrorV1 as E, render_control::RenderBufferV1,
    target_resource::SourceTargetWorkV1,
};
use std::fmt::{self, Write};
pub(super) struct Text<'a, 'r, 'p> {
    pub owner: &'a mut SourceTargetWorkV1<'r, 'p>,
    buffer: Option<RenderBufferV1>,
    count: u64,
    error: Option<E>,
}
impl<'a, 'r, 'p> Text<'a, 'r, 'p> {
    /// Run non-output work on the same pass owner and preserve its exact failure.
    pub(super) fn checked<T>(
        &mut self,
        run: impl FnOnce(&mut SourceTargetWorkV1<'r, 'p>) -> Result<T, E>,
    ) -> Result<T, fmt::Error> {
        if self.error.is_some() {
            return Err(fmt::Error);
        }
        match run(self.owner) {
            Ok(value) => Ok(value),
            Err(error) => {
                self.error = Some(error);
                Err(fmt::Error)
            }
        }
    }
}
impl fmt::Write for Text<'_, '_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if self.error.is_some() {
            return Err(fmt::Error);
        }
        let result = if let Some(buffer) = &mut self.buffer {
            self.owner.append(buffer, s.as_bytes()).map_err(mapped)
        } else {
            let mut result = Ok(());
            for _ in s.bytes() {
                if let Err(e) = self.owner.unit().map_err(mapped) {
                    result = Err(e);
                    break;
                }
            }
            result
        };
        if let Err(e) = result {
            self.error = Some(e);
            return Err(fmt::Error);
        }
        let Some(count) = self.count.checked_add(s.len() as u64) else {
            self.error = Some(E::Limit);
            return Err(fmt::Error);
        };
        if count > self.owner.request().limits.artifact_bytes {
            self.error = Some(E::Limit);
            return Err(fmt::Error);
        }
        self.count = count;
        Ok(())
    }
}
pub(super) fn bytes(
    owner: &mut SourceTargetWorkV1<'_, '_>,
    mut render: impl FnMut(&mut Text<'_, '_, '_>) -> fmt::Result,
) -> Result<Vec<u8>, E> {
    let count = {
        let mut pass = Text {
            owner,
            buffer: None,
            count: 0,
            error: None,
        };
        let result = render(&mut pass);
        if result.is_err() {
            return Err(pass.error.unwrap_or(E::Malformed));
        }
        pass.count
    };
    let buffer = owner.buffer(count).map_err(mapped)?;
    let mut pass = Text {
        owner,
        buffer: Some(buffer),
        count: 0,
        error: None,
    };
    if render(&mut pass).is_err() {
        return Err(pass.error.unwrap_or(E::Malformed));
    }
    let buffer = pass.buffer.take().ok_or(E::Malformed)?;
    pass.owner.finish(buffer).map_err(mapped)
}
pub(super) fn reference(
    t: &crate::semantic::native_declarations::CNativeTypeRefV1,
    out: &mut impl Write,
) -> fmt::Result {
    use crate::semantic::native_declarations::{CNativeBaseV1 as B, CNativePointerCvV1 as P};
    if t.base_const {
        out.write_str("const ")?;
    }
    out.write_str(match t.base {
        B::Void => "void",
        B::Bool => "bool",
        B::Size => "size_t",
        B::U32 => "uint32_t",
        B::U64 => "uint64_t",
        B::Nominal(id) => id.spelling(),
        B::Callback(id) => id.spelling(),
    })?;
    for p in &t.pointers {
        out.write_str(match p {
            P::Mutable => " *",
            P::Const => " * const",
        })?;
    }
    Ok(())
}
pub(super) fn prototype(
    p: &crate::semantic::native_declarations::CNativePrototypeV1,
    name: &str,
    out: &mut impl Write,
) -> fmt::Result {
    reference(&p.result, out)?;
    write!(out, " (*{name})(")?;
    if p.parameters.is_empty() {
        out.write_str("void")?;
    }
    for (i, p) in p.parameters.iter().enumerate() {
        if i > 0 {
            out.write_str(", ")?;
        }
        reference(p, out)?;
    }
    out.write_str(")")
}
