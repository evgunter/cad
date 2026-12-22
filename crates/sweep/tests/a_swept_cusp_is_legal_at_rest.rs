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
use profile::{Open, Profile, ProfileLoop, SketchPlane, Start, ValidatedProfile};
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
        .tangent_arc_to(Point2::new(0.0, 0.0), tol)
        .unwrap()
        .cusp()
        .tangent_arc_to(Start, tol)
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
        .tangent_arc_to(Point2::new(h, h), tol)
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
        .tangent_arc_to(Start, tol)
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
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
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

/// **Not a validation of the cusp.** A loft's walls are NURBS, and
/// check 4 reads a spline face's wedge at its stations: the seam at the
/// cusp joint reads a cusp at every station, but a tangency beside a
/// spline face is not carried across the spans between them
/// (`geom_brep::WedgeRung::Span`,
/// `work/embedsmooth/a-tangency-beside-a-spline-face-is-not-carried-across-its-spans.md`),
/// so the seam earns no mark and no class. The body passes because nothing
/// about that seam was certified, not because the cusp was found legal.
/// The tier-3 facts still keep the seam's two ends as tied vertices.
#[test]
fn a_cusp_loft_passes_with_its_nurbs_seam_unjudged() {
    let tol = Tol::witness();
    let places: Vec<SketchPlane<f64>> = [0.0, 1.0]
        .iter()
        .map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, *z)))
        .collect();
    let built =
        loft_body::<f64>(&[vec![lune()], vec![lune()]], &places, 1, tol).expect("the lune lofts");
    assert_eq!(topo::validate_geometric(&built.body, tol), Ok(()));
    let seam = built.seam_edges[0][2][0].unwrap();
    let marks = topo::contact_marks(&built.body, tol).expect("valid");
    let rest = topo::geometric(&built.body, tol).expect("valid");
    let (v0, v1) = built.body.edge_vertices(seam).unwrap();
    let band = geom_core::Band::linear(tol).expect("a band");
    eprintln!(
        "SCAFFOLD cusp: mark {:?}, class {:?}, wedge {:?}, ties {} {}",
        marks.get(seam),
        rest.facts().class(seam),
        topo::edge_wedge(&built.body, seam, band),
        rest.facts().ties(v0).len(),
        rest.facts().ties(v1).len()
    );
    panic!("SCAFFOLD end");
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
    assert_eq!(profile.loops()[0].tangent_joints(), &[2]);
    assert_eq!(profile.loops()[0].cusp_joints(), &[2]);
    let decided: Vec<usize> = profile.loops()[0]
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
/// cusp end, and over a span there the walls' normals turn farther than
/// the crease's margin at its stations (a negative margin at
/// `wedge_chart_span`): it stays unjudged (`geom_brep::WedgeRung::Span`),
/// and this row pins that the pass is that, not a verdict. The cusp
/// section's cap corner, where the wedge closes, stays a tied vertex.
#[test]
fn a_loft_whose_sections_disagree_passes_with_the_seam_unjudged() {
    let tol = Tol::witness();
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let a = crescent_raw(Point2::new(2.0 * h, 0.0));
    let b = crescent_raw(Point2::new(1.5, 0.2));
    let va = validated(vec![a.clone()]);
    let vb = validated(vec![b.clone()]);
    assert_eq!(
        vb.loops()[0].tangent_joints(),
        &[] as &[usize],
        "B's joint is a corner"
    );
    let j = va.loops()[0].tangent_joints()[0];
    let places: Vec<SketchPlane<f64>> = [0.0, 1.0]
        .iter()
        .map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, *z)))
        .collect();
    for (sections, cusp_z) in [
        ([vec![a.clone()], vec![b.clone()]], 0.0),
        ([vec![b.clone()], vec![a.clone()]], 1.0),
    ] {
        let built = loft_body::<f64>(&sections, &places, 1, tol)
            .expect("mixed sections loft (same arc, different far vertex)");
        assert_eq!(topo::validate_geometric(&built.body, tol), Ok(()));
        let seam = built.seam_edges[0][j][0].unwrap();
        let marks = topo::contact_marks(&built.body, tol).expect("valid");
        let band = geom_core::Band::linear(tol).expect("a band");
        if std::hint::black_box(true) {
            let rest = topo::geometric(&built.body, tol).expect("valid");
            let tied = built
                .body
                .vertices()
                .filter(|(v, _)| !rest.facts().ties(*v).is_empty())
                .count();
            eprintln!(
                "SCAFFOLD disagree cusp_z {cusp_z}: mark {:?}, class {:?}, wedge {:?}, tied {tied}",
                marks.get(seam),
                rest.facts().class(seam),
                topo::edge_wedge(&built.body, seam, band)
            );
            continue;
        }
        match topo::edge_wedge(&built.body, seam, band) {
            Some(geom_brep::WedgeVerdict::InBand(stop)) => {
                assert_eq!(stop.rung(), geom_brep::WedgeRung::Span, "{stop:?}");
            }
            verdict => panic!("the seam escalates at a span: {verdict:?}"),
        }
        let rest = topo::geometric(&built.body, tol).expect("valid");
        assert_eq!(rest.facts().class(seam), None, "the seam earns no class");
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
    panic!("SCAFFOLD end");
}
