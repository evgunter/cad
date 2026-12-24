//! The PR's own rows alone, so a mutant run needs no build of the whole suite.
#![allow(warnings, clippy::all, clippy::pedantic)]
mod common;
#[path = "crossing_equal_rods.rs"]
mod crossing_equal_rods;
#[path = "shell_pipe_tee.rs"]
mod shell_pipe_tee;
#[path = "shell_rounded_box.rs"]
mod shell_rounded_box;
#[path = "verbs_offd.rs"]
mod verbs_offd;
