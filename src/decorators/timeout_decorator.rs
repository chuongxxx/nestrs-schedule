//! Port map for upstream `lib/decorators/timeout.decorator.ts`.
#![allow(non_snake_case)]

use super::cron_decorator::ScheduleMetadata;
use crate::enums::SchedulerType;
use crate::schedule_constants::SCHEDULE_TIMEOUT_OPTIONS;

pub fn Timeout(timeout: u64) -> ScheduleMetadata {
    TimeoutNamed(None, timeout)
}

pub fn TimeoutNamed(name: Option<String>, timeout: u64) -> ScheduleMetadata {
    ScheduleMetadata {
        scheduler_type: SchedulerType::TIMEOUT,
        scheduler_name: name,
        metadata_key: SCHEDULE_TIMEOUT_OPTIONS,
        cron: None,
        interval_timeout: None,
        timeout: Some(timeout),
    }
}
