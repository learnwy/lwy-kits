#![cfg(feature = "semantic-kotlin")]

//! Kotlin/JVM emission integration tests. `kotlin_support` holds the ordinary-package and
//! authenticated-range fixtures plus the Gradle consumer templates; `support` holds the
//! generic request/graph fixtures.
mod support;

mod kotlin_support;
mod witness;
