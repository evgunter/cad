//! **The ring composite's bracket encloses the model's root**, held
//! against the root found in exact rational arithmetic: the carrier's
//! point at a dyadic parameter and the surface's residual there, each
//! computed exactly from the `f64` data the model holds.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Interval, Point3, Vec3};

use crate::curve_pair::Span;
use crate::exact_q::Q;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v * (1.0 / v.norm())
}

/// A Bézier carrier of `degree` that is the straight segment from `a`
/// to `b`, its parameter `t ∈ [0, 1]` linear along it.
fn segment(degree: usize, a: Point3<f64>, b: Point3<f64>) -> NurbsCurve3<f64> {
    let mut k = vec![0.0; degree + 1];
    k.extend(vec![1.0; degree + 1]);
    let kv = KnotVector::clamped(k, degree).unwrap();
    #[allow(clippy::cast_precision_loss)]
    let control = (0..=degree)
        .map(|i| a + (b - a) * (i as f64 / degree as f64))
        .collect();
    NurbsCurve3::new(kv, control, vec![1.0; degree + 1]).unwrap()
}

fn sign(q: &Q) -> i8 {
    let zero = Q::of(0.0);
    match (q.le(&zero), zero.le(q)) {
        (true, true) => 0,
        (true, false) => -1,
        _ => 1,
    }
}

/// The carrier's point at `t`, exactly: de Casteljau on the homogeneous
/// net of a single Bézier piece over `[0, 1]`.
fn point(net: &NurbsCurve3<f64>, t: f64) -> [Q; 3] {
    let t = Q::of(t);
    let one_minus = Q::of(1.0).sub(&t);
    let mut rows: Vec<[Q; 4]> = net
        .control()
        .iter()
        .zip(net.weights())
        .map(|(p, &w)| {
            let w = Q::of(w);
            [
                Q::of(p.x).mul(&w),
                Q::of(p.y).mul(&w),
                Q::of(p.z).mul(&w),
                w,
            ]
        })
        .collect();
    while rows.len() > 1 {
        rows = rows
            .windows(2)
            .map(|pair| {
                core::array::from_fn(|c| pair[0][c].mul(&one_minus).add(&pair[1][c].mul(&t)))
            })
            .collect();
    }
    let [x, y, z, w] = rows.pop().unwrap();
    [x.div(&w), y.div(&w), z.div(&w)]
}

fn dot(a: &[Q; 3], b: &[Q; 3]) -> Q {
    a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]))
}

fn exact(v: Vec3<f64>) -> [Q; 3] {
    [Q::of(v.x), Q::of(v.y), Q::of(v.z)]
}

/// **The sign of the surface's residual at the carrier's point at `t`**,
/// exactly, as `crate::implicit_residual` writes it on the model's data:
/// its frame's origin and axis as stored, its radii as stored.
fn exact_side(net: &NurbsCurve3<f64>, surface: &Surface<f64>, t: f64) -> i8 {
    let p = point(net, t);
    let axial = |origin: Point3<f64>, axis: Vec3<f64>| {
        let o = exact(origin - Point3::origin());
        let q: [Q; 3] = core::array::from_fn(|k| p[k].sub(&o[k]));
        let a = exact(axis);
        let h = dot(&q, &a);
        let w: [Q; 3] = core::array::from_fn(|k| q[k].sub(&a[k].mul(&h)));
        (h, dot(&w, &w))
    };
    match surface {
        Surface::Plane { frame } => sign(&axial(frame.origin(), frame.axis()).0),
        Surface::Cylinder { frame, radius, .. } => {
            let (_, rho2) = axial(frame.origin(), frame.axis());
            let r = Q::of(radius.get());
            sign(&rho2.sub(&r.mul(&r)))
        }
        Surface::Torus { frame, .. } => {
            let (major, minor) = surface.revolved_radii();
            let (h, rho2) = axial(frame.origin(), frame.axis());
            let (big, small) = (Q::of(major), Q::of(minor));
            // `(ρ − R)² + h² − r² = S − 2Rρ`, `S = ρ² + h² + R² − r²`:
            // negative where `S ≤ 0`, else the sign of `S² − 4R²ρ²`.
            let s = rho2
                .add(&h.mul(&h))
                .add(&big.mul(&big))
                .sub(&small.mul(&small));
            if sign(&s) <= 0 {
                -1
            } else {
                let four_r2 = Q::of(4.0).mul(&big).mul(&big);
                sign(&s.mul(&s).sub(&four_r2.mul(&rho2)))
            }
        }
        _ => panic!("no exact residual written for this surface"),
    }
}

/// The exact root's bracket: two adjacent `f64` parameters across which
/// the exact residual changes sign, or one where it is zero.
fn exact_root(net: &NurbsCurve3<f64>, surface: &Surface<f64>) -> (f64, f64) {
    let side = |t: f64| exact_side(net, surface, t);
    let (mut lo, mut hi) = (0.0, 1.0);
    let left = side(lo);
    assert!(
        left != 0 && side(hi) == -left,
        "one sign change on the span"
    );
    loop {
        let c = 0.5 * (lo + hi);
        if !(lo < c && c < hi) {
            return (lo, hi);
        }
        match side(c) {
            0 => return (c, c),
            s if s == left => lo = c,
            _ => hi = c,
        }
    }
}

/// The fixtures: a label, the surface, the carrier, its length.
fn fixtures() -> Vec<(String, Surface<f64>, NurbsCurve3<f64>, f64)> {
    let mut out = Vec::new();
    for sin in [1e-2, 1e-3, 0.7] {
        let t_star = 0.3;
        let d = Vec3::new((1.0f64 - sin * sin).sqrt(), 0.0, sin);
        let net = segment(
            3,
            Point3::origin() - d * t_star,
            Point3::origin() + d * (1.0 - t_star),
        );
        let ground = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        out.push((format!("plane sin={sin}"), ground, net, 1.0));
    }
    for (major, minor, sin) in [
        (100.0, 0.1, 1e-3),
        (100.0, 0.1, 1e-2),
        (100.0, 0.01, 1e-2),
        (10.0, 0.01, 1e-2),
        (2.0, 0.5, 1e-2),
        (2.0, 0.5, 0.7),
    ] {
        let n = unit(Vec3::new(0.3, 0.5, 0.81));
        let e1 = unit(n.cross(Vec3::unit_z()));
        let e2 = n.cross(e1);
        let q = Point3::new(0.1, 0.2, 0.3);
        let ring = Surface::Torus {
            frame: geom::Frame::new(q - e1 * (major + minor), n, e1),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        };
        let d = unit(e2 * (1.0f64 - sin * sin).sqrt() + e1 * sin);
        let len = 0.5 * (major + minor) * sin.min(0.1);
        let net = segment(3, q - d * (0.37 * len), q + d * (0.63 * len));
        out.push((format!("torus {major}x{minor} sin={sin}"), ring, net, len));
    }
    for sin in [1e-2, 1e-3] {
        let radius = 1000.0;
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(-radius, 0.0, 0.0),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let d = unit(Vec3::new(sin, (1.0f64 - sin * sin).sqrt(), 0.0));
        let len = 0.5 * radius * sin;
        let net = segment(
            3,
            Point3::origin() - d * (0.37 * len),
            Point3::origin() + d * (0.63 * len),
        );
        out.push((format!("cylinder 1km sin={sin}"), wall, net, len));
    }
    out
}

/// The bracket the walk closed each crossing on, as the door is handed
/// it, at the scalar of `surface`.
fn brackets<T: crate::ScalarLanes>(
    label: &str,
    net: &NurbsCurve3<T>,
    surface: &Surface<T>,
) -> Vec<(T, T)> {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let span = Span::new(&carrier, (T::zero(), T::one()));
    let walked = super::method(&span, surface, band());
    assert!(
        walked.windows.is_empty(),
        "{label}: no window: {:?}",
        walked.windows
    );
    walked
        .held
        .iter()
        .map(|held| match held {
            crate::curve_face::Held::Composite(bracket) => {
                assert!(bracket.crosses(), "a crossing's bracket");
                bracket.ends()
            }
            _ => panic!("the composite's own bracket"),
        })
        .collect()
}

/// **The bracket a crossing is admitted inside encloses the model's
/// root.** On planes, rings thin and far, and a cylinder a kilometre
/// across, at sines from `10⁻³` to `0.7`, the walk closes one crossing.
///
/// - At `Interval`, on the model's own data as point intervals, the exact
///   residual at the bracket's two ends has opposite signs (or is zero at
///   one): the bracket holds the exact root. It is under two zero bands
///   long on every fixture.
/// - At `f64`, whose arithmetic is real numbers by DESIGN
///   `[simple.conditioned]`, the bracket is two adjacent scalars about
///   the residual's `f64` sign change (or one where it reads zero), and the exact root lies within a
///   tenth of a zero band of it: the residual's own rounding, which no
///   `f64` reading charges.
///
/// The door admits the walk's candidate, inside the bracket, with the
/// bracket's length as its reach.
#[test]
fn a_crossings_bracket_encloses_the_models_root() {
    for (label, surface, net, len) in fixtures() {
        let (elo, ehi) = exact_root(&net, &surface);
        // Metres along the carrier per unit of its parameter.
        let band_t = ZERO / len;

        let point = |x: f64| Interval::from_bounds(x, x);
        let fat_net = net.map_scalar(point);
        let fat_surface = surface.map_scalar(geom_core::lift::Stated(&point));
        let [(lo, hi)] = brackets(&label, &fat_net, &fat_surface)[..] else {
            panic!("{label}: one crossing at Interval");
        };
        let (lo, hi) = (lo.lo(), hi.hi());
        let side = |t: f64| exact_side(&net, &surface, t);
        assert!(
            lo <= hi && side(lo) * side(hi) <= 0,
            "{label}: at Interval the bracket ({lo:e}, {hi:e}) holds the exact root, \
             between ({elo:e}, {ehi:e}): signs ({}, {})",
            side(lo),
            side(hi)
        );
        assert!(
            (hi - lo) * len < 2.0 * ZERO,
            "{label}: at Interval the bracket is {} zero bands long",
            (hi - lo) * len / ZERO
        );
        let [(lo, hi)] = brackets(&label, &net, &surface)[..] else {
            panic!("{label}: one crossing at f64");
        };
        assert!(
            hi == lo || hi == lo.next_up(),
            "{label}: at f64 the bracket is adjacent, or a zero: ({lo:e}, {hi:e})"
        );
        let miss = if hi < elo {
            elo - hi
        } else if lo > ehi {
            lo - ehi
        } else {
            0.0
        };
        assert!(
            miss < 0.1 * band_t,
            "{label}: at f64 the exact root lies {} zero bands outside the bracket",
            miss / band_t
        );

        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
        let span = Span::new(&carrier, (0.0, 1.0));
        let found = crate::curve_face::cross(&span, &surface, band()).unwrap();
        let [meeting] = &found.meetings[..] else {
            panic!("{label}: one meeting");
        };
        let (t, _, candidates) = meeting
            .place
            .stored(&span, &surface, band())
            .unwrap()
            .into_parts();
        assert!(
            lo <= t && t <= hi,
            "{label}: the stored crossing {t:e} is inside the bracket"
        );
        let crate::curve_face::Candidates::Within(reach) = candidates else {
            panic!("{label}: a searched crossing states its reach");
        };
        assert!(
            reach.along() >= 0.0 && reach.along() < 1e-6 * ZERO,
            "{label}: the reach is the bracket's length: {:e}",
            reach.along()
        );
    }
}
