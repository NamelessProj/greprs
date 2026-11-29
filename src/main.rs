use clap::{Parser};
use std::{fs, io, path::PathBuf, process::ExitCode};

use greprs::{SearchOptions, collect_files, search};

#[derive(Parser, Debug)]
#[command(name = "greprs", version, about = "A small grep clone", long_about = None)]
struct Cli {
    /// Pattern to search for
    pattern: String,

    /// Files or directories to search
    paths: Vec<PathBuf>,

    /// Case-insensitive match
    #[arg(long, short)]
    ignore_case: bool,

    /// Prefix each match with its line number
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

fn print_matches(cli: &Cli, opts: &SearchOptions, prefix: &str, contents: &str) -> bool {
    let matches = search(&cli.pattern, contents, opts);
    let matched = !matches.is_empty();

    if cli.count {
        println!("{}{}", prefix, matches.len());
        return matched;
    }

    for m in matches {
        if cli.line_number {
                println!("{}{}:{}", prefix, m.line_number, m.line);
            } else {
                println!("{}{}", prefix, m.line);
            }
    }

    matched
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let mut matched = false;

    let opts = SearchOptions {
        ignore_case: cli.ignore_case,
        invert_match: cli.invert_match,
    };

    if cli.paths.is_empty() {
        let contents = io::read_to_string(io::stdin()).expect("could not read standard input");
        matched = print_matches(&cli, &opts, "", &contents);
    } else {
        let files = collect_files(&cli.paths, cli.recursive).expect("could not read directory");
        let show_filename = files.len() > 1 || cli.recursive;

        for file in &files {
            let contents = match fs::read_to_string(file.path()) {
                Ok(c) => c,
                Err(_) => continue, // Skip unreadable files
            };

            let prefix = if show_filename {
                format!("{}:", file.path().display())
            } else {
                String::new()
            };

            matched |= print_matches(&cli, &opts, &prefix, &contents);
        }
    }

    if matched {
        ExitCode::SUCCESS   
    } else {
        ExitCode::FAILURE
    }
}
