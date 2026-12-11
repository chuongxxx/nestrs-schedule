use schedule::{ScheduleModule, ScheduleModuleOptionsPatch};

#[test]
fn for_root_constructs_default_global_module() {
    let module = ScheduleModule::forRoot(None);

    assert_eq!(module.module, "ScheduleModule");
    assert!(module.global);
    assert!(module.exports.contains(&"SchedulerRegistry".to_string()));
    assert!(
        module
            .providers
            .iter()
            .any(|provider| provider.provide == "SCHEDULE_MODULE_OPTIONS")
    );
}

#[test]
fn for_root_applies_disabled_discovery_options() {
    let module = ScheduleModule::forRoot(Some(ScheduleModuleOptionsPatch {
        cron_jobs: Some(false),
        intervals: Some(true),
        timeouts: Some(false),
    }));

    let options = module.schedule_options().expect("options provider exists");
    assert!(!options.cron_jobs);
    assert!(options.intervals);
    assert!(!options.timeouts);
}
