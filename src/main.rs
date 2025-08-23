use clap::Parser;
use colored::Colorize;
use notify::{Event, RecursiveMode, Watcher};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

// Add:
// -v --verbose (Print some fun info about the serial port)
// --once and --loop (Find first device and exit, or keep printing them out)
// --color and --no-color (Colors or not)
// Maybe others!

#[derive(clap::Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    #[arg(short = 'v', long, default_value = "false")]
    verbose: bool,

    #[arg(long, default_value = "true")]
    once: bool,

    #[arg(long = "loop", default_value = "false")]
    should_loop: bool,
}

enum ExitReason {
    Happy,
}

fn die(reason: ExitReason) {
    // I really enjoy the block structure of rust.
    std::process::exit(match reason {
        ExitReason::Happy => 0,
    })
}

fn get_current_serial_devices() -> io::Result<HashMap<PathBuf, PathBuf>> {
    let mut all_devices: HashMap<PathBuf, PathBuf> = HashMap::new();

    // I should use less ? in this, probably

    for file in fs::read_dir("/dev/serial/by-id")? {
        let file = file?;
        if file.path().is_symlink() {
            let canonical_path = std::fs::canonicalize(file.path()).unwrap();
            all_devices.insert(file.path(), canonical_path);
        }
    }

    Ok(all_devices)
}

fn get_key_differences(
    first: &HashMap<PathBuf, PathBuf>,
    second: &HashMap<PathBuf, PathBuf>,
) -> HashMap<PathBuf, PathBuf> {
    let a: HashSet<PathBuf> = first.keys().cloned().collect();
    let b: HashSet<PathBuf> = second.keys().cloned().collect();

    let diff = &a - &b;

    let mut differences: HashMap<PathBuf, PathBuf> = HashMap::new();

    for entry in diff {
        let value = first.get(&entry).unwrap();
        differences.insert(entry, value.into());
    }

    differences
}
#[derive(PartialEq, Eq)]
enum Action {
    Ignore,
    Add(PathBuf),
    Delete(PathBuf),
}

impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Add(file) => {
                write!(f, "New Serial Device: {}", file.to_string_lossy().blue())
            }
            Self::Delete(file) => {
                write!(f, "Removed Serial Device: {}", file.to_string_lossy().red())
            }
            Self::Ignore => fmt::Result::Err(fmt::Error),
        }
    }
}

fn handle_event(event: &notify::Event) -> Action {
    if event.kind.is_modify()
        && event.paths.len() == 2
        && let Some(rel_path) = event.paths.get(1)
    {
        return Action::Add(rel_path.to_owned());
    } else if event.kind.is_remove()
        && let Some(rel_path) = event.paths.first()
    {
        return Action::Delete(rel_path.to_owned());
    }

    Action::Ignore
}

fn main() {
    let mut args = Cli::parse();

    if args.once && args.should_loop {
        args.once = false;
    }

    let mut all_files =
        get_current_serial_devices().expect("Failed to read filesystem, do we have permission?");

    let (tx, rx) = std::sync::mpsc::channel::<notify::Result<Event>>();

    let mut watcher = notify::recommended_watcher(tx).unwrap();

    watcher
        .watch(Path::new("/dev/serial/by-id"), RecursiveMode::NonRecursive)
        .unwrap();

    for res in rx {
        if res.is_err() {
            continue;
        }

        // Safe unwrap
        let event = res.unwrap();
        let action = handle_event(&event);

        match &action {
            Action::Ignore => continue,
            Action::Add(file) => {
                let canonical = match std::fs::canonicalize(file) {
                    Ok(path) => path,
                    Err(_) => {
                        println!("Failed to canonicalize path!");
                        println!("File is: {}", file.to_string_lossy());
                        continue;
                    }
                };
                all_files.insert(file.into(), canonical.clone());
                println!("{}", Action::Add(canonical));
            }
            Action::Delete(_file) => {
                if let Ok(current) = get_current_serial_devices() {
                    let differences = get_key_differences(&all_files, &current);
                    for diff in differences.values() {
                        println!("{}", Action::Delete(diff.into()));
                    }
                }
            }
        }

        if args.once {
            die(ExitReason::Happy);
        }
    }
}
