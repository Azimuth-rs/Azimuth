//! Binary version mapping for Geometry Dash.
//!
//! A savefile carries a `binaryVersion` marker that the game bumps when
//! the schema changes. This crate is the authoritative map between those
//! markers and `GameVersion`s — forward (version → binary) and reverse
//! (binary → versions). The `version` crate keeps a small inline map for
//! convenience; this crate holds the full table and the richer queries.
//!
//! Eventually `version::GameVersion::binary_version()` could delegate to
//! this crate, but the dependency would cycle — `version` is lower in the
//! stack. The duplication stays until the two crates can be merged or the
//! dependency direction changes.

pub mod error;
pub mod map;
pub mod parse;
pub mod serde;
pub mod types;

pub use error::{BinaryVerError, Result};
pub use map::{BinaryVersionEntry, BinaryVersionMap};
pub use types::MappingSource;
