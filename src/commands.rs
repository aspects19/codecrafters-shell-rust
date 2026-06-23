use std::{env, path::Path, process::Command};
use std::collections::HashSet;

use crate::{terminal::logger, utils::{change_dir, is_executable_available}};

pub fn echo_handler(rest: &[&str]) {
    let redirs: Vec<(usize, &&str)>= rest
        .into_iter()
        .enumerate()
        .filter(|(_, value)| **value == ">" || **value == "1>" || **value == "2>" || **value == ">>" || **value == "1>>"  || **value == "2>>")
        .collect();
    let args: &[&str] = match redirs.first() {
        Some(redirs) => &rest[..redirs.0],
        None => &rest,
    };
    let mut args = args.join(" ").into_bytes();
    args.push(b'\n');

    logger(rest, redirs, &args, &[]);
}

pub fn bins_array() -> Vec<String> {
    // let mut bins: Vec<String> = vec!["echo".to_string(), "exit".to_string(), "xyz_foo".to_string(), "xyz_foo_bar".to_string(), "xyz_foo_bar_baz".to_string(), "cd".to_string(), "ls".to_string(), "pwd".to_string(), "type".to_string()];
    let mut bins: Vec<String> = vec!["echo".to_string(), "exit".to_string()];
    if let Some(paths) = env::var_os("PATH") {
        for path in env::split_paths(&paths) {
            if let Ok(entries) = path.read_dir() {
                for entry in entries.flatten() {
                    let file_path = entry.path();
                    if file_path.is_file() {
                        if let Some(file_name) = file_path.file_name() {
                            if let Some(file_name_str) = file_name.to_str() {
                                bins.push(file_name_str.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    let mut bins = bins
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    bins.sort_unstable();

    bins

}

pub fn cd_handler(path: &[&str]) {
    match path.len() {
        0 => if let Some(home_dir) = env::home_dir() {
            change_dir(home_dir)
            },
        1 => if path[0].trim() == "~" {
                if let Some(home_dir) = env::home_dir() {
                    change_dir(home_dir)
                }
            } else {
                change_dir(path[0]);
            },
        _ => println!("cd: too many arguments")
    }
}

pub fn user_bin_type_handler(other: &[&str]) {
    let user_input_bin = Path::new(other[0]);
            
    if let Some(executable_path) = is_executable_available(other[0]) {
        println!("{} is {}", other[0], executable_path.display());
    } else {
        println!("{}: not found", user_input_bin.display()); 
    }
}

pub fn user_bins_command_handler(rest: &[&str]) {
    match rest.len() {
        0 => {},
        _ => {
            if let Some(_executable_path) = is_executable_available(rest[0]) { 

                let redirs: Vec<(usize, &&str)>= rest
                    .into_iter()
                    .enumerate()
                    .filter(|(_, value)| **value == ">" || **value == "1>" || **value == "2>" || **value == ">>" || **value == "1>>" || **value == "2>>")
                    .collect();

                let args: &[&str] = match redirs.first() {
                    Some(&(index, _redirector)) => &rest[1..index],
                    None => &rest[1..],
                };
                if let Ok(output) = Command::new(rest[0])
                    .args(args)
                    .output() {
                        
                        logger(rest, redirs, &output.stdout, &output.stderr);
                    }else { println!("Could not run command {}", rest[0]) }            
                
            }else {
                println!("{}: command not found",rest[0])
            }
        }
    }
}

pub fn complete_handler(rest: &[&str], completer_script: &mut Option<String>, completion_command: &mut Option<String>) {
    match rest.len() {
        0 => {},
        _ => {
            
            if let Some(flag_index) = rest.iter().position(|x| *x == "-p") {
                if let Some(completer) = completer_script {
                    if let Some(completion) = completion_command {
                        if completion.trim() == rest[flag_index + 1].trim() {
                            println!("complete: -C '{}' {}", completer.trim(), completion.trim()); 
                        } else {
                            println!("complete: {}: no completion specification", rest[flag_index + 1]); 
                        }
                    }
                } else { 
                    println!("complete: {}: no completion specification", rest[flag_index + 1]); 
                }
            } else if let Some(flag_index) = rest.iter().position(|x| *x == "-C") {
                if rest.len() > flag_index + 2 {
                    *completer_script = Some(rest[flag_index + 1].to_string());
                    *completion_command = Some(rest[flag_index + 2].to_string());
                }
            }

        }
    }
}