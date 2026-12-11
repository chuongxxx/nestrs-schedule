#[schedule::Schedule]
impl Jobs {
    #[Cron("*/5 * * * * *")]
    fn every_five_seconds() {}

    #[Interval(1000)]
    fn every_second() {}

    #[Timeout(500)]
    fn once() {}
}

struct Jobs;

#[test]
fn schedule_macro_collects_method_metadata() {
    let metadata = Jobs::schedule_metadata();
    assert_eq!(metadata.len(), 3);
    assert_eq!(metadata[0].0, "every_five_seconds");
    assert!(metadata[0].1.cron.is_some());
    assert_eq!(metadata[1].1.interval_timeout, Some(1000));
    assert_eq!(metadata[2].1.timeout, Some(500));
}
