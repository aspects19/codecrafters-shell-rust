pub mod command_parser;
mod builtin_commands;
mod utils;
mod multifile_matcher;
pub mod shell;

use core::fmt;
use std::collections::HashMap;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::env;
use std::process::Child;
use anyhow::{Ok, Result};

use crate::builtin_commands::{bins_array, complete_handler, echo_handler, jobs_handler, user_bin_type_handler, user_bins_command_handler};
use crate::builtin_commands::cd_handler;
use crate::command_parser::command_parser;
use crate::shell::read_line;

#[derive(Debug, PartialEq, Eq)]
enum  JobStatus {
    Running,
    Done
}
impl fmt::Display for JobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobStatus::Running => write!(f, "Running"),
            JobStatus::Done => write!(f, "Done")
        }
    }
}

struct Shell {
    next_job_number: usize,
    jobs: Vec<Job>,
}
struct Job {
    job_number: usize,
    pid: u32,
    output: Child,
    command: String,
    status: JobStatus
}

fn main() -> Result<()>{
    let available_bins  = bins_array();
    let mut completer: HashMap<String, String> = HashMap::new();
    let mut shell: Shell = Shell {
        next_job_number: 0,
        jobs: Vec::new()
    };

    loop {
        let _ = &mut shell.jobs.retain(|job| job.status != JobStatus::Done);
        print!("$ ");
        io::stdout().flush()?;

        let input = read_line(&available_bins, &completer)?;
        let command = command_parser(input);

        let command: Vec<&str>  = command
            .iter()
            .map(|s| s.as_str())
            .collect();  

        match command.as_slice() {
            ["exit"] => break,
            ["echo", rest @ ..] => echo_handler(rest),
            ["type"] => println!("type"),
            ["type", other @ ("echo" | "exit" | "type" | "pwd" | "cd" | "complete" | "jobs") ] => println!("{} is a shell builtin", other),
            ["pwd"] => println!("{}", env::current_dir()?.display()),
            ["cd", path @ ..] => cd_handler(path),
            ["jobs", rest @ ..] => jobs_handler(rest, &mut shell.jobs),
            ["type", other @ ..] => user_bin_type_handler(other),
            ["complete", rest @ ..] => complete_handler(rest, &mut completer),
            [rest @..]=> user_bins_command_handler(rest, &mut shell),
        }
    }
    Ok(())
}
