use crate::utils::write_to_file;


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