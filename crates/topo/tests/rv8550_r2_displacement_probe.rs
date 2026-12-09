//! Reviewer R2's probe of PR 8550: is `carrier_eq::displacement_over` a
//! sound upper bound on the distance between two descriptions of one
//! kind over a ball? Each row samples points of one carrier inside the
//! ball and measures their true distance to the other carrier.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::{CarrierDesc, ExtentBall};
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

struct Lcg(u64);
impl Lcg {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn sym(&mut self) -> f64 {
        2.0 * self.unit() - 1.0
    }
    fn vec(&mut self) -> Vec3<f64> {
        Vec3::new(self.sym(), self.sym(), self.sym())
    }
}

fn unit(v: Vec3<f64>) -> UnitVec3<f64> {
    UnitVec3::new(v, "rv8550 probe", band()).unwrap()
}

fn axial(p: Point3<f64>, o: Point3<f64>, a: Vec3<f64>) -> (f64, f64) {
    let d = p - o;
    let h = d.dot(a);
    ((d - a * h).norm(), h)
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
        } => (axial(p, origin, axis.get()).0 - radius).abs(),
        CarrierDesc::Cone {
            apex,
            axis,
            half_angle,
            ..
        } => {
            let (rho, h) = axial(p, apex, axis.get());
            let (s, c) = half_angle.sin_cos();
            if h * c + rho * s >= 0.0 {
                (rho * c - h * s).abs()
            } else {
                rho.hypot(h)
            }
        }
        CarrierDesc::Torus {
            center, axis, ring, ..
        } => {
            let (rho, h) = axial(p, center, axis.get());
            ((rho - ring.major_radius()).hypot(h) - ring.minor_radius()).abs()
        }
        CarrierDesc::Plane(_) => unreachable!(),
    }
}

/// A point of the carrier at chart-ish parameters `(u, v)`.
fn point(c: &CarrierDesc<f64>, u: f64, v: f64) -> Point3<f64> {
    let frame = |a: UnitVec3<f64>| a.orthonormal_basis();
    match *c {
        CarrierDesc::Sphere { center, radius, .. } => {
            let (su, cu) = u.sin_cos();
            let (sv, cv) = (v * 0.5).sin_cos();
            center + Vec3::new(cu * cv, su * cv, sv) * radius
        }
        CarrierDesc::Cylinder {
            origin,
            axis,
            radius,
            ..
        } => {
            let (x, y) = frame(axis);
            origin + (x * u.cos() + y * u.sin()) * radius + axis.get() * v
        }
        CarrierDesc::Cone {
            apex,
            axis,
            half_angle,
            ..
        } => {
            let (x, y) = frame(axis);
            let s = v.abs();
            apex + axis.get() * (s * half_angle.cos())
                + (x * u.cos() + y * u.sin()) * (s * half_angle.sin())
        }
        CarrierDesc::Torus {
            center, axis, ring, ..
        } => {
            let (x, y) = frame(axis);
            let rho = ring.major_radius() + ring.minor_radius() * v.cos();
            center + (x * u.cos() + y * u.sin()) * rho + axis.get() * (ring.minor_radius() * v.sin())
        }
        CarrierDesc::Plane(_) => unreachable!(),
    }
}

/// The worst excess of a true distance over the bound, over `n` sampled
/// balls and points of either carrier in them; with its witness.
fn worst_excess(
    rng: &mut Lcg,
    a: &CarrierDesc<f64>,
    b: &CarrierDesc<f64>,
    span: f64,
) -> (f64, String) {
    let mut worst = (f64::NEG_INFINITY, String::new());
    for _ in 0..40 {
        // A ball about a point of `a`.
        let (u0, v0) = (rng.sym() * 3.1, rng.sym() * span);
        let centre = point(a, u0, v0);
        let radius = 0.05 + rng.unit() * span;
        let ball = ExtentBall::fixture(centre, radius);
        let Some(bound) = geom_brep::carrier_eq::displacement_over(a, b, ball) else {
            panic!("one kind reads a bound");
        };
        for (from, to) in [(a, b), (b, a)] {
            for _ in 0..200 {
                let p = point(from, rng.sym() * 3.2, rng.sym() * (span + radius + 1.0));
                if (p - centre).norm() > radius {
                    continue;
                }
                let d = dist(to, p);
                let excess = d - bound;
                if excess > worst.0 {
                    worst = (
                        excess,
                        format!("d {d:e} > bound {bound:e} at {p:?}, ball {centre:?} r {radius}"),
                    );
                }
            }
        }
    }
    worst
}

fn perturb(rng: &mut Lcg, size: f64) -> (Vec3<f64>, Vec3<f64>, f64, f64) {
    (
        rng.vec() * size,
        rng.vec() * size,
        rng.sym() * size,
        rng.sym() * size,
    )
}

/// Spheres, cylinders and tori, small and gross perturbations, tilted
/// axes included: no sampled point exceeds the bound.
#[test]
fn the_bound_holds_for_spheres_cylinders_and_tori() {
    let mut rng = Lcg(0x8550_0002);
    let mut worst = (f64::NEG_INFINITY, String::new());
    for trial in 0..600 {
        let size = [1e-9, 1e-6, 1e-3, 0.1, 1.0][trial % 5];
        let o = Point3::new(rng.sym(), rng.sym(), rng.sym());
        let a0 = rng.vec();
        if a0.norm() < 0.2 {
            continue;
        }
        let (dp, da, dr, dq) = perturb(&mut rng, size);
        let (r, q) = (0.5 + rng.unit() * 2.0, 0.1 + rng.unit() * 0.3);
        let flip = if trial % 7 == 0 { -1.0 } else { 1.0 };
        let (ax1, ax2) = (unit(a0), unit((a0 + da) * flip));
        let pairs: [(CarrierDesc<f64>, CarrierDesc<f64>); 3] = [
            (
                CarrierDesc::Sphere {
                    center: o,
                    radius: r,
                    outward: true,
                },
                CarrierDesc::Sphere {
                    center: o + dp,
                    radius: (r + dr).max(0.05),
                    outward: true,
                },
            ),
            (
                CarrierDesc::Cylinder {
                    origin: o,
                    axis: ax1,
                    radius: r,
                    outward: true,
                },
                CarrierDesc::Cylinder {
                    origin: o + dp + ax2.get() * (rng.sym() * 5.0),
                    axis: ax2,
                    radius: (r + dr).max(0.05),
                    outward: true,
                },
            ),
            (
                CarrierDesc::Torus {
                    center: o,
                    axis: ax1,
                    ring: geom::RingTorus::new(r, q, band()).unwrap(),
                    outward: true,
                },
                CarrierDesc::Torus {
                    center: o + dp,
                    axis: ax2,
                    ring: geom::RingTorus::new((r + dr).max(0.45), (q + 0.3 * dq).clamp(0.05, 0.4), band())
                        .unwrap(),
                    outward: true,
                },
            ),
        ];
        for (a, b) in &pairs {
            let (excess, text) = worst_excess(&mut rng, a, b, 2.0);
            let slack = 1e-9 * (1.0 + size);
            assert!(excess <= slack, "trial {trial} size {size}: {text}");
            if excess > worst.0 {
                worst = (excess, text);
            }
        }
    }
    println!("worst excess over spheres, cylinders, tori: {worst:?}");
}

/// Cones whose axes stand within a right angle of each other.
#[test]
fn the_bound_holds_for_cones_with_axes_within_a_right_angle() {
    let mut rng = Lcg(0x8550_c0de);
    for trial in 0..400 {
        let size = [1e-9, 1e-6, 1e-3, 0.1, 0.5][trial % 5];
        let o = Point3::new(rng.sym(), rng.sym(), rng.sym());
        let a0 = rng.vec();
        if a0.norm() < 0.2 {
            continue;
        }
        let (dp, da, dt, _) = perturb(&mut rng, size);
        let t = 0.2 + rng.unit() * 1.0;
        let a = CarrierDesc::Cone {
            apex: o,
            axis: unit(a0),
            half_angle: t,
            outward: true,
        };
        let b = CarrierDesc::Cone {
            apex: o + dp,
            axis: unit(a0 + da * a0.norm()),
            half_angle: (t + 0.5 * dt).clamp(0.05, 1.5),
            outward: true,
        };
        let (excess, text) = worst_excess(&mut rng, &a, &b, 2.0);
        assert!(excess <= 1e-9 * (1.0 + size), "trial {trial} size {size}: {text}");
    }
}

/// **The counterexample**: two cones of one apex and half-angle whose
/// axes are opposite are opposite nappes, a different point set, and the
/// bound reads zero between them (`line_tilt` takes the nearer sign of
/// the axes, which is right for a cylinder's or a torus's axis LINE and
/// wrong for a cone's directed axis).
#[test]
fn the_cone_bound_reads_zero_between_opposite_nappes() {
    let apex = Point3::new(0.0, 0.0, 0.0);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let cone = |axis: Vec3<f64>| CarrierDesc::Cone {
        apex,
        axis: unit(axis),
        half_angle: 0.5,
        outward: true,
    };
    let (up, down) = (cone(z), cone(-z));
    let p = point(&up, 0.3, 1.0);
    let ball = ExtentBall::fixture(p, 0.25);
    let bound = geom_brep::carrier_eq::displacement_over(&up, &down, ball).unwrap();
    let d = dist(&down, p);
    println!("opposite nappes: bound {bound:e}, true distance {d:e} at {p:?}");
    assert!(
        bound < 1e-12 && d > 0.9,
        "the bound {bound:e} is not a bound on {d:e}"
    );
    // And tilted past a right angle, short of opposite.
    let tilted = cone(Vec3::new(0.3, 0.0, -1.0));
    let bound = geom_brep::carrier_eq::displacement_over(&up, &tilted, ball).unwrap();
    let d = dist(&tilted, p);
    println!("obtuse axes: bound {bound:e}, true distance {d:e}");
    assert!(d > bound, "obtuse axes: {d:e} against {bound:e}");
}

// ---------------------------------------------------------------------
// End to end: a bump wall as a Boolean's operand.
// ---------------------------------------------------------------------

/// A prism over `z ∈ [0, 1]` whose front wall runs through `(i, y[i]·ε)`,
/// its back wall at `y = 1` (the fixture of `a_glued_class_is_read_whole`).
fn wall(y: &[f64]) -> topo::Body<f64> {
    let tol = Tol::witness();
    let eps = tol.eps();
    let n = y.len() - 1;
    let mut profile: Vec<(f64, f64)> = y
        .iter()
        .enumerate()
        .map(|(i, &y)| (i as f64, y * eps))
        .collect();
    profile.push((n as f64, 1.0));
    profile.push((0.0, 1.0));
    topo::test_support::prism_z::<f64>(&profile, 0.0, 1.0, tol).body
}

/// The bump of `a_glued_class_is_read_whole`, crest `delta·t²` ε.
fn bump(t: usize, delta: f64) -> Vec<f64> {
    let up: Vec<f64> = (1..=t)
        .chain((1..t).rev())
        .map(|k| delta * k as f64)
        .collect();
    let mut y = vec![0.0];
    let slopes = core::iter::once(0.0)
        .chain(up.iter().copied())
        .chain(core::iter::once(0.0))
        .chain(up.iter().map(|k| -k))
        .chain(core::iter::once(0.0));
    for s in slopes {
        y.push(y.last().unwrap() + s);
    }
    *y.last_mut().unwrap() = 0.0;
    y
}

/// **A bump wall cannot be a Boolean's operand.** The finishing gate
/// refuses it: every pair of its strips is `MergeableFacesAtRest`. So
/// the public Boolean doors never see a class their operands' own
/// faces propose; the merge is the only door on it.
#[test]
fn a_bump_wall_is_no_finished_body() {
    let tol = Tol::witness();
    let got = std::panic::catch_unwind(|| {
        topo::test_support::finished("a bump wall", wall(&bump(4, 0.1)), tol)
    });
    let text = match got {
        Ok(_) => panic!("a bump wall finished"),
        Err(payload) => payload
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_default(),
    };
    println!("{}", text.chars().take(200).collect::<String>());
    assert!(text.contains("MergeableFacesAtRest"), "{text}");
}

/// **A staircase across a filled notch, through the Boolean.** A
/// U-shaped block whose two lands stand `2·h` ε apart (two records,
/// not adjacent, so the block is a finished body), united with a brick
/// filling the notch whose top stands midway. Every adjacent pair of
/// tops is within `h` ε; the middle record holds all three within `h`,
/// the end records do not once `2·h > 1`. Prints how each height ends.
#[test]
fn a_staircase_across_a_filled_notch_prints_its_end() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for h in [0.4, 0.75, 6.5] {
        let (y1, y2, ym) = (1.0, 1.0 - 2.0 * h * eps, 1.0 - h * eps);
        let u = topo::test_support::prism_z::<f64>(
            &[
                (0.0, 0.0),
                (3.0, 0.0),
                (3.0, y2),
                (2.0, y2),
                (2.0, 0.5),
                (1.0, 0.5),
                (1.0, y1),
                (0.0, y1),
            ],
            0.0,
            1.0,
            tol,
        )
        .body;
        let fill = topo::test_support::prism_z::<f64>(
            &[(1.0, 0.5), (2.0, 0.5), (2.0, ym), (1.0, ym)],
            0.0,
            1.0,
            tol,
        )
        .body;
        let a = topo::test_support::finished("the U block", u, tol);
        let b = topo::test_support::finished("the fill", fill, tol);
        for (name, order) in [("U then fill", [&a, &b]), ("fill then U", [&b, &a])] {
            let members: [topo::NaryMember<'_, f64>; 2] = [
                topo::NaryMember { body: order[0], rank: 0 },
                topo::NaryMember { body: order[1], rank: 1 },
            ];
            let run = topo::nary_boolean(
                topo::NaryOp::Union,
                &members,
                topo::SweepStrategy::Realized,
                tol,
            );
            match &run.end {
                topo::NaryEnd::Refused(topo::NaryRefusal::Step { member, error }) => println!(
                    "staircase h={h}ε, {name}: refused at member {member}: kind {:?}: {}",
                    error.kind(),
                    error.to_string().chars().take(420).collect::<String>()
                ),
                other => println!(
                    "staircase h={h}ε, {name}: {}",
                    format!("{other:?}").chars().take(200).collect::<String>()
                ),
            }
        }
    }
}
