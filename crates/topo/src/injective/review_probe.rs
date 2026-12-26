//! MEASUREMENT ONLY (review probe, `review-line-arc-tangent-2`): the
//! departure's reading beside an edge into a corner
//! ([`super::beside_into_corner`]) under mutants, against the lane's rows
//! and against a sampled falsifier. Never merged.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use geom_core::Affine3;
use std::fmt::Write as _;

fn band() -> Band {
    Band::linear(geom_core::Tol::witness()).unwrap()
}

const MUTANTS: [(u8, &str); 7] = [
    (0, "none"),
    (1, "H_ab dropped"),
    (2, "H_bb dropped"),
    (3, "b-behind dropped"),
    (4, "f(c) dropped"),
    (5, "H_aa at the point"),
    (6, "C at the point"),
];

// ---------------------------------------------------------------- rows

const R: f64 = 0.2;

struct Pose {
    point: fn(Vec3<f64>) -> Vec3<f64>,
    dir: fn(Vec3<f64>) -> Vec3<f64>,
    reflects: bool,
}

fn turn() -> Affine3<f64> {
    Affine3::rotation_about_axis(
        Point3::new(0.3, -0.7, 0.1),
        Vec3::new(0.37, -0.61, 0.7).normalize(),
        1.1,
    )
}

fn mirror(v: Vec3<f64>) -> Vec3<f64> {
    let m = Vec3::new(0.29, 0.83, -0.47).normalize();
    v - m * (2.0 * v.dot(m))
}

fn poses() -> [Pose; 4] {
    fn same(v: Vec3<f64>) -> Vec3<f64> {
        v
    }
    fn turned_point(v: Vec3<f64>) -> Vec3<f64> {
        turn().transform_point(Point3::origin() + v) - Point3::origin()
    }
    fn turned(v: Vec3<f64>) -> Vec3<f64> {
        turn().transform_vec(v)
    }
    fn out(v: Vec3<f64>) -> Vec3<f64> {
        v + Vec3::new(100.0, 100.0, 100.0)
    }
    fn mirrored_point(v: Vec3<f64>) -> Vec3<f64> {
        mirror(v) + Vec3::new(0.13, -0.41, 0.27)
    }
    [
        Pose {
            point: same,
            dir: same,
            reflects: false,
        },
        Pose {
            point: turned_point,
            dir: turned,
            reflects: false,
        },
        Pose {
            point: out,
            dir: same,
            reflects: false,
        },
        Pose {
            point: mirrored_point,
            dir: mirror,
            reflects: true,
        },
    ]
}

fn pt(p: Vec3<f64>) -> Point3<Interval> {
    Point3::origin() + p.map(at)
}

fn row_read(
    pose: &Pose,
    centre: f64,
    (half, depth): (f64, f64),
    toward: Sign,
    m: u8,
) -> Option<Depth> {
    let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            pt((pose.point)(Vec3::zero())),
            (pose.dir)(z).map(at),
            (pose.dir)(x).map(at),
        ),
    };
    let psi = Psi::Carrier(Implicit::Cylinder {
        o: pt((pose.point)(Vec3::new(0.0, centre, 0.0))),
        axis: UnitVec3::held((pose.dir)(z).map(at)),
        r: at(R),
    });
    let (y, s) = if pose.reflects {
        ((0.0, depth), Side::YLo)
    } else {
        ((-depth, 0.0), Side::YHi)
    };
    let q = Presented {
        surface: &plane,
        map: Map::Chart,
        x: (-half, half * 1.5),
        y,
        zero: Zero::None,
        corner: false,
        cache: Cache::default(),
        origin: None,
    };
    beside_into_corner_m(
        &psi,
        &q,
        s,
        pt((pose.point)(Vec3::zero())),
        toward,
        band(),
        m,
    )
}

/// The lane's four reader rows, each as a predicate over one pose.
fn rows_hold(m: u8) -> Vec<(&'static str, bool)> {
    let all = |f: &dyn Fn(&Pose) -> bool| poses().iter().all(f);
    vec![
        (
            "within_and_not_toward",
            all(&|p| {
                matches!(
                    row_read(p, R, (0.02, 0.02), Sign::Positive, m),
                    Some(Depth::Within)
                ) && row_read(p, R, (0.02, 0.02), Sign::Negative, m).is_none()
            }),
        ),
        (
            "hollow_reads_toward_positive",
            all(&|p| {
                let hollow = toward_of(Sign::Negative, geom_brep::FaceSense::AGAINST);
                let ball = toward_of(Sign::Negative, geom_brep::FaceSense::ALONG);
                matches!(row_read(p, R, (0.02, 0.02), hollow, m), Some(Depth::Within))
                    && row_read(p, R, (0.02, 0.02), ball, m).is_none()
            }),
        ),
        (
            "against_the_parting_refuses",
            all(&|p| {
                matches!(
                    row_read(p, -R, (0.02, 0.02), Sign::Negative, m),
                    Some(Depth::Refuse(Refused {
                        failed: TangentReading::AgainstTheParting,
                        ..
                    }))
                )
            }),
        ),
        (
            "cross_rate_not_one_sign_splits",
            all(&|p| {
                matches!(
                    row_read(p, R, (0.5 * R, 0.5 * R), Sign::Positive, m),
                    Some(Depth::Split)
                )
            }),
        ),
    ]
}

#[test]
fn review_rows_under_mutants() {
    let mut out = String::from("REVIEW PROBE rows under mutants\n");
    for (m, name) in MUTANTS {
        let rows = rows_hold(m);
        let red: Vec<_> = rows.iter().filter(|(_, ok)| !ok).map(|(n, _)| *n).collect();
        writeln!(out, "mutant {m} ({name}): red rows {red:?}").unwrap();
    }
    panic!("{out}");
}

// ----------------------------------------------------------- falsifier

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        10f64.powf(self.range(lo, hi))
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v * (1.0 / n);
            }
        }
    }
    fn sign(&mut self) -> f64 {
        if self.next() < 0.5 { -1.0 } else { 1.0 }
    }
}

/// A carrier through (within `delta` of) the origin, its outward normal
/// there `m`, its tangent plane spanned by `t1`, `t2`, and its f64 value.
struct Carrier {
    psi: Psi,
    value: Box<dyn Fn(Vec3<f64>) -> f64>,
    m: Vec3<f64>,
    t1: Vec3<f64>,
    t2: Vec3<f64>,
    kind: &'static str,
}

fn square(m: Vec3<f64>, r: Vec3<f64>) -> Vec3<f64> {
    (r - m * r.dot(m)).normalize()
}

fn carrier(g: &mut Lcg, delta: f64) -> Carrier {
    let pick = g.next();
    if pick < 0.3 {
        let r = g.log(-1.5, 0.5);
        let a = g.unit();
        let m = square(a, g.unit());
        let o = m * (-(r + delta));
        Carrier {
            psi: Psi::Carrier(Implicit::Cylinder {
                o: pt(o),
                axis: UnitVec3::held(a.map(at)),
                r: at(r),
            }),
            value: Box::new(move |p: Vec3<f64>| {
                let w = p - o;
                (w - a * w.dot(a)).norm() - r
            }),
            m,
            t1: a,
            t2: m.cross(a),
            kind: "cylinder",
        }
    } else if pick < 0.5 {
        let r = g.log(-1.5, 0.5);
        let m = g.unit();
        let c = m * (-(r + delta));
        let t1 = square(m, g.unit());
        Carrier {
            psi: Psi::Carrier(Implicit::Sphere { c: pt(c), r: at(r) }),
            value: Box::new(move |p: Vec3<f64>| (p - c).norm() - r),
            m,
            t1,
            t2: m.cross(t1),
            kind: "sphere",
        }
    } else {
        let minor = g.log(-1.5, 0.0);
        let major = minor * g.range(1.2, 4.0);
        let th = g.range(0.0, std::f64::consts::TAU);
        let e1 = g.unit();
        let e2 = square(e1, g.unit());
        let e3 = e1.cross(e2);
        let world = move |v: Vec3<f64>| e1 * v.x + e2 * v.y + e3 * v.z;
        let p_local = Vec3::new(major + minor * th.cos(), 0.0, minor * th.sin());
        let m = world(Vec3::new(th.cos(), 0.0, th.sin()));
        let c = world(-p_local) - m * delta;
        let axis = e3;
        Carrier {
            psi: Psi::Carrier(Implicit::Torus {
                c: pt(c),
                axis: UnitVec3::held(axis.map(at)),
                major: at(major),
                minor: at(minor),
            }),
            value: Box::new(move |p: Vec3<f64>| {
                let w = p - c;
                let h = w.dot(axis);
                let rho = (w - axis * h).norm();
                ((rho - major).powi(2) + h * h).sqrt() - minor
            }),
            m,
            t1: world(Vec3::new(-th.sin(), 0.0, th.cos())),
            t2: world(Vec3::new(0.0, 1.0, 0.0)),
            kind: "torus",
        }
    }
}

#[derive(Default)]
struct Tally {
    within: u32,
    split: u32,
    refuse: u32,
    none: u32,
    violations: u32,
    worst: f64,
    example: String,
    refuse_then_within: u32,
}

/// One random cell: `G` a plane through the origin holding a tangent `t`
/// of the carrier, leaving it across at first order; the vertex at the
/// origin, on the cell's side `s` (or behind it by `beta`); read toward a
/// random side, and, where it reads Within, sampled.
fn trial(g: &mut Lcg, m: u8, tally: &mut Tally) {
    let zero = band().zero();
    let delta = match g.next() {
        x if x < 0.4 => 0.0,
        x if x < 0.7 => g.sign() * g.log(-12.0, -8.0),
        _ => g.sign() * g.log(-10.5, -9.0),
    };
    let car = carrier(g, delta);
    let alpha = g.range(0.0, std::f64::consts::TAU);
    let t = car.t1 * alpha.cos() + car.t2 * alpha.sin();
    let nperp = car.m.cross(t).normalize();
    let phi = g.sign() * g.range(0.05, 1.5);
    let w = nperp * phi.cos() + car.m * phi.sin();
    let scale = g.log(-4.0, -0.3);
    let (s1, s2) = (g.range(-1.0, 1.0) * scale, g.range(-1.0, 1.0) * scale);
    let beta = if g.next() < 0.5 {
        0.0
    } else {
        g.log(-11.0, -6.0)
    };
    let (h1, h2, depth) = (
        if g.next() < 0.3 {
            0.0
        } else {
            g.log(-4.5, 0.0) * scale * 10.0
        },
        g.log(-4.5, 0.0) * scale * 10.0,
        g.log(-4.5, 0.0) * scale * 10.0,
    );
    let across_u = g.next() < 0.5;
    let low = g.next() < 0.5;
    // Chart: the edge along `t`, across along `±w`.
    let (u_ref, v_ref) = if across_u { (w, t) } else { (t, w) };
    let normal = u_ref.cross(v_ref);
    // The vertex is at chart (cu, cv).
    let (cu, cv) = if across_u { (s2, s1) } else { (s1, s2) };
    let origin = -(u_ref * cu + v_ref * cv);
    let side_range = |c: f64| {
        if low {
            (c - beta, c - beta + depth)
        } else {
            (c + beta - depth, c + beta)
        }
    };
    let along_range = |c: f64| (c - h1, c + h2);
    let (x, y, s) = if across_u {
        (
            side_range(cu),
            along_range(cv),
            if low { Side::XLo } else { Side::XHi },
        )
    } else {
        (
            along_range(cu),
            side_range(cv),
            if low { Side::YLo } else { Side::YHi },
        )
    };
    let wobble = Vec3::new(g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0)) * 1e-13;
    let toward = if g.next() < 0.5 {
        Sign::Positive
    } else {
        Sign::Negative
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(pt(origin), normal.map(at), u_ref.map(at)),
    };
    let read = |x: (f64, f64), y: (f64, f64)| {
        let q = Presented {
            surface: &plane,
            map: Map::Chart,
            x,
            y,
            zero: Zero::None,
            corner: false,
            cache: Cache::default(),
            origin: None,
        };
        beside_into_corner_m(&car.psi, &q, s, pt(wobble), toward, band(), m)
    };
    let got = read(x, y);
    match got {
        Some(Depth::Within) => tally.within += 1,
        Some(Depth::Split) => tally.split += 1,
        Some(Depth::Refuse(_)) => {
            tally.refuse += 1;
            // Claim 6: a smaller cell holding the point fails too.
            // The along axis shrunk about the vertex; the side axis keeps
            // the side where it is (the edge's line) and shrinks the depth.
            let about = |r: (f64, f64), c: f64| (c + (r.0 - c) / 8.0, c + (r.1 - c) / 8.0);
            let deep = |r: (f64, f64)| {
                if low {
                    (r.0, r.0 + (r.1 - r.0) / 8.0)
                } else {
                    (r.1 - (r.1 - r.0) / 8.0, r.1)
                }
            };
            let (sx, sy) = if across_u {
                (deep(x), about(y, cv))
            } else {
                (about(x, cu), deep(y))
            };
            if matches!(read(sx, sy), Some(Depth::Within)) {
                tally.refuse_then_within += 1;
            }
        }
        None => tally.none += 1,
    }
    if got != Some(Depth::Within) {
        return;
    }
    let sigma = if toward == Sign::Negative { -1.0 } else { 1.0 };
    let n = 48;
    let mut least = f64::INFINITY;
    let mut at_point = |xx: f64, yy: f64| {
        let p = origin + u_ref * xx + v_ref * yy;
        least = least.min(sigma * (car.value)(p));
    };
    for i in 0..=n {
        for j in 0..=n {
            let xx = x.0 + (x.1 - x.0) * f64::from(i) / f64::from(n);
            let yy = y.0 + (y.1 - y.0) * f64::from(j) / f64::from(n);
            at_point(xx, yy);
        }
    }
    // Finer near the vertex.
    for k in 0..40 {
        let f = 0.5f64.powi(k);
        for (a, b) in [
            (0.0, 1.0),
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, -1.0),
            (0.7, 0.7),
            (-0.7, 0.7),
        ] {
            let xx = (cu + a * f * (x.1 - x.0)).clamp(x.0, x.1);
            let yy = (cv + b * f * (y.1 - y.0)).clamp(y.0, y.1);
            at_point(xx, yy);
        }
    }
    let excess = -least - zero;
    if excess > 1e-15 {
        tally.violations += 1;
        if excess > tally.worst {
            tally.worst = excess;
            tally.example = format!(
                "{} delta {delta:.3e} beta {beta:.3e} scale {scale:.3e} cell {x:?}x{y:?} vertex ({cu:.3e},{cv:.3e}) side {s:?} toward {toward:?} phi {phi:.3} least sigma*psi {least:.3e}",
                car.kind
            );
        }
    }
}

#[test]
fn review_falsifier_under_mutants() {
    let mut out = format!("REVIEW PROBE falsifier, band zero {:.3e}\n", band().zero());
    for (m, name) in MUTANTS {
        let mut g = Lcg(0x5eed_1226_2026);
        let mut tally = Tally::default();
        for _ in 0..12000 {
            trial(&mut g, m, &mut tally);
        }
        writeln!(
            out,
            "mutant {m} ({name}): within {} split {} refuse {} none {} | violations {} worst excess {:.3e} | refuse-then-within {}\n    {}",
            tally.within, tally.split, tally.refuse, tally.none, tally.violations, tally.worst, tally.refuse_then_within, tally.example
        )
        .unwrap();
    }
    panic!("{out}");
}
