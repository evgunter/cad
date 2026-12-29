//! M5 PR 9 (C12.2): the second-order sector lane, end to end on the
//! tangent-plane graze — the configuration whose first-order sector
//! data ties everywhere along the contact ruling.
//!
//! The fixture is PR 5's extruded disc (two half-walls sharing one
//! cylinder surface, meridian ruling edges at (±0.5, 0)) split by the
//! VERTICAL TANGENT plane x = 0.5: the plane contains the meridian
//! edge, both rim arcs depart exactly in-plane (the first-order
//! departure trilean honestly returns On), and the wall faces' local
//! normals are plane-parallel at the ON vertices (the old
//! `TangencyUnsupported` door). The second-order lane classifies it:
//! the arcs curve definitely toward Below, the walls definitely bend
//! off the plane and into their material, and the whole cylinder lands
//! Below, never refusing at the first-order tie.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use geom_core::{Point2, Point3, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::{Extrusion, extrude};
use topo::Body;
use topo::construction::Construct;
use topo::splitting::{SplitReduceError, split};

/// The PR 5 disc: two half-circle arcs (bulge 1), radius 0.5 —
/// extrudes to a cylinder whose two wall faces share ONE cylinder
/// surface, with meridian ruling edges at (±0.5, 0).
fn cylinder_body() -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(-0.5, 0.0), 1.0),
        (Point2::new(0.5, 0.0), 1.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    extrude(
        &profile,
        Extrusion::straight(1.0, ExtrudeSide::Along),
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// A half-round nose of radius 0.5 whose tip is at x = 0.5, a meridian edge
/// down it, on a block whose foot runs out below it to x = 1.
fn nose_over_a_foot() -> Body<f64> {
    let quarter = (core::f64::consts::PI / 8.0).tan();
    let corners = [
        ((-2.0, -2.0), 0.0),
        ((1.0, -2.0), 0.0),
        ((1.0, -1.5), 0.0),
        ((0.0, -1.5), 0.0),
        ((0.0, -0.5), quarter),
        ((0.5, 0.0), quarter),
        ((0.0, 0.5), 0.0),
        ((-2.0, 0.5), 0.0),
    ];
    let corners = corners.map(|((x, y), bulge)| (Point2::new(x, y), bulge));
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(corners.to_vec())])
        .validate(Tol::witness())
        .unwrap();
    let up = Extrusion::straight(1.0, ExtrudeSide::Along);
    extrude(&profile, up, Tol::witness())
        .unwrap()
        .body
        .into_body()
}

/// **A plane that grazes a wall and cuts the body elsewhere** reads the graze
/// past first order: a body all on one side of its plane reads no touch.
#[test]
fn the_tangent_graze_resolves_past_first_order() {
    // The old doors must NOT fire: no TangencyUnsupported (the wall
    // definitely bends off the plane — tangent_sector_osculation),
    // no ConsecutiveOnSectors (the arcs' in-plane departures resolve
    // at second order — conic_bend_side), no SliverSector on
    // those predicates.
    use geom_core::k_stats::Bracket;
    let body = nose_over_a_foot();
    let body = sweep::test_support::finished("the body", body, Tol::witness());
    let plane = topo::test_support::split_plane(
        Point3::new(0.5, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        geom_core::Tol::witness(),
    );
    let bracket = Bracket::open();
    let out = split(&body, &plane, Tol::witness());
    let v = bracket.finish().verdicts;
    // The second-order lane ran, by name (telemetry from birth).
    for name in [
        geom_brep::ConicBendRead::Bend.erased(),
        geom_brep::ConicBendRead::Side.erased(),
        topo::SplitRuleRead::Osculation.erased(),
    ] {
        assert!(
            v.iter().any(|x| x.predicate == name),
            "{name} never reached the funnel (recorded: {:?})",
            v.iter()
                .map(|x| x.predicate)
                .collect::<std::collections::BTreeSet<_>>()
        );
    }
    // The pipeline runs all the way through: the walls' convexity
    // (`geom_brep::EntersRead::WallBend`) sends the seam with its material, and
    // the plane cuts the foot alone.
    assert!(
        v.iter()
            .any(|x| x.predicate == geom_brep::EntersRead::WallBend.erased()),
        "the wall's convexity was never read"
    );
    let r = out.expect("the nose stays with its block, and the foot is cut");
    let whole = 2.0 * 2.5 + 0.5 + std::f64::consts::PI / 8.0;
    for (part, want) in [(&r.above, 0.25), (&r.below, whole - 0.25)] {
        let part = part.body().expect("two sides");
        let vol = topo::test_support::pinned_volume("the measured body", part, Tol::witness());
        assert!(
            (vol.volume - want).abs() <= 1e-9,
            "{} of {want}",
            vol.volume
        );
    }
}

#[test]
fn an_off_ruling_tangent_plane_still_grazes_honestly() {
    // The same tangent plane rotated to touch mid-wall (azimuth π/2,
    // the ruling (0, 0.5, z) — no vertex there): the graze root lands
    // mid-arc, gets inserted as a double-root vertex, and the
    // neighborhood at THAT vertex ties at first order the same way.
    // Pin: never the first-order refusals.
    let body = cylinder_body();
    let body = sweep::test_support::finished("the body", body, Tol::witness());
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.5, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        geom_core::Tol::witness(),
    );
    if let Err(topo::splitting::SplitError::Reduce(
        e @ (SplitReduceError::TangencyUnsupported { .. }
        | SplitReduceError::ConsecutiveOnSectors { .. }),
    )) = split(&body, &plane, Tol::witness())
    {
        panic!(
            "second order owns the graze: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    }
}

/// A unit square with ONE filleted corner: line → tangent arc → line —
/// the fillet-grade tangency (two tangent joins at the arc's ends).
fn filleted_block() -> Body<f64> {
    // Corner at (1, 1) filleted with radius 0.25: the arc runs from
    // (1, 0.75) to (0.75, 1), bulge tan(π/8) (a CCW quarter arc).
    let b = (std::f64::consts::PI / 8.0).tan();
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), 0.0),
        (Point2::new(1.0, 0.75), b),
        (Point2::new(0.75, 1.0), 0.0),
        (Point2::new(0.0, 1.0), 0.0),
    ]);
    // The tangency is authored, so it is DECLARED (the #101
    // discipline): joints 3 (arc→line) and 2 (line→arc).
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    extrude(
        &profile,
        Extrusion::straight(1.0, ExtrudeSide::Along),
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

#[test]
fn a_fillet_grade_tangency_must_carry_and_does() {
    // OQ7 both levels, the MUST side: the filleted corner's two
    // tangent struts come out of construction described
    // TangentIntersection (the upgrade pass descended), the body is
    // tier-3 valid, and the MARK records the tangency.
    let body = filleted_block();
    let marks =
        topo::contact_marks(&body, Tol::witness()).expect("the filleted block is tier-3 valid");
    let tangent_edges: Vec<_> = body
        .edges()
        .filter(|(_, e)| {
            matches!(
                body.get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .map(geom_brep::EdgeCurve::description),
                Some(geom_brep::EdgeDescription::TangentIntersection { .. })
            )
        })
        .map(|(k, _)| k)
        .collect();
    assert_eq!(
        tangent_edges.len(),
        2,
        "the fillet's two tangent struts carry the intrinsic description"
    );
    for e in tangent_edges {
        assert_eq!(marks.get(e), Some(&topo::ContactMark::Tangent));
    }
}

#[test]
fn the_must_carry_fires_when_the_description_is_conventional() {
    // The enforcement direction: strip one tangent strut back to its
    // conventional MappedCurve description (certifiable — the
    // residual schedule cannot see the dihedral) and tier 3 must
    // refuse TangentNotIntrinsic, naming the edge.
    let mut body = filleted_block();
    let (edge, curve) = body
        .edges()
        .find_map(|(k, e)| {
            let c = body.get_curve_geom(e.curve).and_then(|g| g.certified())?;
            matches!(
                c.description(),
                geom_brep::EdgeDescription::TangentIntersection { .. }
            )
            .then(|| (k, c.clone()))
        })
        .expect("a tangent strut exists");
    let (t0, t1) = curve.params();
    let geom::Curve3::Line(geom::Line { origin, dir }) = *curve.carrier() else {
        panic!("a strut is a line");
    };
    // The conventional description extrude would have kept: the
    // extruded profile point under the identity placement, at rest as
    // an image in one of the pair's charts.
    let chart = curve
        .description()
        .pair()
        .expect("the tangency names its pair")
        .keys()[0];
    let spec = geom_brep::EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Scaffold(geom_brep::MappedCurve::whole(
            geom_brep::MappedSource::ExtrudedPoint {
                point: Point2::new(origin.x, origin.y),
                place: geom_core::Affine3::identity(),
                vec: dir.get() * (t1 - t0),
            },
        )),
        carrier: geom_brep::StatedCurve::new(geom::Curve3::Line(geom::Line { origin, dir })),
        param_start: t0,
        param_end: t1,
    }
    .at_rest_in_chart(chart, false);
    body.set_edge_curve(edge, spec, Tol::witness())
        .expect("the conventional description certifies (residuals only)");
    let errs = topo::validate_geometric(&body, Tol::witness()).expect_err("the must-carry fires");
    assert!(
        errs.iter().any(|e| matches!(
            e,
            topo::ValidationError::TangentNotIntrinsic { edge: k } if *k == edge
        )),
        "expected TangentNotIntrinsic for {edge:?}: {errs:?}"
    );
    let msg = errs
        .iter()
        .find(|e| matches!(e, topo::ValidationError::TangentNotIntrinsic { .. }))
        .map(|e| e.render(geom_brep::recourse::Reading::AtRest))
        .unwrap();
    assert!(
        msg.starts_with(
            "an edge where two faces meet tangentially is stored as a conventional curve, \
             though their surfaces determine it."
        ),
        "{msg}"
    );
    assert!(
        msg.ends_with(
            "There is no way through: this is a kernel defect or a damaged file; report it"
        ),
        "{msg}"
    );
}

#[test]
fn a_g2_underdetermined_join_must_not_carry() {
    // The exempt-BY-PREDICATE direction: the plain disc cylinder's
    // two meridian struts join two wall faces on ONE shared surface —
    // κ_rel is exactly zero (same surface both sides: the locus is
    // under-determined), the mark says so, the description stays
    // conventional, and the body stays valid. No exemption list
    // anywhere — the zero-side margin IS the exemption.
    let body = cylinder_body();
    let marks =
        topo::contact_marks(&body, Tol::witness()).expect("the disc cylinder is tier-3 valid");
    // **Re-expressed at PCURVE P-1b.** The walk used to select the
    // struts by the `MappedCurve` VARIANT plus a line carrier. U2
    // collapsed the conventional forms, so that variant selects
    // nothing and the row would have counted 0 while asserting 2 —
    // passing vacuously is the failure mode it just avoided. The fact
    // the variant stood for is stored in two places now, and both are
    // read: the description is a CHART image (never an intrinsic
    // citation, which is the whole point — an under-determined locus
    // has none to cite), and the authority record says the profile
    // vertex's extrusion determined it.
    let mut saw_underdetermined = 0;
    for (k, e) in body.edges() {
        let Some(c) = body.get_curve_geom(e.curve).and_then(|g| g.certified()) else {
            continue;
        };
        if matches!(c.carrier(), geom::Curve3::Line(_)) {
            assert!(
                matches!(c.description(), geom_brep::EdgeDescription::Chart(_)),
                "an under-determined locus has no intrinsic description to \
                 carry, so the strut is a chart image: {:?}",
                c.description()
            );
            assert!(
                c.authority().is_declared(),
                "the profile vertex's extrusion declared this locus"
            );
            assert_eq!(
                marks.get(k),
                Some(&topo::ContactMark::SmoothUnderdetermined),
                "a same-surface smooth strut is under-determined by the predicate"
            );
            saw_underdetermined += 1;
        }
    }
    assert_eq!(saw_underdetermined, 2, "the disc has two meridian struts");
}
