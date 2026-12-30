//! **A tangent joint on near-concentric carriers is the sweep's to
//! refuse, and a joint at their crossing is a corner** (Ev's ruling on
//! #5354). The profile validates a tangent cusp however far its two
//! arcs run within ε of each other past the joint; whether the joint is
//! a legal EDGE is decided where it becomes one. The extrude reads its
//! second-order arm there: walls whose curvatures differ by `d` ≈ 17ε
//! part by `d·r²/2` ≈ 8.5ε at the unit arm, in band. A cusp there
//! refuses, since that parting is all that holds its two walls apart. A
//! smooth joint builds: its walls run on to opposite sides of the strut,
//! and only what the joint is stays undecided. At 40ε and 100ε they part
//! definitely and the body builds and passes tier 3. A joint at a crossing of such
//! carriers turns by `√(2gd)`, a definite corner at the unit arm, which
//! the profile's joint pass reads as one and the extrude builds sharp.
//! Every row runs at `f64` and at `Interval`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Interval, Point2, Real, Tol};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeError, ExtrudeSide, Extrusion, extrude};

fn rim(c: Point2<f64>, r: f64, a: f64) -> Point2<f64> {
    Point2::new(c.x + r * a.cos(), c.y + r * a.sin())
}

/// One loop: an arc of the unit circle about the origin from `at − span`
/// into the joint at polar angle `at`, an arc of the circle about
/// `(d, 0)` of radius `1 − d + g` out of it through `sweep` (back the
/// way the first came at a cusp), and a line home.
fn joint_loop(d: f64, g: f64, at: f64, span: f64, sweep: f64) -> Profile<f64> {
    let (c1, c2, r2) = (Point2::new(0.0, 0.0), Point2::new(d, 0.0), 1.0 - d + g);
    let arc = |centre, radius, sweep| {
        Segment::Arc(Arc2 {
            centre,
            radius,
            sweep,
        })
    };
    let joint = rim(c1, 1.0, at);
    let from = (joint.y - c2.y).atan2(joint.x - c2.x);
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (rim(c1, 1.0, at - span), arc(c1, 1.0, span)),
            (joint, arc(c2, r2, sweep)),
            (rim(c2, r2, from + sweep), Segment::Line),
        ])],
    )
}

/// The profile validated at `f64`, and its `Interval` lift.
fn validated(p: &Profile<f64>) -> (ValidatedProfile<f64>, ValidatedProfile<Interval>) {
    let tol = Tol::witness();
    let v = p.validate(tol).expect("the profile validates");
    let lifted = Profile::new(
        SketchPlane::xy(),
        p.loops
            .iter()
            .map(|lp| lp.fixture_at(geom_core::Interval::from_f64))
            .collect(),
    )
    .validate(tol)
    .expect("the profile validates at Interval");
    (v, lifted)
}

/// The at-rest embedding question of `faces` of `body`, at 65,536 cell
/// pairs.
fn asked(
    what: &str,
    body: &topo::Body<f64>,
    faces: Vec<topo::FaceKey>,
) -> topo::clearance::EmbeddingReport {
    let tol = Tol::witness();
    let of = topo::geometric(body, tol).unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
    topo::clearance::embedded(
        &of,
        faces,
        geom_core::Band::linear(tol).unwrap(),
        topo::clearance::Budgets {
            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    )
}

/// Every face of `body`.
fn all_of(body: &topo::Body<f64>) -> Vec<topo::FaceKey> {
    body.faces().map(|(f, _)| f).collect()
}

/// The two walls the joint's two arcs sweep.
fn walls_of(body: &topo::Body<f64>) -> Vec<topo::FaceKey> {
    let round = |f: &topo::FaceKey| {
        body.face_surface(*f)
            .is_ok_and(|s| s.kind() == geom::SurfaceKind::Cylinder)
    };
    let walls: Vec<_> = all_of(body).into_iter().filter(round).collect();
    assert_eq!(walls.len(), 2, "one wall an arc");
    walls
}

/// `faces` of `body` meet only where the body says so ([`asked`]).
fn assert_embedded(what: &str, body: &topo::Body<f64>, faces: Vec<topo::FaceKey>) {
    let report = asked(what, body, faces);
    assert!(
        matches!(report.verdict, topo::clearance::Embedding::Embedded),
        "{what}: {:?} {:?}",
        report.verdict,
        report.receipt
    );
}

/// `body` turned about a generic axis.
fn turned(body: &topo::Body<f64>) -> topo::Body<f64> {
    let turn = geom_core::Affine3::rotation_about_axis(
        geom_core::Point3::new(0.3, -0.2, 0.1),
        geom_core::Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, Tol::witness())).unwrap()
}

fn up<T: Real>() -> Extrusion<T> {
    Extrusion::straight(T::from_f64(1.0), ExtrudeSide::Along)
}

/// The margin of the join that `got` refuses at the joint, `None` where
/// the scalar has no point value.
fn sliver_margin(what: &str, got: Result<(), ExtrudeError>) -> Option<f64> {
    let Err(ExtrudeError::SliverJoin {
        loop_index: 0,
        vertex_index: 1,
        escalation,
        ..
    }) = got
    else {
        panic!("{what}: the cusp must refuse its sliver, got {got:?}");
    };
    let diag = escalation.diag();
    assert_eq!(
        diag.predicate,
        geom_brep::WedgeRead::SecondOrder.erased(),
        "{what}: the walls' second-order arm"
    );
    diag.margin.diagnostic_f64_for_error_text().value()
}

/// **Walls 6ε apart in curvature refuse at a cusp**, and at `f64` the margin is
/// the bend's at the unit arm. They leave it no thicker than 9.6ε over their
/// run: `6ε·(1 − cos 1.6) = 6.2ε` of bend, and `√(d² − (d − ½ε)²) = 2.4ε` of
/// turn over a chord of 1.43. The second radius is that half an ε short, which
/// is what lets the profile door pass walls that near. Two radii that are not
/// short, `g = 0`, are pinned at 1e-6 only, where the profile validates them
/// (at the finer rows the stored radius rounds `g` into a chord the pair pass
/// refuses).
#[test]
fn a_cusp_whose_walls_part_in_band_refuses_its_sliver() {
    let eps = Tol::witness().eps();
    let mut rows = vec![-0.5];
    if format!("{eps:e}") == "1e-6" {
        rows.push(0.0);
    }
    for g in rows {
        let (v, lifted) = validated(&joint_loop(6.0 * eps, g * eps, 0.0, 2.0, -1.6));
        let lane = |lane: &str| format!("g = {g}ε at {lane}");
        let margin = sliver_margin(&lane("f64"), extrude(&v, up(), Tol::witness()).map(|_| ()))
            .expect("an f64 margin is a point");
        sliver_margin(
            &lane("Interval"),
            extrude(&lifted, up(), Tol::witness()).map(|_| ()),
        );
        assert!(
            (margin / eps - 3.0).abs() < 1e-3,
            "g = {g}ε: the walls part by d·r²/2 = 3ε at the unit arm, got {:e}ε",
            margin / eps
        );
    }
}

/// **The same walls at a smooth joint build** (DESIGN `[edges]`): the
/// strut states the ruling they share, and tier 3 leaves it unmarked.
#[test]
fn a_smooth_joint_whose_walls_part_in_band_builds() {
    let eps = Tol::witness().eps();
    let (v, lifted) = validated(&joint_loop(17.0 * eps, -0.5 * eps, 0.0, 2.0, 1.6));
    let body = extrude(&v, up(), Tol::witness())
        .unwrap_or_else(|e| panic!("the smooth joint builds: {e:?}"))
        .body;
    topo::validate_geometric(&body, Tol::witness()).expect("and rests");
    assert_eq!(
        crate::common::contact_edges::rows_marked(&body, topo::ContactMark::Unmarked),
        1,
        "the joint's strut, undecided"
    );
    extrude(&lifted, up(), Tol::witness())
        .unwrap_or_else(|e| panic!("at Interval: the smooth joint builds: {e:?}"));
}

/// **Walls 17ε, 40ε and 100ε apart in curvature build a legal cusp**, their
/// arcs within ε of each other for 0.35, 0.22 and 0.14 rad past the joint.
/// The first part by `8.5ε` at the unit arm, in the band, and by `17ε` over
/// their run, so the cusp stands by its thickness.
#[test]
fn a_cusp_whose_walls_part_definitely_builds_legal() {
    let eps = Tol::witness().eps();
    for d in [17.0, 40.0, 100.0] {
        let (v, lifted) = validated(&joint_loop(d * eps, -0.5 * eps, 0.0, 2.0, -1.6));
        assert_eq!(v.loops()[0].cusp_joints(), &[1], "d = {d}ε: a cusp");
        let body = extrude(&v, up(), Tol::witness())
            .unwrap_or_else(|e| panic!("d = {d}ε: the cusp builds, got {e:?}"))
            .body;
        topo::validate_geometric(&body, Tol::witness())
            .unwrap_or_else(|e| panic!("d = {d}ε: and passes tier 3, got {e:?}"));
        extrude(&lifted, up(), Tol::witness())
            .unwrap_or_else(|e| panic!("d = {d}ε at Interval: the cusp builds, got {e:?}"));
    }
}

/// The loop of two arcs whose carriers' centres stand `0.01` apart, the
/// second `0.5ε` wider than tangent, joined at a crossing of the two.
fn crossing_loop(sweep: f64) -> Profile<f64> {
    let eps = Tol::witness().eps();
    let d: f64 = 0.01;
    let r2 = 1.0 - d + 0.5 * eps;
    let at = -((1.0 + d * d - r2 * r2) / (2.0 * d)).acos();
    joint_loop(d, 0.5 * eps, at, 1.0, sweep)
}

/// **A joint at a crossing of near-concentric carriers builds a sharp
/// edge.** `d = 0.01`, `g = 0.5ε`: the joint turns by about
/// `√(2gd)`, 3e-6 rad at the default ε, and the profile records no
/// tangent joint there, back the way the first arc came or on round.
#[test]
fn a_joint_at_a_crossing_builds_a_corner() {
    for sweep in [-0.8, 0.8] {
        let (v, lifted) = validated(&crossing_loop(sweep));
        assert!(
            v.loops()[0].tangent_joints().is_empty(),
            "sweep {sweep}: the joint is a corner"
        );
        let body = extrude(&v, up(), Tol::witness())
            .unwrap_or_else(|e| panic!("sweep {sweep}: the corner builds, got {e:?}"))
            .body;
        topo::validate_geometric(&body, Tol::witness())
            .unwrap_or_else(|e| panic!("sweep {sweep}: and passes tier 3, got {e:?}"));
        extrude(&lifted, up(), Tol::witness())
            .unwrap_or_else(|e| panic!("sweep {sweep} at Interval: the corner builds, got {e:?}"));
    }
}

/// The corner whose second arc runs back the way the first came, so its two
/// walls stand within the band of each other well past the edge they share.
fn corner_back() -> topo::AtRestBody<f64> {
    let (v, _) = validated(&crossing_loop(-0.8));
    extrude(&v, up(), Tol::witness())
        .unwrap_or_else(|e| panic!("the corner builds, got {e:?}"))
        .body
}

/// **The two walls of such a corner are certified beside the edge they
/// share**, turned: the pair alone, which is what
/// [`a_corner_on_near_concentric_carriers_is_embedded`] asks and pays the
/// rest of the body for.
#[test]
fn a_corners_walls_on_near_concentric_carriers_are_certified_turned() {
    let body = turned(&corner_back());
    let walls = walls_of(&body);
    assert_embedded("turned", &body, walls);
}

/// **Such a corner is embedded**, as built and turned, every face asked.
#[test]
fn a_corner_on_near_concentric_carriers_is_embedded() {
    let body = corner_back();
    assert_embedded("as built", &body, all_of(&body));
    let turned = turned(&body);
    assert_embedded("turned", &turned, all_of(&turned));
}

/// **A cusp's walls are certified at every ε, and the cusp is embedded where
/// its arc's way out of the band is short enough to follow.**
///
/// The walls `dε` apart in curvature part as `dε·(1 − cos θ)`, `θ` the angle
/// past the joint, so the cap's arc on the second leaves the band of the
/// first at `cos θ = 1 − 10.5/d` and only goes on away. The question follows
/// it there by pieces of a length that goes as `√ε`, and at the default ε and
/// below spends its cuts first: `HeadCuts` on that arc, short of where it
/// leaves (`work/embed/a-shallow-arcs-head-spends-its-cuts-in-pieces-as-short-as-root-eps-before-it-leaves-the-band.md`).
/// Every cell pair is walked first all the same, and none is refused or left:
/// red without the reading of two near-coaxial cylinders, which runs the pair
/// budget out on the walls. At ε 1e-6 the cusp is embedded.
///
/// Not asked turned: tier 3 itself escalates on the turned cusp's tangent
/// edge
/// (`work/embedgate/a-near-coaxial-cusp-passes-tier-3-as-built-and-escalates-turned.md`).
#[test]
fn a_cusps_walls_are_certified_and_its_arc_is_followed_as_far_as_the_cuts_go() {
    use topo::clearance::{CellBudget, Embedding, EngineRefusal};
    let eps = Tol::witness().eps();
    for d in [40.0_f64, 100.0] {
        let what = format!("d = {d}ε");
        let (v, _) = validated(&joint_loop(d * eps, -0.5 * eps, 0.0, 2.0, -1.6));
        let body = extrude(&v, up(), Tol::witness())
            .unwrap_or_else(|e| panic!("{what}: the cusp builds, got {e:?}"))
            .body;
        let report = asked(&what, &body, all_of(&body));
        let receipt = &report.receipt;
        assert!(
            receipt.refused == 0 && receipt.abandoned == 0 && receipt.violated == 0,
            "{what}: every cell pair is decided: {:?} {receipt:?}",
            report.verdict
        );
        let leaves = (1.0 - 10.5 / d).acos();
        match report.verdict {
            Embedding::Embedded => assert!(eps > 1e-9, "{what}: embedded, re-pin it"),
            Embedding::Refused(EngineRefusal::Budget {
                stop: CellBudget::HeadCuts { edge, reached, .. },
                ..
            }) => {
                assert!(eps < 1e-6, "{what}: refused at {eps:e}");
                let cusp = Point2::new(1.0, 0.0);
                let ends = body.get_edge(edge).unwrap();
                let from_the_cusp = [ends.he_plus, ends.he_minus].into_iter().any(|h| {
                    let p = body.half_edge_start_point(h).unwrap();
                    (Point2::new(p.x, p.y) - cusp).norm() < 1e-9
                });
                assert!(
                    from_the_cusp && reached < leaves,
                    "{what}: an arc from the cusp, followed to {reached} short of {leaves}"
                );
            }
            other => panic!("{what}: {other:?} {receipt:?}"),
        }
    }
}
