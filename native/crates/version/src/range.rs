//! Inclusive version ranges.

use crate::game_version::GameVersion;

/// An inclusive range of versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionRange {
    pub start: GameVersion,
    pub end: GameVersion,
}

impl VersionRange {
    /// Construct an inclusive range. Panics if `start > end`.
    pub fn new(start: GameVersion, end: GameVersion) -> Self {
        assert!(start <= end, "VersionRange start must be <= end");
        Self { start, end }
    }

    /// Construct a single-version range (`start == end`).
    pub const fn single(v: GameVersion) -> Self {
        Self { start: v, end: v }
    }

    /// `true` if `v` falls within this range (inclusive on both ends).
    pub fn contains(&self, v: GameVersion) -> bool {
        self.start <= v && v <= self.end
    }

    /// `true` if the two ranges overlap anywhere.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.start <= other.end && other.start <= self.end
    }
}
