use std::io::Write;
use std::ops::ControlFlow;
use std::process::{Child, Stdio};
use std::{env, path::Path, process:: Command};
use std::collections::{HashMap, HashSet};

// use anyhow::Ok;

use crate::shell::logger;
use crate::utils::{is_valid_variable_name, load_history_from_file, save_history_to_file};
use crate::{Job, JobStatus, PipelineState, Shell};
use crate::{utils::{change_dir, is_executable_available}};

pub fn echo_handler(rest: &[&str], state: &mut PipelineState, is_last_command: bool) {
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

    if is_last_command {
        logger(rest, redirs, &args, &[]);
    } else {
        state.previous_builtin_output = Some(String::from_utf8_lossy(&args).into_owned());
        state.previous_external_stdout = None;
    }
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

pub fn bins_command_handler(rest: &[&str], shell: &mut Shell, state: &mut PipelineState, is_last_command: bool, children: &mut Vec<Child>, background: bool) -> ControlFlow<()> {
    match rest.len() {
        0 => {ControlFlow::Break(())},
        _ => {
                if let Some(_executable_path) = is_executable_available(rest[0]) { 

                    

                    let redirs: Vec<(usize, &&str)>= rest
                        .into_iter()
                        .enumerate()
                        .filter(|(_, value)| **value == ">" || **value == "1>" || **value == "2>" || **value == ">>" || **value == "1>>" || **value == "2>>")
                        .collect();

                    let has_redirs = !redirs.is_empty();

                    let stdout_config = if is_last_command && !has_redirs {
                        Stdio::inherit() 
                    } else {
                        Stdio::piped() 
                    };

                    let stderr_config = if has_redirs {
                        Stdio::piped()
                    } else {
                        Stdio::inherit()
                    };

                    let args = match redirs.first() {
                        Some(&(index, _redirector)) => &rest[1..index],
                        None => &rest[1..]
                    };

                    let mut command = Command::new(rest[0]);
                    let args = if background && is_last_command {
                        &args.split_last().unwrap_or((&"", &[])).1
                    } else {
                        &args[..]
                    };
                    command.args(args);
                    command.stdout(stdout_config);
                    command.stderr(stderr_config);

                    if let Some(stdout) = state.previous_external_stdout.take() {
                        command.stdin(stdout);
                    } else if let Some(_) = state.previous_builtin_output {
                        command.stdin(Stdio::piped());
                    } else {
                        command.stdin(Stdio::inherit());
                    }

                    if let Ok(mut child) = command.spawn() {
                        
                        if let Some(builtin_text) = state.previous_builtin_output.take() {
                            if let Some(mut child_stdin) = child.stdin.take() {
                                let _ = child_stdin.write_all(builtin_text.as_bytes());
                            }
                        }

                        if is_last_command {
                            if background {
                                let job_number = shell.next_job_number;
                                let pid = child.id();
                                shell.jobs.push(Job {
                                    job_number,
                                    pid,
                                    output: child,
                                    command: rest.join(" "),
                                    status: JobStatus::Running
                                });
                                println!("[{}] {}", job_number, pid);
                            } else {

                                for mut child in children.drain(..) {
                                    let _ = child.wait();
                                }
                                if let Ok(result) = child.wait_with_output() {
                                    logger(rest, redirs, &result.stdout, &result.stderr);
                                }
                            }
                        }  else {
                            state.previous_external_stdout = child.stdout.take();
                            state.previous_builtin_output = None;
                            children.push(child);
                        } 
                        
                        
                        ControlFlow::Continue(())
                        } else {
                            println!("Error occured while executing {}", rest[0]);
                            ControlFlow::Break(())
                        }

                }else {
                    println!("{}: command not found",rest[0]);
                    ControlFlow::Continue(())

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

pub fn history_handler(history: &mut Vec<String>, rest: &[&str], appended_count: &mut usize) -> anyhow::Result<()> {
    match rest.first() {
        Some(&"-r") => {
            if let Some(history_file) = rest.get(1) {
                load_history_from_file(*history_file, history)?;
                Ok(())
            } else {
                anyhow::bail!("history: missing file operand after '-r'");
            }
        }
        Some(&"-w") => {
            if let Some(history_file) = rest.get(1) {
                save_history_to_file(*history_file, history, false, appended_count)?;
                Ok(())
            } else {
                anyhow::bail!("history: missing file operand after '-w'");
            }
        }
        Some(&"-a") => {
            if let Some(history_file) = rest.get(1) {
                save_history_to_file(*history_file, history, true, appended_count)?;
                Ok(())
            } else {
                anyhow::bail!("history: missing file operand after '-a'");
            }
        }
        Some(_) | None => {
            let limit = rest
                .first()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or_else(|| history.len());

            let commands_to_display = history
                .iter()
                .enumerate()
                .rev()
                .take(limit)
                .collect::<Vec<_>>()
                .into_iter()
                .rev();

            for (index, command) in commands_to_display {
                println!("{}  {}", index + 1, command);
            }
            Ok(())
        }
    } 
    
}

pub fn declare_handler( rest: &[&str], declarations: &mut HashMap<String, String>) {
    match rest.len() {
        0 => {}
        _ => {
            if rest[0] == ("-p") {
                if let Some(key) = rest.get(1) {
                    if let Some(value) = declarations.get(*key) {
                        println!("declare -- {}=\"{}\"", key, value);
                    } else {
                        println!("declare: {}: not found", key);
                    }
                }

            }

            if let Some((key, value)) = rest[0].split_once('=') {
                if is_valid_variable_name(key ) {
                    declarations.insert(key.to_string(), value.to_string());
                }  else {
                    println!("declare: `{}': not a valid identifier", rest[0])
                }
            }
        }
    }
    
}