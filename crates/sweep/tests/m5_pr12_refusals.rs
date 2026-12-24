//! **The OQ6 refusal vocabulary, pinned variant by variant** (M5
//! PR 12 §3) and the **two-tolerance trio** for every `BlendDecision`
//! predicate (§1's D4 ¶1 addendum obligation, on every arm including
//! the definite ones).
//!
//! `UnbuiltEnd` names only ends that are not built, and the rows below
//! are what keeps that vocabulary from being decorative.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use geom_core::Tol;
use geom_core::{Point2, Point3, Sign, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::blend::{
    BlendDecision, BlendError, BlendKind, BlendRequest, BlendSite, PairMiss, UnbuiltEnd, chain_g1,
    corner_independence, face_clearance, run_battery, run_battery_for, spine_regularity,
};
use sweep::test_support::cube;
use sweep::test_support::disc_of_arcs;
use sweep::{Extrusion, extrude};
use topo::construction::Construct;
use topo::construction::FaceSurface;
use topo::{Body, EdgeKey, FaceKey, VertexKey};

fn tol() -> Tol {
    Tol::witness()
}

/// A margin strictly inside the band: escalation territory, never a
/// classification (the S2 trio idiom).
fn in_band() -> f64 {
    5.0 * tol().eps()
}

/// A cylinder: a three-arc circle extruded.
fn cylinder() -> Body<f64> {
    disc_of_arcs(3, 0.5, 1.0, tol())
}

/// Any face / vertex / edge key of a real body — the trio rows below
/// exercise the PREDICATES, whose margins are their arguments; the
/// keys only ride the payload, so borrowing real ones keeps the rows
/// honest without contriving a body per row.
fn keys(body: &Body<f64>) -> (FaceKey, VertexKey, EdgeKey) {
    (
        body.faces().next().unwrap().0,
        body.vertices().next().unwrap().0,
        body.edges().next().unwrap().0,
    )
}

// ---------------------------------------------------------------------
// §3 — `UnbuiltEnd` tags, each at its own site: the valence through the
// battery, the independence decision at its own predicate. The others
// are read from the end's request and shape, and pinned through the
// front door.
// ---------------------------------------------------------------------

/// A valence-four vertex: a chamfered cube's patch vertex, where a
/// trimline of the chamfer ends. No spherical triangle, so no octant
/// patch; the refusal carries the vertex and its valence.
#[test]
fn corner_tag_valence_carries_its_vertex_and_valence() {
    let cube_body = cube::<f64>(1.0, Tol::witness());
    let chamfered: Body<f64> = sweep::chamfer::chamfer_edges(
        &sweep::test_support::at_rest(&cube_body, Tol::witness()),
        &topo::query::all_edges(&cube_body),
        0.1,
        Tol::witness(),
    )
    .expect("the cube chamfers")
    .body
    .into_body();
    let edge = topo::query::all_edges(&chamfered)
        .into_iter()
        .find(|&e| {
            let he = chamfered.get_edge(e).expect("a live edge").he_plus;
            let s = chamfered.get_half_edge(he).expect("a live half").start;
            chamfered.edges_of_vertex(s).is_some_and(|es| es.len() == 4)
        })
        .expect("a valence-four vertex");
    let req = BlendRequest {
        body: &chamfered,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![edge]),
        size: geom_core::Size::fixture(0.02),
    };
    match run_battery(&req, band()) {
        Err(BlendError::UnbuiltEnd(UnbuiltEnd::Valence { vertex, valence })) => {
            assert_eq!(valence, 4);
            let (a, b) = chamfered.edge_vertices(edge).expect("the edge's ends");
            assert!(
                vertex == a || vertex == b,
                "the refusal is at an end of the edge"
            );
            assert_eq!(
                chamfered.edges_of_vertex(vertex).map(|es| es.len()),
                Some(4)
            );
        }
        other => panic!("expected a valence refusal, got {other:?}"),
    }
}

/// A DEPENDENT trihedron (two of the three normals parallel): the ball
/// centre is not determined by the three distance conditions, so there
/// is no corner ball to mint.
#[test]
fn corner_tag_dependent_normals_refuses_definitely() {
    let body = cube(1.0, Tol::witness());
    let (_, v, _) = keys(&body);
    let normals = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
    ];
    match corner_independence(v, normals, 0.1, band()) {
        Err(BlendError::UnbuiltEnd(UnbuiltEnd::DependentNormals { vertex, margin })) => {
            assert_eq!(vertex, v);
            let margin = margin.expect("the decided refusal carries its margin");
            assert_eq!(
                margin.predicate,
                sweep::blend::BlendDecision::CornerIndependence.erased()
            );
            assert_eq!(margin.sign, Sign::Zero, "|det| = 0 decides Zero");
            assert_eq!(
                margin.reading,
                geom_core::MarginDiag::value(0.0),
                "|det(n)|·r is exactly 0"
            );
        }
        other => panic!("expected a dependent-normals refusal, got {other:?}"),
    }
}

/// **The classifier reads the CORNER, with no verb and no convexity in
/// it**: a trivalent vertex with independent normals passes, which is
/// what lets one predicate serve two bands on either side of the
/// material.
#[test]
fn corner_independence_admits_an_independent_trihedron() {
    let body = cube(1.0, Tol::witness());
    let (_, v, _) = keys(&body);
    let normals = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ];
    corner_independence(v, normals, 0.1, band()).expect("the octant corner is in scope");
}

/// A **same-surface smooth split** (the cylinder's two wall faces meet
/// on one cylinder) is a smooth seam: both sides are one surface with
/// one sense, which the edge's wedge fold reads as the seam by identity
/// (`topo::edge_wedge`), so the battery leaves it out of every chain
/// and names it. The request whose only edge it is returns
/// the body as it is, through both verbs, with that edge in the smooth
/// row — the class of request a user makes by selecting every edge of
/// a curved body.
#[test]
fn a_same_surface_smooth_split_is_a_smooth_seam_left_as_it_is() {
    let body = cylinder();
    let wall_edge = body
        .edges()
        .find(|(_, e)| {
            [e.he_plus, e.he_minus].iter().all(|he| {
                body.get_half_edge(*he)
                    .and_then(|h| body.get_loop(h.parent_loop))
                    .and_then(|l| body.face_surface(l.face).ok())
                    .is_some_and(|s| matches!(s, geom::Surface::Cylinder { .. }))
            })
        })
        .map(|(k, _)| k)
        .expect("a wall-to-wall seam on one cylinder");
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![wall_edge]),
        size: geom_core::Size::fixture(0.05),
    };
    let verdict = run_battery(&req, band()).expect("a smooth seam is no refusal");
    let [(seam, margin)] = verdict.smooth[..] else {
        panic!(
            "the battery names the seam smooth, got {:?}",
            verdict.smooth
        )
    };
    assert_eq!(seam, wall_edge, "the battery names the seam smooth");
    assert_eq!(
        margin, None,
        "a seam whose two sides are one surface is read by identity, no margin read"
    );
    assert!(verdict.chains.is_empty(), "and builds no chain on it");
    for verb in [
        sweep::blend::BlendKind::Fillet,
        sweep::blend::BlendKind::Chamfer,
    ] {
        sweep::test_support::assert_blends_as_without(
            verb,
            &body,
            &[wall_edge],
            &[wall_edge],
            0.05,
            tol(),
        );
    }
}

/// A plane–plane chain that TERMINATES at a vertex whose third face is
/// curved: on a partial spool, a cap edge between two planes ending
/// where the TORUS wall's meridian arrives. Its end face is that wall,
/// and the end face's SHAPE is read before the neighbours are resolved
/// as links, so the refusal is the run-out the end owes — a curved end
/// face — and not the indeterminate end for the neighbour no
/// arm resolves, which this body used to witness (work item
/// `corner-config-indeterminate-has-no-real-body-witness`).
#[test]
fn a_planar_chain_ending_at_a_curved_neighbour_refuses_its_curved_end_face() {
    let body = sweep::test_support::spool(sweep::Revolution::Partial(1.0), tol());
    let planar: Vec<_> = body
        .edges()
        .filter(|(_, e)| {
            [e.he_plus, e.he_minus].iter().all(|he| {
                body.get_half_edge(*he)
                    .and_then(|h| body.get_loop(h.parent_loop))
                    .and_then(|l| body.face_surface(l.face).ok())
                    .is_some_and(|s| matches!(s, geom::Surface::Plane { .. }))
            })
        })
        .map(|(k, _)| k)
        .collect();
    assert!(!planar.is_empty(), "the partial spool has planar cap edges");
    for k in planar {
        let req = BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(vec![k]),
            size: geom_core::Size::fixture(0.05),
        };
        match run_battery(&req, band()) {
            Err(BlendError::UnbuiltEnd(UnbuiltEnd::CurvedEndFace { .. })) => {}
            other => panic!("a planar cap edge ends at the torus wall, got {other:?}"),
        }
    }
}

/// A torus and a plane that holds its axis share no axis of revolution,
/// so their blend is a canal surface, and none is fitted on a torus. The
/// refusal NAMES it.
#[test]
fn spine_unsupported_names_the_canal_surface_unit() {
    let body = sweep::test_support::spool(sweep::Revolution::Partial(1.0), tol());
    let rim = body
        .edges()
        .find(|(_, e)| {
            let surfaces: Vec<_> = [e.he_plus, e.he_minus]
                .iter()
                .filter_map(|he| {
                    let h = body.get_half_edge(*he)?;
                    body.face_surface(body.get_loop(h.parent_loop)?.face).ok()
                })
                .collect();
            // The part turns about `y`: an end's plane holds that axis.
            let torus = |s: &&geom::Surface<f64>| matches!(s, geom::Surface::Torus { .. });
            let end = |s: &&geom::Surface<f64>| {
                matches!(s, geom::Surface::Plane { frame } if frame.axis().y.abs() < 1e-9)
            };
            surfaces.iter().any(torus) && surfaces.iter().any(end)
        })
        .map(|(k, _)| k)
        .expect("the torus wall's edge on an end of the part");
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![rim]),
        size: geom_core::Size::fixture(0.05),
    };
    match run_battery(&req, band()) {
        Err(e @ BlendError::SpineUnsupported { .. }) => {
            let text = e.render(geom_brep::recourse::Reading::Build);
            assert!(
                text.contains("canal-surface"),
                "the refusal must name the missing front door: {text}"
            );
        }
        other => panic!("expected a spine-unsupported refusal, got {other:?}"),
    }
}

// ---------------------------------------------------------------------
// The two-tolerance trios: definitely / exactly / in-band, per
// predicate. Below eps_input the exactly-on and in-band situations are
// ONE user situation, so both arms carry the same recourse sentence.
// ---------------------------------------------------------------------

fn assert_same_recourse(definite: &BlendError, escalated: &BlendError, fragment: &str) {
    let d = definite.render(geom_brep::recourse::Reading::Build);
    let e = escalated.render(geom_brep::recourse::Reading::Build);
    assert!(d.contains(fragment), "definite arm lost its recourse: {d}");
    assert!(e.contains(fragment), "escalated arm lost its recourse: {e}");
    assert!(
        matches!(escalated, BlendError::Escalated { .. }),
        "the in-band row must escalate, not classify"
    );
}

#[test]
fn trio_spine_regularity() {
    let b = band();
    let size = |x: f64| geom_core::Size::new(x).unwrap();
    let spine = sweep::blend::arms::Spine::Circle;
    let b = (sweep::blend::Meet::Edge(topo::EdgeKey::default()), b);
    // Definitely negative: r = 1, spine radius 1/2 ⇒ 1 − 2 = −1.
    let definite = spine_regularity(spine(0.5), size(1.0), b).unwrap_err();
    // Exactly on: s = r ⇒ margin exactly 0 — a refusal, not a pass.
    let exact = spine_regularity(spine(1.0), size(1.0), b).unwrap_err();
    assert!(matches!(exact, BlendError::SpineIrregular { .. }));
    // In band: margin about 5ε.
    let escalated = spine_regularity(spine(1.0 / (1.0 - in_band())), size(1.0), b).unwrap_err();
    assert_same_recourse(
        &definite,
        &escalated,
        "below the spine's own curvature radius",
    );
}

/// **The two-tolerance trio for the CONTAINMENT relation the hostless
/// annulus rim is metered under, at `sweep::blend::BlendDecision::RingClearance` itself.**
///
/// The fixture is `test_support::bored_cylinder`: an off-axis bore in a
/// unit cylinder's cap, extruded (no boolean), with the outer rim's
/// vertices at `11.25` degrees so its sample lattice misses the bore's
/// nearest point at azimuth 0. Predicate 2's sampled gap is then
/// STRICTLY larger than the true one and the screen passes, which is
/// what lets the exact closed form take the decision. Blending the top
/// rim at `r = 0.1` puts the band's host trim at `0.9`; the bore reaches
/// `d + a`, so the containment margin is `0.9 - (d + a)` and `d` is the
/// dial: definitely negative, exactly zero, and inside the band.
#[test]
fn trio_hostless_annulus_ring_containment() {
    let phi = 11.25f64.to_radians();
    let refuse = |d: f64| -> BlendError {
        let body = sweep::test_support::keyed::bored_cylinder(0.16, d, phi, tol());
        let arcs = body.cap_rim(0, sweep::test_support::Cap::Top);
        sweep::blend::build::fillet_edges(
            &sweep::test_support::at_rest(&body, tol()),
            &arcs,
            0.1,
            tol(),
        )
        .expect_err("a ring the trim circle does not contain refuses")
        .error
    };
    // Definitely negative: the bore reaches 0.91, `0.01` past the trim.
    let definite = refuse(0.75);
    assert!(
        matches!(&definite, BlendError::RingClearance { margin, .. }
            if margin.predicate == sweep::blend::BlendDecision::RingClearance.erased()
                && margin.sign == Sign::Negative
                && margin.reading.diagnostic_f64_for_error_text().value().is_some_and(|m| (m - -0.01).abs() < 1e-12)),
        "the definite arm classifies at the exact containment margin: {definite_at}",
        definite_at = definite.render(geom_brep::recourse::Reading::Build)
    );
    // Exactly on: the bore reaches the trim circle - a refusal, not a
    // pass, which is the polarity a clearance predicate has.
    let exact = refuse(0.9 - 0.16);
    assert!(
        matches!(&exact, BlendError::RingClearance { margin, .. }
            if margin.predicate == sweep::blend::BlendDecision::RingClearance.erased() && margin.sign == Sign::Zero),
        "a ring exactly on the trim circle refuses: {exact_at}",
        exact_at = exact.render(geom_brep::recourse::Reading::Build)
    );
    // In band: `5 eps` past it.
    let escalated = refuse(0.9 - 0.16 + in_band());
    assert!(
        matches!(&escalated, BlendError::Escalated { source, .. }
            if source.predicate == Some(sweep::blend::BlendDecision::RingClearance.erased())),
        "the in-band arm escalates under the ring predicate: {escalated_at}",
        escalated_at = escalated.render(geom_brep::recourse::Reading::Build)
    );
    assert_same_recourse(&definite, &escalated, "reduce the blend size");
}

/// **The same relation as predicate 2's SCREEN sees it, on a coaxial
/// body** - a different row pinning a different predicate.
///
/// The body is the boss with its dome grown to radius `a`
/// ([`sweep::test_support::domed_boss`]), so the ring and the trim
/// circle are concentric. There the sampled gap is the TRUE gap (nine
/// samples on each of two arcs of a circle put a sample pair at a shared
/// azimuth), so `gap - setback` computes the containment margin's own
/// real and predicate 2 answers before the exact form ever runs. This
/// row therefore pins `sweep::blend::BlendDecision::FaceClearance`'s three outcomes, not
/// this unit's form: **it passes unchanged at the merge base**, and it
/// is here because the two doors' agreement on a coaxial pair is the
/// fact the exact backstop's soundness argument leans on.
#[test]
fn trio_coaxial_ring_containment_is_answered_by_the_screen() {
    let refuse = |a: f64| -> BlendError {
        let mut body = sweep::test_support::keyed::domed_boss(a, tol());
        body.merge_coplanar_faces(tol())
            .expect("the pole-split caps repair");
        let arcs = body.rim(0, sweep::test_support::boss_rims::TOP_OUTER);
        sweep::blend::build::fillet_edges(
            &sweep::test_support::at_rest(&body, tol()),
            &arcs,
            0.1,
            tol(),
        )
        .expect_err("a ring the trim circle does not contain refuses")
        .error
    };
    let definite = refuse(0.92);
    assert!(
        matches!(&definite, BlendError::FaceClearanceUncertified { margin, .. }
            if margin.sign == Sign::Negative
                && margin
                    .reading.diagnostic_f64_for_error_text().value()
                    .is_some_and(|m| m.to_bits() == ((1.0 - 0.1) - 0.92f64).to_bits())),
        "the screen answers first, at the derived containment double: {definite_at}",
        definite_at = definite.render(geom_brep::recourse::Reading::Build)
    );
    let exact = refuse(0.9);
    assert!(
        matches!(&exact, BlendError::FaceClearanceUncertified { margin, .. }
            if margin.sign == Sign::Zero),
        "a ring exactly on the trim circle refuses: {exact_at}",
        exact_at = exact.render(geom_brep::recourse::Reading::Build)
    );
    let escalated = refuse(0.9 + in_band());
    assert_same_recourse(&definite, &escalated, "enlarge the face, or move the face");
}

#[test]
fn trio_face_clearance() {
    let body = cube(1.0, Tol::witness());
    let (f, _, _) = keys(&body);
    let b = band();
    let definite = face_clearance(f, 1.0, 0.8, 0.8, false, b).unwrap_err();
    let exact = face_clearance(f, 1.0, 0.5, 0.5, false, b).unwrap_err();
    assert!(matches!(exact, BlendError::FaceClearanceUncertified { .. }));
    let escalated = face_clearance(f, 1.0, 0.5, 0.5 - in_band(), false, b).unwrap_err();
    assert_same_recourse(&definite, &escalated, "enlarge the face, or move the face");
}

#[test]
fn trio_chain_g1() {
    let body = cube(1.0, Tol::witness());
    let (_, v, _) = keys(&body);
    let b = band();
    let x = Vec3::new(1.0, 0.0, 0.0);
    let y = Vec3::new(0.0, 1.0, 0.0);
    let arm = |r: f64| geom_core::test_support::fixture_lever(r);
    // Definitely NOT G1: a right-angle kink at a 1 m arm.
    let definite = chain_g1(x, y, arm(1.0), v, b).unwrap_err();
    // Exactly G1: identical tangents — this one PASSES (the polarity
    // is inverted for a coincidence predicate, and the trio says so).
    chain_g1(x, x, arm(1.0), v, b).expect("identical tangents are G1");
    // In band: a kink whose sin θ · arm sits inside the band.
    let tiny = in_band();
    let escalated = chain_g1(x, Vec3::new(1.0, tiny, 0.0), arm(1.0), v, b).unwrap_err();
    assert_same_recourse(&definite, &escalated, "tangent-continuous wherever");
    // The arm gate: an angle at an arm decided zero is not a question.
    let collapsed = chain_g1(x, y, arm(0.0), v, b).unwrap_err();
    match &collapsed {
        BlendError::Escalated {
            site: BlendSite::Joint { .. },
            decision: BlendDecision::ChainArm,
            source,
        } => assert_eq!(
            source.predicate,
            Some(sweep::blend::BlendDecision::ChainArm.erased())
        ),
        other => panic!("an arm decided zero must refuse as the arm gate, got {other:?}"),
    }
    // `sweep::blend::BlendDecision::ChainArm` refuses through `Escalated` on every arm, the
    // decided-zero one carrying the arm it read, and its lever is the
    // one its gated predicate's definite refusal carries: a caller
    // whose junction arm collapsed and a caller whose junction kinked
    // both need a chain the door can take.
    assert_same_recourse(&definite, &collapsed, "tangent-continuous wherever");
}

/// A plane through the origin with outward normal `normal`.
fn plane(normal: Vec3<f64>) -> geom::Surface<f64> {
    let u_ref = if normal.z.abs() < 0.9 {
        Vec3::new(0.0, 0.0, 1.0).cross(normal).normalize()
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    geom::Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), normal, u_ref),
    }
}

/// The edge's wedge fold between two planes through the origin, both
/// sides' material on their normals' far side, walked along `+z`.
fn plane_wedge(na: Vec3<f64>, nb: Vec3<f64>) -> geom_brep::WedgeVerdict {
    let (a, b) = (plane(na), plane(nb));
    let axis = geom::Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_z());
    let side = |surface| geom_brep::SideFace {
        surface,
        sense: geom_brep::FaceSense::ALONG,
    };
    let walk = geom_brep::WedgeWalk::along_edge(side(&a), side(&b), &axis, 0.0, 1.0);
    geom_brep::edge_wedge_over(
        &walk,
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
    )
}

/// **Predicate 5's trio**: the fold reads a definite corner by its sign,
/// coplanar faces by their material, and a wedge too small to call
/// escalates. A cube's edge resolves a convex link whose margin is the
/// fold's `geom_brep::WedgeRead::Sign`, read as a choice; the in-band corner refuses as the unsettled
/// wedge, with the tangential sentence.
#[test]
fn trio_convexity_sign() {
    use geom_brep::WedgeVerdict as V;
    use sweep::blend::{Convexity, UnsettledWedge};
    let body = cube(1.0, Tol::witness());
    let (_, _, e) = keys(&body);
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![e]),
        size: geom_core::Size::fixture(0.1),
    };
    let bracket = geom_core::k_stats::Bracket::open();
    let verdict = run_battery(&req, band()).expect("a cube edge resolves");
    let recorded = bracket.finish();
    let link = verdict.chains[0].first();
    assert_eq!(link.convexity, Convexity::Convex);
    assert_eq!(
        link.convexity_margin.predicate,
        geom_brep::WedgeRead::Sign.erased()
    );
    assert_eq!(link.convexity_margin.sign, Sign::Positive);
    // The sign decides which body the blend builds, so the blend records
    // it as a choice, which the flip lane reads, and none of it as a
    // check, which the lane does not.
    let named = |role| {
        recorded
            .verdicts
            .iter()
            .filter(|v| v.predicate == geom_brep::WedgeRead::Sign.erased() && v.role == role)
            .count()
    };
    assert!(
        named(geom_core::k_stats::Role::Choice) > 0,
        "the blend's sign is on the verdict log as a choice"
    );
    assert_eq!(
        named(geom_core::k_stats::Role::Check),
        0,
        "and not as a check"
    );
    let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let sign = |v| match v {
        V::Crease { convexity, .. } => Some(convexity),
        _ => None,
    };
    assert_eq!(sign(plane_wedge(-x, -y)), Some(Convexity::Convex));
    assert_eq!(sign(plane_wedge(-y, -x)), Some(Convexity::Concave));
    // Coplanar, normals aligned: the smooth seam the verb leaves as it
    // is. Normals opposed and no bend: the lamina, which no ball enters.
    assert!(matches!(plane_wedge(x, x), V::Seam { .. }));
    assert!(matches!(plane_wedge(x, -x), V::Lamina));
    // In band: one wedge too small to call. It carries the tangential
    // sentence — a chain flip is a different refusal at a different
    // site and nothing here decided one.
    let V::InBand(escalation) = plane_wedge(x, Vec3::new(1.0, in_band(), 0.0).normalize()) else {
        panic!("the in-band row must escalate, not classify");
    };
    let escalated = BlendError::WedgeUnsettled {
        edge: e,
        wedge: UnsettledWedge::InBand(escalation),
    };
    let text = escalated.render(geom_brep::recourse::Reading::Build);
    assert!(text.contains("meet at a definite angle"), "{text}");
}

#[test]
fn trio_corner_independence() {
    let body = cube(1.0, Tol::witness());
    let (_, v, _) = keys(&body);
    let b = band();
    // Definitely independent: the orthonormal trihedron.
    corner_independence(
        v,
        [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ],
        1.0,
        b,
    )
    .expect("|det| · r = 1 m");
    // Exactly dependent.
    let exact = corner_independence(
        v,
        [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
        ],
        1.0,
        b,
    )
    .unwrap_err();
    assert!(matches!(
        exact,
        BlendError::UnbuiltEnd(UnbuiltEnd::DependentNormals { .. })
    ));
    // In band: a trihedron that is nearly flat.
    let t = in_band();
    let escalated = corner_independence(
        v,
        [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, t).normalize() * t,
        ],
        1.0,
        b,
    );
    let escalated = escalated.unwrap_err();
    match &escalated {
        BlendError::Escalated { source, .. } => {
            assert_eq!(
                source.predicate,
                Some(sweep::blend::BlendDecision::CornerIndependence.erased())
            );
        }
        other => panic!("an in-band determinant must escalate, got {other:?}"),
    }
    // The whole lever, so a definite arm that names another one fails.
    assert_same_recourse(
        &exact,
        &escalated,
        sweep::blend::FILLET3_CORNER_INDEPENDENCE_RECOURSE,
    );
    // Decided Zero on a spread under ε: the refusal carries the reading,
    // and ends on the tolerance that would decide it, as the in-band arm
    // does. At a radius other than one, so the reading shows the lever.
    let (spread, radius) = (0.1 * tol().eps(), 0.5);
    let under = corner_independence(
        v,
        [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, spread, spread),
        ],
        radius,
        b,
    )
    .unwrap_err();
    let BlendError::UnbuiltEnd(UnbuiltEnd::DependentNormals {
        margin: Some(margin),
        ..
    }) = under
    else {
        panic!("a spread under ε is a decided dependent trihedron: {under:?}")
    };
    assert_eq!(margin.sign, Sign::Zero);
    assert_eq!(
        margin.reading,
        geom_core::MarginDiag::value(spread * radius),
        "|det(n)|·r, with |det(n)| = {spread:e} at r = {radius}"
    );
    let text = under.render(geom_brep::recourse::Reading::Build);
    // Sized either way: the tolerance that decides it is offered, or,
    // under the floor ε a run admits, named as out of reach.
    let sized = |text: &str| {
        text.contains("if this spread of the face normals is intended")
            || text.contains("no tolerance a run admits decides this spread")
    };
    assert!(
        text.contains(&margin.to_string()) && sized(&text),
        "a decided Zero that shows a size ends on the tolerance that decides it: {text}"
    );
    let exact_text = exact.render(geom_brep::recourse::Reading::Build);
    assert!(
        !sized(&exact_text),
        "an exactly dependent trihedron shows no size to keep: {exact_text}"
    );
}

/// A cylinder whose top cap sits on a plane tilted off the rim
/// circle's axis, so the cap–wall pair's two stored axes part by
/// `departure` meters at the rim's own lever arm — the quantity
/// `sweep::blend::BlendDecision::SupportCoaxiality` meters. Returns the body and its
/// whole raised rim.
///
/// **The rim is TWO semicircular arcs by authoring**, so the whole rim
/// is a closed two-link chain and the trio's exact leg is a BUILD on
/// the same body the other two legs refuse on. Two is the profile's
/// choice, not the battery's limit: a rim authored as N ≥ 3 arcs is
/// the same closed chain with N junctions, each judged between the two
/// arcs that meet there
/// (`review_blend1_r1_probes::r1_a_three_arc_rim_carves_where_a_two_arc_rim_does`;
/// at the closed forms, `closed_chain_junctions`).
///
/// The tilt is written through `topo`'s public face-surface door
/// because no BUILDER mints a parted curved pair: extrude derives the
/// wall's axis and the cap's normal from one sketch normal, so every
/// pair it builds is coaxial exactly and the predicate reads Zero.
/// `FaceSurface::New` mints a FRESH surface key, so the rim arcs'
/// stored intersection descriptions name the old one and tier 3
/// reports `DescriptionNotAdjacent` per arc at every departure — the
/// zero leg included, which is therefore a re-keyed body and not the
/// untouched extrusion. The body stays tier-2 closed, and the battery
/// reads each edge's own certified curve rather than the face's
/// surface key, so the departure is what the legs below meter; both
/// facts are measured in
/// `review_blend1_r1_probes::r1_tilted_cap_is_tier2_valid_and_tier3_names_the_tilt`
/// and `::r1_tilted_cap_departure_is_the_meridian_reading`.
fn tilted_rim(departure: f64) -> (Body<f64>, Vec<EdgeKey>) {
    let lp = bulge_loop(vec![
        (Point2::new(0.5, 0.0), 1.0),
        (Point2::new(-0.5, 0.0), 1.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let mut body = extrude(
        &profile,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body
    .into_body();
    // The raised rim: every arc whose stored carrier circle is the
    // raised one. Its lever arm is that circle's own radius.
    let raised: Vec<(EdgeKey, f64)> = body
        .edges()
        .filter_map(|(k, e)| {
            let c = body.get_curve_geom(e.curve)?.certified()?;
            match c.carrier() {
                geom::Curve3::Circle(circle) if circle.frame().origin().z > 0.5 => {
                    let _ = circle.frame().origin();
                    Some((k, circle.radius()))
                }
                _ => None,
            }
        })
        .collect();
    assert_eq!(raised.len(), 2, "the raised rim of a two-arc extrusion");
    let (rim, lever) = raised[0];
    let arcs: Vec<EdgeKey> = raised.iter().map(|(k, _)| *k).collect();
    let sides = {
        let e = body.get_edge(rim).expect("the rim resolves");
        [e.he_plus, e.he_minus]
    };
    let cap = sides
        .into_iter()
        .find_map(|he| {
            let h = body.get_half_edge(he)?;
            let f = body.get_loop(h.parent_loop)?.face;
            matches!(body.face_surface(f).ok()?, geom::Surface::Plane { .. }).then_some(f)
        })
        .expect("the cap side of the rim");
    let geom::Surface::Plane {
        frame: carrier_frame,
    } = *body.face_surface(cap).expect("the cap's plane")
    else {
        panic!("the cap side is a plane")
    };
    let (origin, normal, u_ref) = (
        carrier_frame.origin(),
        carrier_frame.axis(),
        carrier_frame.u_ref(),
    );
    // A turn about the plane's own `u_ref` keeps the frame orthonormal
    // and right-handed, and parts the normal from the rim's axis by
    // exactly `departure` at the lever arm.
    let theta = (departure / lever).asin();
    let tilted = geom::Surface::Plane {
        frame: geom::Frame::new(
            origin,
            normal * theta.cos() + u_ref.cross(normal) * theta.sin(),
            u_ref,
        ),
    };
    // Lifts RechartStrandsDescriptions: the tilted cap plane is the coaxiality fixture.
    body.set_face_surface_unvouched_for_tests(
        cap,
        FaceSurface::New {
            surface: tilted,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .expect("a plane for a planar cap");
    (body, arcs)
}

/// The battery's verdict on the whole raised rim of [`tilted_rim`]'s
/// body at one departure, for one verb.
/// `Ok` is whether the rim has an arm: a closed run with none that grows
/// into a fillet is in no chain of the verdict.
fn tilted_rim_verdict_for(departure: f64, kind: BlendKind) -> Result<bool, BlendError> {
    let (body, arcs) = tilted_rim(departure);
    run_battery_for(
        &BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(arcs),
            size: geom_core::Size::fixture(0.05),
        },
        band(),
        kind,
    )
    .map(|verdict| !verdict.chains.is_empty())
}

/// [`tilted_rim_verdict_for`] the fillet.
fn tilted_rim_verdict(departure: f64) -> Result<bool, BlendError> {
    tilted_rim_verdict_for(departure, BlendKind::Fillet)
}

/// The coaxiality a definite non-coaxial refusal carries, checked as
/// the reading [`tilted_rim`] planted: `departure` at the rim's lever.
fn assert_coaxiality_carried(miss: PairMiss, departure: f64, verb: &str) {
    let PairMiss::NotCoaxial(margin) = miss else {
        panic!("the {verb}'s decided refusal must carry its margin, got {miss:?}")
    };
    assert_eq!(
        margin.predicate,
        sweep::blend::BlendDecision::SupportCoaxiality.erased(),
        "{verb}"
    );
    assert_eq!(margin.sign, Sign::Positive, "{verb}: decided off the axis");
    assert_eq!(margin.band, band(), "{verb}: judged against the run's band");
    let reading = margin
        .reading
        .diagnostic_f64_for_error_text()
        .value()
        .expect("a point reading at f64");
    assert!(
        (reading - departure).abs() < 1e-9,
        "{verb}: the margin is the planted departure {departure} m, got {reading} m"
    );
}

/// **What [`trio_support_coaxiality`]'s definite leg builds**, on a rod
/// really cut so: the trio's own cap is not its rim's plane, so its body is
/// at rest under no tier.
#[test]
fn a_rim_off_its_axis_is_filleted_with_no_arm() {
    crate::common::rolling::assert_a_cut_out_of_square_is_filleted(2, 1e-3);
}

#[test]
fn trio_support_coaxiality() {
    // Exactly on: the cap's normal IS the rim circle's axis, the
    // hypothesis holds, and the whole rim BUILDS — the pair is not a
    // coaxiality question at all (the polarity a coincidence
    // predicate inverts, as `trio_chain_g1` records).
    let armed = tilted_rim_verdict(0.0).expect("an exactly coaxial rim resolves");
    assert!(armed, "a coaxial rim has its arm");
    // Definitely parted: a millimetre off the axis at the rim's lever. No
    // arm covers the pair, and the whole rim grows into a fillet, which a
    // chamfer does not yet, so the chamfer's refusal carries the margin.
    let armed = tilted_rim_verdict(1e-3).expect("a closed rim off the axis grows");
    assert!(!armed, "a definitely non-coaxial pair has no arm");
    // What it builds is `a_rim_off_its_axis_is_filleted_with_no_arm`'s.
    let chamfer = tilted_rim_verdict_for(1e-3, BlendKind::Chamfer).unwrap_err();
    let BlendError::ChamferArmUnsupported { miss, .. } = chamfer else {
        panic!("the chamfer refuses the same pair through its own table: {chamfer:?}")
    };
    assert_coaxiality_carried(miss, 1e-3, "chamfer");
    let text = chamfer.render(geom_brep::recourse::Reading::Build);
    assert!(
        text.contains("sweep::BlendDecision::SupportCoaxiality decided"),
        "the chamfer's text quotes the margin: {text}"
    );
    // In band: a departure strictly inside (ε, K·ε).
    let escalated = tilted_rim_verdict(in_band()).unwrap_err();
    match &escalated {
        BlendError::Escalated {
            site: BlendSite::Chain,
            decision: BlendDecision::SupportCoaxiality,
            source,
        } => assert_eq!(
            source.predicate,
            Some(sweep::blend::BlendDecision::SupportCoaxiality.erased())
        ),
        other => panic!("an in-band departure must escalate at the chain, got {other:?}"),
    }
    let text = escalated.render(geom_brep::recourse::Reading::Build);
    assert!(
        text.contains(sweep::blend::FILLET3_SPINE_KIND_RECOURSE),
        "{text}"
    );
}

/// **Every recourse sentence composes into a message.** A recourse is
/// appended to a sentence the `Display` impl has already started, so a
/// constant that is empty or that closes with a full stop renders a
/// refusal that reads wrong wherever it appears.
///
/// That is the whole of what this row checks. It reads the constants
/// and renders no refusal, so it cannot see which variant appends
/// which sentence, nor whether the definite and escalated arms of one
/// user situation still agree; a name promising either would be a name
/// this body cannot go red for. **Coverage of the list lives in
/// `fillet::recourse_tests`'
/// `every_recourse_sentence_is_rendered_by_some_variant`**, which
/// renders one value of every `BlendError` variant and requires each
/// sentence to appear in some rendering.
///
/// The list it reads is `sweep::blend::ALL_RECOURSES`, the one home
/// for the roster: a constant added there is checked here, and a
/// reader of this row does not have to ask whether a copy has drifted.
#[test]
fn every_recourse_sentence_composes_into_a_message() {
    for (name, s) in sweep::blend::ALL_RECOURSES {
        assert!(!s.is_empty(), "the {name} recourse sentence is never empty");
        assert!(
            !s.ends_with('.'),
            "recourse sentences compose into a message and never end it: {name}: {s}"
        );
    }
}
