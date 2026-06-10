#[allow(unused_imports)]
use std::io::{self, Write};
use std::{env, fs::read_dir, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::Command};

struct IsExecutableResult{
    entry_bin: Option<PathBuf>,
    is_available: bool,
}


fn is_executable_available(other: &str) -> IsExecutableResult {
    let mut exec_available_result = IsExecutableResult {
        entry_bin: None,
        is_available: false
    };
                
    let path_string = env::var("PATH").expect("Could not Open PATH");
    let paths: Vec<&Path> = path_string.split(":")
        .map(|path| Path::new(path))
        .filter(|&path| path.is_dir())
        .collect();
    
    'outer: for path in paths {

        if let Ok(entry) = read_dir(path) {
            
            for bin in entry {
                
                if let Ok(dir_entry) = bin {

                    let user_input_bin = Path::new(other);

                    let entry_bin = dir_entry
                        .path();

                    //TODO: Clean this
                    if dir_entry.path().is_file() &&  user_input_bin == entry_bin.file_stem().expect("Couldnt remove SOme off this so its not an Option") && entry_bin.metadata().expect("Metadata fetching error").permissions().mode() == 0o100755{ //&& dir_entry.metadata()?.permissions() == 

                        exec_available_result = IsExecutableResult {
                            entry_bin: Some(entry_bin), 
                            is_available: true 

                        };
                        break 'outer ;
                    }
                };
            }
            
        
        }                 
        
    } 

    exec_available_result
}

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
                let user_input_bin = Path::new(other[0]);
                let is_executable_available_result = is_executable_available(other[0]);
                
                if is_executable_available_result.is_available {
                    println!("{} is {}", user_input_bin.display(), is_executable_available_result.entry_bin.unwrap().display());
                } else {
                    println!("{}: not found", user_input_bin.display()); 
                }
                
                    
            },
            [rest @..]=> {
                if is_executable_available(rest[0]).is_available {
                    let output = Command::new(rest[0])
                        .args(&rest[1..])
                        .output()
                        .expect("could not run command");
                    
                    print!("{}", String::from_utf8_lossy(&output.stdout));
                }else {
                    println!("{}: command not found",rest[0])
                }
            }
        }
    }
}
