//! PR 3 adversarial review — consumer-side probes: DegenerateSection
//! honesty (target 3), degenerate/miss cases (target 10), the tier-3
//! description gap exploited as a consumer (target 9), carve leak
//! audit (target 7), and the single-solid gate (judgment call b).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{brick, prism};
use geom_core::Tol;
use geom_core::{Point3, Vec3};
use topo::{
    Body, JoinError, SplitError, SplitPart, SplitPlane, mass_properties, plane_section, split,
    validate_closed, validate_geometric,
};

fn plane_y(c: f64) -> SplitPlane<f64> {
    topo::test_support::split_plane(
        Point3::new(0.0, c, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        geom_core::Tol::witness(),
    )
}

fn body_of<T: topo::AtRestPolicy>(part: &SplitPart<T>) -> &Body<T> {
    part.body().expect("side has material")
}

/// Referential integrity both ways: every entity's geometry key
/// resolves (no geometry removed while referenced — the carve's
/// shared-key hazard), and every geometry arena entry is referenced
/// by a surviving entity (no orphan leaks).
fn audit_geometry(body: &Body<f64>) {
    for (_, v) in body.vertices() {
        assert!(body.get_point(v.point).is_some(), "dangling point key");
    }
    for (_, e) in body.edges() {
        assert!(body.get_curve_geom(e.curve).is_some(), "dangling curve key");
    }
    for (fk, _) in body.faces() {
        assert!(body.face_surface(fk).is_ok(), "dangling surface key");
    }
    let mut live_p: Vec<_> = body.vertices().map(|(_, v)| v.point).collect();
    live_p.sort();
    for (k, _) in body.points() {
        assert!(live_p.binary_search(&k).is_ok(), "orphan point {k:?}");
    }
    let mut live_c: Vec<_> = body.edges().map(|(_, e)| e.curve).collect();
    live_c.sort();
    for (k, _) in body.curves() {
        assert!(live_c.binary_search(&k).is_ok(), "orphan curve {k:?}");
    }
    // Surfaces are kept alive by faces AND by edge descriptions (the
    // carve rule: an intrinsic or chart description on a surviving
    // edge must never dangle — with D6's native descriptions this lane
    // is now live on every split result).
    let mut live_s: Vec<_> = body.faces().map(|(_, f)| f.surface).collect();
    for (_, e) in body.edges() {
        if let Some(topo::CurveGeom::Certified(c)) = body.get_curve_geom(e.curve) {
            match c.description() {
                geom_brep::EdgeDescription::Intersection { pair, .. }
                | geom_brep::EdgeDescription::TangentIntersection { pair, .. }
                | geom_brep::EdgeDescription::OnPair { pair } => {
                    live_s.extend(pair.keys());
                }
                geom_brep::EdgeDescription::Chart(c) => live_s.push(c.surface),
                geom_brep::EdgeDescription::Scaffold(_) => {}
            }
        }
    }
    live_s.sort();
    for (k, _) in body.described_surfaces() {
        assert!(live_s.binary_search(&k).is_ok(), "orphan surface {k:?}");
    }
    // Topological references resolve too (dangling shell/loop keys).
    for (_, f) in body.faces() {
        assert!(body.get_shell(f.shell).is_some());
        assert!(body.get_loop(f.outer).is_some());
        for &r in &f.rings {
            assert!(body.get_loop(r).is_some());
        }
    }
    for (_, he) in body.half_edges() {
        assert!(body.get_loop(he.parent_loop).is_some());
        assert!(body.get_edge(he.edge).is_some());
        assert!(body.get_vertex(he.start).is_some());
    }
}

/// Target 7: the carve must neither leak orphans nor drop shared-key
/// geometry still referenced by the kept side — audited on all four
/// result bodies of two different splits (generic + the notched
/// multi-shell landing).
#[test]
fn carve_leaves_no_orphans_and_no_dangling_keys() {
    let fx = prism::<f64>(
        &[(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (2.0, 3.0), (0.0, 2.0)],
        1.0,
        Tol::witness(),
    );
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let r = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    audit_geometry(body_of(&r.above));
    audit_geometry(body_of(&r.below));

    let notched = &[
        (0.0, 0.0),
        (8.0, 0.0),
        (8.0, 2.0),
        (7.0, 1.0),
        (6.0, 1.0),
        (5.0, 2.0),
        (4.0, 1.0),
        (3.0, 2.0),
        (0.0, 2.0),
    ];
    let fx = prism::<f64>(notched, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let r = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    audit_geometry(body_of(&r.above));
    audit_geometry(body_of(&r.below));
}

/// Target 3a: a genuinely tiny-but-real section (a needle apex only
/// 1e-4 above the plane) must NOT be swallowed by the zero-area net —
/// the split succeeds and the sliver's volume is right.
#[test]
fn tiny_real_sliver_not_wrongly_refused() {
    let h = 1.0e-4;
    let fx = prism::<f64>(
        &[(0.0, 0.0), (4.0, 0.0), (2.0, 1.0 + h)],
        1.0,
        Tol::witness(),
    );
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let r = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    let (above, below) = (body_of(&r.above), body_of(&r.below));
    assert_eq!(validate_closed(above), Ok(()));
    assert_eq!(validate_closed(below), Ok(()));
    // The sliver: a similar triangle scaled by h/(1+h) in both profile
    // axes, depth 1: V = (1/2)·4·(1+h)·(h/(1+h))² ≈ 2h²/(1+h).
    let va = mass_properties(
        &topo::test_support::finished("the measured body", (above).clone(), Tol::witness()),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap()
    .met()
    .expect("the pinned resolution is met")
    .volume;
    let expect = 2.0 * h * h / (1.0 + h);
    assert!(
        (va - expect).abs() <= 1e-6 * expect,
        "sliver volume {va} vs {expect}"
    );
    // And the section query agrees: one tiny region.
    let s = plane_section(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    assert_eq!(s.regions.len(), 1);
}

/// Target 3b: a wall whose thickness sits inside the ambiguity band
/// `(ε, K·ε)` splits, or refuses typed as what is undecided of it: never
/// misclassified as the zero-area DegenerateSection. (If the fixture
/// itself refuses to build at this ε, that is the same honest posture one
/// stage earlier: the test accepts it.)
#[test]
fn in_band_section_is_not_misclassified() {
    let eps = geom_core::Tol::witness().get().eps;
    let t = 5.0 * eps; // inside (ε, 10ε)
    let profile = [(2.0, 0.0), (2.0 + t, 0.0), (2.0 + t, 2.0), (2.0, 2.0)];
    let built = std::panic::catch_unwind(|| prism::<f64>(&profile, 1.0, Tol::witness()));
    let Ok(fx) = built else {
        eprintln!("in-band probe: fixture build refused at ε={eps}");
        return; // build-stage refusal: honest, earlier.
    };
    match split(
        &topo::test_support::finished("the operand", fx.body.clone(), Tol::witness()),
        &plane_y(1.0),
        Tol::witness(),
    ) {
        Err(SplitError::Join(JoinError::DegenerateSection { .. })) => {
            panic!("in-band sliver MISCLASSIFIED as zero-area tangency");
        }
        Err(e) => eprintln!(
            "in-band probe: typed refusal {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
        Ok(cut) => {
            for (side, part) in [("above", &cut.above), ("below", &cut.below)] {
                assert_eq!(
                    validate_geometric(body_of(part), Tol::witness()),
                    Ok(()),
                    "{side}"
                );
            }
        }
    }
}

/// Target 10: plane touching the body at exactly ONE vertex (a tilted
/// plane through a cube corner): typed Empty on the far side, the
/// whole body on the other, and `plane_section` reports zero polygons.
#[test]
fn vertex_only_contact_is_typed_empty() {
    let fx = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
    let fx = topo::test_support::finished("the fx", fx, Tol::witness());
    let s3 = 3.0f64.sqrt();
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(-1.0 / s3, -1.0 / s3, -1.0 / s3),
        geom_core::Tol::witness(),
    );
    let r = split(&fx, &plane, Tol::witness()).unwrap();
    assert!(matches!(r.above, SplitPart::Empty));
    let below = body_of(&r.below);
    assert_eq!(validate_closed(below), Ok(()));
    assert_eq!(below.vertices().count(), fx.vertices().count());
    let s = plane_section(&fx, &plane, Tol::witness()).unwrap();
    assert!(s.regions.is_empty());
    assert!(s.u_ref.is_none());
}

/// Target 9, RESOLVED (M3 PR 6a, D6): split results carry honest
/// `Intersection` descriptions natively (minted at section-face
/// promotion from the two known parent surfaces), so tier 3
/// (`validate_geometric`) passes OUT OF THE BOX — the gap this test
/// originally witnessed ("the acceptance suite reaches tier 3 only
/// through a tests/common-only upgrade helper") is closed, and the
/// helper is retired. This test now pins the closure from the
/// consumer's seat.
#[test]
fn tier3_needs_upgrade_pass_consumers_lack() {
    let fx = prism::<f64>(
        &[(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (2.0, 3.0), (0.0, 2.0)],
        1.0,
        Tol::witness(),
    );
    let r = split(
        &topo::test_support::finished("the operand", fx.body.clone(), Tol::witness()),
        &plane_y(1.0),
        Tol::witness(),
    )
    .unwrap();
    let above = body_of(&r.above);
    assert_eq!(validate_closed(above), Ok(()), "tier 2 at rest holds");
    assert!(
        mass_properties(
            &topo::test_support::finished("the measured body", (above).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .is_ok(),
        "mass props work"
    );
    assert_eq!(
        validate_geometric(above, Tol::witness()),
        Ok(()),
        "tier 3 accepts split output as shipped (D6: native descriptions)"
    );
}

/// **A two-solid body splits whole**: `split` takes bodies, so both
/// prisms are cut and each side holds one solid per piece, as
/// `plane_section` slices both into two regions.
#[test]
fn a_two_solid_body_splits_whole_like_its_section() {
    let mut body = Body::<f64>::new();
    add_quad_prism(&mut body, 0.0);
    add_quad_prism(&mut body, 10.0);
    assert_eq!(body.solids().count(), 2);
    assert_eq!(validate_closed(&body), Ok(()));
    common::describe_as_intersections(&mut body, Tol::witness());
    let body = common::finished("the two prisms", body, Tol::witness());
    let r = split(&body, &plane_y(1.0), Tol::witness()).expect("both prisms split");
    for side in [&r.above, &r.below] {
        let side = side.body().expect("each side holds material");
        assert_eq!(side.solids().count(), 2, "one solid per piece");
        assert_eq!(validate_closed(side), Ok(()));
    }
    let s = plane_section(&body, &plane_y(1.0), Tol::witness()).unwrap();
    assert_eq!(s.regions.len(), 2);
}

/// `plane_section`'s outlines wind counter-clockwise in `(u, v)`: each
/// outline's shoelace area over its corners is positive.
#[test]
fn plane_section_outlines_wind_counter_clockwise() {
    let notched = &[
        (0.0, 0.0),
        (8.0, 0.0),
        (8.0, 2.0),
        (7.0, 1.0),
        (6.0, 1.0),
        (5.0, 2.0),
        (4.0, 1.0),
        (3.0, 2.0),
        (0.0, 2.0),
    ];
    let fx = prism::<f64>(notched, 1.0, Tol::witness());
    let s = plane_section(
        &topo::test_support::finished("the operand", fx.body.clone(), Tol::witness()),
        &plane_y(1.0),
        Tol::witness(),
    )
    .unwrap();
    assert_eq!(s.regions.len(), 3);
    let mut signs = Vec::new();
    for poly in s.regions.iter().map(|r| &r.outline) {
        let mut twice = 0.0;
        for i in 0..poly.uv().len() {
            let a = poly.uv()[i];
            let b = poly.uv()[(i + 1) % poly.uv().len()];
            twice += a.x * b.y - b.x * a.y;
        }
        signs.push(twice.signum());
    }
    assert_eq!(signs, [1.0; 3], "every outline counter-clockwise");
}

/// A 2×2×1 quad prism (x offset by `x0`, spanning y ∈ [0, 2]) added as
/// a NEW solid of `body`: [`common::prism_ops`] into an existing body,
/// without the description step.
///
/// **The `&mut Body` seat is what this needs and [`common::prism`] has
/// not got** — `prism` mints its own body and returns it, so it cannot
/// seed a second solid into one at all, and seeding two is the whole of
/// the single-solid gate's operand. Skipping the description step is
/// incidental to that: nothing below reads a description.
fn add_quad_prism(body: &mut Body<f64>, x0: f64) {
    let profile = [(x0, 0.0), (x0 + 2.0, 0.0), (x0 + 2.0, 2.0), (x0, 2.0)];
    common::prism_ops(
        body,
        &profile,
        (0.0, 1.0),
        Point3::new,
        common::FaceGeometry::Certified,
        Tol::witness(),
    );
}

/// **A cut across a spline wall refuses at the carrier gate**, before
/// there is a section whose edge the join could refuse.
#[test]
fn a_spline_section_edge_never_reaches_the_join() {
    use topo::splitting::SplitReduceError;
    use topo::test_support::{barrel_solid, straight_barrel};
    let tol = Tol::witness();
    let wall = topo::test_support::finished(
        "the wall",
        barrel_solid(&straight_barrel(), (0.2, 0.7), tol),
        tol,
    );
    let zs: Vec<f64> = wall.vertex_points().map(|(_, p)| p.z).collect();
    let lo = zs.iter().copied().fold(f64::MAX, f64::min);
    let hi = zs.iter().copied().fold(f64::MIN, f64::max);
    for z in [lo, 0.5 * (lo + hi), hi] {
        let plane = topo::test_support::split_plane(Point3::new(0.0, 0.0, z), Vec3::unit_z(), tol);
        let got = split(&wall, &plane, tol).map(|_| ());
        assert!(
            matches!(
                got,
                Err(SplitError::Reduce(
                    SplitReduceError::CurvedBooleanUnsupported { .. }
                        | SplitReduceError::CurvedEdgeUnsupported { .. }
                ))
            ),
            "{z}: {got:?}"
        );
    }
}
