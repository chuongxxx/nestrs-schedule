//! Port map for upstream `lib/schedule.module.ts`.
#![allow(non_snake_case)]

use crate::interfaces::{
    ScheduleModuleAsyncOptions, ScheduleModuleOptions, ScheduleModuleOptionsPatch,
};
use crate::schedule_constants::SCHEDULE_MODULE_OPTIONS;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderKind {
    Class,
    Value,
    Factory,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    pub provide: String,
    pub kind: ProviderKind,
    pub use_value: Option<ScheduleModuleOptions>,
    pub inject: Vec<String>,
}

impl Provider {
    pub fn class(provide: impl Into<String>) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Class,
            use_value: None,
            inject: Vec::new(),
        }
    }

    pub fn value(provide: impl Into<String>, value: ScheduleModuleOptions) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Value,
            use_value: Some(value),
            inject: Vec::new(),
        }
    }

    pub fn factory(
        provide: impl Into<String>,
        value: ScheduleModuleOptions,
        inject: Vec<String>,
    ) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Factory,
            use_value: Some(value),
            inject,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DynamicModule {
    pub global: bool,
    pub module: String,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<String>,
}

impl DynamicModule {
    pub fn schedule_options(&self) -> Option<ScheduleModuleOptions> {
        self.providers
            .iter()
            .find(|provider| provider.provide == SCHEDULE_MODULE_OPTIONS)
            .and_then(|provider| provider.use_value)
    }
}

pub struct ScheduleModule;

impl ScheduleModule {
    pub fn forRoot(options: Option<ScheduleModuleOptionsPatch>) -> DynamicModule {
        let options_with_defaults = ScheduleModuleOptions::merge(options);
        DynamicModule {
            global: true,
            module: "ScheduleModule".to_string(),
            imports: Vec::new(),
            providers: vec![
                Provider::class("ScheduleExplorer"),
                Provider::class("SchedulerRegistry"),
                Provider::value(SCHEDULE_MODULE_OPTIONS, options_with_defaults),
            ],
            exports: vec!["SchedulerRegistry".to_string()],
        }
    }

    pub fn forRootAsync(options: ScheduleModuleAsyncOptions) -> DynamicModule {
        DynamicModule {
            global: true,
            module: "ScheduleModule".to_string(),
            imports: options.imports.clone(),
            providers: {
                let mut providers = vec![
                    Provider::class("ScheduleExplorer"),
                    Provider::class("SchedulerRegistry"),
                ];
                providers.extend(Self::createAsyncProviders(options));
                providers
            },
            exports: vec!["SchedulerRegistry".to_string()],
        }
    }

    fn createAsyncProviders(options: ScheduleModuleAsyncOptions) -> Vec<Provider> {
        if options.use_existing.is_some() || options.use_factory {
            return vec![Self::createAsyncOptionsProvider(options)];
        }

        let use_class = options.use_class.clone().unwrap_or_default();
        vec![
            Self::createAsyncOptionsProvider(options),
            Provider::class(use_class),
        ]
    }

    fn createAsyncOptionsProvider(options: ScheduleModuleAsyncOptions) -> Provider {
        let value = ScheduleModuleOptions::merge(options.options);
        Provider::factory(SCHEDULE_MODULE_OPTIONS, value, options.inject)
    }
}
