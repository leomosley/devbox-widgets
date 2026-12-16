use jiff::{Timestamp, tz::TimeZone};

const UNITS: [(i64, &str); 4] = [(86_400, "d"), (3_600, "h"), (60, "m"), (1, "s")];

pub fn clock() -> String {
    Timestamp::now()
        .to_zoned(TimeZone::system())
        .strftime("%H:%M:%S")
        .to_string()
}

pub fn local(moment: Timestamp, format: &str) -> String {
    moment
        .to_zoned(TimeZone::system())
        .strftime(format)
        .to_string()
}

pub fn ago(moment: Timestamp) -> String {
    let seconds = (Timestamp::now().as_second() - moment.as_second()).max(0);
    let (size, suffix) = UNITS
        .into_iter()
        .find(|&(size, _)| seconds >= size)
        .unwrap_or((1, "s"));
    format!("{}{suffix} ago", seconds / size)
}

pub fn countdown(seconds: i64) -> String {
    let minutes = seconds.max(0) / 60;
    let (days, hours, mins) = (minutes / 1440, minutes % 1440 / 60, minutes % 60);
    [
        (days, "d", days > 0),
        (hours, "h", days + hours > 0),
        (mins, "m", true),
    ]
    .into_iter()
    .filter(|&(_, _, shown)| shown)
    .map(|(value, unit, _)| format!("{value}{unit}"))
    .collect::<Vec<_>>()
    .join(" ")
}

pub fn until(moment: Timestamp) -> String {
    countdown(moment.as_second() - Timestamp::now().as_second())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_shows_days_hours_and_minutes() {
        assert_eq!(countdown(4 * 86_400 + 17 * 3_600 + 23 * 60), "4d 17h 23m");
    }

    #[test]
    fn countdown_keeps_zero_hours_when_days_present() {
        assert_eq!(countdown(86_400 + 5 * 60), "1d 0h 5m");
    }

    #[test]
    fn countdown_shows_only_minutes_under_an_hour() {
        assert_eq!(countdown(42 * 60), "42m");
    }
}
