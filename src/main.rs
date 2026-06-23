pub mod terminal;
pub mod command_parser;
mod commands;
mod utils;
mod multifile_matcher;

#[allow(unused_imports)]
use std::io::{self, Write};
use std::env;
use anyhow::{Ok, Result};

use crate::commands::{bins_array, complete_handler, echo_handler, user_bin_type_handler, user_bins_command_handler};
use crate::commands::cd_handler;
use crate::command_parser::command_parser;
use crate::terminal::read_line;


fn main() -> Result<()>{
    let available_bins  = bins_array();
    loop {
        print!("$ ");
        io::stdout().flush()?;

        let input = read_line(&available_bins)?;
        let command = command_parser(input);

        let command: Vec<&str>  = command
            .iter()
            .map(|s| s.as_str())
            .collect();  
        
        let mut completer_script: Option<String> = None;
        let mut completion_command: Option<String> = None;

        match command.as_slice() {
            ["exit"] => break,
            ["echo", rest @ ..] => echo_handler(rest),
            ["type"] => println!("type"),
            ["type", other @ ("echo" | "exit" | "type" | "pwd" | "cd" | "complete") ] => println!("{} is a shell builtin", other),
            ["pwd"] => println!("{}", env::current_dir()?.display()),
            ["cd", path @ ..] => cd_handler(path),
            ["type", other @ ..] => user_bin_type_handler(other),
            ["complete", rest @ ..] => complete_handler(rest, &mut completer_script, &mut completion_command),
            [rest @..]=> user_bins_command_handler(rest),
        }
    }
    Ok(())
}
