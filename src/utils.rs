use chrono::{DateTime, NaiveDateTime, Utc};
use chrono_tz::Tz;
use colored::Colorize;

// TODO: Move to environment variable or config file
const TIMEZONE: &str = "Europe/Paris";

pub fn from_utc_to_local(date: DateTime<Utc>) -> DateTime<Tz> {
    date.with_timezone(&TIMEZONE.parse::<Tz>().unwrap())
}

pub fn from_local_to_utc(date: DateTime<Tz>) -> DateTime<Utc> {
    date.with_timezone(&Utc)
}

pub fn from_naive_to_local(date: NaiveDateTime) -> DateTime<Tz> {
    date.and_local_timezone(TIMEZONE.parse::<Tz>().unwrap())
        .single()
        .expect("Invalid local date time")
}

pub fn due_date_color(date: DateTime<Utc>, done: bool) -> &'static str {
    match date {
        date if date < Utc::now() && !done => "red",
        _ if !done => "white",
        _ => "green",
    }
}

pub fn display_date(date: Option<DateTime<Utc>>, done: bool) -> String {
    match date {
        Some(d) => from_utc_to_local(d)
            .to_rfc2822()
            .color(due_date_color(d, done))
            .to_string(),
        None => "No due date".to_string(),
    }
}
