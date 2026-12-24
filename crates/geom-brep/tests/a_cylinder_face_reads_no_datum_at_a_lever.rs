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
//! 600 m, its axis origin up to 200 km along the axis; and half the wall of
//! a rod tilted off the coordinate axes, its axis origin a kilometre,
//! 10 km and 200 km off. The references are 60-digit mpmath readings of each strip's stored record. Read about the
//! axis origin, the turned 12.5 km strip's shape term missed by 3.2e-6 of
//! its area, and an axis origin 200 km up the axis by 4.6e-2
//! (`work/nearpoint/a-cylinder-wall-reads-its-vector-area-at-the-axis-origins-radial-lever.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use core::f64::consts::PI;
use geom::{Curve3, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{
    FaceContribution, LoopEdge, PropsError, curved_face_loops, cylinder_face_about, face_anchor,
    loop_vector_area, state_vertex_points,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

/// **The band the strips are read in: the default ε's, pinned to the
/// records' scale rather than to the run's ε.** A placed strip stands
/// 600 m off the origin and its axis origin up to 200 km along the axis,
/// so its stored rims stand up to `3e-12` off the stored axis: at an ε of
/// `1e-12` that record is not on its own wall, and the parse says so
/// (`geom_brep::CylinderFaceRead::CircleOffAxis`). What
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
    /// Seven eighths of its circle: an eighth of a turn short of whole.
    SevenEighths,
}

use Width::{FourRadians, Half, Metre, SevenEighths};

impl Width {
    fn arc(self, r: f64) -> f64 {
        match self {
            Metre => 1.0,
            Half => core::f64::consts::PI * r,
            FourRadians => 4.0 * r,
            SevenEighths => 0.875 * core::f64::consts::TAU * r,
        }
    }
}

/// A `w × 1 m` strip of the radius-`r` cylinder: at home, its middle on
/// the world origin and its axis along `z`; placed, its frame turned
/// 1.3 rad about `(1, 2, 3)` and its middle moved 600 m along `x`. Its
/// axis origin stands `lift` along the axis below the strip's foot.
fn strip(r: f64, width: Width, placed: bool, lift: f64) -> (Surface<f64>, Vec<LoopEdge<f64>>) {
    split_strip(r, width, placed, lift, 1)
}

/// [`strip`] with its ruling at `u1` stored as `pieces` edges of one
/// line, cut at equal steps of its parameter: the same face, its anchor
/// (the mean vertex) drawn toward that ruling.
fn split_strip(
    r: f64,
    width: Width,
    placed: bool,
    lift: f64,
    pieces: u32,
) -> (Surface<f64>, Vec<LoopEdge<f64>>) {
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
        // Decided on the band the rows read in, not the run's: a
        // micrometre band's radius is under an ε of `1e-6`.
        radius: geom::Radius::new(r, band()).expect("positive on the rows' band"),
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
    let mut edges = vec![rim(v0, u0, u1, 0, 1)];
    let step = |j: u32| v0 + (v1 - v0) * f64::from(j) / f64::from(pieces);
    for j in 0..pieces {
        edges.push(ruling(u1, step(j), step(j + 1), 1 + j, 2 + j));
    }
    edges.push(rim(v1, u1, u0, 1 + pieces, 2 + pieces));
    edges.push(ruling(u0, v1, v0, 2 + pieces, 0));
    (surface, edges)
}

/// A seamless band of the radius-`r` cylinder, `h` high, placed as
/// [`strip`] places a strip: two whole rims, each a loop of one edge,
/// the lower traversed forward from `u = 0` to `τ`, the upper back from
/// `s + τ` to `s`. With `s` other than zero the two rims' ends round
/// apart differently, so their chords' rounding does not cancel between
/// them, and the face's lever (its vertices' least corner) stands off
/// both.
fn band_of(
    r: f64,
    h: f64,
    placed: bool,
    lift: f64,
    s: f64,
) -> (Surface<f64>, [Vec<LoopEdge<f64>>; 2]) {
    let (surface, _) = strip(r, Metre, placed, lift);
    let Surface::Cylinder { frame, .. } = &surface else {
        unreachable!("a strip's surface is a cylinder")
    };
    let (o, a) = (frame.origin(), frame.axis());
    let x = frame.u_ref();
    let rim = |v: f64, s: f64, e: f64, tag: u32| {
        vec![edge(
            Curve3::circle(o + a * v, a, geom_core::Size::fixture(r), x),
            s,
            e,
            tag,
            tag,
        )]
    };
    let tau = core::f64::consts::TAU;
    (
        surface,
        [rim(lift, 0.0, tau, 0), rim(lift + h, s + tau, s, 1)],
    )
}

/// One strip and its record's 60-digit readings: its flux about the
/// world origin, its area, and its shape term about the anchor its
/// record gives; and the widths its interval flux and area are held to,
/// relative to its area (four times those read, rounded up). A rigid
/// motion moves no shape term, so a placed strip's differs from its home
/// one only by the rounding of its placed record, and a split ruling's
/// only by its anchor's.
struct Case {
    width: Width,
    r: f64,
    /// The pieces its ruling at `u1` is stored as ([`split_strip`]).
    pieces: u32,
    placed: bool,
    lift: f64,
    flux: f64,
    area: f64,
    shape: f64,
    flux_width: f64,
    area_width: f64,
}

const fn case(
    (width, r, pieces): (Width, f64, u32),
    placed: bool,
    lift: f64,
    [flux, area, shape]: [f64; 3],
    [flux_width, area_width]: [f64; 2],
) -> Case {
    Case {
        width,
        r,
        pieces,
        placed,
        lift,
        flux,
        area,
        shape,
        flux_width,
        area_width,
    }
}

#[rustfmt::skip]
const CASES: [Case; 29] = [
    case((Metre, 10.0, 1), false, 0.0, [0.004166145864334242, 1.0, 0.01665833531718441], [3e-13, 2e-15]),
    case((Metre, 250.0, 1), false, 0.0, [0.0001666666333333365, 1.0, 0.0006666661333518751], [5e-12, 2e-15]),
    case((Metre, 2500.0, 1), false, 0.0, [1.6666666633333336e-05, 1.0, 6.666666594638846e-05], [6e-11, 2e-15]),
    case((Metre, 12500.0, 1), false, 0.0, [3.3333333330666674e-06, 1.0, 1.3333333077778753e-05], [3e-10, 2e-15]),
    case((Metre, 10.0, 1), true, 0.0, [191.816425573845, 0.9999999999999656, 0.01665833531719981], [2e-10, 2e-12]),
    case((Metre, 250.0, 1), true, 0.0, [191.8922432579285, 0.9999999999999635, 0.0006666661333305798], [4e-9, 6e-12]),
    case((Metre, 2500.0, 1), true, 0.0, [191.89221990679331, 0.999999999999975, 6.666666562375334e-05], [5e-8, 5e-11]),
    case((Metre, 12500.0, 1), true, 0.0, [191.89220780152382, 0.9999999999997358, 1.3333332802100268e-05], [3e-7, 3e-10]),
    case((Metre, 10.0, 1), true, 1e4, [191.8164255739335, 1.0000000000004265, 0.016658335317227917], [7e-9, 7e-11]),
    case((Metre, 250.0, 1), true, 1e4, [191.89224325801715, 1.0000000000004265, 0.0006666661332534561], [2e-8, 7e-11]),
    case((Metre, 2500.0, 1), true, 1e4, [191.89221990688122, 1.000000000000433, 6.666666568358826e-05], [5e-8, 2e-10]),
    case((Metre, 12500.0, 1), true, 1e4, [191.89220780165294, 1.0000000000004075, 1.333333307154491e-05], [3e-7, 3e-10]),
    case((Metre, 10.0, 1), true, 2e5, [191.81642557456888, 1.000000000003747, 0.016658335315172666], [2e-7, 2e-9]),
    case((Metre, 250.0, 1), true, 2e5, [191.89224325865948, 1.000000000003747, 0.0006666661312200508], [2e-7, 2e-9]),
    case((Metre, 2500.0, 1), true, 2e5, [191.8922199075192, 1.000000000003747, 6.666666189892527e-05], [2e-7, 2e-9]),
    case((Metre, 12500.0, 1), true, 2e5, [191.89220780229184, 1.000000000003747, 1.333333033552572e-05], [4e-7, 3e-9]),
    case((Half, 10.0, 1), false, 0.0, [114.15926535897931, 31.41592653589793, 314.1592653589793], [2e-13, 0.0]),
    case((Half, 10.0, 1), true, 0.0, [3952.0033557471015, 31.415926535896848, 314.15926535896864], [2e-10, 2e-12]),
    case((FourRadians, 10.0, 1), false, 0.0, [218.14051463486365, 40.0, 475.6802495307928], [2e-13, 0.0]),
    case((FourRadians, 10.0, 1), true, 2e5, [3707.8822705969224, 40.000000000149875, 475.6802495325485], [8e-8, 2e-9]),
    case((SevenEighths, 10.0, 1), false, 0.0, [473.2420279051958, 54.97787143782138, 620.4893924968686], [3e-13, 2e-15]),
    case((SevenEighths, 10.0, 1), true, 0.0, [1941.9213772969838, 54.97787143781948, 620.4893924968472], [8e-11, 2e-12]),
    case((SevenEighths, 10.0, 1), true, 1e4, [1941.9213772978794, 54.977871437844826, 620.4893924971332], [2e-9, 7e-11]),
    case((Half, 10.0, 5), false, 0.0, [114.15926535897931, 31.41592653589793, 314.1592653589793], [3e-13, 5e-15]),
    case((Half, 10.0, 5), true, 0.0, [3952.0033557471015, 31.415926535896848, 314.1592653589686], [3e-10, 2e-12]),
    case((Half, 10.0, 6), false, 0.0, [114.15926535897931, 31.41592653589793, 314.1592653589793], [3e-13, 5e-15]),
    case((Half, 10.0, 6), true, 0.0, [3952.0033557471015, 31.415926535896848, 314.1592653589686], [4e-10, 2e-12]),
    case((Half, 10.0, 20), false, 0.0, [114.15926535897931, 31.41592653589793, 314.1592653589793], [6e-13, 2e-14]),
    case((Half, 10.0, 20), true, 0.0, [3952.0033557471015, 31.415926535896848, 314.15926535896847], [8e-10, 2e-12]),
];

impl Case {
    fn record(&self) -> (Surface<f64>, Vec<LoopEdge<f64>>) {
        split_strip(self.r, self.width, self.placed, self.lift, self.pieces)
    }
}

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
        "{:?} at R {:e} (its ruling in {}), {}, its axis origin {:e} up the axis",
        c.width,
        c.r,
        c.pieces,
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
        let (surface, edges) = c.record();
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
        let (surface, edges) = c.record();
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
        let (surface, edges) = c.record();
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

/// **The interval lane encloses every strip's record, to the width it
/// read**: wherever its anchor stands from the axis (on the face, on the
/// axis for the half wall, across it for four radians), a rim an eighth
/// of a turn short of whole, and a half wall whose ruling is split so its
/// anchor stands half a radius from the axis (five pieces), or nearer the
/// ruling (six and twenty), where its rims' far ends stand opposite the
/// anchor's direction. Before the rims read their turn off their ends'
/// arms, the seven-eighths wall read its flux to a width of `2.4e4` and
/// the split half walls straddled the angle's branch.
#[test]
fn the_interval_lane_encloses_every_strip() {
    for c in &CASES {
        let (surface, edges) = c.record();
        let f = interval_read(&surface, &[edges], band());
        for (name, got, want, width) in [
            ("flux", f.flux, c.flux, c.flux_width),
            ("area", f.area, c.area, c.area_width),
        ] {
            let (lo, hi) = (got.lo(), got.hi());
            assert!(
                lo.is_finite() && hi.is_finite() && lo <= want && want <= hi,
                "{}: the {name} [{lo:e}, {hi:e}] must contain {want:e}",
                what(c)
            );
            assert!(
                hi - lo <= width * c.area,
                "{}: the {name} reads {:e} wide, over {width:e} of the area",
                what(c),
                (hi - lo) / c.area
            );
        }
    }
}

/// One seamless band ([`band_of`]) or [`needle`] and its record's
/// 60-digit flux and area; the misses its `f64` flux and area are held
/// to and the widths its interval flux and area are, relative to its
/// area (four times those read, rounded up, and no tighter than four
/// ulps of a flux read at home).
struct Banded {
    /// The band's radius, height and its upper rim's start.
    r: f64,
    h: f64,
    s: f64,
    placed: bool,
    flux: f64,
    area: f64,
    miss: [f64; 2],
    width: [f64; 2],
}

const fn banded(
    (r, h, s, placed): (f64, f64, f64, bool),
    [flux, area]: [f64; 2],
    miss: [f64; 2],
    width: [f64; 2],
) -> Banded {
    Banded {
        r,
        h,
        s,
        placed,
        flux,
        area,
        miss,
        width,
    }
}

/// The seamless bands: a 100 m drum's wall, a 1 km band a micrometre
/// high, a micrometre drum's wall with its upper rim from `0` and from
/// `1`, each at home and turned and moved; and the 100 m and micrometre
/// walls with their upper rims from a half turn, so that their anchor
/// (their vertices' mean) stands on the axis and their shape reads its
/// rims' curvature. Their whole rims read their
/// ends back from `t1 − τ`, so each closes on its start to the bit. The
/// turned 1 km band reads its interval flux `7.2e-3` of its area wide:
/// its rims, a kilometre across and a micrometre apart, are each read to
/// their own rounding.
const BANDS: [Banded; 12] = [
    banded(
        (100.0, 1.0, 0.0, false),
        [62831.853071795864, 628.3185307179587],
        [8e-15, 4e-16],
        [7e-13, 2e-15],
    ),
    banded(
        (100.0, 1.0, 0.0, true),
        [62831.85307179384, 628.3185307179384],
        [8e-14, 5e-16],
        [1e-9, 7e-12],
    ),
    banded(
        (1000.0, 1e-6, 0.0, false),
        [core::f64::consts::TAU, 0.006283185307179586],
        [3e-14, 2e-16],
        [8e-12, 3e-15],
    ),
    banded(
        (1000.0, 1e-6, 0.0, true),
        [6.283185346915693, 0.0062831853469156925],
        [3e-13, 1e-16],
        [3e-2, 3e-5],
    ),
    banded(
        (1e-6, 1.0, 0.0, false),
        [6.283185307179586e-12, 6.283185307179586e-6],
        [1e-21, 1e-16],
        [1e-20, 2e-15],
    ),
    banded(
        (1e-6, 1.0, 0.0, true),
        [6.2831852601793364e-12, 6.2831853071793715e-6],
        [3e-14, 2e-15],
        [2e-8, 4e-12],
    ),
    banded(
        (1e-6, 1.0, 1.0, false),
        [6.283185307179586e-12, 6.283185307179586e-6],
        [1e-21, 1e-16],
        [3e-20, 2e-15],
    ),
    banded(
        (1e-6, 1.0, 1.0, true),
        [6.2831852601793364e-12, 6.2831853071793715e-6],
        [3e-14, 3e-16],
        [2e-8, 4e-12],
    ),
    banded(
        (100.0, 1.0, PI, false),
        [62831.853071795864, 628.3185307179587],
        [8e-15, 4e-16],
        [6e-13, 2e-15],
    ),
    banded(
        (100.0, 1.0, PI, true),
        [62831.85307179384, 628.3185307179384],
        [2e-12, 2e-14],
        [2e-9, 8e-12],
    ),
    banded(
        (1e-6, 1.0, PI, false),
        [6.283185307179586e-12, 6.283185307179586e-6],
        [1e-21, 1e-16],
        [1e-20, 2e-15],
    ),
    banded(
        (1e-6, 1.0, PI, true),
        [6.2831852601793364e-12, 6.2831853071793715e-6],
        [3e-14, 3e-16],
        [2e-8, 4e-12],
    ),
];

/// The [`needle`]'s record read, its upper rim from `0` and from `1`:
/// flux, area, and the miss and width its readings are held to, as
/// [`BANDS`] holds them. Its centres sit at the origin and its radius is
/// `10.5e-12`, so a whole rim's chord is the flux: read from its stored
/// end at `t1` rather than back from `t1 − τ`, its flux missed by
/// `2.2e-8` of itself. Its interval flux reads wider than the flux
/// itself: its rims' points round at their coordinates, a metre against
/// that radius.
const NEEDLE: [f64; 2] = [6.927211801165493e-22, 6.597344572538564e-11];
const NEEDLE_MISS: [f64; 2] = [4e-27, 5e-16];
const NEEDLE_WIDTH: [f64; 2] = [7e-7, 2e-14];

impl Banded {
    fn record(&self) -> (Surface<f64>, [Vec<LoopEdge<f64>>; 2]) {
        band_of(self.r, self.h, self.placed, 0.0, self.s)
    }

    fn what(&self) -> String {
        format!(
            "band R {:e} h {:e} from {}, {}",
            self.r,
            self.h,
            self.s,
            if self.placed {
                "turned and moved"
            } else {
                "at home"
            }
        )
    }
}

/// A seamless reading against its reference: its `f64` flux and area
/// within `miss` of the area, its interval ones containing it and within
/// `width` of the area.
fn holds_seamless(
    what: &str,
    surface: &Surface<f64>,
    loops: &[Vec<LoopEdge<f64>>],
    at: Band,
    [flux, area]: [f64; 2],
    miss: [f64; 2],
    width: [f64; 2],
) {
    let slices: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
    let f = curved_face_loops(surface, &slices, FaceSense::ALONG, at).unwrap();
    let i = interval_read(surface, loops, at);
    for (name, got, igot, want, miss, width) in [
        ("flux", f.flux, i.flux, flux, miss[0], width[0]),
        ("area", f.area, i.area, area, miss[1], width[1]),
    ] {
        assert!(
            (got - want).abs() <= miss * area,
            "{what}: the {name} {got:e} misses {want:e} by {:e} of the area",
            (got - want).abs() / area
        );
        let (lo, hi) = (igot.lo(), igot.hi());
        assert!(
            lo.is_finite() && hi.is_finite() && lo <= want && want <= hi,
            "{what}: the interval {name} [{lo:e}, {hi:e}] must contain {want:e}"
        );
        assert!(
            hi - lo <= width * area,
            "{what}: the interval {name} reads {:e} of the area wide",
            (hi - lo) / area
        );
    }
}

/// **A seamless band reads its flux about its whole rims to the last
/// digits its record holds**, at home or turned and moved, whatever its
/// upper rim's start: each whole rim's chord closes on its start, and
/// the interval lane contains every reading.
#[test]
fn a_seamless_band_reads_its_flux_to_its_records_digits() {
    for b in &BANDS {
        let (surface, [lo, hi]) = b.record();
        holds_seamless(
            &b.what(),
            &surface,
            &[lo, hi],
            band(),
            [b.flux, b.area],
            b.miss,
            b.width,
        );
    }
}

/// **A needle drum's wall reads its flux to its last bit**, whatever its
/// upper rim's start: a radius of `10.5e-12` with its centres at the
/// origin, where a whole rim's chord read from its stored end missed the
/// flux by `2.2e-8` of itself.
#[test]
fn a_needle_wall_reads_its_flux_to_its_last_bit() {
    for s in [0.0, 1.0] {
        let (surface, [lo, hi]) = needle(s);
        // As a body's loops state them, each rim through its one
        // vertex, its traversal start: the closing segments take each
        // rim's end, a turn on, back to that point.
        let closed = |rim: &Vec<LoopEdge<f64>>| {
            let (tag, at) = (rim[0].start, rim[0].traversal_start());
            state_vertex_points(rim.clone(), vec![at; tag as usize + 1])
                .expect("every tag has its point")
        };
        let stated = [closed(&lo), closed(&hi)];
        for (how, loops) in [("as stated", [lo, hi]), ("through its vertices", stated)] {
            holds_seamless(
                &format!("needle from {s}, {how}"),
                &surface,
                &loops,
                needle_band(),
                NEEDLE,
                NEEDLE_MISS,
                NEEDLE_WIDTH,
            );
        }
    }
}

/// The wall of a needle drum as a body's shell reads it: radius
/// `10.5e-12`, one metre high, turned 0.9 rad about `(1, 2, 3)` and
/// moved by minus its rim's vertex, so its record sits at the origin
/// where the rims' rounding survives in their ends. Two whole rims, the
/// upper read back from `s + τ` (`[geom-brep.face-anchored.shape]`'s
/// whole-rim chord). Read at an ε of `1e-12`, where so narrow a cylinder
/// is admitted ([`needle_band`]).
fn needle(s: f64) -> (Surface<f64>, [Vec<LoopEdge<f64>>; 2]) {
    let r = 10.5e-12;
    let n = v3(1.0, 2.0, 3.0) / v3(1.0, 2.0, 3.0).norm();
    let (k, x) = (
        turn(v3(0.0, 0.0, 1.0), n, 0.9),
        turn(v3(1.0, 0.0, 0.0), n, 0.9),
    );
    let o = p3(0.0, 0.0, 0.0) - x * r;
    let surface = Surface::Cylinder {
        frame: geom::Frame::new(o, k, x),
        radius: geom::Radius::new(r, needle_band()).expect("positive at 1e-12"),
    };
    let rim = |v: f64, a: f64, b: f64, tag: u32| {
        vec![edge(
            Curve3::circle(o + k * v, k, geom_core::Size::fixture(r), x),
            a,
            b,
            tag,
            tag,
        )]
    };
    let tau = core::f64::consts::TAU;
    (surface, [rim(0.0, 0.0, tau, 0), rim(1.0, s + tau, s, 1)])
}

/// The band a [`needle`] is read in: an ε of `1e-12`, the scale of a
/// cylinder `10.5ε` wide, pinned whatever the run's ε.
fn needle_band() -> Band {
    Band::linear_at(Tol::witness(), 1e-12).expect("the 1e-12 linear band")
}

/// A tilted rod's axis: 30° off `z` about `x`, or along `(1, 2, 3)`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tilt {
    Thirty,
    OneTwoThree,
}

/// Where a tilted rod stands: at home; turned 1.3 rad about `(1, 2, 3)`
/// (about `(3, −1, 2)` for the rod along `(1, 2, 3)`); or that and moved
/// 600 m.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pose {
    Home,
    Turned,
    Moved,
}

use Pose::{Home, Moved, Turned};
use Tilt::{OneTwoThree, Thirty};

/// The radius of the tilted rods.
const ROD_R: f64 = 0.2;

/// **Half the wall of a rod tilted off the coordinate axes**, one metre
/// long: two rims of half a turn and two rulings, its axis origin stored
/// `lift` along the axis below its lower rim's centre, which rounds to
/// about an ulp of `lift` off the axis.
fn rod(tilt: Tilt, pose: Pose, lift: f64) -> (Surface<f64>, Vec<LoopEdge<f64>>) {
    let unit = |v: Vec3<f64>| v / v.norm();
    let (axis, about) = match tilt {
        Thirty => (v3(0.0, -0.5, 0.75f64.sqrt()), v3(1.0, 2.0, 3.0)),
        OneTwoThree => (v3(1.0, 2.0, 3.0), v3(3.0, -1.0, 2.0)),
    };
    let angle = if pose == Home { 0.0 } else { 1.3 };
    let at = if pose == Moved { 600.0 } else { 0.0 };
    let a = unit(turn(unit(axis), unit(about), angle));
    let x = unit(a.cross(v3(0.3, 0.9, -0.1)));
    let c = p3(0.5 + at, 0.1, -0.2);
    // The rims stand along the axis as the frame stores it.
    let frame = geom::Frame::new(c, a, x);
    let (a, x) = (frame.axis(), frame.u_ref());
    let y = a.cross(x);
    let surface = Surface::Cylinder {
        frame: frame.with_origin(c - a * lift),
        radius: geom::Radius::new(ROD_R, needle_band()).expect("positive at 1e-12"),
    };
    let rim = |v: f64, s: f64, e: f64, t0: u32, t1: u32| {
        let r = geom_core::Size::fixture(ROD_R);
        edge(Curve3::circle(c + a * v, a, r, x), s, e, t0, t1)
    };
    let ruling = |u: f64, s: f64, e: f64, t0: u32, t1: u32| {
        let foot = c + (x * u.cos() + y * u.sin()) * ROD_R;
        let line = Curve3::line(foot, geom::stated_direction(a));
        edge(line, s, e, t0, t1)
    };
    let edges = vec![
        rim(0.0, 0.0, PI, 0, 1),
        ruling(PI, 0.0, 1.0, 1, 2),
        rim(1.0, PI, 0.0, 2, 3),
        ruling(0.0, 1.0, 0.0, 3, 0),
    ];
    (surface, edges)
}

/// A face's loop carried by `−by`, as a body's shell carries it to the
/// point it is read about.
#[allow(clippy::disallowed_methods)]
fn carried<T: geom_core::Real>(edges: &[LoopEdge<T>], by: Point3<T>) -> Vec<LoopEdge<T>> {
    let back = Point3::origin() - by;
    let moved = |e: &LoopEdge<T>| LoopEdge {
        carrier: match e.carrier.clone() {
            Curve3::Circle(c) => Curve3::Circle(c.placed(|f| f.translated(back))),
            Curve3::Line(geom::Line { origin, dir }) => Curve3::line(origin + back, dir),
            other => unreachable!("a cylinder wall's carrier: {other:?}"),
        },
        ..e.clone()
    };
    edges.iter().map(moved).collect()
}

/// A rod's half wall read about its first rim's start, at `f64` and at
/// the interval scalar.
fn read_rod(
    surface: &Surface<f64>,
    edges: &[LoopEdge<f64>],
    band: Band,
) -> Result<(FaceContribution<f64>, FaceContribution<Interval>), PropsError> {
    let about = edges[0].traversal_start();
    let loops = [edges.to_vec()];
    let at_f64 = cylinder_face_about(surface, &loops, &[carried(edges, about)], about, band)?;
    let lifted: Vec<LoopEdge<Interval>> = edges
        .iter()
        .map(geom_core::scalar_map::Reads::read_brackets)
        .collect();
    let about = about.map(<Interval as geom_core::Real>::from_f64);
    let at_interval = cylinder_face_about(
        &surface.fixture_at(geom_core::lift::Embed),
        core::slice::from_ref(&lifted),
        &[carried(&lifted, about)],
        about,
        band,
    )?;
    Ok((at_f64, at_interval))
}

/// The tilted rods whose axis origin stands a kilometre off, up the axis
/// or down it (the session box's reach), with their records' 60-digit
/// flux about their first rim's start, and area.
const RODS: [(Tilt, Pose, f64, [f64; 2]); 8] = [
    (Thirty, Home, 1e3, [0.12566370614359218, 0.6283185307179587]),
    (
        Thirty,
        Home,
        -1e3,
        [0.12566370614359357, 0.6283185307179587],
    ),
    (
        Thirty,
        Turned,
        1e3,
        [0.12566370614359543, 0.6283185307179587],
    ),
    (
        Thirty,
        Moved,
        1e3,
        [0.12566370614358616, 0.6283185307179348],
    ),
    (
        OneTwoThree,
        Home,
        1e3,
        [0.1256637061435605, 0.6283185307179586],
    ),
    (
        OneTwoThree,
        Home,
        -1e3,
        [0.12566370614358732, 0.6283185307179586],
    ),
    (
        OneTwoThree,
        Turned,
        1e3,
        [0.12566370614358943, 0.6283185307179587],
    ),
    (
        OneTwoThree,
        Moved,
        1e3,
        [0.12566370614358743, 0.6283185307179554],
    ),
];

/// **A rod tilted off the coordinate axes reads its axis origin a
/// kilometre off at an ε of `1e-12`**, at `f64` and at the interval
/// scalar: every rim's centre and every ruling is read by its own foot on
/// the axis, which charges that kilometre to the axis's direction alone.
/// With the axis origin slid to the face first, a rim's centre read up to
/// `2e-12` off the axis at the interval scalar, and the face escalated
/// (`geom_brep::CylinderFaceRead::CircleOffAxis`). The flux misses by no
/// more than the rounding of the record's own coordinates, and its
/// enclosure is as wide as the axis's direction moves the wall (each bound
/// four times the most read, rounded up).
#[test]
fn a_tilted_rod_reads_its_stored_origin_a_kilometre_off() {
    for (tilt, pose, lift, want) in RODS {
        let what = format!("{tilt:?} {pose:?}, its axis origin {lift:e} off");
        let (surface, edges) = rod(tilt, pose, lift);
        let (f, i) =
            read_rod(&surface, &edges, needle_band()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let area = want[1];
        for (name, got, igot, want, miss, width) in [
            ("flux", f.flux, i.flux, want[0], 4e-14, 1.2e-12),
            ("area", f.area, i.area, want[1], 1e-15, 3e-14),
        ] {
            assert!(
                (got - want).abs() <= miss * area,
                "{what}: the {name} {got:e} misses {want:e} by {:e} of the area",
                (got - want).abs() / area
            );
            let (lo, hi) = (igot.lo(), igot.hi());
            assert!(
                lo <= want && want <= hi,
                "{what}: the interval {name} [{lo:e}, {hi:e}] must contain {want:e}"
            );
            assert!(
                hi - lo <= width * area,
                "{what}: the interval {name} reads {:e} of the area wide",
                (hi - lo) / area
            );
        }
    }
}

/// **At `f64` an axis origin 10 km or 200 km off reads as one at the
/// rim**, at an ε of `1e-12`, up the axis or down it: the reading charges
/// nothing of the distance. The origin is one of those near that distance
/// whose rounding leaves the stored axis within `1e-13` of the rim's
/// centre, as most do not: the ulp of 200 km is `3e-11`, a miss of the
/// record's own that no reading of it could take away. (The rod along
/// `(1, 2, 3)` is read turned alone: at home the grid of stored origins
/// passes no nearer its axis than `2e-13` at 10 km.)
#[test]
fn a_tilted_rods_far_origin_reads_as_one_at_its_rim() {
    for (tilt, pose) in [
        (Thirty, Home),
        (Thirty, Turned),
        (Thirty, Moved),
        (OneTwoThree, Turned),
        (OneTwoThree, Moved),
    ] {
        let (near, edges) = rod(tilt, pose, 0.0);
        let read =
            |s: &Surface<f64>| curved_face_loops(s, &[&edges], FaceSense::ALONG, needle_band());
        let want = read(&near).unwrap();
        for (far, steps) in [(1e4, 4_000), (-1e4, 4_000), (2e5, 400_000), (-2e5, 400_000)] {
            let what = format!("{tilt:?} {pose:?}, its axis origin about {far:e} off");
            let c = rim_centre(&edges[0]);
            let record = (0..steps)
                .map(|j| rod(tilt, pose, far + f64::from(j) * 0.125).0)
                .find(|s| off_axis(s, c) < 1e-13)
                .unwrap_or_else(|| panic!("{what}: no origin within 1e-13 of the axis"));
            let got = read(&record).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            for (name, g, w) in [("flux", got.flux, want.flux), ("area", got.area, want.area)] {
                assert!(
                    (g - w).abs() <= 2e-13 * want.area,
                    "{what}: the {name} {g:e} against {w:e}"
                );
            }
        }
    }
}

/// A rim's stored centre.
#[allow(clippy::disallowed_methods)]
fn rim_centre(e: &LoopEdge<f64>) -> Point3<f64> {
    let Curve3::Circle(c) = &e.carrier else {
        unreachable!("a rim")
    };
    c.frame().origin()
}

/// How far `c` stands off a cylinder's stored axis, each difference and
/// product taken exactly.
fn off_axis(surface: &Surface<f64>, c: Point3<f64>) -> f64 {
    let Surface::Cylinder { frame, .. } = surface else {
        unreachable!("a cylinder")
    };
    let (o, k) = (frame.origin(), frame.axis());
    let part = |n: [f64; 3]| {
        geom_core::exact::Expansion::difference_dot([c.x, c.y, c.z], [o.x, o.y, o.z], n).estimate()
    };
    let cross = [
        part([0.0, k.z, -k.y]),
        part([-k.z, 0.0, k.x]),
        part([k.y, -k.x, 0.0]),
    ];
    cross.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// A named face: its surface and its loops.
type Record = (String, Surface<f64>, Vec<Vec<LoopEdge<f64>>>);

/// Every record the rows here read, by name: the strips of [`CASES`],
/// the seamless bands of [`BANDS`], the [`needle`]s, and the tilted
/// [`rod`]s of [`RODS`], with an axis origin 10 km and 200 km off beside.
fn records() -> Vec<Record> {
    let mut out = Vec::new();
    for c in &CASES {
        let (surface, edges) = c.record();
        out.push((what(c), surface, vec![edges]));
    }
    for b in &BANDS {
        let (surface, [lo, hi]) = b.record();
        out.push((b.what(), surface, vec![lo, hi]));
    }
    for s in [0.0, 1.0] {
        let (surface, [lo, hi]) = needle(s);
        out.push((format!("needle {s}"), surface, vec![lo, hi]));
    }
    let far = [Home, Turned, Moved]
        .into_iter()
        .flat_map(|p| [Thirty, OneTwoThree].map(|t| (t, p)))
        .flat_map(|(t, p)| [1e4, 2e5].map(|lift| (t, p, lift)));
    for (tilt, pose, lift) in RODS
        .map(|(t, p, lift, _)| (t, p, lift))
        .into_iter()
        .chain(far)
    {
        let (surface, edges) = rod(tilt, pose, lift);
        out.push((
            format!("rod {tilt:?} {pose:?} {lift:e}"),
            surface,
            vec![edges],
        ));
    }
    out
}

/// **The records' stored values, for `scripts/oracles/cylinder_face_mpmath.py`**:
/// one `CYLDUMP` JSON line per record, with the reading's `f64` flux,
/// area and shape term and its interval flux and area, which the oracle
/// meets with its 60-digit readings.
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_mpmath_oracle)' --no-capture"]
#[allow(clippy::disallowed_methods)]
fn dump_for_the_mpmath_oracle() {
    let v = |p: [f64; 3]| format!("[{:?},{:?},{:?}]", p[0], p[1], p[2]);
    for (name, surface, loops) in records() {
        let Surface::Cylinder { frame, radius } = &surface else {
            unreachable!("a cylinder")
        };
        let rims: Vec<String> = loops
            .iter()
            .flatten()
            .filter_map(|e| match e.carrier {
                Curve3::Circle(c) => {
                    let (o, x) = (c.frame().origin(), c.frame().u_ref());
                    Some(format!(
                        "{{\"c\":{},\"x\":{},\"t0\":{:?},\"t1\":{:?},\"forward\":{}}}",
                        v([o.x, o.y, o.z]),
                        v([x.x, x.y, x.z]),
                        e.t0,
                        e.t1,
                        e.forward
                    ))
                }
                _ => None,
            })
            .collect();
        let slices: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
        let anchor = face_anchor(
            slices
                .iter()
                .flat_map(|l| l.iter())
                .map(LoopEdge::traversal_start),
        )
        .unwrap();
        let at = if name.starts_with("needle") {
            needle_band()
        } else {
            band()
        };
        // A rod is read about its first rim's start, the rest about the
        // world origin.
        let (c, f, i) = if name.starts_with("rod") {
            let (f, i) = read_rod(&surface, &loops[0], band()).unwrap();
            (loops[0][0].traversal_start(), f, i)
        } else {
            let f = curved_face_loops(&surface, &slices, FaceSense::ALONG, at).unwrap();
            let i = interval_read(&surface, &loops, at);
            (Point3::origin(), f, i)
        };
        let (o, k) = (frame.origin(), frame.axis());
        let (l, d) = (anchor.lever, anchor.offset);
        println!(
            "CYLDUMP {{\"name\":{name:?},\"about\":{},\"o\":{},\"k\":{},\"R\":{:?},\"rims\":[{}],\"lever\":{},\"offset\":{},\"flux\":{:?},\"area\":{:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}]}}",
            v([c.x, c.y, c.z]),
            v([o.x, o.y, o.z]),
            v([k.x, k.y, k.z]),
            radius.size().get(),
            rims.join(","),
            v([l.x, l.y, l.z]),
            v([d.x, d.y, d.z]),
            f.flux,
            f.area,
            i.flux.lo(),
            i.flux.hi(),
            i.area.lo(),
            i.area.hi()
        );
    }
}

/// A record's interval reading: its carriers lifted, its spans stated.
fn interval_read(
    surface: &Surface<f64>,
    loops: &[Vec<LoopEdge<f64>>],
    band: Band,
) -> geom_brep::props::FaceContribution<Interval> {
    let isurf = surface.fixture_at(geom_core::lift::Embed);
    let ilift = |edges: &Vec<LoopEdge<f64>>| -> Vec<LoopEdge<Interval>> {
        edges
            .iter()
            .map(geom_core::scalar_map::Reads::read_brackets)
            .collect()
    };
    let iloops: Vec<Vec<LoopEdge<Interval>>> = loops.iter().map(ilift).collect();
    let slices: Vec<&[LoopEdge<Interval>]> = iloops.iter().map(Vec::as_slice).collect();
    curved_face_loops(&isurf, &slices, FaceSense::ALONG, band).unwrap()
}
