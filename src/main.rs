use clap::{Parser};
use std::path::PathBuf;
use std::fs;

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

fn main() {
    let cli = Cli::parse();

    println!("{cli:#?}\n");

    let pattern = if cli.ignore_case { cli.pattern.to_lowercase() } else { cli.pattern };

    for path in &cli.paths {
        let text = fs::read_to_string(path).expect("could not read file");

        for (i, line) in text.lines().enumerate() {
            let search_line = if cli.ignore_case { &line.to_lowercase() } else { line };

            if search_line.contains(&pattern) {
                if cli.line_number {
                    println!("{}:{}", i + 1, line);
                } else {
                    println!("{line}");
                }
            }
        }
    }
}
