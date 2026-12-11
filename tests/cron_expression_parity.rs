use schedule::CronExpression;

#[test]
fn cron_expression_constants_match_upstream_values() {
    assert_eq!(CronExpression::EVERY_SECOND.as_str(), "* * * * * *");
    assert_eq!(CronExpression::EVERY_5_SECONDS.as_str(), "*/5 * * * * *");
    assert_eq!(CronExpression::EVERY_DAY_AT_MIDNIGHT.as_str(), "0 0 * * *");
    assert_eq!(
        CronExpression::MONDAY_TO_FRIDAY_AT_09_30AM.as_str(),
        "0 30 09 * * 1-5"
    );
}
