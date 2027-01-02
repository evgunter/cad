//! **A cylinder about a screw's axis whose rim leaves the wall at a small
//! angle** (`geom::surfaces::screw_fit::ScrewNet::leaves`): a round wire at its
//! middle, where its flank is square to the cylinder, and near its widest and
//! narrowest, where it is nearly along it; a flank square to the axis, or a hair
//! off it; and a thread at a tolerance as loose as its flank's bend. What each
//! cut holds is known in closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use sweep::{ScrewExtent, ScrewSection, screw_sweep};
use topo::{AtRestBody, BooleanDecision, BooleanError, BooleanResult};

use super::screw_walls_cut_square::{Pose, bar_volume, holds_walls, made};
use super::screw_walls_turned_and_bored::{climb_within, wire_past};
use super::sections_swept_along_a_screw::{DEPTH, P, R, axis, m6_climb, outline, tol};

/// A body of a screw, and a bar about its axis: what the body holds, what the
/// bar does, and what the two share.
struct Cut<'a> {
    body: &'a AtRestBody<f64>,
    bar: &'a AtRestBody<f64>,
    holds: (f64, f64),
    shared: f64,
}

/// A tolerance at which every cut here is made.
const MADE_AT: f64 = 1.0e-7;

/// Every boolean of the two, the symmetric ones with either first, is made and
/// holds what it should ([`holds_walls`]). At a tolerance looser than
/// [`MADE_AT`] one may refuse as undecided: by whether a point lies in a face,
/// or by a margin that it offers that tolerance for, or a looser one. The bar parts two flanks of the screw
/// and leaves what else there is whole on one side, so `walls` of its walls are
/// left by each.
fn every_boolean(what: &str, cut: &Cut<'_>, walls: usize) {
    let (body, bar) = (cut.body, cut.bar);
    let ((a, b), both) = (cut.holds, cut.shared);
    let holds = |op: &str, got: Result<BooleanResult<f64>, BooleanError>, want: f64| {
        let what = format!("{what}, {op}");
        match got {
            Err(refusal) if tol().eps() > MADE_AT => {
                let (said, asked) = (refusal.to_string(), refusal.escalated());
                let inside = matches!(asked, Some((BooleanDecision::Containment { .. }, _)));
                let offered = geom_core::test_support::offered_tolerance(&said);
                assert!(
                    inside || offered.is_some_and(|eps| eps >= MADE_AT),
                    "{what}: {said}"
                );
            }
            got => holds_walls(&what, &made(&what, || got), want, walls),
        }
    };
    holds("bored", topo::subtract(body, bar, tol()), a - both);
    holds("less", topo::subtract(bar, body, tol()), b - both);
    holds("shared", topo::intersect(body, bar, tol()), both);
    holds("shared, bar first", topo::intersect(bar, body, tol()), both);
    holds("joined", topo::union(body, bar, tol()), a + b - both);
    holds(
        "joined, bar first",
        topo::union(bar, body, tol()),
        a + b - both,
    );
}

/// Each hand, in its own stance.
fn stances() -> [(&'static str, Pose, f64); 2] {
    [
        ("right", Pose::upright(), 1.0),
        ("left", Pose::leaning(), -1.0),
    ]
}

/// A coil cut at `share` of its wire's height from its narrowest.
fn coil_is_cut(share: f64) {
    let (about, wire, climb, turns) = (5.0e-3, 0.5e-3, 2.0 * P, 1.4);
    let radius = about + (2.0 * share - 1.0) * wire;
    for (what, pose, hand) in stances() {
        let ends = (-0.6 * climb, (turns + 0.6) * climb);
        let all = turns * PI * wire * wire * 2.0 * PI * about;
        every_boolean(
            &format!("{what} at {share}"),
            &Cut {
                body: &pose.coil((about, wire), hand * climb, turns),
                bar: &pose.bar(radius, ends),
                holds: (all, bar_volume(radius, ends.1 - ends.0)),
                shared: all - turns * wire_past((about, wire), radius),
            },
            2,
        );
    }
}

/// *Red where* the side that a rim leaves a wall to is asked of its bend, which
/// at a wire's middle turns the whole of the small angle it leaves at.
#[test]
fn a_round_wire_is_cut_at_its_middle() {
    coil_is_cut(0.5);
}

/// A wire cut at a fiftieth of its height from its narrowest.
#[test]
fn a_round_wire_is_cut_near_its_narrowest() {
    coil_is_cut(0.02);
}

/// A flank that is square to the axis but for `lean` of a climb.
#[test]
fn a_flank_a_hair_off_square_is_cut() {
    let (turns, radius, low, lean) = (1.4, 2.8e-3, R - DEPTH, 1.0e-5);
    let at = |r: f64, h: f64| (r, (0.1 + h) * P);
    let across = outline(&[
        at(R, 0.0),
        at(R, 0.5),
        at(low, 0.5 + lean),
        at(low, 1.0 - lean),
        at(R, 1.0),
    ]);
    // Two flanks, each `lean` of a climb: a cone's frustum out to the bar, and
    // the bar past that.
    let within = |r: f64| {
        let out = (R - r) / (R - low);
        let frustum = (r * r + r * low + low * low) / 3.0;
        let flanks = 2.0 * lean * (out * r * r + (1.0 - out) * frustum);
        turns * P * PI * (0.5 * r * r + (0.5 - 2.0 * lean) * low * low + flanks)
    };
    for (what, pose, hand) in stances() {
        let section = ScrewSection::Around {
            outline: &across,
            plane: pose.along(0.0),
            axis: axis(0.0),
        };
        let thread = screw_sweep(section, hand * P, ScrewExtent::Turns(turns), tol()).unwrap();
        every_boolean(
            what,
            &Cut {
                body: &thread.body,
                bar: &pose.bar(radius, (-0.6 * P, (turns + 0.6) * P)),
                holds: (within(R), bar_volume(radius, (turns + 1.2) * P)),
                shared: within(radius),
            },
            3,
        );
    }
}

/// An M6 thread, which at 1e-7 leaves the bar at an angle whose square its
/// flank's bend is as large as.
#[test]
fn a_threads_flank_is_cut_between_root_and_crest() {
    let (turns, radius) = (1.4, 2.75e-3);
    for (what, pose, hand) in stances() {
        every_boolean(
            what,
            &Cut {
                body: &pose.thread((0.3 * P, hand), (0.0, turns * P)),
                bar: &pose.bar(radius, (-0.6 * P, (turns + 0.6) * P)),
                holds: (turns * m6_climb(), bar_volume(radius, (turns + 1.2) * P)),
                shared: turns * climb_within(radius),
            },
            3,
        );
    }
}
