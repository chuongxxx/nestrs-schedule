//! Port map for upstream `lib/schedule-metadata.accessor.ts`.
#![allow(non_snake_case)]

use crate::decorators::{CronMetadata, ScheduleMetadata};
use crate::enums::SchedulerType;
use crate::interfaces::{IntervalMetadata, TimeoutMetadata};

#[derive(Debug, Default, Clone)]
pub struct SchedulerMetadataAccessor;

impl SchedulerMetadataAccessor {
    pub fn new() -> Self {
        Self
    }

    pub fn getSchedulerType(&self, target: &ScheduleMetadata) -> Option<SchedulerType> {
        Some(target.scheduler_type)
    }

    pub fn getSchedulerName(&self, target: &ScheduleMetadata) -> Option<String> {
        target.scheduler_name.clone()
    }

    pub fn getTimeoutMetadata(&self, target: &ScheduleMetadata) -> Option<TimeoutMetadata> {
        target.timeout.map(|timeout| TimeoutMetadata { timeout })
    }

    pub fn getIntervalMetadata(&self, target: &ScheduleMetadata) -> Option<IntervalMetadata> {
        target
            .interval_timeout
            .map(|timeout| IntervalMetadata { timeout })
    }

    pub fn getCronMetadata(&self, target: &ScheduleMetadata) -> Option<CronMetadata> {
        target.cron.clone()
    }
}
