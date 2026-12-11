//! Port map for upstream `lib/scheduler.orchestrator.ts`.
#![allow(non_snake_case)]

use crate::decorators::CronOptions;
use crate::scheduler_registry::{
    CronJob, IntervalRef, ScheduleResult, SchedulerRegistry, TimeoutRef,
};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronJobOptions {
    pub target: String,
    pub options: CronOptions,
    pub cron_time: String,
    pub ref_job: Option<CronJob>,
    pub initial_delay_ref: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntervalOptions {
    pub target: String,
    pub timeout: u64,
    pub ref_interval: Option<IntervalRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeoutOptions {
    pub target: String,
    pub timeout: u64,
    pub ref_timeout: Option<TimeoutRef>,
}

#[derive(Debug, Default, Clone)]
pub struct SchedulerOrchestrator {
    pub scheduler_registry: SchedulerRegistry,
    cron_jobs: HashMap<String, CronJobOptions>,
    timeouts: HashMap<String, TimeoutOptions>,
    intervals: HashMap<String, IntervalOptions>,
    next_id: u64,
}

impl SchedulerOrchestrator {
    pub fn new(scheduler_registry: SchedulerRegistry) -> Self {
        Self {
            scheduler_registry,
            ..Self::default()
        }
    }

    pub fn onApplicationBootstrap(&mut self) -> ScheduleResult<()> {
        self.mountTimeouts()?;
        self.mountIntervals()?;
        self.mountCron()?;
        Ok(())
    }

    pub fn beforeApplicationShutdown(&mut self) -> ScheduleResult<()> {
        self.clearTimeouts()?;
        self.clearIntervals()?;
        self.closeCronJobs()?;
        Ok(())
    }

    pub fn mountIntervals(&mut self) -> ScheduleResult<()> {
        for (key, options) in self.intervals.iter_mut() {
            let interval_ref = IntervalRef {
                timeout: options.timeout,
            };
            options.ref_interval = Some(interval_ref.clone());
            self.scheduler_registry
                .addInterval(key.clone(), interval_ref)?;
        }
        Ok(())
    }

    pub fn mountTimeouts(&mut self) -> ScheduleResult<()> {
        for (key, options) in self.timeouts.iter_mut() {
            let timeout_ref = TimeoutRef {
                timeout: options.timeout,
            };
            options.ref_timeout = Some(timeout_ref.clone());
            self.scheduler_registry
                .addTimeout(key.clone(), timeout_ref)?;
        }
        Ok(())
    }

    pub fn mountCron(&mut self) -> ScheduleResult<()> {
        for (key, options) in self.cron_jobs.iter_mut() {
            let mut cron_job = CronJob::new(options.cron_time.clone())?;
            cron_job.disabled = options.options.disabled.unwrap_or(false);
            cron_job.initial_delay = options.options.initial_delay;
            if !cron_job.disabled && cron_job.initial_delay.is_none() {
                cron_job.start();
            }
            options.ref_job = Some(cron_job.clone());
            options.initial_delay_ref = cron_job.initial_delay;
            self.scheduler_registry.addCronJob(key.clone(), cron_job)?;
        }
        Ok(())
    }

    pub fn clearTimeouts(&mut self) -> ScheduleResult<()> {
        for key in self.scheduler_registry.getTimeouts() {
            self.scheduler_registry.deleteTimeout(&key)?;
        }
        Ok(())
    }

    pub fn clearIntervals(&mut self) -> ScheduleResult<()> {
        for key in self.scheduler_registry.getIntervals() {
            self.scheduler_registry.deleteInterval(&key)?;
        }
        Ok(())
    }

    pub fn closeCronJobs(&mut self) -> ScheduleResult<()> {
        let keys: Vec<String> = self
            .scheduler_registry
            .getCronJobs()
            .keys()
            .cloned()
            .collect();
        for key in keys {
            self.scheduler_registry.deleteCronJob(&key)?;
        }
        Ok(())
    }

    pub fn addTimeout(
        &mut self,
        method_ref: impl Into<String>,
        timeout: u64,
        name: Option<String>,
    ) -> String {
        let name = name.unwrap_or_else(|| self.next_name());
        self.timeouts.insert(
            name.clone(),
            TimeoutOptions {
                target: method_ref.into(),
                timeout,
                ref_timeout: None,
            },
        );
        name
    }

    pub fn addInterval(
        &mut self,
        method_ref: impl Into<String>,
        timeout: u64,
        name: Option<String>,
    ) -> String {
        let name = name.unwrap_or_else(|| self.next_name());
        self.intervals.insert(
            name.clone(),
            IntervalOptions {
                target: method_ref.into(),
                timeout,
                ref_interval: None,
            },
        );
        name
    }

    pub fn addCron(
        &mut self,
        method_ref: impl Into<String>,
        mut options: CronOptions,
        cron_time: impl Into<String>,
    ) -> String {
        let name = options.name.take().unwrap_or_else(|| self.next_name());
        self.cron_jobs.insert(
            name.clone(),
            CronJobOptions {
                target: method_ref.into(),
                options,
                cron_time: cron_time.into(),
                ref_job: None,
                initial_delay_ref: None,
            },
        );
        name
    }

    fn next_name(&mut self) -> String {
        self.next_id += 1;
        format!("scheduler-{}", self.next_id)
    }
}
