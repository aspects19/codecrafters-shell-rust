use std::{env, path::Path, process:: Command};
use std::collections::{HashMap, HashSet};

use crate::{Job, JobStatus, Shell};
use crate::shell::logger;
use crate::{utils::{change_dir, is_executable_available}};

pub fn echo_handler(rest: &[&str]) {
    let redirs: Vec<(usize, &&str)>= rest
        .into_iter()
        .enumerate()
        .filter(|(_, value)| **value == ">" || **value == "1>" || **value == "2>" || **value == ">>" || **value == "1>>"  || **value == "2>>")
        .collect();
    let args: &[&str] = match redirs.first() {
        Some(redirs) => &rest[..redirs.0],
        None => &rest,
    };
    let mut args = args.join(" ").into_bytes();
    args.push(b'\n');

    logger(rest, redirs, &args, &[]);
}

pub fn bins_array() -> Vec<String> {
    let mut bins: Vec<String> = vec!["echo".to_string(), "exit".to_string()];
    if let Some(paths) = env::var_os("PATH") {
        for path in env::split_paths(&paths) {
            if let Ok(entries) = path.read_dir() {
                for entry in entries.flatten() {
                    let file_path = entry.path();
                    if file_path.is_file() {
                        if let Some(file_name) = file_path.file_name() {
                            if let Some(file_name_str) = file_name.to_str() {
                                bins.push(file_name_str.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    let mut bins = bins
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    bins.sort_unstable();

    bins

}

pub fn cd_handler(path: &[&str]) {
    match path.len() {
        0 => if let Some(home_dir) = env::home_dir() {
            change_dir(home_dir)
            },
        1 => if path[0].trim() == "~" {
                if let Some(home_dir) = env::home_dir() {
                    change_dir(home_dir)
                }
            } else {
                change_dir(path[0]);
            },
        _ => println!("cd: too many arguments")
    }
}

pub fn user_bin_type_handler(other: &[&str]) {
    let user_input_bin = Path::new(other[0]);
            
    if let Some(executable_path) = is_executable_available(other[0]) {
        println!("{} is {}", other[0], executable_path.display());
    } else {
        println!("{}: not found", user_input_bin.display()); 
    }
}

pub fn user_bins_command_handler(rest: &[&str], shell: &mut Shell) {
    match rest.len() {
        0 => {},
        _ => {
            if let Some(_executable_path) = is_executable_available(rest[0]) { 

                let redirs: Vec<(usize, &&str)>= rest
                    .into_iter()
                    .enumerate()
                    .filter(|(_, value)| **value == ">" || **value == "1>" || **value == "2>" || **value == ">>" || **value == "1>>" || **value == "2>>")
                    .collect();

                let args: &[&str] = match redirs.first() {
                    Some(&(index, _redirector)) => &rest[1..index],
                    None => &rest[1..],
                };
                match args.last() == Some(&"&") {
                    true => {
                        if let Ok(output) = Command::new(rest[0])
                            .args(&args[..args.len() - 1])
                            .spawn() {
                                let job_number = shell.next_job_number;
                                let pid = output.id();
                                println!("[{}] {}", job_number, pid);
                                shell.jobs.push(Job {
                                    job_number,
                                    pid,
                                    output: output,
                                    command: rest.join(" ").to_string(),
                                    status: JobStatus::Running,
                                });

                        }else { println!("Could not run command {}", rest[0]) }   
                    },
                    false => {
                        if let Ok(output) = Command::new(rest[0])
                            .args(args)
                            .output() {
                                
                                logger(rest, redirs, &output.stdout, &output.stderr);
                        }else { println!("Could not run command {}", rest[0]) }   
                    }
                }

                         
                
            }else {
                println!("{}: command not found",rest[0])
            }
        }
    }
}

pub fn complete_handler(rest: &[&str],  complete: &mut HashMap<String, String>) {
    match rest.len() {
        0 => {},
        _ => {
            
            if let Some(flag_index) = rest.iter().position(|x| *x == "-p") {
                if let Some(completer) = complete.get(rest[flag_index + 1]) {
                    println!("complete -C '{}' {}", completer.trim(), rest[flag_index + 1].trim()); 
                } else {
                    println!("complete: {}: no completion specification", rest[flag_index + 1]); 
                }
            } else if let Some(flag_index) = rest.iter().position(|x| *x == "-C") {
                if rest.len() > flag_index + 2 {
                    complete.insert(rest[flag_index + 2].to_string(), rest[flag_index + 1].to_string());
                }
            } else if let Some(flag_index) = rest.iter().position(|x| *x == "-r") {
                complete.remove(rest[flag_index + 1]);
            } 

        }
    }
}

pub fn jobs_handler(shell: &mut Shell) {
    let jobs = &mut shell.jobs;

    let last = jobs.len().saturating_sub(1);
    let second_last = jobs.len().saturating_sub(2);

    let mut max_job_number = 0;

    for (i, job) in jobs.iter_mut().enumerate() {

        let marker = if i == last {
            "+"
        } else if i == second_last {
            "-"
        } else {
            " "
        };
        
        if let Ok(Some(status)) = job.output.try_wait() {
            if status.success() {
                job.status = JobStatus::Done;
                let _ = &job.command.pop();
            }
        }

        if job.job_number.max(max_job_number) > max_job_number {
            max_job_number = job.job_number;
        }

        let padded_status = format!("{:<24.24}", job.status.to_string());

        println!("[{}]{}  {} {}", job.job_number, marker, padded_status, job.command);
    }
    shell.next_job_number = max_job_number + 1;let _ = &mut jobs.retain(|job| job.status != JobStatus::Done);

    let occupied_job_numbers: HashSet<usize> = jobs
        .iter()
        .map(|job| job.job_number)
        .collect();
    let mut min_job_number = 1;

    while occupied_job_numbers.contains(&min_job_number) {
        min_job_number += 1;
    }
    shell.next_job_number = min_job_number;
}

pub fn jobs_reaper(shell: &mut Shell) {
    let jobs = &mut shell.jobs;

    let last = jobs.len().saturating_sub(1);
    let second_last = jobs.len().saturating_sub(2);

    for (i, job) in jobs.iter_mut().enumerate() {

        let marker = if i == last {
            "+"
        } else if i == second_last {
            "-"
        } else {
            " "
        };
        
        if let Ok(Some(status)) = job.output.try_wait() {
            if status.success() {
                job.status = JobStatus::Done;
                let _ = &job.command.pop();
            }
        }

        if job.status == JobStatus::Done {

            let padded_status = format!("{:<24.24}", job.status.to_string());
            println!("[{}]{}  {} {}", job.job_number, marker, padded_status, job.command);
            
        }
    }
    let _ = &mut jobs.retain(|job| job.status != JobStatus::Done);

    let occupied_job_numbers: HashSet<usize> = jobs
        .iter()
        .map(|job| job.job_number)
        .collect();
    let mut min_job_number = 1;

    while occupied_job_numbers.contains(&min_job_number) {
        min_job_number += 1;
    }
    shell.next_job_number = min_job_number;
}