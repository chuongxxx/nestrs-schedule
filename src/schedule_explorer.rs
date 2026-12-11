//! Port map for upstream `lib/schedule.explorer.ts`.
#![allow(non_snake_case)]

use crate::decorators::ScheduleMetadata;
use crate::enums::SchedulerType;
use crate::interfaces::ScheduleModuleOptions;
use crate::schedule_metadata_accessor::SchedulerMetadataAccessor;
use crate::scheduler_orchestrator::SchedulerOrchestrator;
use crate::scheduler_registry::ScheduleResult;

#[derive(Debug, Clone)]
pub struct DiscoveredMethod {
    pub name: String,
    pub metadata: ScheduleMetadata,
    pub is_dependency_tree_static: bool,
}

#[derive(Debug, Clone)]
pub struct ScheduleExplorer {
    pub module_options: ScheduleModuleOptions,
    pub scheduler_orchestrator: SchedulerOrchestrator,
    pub metadata_accessor: SchedulerMetadataAccessor,
    warnings: Vec<String>,
}

impl ScheduleExplorer {
    pub fn new(
        module_options: ScheduleModuleOptions,
        scheduler_orchestrator: SchedulerOrchestrator,
    ) -> Self {
        Self {
            module_options,
            scheduler_orchestrator,
            metadata_accessor: SchedulerMetadataAccessor::new(),
            warnings: Vec::new(),
        }
    }

    pub fn onModuleInit(
        &mut self,
        methods: impl IntoIterator<Item = DiscoveredMethod>,
    ) -> ScheduleResult<()> {
        self.explore(methods)
    }

    pub fn explore(
        &mut self,
        methods: impl IntoIterator<Item = DiscoveredMethod>,
    ) -> ScheduleResult<()> {
        for method in methods {
            if method.is_dependency_tree_static {
                self.lookupSchedulers(method)?;
            } else {
                self.warnForNonStaticProviders(method);
            }
        }
        Ok(())
    }

    pub fn lookupSchedulers(&mut self, method: DiscoveredMethod) -> ScheduleResult<()> {
        match self.metadata_accessor.getSchedulerType(&method.metadata) {
            Some(SchedulerType::CRON) if self.module_options.cron_jobs => {
                if let Some(cron) = self.metadata_accessor.getCronMetadata(&method.metadata) {
                    self.scheduler_orchestrator
                        .addCron(method.name, cron.options, cron.cron_time);
                }
            }
            Some(SchedulerType::TIMEOUT) if self.module_options.timeouts => {
                if let Some(timeout) = self.metadata_accessor.getTimeoutMetadata(&method.metadata) {
                    self.scheduler_orchestrator.addTimeout(
                        method.name,
                        timeout.timeout,
                        self.metadata_accessor.getSchedulerName(&method.metadata),
                    );
                }
            }
            Some(SchedulerType::INTERVAL) if self.module_options.intervals => {
                if let Some(interval) = self.metadata_accessor.getIntervalMetadata(&method.metadata)
                {
                    self.scheduler_orchestrator.addInterval(
                        method.name,
                        interval.timeout,
                        self.metadata_accessor.getSchedulerName(&method.metadata),
                    );
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub fn warnForNonStaticProviders(&mut self, method: DiscoveredMethod) {
        match self.metadata_accessor.getSchedulerType(&method.metadata) {
            Some(SchedulerType::CRON) if self.module_options.cron_jobs => self
                .warnings
                .push(format!("Cannot register cron job \"{}\" because it is defined in a non static provider.", method.name)),
            Some(SchedulerType::TIMEOUT) if self.module_options.timeouts => self
                .warnings
                .push(format!("Cannot register timeout \"{}\" because it is defined in a non static provider.", method.name)),
            Some(SchedulerType::INTERVAL) if self.module_options.intervals => self
                .warnings
                .push(format!("Cannot register interval \"{}\" because it is defined in a non static provider.", method.name)),
            _ => {}
        }
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }
}
