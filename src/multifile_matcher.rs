use std::io::{self, Stdout, Write};

pub fn process_completion<T: AsRef<str>, F>(
    matches: &[T], 
    typed_len: usize,
    buffer: &mut String, 
    stdout: &mut Stdout,  
    tab_pressed: &mut bool,
    mut get_suffix: F,
) -> io::Result<()> 
where F: FnMut(&str) -> char {
    match matches.len()  {
        0 => {
            write!(stdout, "\x07")?;
            stdout.flush()?;
        },
        1 => {
            let match_str = matches[0].as_ref();
            let remainder = &match_str[typed_len..];
            let suffix = get_suffix(match_str);

            buffer.push_str(remainder);
            buffer.push(suffix);
            write!(stdout, "{}{}", remainder, suffix)?;
            stdout.flush()?;
        },
        _ => {
            if *tab_pressed {
                
                write!(stdout, "\r\n")?;
                for m in matches {
                    let m_str = m.as_ref();
                    let suffix = get_suffix(m_str);
                    let display_suffix = if suffix == '/' { "/" } else { "" };

                    write!(stdout, "{}{}  ", m_str, display_suffix)?;
                }
                write!(stdout, "\r\n$ {}", buffer)?;
                stdout.flush()?;
            }else {
                let first = matches.first().unwrap().as_ref();
                let last = matches.last().unwrap().as_ref();

                let common_prefix = first
                    .chars()
                    .zip(last.chars())
                    .take_while(|(a,b)| a == b)
                    .map(|(a, _)| a)
                    .collect::<String>();

                if common_prefix.len() > typed_len {
                    let remainder = &common_prefix[typed_len..];
                    buffer.push_str(remainder);
                    write!(stdout, "{}", remainder)?;
                    stdout.flush()?;
                } else {
                    *tab_pressed = true;
                    write!(stdout, "\x07")?;
                    stdout.flush()?;
                }
            }
        } 
    }
    Ok(())
}