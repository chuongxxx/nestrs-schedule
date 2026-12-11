//! Port map for upstream `lib/decorators/interval.decorator.ts`.
#![allow(non_snake_case)]

use super::cron_decorator::ScheduleMetadata;
use crate::enums::SchedulerType;
use crate::schedule_constants::SCHEDULE_INTERVAL_OPTIONS;

pub fn Interval(timeout: u64) -> ScheduleMetadata {
    IntervalNamed(None, timeout)
}

pub fn IntervalNamed(name: Option<String>, timeout: u64) -> ScheduleMetadata {
    ScheduleMetadata {
        scheduler_type: SchedulerType::INTERVAL,
        scheduler_name: name,
        metadata_key: SCHEDULE_INTERVAL_OPTIONS,
        cron: None,
        interval_timeout: Some(timeout),
        timeout: None,
    }
}
