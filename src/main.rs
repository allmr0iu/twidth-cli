use std::env;
use std::io::{self, Read};

const DEFAULT_FALLBACK: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Width {
    columns: usize,
}

fn parse_columns(raw: &str) -> Option<usize> {
    match raw.trim().parse::<usize>() {
        Ok(value) if value > 0 => Some(value),
        _ => None,
    }
}

fn detect(fallback: usize) -> Width {
    if let Ok(raw) = env::var("COLUMNS") {
        if let Some(columns) = parse_columns(&raw) {
            return Width { columns };
        }
    }
    Width {
        columns: fallback.max(1),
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
        let mut current = String::new();
        for word in line.split_whitespace() {
            if current.is_empty() {
                current.push_str(word);
            } else if current.len() + 1 + word.len() <= limit {
                current.push(' ');
                current.push_str(word);
            } else {
                lines.push(std::mem::take(&mut current));
                current.push_str(word);
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn render(text: &str, width: usize) -> String {
    let mut rendered = wrap_text(text, width).join("\n");
    rendered.push('\n');
    rendered
}

fn main() {
    let width = detect(DEFAULT_FALLBACK);
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("twidth: cannot read stdin");
        std::process::exit(1);
    }
    print!("{}", render(&input, width.columns));
}
