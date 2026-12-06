//! **The walk's arc premise, verified at the door** (issue 1571).
//!
//! `walk.rs` needs every boundary edge to be an iso curve of the chart
//! traversed on ONE branch. `props::require_iso_rectangle` certifies
//! the CARRIER; `props::require_one_chart_branch` certifies the
//! traversed ARC, and `curved::iso_rectangle_shape` asks both in that
//! order. These rows are the two π-rad witnesses the walk's
//! ledger names, from the outside, through the public `tessellate`.
//!
//! Each witness is a body that used to reach the walk: with debug
//! assertions on it panicked at the cross-face identification census
//! (issue 897) and with them off the walk returned a NON-watertight
//! mesh `Ok`; at finer δ it refused `CertificateExceeded`, a refusal
//! about the chord certificate rather than about the premise. What
//! these rows pin is that neither outcome is reachable any more: the
//! refusal is typed, names the premise, and comes before any mesh is
//! minted — at EVERY δ, which is the part `CertificateExceeded` never
//! gave.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::witness_bodies::{apex_crossing_bowtie, minted, pole_crossing_half_cap};
use geom_brep::props::PropsError;
use geom_core::Tol;
use mesh::TessellateError;
use topo::{Body, FaceKey};

/// Every face of `body` refuses at the shape door with the branch
/// predicate's own error, at every δ — the refusal is a fact about the
/// body's boundary statement, not about a chord budget.
fn refuses_the_branch_premise(name: &str, body: &Body<f64>, faces: [FaceKey; 2]) {
    let tol = Tol::witness();
    for delta in [0.5, 0.3, 0.2, 0.1, 0.05, 0.02] {
        let got = mesh::tessellate(body, delta, tol);
        match got {
            Err(TessellateError::UnsupportedCurvedShape {
                face,
                source: PropsError::NotOneChartBranch { .. },
            }) => assert!(
                faces.contains(&face),
                "{name} at δ={delta}: refused a face that is not one of {faces:?}"
            ),
            other => {
                panic!("{name} at δ={delta}: expected the branch premise refusal, got {other:?}")
            }
        }
    }
}

/// **Witness 1, the Euler-door body** (issue 1571's own construction):
/// the unit sphere whose ONE meridian edge is a great-circle arc over
/// the north pole. Before this unit the door admitted both faces and
/// the walk ran; now the door names the premise and no mesh is minted.
/// The body carries its minted images, as a finished body does: the
/// doors decide each face is no rectangle, and its lift has no reading
/// in one sheet of the chart (the arc passes the pole), so no lane takes
/// it and the door's verdict, with its recourse, is the refusal.
#[test]
fn the_pole_crossing_half_cap_refuses_at_the_door() {
    let (body, cap, rest) = pole_crossing_half_cap();
    refuses_the_branch_premise("half-cap", &minted(body), [cap, rest]);
}

/// **Witness 2's sibling on the other kind** — the cone bow tie, whose
/// generators run through the apex. Found by this unit's class sweep:
/// the shape door admitted it and the walk mis-read it exactly as it
/// mis-read the half-cap (a debug build panicked at the issue-897
/// census at δ = 0.5, `CertificateExceeded` below it).
///
/// **The shape door now reaches this body first, and by its own
/// name.** `require_iso_rectangle` requires every rim to encode the
/// same material side, and the bow tie's second face states two rims
/// that do not: its refusal is `props_rim_side`, raised before
/// `require_one_chart_branch` is asked. What the row pins is unchanged
/// — no mesh is minted, at every δ, and the refusal is typed and names
/// a premise rather than a chord budget — but the premise it names is
/// the shape one. The branch premise's own cone witness is the
/// props-level row `an_apex_crossing_generator_is_not_one_chart_branch`
/// (`geom-brep`), on a hand-built bow whose rims do not contradict;
/// this body no longer reaches the branch door through `tessellate`,
/// and the row for a body that does is
/// `work/tesslane/apex-crossing-branch-premise-has-no-body-level-witness.md`.
#[test]
fn the_apex_crossing_bowtie_refuses_at_the_shape_door() {
    let (body, f0, f1) = apex_crossing_bowtie();
    let body = minted(body);
    let tol = Tol::witness();
    for delta in [0.5, 0.3, 0.2, 0.1, 0.05, 0.02] {
        match mesh::tessellate(&body, delta, tol) {
            Err(TessellateError::UnsupportedCurvedShape {
                face,
                source:
                    PropsError::NotIsoRectangle {
                        what: "props_rim_side",
                    },
            }) => assert!(
                [f0, f1].contains(&face),
                "bow tie at δ={delta}: refused a face that is not one of {:?}",
                [f0, f1]
            ),
            other => {
                panic!("bow tie at δ={delta}: expected the shape premise refusal, got {other:?}")
            }
        }
    }
}

/// **The props-side finding is closed by the side reader, not by this
/// door** (issue 1598). `mass_properties` still does not cite the
/// branch predicate — citing it there would retract CERT-1, whose rows
/// measure pole-crossing arcs exactly — and the half-cap A still
/// measures, exactly as before. What changed is the complement: the
/// north pole lies on its loop and the south pole inside it, and a
/// chart pole inside a face is a vertex of it, so the face's bit
/// contradicts the side its loop encodes and the closed form refuses
/// `SenseContradicted`. The body answered `0.0` for a closed unit
/// sphere — two faces bounded by the same two edges traversed opposite
/// ways, equal and opposite fluxes — and now it answers the refusal,
/// naming the face it came from.
#[test]
fn mass_properties_reports_the_side_refusal_on_the_half_cap() {
    let (body, cap, rest) = pole_crossing_half_cap();
    // Raw door: the measured body is a body still carrying construction scaffolding, which tier 3 refuses (ScaffoldAtRest).
    let got = topo::test_support::measure_unvalidated(
        &body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    );
    let Err(topo::MassPropsError::Face { face, source }) = got else {
        panic!("issue 1598: the closed sphere must refuse, not measure; got {got:?}");
    };
    assert_eq!(face, rest, "the L-shaped complement is the refusing face");
    assert_eq!(source, PropsError::SenseContradicted);
    // Face A is untouched: the half-cap's own closed form measures it
    // exactly, which is what kept this defect out of reach of a branch
    // door (CERT-1's rows admit the pole-crossing arc on purpose).
    let face_a = body.get_face(cap).expect("the half-cap");
    let surface = body.face_surface(cap).expect("its sphere");
    let (outer, _) = topo::props::loop_edges(body.cycle_loop(face_a.outer).expect("a cycle loop"))
        .expect("its loop");
    let band = geom_core::Band::linear(Tol::witness()).expect("band");
    let fc = geom_brep::props::curved_face(surface, &outer, face_a.sense, band)
        .expect("the half-cap still measures");
    let exact = core::f64::consts::PI * (1.0 - 0.5);
    assert!(
        (fc.area - exact).abs() < 1e-12 * exact,
        "half-cap area {} vs exact {exact}",
        fc.area
    );
}

/// **The branch door's arms mirror the chart's own singularity
/// enumeration, executed.** `require_one_chart_branch` decides on the
/// sphere and the cone and answers `Ok(())` unconditionally on the
/// cylinder and the torus. That asymmetry is not a choice — it is
/// `Chart::poles()`, the kernel's own list of where a chart is
/// singular: sphere 2, cone 1, cylinder 0, torus 0. The props-side
/// rows cannot say so (`topo` sits above `geom-brep`, so that crate's
/// tests cannot name `Chart`), and a row that only asserts `Ok(())`
/// against an unconditional arm cannot go red at all. This one can, in
/// both directions: give a chart a singularity the door does not
/// decide, or take one away that it does, and the equivalence breaks.
///
/// Each shape below runs its kind's own "span through the axis region"
/// — the arc that WOULD leave the branch if the chart had one there.
#[test]
fn the_branch_doors_arms_mirror_the_charts_own_singularities() {
    use geom::{Curve3, Surface};
    use geom_brep::props::{LoopEdge, require_one_chart_branch};
    use geom_core::{Band, Point3, Vec3};
    use topo::Chart;

    let band = Band::linear(Tol::witness()).unwrap();
    let edge = |c: Curve3<f64>, a: f64, b: f64, s: u32, e: u32| {
        let (t0, t1, fwd) = if a < b { (a, b, true) } else { (b, a, false) };
        LoopEdge::hand_built(c, t0, t1, fwd, s, e)
    };
    let s2 = core::f64::consts::FRAC_1_SQRT_2;
    let pi = core::f64::consts::PI;

    let sphere = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::<f64>::new(0.0, 0.0, 0.0),
            Vec3::<f64>::new(0.0, 0.0, 1.0),
            Vec3::<f64>::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let cone = Surface::Cone {
        frame: geom::Frame::new(
            Point3::<f64>::new(0.0, 0.0, 0.0),
            Vec3::<f64>::new(0.0, 0.0, 1.0),
            Vec3::<f64>::new(1.0, 0.0, 0.0),
        ),
        half_angle: geom::HalfAngle::fixture(core::f64::consts::FRAC_PI_4),
    };
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::<f64>::new(0.0, 0.0, 0.0),
            Vec3::<f64>::new(0.0, 0.0, 1.0),
            Vec3::<f64>::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let torus = Surface::Torus {
        frame: geom::Frame::new(
            Point3::<f64>::new(0.0, 0.0, 0.0),
            Vec3::<f64>::new(0.0, 0.0, 1.0),
            Vec3::<f64>::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(1.0, 0.25, geom_core::Tol::witness()),
    };

    // A great-circle arc from latitude 0.5 OVER the north pole.
    let sphere_face = vec![edge(
        Curve3::circle(
            Point3::<f64>::new(0.0, 0.0, 0.0),
            Vec3::<f64>::new(0.0, -1.0, 0.0),
            geom_core::Size::fixture(1.0),
            Vec3::<f64>::new(1.0, 0.0, 0.0),
        ),
        0.5,
        pi - 0.5,
        0,
        1,
    )];
    // A generator segment THROUGH the apex.
    let cone_face = vec![edge(
        Curve3::line(
            Point3::<f64>::new(0.0, 0.0, 0.0),
            geom::stated_direction(Vec3::<f64>::new(s2, 0.0, s2)),
        ),
        -1.0,
        1.0,
        0,
        1,
    )];
    // A generator segment spanning the axis LEVEL — the cylinder's
    // nearest analogue, and no singularity is there to cross.
    let cylinder_face = vec![edge(
        Curve3::line(
            Point3::<f64>::new(1.0, 0.0, 0.0),
            geom::stated_direction(Vec3::<f64>::new(0.0, 0.0, 1.0)),
        ),
        -5.0,
        5.0,
        0,
        1,
    )];
    // A minor circle wrapping one and a half turns.
    let torus_face = vec![edge(
        Curve3::circle(
            Point3::<f64>::new(1.0, 0.0, 0.0),
            Vec3::<f64>::new(0.0, 1.0, 0.0),
            geom_core::Size::fixture(0.25),
            Vec3::<f64>::new(1.0, 0.0, 0.0),
        ),
        0.0,
        1.5 * core::f64::consts::TAU,
        0,
        1,
    )];

    for (name, surface, face, poles) in [
        ("sphere", &sphere, &sphere_face, 2),
        ("cone", &cone, &cone_face, 1),
        ("cylinder", &cylinder, &cylinder_face, 0),
        ("torus", &torus, &torus_face, 0),
    ] {
        let chart = Chart::of(surface).expect("an analytic chart");
        assert_eq!(
            chart.poles().len(),
            poles,
            "{name}: the chart's own singularity count moved"
        );
        let refused = require_one_chart_branch(surface, face, band).is_err();
        assert_eq!(
            refused,
            poles > 0,
            "{name}: the branch door decides iff the chart has a singularity to cross \
             ({poles} pole(s), door refused = {refused})"
        );
    }
}
