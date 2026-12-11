//! Port map for upstream `lib/interfaces/schedule-module-options.interface.ts`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleModuleOptions {
    pub cron_jobs: bool,
    pub intervals: bool,
    pub timeouts: bool,
}

impl Default for ScheduleModuleOptions {
    fn default() -> Self {
        Self {
            cron_jobs: true,
            intervals: true,
            timeouts: true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleModuleOptionsPatch {
    pub cron_jobs: Option<bool>,
    pub intervals: Option<bool>,
    pub timeouts: Option<bool>,
}

impl ScheduleModuleOptions {
    pub fn merge(options: Option<ScheduleModuleOptionsPatch>) -> Self {
        let defaults = Self::default();
        match options {
            Some(options) => Self {
                cron_jobs: options.cron_jobs.unwrap_or(defaults.cron_jobs),
                intervals: options.intervals.unwrap_or(defaults.intervals),
                timeouts: options.timeouts.unwrap_or(defaults.timeouts),
            },
            None => defaults,
        }
    }
}

pub trait ScheduleModuleOptionsFactory {
    fn createScheduleOptions(&self) -> ScheduleModuleOptionsPatch;
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleModuleAsyncOptions {
    pub imports: Vec<String>,
    pub inject: Vec<String>,
    pub use_existing: Option<String>,
    pub use_class: Option<String>,
    pub use_factory: bool,
    pub options: Option<ScheduleModuleOptionsPatch>,
}
