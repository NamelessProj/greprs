# greprs

A small grep clone written in Rust. Give it some text and some files, and it prints the lines that contain the text.

It covers the everyday basics and isn't a replacement for grep or ripgrep. The pattern is matched as plain text, so regular expressions won't work.


## Installation

You need a Rust toolchain recent enough for the 2024 edition (1.85 or newer). From the project folder:
```sh
cargo install --path .
```

To try it without installing, use `cargo run` and put the arguments after `--`:
```sh
cargo run -- hello tests/test1.txt
```

## Usage

```sh
greprs [OPTIONS] <PATTERN> [PATHS]...
```

You need a pattern. If you don't give a path, greprs reads from standard input, so you can pipe text into it. This also applies with `-r`, so use `.` as the path to search the current folder.

| Option | What it does |
| --- | --- |
| `-i`, `--ignore-case` | Ignore upper and lower case |
| `-n`, `--line-number` | Show the line number of each match |
| `-v`, `--invert-match` | Print the lines that don't match |
| `-c`, `--count` | Print how many lines matched instead of the lines themselves |
| `-r`, `--recursive` | Search inside directories and their subdirectories |
| `-h`, `--help` | Show the help |
| `-V`, `--version` | Show the version |


## Examples

Find a word and see which line it's on:
```console
$ greprs -n hello tests/test1.txt
1:hello hello, welcome to my shop.
```

Search without caring about case:
```console
$ greprs -i "stop it" tests/test1.txt
Why are you reading this... STOP IT!!!
```

Search a whole folder:
```sh
greprs -r "SearchOptions" src
```

Count the matching lines in each file:
```sh
greprs -rc "use" src
```

When you search more than one file, or use `-r` with a path, each result starts with the file's path.

Search the output of another command:
```sh
cargo --help | greprs -i "build"
```

greprs reads all of the input before printing anything, so it won't work with a stream that never ends, such as `tail -f`.


## Things to know

* Files that can't be read as UTF-8 text, such as most binaries, are skipped without a message.
* If you pass a directory without `-r`, greprs tells you it's a directory and moves on.
* `-r` searches everything, including hidden files and build folders like `target`.
* The exit code is `0` if any line was selected and `1` if none was.


## Development

The search and file collection logic is in `src/lib.rs`, and the command line interface is in `src/main.rs`.

```sh
cargo test
```


## License

MIT. See [LICENSE](./LICENSE).