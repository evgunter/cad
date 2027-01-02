//! **An edge's end in the band's gap of a face is refused as its vertex's**
//! ([`BooleanDecision::EdgeEnd`]), on every lane of the sweep that reads an
//! edge's crossings of a face.
//!
//! A vertex stands within the zero band of its edges' ends and not on them,
//! so a vertex can be decided on a face while its edges' own ends there are
//! in the gap. Each row stands a corner of `A` so over a face of `B`: its
//! edges' ends [`GAP`] of the zero band off the face, its vertex stored
//! [`OFF`] of it off them, towards the face, and its edges rising from there
//! at a tenth, so that each carrier meets the face farther than the band
//! escalates before the edge begins. No crossing stands near the end, so a
//! lever that moves one is no use; the refusal names the vertex and the
//! face, and its lever is the vertex's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::curved_lane_spline_rows::{cover_all, spline_sheet, sweep_declared, wall};
use super::planar_lane_carrier_rows::{sweep_a, sweep_under};
use super::{EdgeEnds, VertexFaceRead, factored_crossing};
use crate::boolean::{
    BooleanDecision, BooleanError, CoverSide, DeclarationRead, EndAtFace, Operand,
};
use crate::entity::{EntityId, FaceKey, VertexKey};
use crate::gap_end_fixtures::{
    GAP, Seat, assert_the_ends_own, band, ends_at, flattened_cube, stood_off,
};
use crate::test_support_fixtures::{
    CylFrame, arc_cap, brick, cyl_wall_sheet, face_facing, set_sheet_sense,
};
use crate::{Body, CurveGeom};
use geom_brep::curve_face::{CrossWhy, Door};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Decide, Point3, Tol, Vec3};

/// The two faces of `B` the rows stand a corner over: a brick's top, and a
/// cylinder's wall from outside.
fn seats() -> [(&'static str, Body<f64>, FaceKey, Seat); 2] {
    let block = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), Tol::witness());
    let top = face_facing(&block, 1.0);
    let (round, _) = wall(1.0, 1.0, 1.2, (-1.0, 1.0));
    let side = first_face(&round);
    let up = core::f64::consts::FRAC_PI_2;
    [
        (
            "a plane",
            block,
            top,
            Seat {
                at: Point3::new(1.0, 1.0, 1.0),
                tangents: [Vec3::unit_x(), Vec3::unit_y()],
                normal: Vec3::unit_z(),
            },
        ),
        (
            "a wall",
            round,
            side,
            Seat {
                at: Point3::new(up.cos(), 1.0, 0.0),
                tangents: [Vec3::unit_z(), Vec3::unit_x()],
                normal: Vec3::unit_y(),
            },
        ),
    ]
}

/// The face of a sheet the sweep reads first: its two faces stand on one
/// carrier.
fn first_face(sheet: &Body<f64>) -> FaceKey {
    let (face, _) = sheet.faces().next().expect("a face");
    face
}

/// The sweep of `a` against `b` refuses on `vertex` against `face`: that
/// decision, its words, and the vertex and the face cited.
fn assert_the_vertexs(what: &str, a: &Body<f64>, (b, face): (&Body<f64>, FaceKey), v: VertexKey) {
    let Err(err) = sweep_a(a, b) else {
        panic!("{what}: an end in the gap refuses");
    };
    let read = match b.proven_face(face).expect_described() {
        geom::Surface::Plane { .. } => VertexFaceRead::Plane,
        _ => VertexFaceRead::Curved,
    };
    assert_refused(what, &err, (Operand::A, v), (face, read));
}

/// What a refusal of a vertex against a face read as `read` ends on: the
/// move, and against a curved face the tolerance [`GAP`] gives, or, where
/// that is below the least a run admits, that none does.
fn recourse(read: VertexFaceRead) -> String {
    let apart = "Recourse: move the parts so they clearly meet or clearly stand apart there";
    match read {
        VertexFaceRead::Plane => apart.to_owned(),
        VertexFaceRead::Curved
            if GAP * band().zero() * band().zero() / band().escalate()
                < geom_core::tolerance::EPS_MIN =>
        {
            format!("{apart}; {}", geom_core::floor_note("gap"))
        }
        VertexFaceRead::Curved => {
            format!("{apart}, or, if this gap is intended, tighten the tolerance below ")
        }
        VertexFaceRead::Covered => {
            "Recourse: move the parts so the vertex lies clearly on that face".to_owned()
        }
    }
}

/// As [`assert_the_vertexs`], of a refusal in hand.
fn assert_refused(
    what: &str,
    err: &BooleanError,
    (operand, vertex): (Operand, VertexKey),
    (face, read): (FaceKey, VertexFaceRead),
) {
    let (BooleanError::Escalated(asked) | BooleanError::CurvedPierceEscalated { asked, .. }) = err
    else {
        panic!("{what}: an escalation: {err:?}");
    };
    let (decision, diag) = (asked.decision(), asked.reading());
    let end = EndAtFace {
        operand,
        vertex,
        face,
        read,
    };
    assert_eq!(decision, BooleanDecision::EdgeEnd(end), "{what}: {err:?}");
    assert_the_ends_own(what, &diag);
    let text = err.render(geom_brep::recourse::Reading::Build);
    assert!(
        text.contains(&format!(
            "whether a vertex of one solid lies on a face of the other is undecided: {}. ",
            diag.payload()
        )) && text.contains(&recourse(read))
            && !text.contains("crossing"),
        "{what}: {text}"
    );
    // The words the vertex's own refusal has, on this reading.
    let vertexs = BooleanError::escalated_on(
        BooleanDecision::Coincidence(read.question(), DeclarationRead::Moot),
        diag,
    );
    let own = BooleanError::escalated_on(decision, diag);
    let said = |e: &BooleanError| e.render(geom_brep::recourse::Reading::Build);
    assert_eq!(said(&own), said(&vertexs), "{what}");
    let cited: Vec<_> = err.site().iter().map(|e| (e.side, e.key)).collect();
    for cite in [
        (operand, EntityId::Vertex(vertex)),
        (operand.other(), EntityId::Face(face)),
    ] {
        assert!(cited.contains(&cite), "{what}: {cite:?} in {cited:?}");
    }
}

/// **Straight edges**, on the planar lane and the curved: a cube flattened
/// along a diagonal, each corner in turn the one nearest the face, so that
/// the edge the sweep reads first ends there at its start for some and at
/// its stop for others. Red where the refusal is a crossing's, or names the
/// edge's other vertex.
#[test]
fn a_straight_edges_gap_end_is_its_vertexs() {
    for (name, b, face, seat) in seats() {
        let mut read = Vec::new();
        for corner in 0..8_u8 {
            let (a, v) = flattened_cube(corner, seat);
            read.push(ends_at(&a, v)[0]);
            assert_the_vertexs(&format!("{name}, corner {corner}"), &a, (&b, face), v);
        }
        for end in [SpanEnd::Start, SpanEnd::Stop] {
            assert!(
                read.contains(&end),
                "{name}: a corner read at its {end:?}: {read:?}"
            );
        }
    }
}

/// **An arc's**, on the planar lane and the curved: a circle's arc rising
/// from the corner, run from it and to it.
#[test]
fn an_arcs_gap_end_is_its_vertexs() {
    let slope = 0.1_f64;
    for (name, b, face, seat) in seats() {
        let gap = GAP * band().zero();
        let centre = seat.point(-slope.sin(), 0.0, gap + slope.cos());
        let [t1, t2] = seat.tangents;
        for (end, axis, span) in [
            (SpanEnd::Start, -t2, (slope, 0.8)),
            (SpanEnd::Stop, t2, (-0.8, -slope)),
        ] {
            let what = format!("{name}, at the arc's {end:?}");
            let circle =
                geom::Curve3::circle(centre, axis, geom_core::Size::fixture(1.0), -seat.normal);
            // The chord of the cap leaves the corner too, and its arc is
            // read first.
            let (mut a, cap) = arc_cap(circle, span, Vec3::zero(), Tol::witness());
            let back = a.faces().map(|(f, _)| f).find(|&f| f != cap).unwrap();
            let key = a.get_face(cap).unwrap().surface;
            let sense = geom_brep::FaceSense::AGAINST;
            a.set_face_surface(back, crate::euler::FaceSurface::Shared { key, sense })
                .unwrap();
            let v = stood_off(&mut a, seat.point(0.0, 0.0, gap), -seat.normal);
            assert_eq!(ends_at(&a, v)[0], end, "{what}: {t1:?}");
            assert_the_vertexs(&what, &a, (&b, face), v);
        }
    }
}

/// **A spline's**, on the planar lane and the curved: a quadratic rising
/// from the corner, run from it and to it.
#[test]
fn a_splines_gap_end_is_its_vertexs() {
    for (name, b, face, seat) in seats() {
        let gap = GAP * band().zero();
        let from = [(0.0, 0.0), (0.2, 0.02), (0.4, 0.1)].map(|(x, h)| seat.point(x, 0.0, gap + h));
        let [p, q, r] = from;
        let normal = seat.tangents[1];
        for (end, control) in [(SpanEnd::Start, [p, q, r]), (SpanEnd::Stop, [r, q, p])] {
            let what = format!("{name}, at the spline's {end:?}");
            let normal = if end == SpanEnd::Start {
                normal
            } else {
                -normal
            };
            let (mut a, _, _) = spline_sheet(control, [1.0; 3], normal);
            let v = stood_off(&mut a, p, -seat.normal);
            assert_eq!(ends_at(&a, v)[0], end, "{what}");
            assert_the_vertexs(&what, &a, (&b, face), v);
        }
    }
}

/// **A spline's that dips from its end into the face**, at slopes down to
/// a grazing one: it crosses the face thousands of zero bands or more from
/// the end, and what is undecided is the end's own distance. Red where the
/// refusal is a crossing's.
#[test]
fn a_dipping_splines_gap_end_is_its_vertexs() {
    for (name, b, face, seat) in seats() {
        let gap = GAP * band().zero();
        for slope in [1e-1, 1e-2, 1e-3, 1e-4, 1e-5] {
            let [p, q, r] = [(0.0, 0.0), (0.2, -0.2 * slope), (0.4, -0.05 - 0.4 * slope)]
                .map(|(x, h)| seat.point(x, 0.0, gap + h));
            let normal = -seat.tangents[1];
            for (end, control, normal) in [
                (SpanEnd::Start, [p, q, r], normal),
                (SpanEnd::Stop, [r, q, p], -normal),
            ] {
                let what = format!("{name}, dipping at {slope:e}, at the spline's {end:?}");
                let (mut a, _, _) = spline_sheet(control, [1.0; 3], normal);
                let v = stood_off(&mut a, p, -seat.normal);
                assert_eq!(ends_at(&a, v)[0], end, "{what}");
                assert_the_vertexs(&what, &a, (&b, face), v);
            }
        }
    }
}

/// **A covered spline's**: under a one-sided cover the vertex is asked
/// whether it lies on the face, and is moved onto it, since the contact
/// declared is against standing apart. Red where the end keeps the uncovered
/// face's question.
#[test]
fn a_covered_splines_gap_end_asks_the_covered_vertexs_question() {
    let [_, (_, b, face, seat)] = seats();
    let gap = GAP * band().zero();
    let control = [(0.0, 0.0), (0.2, 0.02), (0.4, 0.1)].map(|(x, h)| seat.point(x, 0.0, gap + h));
    let (mut a, _, _) = spline_sheet(control, [1.0; 3], seat.tangents[1]);
    let v = stood_off(&mut a, control[0], -seat.normal);
    let declared = cover_all(&a, &b, CoverSide::Off(geom_core::Sign::Positive));
    let err = sweep_declared(&a, &b, &declared).expect_err("an end in the gap refuses");
    let read = (face, VertexFaceRead::Covered);
    assert_refused("a covered spline", &err, (Operand::A, v), read);
}

/// **An end of an equal cylinder pair's edge against a bisector plane**
/// ([`factored_crossing`]), which stands for the partner wall there: a rim
/// arc of the unit wall about `z`, its near end `0.1` rad from the node
/// direction and in the gap of the plane `z = x`, read as the partner's
/// edge at a node. Red where the refusal is a crossing's, or names the
/// other end.
#[test]
fn a_partner_edges_gap_end_off_a_bisector_plane_is_its_vertexs() {
    let (near, reach) = (0.1_f64, 0.6);
    let height = near.cos() + GAP * band().zero() * 2f64.sqrt();
    let (mut y, _) = wall(1.0, near, reach, (height, height + 1.0));
    let corner = Point3::new(near.cos(), near.sin(), height);
    let plane = Vec3::new(-1.0, 0.0, 1.0) / 2f64.sqrt();
    let v = stood_off(&mut y, corner, -plane);
    let rim = y
        .edges()
        .find(|(_, e)| {
            [e.he_plus, e.he_minus]
                .iter()
                .any(|&he| y.get_half_edge(he).unwrap().start == v)
                && matches!(y.get_curve_geom(e.curve), Some(CurveGeom::Certified(c))
                    if c.carrier().is_curved())
        })
        .map(|(k, _)| k)
        .expect("the rim arc at the corner");
    let planes =
        [plane, Vec3::new(1.0, 0.0, 1.0) / 2f64.sqrt()].map(|normal| geom_brep::NodePlane {
            origin: Point3::origin(),
            normal,
            along: [Vec3::unit_z(); 2],
            lever: [2.0 * Vec3::unit_z().cross(normal).norm(); 2],
        });
    let partner = FaceKey::default();
    let err = factored_crossing::passes(
        (&y, Operand::B, partner),
        rim,
        Point3::new(0.0, 1.0, 0.0),
        planes,
        band(),
    )
    .err()
    .expect("an end in the gap refuses");
    assert_refused(
        "the partner's rim",
        &err,
        (Operand::B, v),
        (partner, VertexFaceRead::Curved),
    );

    // The same rim as the swept edge's, against the partner wall itself.
    let mut other = Body::<f64>::new();
    let about_x = CylFrame {
        axis: Vec3::unit_x(),
        u_ref: Vec3::unit_z(),
        ..CylFrame::canonical(1.0)
    };
    let side = cyl_wall_sheet(&mut other, about_x, (-0.5, 0.5), (0.2, 1.5), Tol::witness());
    set_sheet_sense(
        &mut other,
        side,
        geom_brep::FaceSense::AGAINST,
        Tol::witness(),
    );
    let (sections, _) = crate::boolean::glue::section_door(
        &crate::face_boxes::Indexed::fresh(&y, band()),
        &crate::face_boxes::Indexed::fresh(&other, band()),
        (&crate::boolean::Glue::none(), &[]),
        <f64 as crate::props::AtRestPolicy>::ssi_lane(),
        band(),
    );
    let declared = crate::boolean::GluedPairs {
        sections,
        ..Default::default()
    };
    let err = sweep_under(&y, &other, &declared).expect_err("an end in the gap refuses");
    assert_refused(
        "the swept rim",
        &err,
        (Operand::A, v),
        (first_face(&other), VertexFaceRead::Curved),
    );
}

/// **An end that is no vertex's keeps the crossing's decision**: where a
/// smooth junction's window is taken off the edge, the span's end there is
/// the window's own bound, so the curved lane names the pair's roots, and
/// the edge's other end still its vertex. Red where a windowed end names a
/// vertex, or takes the other end's name.
#[test]
fn a_windowed_end_names_no_vertex() {
    let b = band();
    let diag = f64::midpoint(b.zero(), b.escalate())
        .sign_within(b)
        .unwrap_err()
        .named(geom_core::test_support::StandIn::Reading.erased());
    let keys = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
    let (u, v) = {
        let mut vs = keys.vertex_points().map(|(k, _)| k);
        (vs.next().unwrap(), vs.next().unwrap())
    };
    let face = face_facing(&keys, 1.0);
    let line = geom::Curve3::line(Point3::origin(), geom_core::UnitVec3::along(Vec3::unit_x()));
    let (round, side) = wall(1.0, 1.0, 1.2, (-1.0, 1.0));
    let surface = round.proven_face(side).expect_described().clone();
    let whole = EdgeEnds::of(Operand::A, (face, VertexFaceRead::Curved), [u, v]);
    let read = |named, end| {
        let why = CrossWhy::End {
            door: Door::LineRoots,
            end,
            diag,
        };
        match super::crossing_refused(why, (&line, named), &surface, &super::door_escalates) {
            Err(BooleanError::Escalated(asked)) => asked.decision(),
            other => panic!("{end:?}: {other:?}"),
        }
    };
    let named = |vertex| {
        BooleanDecision::EdgeEnd(EndAtFace {
            operand: Operand::A,
            vertex,
            face,
            read: VertexFaceRead::Curved,
        })
    };
    let roots = BooleanDecision::WallRoots(crate::boolean::WallRung::Discriminant);
    for (windowed, want) in [
        (whole, [named(u), named(v)]),
        (whole.windowed(SpanEnd::Start), [roots, named(v)]),
        (whole.windowed(SpanEnd::Stop), [named(u), roots]),
    ] {
        let got = [SpanEnd::Start, SpanEnd::Stop].map(|end| read(windowed, end));
        assert_eq!(got, want);
    }
}
