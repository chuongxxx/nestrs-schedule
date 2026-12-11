//! Port map for upstream `lib/enums/scheduler-type.enum.ts`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SchedulerType {
    CRON = 1,
    TIMEOUT = 2,
    INTERVAL = 3,
}
