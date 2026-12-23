//! **A cone face reads no datum at a lever**
//! (`[geom-brep.face-anchored.shape]`). A cone face's flux about the
//! world origin is `a·A⃗ + S(a)`: `A⃗` summed about the face's anchor `a`,
//! and the shape term `S(a) = ∫(x − a)·n dA` read in the face's own frame.
//! The apex, as far off as the cone is nearly a cylinder or the face is
//! small, levers no term, and the area divides by nothing that vanishes
//! with the half angle.
//!
//! The faces here are walls about a metre wide on cones whose apexes
//! stand up to 200 km off: nearly cylindrical ones, small patches of wide
//! cones, nearly flat ones, walls cut by an oblique plane, whole bands,
//! and sectors that hold the apex. Each is read at home and again turned
//! 1.3 rad about `(1, 2, 3)` and moved 600 m. The references are 60-digit
//! readings of each face's stored record
//! (`scripts/oracles/cone_face_mpmath.py`). Read about the apex, the
//! placed walls missed by up to
//! WORST of their area
//! (`work/nearpoint/a-cone-wall-far-from-its-apex-measures-its-rounding-at-the-apex-lever.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{LoopEdge, curved_face_loops, face_anchor, loop_vector_area};
use geom_core::{Band, Bounds, Interval, Point3, Tol, Vec3};

/// **The band the faces are read in: the default ε's, pinned to the
/// records' scale rather than to the run's ε.** A placed face's apex
/// stands up to 200 km off, so its stored rims and generators round to
/// about `1e-11` off the cone; what these rows measure is the reading's
/// miss against the mpmath reference, which no band moves.
fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).expect("the default ε's linear band")
}

/// Rodrigues: `p` turned by `angle` about the unit `n`.
fn turn(p: Vec3<f64>, n: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    p * c + n.cross(p) * s + n * (n.dot(p) * (1.0 - c))
}

/// What bounds a face away from the apex.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Top {
    /// A rim.
    Rim,
    /// A plane section, its plane rising by this much per unit across the
    /// axis towards the face's middle.
    Cut(f64),
}

/// What bounds it towards the apex.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Foot {
    /// A rim one slant below its top.
    Rim,
    /// The apex.
    Apex,
}

/// A face of the cone of half angle `alpha`: `width` round the axis, its
/// middle `radius` from it, a slant long, or down to the apex.
#[derive(Clone, Copy, Debug)]
struct Face {
    alpha: f64,
    radius: f64,
    width: f64,
    top: Top,
    foot: Foot,
    /// On the nappe the stored axis points away from.
    lower: bool,
}

use Foot::Apex;
use Top::Cut;

const fn wall(alpha: f64, radius: f64, width: f64, top: Top) -> Face {
    Face {
        alpha,
        radius,
        width,
        top,
        foot: Foot::Rim,
        lower: false,
    }
}

const fn sector(alpha: f64, radius: f64, width: f64, top: Top) -> Face {
    Face {
        foot: Apex,
        ..wall(alpha, radius, width, top)
    }
}

const fn lower(face: Face) -> Face {
    Face {
        lower: true,
        ..face
    }
}

/// The faces, by what each is for.
const FACES: [Face; 24] = [
    // Nearly cylindrical: the apex 100 m, 1 km, 10 km, 100 km and 200 km off.
    wall(1e-2, 1.0, 1.0, Top::Rim),
    wall(1e-3, 1.0, 1.0, Top::Rim),
    wall(1e-4, 1.0, 1.0, Top::Rim),
    wall(1e-5, 1.0, 1.0, Top::Rim),
    wall(5e-6, 1.0, 1.0, Top::Rim),
    // A metre of a wide cone, the apex 250 m and 17.7 km off.
    wall(FRAC_PI_4, 176.8, 1.0 / 176.8, Top::Rim),
    wall(FRAC_PI_4, 12500.0, 1.0 / 12500.0, Top::Rim),
    // Nearly flat.
    wall(1.5, 1000.0, 1e-3, Top::Rim),
    wall(FRAC_PI_2 - 1e-3, 2.0, 1.0, Top::Rim),
    // Round the axis: half its rim, whose anchor stands near the axis, and
    // the whole of it, two loops.
    wall(0.5, 1.0, PI, Top::Rim),
    wall(1e-3, 1.0, TAU, Top::Rim),
    wall(1e-5, 1.0, TAU, Top::Rim),
    // Down to the apex: a sector, a needle, a nearly flat disc's.
    sector(0.5, 0.5, 1.0, Top::Rim),
    sector(1e-3, 1e-3, 1.0, Top::Rim),
    sector(1.5, 0.5, 5.0, Top::Rim),
    // Cut by an oblique plane, far from the apex and near it.
    wall(1e-3, 1.0, 1.0, Cut(0.5)),
    wall(1e-5, 1.0, 1.0, Cut(0.5)),
    wall(1e-3, 1.0, TAU, Cut(0.25)),
    wall(0.5, 100.0, 0.01, Cut(0.5)),
    wall(1.2, 50.0, 0.02, Cut(0.2)),
    wall(0.5, 1.0, 2.0, Cut(0.5)),
    sector(0.5, 1.0, 1.0, Cut(0.5)),
    // The other nappe.
    lower(wall(1e-3, 1.0, 1.0, Top::Rim)),
    lower(wall(1e-3, 1.0, 1.0, Cut(0.5))),
];

/// `face`'s record: at home, its middle on the world origin, its axis
/// along `z`; placed, turned 1.3 rad about `(1, 2, 3)` and moved 600 m
/// along `x`.
fn record(face: Face, placed: bool) -> (Surface<f64>, Vec<Vec<LoopEdge<f64>>>) {
    let (at, about, angle) = if placed {
        (v3(600.0, 0.0, 0.0), v3(1.0, 2.0, 3.0), 1.3)
    } else {
        (v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 0.0)
    };
    let n = about / about.norm();
    // `k` from the apex into the face.
    let k = turn(v3(0.0, 0.0, 1.0), n, angle);
    let x = turn(v3(1.0, 0.0, 0.0), n, angle);
    let y = k.cross(x);
    let (s, c) = face.alpha.sin_cos();
    let middle = face.radius / s;
    // The foot of the face's middle on the axis.
    let o = p3(0.0, 0.0, 0.0) + at - x * face.radius;
    let apex = o - k * (middle * c);
    let stored = if face.lower { -k } else { k };
    let surface = Surface::Cone {
        frame: geom::Frame::new(apex, stored, x),
        half_angle: geom::HalfAngle::fixture(face.alpha),
    };
    let half = 0.5 * face.width;
    let whole = face.width == TAU;
    let rim = |w: f64, from: f64, to: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                o + k * (w * c),
                k,
                geom_core::Size::fixture(face.radius + w * s),
                x,
            ),
            from,
            to,
            a,
            b,
        )
    };
    let generator = |u: f64, from: f64, to: f64, a: u32, b: u32| {
        let e = x * u.cos() + y * u.sin();
        edge(
            Curve3::line(o + e * face.radius, geom::stated_direction(k * c + e * s)),
            from,
            to,
            a,
            b,
        )
    };
    // The top at half a slant past the middle, in its own parameter from
    // `t0` to `t1`; its ends' azimuths and slants past the middle.
    let (top, t0, t1, ends) = match face.top {
        Top::Rim => (
            rim(0.5, half, -half, 2, 3),
            half,
            -half,
            [(half, 0.5), (-half, 0.5)],
        ),
        Cut(slope) => {
            // Across the axis through the point at half a slant on the
            // middle generator: the plane `z = z₀ + slope·ξ` off the axis.
            let (reach, tan) = (face.radius + 0.5 * s, s / c);
            let radius = reach * (1.0 - tan * slope);
            let flat = 1.0 - (tan * slope).powi(2);
            let (along, across) = (radius / flat, radius / flat.sqrt());
            let centre = tan * slope * radius / flat;
            let lean = (1.0 + slope * slope).sqrt();
            let u_ref = (x + k * slope) / lean;
            let height = 0.5 * c + slope * (centre - reach);
            let carrier = Curve3::ellipse(
                o + x * centre + k * height,
                (k - x * slope) / lean,
                geom_core::Size::fixture(along * lean),
                geom_core::Size::fixture(across),
                u_ref,
            )
            .unwrap();
            let at = |t: f64| {
                let (xi, eta) = (centre + along * t.cos(), across * t.sin());
                let z = 0.5 * c + slope * (xi - reach);
                (eta.atan2(xi), z / c)
            };
            (
                edge(carrier, half, -half, 2, 3),
                half,
                -half,
                [at(half), at(-half)],
            )
        }
    };
    let _ = (t0, t1);
    if whole {
        let close = |mut e: LoopEdge<f64>, tag: u32| {
            (e.start, e.end) = (tag, tag);
            vec![e]
        };
        return (
            surface,
            vec![close(rim(-0.5, -PI, PI, 0, 0), 0), close(top, 1)],
        );
    }
    let [(u1, w1), (u0, w0)] = ends;
    let edges = if face.foot == Apex {
        vec![
            generator(u1, -middle, w1, 0, 2),
            top,
            generator(u0, w0, -middle, 3, 0),
        ]
    } else {
        vec![
            rim(-0.5, u0, u1, 0, 1),
            generator(u1, -0.5, w1, 1, 2),
            top,
            generator(u0, w0, -0.5, 3, 0),
        ]
    };
    (surface, vec![edges])
}

fn slices(loops: &[Vec<LoopEdge<f64>>]) -> Vec<&[LoopEdge<f64>]> {
    loops.iter().map(Vec::as_slice).collect()
}

/// A face's `f64` reading: its shape term (its flux less `a·A⃗`, both
/// summed as the face sums them), its flux and its area.
fn read(surface: &Surface<f64>, loops: &[Vec<LoopEdge<f64>>]) -> (f64, f64, f64) {
    let f = curved_face_loops(surface, &slices(loops), FaceSense::ALONG, band()).unwrap();
    let anchor = face_anchor(loops.iter().flatten().map(LoopEdge::traversal_start)).unwrap();
    let va = loops.iter().fold(v3(0.0, 0.0, 0.0), |va, lp| {
        va + loop_vector_area(lp, anchor.lever).unwrap()
    });
    let lever = anchor.from(Point3::origin()).dot(va);
    (f.flux - lever, f.flux, f.area)
}

/// A record's interval reading: its carriers lifted, its spans stated.
fn interval_read(
    surface: &Surface<f64>,
    loops: &[Vec<LoopEdge<f64>>],
) -> geom_brep::props::FaceContribution<Interval> {
    let isurf = surface.fixture_at(geom_core::lift::Embed);
    let iloops: Vec<Vec<LoopEdge<Interval>>> = loops
        .iter()
        .map(|lp| {
            lp.iter()
                .map(geom_core::scalar_map::Reads::read_brackets)
                .collect()
        })
        .collect();
    let slices: Vec<&[LoopEdge<Interval>]> = iloops.iter().map(Vec::as_slice).collect();
    curved_face_loops(&isurf, &slices, FaceSense::ALONG, band()).unwrap()
}

/// **The records' stored values, for `scripts/oracles/cone_face_mpmath.py`**:
/// one `CONEDUMP` JSON line per record, with the reading's `f64` flux,
/// area and shape term and its interval flux and area, which the oracle
/// meets with its 60-digit readings.
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_mpmath_oracle)' --no-capture"]
#[allow(clippy::disallowed_methods)]
fn dump_for_the_mpmath_oracle() {
    let v = |p: Vec3<f64>| format!("[{:?},{:?},{:?}]", p.x, p.y, p.z);
    let o = Point3::origin();
    for (i, face) in FACES.iter().enumerate() {
        for placed in [false, true] {
            let (surface, loops) = record(*face, placed);
            let Surface::Cone { frame, half_angle } = &surface else {
                unreachable!("a cone")
            };
            let edges: Vec<Vec<String>> = loops
                .iter()
                .map(|lp| {
                    lp.iter()
                        .map(|e| {
                            let kind = match &e.carrier {
                                Curve3::Line(l) => format!(
                                    "\"kind\":\"line\",\"o\":{},\"dir\":{}",
                                    v(l.origin - o),
                                    v(l.dir.get())
                                ),
                                Curve3::Circle(c) => format!(
                                    "\"kind\":\"conic\",\"o\":{},\"k\":{},\"x\":{},\"a\":{:?},\"b\":{:?}",
                                    v(c.frame().origin() - o),
                                    v(c.axis()),
                                    v(c.frame().u_ref()),
                                    c.radius(),
                                    c.radius()
                                ),
                                Curve3::Ellipse(c) => format!(
                                    "\"kind\":\"conic\",\"o\":{},\"k\":{},\"x\":{},\"a\":{:?},\"b\":{:?}",
                                    v(c.frame().origin() - o),
                                    v(c.axis()),
                                    v(c.frame().u_ref()),
                                    c.semi_u(),
                                    c.semi_v()
                                ),
                                _ => unreachable!("a line or a conic"),
                            };
                            format!(
                                "{{{kind},\"t0\":{:?},\"t1\":{:?},\"forward\":{}}}",
                                e.t0, e.t1, e.forward
                            )
                        })
                        .collect()
                })
                .collect();
            let loops_json: Vec<String> =
                edges.iter().map(|l| format!("[{}]", l.join(","))).collect();
            let anchor =
                face_anchor(loops.iter().flatten().map(LoopEdge::traversal_start)).unwrap();
            let (shape, flux, area) = read(&surface, &loops);
            let i_read = interval_read(&surface, &loops);
            println!(
                "CONEDUMP {{\"case\":{i},\"name\":{:?},\"placed\":{placed},\"apex\":{},\"k\":{},\"alpha\":{:?},\"loops\":[{}],\"lever\":{},\"offset\":{},\"flux\":{flux:?},\"area\":{area:?},\"shape\":{shape:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}]}}",
                format!("{face:?}"),
                v(frame.origin() - o),
                v(frame.axis()),
                half_angle.get(),
                loops_json.join(","),
                v(anchor.lever - o),
                v(anchor.offset),
                i_read.flux.lo(),
                i_read.flux.hi(),
                i_read.area.lo(),
                i_read.area.hi()
            );
        }
    }
}
