use std::os::unix::io::AsRawFd;
use std::io;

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

pub struct RawMode {
    original_termios: Termios,
    fd: i32
    
}

impl RawMode {
    pub fn enable() -> io::Result<Self> {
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