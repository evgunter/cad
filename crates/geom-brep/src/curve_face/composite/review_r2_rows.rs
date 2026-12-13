//! Review rows on the ring composite's bracket (`walk::closed`): what a
//! reader is handed at `f64` near a span's zero parameter, and the
//! door's own read of the residual's sign change.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Vec3};

use crate::curve_face::{Each, Place, Proposal, StoreRefusal};
use crate::curve_pair::Span;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn ground() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// A Bézier cubic along the straight segment from `a` to `b`.
fn segment(a: Point3<f64>, b: Point3<f64>) -> geom::Curve3<f64> {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let control = (0..=3)
        .map(|i| a + (b - a) * (f64::from(i) / 3.0))
        .collect();
    geom::Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(kv, control, vec![1.0; 4]).unwrap(),
    ))
}

/// **At `f64` a crossing's bracket is read at one or two scalars,
/// wherever on the span it stands.** A unit segment rising through the
/// ground at 53°, its parameter `[0, 1]`, crossing at `t* = 10⁻³` and
/// at `t* = 10⁻⁴`, `10⁻⁶`: a hundred thousand zero bands and more from
/// the start, past the band of it. The readers' API says the bracket
/// is two adjacent scalars, or one, at `f64`, and that
/// [`Place::decide_each`] reads it at one or two. Red where the walk's
/// fixed halvings stop short of adjacent scalars: below about
/// `2⁻¹²` of the piece's width from parameter zero, 64 halvings of
/// `[0, 1]` leave the bracket `2⁻⁶⁴` wide, many `f64` steps at `t*`,
/// and `decide_each` answers `Each::Stretch`.
#[test]
fn a_crossing_near_parameter_zero_is_read_at_one_or_two_scalars_at_f64() {
    for t_star in [1e-3, 1e-4, 1e-6] {
        let d = Vec3::new(0.6, 0.0, 0.8);
        let carrier = segment(
            Point3::origin() - d * t_star,
            Point3::origin() + d * (1.0 - t_star),
        );
        let span = Span::new(&carrier, (0.0, 1.0));
        let found = crate::curve_face::cross(&span, &ground(), band()).unwrap();
        let [meeting] = &found.meetings[..] else {
            panic!("t* = {t_star:e}: one meeting: {found:?}");
        };
        let Place::Proposed(proposal) = &meeting.place else {
            panic!("a searched crossing is proposed");
        };
        let (lo, hi) = proposal.bracket();
        let each = meeting.place.decide_each(|_| geom_core::Sign::Zero);
        assert!(
            (hi == lo || hi == lo.next_up())
                && matches!(&each, Each::Every(v) if (1..=2).contains(&v.len())),
            "t* = {t_star:e}: the bracket ({lo:e}, {hi:e}) is {} f64 steps wide, read as {}",
            hi.to_bits() - lo.to_bits(),
            match each {
                Each::Every(v) => format!("Every({})", v.len()),
                Each::Stretch => "Stretch".to_owned(),
                Each::One(_) => "One".to_owned(),
            }
        );
    }
}

/// **The storing door reads the composite's sign change again.** A
/// shallow line `z = 10⁻³·(t − 0.3)` reads on the ground for a micro-unit
/// of parameter either side of its root. A bracket stated past the root,
/// both ends above the ground, holds a candidate whose point reads ON:
/// the door refuses it ([`StoreRefusal::Unbracketed`]), and a bracket
/// about the root admits the same candidate. Red where the door's
/// composite arm skips `spline_composite_stored_root_bracket`.
#[test]
fn the_door_refuses_a_composite_bracket_with_no_sign_change() {
    let carrier = segment(
        Point3::new(0.0, 0.0, -0.3e-3),
        Point3::new(1.0, 0.0, 0.7e-3),
    );
    let span = Span::new(&carrier, (0.0, 1.0));
    let candidate = 0.3 + 3e-7;
    let store = |(lo, hi): (f64, f64)| {
        Place::Proposed(Proposal::stated_within(
            &carrier,
            candidate,
            super::Bracket::stated(lo, hi, 1.0),
        ))
        .stored(&span, &ground(), band())
    };
    assert!(
        store((0.3 - 1e-7, 0.3 + 5e-7)).is_ok(),
        "about the root: {:?}",
        store((0.3 - 1e-7, 0.3 + 5e-7))
    );
    assert!(
        matches!(
            store((0.3 + 1e-7, 0.3 + 5e-7)),
            Err(StoreRefusal::Unbracketed(None))
        ),
        "past the root: {:?}",
        store((0.3 + 1e-7, 0.3 + 5e-7))
    );
}
