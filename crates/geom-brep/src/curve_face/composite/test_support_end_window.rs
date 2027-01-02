//! **Fixtures and the exact oracle for a span end's refusals**, shared by
//! `geom-brep`'s `end_window_rows` and `topo`'s
//! `splitting::classify` `end_window_rows` (test builds, and `topo`'s
//! through `test-support`): straight cubics through a surface at a sine,
//! float steps about a parameter, and the surface's residual at the
//! carrier's point in exact rational arithmetic on the model's `f64`
//! data, its sign change closed on adjacent `f64`s.

#![allow(
    clippy::panic,
    clippy::expect_used,
    reason = "fixtures and an oracle for rows: a fixture that does not form is the row's fault"
)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol, Vec3};

use crate::exact_q::Q;

/// The plane `z = 0`.
#[must_use]
pub fn ground() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// A polynomial Bézier over `[0, 1]`.
///
/// # Panics
///
/// On a net that does not form.
#[must_use]
pub fn bezier(net: Vec<Point3<f64>>) -> NurbsCurve3<f64> {
    let weights = vec![1.0; net.len()];
    rational(net, weights)
}

/// [`bezier`] with `weights`.
///
/// # Panics
///
/// On a net that does not form.
#[must_use]
pub fn rational(net: Vec<Point3<f64>>, weights: Vec<f64>) -> NurbsCurve3<f64> {
    let p = net.len() - 1;
    let mut knots = vec![0.0; p + 1];
    knots.extend(vec![1.0; p + 1]);
    let knots = KnotVector::clamped(knots, p).expect("a clamped knot vector");
    NurbsCurve3::new(knots, net, weights).expect("a net")
}

/// **The height `h(t) = a((t - m)^p - (r0 - m)^p)`**, zero at `r0` and
/// `off` at `t0`, as the Bézier of the points `at` places a parameter and
/// a height: it flattens toward `m`.
///
/// # Panics
///
/// On a net that does not form.
#[must_use]
pub fn power(
    p: i32,
    (m, r0): (f64, f64),
    (t0, off): (f64, f64),
    at: impl Fn(f64, f64) -> Point3<f64>,
) -> NurbsCurve3<f64> {
    let a = off / ((t0 - m).powi(p) - (r0 - m).powi(p));
    let net = (0..=p).map(|i| {
        let blossom = (-m).powi(p - i) * (1.0 - m).powi(i);
        at(
            f64::from(i) / f64::from(p),
            a * (blossom - (r0 - m).powi(p)),
        )
    });
    bezier(net.collect())
}

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v * (1.0 / v.norm())
}

/// The carrier's origin near the world's: the point `straight`'s
/// carriers are built through.
pub const NEAR: Point3<f64> = Point3::new(0.13, -0.27, 0.41);

/// The same, far from the world's origin inside the session box.
pub const FAR: Point3<f64> = Point3::new(613.0, -527.0, 441.0);

/// **A straight Bézier of `degree`, `len` long, through `q` at the share
/// `t_star`, and a surface of `kind` through `q` meeting it at the sine
/// `sin`**: `size` is a radius, or a ring's major and minor radii.
///
/// # Panics
///
/// On an unknown `kind` or a net that does not form.
#[must_use]
pub fn straight(
    (kind, size): (&str, (f64, f64)),
    sin: f64,
    (degree, len, t_star): (u32, f64, f64),
    (q, tol): (Point3<f64>, Tol),
) -> (NurbsCurve3<f64>, Surface<f64>) {
    let d = unit(Vec3::new(0.61, 0.33, -0.2));
    let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
    let n = unit(d * sin + side * (1.0f64 - sin.powi(2)).sqrt());
    let across = unit(n.cross(if n.z.abs() < 0.9 {
        Vec3::unit_z()
    } else {
        Vec3::unit_x()
    }));
    let surface = match kind {
        "plane" => Surface::Plane {
            frame: geom::Frame::new(q, n, across),
        },
        "cylinder" => Surface::Cylinder {
            frame: geom::Frame::new(q - n * size.0, across, n),
            radius: geom::Radius::fixture(size.0, tol),
        },
        "sphere" => Surface::Sphere {
            frame: geom::Frame::new(q - n * size.0, across, n),
            radius: geom::Radius::fixture(size.0, tol),
        },
        "torus" => Surface::Torus {
            frame: geom::Frame::new(q - n * (size.0 + size.1), across, n),
            ring: geom::RingTorus::fixture(size.0, size.1, tol),
        },
        _ => panic!("no surface of kind {kind}"),
    };
    let (a, b) = (q - d * (t_star * len), q + d * ((1.0 - t_star) * len));
    let control = (0..=degree)
        .map(|i| a + (b - a) * (f64::from(i) / f64::from(degree)))
        .collect();
    let p = degree as usize;
    let mut knots = vec![0.0; p + 1];
    knots.extend(vec![1.0; p + 1]);
    let net = NurbsCurve3::new(
        KnotVector::clamped(knots, p).expect("a clamped Bézier knot vector"),
        control,
        vec![1.0; p + 1],
    )
    .expect("a straight Bézier net");
    (net, surface)
}

/// **Review r1's `ulp-start torus` carrier**: a straight cubic `0.05`
/// long crossing a ring of 100 × 0.1 at the sine `10⁻²` at `t = 0.37`.
#[must_use]
pub fn thin_ring(tol: Tol) -> (NurbsCurve3<f64>, Surface<f64>) {
    straight(
        ("torus", (100.0, 0.1)),
        1e-2,
        (3, THIN_RING_LEN, 0.37),
        (NEAR, tol),
    )
}

/// [`thin_ring`]'s length.
pub const THIN_RING_LEN: f64 = 0.05;

/// **`t` stepped `k` floats**, up where `k` is positive.
#[must_use]
pub fn stepped(mut t: f64, k: i32) -> f64 {
    for _ in 0..k.unsigned_abs() {
        t = if k > 0 { t.next_up() } else { t.next_down() };
    }
    t
}

/// **The exact root on `(lo, hi)`**, closed on adjacent `f64`s: `None`
/// where the oracle's sides at `lo` and `hi` do not change.
#[must_use]
pub fn exact_root(
    net: &NurbsCurve3<f64>,
    surface: &Surface<f64>,
    (mut lo, mut hi): (f64, f64),
) -> Option<(f64, f64)> {
    let below = exact_side(net, surface, lo);
    if below == 0 || below != -exact_side(net, surface, hi) {
        return None;
    }
    loop {
        let m = 0.5 * (lo + hi);
        if !(lo < m && m < hi) {
            return Some((lo, hi));
        }
        match exact_side(net, surface, m) {
            0 => return Some((m, m)),
            side if side == below => lo = m,
            _ => hi = m,
        }
    }
}

fn sign(q: &Q) -> i8 {
    let zero = Q::of(0.0);
    match (q.le(&zero), zero.le(q)) {
        (true, true) => 0,
        (true, false) => -1,
        _ => 1,
    }
}

/// The carrier's point at `t`, exactly: de Boor's algorithm on the
/// homogeneous net, over the rationals.
fn point(net: &NurbsCurve3<f64>, t: f64) -> [Q; 3] {
    let kv = net.knot_values();
    let p = kv.degree();
    let knots: Vec<f64> = kv.values().to_vec();
    let n = net.control().len();
    // The span `k` with `knots[k] ≤ t < knots[k + 1]`, the last one at
    // the domain's end.
    let k = (p..n)
        .rev()
        .find(|&k| knots[k] <= t)
        .expect("a parameter in the domain");
    let k = if k == n { n - 1 } else { k };
    let q = |x: f64| Q::of(x);
    let mut d: Vec<[Q; 4]> = (0..=p)
        .map(|j| {
            let i = k - p + j;
            let (c, w) = (net.control()[i], net.weights()[i]);
            let w = q(w);
            [q(c.x).mul(&w), q(c.y).mul(&w), q(c.z).mul(&w), w]
        })
        .collect();
    let t = q(t);
    for r in 1..=p {
        for j in (r..=p).rev() {
            let i = k - p + j;
            let (a, b) = (q(knots[i]), q(knots[i + p + 1 - r]));
            let alpha = t.sub(&a).div(&b.sub(&a));
            let one_minus = Q::of(1.0).sub(&alpha);
            d[j] = core::array::from_fn(|c| d[j - 1][c].mul(&one_minus).add(&d[j][c].mul(&alpha)));
        }
    }
    let [x, y, z, w] = d[p].clone();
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
///
/// # Panics
///
/// On a surface other than a plane, cylinder, sphere, torus or cone.
#[must_use]
pub fn exact_side(net: &NurbsCurve3<f64>, surface: &Surface<f64>, t: f64) -> i8 {
    let p = point(net, t);
    let local = |origin: Point3<f64>| {
        let o = exact(origin - Point3::origin());
        let q: [Q; 3] = core::array::from_fn(|k| p[k].sub(&o[k]));
        q
    };
    let axial = |origin: Point3<f64>, axis: Vec3<f64>| {
        let q = local(origin);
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
        Surface::Sphere { frame, radius, .. } => {
            let q = local(frame.origin());
            let r = Q::of(radius.get());
            sign(&dot(&q, &q).sub(&r.mul(&r)))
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
        Surface::Cone(cone) => {
            // `ρ² − (r + k·h)²`, the form over `cos²α`.
            let (h, rho2) = axial(cone.held_point(), cone.axis());
            let wall = Q::of(cone.slope().get()).mul(&h).add(&Q::of(cone.radius()));
            sign(&rho2.sub(&wall.mul(&wall)))
        }
        _ => panic!("no exact residual written for this surface"),
    }
}
