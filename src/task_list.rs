use chrono::DateTime;
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, Write};

use crate::task::Task;
use crate::utils::from_local_to_utc;

const TASKS_FILE: &str = "tasks.json";

#[derive(Serialize, Deserialize)]
pub struct TaskList {
    pub tasks: HashMap<u32, Task>,
}

impl TaskList {
    pub fn new() -> TaskList {
        let mut tasklist = TaskList {
            tasks: HashMap::new(),
        };
        tasklist.load_from_file();
        tasklist
    }

    pub fn add_task(&mut self, title: &str, date: Option<DateTime<Tz>>) {
        // Get the last used ID and increment it
        let id = match self.tasks.keys().max() {
            Some(max_id) => max_id + 1,
            None => 1,
        };
        let utc_date = date.map(from_local_to_utc);
        let task = Task::new(id, title, utc_date);
        self.tasks.insert(id, task);
        self.save_to_file();
    }

    pub fn complete_task(&mut self, id: u32) {
        if let Some(task) = self.tasks.get_mut(&id) {
            task.done = true;
        }
        self.save_to_file();
    }

    pub fn remove_task(&mut self, id: u32) {
        self.tasks.remove(&id);
        self.save_to_file();
    }

    pub fn get_task(&self, id: u32) -> Option<&Task> {
        self.tasks.get(&id)
    }

    pub fn load_from_file(&mut self) {
        println!("Loading tasks from file: {TASKS_FILE}");

        // Create the file if it doesn't exist
        let file: File = OpenOptions::new()
            .read(true)
            .create(true)
            .append(true)
            .open(TASKS_FILE)
            .expect("Unable to open tasks file");

        // Load JSON data
        let buf_reader: BufReader<File> = BufReader::new(file);
        match serde_json::from_reader::<BufReader<File>, TaskList>(buf_reader) {
            Ok(loaded_tasks) => {
                self.tasks = loaded_tasks.tasks;
                println!("Successfully loaded {} tasks", self.tasks.len());
            }
            Err(e) => {
                // File is empty or corrupted
                eprintln!("Warning: Failed to parse tasks file ({e})");
                eprintln!("Starting with empty task list.");
                // Keep the existing empty HashMap
                self.tasks.clear();
                // Save the empty state back to the file
                self.save_to_file();
            }
        }
    }

    pub fn save_to_file(&self) {
        println!("Saving tasks to file: {TASKS_FILE}");

        // Serialize tasks to JSON
        let json_data = serde_json::to_string_pretty(&self).expect("Failed to serialize tasks");

        // Write JSON data to file
        let mut file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(TASKS_FILE)
            .expect("Unable to open tasks file for writing");
        file.write_all(json_data.as_bytes())
            .expect("Failed to write tasks to file");

        println!("Successfully saved {} tasks", self.tasks.len());
    }
}
