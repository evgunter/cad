//! **A swept cusp is legal at rest.** A `.cusp()` joint sweeps an edge
//! at material wedge 0 (2π on a hole loop). The profile is where that
//! tangency's intent is declared; at rest the edge is legal because
//! its tangency is jet-determinate — derived from the body exactly as
//! a π seam is (D1's second-order arm) — so `extrude` and `revolve`
//! hand back a body `topo::validate_geometric` passes with nothing
//! carried beside it.
//!
//! Each row reads the pass against check 4's own reading of the body:
//! the cusp edges must be marked `Tangent` (a jet-determinate
//! tangency the material arm judged), so a body that passed because
//! the arm skipped its cusp goes red here, and so does one whose cusp
//! refused.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{End, Open, Profile, ProfileLoop, SketchPlane, Start, ValidatedProfile};
use sweep::ExtrudeSide;
use sweep::{Extrusion, Revolution, RevolveAxis, extrude, loft_body, revolve};
use topo::{Body, ContactMark, EdgeKey};

/// The lune: the lip between the internally tangent circles (0,1) r 1
/// and (0,2) r 2, `.cusp()` at the kiss (canonical joint 2).
fn lune() -> ProfileLoop<f64> {
    let tol = Tol::witness();
    Open.at(Point2::new(0.0, 4.0))
        .angle(-std::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .line(2.0, tol)
        .unwrap()
        .turn(std::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .arc_to(
            End {
                p: Point2::new(0.0, 0.0),
            },
            tol,
        )
        .unwrap()
        .cusp()
        .arc_to(End { p: Start }, tol)
        .unwrap()
        .into()
}

/// A crescent between the unit circle (centre on the revolve axis
/// `x = 0`) and its tangent line at 45°, `.cusp()` at the tangency: the
/// revolve sweeps a sphere zone and a cone meeting at a cusp rim. Off
/// the axis, so its full revolve sweeps one full-period band with no
/// axis contact.
fn sphere_cone_crescent() -> ProfileLoop<f64> {
    let tol = Tol::witness();
    let h = std::f64::consts::FRAC_1_SQRT_2;
    Open.at(Point2::new(1.0, 0.0))
        .angle(std::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .arc_to(
            End {
                p: Point2::new(h, h),
            },
            tol,
        )
        .unwrap()
        .cusp()
        .line(1.0, tol)
        .unwrap()
        .line_to(Start, tol)
        .unwrap()
        .into()
}

/// The same sphere–cone cusp closed ON the axis: up the axis from the
/// sphere's pole, down the tangent line, back along the sphere — the
/// full revolve's wire case, whose one band carries the cusp.
fn sphere_cone_on_axis() -> ProfileLoop<f64> {
    let tol = Tol::witness();
    Open.at(Point2::new(0.0, 1.0))
        .angle(std::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .line(std::f64::consts::SQRT_2 - 1.0, tol)
        .unwrap()
        .turn(-3.0 * std::f64::consts::FRAC_PI_4, tol)
        .unwrap()
        .line(1.0, tol)
        .unwrap()
        .cusp()
        .arc_to(End { p: Start }, tol)
        .unwrap()
        .into()
}

fn validated(loops: Vec<ProfileLoop<f64>>) -> ValidatedProfile<f64> {
    Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .expect("the declared-cusp profile validates")
}

/// The row every analytic-walled verb answers: the body is tier-3
/// valid, and check 4 marked exactly `cusps` edges `Tangent` — a
/// jet-determinate tangency it JUDGED rather than exempted — every one
/// of them with both endpoints where the profile's cusp joint swept
/// to (`at`). The mark alone does not say "cusp" (a π seam is marked
/// the same); the location does, since the profile's other joints are
/// corners. Returns the marked edges.
fn tangent_marks_at_the_cusp(
    body: &Body<f64>,
    at: impl Fn(&Point3<f64>) -> bool,
    cusps: usize,
) -> Vec<EdgeKey> {
    let tol = Tol::witness();
    assert_eq!(
        topo::validate_geometric(body, tol),
        Ok(()),
        "the jet-determinate cusp is legal at rest"
    );
    let marks = topo::contact_marks(body, tol).expect("the body is valid");
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let tangent: Vec<EdgeKey> = marks
        .iter()
        .filter(|(_, m)| **m == ContactMark::Tangent)
        .map(|(e, _)| e)
        .collect();
    assert_eq!(tangent.len(), cusps, "{marks:?}");
    for &e in &tangent {
        let (v0, v1) = body.edge_vertices(e).unwrap();
        let ends = [point(v0), point(v1)];
        assert!(
            ends.iter().all(&at),
            "a Tangent mark off the cusp: {ends:?}"
        );
    }
    tangent
}

/// On the lune's kiss line `x = y = 0`.
fn on_the_kiss(p: &Point3<f64>) -> bool {
    p.x.abs() < 1e-9 && p.y.abs() < 1e-9
}

/// On the circle the crescent's cusp joint `(h, h)` revolves to about
/// the sketch's y axis: height `h`, radius `h`.
fn on_the_rim(p: &Point3<f64>) -> bool {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    (p.y - h).abs() < 1e-9 && (p.x.hypot(p.z) - h).abs() < 1e-9
}

#[test]
fn a_cusp_extrude_is_legal_either_way_it_extrudes() {
    let profile = validated(vec![lune()]);
    for d in [1.0, -1.0] {
        let built = extrude(&profile, crate::common::to_offset(d), Tol::witness()).unwrap();
        let cusps = tangent_marks_at_the_cusp(&built.body, on_the_kiss, 1);
        assert!(
            built.strut_edges()[0].contains(&Some(cusps[0])),
            "the tangency is the strut the cusp joint swept"
        );
    }
}

#[test]
fn a_hole_cusp_extrudes_to_a_legal_slit() {
    let plate = bulge_loop(vec![
        (Point2::new(-1.0, -1.0), 0.0),
        (Point2::new(3.0, -1.0), 0.0),
        (Point2::new(3.0, 5.0), 0.0),
        (Point2::new(-1.0, 5.0), 0.0),
    ]);
    let profile = validated(vec![plate, lune()]);
    let built = extrude(
        &profile,
        Extrusion::straight(1.0, ExtrudeSide::Along),
        Tol::witness(),
    )
    .unwrap();
    let cusps = tangent_marks_at_the_cusp(&built.body, on_the_kiss, 1);
    assert!(
        built.strut_edges()[1].contains(&Some(cusps[0])),
        "the hole's strut"
    );
}

#[test]
fn a_cusp_revolve_is_legal_partial_and_full() {
    let profile = validated(vec![sphere_cone_crescent()]);
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    for revolution in [Revolution::Partial(1.0), Revolution::Full] {
        let built = revolve(&profile, axis, revolution, Tol::witness()).unwrap();
        let cusps = tangent_marks_at_the_cusp(&built.body, on_the_rim, 1);
        assert!(
            built.rims[0].iter().flatten().any(|r| *r == cusps[0]),
            "the tangency is the rim the cusp joint swept"
        );
    }
}

/// The full revolve of an axis-touching profile sweeps each wall as one
/// band, so its one cusp joint is one closed cusp rim, and it is legal.
#[test]
fn a_revolve_wire_case_cusp_is_legal_on_its_one_rim() {
    let profile = validated(vec![sphere_cone_on_axis()]);
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let built = revolve(&profile, axis, Revolution::Full, Tol::witness()).unwrap();
    tangent_marks_at_the_cusp(&built.body, on_the_rim, 1);
}

/// **The cusp loft's NURBS seam is judged a cusp.** A loft's walls are
/// NURBS. Until PR 9514 check 4 read a spline face's wedge only at its
/// stations, and a tangency beside a spline face was not carried across
/// the spans between them, so this seam earned no mark and no class and
/// the row pinned that (its name is from then). Since PR 9514 one reader
/// decides an edge's contact class over the whole edge (C7), and the
/// seam reads a cusp end: mark `SmoothUnderdetermined`, class
/// `End(Cusp)`, its wedge `End { Cusp, UnderDetermined }` at margin 0.25.
/// The tier-3 facts still keep the seam's two ends as tied vertices.
#[test]
fn a_cusp_loft_passes_with_its_nurbs_seam_unjudged() {
    let tol = Tol::witness();
    let places: Vec<SketchPlane<f64>> = [0.0, 1.0]
        .iter()
        .map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, *z)))
        .collect();
    let built = loft_body::<f64>(
        &[vec![lune()], vec![lune()]],
        &places,
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .expect("the lune lofts");
    assert_eq!(topo::validate_geometric(&built.body, tol), Ok(()));
    let seam = built.seam_edges[0][2][0].own().unwrap().first();
    let marks = topo::contact_marks(&built.body, tol).expect("valid");
    assert_eq!(marks.get(seam), Some(&ContactMark::SmoothUnderdetermined));
    let band = geom_core::Band::linear(tol).expect("a band");
    assert!(
        matches!(
            topo::edge_wedge(&built.body, seam, band),
            Some(geom_brep::WedgeVerdict::End {
                end: geom_brep::WedgeEnd::Cusp,
                ..
            })
        ),
        "the seam's wedge closes in a cusp: {:?}",
        topo::edge_wedge(&built.body, seam, band)
    );
    let rest = topo::geometric(&built.body, tol).expect("valid");
    assert_eq!(
        format!("{:?}", rest.facts().class(seam)),
        "Some(End(Cusp))",
        "the cusp seam is classed a cusp end"
    );
    let (v0, v1) = built.body.edge_vertices(seam).unwrap();
    for v in [v0, v1] {
        assert_eq!(
            rest.facts().ties(v).len(),
            1,
            "the seam's end {v:?} is tied"
        );
    }
}

/// The lune authored RAW (bulges only), not through the `.cusp()` door:
/// the profile door decides the joint a cusp from its carriers, and it
/// sweeps the same legal cusp.
fn raw_lune() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(0.0, 4.0), 0.0),
        (Point2::new(0.0, 2.0), -1.0),
        (Point2::new(0.0, 0.0), 1.0),
    ])
}

#[test]
fn a_raw_authored_cusp_is_legal_like_the_door() {
    let profile = validated(vec![raw_lune()]);
    assert_eq!(profile.regions()[0].outer().tangent_joints(), &[2]);
    assert_eq!(profile.regions()[0].outer().cusp_joints(), &[2]);
    let decided: Vec<usize> = profile.regions()[0]
        .outer()
        .decided_joints()
        .iter()
        .map(|d| d.joint)
        .collect();
    assert_eq!(
        decided,
        vec![2],
        "no constructor made the cusp: it is recorded"
    );
    for d in [1.0, -1.0] {
        let built = extrude(&profile, crate::common::to_offset(d), Tol::witness()).unwrap();
        tangent_marks_at_the_cusp(&built.body, on_the_kiss, 1);
    }
}

#[test]
fn a_hole_cusp_is_a_legal_slit_at_either_sign_and_either_winding() {
    let plate = bulge_loop(vec![
        (Point2::new(-1.0, -1.0), 0.0),
        (Point2::new(3.0, -1.0), 0.0),
        (Point2::new(3.0, 5.0), 0.0),
        (Point2::new(-1.0, 5.0), 0.0),
    ]);
    // Hole authored the "right" (CW) way AND the wrong way.
    for hole in [lune(), raw_lune()] {
        let profile = validated(vec![plate.clone(), hole]);
        for d in [1.0, -1.0] {
            let built = extrude(&profile, crate::common::to_offset(d), Tol::witness()).unwrap();
            tangent_marks_at_the_cusp(&built.body, on_the_kiss, 1);
        }
    }
}

fn crescent_raw(far: Point2<f64>) -> ProfileLoop<f64> {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    bulge_loop(vec![
        (Point2::new(1.0, 0.0), (std::f64::consts::PI / 16.0).tan()),
        (Point2::new(h, h), 0.0),
        (far, 0.0),
    ])
}

/// Sections that DISAGREE at one joint: a cusp in one, a corner in the
/// other, same arc (so the loft's pcurve lane admits it). The seam is
/// NURBS-adjacent, and its stations agree (it opens from the cusp
/// section's end, a corner along it), but the crease closes toward the
/// cusp end. Until PR 9514 the walls' normals turned farther over a span
/// there than the crease's margin at its stations, and the seam stayed
/// unjudged at `geom_brep::WedgeRung::Span`; the row pinned that (its
/// name is from then). Since PR 9514 one reader decides the edge's
/// contact class over the whole edge, and an end that decides nothing is
/// read one order down (C7, an edge is an open cell): the seam is a convex
/// crease, mark `Transverse`, class `Crease(Convex)`, at margins 0.0255
/// and 0.187 in the two orders. The cusp section's cap corner, where the
/// wedge closes, stays a tied vertex.
#[test]
fn a_loft_whose_sections_disagree_passes_with_the_seam_unjudged() {
    let tol = Tol::witness();
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let a = crescent_raw(Point2::new(2.0 * h, 0.0));
    let b = crescent_raw(Point2::new(1.5, 0.2));
    let va = validated(vec![a.clone()]);
    let vb = validated(vec![b.clone()]);
    assert_eq!(
        vb.regions()[0].outer().tangent_joints(),
        &[] as &[usize],
        "B's joint is a corner"
    );
    let j = va.regions()[0].outer().tangent_joints()[0];
    let places: Vec<SketchPlane<f64>> = [0.0, 1.0]
        .iter()
        .map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, *z)))
        .collect();
    for (sections, cusp_z) in [
        ([vec![a.clone()], vec![b.clone()]], 0.0),
        ([vec![b.clone()], vec![a.clone()]], 1.0),
    ] {
        let built = loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 1, tol)
            .expect("mixed sections loft (same arc, different far vertex)");
        assert_eq!(topo::validate_geometric(&built.body, tol), Ok(()));
        let seam = built.seam_edges[0][j][0].own().unwrap().first();
        let marks = topo::contact_marks(&built.body, tol).expect("valid");
        assert_eq!(marks.get(seam), Some(&ContactMark::Transverse));
        let band = geom_core::Band::linear(tol).expect("a band");
        match topo::edge_wedge(&built.body, seam, band) {
            Some(geom_brep::WedgeVerdict::Crease { convexity, .. }) => {
                assert_eq!(format!("{convexity:?}"), "Convex");
            }
            verdict => panic!("the seam is a convex crease: {verdict:?}"),
        }
        let rest = topo::geometric(&built.body, tol).expect("valid");
        assert_eq!(
            format!("{:?}", rest.facts().class(seam)),
            "Some(Crease(Convex))",
            "the seam is classed a convex crease"
        );
        let point = |v| {
            *built
                .body
                .get_point(built.body.get_vertex(v).unwrap().point)
                .unwrap()
        };
        let tied: Vec<Point3<f64>> = built
            .body
            .vertices()
            .filter(|(v, _)| !rest.facts().ties(*v).is_empty())
            .map(|(v, _)| point(v))
            .collect();
        assert_eq!(tied.len(), 1, "{tied:?}");
        assert!(
            (tied[0].x - h).abs() < 1e-9
                && (tied[0].y - h).abs() < 1e-9
                && (tied[0].z - cusp_z).abs() < 1e-9,
            "the cusp section's cap corner is the tie: {tied:?}"
        );
    }
}

/// **A crease between two spline walls that closes to a cusp is embedded**:
/// the loft of [`a_loft_whose_sections_disagree_passes_with_the_seam_unjudged`],
/// closing at its first section and at its last. The arc's wall is the unit
/// cylinder. The other's point a fraction `t` out from the seam at height
/// `z` stands at `|p|² = 1 + 2t·c·z + t²·d²` off the axis, `c > 0` and `d`
/// the ruling's length, so past the cylinder wherever `t > 0`. The first
/// closing in the program's poses, the other as built. Without the quadric
/// at the closing vertex the pair spends its budget beside it.
#[test]
fn a_crease_closing_to_a_cusp_between_two_lofted_walls_is_embedded() {
    let tol = Tol::witness();
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let cusp = crescent_raw(Point2::new(2.0 * h, 0.0));
    let corner = crescent_raw(Point2::new(1.5, 0.2));
    let places = [0.0, 1.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    let loft = |from: &ProfileLoop<f64>, to: &ProfileLoop<f64>| {
        loft_body::<f64>(
            &[vec![from.clone()], vec![to.clone()]],
            &places,
            &sweep::LoftMatch::InOrder,
            1,
            tol,
        )
        .expect("mixed sections loft")
        .body
    };
    crate::band_open_mixed_chain::embedded_in_every_pose(
        "closing at the first section",
        loft(&cusp, &corner),
    );
    let (what, report) =
        crate::band_open_mixed_chain::door_in_every_pose(loft(&corner, &cusp)).swap_remove(0);
    assert!(
        matches!(report.verdict, topo::clearance::Embedding::Embedded),
        "closing at the last section, {what}: {:?} {:?}",
        report.verdict,
        report.receipt
    );
}
