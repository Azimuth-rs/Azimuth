//! Supporting types for the binary-version map.

use serde::{Deserialize, Serialize};

/// Where a mapping entry came from — helps distinguish confirmed
/// entries from guesses when a save fails to decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum MappingSource {
    /// Documented in the community gddocs
    /// (https://wyliemaster.github.io/gddocs).
    Gddocs,
    /// Verified against real save files during development.
    Verified,
    /// Inferred from version history; not yet confirmed.
    Inferred,
}
