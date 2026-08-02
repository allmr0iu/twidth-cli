# twidth-cli

`twidth` probes terminal width from `COLUMNS`, falls back to a supplied value, and wraps stdin to that width. The probe is deliberately conservative: invalid values are rejected rather than silently clamped.

## Quick start

```
$ printf 'the quick brown fox jumps over the lazy dog\n' | twidth --fallback 24
the quick brown fox
jumps over the lazy dog
```

For a reproducible build:

```
git clone https://github.com/allmr0iu/twidth-cli
cd twidth-cli
cargo build --release
```

## Method

Width resolution follows a short precedence chain:

1. `--width N` forces an explicit column count.
2. `COLUMNS` is read from the environment when it contains a positive integer.
3. `--fallback N` supplies the default, which is 80.

`--print-width` reports the chosen width and its source, which is useful when shell profiles set `COLUMNS` inconsistently.

## Options

| Flag | Meaning |
| --- | --- |
| `--fallback N` | Fallback width; default `80` |
| `--width N` | Override detection |
| `--print-width` | Print chosen width and source |
| `--` | Treat remaining arguments as text |

Text arguments are joined with single spaces. With no text arguments, the command reads standard input.

## Wrapping rules

The wrapper keeps existing blank lines, collapses runs of whitespace inside a line, and splits words longer than the target width. The split is character-based, not byte-based, so UTF-8 input does not panic on a boundary.

Output always ends with a newline when input is present.

## Examples

Probe the current environment:

```
$ twidth --fallback 72 --print-width
72 (fallback)
```

Wrap a fixed string without relying on the terminal:

```
$ twidth --width 18 -- "backup /srv/sqlite to /mnt/archive"
backup /srv/sqlite
to /mnt/archive
```

## Development and tests

```
cargo fmt --check
cargo test
```

The test suite drives the compiled binary with `std::process::Command`, checking fallback, environment override, invalid widths, long-word splitting, and blank-line preservation.

## Limitations

Terminal detection depends on exported `COLUMNS`. Some shells update it only for interactive prompts. For scripts, pass `--width` or `--fallback` so output is stable across environments.

## License

MIT. See `LICENSE`.
