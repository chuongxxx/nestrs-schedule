use schedule::{CronJob, IntervalRef, SchedulerRegistry};

#[test]
fn registry_rejects_duplicate_interval_names() {
    let mut registry = SchedulerRegistry::default();

    registry
        .addInterval("sync", IntervalRef { timeout: 100 })
        .unwrap();
    let error = registry
        .addInterval("sync", IntervalRef { timeout: 200 })
        .expect_err("duplicate interval should fail");

    assert_eq!(
        error.to_string(),
        "Interval with the given name (sync) already exists. Ignored."
    );
}

#[test]
fn registry_reports_missing_timeout_with_upstream_message() {
    let registry = SchedulerRegistry::default();

    let error = registry
        .getTimeout("missing")
        .expect_err("missing timeout should fail");

    assert_eq!(
        error.to_string(),
        "No Timeout was found with the given name (missing). Check that you created one with a decorator or with the create API."
    );
}

#[test]
fn registry_accepts_valid_cron_expression() {
    let mut registry = SchedulerRegistry::default();
    let job = CronJob::new("* * * * * *").unwrap();

    registry.addCronJob("heartbeat", job).unwrap();

    assert!(registry.getCronJob("heartbeat").is_ok());
}
