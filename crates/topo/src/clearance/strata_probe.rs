//! Reviewer probe (strata review): every piece `piece_within` reads as
//! within the head's level is checked against a closed-form distance to
//! the face. A segment's greatest distance to a convex face is at an end;
//! an arc's is sampled (a sample under-reads the truth, so a violation
//! found is a violation).

use geom::Curve3;
use geom_core::{Interval, Point3, Real as _, Tol, UnitVec3, Vec3};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

fn ip(p: [f64; 3]) -> Point3<Interval> {
    let i = Interval::from_f64;
    Point3::new(i(p[0]), i(p[1]), i(p[2]))
}

/// A piece: its curve, its span, and f64 samples of its points.
struct Pc {
    c: Curve3<Interval>,
    t: (f64, f64),
    pts: Vec<[f64; 3]>,
    what: &'static str,
}

fn seg(a: [f64; 3], b: [f64; 3], what: &'static str) -> Option<Pc> {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len == 0.0 {
        return None;
    }
    let i = Interval::from_f64;
    let (dir, length) = UnitVec3::chord(Vec3::new(i(d[0]), i(d[1]), i(d[2])));
    let hi = geom_core::spline::SpanLocate::structure_bracket(length)?.0;
    // the span a hair inside the chord, so the samples (its ends) bound it
    Some(Pc {
        c: Curve3::line(ip(a), dir),
        t: (0.0, hi.min(len)),
        pts: vec![a, b],
        what,
    })
}

/// An arc about `c` in the plane with unit normal `n` and in-plane unit
/// `u`, radius `r`, over angles `(t0, t1)`.
fn arc(c: [f64; 3], n: [f64; 3], u: [f64; 3], r: f64, t: (f64, f64), what: &'static str) -> Pc {
    let i = Interval::from_f64;
    let v = [
        n[1] * u[2] - n[2] * u[1],
        n[2] * u[0] - n[0] * u[2],
        n[0] * u[1] - n[1] * u[0],
    ];
    let pts = (0..=4000)
        .map(|k| {
            let s = t.0 + (t.1 - t.0) * (k as f64) / 4000.0;
            let (cs, sn) = (s.cos(), s.sin());
            [0, 1, 2].map(|j| c[j] + r * (cs * u[j] + sn * v[j]))
        })
        .collect();
    Pc {
        c: Curve3::circle(
            ip(c),
            Vec3::new(i(n[0]), i(n[1]), i(n[2])),
            geom_core::Size::fixture(i(r)),
            Vec3::new(i(u[0]), i(u[1]), i(u[2])),
        ),
        t,
        pts,
        what,
    }
}

fn run(
    name: &str,
    body: &crate::Body<f64>,
    face: crate::FaceKey,
    dist: &dyn Fn([f64; 3]) -> f64,
    pieces: Vec<Pc>,
) -> (usize, usize, Vec<String>) {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let level = super::head_level(band);
    let (mut trues, mut n) = (0, 0);
    let mut bad = Vec::new();
    let mut by: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
    for p in pieces {
        n += 1;
        let Ok(got) = super::piece_within_of(body, face, &p.c, p.t, level, band) else {
            continue;
        };
        let e = by.entry(p.what).or_default();
        e.1 += 1;
        if !got {
            continue;
        }
        trues += 1;
        e.0 += 1;
        let worst = p.pts.iter().map(|&q| dist(q)).fold(0.0, f64::max);
        if worst > level * (1.0 + 1e-6) {
            bad.push(format!(
                "{name} {}: read within {level:e} but a point is {worst:e} off ({:?} over {:?})",
                p.what, p.pts[0], p.t
            ));
        }
    }
    println!("PROBE {name}: {trues} within of {n}; by family (within, read) {by:?}; {} violations", bad.len());
    (trues, n, bad)
}

fn level() -> f64 {
    super::head_level(geom_core::Band::linear(Tol::witness()).unwrap())
}

fn cube_top() -> (crate::Body<f64>, crate::FaceKey) {
    let tol = Tol::witness();
    let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
    crate::test_support_fixtures::describe_as_intersections(&mut body, tol);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    (body, top)
}

/// **Probe: no piece near the unit cube's top face is read within the
/// level where a point of it is farther.**
#[test]
fn probe_cube_top_strata_are_sound() {
    let (body, top) = cube_top();
    let l = level();
    let dist = |p: [f64; 3]| {
        let dx = (-p[0]).max(p[0] - 1.0).max(0.0);
        let dy = (-p[1]).max(p[1] - 1.0).max(0.0);
        let dz = p[2] - 1.0;
        (dx * dx + dy * dy + dz * dz).sqrt()
    };
    let mut g = Lcg(0x5eed_0001);
    let mut ps = Vec::new();
    for _ in 0..600 {
        // beside the edge y = 0, ends anywhere along it and past it
        let (x0, x1) = (g.range(-0.2, 1.2), g.range(-0.2, 1.2));
        let a = [x0, g.range(-1.5 * l, 0.5 * l), 1.0 + g.range(-l, l)];
        let b = [x1, g.range(-1.5 * l, 0.5 * l), 1.0 + g.range(-l, l)];
        ps.extend(seg(a, b, "edge segment"));
        // short pieces about the corner (1, 1)
        let c = |g: &mut Lcg| [1.0 + g.range(-2.0 * l, 2.0 * l), 1.0 + g.range(-2.0 * l, 2.0 * l), 1.0 + g.range(-l, l)];
        let (a, b) = (c(&mut g), c(&mut g));
        ps.extend(seg(a, b, "corner segment"));
        // over the face, crossing out over an edge
        let a = [g.range(0.0, 1.0), g.range(0.0, 1.0), 1.0 + g.range(-1.2 * l, 1.2 * l)];
        let b = [g.range(-0.5, 1.5), g.range(-0.5, 1.5), 1.0 + g.range(-1.2 * l, 1.2 * l)];
        ps.extend(seg(a, b, "surface segment"));
        // a flat arc sagging over the face, crossing out past an edge
        let hl = 10f64.powf(g.range(-5.0, -2.0));
        let r = hl * hl / (2.0 * l * g.range(0.2, 2.0));
        let half = hl / r;
        let cx = g.range(-0.3, 1.3);
        let sag = g.range(-1.2 * l, 1.2 * l);
        let ps0 = arc(
            [cx, -0.0 + g.range(-0.5 * l, 0.5 * l), 1.0 + sag + r],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, -1.0],
            r,
            (-half, half),
            "vertical arc beside an edge",
        );
        ps.push(ps0);
        // an arc in the top's plane bowing about the edge y = 0
        let hl = 10f64.powf(g.range(-5.0, -2.0));
        let r = hl * hl / (2.0 * l * g.range(0.2, 2.0));
        let half = hl / r;
        ps.push(arc(
            [g.range(0.0, 1.0), -r + g.range(-1.5 * l, 1.5 * l), 1.0 + g.range(-0.5 * l, 0.5 * l)],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0],
            r,
            (-half, half),
            "flat arc about an edge",
        ));
    }
    let (trues, _, bad) = run("cube top", &body, top, &dist, ps);
    assert!(trues > 100, "the probe reads too few pieces within: {trues}");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **Probe: no piece near a sphere cap's rim (the cap, then the rim's
/// disc) is read within the level where a point of it is farther.** The
/// rim is two half circles at `z = −0.6`, radius `0.8`.
#[test]
fn probe_sphere_cap_and_disc_strata_are_sound() {
    let z = -0.6;
    let r = 0.8;
    let (body, cap) = crate::test_support_fixtures::sphere_cap(z, Tol::witness());
    let disc = body
        .faces()
        .map(|(k, _)| k)
        .find(|&f| f != cap)
        .expect("the rim's disc");
    let l = level();
    let to_disc = |p: [f64; 3]| {
        let rho = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let dr = (rho - r).max(0.0);
        (dr * dr + (p[2] - z).powi(2)).sqrt()
    };
    let to_cap = |p: [f64; 3]| {
        let m = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        if p[2] / m <= z {
            (m - 1.0).abs()
        } else {
            let rho = (p[0] * p[0] + p[1] * p[1]).sqrt();
            ((rho - r).powi(2) + (p[2] - z).powi(2)).sqrt()
        }
    };
    let mut g = Lcg(0x5eed_0002);
    let mut pieces = |toward: f64| {
        let mut ps = Vec::new();
        for _ in 0..500 {
            // concentric arcs about the rim, over any span (across its vertices)
            let t0 = g.range(-0.5, 3.5);
            let t1 = t0 + g.range(1e-6, 1.0);
            let dr = g.range(-1.5 * l, 1.5 * l) + toward * l;
            ps.push(arc(
                [0.0, 0.0, z + g.range(-l, l)],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                r + dr,
                (t0, t1),
                "concentric arc",
            ));
            // tilted arcs through the rim
            let tilt = g.range(-1e-8, 1e-8);
            let nz = (1.0 - tilt * tilt).sqrt();
            ps.push(arc(
                [0.0, 0.0, z + g.range(-0.5 * l, 0.5 * l)],
                [tilt, 0.0, nz],
                [nz, 0.0, -tilt],
                r + g.range(-l, l),
                (g.range(-0.2, 0.2), g.range(0.3, 0.4)),
                "tilted arc",
            ));
            // chords and tangents of the rim, near the vertices at 0 and π
            let a = if g.next() < 0.5 { g.range(-1e-3, 1e-3) } else { core::f64::consts::PI + g.range(-1e-3, 1e-3) };
            let w = g.range(1e-6, 1e-3);
            let rr = r + g.range(-l, l) + toward * l;
            let at = |s: f64, h: f64| [rr * s.cos(), rr * s.sin(), z + h];
            let (h0, h1) = (g.range(-l, l), g.range(-l, l));
            ps.extend(seg(at(a - w, h0), at(a + w, h1), "chord"));
            let p = at(a, h0);
            let (tx, ty) = (-a.sin() * w, a.cos() * w);
            ps.extend(seg(
                [p[0] - tx, p[1] - ty, p[2]],
                [p[0] + tx, p[1] + ty, z + h1],
                "tangent",
            ));
            // points about a vertex
            let q = |g: &mut Lcg| [r + g.range(-2.0 * l, 2.0 * l), g.range(-2.0 * l, 2.0 * l), z + g.range(-2.0 * l, 2.0 * l)];
            let (qa, qb) = (q(&mut g), q(&mut g));
            ps.extend(seg(qa, qb, "about a vertex"));
        }
        ps
    };
    let (td, _, bd) = run("disc", &body, disc, &to_disc, pieces(0.0));
    let (tc, _, bc) = run("sphere cap", &body, cap, &to_cap, pieces(0.0));
    assert!(td > 100 && tc > 40, "too few within: {td} {tc}");
    let bad: Vec<_> = bd.into_iter().chain(bc).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
