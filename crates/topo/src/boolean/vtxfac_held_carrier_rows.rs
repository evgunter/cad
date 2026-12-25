//! **A held face's one-carrier verdict is consumed over both faces.**
//! `held_reads` passes over a face of the piercing body that lies on the
//! carrier of a face at the piercing vertex (`one_carrier`), so the
//! verdict decides whether a face holding the pierce point is read at
//! all; it is read over the ball enclosing both faces
//! ([`geom_brep::ConsumedExtent`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{PlannedRun, RingPlan, held_reads};
use crate::boolean::carrier_pair::carrier_pair_decided;
use crate::boolean::sectors::Leaned;
use crate::boolean::{Locus, Operand, VfContact};
use crate::entity::FaceKey;
use crate::euler::FaceSurface;
use crate::null::NewVertexSide;
use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet};
use geom_core::{Band, Point3, Tol, Vec3};

/// **A long wall tilted off a short one's carrier is read, not passed
/// over as its sibling.** One body holds two cylinder sheets of radius
/// `R` = 10 mm meeting at `v = (0, R, 0)`: a short one with `v` its
/// corner, 11 mm along the axis (the faces at the vertex), and a long
/// one, a metre along its axis, tilted by `θ` about the radial line
/// through `v`, which holds `v` inside. `θ` reads Zero at the short
/// sheet's own reach and definite over the long sheet's, so a ball of
/// the pierce's 11 mm arm, or of its runs' corner edges, passes the long
/// wall over as one carrier with the short one; the ball holding both
/// reads them apart, and the long wall is read.
#[test]
fn a_long_wall_tilted_off_a_short_ones_carrier_is_read() {
    const R: f64 = 0.01;
    const SHORT: f64 = 0.011;
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    // Zero at a reach of 30 mm, past the escalation at 0.5 m.
    let theta = band.zero() / 0.03;
    assert!(
        theta * 0.5 > band.escalate(),
        "the tilt must read definite over the long wall: {theta} against {band:?}"
    );
    let mut piercing = crate::Body::<f64>::new();
    let half_pi = core::f64::consts::FRAC_PI_2;
    let short = cyl_wall_sheet(
        &mut piercing,
        CylFrame::canonical(R),
        (half_pi, half_pi + 0.5),
        (0.0, SHORT),
        tol,
    );
    let long = cyl_wall_sheet(
        &mut piercing,
        CylFrame::tilted(R, theta),
        (half_pi - 1.0, half_pi + 1.0),
        (-0.5, 0.5),
        tol,
    );
    let p = Point3::new(0.0, R, 0.0);
    let vertex = piercing
        .vertices()
        .map(|(k, _)| k)
        .find(|&k| (piercing.resolve_vertex_point(k, crate::live::Proven) - p).norm() < 1e-15)
        .expect("the short sheet's corner is at v");
    let pierced = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), tol);
    let pierced_face = pierced
        .faces()
        .map(|(k, _)| k)
        .find(|&k| crate::face_normal::face_plane(&pierced, k).is_some())
        .unwrap();
    let line = Leaned::of_line(Vec3::unit_x());
    let cells = (
        (short, pierced_face),
        (Locus::InFace(short), Locus::InFace(pierced_face)),
    );
    let arm = geom_core::test_support::fixture_lever(SHORT);
    let plan = RingPlan {
        contact: VfContact {
            vertex,
            face: pierced_face,
        },
        piercing: Operand::A,
        point: p,
        normal: Vec3::unit_z(),
        strut_side: NewVertexSide::Below,
        runs: vec![PlannedRun {
            edge: crate::entity::EdgeKey::default(),
            germs: (
                (cells, line, geom_brep::SectionPick::Only),
                (cells, line.reversed(), geom_brep::SectionPick::Only),
            ),
            order: [(line, arm), (line.reversed(), arm)],
            bends: [None, None],
        }],
    };
    let reads = held_reads(
        &super::super::section_table::SectionTable::default(),
        &piercing,
        &pierced,
        &|_, _| true,
        &plan,
        band,
    )
    .expect("the plan has a run");
    assert!(
        !reads.is_empty(),
        "the long wall {long:?}, tilted {theta} off the short one's carrier, is passed over \
         as its sibling"
    );
}

/// `one_carrier` of `a` and `b`, held to the face-pair door's reading
/// of them.
fn as_the_door(what: &str, body: &crate::Body<f64>, a: FaceKey, b: FaceKey) -> bool {
    let band = Band::linear(Tol::witness()).unwrap();
    let door = carrier_pair_decided(body, a, body, b, band);
    let one = matches!(&door, Ok(Ok(verdict)) if verdict.clone().one().is_some());
    let pierce = super::one_carrier(body, a, b, band);
    assert_eq!(pierce, one, "{what}: the door reads {door:?}");
    pierce
}

/// **The pierce reads two faces as one carrier exactly where the
/// face-pair door does** ([`super::one_carrier`] against
/// [`carrier_pair_decided`]), on each kind of pair the two could part on.
/// It pins that they agree, and not the door's answers, but for a copy
/// and a sheet half as wide again.
///
/// - **Cylinder sheets.** On the sheet with axis and radius each off by
///   `0.9` of the zero band, each datum alone reads zero, and the two
///   together put its far side `1.8` of it off.
/// - **Two faces of one spline surface**, which has no description to
///   compare datum by datum.
/// - **A spindle face**, a kind the door has no reading of.
#[test]
fn the_pierce_and_the_face_pair_door_read_one_carrier_alike() {
    const R: f64 = 0.01;
    let tol = Tol::witness();
    let e = Band::linear(tol).unwrap().zero();
    let slid = |axis: f64, radius: f64| CylFrame {
        origin: Point3::new(0.0, -axis, 0.0),
        ..CylFrame::canonical(R + radius)
    };
    let sheets = [
        ("a copy", CylFrame::canonical(R), Some(true)),
        ("an axis off", slid(0.9 * e, 0.0), None),
        ("a radius off", slid(0.0, 0.9 * e), None),
        ("both off", slid(0.9 * e, 0.9 * e), None),
        ("a tilt", CylFrame::tilted(R, 0.9 * e / 0.011), None),
        ("a wider sheet", slid(0.0, 0.5 * R), Some(false)),
    ];
    for (what, frame, one) in sheets {
        let mut body = crate::Body::<f64>::new();
        let mut sheet =
            |frame, us: (f64, f64)| cyl_wall_sheet(&mut body, frame, us, (0.0, 0.011), tol);
        let first = sheet(CylFrame::canonical(R), (1.0, 2.0));
        let second = sheet(frame, (0.5, 2.5));
        let read = as_the_door(what, &body, first, second);
        if let Some(one) = one {
            assert_eq!(read, one, "{what}");
        }
    }

    let knots = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net = [
        (0.0, 0.0, 0.0),
        (0.0, 1.0, 0.2),
        (1.0, 0.0, 0.2),
        (1.0, 1.0, 0.0),
    ]
    .map(|(x, y, z)| Point3::new(x, y, z));
    let patch = geom::NurbsSurface::new(knots(), knots(), net.to_vec(), vec![1.0; 4]).unwrap();
    let (mut body, up) = {
        use crate::spline_region::rows::{rect, sheet};
        sheet(&patch, &rect((0.2, 0.8), (0.2, 0.8)))
    };
    let down = body.faces().map(|(f, _)| f).find(|&f| f != up).unwrap();
    let surface = geom::Surface::Nurbs(std::sync::Arc::new(patch));
    let sense = geom_brep::FaceSense::AGAINST;
    body.set_face_surface_unvouched_for_tests(down, FaceSurface::New { surface, sense })
        .unwrap();
    as_the_door("one spline surface", &body, up, down);

    let state = crate::fixtures::mvfs_state();
    let (mut body, face) = (state.body, state.face);
    let surface = geom::Surface::Spindle {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        sheet: geom::SpindleSheet::fixture(-0.5, 1.25, tol),
    };
    let sense = geom_brep::FaceSense::ALONG;
    body.set_face_surface(face, FaceSurface::New { surface, sense })
        .unwrap();
    as_the_door("a spindle face", &body, face, face);
}
