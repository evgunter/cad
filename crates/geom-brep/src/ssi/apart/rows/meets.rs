//! A side of one wall that crosses a side of the other, handed in: the walls
//! are the plane `z = 0` over `x ∈ [0, 1]`, `y ∈ [0, 1]`, its `v = 0` side on
//! the `x` axis, and a graph over `x ∈ [0.4, 1.4]`, `y ∈ [−½, ½]`, its `u = 0`
//! side on `x = 0.4`. The two sides cross at `(0.4, 0, 0)`.

use super::{alone, eps, height, known, read, wall};
use crate::ssi::pair::{PairReading, PairRegion};
use crate::ssi::{BranchEnd, ChartAxis, ChartEnd, ChartSide, PairMeet, SsiError};
use geom::NurbsSurface;
use geom_core::Point3;
use geom_core::spline::KnotVector;

use super::AdmittedPair;

/// The plane and the graph `z = a·X + b·y + c·X² − e`, with `X = x − 0.4`.
fn walls([a, b, c]: [f64; 3], e: f64) -> [NurbsSurface<f64>; 2] {
    let graph = height(&[
        ((0, 0), -0.5 * b - e),
        ((1, 0), a),
        ((0, 1), b),
        ((2, 0), c),
    ]);
    [
        wall([[0.0; 4]; 3], (0.0, 1.0), (0.0, 1.0)),
        wall(graph, (0.4, 1.0), (-0.5, 1.0)),
    ]
}

const PLANE_SIDE: ChartSide = ChartSide {
    fixed: ChartAxis::V,
    end: ChartEnd::Low,
};
const GRAPH_SIDE: ChartSide = ChartSide {
    fixed: ChartAxis::U,
    end: ChartEnd::Low,
};

/// The crossing of the two sides, in the order of the pair.
fn meet(turned: bool) -> AdmittedPair {
    let mut sides = [PLANE_SIDE, GRAPH_SIDE];
    let mut at = [0.4, 0.5];
    if turned {
        sides.reverse();
        at.reverse();
    }
    AdmittedPair {
        meets: vec![PairMeet { sides, at }],
        ..AdmittedPair::default()
    }
}

/// The pair read in both orders, with the crossing handed in.
fn both(walls: &[NurbsSurface<f64>; 2]) -> [Result<PairReading, SsiError>; 2] {
    let [a, b] = walls;
    [read((a, b), meet(false)), read((b, a), meet(true))]
}

/// The two ends of the one branch read, in space; `None` for anything else.
fn one_branch(got: &Result<PairReading, SsiError>) -> Option<[Point3<f64>; 2]> {
    let r = got.as_ref().ok()?;
    let [b] = r.outcome.branches.as_slice() else {
        return None;
    };
    let geom::Curve3::Nurbs(c) = b.carrier() else {
        return None;
    };
    let (t0, t1) = c.knot_values().domain();
    matches!(b.end, BranchEnd::Rim { .. }).then(|| [c.eval(t0), c.eval(t1)])
}

/// **A branch that runs in across both sides starts at their crossing**, once
/// and in either order, on the straight walls and on a curved one, wherever
/// within ε the two sides cross. `z = X − y − e` leaves for `y = ½` at
/// `X = ½ + e`.
#[test]
fn a_branch_starts_where_two_sides_cross() {
    for c in [0.0, 0.3] {
        for shift in [0.0, 1e-6, 0.05, 0.5, -0.05, -0.5] {
            let e = shift * eps();
            let start = Point3::new(0.4 + e.max(0.0), (-e).max(0.0), 0.0);
            for (turned, got) in both(&walls([1.0, -1.0, c], e)).iter().enumerate() {
                let ends = one_branch(got)
                    .unwrap_or_else(|| panic!("{c} {shift} {turned}: one branch, {got:?}"));
                let near = ends
                    .iter()
                    .filter(|p| p.distance(start) <= 0.5 * eps())
                    .count();
                assert_eq!(near, 1, "{c} {shift} {turned}: {ends:?}");
                assert!(got.as_ref().is_ok_and(|r| r.regions.is_empty()));
            }
        }
    }
}

/// **A crossing at a knot of either wall starts its branch**: the plane has a
/// knot at `x = 0.4`, and the graph one at `y = 0`, where it is creased or
/// runs on straight.
#[test]
fn a_branch_starts_at_a_crossing_that_lies_on_a_knot() {
    let ruled = |x: [f64; 3], y: [f64; 3], z: &dyn Fn(f64, f64) -> f64| {
        let knots = |[lo, mid, hi]: [f64; 3]| {
            let m = (mid - lo) / (hi - lo);
            KnotVector::clamped(vec![0.0, 0.0, m, 1.0, 1.0], 1).unwrap()
        };
        let control = x
            .iter()
            .flat_map(|&x| y.map(|y| Point3::new(x, y, z(x, y))))
            .collect();
        NurbsSurface::new(knots(x), knots(y), control, vec![1.0; 9]).unwrap()
    };
    let plane = ruled([0.0, 0.4, 1.0], [0.0, 0.5, 1.0], &|_, _| 0.0);
    for past in [1.0, 0.5] {
        let graph = ruled([0.4, 0.9, 1.4], [-0.5, 0.0, 0.5], &|x, y| {
            x - 0.4 - if y > 0.0 { past * y } else { y }
        });
        let start = Point3::new(0.4, 0.0, 0.0);
        for (turned, got) in both(&[plane.clone(), graph]).iter().enumerate() {
            let ends =
                one_branch(got).unwrap_or_else(|| panic!("{past} {turned}: one branch, {got:?}"));
            let near = ends.iter().filter(|p| p.distance(start) <= 0.5 * eps());
            assert_eq!(near.count(), 1, "{past} {turned}: {ends:?}");
        }
    }
}

/// **Walls that only touch there read as that point**, a sliver of overlap
/// within ε included: `z = X + y − e` over `X ≥ 0`, `y ≥ 0` is a segment of
/// length `e·√2`, or nothing.
#[test]
fn a_crossing_that_no_branch_leaves_is_a_point() {
    for (shift, clears) in [
        (0.0, true),
        (0.1, true),
        (-0.1, true),
        (3.0, false),
        (20.0, false),
    ] {
        for (turned, got) in both(&walls([1.0, 1.0, 0.0], shift * eps()))
            .iter()
            .enumerate()
        {
            assert_eq!(alone(got, 1), clears, "{shift} {turned}: {got:?}");
            if clears {
                assert!(
                    matches!(got, Ok(r) if matches!(r.regions[0], PairRegion::Meet(_))),
                    "{shift} {turned}: {got:?}"
                );
            }
        }
    }
}

/// **A section that leaves along one of the sides refuses**, as it has no
/// sign across it: `z = −y`, `z = X`, and `z = X² − y`, tangent to the plane's
/// side there.
#[test]
fn a_branch_along_one_of_the_sides_refuses() {
    for shape in [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 1.0]] {
        for got in both(&walls(shape, 0.0)) {
            assert!(got.is_err(), "{shape:?}: {got:?}");
        }
    }
}

/// **Not handed in, the crossing refuses**, and two sides that pass well clear
/// of one another need nothing handed in.
#[test]
fn an_undeclared_crossing_refuses_and_a_clear_one_reads() {
    let [a, b] = walls([1.0, -1.0, 0.0], 0.0);
    let got = read((&a, &b), known(Vec::new(), Vec::new()));
    assert!(got.is_err(), "{got:?}");
    for e in [20.0 * eps(), -20.0 * eps()] {
        let [a, b] = walls([1.0, -1.0, 0.0], e);
        let bare = read((&a, &b), known(Vec::new(), Vec::new()));
        assert!(one_branch(&bare).is_some(), "{e:e}: {bare:?}");
    }
}
