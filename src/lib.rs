use std::{io, path::PathBuf};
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

pub fn search<'a>(pattern: &str, contents: &'a str, opts: &SearchOptions) -> Vec<Match<'a>> {
    let pattern_lower = pattern.to_lowercase();
    let mut result = Vec::new();

    for (i, line) in contents.lines().enumerate() {
        let found = if opts.ignore_case {
            line.to_lowercase().contains(&pattern_lower)
        } else {
            line.contains(pattern)
        };

        if found != opts.invert_match {
            result.push(Match { line_number: i + 1, line });
        }
    }

    result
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

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "Rust is fast\nrust is fun\nPython is nice";

    fn opts(ignore_case: bool, invert_match: bool) -> SearchOptions {
        SearchOptions { ignore_case, invert_match }
    }

    #[test]
    fn case_sensitive() {
        let r = search("Rust", TEXT, &opts(false, false));
        assert_eq!(r, vec![Match { line_number: 1, line: "Rust is fast" }]);
    }

    #[test]
    fn case_insensitive() {
        let r = search("Rust", TEXT, &opts(true, false));
        assert_eq!(r.len(), 2);
    }

    #[test]
    fn invert_match() {
        let r = search("Rust", TEXT, &opts(true, true));
        assert_eq!(r, vec![Match { line_number: 3, line: "Python is nice" }]);
    }
}