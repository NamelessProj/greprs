use std::{fs, io};
use std::path::{Path, PathBuf};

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

pub fn collect_files(paths: &[PathBuf], recursive: bool) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for path in paths {
        if path.is_dir() {
            if recursive {
                walk_dir(path, &mut files)?;
            } else {
                eprint!("greprs: {}: Is a directory", path.display());
            }
        } else {
            files.push(path.clone());
        }
    }

    Ok(files)
}

fn walk_dir(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            walk_dir(&path, files)?;
        } else {
            files.push(path);
        }
    }

    Ok(())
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