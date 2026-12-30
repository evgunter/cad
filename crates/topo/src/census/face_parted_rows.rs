//! **What [`super::faces_parted`] leaves on the record**: one answer to one
//! question, whichever of its tests found it, and of a test that found nothing
//! only what a pair not shown apart rests on.
//!
//! The pair is a pin's half wall in the other half of a ring's bore, the two
//! parallel and one above the other, or level: `aside` puts the pin's half
//! towards or away from the bore's, and `up` lifts it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::k_stats::Bracket;
use geom_core::sym::with_session;
use geom_core::{
    Band, Decide, Interval, Margin, ParamSymbol, Point3, Real, RigidMotion, Sign, Sym, SymBudget,
    Tol, Vec3,
};

use super::super::in_plane::apart_in_plane;
use super::{faces_parted, faces_stand_apart};
use crate::body::Body;
use crate::entity::FaceKey;
use crate::separating::{SeparatingRead, any_parts};
use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet};

/// The bore's radius, and the length of both walls.
const BORE: f64 = 0.25;
const LONG: f64 = 0.2;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn pad() -> f64 {
    crate::boxes::sweep_pad(band())
}

/// What a pair answers, the verdicts it leaves, and what it leaves open: each
/// one's name, and whether it is final.
type Left = (Option<bool>, Vec<(String, Sign)>, Vec<(String, bool)>);

/// A pin's wall: its radius, and the turn it covers.
type Pin = (f64, (f64, f64));

/// The half wall of radius `radius` that faces away from the bore's.
fn half(radius: f64) -> Pin {
    (radius, (0.0, PI))
}

/// The pair with the wall `pin`: what it answers and what it leaves.
fn read<T: Decide + crate::props::AtRestPolicy + geom_brep::ScalarLanes>(
    (pin, turn): Pin,
    [aside, up]: [T; 2],
) -> Left {
    let tol = Tol::witness();
    let mut bore = Body::<T>::new();
    let below = CylFrame::canonical(BORE);
    let bore_wall = cyl_wall_sheet(&mut bore, below, (PI, 2.0 * PI), (0.0, LONG), tol);
    let mut moved = Body::<T>::new();
    let pin_wall = cyl_wall_sheet(&mut moved, CylFrame::canonical(pin), turn, (0.0, LONG), tol);
    let by = RigidMotion::translation(Vec3::new(T::zero(), aside, up)).unwrap();
    let moved = crate::transform::transform_rigid(&moved, &by).unwrap();
    left(|| faces_parted((&bore, bore_wall), (&moved, pin_wall), &[], pad(), band()))
}

/// [`read`] over a box on how far the pin's half stands aside and up.
fn over(pin: Pin, aside: (f64, f64), up: (f64, f64)) -> Left {
    let at = || [boxed("aside", aside), boxed("up", up)];
    with_session(BUDGET, || read(pin, at())).0
}

fn apart(sign: Sign) -> Vec<(String, Sign)> {
    vec![(SeparatingRead::Apart.erased().to_string(), sign)]
}

/// **A pair that the depth clears at every member leaves that one answer**,
/// whatever the directions ahead of it found: a pin half a millimetre under
/// its bore, moved aside by up to a tenth of one. Moved one way a direction
/// parts the two half walls, and moved the other none does; between them the gap
/// along it is in the band, and at the nominal the two axes are one and
/// propose no direction at all. The gap in depth is four tenths at least.
/// Red where the tests are steps of one attempt: the box leaves the
/// direction and the axes' offset undecided, and refuses for good.
#[test]
fn a_pair_that_its_depth_clears_leaves_no_direction_open() {
    let pin = half(BORE - 5e-4);
    let one = (Some(true), apart(Sign::Positive), Vec::new());
    let in_band = 2.0 * pad() + 5.0 * band().zero();
    for aside in [1e-4, -1e-4, in_band, 0.0, 5.0 * band().zero()] {
        assert_eq!(read(pin, [aside, 0.0]), one, "aside by {aside:e}");
    }
    for half in [1e-4, 1e-6] {
        let boxed = over(pin, (-half, half), (0.0, 0.0));
        assert_eq!(boxed, one, "aside by ±{half:e}");
    }
}

/// **A pair that no test parts is one answer too**, no: the pin as wide as
/// the bore, whose two half walls meet along their sides.
#[test]
fn a_pair_that_nothing_parts_leaves_one_answer() {
    let one = (Some(false), apart(Sign::Negative), Vec::new());
    assert_eq!(read(half(BORE), [0.0, 0.0]), one);
    assert_eq!(over(half(BORE), (-1e-3, -1e-4), (0.0, 0.0)), one);
}

/// **What a pair not shown apart rests on is final only where every test is.**
/// The pin is as wide as the bore, and its axis stands five of the band's zeros
/// off the bore's, so whether that offset is a direction no smaller box says.
/// Level with the bore nothing else is open, and the pair is refused for good.
/// Lifted over a box, part of which clears the bore's top, the box is to be
/// divided. Red where the first test alone says whether a smaller box helps.
#[test]
fn a_final_offset_beside_a_wide_gap_asks_for_a_smaller_box() {
    let aside = 5.0 * band().zero();
    let left = |last| {
        (
            Some(false),
            Vec::new(),
            vec![(apart(Sign::Zero).remove(0).0, last)],
        )
    };
    assert_eq!(
        over(half(BORE), (aside, aside), (0.0, 0.0)),
        left(true),
        "level"
    );
    let top = LONG + 2.0 * pad();
    let lifted = over(half(BORE), (aside, aside), (top - 1e-3, top + 1e-3));
    assert_eq!(lifted, left(false), "over the bore's top");
    let clear = over(half(BORE), (aside, aside), (top + 1e-4, top + 1e-3));
    assert_eq!(clear, (Some(true), apart(Sign::Positive), Vec::new()));
}

/// **A pair that one aimed direction clears leaves no other aim open.** The
/// pin's wall is as wide as the bore and covers a little less than the half
/// turn, so its sides stand 39 mm over the bore's half: along the normal of
/// its arcs' chord the two part. It is lifted by half its length, so along the
/// line between the means of the two walls' corners, which is tried first, they
/// do not. Its axis moves a tenth of a millimetre either way of the bore's, so
/// the box does not say whether the axes propose a direction. Red where a
/// direction left undecided stands beside the test that parts the two without it.
#[test]
fn a_pair_that_one_aim_clears_leaves_no_other_aim_open() {
    let pin = (BORE, (0.05 * PI, 0.95 * PI));
    let up = LONG / 2.0;
    let one = (Some(true), apart(Sign::Positive), Vec::new());
    for aside in [-1e-4, 0.0, 1e-4] {
        assert_eq!(read(pin, [aside, up]), one, "aside by {aside:e}");
    }
    assert_eq!(over(pin, (-1e-4, 1e-4), (up, up)), one);
}

/// What `ask` answers and leaves, as [`read`] of its own pair.
fn left(ask: impl FnOnce() -> Option<bool>) -> Left {
    let bracket = Bracket::open();
    let answer = ask();
    let run = bracket.finish();
    let verdicts = run
        .verdicts
        .iter()
        .map(|v| (v.predicate.to_string(), v.sign));
    let open =
        (run.escalations.iter()).map(|e| (e.predicate().to_string(), e.source.terminal_sliver));
    (answer, verdicts.collect(), open.collect())
}

/// The parameter `name` over `lo` to `hi`, in the session open now.
fn boxed(name: &str, (lo, hi): (f64, f64)) -> Sym<Interval> {
    let v = ParamSymbol::new(test_utils::symbol_id(name));
    Sym::param_over(v, Interval::from_bounds(lo, hi), lo, hi)
}

const BUDGET: SymBudget = SymBudget {
    max_terms: 4096,
    max_degree: 128,
};

/// **A pin lifted in a half-round cradle is apart whichever of the two is
/// handed in first.** The pin's lower half wall is half a millimetre under the
/// cradle's and lifted by 0.3 to 0.7 mm. The gap in depth about the cradle's
/// axis clears at every member, and about the pin's own it is undecided over
/// the box. Red where the depths are read as steps of one attempt.
#[test]
fn a_depth_that_clears_leaves_no_other_depth_open() {
    with_session(BUDGET, || {
        let tol = Tol::witness();
        let (mut cradle, mut pin) = (Body::new(), Body::new());
        let (lower, of) = ((PI, 2.0 * PI), CylFrame::canonical);
        let a = cyl_wall_sheet(&mut cradle, of(BORE), lower, (0.0, LONG), tol);
        let b = cyl_wall_sheet(&mut pin, of(BORE - 5e-4), lower, (0.0, LONG), tol);
        let level = boxed("level", (0.0, 0.0));
        let up = Vec3::new(level, boxed("lift", (3e-4, 7e-4)), level);
        let pin = crate::transform::transform_rigid(&pin, &RigidMotion::translation(up).unwrap());
        let (cradle, pin) = (cradle, pin.unwrap());
        let one = (Some(true), apart(Sign::Positive), Vec::new());
        let (a, b) = ((&cradle, a), (&pin, b));
        assert_eq!(left(|| faces_stand_apart(a, b, &[], band())), one);
        assert_eq!(left(|| faces_stand_apart(b, a, &[], band())), one);
    });
}

/// The corners of a metre cube with its least corner at `[x, 0, z]`, and which
/// of its faces, in their order, has the outward normal `n`.
fn cube_face<T: Decide + crate::props::AtRestPolicy>(
    (x, z): (T, T),
    n: [f64; 3],
) -> (Body<T>, FaceKey) {
    let tol = Tol::witness();
    let k = T::from_f64;
    let model = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let along = |f| {
        let of = crate::face_normal::face_plane(&model, f)
            .expect("a plane")
            .normal;
        of.x * n[0] + of.y * n[1] + of.z * n[2] > 0.99
    };
    let at = model
        .faces()
        .position(|(f, _)| along(f))
        .expect("a face along it");
    let body = brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let by = RigidMotion::translation(Vec3::new(x, k(0.0), z)).unwrap();
    let body = crate::transform::transform_rigid(&body, &by).unwrap();
    let face = body.faces().nth(at).expect("the same faces").0;
    (body, face)
}

/// **A face that stands clear of another's plane parts the two whichever role
/// it is tried in first.** The top of one cube, and the near side of a second a
/// metre past it, whose foot may be over the top's plane or under it: whether
/// that side stands on the top's plane no reading of the box says, and the top
/// stands clear of the side's plane at every member. Red where the two roles
/// are read as steps of one attempt.
#[test]
fn a_role_that_parts_two_planes_leaves_the_other_no_question() {
    with_session(BUDGET, || {
        let still = boxed("level", (0.0, 0.0));
        let (first, top) = cube_face((still, still), [0.0, 0.0, 1.0]);
        let past = still + Sym::<Interval>::from_f64(2.0);
        let up = boxed("up", (1.0 - 1e-3, 1.0 + 1e-3));
        let (second, side) = cube_face((past, up), [-1.0, 0.0, 0.0]);
        let (top, side) = ((&first, top), (&second, side));
        for (a, b, order) in [(top, side, "the top first"), (side, top, "the side first")] {
            let (answer, _, open) = left(|| apart_in_plane(a, b, &[], band()));
            assert_eq!((answer, open), (Some(true), Vec::new()), "{order}");
        }
    });
}

/// **A pair that a reading refused is no answer**: `None`, and no verdict.
/// The first has a face with no cover. The second is two squares of one plane
/// whose near sides stand apart by five of the band's zeros, so whether one's
/// corner is out of the other is refused, though both have their covers. Red
/// where either refusal reads as "not shown apart".
#[test]
fn a_pair_that_a_reading_refused_is_not_answered() {
    let mut wall = Body::<f64>::new();
    let of = CylFrame::canonical(BORE);
    let on_wall = cyl_wall_sheet(&mut wall, of, (0.0, PI), (0.0, LONG), Tol::witness());
    let mut bare = Body::<f64>::new();
    let away = Point3::new(3.0, 0.0, 0.0);
    let seed = bare.mvfs(away, geom_brep::FaceSense::ALONG).unwrap();
    let uncovered = ((&wall, on_wall), (&bare, seed.face));
    let none = (None, Vec::new(), Vec::new());
    assert_eq!(
        left(|| faces_stand_apart(uncovered.0, uncovered.1, &[], band())),
        none
    );

    let up = [0.0, 0.0, 1.0];
    let (first, a) = cube_face((0.0, 0.0), up);
    let (second, b) = cube_face((1.0 + 5.0 * band().zero(), 0.0), up);
    let (a, b) = ((&first, a), (&second, b));
    for (a, b) in [(a, b), (b, a)] {
        let (answer, verdicts, open) = left(|| faces_stand_apart(a, b, &[], band()));
        assert_eq!((answer, verdicts), (None, Vec::new()), "{open:?}");
    }
}

/// **Beside a proof that was refused nothing is final.** The first proof leaves a
/// gap in the band, which no smaller box decides. Alone, or beside one that shows
/// nothing, that refuses for good. Red where a refusal ends as one that read
/// nothing at every member.
#[test]
fn a_refused_proof_leaves_the_question_to_a_smaller_box() {
    let beside = |second: Option<bool>| {
        left(|| {
            any_parts([true, false], |first| {
                if !first {
                    return second;
                }
                let gap = 5.0 * band().zero();
                let gap = Margin::of(Interval::from_bounds(gap, gap));
                let _ = crate::validate::decide(SeparatingRead::Gap, gap, band());
                Some(false)
            })
        })
    };
    let open = |last| vec![(apart(Sign::Zero).remove(0).0, last)];
    assert_eq!(beside(Some(false)), (Some(false), Vec::new(), open(true)));
    assert_eq!(beside(None), (None, Vec::new(), open(false)));
}
