pub mod command_parser;
mod builtin_commands;
mod utils;
mod multifile_matcher;
pub mod shell;

use core::fmt;
use std::collections::HashMap;
use std::io::{self, Write};
use std::env;
use std::borrow::Cow;
use std::ops::ControlFlow;
use std::process::{Child, ChildStdout};
use anyhow::{Ok, Result};

use crate::builtin_commands::{bins_array, bins_command_handler, complete_handler, declare_handler, echo_handler, history_handler, jobs_handler, jobs_reaper, user_bin_type_handler};
use crate::builtin_commands::cd_handler;
use crate::command_parser::command_parser;
use crate::shell::read_line;
use crate::utils::expand;

struct PipelineState{
    previous_external_stdout: Option<ChildStdout>,
    previous_builtin_output: Option<String>,
}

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
    let mut history: Vec<String> = Vec::new();
    let mut appended_count: usize = 0;

    let history_file = env::var("HISTFILE");
    let mut declarations = HashMap::new();

    if let std::result::Result::Ok(history_file) = history_file.as_ref() {
        let _ = utils::load_history_from_file(&history_file, &mut history);
    }

    'outer :loop {
        jobs_reaper(&mut shell);
        print!("$ ");
        io::stdout().flush()?;

        let input = read_line(&available_bins, &completer, &history)?;
        history.push(input.clone());

        let command_array = command_parser(input);

        let mut children = Vec::new();

        let mut state = PipelineState {
            previous_external_stdout: None,
            previous_builtin_output: None
        };

        let background = command_array.last().map_or(false, |cmd| cmd.last().map_or(false, |s| s == "&"));

        let last_index = command_array.len().saturating_sub(1);
        for (i, command) in command_array.iter().enumerate() {

            let is_last_command = i == last_index;

            let command  = command
                .iter()
                .map(|cmd| {
                    if let Some(var_name) = cmd.strip_prefix('$') {
                        Cow::Owned(expand(var_name, &mut declarations))
                    }  else  {
                        Cow::Borrowed(cmd.as_str())
                    }
                })
                .collect::<Vec<Cow<str>>>(); 

            let command = command
                .iter()
                .map(|cow| cow.as_ref())
                .collect::<Vec<&str>>();

            match command.as_slice() {
                ["exit"] => break 'outer,
                ["echo", rest @ ..] => echo_handler(rest, &mut state, is_last_command),
                ["type"] => println!("type"),
                ["type", other @ ("echo" | "exit" | "type" | "pwd" | "cd" | "complete" | "jobs" | "history" | "declare") ] => println!("{} is a shell builtin", other),
                ["pwd"] => println!("{}", env::current_dir()?.display()),
                ["cd", path @ ..] => cd_handler(path),
                ["jobs"] => jobs_handler( &mut shell),
                ["history", rest@..] => history_handler(&mut history, rest, &mut appended_count)?,
                ["declare", rest @ ..] => declare_handler(rest, &mut declarations),
                ["type", other @ ..] => user_bin_type_handler(other),
                ["complete", rest @ ..] => complete_handler(rest, &mut completer),
                [rest @..]=> match bins_command_handler(rest, &mut shell, &mut state, is_last_command, &mut children, background) {
                    ControlFlow::Break(()) => break 'outer,
                    ControlFlow::Continue(()) => (),
                },
            }
        }
    }
    if let std::result::Result::Ok(history_file) = history_file {
        let _ = utils::save_history_to_file(&history_file, &mut history, false, &mut appended_count);
    }
    Ok(())
}