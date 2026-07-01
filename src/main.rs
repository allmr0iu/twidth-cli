use std::env;
use std::fmt;
use std::io::{self, Read};

const DEFAULT_FALLBACK: usize = 80;
const HELP: &str = "twidth [--fallback N] [--width N] [--print-width] [TEXT...]";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WidthSource {
    Override,
    Environment,
    Fallback,
}

impl WidthSource {
    fn label(self) -> &'static str {
        match self {
            WidthSource::Override => "override",
            WidthSource::Environment => "environment",
            WidthSource::Fallback => "fallback",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Width {
    columns: usize,
    source: WidthSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParseError {
    message: String,
}

impl ParseError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Options {
    fallback: usize,
    forced: Option<usize>,
    print_width: bool,
    text: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            fallback: DEFAULT_FALLBACK,
            forced: None,
            print_width: false,
            text: Vec::new(),
        }
    }
}

fn parse_columns(raw: &str) -> Result<usize, ParseError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ParseError::new("width must be a positive integer"));
    }
    match trimmed.parse::<usize>() {
        Ok(0) => Err(ParseError::new("width must be a positive integer")),
        Ok(value) => Ok(value),
        Err(_) => Err(ParseError::new(format!("invalid width: {trimmed}"))),
    }
}

fn detect_with<F>(fallback: usize, lookup: F) -> Width
where
    F: Fn(&str) -> Option<String>,
{
    if let Some(raw) = lookup("COLUMNS") {
        if let Ok(columns) = parse_columns(&raw) {
            return Width {
                columns,
                source: WidthSource::Environment,
            };
        }
    }
    Width {
        columns: fallback.max(1),
        source: WidthSource::Fallback,
    }
}

fn detect(fallback: usize) -> Width {
    detect_with(fallback, |key| env::var(key).ok())
}

fn resolve(forced: Option<usize>, fallback: usize) -> Width {
    match forced {
        Some(columns) => Width {
            columns: columns.max(1),
            source: WidthSource::Override,
        },
        None => detect(fallback),
    }
}

fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let limit = width.max(1);
    let mut lines = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim_end_matches('\r');
        if line.is_empty() {
            lines.push(String::new());
            continue;
        }
        wrap_line(line, limit, &mut lines);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn wrap_line(line: &str, limit: usize, lines: &mut Vec<String>) {
    let mut current = String::new();
    let mut current_len = 0;
    for word in line.split_whitespace() {
        let word_len = word.chars().count();
        if word_len > limit {
            if current_len > 0 {
                lines.push(std::mem::take(&mut current));
                current_len = 0;
            }
            split_long_word(word, limit, lines);
            continue;
        }
        if current_len == 0 {
            current.push_str(word);
            current_len = word_len;
        } else if current_len + 1 + word_len <= limit {
            current.push(' ');
            current.push_str(word);
            current_len += 1 + word_len;
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
            current_len = word_len;
        }
    }
    if current_len > 0 {
        lines.push(current);
    }
}

fn split_long_word(word: &str, limit: usize, lines: &mut Vec<String>) {
    let mut chunk = String::new();
    let mut chunk_len = 0;
    for ch in word.chars() {
        if chunk_len == limit {
            lines.push(std::mem::take(&mut chunk));
            chunk_len = 0;
        }
        chunk.push(ch);
        chunk_len += 1;
    }
    if chunk_len > 0 {
        lines.push(chunk);
    }
}

fn render(text: &str, width: usize) -> String {
    let mut rendered = wrap_text(text, width).join("\n");
    rendered.push('\n');
    rendered
}

fn parse_args<I>(args: I) -> Result<Options, ParseError>
where
    I: IntoIterator<Item = String>,
{
    let mut options = Options::default();
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--fallback" => {
                let value = iter
                    .next()
                    .ok_or_else(|| ParseError::new("--fallback needs a value"))?;
                options.fallback = parse_columns(&value)?;
            }
            "--width" => {
                let value = iter
                    .next()
                    .ok_or_else(|| ParseError::new("--width needs a value"))?;
                options.forced = Some(parse_columns(&value)?);
            }
            "--print-width" => options.print_width = true,
            "--" => {
                options.text.extend(iter);
                break;
            }
            _ if arg.starts_with("--fallback=") => {
                options.fallback = parse_columns(&arg["--fallback=".len()..])?;
            }
            _ if arg.starts_with("--width=") => {
                options.forced = Some(parse_columns(&arg["--width=".len()..])?);
            }
            _ if arg.starts_with('-') => {
                return Err(ParseError::new(format!("unknown option: {arg}")));
            }
            _ => options.text.push(arg),
        }
    }
    Ok(options)
}

fn read_stdin() -> Result<String, io::Error> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer)
}

fn print_help() {
    println!("{HELP}");
    println!("Probe terminal width from COLUMNS and wrap text safely.");
    println!("Options: --fallback N, --width N, --print-width, -h, --help");
}

fn main() {
    let raw: Vec<String> = env::args().skip(1).collect();
    if raw.iter().any(|arg| arg == "-h" || arg == "--help") {
        print_help();
        return;
    }
    let options = match parse_args(raw) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("twidth: {error}");
            std::process::exit(2);
        }
    };
    let width = resolve(options.forced, options.fallback);
    if options.print_width {
        println!("{} ({})", width.columns, width.source.label());
        return;
    }
    let input = if options.text.is_empty() {
        match read_stdin() {
            Ok(input) => input,
            Err(error) => {
                eprintln!("twidth: cannot read stdin: {error}");
                std::process::exit(1);
            }
        }
    } else {
        options.text.join(" ")
    };
    print!("{}", render(&input, width.columns));
}
