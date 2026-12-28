//! **A face whose edges stand off it, placed at its trim's certified error**
//! ([`super::placement_band`]). That band's top may be finer than the band
//! the body was built at, and an edge may stand as far off as it, so it is
//! where a leg's reading by an edge's cover (`region::past_twice_the_band`)
//! has the least room.

use core::f64::consts::FRAC_PI_2;

use geom::{Curve3, Surface};
use geom_core::{Band, Interval, Point3, Tol, Vec3};
use test_utils::fuzz;

use super::{BoundaryStop, EdgeErrors, placement_band};
use crate::region::{RegionEdge, uncovered};
use crate::ruled_region::RuledFaceRegion;
use crate::sphere_region::SphereFaceRegion;
use crate::torus_region::TorusFaceRegion;
use geom_brep::curve_pair::on_surface::Charted;

type Chart = (f64, f64);

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The four carriers, each with a chart point that a hole is cut about.
fn carriers() -> [(&'static str, Surface<f64>, Chart); 4] {
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let radius = geom::Radius::fixture(1.0, Tol::witness());
    [
        ("cylinder", Surface::Cylinder { frame, radius }, (0.7, 1.2)),
        (
            "cone",
            Surface::Cone(geom::Cone::at_apex(
                frame,
                geom::ConeSlope::fixture_half_angle(0.6),
            )),
            (0.7, 1.7),
        ),
        ("sphere", Surface::Sphere { frame, radius }, (0.7, 0.3)),
        (
            "ring torus",
            Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(2.0, 0.8, Tol::witness()),
            },
            (0.7, 0.9),
        ),
    ]
}

/// Whether `p` is in the face whose surface is `surface` and whose boundary
/// is `edges`, `None` where the door does not say.
fn contains(
    surface: &Surface<f64>,
    edges: Vec<RegionEdge<f64>>,
    p: Point3<f64>,
    band: Band,
) -> Option<bool> {
    let sense = geom_brep::FaceSense::ALONG;
    let charted = || Charted::record(Default::default(), surface);
    match surface {
        Surface::Sphere { .. } => SphereFaceRegion::on(charted(), sense, edges).contains(p, band),
        Surface::Torus { .. } => TorusFaceRegion::on(charted(), sense, edges).contains(p, band),
        _ => RuledFaceRegion::fixture(surface, edges, 4.0).contains(p, band),
    }
    .ok()
    .flatten()
}

/// The metres that a unit of each chart coordinate is at `at`.
fn metres(surface: &Surface<f64>, at: Chart) -> Chart {
    (
        surface.deriv_u(at.0, at.1).norm(),
        surface.deriv_v(at.0, at.1).norm(),
    )
}

/// The chart segment from `a` to `b`, `off` metres outside the surface: on
/// the circle or the line that it is, or on a spline fitted to it.
fn stood_off(
    surface: &Surface<f64>,
    (a, b): (Chart, Chart),
    off: f64,
    fitted: bool,
    key: u64,
) -> RegionEdge<f64> {
    let at = |s: f64| {
        let (u, v) = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
        surface.eval(u, v) + surface.normal(u, v) * off
    };
    let ruled = matches!(surface, Surface::Cylinder { .. } | Surface::Cone(_));
    let (carrier, (t0, t1), forward) = if !fitted && a.1 == b.1 {
        let p = at(0.0);
        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, p.z),
            Vec3::unit_z(),
            geom_core::Size::fixture(p.x.hypot(p.y)),
            Vec3::unit_x(),
        );
        (circle, (a.0.min(b.0), a.0.max(b.0)), a.0 < b.0)
    } else if !fitted && a.0 == b.0 && ruled {
        let chord = at(1.0) - at(0.0);
        let len = chord.norm();
        let line = Curve3::line(at(0.0), geom::stated_direction(chord / len));
        (line, (0.0, len), true)
    } else {
        let points: Vec<_> = (0..=24).map(|k| at(f64::from(k) / 24.0)).collect();
        let net = geom::NurbsCurve3::interpolate(&points, 5).unwrap();
        (Curve3::Nurbs(net.into()), (0.0, 1.0), true)
    };
    RegionEdge {
        edge: crate::EdgeKey::from(slotmap::KeyData::from_ffi(key)),
        r#loop: Default::default(),
        cycle: 0,
        turn: crate::region::fixture_turn(t0, t1).filter(|_| !matches!(carrier, Curve3::Nurbs(_))),
        carrier,
        t0,
        t1,
        forward,
        slit: false,
        covered: Default::default(),
    }
}

/// The band that the face `edges` bound is placed at, their vertices, in
/// turn, `raised` metres outside the surface at `corners`.
fn placed_at(
    surface: &Surface<f64>,
    edges: &[RegionEdge<f64>],
    (corners, raised): (&[Chart], f64),
) -> Option<Band> {
    let lifted = geom_core::scalar_map::Reads::read_brackets(surface);
    let stops: Vec<_> = edges
        .iter()
        .enumerate()
        .flat_map(|(k, e)| {
            let arc = geom_brep::RunEdge::new(
                geom_core::scalar_map::Reads::read_brackets(&e.carrier),
                (
                    Interval::from_certified(e.t0),
                    Interval::from_certified(e.t1),
                ),
            );
            let vertex = |k: usize| {
                let (u, v) = corners[k % corners.len()];
                let p = surface.eval(u, v) + surface.normal(u, v) * raised;
                p.map(Interval::from_certified)
            };
            let mut ends = [vertex(k), vertex(k + 1)];
            if !e.forward {
                ends.reverse();
            }
            let errors = EdgeErrors::measured(&arc, &lifted, ends.map(Some), band());
            [
                BoundaryStop::Vertex(ends[0], errors.at_ends),
                BoundaryStop::Arc(arc, errors.along),
            ]
        })
        .collect();
    super::certified_worst(&stops).map(|_| placement_band(surface, &stops, band()))
}

/// Whether `p` is in the polygon `corners`, and how far it is from it,
/// `scale` the metres of a unit of each coordinate.
fn polygon(corners: &[Chart], scale: Chart, p: Chart) -> (bool, f64) {
    let at = |c: Chart| ((c.0 - p.0) * scale.0, (c.1 - p.1) * scale.1);
    let (mut inside, mut near) = (false, f64::INFINITY);
    for (k, &a) in corners.iter().enumerate() {
        let (a, b) = (at(a), at(corners[(k + 1) % corners.len()]));
        if (a.1 > 0.0) != (b.1 > 0.0) && a.0 + (b.0 - a.0) * a.1 / (a.1 - b.1) > 0.0 {
            inside = !inside;
        }
        let d = (b.0 - a.0, b.1 - a.1);
        let s = -(a.0 * d.0 + a.1 * d.1) / (d.0 * d.0 + d.1 * d.1);
        let s = s.clamp(0.0, 1.0);
        near = near.min((a.0 + d.0 * s).hypot(a.1 + d.1 * s));
    }
    (inside, near)
}

/// **A face placed at its own trim's error answers beside the covers what it
/// answers with every edge crossed, and that is its side.** A hole of four
/// edges in a cylinder, a cone, a sphere and a ring torus: a window along the
/// chart or a slanted quadrilateral, a hundredth to a metre or so across,
/// its edges the chart's own circles and lines or splines fitted. One hole in
/// two stands off the surface whole, its vertices with it, by the band's zero
/// less a fiftieth (a torus's, a tenth), so by nearly the whole error it is
/// placed at. In the others each
/// edge stands off by up to that much, to either side, and starts and ends up
/// to a few zeros along its own way from its vertices, which are on the
/// surface. Asked at random points in and about
/// the hole, one in two of them level with a corner to within the band the
/// face is placed at, where a leg goes by the gap between two edges.
///
/// Mutants: the skip's margin half the band's top (a wrong side); the band's
/// top a third of the worst error (another answer, with the stands not
/// checked); half of it (an edge past the top: the skip asks twice the top,
/// so no answer moves).
#[test]
fn a_face_whose_edges_stand_off_it_reads_its_side_at_its_own_placement_band() {
    let mut rng = fuzz::start("stood_off_rows::placement_band");
    let zero = band().zero();
    for (what, surface, centre) in carriers() {
        let scale = metres(&surface, centre);
        // The reading that a spline is within the zero of a torus is an
        // enclosure's, and runs out of steps nearer the zero than this.
        let most = match surface {
            Surface::Torus { .. } => 0.9 * zero,
            _ => 0.98 * zero,
        };
        let (mut answered, mut inside) = (0, 0);
        // The greatest stand, inward and outward, as a share of the band's top.
        let mut reach = [0.0_f64; 2];
        for case in 0..fuzz::scaled(CASES) {
            let half = rng.log_uniform(0.005, 0.3);
            let slanted = rng.unit() < 0.5;
            let turn = if slanted { rng.unit() * FRAC_PI_2 } else { 0.0 };
            // Run with the hole on its right.
            let corners: Vec<Chart> = if slanted {
                (0..4)
                    .map(|k| {
                        let (sin, cos) = (turn - f64::from(k) * FRAC_PI_2).sin_cos();
                        let r = half * rng.range(0.7, 1.0);
                        (centre.0 + r * cos / scale.0, centre.1 + r * sin / scale.1)
                    })
                    .collect()
            } else {
                let tall = half * rng.range(0.5, 1.0);
                [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)]
                    .map(|(x, y): Chart| {
                        (centre.0 + x * half / scale.0, centre.1 + y * tall / scale.1)
                    })
                    .to_vec()
            };
            // How far a vertex may be from its edges' ends.
            let whole = case % 2 == 0;
            let raised = if case % 4 == 0 { -most } else { most };
            let pin = zero * [0.0, 1.0, 5.0][rng.below(3)] * f64::from(u8::from(!whole));
            let edges: Vec<_> = (0..4)
                .map(|k| {
                    let (a, b) = (corners[k], corners[(k + 1) % 4]);
                    let way = (b.0 - a.0, b.1 - a.1);
                    let len = (way.0 * scale.0).hypot(way.1 * scale.1);
                    let mut shifted = |c: Chart| {
                        let s = rng.range(-pin, pin) / len;
                        (c.0 + way.0 * s, c.1 + way.1 * s)
                    };
                    let ends = (shifted(a), shifted(b));
                    let off = if whole || rng.unit() < 0.5 {
                        raised
                    } else {
                        rng.range(-most, most)
                    };
                    stood_off(&surface, ends, off, rng.unit() < 0.5, k as u64 + 1)
                })
                .collect();
            let placed = placed_at(
                &surface,
                &edges,
                (&corners, if whole { raised } else { 0.0 }),
            )
            .unwrap_or_else(|| panic!("{what} {case}: the edges' errors are certified"));
            let top = placed.escalate();
            assert!(top < band().escalate(), "{what} {case}: {placed:?}");
            assert!(
                raised.abs() <= top,
                "{what} {case}: an edge stands past the top it is placed at, {placed:?}"
            );
            let side = usize::from(raised > 0.0);
            reach[side] = reach[side].max(raised.abs() / top);
            let every: Vec<_> = edges.iter().map(uncovered).collect();
            for _ in 0..POINTS {
                let mut q = (
                    centre.0 + 1.5 * rng.range(-half, half) / scale.0,
                    centre.1 + 1.5 * rng.range(-half, half) / scale.1,
                );
                match rng.below(4) {
                    0 => q.0 = corners[rng.below(4)].0 + 2.0 * rng.range(-top, top) / scale.0,
                    1 => q.1 = corners[rng.below(4)].1 + 2.0 * rng.range(-top, top) / scale.1,
                    _ => {}
                }
                let p = surface.eval(q.0, q.1);
                let got = contains(&surface, edges.clone(), p, placed);
                let plain = contains(&surface, every.clone(), p, placed);
                let here = || format!("{what} {case} at {q:?}, {placed:?}: {}", fuzz::replay());
                if plain.is_some() {
                    assert_eq!(got, plain, "{}", here());
                }
                let (hole, far) = polygon(&corners, scale, q);
                // The chart's metres vary over the hole, so far is far.
                if far < 0.02 * half {
                    continue;
                }
                if let Some(side) = got {
                    assert_eq!(side, !hole, "{}", here());
                    answered += 1;
                    inside += usize::from(!side);
                }
            }
        }
        println!("{what}: {answered} answered, {inside} in the hole, stands {reach:?}");
        assert!(
            inside > 0 && answered > 2 * inside,
            "{what}: {answered}, {inside}"
        );
        assert!(
            reach.iter().all(|r| *r > 0.99 * most / zero),
            "{what}: no stand reaches the top: {reach:?}"
        );
    }
}

/// The holes cut in each carrier, and the points asked of each.
const CASES: usize = 8;
const POINTS: usize = 16;
