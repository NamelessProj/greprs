# greprs

A small grep clone written in Rust. Give it some text and some files, and it prints the lines that contain the text.

It covers the everyday basics and isn't a replacement for grep or ripgrep. The pettern is matched as plain text, so regular expressions won't work.


## Insatllation

You need a Rust toolchain recent enough for the 2024 edition (1.85 or newer). From the project folder:
```sh
cargo install --path .
```

To try it without installing, use `cargo run` and put the argumants after `--`:
```sh
cargo run -- hello tests/test1.txt
```

## Usage

```sh
greprs [OPTIONS] <PATTERN> <PATHS>...
```

You need a pattern and at least one path. greprs doesn't read from the standard input, so you can't pipe text into it.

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

When you search more than one file, or use `-r`, each result starts with the file's path.


## Things to know

* Files that can't be read as UTF-8 text, such as most binaries, are skipped without a message.
* If you pass a directory without `-r`, greprs tells you it's a directory and moves on.
* `-r` searches everything, including hidden files and build folders like `target`.
* The exit code doesn't tell you whether anything matched. It's 0 either way, which matters if you use greprs in scripts.


## Developement

The search and file collection logic is in `src/lib.rs`, and the command line interface is in `src/main.rs`.

```sh
cargo test
```


## License

MIT. See [LICENSE](./LICENSE).