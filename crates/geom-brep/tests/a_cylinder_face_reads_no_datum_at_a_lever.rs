//! **A cylinder face reads no datum at a lever**
//! (`[geom-brep.face-anchored.shape]`). A cylinder face's flux about the
//! world origin is `a·A⃗ + S(a)`: `A⃗` summed about the face's anchor `a`,
//! and the shape term `S(a) = ∫(x − a)·n dA` read in the face's own frame.
//! The axis origin, a radius from a thin wall and as far along the axis
//! as its record happens to put it, levers no term.
//!
//! Every strip here is a `1 m × 1 m` wall of a cylinder of radius 10 m to
//! 12.5 km, or a wall spanning half or four radians of a 10 m circle,
//! read at home and again turned 1.3 rad about `(1, 2, 3)` and moved
//! 600 m, its axis origin up to 200 km along the axis. The references are
//! 60-digit mpmath readings of each strip's stored record. Read about the
//! axis origin, the turned 12.5 km strip's shape term missed by 3.2e-6 of
//! its area, and an axis origin 200 km up the axis by 4.6e-2
//! (`work/nearpoint/a-cylinder-wall-reads-its-vector-area-at-the-axis-origins-radial-lever.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use geom::{Curve3, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{LoopEdge, curved_face_loops, face_anchor, loop_vector_area};
use geom_core::{Band, Bounds, Interval, Point3, Real, Tol, Vec3};

/// **The band the strips are read in: the default ε's, pinned to the
/// records' scale rather than to the run's ε.** A placed strip stands
/// 600 m off the origin and its axis origin up to 200 km along the axis,
/// so its stored rims and rulings round to about `1e-11` off the wall;
/// at an ε of `1e-12` the parse refuses them before any reading
/// (`props_cylinder_circle_off_axis`, `props_rim_center_on_axis`). What
/// these rows measure is the reading's miss against the mpmath reference,
/// which no band moves.
fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).expect("the default ε's linear band")
}

/// Rodrigues: `p` turned by `angle` about the unit `n`.
fn turn(p: Vec3<f64>, n: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    p * c + n.cross(p) * s + n * (n.dot(p) * (1.0 - c))
}

/// How wide a strip is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Width {
    /// One metre of arc.
    Metre,
    /// Half its circle: its anchor stands on the axis.
    Half,
    /// Four radians of its circle: its anchor stands across the axis,
    /// nearer it than half a radius.
    FourRadians,
}

use Width::{FourRadians, Half, Metre};

impl Width {
    fn arc(self, r: f64) -> f64 {
        match self {
            Metre => 1.0,
            Half => core::f64::consts::PI * r,
            FourRadians => 4.0 * r,
        }
    }
}

/// A `w × 1 m` strip of the radius-`r` cylinder: at home, its middle on
/// the world origin and its axis along `z`; placed, its frame turned
/// 1.3 rad about `(1, 2, 3)` and its middle moved 600 m along `x`. Its
/// axis origin stands `lift` along the axis below the strip's foot.
fn strip(r: f64, width: Width, placed: bool, lift: f64) -> (Surface<f64>, Vec<LoopEdge<f64>>) {
    let (at, about, angle) = if placed {
        (v3(600.0, 0.0, 0.0), v3(1.0, 2.0, 3.0), 1.3)
    } else {
        (v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 0.0)
    };
    let n = about / about.norm();
    let a = turn(v3(0.0, 0.0, 1.0), n, angle);
    let x = turn(v3(1.0, 0.0, 0.0), n, angle);
    let y = a.cross(x);
    let o = p3(0.0, 0.0, 0.0) + at - x * r - a * lift;
    let surface = Surface::Cylinder {
        frame: geom::Frame::new(o, a, x),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let w = width.arc(r);
    let (u0, u1) = (-0.5 * w / r, 0.5 * w / r);
    let (v0, v1) = (lift, lift + 1.0);
    let rim = |v: f64, s: f64, e: f64, t0: u32, t1: u32| {
        edge(
            Curve3::circle(o + a * v, a, geom_core::Size::fixture(r), x),
            s,
            e,
            t0,
            t1,
        )
    };
    let ruling = |u: f64, s: f64, e: f64, t0: u32, t1: u32| {
        edge(
            Curve3::line(
                o + (x * u.cos() + y * u.sin()) * r,
                geom::stated_direction(a),
            ),
            s,
            e,
            t0,
            t1,
        )
    };
    let edges = vec![
        rim(v0, u0, u1, 0, 1),
        ruling(u1, v0, v1, 1, 2),
        rim(v1, u1, u0, 2, 3),
        ruling(u0, v1, v0, 3, 0),
    ];
    (surface, edges)
}

/// One strip and its record's 60-digit readings: its flux about the
/// world origin, its area, and its shape term about the anchor its
/// record gives. A rigid motion moves no shape term, so a placed strip's
/// differs from its home one only by the rounding of its placed record.
struct Case {
    width: Width,
    r: f64,
    placed: bool,
    lift: f64,
    flux: f64,
    area: f64,
    shape: f64,
}

const fn case(
    width: Width,
    r: f64,
    placed: bool,
    lift: f64,
    flux: f64,
    area: f64,
    shape: f64,
) -> Case {
    Case {
        width,
        r,
        placed,
        lift,
        flux,
        area,
        shape,
    }
}

#[rustfmt::skip]
const CASES: [Case; 20] = [
    case(Metre, 10.0, false, 0.0, 0.004166145864334242, 1.0, 0.01665833531718441),
    case(Metre, 250.0, false, 0.0, 0.0001666666333333365, 1.0, 0.0006666661333518751),
    case(Metre, 2500.0, false, 0.0, 1.6666666633333336e-05, 1.0, 6.666666594638846e-05),
    case(Metre, 12500.0, false, 0.0, 3.3333333330666674e-06, 1.0, 1.3333333077778753e-05),
    case(Metre, 10.0, true, 0.0, 191.816425573845, 0.9999999999999656, 0.01665833531719981),
    case(Metre, 250.0, true, 0.0, 191.8922432579285, 0.9999999999999635, 0.0006666661333305798),
    case(Metre, 2500.0, true, 0.0, 191.89221990679331, 0.999999999999975, 6.666666562375334e-05),
    case(Metre, 12500.0, true, 0.0, 191.89220780152382, 0.9999999999997358, 1.3333332802100268e-05),
    case(Metre, 10.0, true, 1e4, 191.8164255739335, 1.0000000000004265, 0.016658335317227917),
    case(Metre, 250.0, true, 1e4, 191.89224325801715, 1.0000000000004265, 0.0006666661332534561),
    case(Metre, 2500.0, true, 1e4, 191.89221990688122, 1.000000000000433, 6.666666568358826e-05),
    case(Metre, 12500.0, true, 1e4, 191.89220780165294, 1.0000000000004075, 1.333333307154491e-05),
    case(Metre, 10.0, true, 2e5, 191.81642557456888, 1.000000000003747, 0.016658335315172666),
    case(Metre, 250.0, true, 2e5, 191.89224325865948, 1.000000000003747, 0.0006666661312200508),
    case(Metre, 2500.0, true, 2e5, 191.8922199075192, 1.000000000003747, 6.666666189892527e-05),
    case(Metre, 12500.0, true, 2e5, 191.89220780229184, 1.000000000003747, 1.333333033552572e-05),
    case(Half, 10.0, false, 0.0, 114.15926535897931, 31.41592653589793, 314.1592653589793),
    case(Half, 10.0, true, 0.0, 3952.0033557471015, 31.415926535896848, 314.15926535896864),
    case(FourRadians, 10.0, false, 0.0, 218.14051463486365, 40.0, 475.6802495307928),
    case(FourRadians, 10.0, true, 2e5, 3707.8822705969224, 40.000000000149875, 475.6802495325485),
];

/// A strip's `f64` reading: its shape term (its flux less `a·A⃗`, both
/// summed as the face sums them), its flux and its area.
fn read(surface: &Surface<f64>, edges: &[LoopEdge<f64>]) -> (f64, f64, f64) {
    let f = curved_face_loops(surface, &[edges], FaceSense::ALONG, band()).unwrap();
    let anchor = face_anchor(edges.iter().map(LoopEdge::traversal_start)).unwrap();
    let va = loop_vector_area(edges, anchor.lever).unwrap();
    let lever = anchor.from(Point3::origin()).dot(va);
    (f.flux - lever, f.flux, f.area)
}

fn what(c: &Case) -> String {
    format!(
        "{:?} at R {:e}, {}, its axis origin {:e} up the axis",
        c.width,
        c.r,
        if c.placed {
            "turned and moved"
        } else {
            "at home"
        },
        c.lift
    )
}

/// **A strip at home reads its shape term, flux and area to their last
/// digits**: its anchor stands on the face, so nothing is levered.
#[test]
fn a_strip_at_home_reads_its_shape_term_to_its_last_digits() {
    for c in CASES.iter().filter(|c| !c.placed) {
        let (surface, edges) = strip(c.r, c.width, false, c.lift);
        let (shape, flux, area) = read(&surface, &edges);
        let s = c.shape;
        let ulps = |got: f64, want: f64| (got - want).abs() / (f64::EPSILON * want.abs());
        assert!(
            ulps(shape, s) <= 4.0,
            "{}: shape {shape:e} against {s:e}",
            what(c)
        );
        assert!(
            ulps(flux, c.flux) <= 4.0,
            "{}: flux {flux:e} against {:e}",
            what(c),
            c.flux
        );
        assert!(
            ulps(area, c.area) <= 4.0,
            "{}: area {area:e} against {:e}",
            what(c),
            c.area
        );
    }
}

/// **A rigid motion levers no rounding into the shape term**: the
/// turned and moved strip reads its record's shape term and area,
/// whatever its radius. Read about its axis origin, a
/// radius off, the 12.5 km strip missed by 3.2e-6 of its area.
#[test]
fn a_turned_and_moved_strip_keeps_its_shape_term() {
    for c in CASES.iter().filter(|c| c.placed && c.lift == 0.0) {
        let (surface, edges) = strip(c.r, c.width, true, c.lift);
        let (shape, _, area) = read(&surface, &edges);
        let s = c.shape;
        assert!(
            (shape - s).abs() <= 1e-13 * c.area,
            "{}: shape {shape:e} against {s:e}",
            what(c)
        );
        assert!(
            (area - c.area).abs() <= 4.0 * f64::EPSILON * c.area,
            "{}: area {area:e} against {:e}",
            what(c),
            c.area
        );
    }
}

/// **An axis origin far along the axis is no lever either**: 10 km and
/// 200 km up the axis, the turned strip still reads its record's shape
/// term and area, each rim's level read against the anchor's.
/// Read about the axis origin, 200 km up it missed by 4.6e-2 of the area,
/// and the area itself by 3.75e-12.
#[test]
fn an_axis_origin_far_along_the_axis_moves_no_shape_term() {
    for c in CASES.iter().filter(|c| c.lift > 0.0) {
        let (surface, edges) = strip(c.r, c.width, true, c.lift);
        let (shape, _, area) = read(&surface, &edges);
        let s = c.shape;
        assert!(
            (shape - s).abs() <= 5e-13 * c.area,
            "{}: shape {shape:e} against {s:e}",
            what(c)
        );
        assert!(
            (area - c.area).abs() <= 4.0 * f64::EPSILON * c.area,
            "{}: area {area:e} against {:e}",
            what(c),
            c.area
        );
    }
}

/// **The interval lane encloses every strip's record**, wherever its
/// anchor stands from the axis: on the face, on the axis (the half wall)
/// or across it (four radians), each to a finite width.
#[test]
fn the_interval_lane_encloses_every_strip() {
    for c in &CASES {
        let (surface, edges) = strip(c.r, c.width, c.placed, c.lift);
        let isurf = surface.map_scalar(geom_core::lift::Embed);
        let iedges: Vec<LoopEdge<Interval>> = edges
            .iter()
            .map(|e| {
                LoopEdge::hand_built(
                    e.carrier.map_scalar(geom_core::lift::Embed),
                    Interval::from_f64(e.t0),
                    Interval::from_f64(e.t1),
                    e.forward,
                    0,
                    0,
                )
            })
            .collect();
        let f = curved_face_loops(&isurf, &[&iedges], FaceSense::ALONG, band()).unwrap();
        for (name, got, want) in [("flux", f.flux, c.flux), ("area", f.area, c.area)] {
            let (lo, hi) = (got.lo(), got.hi());
            assert!(
                lo.is_finite() && hi.is_finite() && lo <= want && want <= hi,
                "{}: the {name} [{lo:e}, {hi:e}] must contain {want:e}",
                what(c)
            );
        }
    }
}
