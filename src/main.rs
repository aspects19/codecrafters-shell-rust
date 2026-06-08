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
        } else if command.trim().starts_with("echo")  {
            if let Some((_first, rest)) = command.split_once(" ") {
                println!("{}", rest);
            }
            
        } else {
            println!("{}: command not found", command.trim());
        }
    }
}
