
enum ParserState {
    Normal,
    SingleQuote,
    DoubleQuote,
}

pub fn command_parser(command: String) -> Vec<Vec<String>> {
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
        let command_arrays = full_command
            .split(|x| x == "|")
            .map(|x| x.to_vec())
            .collect::<Vec<Vec<String>>>();
        command_arrays
}