//! External deserialization cannot manufacture financial authority. These
//! examples compile as downstream crates and must continue to fail at the
//! `DeserializeOwned` bound, even if a caller knows the stored JSON fields.
//!
//! A dispatch contract requires the actual request and current catalog builder.
//! ```compile_fail
//! fn requires_deserialize<T: serde::de::DeserializeOwned>() {}
//! requires_deserialize::<squad_core::admission::DispatchContract>();
//! ```
//!
//! A job contract requires the complete set of typed dispatch contracts.
//! ```compile_fail
//! fn requires_deserialize<T: serde::de::DeserializeOwned>() {}
//! requires_deserialize::<squad_core::admission::JobContract>();
//! ```
//!
//! An approval token requires lookup of an accepted, unused stored review.
//! ```compile_fail
//! fn requires_deserialize<T: serde::de::DeserializeOwned>() {}
//! requires_deserialize::<squad_core::admission::ApprovalToken>();
//! ```
//!
//! A provider permit requires committed admission and a current send gate.
//! ```compile_fail
//! fn requires_deserialize<T: serde::de::DeserializeOwned>() {}
//! requires_deserialize::<squad_core::admission::RunPermit>();
//! ```
