mod cli;

use clap::Parser;
use std::{fs::{File}, io::{self, BufRead, BufReader}, process::ExitCode};
use greprs::{SearchOptions, collect_files, search};

fn print_matches<R: BufRead>(cli: &cli::Cli, opts: &SearchOptions, prefix: &str, reader: R) -> io::Result<bool> {
    let mut count = 0usize;

    search(&cli.pattern, reader, opts, |m| {
        count += 1;

        if cli.count {
            return;
        }

        if cli.line_number {
            println!("{}{}:{}", prefix, m.line_number, m.line);
        } else {
            println!("{}{}", prefix, m.line);
        }
    })?;

    if cli.count {
        println!("{}{}", prefix, count);
    }

    Ok(count > 0)
}

fn main() -> ExitCode {
    let cli = cli::Cli::parse();

    let mut matched = false;

    let opts = SearchOptions {
        ignore_case: cli.ignore_case,
        invert_match: cli.invert_match,
    };

    if cli.paths.is_empty() {
        matched = print_matches(&cli, &opts, "", io::stdin().lock()).expect("could not read standard input");
    } else {
        let files = collect_files(&cli.paths, cli.recursive).expect("could not read directory");
        let show_filename = files.len() > 1 || cli.recursive;

        for file in &files {
            let reader = match File::open(file.path()) {
                Ok(f) => BufReader::new(f),
                Err(_) => continue, // Skip unreadable files
            };

            let prefix = if show_filename {
                format!("{}:", file.path().display())
            } else {
                String::new()
            };

            match print_matches(&cli, &opts, &prefix, reader) {
                Ok(m) => matched |= m,
                Err(_) => continue, // Read failed partway, e.g. invalid UTF-8
            }
        }
    }

    if matched {
        ExitCode::SUCCESS   
    } else {
        ExitCode::FAILURE
    }
}
