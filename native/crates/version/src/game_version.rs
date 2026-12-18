//! The `GameVersion` type — the Geometry Dash versioning.

use std::cmp::Ordering;
use std::fmt;

use crate::types::{BinaryVersion, Channel, ReleaseDate};

/// Which Geometry Dash product a version belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GameFamily {
    GeometryDash,
    Meltdown,
    Subzero,
    World,
    Lite,
}

impl GameFamily {
    pub const fn as_str(self) -> &'static str {
        match self {
            GameFamily::GeometryDash => "geometry-dash",
            GameFamily::Meltdown => "meltdown",
            GameFamily::Subzero => "subzero",
            GameFamily::World => "world",
            GameFamily::Lite => "lite",
        }
    }
}

impl fmt::Display for GameFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A Geometry Dash version — e.g. `1.0`, `1.9`, `2.0`, `2.1`, `2.11`,
/// `2.2`, `2.209`, `2.2091`.
///
/// The version format is `<major>.<minor>`, where `minor` can be a
/// multi-digit number — 2.201, 2.209, 2.2091 are all distinct versions.
/// Ordering compares `(major, minor)` numerically, which puts 2.2091
/// after 2.209, and both after 2.201. Spinoffs are prefixed:
/// `<family>:<major>.<minor>`, e.g. `meltdown:2.2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameVersion {
    family: GameFamily,
    major: u32,
    minor: u32,
}

impl GameVersion {
    /// Construct a mainline Geometry Dash version.
    pub const fn new(major: u32, minor: u32) -> Self {
        Self {
            family: GameFamily::GeometryDash,
            major,
            minor,
        }
    }

    /// Construct any `(family, major, minor)` triple.
    pub const fn with_family(family: GameFamily, major: u32, minor: u32) -> Self {
        Self {
            family,
            major,
            minor,
        }
    }

    pub const fn family(self) -> GameFamily {
        self.family
    }

    pub const fn major(self) -> u32 {
        self.major
    }

    pub const fn minor(self) -> u32 {
        self.minor
    }

    /// `true` if this is a mainline Geometry Dash version.
    pub const fn is_mainline(self) -> bool {
        matches!(self.family, GameFamily::GeometryDash)
    }

    /// `true` if this is one of the spinoffs.
    pub const fn is_spinoff(self) -> bool {
        !self.is_mainline()
    }

    /// The binary savefile version marker for this release, if known.
    ///
    /// The mappings below are the ones we can state with confidence.
    /// Additional mappings are added as the `binaryver` crate verifies
    /// them against real save files — `None` means "not mapped yet",
    /// not "no marker".
    pub const fn binary_version(self) -> Option<BinaryVersion> {
        if !self.is_mainline() {
            return None;
        }
        match (self.major, self.minor) {
            (2, 1) | (2, 11) => Some(BinaryVersion(27)),
            (2, 2) => Some(BinaryVersion(47)),
            (2, 201..=209) | (2, 2091) => Some(BinaryVersion(48)),
            _ => None,
        }
    }

    /// The release date for this release, if known.
    pub const fn release_date(self) -> Option<ReleaseDate> {
        if !self.is_mainline() {
            return None;
        }
        match (self.major, self.minor) {
            (1, 0) => Some(ReleaseDate::new(2013, 8, 13)),
            (2, 0) => Some(ReleaseDate::new(2015, 9, 5)),
            (2, 1) => Some(ReleaseDate::new(2017, 1, 16)),
            (2, 2) => Some(ReleaseDate::new(2023, 12, 19)),
            _ => None,
        }
    }

    /// Release channel — everything RobTop has ever shipped has been
    /// a stable release in the sense used here.
    pub const fn channel(self) -> Channel {
        Channel::Stable
    }
}

impl fmt::Display for GameVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_mainline() {
            write!(f, "{}.{}", self.major, self.minor)
        } else {
            write!(f, "{}:{}.{}", self.family.as_str(), self.major, self.minor)
        }
    }
}

fn family_rank(f: GameFamily) -> u8 {
    match f {
        GameFamily::GeometryDash => 0,
        GameFamily::Meltdown => 1,
        GameFamily::Subzero => 2,
        GameFamily::World => 3,
        GameFamily::Lite => 4,
    }
}

impl Ord for GameVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        family_rank(self.family)
            .cmp(&family_rank(other.family))
            .then(self.major.cmp(&other.major))
            .then(self.minor.cmp(&other.minor))
    }
}

impl PartialOrd for GameVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
  }
