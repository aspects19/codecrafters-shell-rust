use std::{collections::HashMap, env, fs::File, io::{self, BufReader, BufWriter, Read}, path::{Path, PathBuf}};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;

pub fn is_executable_available(other: &str) -> Option<PathBuf> {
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

pub fn change_dir<P: AsRef<Path>>(path: P) {
    let path = path.as_ref();
    if let Ok(valid_dir) = path.try_exists() && valid_dir {
        if let Ok(_sucess_dir_change) = env::set_current_dir(Path::new(path)){

        }else { println!("Could not change directory") }
    } else { println!("cd: {}: No such file or directory", path.display() ) }
}

pub fn write_to_file<P: AsRef<Path>>( path: P, append: bool, content: String ) -> Result<(), io::Error > {
    let mut file = File::options()
        .append(append)
        .create(true)
        .write(true)
        .truncate(!append)
        .open(path)?;

    file.write_all(content.as_bytes())
}

pub fn load_history_from_file(file_name: &str, history: &mut Vec<String>) ->anyhow::Result<()> {
    let f = File::open(file_name)?;
    let mut reader = BufReader::new(f);

    let mut contents = String::new();
    let _ = reader.read_to_string(&mut contents)?;

    for line in contents.lines() {
        history.push(line.trim().into());
    }
    Ok(())
}

pub fn save_history_to_file(file_name: &str, history: &[String], append: bool, appended_count: &mut usize) -> anyhow::Result<()> {
    let file = File::options()
        .append(append)
        .create(true)
        .write(true)
        .truncate(!append)
        .open(file_name)?;
    
    let mut buffer = BufWriter::new(file);

    let start_index = if append { *appended_count } else { 0 };
    
    for  command in history.iter().skip(start_index) {
        writeln!(buffer, "{}", command)?;
    }
    *appended_count = history.len();
    
    buffer.flush()?;
    Ok(())
}

pub fn is_valid_variable_name(variable: &str) -> bool {

    let mut chars = variable.chars();

    match chars.next() {
        Some(c) if c.is_alphabetic() || c == '_' => {}
        Some(_) => return false,
        None => return false
    }

    chars.all(|c| c.is_alphanumeric() || c == '_')
}

pub fn is_valid_variable_char(variable: char, index: usize) -> bool {

    match variable {
        c if c == '_' || index == 1 && c.is_alphabetic() || index != 1 && c.is_alphanumeric() => true,
        _ => false
    }
}

pub fn expand(key: &str, declarations: &mut HashMap<String, String>) -> String {
    if let Some(value) = declarations.get(key) {
        value.to_string()
    } else { //TODO: Returning an Option may be better
        "".to_string()
    }
}
