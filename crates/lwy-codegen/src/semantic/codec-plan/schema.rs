//! Public schema descriptor values; IDs never describe a native memory layout.
use crate::semantic::graph::ScalarKind;
use std::collections::BTreeMap;
/// Descriptor-local schema index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SchemaId(pub u32);
/// Field omission is separate from the underlying value schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldPresence {
    /// Key must be present, even if its value is null.
    Required,
    /// Absence omits a key; presence carries the underlying T once.
    Optional,
}
/// Map wire projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapRepresentation {
    /// Exact string-keyed object with duplicate-key validation.
    StringObject,
    /// Insertion-ordered encoded key/value pairs.
    EntryArray,
}
/// One schema field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaField {
    /// Exact wire key.
    pub wire_name: String,
    /// Underlying schema reference.
    pub child: SchemaId,
    /// Required key or optional key.
    pub presence: FieldPresence,
}
/// One tagged schema case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaCase {
    /// Exact tag value.
    pub tag: String,
    /// Ordered payload fields; empty for unit cases.
    pub payload: Vec<SchemaField>,
}
/// Closed selected wire-schema alternatives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SchemaNode {
    /// One of the admitted wire scalar kinds (never Regex/Never).
    Scalar(ScalarKind),
    /// No legal wire value; allowed only in an unreachable sum alternative.
    Never,
    /// Ordered fixed-arity tuple.
    Tuple(Vec<SchemaId>),
    /// Fixed array or variable list.
    Array {
        /// Child schema.
        element: SchemaId,
        /// Some(N) for Array, None for List.
        length: Option<u64>,
    },
    /// Exact-key map.
    Map {
        /// Key schema.
        key: SchemaId,
        /// Value schema.
        value: SchemaId,
        /// Object or entry-pair array.
        representation: MapRepresentation,
    },
    /// Ordered set.
    Set(SchemaId),
    /// Named record.
    Record {
        /// Semantic nominal name.
        name: String,
        /// Ordered fields.
        fields: Vec<SchemaField>,
    },
    /// Named string enum.
    Enum {
        /// Semantic nominal name.
        name: String,
        /// Exact wire strings.
        wire_values: Vec<String>,
    },
    /// Named internally tagged union.
    Union {
        /// Semantic nominal name.
        name: String,
        /// Discriminating key.
        tag: String,
        /// Closed cases.
        cases: Vec<SchemaCase>,
    },
    /// Explicit none/some sum.
    Option(SchemaId),
    /// Null or child value.
    Nullable(SchemaId),
    /// Ordinary absent/present sum (not field omission).
    Presence(SchemaId),
    /// Explicit ok/err sum.
    Result {
        /// Ok payload.
        ok: SchemaId,
        /// Err payload.
        error: SchemaId,
    },
    /// Complete outcome sum.
    Outcome {
        /// Success payload.
        success: SchemaId,
        /// Failure payload.
        error: SchemaId,
    },
    /// Private nominal wrapper with authored validated conversion.
    Newtype {
        /// Semantic nominal name.
        name: String,
        /// Underlying wire schema.
        underlying: SchemaId,
    },
}
/// Finite immutable-by-borrow schema graph for one codec.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaDescriptor {
    /// Root descriptor-local index.
    pub root: SchemaId,
    /// Complete definitions in deterministic graph-ID order.
    pub definitions: BTreeMap<SchemaId, SchemaNode>,
}
