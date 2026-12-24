//! **Random rods through the donut's tube under ∖ and ∩** — a
//! counterexample search for a wrong body. Each rod passes through a
//! point `p` drawn inside the tube, so `p` lies in both operands: a
//! body `donut ∩ rod` answers must hold `p`, and a body either
//! subtract answers must not, wherever `point_in_solid` reads the body
//! (it reads no torus face a marched edge trims). Any body answered must
//! also be valid at tier 3, and the volumes of `A ∖ B` and `A ∩ B` must
//! sum to `A`'s.
//!
//! Most rods refuse (the join's germ frame, the pierce door, or an
//! escalation, depending on the pose and the band); the row prints the
//! count of each refusal, which is a report and not a gate.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/boolean/",
    "crates/topo/src/chart_region.rs",
    "crates/topo/src/face_normal.rs",
    "crates/geom-brep/src/implicit.rs",
    "crates/geom-brep/src/intersect.rs",
    "crates/sweep/tests/common/",
    "crates/sweep/tests/revolve_common/",
];

use std::collections::BTreeMap;

use crate::common::operands::framed_bar;
use crate::common::revert_ops::subtract_both_orders_and_intersect;
use crate::revolve_common::{self, axis_y, validated};

use geom_core::{Affine3, Band, Point3, Tol, Vec3};
use sweep::{Revolution, revolve};
use test_utils::fuzz;
use topo::{Body, BooleanResult};

fn volume(b: &Body<f64>) -> f64 {
    measured(b).expect("an operand's volume is met")
}

/// `b`'s volume where the measurement meets its pinned resolution;
/// `None` where it stops at its floor, a bracket and not a number met.
fn measured(b: &Body<f64>) -> Option<f64> {
    let tol = Tol::witness();
    let body = topo::test_support::finished("the measured body", topo::Body::clone(b), tol);
    topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the volume integrates")
        .met()
        .ok()
        .map(|e| e.volume)
}

#[test]
fn random_rods_through_the_tube_never_answer_a_wrong_body() {
    let mut rng = fuzz::start("germ_torus_rods");
    let band = Band::linear(Tol::witness()).expect("the run's band");
    let donut = revolve(
        &validated(vec![revolve_common::donut_profile()]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .expect("the donut revolves")
    .body;
    let vol_donut = volume(&donut);
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let (mut answered, mut checked) = (0_usize, 0_usize);
    // Each rod's three ops march every tilted face's section, so 24 rods
    // at EFFORT 1 (the nightly's `CAD_FUZZ_EFFORT` raises it).
    for i in 0..fuzz::scaled(24) {
        let theta = rng.range(0.0, std::f64::consts::TAU);
        let phi = rng.range(0.0, std::f64::consts::TAU);
        let s = 0.45 * rng.unit().sqrt();
        let rho = 2.0 + s * phi.cos();
        let p = Point3::new(rho * theta.cos(), s * phi.sin(), rho * theta.sin());
        let z = rng.range(-1.0, 1.0);
        let az = rng.range(0.0, std::f64::consts::TAU);
        let q = (1.0 - z * z).sqrt();
        let mut d = Vec3::new(q * az.cos(), z, q * az.sin());
        if d.cross(Vec3::new(0.0, 1.0, 0.0)).norm() < 0.05 {
            // `framed_bar` frames its square off `ŷ`.
            d = Vec3::new(1.0, 0.1, 0.0);
        }
        let w = rng.range(1e-3, 0.1);
        let rod = framed_bar(p, d, -4.0, 4.0, w);
        let what = |op: &str| {
            format!(
                "rod {i} (p {p:?}, d {d:?}, w {w}), {op}; {}",
                fuzz::replay()
            )
        };
        let mut vols = [None; 3];
        let (mut bodies, mut p_read) = ([false; 3], [false; 3]);
        for (k, (op, r)) in subtract_both_orders_and_intersect(&donut, &rod)
            .into_iter()
            .enumerate()
        {
            let want_p = op == "A ∩ B";
            match r {
                Err(e) => {
                    let name = format!("{e:?}");
                    let name = name.split([' ', '{', '(']).next().unwrap_or("").to_string();
                    *counts.entry(name).or_default() += 1;
                }
                Ok(BooleanResult::Empty) => {
                    assert!(!want_p, "{}: empty, but p is in both operands", what(op));
                    vols[k] = Some(0.0);
                    *counts.entry("Empty".into()).or_default() += 1;
                }
                Ok(BooleanResult::Body(b)) => {
                    assert_eq!(
                        topo::validate_geometric(&b.body, Tol::witness()),
                        Ok(()),
                        "{}",
                        what(op)
                    );
                    let at_p = topo::point_in_solid(&b.body, p, band, Tol::witness());
                    // The ray lane reads no torus face a marched edge
                    // trims (`work/inside/point-in-solid-refuses-a-torus-face-bounded-by-a-spline-chord.md`):
                    // the body is then held by its tier-3 validity and
                    // the volumes below alone.
                    bodies[k] = true;
                    p_read[k] = at_p.is_ok();
                    if matches!(at_p, Err(topo::PointInSolidError::PartialTorusFace { .. })) {
                        *counts
                            .entry("p unread on a trimmed torus face".into())
                            .or_default() += 1;
                    } else {
                        assert!(
                            matches!(
                                (&at_p, want_p),
                                (Ok(topo::SolidContainment::In), true)
                                    | (Ok(topo::SolidContainment::Out), false)
                            ),
                            "{}: p must be {} the result, got {at_p:?}",
                            what(op),
                            if want_p { "in" } else { "out of" }
                        );
                    }
                    vols[k] = measured(&b.body);
                    *counts
                        .entry(
                            if vols[k].is_some() {
                                "Body"
                            } else {
                                "Body, volume unmet"
                            }
                            .into(),
                        )
                        .or_default() += 1;
                }
            }
        }
        // Each identity is held wherever both its volumes were met, so a
        // body whose `p` is unread is still held by its volume.
        let vol_rod = volume(&rod);
        let mut held = [false; 3];
        for (k, total, name) in [
            (0, vol_donut, "vol(A ∖ B) + vol(A ∩ B) = vol(A)"),
            (1, vol_rod, "vol(B ∖ A) + vol(A ∩ B) = vol(B)"),
        ] {
            if let (Some(part), Some(meet)) = (vols[k], vols[2]) {
                assert!(
                    (part + meet - total).abs() <= 1e-8 * vol_donut,
                    "{}",
                    what(name)
                );
                held[k] = true;
                held[2] = true;
            }
        }
        for k in 0..3 {
            if bodies[k] {
                answered += 1;
                if p_read[k] || held[k] {
                    checked += 1;
                }
            }
        }
    }
    println!(
        "germ_torus_rods: outcomes over every rod and op: {counts:?}; {checked} of {answered} \
         bodies held past tier 3"
    );
    // A body is held past tier 3 by `p`'s place in it or by a volume
    // identity; one whose `p` is unread and whose identities each want an
    // unmet volume (`work/orbit/a-marched-torus-bodys-volume-stops-at-its-floor.md`)
    // is held by tier 3 alone, and they stay the exception.
    assert!(
        checked * 10 >= answered * 9,
        "only {checked} of {answered} bodies held past tier 3; {}",
        fuzz::replay()
    );
}

/// **A rod's side that ends on the donut's seam leaves both torus faces read
/// there**: this rod cuts a corner off the donut's outer half, a sliver between
/// the seam's meridian, the equator and the spiric of the rod's own side. Every
/// pair of the donut less the rod that shares one of the sliver's edges is
/// embedded, asked as the at-rest gate asks a solid (`clearance::embedded`, depth
/// 40, 65,536 pairs), as built and with both operands turned and moved, the
/// donut's axis then along none of the world's. Red, `Uncertified` on the departure arm, where a meridian
/// beside a spiric is read from the one edge or from the other by nothing.
///
/// The body as built is not embedded whole yet: it is refused across the edge of a section
/// spline and nowhere else, at a corner of two such, which wants
/// `work/embedchart/a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart.md`.
/// Whatever closes that turns the last assertion over to `Embedded`.
#[test]
fn a_rods_side_ending_on_the_donuts_seam_is_embedded_beside_it() {
    beside_the_sliver(None);
}

/// [`a_rods_side_ending_on_the_donuts_seam_is_embedded_beside_it`], turned.
#[test]
fn a_turned_rods_side_ending_on_the_donuts_seam_is_embedded_beside_it() {
    let axis = Vec3::new(0.4, -0.7, 0.6).normalize();
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis, 1.1);
    let by = Vec3::new(0.3, -1.2, 0.7);
    beside_the_sliver(Some(Affine3::from_parts(turn.linear, by)));
}

fn beside_the_sliver(moved: Option<Affine3<f64>>) {
    use geom::{CurveKind, SurfaceKind};
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded};
    let tol = Tol::witness();
    let donut = revolve(
        &validated(vec![revolve_common::donut_profile()]),
        axis_y(),
        Revolution::Full,
        tol,
    )
    .expect("the donut revolves")
    .body;
    let rod = framed_bar(
        Point3::new(
            0.105_490_561_639_573_31,
            0.259_076_236_478_971_43,
            1.843_472_038_998_538,
        ),
        Vec3::new(
            -0.677_307_872_030_145_9,
            0.276_928_726_517_181_15,
            0.681_589_705_699_527_1,
        ),
        -4.0,
        4.0,
        0.041_556_976_716_430_64,
    );
    let placed = |what: &str, b: Body<f64>| {
        let b = moved.map_or_else(
            || b.clone(),
            |m| topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol)).expect("moves"),
        );
        topo::test_support::finished(what, b, tol)
    };
    let donut = placed("the donut", donut.into_body());
    let rod = placed("the rod", rod);
    let built = match topo::subtract(&donut, &rod, tol) {
        Ok(built) => built,
        Err(e) => {
            assert!(
                tol.eps() >= 1e-6 && format!("{e:?}").contains("PierceCurvature"),
                "the op builds at ε {:e}: {e:?}",
                tol.eps()
            );
            test_utils::vacuity::stood_down(
                "a rod's side on the donut's seam",
                "the op refuses a pierce's curvature at this ε",
            );
            return;
        }
    };
    let at = &built.body().expect("a body").body;
    let band = Band::linear(tol).expect("the run's band");
    let ask = |faces| {
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        };
        embedded(&at.geometric(), faces, band, budgets).verdict
    };
    let kind = |f| topo::query::face_surface_kind(at, f).expect("a face's surface");
    let shared = |f, g| topo::query::edges_between(at, f, g).unwrap_or_default();
    let faces: Vec<_> = at.faces().map(|(f, _)| f).collect();
    let beside = |f| -> Vec<_> {
        let others = faces.iter().copied().filter(move |&g| g != f);
        others.filter(|&g| !shared(f, g).is_empty()).collect()
    };
    // The sliver: the one torus face of three edges, one of them a spiric.
    let on_spiric = |f, g| {
        let kinds = shared(f, g).into_iter();
        kinds
            .filter_map(|e| topo::query::edge_carrier_kind(at, e))
            .any(|k| k == CurveKind::Spiric)
    };
    let slivers: Vec<_> = faces
        .iter()
        .copied()
        .filter(|&f| kind(f) == SurfaceKind::Torus)
        .filter(|&f| {
            let edges: usize = beside(f).iter().map(|&g| shared(f, g).len()).sum();
            edges == 3 && beside(f).iter().any(|&g| on_spiric(f, g))
        })
        .collect();
    let [sliver] = slivers[..] else {
        panic!("one sliver: {slivers:?}");
    };
    let mates = beside(sliver);
    assert!(
        mates.iter().any(|&g| kind(g) == SurfaceKind::Plane)
            && mates.iter().any(|&g| kind(g) == SurfaceKind::Torus),
        "the sliver meets a torus face on the seam and the rod's side on the spiric"
    );
    for g in mates {
        let verdict = ask(vec![sliver, g]);
        assert!(
            matches!(verdict, Embedding::Embedded),
            "the sliver and {g:?}, {:?}: {verdict:?}",
            kind(g)
        );
    }
    if moved.is_some() {
        return;
    }
    let whole = ask(faces.clone());
    let Embedding::Refused(EngineRefusal::Uncertified {
        shared: topo::clearance::SharedCell::Edge(edge),
        ..
    }) = whole
    else {
        panic!("the whole body waits for the section splines' corner: {whole:?}");
    };
    assert_eq!(
        topo::query::edge_carrier_kind(at, edge),
        Some(CurveKind::Nurbs),
        "refused across a section spline"
    );
}
