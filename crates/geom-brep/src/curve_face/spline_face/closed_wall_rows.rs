//! The spline-face arm across a closed wall's seam ([`super::Cover`]): a
//! crossing on the seam or beside it is one meeting, read as the same
//! crossing at an ordinary knot is, whichever side a box proves it from,
//! for a line and a NURBS span, in a channel `u` or `v`, on a smooth seam
//! and on one with a corner, and where the wall's two boundary rows lie
//! half the band's zero apart. A wall those rows lie farther apart on, or
//! carry other weights on, is open there and refuses.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::{Curve3, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds as _, Point3, Tol, Vec3};

use super::{ChartMeeting, ClosedIn, SplineFaceRefusal};
use crate::roots::Unsettled;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The sides of [`ring`]'s polygon.
const SIDES: u32 = 16;

/// A closed ring's control points, a quadratic spline on uniform knots
/// inscribed in a polygon round the origin, the seam at `(1, 0)` and the
/// same at every knot: the first point and the last are one.
fn ring() -> Vec<(f64, f64)> {
    let h = 0.5 * TAU / f64::from(SIDES);
    let mut ring = vec![(1.0, 0.0)];
    ring.extend((0..SIDES).map(|k| {
        let (y, x) = (f64::from(2 * k + 1) * h).sin_cos();
        (x / h.cos(), y / h.cos())
    }));
    ring.push((1.0, 0.0));
    ring
}

/// A degree-two closed ring's knots, `n` spans.
fn around(n: u32) -> KnotVector {
    let mut knots = vec![0.0; 2];
    knots.extend((0..=n).map(|k| f64::from(k) / f64::from(n)));
    knots.extend([1.0; 2]);
    KnotVector::clamped(knots, 2).unwrap()
}

fn up() -> KnotVector {
    KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap()
}

/// The ring raised over `z ∈ [0, 1]`, its last row moved by `gap` and
/// weighted `weight`, `u` round it.
fn raised(ring: &[(f64, f64)], gap: Vec3<f64>, weight: f64) -> NurbsSurface<f64> {
    let last = ring.len() - 1;
    let control = ring
        .iter()
        .enumerate()
        .flat_map(|(i, &(x, y))| {
            [0.0, 1.0].map(|z| {
                let p = Point3::new(x, y, z);
                if i == last { p + gap } else { p }
            })
        })
        .collect();
    let mut weights = vec![1.0; 2 * ring.len()];
    weights[2 * last] = weight;
    weights[2 * last + 1] = weight;
    let spans = u32::try_from(ring.len() - 2).unwrap();
    NurbsSurface::new(around(spans), up(), control, weights).unwrap()
}

fn wall() -> NurbsSurface<f64> {
    raised(&ring(), Vec3::zero(), 1.0)
}

/// [`wall`] with its channels changed over: `v` round it.
fn wall_closed_in_v() -> NurbsSurface<f64> {
    let ring = ring();
    let control = [0.0, 1.0]
        .into_iter()
        .flat_map(|z| ring.iter().map(move |&(x, y)| Point3::new(x, y, z)))
        .collect();
    NurbsSurface::new(up(), around(SIDES), control, vec![1.0; 2 * ring.len()]).unwrap()
}

/// A closed drop, its seam a corner at `(1, 0)` and the one there is: the
/// two sides leave it at 45° either way.
fn drop_with_a_corner() -> Vec<(f64, f64)> {
    vec![
        (1.0, 0.0),
        (0.5, 0.5),
        (-0.5, 0.5),
        (-0.5, -0.5),
        (0.5, -0.5),
        (1.0, 0.0),
    ]
}

/// A closed ring that runs straight through its seam at `(1, 0)`, its
/// control points where the chart is linear over the first span and the
/// last: a box there of any size proves a crossing it holds inside it.
fn ring_flat_at_its_seam() -> Vec<(f64, f64)> {
    vec![
        (1.0, 0.0),
        (1.0, 0.2),
        (1.0, 0.6),
        (-1.0, 0.6),
        (-1.0, -0.6),
        (1.0, -0.6),
        (1.0, -0.2),
        (1.0, 0.0),
    ]
}

fn read(
    carrier: &Curve3<f64>,
    params: (f64, f64),
    chart: &NurbsSurface<f64>,
) -> Result<Vec<ChartMeeting<f64>>, SplineFaceRefusal> {
    crate::NurbsLane::<f64>::certified().chart_meetings(carrier, params, chart, band())
}

/// The line out through the wall at the seam's angle turned by `k` knots,
/// `off` beside it, tilted up by `rise`.
fn outward(k: u32, off: f64, rise: f64) -> Curve3<f64> {
    let (s, c) = (TAU * f64::from(k) / f64::from(SIDES)).sin_cos();
    let dir = Vec3::new(c, s, rise);
    Curve3::Line(geom::Line {
        origin: Point3::new(0.7 * c - off * s, 0.7 * s + off * c, 0.3),
        dir: geom::stated_direction(dir * (1.0 / dir.norm())),
    })
}

/// The span reads one meeting, at `z`, its chart point in the half-open
/// domain, on the chart to the band.
fn one(
    got: &Result<Vec<ChartMeeting<f64>>, SplineFaceRefusal>,
    chart: &NurbsSurface<f64>,
    what: &str,
) {
    let Ok([m]) = got.as_deref() else {
        panic!("{what}: one meeting, got {got:?}");
    };
    for x in [m.uv.0, m.uv.1] {
        assert!((0.0..1.0).contains(&x), "{what}: in the domain, {m:?}");
    }
    let s = chart.eval(m.uv.0, m.uv.1);
    assert!(
        (m.point - s).norm() <= band().zero(),
        "{what}: on the chart, {m:?}"
    );
}

/// **A crossing on the seam is one meeting, and so is one beside it**, at
/// every distance from a fraction of the band's zero to past where a
/// one-sided box proves it, on either side, the span run out of the wall
/// or into it, straight or tilted, as at the ordinary knots `1`, `4` and
/// `15`, which are the same geometry turned.
#[test]
fn a_crossing_on_a_closed_walls_seam_is_one_meeting() {
    let e = band().zero();
    for (chart, name) in [(wall(), "u"), (wall_closed_in_v(), "v")] {
        for k in [0, 1, 4, 15] {
            for off in [0.0, 0.3, 1.0, 3.0, 10.0, 30.0, 300.0, 3e4] {
                for off in [off * e, -off * e] {
                    for rise in [0.0, 0.4] {
                        let out = outward(k, off, rise);
                        let what = format!("closed in {name}, knot {k}, {off:e} off, rise {rise}");
                        one(&read(&out, (0.0, 1.0), &chart), &chart, &what);
                        let Curve3::Line(l) = &out else {
                            unreachable!()
                        };
                        let back = Curve3::Line(geom::Line {
                            origin: out.eval(1.0),
                            dir: -l.dir,
                        });
                        one(
                            &read(&back, (0.0, 1.0), &chart),
                            &chart,
                            &format!("{what}, back"),
                        );
                    }
                }
            }
        }
    }
}

/// The same for a NURBS span, on the seam inside its one span and at a
/// knot of its own.
#[test]
fn a_spline_edge_through_a_closed_walls_seam_is_one_meeting() {
    let e = band().zero();
    let chart = wall();
    // Its knot ½ at x = 1, or its knot off the wall.
    for middle in [1.0, 1.2] {
        for off in [0.0, 0.3 * e, -0.3 * e, 3.0 * e, -3.0 * e, 1e3 * e, -1e3 * e] {
            for back in [false, true] {
                let mut points = vec![
                    Point3::new(0.5, off, 0.3),
                    Point3::new(middle - 0.2, off, 0.35),
                    Point3::new(middle + 0.2, off, 0.45),
                    Point3::new(1.6, off, 0.6),
                ];
                if back {
                    points.reverse();
                }
                let span = Curve3::Nurbs(std::sync::Arc::new(
                    geom::NurbsCurve3::new(
                        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
                        points,
                        vec![1.0; 4],
                    )
                    .unwrap(),
                ));
                let what = format!("its knot at x = {middle}, {off:e} off, back {back}");
                one(&read(&span, (0.0, 1.0), &chart), &chart, &what);
            }
        }
    }
}

/// **A span that ends on the seam meets the wall at its end alone**,
/// which is the end vertex's: from inside, from outside, and beside the
/// seam within the band.
#[test]
fn a_span_that_ends_on_the_seam_reports_nothing() {
    let e = band().zero();
    let chart = wall();
    for off in [0.0, 0.3 * e, -0.3 * e] {
        let l = outward(0, off, 0.0);
        for (a, b) in [(0.0, 0.3), (0.3, 1.0)] {
            let got = read(&l, (a, b), &chart);
            assert!(
                matches!(got.as_deref(), Ok([])),
                "{off:e} off, over ({a}, {b}): {got:?}"
            );
        }
    }
}

/// **A seam with a corner is crossed once**: the proof is of the wall's
/// position, which is continuous there, by both sides' partials.
#[test]
fn a_crossing_at_a_cornered_seam_is_one_meeting() {
    let e = band().zero();
    let chart = raised(&drop_with_a_corner(), Vec3::zero(), 1.0);
    for off in [0.0, 0.3 * e, -0.3 * e, 3.0 * e, -3.0 * e, 1e3 * e, -1e3 * e] {
        let l = Curve3::Line(geom::Line {
            origin: Point3::new(0.5, off, 0.3),
            dir: geom::stated_direction(Vec3::unit_x()),
        });
        one(
            &read(&l, (0.0, 1.0), &chart),
            &chart,
            &format!("{off:e} off"),
        );
    }
}

/// **A wall whose rows agree to the band is read across its seam**, the
/// gap along the span, across it and up the seam, and the span where the
/// rows overlap, so that both sides cross it, or stand apart, so that
/// neither does: one meeting each. A wall whose rows lie farther apart is
/// open there, and so is one whose rows carry other weights: the crossing
/// at the edge refuses.
#[test]
fn a_wall_is_read_across_its_seam_where_its_rows_agree_to_the_band() {
    let e = band().zero();
    let l = outward(0, 0.0, 0.0);
    for along in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()] {
        for by in [0.5 * e, -0.5 * e] {
            for (ring, name) in [(ring(), "round"), (ring_flat_at_its_seam(), "flat")] {
                let chart = raised(&ring, along * by, 1.0);
                for off in [0.0, 0.2 * e, -0.2 * e, 0.4 * e, -0.4 * e, 0.8 * e, -0.8 * e] {
                    one(
                        &read(&outward(0, off, 0.0), (0.0, 1.0), &chart),
                        &chart,
                        &format!("{name}, a gap of {:?}, {off:e} off", along * by),
                    );
                }
            }
        }
        let apart = raised(&ring(), along * (3.0 * e), 1.0);
        let got = read(&l, (0.0, 1.0), &apart);
        assert!(
            matches!(got, Err(SplineFaceRefusal::Unsettled(Unsettled::Floor))),
            "rows three times the band's zero apart: {got:?}"
        );
    }
    let weighted = raised(&ring(), Vec3::zero(), 2.0);
    let got = read(&l, (0.0, 1.0), &weighted);
    assert!(
        matches!(got, Err(SplineFaceRefusal::Unsettled(Unsettled::Floor))),
        "rows of other weights: {got:?}"
    );
}

/// **A wall's seam does not make a tangent pass a crossing**: a line that
/// touches the wall on its seam refuses, as one touching it elsewhere.
#[test]
fn a_touch_on_the_seam_refuses() {
    let chart = wall();
    let along = Curve3::Line(geom::Line {
        origin: Point3::new(1.0, -0.5, 0.3),
        dir: geom::stated_direction(Vec3::unit_y()),
    });
    let got = read(&along, (0.0, 1.0), &chart);
    assert!(
        matches!(got, Err(SplineFaceRefusal::Unsettled(_))),
        "{got:?}"
    );
}

/// **A box across the seam holds both sides' partials, the chart's own
/// and the closed wall's**: where the last row is moved by a gap the
/// partials by the seam move by the gap over a knot span, on that side
/// alone. The seam is a corner, so that no side's partial stands in for
/// the other's.
#[test]
fn a_box_across_the_seam_holds_every_partial_on_both_sides() {
    let ring = drop_with_a_corner();
    let spans = f64::from(u32::try_from(ring.len() - 2).unwrap());
    let g = 0.9 * band().zero();
    for gap in [Vec3::unit_x(), Vec3::unit_y()]
        .map(|d| [d * g, d * -g])
        .concat()
    {
        let chart = raised(&ring, gap, 1.0);
        let wall = ClosedIn::of(&chart, band()).closed(&chart).unwrap();
        let curve = outward(0, 0.0, 0.0);
        let carrier = super::SpanCarrier::of(&curve);
        let pair = super::Pair {
            path: super::Path::of(&carrier).unwrap(),
            boxes: super::NurbsBoxes::new(&wall),
            cover: Some(super::Cover {
                turns: super::Turns([Some((0.0, 1.0)), None]),
                domain: [(0.0, 1.0); 2],
                own: super::NurbsBoxes::new(&chart),
            }),
            speeds: [1.0; 3],
        };
        let r = 1e-14;
        for at in [0.0, 1.0] {
            let j = pair.jacobian(super::Cell([(0.0, 0.1), (at - r, at + r), (0.3, 0.3)]));
            for surface in [&chart, &wall] {
                // The derivative by `u` at each end, off the net's rows there.
                let p = surface.control();
                for run in [p[2] - p[0], p[p.len() - 2] - p[p.len() - 4]] {
                    let du = run * (2.0 * spans);
                    for (row, d) in j.iter().zip([du.x, du.y, du.z]) {
                        let ends = row[1].ends().unwrap();
                        let slack = 1e-2 * g;
                        assert!(
                            ends.lo() - slack <= -d && -d <= ends.hi() + slack,
                            "round {at}, a gap of {gap:?}: {d:e} outside {ends:?}"
                        );
                    }
                }
            }
        }
    }
}
