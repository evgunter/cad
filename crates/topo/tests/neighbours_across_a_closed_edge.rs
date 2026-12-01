//! **Two coplanar faces meeting along one closed circle**: the merge's
//! declared-pair rung glues them, tier 3's check 12 refuses them at
//! rest, and the maximal-faces gate (F7,
//! `boolean::reduce::gate_maximal_faces`), which reads the merge's own
//! test, refuses them as coplanar neighbours.
//!
//! A brick's top with a disc planted in it on a plane key of its own:
//! the two faces meet along one closed circle, whose ends are one
//! vertex, and along nothing else. Its chord is 0, so no reading levers
//! at it: the merge, the check and the gate lever the pair's
//! orientation rung at its reach, the ball enclosing both faces, and
//! decide which way the two face, however small the disc.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use topo::construction::Construct;

use geom_core::{Point3, Tol};
use topo::{Body, BooleanError, EntityId, LoopBoundary, MergeCoplanarError, Operand};

/// The brick `[0, 4s]² × [0, s]`, its top face and the first half-edge
/// of that face's outer loop.
fn brick(s: f64) -> (Body<f64>, topo::FaceKey, topo::HalfEdgeKey) {
    let p = common::prism_z::<f64>(
        &[
            (0.0, 0.0),
            (4.0 * s, 0.0),
            (4.0 * s, 4.0 * s),
            (0.0, 4.0 * s),
        ],
        0.0,
        s,
        Tol::witness(),
    );
    let outer = p.body.get_face(p.top_face).unwrap().outer;
    let LoopBoundary::Cycle { first } = p.body.get_loop(outer).unwrap().boundary else {
        panic!("the top face's outer loop is a cycle");
    };
    (p.body, p.top_face, first)
}

/// The brick at scale `s` with a disc of `radius` planted at the centre
/// of its top.
fn disc_in_top(s: f64, radius: f64) -> (Body<f64>, topo::FaceKey, topo::FaceKey) {
    let (mut body, top, at) = brick(s);
    let disc = common::plant_disc_face(
        &mut body,
        at,
        Point3::new(2.0 * s, 2.0 * s, s),
        radius,
        Tol::witness(),
    );
    topo::validate_closed(&body).expect("a planted disc leaves a closed solid");
    (body, top, disc.face)
}

/// **(a)**: the top and the disc, on two keys of one plane, glue into
/// one face: the orientation rung reads them over the pair's reach, not
/// the circle's chord, and the circle's vertex, left a lone vertex of
/// the top once the circle is killed, is deleted with its ring.
#[test]
fn a_disc_declared_on_its_hosts_plane_merges_across_the_circle() {
    let (mut body, top, disc) = disc_in_top(1.0, 1.0);
    let disc_outline = body.get_face(disc).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(disc_outline).unwrap().boundary else {
        panic!("the disc's outline is the circle");
    };
    let circle_vertex = body.get_half_edge(first).unwrap().start;
    let outcome = body
        .merge_coplanar_faces(Tol::witness())
        .unwrap_or_else(|err| {
            panic!(
                "the pair glues: {err:?}\n{err_at}",
                err_at = err.render(geom_brep::recourse::Reading::Build)
            )
        });
    let [group] = &outcome.groups[..] else {
        panic!("one group: {outcome:?}");
    };
    assert!(outcome.skipped.is_empty(), "nothing skipped: {outcome:?}");
    assert_eq!(
        (group.kept, &group.absorbed[..]),
        (top, &[disc][..]),
        "the top absorbs the disc"
    );
    assert_eq!(
        group.killed_vertices,
        [circle_vertex],
        "the circle's vertex goes with it, and only it: {group:?}"
    );
    assert_eq!(body.faces().count(), 6, "the brick has six faces again");
    assert!(
        body.get_face(top).unwrap().rings.is_empty(),
        "the top holds no ring"
    );
    topo::validate_closed(&body).expect("the merged brick is a closed solid");
}

/// `a` with its circle at rest in the top's chart, and the circle. The
/// plant leaves the circle a scaffold, which the at-rest gate refuses
/// (asserted here); the circle lies in the top's plane exactly, so it
/// rests in the top's chart, traversed the way the top's outer
/// boundary runs it (axis `−z`). The delta review's
/// `d_coplanar_neighbours_with_an_at_rest_edge_against_the_finished_gate`.
fn circle_at_rest(
    a: &Body<f64>,
    top: topo::FaceKey,
    s: f64,
    radius: f64,
) -> (Body<f64>, topo::EdgeKey) {
    let tol = Tol::witness();
    let circle: Vec<_> = a
        .edges()
        .filter(|(_, e)| {
            a.get_curve_geom(e.curve)
                .and_then(topo::null::CurveGeom::certified)
                .is_some_and(|c| c.description().is_scaffold())
        })
        .map(|(k, _)| k)
        .collect();
    let [edge] = circle[..] else {
        panic!("the plant leaves one scaffold, the circle: {circle:?}");
    };
    let errors = topo::finish(topo::Built::of(a.clone()), tol)
        .expect_err("the planted circle is a scaffold");
    assert!(
        errors.contains(&topo::ValidationError::ScaffoldAtRest { edge }),
        "the at-rest gate names the circle's scaffold: {errors:?}"
    );
    let mut rested = a.clone();
    let chart = rested.get_face(top).unwrap().surface;
    let carrier = geom::Curve3::circle(
        Point3::new(2.0 * s, 2.0 * s, s),
        geom_core::Vec3::new(0.0, 0.0, -1.0),
        radius,
        geom_core::Vec3::new(1.0, 0.0, 0.0),
    );
    rested
        .set_edge_curve(
            edge,
            geom_brep::EdgeCurveSpec::arc_of_circle(carrier, 0.0, core::f64::consts::TAU)
                .unwrap()
                .at_rest_in_chart(chart, false),
            tol,
        )
        .expect("the circle rests in the top's chart");
    (rested, edge)
}

/// **(b)**: the top and a disc on its plane meet along a circle whose
/// chord is 0, at scales 1e-3, 1 and 50 (the disc's radius the
/// brick's height). Levered at the pair's reach, tier 3 decides they
/// face the same way and lie on one plane, and refuses the body as not
/// maximal across the circle (a pair the merge glues); the operand
/// gate refuses it the same way.
#[test]
fn a_disc_on_its_hosts_plane_refuses_as_not_maximal() {
    for s in [1e-3, 1.0, 5e1] {
        let (body, top, _) = disc_in_top(s, s);
        let (rested, circle) = circle_at_rest(&body, top, s, s);
        assert_one_plane(&format!("at scale {s}"), rested, circle);
    }
}

/// The site's entries as `(side, key)`, its points checked absent: no
/// refusal here knows a point the circle does not already say.
fn cited<S: Copy>(site: &[topo::SiteEntry<S>]) -> Vec<(S, EntityId)> {
    assert!(
        site.iter().all(|e| e.point.is_none()),
        "no point rides beside the circle"
    );
    site.iter().map(|e| (e.side, e.key)).collect()
}

/// **The refusal's site is the circle, on the disc's operand**: the
/// disc in a top, refused by the operand gate as not maximal on either
/// side of a Boolean, cites the circle on whichever operand holds it.
#[test]
fn the_not_maximal_refusal_cites_the_circle_on_its_operand() {
    let tol = Tol::witness();
    let (body, top, _) = disc_in_top(1.0, 1.0);
    let (rested, circle) = circle_at_rest(&body, top, 1.0, 1.0);
    for side in [Operand::A, Operand::B] {
        let err = topo::test_support::maximal_faces_gate(&rested, side, tol)
            .expect_err("the gate refuses the disc's operand");
        assert_eq!(
            cited(&err.site()),
            [(side, EntityId::Edge(circle))],
            "{side:?}: {err:?}"
        );
    }
}

/// **An n-ary refusal tags its site by member**: the disc listed second
/// of two refuses in their one step, its circle cited on member 1; the
/// disc listed first of three, apart from the other two, refuses at the
/// step joining member 1, whose operand A is member 0 itself, not an
/// accumulation.
#[test]
fn an_nary_refusal_cites_the_circle_on_the_discs_member() {
    use topo::{MemberInputs, NaryEnd, NaryMember, NaryOp, NaryRefusal, NarySide};
    let tol = Tol::witness();
    let (body, top, _) = disc_in_top(1.0, 1.0);
    let (rested, circle) = circle_at_rest(&body, top, 1.0, 1.0);
    let disc = common::finished("the disc in a top", rested, tol);
    let brick = |x: f64| {
        common::finished(
            "a far brick",
            common::brick::<f64>((x, x + 1.0), (0.0, 1.0), (0.0, 1.0), tol),
            tol,
        )
    };
    let (near, far) = (brick(10.0), brick(20.0));
    let inputs = MemberInputs::default();
    for (what, bodies, member) in [
        ("far, disc", vec![&near, &disc], 1),
        ("disc, far, farther", vec![&disc, &near, &far], 0),
    ] {
        let members: Vec<NaryMember<'_, f64>> = bodies
            .iter()
            .map(|&body| NaryMember {
                body,
                inputs: &inputs,
            })
            .collect();
        let run = topo::nary_boolean(NaryOp::Union, &members, topo::SweepStrategy::Realized, tol);
        let NaryEnd::Refused(refusal) = &run.end else {
            panic!("{what}: the disc's step refuses, got {:?}", run.end);
        };
        assert!(
            matches!(
                refusal,
                NaryRefusal::Judgement { a: 0, b: 1, .. } | NaryRefusal::Step { member: 1, .. }
            ),
            "{what}: the step joining member 1 refuses: {refusal:?}"
        );
        assert_eq!(
            cited(&refusal.site()),
            [(NarySide::Member(member), EntityId::Edge(circle))],
            "{what}: {refusal:?}"
        );
    }
}

/// **(c)**: a circle that spans less than the band reads the same: a
/// disc whose diameter lies in the middle of the run's ambiguity band,
/// in a 1 m top. The pair is read at the top's reach, so its
/// orientation is decided and the disc is one face with the top.
#[test]
fn an_edge_spanning_less_than_the_band_reads_at_the_pairs_reach() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let diameter = (band.zero() + band.escalate()) / 2.0;
    let (body, top, _) = disc_in_top(1.0, diameter / 2.0);
    let (rested, circle) = circle_at_rest(&body, top, 1.0, diameter / 2.0);
    assert_one_plane("a disc inside the band", rested, circle);
}

/// `rested`, a disc in a top across `circle`, is refused at rest as one
/// face the merge would make, and by the operand gate.
fn assert_one_plane(what: &str, rested: Body<f64>, circle: topo::EdgeKey) {
    let tol = Tol::witness();
    let found = topo::finish(topo::Built::of(rested.clone()), tol)
        .expect_err("the disc in a top is not finished");
    assert!(
        matches!(
            found.as_slice(),
            [topo::ValidationError::MergeableFacesAtRest { edge, .. }] if *edge == circle
        ),
        "{what}: tier 3 reads the pair one plane across the circle: {found:?}"
    );
    let err = topo::test_support::maximal_faces_gate(&rested, Operand::A, tol)
        .expect_err("the gate refuses the operand");
    assert!(
        matches!(err, BooleanError::NonMaximalFaces { operand: Operand::A, edge } if edge == circle),
        "{what}: the gate decides the pair coplanar: {err:?}"
    );
}

/// A unit sphere cut at its equator: one closed circle, the whole
/// outline of each hemisphere, both on one surface key.
fn hemispheres() -> Body<f64> {
    let tol = Tol::witness();
    let x = geom_core::Vec3::new(1.0, 0.0, 0.0);
    let z = geom_core::Vec3::new(0.0, 0.0, 1.0);
    let origin = Point3::new(0.0, 0.0, 0.0);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(origin + x, true).unwrap();
    body.set_face_surface(
        seed.face,
        topo::construction::FaceSurface::New {
            surface: geom::Surface::Sphere {
                frame: geom::Frame::new(origin, z, x),
                radius: 1.0,
            },
            sense: true,
        },
    )
    .unwrap();
    let equator = geom::Curve3::circle(origin, z, 1.0, x);
    body.mef(
        topo::construction::MefSite::Lone {
            r#loop: seed.r#loop,
        },
        geom_brep::EdgeCurveSpec::arc_of_circle(equator, 0.0, core::f64::consts::TAU).unwrap(),
        topo::construction::FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    topo::validate_closed(&body).expect("the cut sphere is a closed solid");
    body
}

/// Two faces sharing one closed outline: killing the circle would leave
/// the survivor's outline a lone vertex. The merge refuses that before
/// the `kef`, as it refuses a pruned ring that is the outline; the
/// curved group records it as a skip and the body is left as it was.
#[test]
fn two_faces_sharing_one_closed_outline_refuse_before_the_kef() {
    let mut body = hemispheres();
    let before: Vec<_> = body.faces().map(|(f, _)| f).collect();
    let equator = body.edges().map(|(e, _)| e).collect::<Vec<_>>();
    let outcome = body
        .merge_coplanar_faces(Tol::witness())
        .unwrap_or_else(|err| {
            panic!(
                "the run records a skip: {err:?}\n{err_at}",
                err_at = err.render(geom_brep::recourse::Reading::Build)
            )
        });
    assert!(outcome.groups.is_empty(), "nothing merges: {outcome:?}");
    let [skip] = &outcome.skipped[..] else {
        panic!("one skip: {outcome:?}");
    };
    let mut faces = skip.faces.clone();
    faces.sort();
    assert_eq!(faces, before, "the skip names both hemispheres");
    assert_eq!(
        skip.reason,
        MergeCoplanarError::UnsupportedConfiguration { edge: equator[0] },
        "refused on the equator, before the kef"
    );
    assert_eq!(
        body.faces().map(|(f, _)| f).collect::<Vec<_>>(),
        before,
        "the body keeps both hemispheres"
    );
    topo::validate_closed(&body).expect("the skipped body is still closed");
}
