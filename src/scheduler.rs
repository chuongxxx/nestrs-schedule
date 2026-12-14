use crate::{CronJob, IntervalRef, SchedulerRegistry, TimeoutRef};
use std::{
    collections::HashMap,
    future::Future,
    str::FromStr,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::task::JoinHandle;

#[derive(Default)]
pub struct Scheduler {
    state: Mutex<SchedulerState>,
}

#[derive(Default)]
struct SchedulerState {
    registry: Arc<Mutex<SchedulerRegistry>>,
    tasks: HashMap<String, (Kind, JoinHandle<()>)>,
    closed: bool,
}

#[derive(Clone, Copy)]
enum Kind {
    Interval,
    Timeout,
    Cron,
}

impl Scheduler {
    pub(crate) fn with_registry(registry: Arc<Mutex<SchedulerRegistry>>) -> Self {
        Self {
            state: Mutex::new(SchedulerState {
                registry,
                ..Default::default()
            }),
        }
    }

    pub fn interval<F, Fut>(&self, name: &str, period: Duration, work: F) -> Result<(), String>
    where
        F: Fn() -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        if period.is_zero() {
            return Err("schedule interval must be positive".into());
        }
        let mut state = self.reserve(name)?;
        state
            .registry
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .addInterval(
                name,
                IntervalRef {
                    timeout: millis(period),
                },
            )
            .map_err(|error| error.to_string())?;
        let task = tokio::spawn(async move {
            let mut timer = tokio::time::interval(period);
            timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            timer.tick().await;
            loop {
                timer.tick().await;
                work().await;
            }
        });
        state.tasks.insert(name.into(), (Kind::Interval, task));
        Ok(())
    }

    pub fn timeout<Fut>(&self, name: &str, delay: Duration, work: Fut) -> Result<(), String>
    where
        Fut: Future<Output = ()> + Send + 'static,
    {
        let mut state = self.reserve(name)?;
        state
            .registry
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .addTimeout(
                name,
                TimeoutRef {
                    timeout: millis(delay),
                },
            )
            .map_err(|error| error.to_string())?;
        let task = tokio::spawn(async move {
            tokio::time::sleep(delay).await;
            work.await;
        });
        state.tasks.insert(name.into(), (Kind::Timeout, task));
        Ok(())
    }

    pub fn cron<F, Fut>(&self, name: &str, expression: &str, work: F) -> Result<(), String>
    where
        F: Fn() -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let mut state = self.reserve(name)?;
        let schedule = cron::Schedule::from_str(expression).map_err(|err| err.to_string())?;
        let mut job = CronJob::new(expression).map_err(|err| err.to_string())?;
        job.start();
        state
            .registry
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .addCronJob(name, job)
            .map_err(|err| err.to_string())?;
        let task = tokio::spawn(async move {
            while let Some(next) = schedule.upcoming(chrono::Utc).next() {
                if let Ok(delay) = (next - chrono::Utc::now()).to_std() {
                    tokio::time::sleep(delay).await;
                    work().await;
                }
            }
        });
        state.tasks.insert(name.into(), (Kind::Cron, task));
        Ok(())
    }

    fn reserve(&self, name: &str) -> Result<std::sync::MutexGuard<'_, SchedulerState>, String> {
        tokio::runtime::Handle::try_current().map_err(|err| err.to_string())?;
        let state = self.state.lock().unwrap_or_else(|err| err.into_inner());
        if state.closed || name.is_empty() || state.tasks.contains_key(name) {
            return Err("scheduler closed or job name already registered".into());
        }
        Ok(state)
    }

    pub async fn stop(&self, name: &str) -> bool {
        let task = {
            let mut state = self.state.lock().unwrap_or_else(|err| err.into_inner());
            let Some((kind, task)) = state.tasks.remove(name) else {
                return false;
            };
            match kind {
                Kind::Interval => {
                    let _ = state
                        .registry
                        .lock()
                        .unwrap_or_else(|error| error.into_inner())
                        .deleteInterval(name);
                }
                Kind::Timeout => {
                    let _ = state
                        .registry
                        .lock()
                        .unwrap_or_else(|error| error.into_inner())
                        .deleteTimeout(name);
                }
                Kind::Cron => {
                    let _ = state
                        .registry
                        .lock()
                        .unwrap_or_else(|error| error.into_inner())
                        .deleteCronJob(name);
                }
            }
            task.abort();
            task
        };
        let _ = task.await;
        true
    }

    pub async fn shutdown(&self) {
        let tasks = {
            let mut state = self.state.lock().unwrap_or_else(|err| err.into_inner());
            state.closed = true;
            *state
                .registry
                .lock()
                .unwrap_or_else(|error| error.into_inner()) = SchedulerRegistry::new();
            std::mem::take(&mut state.tasks)
        };
        for (_, task) in tasks.values() {
            task.abort();
        }
        for (_, task) in tasks.into_values() {
            let _ = task.await;
        }
    }
}

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}
