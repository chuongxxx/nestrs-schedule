//! Port map for upstream `lib/interfaces/timeout-metadata.interface.ts`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeoutMetadata {
    pub timeout: u64,
}
