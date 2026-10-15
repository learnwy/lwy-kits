//! The contract model the renderers read: named structs and string enums whose fields use a
//! small closed set of types. [`crate::parse`] builds it from a JSON Schema; anything outside
//! the set is refused there, so a renderer never meets a shape it cannot express.

/// A field or element type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ty {
    /// A UTF-8 string.
    String,
    /// `true` or `false`.
    Bool,
    /// An integer that fits 32 bits (Swift `Int`).
    Int,
    /// A signed 64-bit integer.
    Int64,
    /// An unsigned 64-bit integer.
    UInt64,
    /// A floating-point number.
    Float,
    /// Any JSON value.
    Json,
    /// A list of one element type.
    Array(Box<Ty>),
    /// An object keyed by strings.
    Map(Box<Ty>),
    /// A named declaration of the same bundle.
    Named(String),
    /// The value or JSON `null`.
    Nullable(Box<Ty>),
}

impl Ty {
    /// Whether the type, or any type inside it, is [`Ty::Json`].
    pub fn uses_json(&self) -> bool {
        match self {
            Ty::Json => true,
            Ty::Array(inner) | Ty::Map(inner) | Ty::Nullable(inner) => inner.uses_json(),
            _ => false,
        }
    }
}

/// One field of a struct, by its wire name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// The key on the wire.
    pub wire: String,
    /// The Rust doc comment.
    pub doc: Option<String>,
    /// The value type.
    pub ty: Ty,
    /// Whether the key is always present (a serializer never omits it).
    pub required: bool,
}

/// One string value of an enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    /// The value on the wire.
    pub wire: String,
    /// The Rust doc comment.
    pub doc: Option<String>,
}

/// A named type of a bundle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decl {
    /// An object with fixed keys.
    Struct {
        /// The type name.
        name: String,
        /// The Rust doc comment.
        doc: Option<String>,
        /// Required fields in declaration order, then optional fields by wire name.
        fields: Vec<Field>,
    },
    /// A closed set of strings.
    Enum {
        /// The type name.
        name: String,
        /// The Rust doc comment.
        doc: Option<String>,
        /// The values, in schema order.
        variants: Vec<Variant>,
    },
}

impl Decl {
    /// The declaration's type name.
    pub fn name(&self) -> &str {
        match self {
            Decl::Struct { name, .. } | Decl::Enum { name, .. } => name,
        }
    }
}

/// A named string constant (a protocol identifier, a route).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Constant {
    /// The TypeScript export name (`HOST_PROTOCOL`).
    pub ts_name: String,
    /// The Swift static property name (`hostProtocol`).
    pub swift_name: String,
    /// The value.
    pub value: String,
    /// What the constant means.
    pub doc: String,
}
