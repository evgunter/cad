//! **The level's readings against a exact arithmetic truth of the stored
//! numbers** ([`super::Level`], [`super::level_on`]): its rounding read as
//! a length, and its fourth-derivative bound where its parts cancel.

#![allow(clippy::unwrap_used)]

use geom::{Circle, Conic, Curve3, Ellipse, Frame};
use geom_core::exact::Expansion;
use geom_core::tolerance::Tolerance;
use geom_core::{Point3, Size, Vec3};

/// An exact real, [`Expansion`] compressed after each operation.
#[derive(Clone)]
struct Exact(Expansion);

impl Exact {
    fn of(x: f64) -> Self {
        let mut e = Expansion::default();
        e.add(x);
        Self(e)
    }
    fn product(a: f64, b: f64) -> Self {
        Self(Expansion::product(a, b))
    }
    fn add(&self, o: &Self) -> Self {
        let mut e = self.0.clone();
        e.add_expansion(&o.0);
        Self(e.compressed())
    }
    fn neg(&self) -> Self {
        Self(self.0.negated())
    }
    fn mul(&self, o: &Self) -> Self {
        Self(self.0.times(&o.0).compressed())
    }
    fn mul_f(&self, b: f64) -> Self {
        Self(self.0.scaled(b).compressed())
    }
    fn value(&self) -> f64 {
        self.0.estimate()
    }
}

fn dot(a: &[Exact; 3], w: Vec3<f64>) -> Exact {
    a[0].mul_f(w.x).add(&a[1].mul_f(w.y)).add(&a[2].mul_f(w.z))
}

/// The point `p − o`, exactly.
fn offset(p: Point3<f64>, o: Point3<f64>) -> [Exact; 3] {
    [(p.x, o.x), (p.y, o.y), (p.z, o.z)].map(|(p, o)| Exact::of(p).add(&Exact::of(-o)))
}

/// **The level's rounding read as a length**, `|F̂ − F|/|∇F|` at `f64`
/// against `F` of the stored numbers in exact arithmetic, `p`'s coordinates
/// the input, over 4,000 points a pose (on the arc and up to a millimetre
/// off it). The ellipse `(L, L/aspect)` lies in the box, or has its major
/// vertex there and its centre `L` off, with `L` up to the run's
/// rounding reach `R` ([`Tolerance::rounding_reach`]) at each ε.
/// Measured, in `u·L`, by the review's 40,000-point sweep and here:
/// - held at its centre: at most 3.2 (2.5 here), the `−1` of its centre
///   form;
/// - held on its arc and read away from its anchor: at most 5.8 (4.6
///   here);
/// - held on its arc and read beside its anchor (within 100 m of it,
///   `L` at least `R`): 0.2, the coordinates' own rounding, as the
///   anchored form cancels nothing.
///
/// Each is held with a margin of a quarter over the larger reading: 4,
/// 7.25 and 0.25 `u·L`.
/// So the length is at most `5.8u·L`, and within `R` that is
/// `0.36(K − 1)ε`, inside the headroom at any K. Red where a reading's
/// form loses more than that.
#[test]
fn the_levels_rounding_read_as_a_length_is_within_its_measured_bounds() {
    let u = f64::EPSILON * 0.5;
    let n = Vec3::new(0.0, 0.0, 1.0);
    let toward = Vec3::new(0.6, 0.8, 0.0);
    let emin = geom_core::tolerance::EPS_MIN;
    // (in the box, L, aspect, arc-held)
    let mut poses = Vec::new();
    for eps in [emin, 1e-11, 1e-9] {
        let reach = Tolerance::with_eps(eps).rounding_reach().get();
        for arc_held in [false, true] {
            poses.push((false, reach, 3.0, arc_held));
        }
    }
    for big in [1.0, 30.0, 400.0] {
        for aspect in [1.0, 3.0, 1e2, 1e6] {
            for arc_held in [false, true] {
                poses.push((true, big, aspect, arc_held));
            }
        }
    }
    let mut seed: u64 = 0x9141_0002_1234_5678;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    };
    let mut over = Vec::new();
    for (in_box, big, aspect, arc_held) in poses {
        let small = big / aspect;
        let vertex = if in_box {
            Point3::new(700.0, -650.0, 0.0) + toward * big
        } else {
            Point3::new(123.4, -56.7, 0.0)
        };
        let (sa, sb) = (Size::fixture(big), Size::fixture(small));
        let b = if arc_held {
            Ellipse::anchored(vertex, n, toward, sa, sb)
        } else {
            Ellipse::new(Frame::new(vertex - toward * big, n, toward), sa, sb)
        };
        let origin = if arc_held {
            vertex
        } else {
            vertex - toward * big
        };
        let (ub, vb) = b.plane_basis();
        let (a2, b2) = (Exact::product(big, big), Exact::product(small, small));
        let mut worst = 0.0_f64;
        for i in 0..4000 {
            let theta = if in_box {
                next() * 3.2
            } else {
                next() * 100.0 / small
            };
            let off = [0.0, 1e-12, 1e-9, 1e-6, 1e-3][i % 5];
            let p = b.point_at(theta) + Vec3::new(next(), next(), next()) * off;
            let (f, (gx, gy)) = b.level_at(p);
            let w = offset(p, origin);
            let (x, y) = (dot(&w, ub), dot(&w, vb));
            // `A²B²·F`, the anchored form `X = A + x` where held on the arc.
            let scaled = if arc_held {
                x.mul_f(2.0 * big)
                    .add(&x.mul(&x))
                    .mul(&b2)
                    .add(&y.mul(&y).mul(&a2))
            } else {
                x.mul(&x)
                    .mul(&b2)
                    .add(&y.mul(&y).mul(&a2))
                    .add(&a2.mul(&b2).neg())
            };
            let truth = scaled.value() / a2.mul(&b2).value();
            worst = worst.max((f - truth).abs() / (gx * gx + gy * gy).sqrt());
        }
        let in_u_l = worst / (u * big);
        let held = match (arc_held, in_box) {
            (false, _) => 4.0,
            (true, true) => 7.25,
            (true, false) => 0.25,
        };
        if in_u_l > held {
            over.push(format!(
                "L {big:e}, aspect {aspect:e}, arc-held {arc_held}, in the box {in_box}: \
                 {in_u_l:.3} u·L past {held}"
            ));
        }
    }
    assert!(over.is_empty(), "{}", over.join("\n"));
}

/// `level_on(a, b).fourth()` against the closed form of `|F⁗|` along
/// `a`, `x₀` and the harmonic parts in exact arithmetic from the stored
/// numbers, its supremum over 1,440 angles; a relative `10⁻¹²` for the
/// truth's own `f64` sum.
fn fourth_holds(
    a: &Curve3<f64>,
    a_centre: &[Exact; 3],
    b: &Ellipse<f64>,
    b_centre: &[Exact; 3],
) -> f64 {
    let (ka, kb) = (a.conic().unwrap(), b as &dyn Conic<f64>);
    let (sau, sav) = ka.semi_axes();
    let (sbu, sbv) = kb.semi_axes();
    let w: [Exact; 3] = core::array::from_fn(|i| a_centre[i].add(&b_centre[i].neg()));
    let vector = |v: Vec3<f64>, s: f64| [v.x, v.y, v.z].map(|c| Exact::product(c, s));
    let (a1, a2) = (
        vector(ka.plane_basis().0, sau),
        vector(ka.plane_basis().1, sav),
    );
    let parts = [kb.plane_basis().0, kb.plane_basis().1].map(|axis| {
        (
            dot(&w, axis).value(),
            dot(&a1, axis).value(),
            dot(&a2, axis).value(),
        )
    });
    let squares = [sbu * sbu, sbv * sbv];
    let truth = (0..1440)
        .map(|i| {
            let (s, c) = (f64::from(i) * core::f64::consts::TAU / 1440.0).sin_cos();
            (0..2)
                .map(|k| {
                    let (x0, rc, rs) = parts[k];
                    let (x1, dx1) = (rc * c + rs * s, rs * c - rc * s);
                    (2.0 * x0 * x1 + 8.0 * (x1 * x1 - dx1 * dx1)) / squares[k]
                })
                .sum::<f64>()
                .abs()
        })
        .fold(0.0_f64, f64::max);
    super::level_on(ka, kb).fourth() / (truth * (1.0 - 1e-12))
}

/// An ellipse's stored centre in exact arithmetic: its frame's origin, or
/// the anchor less `A·û` where held on its arc at the vertex.
fn centre_of(origin: Point3<f64>, u: Vec3<f64>, big: f64, arc_held: bool) -> [Exact; 3] {
    let (o, d) = ([origin.x, origin.y, origin.z], [u.x, u.y, u.z]);
    core::array::from_fn(|i| {
        let at = Exact::of(o[i]);
        if arc_held {
            at.add(&Exact::product(big, d[i]).neg())
        } else {
            at
        }
    })
}

/// **The fourth bound holds where its `|X|` readings round past the
/// `up` count, and where `ρ`'s dot products cancel**: two rows, against
/// the closed form in exact arithmetic ([`fourth_holds`]).
/// - A needle `a` (semi-axes 10⁻⁶ and 10⁻⁹) beside a thin `b`, at two
///   poses of the review's sweep: at the anchor of an arc-held
///   `(10⁹, 10³)`, and 0.5 m off the centre of a `(1, 10⁻⁶)` 10⁶ m out.
///   An `|X|` near zero is read with an absolute rounding the bound's
///   relative count does not hold. Red where the readings' charge is
///   dropped (the bound fell to 0.99997 and 0.999998 of the truth).
/// - A circle whose axis lies along `b`'s `û`, its centre one metre out
///   along it, beside an arc-held `(1, 10⁶)`: `ρ` along `û` is a dot
///   product that cancels to `10⁻²³`, where its rounding is absolute.
///   Red where `ρ`'s absolute charge is dropped (the bound fell to 0.19
///   of the truth).
#[test]
fn the_level_fourth_bound_holds_where_its_readings_round_or_cancel() {
    let mut bad = Vec::new();
    // The readings' charge: two poses of the review's sweep, each a needle
    // `a` read by a thin `b`, where the bound without it fell to 0.99997
    // and 0.999998 of the truth.
    let pose = |cb: [f64; 3],
                axb: [f64; 3],
                ub: [f64; 3],
                (bu, bv): (f64, f64),
                b_arc: bool,
                ca: [f64; 3],
                axa: [f64; 3],
                ua: [f64; 3],
                a_arc: bool| {
        let fb = Frame::new(
            Point3::from_array(cb),
            Vec3::from_array(axb),
            Vec3::from_array(ub),
        );
        let (sbu, sbv) = (Size::fixture(bu), Size::fixture(bv));
        let b = if b_arc {
            Ellipse::anchored_on(fb, sbu, sbv)
        } else {
            Ellipse::new(fb, sbu, sbv)
        };
        let fa = Frame::new(
            Point3::from_array(ca),
            Vec3::from_array(axa),
            Vec3::from_array(ua),
        );
        let (sau, sav) = (Size::fixture(1e-6), Size::fixture(1e-9));
        let a = if a_arc {
            Ellipse::anchored_on(fa, sau, sav)
        } else {
            Ellipse::new(fa, sau, sav)
        };
        let a_centre = centre_of(Point3::from_array(ca), a.plane_basis().0, 1e-6, a_arc);
        let b_centre = centre_of(Point3::from_array(cb), b.plane_basis().0, bu, b_arc);
        fourth_holds(&Curve3::Ellipse(a), &a_centre, &b, &b_centre)
    };
    let readings = [
        pose(
            [-0.0, 0.0, -0.0],
            [
                0.010786637535800277,
                -0.8613755561891739,
                0.5078541125662591,
            ],
            [-0.9688398570172854, 0.1166817660865831, 0.21848271537502048],
            (1e9, 1e3),
            true,
            [-0.0, 0.0, -0.0],
            [0.6023918233396475, 0.5280178671069053, -0.5985993845548201],
            [
                0.21188912188697398,
                -0.8288122273167967,
                -0.5178545084057276,
            ],
            false,
        ),
        pose(
            [-658919.8377704715, 494198.7428211405, -397114.7855585244],
            [
                -0.687313238635161,
                -0.45603444614287053,
                -0.5653610314905082,
            ],
            [0.4732086567064554, -0.8716315183049621, 0.1277969620744505],
            (1.0, 1e-6),
            false,
            [-658919.6081866589, 494198.3199351133, -397114.7235545203],
            [-0.6728213132314946, -0.4154311334114973, 0.6121506790438819],
            [0.2626448217264317, 0.6394156997115128, 0.7226100335469521],
            true,
        ),
    ];
    for (i, ratio) in readings.into_iter().enumerate() {
        if ratio < 1.0 {
            bad.push(format!("the charge, pose {i}: {ratio}"));
        }
    }
    // `ρ`'s cancellation.
    let cb = Point3::new(4.2e5, -8.7e5, 1.3e5);
    let axb = Vec3::new(0.3, -0.5, 0.8).normalize();
    let b = Ellipse::anchored_on(
        Frame::new(cb, axb, axb.cross(Vec3::new(0.7, 0.1, -0.2)).normalize()),
        Size::fixture(1.0),
        Size::fixture(1e6),
    );
    let (ubb, b_origin) = (b.plane_basis().0, cb);
    let b_centre = centre_of(b_origin, ubb, 1.0, true);
    for i in 0..32 {
        let h = Vec3::new(f64::from(i).sin(), f64::from(i).cos(), 0.37);
        let ua = ubb.cross(h).normalize();
        let ca = Point3::new(
            b_centre[0].value(),
            b_centre[1].value(),
            b_centre[2].value(),
        ) + ubb;
        let a = Curve3::Circle(Circle::new(Frame::new(ca, ubb, ua), Size::fixture(1e-6)));
        let ratio = fourth_holds(&a, &centre_of(ca, ua, 0.0, false), &b, &b_centre);
        if ratio < 1.0 {
            bad.push(format!("ρ's cancellation, placement {i}: {ratio}"));
        }
    }
    assert!(
        bad.is_empty(),
        "the fourth bound below the truth:\n{}",
        bad.join("\n")
    );
}
