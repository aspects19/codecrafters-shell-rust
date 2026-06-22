use std::io::{Stdout, Write};

use anyhow::{Ok, Result};

pub fn match_files(matches: Vec<&str>, buffer: &mut String, stdout: &mut Stdout,  tab_pressed: &mut bool) -> Result<()> {
    match matches.len()  {
        0 => {
            write!(stdout, "\x07")?;
            stdout.flush()?;
            Ok(())
        },
        1 => {
            let remainder = &matches[0][buffer.len()..];
            buffer.push_str(remainder);
            buffer.push(' ');
            write!(stdout, "{} ", remainder)?;
            stdout.flush()?;
            Ok(())
        },
        _ => {
            if *tab_pressed {
                
                write!(stdout, "\r\n")?;
                for cmd in &matches {
                    write!(stdout, "{}  ", cmd)?;
                }
                write!(stdout, "\r\n$ {}", buffer)?;
                stdout.flush()?;
                *tab_pressed = false;
                Ok(())
            }else {
                let first = matches.first().unwrap();
                let last = matches.last().unwrap();

                let common_prefix = first
                    .chars()
                    .zip(last.chars())
                    .take_while(|(a,b)| a == b)
                    .map(|(a, _)| a)
                    .collect::<String>();

                if common_prefix.len() > buffer.len() {
                    let remainder = &common_prefix[buffer.len()..];
                    buffer.push_str(remainder);
                    write!(stdout, "{}", remainder)?;
                    stdout.flush()?;
                    Ok(())
                } else {
                    *tab_pressed = true;
                    write!(stdout, "\x07")?;
                    stdout.flush()?;
                    Ok(())
                }
            }
        } 
    }
}