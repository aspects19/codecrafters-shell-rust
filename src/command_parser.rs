use std::collections::HashMap;

use crate::utils::is_valid_variable_char;
use crate::utils::expand;

enum ParserState {
    Normal,
    SingleQuote,
    DoubleQuote,
}

pub fn command_parser(command: String, declarations: &mut HashMap<String, String>) -> Vec<Vec<String>> {
    let mut parse_state = ParserState::Normal; 
    let mut full_command: Vec<String> = Vec::new();
    let mut token = String::new();
    let mut escaped = false;

    let mut chars = command.chars().peekable();

    while let Some(c) = chars.next() {
        if escaped {
            token.push(c);
            escaped = false;
            continue;
        }

        match parse_state {
            ParserState::SingleQuote => {
                match c {
                    '\'' => {
                        parse_state = ParserState::Normal;
                    },
                    _ => token.push(c)
                }
            },
            ParserState::DoubleQuote => {
                match c {
                    '"' => {
                        parse_state = ParserState::Normal;
                    },
                    '\\' => escaped = true,
                    '$' => {
                        let mut var_name = String::new();
                        
                        while let Some(&next_c) = chars.peek() {
                            if is_valid_variable_char(next_c, var_name.len()) {
                                var_name.push(chars.next().unwrap());
                            } else {
                                
                                print!("[{}]", var_name);
                                break;
                            }
                        }
                        
                        if var_name.is_empty() {
                            token.push('$');
                        } else {
                            let expanded_value = expand(&var_name, declarations);
                            token.push_str(&expanded_value);
                        }
                    },
                    _ => token.push(c)
                }
            },
            ParserState::Normal => {
                match c {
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
                    '$' => {
                        let mut var_name = String::new();
                        
                        while let Some(&next_c) = chars.peek() {
                            if next_c == '{' {
                                let _ = chars.next().unwrap();
                                continue;
                            } 
                            if next_c == '}' {
                                let _ = chars.next().unwrap();
                                break;
                            }
                            if is_valid_variable_char(next_c, var_name.len()) {
                                var_name.push(chars.next().unwrap());
                            } else {
                                break;
                            }
                        }
                        
                        if var_name.is_empty() {
                            token.push('$');
                        } else {
                            let expanded_value = expand(&var_name, declarations);
                            token.push_str(&expanded_value);
                        }
                    },
                    _ => token.push(c)
                }
            },
        }
    }

    if !token.is_empty() {
        full_command.push(token);
    }

    let command_arrays = full_command
        .split(|x| x == "|")
        .map(|x| x.to_vec())
        .collect::<Vec<Vec<String>>>();
        
    command_arrays
}