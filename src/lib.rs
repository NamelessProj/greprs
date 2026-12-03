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

/// Searches for the given pattern in the provided reader, calling the `on_match` callback for each match found.
/// 
/// ```
/// use greprs::{search, SearchOptions};
/// 
/// let text = "Rust is fast\nrust is fun\nPython is nice";
/// let mut found = Vec::new();
/// let opts = SearchOptions { ignore_case: true, invert_match: false };
/// 
/// search("Rust", text.as_bytes(), &opts, |m| {
///     found.push((m.line_number, m.line.to_string()));
/// }).unwrap();
/// 
/// assert_eq!(found.len(), 2);
/// assert_eq!(found[0], (1, "Rust is fast".to_string()));
/// assert_eq!(found, [(1, "Rust is fast".to_string()), (2, "rust is fun".to_string())]);
/// ```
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

/// Collects all files from the given paths, optionally recursively.
/// 
/// ```
/// use greprs::collect_files;
/// use std::path::PathBuf;
/// 
/// let paths = vec![PathBuf::from("tests")];
/// let files = collect_files(&paths, true).unwrap();
/// 
/// assert!(files.iter().any(|f| f.path().ends_with("poem.txt")));
/// assert!(files.iter().any(|f| f.path().ends_with("test1.txt")));
/// ```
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

/// Writes a match to the given output, optionally including the line number and a prefix.
/// 
/// ```
/// use greprs::{Match, write_matches};
/// 
/// let mut out = Vec::new();
/// let m = Match { line_number: 3, line: "Hello" };
/// write_matches(&mut out, true, "a.txt:", m).unwrap();
/// 
/// assert_eq!(out, b"a.txt:3:Hello\n");
/// ```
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

    fn written(line_number: bool, prefix: &str) -> String {
        let mut out = Vec::new();
        write_matches(&mut out, line_number, prefix, Match { line_number: 3, line: "hello" }).unwrap();
        String::from_utf8(out).unwrap()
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

    #[test]
    fn writes_plain_line() {
        assert_eq!(written(false, ""), "hello\n");
    }

    #[test]
    fn writes_prefix_and_line_number() {
        assert_eq!(written(true, "a.txt:"), "a.txt:3:hello\n");
    }

    #[test]
    fn appends_to_existing_output() {
        let mut out = Vec::new();
        for (line_number, line) in [(1, "a"), (2, "b")] {
            write_matches(&mut out, false, "", Match { line_number, line }).unwrap();
        }
        assert_eq!(out, b"a\nb\n");
    }
}