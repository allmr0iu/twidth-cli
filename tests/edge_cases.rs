use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn empty_stdin_emits_single_newline() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_twidth"))
        .arg("--width")
        .arg("10")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn twidth");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(b"")
        .expect("write stdin");
    let output = child.wait_with_output().expect("wait");
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).expect("stdout utf8"), "\n");
}
