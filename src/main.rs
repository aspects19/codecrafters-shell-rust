#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command= String::new();
        io::stdin().read_line(&mut command).unwrap();
        if command.trim() == "exit" {
            break
        } else if command.starts_with("echo")  {
            println!("{}", &command[5..])
        } else if command.starts_with("type") {
            // for command in []
            let command = &command[5..].trim();
            if *command == "echo" || *command =="exit" || *command == "type" {// ||  "exit", "type"
                println!("{} is a shell builtin", command.trim())
            } else {
                println!("{}: not found", command.trim())
            }
            
        } else {
            println!("{}: command not found", command.trim());
        }
    }
}
