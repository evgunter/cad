//! PROBE draft (rewritten before commit).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_3, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{ball_poled_z, finished};
use sweep::{Revolution, revolve};
use topo::AtRestBody;

use crate::common::op_census::{kernel_invariant, measure};
use crate::revolve_common::{axis_y, validated};

/// A convex solid with closed-form membership.
#[derive(Clone, Copy, Debug)]
enum Convex {
    Cone {
        apex: Point3<f64>,
        axis: Vec3<f64>,
        h: f64,
        alpha: f64,
    },
    Rod {
        centre: Point3<f64>,
        axis: Vec3<f64>,
        half: f64,
        r: f64,
    },
    Ball {
        centre: Point3<f64>,
        r: f64,
    },
}

impl Convex {
    fn depth(&self, p: Point3<f64>) -> f64 {
        match *self {
            Self::Cone {
                apex,
                axis,
                h,
                alpha,
            } => {
                let w = p - apex;
                let s = w.dot(axis);
                let rho = (w - axis * s).norm();
                ((s * alpha.tan() - rho) * alpha.cos()).min(h - s)
            }
            Self::Rod {
                centre,
                axis,
                half,
                r,
            } => {
                let w = p - centre;
                let s = w.dot(axis);
                (r - (w - axis * s).norm()).min(half - s.abs())
            }
            Self::Ball { centre, r } => r - (p - centre).norm(),
        }
    }

    fn volume(&self) -> f64 {
        match *self {
            Self::Cone { h, alpha, .. } => PI * (h * alpha.tan()).powi(2) * h / 3.0,
            Self::Rod { half, r, .. } => PI * r * r * 2.0 * half,
            Self::Ball { r, .. } => 4.0 * PI * r.powi(3) / 3.0,
        }
    }

    fn bound(&self) -> (Point3<f64>, f64) {
        match *self {
            Self::Cone {
                apex,
                axis,
                h,
                alpha,
            } => {
                let r = h * alpha.tan();
                (apex + axis * (0.5 * h), (0.5 * h).hypot(r))
            }
            Self::Rod {
                centre, half, r, ..
            } => (centre, half.hypot(r)),
            Self::Ball { centre, r } => (centre, r),
        }
    }

    /// A disk about a point, square to `d`, that the solid's shadow
    /// along `d` lies in: its own section where `d` is its axis.
    fn shadow(&self, d: Vec3<f64>) -> (Point3<f64>, f64) {
        match *self {
            Self::Rod {
                centre, axis, r, ..
            } if axis.cross(d).norm() < 1e-12 => (centre, r),
            Self::Cone {
                apex,
                axis,
                h,
                alpha,
            } if axis.cross(d).norm() < 1e-12 => (apex, h * alpha.tan()),
            _ => self.bound(),
        }
    }

    fn moved(self, m: &Affine3<f64>) -> Self {
        match self {
            Self::Cone {
                apex,
                axis,
                h,
                alpha,
            } => Self::Cone {
                apex: m.transform_point(apex),
                axis: m.transform_vec(axis),
                h,
                alpha,
            },
            Self::Rod {
                centre,
                axis,
                half,
                r,
            } => Self::Rod {
                centre: m.transform_point(centre),
                axis: m.transform_vec(axis),
                half,
                r,
            },
            Self::Ball { centre, r } => Self::Ball {
                centre: m.transform_point(centre),
                r,
            },
        }
    }
}

/// The length of the line `o + s·d` inside `{f > 0}` over `s ∈ [lo, hi]`,
/// `f` concave along it.
fn chord(f: &dyn Fn(f64) -> f64, lo: f64, hi: f64) -> f64 {
    let g = 0.5 * (5f64.sqrt() - 1.0);
    let (mut a, mut b) = (lo, hi);
    let (mut x1, mut x2) = (b - g * (b - a), a + g * (b - a));
    let (mut f1, mut f2) = (f(x1), f(x2));
    while b - a > 1e-12 {
        if f1 < f2 {
            a = x1;
            x1 = x2;
            f1 = f2;
            x2 = a + g * (b - a);
            f2 = f(x2);
        } else {
            b = x2;
            x2 = x1;
            f2 = f1;
            x1 = b - g * (b - a);
            f1 = f(x1);
        }
    }
    let top = 0.5 * (a + b);
    if f(top) <= 0.0 {
        return 0.0;
    }
    let root = |mut inside: f64, mut outside: f64| {
        if f(outside) > 0.0 {
            return outside;
        }
        while (outside - inside).abs() > 1e-13 {
            let m = 0.5 * (inside + outside);
            if f(m) > 0.0 {
                inside = m;
            } else {
                outside = m;
            }
        }
        0.5 * (inside + outside)
    };
    root(top, hi) - root(top, lo)
}

/// `|a ∩ b|` by lines along `d` over the disk about `b`'s bound, `n`
/// rings.
fn meet_volume(a: &Convex, b: &Convex, d: Vec3<f64>, n: usize) -> f64 {
    let (c, rad) = b.shadow(d);
    let reach = b.bound().1 + (b.bound().0 - c).norm();
    let (e1, e2) = d.orthonormal_basis();
    let (nr, nt) = (n, 2 * n);
    let (dr, dt) = (rad / nr as f64, 2.0 * PI / nt as f64);
    let mut v = 0.0;
    for i in 0..nr {
        let rho = (i as f64 + 0.5) * dr;
        for j in 0..nt {
            let t = (j as f64 + 0.5) * dt;
            let o = c + e1 * (rho * t.cos()) + e2 * (rho * t.sin());
            let f = |s: f64| {
                let p = o + d * s;
                a.depth(p).min(b.depth(p))
            };
            v += chord(&f, -reach, reach) * rho * dr * dt;
        }
    }
    v
}

fn align(from: Vec3<f64>, to: Vec3<f64>) -> Affine3<f64> {
    let (from, to) = (from.normalize(), to.normalize());
    let axis = from.cross(to);
    if axis.norm() < 1e-12 {
        if from.dot(to) > 0.0 {
            return Affine3::identity();
        }
        return Affine3::rotation_about_axis(Point3::origin(), from.orthonormal_basis().0, PI);
    }
    Affine3::rotation_about_axis(Point3::origin(), axis, from.dot(to).clamp(-1.0, 1.0).acos())
}

fn place(body: &AtRestBody<f64>, m: &Affine3<f64>, what: &str, tol: Tol) -> AtRestBody<f64> {
    finished(
        what,
        topo::transform_rigid(body, &geom_core::test_support::rigid(m, tol)).unwrap(),
        tol,
    )
}

/// A cone of apex `apex`, opening along `axis`, height `h`, half-angle
/// `alpha`, its seam turned by `spin` about its axis.
fn cone(
    apex: Point3<f64>,
    axis: Vec3<f64>,
    h: f64,
    alpha: f64,
    spin: f64,
    tol: Tol,
) -> (AtRestBody<f64>, Convex) {
    let tri = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(h * alpha.tan(), 0.0),
        Point2::new(0.0, h),
    ]);
    let body = revolve(&validated(vec![tri]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let m = Affine3::translation(apex - Point3::origin())
        * align(-Vec3::unit_y(), axis)
        * Affine3::translation(Vec3::new(0.0, -h, 0.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), spin);
    (
        place(&body, &m, "a cone", tol),
        Convex::Cone {
            apex,
            axis: axis.normalize(),
            h,
            alpha,
        },
    )
}

fn rod(
    centre: Point3<f64>,
    axis: Vec3<f64>,
    half: f64,
    r: f64,
    spin: f64,
    tol: Tol,
) -> (AtRestBody<f64>, Convex) {
    let rect = ProfileLoop::polygon([
        Point2::new(0.0, -half),
        Point2::new(r, -half),
        Point2::new(r, half),
        Point2::new(0.0, half),
    ]);
    let body = revolve(&validated(vec![rect]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let m = Affine3::translation(centre - Point3::origin())
        * align(Vec3::unit_y(), axis)
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), spin);
    (
        place(&body, &m, "a rod", tol),
        Convex::Rod {
            centre,
            axis: axis.normalize(),
            half,
            r,
        },
    )
}

/// `K`: apex `(0, 2, 0)`, base radius 1 at y = 0, seams on ±z.
fn k(tol: Tol) -> (AtRestBody<f64>, Convex) {
    cone(
        Point3::new(0.0, 2.0, 0.0),
        -Vec3::unit_y(),
        2.0,
        0.5f64.atan(),
        core::f64::consts::FRAC_PI_2,
        tol,
    )
}

/// The point of `K`'s side the partners are tangent at, its outward
/// normal, and the side's generator there (away from the apex).
fn tangency() -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    (
        Point3::new(0.5, 1.0, 0.0),
        Vec3::new(1.0, 0.5, 0.0).normalize(),
        Vec3::new(1.0, -2.0, 0.0).normalize(),
    )
}

struct Pose {
    what: String,
    k: (AtRestBody<f64>, Convex),
    other: (AtRestBody<f64>, Convex),
    /// The line direction the oracle integrates along.
    along: Vec3<f64>,
    at: Point3<f64>,
    normal: Vec3<f64>,
}

fn run_pose(pose: &Pose, tol: Tol) {
    let (kb, kc) = (&pose.k.0, pose.k.1);
    let (ob, oc) = (&pose.other.0, pose.other.1);
    let started = std::time::Instant::now();
    let fine = meet_volume(&kc, &oc, pose.along, 200);
    let coarse = meet_volume(&kc, &oc, pose.along, 100);
    let err = (fine - coarse).abs();
    eprintln!(
        "PROBE {}: oracle |K ∩ B| = {fine} (coarse {coarse}, err {err:e}) in {:?}",
        pose.what,
        started.elapsed()
    );
    let (t1, t2) = pose.normal.orthonormal_basis();
    let named: Vec<Point3<f64>> = (0..8)
        .map(|k| {
            let phi = f64::from(k) * PI / 4.0 + 0.1;
            pose.at + (t1 * phi.cos() + t2 * phi.sin()) * 0.05
        })
        .collect();
    let (ca, ra) = kc.bound();
    let (cb, rb) = oc.bound();
    let lo = Point3::new(
        (ca.x - ra).min(cb.x - rb),
        (ca.y - ra).min(cb.y - rb),
        (ca.z - ra).min(cb.z - rb),
    );
    let hi = Point3::new(
        (ca.x + ra).max(cb.x + rb),
        (ca.y + ra).max(cb.y + rb),
        (ca.z + ra).max(cb.z + rb),
    );
    let grid = crate::common::solid_truth::grid(lo, hi, 5);
    for (name, a, b, first_k) in [("K first", kb, ob, true), ("B first", ob, kb, false)] {
        for (op, run) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
        ] {
            let label = format!("{}, {name}, {op}", pose.what);
            let (va, vb) = if first_k {
                (kc.volume(), oc.volume())
            } else {
                (oc.volume(), kc.volume())
            };
            let want = match op {
                "∪" => va + vb - fine,
                "∩" => fine,
                _ => va - fine,
            };
            let truth = |p: Point3<f64>| {
                let (da, db) = if first_k {
                    (kc.depth(p), oc.depth(p))
                } else {
                    (oc.depth(p), kc.depth(p))
                };
                match op {
                    "∪" => da.max(db),
                    "∩" => da.min(db),
                    _ => da.min(-db),
                }
            };
            match run {
                Ok(res) => {
                    let Some(body) = res.body() else {
                        eprintln!("PROBE {label}: empty");
                        continue;
                    };
                    let valid = topo::validate_geometric(&body.body, tol);
                    let (v, pad) = measure(&label, &body.body);
                    let band = geom_core::Band::linear(tol).unwrap();
                    let mut wrong = 0;
                    let mut asked = 0;
                    for &p in named.iter().chain(&grid) {
                        let d = truth(p);
                        if d.abs() <= 1e-4 {
                            continue;
                        }
                        asked += 1;
                        let got = topo::point_in_solid(&body.body, p, band, tol);
                        let ok = matches!(
                            (&got, d > 0.0),
                            (Ok(topo::SolidContainment::In), true)
                                | (Ok(topo::SolidContainment::Out), false)
                        );
                        if !ok {
                            wrong += 1;
                            eprintln!("PROBE {label}: at {p:?} depth {d:e} got {got:?}");
                        }
                    }
                    eprintln!(
                        "PROBE {label}: built, valid {:?}, V {v} ± {pad:e} vs {want} (off {:e}, err {err:e}), points {wrong}/{asked} wrong",
                        valid.is_ok(),
                        v - want
                    );
                }
                Err(e) => eprintln!(
                    "PROBE {label}: refused (invariant {}): {e:?}",
                    kernel_invariant(&e)
                ),
            }
        }
    }
}

fn poses(tol: Tol) -> Vec<Pose> {
    let (q, n, g) = tangency();
    let z = Vec3::unit_z();
    let mut out = Vec::new();
    // The rod along z, and tilted in the tangent plane.
    for (what, theta) in [
        ("rod along z", 0.0_f64),
        ("rod at 0.6", 0.6),
        ("rod at 60°", FRAC_PI_3),
    ] {
        let axis = z * theta.cos() + g * theta.sin();
        let r = 0.2;
        out.push(Pose {
            what: what.to_owned(),
            k: k(tol),
            other: rod(q - n * r, axis, 1.0, r, 2.5, tol),
            along: axis,
            at: q,
            normal: n,
        });
    }
    // Both moved.
    let m = Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.4, -0.7), 0.9);
    for (what, theta) in [("moved rod along z", 0.0_f64), ("moved rod at 0.6", 0.6)] {
        let axis = z * theta.cos() + g * theta.sin();
        let r = 0.2;
        let (kb, kc) = k(tol);
        let (rb, rc) = rod(q - n * r, axis, 1.0, r, 2.5, tol);
        out.push(Pose {
            what: what.to_owned(),
            k: (place(&kb, &m, "K moved", tol), kc.moved(&m)),
            other: (place(&rb, &m, "rod moved", tol), rc.moved(&m)),
            along: m.transform_vec(axis),
            at: m.transform_point(q),
            normal: m.transform_vec(n),
        });
    }
    // A narrow cone, tangent inside along z.
    let beta = 0.2f64;
    let axis = z * beta.cos() - n * beta.sin();
    out.push(Pose {
        what: "narrow cone".to_owned(),
        k: k(tol),
        other: cone(q - z * 2.0, axis, 3.0, beta, 2.5, tol),
        along: axis,
        at: q,
        normal: n,
    });
    // A ball tangent inside, crossing.
    let r = 0.8;
    let centre = q - n * r;
    out.push(Pose {
        what: "ball".to_owned(),
        k: k(tol),
        other: (
            finished(
                "the ball",
                ball_poled_z(r, centre - Point3::origin(), tol),
                tol,
            ),
            Convex::Ball { centre, r },
        ),
        along: z,
        at: q,
        normal: n,
    });
    // A ball on K's axis, cutting its side in circles.
    let (c, r) = (Point3::new(0.0, 0.8, 0.0), 0.7);
    out.push(Pose {
        what: "ball on the axis".to_owned(),
        k: k(tol),
        other: (
            finished("the ball", ball_poled_z(r, c - Point3::origin(), tol), tol),
            Convex::Ball { centre: c, r },
        ),
        along: z,
        at: Point3::new(0.0, 0.8, 0.6),
        normal: Vec3::unit_z(),
    });
    // The rod tangent on K's seam meridian at (0, 1, 0.5).
    let qs = Point3::new(0.0, 1.0, 0.5);
    let ns = Vec3::new(0.0, 0.5, 1.0).normalize();
    out.push(Pose {
        what: "rod on the seam".to_owned(),
        k: k(tol),
        other: rod(qs - ns * 0.2, Vec3::unit_x(), 1.0, 0.2, 2.5, tol),
        along: Vec3::unit_x(),
        at: qs,
        normal: ns,
    });
    out
}

fn probe(name: &str) {
    let tol = Tol::witness();
    let pose = poses(tol).into_iter().find(|p| p.what == name).unwrap();
    let started = std::time::Instant::now();
    run_pose(&pose, tol);
    panic!("PROBE {}: done in {:?}", pose.what, started.elapsed());
}

#[test]
fn crossing_probe_p1_rod_along_z() {
    probe("rod along z");
}

#[test]
fn crossing_probe_p2_rod_at_0_6() {
    probe("rod at 0.6");
}

#[test]
fn crossing_probe_p3_rod_at_60() {
    probe("rod at 60°");
}

#[test]
fn crossing_probe_p4_moved_rod_along_z() {
    probe("moved rod along z");
}

#[test]
fn crossing_probe_p5_moved_rod_at_0_6() {
    probe("moved rod at 0.6");
}

#[test]
fn crossing_probe_p6_narrow_cone() {
    probe("narrow cone");
}

#[test]
fn crossing_probe_p7_ball() {
    probe("ball");
}

#[test]
fn crossing_probe_p9_ball_on_the_axis() {
    probe("ball on the axis");
}

#[test]
fn crossing_probe_p8_rod_on_the_seam() {
    probe("rod on the seam");
}
