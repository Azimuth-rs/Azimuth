//! Error type for the `binaryver` crate.

use thiserror::Error;
use version::{BinaryVersion, GameVersion};

/// Something went wrong in the binary-version map.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum BinaryVerError {
    /// The pair `(version, binary)` is not present in the map.
    #[error("binary version {binary} does not match game version {version}")]
    Mismatch {
        version: GameVersion,
        binary: BinaryVersion,
    },

    /// A game version has no entry in the map.
    #[error("game version {0} has no known binary version")]
    UnknownVersion(GameVersion),

    /// A binary version maps to no known game version.
    #[error("binary version {0} maps to no known game version")]
    UnknownBinary(BinaryVersion),

    /// A string could not be parsed as a mapping or tag.
    #[error("parse error: {0}")]
    Parse(String),
}

/// Convenience result alias.
pub type Result<T> = std::result::Result<T, BinaryVerError>;
