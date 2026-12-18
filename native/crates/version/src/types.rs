//! Small supporting types for the version crate.

use std::fmt;
use std::str::FromStr;

use thiserror::Error;

/// A Geometry Dash savefile binary version marker.
///
/// Bumped when the savefile schema changes in a way the game — and our
/// parsers — must detect. Examples: 27 for 2.1, 47 for 2.2, 48 for 2.2+.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BinaryVersion(pub u32);

impl BinaryVersion {
    pub const fn new(n: u32) -> Self {
        Self(n)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

impl fmt::Display for BinaryVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for BinaryVersion {
    type Err = VersionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.trim()
            .parse::<u32>()
            .map(BinaryVersion)
            .map_err(|_| VersionParseError::BadBinaryVersion(s.to_string()))
    }
}

/// Release channel for a version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Channel {
    /// Public stable release.
    Stable,
    /// Public beta release.
    Beta,
    /// Internal alpha / pre-release.
    Alpha,
}

impl Channel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Channel::Stable => "stable",
            Channel::Beta => "beta",
            Channel::Alpha => "alpha",
        }
    }
}

impl fmt::Display for Channel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Channel {
    type Err = VersionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "stable" | "release" => Ok(Channel::Stable),
            "beta" => Ok(Channel::Beta),
            "alpha" => Ok(Channel::Alpha),
            _ => Err(VersionParseError::BadChannel(s.to_string())),
        }
    }
}

/// A calendar release date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReleaseDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl ReleaseDate {
    pub const fn new(year: u16, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }
}

impl fmt::Display for ReleaseDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for ReleaseDate {
    type Err = VersionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split('-').collect();
        if parts.len() != 3 {
            return Err(VersionParseError::BadDate(s.to_string()));
        }
        let bad = || VersionParseError::BadDate(s.to_string());
        let year: u16 = parts[0].parse().map_err(|_| bad())?;
        let month: u8 = parts[1].parse().map_err(|_| bad())?;
        let day: u8 = parts[2].parse().map_err(|_| bad())?;
        if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
            return Err(bad());
        }
        Ok(Self { year, month, day })
    }
}

/// Errors from parsing individual version-related scalars.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum VersionParseError {
    #[error("bad version string: {0}")]
    BadVersion(String),
    #[error("bad binary version: {0}")]
    BadBinaryVersion(String),
    #[error("bad channel: {0}")]
    BadChannel(String),
    #[error("bad date: {0}")]
    BadDate(String),
  }
