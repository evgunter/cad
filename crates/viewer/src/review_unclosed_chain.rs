//! **Reviewer's rows for a chain that does not close**: what the pane
//! says and the picture holds where the chain already cannot be
//! finished, and what a preview costs.
//!
//! Module kind: **vocabulary**
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::unwrap_used
)]

use core::f64::consts::{FRAC_PI_2, PI};
use pncad::geom_core::{Point2, Tol};
use pncad::profile::{ArcData, ArcSide, SketchPlane, Step, Target};

use crate::sketch::{self, LoopEnd};

fn start(x: f64, y: f64) -> Step<f64> {
    Step::Start(Point2::new(x, y))
}
fn at(x: f64, y: f64) -> Step<f64> {
    Step::At(Point2::new(x, y))
}
fn to(x: f64, y: f64) -> Step<f64> {
    Step::LineTo(Target::Point(Point2::new(x, y)))
}
fn fillet(radius: f64) -> Step<f64> {
    Step::Fillet { radius }
}

/// What the picture and the pane hold of `steps`: the leg count, the
/// far end of the last, and the sentence.
fn read(steps: &[Step<f64>]) -> (usize, Option<[f64; 2]>, String) {
    match sketch::preview(SketchPlane::xy(), &[steps.to_vec()], Tol::witness(), 1.0e-4) {
        Ok(drawn) => {
            let lp = &drawn.loops[0];
            let legs = lp.vertices.len() - usize::from(!lp.end.closes());
            let kind = match &lp.end {
                LoopEnd::Closed => "closed",
                LoopEnd::Open => "open",
                LoopEnd::Unfinished(_) => "unfinished",
                LoopEnd::Refused(_) => "refused",
            };
            (
                legs,
                lp.points.last().copied(),
                format!(
                    "[{kind}] {}",
                    drawn.hold().map_or(String::new(), |h| h.to_string())
                ),
            )
        }
        Err(e) => (
            0,
            None,
            format!("[nothing drawn, unfinished {}] {e}", e.is_unfinished()),
        ),
    }
}

/// Chains that no later step can finish, each a step at a time.
fn dead_ends() -> Vec<(&'static str, Vec<Step<f64>>)> {
    vec![
        (
            "a cusp that doubles back over a straight leg, then a filleted side",
            vec![
                start(0.0, 0.0),
                to(0.04, 0.0),
                Step::Cusp,
                Step::Line(0.02),
                Step::Angle(FRAC_PI_2),
                fillet(0.002),
                at(0.0, 0.03),
                Step::Angle(PI),
                fillet(0.002),
                at(-0.02, 0.01),
            ],
        ),
        (
            "two legs, a cusp that doubles back, then a filleted side",
            vec![
                start(0.0, 0.0),
                to(0.04, 0.0),
                to(0.04, 0.03),
                Step::Cusp,
                Step::Line(0.01),
                Step::Angle(PI),
                fillet(0.002),
                at(0.01, 0.01),
                Step::Angle(-3.0 * FRAC_PI_2 / 2.0),
                fillet(0.002),
            ],
        ),
        (
            "a flat fillet between two written sides",
            vec![
                start(0.0, 0.0),
                Step::Angle(0.0),
                fillet(0.001),
                at(0.04, 1.0e-7),
                Step::Angle(1.0e-4),
                Step::Line(0.02),
                Step::Angle(FRAC_PI_2),
                fillet(0.001),
                at(0.01, 0.03),
                Step::Angle(PI),
            ],
        ),
        (
            "a first leg back along a cusp",
            vec![
                start(0.0, 0.0),
                Step::Angle(0.0),
                Step::Line(0.04),
                Step::Cusp,
                Step::Line(0.01),
                Step::Angle(1.0),
                fillet(0.001),
                at(0.05, 0.05),
            ],
        ),
        (
            "a fillet too big for its two written sides",
            vec![
                start(0.0, 0.0),
                Step::Angle(0.0),
                fillet(1.0),
                at(0.02, 0.01),
                Step::Angle(FRAC_PI_2),
                fillet(0.002),
                at(0.0, 0.03),
            ],
        ),
        (
            "a path that crosses itself",
            vec![
                start(0.0, 0.0),
                to(0.04, 0.0),
                to(0.04, 0.03),
                to(0.02, -0.02),
                Step::Angle(PI),
                fillet(0.002),
                at(0.0, -0.03),
            ],
        ),
        (
            "a fillet so flat its arc is not stored as one",
            vec![
                start(0.0, 0.0),
                Step::Angle(0.0),
                fillet(0.001),
                at(0.04, 0.0),
                Step::Angle(1.0e-5),
                fillet(0.001),
                at(0.05, 0.03),
            ],
        ),
    ]
}

/// **After its first leg an outline is not closed, and nothing is wrong
/// with it**: the pane says so, and names no step nobody wrote. Every
/// straight first leg has its close run back along it, so a sentence
/// about that close would greet every outline.
///
/// Red if the pane asks a close nobody wrote.
#[test]
fn review_a_first_leg_is_only_not_closed() {
    let turned = |leg| vec![start(0.0, 0.0), Step::Angle(0.0), leg];
    for steps in [
        vec![start(0.0, 0.0), to(0.04, 0.0)],
        turned(Step::Line(0.04)),
    ] {
        let (legs, _, said) = read(&steps);
        assert_eq!(legs, 1, "{steps:?}: the leg is drawn");
        assert!(said.contains("is not closed"), "{steps:?}: {said}");
    }
}

/// **A chain no later step can finish says why, with a fillet pending
/// as at a leg end**, in one sentence at one step: its straight cusp
/// doubles back, so no path holds it, and the picture stops at the leg
/// before.
///
/// Red if the refusal is dropped at any row from the cusp's leg on, or
/// if the step it names moves as rows are added.
#[test]
fn review_a_dead_end_stays_said_while_a_fillet_is_pending() {
    let (_, steps) = dead_ends().swap_remove(1);
    let (_, _, first) = read(&steps[..5]);
    assert!(
        first.starts_with("[refused] loop 0 step 4: the cusp at"),
        "{first}"
    );
    for end in 5..=steps.len() {
        let (legs, tip, said) = read(&steps[..end]);
        assert_eq!((legs, tip), (2, Some([0.04, 0.03])), "after {end} rows");
        assert_eq!(said, first, "after {end} rows");
    }
}

/// An outline of `sides` sides around a circle, sharp or filleted.
#[allow(clippy::cast_precision_loss)]
fn polygon(sides: usize, filleted: bool) -> Vec<Step<f64>> {
    let r = 0.2;
    let ang = |k: usize| k as f64 / sides as f64 * 2.0 * PI;
    if filleted {
        (0..sides)
            .flat_map(|k| {
                [
                    start(r * ang(k).cos(), r * ang(k).sin()),
                    Step::Angle(ang(k) + FRAC_PI_2),
                    fillet(0.002),
                ]
            })
            .collect()
    } else {
        core::iter::once(start(r, 0.0))
            .chain((1..sides).map(|k| to(r * ang(k).cos(), r * ang(k).sin())))
            .collect()
    }
}

/// Prints the milliseconds a preview of a 200-step path takes as one
/// value moves, the median of nine.
#[test]
#[ignore = "a timing; asserts nothing"]
fn review_time_a_long_path() {
    let sharp = polygon(200, false);
    let round = polygon(67, true);
    let mut closed = sharp.clone();
    closed.push(Step::LineTo(Target::Start));
    let mut refused = sharp.clone();
    refused[100] = refused[99];
    let mut cusped = sharp.clone();
    cusped.splice(3..3, [Step::Cusp, Step::Line(0.0001)]);
    let mut pending = round.clone();
    pending.push(at(0.1, -0.3));
    let mut late = round.clone();
    late[196] = Step::Angle(0.0);
    let mut fused = sharp.clone();
    fused.push(Step::Tangent);
    fused.push(Step::ArcFillet {
        spec: ArcData::Radius {
            r: 0.1,
            side: ArcSide::Left,
        },
        radius: 0.001,
    });
    for (name, steps) in [
        ("closed", closed),
        ("open at a leg end", sharp),
        ("filleted, last pending", round),
        ("filleted, arrival half bound", pending),
        ("filleted, refused late", late),
        ("refused at 100", refused),
        ("a cusp no check passes at 3", cusped),
        ("a radius extension pending", fused),
    ] {
        let mut took: Vec<f64> = (0..9)
            .map(|k| {
                let mut dragged = steps.clone();
                if let Step::Start(p) = &mut dragged[0] {
                    p.x += 1.0e-6 * f64::from(k);
                }
                let begun = std::time::Instant::now();
                let _ = sketch::preview(SketchPlane::xy(), &[dragged], Tol::witness(), 1.0e-4);
                begun.elapsed().as_secs_f64() * 1.0e3
            })
            .collect();
        took.sort_by(f64::total_cmp);
        let (legs, _, said) = read(&steps);
        eprintln!(
            "{name}: {} steps, {legs} legs, {:.2} ms: {}",
            steps.len(),
            took[4],
            said.chars().take(110).collect::<String>()
        );
    }
}

/// **A dead end keeps its step when the close is written**: the cusp is
/// row 3 and the leg back along it row 4, whether or not a last row
/// closes the loop.
///
/// Red at 56caf94e7: the same sentence then names the close, as
/// `loop 0 step 5` after five rows and `loop 0 step 8` after eight.
#[test]
fn review_a_dead_end_keeps_its_step_when_the_close_is_written() {
    let (_, steps) = dead_ends().swap_remove(1);
    let step_of = |said: &str| {
        let (_, from) = said.split_once("loop 0 step ").expect("a step is named");
        from.split_once(": the cusp at")
            .map(|(step, _)| step.to_owned())
    };
    for rows in [5, 8] {
        let open = read(&steps[..rows]).2;
        let mut closed = steps[..rows].to_vec();
        closed.push(Step::LineTo(Target::Start));
        let closed = read(&closed).2;
        assert_eq!(step_of(&open).as_deref(), Some("4"), "{open}");
        assert_eq!(step_of(&closed), step_of(&open), "{rows} rows: {closed}");
    }
}

/// **A dead end is what a refused outline says too**, at its own step and
/// loud, wherever the refused step is: a fillet too big, written after the
/// cusp's leg, waits for it. With no dead end before it the refused step
/// is what is said, the close included.
///
/// Red if a later step's refusal is said in place of the first.
#[test]
fn a_refused_step_after_a_dead_end_waits_for_it() {
    let (_, steps) = dead_ends().swap_remove(1);
    let cusp = read(&steps[..5]).2.replace("[unfinished]", "[refused]");
    let mut later = steps[..6].to_vec();
    later.extend([
        fillet(1.0),
        at(0.01, 0.01),
        Step::Angle(-FRAC_PI_2),
        to(0.0, 0.0),
    ]);
    let mut closed = steps[..5].to_vec();
    closed.push(Step::LineTo(Target::Start));
    for dead in [later, closed] {
        assert_eq!(read(&dead).2, cusp, "{dead:?}");
    }
    let back = [start(0.0, 0.0), to(0.04, 0.0), Step::LineTo(Target::Start)];
    let said = read(&back).2;
    assert!(said.starts_with("[refused] loop 0 step 2: "), "{said}");
}
