use chrono::{DateTime, NaiveDateTime, Utc};
use chrono_tz::Tz;
use colored::Colorize;

use crate::task_list::TaskList;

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

pub fn export_csv(task_list: &TaskList, filename: Option<&str>) {
    let filename = filename.unwrap_or("tasks_export.csv");
    let mut wtr = csv::Writer::from_path(filename).expect("Failed to create CSV writer");

    // Write header
    wtr.write_record(["ID", "Title", "Status", "Due Date"])
        .expect("Failed to write CSV header");

    let mut tasks = task_list.tasks.values().collect::<Vec<_>>();
    tasks.sort_by_key(|t| t.id);
    for task in tasks {
        wtr.write_record(&[
            task.id.to_string(),
            task.title.clone(),
            if task.done { "Completed" } else { "Pending" }.to_string(),
            match task.due_date {
                Some(d) => from_utc_to_local(d).to_rfc2822(),
                None => "No due date".to_string(),
            },
        ])
        .expect("Failed to write CSV record");
    }

    wtr.flush().expect("Failed to flush CSV writer");
    println!("{} {}", "[Exported]".green(), filename);
}

pub fn export_markdown(task_list: &TaskList, filename: Option<&str>) {
    let filename = filename.unwrap_or("tasks_export.md");
    let mut md_content = String::new();

    md_content.push_str("# Task List Export\n\n");
    md_content.push_str("| ID | Title | Status | Due Date |\n");
    md_content.push_str("|----|-------|--------|----------|\n");

    let mut tasks = task_list.tasks.values().collect::<Vec<_>>();
    tasks.sort_by_key(|t| t.id);
    for task in tasks {
        md_content.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            task.id,
            task.title,
            if task.done { "Completed" } else { "Pending" },
            match task.due_date {
                Some(d) => from_utc_to_local(d).to_rfc2822(),
                None => "No due date".to_string(),
            }
        ));
    }

    std::fs::write(filename, md_content).expect("Failed to write Markdown file");
    println!("{} {}", "[Exported]".green(), filename);
}
