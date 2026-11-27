use clap::{Parser};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "greprs", version, about = "A small grpe clone", long_about = None)]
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

    println!("file: {}, ignore: {:?}", cli.pattern, cli.ignore_case);
}
