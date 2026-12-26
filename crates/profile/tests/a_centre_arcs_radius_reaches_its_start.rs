//! **An arc typed by its centre keeps the length that its start's radial was
//! decided with**: where the start lies along an axis from the centre, on
//! either side of it, the stored radius is that signed distance and no
//! magnitude, so the centre plus the radius along the radial is the start as
//! a form.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::sym::{report::render_of, with_session_rules};
use geom_core::{
    Decide, Interval, ParamSymbol, Point2, Sign, Sym, SymBudget, SymRules, Tol, UnitVec2,
};
use profile::{ArcCarrierScalar, ArcSweep, Center, ConstructedSegment, Open, Start};

/// The start's direction from the centre, by axis and by side.
const SIDES: [(&str, bool, ArcSweep); 4] = [
    ("+x", true, ArcSweep::Ccw),
    ("-x", true, ArcSweep::Cw),
    ("+y", false, ArcSweep::Ccw),
    ("-y", false, ArcSweep::Cw),
];

/// The quarter disc of radius `r` about `(5, 7)` whose arc starts along the
/// given axis: the arc, and its start.
fn quarter<T: ArcCarrierScalar>(
    along_x: bool,
    sense: ArcSweep,
    r: T,
) -> (geom_core::Arc2<T>, Point2<T>) {
    let tol = Tol::witness();
    let (k, side) = (T::from_f64, sense.sign::<T>());
    let (cx, cy) = (k(5.0), k(7.0));
    let c = Point2::new(cx, cy);
    let along = side * r;
    // The quarter turn after the start, counter-clockwise.
    let (start, end) = if along_x {
        (Point2::new(cx + along, cy), Point2::new(cx, cy + along))
    } else {
        (Point2::new(cx, cy + along), Point2::new(cx - along, cy))
    };
    let winding = ArcSweep::Ccw;
    let path = Open.at(c).line_to(start, tol).unwrap();
    let path = path.arc_to(Center { c, winding, p: end }, tol).unwrap();
    let loop_ = path.line_to(Start, tol).unwrap().loop_;
    let arc = loop_.segments().iter().find_map(|s| match *s {
        ConstructedSegment::Arc { arc, .. } => Some(arc),
        _ => None,
    });
    (arc.expect("the leg is an arc"), start)
}

/// **Over a box of a millimetre on the radius the start is reached as a form**,
/// on each side of each axis, and the radius is positive. Red where the radius
/// is the norm: the magnitude of the distance stays in the form.
#[test]
fn the_radius_is_the_starts_signed_distance_on_each_side_of_each_axis() {
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    for (name, along_x, sense) in SIDES {
        with_session_rules(budget, SymRules::shipped(), || {
            let r = Sym::param(
                ParamSymbol::new(test_utils::symbol_id("a centre arc's radius")),
                Interval::from_bounds(1.0 - 1e-3, 1.0 + 1e-3),
            );
            let (arc, start) = quarter(along_x, sense, r);
            let radial = if along_x {
                UnitVec2::exact_x_sensed(sense)
            } else {
                UnitVec2::exact_y_sensed(sense)
            };
            let miss = arc.on_radial(radial) - start;
            for c in [miss.x, miss.y] {
                let form = render_of(c.node()).expect("the tier is on");
                assert_eq!(form, "0", "{name}: the start is missed");
            }
            let band = geom_core::Band::linear(Tol::witness()).unwrap();
            let sign = arc.radius.sign_within(band).map(|d| d.sign);
            assert_eq!(sign.ok(), Some(Sign::Positive), "{name}: the radius");
        });
    }
}

/// **At `f64` the radius is the norm, to the bit**: no expression says that
/// the start lies along an axis.
#[test]
fn at_a_point_the_radius_is_the_norm() {
    for (name, along_x, sense) in SIDES {
        let (arc, start) = quarter(along_x, sense, 0.7);
        let norm = (start - arc.centre).norm();
        assert_eq!(arc.radius.to_bits(), norm.to_bits(), "{name}");
    }
}
