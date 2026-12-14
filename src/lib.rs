//! Rust port of `@nestjs/schedule`.
//!
//! Source baseline: `schedule-upstream` package `@nestjs/schedule` 6.1.2.
//!
//! Upstream NestJS schedule relies on decorators, reflection metadata,
//! discovery scanning, Node timers, and the npm `cron` package. This crate
//! keeps the same module/provider/registry/orchestrator concepts traceable
//! while exposing Rust-native descriptors and explicit registration APIs.

#![allow(non_snake_case, non_camel_case_types)]

extern crate self as schedule;

pub mod decorators;
pub mod enums;
pub mod interfaces;
pub mod schedule_constants;
pub mod schedule_explorer;
pub mod schedule_messages;
pub mod schedule_metadata_accessor;
pub mod schedule_module;
#[doc(hidden)]
pub mod scheduler;
#[doc(hidden)]
pub use inventory;
pub use scheduler::Scheduler;
pub mod scheduler_orchestrator;
pub mod scheduler_registry;

pub use decorators::{Cron, CronOptions, Interval, Timeout};
pub use enums::CronExpression;
pub use interfaces::{
    ScheduleModuleAsyncOptions, ScheduleModuleOptions, ScheduleModuleOptionsFactory,
    ScheduleModuleOptionsPatch,
};
pub use schedule_macros::Schedule;
pub use schedule_module::{DynamicModule, Provider, ProviderKind, ScheduleModule};
pub use scheduler_registry::{
    CronJob, IntervalRef, ScheduleError, ScheduleResult, SchedulerRegistry, TimeoutRef,
};
