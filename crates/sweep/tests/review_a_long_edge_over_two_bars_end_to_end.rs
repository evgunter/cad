//! **Two bars of one round section stand end to end, one leaning into the other
//! by under ε as far as they run, and a long edge crosses the seam of their
//! flats**: it is out of the bars on the flat's side and in them on the
//! other, as over flush bars. The section's rim stands off the crossing and
//! runs round to either side of it, so its cover reaches behind the crossing
//! and says nothing of the run ahead of it.
#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::test_support::{extruded, finished};
use topo::{AtRestBody, BooleanResult, SideCode};

const TALL: f64 = 0.5;

fn prism(corners: &[(f64, f64, f64)], z: f64, tall: f64) -> AtRestBody<f64> {
    let corners = corners.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    let tol = Tol::witness();
    let body = extruded(plane, vec![bulge_loop(corners.collect())], tall, tol);
    finished("a prism", body, tol)
}

/// A turn about `(cos about, sin about, 0)`.
fn turn(about: f64, by: f64) -> RigidMotion<f64> {
    let turned = |axis, by| RigidMotion::<f64>::rotation(axis, by).expect("a turn");
    turned(UnitVec3::exact_z(), about)
        .compose(turned(UnitVec3::exact_x(), by))
        .expect("a turn")
        .compose(turned(UnitVec3::exact_z(), -about))
        .expect("a turn")
}

fn moved(body: &AtRestBody<f64>, by: RigidMotion<f64>) -> AtRestBody<f64> {
    body.moved_by(&topo::Isometry::Proper(by), Tol::witness())
        .expect("a moved body")
}

/// The classes of the long edge's pieces at the crossing of the seam, over
/// bars of `section`, the upper one leaning `lean` about `about`.
fn classes(
    section: &[(f64, f64, f64)],
    (about, lean): (f64, f64),
    (bearing, tilt, spin): (f64, f64, f64),
    swapped: bool,
) -> Vec<SideCode> {
    let tol = Tol::witness();
    let (upper, lower) = (prism(section, 0.0, TALL), prism(section, -TALL, TALL));
    let mut bars = topo::Assembled::<f64>::new();
    let mut pair = [(&upper, Some(turn(about, lean))), (&lower, None)];
    if swapped {
        pair.reverse();
    }
    for (bar, by) in pair {
        bars.graft_finished(bar, by, tol).expect("a bar");
    }
    let bars = topo::finish_assembled(bars, tol).expect("two bars").body;
    let tool = prism(
        &[(-30.0, 0.0, 0.0), (30.0, 0.0, 0.0), (0.0, 30.0, 0.0)],
        0.0,
        20.0,
    );
    let turned = |axis, by| RigidMotion::<f64>::rotation(axis, by).expect("a turn");
    let tool = moved(&tool, turned(UnitVec3::exact_x(), spin));
    let tool = moved(&tool, turned(UnitVec3::exact_y(), -tilt));
    let tool = moved(&tool, turned(UnitVec3::exact_z(), bearing));
    let met = match topo::intersect(&bars, &tool, tol) {
        Ok(BooleanResult::Body(met)) => met,
        other => panic!("a body: {other:?}"),
    };
    let rows = met.naming.edge_classes.iter();
    let mut classes: Vec<_> = rows
        .filter(|c| c.operand == topo::Operand::B)
        .map(|c| c.class)
        .collect();
    classes.sort();
    classes
}

/// Red where the rim is read by its whole cover.
#[test]
fn a_long_edge_over_two_bars_end_to_end_is_classed_as_over_flush_ones() {
    let eps = Tol::witness().eps();
    let half: &[_] = &[(0.4972, 0.0, 1.0), (-0.1778, 0.0, 0.0)];
    let flat = |hw: f64, off: f64| {
        let apex = (0.75 * hw + (0.75_f64.powi(2) + 1.0).sqrt() * hw);
        let quarter = (apex / hw).atan();
        [
            (hw - off, 0.0, (0.5 * quarter).tan()),
            (-off, apex, (0.5 * quarter).tan()),
            (-hw - off, 0.0, 0.0),
        ]
    };
    let shaft = flat(0.3, 0.05);
    for (name, section, radius, (about, share), tool, swapped) in [
        (
            "half round",
            half,
            0.3375,
            (3.0148, 0.3),
            (2.9718, -0.8819, 1.1121),
            false,
        ),
        (
            "a shaft with a flat",
            &shaft,
            0.375,
            (2.4210, 0.9),
            (0.9333, -0.9270, 1.3723),
            false,
        ),
        (
            "the same, the lower first",
            &shaft,
            0.375,
            (3.9608, 0.6),
            (4.6155, 1.2810, 5.9512),
            true,
        ),
    ] {
        let flush = classes(section, (about, 0.0), tool, swapped);
        assert!(flush.contains(&SideCode::Out), "{name}: {flush:?}");
        let lean = share * eps / 1.5 / radius;
        assert_eq!(
            classes(section, (about, lean), tool, swapped),
            flush,
            "{name}"
        );
    }
}
