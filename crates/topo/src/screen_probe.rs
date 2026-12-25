//! Reviewer probe for PR 11247: what each screen read, and the test as main has it.
#![allow(missing_docs)]
use std::cell::{Cell, RefCell};

/// One pair read behind a screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Whether the test left something undecided.
    pub open: bool,
    /// Whether that stays on the record.
    pub kept: bool,
    /// What the reading behind it came to.
    pub answer: String,
    /// Whether it recorded an end at a vertex off the face it read.
    pub off_face: bool,
}

thread_local! {
    static MAIN: Cell<bool> = const { Cell::new(false) };
    static OFF: Cell<bool> = const { Cell::new(false) };
    static ANSWER: RefCell<String> = const { RefCell::new(String::new()) };
    static ROWS: RefCell<Vec<Row>> = const { RefCell::new(Vec::new()) };
}

pub fn start(main: bool) {
    MAIN.set(main);
    ROWS.take();
}
pub fn finish() -> Vec<Row> {
    MAIN.set(false);
    ROWS.take()
}
pub(crate) fn as_main() -> bool {
    MAIN.get()
}
pub(crate) fn begins() {
    OFF.set(false);
    ANSWER.take();
}
pub(crate) fn off_face() {
    OFF.set(true);
}
pub(crate) fn answer(of: String) {
    ANSWER.replace(of);
}
pub(crate) fn row(open: bool, kept: bool) {
    let row = Row { open, kept, answer: ANSWER.take(), off_face: OFF.get() };
    ROWS.with_borrow_mut(|rows| rows.push(row));
}

/// Whether the mutant `name` is on (`RSP_MUTANT`).
pub(crate) fn mutant(name: &str) -> bool {
    static ON: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ON.get_or_init(|| std::env::var("RSP_MUTANT").unwrap_or_default()) == name
}
