//! String parsing for `GameVersion`.

use std::str::FromStr;

use crate::game_version::{GameFamily, GameVersion};
use crate::types::VersionParseError;

impl FromStr for GameVersion {
    type Err = VersionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.is_empty() {
            return Err(VersionParseError::BadVersion(s.to_string()));
        }

        // Optional "<family>:" prefix for spinoffs.
        let (family, rest) = if let Some((fam, rest)) = s.split_once(':') {
            let family = match fam.to_ascii_lowercase().as_str() {
                "geometry-dash" | "geometrydash" | "gd" => GameFamily::GeometryDash,
                "meltdown" => GameFamily::Meltdown,
                "subzero" => GameFamily::Subzero,
                "world" => GameFamily::World,
                "lite" => GameFamily::Lite,
                _ => return Err(VersionParseError::BadVersion(s.to_string())),
            };
            (family, rest)
        } else {
            (GameFamily::GeometryDash, s)
        };

        // "<major>.<minor>"
        let (major_s, minor_s) = rest
            .split_once('.')
            .ok_or_else(|| VersionParseError::BadVersion(s.to_string()))?;

        let bad = || VersionParseError::BadVersion(s.to_string());
        let major: u32 = major_s.parse().map_err(|_| bad())?;
        let minor: u32 = minor_s.parse().map_err(|_| bad())?;

        Ok(GameVersion::with_family(family, major, minor))
    }
}
