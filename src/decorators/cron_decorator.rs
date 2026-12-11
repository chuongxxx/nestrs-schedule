//! Port map for upstream `lib/decorators/cron.decorator.ts`.
#![allow(non_snake_case)]

use crate::enums::SchedulerType;
use crate::schedule_constants::{SCHEDULE_CRON_OPTIONS, SCHEDULER_NAME, SCHEDULER_TYPE};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CronOptions {
    pub name: Option<String>,
    pub time_zone: Option<String>,
    pub utc_offset: Option<i32>,
    pub unref_timeout: Option<bool>,
    pub wait_for_completion: Option<bool>,
    pub disabled: Option<bool>,
    pub threshold: Option<u64>,
    pub initial_delay: Option<u64>,
}

impl Default for CronOptions {
    fn default() -> Self {
        Self {
            name: None,
            time_zone: None,
            utc_offset: None,
            unref_timeout: None,
            wait_for_completion: None,
            disabled: None,
            threshold: None,
            initial_delay: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CronMetadata {
    pub cron_time: String,
    pub options: CronOptions,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleMetadata {
    pub scheduler_type: SchedulerType,
    pub scheduler_name: Option<String>,
    pub metadata_key: &'static str,
    pub cron: Option<CronMetadata>,
    pub interval_timeout: Option<u64>,
    pub timeout: Option<u64>,
}

impl ScheduleMetadata {
    pub fn constants(&self) -> (&'static str, &'static str) {
        (SCHEDULER_NAME, SCHEDULER_TYPE)
    }
}

pub fn Cron(cron_time: impl Into<String>, options: Option<CronOptions>) -> ScheduleMetadata {
    let options = options.unwrap_or_default();
    ScheduleMetadata {
        scheduler_type: SchedulerType::CRON,
        scheduler_name: options.name.clone(),
        metadata_key: SCHEDULE_CRON_OPTIONS,
        cron: Some(CronMetadata {
            cron_time: cron_time.into(),
            options,
        }),
        interval_timeout: None,
        timeout: None,
    }
}
