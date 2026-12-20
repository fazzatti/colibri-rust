use std::{collections::VecDeque, fs, io, path::Path, process::Command};
use stellar_colibri::{ContractId, NetworkConfig, xdr::Hash};
use stellar_colibri_bindgen::{cli::*, *};
fn wasm() -> &'static str {
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../verification/fixtures/contracts/bindings_demo_contract.wasm"
    )
}
fn id() -> String {
    ContractId(Hash([6; 32])).to_string()
}
fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}
#[derive(Default)]
struct Wizard {
    answers: VecDeque<String>,
    questions: Vec<String>,
    previous: Vec<String>,
    choices: Vec<usize>,
    messages: Vec<String>,
    interactive: bool,
}
impl Wizard {
    fn new(answers: &[&str]) -> Self {
        Self {
            answers: args(answers).into(),
            interactive: true,
            ..Default::default()
        }
    }
}
impl CliIo for Wizard {
    fn interactive(&self) -> bool {
        self.interactive
    }
    fn ask(&mut self, prompt: Prompt<'_>) -> stellar_colibri::Result<Option<String>> {
        self.questions.push(prompt.key.into());
        self.previous.push(prompt.previous.into());
        self.choices.push(prompt.choices.len());
        Ok(self.answers.pop_front())
    }
    fn log(&mut self, note: &str) {
        self.messages.push(note.to_owned());
    }
}
mod flags;
mod options;
mod run;
mod terminal;
mod validation;
