use std::io::{self, Read, Write};
use std::os::unix::io::AsRawFd;

use crate::utils::write_to_file;


#[derive(Clone, Copy)]
#[repr(C)]
struct Termios {
    c_iflag: u32,
    c_oflag: u32,
    c_cflag: u32,
    c_lflag: u32,
    cc_t: [u8; 32],
}

const ICANON: u32 = 0o0000002; 
const ECHO: u32 = 0o0000010; 
const TCSANOW: i32 = 0;

unsafe extern "C" {
    fn tcgetattr(fd: i32, termios_p: &mut Termios) -> i32;
    fn tcsetattr(fd: i32, opttional_actions: i32, termios: *const Termios) -> i32;
}

struct RawMode {
    original_termios: Termios,
    fd: i32
    
}

impl RawMode {
    fn enable() -> io::Result<Self> {
        let fd = std::io::stdin().as_raw_fd();
        let mut termios = Termios{
            c_iflag: 0, c_oflag: 0, c_cflag: 0, c_lflag: 0, cc_t: [0; 32]
        };

        unsafe {
            if tcgetattr(fd, &mut termios) != 0 {
                return Err(io::Error::last_os_error());
            }
        }

        let mut raw = termios;
        raw.c_lflag &= !(ICANON | ECHO);

        unsafe {
            if tcsetattr(fd, TCSANOW, &raw) != 0 {
                return Err(io::Error::last_os_error());
            }
        }

        Ok(Self {original_termios: termios, fd})
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        unsafe {
            tcsetattr(self.fd, TCSANOW, &self.original_termios);
        }
    }
}


pub fn read_line() -> io::Result<String> {
    let _raw_mode = RawMode::enable()?;
    let mut buffer = String::new();
    let mut stdout = io::stdout();
    let mut stdin = io::stdin().bytes();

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
                    let available_commands = ["echo", "exit"];
                    if available_commands.
                        iter()
                        .any(|&cmd| cmd.starts_with(&buffer)) {
                            let matches: Vec<&&str> = available_commands
                                .iter()
                                .filter(|&&cmd| cmd.starts_with(&buffer))
                                .collect();
                            if matches.len() == 1 {
                                let remainder = &matches[0][buffer.len()..];
                                buffer.push_str(remainder);
                                buffer.push(' ');
                                write!(stdout, "{} ", remainder)?;
                                stdout.flush()?;
                            } else if matches.len() > 1 {
                                write!(stdout, "\r\n")?;
                                for &cmd in &matches {
                                    write!(stdout, "{}\r\n", cmd)?;
                                }
                                write!(stdout, "$ {}", buffer)?;
                                stdout.flush()?;
                            }
                        } else {
                            //ring bell
                            write!(stdout, "\x07")?;
                            stdout.flush()?;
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


pub fn logger(rest: &[&str], redirs: Vec<(usize, &&str)>, result: &[u8], error: &[u8] ) {
          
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