# greprs

A small grep clone written in Rust. You give it a piece of text to look for, and it prints every line that contains it. It can search files, folders, or whatever another command pipes into it.

It covers the everyday basics and doesn't try to replace grep or ripgrep. The pattern is matched as plain text, so regular expressions won't work.


## Installation

You need Rust 1.85 or newer. From the project folder:
```sh
cargo install --path .
```

Then you can run `greprs` from anywhere.

To try it without installing, use `cargo run` and put the arguments after `--`:
```sh
cargo run -- hello tests/test1.txt
```

## Usage

```sh
greprs [OPTIONS] <PATTERN> [PATHS]...
```

The pattern is required. You can give one path, several, or none.

| Option | What it does |
| --- | --- |
| `-i`, `--ignore-case` | Ignore upper and lower case |
| `-n`, `--line-number` | Show the line number of each match |
| `-v`, `--invert-match` | Print the lines that don't match |
| `-c`, `--count` | Print how many lines matched instead of the lines themselves |
| `-r`, `--recursive` | Search inside directories and their subdirectories |
| `-h`, `--help` | Show the help |
| `-V`, `--version` | Show the version |

Short options can be combined, so `-rc` is the same as `-r -c`.

`-c` counts lines, so a line containing the word twice count once. With `-v`, it counts lines that don't match. If you use `-c` and `-n` together, you only get the count.

Put quotes `"` around a pattern that contains spaces. If it contains characters your shell treats specially, such as `$` or `*`, use single quotes `'`. If it starts with a dash, put `--` before it so it isn't read as an option.


## Examples

The `tests` folder has sample files, so you can run these from the project folder as they are.


### Ignore case and show line number

```console
$ greprs -n -i error tests/server.log
4:2026-03-14 08:15:02 ERROR Failed to send email: connection timed out
7:2026-03-14 09:41:55 error: disk usage at 91%
10:2026-03-14 11:30:00 ERROR Payment service unavailable
```


### Count the lines that don't match

```console
$ greprs -c -v Login tests/server.log
10
```


### Search a folder

```console
$ greprs -r -n salt tests/recipes
tests/recipes\desserts\crepes.txt:7:- A pinch of salt
tests/recipes\soup.txt:7:- Olive oil, salt, pepper
tests/recipes\soup.txt:13:4. Blend, then season with salt and pepper.
```

This output comes from Windows. On Linux and macOS the paths use forward slashes throughout, and files may be listed in a different order.

When greprs searches more than one file, or you use `-r` with a path, each result starts with the file's path.


### Search for symbols

Characters that mean something special in a regular expression are ordinary text here. The dot below only matches a dot:
```console
$ greprs a.b tests/symbols.txt
a.b is not the same as axb
```

To search for something that starts with a dash:
```console
$ greprs -- -starts tests/symbols.txt
-starts with a dash
```


### Search another command's output

If you don't give a path, greprs reads from standard input:
```sh
cargo --help | greprs -i build
```

greprs reads one line at the time and prints matches as it finds them, so it also works with stream that keeps going, such as `tail -f`. With `-c`, the count only appears once the input ends. The input must be valid UTF-8. If greprs reaches a line that isn't, it stops with an error, after printing any matches that came before it.

If you run greprs without a path and without piping anything in, it waits for you to type. Finish with `Ctrl + Z` then Enter on Windows, or `Ctrl + D` on Linux and macOS. The same happens with `-r`, so use `.` to search the current folder:
```sh
greprs -r hello .
```


## Sample files

| File | What's in it | What it's useful for |
| --- | --- | --- |
| [`tests/test1.txt`](./tests/test1.txt) | A few lines of plain text | A first search |
| [`tests/server.log`](./tests/server.log) | A made-up server log | Case, line numbers, counting and inverted searches |
| [`tests/poem.txt`](./tests/poem.txt) | A short poem with blank lines | Words written in different cases |
| [`tests/recipes`](./tests/recipes/) | Two recipes, one in a subfolder | Recursive search and accented text |
| [`tests/symbols.txt`](./tests/symbols.txt) | Punctuation, indentation, accents and a leading dash | Checking that symbols are taken literally |
| [`tests/empty.txt`](./tests/empty.txt) | Nothing | An empty file |
| [`tests/binary.bin`](./tests/binary.bin) | Bytes that aren't valid UTF-8 | Checking that unreadable files are skipped |

`binary.bin` does contain the word "hello", but searching for it prints nothing because it sits on the same line as bytes that aren't valid UTF-8.


## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | At least one line was selected |
| `1` | No line was selected |
| `2` | The command itself was wrong, for example an unknown option or a missing pattern |

Unlike grep, greprs has no separate code for file errors. A missing file prints a message, and the exit code still depends only on whether something was found elsewhere.


## Things to know

* A file that can't be opened is skipped without a message.
* Files that aren't valid UTF-8 text, including most binaries, are skipped without a message.
* If you pass a folder without `-r`, greprs tells you it's a directory and moves on.
* `-r` searches everything, including hidden files and build folders like `target`. It doesn't read `.gitignore`.
* Symbolic links found inside a folder aren't followed.


## Development

The search and file collection logic is in [`src/lib.rs`](./src/lib.rs), the command line options are defined in [`src/cli.rs`](./src/cli.rs), and the command line interface is in [`src/main.rs`](./src/main.rs).

```sh
cargo test
```

This runs three unit tests covering case-sensitive search, case-insensitive search and inverted matching. They use text written in the code. The files in `tests` are for trying greprs by hand and aren't checked automatically.


## License

MIT. See [LICENSE](./LICENSE).