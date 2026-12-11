//! Port map for upstream `lib/interfaces/interval-metadata.interface.ts`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntervalMetadata {
    pub timeout: u64,
}
