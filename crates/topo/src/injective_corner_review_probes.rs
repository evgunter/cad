//! REVIEW PROBES of PR 9666 (review lane R2; not for merge as they stand).
//! Each row states the claim it attacks. They share the author's fixture.

use super::*;

/// Check 5's own read of `rim` on `surface` (`validate.rs`, check 5):
/// whether it keeps the edge as on the plane.
fn check5(rim: &Rim, surface: &Surface<Interval>) -> bool {
    let (carrier, (t0, t1)) = rim.arc.as_ref().unwrap();
    geom_brep::read_edge_incidence(carrier, *t0, *t1, surface, band()).is_ok()
}

/// Edge 1 from `(0, 0, lift)` along `(cos θ, sin θ, tilt)`, `θ ∈ θ₀ ± δ`,
/// `lift` an enclosure.
fn edge_tilted(delta: f64, lift: Interval, tilt: f64) -> Rim {
    let theta = Interval::from_bounds(THETA - delta, THETA + delta);
    let (s, c) = theta.sin_cos();
    Rim {
        arc: Some((
            Curve3::line(
                Point3::new(iv0(0.0), iv0(0.0), lift),
                geom_core::UnitVec3::checked(Vec3::new(c, s, iv0(tilt))),
            ),
            (iv0(0.0), iv0(1.0)),
        )),
        ..edge_one(0.0, 0.0)
    }
}

/// The corner as `present_plane` places it: the rim's end read into the
/// chart of `surface`.
fn piece_off<'a>(surface: &'a Surface<Interval>, rim: &Rim, on_plane: bool) -> Presented<'a> {
    corner_piece(
        surface,
        end_of(rim),
        Some(CornerEdge {
            edge: edge(1),
            on_plane,
        }),
    )
}

/// **Claims 1, 3, 7: with `on_plane` set by check 5's own read, no family
/// is signed whose member's corner is more than ε off that member's
/// plane.** Lifts and tilts on both sides of ε, as points and as
/// enclosures; members sampled over θ, the lift's ends and middle.
#[test]
fn probe_check5_as_the_oracle_no_signed_family_has_a_member_past_eps() {
    let surface = plane();
    let e = eps();
    let lifts = [
        (0.0, 0.0),
        (0.5 * e, 0.5 * e),
        (0.9 * e, 0.9 * e),
        (1.0 * e, 1.0 * e),
        (1.2 * e, 1.2 * e),
        (3.0 * e, 3.0 * e),
        (20.0 * e, 20.0 * e),
        (0.0, 0.9 * e),
        (0.0, 1.5 * e),
        (-0.9 * e, 0.9 * e),
        (-3.0 * e, 3.0 * e),
    ];
    let tilts = [0.0, 0.3 * e, -0.5 * e, 0.9 * e, 2.0 * e, 15.0 * e, 0.1];
    let mut signed = 0;
    let mut table = Vec::new();
    for delta in [1e-3, 0.0] {
        for (lo, hi) in lifts {
            for tilt in tilts {
                let rim = edge_tilted(delta, Interval::from_bounds(lo, hi), tilt);
                let on_plane = check5(&rim, &surface);
                let (psi, on) = built_through(&rim);
                let p = piece_off(&surface, &rim, on_plane);
                let reads = sign_on(&psi, Some(&on), &p, None, band()).is_some();
                let in_parts = corner_on_its_edge(&psi, &on, &p, (Side::XLo, Side::YLo), band());
                // The worst member: θ over the box, the lift at its ends.
                let mut worst = 0.0_f64;
                for k in 0..=8 {
                    let theta = THETA - delta + 2.0 * delta * f64::from(k) / 8.0;
                    for lift in [lo, 0.5 * (lo + hi), hi] {
                        let d = Vec3::new(theta.cos(), theta.sin(), tilt);
                        let d = d * (1.0 / d.norm());
                        let a = across();
                        let m = Vec3::new(a.x, a.y, 1.0);
                        let n = m - d * (m.dot(d) / d.dot(d));
                        let q = Vec3::new(0.5 * d.x, 0.5 * d.y, lift + 0.5 * d.z);
                        let c = Vec3::new(d.x, d.y, 0.0);
                        worst = worst.max((n.dot(c - q) / n.norm()).abs());
                    }
                }
                table.push(format!(
                    "δ {delta:e} lift [{:.1},{:.1}]ε tilt {:.1e}ε: check5 {on_plane} parts {in_parts} signed {reads} worst member {:.3}ε",
                    lo / e, hi / e, tilt / e, worst / e
                ));
                if reads {
                    signed += 1;
                    assert!(
                        worst <= e * (1.0 + 1e-6),
                        "SIGNED with a member {worst:e} off its plane: {}",
                        table.last().unwrap()
                    );
                }
                assert!(
                    !in_parts || on_plane,
                    "read in parts without check 5: {}",
                    table.last().unwrap()
                );
            }
        }
    }
    println!("{}", table.join("\n"));
    assert!(signed > 0, "no family signed: the probe is vacuous");
}

/// **Claim 6: only the rectangle's origin is read in parts.** The other
/// three corners, a rectangle that does not start at zero, a chart map
/// and a carrier separator are each refused by the gate; and through
/// `sign_on` a far corner asked as the zero is not signed.
#[test]
fn probe_only_the_origin_corner_is_read_in_parts() {
    let surface = plane();
    let rim = edge_one(1e-3, 0.0);
    let (psi, on) = built_through(&rim);
    let p = piece_off(&surface, &rim, true);
    assert!(corner_on_its_edge(&psi, &on, &p, (Side::XLo, Side::YLo), band()));
    for corner in [
        (Side::XHi, Side::YLo),
        (Side::XLo, Side::YHi),
        (Side::XHi, Side::YHi),
    ] {
        assert!(
            !corner_on_its_edge(&psi, &on, &p, corner, band()),
            "{corner:?} is not the origin"
        );
    }
    let moved = Presented {
        x: (0.25, 1.0),
        cache: Cache::default(),
        ..piece_off(&surface, &rim, true)
    };
    assert!(
        !corner_on_its_edge(&psi, &on, &moved, (Side::XLo, Side::YLo), band()),
        "a rectangle that starts off zero has its low corner off the origin"
    );
    assert!(sign_on(&psi, Some(&on), &moved, None, band()).is_none());
    let far = Presented {
        zero: Zero::Point(Side::XHi, Side::YLo, vertex(1)),
        cache: Cache::default(),
        ..piece_off(&surface, &rim, true)
    };
    assert!(
        sign_on(&psi, Some(&on), &far, None, band()).is_none(),
        "the far corner, 0.1 m off the plane's line, asked as the zero is not signed"
    );
    let charted = Presented {
        map: Map::Chart,
        cache: Cache::default(),
        ..piece_off(&surface, &rim, true)
    };
    assert!(!corner_on_its_edge(&psi, &on, &charted, (Side::XLo, Side::YLo), band()));
    let Psi::Linear { n, q } = psi else {
        unreachable!()
    };
    let carrier = Psi::Carrier(Implicit::Plane {
        o: q,
        n,
    });
    assert!(!corner_on_its_edge(&carrier, &on, &p, (Side::XLo, Side::YLo), band()));
}

/// **Claim 9, my mutant: the frame's slack is read over `|n|`.** The
/// production plane's `n` is a unit direction less its part along the
/// line, so `|n| ≤ 1`; the author's fixture has `|n| = √2`. Here `m` is
/// `10⁻³` long: the slack row's far frame, several ε of slack, must still
/// refuse.
#[test]
fn probe_the_frame_slack_is_a_distance_under_a_short_normal() {
    let w = 4e-3 * eps().sqrt();
    let surface = plane_at((-1e5, -1e5), w);
    for delta in [1e-3, 0.0] {
        let rim = edge_one(delta, 0.0);
        let a = across();
        let m = Vec3::new(1e-3 * a.x, 1e-3 * a.y, 1e-3).map(iv0);
        let (psi, built) = through_one_line::plane(&rim, m).unwrap();
        let on = On {
            edges: vec![rim.key],
            vertices: rim.ends.to_vec(),
            whole: true,
            built: Some(built),
            ..On::default()
        };
        let p = piece_off(&surface, &rim, true);
        assert!(
            sign_on(&psi, Some(&on), &p, None, band()).is_none(),
            "δ {delta}: several ε of frame slack under a normal 1.4e-3 long is not signed"
        );
    }
}

/// **Claim 7: a frame far from orthonormal as read.** Leg enclosures from
/// `10⁻³` to past the whole leg: never signed over the family.
#[test]
fn probe_a_frame_read_far_from_orthonormal_is_never_signed() {
    for w in [1e-3, 0.05, 0.3, 0.9, 1.5] {
        for origin in [(-0.5, -1.0), (-1e5, -1e5), (0.3, 0.2)] {
            let surface = plane_at(origin, w);
            let rim = edge_one(1e-3, 0.0);
            let (psi, on) = built_through(&rim);
            let p = piece_off(&surface, &rim, true);
            assert!(
                !corner_on_its_edge(&psi, &on, &p, (Side::XLo, Side::YLo), band()),
                "w {w}, origin {origin:?}: the frame's slack is past ε"
            );
            assert!(sign_on(&psi, Some(&on), &p, None, band()).is_none());
        }
    }
}

/// **Claim 2: the chain-of-lines plane carries no provenance, and the
/// one-line plane does**, read off `planes_through` itself is not built
/// here (it needs two pieces); this row pins only the type: an `On` with
/// no provenance is never read in parts whatever it lists.
#[test]
fn probe_no_provenance_no_read_whatever_is_listed() {
    let surface = plane();
    let rim = edge_one(1e-3, 0.0);
    let (psi, on) = built_through(&rim);
    let p = piece_off(&surface, &rim, true);
    let unbuilt = On { built: None, ..on };
    assert!(!corner_on_its_edge(&psi, &unbuilt, &p, (Side::XLo, Side::YLo), band()));
}

/// **Claim 8: an `f64` and an `Interval` prism asked whole, the read on
/// and off** (`REVIEW_MUTANT=off`): the verdict and receipt are printed
/// for a diff, with how often the read in parts was asked and fired.
#[test]
fn probe_f64_and_interval_prisms_with_the_read_on_and_off() {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};
    use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
    use std::sync::atomic::Ordering::Relaxed;
    let tol = Tol::witness();
    let profiles: [(&str, Vec<(f64, f64)>); 3] = [
        ("box", vec![(0.0, 0.0), (0.4, 0.0), (0.4, 0.3), (0.0, 0.3)]),
        ("acute", vec![(0.0, 0.0), (0.5, 0.0), (0.1, 0.2)]),
        (
            "ell",
            vec![
                (0.0, 0.0),
                (0.4, 0.0),
                (0.4, 0.1),
                (0.1, 0.1),
                (0.1, 0.3),
                (0.0, 0.3),
            ],
        ),
    ];
    macro_rules! ask {
        ($t:ty, $name:expr, $profile:expr, $turned:expr) => {{
            let turned: bool = $turned;
            let mut body = crate::Body::<$t>::new();
            prism_ops(
                &mut body,
                $profile,
                (0.0, 0.25),
                |x, y, z| {
                    let q = if turned {
                        crate::test_support_meeting::Pose::turn(
                            "turned",
                            [1.0, 2.0, 3.0],
                            0.7,
                            [10.0, -20.0, 30.0],
                        )
                        .at([x, y, z])
                    } else {
                        Point3::new(x, y, z)
                    };
                    Point3::new(
                        <$t as geom_core::Real>::from_f64(q.x),
                        <$t as geom_core::Real>::from_f64(q.y),
                        <$t as geom_core::Real>::from_f64(q.z),
                    )
                },
                FaceGeometry::Certified,
                tol,
            );
            describe_as_intersections(&mut body, tol);
            let g = crate::geometric(&body, tol).expect("geometric");
            let (a0, f0) = (
                super::super::review_probe::ASKED.load(Relaxed),
                super::super::review_probe::FIRED.load(Relaxed),
            );
            let report = embedded(
                &g,
                body.faces().map(|(k, _)| k).collect(),
                band(),
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                },
            );
            println!(
                "PROBE8 {} {} turned={} asked={} fired={} verdict={:?} receipt={:?}",
                stringify!($t),
                $name,
                turned,
                super::super::review_probe::ASKED.load(Relaxed) - a0,
                super::super::review_probe::FIRED.load(Relaxed) - f0,
                report.verdict,
                report.receipt
            );
        }};
    }
    for (name, profile) in &profiles {
        for turned in [false, true] {
            ask!(f64, name, profile, turned);
            ask!(Interval, name, profile, turned);
        }
    }
}

/// **End to end: an `Interval` prism whose vertices are enclosures `w`
/// wide, asked whole** (the wiring check 5 → `Tier3Facts::on_plane` →
/// `present_plane` → the gate, which no row of the PR runs). Printed per
/// `w`: whether tier 3 holds the body, how many (face, edge) facts it
/// kept, how often the read in parts was asked and fired, the verdict.
#[test]
fn probe_an_interval_prism_of_wide_vertices_end_to_end() {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};
    use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
    use std::sync::atomic::Ordering::Relaxed;
    let tol = Tol::witness();
    let profile = [(0.0, 0.0), (0.5, 0.0), (0.1, 0.2)];
    for turned in [false, true] {
        for w in [0.0, 1e-13, 1e-11, 2e-11, 4e-11, 6e-11, 8e-11, 9e-11, 1e-10] {
            let run = || {
            let mut body = crate::Body::<Interval>::new();
            prism_ops(
                &mut body,
                &profile,
                (0.0, 0.25),
                |x, y, z| {
                    let q = if turned {
                        crate::test_support_meeting::Pose::turn(
                            "turned",
                            [1.0, 2.0, 3.0],
                            0.7,
                            [10.0, -20.0, 30.0],
                        )
                        .at([x, y, z])
                    } else {
                        Point3::new(x, y, z)
                    };
                    let wide = |c: f64| Interval::from_bounds(c - w, c + w);
                    Point3::new(wide(q.x), wide(q.y), wide(q.z))
                },
                FaceGeometry::Certified,
                tol,
            );
            describe_as_intersections(&mut body, tol);
            let g = match crate::geometric(&body, tol) {
                Ok(g) => g,
                Err(e) => {
                    println!(
                        "PROBE-E2E turned={turned} w={w:e}: not geometric ({} errors, first {:?})",
                        e.len(),
                        e.first().map(|x| format!("{x:?}").chars().take(60).collect::<String>())
                    );
                    return;
                }
            };
            let kept: usize = body.faces().map(|(f, _)| g.facts().on_plane(f).len()).sum();
            let uses: usize = body.faces().count();
            let (a0, f0) = (
                super::super::review_probe::ASKED.load(Relaxed),
                super::super::review_probe::FIRED.load(Relaxed),
            );
            let report = embedded(
                &g,
                body.faces().map(|(k, _)| k).collect(),
                band(),
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                },
            );
            println!(
                "PROBE-E2E turned={turned} w={w:e}: faces {uses} on_plane facts {kept} asked={} fired={} verdict={:?} receipt={:?}",
                super::super::review_probe::ASKED.load(Relaxed) - a0,
                super::super::review_probe::FIRED.load(Relaxed) - f0,
                report.verdict,
                report.receipt
            );
            };
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).is_err() {
                println!("PROBE-E2E turned={turned} w={w:e}: the fixture's mint refused the body");
            }
        }
    }
}

/// **Claim 8, pressed: an `f64` prism placed far from the origin**, where
/// a coordinate's rounding nears ε and the value read is wide: whether
/// the read in parts is then asked and fires at `f64`, and the verdict
/// with it on and off.
#[test]
fn probe_an_f64_prism_far_from_the_origin_with_the_read_on_and_off() {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};
    use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
    use std::sync::atomic::Ordering::Relaxed;
    let tol = Tol::witness();
    let profile = [(0.0, 0.0), (0.5, 0.0), (0.1, 0.2)];
    for far in [0.0, 10.0, 100.0, 300.0] {
        for turned in [false, true] {
            let mut body = crate::Body::<f64>::new();
            prism_ops(
                &mut body,
                &profile,
                (0.0, 0.25),
                |x, y, z| {
                    let q = if turned {
                        crate::test_support_meeting::Pose::turn(
                            "turned",
                            [1.0, 2.0, 3.0],
                            0.7,
                            [0.0, 0.0, 0.0],
                        )
                        .at([x, y, z])
                    } else {
                        Point3::new(x, y, z)
                    };
                    Point3::new(q.x + far, q.y - 0.7 * far, q.z + 0.3 * far)
                },
                FaceGeometry::Certified,
                tol,
            );
            describe_as_intersections(&mut body, tol);
            let g = match crate::geometric(&body, tol) {
                Ok(g) => g,
                Err(e) => {
                    println!(
                        "PROBE-FAR far={far:e} turned={turned}: not geometric ({} errors, first {:?})",
                        e.len(),
                        e.first().map(|x| format!("{x:?}").chars().take(70).collect::<String>())
                    );
                    continue;
                }
            };
            let (a0, f0) = (
                super::super::review_probe::ASKED.load(Relaxed),
                super::super::review_probe::FIRED.load(Relaxed),
            );
            let report = embedded(
                &g,
                body.faces().map(|(k, _)| k).collect(),
                band(),
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                },
            );
            println!(
                "PROBE-FAR far={far:e} turned={turned}: asked={} fired={} verdict={:?} receipt={:?}",
                super::super::review_probe::ASKED.load(Relaxed) - a0,
                super::super::review_probe::FIRED.load(Relaxed) - f0,
                report.verdict,
                report.receipt
            );
        }
    }
}
