mod task;
mod task_list;
mod utils;

use chrono::NaiveDateTime;
use clap::{Parser, Subcommand};
use colored::Colorize;
use task::Task;
use task_list::TaskList;
use utils::from_naive_to_local;

use crate::utils::display_date;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Default, Clone, clap::ValueEnum)]
enum OutputFormat {
    #[default]
    Csv,
    Markdown,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new task
    Add {
        /// The title of the task to add
        task_title: String,
        /// The due date of the task to add (optional, format: YYYY-MM-DDTHH:MM:SS)
        #[arg(short = 'd', long)]
        task_due_date: Option<NaiveDateTime>,
    },
    /// Complete a task by its ID
    Complete {
        /// The ID of the task to complete
        task_id: u32,
    },
    /// Remove a task by its ID
    Remove {
        /// The ID of the task to remove
        task_id: u32,
    },
    /// List all tasks
    List,
    /// Get info about a task by its ID
    Info {
        /// The ID of the task to get info about
        task_id: u32,
    },
    /// Export tasks to a file
    Export {
        /// The format to export the tasks to (optional, default: csv)
        #[arg(short = 'f', long, default_value = "csv")]
        format: OutputFormat,
        /// The filename to export the tasks to (optional, default: tasks_export.csv)
        #[arg(short = 'o', long)]
        filename: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Add {
            task_title,
            task_due_date,
        }) => {
            let mut task_list = TaskList::new();
            // Parse the due date if provided
            task_list.add_task(task_title, task_due_date.map(from_naive_to_local));
            println!("{} {}", "[Added]".green(), task_title);
        }
        Some(Commands::Complete { task_id }) => {
            let mut task_list = TaskList::new();
            task_list.complete_task(*task_id);
            println!("{} {}", "[Completed]".green(), task_id);
        }
        Some(Commands::Remove { task_id }) => {
            let mut task_list = TaskList::new();
            task_list.remove_task(*task_id);
            println!("{} {}", "[Removed]".red(), task_id);
        }
        Some(Commands::List) => {
            let task_list = TaskList::new();

            // Sort tasks by due date, then by ID
            let mut tasks: Vec<&Task> = task_list.tasks.values().collect();
            tasks.sort_by_key(|task| task.id);

            println!("\n#### {} Tasks ####", tasks.len());
            for task in tasks {
                println!(
                    "{} {:2}. {:30}  Due: {}",
                    if task.done {
                        "[x]".green()
                    } else {
                        "[ ]".red()
                    },
                    task.id,
                    task.title,
                    display_date(task.due_date, task.done)
                );
            }
        }
        Some(Commands::Info { task_id }) => {
            let task_list = TaskList::new();

            match task_list.get_task(*task_id) {
                Some(task) => {
                    println!("\n#### Task {task_id} Info ####");
                    println!(
                        "{:3}. {}\n   Status: {}\n   Due Date: {}",
                        task.id,
                        task.title,
                        if task.done {
                            "Completed".green()
                        } else {
                            "Pending".bright_black()
                        },
                        display_date(task.due_date, task.done)
                    );
                }
                None => {
                    println!("No task found with ID: {task_id}");
                }
            }
        }
        Some(Commands::Export { format, filename }) => {
            let task_list = TaskList::new();
            match format {
                OutputFormat::Csv => {
                    utils::export_csv(&task_list, filename.as_deref());
                }
                OutputFormat::Markdown => {
                    utils::export_markdown(&task_list, filename.as_deref());
                }
            }
        }
        None => {
            println!("No command provided. Use --help for more information.");
        }
    }
}
