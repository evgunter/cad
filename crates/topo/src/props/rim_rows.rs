//! Rows on [`rim_closes`], over rims made by hand: each member is a polygon's
//! face on a pillow of its own, so all of its edges lead off the region.
#![allow(clippy::unwrap_used)]

use super::*;
use crate::construction::{Construct, FaceSurface, MefSite, MevSite};
use geom_brep::{EdgeCurveSpec, FaceSense, StatedCurve};
use geom_core::{Size, Tol, Vec3};
use std::f64::consts::TAU;

/// A polygon in the plane, each corner with the way to the next: a line, or an
/// arc about the origin by an angle.
type Poly = Vec<([f64; 2], Option<f64>)>;

fn spec(from: Point3<f64>, to: Point3<f64>, by: Option<f64>) -> EdgeCurveSpec<f64> {
    let Some(by) = by else {
        return EdgeCurveSpec::line_between(from, to);
    };
    let out = from - Point3::origin();
    let axis = Vec3::new(0.0, 0.0, by.signum());
    let circle = geom::Curve3::circle(Point3::origin(), axis, Size::fixture(out.norm()), out);
    EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), 0.0, by.abs()).unwrap()
}

/// Whether the rim of the region of these polygons closes.
fn closes(polys: &[Poly]) -> bool {
    let tol = Tol::witness();
    let mut b = Body::<f64>::new();
    let mut members = Vec::new();
    for poly in polys {
        let at: Vec<Point3<f64>> = poly
            .iter()
            .map(|(p, _)| Point3::new(p[0], p[1], 0.0))
            .collect();
        let seed = b.mvfs(at[0], FaceSense::ALONG).unwrap();
        let mut run = Vec::new();
        for i in 0..poly.len() - 1 {
            let site = match run.last() {
                None => MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Some(&(_, he)) => MevSite::Fan { he1: he, he2: he },
            };
            let way = spec(at[i], at[i + 1], poly[i].1);
            let e = b.mev(site, at[i + 1], way, tol).unwrap();
            run.push((e.he_plus, e.he_minus));
        }
        let (first, last) = (run[0].0, run[run.len() - 1].1);
        let site = MefSite::Chords {
            he1: last,
            he2: first,
        };
        let way = spec(at[at.len() - 1], at[0], poly[poly.len() - 1].1);
        b.mef(site, way, FaceSurface::Inherit, tol).unwrap();
        members.push(b.face_of_half_edge(first).unwrap());
    }
    let on = |he| {
        b.face_of_half_edge(he)
            .is_some_and(|f| members.contains(&f))
    };
    let rim: Vec<HalfEdgeKey> = b
        .half_edges()
        .map(|(he, _)| he)
        .filter(|&he| on(he))
        .collect();
    assert_eq!(rim.len(), polys.iter().map(Vec::len).sum::<usize>());
    rim_closes(&b, &rim, Band::linear(tol).unwrap())
}

fn lines(p: &[[f64; 2]]) -> Poly {
    p.iter().map(|&q| (q, None)).collect()
}

/// [`lines`], run the other way.
fn back(p: &[[f64; 2]]) -> Poly {
    p.iter().rev().map(|&q| (q, None)).collect()
}

/// A circle about the origin of radius `r`, from the azimuth `from` round in
/// two arcs, the first by the angle `by`, whose sign is the way round.
fn ring(r: f64, from: f64, by: f64) -> Poly {
    let on = |a: f64| [r * a.cos(), r * a.sin()];
    let rest = by.signum() * TAU - by;
    vec![(on(from), Some(by)), (on(from + by), Some(rest))]
}

/// The square on `[lo, hi]²`.
fn square(lo: f64, hi: f64) -> [[f64; 2]; 4] {
    [[lo, lo], [hi, lo], [hi, hi], [lo, hi]]
}

/// The unit square with a corner more on two of its sides.
const SPLIT: [[f64; 2]; 6] = [
    [0.0, 0.0],
    [0.4, 0.0],
    [1.0, 0.0],
    [1.0, 1.0],
    [0.3, 1.0],
    [0.0, 1.0],
];

/// The unit square's half below `y = 0.5`, and the other.
const HALVES: [[[f64; 2]; 4]; 2] = [
    [[0.0, 0.0], [1.0, 0.0], [1.0, 0.5], [0.0, 0.5]],
    [[0.0, 0.5], [1.0, 0.5], [1.0, 1.0], [0.0, 1.0]],
];

/// **A rim that runs back along itself closes**, however its two sides are
/// split into edges, and where they part by less than the band.
#[test]
fn a_rim_that_runs_back_along_itself_closes() {
    let sq = square(0.0, 1.0);
    let eps = Tol::witness().eps();
    let table = [
        ("a square and itself back", vec![lines(&sq), back(&sq)]),
        ("split elsewhere", vec![lines(&sq), back(&SPLIT)]),
        (
            "two halves back",
            vec![lines(&sq), back(&HALVES[0]), back(&HALVES[1])],
        ),
        (
            "part of eps aside",
            vec![lines(&sq), back(&square(0.1 * eps, 1.0 + 0.1 * eps))],
        ),
        (
            "arcs split elsewhere",
            vec![ring(1.0, 0.0, 2.0), ring(1.0, 1.0, -1.5)],
        ),
        (
            "a radius less by part of eps",
            vec![ring(1.0, 0.0, 2.0), ring(1.0 - 0.3 * eps, 0.0, -2.0)],
        ),
    ];
    for (what, polys) in &table {
        assert!(closes(polys), "{what}");
    }
}

/// **An edge that runs along another its own way closes nothing**, though
/// others run back along the whole of it: the rim is there more than twice.
#[test]
fn a_rim_that_runs_its_own_way_along_itself_does_not_close() {
    let sq = square(0.0, 1.0);
    let table = [
        ("the same way twice", vec![lines(&sq), lines(&sq)]),
        (
            "three on one square",
            vec![lines(&sq), back(&sq), lines(&sq)],
        ),
        (
            "two pairs on one square",
            vec![lines(&sq), back(&sq), lines(&sq), back(&sq)],
        ),
    ];
    for (what, polys) in &table {
        assert!(!closes(polys), "{what}");
    }
}

/// Four rectangles about a square hole `h` wide, each running past one corner
/// of it, and the rest of the plane outside them: every edge has another that
/// runs back along part of it, and those round the hole along no more.
fn pinwheel(h: f64) -> Vec<Poly> {
    vec![
        lines(&[[0.0, -1.0], [1.0 + h, -1.0], [1.0 + h, 0.0], [0.0, 0.0]]),
        lines(&[[h, 0.0], [1.0 + h, 0.0], [1.0 + h, 1.0 + h], [h, 1.0 + h]]),
        lines(&[[-1.0, h], [h, h], [h, 1.0 + h], [-1.0, 1.0 + h]]),
        lines(&[[-1.0, -1.0], [0.0, -1.0], [0.0, h], [-1.0, h]]),
        back(&square(-1.0, 1.0 + h)),
    ]
}

/// **A rim that runs back along part of itself does not close**: a hole is
/// left, however small.
#[test]
fn a_rim_that_runs_back_along_part_of_itself_does_not_close() {
    let eps = Tol::witness().eps();
    for hole in [1.0, 1e-3, 100.0 * eps, 20.0 * eps] {
        assert!(!closes(&pinwheel(hole)), "{hole}");
    }
    let sq = square(0.0, 1.0);
    assert!(!closes(&[lines(&sq)]));
    assert!(!closes(&[lines(&sq), back(&HALVES[0])]));
}

/// **A pair that is not decided closes nothing**, though each of its edges has
/// another that runs back along the whole of it: two squares, or two circles, a
/// few ε apart, each there both ways.
#[test]
fn a_rim_with_an_undecided_pair_does_not_close() {
    let eps = Tol::witness().eps();
    let (sq, within) = (square(0.0, 1.0), square(5.0 * eps, 1.0 - 5.0 * eps));
    assert!(!closes(&[
        lines(&sq),
        back(&sq),
        lines(&within),
        back(&within)
    ]));
    let r = 1.0 - 5.0 * eps;
    assert!(!closes(&[
        ring(1.0, 0.0, 2.0),
        ring(1.0, 0.0, -2.0),
        ring(r, 0.0, 2.0),
        ring(r, 0.0, -2.0)
    ]));
}
