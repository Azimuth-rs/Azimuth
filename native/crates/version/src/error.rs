//! Crate-level error type for the version crate.

use thiserror::Error;

use crate::types::VersionParseError;

/// Something went wrong in the version crate.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum VersionError {
    /// A version string could not be parsed.
    #[error("invalid version string: {0}")]
    InvalidVersion(String),

    /// A version parsed but is not one this build knows about.
    #[error("unknown version: {0}")]
    UnknownVersion(String),

    /// A version is known but not supported in the current context.
    #[error("unsupported version: {0}")]
    UnsupportedVersion(String),

    /// The version's release channel is not valid.
    #[error("invalid channel: {0}")]
    InvalidChannel(String),

    /// A release date could not be parsed or is invalid.
    #[error("invalid release date: {0}")]
    InvalidDate(String),

    /// A binary version marker could not be parsed.
    #[error("invalid binary version: {0}")]
    InvalidBinaryVersion(String),

    /// Underlying parse error from a type constructor.
    #[error(transparent)]
    Parse(#[from] VersionParseError),

    /// Serialization failure (for registry / launch-manifest files).
    #[error("serde error: {0}")]
    Serde(String),

    /// I/O failure when reading or writing files.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Convenience result alias used throughout the crate.
pub type Result<T> = std::result::Result<T, VersionError>;
