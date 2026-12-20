use super::*;
use std::io::{BufRead, IsTerminal, Read, Write};

/// Terminal driver for choice prompts and editable text fields.
#[derive(Clone, Copy, Debug)]
pub struct Terminal {
    interactive: bool,
}
impl Terminal {
    /// Determine whether the terminal can prompt for missing options.
    pub fn is_interactive(input: bool, output: bool) -> bool {
        input && output
    }
}
impl Default for Terminal {
    fn default() -> Self {
        Self {
            interactive: Self::is_interactive(
                io::stdin().is_terminal(),
                io::stdout().is_terminal(),
            ),
        }
    }
}
#[cfg(unix)]
mod mode {
    use super::*;
    use rustix::termios::{self, OptionalActions, Termios};
    pub(super) struct Raw(Termios);
    impl Raw {
        pub fn enter() -> io::Result<Self> {
            termios::tcgetattr(io::stdin())
                .and_then(|saved| {
                    let mut raw = saved.clone();
                    raw.make_raw();
                    termios::tcsetattr(io::stdin(), OptionalActions::Now, &raw)
                        .map(|()| Self(saved))
                })
                .map_err(Into::into)
        }
    }
    impl Drop for Raw {
        fn drop(&mut self) {
            let _ = termios::tcsetattr(io::stdin(), OptionalActions::Now, &self.0);
        }
    }
}
impl CliIo for Terminal {
    fn interactive(&self) -> bool {
        self.interactive
    }
    fn log(&mut self, message: &str) {
        println!("{message}");
    }
    fn ask(&mut self, prompt: Prompt<'_>) -> Result<Option<String>> {
        if !self.interactive {
            return Ok(None);
        }
        #[cfg(unix)]
        let result = mode::Raw::enter().and_then(|_guard| {
            read_answer(&mut io::stdin().lock(), &mut io::stdout().lock(), prompt)
        });
        #[cfg(not(unix))]
        let result = line_answer(prompt);
        result.map_err(output::io_error)
    }
}
#[cfg(not(unix))]
fn line_answer(prompt: Prompt<'_>) -> io::Result<Option<String>> {
    let mut s = String::new();
    let choices = prompt
        .choices
        .iter()
        .map(|o| o.0)
        .collect::<Vec<_>>()
        .join("/");
    print!(
        "{} {} [{}] ",
        prompt.message,
        choices,
        prompt.default.unwrap_or_default()
    );
    io::stdout().flush()?;
    io::stdin().read_line(&mut s).map(|n| (n != 0).then_some(s))
}

enum Key {
    Cancel,
    Enter,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    Clear,
    Backspace,
    Delete,
    Char(char),
    Ignored,
}
fn escape(bytes: &mut dyn Iterator<Item = io::Result<u8>>) -> io::Result<Key> {
    if bytes.next().transpose()? != Some(b'[') {
        return Ok(Key::Ignored);
    }
    let mut sequence = Vec::new();
    for byte in bytes.take(12) {
        let b = byte?;
        sequence.push(b);
        if (0x40..=0x7e).contains(&b) {
            break;
        }
    }
    Ok(match sequence.as_slice() {
        b"A" => Key::Up,
        b"B" => Key::Down,
        b"C" => Key::Right,
        b"D" => Key::Left,
        b"H" => Key::Home,
        b"F" => Key::End,
        b"3~" => Key::Delete,
        _ => Key::Ignored,
    })
}
fn character(head: u8, bytes: &mut dyn Iterator<Item = io::Result<u8>>) -> io::Result<Key> {
    let extra = match head {
        0xc2..=0xdf => 1,
        0xe0..=0xef => 2,
        0xf0..=0xf4 => 3,
        _ => 0,
    };
    let mut data = vec![head];
    for c in bytes.take(extra) {
        data.push(c?);
    }
    Ok(std::str::from_utf8(&data)
        .ok()
        .and_then(|s| s.chars().next())
        .filter(|c| !c.is_control())
        .map_or(Key::Ignored, Key::Char))
}
fn key(bytes: &mut dyn Iterator<Item = io::Result<u8>>) -> io::Result<Key> {
    let Some(byte) = bytes.next().transpose()? else {
        return Ok(Key::Cancel);
    };
    match byte {
        3 | 4 => Ok(Key::Cancel),
        b'\r' | b'\n' => Ok(Key::Enter),
        8 | 127 => Ok(Key::Backspace),
        1 => Ok(Key::Home),
        5 => Ok(Key::End),
        21 => Ok(Key::Clear),
        27 => escape(bytes),
        other => character(other, bytes),
    }
}

struct Editor<'a> {
    prompt: Prompt<'a>,
    text: Vec<char>,
    position: usize,
    choice: usize,
}
impl<'a> Editor<'a> {
    fn new(prompt: Prompt<'a>) -> Self {
        let text = prompt
            .previous
            .chars()
            .filter(|c| !c.is_control())
            .collect::<Vec<_>>();
        let choice = prompt
            .choices
            .iter()
            .position(|(id, _)| Some(*id) == prompt.default)
            .unwrap_or(0);
        Self {
            prompt,
            position: text.len(),
            text,
            choice,
        }
    }
    fn rendered(&self) -> String {
        let mut line = format!("\r\x1b[2K{} ", self.prompt.message);
        if let Some((_, label)) = self.prompt.choices.get(self.choice) {
            line.push_str(&format!(
                "↑ ↓  {label}  ({}/{})",
                self.choice + 1,
                self.prompt.choices.len()
            ));
        } else {
            if let Some(default) = self.prompt.default {
                line.push_str(&format!("[{default}] "));
            }
            line.extend(self.text.iter());
            let back = self.text.len() - self.position;
            if back > 0 {
                line.push_str(&format!("\x1b[{back}D"));
            }
        }
        line
    }
    fn value(&self) -> String {
        if let Some((id, _)) = self.prompt.choices.get(self.choice) {
            return id.to_string();
        }
        let s = self.text.iter().collect::<String>();
        if s.trim().is_empty() {
            self.prompt.default.unwrap_or_default().to_owned()
        } else {
            s
        }
    }
    fn edit(&mut self, key: Key) {
        let count = self.prompt.choices.len();
        if count > 0 {
            match key {
                Key::Up | Key::Left => self.choice = (self.choice + count - 1) % count,
                Key::Down | Key::Right => self.choice = (self.choice + 1) % count,
                _ => {}
            }
            return;
        }
        match key {
            Key::Char(c) => {
                self.text.insert(self.position, c);
                self.position += 1;
            }
            Key::Home => self.position = 0,
            Key::End => self.position = self.text.len(),
            Key::Left => self.position = self.position.saturating_sub(1),
            Key::Right => self.position = (self.position + 1).min(self.text.len()),
            Key::Clear => {
                self.position = 0;
                self.text.clear();
            }
            Key::Backspace if self.position > 0 => {
                self.position -= 1;
                self.text.remove(self.position);
            }
            Key::Delete if self.position < self.text.len() => {
                self.text.remove(self.position);
            }
            _ => {}
        }
    }
}

/// Read one wizard answer from a raw input stream. UTF-8, arrow keys, paste,
/// line editing, cancellation and defaults work independently of the host TTY.
pub fn read_answer(
    input: &mut dyn BufRead,
    output: &mut dyn Write,
    prompt: Prompt<'_>,
) -> io::Result<Option<String>> {
    let mut edit = Editor::new(prompt);
    let mut bytes = input.bytes();
    let result = loop {
        output
            .write_all(edit.rendered().as_bytes())
            .and_then(|()| output.flush())?;
        match key(&mut bytes)? {
            Key::Cancel => break None,
            Key::Enter => break Some(edit.value()),
            other => edit.edit(other),
        }
    };
    output.write_all(b"\r\n").map(|()| result)
}
