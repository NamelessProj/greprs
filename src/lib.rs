use std::{io::{self, BufRead, Write}, path::PathBuf};
use walkdir::{DirEntry, WalkDir};

#[derive(Debug, PartialEq)]
pub struct Match<'a> {
    pub line_number: usize,
    pub line: &'a str,
}

pub struct SearchOptions {
    pub ignore_case: bool,
    pub invert_match: bool,
}

pub fn search<R: BufRead>(pattern: &str, reader: R, opts: &SearchOptions, mut on_match: impl FnMut(Match<'_>)) -> io::Result<()> {
    let pattern_lower = pattern.to_lowercase();

    for (i, line) in reader.lines().enumerate() {
        let line = line?;
        let found = if opts.ignore_case {
            line.to_lowercase().contains(&pattern_lower)
        } else {
            line.contains(pattern)
        };

        if found != opts.invert_match {
            on_match(Match { line_number: i + 1, line: &line });
        }
    }

    Ok(())
}

pub fn collect_files(paths: &[PathBuf], recursive: bool) -> io::Result<Vec<DirEntry>> {
    let mut files = Vec::new();

    let max_depth = if recursive {
        usize::MAX
    } else {
        0
    };

    for path in paths {
        for dir_entry in WalkDir::new(path).max_depth(max_depth) {
            match dir_entry {
                Err(err) => eprintln!("greprs: {err}"),
                Ok(entry) if entry.file_type().is_file() => files.push(entry),
                Ok(entry) if !recursive && entry.file_type().is_dir() => eprintln!("greprs: {}: Is a directory", entry.path().display()),
                Ok(_) => {}
            }
        }
    }

    Ok(files)
}

pub fn write_matches(out: &mut impl Write,line_number: bool, prefix: &str, m: Match<'_>) -> io::Result<()> {
    if line_number {
        writeln!(out, "{}{}:{}", prefix, m.line_number, m.line)
    } else {
        writeln!(out, "{}{}", prefix, m.line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "Rust is fast\nrust is fun\nPython is nice";

    fn  run(pattern: &str, ignore_case: bool, invert_match: bool) -> Vec<(usize, String)> {
        let opts = SearchOptions{ ignore_case, invert_match };
        let mut found = Vec::new();

        search(pattern, TEXT.as_bytes(), &opts, |m| {
            found.push((m.line_number, m.line.to_string()));
        }).unwrap();

        found
    }

    #[test]
    fn case_sensitive() {
        assert_eq!(run("Rust", false, false), vec![(1, "Rust is fast".to_string())]);
    }

    #[test]
    fn case_insensitive() {
        assert_eq!(run("Rust", true, false).len(), 2);
    }

    #[test]
    fn invert_match() {
        assert_eq!(run("Rust", true, true), vec![(3, "Python is nice".to_string())]);
    }
}