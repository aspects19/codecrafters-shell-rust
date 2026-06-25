pub mod command_parser;
mod builtin_commands;
mod utils;
mod multifile_matcher;
pub mod shell;

use std::collections::HashMap;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::env;
use anyhow::{Ok, Result};

use crate::builtin_commands::{bins_array, complete_handler, echo_handler, jobs_handler, user_bin_type_handler, user_bins_command_handler};
use crate::builtin_commands::cd_handler;
use crate::command_parser::command_parser;
use crate::shell::read_line;

struct Job {
    job_number: usize,
    pid: u32,
    command: String,
    status: String,
}

fn main() -> Result<()>{
    let available_bins  = bins_array();
    let mut completer: HashMap<String, String> = HashMap::new();
    let mut jobs: Vec<Job> = Vec::new();

    loop {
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
            ["jobs", rest @ ..] => jobs_handler(rest, & jobs),
            ["type", other @ ..] => user_bin_type_handler(other),
            ["complete", rest @ ..] => complete_handler(rest, &mut completer),
            [rest @..]=> user_bins_command_handler(rest, &mut jobs),
        }
    }
    Ok(())
}
