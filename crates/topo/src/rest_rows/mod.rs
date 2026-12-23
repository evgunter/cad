//! The rows of the rest of an edge that meets what two faces share
//! (`docs/DESIGN.md` `[topology.tiers]`), compiled once per scalar.

mod at_f64;
mod at_interval;
mod corner_sliver;
pub(crate) mod neck;
pub(crate) mod oracle;

/// The slotted base of `clearance::vertex_alone_rows`, its slot `2s`
/// wide.
fn slotted_base(s: f64) -> [[f64; 3]; 8] {
    [
        [-1.0, -1.0, 0.0],
        [3.0, -1.0, 0.0],
        [3.0, -s, 0.0],
        [0.5, -s, 0.0],
        [0.5, s, 0.0],
        [3.0, s, 0.0],
        [3.0, 1.0, 0.0],
        [-1.0, 1.0, 0.0],
    ]
}

/// **The timing harness of the asks beside what two faces share** (the
/// part asks and the wholeness asks, not the rests): the two rows of
/// `work/embed/the-part-ask-costs-twenty-to-thirty-times-mains-walk-on-a-vertex-alone-pair-and-a-needle-tip.md`,
/// each run with its asks' readings tallied
/// ([`crate::clearance::ask_times`]), one line per row: its seconds, and
/// per kind of reading how many and their seconds. Ignored: it asserts
/// nothing. `local-scripts/time-part-asks.sh` runs it at the gate's
/// build and keeps each row's fastest pass.
#[test]
#[ignore = "a timing harness: local-scripts/time-part-asks.sh"]
fn time_the_asks_beside_what_faces_share_on_two_rows() {
    use crate::clearance::ask_times;
    let rows: [(&str, fn()); 2] = [
        (
            "vertex_alone_rows::two_faces_parting_shallowly_from_a_vertex_they_share_alone_are_certified",
            crate::clearance::vertex_alone_rows::two_faces_parting_shallowly_from_a_vertex_they_share_alone_are_certified,
        ),
        (
            "tongue_rows::at_interval::rows::the_control_tongues_needle_is_refused_at_its_tip_in_each_pose_that_builds",
            crate::tongue_rows::at_interval::rows::the_control_tongues_needle_is_refused_at_its_tip_in_each_pose_that_builds,
        ),
    ];
    for (name, row) in rows {
        let start = std::time::Instant::now();
        let tally = ask_times::armed(row);
        let secs = start.elapsed().as_secs_f64();
        let asks: f64 = tally.iter().map(|&(_, _, s)| s).sum();
        let kinds: Vec<String> = tally
            .iter()
            .map(|(kind, n, s)| format!("{kind:?} {n} in {s:.3} s"))
            .collect();
        println!(
            "ASKS\t{name}\t{secs:.3} s row\t{asks:.3} s asks\t{}",
            kinds.join(", ")
        );
    }
}
