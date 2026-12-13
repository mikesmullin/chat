pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn next_after(cron: &str, from_ms: i64) -> Option<i64> {
    use cron::Schedule;
    use std::str::FromStr;
    let normalized = if cron.split_whitespace().count() == 5 {
        format!("0 {cron}")
    } else {
        cron.to_string()
    };
    let schedule = Schedule::from_str(&normalized).ok()?;
    let from = chrono::DateTime::from_timestamp_millis(from_ms)?;
    let from = from.with_timezone(&chrono::Local);
    schedule.after(&from).next().map(|t| t.timestamp_millis())
}
