mod cli;

use clap::Parser;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use std::{fmt::Write as _, fs::File, io::{self, BufRead, BufReader, Write}, process::ExitCode};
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

fn search_files<R: BufRead>(cli: &cli::Cli, opts: &SearchOptions, prefix: &str, reader: R) -> (bool, String) {
    let mut out = String::new();
    let mut count = 0usize;

    let result = search(&cli.pattern, reader, opts, |m| {
        count += 1;

        if cli.count { return; }

        if cli.line_number {
            writeln!(out, "{}{}:{}", prefix, m.line_number, m.line).unwrap();
        } else {
            writeln!(out, "{}{}", prefix, m.line).unwrap();
        }
    });

    if result.is_ok() && cli.count { writeln!(out, "{}{}", prefix, count).unwrap(); }

    (count > 0, out)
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

        let results: Vec<(bool, String)> = files.par_iter().filter_map(|file| {
            let reader = BufReader::new(File::open(file.path()).ok()?);
            let prefix = if show_filename { format!("{}:", file.path().display()) } else { String::new() };

            Some(search_files(&cli, &opts, &prefix, reader))
        }).collect();

        let stdout = io::stdout();
        let mut stdout = stdout.lock();

        for (m, text) in results {
            matched |= m;
            stdout.write_all(text.as_bytes()).unwrap();
        }
    }

    if matched {
        ExitCode::SUCCESS   
    } else {
        ExitCode::FAILURE
    }
}
