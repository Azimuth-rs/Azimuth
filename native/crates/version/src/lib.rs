//! Geometry Dash version model.
//!
//! Covers the full release line — 1.0 through 2.2091 — plus the spinoffs
//! (Meltdown, Subzero, World, Lite). This crate is the single source of
//! truth for "what versions exist"; every other crate in the workspace
//! depends on it.

pub mod error;
pub mod game_version;
pub mod parse;
pub mod range;
pub mod serde;
pub mod types;

pub use error::{Result, VersionError};
pub use game_version::{GameFamily, GameVersion};
pub use range::VersionRange;
pub use types::{BinaryVersion, Channel, ReleaseDate, VersionParseError};
