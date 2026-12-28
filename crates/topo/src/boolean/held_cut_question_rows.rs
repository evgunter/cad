//! **Whether a run at a shared corner holds another pair's cut, a box
//! against its members** ([`super::blocked`]): two or three pairs' runs
//! round four quarter corners of one plane, their cuts about each other.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Cut, Germ, Leaned, NullPlan, SideRun, blocked};
use crate::boolean::overlap::ladder_question_rows::sector;
use crate::boolean::sectors::BoolSector;
use crate::boolean::{BooleanError, Locus, SideCode, VvContact};
use crate::entity::{FaceKey, HalfEdgeKey, VertexKey};
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Band, Decide, Tol, Vec3};

pub(super) fn band() -> Band {
    members::band(Tol::witness())
}

/// The direction at `turns` quarters round against the plane's normal, the
/// way the walk goes, and across it by `aside`.
pub(super) fn ray<T: Decide>(turns: f64, aside: T) -> Vec3<T> {
    let (s, c) = (-core::f64::consts::FRAC_PI_2 * turns).sin_cos();
    let (s, c) = (T::from_f64(s), T::from_f64(c));
    Vec3::new(c + s * aside, s - c * aside, T::zero())
}

/// Four quarter corners of `z = 0` in the walk's order, each its own.
pub(super) fn corners<T: Decide>() -> Vec<BoolSector<T>> {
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

/// A cut in the middle of a corner, moved.
type At = (usize, Off);
/// A run from one cut to another, on one side.
type Run = (At, At, bool);

/// The first pair of `runs` with a cut some other's run holds.
fn read<T: Decide>(p: T, runs: &[Run]) -> Result<Option<usize>, BooleanError> {
    let germ = |(entry, aside): At, inside: bool| {
        let turns = [0.5, 1.5, 2.5, 3.5][entry];
        let line = Leaned::upright(ray(turns, off(p, aside)).normalize());
        let (one, other) = if inside {
            (SideCode::In, SideCode::Out)
        } else {
            (SideCode::Out, SideCode::In)
        };
        let face = FaceKey::default();
        let cells = ((face, face), (Locus::InFace(face), Locus::InFace(face)));
        let cut = Cut::apart(entry, line);
        Germ::new(
            cut,
            (one, other),
            cells,
            geom_brep::SectionPick::Only.into(),
        )
    };
    let plans: Vec<_> = runs
        .iter()
        .map(|&(from, to, inside)| {
            let run = SideRun::directed(germ(from, inside), germ(to, !inside), false);
            NullPlan {
                contact: VvContact {
                    a: VertexKey::default(),
                    b: VertexKey::default(),
                },
                runs: vec![[run; 2]],
                other: Vec::new(),
            }
        })
        .collect();
    let members: Vec<usize> = (0..plans.len()).collect();
    blocked(&plans, &members, &corners(), 0, band())
}

/// **A held cut answers past a run read in band.** The first run's one end
/// is in the band's gap of the second's, and holds neither of its cuts; the
/// second, past the same reading, holds the first's other end. Red under a
/// first-refusal loop, over the runs or over one run's cuts.
#[test]
fn a_held_cut_answers_past_a_run_read_in_band() {
    let gap = f64::midpoint(band().zero(), band().escalate());
    let at = |entry, aside| (entry, (aside, 0.0, 0.0));
    let first = (at(0, 0.0), at(1, 0.0), true);
    let second = |aside| (at(0, aside), at(2, 0.0), true);
    for gap in [gap, -gap] {
        let got = read(0.0, &[first, second(gap)]);
        assert!(matches!(got, Ok(Some(0))), "{gap:e}: {got:?}");
    }
    let apart = (at(2, 0.1), at(3, 0.0), true);
    let got = read(0.0, &[first, apart]);
    assert!(matches!(got, Ok(None)), "none is held: {got:?}");
}

/// **A box answers past two struts on one segment that a member refuses.** The
/// two are read in band over the box, which another run answers for, and tie at
/// both ends at its middle member, the witness, so no leaf certifies here.
/// Where the witness does not tie them this question alone certifies, and no
/// choice of starts does
/// ([`super::starts_rows::blocked_certifies_past_each_fault_and_no_choice_of_starts_does`]).
#[test]
fn a_box_answers_past_two_struts_on_one_segment_that_a_member_refuses() {
    let eps = Tol::witness().eps();
    let at = |entry, c: f64, k| (entry, (0.0, c, k));
    let near = 0.3 * eps;
    for (runs, half) in [
        (
            [
                (at(0, -0.7, 0.0), at(0, -near, 0.0), false),
                (at(1, near, 0.0), at(0, 0.0, 0.0), false),
                (at(0, 0.0, -1.0), at(0, -0.7, -1.0), true),
            ],
            1e5 * eps,
        ),
        (
            [
                (at(1, -1e-3, 0.0), at(1, 0.0, 0.0), false),
                (at(0, -near, 1.0), at(1, near, -1.0), true),
                (at(1, -1e-3, 1.0), at(1, 0.0, 0.0), false),
            ],
            3.0 * eps,
        ),
    ] {
        let over = read(geom_core::Interval::from_bounds(-half, half), &runs);
        assert!(matches!(over, Ok(Some(_))), "{over:?}");
        let middle = read(0.0, &runs);
        assert!(
            matches!(middle, Err(BooleanError::ClassificationInvariant { what })
                if what.contains("one segment and one code")),
            "{middle:?}"
        );
    }
}

#[test]
fn a_held_cut_records_what_every_member_records() {
    let tol = Tol::witness();
    let mut draw = Draw(0x1105_2001);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..12_000 {
        let runs: Vec<Run> = (0..draw.pick(&[2usize, 3]))
            .map(|k| {
                let entry = draw.pick(&[0usize, 0, 1]);
                let from = (entry, draw.moved(0.0, tol));
                // A strut, its ends well apart in one corner, or a fan. Two
                // struts on one segment are two pieces of one solid that
                // touch there, one in and one out ([`super::strut_tree`]).
                if k < 2 && draw.pick(&[true, false]) {
                    (from, (entry, draw.moved(0.3, tol)), k == 0)
                } else {
                    let to = (entry + 1) % 4 + draw.pick(&[0, 1]);
                    (from, (to, draw.moved(0.0, tol)), draw.pick(&[true, false]))
                }
            })
            .collect();
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = read(p, &runs).ok().map(|owner| owner.is_some());
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read(p, &runs).ok().map(|owner| owner.is_some()),
            || format!("{runs:?} ±{half:e}"),
        );
    }
    eprintln!("blocked: {said:?} {tally:?}");
    // Two cuts that tie leave the parallel reading's escalation beside the
    // answer ([`crate::star::turn`] catches it).
    tally.holds_beside("blocked", 1000);
}
