use super::*;
use io::{Cursor, Write};
fn field(previous: &str) -> Prompt<'_> {
    Prompt {
        key: "wasm",
        message: "Wasm file",
        choices: &[],
        default: None,
        previous,
    }
}
fn menu() -> Prompt<'static> {
    Prompt {
        key: "output",
        message: "Output",
        choices: &[("files", "Rust module"), ("package", "Cargo package")],
        default: Some("files"),
        previous: "",
    }
}

#[test]
fn nonterminal_uses_no_raw_mode() {
    let mut terminal = Terminal::default();
    if !terminal.interactive() {
        assert!(terminal.ask(menu()).unwrap().is_none());
    }
}

#[test]
fn retained_input_can_be_corrected() {
    let mut input = Cursor::new(b"\x7fD\r");
    let mut output = vec![];
    let value = read_answer(&mut input, &mut output, field("ABCX")).unwrap();
    assert_eq!(value.as_deref(), Some("ABCD"));
    assert!(String::from_utf8(output).unwrap().contains("ABCX"));
}

#[test]
fn retained_input_can_be_cancelled() {
    assert_eq!(
        read_answer(&mut Cursor::new(b"\x03"), &mut vec![], field("bad")).unwrap(),
        None
    );
}

#[test]
fn down_selects_next() {
    let mut output = vec![];
    let value = read_answer(&mut Cursor::new(b"\x1b[B\r"), &mut output, menu()).unwrap();
    assert_eq!(value.as_deref(), Some("package"));
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Rust module"));
    assert!(text.contains("Cargo package"));
}

#[test]
fn up_wraps() {
    let value = read_answer(&mut Cursor::new(b"\x1b[A\n"), &mut vec![], menu()).unwrap();
    assert_eq!(value.as_deref(), Some("package"));
}

#[test]
fn down_wraps() {
    let value = read_answer(&mut Cursor::new(b"\x1b[B\x1b[B\r"), &mut vec![], menu()).unwrap();
    assert_eq!(value.as_deref(), Some("files"));
}

#[test]
fn menu_ignores_printable_text() {
    let value = read_answer(&mut Cursor::new(b"abc\r"), &mut vec![], menu()).unwrap();
    assert_eq!(value.as_deref(), Some("files"));
}

#[test]
fn arrow_left_from_preselected_item() {
    let p = Prompt {
        default: Some("package"),
        ..menu()
    };
    let value = read_answer(&mut Cursor::new(b"\x1b[D\r"), &mut vec![], p).unwrap();
    assert_eq!(value.as_deref(), Some("files"));
}

#[test]
fn arrow_right_from_first_item() {
    let value = read_answer(&mut Cursor::new(b"\x1b[C\r"), &mut vec![], menu()).unwrap();
    assert_eq!(value.as_deref(), Some("package"));
}

#[test]
fn bracketed_paste() {
    let mut input = Cursor::new("\x1b[200~/tmp/сafé/🐦 client.wasm\x1b[201~\r");
    let path = read_answer(&mut input, &mut vec![], field(""))
        .unwrap()
        .unwrap();
    assert_eq!(path, "/tmp/сafé/🐦 client.wasm");
}

#[test]
fn non_ascii_edition() {
    let mut input = Cursor::new("林x\x08é\r");
    let path = read_answer(&mut input, &mut vec![], field(""))
        .unwrap()
        .unwrap();
    assert_eq!(path, "林é");
}

#[test]
fn backspace_at_zero() {
    let mut input = Cursor::new(b"\x7fhello\r");
    assert_eq!(
        read_answer(&mut input, &mut vec![], field(""))
            .unwrap()
            .unwrap(),
        "hello"
    );
}

#[test]
fn delete_at_end() {
    let mut input = Cursor::new(b"hi\x1b[3~\r");
    assert_eq!(
        read_answer(&mut input, &mut vec![], field(""))
            .unwrap()
            .unwrap(),
        "hi"
    );
}

#[test]
fn move_and_delete() {
    let mut input = Cursor::new(b"ABxd\x1b[D\x1b[D\x1b[3~C\x1b[C!\r");
    let mut output = vec![];
    assert_eq!(
        read_answer(&mut input, &mut output, field(""))
            .unwrap()
            .unwrap(),
        "ABCd!"
    );
    assert!(String::from_utf8(output).unwrap().contains("\x1b[2D"));
}

#[test]
fn home_and_end() {
    let mut input = Cursor::new(b"mid\x1b[Hpre-\x1b[F-post\r");
    assert_eq!(
        read_answer(&mut input, &mut vec![], field(""))
            .unwrap()
            .unwrap(),
        "pre-mid-post"
    );
}

#[test]
fn clear_retained_value() {
    let mut input = Cursor::new(b"\x15new\r");
    assert_eq!(
        read_answer(&mut input, &mut vec![], field("old"))
            .unwrap()
            .unwrap(),
        "new"
    );
}

#[test]
fn edit_with_control_a_and_e() {
    let mut input = Cursor::new(b"2\x011\x053\r");
    assert_eq!(
        read_answer(&mut input, &mut vec![], field(""))
            .unwrap()
            .unwrap(),
        "123"
    );
}

#[test]
fn invalid_control_bytes_ignored() {
    let mut input = Cursor::new(b"\x1bx\xff\x02ok\r");
    assert_eq!(
        read_answer(&mut input, &mut vec![], field(""))
            .unwrap()
            .unwrap(),
        "ok"
    );
}

#[test]
fn default_text() {
    let p = Prompt {
        default: Some("./bindings"),
        ..field("")
    };
    let mut output = vec![];
    assert_eq!(
        read_answer(&mut Cursor::new(b"\r"), &mut output, p)
            .unwrap()
            .unwrap(),
        "./bindings"
    );
    assert!(String::from_utf8(output).unwrap().contains("[./bindings]"));
}

#[test]
fn no_default_blank_input() {
    assert_eq!(
        read_answer(&mut Cursor::new(b"\r"), &mut vec![], field(""))
            .unwrap()
            .unwrap(),
        ""
    );
}

#[test]
fn ctrl_c() {
    assert!(
        read_answer(&mut Cursor::new(b"\x03"), &mut vec![], menu())
            .unwrap()
            .is_none()
    );
}

#[test]
fn ctrl_d() {
    assert!(
        read_answer(&mut Cursor::new(b"abort\x04"), &mut vec![], field(""))
            .unwrap()
            .is_none()
    );
}

#[test]
fn eof() {
    assert!(
        read_answer(&mut Cursor::new(b"cancel"), &mut vec![], field(""))
            .unwrap()
            .is_none()
    );
}

#[test]
fn unix_raw_mode_restored_on_cancellation() {
    #[cfg(unix)]
    {
        let script = r#"
import os, select, subprocess, sys, termios
master, slave = os.openpty()
initial = termios.tcgetattr(slave)
proc = subprocess.Popen([sys.argv[1]], stdin=slave, stdout=slave, stderr=slave)
try:
    assert select.select([master], [], [], 8)[0], 'no terminal prompt'
    output = os.read(master, 4096)
    assert b'Select the contract source' in output, output
    assert termios.tcgetattr(slave) != initial
    os.write(master, b'\x03')
    assert proc.wait(timeout=8) == 130
    restored = termios.tcgetattr(slave)
    # Darwin sets PENDIN transiently when canonical processing resumes.
    for flags in (initial, restored):
        flags[3] &= ~getattr(termios, 'PENDIN', 0)
    assert restored == initial, (restored, initial)
finally:
    if proc.poll() is None:
        proc.kill()
        proc.wait()
    os.close(slave)
    os.close(master)
"#;
        let run = Command::new("python3")
            .args(["-c", script, env!("CARGO_BIN_EXE_colibri-bindgen")])
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
}

#[test]
fn redirected_input() {
    assert!(!Terminal::is_interactive(false, true));
}

#[test]
fn redirected_output() {
    assert!(!Terminal::is_interactive(true, false));
}

#[test]
fn two_terminals() {
    assert!(Terminal::is_interactive(true, true));
}
struct Broken;
impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn broken_output() {
    let mut input = Cursor::new(b"abc");
    let err = read_answer(&mut input, &mut Broken, field("")).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::BrokenPipe);
}
struct BrokenInput;
impl io::Read for BrokenInput {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }
}

#[test]
fn broken_input() {
    let mut stream = io::BufReader::new(BrokenInput);
    assert!(read_answer(&mut stream, &mut vec![], field("")).is_err());
}

#[test]
fn broken_escape_prefix() {
    use io::Read;
    let mut stream = io::BufReader::new(Cursor::new(b"\x1b").chain(BrokenInput));
    assert!(read_answer(&mut stream, &mut vec![], field("")).is_err());
}

#[test]
fn broken_escape_tail() {
    use io::Read;
    let mut stream = io::BufReader::new(Cursor::new(b"\x1b[").chain(BrokenInput));
    assert!(read_answer(&mut stream, &mut vec![], field("")).is_err());
}

#[test]
fn broken_unicode_character() {
    use io::Read;
    let mut stream = io::BufReader::new(Cursor::new(b"\xf0").chain(BrokenInput));
    assert!(read_answer(&mut stream, &mut vec![], field("")).is_err());
}
