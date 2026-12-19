//! Package JSON uses the existing bounded string sink and a fixed target grammar.
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::TargetResourceReadErrorV1 as E,
};
enum Part {
    Raw(&'static [u8]),
    Encoded(Vec<u8>),
}
impl Part {
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Raw(value) => value,
            Self::Encoded(value) => value,
        }
    }
}
pub(in crate::semantic::render::typescript::package) struct Json {
    parts: Vec<Part>,
    bytes: u64,
}
impl Json {
    pub(in crate::semantic::render::typescript::package) fn new<'r>(
        owner: &mut impl super::super::super::work::EmissionWork<'r>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        owner.poll()?;
        Ok(Self {
            parts: Vec::new(),
            bytes: 0,
        })
    }
    pub(in crate::semantic::render::typescript::package) fn raw<'r>(
        &mut self,
        value: &'static [u8],
        owner: &mut impl super::super::super::work::EmissionWork<'r>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.push(Part::Raw(value), owner)
    }
    pub(in crate::semantic::render::typescript::package) fn string<'r>(
        &mut self,
        value: &String,
        owner: &mut impl super::super::super::work::EmissionWork<'r>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        let request = owner.request();
        let encoded = owner.with_wire(request, |k| k.key(value), rejected)?;
        self.push(Part::Encoded(encoded), owner)
    }
    pub(in crate::semantic::render::typescript::package) fn finish<'r>(
        self,
        owner: &mut impl super::super::super::work::EmissionWork<'r>,
    ) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
        let mut output = owner.buffer(self.bytes)?;
        for part in self.parts {
            owner.unit()?;
            owner.append(&mut output, part.bytes())?;
        }
        owner.finish(output)
    }
    fn push<'r>(
        &mut self,
        part: Part,
        owner: &mut impl super::super::super::work::EmissionWork<'r>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        let Some(bytes) = self.bytes.checked_add(part.bytes().len() as u64) else {
            return owner.reject(rejected(E::Limit));
        };
        if bytes > owner.request().limits.artifact_bytes {
            return owner.reject(rejected(E::Limit));
        }
        if self.parts.len() == self.parts.capacity() {
            let Some(capacity) = self.parts.len().checked_add(32) else {
                return owner.reject(rejected(E::Limit));
            };
            owner.admit_items(capacity as u64)?;
            for _ in &self.parts {
                owner.unit()?;
            }
            if self.parts.try_reserve_exact(32).is_err() {
                return owner.reject(rejected(E::Limit));
            }
        }
        owner.unit()?;
        self.parts.push(part);
        self.bytes = bytes;
        Ok(())
    }
    pub(in crate::semantic::render::typescript::package) fn text<'r>(
        value: &str,
        owner: &mut impl super::super::super::work::EmissionWork<'r>,
    ) -> Result<String, SourceTypeRenderErrorV1> {
        let request = owner.request();
        owner.with_wire(
            request,
            |k| super::super::super::names::own_text(value, k),
            rejected,
        )
    }
    pub(in crate::semantic::render::typescript::package) fn path<'r>(
        prefix: &str,
        path: &str,
        suffix: &str,
        owner: &mut impl super::super::super::work::EmissionWork<'r>,
    ) -> Result<String, SourceTypeRenderErrorV1> {
        let count = prefix
            .len()
            .checked_add(path.len())
            .and_then(|n| n.checked_add(suffix.len()));
        let Some(count) = count else {
            return owner.reject(rejected(E::Limit));
        };
        let mut output = owner.buffer(count as u64)?;
        for part in [prefix, path, suffix] {
            owner.append(&mut output, part.as_bytes())?;
        }
        let output = owner.finish(output)?;
        // The three inputs are UTF-8 strings and the sink copies their full bytes.
        Ok(unsafe { String::from_utf8_unchecked(output) })
    }
}
