//! **One cone in both pictures, read alike**: random convex cones of three
//! to six faces about an axis, each stated as a cone of points (every ray
//! its unit point) and as a cone of directions (every ray its unit
//! direction at the exact extent 1, [`Dir::row`]), and probe directions
//! read by both ([`Cone::reads_given`]): anywhere, a hair off a face's
//! plane inside or outside its sector, and a hair off a ray.
//!
//! **What it certifies.** At exact unit reaches the direction picture is
//! the point picture's arithmetic read over extents: a probe's side of a
//! plane is its point's offset, a turn or a lead is read at the lesser of
//! two extents of 1, a cut and a probe stand at the chord's point. So
//! wherever the point picture decides a probe, the direction picture
//! decides it, and alike; a probe only the direction picture decides is
//! counted and printed. Shape 1 (a counterexample search): the seed
//! varies and is logged, and the work is a multiple of the `EFFORT` dial.

#![allow(clippy::unwrap_used)]

use super::{Cone, Dir, Reading, Sector};
use geom_core::{Band, Point3, Vec3};
use test_utils::fuzz;

#[test]
fn a_cone_reads_alike_in_both_pictures() {
    let rd = Reading::plain(Band::new(1e-9, 1.5e-9).unwrap());
    let p = Point3::origin();
    let mut rng = fuzz::start("link_dir_fuzz");
    let (mut agree, mut only_dirs, mut neither) = (0usize, 0usize, 0usize);
    let mut wrong = Vec::new();
    for _ in 0..fuzz::scaled(400) {
        let k = 3 + rng.below(4);
        let mut az: Vec<f64> = (0..k)
            .map(|i| (i as f64 + 0.15 + 0.7 * rng.unit()) * core::f64::consts::TAU / k as f64)
            .collect();
        az.sort_by(f64::total_cmp);
        let ring: Vec<Vec3<f64>> = az
            .iter()
            .map(|&t| {
                let tilt = 0.3 + 0.9 * rng.unit();
                Vec3::new(t.cos() * tilt.sin(), t.sin() * tilt.sin(), tilt.cos()).normalize()
            })
            .collect();
        let face = |i: usize| {
            (
                ring[i],
                ring[(i + 1) % k],
                ring[i].cross(ring[(i + 1) % k]).normalize(),
            )
        };
        let points: Vec<Sector<f64>> = (0..k)
            .map(|i| {
                let (a, b, outward) = face(i);
                Sector {
                    outward,
                    apex: p,
                    wedges: vec![(p + a, p + b)],
                    closed: false,
                }
            })
            .collect();
        let dirs: Vec<Sector<f64, Dir<f64>>> = (0..k)
            .map(|i| {
                let (a, b, outward) = face(i);
                Sector {
                    outward,
                    apex: p,
                    wedges: vec![(Dir::row(a), Dir::row(b))],
                    closed: false,
                }
            })
            .collect();
        let cp: Cone<f64> = Cone::of(p, points).unwrap();
        let cd: Cone<f64, Dir<f64>> = Cone::of(p, dirs).unwrap();
        for j in 0..40 {
            let q = match j % 4 {
                0 | 1 => Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                ),
                2 => {
                    let (a, b, n) = face(rng.below(k));
                    let off = [0.0, 3e-10, 1.2e-9, 4e-9, 1e-6][rng.below(5)];
                    a * rng.range(0.1, 1.3)
                        + b * rng.range(0.1, 1.3)
                        + n * (off * rng.range(-1.0, 1.0))
                }
                _ => {
                    let off = [1e-10, 2e-9, 1e-6, 1e-3][rng.below(4)];
                    ring[rng.below(k)]
                        + Vec3::new(
                            rng.range(-1.0, 1.0),
                            rng.range(-1.0, 1.0),
                            rng.range(-1.0, 1.0),
                        ) * off
                }
            };
            if q.norm() < 1e-3 {
                continue;
            }
            let u = q.normalize();
            let by_points = cp.reads_given(p + u, &[], rd).ok();
            let by_dirs = cd.reads_given(Dir::row(u), &[], rd.into()).ok();
            match (by_points, by_dirs) {
                (Some(x), Some(y)) if x == y => agree += 1,
                (None, Some(_)) => only_dirs += 1,
                (None, None) => neither += 1,
                (x, y) => wrong.push(format!(
                    "ring {ring:?} probe {u:?}: points {x:?}, directions {y:?}"
                )),
            }
        }
    }
    println!(
        "[link_dir_fuzz] agree {agree}, only the directions decide {only_dirs}, neither {neither}"
    );
    assert!(
        wrong.is_empty(),
        "{} probes the point picture decides and the direction picture does not decide alike ({}):\n{:#?}",
        wrong.len(),
        fuzz::replay(),
        &wrong[..wrong.len().min(8)]
    );
}

/// A ring of three to six unit rays about `+z`, in turn.
fn ring(rng: &mut fuzz::Rng) -> Vec<Vec3<f64>> {
    let k = 3 + rng.below(4);
    let mut az: Vec<f64> = (0..k)
        .map(|i| (i as f64 + 0.15 + 0.7 * rng.unit()) * core::f64::consts::TAU / k as f64)
        .collect();
    az.sort_by(f64::total_cmp);
    az.iter()
        .map(|&t| {
            let tilt = 0.3 + 0.9 * rng.unit();
            Vec3::new(t.cos() * tilt.sin(), t.sin() * tilt.sin(), tilt.cos()).normalize()
        })
        .collect()
}

/// A probe direction: anywhere, a hair off a face's plane, or a hair off
/// a ray.
fn probe(rng: &mut fuzz::Rng, ring: &[Vec3<f64>], j: usize) -> Vec3<f64> {
    let k = ring.len();
    match j % 4 {
        0 | 1 => Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        ),
        2 => {
            let i = rng.below(k);
            let (a, b) = (ring[i], ring[(i + 1) % k]);
            let n = a.cross(b).normalize();
            let off = [0.0, 3e-10, 1.2e-9, 4e-9, 1e-6][rng.below(5)];
            a * rng.range(0.1, 1.3) + b * rng.range(0.1, 1.3) + n * (off * rng.range(-1.0, 1.0))
        }
        _ => {
            let off = [1e-10, 2e-9, 1e-6, 1e-3][rng.below(4)];
            ring[rng.below(k)]
                + Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                ) * off
        }
    }
}

/// **One cone in both pictures, every ray at its own exact reach** (from
/// 1e-2 to 1e2, the probe at its own): wherever the point picture decides
/// a probe the direction picture decides it alike (exact reaches are the
/// base's points read over extents).
#[test]
fn a_cone_of_unequal_exact_reaches_reads_alike_in_both_pictures() {
    let rd = Reading::plain(Band::new(1e-9, 1.5e-9).unwrap());
    let p = Point3::origin();
    let mut rng = fuzz::start("link_dir_fuzz_unequal");
    let (mut agree, mut only_dirs) = (0usize, 0usize);
    let mut wrong = Vec::new();
    for _ in 0..fuzz::scaled(200) {
        let ring = ring(&mut rng);
        let k = ring.len();
        let len: Vec<f64> = (0..k).map(|_| 10f64.powf(rng.range(-2.0, 2.0))).collect();
        let face = |i: usize| {
            let j = (i + 1) % k;
            (
                ring[i] * len[i],
                ring[j] * len[j],
                ring[i].cross(ring[j]).normalize(),
            )
        };
        let points: Vec<Sector<f64>> = (0..k)
            .map(|i| {
                let (a, b, outward) = face(i);
                Sector {
                    outward,
                    apex: p,
                    wedges: vec![(p + a, p + b)],
                    closed: false,
                }
            })
            .collect();
        let dirs: Vec<Sector<f64, Dir<f64>>> = (0..k)
            .map(|i| {
                let (a, b, outward) = face(i);
                Sector {
                    outward,
                    apex: p,
                    wedges: vec![(Dir::row(a), Dir::row(b))],
                    closed: false,
                }
            })
            .collect();
        let cp: Cone<f64> = Cone::of(p, points).unwrap();
        let cd: Cone<f64, Dir<f64>> = Cone::of(p, dirs).unwrap();
        for j in 0..40 {
            let q = probe(&mut rng, &ring, j);
            if q.norm() < 1e-3 {
                continue;
            }
            let q = q.normalize() * 10f64.powf(rng.range(-2.0, 2.0));
            match (
                cp.reads_given(p + q, &[], rd).ok(),
                cd.reads_given(Dir::row(q), &[], rd.into()).ok(),
            ) {
                (Some(x), Some(y)) if x == y => agree += 1,
                (None, Some(_)) => only_dirs += 1,
                (None, None) => {}
                (x, y) => wrong.push(format!(
                    "ring {ring:?} len {len:?} q {q:?}: points {x:?}, directions {y:?}"
                )),
            }
        }
    }
    println!("[link_dir_fuzz_unequal] agree {agree}, only the directions decide {only_dirs}");
    assert!(
        wrong.is_empty(),
        "{} probes the points decide and the directions do not decide alike ({}):\n{:#?}",
        wrong.len(),
        fuzz::replay(),
        &wrong[..wrong.len().min(6)]
    );
}

/// **A decision at both bounds holds at every length between** (every
/// reach known only within `[l/3, 3l]`): where the cone of directions
/// decides a probe, the cone of points with every ray and the probe at
/// lengths inside their bounds (all from below, all from above, and
/// mixed at random) decides it no otherwise. The row for arms known
/// between two bounds: a reading taken at one bound alone, or a mint that
/// drops one, decides where a length between reads otherwise.
#[test]
fn a_decision_at_both_bounds_holds_at_every_length_between() {
    use geom_brep::LeverBounds;
    use geom_core::UnitVec3;
    use geom_core::test_support::fixture_lever;
    let rd = Reading::plain(Band::new(1e-9, 1.5e-9).unwrap());
    let p = Point3::origin();
    let mut rng = fuzz::start("link_dir_fuzz_between");
    let bounds = |l: f64| LeverBounds::Between {
        below: fixture_lever(l / 3.0),
        above: fixture_lever(l * 3.0),
    };
    let (mut decided, mut held) = (0usize, 0usize);
    let mut wrong = Vec::new();
    for _ in 0..fuzz::scaled(150) {
        let ring = ring(&mut rng);
        let k = ring.len();
        let mid: Vec<f64> = (0..k).map(|_| 10f64.powf(rng.range(-1.5, 1.5))).collect();
        let dirs: Vec<Sector<f64, Dir<f64>>> = (0..k)
            .map(|i| {
                let j = (i + 1) % k;
                let ray = |i: usize| Dir::at(UnitVec3::squared(ring[i]), bounds(mid[i]));
                Sector {
                    outward: ring[i].cross(ring[j]).normalize(),
                    apex: p,
                    wedges: vec![(ray(i), ray(j))],
                    closed: false,
                }
            })
            .collect();
        let cd: Cone<f64, Dir<f64>> = Cone::of(p, dirs).unwrap();
        let mut cones = Vec::new();
        for c in 0..5 {
            let len: Vec<f64> = (0..k)
                .map(|i| match c {
                    0 => mid[i] / 3.0,
                    1 => mid[i] * 3.0,
                    _ => mid[i] * 3f64.powf(rng.range(-1.0, 1.0)),
                })
                .collect();
            let pts: Vec<Sector<f64>> = (0..k)
                .map(|i| {
                    let j = (i + 1) % k;
                    Sector {
                        outward: ring[i].cross(ring[j]).normalize(),
                        apex: p,
                        wedges: vec![(p + ring[i] * len[i], p + ring[j] * len[j])],
                        closed: false,
                    }
                })
                .collect();
            cones.push(Cone::<f64>::of(p, pts).unwrap());
        }
        for j in 0..40 {
            let q = probe(&mut rng, &ring, j);
            if q.norm() < 1e-3 {
                continue;
            }
            let u = q.normalize();
            let lq = 10f64.powf(rng.range(-1.5, 1.5));
            let Ok(by_dirs) =
                cd.reads_given(Dir::at(UnitVec3::squared(u), bounds(lq)), &[], rd.into())
            else {
                continue;
            };
            decided += 1;
            for (c, cone) in cones.iter().enumerate() {
                let l = match c {
                    0 => lq / 3.0,
                    1 => lq * 3.0,
                    _ => lq * 3f64.powf(rng.range(-1.0, 1.0)),
                };
                match cone.reads_given(p + u * l, &[], rd).ok() {
                    Some(x) if x == by_dirs => held += 1,
                    Some(x) => wrong.push(format!(
                        "ring {ring:?} mid {mid:?} u {u:?} lq {lq} case {c}: directions {by_dirs:?}, points {x:?}"
                    )),
                    None => {}
                }
            }
        }
    }
    println!("[link_dir_fuzz_between] the directions decided {decided}; the points alike {held}");
    assert!(
        wrong.is_empty(),
        "{} readings a length between decides otherwise ({}):\n{:#?}",
        wrong.len(),
        fuzz::replay(),
        &wrong[..wrong.len().min(6)]
    );
}
