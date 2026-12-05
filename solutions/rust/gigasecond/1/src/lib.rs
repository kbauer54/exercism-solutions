use time::PlainDateTime as DateTime;
use time::SignedDuration;

// Returns a DateTime one billion seconds after start.
pub fn after(start: DateTime) -> DateTime {
    let duration = SignedDuration::seconds(1_000_000_000);
    let new_date_time = start + duration;
    new_date_time
}

