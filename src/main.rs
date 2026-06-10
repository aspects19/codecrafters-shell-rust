#[allow(unused_imports)]
use std::io::{self, Write};
use std::{env, fs::read_dir, os::unix::fs::PermissionsExt, path::Path};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command= String::new();
        io::stdin().read_line(&mut command).unwrap();

        let command: Vec<&str> = command.split_whitespace().collect();

        match command.as_slice() {
            ["exit"] => break,
            ["echo", ..] => println!("{}", &command[1..].join(" ")),
            ["type"] => println!("type"),
            ["type", other @ ("echo" | "exit" | "type") ] => println!("{} is a shell builtin", other),
            ["type", other @ ..] => {
                let mut found = false;
                
                let path_string = env::var("PATH").expect("Could not Open PATH");
                let paths: Vec<&Path> = path_string.split(":")
                    .map(|path| Path::new(path))
                    .filter(|&path| path.is_dir())
                    .collect();
                
                'outer: for path in paths {

                    if let Ok(entry) = read_dir(path) {
                        
                        for bin in entry {
                            
                            if let Ok(dir_entry) = bin {
    
                                let user_input_bin = Path::new(other[0]);

                                let entry_bin = dir_entry
                                    .path();

                                if dir_entry.path().is_file() &&  user_input_bin == entry_bin.file_stem().expect("Couldnt remove SOme off this so its not an Option") && entry_bin.metadata().expect("Metadata fetching error").permissions().mode() == 0o100755{ //&& dir_entry.metadata()?.permissions() == 
            
                                    found = true;
                                    println!("{} is {}", user_input_bin.display(), entry_bin.display());
                                    break 'outer ;
                                }
                            };
                        }
                        
                    
                    }                 
                    
                } 

                if !found {
                    println!("{}: not found", other[0]); 
                }
                    
            },
            _ => println!("{}: command not found", command[0])
        }
    }
}
