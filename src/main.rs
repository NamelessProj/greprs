use clap::{Parser};

#[derive(Parser, Debug)]
#[command(name = "greprs", version, about = "A small grpe clone", long_about = None)]
struct Cli {
    #[arg(long, short)]
    file: String,

    /// Case-insensitive match
    #[arg(long, short, default_value_t = false)]
    ignore_case: bool,

    /// Prefix each match witch its line number
    #[arg(long, short = 'n', default_value_t = false)]
    line_number: bool,

    /// Print lines that don't match
    #[arg(long, short = 'v', default_value_t = false)]
    invert_match: bool,

    /// Print only the number of matching lines
    #[arg(long, short, default_value_t = false)]
    count: bool,

    /// Walk directories
    #[arg(long, short, default_value_t = false)]
    recursive: bool,
}

fn main() {
    let cli = Cli::parse();

    println!("file: {}, ignore: {:?}", cli.file, cli.ignore_case);
}
