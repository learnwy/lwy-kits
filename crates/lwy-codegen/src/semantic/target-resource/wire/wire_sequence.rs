//! Borrowed canonical instructions; no semantic payload or encoded buffer is cloned.
use super::super::TargetResourceReadErrorV1 as E;
use crate::semantic::render_control::RenderWorkV1;
mod chunks;
pub(in crate::semantic::target_resource) enum Atom<'a> {
    Raw(&'static [u8]),
    Text(&'a str),
    // Immutable schema instruction emitted only from the owner-proven Field path.
    Field {
        name: &'static str,
        bytes: u64,
    },
    RecordField {
        name: &'static str,
        bytes: u64,
        comma: bool,
    },
    Unsigned(u64),
    Editor(i32),
}
#[derive(Clone, Copy)]
enum SizeProof {
    Upper(u64),
    Exact(u64),
}
pub(in crate::semantic::target_resource) struct Sequence<'a> {
    atoms: chunks::Chunks<'a>,
    size: SizeProof,
    limit: u64,
}
impl<'a> Sequence<'a> {
    pub(in crate::semantic::target_resource) fn new(limit: u64) -> Self {
        Self {
            atoms: chunks::Chunks::new(),
            size: SizeProof::Upper(0),
            limit,
        }
    }
    pub(in crate::semantic::target_resource) fn push(
        &mut self,
        atom: Atom<'a>,
        work: &mut RenderWorkV1<'_>,
    ) -> Result<(), E> {
        // Proof visits no payload bytes. If it cannot prove fit, measure
        // the accumulated value exactly once, then stay exact for later atoms.
        self.size = match self.size {
            SizeProof::Upper(total) => {
                match atom
                    .upper_bound()
                    .and_then(|bound| total.checked_add(bound))
                    .filter(|bound| *bound <= self.limit)
                {
                    Some(bound) => SizeProof::Upper(bound),
                    None => {
                        let mut exact = 0;
                        for prior in self.atoms.iter() {
                            exact = prior.measure(exact, self.limit, work)?;
                        }
                        SizeProof::Exact(atom.measure(exact, self.limit, work)?)
                    }
                }
            }
            SizeProof::Exact(total) => SizeProof::Exact(atom.measure(total, self.limit, work)?),
        };
        self.atoms.push(atom, work)?;
        Ok(())
    }
    pub(in crate::semantic::target_resource) fn iter(&self) -> Stream<'_, 'a> {
        Stream {
            atoms: self.atoms.iter().peekable(),
            current: None,
        }
    }
    /// Establish the exact output reservation without visiting typed values again.
    pub(in crate::semantic::target_resource) fn exact_len(
        &mut self,
        work: &mut RenderWorkV1<'_>,
    ) -> Result<u64, E> {
        if let SizeProof::Exact(size) = self.size {
            return Ok(size);
        }
        let mut size = 0;
        for atom in self.atoms.iter() {
            size = atom.measure(size, self.limit, work)?;
        }
        self.size = SizeProof::Exact(size);
        Ok(size)
    }
}
pub(in crate::semantic::target_resource) struct Stream<'s, 'a> {
    atoms: std::iter::Peekable<chunks::Iter<'s, 'a>>,
    current: Option<Cursor<'s>>,
}
impl Stream<'_, '_> {
    fn boundary(&mut self) -> bool {
        if self.current.as_ref().is_some_and(Cursor::finished) {
            self.current = None;
        }
        self.current.is_none()
    }
    /// Only immutable schema-label instructions may take this path. Dynamic
    /// payload text is a distinct Atom and can never match by pointer identity.
    pub(in crate::semantic::target_resource) fn skip_same_field(
        &mut self,
        other: &mut Stream<'_, '_>,
    ) -> bool {
        if !self.boundary() || !other.boundary() {
            return false;
        }
        let same = match (self.atoms.peek(), other.atoms.peek()) {
            (
                Some(Atom::Field { name: a, bytes: al }),
                Some(Atom::Field { name: b, bytes: bl }),
            ) => al == bl && std::ptr::eq(*a, *b),
            (
                Some(Atom::RecordField {
                    name: a,
                    bytes: al,
                    comma: ac,
                }),
                Some(Atom::RecordField {
                    name: b,
                    bytes: bl,
                    comma: bc,
                }),
            ) => al == bl && ac == bc && std::ptr::eq(*a, *b),
            _ => false,
        };
        if same {
            self.atoms.next();
            other.atoms.next();
        }
        same
    }
}
impl Iterator for Stream<'_, '_> {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        loop {
            if let Some(byte) = self.current.as_mut().and_then(Iterator::next) {
                return Some(byte);
            }
            self.current = Some(self.atoms.next()?.cursor());
        }
    }
}
struct Cursor<'a> {
    source: &'a [u8],
    prefix: &'static [u8],
    prefix_at: usize,
    suffix: &'static [u8],
    suffix_at: usize,
    number: [u8; 22],
    numeric: bool,
    at: usize,
    end: usize,
    quoted: bool,
    started: bool,
    ended: bool,
    escape: [u8; 6],
    escape_at: usize,
    escape_end: usize,
}
impl Atom<'_> {
    fn upper_bound(&self) -> Option<u64> {
        match self {
            Self::Raw(raw) => u64::try_from(raw.len()).ok(),
            Self::Field { bytes, .. } => Some(*bytes),
            // Every UTF-8 byte contributes at most six JSON bytes, plus quotes.
            Self::Text(text) => u64::try_from(text.len())
                .ok()?
                .checked_mul(6)?
                .checked_add(2),
            Self::RecordField { bytes, comma, .. } => {
                bytes.checked_add(1)?.checked_add(u64::from(*comma))
            }
            Self::Unsigned(_) => Some(22), // Twenty decimal digits and quotes.
            Self::Editor(_) => Some(13),   // Sign, ten digits and quotes.
        }
    }
    fn measure(&self, mut total: u64, limit: u64, work: &mut RenderWorkV1<'_>) -> Result<u64, E> {
        // Every atom visit is work, including constant-size schema instructions.
        work.unit().map_err(|_| E::Limit)?;
        let constant = match self {
            Self::Raw(raw) => Some(raw.len() as u64),
            Self::Field { bytes, .. } => Some(*bytes),
            Self::RecordField { bytes, comma, .. } => Some(
                bytes
                    .checked_add(1)
                    .and_then(|size| size.checked_add(u64::from(*comma)))
                    .ok_or(E::Limit)?,
            ),
            _ => None,
        };
        if let Some(bytes) = constant {
            let size = total.checked_add(bytes).ok_or(E::Limit)?;
            if size > limit {
                work.note_resource_bound("wire_bytes", size, limit);
                return Err(E::Limit);
            }
            return Ok(size);
        }
        for _ in self.cursor() {
            if total == limit {
                if let Some(required) = total.checked_add(1) {
                    work.note_resource_bound("wire_bytes", required, limit);
                }
                return Err(E::Limit);
            }
            work.unit().map_err(|_| E::Limit)?;
            total += 1;
        }
        Ok(total)
    }

    fn cursor(&self) -> Cursor<'_> {
        let mut cursor = Cursor {
            source: &[],
            prefix: &[],
            prefix_at: 0,
            suffix: &[],
            suffix_at: 0,
            number: [0; 22],
            numeric: false,
            at: 0,
            end: 0,
            quoted: false,
            started: false,
            ended: false,
            escape: [0; 6],
            escape_at: 0,
            escape_end: 0,
        };
        match self {
            Self::Raw(raw) => {
                cursor.source = raw;
                cursor.end = raw.len();
            }
            Self::Text(text) => {
                cursor.source = text.as_bytes();
                cursor.end = text.len();
                cursor.quoted = true;
            }
            Self::Field { name, .. } => {
                cursor.source = name.as_bytes();
                cursor.end = name.len();
                cursor.quoted = true;
            }
            Self::RecordField { name, comma, .. } => {
                cursor.source = name.as_bytes();
                cursor.end = name.len();
                cursor.quoted = true;
                cursor.prefix = if *comma { b"," } else { b"" };
                cursor.suffix = b":";
            }
            Self::Unsigned(value) => cursor.number(*value, false),
            Self::Editor(value) => cursor.number(u64::from(value.unsigned_abs()), *value < 0),
        }
        cursor
    }
}
impl Cursor<'_> {
    fn finished(&self) -> bool {
        self.prefix_at == self.prefix.len()
            && self.suffix_at == self.suffix.len()
            && self.escape_at == self.escape_end
            && self.at == self.end
            && (!self.quoted || self.ended)
    }
    fn number(&mut self, mut value: u64, negative: bool) {
        self.numeric = true;
        self.end = 22;
        self.at = 21;
        self.number[21] = b'"';
        loop {
            self.at -= 1;
            self.number[self.at] = b'0' + (value % 10) as u8;
            value /= 10;
            if value == 0 {
                break;
            }
        }
        if negative {
            self.at -= 1;
            self.number[self.at] = b'-';
        }
        self.at -= 1;
        self.number[self.at] = b'"';
    }
}
impl Iterator for Cursor<'_> {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        if self.prefix_at < self.prefix.len() {
            let byte = self.prefix[self.prefix_at];
            self.prefix_at += 1;
            return Some(byte);
        }
        if self.escape_at < self.escape_end {
            let byte = self.escape[self.escape_at];
            self.escape_at += 1;
            return Some(byte);
        }
        if self.quoted && !self.started {
            self.started = true;
            return Some(b'"');
        }
        if self.at == self.end {
            if self.quoted && !self.ended {
                self.ended = true;
                return Some(b'"');
            }
            if self.suffix_at < self.suffix.len() {
                let byte = self.suffix[self.suffix_at];
                self.suffix_at += 1;
                return Some(byte);
            }
            return None;
        }
        let byte = if self.numeric {
            self.number[self.at]
        } else {
            self.source[self.at]
        };
        self.at += 1;
        if self.quoted {
            match byte {
                b'"' | b'\\' => {
                    self.escape[0] = b'\\';
                    self.escape[1] = byte;
                    self.escape_at = 1;
                    self.escape_end = 2;
                    return Some(b'\\');
                }
                0..=31 => {
                    const HEX: &[u8; 16] = b"0123456789abcdef";
                    self.escape = [
                        b'\\',
                        b'u',
                        b'0',
                        b'0',
                        HEX[usize::from(byte >> 4)],
                        HEX[usize::from(byte & 15)],
                    ];
                    self.escape_at = 1;
                    self.escape_end = 6;
                    return Some(b'\\');
                }
                _ => {}
            }
        }
        Some(byte)
    }
}

#[cfg(test)]
mod size_tests;
#[cfg(test)]
mod encoding_tests;
#[cfg(test)]
mod measure_tests;
#[cfg(test)]
mod storage_tests;
