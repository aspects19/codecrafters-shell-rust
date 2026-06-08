#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    let mut command= String::new();
    print!("$ ");
    io::stdin().read_line(&mut command).unwrap();
    print!("{}: command not found", command.trim());
    io::stdout().flush().unwrap();
}
