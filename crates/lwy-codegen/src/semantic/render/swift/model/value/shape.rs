//! The same representation planner borrows either public shape DTO.
use super::*;
use crate::semantic::target_resource::{ProjectedIdentityV1, SupportTypeShapeV1 as S};
#[derive(Clone, Copy)]
pub(in crate::semantic::render::swift) enum References<'a> {
    Graph(&'a [TypeId]),
    Library(&'a [TargetTypeRefV1]),
}
impl<'a> References<'a> {
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
    pub fn len(self) -> usize {
        match self {
            Self::Graph(v) => v.len(),
            Self::Library(v) => v.len(),
        }
    }
    pub fn iter(self) -> impl Iterator<Item = Reference<'a>> {
        let (graph, library) = match self {
            Self::Graph(v) => (v, &[][..]),
            Self::Library(v) => (&[][..], v),
        };
        graph
            .iter()
            .copied()
            .map(Reference::Graph)
            .chain(library.iter().map(Reference::Supplied))
    }
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::swift) struct Identity<'a> {
    pub declaration: &'a RenderSymbolId,
    pub type_arguments: References<'a>,
    pub const_arguments: &'a [u64],
}
impl<'a> Identity<'a> {
    fn graph(i: &'a ConcreteTypeIdentity) -> Self {
        Self {
            declaration: &i.declaration,
            type_arguments: References::Graph(&i.type_arguments),
            const_arguments: &i.const_arguments,
        }
    }
    fn library(i: &'a ProjectedIdentityV1<TargetTypeRefV1>) -> Self {
        Self {
            declaration: &i.declaration,
            type_arguments: References::Library(&i.type_arguments),
            const_arguments: &i.const_arguments,
        }
    }
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::swift) enum Shape<'a> {
    Scalar(ScalarKind),
    Tuple(References<'a>),
    Array {
        element: Reference<'a>,
        length: u64,
    },
    List(Reference<'a>),
    Map {
        key: Reference<'a>,
        value: Reference<'a>,
    },
    Set(Reference<'a>),
    Option(Reference<'a>),
    Nullable(Reference<'a>),
    Presence(Reference<'a>),
    Result {
        ok: Reference<'a>,
        error: Reference<'a>,
    },
    Outcome {
        success: Reference<'a>,
        error: Reference<'a>,
    },
    Range(Reference<'a>),
    Record {
        identity: Identity<'a>,
        fields: Fields<'a>,
    },
    Enum {
        identity: Identity<'a>,
        cases: &'a [EnumCase],
    },
    Union {
        identity: Identity<'a>,
        tag: &'a str,
        cases: Cases<'a>,
    },
    Newtype {
        identity: Identity<'a>,
        underlying: Reference<'a>,
    },
    Callable(&'a Callable),
    Unavailable(&'static str),
}
impl<'a> Shape<'a> {
    pub fn graph(s: &'a TypeShape) -> Self {
        match s {
            TypeShape::Scalar(k) => Self::Scalar(*k),
            TypeShape::Tuple(v) => Self::Tuple(References::Graph(v)),
            TypeShape::Array { element, length } => Self::Array {
                element: Reference::Graph(*element),
                length: *length,
            },
            TypeShape::List(v) => Self::List(Reference::Graph(*v)),
            TypeShape::Set(v) => Self::Set(Reference::Graph(*v)),
            TypeShape::Map { key, value } => Self::Map {
                key: Reference::Graph(*key),
                value: Reference::Graph(*value),
            },
            TypeShape::Option(v) => Self::Option(Reference::Graph(*v)),
            TypeShape::Nullable(v) => Self::Nullable(Reference::Graph(*v)),
            TypeShape::Presence(v) => Self::Presence(Reference::Graph(*v)),
            TypeShape::Result { ok, error } => Self::Result {
                ok: Reference::Graph(*ok),
                error: Reference::Graph(*error),
            },
            TypeShape::Outcome { success, error } => Self::Outcome {
                success: Reference::Graph(*success),
                error: Reference::Graph(*error),
            },
            TypeShape::Range(v) => Self::Range(Reference::Graph(*v)),
            TypeShape::Record { identity, fields } => Self::Record {
                identity: Identity::graph(identity),
                fields: Fields::Graph(fields),
            },
            TypeShape::Enum { identity, cases } => Self::Enum {
                identity: Identity::graph(identity),
                cases,
            },
            TypeShape::Union {
                identity,
                tag,
                cases,
            } => Self::Union {
                identity: Identity::graph(identity),
                tag,
                cases: Cases::Graph(cases),
            },
            TypeShape::Newtype {
                identity,
                underlying,
            } => Self::Newtype {
                identity: Identity::graph(identity),
                underlying: Reference::Graph(*underlying),
            },
            TypeShape::Callable(signature) => Self::Callable(signature),
            _ => Self::Unavailable(
                "Swift callable/affine/codec/opaque representation requires its selected public adapter",
            ),
        }
    }
    pub fn library(s: &'a S) -> Self {
        match s {
            S::Scalar(k) => Self::Scalar(*k),
            S::Tuple(v) => Self::Tuple(References::Library(v)),
            S::Array { element, length } => Self::Array {
                element: Reference::Supplied(element),
                length: *length,
            },
            S::List(v) => Self::List(Reference::Supplied(v)),
            S::Set(v) => Self::Set(Reference::Supplied(v)),
            S::Map { key, value } => Self::Map {
                key: Reference::Supplied(key),
                value: Reference::Supplied(value),
            },
            S::Option(v) => Self::Option(Reference::Supplied(v)),
            S::Nullable(v) => Self::Nullable(Reference::Supplied(v)),
            S::Presence(v) => Self::Presence(Reference::Supplied(v)),
            S::Result { ok, error } => Self::Result {
                ok: Reference::Supplied(ok),
                error: Reference::Supplied(error),
            },
            S::Outcome { success, error } => Self::Outcome {
                success: Reference::Supplied(success),
                error: Reference::Supplied(error),
            },
            S::Range(v) => Self::Range(Reference::Supplied(v)),
            S::Record { identity, fields } => Self::Record {
                identity: Identity::library(identity),
                fields: Fields::Library(fields),
            },
            S::Enum { identity, cases } => Self::Enum {
                identity: Identity::library(identity),
                cases,
            },
            S::Union {
                identity,
                tag,
                cases,
            } => Self::Union {
                identity: Identity::library(identity),
                tag,
                cases: Cases::Library(cases),
            },
            S::Newtype {
                identity,
                underlying,
            } => Self::Newtype {
                identity: Identity::library(identity),
                underlying: Reference::Supplied(underlying),
            },
            _ => Self::Unavailable(
                "Swift callable/affine/codec/opaque support requires its selected public adapter",
            ),
        }
    }
    pub fn identity(self) -> Option<Identity<'a>> {
        match self {
            Self::Record { identity, .. }
            | Self::Enum { identity, .. }
            | Self::Union { identity, .. }
            | Self::Newtype { identity, .. } => Some(identity),
            _ => None,
        }
    }
    pub fn children(self) -> [Option<Reference<'a>>; 2] {
        match self {
            Self::List(v)
            | Self::Option(v)
            | Self::Nullable(v)
            | Self::Presence(v)
            | Self::Set(v)
            | Self::Range(v)
            | Self::Array { element: v, .. } => [Some(v), None],
            Self::Map { key: a, value: b }
            | Self::Result { ok: a, error: b }
            | Self::Outcome {
                success: a,
                error: b,
            } => [Some(a), Some(b)],
            _ => [None, None],
        }
    }
}
