use std::{io::Write, process::{Command, Output, Stdio}};

macro_rules! path_consts {
    ($dir:literal => $($name:ident = $file:literal),* $(,)?) => {
        $(pub const $name: &str = concat!($dir, "/", $file);)*
    };
}

mod path {
    path_consts! { "tests" =>
        RECIPES = "recipes/",
        BINARY = "binary.bin",
        EMPTY = "empty.txt",
        POEM = "poem.txt",
        SERVER = "server.log",
        SYMBOLS = "symbols.txt",
        TEST1 = "test1.txt",
    }
}

fn greprs(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_greprs"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("failed to run greprs")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[track_caller]
fn assert_prints(args: &[&str], expected: &str) {
    let out = greprs(args);
    assert!(out.status.success(), "args: {args:?}");
    assert_eq!(stdout(&out), expected, "args: {args:?}");
}

fn greprs_stdin(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_greprs"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to run greprs");

    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .expect("failed to write to stdin");

    child.wait_with_output().expect("failed to wait for greprs")
}


// server.log

#[test]
fn matches_case_sensitively_by_default() {
    assert_prints(
        &["ERROR", path::SERVER],
        "2026-03-14 08:15:02 ERROR Failed to send email: connection timed out\n\
         2026-03-14 11:30:00 ERROR Payment service unavailable\n",
    );
}

#[test]
fn shows_line_numbers() {
    assert_prints(
        &["-n", "-i", "error", path::SERVER],
        "4:2026-03-14 08:15:02 ERROR Failed to send email: connection timed out\n\
         7:2026-03-14 09:41:55 error: disk usage at 91%\n\
         10:2026-03-14 11:30:00 ERROR Payment service unavailable\n",
    );
}


#[test]
fn counts_non_matching_lines() {
    assert_prints(&["-c", "-v", "Login", path::SERVER], "10\n");
}

#[test]
fn count_takes_priority_over_line_numbers() {
    assert_prints(&["-c", "-n", "ERROR", path::SERVER], "2\n");
}


// symbols.txt

#[test]
fn treats_brackets_literally() {
    assert_prints(&["[ERROR]", path::SYMBOLS], "[ERROR] brackets are literal here\n");
}

#[test]
fn treats_dollar_and_dot_literally() {
    assert_prints(&["$4.99", path::SYMBOLS], "price: $4.99\n");
}

#[test]
fn searches_pattern_starting_with_dash() {
    assert_prints(&["--", "-starts", path::SYMBOLS], "-starts with a dash\n");
}

#[test]
fn ignores_case_of_accented_letters() {
    assert_prints(&["-i", "école", path::SYMBOLS], "ÉCOLE, école, École\n");
}

#[test]
fn preserves_indentation() {
    assert_prints(
        &["indented", path::SYMBOLS],
        "    indented with spaces\n\tindented with a tab\n",
    );
}


// test1.txt

#[test]
fn strips_carriage_returns() {
    assert_prints(&["hello", path::TEST1], "hello hello, welcome to my shop.\n");
}

#[test]
fn counts_lines_not_occurrences() {
    assert_prints(&["-c", "hello", path::TEST1], "1\n");
}

#[test]
fn matches_last_line_without_newline() {
    assert_prints(&["STOP", path::TEST1], "Why are you reading this... STOP IT!!!\n");
}


// empty.txt and poem.txt

#[test]
fn counts_zero_in_empty_file() {
    let out = greprs(&["-c", "anything", path::EMPTY]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout(&out), "0\n");
}

#[test]
fn nothing_matches_in_non_empty_file() {
    let out = greprs(&["volcano", path::POEM]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(out.stderr.is_empty());
}


// recipes/

#[test]
fn shows_line_numbers_recursively() {
    let out = greprs(&["-r", "-n", "salt", path::RECIPES]);
    let text = stdout(&out);
    assert!(out.status.success());
    assert_eq!(text.lines().count(), 3);
    assert!(text.contains("soup.txt:7:- Olive oil, salt, pepper\n"));
    assert!(text.contains("soup.txt:13:4. Blend, then season with salt and pepper.\n"));
    assert!(text.contains("crepes.txt:7:- A pinch of salt\n"));
}

#[test]
fn counts_per_file_recursively() {
    let out = greprs(&["-r", "-c", "onion", path::RECIPES]);
    let text = stdout(&out);
    assert!(out.status.success());
    assert_eq!(text.lines().count(), 2);
    assert!(text.contains("soup.txt:2\n"));
    assert!(text.contains("crepes.txt:0\n"));
}

#[test]
fn rejects_directory_without_recursive() {
    let out = greprs(&["onion", path::RECIPES]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Is a directory"));
}


// several files, errors and stdin

#[test]
fn prefixes_filenames_when_searching_several_files() {
    assert_prints(
        &["-c", "Server", path::POEM, path::SERVER],
        "tests/poem.txt:0\ntests/server.log:2\n",
    );
}

#[test]
fn skips_invalid_file_and_searches_the_rest() {
    assert_prints(
        &["hello", path::BINARY, path::TEST1],
        "tests/test1.txt:hello hello, welcome to my shop.\n",
    );
}

#[test]
fn reports_missing_file() {
    let out = greprs(&["hello", "tests/missing.txt"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("greprs:"));
}

#[test]
fn succeeds_when_another_file_matches_despite_missing_one() {
    let out = greprs(&["hello", "tests/missing.txt", path::TEST1]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("hello hello"));
}

#[test]
fn rejects_missing_pattern() {
    assert_eq!(greprs(&[]).status.code(), Some(2));
}

#[test]
fn rejects_unknown_option() {
    assert_eq!(greprs(&["--nope", "hello"]).status.code(), Some(2));
}

#[test]
fn searches_standard_input() {
    let out = greprs_stdin(&["-n", "b"], "a\nb\nc\n");
    assert!(out.status.success());
    assert_eq!(stdout(&out), "2:b\n");
}

#[test]
fn keeps_matches_found_before_invalid_utf8() {
    let file = concat!(env!("CARGO_TARGET_TMPDIR"), "/partial.bin");
    std::fs::write(file, b"let a\n\xff\xfe\nlet b\n").unwrap();

    assert_prints(&["let", file], "let a\n");
}

#[test]
fn prints_all_matches_in_file_order() {
    assert_prints(
        &["-n", "-i", "error", path::SYMBOLS, path::SERVER],
        "tests/symbols.txt:3:[ERROR] brackets are literal here\n\
         tests/server.log:4:2026-03-14 08:15:02 ERROR Failed to send email: connection timed out\n\
         tests/server.log:7:2026-03-14 09:41:55 error: disk usage at 91%\n\
         tests/server.log:10:2026-03-14 11:30:00 ERROR Payment service unavailable\n",
    );
}
