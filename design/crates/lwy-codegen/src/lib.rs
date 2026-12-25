//! lwy-codegen — render Rust contract types as TypeScript types and Swift `Codable` structs.
//!
//! The Rust type is the single source: it derives `serde` and `schemars::JsonSchema`, an owner
//! collects its contract types into a [`Bundle`], and the renderers turn the bundle's JSON
//! Schema into one TypeScript module and one Swift file. The owner commits both, each consumer
//! checks its copy equals a fresh render, and a change to the Rust type is a change to every
//! client in the same change set. This crate holds only the mechanism; the contract types live
//! with their owner (`lwy-wire` here for the kits' contracts, a product crate for a product's).
//!
//! lib.rs is a facade; logic lives in modules:
//! - `bundle`       — collect types, constants, and fixtures
//! - `model`        — the contract model the renderers read
//! - `naming`       — identifier and literal spelling per language
//! - `parse`        — JSON Schema (the supported subset) → model
//! - `render_swift` — model → Swift
//! - `render_ts`    — model → TypeScript
//! - `csharp`       — model → C# (`System.Text.Json`)
//! - `union`        — internally tagged unions (`oneOf` with a `const` tag) → model
//! - `swift_union`  — a tagged union → a Swift enum with associated values

#![deny(missing_docs)]

/// C# contract renderer (`System.Text.Json` records, enum converters, and polymorphic unions).
pub mod csharp {
    pub mod render_csharp;
}
pub mod semantic;
mod swift;
pub mod bundle;
pub mod model;
pub mod naming;
pub mod parse;
pub mod render_ts;
mod union;

pub use bundle::Bundle;
pub use csharp::render_csharp::{self, CSharpOptions};
pub use model::{Case, Constant, Decl, Field, Ty, Variant};
pub use parse::ParseError;
pub use swift::render_swift;
pub use swift::render_swift::SwiftOptions;
