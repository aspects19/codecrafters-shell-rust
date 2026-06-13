#[allow(unused_imports)]
use std::io::{self, Write};
use std::{env, fs::File, io::Error, os::unix::fs::PermissionsExt, path::{ Path, PathBuf}, process::Command};

fn is_executable_available(other: &str) -> Option<PathBuf> {
    let mut exec_available_result = None;
                
    if let Ok(path_string) = env::var("PATH") {
        let paths: Vec<&Path> = path_string.split(":")
            .map(|path| Path::new(path))
            .filter(|&path| path.is_dir())
            .collect();
        
        for path in paths {

            if let Ok(entry) = path.join(other).metadata() {
                if entry.permissions().mode() == 0o100755 {
                    exec_available_result = Some(path.join(other));
                    break;
                }
            }                 
        } 
    }
    exec_available_result
}

fn change_dir<P: AsRef<Path>>(path: P) {
    let path = path.as_ref();
    if let Ok(valid_dir) = path.try_exists() && valid_dir {
        if let Ok(_sucess_dir_change) = env::set_current_dir(Path::new(path)){

        }else { println!("Could not change directory") }
    } else { println!("cd: {}: No such file or directory", path.display() ) }
}
fn write_to_file<P: AsRef<Path>>( path: P, append: bool, content: String ) -> Result<(), Error> {
    let mut file = File::options()
        .append(append)
        .create(true)
        .write(true)
        .truncate(!append)
        .open(path)?;

    file.write_all(content.as_bytes())
}
enum ParserState {
    Normal,
    SingleQuote,
    DoubleQuote,
}

fn command_parser(command: String) -> Vec<String> {
    let mut parse_state = ParserState::Normal; 

    let mut full_command: Vec<String> = Vec::new();

    let mut token = String::new();

    let mut escaped = false;

    command
        .chars()
        .for_each(|x| if !escaped {
            match parse_state {
                ParserState::SingleQuote => {
                    match x {
                        '\'' => {
                            parse_state = ParserState::Normal;
                        },
                        _ => token.push(x)

                    }

                },
                ParserState::DoubleQuote => {
                    match x {
                        '"' => {
                            parse_state = ParserState::Normal;
                        },
                        '\\' => escaped = true,
                        _ => token.push(x)
                    }

                },
                ParserState::Normal => {
                    match x {
                        '\'' => parse_state = ParserState::SingleQuote,
                        '"' => parse_state = ParserState::DoubleQuote,
                        ' ' => {
                            if !token.is_empty() {
                                full_command.push(token.clone());
                                token.clear();
                            }
                        },
                        '\n' => {},
                        '\\' => escaped = true,
                        _ => {token.push(x)},
                    }
                },
            } 
        }else {
            escaped = false;
            token.push(x);
        });
        if !token.is_empty() {
            full_command.push(token);
        }
        full_command
}

// Logs results of an executed command
fn logger(rest: &[&str], redirs: Vec<(usize, &&str)>, result: &[u8], error: &[u8] ) {
          
    if !redirs.is_empty() {

        let mut content_source: &[u8] = &[];
        let mut log_source: &[u8] = &[];
        let mut append = false;

        for (index, redir) in redirs {
            match *redir {
                ">" | "1>" => {
                    content_source = &result;
                    log_source = &error
                },
                ">>" | "1>>" => {
                    append = true;
                    content_source = &result;
                    log_source = &error
                },
                "2>" => {
                    content_source = &error;
                    log_source = &result
                },
                "2>>" => {
                    append = true;
                    content_source = &error;
                    log_source = &result
                }
                _ => {}
            }

            let content = String::from_utf8_lossy(&content_source).to_string();

            match write_to_file(rest[index + 1], append, content) {
                Ok(_) => {}
                Err(_) => println!("{}: No such file or directory", rest[index + 1]) 
            }
            
            if !log_source.is_empty()  {
                println!("{}", String::from_utf8_lossy(&log_source).trim());
            }
        }
        
    }else { println!("{}", String::from_utf8_lossy(&result).trim()) };
        
}
fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command_string= String::new();
        io::stdin().read_line(&mut command_string).unwrap();

        let command = command_parser(command_string);

        let command: Vec<&str>  = command
            .iter()
            .map(|s| s.as_str())
            .collect();  
        // println!("{:?}", command.as_slice()) ;

        match command.as_slice() {
            ["exit"] => break,
            ["echo", rest @ ..] => {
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
            },
            ["type"] => println!("type"),
            ["type", other @ ("echo" | "exit" | "type" | "pwd" | "cd") ] => println!("{} is a shell builtin", other),
            ["pwd"] => println!("{}", env::current_dir().unwrap().display()),
            ["cd", path @ ..] => {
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
            },
            ["type", other @ ..] => {
                let user_input_bin = Path::new(other[0]);
                
                if let Some(executable_path) = is_executable_available(other[0]) {
                    println!("{} is {}", other[0], executable_path.display());
                } else {
                    println!("{}: not found", user_input_bin.display()); 
                }
                
                    
            },
            [rest @..]=> {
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
        }
    }
}
