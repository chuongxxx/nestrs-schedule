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

#[derive(Default)]
pub struct ScheduleModule;

use crate::{Scheduler, SchedulerRegistry, schedule_explorer::ScheduleExplorer};
use nest_core::{
    discovery::{DiscoveryModule, DiscoveryService},
    hooks::NativeLifecycle,
    injector::{
        instance_wrapper::{
            DependencySpec, InjectionToken, Instance, NativeConstructor, Provider as CoreProvider,
        },
        module::ProviderRegistration,
    },
    interfaces::module_definition_interface::{
        AsyncModuleOptions, IntoModuleDefinition, ModuleDefinition, ModuleMetadata, NativeProvider,
    },
};
use std::sync::{Arc, Mutex};

impl IntoModuleDefinition for DynamicModule {
    fn into_module_definition(self) -> Result<ModuleDefinition, String> {
        let options = self
            .providers
            .iter()
            .find(|provider| provider.provide == SCHEDULE_MODULE_OPTIONS);
        let Some(Provider {
            kind: ProviderKind::Value,
            use_value: Some(options),
            ..
        }) = options
        else {
            return Err("ScheduleModule.forRootAsync requires a typed AsyncModuleOptions factory for Core imports".into());
        };
        let mut module = ScheduleModule::native_metadata();
        module.providers.push(NativeProvider::value(
            InjectionToken::named(SCHEDULE_MODULE_OPTIONS),
            "ScheduleModuleOptions",
            Arc::new(*options),
        ));
        Ok(ModuleDefinition::dynamic_module(module))
    }
}

pub trait ScheduleRootOptions {
    type Output;
    fn register(self) -> Self::Output;
}

impl ScheduleRootOptions for ScheduleModuleAsyncOptions {
    type Output = DynamicModule;
    fn register(self) -> Self::Output {
        ScheduleModule::legacy_for_root_async(self)
    }
}

impl ScheduleRootOptions for AsyncModuleOptions<ScheduleModuleOptionsPatch> {
    type Output = ModuleDefinition;
    fn register(self) -> Self::Output {
        ScheduleModule::native_metadata().registerAsync(
            InjectionToken::named(SCHEDULE_MODULE_OPTIONS),
            self.map(|patch| ScheduleModuleOptions::merge(Some(patch))),
        )
    }
}

impl ScheduleModule {
    fn native_metadata() -> ModuleMetadata {
        let mut module = ModuleMetadata::new::<Self>("ScheduleModule");
        module.global = true;
        module.imports.push(DiscoveryModule::definition());
        let registry = Arc::new(Mutex::new(SchedulerRegistry::new()));
        let registry_token = InjectionToken::of::<Mutex<SchedulerRegistry>>();
        let scheduler_token = InjectionToken::of::<Scheduler>();
        let options = InjectionToken::named(SCHEDULE_MODULE_OPTIONS);
        let discovery = InjectionToken::of::<DiscoveryService>();
        let bootstrap_deps = vec![options.clone(), discovery, scheduler_token.clone()];
        module.providers = vec![
            NativeProvider::value(
                registry_token.clone(),
                "SchedulerRegistry",
                registry.clone(),
            ),
            NativeProvider::value(
                scheduler_token.clone(),
                "Scheduler",
                Arc::new(Scheduler::with_registry(registry)),
            )
            .with_lifecycle(NativeLifecycle {
                beforeApplicationShutdown: Some(Arc::new(|instance, _| {
                    Box::pin(async move {
                        let scheduler = instance
                            .downcast::<Scheduler>()
                            .map_err(|_| "invalid scheduler")?;
                        scheduler.shutdown().await;
                        Ok(())
                    })
                })),
                ..Default::default()
            }),
            NativeProvider::new(ProviderRegistration::custom(
                InjectionToken::of::<ScheduleExplorer>(),
                "ScheduleExplorer",
                CoreProvider::Factory {
                    inject: vec![options.clone()],
                },
            ))
            .with_constructor(NativeConstructor::sync(
                vec![DependencySpec::required(options)],
                |args| {
                    let options = args
                        .into_iter()
                        .next()
                        .flatten()
                        .ok_or("missing schedule options")?
                        .downcast::<ScheduleModuleOptions>()
                        .map_err(|_| "invalid schedule options")?;
                    Ok(Arc::new(ScheduleExplorer::new(*options, Default::default())) as Instance)
                },
            )),
        ];
        module.providers.push(
            NativeProvider::new(ProviderRegistration::custom(
                InjectionToken::of::<ScheduleBootstrap>(),
                "ScheduleBootstrap",
                CoreProvider::Factory {
                    inject: bootstrap_deps.clone(),
                },
            ))
            .with_constructor(NativeConstructor::sync(
                bootstrap_deps
                    .into_iter()
                    .map(DependencySpec::required)
                    .collect(),
                |args| {
                    let mut args = args.into_iter();
                    let options =
                        bootstrap_dependency::<ScheduleModuleOptions>(args.next().flatten())?;
                    let discovery =
                        bootstrap_dependency::<DiscoveryService>(args.next().flatten())?;
                    let scheduler = bootstrap_dependency::<Scheduler>(args.next().flatten())?;
                    Ok(Arc::new(ScheduleBootstrap {
                        options,
                        discovery,
                        scheduler,
                    }) as Instance)
                },
            ))
            .with_lifecycle(NativeLifecycle {
                onApplicationBootstrap: Some(Arc::new(|instance, _| {
                    Box::pin(async move {
                        let bootstrap = bootstrap_dependency::<ScheduleBootstrap>(Some(instance))?;
                        bootstrap
                            .scheduler
                            .discover(&bootstrap.discovery, *bootstrap.options)
                    })
                })),
                ..Default::default()
            }),
        );
        module.exports = vec![registry_token, scheduler_token];
        module
    }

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

    pub fn forRootAsync<O: ScheduleRootOptions>(options: O) -> O::Output {
        options.register()
    }

    fn legacy_for_root_async(options: ScheduleModuleAsyncOptions) -> DynamicModule {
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

struct ScheduleBootstrap {
    options: Arc<ScheduleModuleOptions>,
    discovery: Arc<DiscoveryService>,
    scheduler: Arc<Scheduler>,
}

fn bootstrap_dependency<T: Send + Sync + 'static>(
    value: Option<Instance>,
) -> Result<Arc<T>, String> {
    value
        .and_then(|instance| instance.downcast().ok())
        .ok_or_else(|| format!("missing schedule dependency {}", std::any::type_name::<T>()))
}
