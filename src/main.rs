use clap::{Parser};
use std::{path::PathBuf, process::ExitCode};
use std::fs;

use greprs::{SearchOptions, collect_files, search};

#[derive(Parser, Debug)]
#[command(name = "greprs", version, about = "A small grep clone", long_about = None)]
struct Cli {
    /// Pattern to search for
    pattern: String,

    /// Files or directories to search
    #[arg(required = true)]
    paths: Vec<PathBuf>,

    /// Case-insensitive match
    #[arg(long, short)]
    ignore_case: bool,

    /// Prefix each match witch its line number
    #[arg(long, short = 'n')]
    line_number: bool,

    /// Print lines that don't match
    #[arg(long, short = 'v')]
    invert_match: bool,

    /// Print only the number of matching lines
    #[arg(long, short)]
    count: bool,

    /// Walk directories
    #[arg(long, short)]
    recursive: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let mut any_matched = false;

    let opts = SearchOptions {
        ignore_case: cli.ignore_case,
        invert_match: cli.invert_match,
    };

    let files = collect_files(&cli.paths, cli.recursive).expect("could not read direcory");

    let show_filename = files.len() > 1 || cli.recursive;

    for file in &files {
        let contents = match fs::read_to_string(file.path()) {
            Ok(c) => c,
            Err(_) => continue, // Skip unreadable files
        };

        let matches = search(&cli.pattern, &contents, &opts);
        any_matched = !matches.is_empty();

        let prefix = if show_filename {
            format!("{}:", file.path().display())
        } else {
            String::new()
        };

        if cli.count {
            println!("{}{}", prefix, matches.len());
            continue;
        }

        for m in matches {
            if cli.line_number {
                println!("{}{}:{}", prefix, m.line_number, m.line);
            } else {
                println!("{}{}", prefix, m.line);
            }
        }
    }

    if any_matched {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
