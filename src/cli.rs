use clap::Parser;
use std::path::PathBuf;

const ABOUT: &str = "A small grep clone";

#[derive(Parser, Debug)]
#[command(name = "greprs", version, about = ABOUT, long_about = None)]
pub struct Cli {
    /// Pattern to search for
    pub pattern: String,

    /// Files or directories to search
    pub paths: Vec<PathBuf>,

    /// Case-insensitive match
    #[arg(long, short = 'i')]
    pub ignore_case: bool,

    /// Prefix each match with its line number
    #[arg(long, short = 'n')]
    pub line_number: bool,

    /// Print lines that don't match
    #[arg(long, short = 'v')]
    pub invert_match: bool,

    /// Print only the number of matching lines
    #[arg(long, short = 'c')]
    pub count: bool,

    /// Walk directories
    #[arg(long, short = 'r')]
    pub recursive: bool,

    /// Print only the matched part of each line
    #[arg(long, short = 'o')]
    only_matching: bool,

    /// Print nothing and just return an exit code (0 if found, 1 if not)
    #[arg(long, short = 'q')]
    pub quiet: bool,

    /// Stop after N matches
    #[arg(long, short = 'm')]
    pub max_count: Option<u32>,

    /// Treat the pattern as a literal string, not a regex
    #[arg(long, short = 'F')]
    pub fixed_strings: bool,

    /// Match whole words only
    #[arg(long, short = 'w')]
    pub word_regexp: bool,

    /// The whole line must match
    #[arg(long, short = 'x')]
    pub line_regexp: bool,

    /// Highlight matches with ANSI color code
    #[arg(long)]
    pub color: bool,

    /// Print only the names of the files that match
    #[arg(long, short = 'l', conflicts_with = "files_without_matches")]
    pub files_with_matches: bool,

    /// Print only the names of the files that don't match
    #[arg(short = 'L')]
    pub files_without_matches: bool,
}
