#[allow(unused_imports)]
use std::io::{self, Write};
use std::{env, fs::File, io::Error, os::unix::fs::PermissionsExt, path::{ Path, PathBuf}, process::Command, str};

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
fn write_to_file<P: AsRef<Path>>( path: P, content: String ) -> Result<usize, Error> {
    let mut file = File::create(path)?;
    file.write(content.as_bytes())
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

        match command.as_slice() {
            ["exit"] => break,
            ["echo", args @ ..] => {
                let redir_pos = args.iter().position(|&x| x.trim() == ">" || x.trim() == "1>" || x.trim() == "2>");
                if redir_pos.is_some() {
                    
                    if let Ok(_) = write_to_file(args[redir_pos.unwrap() + 1], args[..redir_pos.unwrap()].join(" ")) {
                    } else { println!("{}: No such file or directory", args [redir_pos.unwrap() + 1]) }
                }else { println!("{}", &command[1..].join(" "))}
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

                            let redir_pos = rest.iter().position(|&x| x.trim() == ">" || x.trim() == "1>" || x.trim() == "2>");
                            let redirs: Vec<(usize, &&str)>= rest
                                .into_iter()
                                .enumerate()
                                .filter(|(_, value)| **value == ">" || **value == "1>" || **value == "2>" )
                                .collect();

                            println!("{:?}", redirs);

                            let args: &[&str] = match redir_pos {
                                Some(pos) => &rest[1..pos],
                                None => &rest[1..],
                            };
                            if let Ok(output) = Command::new(rest[0])
                                .args(args)
                                .output() {
                                    
                                    if redir_pos.is_some() {

                                        let mut content_source: &[u8] = &[];
                                        let mut log_source: &[u8] = &[];

                                        for (index, redir) in redirs {
                                            match *redir {
                                                ">" | "1>" => {
                                                    content_source = &output.stdout;
                                                    log_source = &output.stderr
                                                }
                                                "2>" => {
                                                    content_source = &output.stderr;
                                                    log_source = &output.stdout
                                                },
                                                _ => {}
                                            }

                                            if !content_source.is_empty() {

                                                let content = String::from_utf8_lossy(&content_source).to_string();
                                                if let Ok(_) = write_to_file(rest[index + 1], content) {

                                                } else { println!("{}: No such file or directory", rest[index + 1]) }
                                            } 
                                            if !log_source.is_empty()  {
                                                println!("{}", String::from_utf8_lossy(&log_source).trim());
                                            }

                                        }
                                        
                                        

                                    }else { println!("{}", String::from_utf8_lossy(&output.stdout).trim()) };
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
