//! **Whether a corner's starts are chosen over a box as at its members**
//! ([`super::choose_starts`], over [`super::blocked`]): two or three pairs'
//! runs round four quarter corners, with the draws that
//! `held_cut_question_rows` leaves out, two struts of one code on one
//! segment and cuts beside an edge's flankers.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Cut, Germ, Leaned, NullPlan, SharedAt, SideRun, blocked, choose_starts};
use crate::boolean::overlap::ladder_question_rows::sector;
use crate::boolean::sectors::BoolSector;
use crate::boolean::{BooleanError, Locus, Operand, SideCode, VvContact};
use crate::entity::{FaceKey, HalfEdgeKey, VertexKey};
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Band, Decide, Tol, Vec3};

fn band() -> Band {
    members::band(Tol::witness())
}

fn ray<T: Decide>(turns: f64, aside: T) -> Vec3<T> {
    let (s, c) = (-core::f64::consts::FRAC_PI_2 * turns).sin_cos();
    let (s, c) = (T::from_f64(s), T::from_f64(c));
    Vec3::new(c + s * aside, s - c * aside, T::zero())
}

fn corners<T: Decide>() -> Vec<BoolSector<T>> {
    let up = Vec3::new(T::zero(), T::zero(), T::one());
    (0..4_u32)
        .map(|k| BoolSector {
            he: HalfEdgeKey::from(slotmap::KeyData::from_ffi((1 << 32) | u64::from(k + 1))),
            ..sector(
                ray(f64::from(k + 1), T::zero()),
                ray(f64::from(k), T::zero()),
                up,
            )
        })
        .collect()
}

/// A cut in the middle of a corner, moved, and the side of its line on which
/// the edge it runs beside has its flush flanker (none at zero).
#[derive(Clone, Copy, Debug)]
struct At {
    entry: usize,
    aside: Off,
    beside: i8,
}
/// A run from one cut to another, on one side.
type Run = (At, At, bool);

fn plans<T: Decide>(p: T, runs: &[Run]) -> Vec<NullPlan<T>> {
    let germ = |at: At, inside: bool| {
        let turns = [0.5, 1.5, 2.5, 3.5][at.entry];
        let line = Leaned::upright(ray(turns, off(p, at.aside)).normalize());
        let codes = if inside {
            (SideCode::In, SideCode::Out)
        } else {
            (SideCode::Out, SideCode::In)
        };
        let face = FaceKey::default();
        let cells = ((face, face), (Locus::InFace(face), Locus::InFace(face)));
        let mut cut = Cut::apart(at.entry, line);
        if at.beside != 0 {
            let side = ray(turns + 0.5 * f64::from(at.beside), T::zero());
            cut.beside = Some([side, Vec3::new(T::zero(), T::zero(), T::one())]);
        }
        Germ::new(cut, codes, cells, geom_brep::SectionPick::Only)
    };
    runs.iter()
        .map(|&(from, to, inside)| {
            let (g0, g1) = (germ(from, inside), germ(to, !inside));
            // A strut's other way round is spelled as the strut it is.
            let strut = from.entry == to.entry;
            NullPlan {
                contact: VvContact {
                    a: VertexKey::default(),
                    b: VertexKey::default(),
                },
                runs: vec![[SideRun::directed(g0, g1, false); 2]],
                other: vec![[SideRun::directed(g0, g1, !strut); 2]],
            }
        })
        .collect()
}

fn held<T: Decide>(p: T, runs: &[Run]) -> Result<Option<usize>, BooleanError> {
    let plans = plans(p, runs);
    let members: Vec<usize> = (0..plans.len()).collect();
    blocked(&plans, &members, &corners(), 0, band())
}

/// Which pairs take their other start.
fn chosen<T: Decide>(p: T, runs: &[Run]) -> Result<Vec<bool>, BooleanError> {
    let mut plans = plans(p, runs);
    let members: Vec<usize> = (0..plans.len()).collect();
    let secs = corners();
    let at = SharedAt {
        operand: Operand::A,
        vertex: VertexKey::default(),
        partner: VertexKey::default(),
        others: members[1..].to_vec(),
        secs: &secs,
    };
    choose_starts(&mut plans, &members, &at, 0, band())?;
    Ok(plans.iter().map(|p| p.runs[0][0].swapped).collect())
}

fn draw_runs(draw: &mut Draw, tol: Tol) -> Vec<Run> {
    let moved = |draw: &mut Draw, entry: usize, at: f64| At {
        entry,
        aside: draw.moved(at, tol),
        beside: draw.pick(&[0, 0, 1, -1]),
    };
    (0..draw.pick(&[2usize, 3]))
        .map(|_| {
            let entry = draw.pick(&[0usize, 0, 1]);
            let from = moved(draw, entry, 0.0);
            let inside = draw.pick(&[true, false]);
            let to = match draw.pick(&[0usize, 1, 2]) {
                0 => moved(draw, entry, 0.3),
                k => moved(draw, (entry + k) % 4, 0.0),
            };
            (from, to, inside)
        })
        .collect()
}

fn invariant<X>(got: &Result<X, BooleanError>) -> Option<&'static str> {
    match got {
        Err(BooleanError::ClassificationInvariant { what }) => Some(what),
        _ => None,
    }
}

/// **A box answers `blocked` past a member's fault, and its witness leaves the
/// box's record**: the question alone would certify. The faults are
/// `strut_tree`'s and `tied_held`'s. No such box is given a choice of starts,
/// so none reaches a body.
#[test]
fn a_blocked_box_passes_over_two_kinds_of_fault() {
    let tol = Tol::witness();
    let mut draw = Draw(0x1125_0001);
    let mut tally = Tally::default();
    let faults = core::cell::RefCell::new(std::collections::BTreeMap::new());
    let mut passed_over = 0;
    for _ in 0..30_000 {
        let runs = draw_runs(&mut draw, tol);
        let half = draw.half(tol);
        let (refused, over) = (tally.refused, geom_core::Interval::from_bounds(-half, half));
        trial(
            &mut tally,
            (half, tol),
            |p| held(p, &runs).ok().map(|o| o.is_some()),
            |p| {
                let got = held(p, &runs);
                if let Some(what) = invariant(&got) {
                    *faults.borrow_mut().entry(what).or_insert(0) += 1;
                }
                got.ok().map(|o| o.is_some())
            },
            || format!("{runs:?} ±{half:e}"),
        );
        if tally.refused > refused {
            passed_over += 1;
            assert!(chosen(over, &runs).is_err(), "{runs:?} ±{half:e}");
        }
    }
    eprintln!("blocked alone: {passed_over} passed over a fault");
    eprintln!("blocked alone: {tally:?} {:?}", faults.borrow());
    assert_eq!((tally.wrong, tally.parted), (0, 0), "{:?}", tally.shown);
    assert!(passed_over > 0, "then `holds_beside` is the claim");
}

/// **No choice of starts passes over a fault**: the one that is clear reads
/// every cut against both ends of every run, all decided, so no member ties
/// two that the box read apart.
#[test]
fn a_choice_of_starts_is_every_members() {
    let tol = Tol::witness();
    let mut draw = Draw(0x1125_0002);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..60_000 {
        let runs = draw_runs(&mut draw, tol);
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = chosen(p, &runs).ok();
                *said.entry(got.clone()).or_insert(0) += 1;
                got
            },
            |p| chosen(p, &runs).ok(),
            || format!("{runs:?} ±{half:e}"),
        );
    }
    eprintln!("starts: {said:?} {tally:?}");
    tally.holds_beside("choose_starts", 1000);
}

/// **Each fault, where the box's witness does not meet it**: the first two
/// runs tie 30 tolerances from the middle, and a third holds their cuts
/// whatever they do. `blocked` alone certifies such a box, and the choice of
/// starts refuses it.
#[test]
fn blocked_certifies_past_each_fault_and_no_choice_of_starts_does() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let at = |entry, at: f64, moves: bool, beside| At {
        entry,
        aside: if moves {
            (at, -30.0 * eps, 1.0)
        } else {
            (at, 0.0, 0.0)
        },
        beside,
    };
    // Which far end is read ahead of the other: one way the first run holds the
    // tied one, and answers beside the tie's own escalation.
    let first = -1;
    let poses: [([Run; 3], &str); 2] = [
        (
            [
                (at(0, 0.0, false, 0), at(0, 0.3, false, 0), true),
                (at(0, 0.0, true, 0), at(0, 0.3, true, 0), true),
                (at(3, 0.0, false, 0), at(1, 0.0, false, 0), true),
            ],
            "one segment and one code",
        ),
        (
            [
                (at(0, 0.0, false, 0), at(1, 0.0, false, first), true),
                (at(3, 0.0, false, 0), at(2, 0.0, false, 0), true),
                (at(0, 0.0, true, 0), at(1, 0.0, false, -first), true),
            ],
            "a limit, not a broken invariant",
        ),
    ];
    for (runs, fault) in poses {
        let half = 40.0 * eps;
        let mut tally = Tally::default();
        trial(
            &mut tally,
            (half, tol),
            |p| held(p, &runs).ok().map(|o| o.is_some()),
            |p| held(p, &runs).ok().map(|o| o.is_some()),
            || format!("{runs:?}"),
        );
        let member = held(30.0 * eps, &runs);
        eprintln!("{fault}: {member:?} {tally:?}");
        assert!(
            invariant(&member).is_some_and(|what| what.contains(fault)),
            "{member:?}"
        );
        assert_eq!(
            (tally.answered, tally.refused, tally.certified),
            (1, 1, 1),
            "{fault}"
        );
        let over = geom_core::Interval::from_bounds(-half, half);
        assert!(chosen(over, &runs).is_err(), "{fault}");
    }
}
