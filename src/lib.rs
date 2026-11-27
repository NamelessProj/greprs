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