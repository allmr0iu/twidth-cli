use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], input: &str, columns: Option<&str>) -> (String, String, i32) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_twidth"));
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match columns {
        Some(value) => {
            command.env("COLUMNS", value);
        }
        None => {
            command.env_remove("COLUMNS");
        }
    }
    let mut child = command.spawn().expect("spawn twidth");
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        stdin.write_all(input.as_bytes()).expect("write stdin");
    }
    let output = child.wait_with_output().expect("wait");
    (
        String::from_utf8(output.stdout).expect("stdout utf8"),
        String::from_utf8(output.stderr).expect("stderr utf8"),
        output.status.code().unwrap_or(-1),
    )
}

#[test]
fn wraps_at_forced_width() {
    let (stdout, _, code) = run(&["--width", "12"], "alpha beta gamma", None);
    assert_eq!(code, 0);
    assert_eq!(stdout, "alpha beta\ngamma\n");
}

#[test]
fn falls_back_when_columns_missing() {
    let (stdout, _, code) = run(&["--fallback", "10", "--print-width"], "", None);
    assert_eq!(code, 0);
    assert_eq!(stdout, "10 (fallback)\n");
}

#[test]
fn columns_overrides_fallback() {
    let (stdout, _, code) = run(
        &["--fallback", "10", "--print-width"],
        "",
        Some("34"),
    );
    assert_eq!(code, 0);
    assert_eq!(stdout, "34 (environment)\n");
}

#[test]
fn rejects_zero_width() {
    let (_, stderr, code) = run(&["--width", "0"], "", None);
    assert_eq!(code, 2);
    assert!(stderr.contains("positive integer"));
}

#[test]
fn splits_long_words() {
    let (stdout, _, code) = run(&["--width", "5"], "abcdefgh", None);
    assert_eq!(code, 0);
    assert_eq!(stdout, "abcde\nfgh\n");
}

#[test]
fn keeps_blank_lines() {
    let (stdout, _, code) = run(&["--width", "20"], "one\n\ntwo\n", None);
    assert_eq!(code, 0);
    assert_eq!(stdout, "one\n\ntwo\n");
}

#[test]
fn joins_text_arguments() {
    let (stdout, _, code) = run(&["--width", "20", "alpha", "beta"], "", None);
    assert_eq!(code, 0);
    assert_eq!(stdout, "alpha beta\n");
}
