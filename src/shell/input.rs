use std::fs;
use std::path::Path;
use std::process::Command;
use std::{collections::HashMap, io};
use std::io::{Read, Write};

use crate::multifile_matcher::match_files;
use crate::shell::RawMode;


pub fn read_line(commands_array: &Vec<String>, completer: &HashMap<String, String>) -> io::Result<String> {
    let _raw_mode = RawMode::enable()?;
    let mut buffer = String::new();
    let mut stdout = io::stdout();
    let mut stdin = io::stdin().bytes();
    let mut tab_pressed = false;

    loop {
        if let Some(Ok(byte)) = stdin.next() {
            match byte {
                b'\n' | b'\r' => {
                    write!(stdout, "\r\n")?;
                    stdout.flush()?;
                    break;
                },
                127 => {
                    if !buffer.is_empty() {
                        buffer.pop();
                        write!(stdout, "\x08 \x08")?;
                        stdout.flush()?;

                    }
                },
                b'\t' => { 
                    let command_matches:Vec<&str> = commands_array
                        .iter()
                        .map(|x| x.as_str())
                        .filter(|cmd| cmd.starts_with(&buffer))
                        .collect();
                    let _ = match_files(command_matches, &mut buffer, &mut stdout, &mut tab_pressed);

                    if let Some((_first_token, last_token)) = buffer.rsplit_once(' ')  {
                        let last_token = last_token.to_string();

                        let token;
                        let start_path;

                        let args = buffer.split(" ").collect::<Vec<&str>>();

                        if let Some(completer_script) = completer.get(&args[0].to_string()) {
                            
                            let cmd = if args.len() > 0 { &args[0] } else { "" };
                            let current_word = if args.len() > 0 { &args[args.len() - 1] } else { "" };
                            let prev_word = if args.len() >= 2 { &args[args.len() - 2] } else { "" };

                            
                            if let Ok(result) = Command::new(completer_script)
                                .env("COMP_LINE", &buffer)
                                .env("COMP_POINT", buffer.len().to_string())
                                .arg(cmd)
                                .arg(current_word)
                                .arg(prev_word)
                                .output() {

                                    let mut result_array = String::from_utf8_lossy(&result.stdout)
                                        .lines()
                                        .map(str::to_string)
                                        .collect::<Vec<_>>();

                                    result_array.sort_unstable();

                                    match result_array.len() {
                                        0 => {
                                            write!(stdout, "\x07")?;
                                            stdout.flush()?;
                                            continue; 
                                        },
                                        1 => {
                                            let remainder = &result_array[0][current_word.len()..];
                                            buffer.push_str(remainder);
                                            buffer.push(' ');
                                            write!(stdout, "{} ", remainder)?;
                                            stdout.flush()?;
                                            continue; 
                                        },
                                        _ => {
                                            if tab_pressed {
                                                write!(stdout, "\r\n")?;
                                                for cmd in &result_array {
                                                    write!(stdout, "{}  ", cmd.trim())?;
                                                }
                                                write!(stdout, "\r\n$ {}", buffer)?;
                                                stdout.flush()?;
                                                continue; 
                                            }else {
                                                let first = &result_array[0][current_word.len()..];
                                                let last = &result_array[result_array.len() - 1][current_word.len()..];

                                                let common_prefix = first
                                                    .chars()
                                                    .zip(last.chars())
                                                    .take_while(|(a,b)| a == b)
                                                    .map(|(a, _)| a)
                                                    .collect::<String>();
                                                if !common_prefix.is_empty() {
                                                    let entry = &common_prefix;
                                                    buffer.push_str(entry);
                                                    write!(stdout, "{}", entry)?;
                                                    stdout.flush()?;
                                                } else {
                                                    tab_pressed = true;
                                                    write!(stdout, "\x07")?;
                                                    stdout.flush()?;
                                                }
                                                continue;
                                            }
                                        }
                                    }

                            }
                                
                            
                        }
                        
                        if let Some(last_slash_index) = last_token.rfind('/') {
                            start_path = &last_token[..last_slash_index + 1];
                            token = last_token[last_slash_index + 1..].to_string();
                        } else {
                            start_path = "./";
                            token = last_token.to_string();
                        }
                        
                        let mut entry_matches = fs::read_dir(&start_path)?
                            .filter_map(|entry| entry.ok())
                            .filter(|entry| entry.file_name().to_string_lossy().starts_with(&token))
                            .map(|entry| entry.file_name().to_string_lossy().into_owned())
                            .collect::<Vec<String>>();

                        entry_matches.sort_unstable();
                        

                        match entry_matches.len() {
                            0 => {
                                write!(stdout, "\x07")?;
                                stdout.flush()?;
                            },
                            1 => {
                                let entry = &entry_matches[0][token.len()..];
                                let entry = format!("{}", if Path::new(&format!("{}{}", start_path, &entry_matches[0])).is_file() {
                                        format!("{} ", entry) 
                                    } else { 
                                        format!("{}/", entry) 
                                    });
                                buffer.push_str(&entry);
                                write!(stdout, "{}", entry)?;
                                stdout.flush()?;    
                            },
                            _ => {
                                if  tab_pressed {
                                    write!(stdout, "\r\n")?;
                                    for entry in &entry_matches {
                                        let display_entry = if Path::new(&format!("{}{}", start_path, entry)).is_file() {
                                            format!("{}  ", entry) 
                                        } else { 
                                            format!("{}/  ", entry) 
                                        };
                                        write!(stdout, "{}  ", display_entry)?;
                                    }
                                    write!(stdout, "\r\n$ {}", buffer)?;
                                    stdout.flush()?;

                                } else {
                                    let first = &entry_matches[0][token.len()..];
                                    let last = &entry_matches[entry_matches.len() - 1][token.len()..];

                                    let common_prefix = first
                                        .chars()
                                        .zip(last.chars())
                                        .take_while(|(a,b)| a == b)
                                        .map(|(a, _)| a)
                                        .collect::<String>();

                                    if common_prefix.len() > 0 {
                                        let entry = &common_prefix;
                                        buffer.push_str(entry);
                                        write!(stdout, "{}", entry)?;
                                        stdout.flush()?;
                                    } else {
                                        tab_pressed = true;
                                        write!(stdout, "\x07")?;
                                        stdout.flush()?;
                                    }
                                }
                            }
                        }   
                    } 
 
                },
                32..=126 => {
                    let c = byte as char;
                    buffer.push(c);
                    write!(stdout, "{}",c)?;
                    stdout.flush()?;
                },
                _ => {}
            }
        }
    }

    Ok(buffer)
}