//! **A section along a closed wall's seam** (`super::on_the_wall`): a
//! closed wall has one seam and its chart two sides there, so the boundary
//! pass reports the line twice and the listing holds it once.
//!
//! The walls are rings of parabolas about the `z` axis, their nets closed
//! at `(1, 0)`, against the plane `y = 0`, which holds that line and the
//! line across from it, about `(−1, 0)`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/spline_face.rs",
    "crates/geom-brep/src/pair_section.rs",
    "crates/geom-brep/src/pair_section/spline_implicit.rs",
    "crates/geom-brep/src/ssi/boundary.rs",
];

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

use super::carry_rows::{band, listed, pt};
use crate::pair_section::{
    CarriedSection, CarryError, CarryRefusal, ComponentShape, Components, PairSection, SsiLane,
};
use crate::ssi::{ChartAxis, ChartEnd, ChartSide};

/// The sides of a ring once round.
const SIDES: usize = 8;

/// The controls of `sides` parabolas round the unit circle from `(1, 0)`,
/// each an eighth of a turn, tangent to one another where they meet, and
/// their knots over `[0, 1]`.
fn ring(sides: usize) -> (KnotVector, Vec<(f64, f64)>) {
    let half = std::f64::consts::PI / SIDES as f64;
    let mut control: Vec<(f64, f64)> = (0..=2 * sides)
        .map(|k| {
            let r = if k % 2 == 0 { 1.0 } else { 1.0 / half.cos() };
            let (s, c) = (half * k as f64).sin_cos();
            (r * c, r * s)
        })
        .collect();
    // The ends on the axis are there to the bit.
    control[0] = (1.0, 0.0);
    control[2 * sides] = if sides == SIDES {
        (1.0, 0.0)
    } else {
        (-1.0, 0.0)
    };
    let mut knots = vec![0.0; 3];
    for k in 1..sides {
        knots.extend([k as f64 / sides as f64; 2]);
    }
    knots.extend([1.0; 3]);
    (KnotVector::clamped(knots, 2).unwrap(), control)
}

/// The wall of height one on [`ring`], its last column moved by `gap`
/// along `x` and weighted `last`.
fn tube(sides: usize, gap: f64, last: f64) -> Surface<f64> {
    let (ku, ring) = ring(sides);
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let end = ring.len() - 1;
    let (control, weights) = ring
        .iter()
        .enumerate()
        .flat_map(|(k, &(x, y))| {
            let (x, w) = if k == end { (x + gap, last) } else { (x, 1.0) };
            [0.0, 1.0].map(|z| (pt(x, y, z), w))
        })
        .unzip();
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, control, weights).unwrap(),
    ))
}

/// The wall closed both ways: a ring of radius three swept by one of
/// radius one.
fn torus() -> Surface<f64> {
    let (knots, ring) = ring(SIDES);
    let control: Vec<Point3<f64>> = ring
        .iter()
        .flat_map(|&(x, y)| {
            ring.iter()
                .map(move |&(out, up)| pt((3.0 + out) * x, (3.0 + out) * y, up))
        })
        .collect();
    let weights = vec![1.0; control.len()];
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(knots.clone(), knots, control, weights).unwrap(),
    ))
}

/// The plane `y = 0`, which holds the `z` axis.
fn upright() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(pt(0.0, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_x()),
    }
}

/// The plane `z = 0`.
fn level() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(pt(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// `section`, carried.
fn carried(section: &PairSection<f64>) -> Result<CarriedSection<f64>, CarryError> {
    section.carry(Some(SsiLane::marched()), band())
}

/// The side of the chart `fixed` holds at `end`.
fn side(fixed: ChartAxis, end: ChartEnd) -> ChartSide {
    ChartSide { fixed, end }
}

/// The sides each listed component reaches, in the listing's order.
fn reaches(section: &PairSection<f64>) -> Vec<Vec<ChartSide>> {
    let Components::Counted(components) = section.components() else {
        panic!("a whole reading lists its components");
    };
    components
        .iter()
        .map(|c| match c.shape {
            ComponentShape::Open { ends } => ends.rims[0].or(ends.rims[1]).sides().collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// The chart's four sides.
fn all_sides() -> Vec<ChartSide> {
    crate::ssi::boundary::SIDES.to_vec()
}

/// **The seam of a wall closed in one channel is listed once, on both its
/// sides, and reaches the other channel's two**, in either operand order:
/// the plane through the axis cuts the tube along its seam and along the
/// line across from it, and the two are carried. The seam's middle reads on
/// one of them alone.
///
/// Red against: the two regions listed as two arcs (the carry refuses
/// `PadsMeet`), and a listing that names the seam's sides alone.
#[test]
fn a_tubes_seam_is_one_line_from_end_to_end() {
    let (p, w) = (upright(), tube(SIDES, 0.0, 1.0));
    for (what, section) in [
        ("the plane first", listed(&p, &w)),
        ("the wall first", listed(&w, &p)),
    ] {
        let seams = reaches(&section)
            .into_iter()
            .filter(|r| *r == all_sides())
            .count();
        assert_eq!(
            (reaches(&section).len(), seams),
            (2, 1),
            "{what}: {:?}",
            reaches(&section)
        );
        let carried = carried(&section).unwrap_or_else(|e| panic!("{what}: it carries: {e:?}"));
        let on = |q| {
            carried
                .components()
                .iter()
                .filter(|c| matches!(c.reads(q, band()), Ok(Some(_))))
                .count()
        };
        for q in [pt(1.0, 0.0, 0.5), pt(-1.0, 0.0, 0.5)] {
            assert_eq!(on(q), 1, "{what}: {q:?} reads on one line");
        }
    }
}

/// **A wall closed both ways lists either seam once**: the plane `y = 0`
/// holds the ring's `u` seam, and `z = 0` its `v` seam, each with the
/// circle across from it. Each seam's line reaches all four sides, and none
/// of them bounds the wall.
///
/// Red against: a rule for one channel alone.
#[test]
fn a_wall_closed_both_ways_lists_either_seam_once() {
    let w = torus();
    for (what, p) in [("the u seam", upright()), ("the v seam", level())] {
        let section = listed(&p, &w);
        let seams = reaches(&section)
            .into_iter()
            .filter(|r| *r == all_sides())
            .count();
        assert_eq!(
            (reaches(&section).len(), seams),
            (2, 1),
            "{what}: {:?}",
            reaches(&section)
        );
        carried(&section).unwrap_or_else(|e| panic!("{what}: it carries: {e:?}"));
    }
}

/// **An open wall's two sides are two lines**: half the ring, its sides the
/// plane's two lines a diameter apart, each its own component and on its own
/// side alone.
///
/// Red against: the sides folded without asking whether the wall closes.
#[test]
fn an_open_walls_two_sides_are_two_lines() {
    let section = listed(&upright(), &tube(SIDES / 2, 0.0, 1.0));
    assert_eq!(
        reaches(&section),
        [ChartEnd::Low, ChartEnd::High].map(|end| vec![side(ChartAxis::U, end)]),
    );
    carried(&section).unwrap_or_else(|e| panic!("it carries: {e:?}"));
}

/// **A wall not decided closed keeps its two sides**, and two arcs that
/// close to each other are no carried section: the ring's last column 3ε
/// from its first, a gap the band does not decide, and its last column of
/// another weight, one line of points on two curves.
///
/// Red against: a wall taken as closed where its closure is not decided.
#[test]
fn a_wall_not_decided_closed_keeps_its_two_sides() {
    let gap = 3.0 * band().zero();
    for (what, w) in [
        ("a gap", tube(SIDES, gap, 1.0)),
        ("a weight", tube(SIDES, 0.0, 2.0)),
    ] {
        let section = listed(&upright(), &w);
        for end in [ChartEnd::Low, ChartEnd::High] {
            assert!(
                reaches(&section).contains(&vec![side(ChartAxis::U, end)]),
                "{what}: {:?}",
                reaches(&section)
            );
        }
        let refused = carried(&section);
        assert!(
            matches!(
                refused,
                Err(CarryError::Refused(CarryRefusal::PadsMeet { .. }))
            ),
            "{what}: {refused:?}"
        );
    }
}
