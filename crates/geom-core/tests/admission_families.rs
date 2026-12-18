//! **The admission floor's families**: each family of posed readings,
//! read by one generic formula at `f64` and at `Interval` on inputs a
//! diagonal apart, holds the `f64` value within the admission floor of
//! both ends of the enclosure (the geom-core README, "Float rounding").
//!
//! A family is the shape of a decision's chain, step for step as its
//! site spells it: a difference of world coordinates, its projection on
//! a stored unit direction, a norm, and a last comparison against a
//! stored length. The enclosure holds the exact value, so a value within
//! the floor of both its ends stands within the floor of the exact one.
//! Stored unit directions and pure numbers are read as their bits, as
//! the sites read them.
//!
//! The draws put the two points at opposite corners of the session box,
//! each inset by no more than its geometry needs to lie inside it, so
//! every reading carries the diagonal as its longest length.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-core/src/tolerance.rs",
    "crates/geom-core/src/interval.rs"
];

use geom_core::tolerance::{ADMISSION_FLOOR, SESSION_BOX_DIAGONAL, SESSION_BOX_EXTENT};
use geom_core::{Bounds, Interval, Real, UNIT_ROUNDOFF};
use test_utils::fuzz::{self, Rng};

type V<T> = [T; 3];

fn sub<T: Real>(a: V<T>, b: V<T>) -> V<T> {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot<T: Real>(a: V<T>, b: V<T>) -> T {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn along<T: Real>(a: V<T>, s: T) -> V<T> {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn norm<T: Real>(a: V<T>) -> T {
    dot(a, a).sqrt()
}

fn hypot<T: Real>(x: T, y: T) -> T {
    (x * x + y * y).sqrt()
}

/// One draw: two points at opposite corners, two stored unit
/// directions, three stored lengths and a stored angle's cosine and sine.
#[derive(Clone, Copy, Debug)]
struct Draw {
    p: V<f64>,
    q: V<f64>,
    a: V<f64>,
    b: V<f64>,
    lengths: [f64; 3],
    cs: (f64, f64),
}

/// A draw's inputs at the scalar `T`, each stored number read exact.
struct At<T> {
    p: V<T>,
    q: V<T>,
    a: V<T>,
    b: V<T>,
    l: [T; 3],
    c: T,
    s: T,
}

impl Draw {
    fn at<T: Real>(&self) -> At<T> {
        let v = |x: V<f64>| x.map(T::from_f64);
        At {
            p: v(self.p),
            q: v(self.q),
            a: v(self.a),
            b: v(self.b),
            l: self.lengths.map(T::from_f64),
            c: T::from_f64(self.cs.0),
            s: T::from_f64(self.cs.1),
        }
    }
}

/// A unit direction as a site stores it: normalized at `f64`, its bits
/// then read as exact.
fn unit(rng: &mut Rng) -> V<f64> {
    loop {
        let v = [
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        ];
        let n = norm(v);
        if n > 0.1 {
            return v.map(|x| x / n);
        }
    }
}

/// Two points a diagonal apart: a corner of the box and the corner
/// opposite, each pulled in by `inset` along every axis.
fn corners(rng: &mut Rng, inset: f64) -> (V<f64>, V<f64>) {
    let e = SESSION_BOX_EXTENT - inset;
    let mut sign = || if rng.below(2) == 0 { -1.0 } else { 1.0 };
    let s = [sign(), sign(), sign()];
    let jitter = |rng: &mut Rng| rng.range(0.0, 1.0);
    let p = [
        s[0] * (e - jitter(rng)),
        s[1] * (e - jitter(rng)),
        s[2] * (e - jitter(rng)),
    ];
    let q = [
        -s[0] * (e - jitter(rng)),
        -s[1] * (e - jitter(rng)),
        -s[2] * (e - jitter(rng)),
    ];
    (p, q)
}

fn draw(rng: &mut Rng, lengths: [f64; 3]) -> Draw {
    let inset = lengths.iter().sum::<f64>() + 1.0;
    let (p, q) = corners(rng, inset);
    let phi = rng.range(0.0, core::f64::consts::TAU);
    Draw {
        p,
        q,
        a: unit(rng),
        b: unit(rng),
        lengths,
        cs: (phi.cos(), phi.sin()),
    }
}

/// **How far a reading's `f64` value stands from the farther end of its
/// enclosure**, in unit roundoffs of the session box's diagonal: the
/// figure the floor holds to its budget.
fn spread(value: f64, enclosure: Interval) -> f64 {
    let far = (value - enclosure.lo())
        .abs()
        .max((value - enclosure.hi()).abs());
    far / (UNIT_ROUNDOFF * SESSION_BOX_DIAGONAL)
}

/// The budget in `u·D`: the admission floor.
fn budget() -> f64 {
    ADMISSION_FLOOR / (UNIT_ROUNDOFF * SESSION_BOX_DIAGONAL)
}

/// **A family's sweep**: `reads` at `f64` and at `Interval` on each
/// draw, every value within the floor of both ends of its enclosure.
/// Returns the worst spread read, in `u·D`.
fn family(
    label: &str,
    lengths: impl Fn(&mut Rng) -> [f64; 3],
    reads: impl Fn(&Draw) -> (Vec<f64>, Vec<Interval>),
) -> f64 {
    let mut rng = fuzz::start(label);
    let mut worst = 0.0_f64;
    for i in 0..fuzz::scaled(4_000) {
        let l = lengths(&mut rng);
        let d = draw(&mut rng, l);
        let (values, enclosures) = reads(&d);
        for (k, (v, e)) in values.iter().zip(&enclosures).enumerate() {
            assert!(
                v.is_finite() && e.lo().is_finite() && e.hi().is_finite(),
                "{label} draw {i} reading {k}: not finite ({v:e}, {e:?}) on {d:?}; {}",
                fuzz::replay()
            );
            let s = spread(*v, *e);
            assert!(
                s <= budget(),
                "{label} draw {i} reading {k}: the f64 value {v:e} stands {s:.2} u·D from its \
                 enclosure [{:e}, {:e}], past the floor's {:.0} u·D, on {d:?}; {}",
                e.lo(),
                e.hi(),
                budget(),
                fuzz::replay()
            );
            worst = worst.max(s);
        }
    }
    println!("[family] {label}: worst {worst:.2} u·D of {:.0}", budget());
    worst
}

/// Read one generic reading at both scalars.
macro_rules! both {
    ($d:expr, $f:ident) => {{
        let d = $d;
        ($f::<f64>(&d.at()), $f::<Interval>(&d.at()))
    }};
}

fn one(lo: f64, hi: f64) -> impl Fn(&mut Rng) -> f64 {
    move |rng: &mut Rng| rng.log_uniform(lo, hi)
}

// ---------------------------------------------------------------------
// The families.
// ---------------------------------------------------------------------

/// **A sphere's centre against a torus's core circle**
/// (`pair_section::torus::sphere_gap`, `st_critical_gap`): `q` the
/// centre less the torus's, `h` its height on the axis, `ρ` its
/// distance off it, and the gap the least of the meridian distances'
/// stands from the levels `r + r_s` and `|r − r_s|`. Torus at `p`
/// (axis `a`, radii `l0 > l1`), sphere at `q` (radius `l2`).
fn sphere_torus_gap<T: Real>(x: &At<T>) -> Vec<T> {
    let q = sub(x.q, x.p);
    let h = dot(q, x.a);
    let rho = norm(sub(q, along(x.a, h)));
    let (big, small, radius) = (x.l[0], x.l[1], x.l[2]);
    let levels = [small + radius, (small - radius).abs()];
    let of = |d: T| (d - levels[0]).abs().min((d - levels[1]).abs());
    let near = of(hypot(rho - big, h));
    let far = of(hypot(rho + big, h));
    vec![near.min(far), near, far]
}

/// **Two ruled cylinders' discriminant and its slope**
/// (`pair_section::ruling::RuledCylinders::discriminant`,
/// `discriminant_slope`): the axes' origins' difference read along their
/// common normal `n̂` (`a`), the second cylinder's ruling's offset
/// `x = ρ cos φ − gap`, and `r − |x|` and `x · sin φ`. Origins at `p`
/// and `q`, radii `ρ = l0`, `r = l1`.
fn ruled_cylinders<T: Real>(x: &At<T>) -> Vec<T> {
    let gap = dot(sub(x.q, x.p), x.a);
    let off = x.l[0] * x.c - gap;
    vec![x.l[1] - off.abs(), off * x.s]
}

/// **A sphere against a cone** (`pair_section::cones::against_sphere`:
/// `kc_sphere_on_axis`, `kc_apex_on_partner`, `kc_sphere_tangency`,
/// `kc_sphere_between_nappes`): `w` the centre less the apex, `h` its
/// height on the axis, `ρ` its distance off it, and the stand-off of a
/// generator `g = ρ cos α ∓ h sin α`, read as `|g| − R`. Apex at `p`
/// (axis `a`, half-angle `(c, s)` folded to the first quadrant), sphere
/// at `q` (radius `l0`).
fn cone_sphere<T: Real>(x: &At<T>) -> Vec<T> {
    let w = sub(x.q, x.p);
    let h = dot(w, x.a);
    let rho = norm(sub(w, along(x.a, h)));
    let (c, s) = (x.c.abs(), x.s.abs());
    let plus = rho * c + h * s;
    let minus = rho * c - h * s;
    vec![rho, plus.abs() - x.l[0], minus.abs() - x.l[0]]
}

/// **A cone's apex against a torus** (`pair_section::cone_torus::
/// apex_on_torus`, `kt_apex_on_torus`): `q` the apex less the torus's
/// centre, its square part `s` off the axis and height `h` on it, and
/// `‖(s − R, h)‖ − r`. Torus at `p` (axis `a`, radii `l0 > l1`), apex
/// at `q`.
fn cone_apex_torus<T: Real>(x: &At<T>) -> Vec<T> {
    let q = sub(x.q, x.p);
    let h = dot(q, x.a);
    let s = norm(sub(q, along(x.a, h)));
    vec![hypot(s - x.l[0], h) - x.l[1]]
}

/// **A coaxial sphere against a torus's tube**
/// (`pair_section::torus`'s `st_coaxial_tube`): `q` the sphere's centre
/// less the torus's, its height `h` on the shared axis, the core's
/// distance `d = ‖(R, h)‖`, and `min(d + r − R_s, R_s − |d − r|)`. Torus
/// at `p` (axis `a`, radii `l0 > l1`), sphere at `q` (radius `l2`).
fn coaxial_tube<T: Real>(x: &At<T>) -> Vec<T> {
    let h = dot(sub(x.q, x.p), x.a);
    let d = hypot(x.l[0], h);
    let (small, radius) = (x.l[1], x.l[2]);
    vec![(d + small - radius).min(radius - (d - small).abs())]
}

/// **A circle's meridian pose against a torus**
/// (`curve_face::circle_torus::meridian`, `curve_face_pose_meridian`):
/// `w` the circle's centre less the torus's, `h₀` its height on the
/// axis, its offset off it, `√(h₀² + (offset − R)²)` and the tilt's
/// share `tilt · r`. Torus at `p` (axis `a`, radius `l0`), circle at `q`
/// (radius `l1`), tilt `|sin φ|`.
fn circle_torus_meridian<T: Real>(x: &At<T>) -> Vec<T> {
    let w = sub(x.q, x.p);
    let h0 = dot(w, x.a);
    let offset = norm(sub(w, along(x.a, h0)));
    vec![hypot(h0, offset - x.l[0]) + x.s.abs() * x.l[1]]
}

/// **A sketch segment clear of a circle**
/// (`profile::seg::segment_clear_of_circle`, `circle_foot_past_segment`):
/// the segment from `a` to `b` in the plane, its direction `û` formed
/// from them, the circle's centre's foot `tc = (c − a)·û` and `L − tc`.
/// The sketch's corners: `a` at `p`, `b` at `q`, both at `z = 0`, and
/// the centre `c` along the second direction from `a`.
fn segment_circle<T: Real>(x: &At<T>) -> Vec<T> {
    let flat = |v: V<T>| [v[0], v[1], T::zero()];
    let (a, b) = (flat(x.p), flat(x.q));
    let c = flat([
        x.p[0] - x.b[0].abs() * x.l[0],
        x.p[1] - x.b[1].abs() * x.l[0],
        T::zero(),
    ]);
    let ab = sub(b, a);
    let len = norm(ab);
    let u = along(ab, T::one() / len);
    let tc = dot(sub(c, a), u);
    vec![tc, len - tc]
}

/// **A point's incidence on a plane** (`topo::solid_contain::
/// reach_margin`): `d` the point less the plane's origin, read against
/// the plane's normal `n` as `|d·n| / |n|`. Plane at `p`, normal `b`
/// scaled by `l0` (no unit), point at `q`.
fn plane_incidence<T: Real>(x: &At<T>) -> Vec<T> {
    let n = along(x.b, x.l[0]);
    let d = sub(x.q, x.p);
    vec![dot(d, n).abs() / norm(n)]
}

// ---------------------------------------------------------------------
// The rows.
// ---------------------------------------------------------------------

fn ring(rng: &mut Rng) -> [f64; 3] {
    let big = rng.log_uniform(1e-2, 2e2);
    let small = big * rng.range(0.05, 0.95);
    [big, small, rng.log_uniform(1e-3, 2e2)]
}

/// **The ten sites' families hold the floor at the diagonal.** One sweep
/// per family; each prints its worst reading in `u·D`.
#[test]
fn every_family_holds_its_reading_within_the_floor_at_the_diagonal() {
    let tilt = one(1e-3, 2e2);
    family("sphere_torus_gap", ring, |d| both!(d, sphere_torus_gap));
    family(
        "ruled_cylinders",
        |rng| [tilt(rng), tilt(rng), 0.0],
        |d| both!(d, ruled_cylinders),
    );
    family(
        "cone_sphere",
        |rng| [tilt(rng), 0.0, 0.0],
        |d| both!(d, cone_sphere),
    );
    family("cone_apex_torus", ring, |d| both!(d, cone_apex_torus));
    family("coaxial_tube", ring, |d| both!(d, coaxial_tube));
    family(
        "circle_torus_meridian",
        |rng| [tilt(rng), tilt(rng), 0.0],
        |d| both!(d, circle_torus_meridian),
    );
    family(
        "segment_circle",
        |rng| [tilt(rng), 0.0, 0.0],
        |d| both!(d, segment_circle),
    );
    family(
        "plane_incidence",
        |rng| [rng.log_uniform(1e-3, 1e3), 0.0, 0.0],
        |d| both!(d, plane_incidence),
    );
}
