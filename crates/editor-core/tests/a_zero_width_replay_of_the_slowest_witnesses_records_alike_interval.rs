//! **The zero-width replay of the two slowest witnesses records alike
//! with the read door open or shut**: `a_zero_width_replay_records_alike_with_the_read_door_open_or_shut_interval`'s rows for `cut_cylinder`
//! and `die_composed_tour`, in a file of their own because each replays
//! its witness's lanes twice and those lanes are the corpus's slowest
//! (4,282 s and 1,176 s on the hosted slow set; the single-lane rows of
//! `the_lanes_record_alike_at_the_nominal_interval` take 2,446 s and
//! 684 s). They run in the nightly's slow set and in a PR's only where
//! the PR edits this file. The cost is the lanes' own at zero width: no
//! parameter has width there, so the read door never opens.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::a_zero_width_replay_records_alike_with_the_read_door_open_or_shut_interval::{
    records_alike, rows,
};
use crate::corpus;

rows! {
    cut_cylinder: corpus::cut_cylinder::document();
    die_composed_tour: corpus::die_composed_tour::document();
}

/// Probe branch only: the row, then its process's peak, told by a panic.
#[test]
fn probe_peak() {
    die_composed_tour();
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let peak = status.lines().find(|l| l.starts_with("VmHWM")).unwrap();
    panic!("ROW GREEN, {peak}");
}
