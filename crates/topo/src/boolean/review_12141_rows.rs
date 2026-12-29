//! Review 12141, claims 2 to 4: what the corner's readers answer of two copies
//! of one bound, and what they leave on the record.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{
    BoolSector, BoundCarriers, BoundCurve, bounds_overlap, runs_into, within_curve,
};
use crate::boolean::Operand;
use crate::boolean::overlap::ladder_question_rows::sector;
use crate::entity::FaceKey;
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};

fn v(x: f64, y: f64, z: f64) -> Vec3<Interval> {
    Vec3::new(x, y, z).map(Interval::from_f64)
}

fn spline(lift: f64) -> geom::Curve3<Interval> {
    let f = Interval::from_f64;
    let control = [[0.0, 0.0], [0.4, 0.0], [0.8, 0.3], [1.0, 0.7]];
    let control = control.map(|[x, y]| Point3::new(f(x), f(y), f(lift * x)));
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
    let net = geom::NurbsCurve3::new(knots, control.to_vec(), vec![f(1.0); 4]).unwrap();
    geom::Curve3::Nurbs(std::sync::Arc::new(net))
}

fn bound(lift: f64) -> BoundCurve<Interval, super::PartnerFace> {
    BoundCurve {
        carrier: spline(lift),
        params: (Interval::from_f64(0.0), Interval::from_f64(1.0)),
        from: SpanEnd::Start,
        recorded: Vec::new(),
        rims: Vec::new(),
    }
}

/// A corner of `z = 0` with one spline bound out along `x`, its start or its
/// end, and a straight one across it.
fn corner(lift: f64, above: bool) -> BoolSector<Interval> {
    let own = Some(bound(lift));
    let (start, end) = if above { (own, None) } else { (None, own) };
    let carried = Some(std::sync::Arc::new(BoundCarriers {
        clear: [false; 2],
        start,
        end,
        face: None,
        at: Point3::new(0.0, 0.0, 0.0).map(Interval::from_f64),
        arm: None,
        who: (Operand::B, FaceKey::default()),
    }));
    let (along, up, down) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, -1.0, 0.0));
    let (s, e) = if above { (along, up) } else { (down, along) };
    BoolSector {
        carried,
        ..sector(s, e, v(0.0, 0.0, 1.0))
    }
}

#[test]
fn review_12141_what_an_undecided_one_edge_leaves() {
    let band = Band::linear(Tol::witness()).unwrap();
    for lift in [0.0, 0.5, 3.0, 100.0] {
        let (a, b) = (corner(lift * band.zero(), true), corner(0.0, false));
        let same = corner(0.0, true);
        let own = bound(lift * band.zero());
        let edge = (a.start, a.start_reach, Some(&own));
        let say = |what: &str, work: &dyn Fn() -> String| {
            let log = geom_core::k_stats::Bracket::open();
            let got = work();
            let left: Vec<_> = log
                .finish()
                .escalations
                .iter()
                .map(|e| format!("{:?} terminal={}", e.predicate(), e.source.terminal_sliver))
                .collect();
            println!("R12141 lift {lift} zeros, {what}: {got}; left {left:?}");
        };
        say("within_curve", &|| format!("{:?}", within_curve(&same, edge, band).map_err(|_| "refused")));
        say("runs_into", &|| format!("{:?}", runs_into(&same, edge, band).map_err(|_| "refused")));
        say("bounds_overlap", &|| format!("{:?}", bounds_overlap(&a, &b, band).map_err(|_| "refused")));
        say("bounds_overlap one side", &|| format!("{:?}", bounds_overlap(&a, &same, band).map_err(|_| "refused")));
    }
}
