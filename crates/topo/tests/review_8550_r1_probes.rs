//! Review probes for PR 8550 (reviewer R1). Numeric hunt for a
//! counterexample to `geom_brep::carrier_eq::displacement_over`'s claim:
//! the distance from any point of either carrier in the ball to the
//! other carrier is at most the bound.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::CarrierDesc;
use geom_brep::ExtentBall;
use geom_brep::carrier_eq::displacement_over;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn s(&mut self) -> f64 {
        2.0 * self.u() - 1.0
    }
    fn v(&mut self) -> Vec3<f64> {
        Vec3::new(self.s(), self.s(), self.s())
    }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = self.v();
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v * (1.0 / n);
            }
        }
    }
    fn scale(&mut self) -> f64 {
        10f64.powf(-8.0 * self.u())
    }
}

fn unit(v: Vec3<f64>) -> UnitVec3<f64> {
    UnitVec3::new(v, "probe", Band::linear(Tol::witness()).unwrap()).unwrap()
}

fn ball(c: Point3<f64>, r: f64) -> ExtentBall<f64> {
    let h = Vec3::new(1.0, 1.0, 1.0) * (r / 3f64.sqrt());
    ExtentBall::of_box(c + h * -1.0, c + h)
}

fn perp(a: Vec3<f64>) -> (Vec3<f64>, Vec3<f64>) {
    let t = if a.x.abs() < 0.9 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    let e1 = a.cross(t);
    let e1 = e1 * (1.0 / e1.norm());
    (e1, a.cross(e1))
}

/// (axial height, radial distance) of `p` about the line `o + t a`.
fn cyl(p: Point3<f64>, o: Point3<f64>, a: Vec3<f64>) -> (f64, f64) {
    let q = p - o;
    let h = q.dot(a);
    (h, (q - a * h).norm())
}

/// True distance from `p` to the carrier.
fn dist(c: &CarrierDesc<f64>, p: Point3<f64>) -> f64 {
    match *c {
        CarrierDesc::Sphere { center, radius, .. } => ((p - center).norm() - radius).abs(),
        CarrierDesc::Cylinder {
            origin,
            axis,
            radius,
            ..
        } => (cyl(p, origin, axis.get()).1 - radius).abs(),
        CarrierDesc::Cone {
            apex,
            axis,
            half_angle,
            ..
        } => {
            let (h, rho) = cyl(p, apex, axis.get());
            let (s, c) = half_angle.sin_cos();
            // nearer nappe: ray (rho, s) = t (sin, cos), t >= 0, at |h|.
            let t = rho * s + h.abs() * c;
            if t >= 0.0 {
                (rho * c - h.abs() * s).abs()
            } else {
                (rho * rho + h * h).sqrt()
            }
        }
        CarrierDesc::Torus {
            center, axis, ring, ..
        } => {
            let (h, rho) = cyl(p, center, axis.get());
            (((rho - ring.major_radius()).powi(2) + h * h).sqrt() - ring.minor_radius()).abs()
        }
        CarrierDesc::Plane(_) => unreachable!(),
    }
}

/// A point of the carrier at parameters `(u, v)`, `u` an angle, `v` a
/// signed length (or the tube angle).
fn point(c: &CarrierDesc<f64>, u: f64, v: f64) -> Point3<f64> {
    match *c {
        CarrierDesc::Sphere { center, radius, .. } => {
            let (e1, e2) = perp(Vec3::new(0.0, 0.0, 1.0));
            let z = Vec3::new(0.0, 0.0, 1.0);
            center + (e1 * u.cos() + e2 * u.sin()) * (radius * v.cos()) + z * (radius * v.sin())
        }
        CarrierDesc::Cylinder {
            origin,
            axis,
            radius,
            ..
        } => {
            let (e1, e2) = perp(axis.get());
            origin + axis.get() * v + (e1 * u.cos() + e2 * u.sin()) * radius
        }
        CarrierDesc::Cone {
            apex,
            axis,
            half_angle,
            ..
        } => {
            let (e1, e2) = perp(axis.get());
            let (s, c) = half_angle.sin_cos();
            apex + axis.get() * (v * c) + (e1 * u.cos() + e2 * u.sin()) * (v.abs() * s)
        }
        CarrierDesc::Torus {
            center, axis, ring, ..
        } => {
            let (e1, e2) = perp(axis.get());
            let r = e1 * u.cos() + e2 * u.sin();
            center
                + r * (ring.major_radius() + ring.minor_radius() * v.cos())
                + axis.get() * (ring.minor_radius() * v.sin())
        }
        CarrierDesc::Plane(_) => unreachable!(),
    }
}

fn hunt(kind: usize, seed: u64, trials: usize) -> (f64, usize) {
    let mut rng = Rng(seed);
    let mut worst = 0.0f64;
    let mut checked = 0usize;
    for _ in 0..trials {
        let size = 10f64.powf(3.0 * rng.s());
        let o1 = Point3::new(0.0, 0.0, 0.0) + rng.v() * (size * 3.0);
        let a1 = rng.dir();
        // The second description: the first perturbed by a random
        // scale, sometimes with its axis reversed, its origin slid
        // along its axis (a cylinder's is free).
        let d = rng.scale();
        let flip = if rng.u() < 0.3 { -1.0 } else { 1.0 };
        let a2 = {
            let v = a1 + rng.v() * d;
            v * (flip / v.norm())
        };
        let r1 = size * (0.2 + rng.u());
        let r2 = r1 * (1.0 + d.min(0.02) * rng.s());
        let slide = if kind == 1 { size * 50.0 * rng.s() } else { 0.0 };
        let o2 = o1 + rng.v() * (d * size) + a2 * slide;
        let (c1, c2) = match kind {
            0 => (
                CarrierDesc::Sphere {
                    center: o1,
                    radius: r1,
                    outward: true,
                },
                CarrierDesc::Sphere {
                    center: o2,
                    radius: r2,
                    outward: true,
                },
            ),
            1 => (
                CarrierDesc::Cylinder {
                    origin: o1,
                    axis: unit(a1),
                    radius: r1,
                    outward: true,
                },
                CarrierDesc::Cylinder {
                    origin: o2,
                    axis: unit(a2),
                    radius: r2,
                    outward: true,
                },
            ),
            2 => {
                let t1 = 0.1 + 1.3 * rng.u();
                let t2 = (t1 + d * rng.s()).clamp(0.05, 1.5);
                (
                    CarrierDesc::Cone {
                        apex: o1,
                        axis: unit(a1),
                        half_angle: t1,
                        outward: true,
                    },
                    CarrierDesc::Cone {
                        apex: o2,
                        axis: unit(a2),
                        half_angle: t2,
                        outward: true,
                    },
                )
            }
            _ => {
                let m1 = r1 * (0.05 + 0.85 * rng.u());
                let m2 = m1 * (1.0 + d.min(0.02) * rng.s());
                (
                    CarrierDesc::Torus {
                        center: o1,
                        axis: unit(a1),
                        ring: geom::RingTorus::fixture(r1, m1, Tol::witness()),
                        outward: true,
                    },
                    CarrierDesc::Torus {
                        center: o2,
                        axis: unit(a2),
                        ring: geom::RingTorus::fixture(r2, m2, Tol::witness()),
                        outward: true,
                    },
                )
            }
        };
        // A ball about a point of the first carrier.
        let (u0, v0) = (
            rng.u() * std::f64::consts::TAU,
            if kind == 0 || kind == 3 {
                rng.s() * 3.0
            } else {
                rng.s() * size * 20.0
            },
        );
        let centre = point(&c1, u0, v0) + rng.v() * (size * 0.1);
        let radius = size * 10f64.powf(2.0 * rng.s());
        let reach = ball(centre, radius);
        let Some(bound) = displacement_over(&c1, &c2, reach) else {
            panic!("one kind reads a bound");
        };
        let Some(back) = displacement_over(&c2, &c1, reach) else {
            panic!("one kind reads a bound");
        };
        for _ in 0..40 {
            let (from, to, b) = if rng.u() < 0.5 {
                (&c1, &c2, bound)
            } else {
                (&c2, &c1, back)
            };
            let span = radius / size;
            let (du, dv) = (rng.s() * span.min(3.2), rng.s());
            let p = point(
                from,
                u0 + du,
                if kind == 0 || kind == 3 {
                    v0 + dv * span.min(3.2)
                } else {
                    v0 + dv * radius
                },
            );
            if (p - centre).norm() > radius {
                continue;
            }
            checked += 1;
            let true_d = dist(to, p);
            let over = true_d - b;
            let slack = 1e-9 * (size * 100.0 + true_d);
            assert!(
                over <= slack,
                "kind {kind}: true distance {true_d:e} exceeds the bound {b:e} by {over:e}\n\
                 c1 {c1:?}\nc2 {c2:?}\ncentre {centre:?} radius {radius:e} p {p:?}"
            );
            if b > 0.0 {
                worst = worst.max(true_d / b);
            }
        }
    }
    (worst, checked)
}

#[test]
fn r1_displacement_over_bounds_the_true_distance() {
    for (kind, name) in ["sphere", "cylinder", "cone", "torus"].iter().enumerate() {
        let (worst, checked) = hunt(kind, 0x9E37_79B9_7F4A_7C15 ^ (kind as u64 + 1), 20_000);
        eprintln!("[r1] {name}: {checked} points in the ball; worst true/bound = {worst:.4}");
        assert!(checked > 20_000, "{name}: the probe sampled the ball");
    }
}

// ---------------------------------------------------------------------
// Door probes: the wall fixture of `a_glued_class_is_read_whole`.
// ---------------------------------------------------------------------

use topo::test_support::{finished, prism_z};
use topo::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

fn offsets(y0: f64, slopes: impl IntoIterator<Item = f64>) -> Vec<f64> {
    let mut y = vec![y0];
    for s in slopes {
        y.push(y.last().unwrap() + s);
    }
    y
}

fn bump(t: usize, delta: f64) -> Vec<f64> {
    let up: Vec<f64> = (1..=t)
        .chain((1..t).rev())
        .map(|k| delta * k as f64)
        .collect();
    let mut y = offsets(
        0.0,
        core::iter::once(0.0)
            .chain(up.iter().copied())
            .chain(core::iter::once(0.0))
            .chain(up.iter().map(|k| -k))
            .chain(core::iter::once(0.0)),
    );
    *y.last_mut().unwrap() = 0.0;
    y
}

fn half_dome(t: usize, delta: f64) -> Vec<f64> {
    offsets(
        0.0,
        core::iter::once(0.0).chain((1..=t).map(|k| -delta * k as f64)),
    )
}

fn wall(y: &[f64], first: usize) -> (Body<f64>, Vec<FaceKey>) {
    let eps = tol().eps();
    let n = y.len() - 1;
    let mut profile: Vec<(f64, f64)> = y
        .iter()
        .enumerate()
        .map(|(i, &y)| (i as f64, y * eps))
        .collect();
    profile.push((n as f64, 1.0));
    profile.push((0.0, 1.0));
    profile.rotate_left(first);
    let prism = prism_z::<f64>(&profile, 0.0, 1.0, tol());
    let mut strips = prism.side_faces;
    strips.rotate_right(first);
    strips.truncate(n);
    (prism.body, strips)
}

/// Prints what each door says of a few walls (no assertion beyond not
/// panicking): the merge, under whatever `R1_MUTANT` is set.
#[test]
fn r1_what_the_merge_says_of_each_wall() {
    for (name, y) in [
        ("bump(3,0.1) 0.9eps", bump(3, 0.1)),
        ("bump(4,0.1) 1.6eps", bump(4, 0.1)),
        ("bump(5,0.484) 12.1eps", bump(5, 0.484)),
        ("half_dome(4,0.12)", half_dome(4, 0.12)),
        ("half_dome(5,0.1) the filed band-edge case", half_dome(5, 0.1)),
        ("half_dome(4,0.1) far end 1.0eps", half_dome(4, 0.1)),
    ] {
        let (mut body, strips) = wall(&y, 0);
        let before = body.faces().count();
        match body.merge_coplanar_faces(tol()) {
            Ok(out) => {
                let tier3 = topo::validate_geometric(&body, tol());
                eprintln!(
                    "[r1 merge] {name}: merged, {} groups, faces {before} -> {}, strips {}, tier3 ok={}",
                    out.groups.len(),
                    body.faces().count(),
                    strips.len(),
                    tier3.is_ok()
                );
            }
            Err(e) => eprintln!("[r1 merge] {name}: REFUSED {e}"),
        }
    }
}

/// A Boolean one of whose operands carries the drifting wall, the other
/// a box far from it: what the Boolean's own output merge says of the
/// wall's run, and how the refusal is typed.
#[test]
fn r1_a_boolean_over_an_operand_carrying_a_drifting_wall() {
    for (name, y) in [
        ("bump(3,0.1) 0.9eps", bump(3, 0.1)),
        ("bump(4,0.1) 1.6eps", bump(4, 0.1)),
        ("bump(5,0.484) 12.1eps", bump(5, 0.484)),
    ] {
        let (body, _) = wall(&y, 0);
        let n = y.len() - 1;
        let gate = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            finished("the wall", body.clone(), tol())
        }));
        let Ok(a) = gate else {
            eprintln!("[r1 boolean] {name}: the wall is no finished operand (the gate refused)");
            continue;
        };
        // A box standing on the wall's back half, overlapping the prism
        // away from the front wall.
        let x1 = n as f64 - 0.5;
        let profile = [(0.5, 0.5), (x1, 0.5), (x1, 2.0), (0.5, 2.0)];
        let b = finished(
            "a box",
            prism_z::<f64>(&profile, 0.25, 0.75, tol()).body,
            tol(),
        );
        let blocks = [a, b];
        let members: Vec<topo::NaryMember<'_, f64>> = blocks
            .iter()
            .zip(0..)
            .map(|(body, rank)| topo::NaryMember { body, rank })
            .collect();
        let run = topo::nary_boolean(
            topo::NaryOp::Union,
            &members,
            topo::SweepStrategy::Realized,
            tol(),
        );
        match &run.end {
            topo::NaryEnd::Refused(topo::NaryRefusal::Step { member, error }) => eprintln!(
                "[r1 boolean] {name}: step {member} REFUSED kind={:?} ladder={:?}\n    text: {error}",
                error.kind(),
                error.refusal()
            ),
            other => eprintln!(
                "[r1 boolean] {name}: end = {}",
                format!("{other:?}").chars().take(300).collect::<String>()
            ),
        }
    }
}

/// The lever scene of `a_fold_step_reads_the_faces_it_moves_against_the_kept_record`
/// at several lengths of C: how the step's refusal is typed and how it
/// stands to a ladder.
#[test]
fn r1_the_fold_steps_refusal_kind_and_standing() {
    let tol = tol();
    let s = -0.4 * tol.eps();
    let z = |x: f64| if x <= 1.0 { 1.0 } else { 1.0 - s * (x - 1.0) };
    for len in [1.0, 3.0, 30.0] {
        let slab = |x0: f64, x1: f64| {
            let profile = [(x0, 0.0), (x1, 0.0), (x1, z(x1)), (x0, z(x0))];
            finished("a slab", prism_z::<f64>(&profile, 0.0, 1.0, tol).body, tol)
        };
        let blocks = [slab(0.0, 1.0), slab(1.0, 2.0), slab(2.0, 2.0 + len)];
        let members: Vec<topo::NaryMember<'_, f64>> = blocks
            .iter()
            .zip(0..)
            .map(|(body, rank)| topo::NaryMember { body, rank })
            .collect();
        let run = topo::nary_boolean(
            topo::NaryOp::Union,
            &members,
            topo::SweepStrategy::Realized,
            tol,
        );
        match &run.end {
            topo::NaryEnd::Refused(topo::NaryRefusal::Step { member, error }) => eprintln!(
                "[r1 fold] C length {len}: step {member} REFUSED kind={:?} ladder={:?}\n    text: {error}",
                error.kind(),
                error.refusal()
            ),
            other => eprintln!(
                "[r1 fold] C length {len}: end = {}",
                format!("{other:?}").chars().take(160).collect::<String>()
            ),
        }
    }
}
