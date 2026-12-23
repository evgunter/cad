//! **Can a thread be made at the library door?** One case per process,
//! so that a runner can hold each to a time limit: builds a helical
//! tool, runs one boolean with it, and prints each step's time and
//! outcome. Lengths on the command line are millimetres.
//!
//! `thread_probe key=value ...`; `Args` lists the keys and defaults.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::io::Write as _;
use std::time::Instant;

use pncad::geom::{NurbsCurve3, NurbsSurface};
use pncad::geom_core::{Point3, RigidMotion, Tol, Vec3};
use pncad::prelude::{
    AtRestBody, Body, BooleanResult, ConstructedLoop, ExtrudeSide, Extrusion, SketchPlane,
    StepOptions, Surface, circle_split, extrude, loft_body, mass_properties, p2, polygon,
    step_string, sweep_body, tessellate, validated,
};

/// Metres in one millimetre as authored: 1e-3, or what `scale=` says, to
/// build the same shape at another size.
static SCALE: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
fn mm_unit() -> f64 {
    *SCALE.get().unwrap()
}
/// M6 x 1: the crest radius, the pitch and a tapped hole's bore radius.
const R: f64 = 3.0;
const P: f64 = 1.0;
const BORE: f64 = R - 0.541_265_877;

struct Args(HashMap<String, String>);
impl Args {
    fn f(&self, k: &str, d: f64) -> f64 {
        self.0.get(k).map_or(d, |v| v.parse().expect("a number"))
    }
    fn s<'a>(&'a self, k: &str, d: &'a str) -> &'a str {
        self.0.get(k).map_or(d, String::as_str)
    }
}

/// The spine's data: radius, start angle, start height, turns (mm).
#[derive(Clone, Copy)]
struct Helix {
    r: f64,
    a0: f64,
    z0: f64,
    turns: f64,
}
impl Helix {
    fn at(&self, t: f64) -> [f64; 3] {
        let a = self.a0 + TAU * t;
        [self.r * a.cos(), self.r * a.sin(), self.z0 + P * t]
    }
    /// `sin` and `cos` of the helix angle.
    fn lead(&self) -> (f64, f64) {
        let h = (TAU * self.r).hypot(P);
        (P / h, TAU * self.r / h)
    }
    fn radial(&self, t: f64) -> [f64; 3] {
        let a = self.a0 + TAU * t;
        [a.cos(), a.sin(), 0.0]
    }
    fn tangent(&self, t: f64) -> [f64; 3] {
        let (s, c) = self.lead();
        let a = self.a0 + TAU * t;
        [-c * a.sin(), c * a.cos(), s]
    }
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn pt(p: [f64; 3]) -> Point3<f64> {
    Point3::new(p[0] * mm_unit(), p[1] * mm_unit(), p[2] * mm_unit())
}
fn vc(p: [f64; 3]) -> Vec3<f64> {
    Vec3::new(p[0], p[1], p[2])
}

/// Distance from `q` to the polygon's boundary.
fn to_polygon(q: (f64, f64), poly: &[(f64, f64)]) -> f64 {
    (0..poly.len())
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let s = ((q.0 - a.0) * dx + (q.1 - a.1) * dy) / (dx * dx + dy * dy);
            let s = s.clamp(0.0, 1.0);
            (q.0 - a.0 - s * dx).hypot(q.1 - a.1 - s * dy)
        })
        .fold(f64::INFINITY, f64::min)
}

fn kind(s: &Surface<f64>) -> &'static str {
    match s {
        Surface::Plane { .. } => "plane",
        Surface::Nurbs(_) => "spline",
        Surface::Cylinder { .. } => "cylinder",
        _ => "other",
    }
}

/// Each face's key as `Debug` writes it, against what the face is.
fn faces(who: &str, b: &Body<f64>, walls: &[(String, String)]) -> Vec<(String, String)> {
    b.faces()
        .map(|(k, f)| {
            let s = b
                .described_surfaces()
                .find(|(q, _)| *q == f.surface)
                .unwrap()
                .1;
            let key = format!("{k:?}");
            let named = walls
                .iter()
                .find(|(w, _)| *w == key)
                .map(|(_, n)| n.clone());
            let at = match s {
                Surface::Plane { frame, .. } => {
                    let (o, n) = (frame.origin(), frame.axis());
                    format!(
                        " at ({:.3},{:.3},{:.3})mm n=({:.2},{:.2},{:.2})",
                        o.x / mm_unit(),
                        o.y / mm_unit(),
                        o.z / mm_unit(),
                        n.x,
                        n.y,
                        n.z
                    )
                }
                _ => String::new(),
            };
            (
                key,
                format!("{who}:{}{at}", named.unwrap_or_else(|| kind(s).into())),
            )
        })
        .collect()
}

/// Each edge's key as `Debug` writes it, against its two ends.
fn edges(who: &str, b: &Body<f64>) -> Vec<(String, String)> {
    let at = |h| {
        let v = b.half_edges().find(|(k, _)| *k == h).unwrap().1.start;
        let p = b.vertex_points().find(|(k, _)| *k == v).unwrap().1;
        let u = mm_unit();
        format!(
            "(r {:.4}, {:.2} deg, z {:.4})",
            p.x.hypot(p.y) / u,
            p.y.atan2(p.x).to_degrees(),
            p.z / u
        )
    };
    b.edges()
        .map(|(k, e)| {
            (
                format!("{k:?}"),
                format!("{who} edge {} to {}", at(e.he_plus), at(e.he_minus)),
            )
        })
        .collect()
}

fn say(t0: Instant, what: &str, s: &str) {
    println!("{what} [{:.2}s] {s}", t0.elapsed().as_secs_f64());
    std::io::stdout().flush().unwrap();
}

fn finish(b: Body<f64>, tol: Tol) -> Result<AtRestBody<f64>, String> {
    pncad::topo::finish(pncad::topo::Built::of(b), tol).map_err(|e| format!("{e:?} || {e}"))
}

fn main() {
    let args = Args(
        std::env::args()
            .skip(1)
            .map(|a| {
                let (k, v) = a.split_once('=').expect("key=value");
                (k.to_owned(), v.to_owned())
            })
            .collect(),
    );
    SCALE.set(args.f("scale", 1e-3)).unwrap();
    let tol = Tol::witness();
    let how = args.s("how", "axial").to_owned(); // axial | sweep
    let turns = args.f("turns", 1.0);
    let per = args.f("n", 16.0);
    let op = args.s("op", "cut").to_owned(); // cut | tap | ridge | none
    let ends = args.s("ends", "in").to_owned(); // in | out | both
    let sec = args.s("sec", "tri").to_owned(); // tri | trap
    let proud = args.f("proud", if sec == "tri" { 0.2 } else { 0.08 });
    let arcs = args.f("arcs", 2.0) as usize;

    // The section in (outward, along-the-axis) about the spine, which
    // runs on the crest cylinder (on the bore for a tapped hole, on the
    // root for a ridge). `inward` is +1 where the V narrows inward.
    let (spine, narrow) = match op.as_str() {
        "tap" => (BORE, 1.0),
        "ridge" => (R - 0.613_434_328, 1.0),
        _ => (R, -1.0),
    };
    let depth = args.f(
        "depth",
        if sec == "tri" {
            0.613_434_328
        } else {
            0.541_265_877
        },
    );
    let tan30 = (PI / 6.0).tan();
    let flat = if sec == "tri" { 0.0 } else { P / 8.0 };
    let wide = flat + (depth + proud) * tan30;
    let (x0, x1) = (narrow * depth, -narrow * proud);
    let mut poly = if sec == "tri" {
        vec![(x0, 0.0), (x1, wide), (x1, -wide)]
    } else {
        vec![(x0, -flat), (x0, flat), (x1, wide), (x1, -wide)]
    };
    let turn: f64 = (0..poly.len())
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            a.0 * b.1 - a.1 * b.0
        })
        .sum();
    if turn < 0.0 {
        poly.reverse();
    }

    let z0 = args.f("z0", if ends == "both" { -0.7 } else { 1.0 });
    let len = args.f(
        "len",
        match ends.as_str() {
            "in" => z0 + turns * P + 1.0,
            _ => z0 + turns * P - if turns >= 1.0 { 0.7 } else { 0.1 },
        },
    );
    let h = Helix {
        r: spine,
        a0: args.f("a0", 0.35),
        z0,
        turns,
    };
    let stations = (turns * per).round() as usize + 1;
    println!(
        "CASE how={how} op={op} turns={turns} per_turn={per} stations={stations} ends={ends} \
         sec={sec} proud={proud} depth={depth} len={len} arcs={arcs} scale={} eps={:e}",
        mm_unit(),
        tol.eps()
    );

    let mm = |q: &[(f64, f64)]| {
        q.iter()
            .map(|p| (p.0 * mm_unit(), p.1 * mm_unit()))
            .collect::<Vec<_>>()
    };
    let section: Vec<ConstructedLoop<f64>> = vec![polygon(&mm(&poly), tol).expect("section")];

    let t = Instant::now();
    let vdeg = args.f("vdeg", 3.0) as usize;
    let built = if how == "axial" {
        // Every station in the plane through the axis, by hand: the
        // section keeps its angle to the axis.
        let places: Vec<SketchPlane<f64>> = (0..stations)
            .map(|k| {
                let t = turns * k as f64 / (stations - 1) as f64;
                let u = h.radial(t);
                let w = cross([0.0, 0.0, 1.0], u);
                SketchPlane::from_frame(RigidMotion::squared(pt(h.at(t)), vc(w), vc(u)))
            })
            .collect();
        loft_body(&vec![section.clone(); stations], &places, vdeg, tol)
    } else {
        let m = (args.f("spine", 32.0) * turns).ceil().max(8.0) as usize;
        let pts: Vec<_> = (0..=m)
            .map(|k| pt(h.at(turns * k as f64 / m as f64)))
            .collect();
        let path = NurbsCurve3::interpolate(&pts, 3).expect("spine");
        let (p, d) = path.ders1(path.domain().0);
        let place = SketchPlane::from_frame(RigidMotion::squared(p, d, vc(h.radial(0.0))));
        sweep_body(&section, place, &path, stations, vdeg, tol)
    };
    let lofted = match built {
        Ok(l) => l,
        Err(e) => {
            say(t, "TOOL refused", &format!("{e:?} || {e}"));
            return;
        }
    };
    // Section edge i joins poly[i] to poly[i + 1].
    let mut names = Vec::new();
    for (i, w) in lofted.side_faces.iter().flatten().enumerate() {
        let (a, b) = (poly[i % poly.len()], poly[(i + 1) % poly.len()]);
        let n = if a.0 == b.0 {
            if a.0 == x1 {
                "tool back wall"
            } else {
                "tool root wall"
            }
        } else if a.1 + b.1 > 0.0 {
            if how == "axial" {
                "tool lower flank"
            } else {
                "tool flank +v"
            }
        } else if how == "axial" {
            "tool upper flank"
        } else {
            "tool flank -v"
        };
        for k in w.iter().flatten().flatten() {
            names.push((format!("{k:?}"), format!("{n} (spline)")));
        }
    }
    names.push((
        format!("{:?}", lofted.bottom),
        "tool start cap (plane)".into(),
    ));
    names.push((format!("{:?}", lofted.top), "tool end cap (plane)".into()));
    let body = pncad::topo::FinishedBody::into_body(lofted.body);
    say(t, "TOOL built", &format!("faces={}", body.faces().count()));
    let t = Instant::now();
    let tool = match finish(body, tol) {
        Ok(b) => b,
        Err(e) => return say(t, "TOOL not finished", &e),
    };
    say(t, "TOOL finished", "");
    stray(&tool, &h, &poly, &how);

    // The blank.
    let floor = SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(0.0, 0.0, 0.0)));
    let ring = |r: f64| -> ConstructedLoop<f64> {
        circle_split(p2(0.0, 0.0), r * mm_unit(), arcs, args.f("seam", 0.0), tol)
            .expect("circle")
            .into()
    };
    let loops = match op.as_str() {
        "tap" => {
            let s = 5.0 * mm_unit();
            vec![
                polygon(&[(-s, -s), (s, -s), (s, s), (-s, s)], tol).expect("block"),
                ring(BORE),
            ]
        }
        _ => vec![ring(spine)],
    };
    let blank = extrude(
        &validated(floor, loops, tol).expect("blank profile"),
        Extrusion::Distance {
            depth: len * mm_unit(),
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .expect("blank");
    let blank = finish(pncad::topo::FinishedBody::into_body(blank.body), tol).expect("blank rests");
    if args.0.contains_key("dump") {
        for (k, n) in faces("tool", &tool, &names)
            .into_iter()
            .chain(edges("tool", &tool))
        {
            println!("  {k} {n}");
        }
    }
    if op == "none" {
        return;
    }

    let t = Instant::now();
    let out = if op == "ridge" {
        pncad::topo::union(&blank, &tool, tol)
    } else {
        pncad::topo::subtract(&blank, &tool, tol)
    };
    let result = match out {
        Err(e) => {
            let mut dbg = format!("{e:?}");
            say(t, "BOOLEAN refused", &dbg);
            println!("TEXT {e}");
            let (mut a, mut b) = (faces("blank", &blank, &[]), faces("tool", &tool, &names));
            a.extend(edges("blank", &blank));
            b.extend(edges("tool", &tool));
            for who in [&a, &b] {
                for (k, n) in who.iter().filter(|(k, _)| dbg.contains(k.as_str())) {
                    println!("  {k} may be {n}");
                }
            }
            dbg.clear();
            return;
        }
        Ok(BooleanResult::Empty) => return say(t, "BOOLEAN empty", ""),
        Ok(BooleanResult::Body(b)) => b,
    };
    let kinds: Vec<_> = result
        .body
        .faces()
        .map(|(_, f)| {
            kind(
                result
                    .body
                    .described_surfaces()
                    .find(|(q, _)| *q == f.surface)
                    .unwrap()
                    .1,
            )
        })
        .collect();
    say(
        t,
        "BOOLEAN built",
        &format!(
            "kind={:?} solids={} faces={} (spline {}, cylinder {}, plane {}) edges={}",
            result.kind,
            result.body.solids().count(),
            kinds.len(),
            kinds.iter().filter(|k| **k == "spline").count(),
            kinds.iter().filter(|k| **k == "cylinder").count(),
            kinds.iter().filter(|k| **k == "plane").count(),
            result.body.edges().count(),
        ),
    );
    let t = Instant::now();
    let again = finish(
        pncad::topo::FinishedBody::into_body(result.body.clone()),
        tol,
    );
    say(
        t,
        "RESULT re-finished",
        &again.map_or_else(|e| e, |_| "ok".into()),
    );

    let blank_v = PI * spine * spine * len;
    let (blank_v, sign, side) = match op.as_str() {
        "tap" => (100.0 * len - blank_v, -1.0, 1.0),
        "ridge" => (blank_v, 1.0, 1.0),
        _ => (blank_v, -1.0, -1.0),
    };
    // A ridge is not clipped by the rod's ends.
    let clip = if op == "ridge" { None } else { Some(len) };
    let t = Instant::now();
    let moved = if how == "axial" {
        screw_volume(&h, x0, x1, flat, wide, side, clip)
    } else {
        rolled_volume(&h, &poly, side, clip)
    };
    let want = blank_v + sign * moved;
    say(
        t,
        "REFERENCE",
        &format!("V={want:.6} mm3 (tool's share {moved:.6})"),
    );

    let t = Instant::now();
    let width = args.f("width", 1e-5) * mm_unit();
    match mass_properties(
        &result.body,
        tol,
        pncad::topo::Settle::Resolution(pncad::quantity::Length::from_meters(width.max(tol.eps())))
            .within(pncad::topo::Budget::readings(65536.0)),
    ) {
        Ok(m) => {
            let v = m.enclosure.volume / mm_unit().powi(3);
            say(
                t,
                "VOLUME",
                &format!(
                    "{v:.6} +- {:.1e} mm3, stop {:?}; against reference {:+.3e} mm3, {:+.2e} of the \
                     tool's share",
                    m.enclosure.volume_pad / mm_unit().powi(3),
                    m.stop,
                    v - want,
                    (v - want) / moved
                ),
            );
        }
        Err(e) => say(t, "VOLUME refused", &format!("{e:?} || {e}")),
    }
    for chord in args.s("chord", "0.01").split(',') {
        let chord: f64 = chord.parse().unwrap();
        let t = Instant::now();
        match tessellate(&result.body, chord * mm_unit(), tol) {
            Ok(m) => {
                let n: usize = m.patches.iter().map(|p| p.triangles.len()).sum();
                let secs = t.elapsed().as_secs_f64();
                let mut v = 0.0;
                let mut open: HashMap<(u32, u32), i32> = HashMap::new();
                for tri in m.patches.iter().flat_map(|p| &p.triangles) {
                    let [a, b, c] = tri.map(|i| {
                        let p = m.positions[i as usize];
                        [p.x / mm_unit(), p.y / mm_unit(), p.z / mm_unit()]
                    });
                    v += dot(a, cross(b, c)) / 6.0;
                    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                        *open.entry((tri[i], tri[j])).or_default() += 1;
                        *open.entry((tri[j], tri[i])).or_default() -= 1;
                    }
                }
                println!(
                    "MESH [{secs:.2}s] chord={chord}mm triangles={n} volume={v:.6} mm3 ({:+.3e} \
                     off reference) unpaired edges={}",
                    v - want,
                    open.values().filter(|c| **c != 0).count()
                );
            }
            Err(e) => say(t, "MESH refused", &format!("{e:?} || {e}")),
        }
    }
    let t = Instant::now();
    match step_string(&result.body, &StepOptions::default(), tol) {
        Ok(s) => {
            say(t, "STEP", &format!("bytes={}", s.len()));
            if let Some(p) = args.0.get("out") {
                std::fs::write(p, s).unwrap();
            }
        }
        Err(e) => say(t, "STEP refused", &format!("{e:?} || {e}")),
    }
}

/// **The volume an axial section sweeps by an exact screw motion**, on
/// the material's side of the spine's cylinder: `∫∫ (length in z) r dr
/// dθ`, exact but for the runout, which is summed at 40000 angles.
fn screw_volume(
    h: &Helix,
    x0: f64,
    x1: f64,
    flat: f64,
    wide: f64,
    side: f64,
    clip: Option<f64>,
) -> f64 {
    const G: [(f64, f64); 5] = [
        (0.0, 0.568_888_888_888_889),
        (0.538_469_310_105_683, 0.478_628_670_499_366),
        (-0.538_469_310_105_683, 0.478_628_670_499_366),
        (0.906_179_845_938_664, 0.236_926_885_056_189),
        (-0.906_179_845_938_664, 0.236_926_885_056_189),
    ];
    let half = |x: f64| flat + (wide - flat) * (x - x0) / (x1 - x0);
    // The part of the section outside the blank is the back's, and the
    // blank's face lies at x = 0.
    let _ = side;
    let (lo, hi) = (x0.min(0.0), x0.max(0.0));
    let m = 40_000;
    let mut total = 0.0;
    for j in 0..m {
        let zc = h.z0 + P * h.turns * (j as f64 + 0.5) / m as f64;
        // 16 panels, since clipping breaks the integrand's smoothness.
        for q in 0..16 {
            let (a, b) = (
                lo + (hi - lo) * q as f64 / 16.0,
                lo + (hi - lo) * (q as f64 + 1.0) / 16.0,
            );
            for (g, w) in G {
                let x = 0.5 * (a + b) + 0.5 * (b - a) * g;
                let (mut s, mut e) = (zc - half(x), zc + half(x));
                if let Some(l) = clip {
                    (s, e) = (s.clamp(0.0, l), e.clamp(0.0, l));
                }
                total += 0.5 * (b - a) * w * (e - s) * (h.r + x);
            }
        }
    }
    total * TAU * h.turns / m as f64
}

/// The frame a rotation-minimizing carry gives at turn `t`, exactly:
/// the Frenet frame rolled back by the torsion's integral.
fn rolled(h: &Helix, t: f64) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let (s, _) = h.lead();
    let (w, u) = (h.tangent(t), h.radial(t));
    let v = cross(w, u);
    let (sn, cs) = (-TAU * s * t).sin_cos();
    let mix = |a: f64, b: f64| [0, 1, 2].map(|i| a * u[i] + b * v[i]);
    (mix(cs, sn), mix(-sn, cs), w)
}

/// **The volume the rolling section sweeps on the blank's side**, by a
/// midpoint sum: about 1e-3 of it is the sum's own error.
fn rolled_volume(h: &Helix, poly: &[(f64, f64)], side: f64, clip: Option<f64>) -> f64 {
    let (s, c) = h.lead();
    let ds = (TAU * h.r).hypot(P);
    let kappa = c * c / h.r;
    let _ = s;
    let xs = poly.iter().map(|p| p.0);
    let ys = poly.iter().map(|p| p.1);
    let (a, b) = (
        xs.clone().fold(f64::MAX, f64::min),
        xs.fold(f64::MIN, f64::max),
    );
    let (d, e) = (
        ys.clone().fold(f64::MAX, f64::min),
        ys.fold(f64::MIN, f64::max),
    );
    let n = 200;
    let m = (200.0 * h.turns).ceil() as usize;
    let mut total = 0.0;
    for j in 0..m {
        let t = h.turns * (j as f64 + 0.5) / m as f64;
        let (o, (u, v, _), rad) = (h.at(t), rolled(h, t), h.radial(t));
        for i in 0..n {
            let x = a + (b - a) * (i as f64 + 0.5) / n as f64;
            for k in 0..n {
                let y = d + (e - d) * (k as f64 + 0.5) / n as f64;
                let inside = (0..poly.len()).all(|q| {
                    let (p, r) = (poly[q], poly[(q + 1) % poly.len()]);
                    (r.0 - p.0) * (y - p.1) - (r.1 - p.1) * (x - p.0) >= 0.0
                });
                if !inside {
                    continue;
                }
                let p = [0, 1, 2].map(|i| o[i] + x * u[i] + y * v[i]);
                if (p[0].hypot(p[1]) - h.r) * side < 0.0
                    || clip.is_some_and(|l| p[2] < 0.0 || p[2] > l)
                {
                    continue;
                }
                let off = [0, 1, 2].map(|i| p[i] - o[i]);
                total += 1.0 + kappa * dot(off, rad);
            }
        }
    }
    total * (b - a) * (e - d) / (n * n) as f64 * h.turns * ds / m as f64
}

/// **How far the tool's walls stray**: from the true helicoid (the
/// axial section under an exact screw motion), and, for a sweep, from
/// the section carried by the exact rotation-minimizing frame.
fn stray(tool: &Body<f64>, h: &Helix, poly: &[(f64, f64)], how: &str) {
    let (mut screw, mut carried) = (0.0f64, 0.0f64);
    let mut first_turn = 0.0f64;
    for (_, s) in tool.described_surfaces() {
        let Surface::Nurbs(net) = s else { continue };
        let net: &NurbsSurface<f64> = net;
        let surface = s.clone();
        let ((u0, u1), (v0, v1)) = {
            let e = |k: &[f64]| (k[0], k[k.len() - 1]);
            (
                e(net.knot_values_u().values()),
                e(net.knot_values_v().values()),
            )
        };
        let m = (h.turns * 512.0).ceil() as usize;
        for i in 0..=8 {
            for j in 0..=m {
                let at = |a: f64, b: f64, q: usize, n: usize| a + (b - a) * q as f64 / n as f64;
                let p = surface.eval(at(u0, u1, i, 8), at(v0, v1, j, m).min(v1));
                let p = [p.x / mm_unit(), p.y / mm_unit(), p.z / mm_unit()];
                // The axial plane that holds `p`, on the turn nearest.
                let a = (p[1].atan2(p[0]) - h.a0) / TAU;
                let near = h.turns * j as f64 / m as f64;
                let t = a + (near - a).round();
                let q = (p[0].hypot(p[1]) - h.r, p[2] - h.z0 - P * t);
                let d = to_polygon(q, poly);
                screw = screw.max(d);
                if t <= 1.0 {
                    first_turn = first_turn.max(d);
                }
                if how == "sweep" {
                    let mut t = near;
                    for _ in 0..40 {
                        let o = h.at(t);
                        let f = dot([0, 1, 2].map(|i| p[i] - o[i]), h.tangent(t));
                        t += f / (TAU * h.r).hypot(P) * 0.8;
                    }
                    let (o, (u, v, _)) = (h.at(t), rolled(h, t));
                    let off = [0, 1, 2].map(|i| p[i] - o[i]);
                    carried = carried.max(to_polygon((dot(off, u), dot(off, v)), poly));
                }
            }
        }
    }
    println!(
        "STRAY from the true helicoid {screw:.3e} mm (first turn {first_turn:.3e} mm){}",
        if how == "sweep" {
            format!(
                "; from the exact rolling carry {carried:.3e} mm; roll per turn {:.3} deg",
                360.0 * h.lead().0
            )
        } else {
            String::new()
        }
    );
}
