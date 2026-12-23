//! `demo_tour::walls`'s tests: the curved demo joins' stops
//! ([`demo_tour::walls::CURVED_JOIN_STOPS`]) against the umbrella row
//! that waits on them ([`demo_tour::walls::UMBRELLA`]).

use demo_tour::walls::{CURVED_JOIN_STOPS, UMBRELLA};
use std::collections::BTreeSet;

/// The umbrella's `blocked_on`, read off its front matter.
fn umbrella_blocked_on() -> BTreeSet<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(UMBRELLA);
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} reads: {e}", path.display()));
    let line = text
        .lines()
        .skip(1)
        .take_while(|l| *l != "---")
        .find_map(|l| l.strip_prefix("blocked_on:"))
        .unwrap_or_else(|| panic!("{UMBRELLA} has a blocked_on in its front matter"));
    line.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty())
        .collect()
}

/// A probe re-pinned onto a new stop has to move the umbrella with
/// it: the rows the join walls wait on and the umbrella's
/// `blocked_on` are one set.
#[test]
fn the_umbrella_waits_on_every_join_stop() {
    let stops: BTreeSet<String> = CURVED_JOIN_STOPS
        .iter()
        .flat_map(|s| s.rows.iter().map(|r| (*r).to_owned()))
        .collect();
    assert_eq!(
        umbrella_blocked_on(),
        stops,
        "{UMBRELLA}'s blocked_on must be exactly the rows walls::CURVED_JOIN_STOPS names"
    );
}

#[test]
fn each_join_wall_has_one_entry_and_a_stop() {
    let mut seen = BTreeSet::new();
    for s in CURVED_JOIN_STOPS {
        assert!(
            seen.insert((s.scene, s.wall)),
            "{} wall {} listed twice",
            s.scene,
            s.wall
        );
        assert!(
            !s.rows.is_empty(),
            "{} wall {} names no stop",
            s.scene,
            s.wall
        );
    }
}
