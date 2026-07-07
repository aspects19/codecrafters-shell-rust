use std::fs;
use std::path::Path;
use std::process::Command;
use std::{collections::HashMap, io};
use std::io::{Read, Write};
use std::cmp::min;

use crate::multifile_matcher::process_completion;
use crate::shell::RawMode;


pub fn read_line(commands_array: &Vec<String>, completer: &HashMap<String, String>, history: &Vec<String>) -> io::Result<String> {
    let _enable_raw_mode = RawMode::enable()?;
    let mut buffer = String::new();
    let mut stdout = io::stdout();
    let mut stdin = io::stdin().bytes();
    let mut tab_pressed = false;
    let mut hist_index = Some(history.len());

    loop {
        if let Some(Ok(byte)) = stdin.next() {
            match byte {
                b'\n' | b'\r' => {
                    write!(stdout, "\r\n")?;
                    stdout.flush()?;
                    break;
                },
                b'\x1b' => {
                    if let Some(Ok(b'[')) = stdin.next() {
                        match stdin.next() {
                            Some(Ok(b'A')) => {
                                hist_index = hist_index.unwrap_or(0).checked_sub(1);
                                if hist_index.is_some() {
                                    let command = &history[hist_index.unwrap()];
                                    buffer.clear();
                                    buffer.push_str(command);
                                    write!(stdout, "\r\x1B[K$ {}", command)?;
                                    stdout.flush()?;
                                    
                                }
                            }
                            Some(Ok(b'B')) => {
                                let largest_index = history.len().saturating_sub(1);
                                hist_index = if hist_index.is_some() {
                                    Some(min(hist_index.unwrap() + 1, largest_index))
                                } else {
                                    Some(1)
                                };

                                buffer.clear();
                                
                                if hist_index.unwrap() <= largest_index {
                                    let command = &history[hist_index.unwrap()];
                                    buffer.push_str(command);
                                    write!(stdout, "\r\x1B[K$ {}", command)?;
                                }  else {
                                    write!(stdout, "\r\x1B[K$ ")?;
                                }
                                stdout.flush()?;
                            }
                            _ => {}
                    }
                    }

                },
                127 => {
                    if !buffer.is_empty() {
                        buffer.pop();
                        write!(stdout, "\x08 \x08")?;
                        stdout.flush()?;
                    }
                },
                b'\t' => { 
                    if let Some((_first_token, last_token)) = buffer.clone().rsplit_once(' ')  { //TODO: understand the clone here
                        let args: Vec<&str> = buffer.split(" ").collect();
                        let cmd = args.first().unwrap_or(&"");

                        if let Some(completer_script) = completer.get(*cmd) {
                            
                            let current_word = args.last().unwrap_or(&"");
                            let prev_word = if args.len() >= 2 { args[args.len() - 2] } else { "" };
                           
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

                                process_completion(
                                    &result_array,
                                    current_word.len(),
                                    &mut buffer,
                                    &mut stdout,
                                    &mut tab_pressed,
                                    |_| ' '
                                )?;
                                continue;
                            }
                        }

                        let (start_path, token ) = if let Some(last_slash_index) = last_token.rfind('/') {
                            (&last_token[..last_slash_index +1], &last_token[last_slash_index + 1..])
                        } else {
                            ("./", last_token)
                        };
                        
                        
                        let mut entry_matches = fs::read_dir(&start_path)?
                            .filter_map(|entry| entry.ok())
                            .filter(|entry| entry.file_name().to_string_lossy().starts_with(&token))
                            .map(|entry| entry.file_name().to_string_lossy().into_owned())
                            .collect::<Vec<_>>();

                        entry_matches.sort_unstable();

                        process_completion(
                            &entry_matches,
                            token.len(),
                            &mut buffer,
                            &mut stdout,
                            &mut tab_pressed,
                            |entry| {
                                let path = format!("{}{}", start_path, entry);
                                if Path::new(&path).is_file() { ' ' } else {'/'}
                            }
                        )?;
                        
                    } else {
                        let command_matches = commands_array
                            .iter()
                            .map(|x| x.as_str())
                            .filter(|cmd| cmd.starts_with(&buffer))
                            .collect::<Vec<&str>>();

                        process_completion(
                            &command_matches,
                            buffer.len(),
                            &mut buffer,
                            &mut stdout,
                            &mut tab_pressed,
                            |_| ' '
                        )?;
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