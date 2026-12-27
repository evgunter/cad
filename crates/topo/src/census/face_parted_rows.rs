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
    Band, Decide, Interval, ParamSymbol, RigidMotion, Sign, Sym, SymBudget, Tol, Vec3,
};

use super::faces_parted;
use crate::body::Body;
use crate::separating::SeparatingRead;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};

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

/// The pair with the pin's radius `pin`: what it answers and what it leaves.
fn read<T: Decide + crate::props::AtRestPolicy + geom_brep::ScalarLanes>(
    pin: f64,
    [aside, up]: [T; 2],
) -> Left {
    let tol = Tol::witness();
    let mut bore = Body::<T>::new();
    let below = CylFrame::canonical(BORE);
    let bore_wall = cyl_wall_sheet(&mut bore, below, (PI, 2.0 * PI), (0.0, LONG), tol);
    let mut moved = Body::<T>::new();
    let pin_wall = cyl_wall_sheet(
        &mut moved,
        CylFrame::canonical(pin),
        (0.0, PI),
        (0.0, LONG),
        tol,
    );
    let by = RigidMotion::translation(Vec3::new(T::zero(), aside, up)).unwrap();
    let moved = crate::transform::transform_rigid(&moved, &by).unwrap();
    let bracket = Bracket::open();
    let answer = faces_parted((&bore, bore_wall), (&moved, pin_wall), &[], pad(), band());
    let run = bracket.finish();
    let verdicts = run
        .verdicts
        .iter()
        .map(|v| (v.predicate.to_string(), v.sign));
    let open =
        (run.escalations.iter()).map(|e| (e.predicate().to_string(), e.source.terminal_sliver));
    (answer, verdicts.collect(), open.collect())
}

/// [`read`] over a box on how far the pin's half stands aside and up.
fn over(pin: f64, aside: (f64, f64), up: (f64, f64)) -> Left {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let of = |name, (lo, hi): (f64, f64)| {
        let v = ParamSymbol::new(test_utils::symbol_id(name));
        Sym::param_over(v, Interval::from_bounds(lo, hi), lo, hi)
    };
    with_session(budget, || read(pin, [of("aside", aside), of("up", up)])).0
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
    let pin = BORE - 5e-4;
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
    assert_eq!(read(BORE, [0.0, 0.0]), one);
    assert_eq!(over(BORE, (-1e-3, -1e-4), (0.0, 0.0)), one);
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
    assert_eq!(over(BORE, (aside, aside), (0.0, 0.0)), left(true), "level");
    let top = LONG + 2.0 * pad();
    let lifted = over(BORE, (aside, aside), (top - 1e-3, top + 1e-3));
    assert_eq!(lifted, left(false), "over the bore's top");
    let clear = over(BORE, (aside, aside), (top + 1e-4, top + 1e-3));
    assert_eq!(clear, (Some(true), apart(Sign::Positive), Vec::new()));
}
