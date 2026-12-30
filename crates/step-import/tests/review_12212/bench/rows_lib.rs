#![allow(warnings, clippy::all)]
pub mod boolean { #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SheetUnshown { ComesNear, Singular, Spent } }
#[path = "ts.rs"] pub mod test_support;
mod one_sheet;
