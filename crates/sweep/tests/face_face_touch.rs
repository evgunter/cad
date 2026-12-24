//! A solid touching another, or itself, along a tangent line through
//! two faces' interiors: a face–face record of the two faces, with no
//! edge on the line (`crates/topo/README.md` C7).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_core::{Band, Point2, Tol};
use geom_core::{RigidMotion, Turns, UnitVec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::ExtrudeSide;
use sweep::test_support::{brick, finished, sketch_at};
use sweep::{Extrusion, extrude};
use topo::boolean::BooleanResult;
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}

/// A circle of radius `r` about `(cx, cy)` with its two vertices at
/// angles `phase` and `phase + π`.
fn circle(cx: f64, cy: f64, r: f64, phase: f64) -> ProfileLoop<f64> {
    let at = |t: f64| Point2::new(cx + r * t.cos(), cy + r * t.sin());
    bulge_loop(vec![
        (at(phase), 1.0),
        (at(phase + core::f64::consts::PI), 1.0),
    ])
}

fn ext(what: &str, loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> AtRestBody<f64> {
    let profile = Profile::new(sketch_at(z0), loops).validate(tol()).unwrap();
    let body: Body<f64> = extrude(
        &profile,
        Extrusion::Distance {
            depth: h,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body
    .into_body();
    finished(what, body, tol())
}

fn point(body: &Body<f64>, v: topo::VertexKey) -> [f64; 3] {
    let (_, p) = body.vertex_points().find(|(k, _)| *k == v).unwrap();
    [p.x, p.y, p.z]
}

/// Each record's two cells' carrier kinds, faces only.
fn face_pairs(r: &topo::BooleanBody<f64>) -> Vec<(SurfaceKind, SurfaceKind)> {
    let kind = |f: topo::FaceKey| r.body.face_surface(f).unwrap().kind();
    r.contacts()
        .face_face()
        .map(|(x, y)| {
            let (p, q) = (kind(x), kind(y));
            if p == SurfaceKind::Plane {
                (p, q)
            } else {
                (q, p)
            }
        })
        .collect()
}

/// A unit disc about (1, 0) inside a disc of radius 2 about the origin,
/// tangent from inside along x = 2, y = 0, each circle's vertices off
/// that line, caps coplanar or the inner disc run past both. The outer
/// disc's cap circles touch the inner wall mid-arc, on the line the glue
/// decided, and the crossing layer reads them there: the union, the
/// common part and the inner less the outer build at their closed forms,
/// tier 3 and 3′ valid with no record, the sheets' material on one side
/// of the line or the other. `A ∖ B` leaves the crescents between the
/// walls material, which owes two coincident cusp edges no arm builds
/// (`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`):
/// with the inner disc run past both caps the carry refuses the walls'
/// face–face record, and with the caps coplanar the result gate
/// refuses the record's pair as missing its cusp edges.
#[test]
fn a_nested_disc_with_its_vertices_off_the_line_answers_but_its_crescent() {
    use core::f64::consts::PI;
    let half_pi = core::f64::consts::FRAC_PI_2;
    let a = ext("fat", vec![circle(0.0, 0.0, 2.0, half_pi)], 0.0, 1.0);
    let b = ext("thin", vec![circle(1.0, 0.0, 1.0, half_pi)], 0.0, 1.0);
    let tall = ext("tall thin", vec![circle(1.0, 0.0, 1.0, half_pi)], -1.0, 3.0);
    for (what, got, want) in [
        ("A ∪ B", topo::union(&a, &b, tol()), 4.0 * PI),
        ("B ∪ A", topo::union(&b, &a, tol()), 4.0 * PI),
        ("A ∩ B", topo::intersect(&a, &b, tol()), PI),
        ("B ∩ A", topo::intersect(&b, &a, tol()), PI),
    ] {
        let Ok(BooleanResult::Body(r)) = got else {
            panic!("{what}: a body, got {got:?}");
        };
        let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
        assert!(
            (v - want).abs() < 1e-9 * want,
            "{what}: volume {v}, want {want}"
        );
        assert_eq!(
            topo::validate_geometric(&r.body, tol()),
            Ok(()),
            "{what}: tier 3"
        );
        assert_eq!(
            topo::validate_pseudomanifold(&r.body, r.contacts(), tol()),
            Ok(()),
            "{what}: tier 3′"
        );
        assert!(
            r.contacts().is_empty(),
            "{what}: no record, got {:?}",
            r.contacts()
        );
    }
    let got = topo::subtract(&b, &a, tol());
    assert!(
        matches!(got, Ok(BooleanResult::Empty)),
        "B ∖ A: empty, got {got:?}"
    );
    let got = topo::subtract(&a, &tall, tol());
    assert!(
        matches!(got, Err(topo::BooleanError::CarryRefused { .. })),
        "A ∖ tall B: the material crescent's refusal, got {got:?}"
    );
    let got = topo::subtract(&a, &b, tol());
    assert!(
        matches!(
            &got,
            Err(topo::BooleanError::ResultInvalid { findings })
                if matches!(
                    findings.as_slice(),
                    [topo::ValidationError::CuspEdgesMissing { .. }]
                )
        ),
        "A ∖ B: the result gate refuses the walls' material crescent as its missing cusp \
         edges, got {:?}",
        got.map(|_| ())
    );
}

/// A rod resting on a plate's side face along a ruling through both
/// faces' interiors, its vertices off the ruling. The union is two
/// solids carrying the face–face record of the plate's face and the
/// rod's wall. A union with a box bridging the rod's top to the plate's
/// joins them into one solid, and the record, carried as the first
/// union's, lands on the plate's face and the piece of the rod's wall
/// still on it; the tier-3′ pass confirms it. Carried with the first
/// union's edge–face records as well, the bottom cap circle's lands
/// beside it, read as a point touch of the circle and the plate's face,
/// and the top cap's, whose touch point the bridge swallows, is
/// consumed.
#[test]
fn a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it() {
    let pi = core::f64::consts::PI;
    let plate = finished(
        "plate",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.25, 0.5);
    let u = match topo::union(&plate, &rod, tol()) {
        Ok(BooleanResult::Body(u)) => u,
        other => panic!("plate ∪ rod: {:?}", other.map(|_| ())),
    };
    assert_eq!(u.body.solids().count(), 2, "plate ∪ rod: two solids");
    let v = topo::test_support::pinned_volume("the measured body", &u.body, tol()).volume;
    assert!(
        (v - (16.0 + 0.125 * pi)).abs() < 1e-9,
        "plate ∪ rod: volume {v}"
    );
    assert_eq!(
        face_pairs(&u),
        [(SurfaceKind::Plane, SurfaceKind::Cylinder)],
        "plate ∪ rod: the face–face record of the plate's face and the rod's wall"
    );
    let (side, _) = u.contacts().face_face().next().unwrap();
    let plane = |f: topo::FaceKey| u.body.face_surface(f).unwrap().kind() == SurfaceKind::Plane;
    let side = if plane(side) {
        side
    } else {
        u.contacts().face_face().next().unwrap().1
    };
    // Each cap circle touches the plate's face at one point inside its
    // arc: an edge–face record of the circle and that face.
    let ef: Vec<_> = u.contacts().edge_face().collect();
    let heights: Vec<f64> = ef
        .iter()
        .map(|&(e, f)| {
            assert_eq!(f, side, "plate ∪ rod: a cap record names the plate's face");
            let zs: Vec<f64> = u
                .body
                .half_edges()
                .filter(|(_, h)| h.edge == e)
                .map(|(_, h)| point(&u.body, h.start)[2])
                .collect();
            assert!(
                zs.windows(2).all(|w| w[0] == w[1]),
                "plate ∪ rod: a cap record's edge lies at one height: {zs:?}"
            );
            zs[0]
        })
        .collect();
    assert_eq!(
        heights,
        [0.25, 0.75],
        "plate ∪ rod: the bottom and top cap circles' edge–face records"
    );
    // The face–face record cites the one row the glue door recorded for
    // its tangency.
    let tangent: Vec<usize> = u
        .coincidences
        .iter()
        .enumerate()
        .filter(|(_, c)| c.relation == topo::Relation::SurfaceTangent)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        tangent.len(),
        1,
        "plate ∪ rod: one tangency row: {:?}",
        u.coincidences
    );
    assert_eq!(
        u.coincidences[tangent[0]].site,
        topo::DecisionSite::TangentWitness,
        "plate ∪ rod: the tangency row is the glue door's"
    );
    let cites: Vec<_> = u
        .contacts()
        .rows()
        .iter()
        .find(|r| matches!(r.kind(), topo::ContactKind::FaceFace(..)))
        .unwrap()
        .cites
        .iter()
        .collect();
    assert_eq!(
        cites,
        [topo::Backing::Decided(u32::try_from(tangent[0]).unwrap())],
        "plate ∪ rod: the face–face record cites the tangency row"
    );
    let bridge = finished(
        "bridge",
        brick::<f64>((-1.0, 1.0), (1.0, 2.5), (0.6, 1.6), tol()),
        tol(),
    );
    let bridged = |records| {
        topo::boolean_op_with(
            topo::BooleanOp::Union,
            &keeping(&u.body, records),
            &bridge,
            topo::SweepStrategy::Realized,
            tol(),
        )
    };
    match bridged(face_face(u.contacts())) {
        Ok(BooleanResult::Body(r)) => {
            assert_eq!(r.body.solids().count(), 1, "∪ bridge: one solid");
            let v = topo::test_support::pinned_volume("the measured body", &r.body, tol()).volume;
            let want = 18.2 + 0.85 * pi / 8.0;
            assert!((v - want).abs() < 1e-9, "∪ bridge: volume {v}, want {want}");
            assert_eq!(
                face_pairs(&r),
                [(SurfaceKind::Plane, SurfaceKind::Cylinder)],
                "∪ bridge: the record lands on the plate's face and the rod's wall"
            );
            // The bridge's bottom meets the plate's face along a line and
            // the rod's wall along a half circle, tangent at the touch
            // line's end: two minted edges meeting at a point, which the
            // boolean decides at its door.
            let ee: Vec<Vec<topo::Backing>> = r
                .contacts()
                .rows()
                .iter()
                .filter(|row| matches!(row.kind(), topo::ContactKind::EdgeEdge(..)))
                .map(|row| row.cites.iter().collect())
                .collect();
            // The one reading of the pair, which the gate re-derives the
            // point through, puts the touch line's end strictly inside
            // each edge.
            let (e1, e2) = r.contacts().edge_edge().next().unwrap();
            let at = topo::test_support::edges_meet_at_a_point(&r.body, e1, e2, tol())
                .expect("∪ bridge: the two edges meet at one point");
            assert!(
                (at - geom_core::Point3::new(0.0, 2.0, 0.6)).norm() < 1e-9,
                "∪ bridge: they meet at the touch line's end: {at:?}"
            );
            // Strictly inside each: its nearest sample of the edge's own
            // span lies on the point, away from both of the span's ends.
            for e in [e1, e2] {
                let c = r.body.stored_curve(e).unwrap();
                let (t0, t1) = c.params();
                let (k, gap) = (0..=1024)
                    .map(|i| {
                        (
                            i,
                            (c.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 1024.0) - at).norm(),
                        )
                    })
                    .min_by(|x, y| x.1.total_cmp(&y.1))
                    .unwrap();
                assert!(
                    gap < 1e-2 && (8..=1016).contains(&k),
                    "∪ bridge: the point is inside edge {e:?}: nearest sample {k} of 1024, {gap}"
                );
            }
            // The door's decision is the meeting of the record's own two
            // faces, the plate's and the rod wall's, at its own site.
            let (fa, fb) = u.contacts().face_face().next().unwrap();
            let mut faces = [
                topo::RowCell::face(topo::Operand::A, fa),
                topo::RowCell::face(topo::Operand::A, fb),
            ];
            faces.sort();
            let door = |c: &topo::Backing| match c {
                topo::Backing::Decided(k) => r.coincidences.get(usize::try_from(*k).unwrap()),
                topo::Backing::Carried { .. } => None,
            };
            assert!(
                matches!(&ee[..], [cites] if cites.iter().any(|c| matches!(c, topo::Backing::Carried { .. }))
                    && cites.iter().filter_map(door).any(|row| row.relation == topo::Relation::Meet
                        && row.site == topo::DecisionSite::MintedEdgesMeet
                        && row.cells == faces
                        && row.more == [None; 3])),
                "∪ bridge: the minted edges' meeting cites the carried record and the door's \
                 meeting of the record's two faces: {ee:?} {:?}",
                r.coincidences
            );
            assert_eq!(
                topo::validate_pseudomanifold(&r.body, r.contacts(), tol()),
                Ok(()),
                "∪ bridge: tier 3′ with the landed record"
            );
        }
        other => panic!("∪ bridge: {:?}", other.map(|_| ())),
    }
    match bridged(u.contacts().clone()) {
        Ok(BooleanResult::Body(r)) => {
            assert_eq!(
                r.body.solids().count(),
                1,
                "∪ bridge, every record: one solid"
            );
            let ef: Vec<f64> = r
                .contacts()
                .edge_face()
                .map(|(e, _)| edge_ends(&r.body, e)[0][2])
                .collect();
            assert_eq!(
                (face_pairs(&r).len(), ef),
                (1, vec![0.25]),
                "∪ bridge, every record: the face–face record and the bottom cap's land; the \
                 top cap's touch point is inside the bridge"
            );
            assert_eq!(
                topo::validate_pseudomanifold(&r.body, r.contacts(), tol()),
                Ok(()),
                "∪ bridge, every record: tier 3′ confirms the landed records"
            );
        }
        other => panic!("∪ bridge, every record: {:?}", other.map(|_| ())),
    }
}

/// **A decided tangent touch refuses typed as what it is.** The rod on
/// the plate ([`a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`]),
/// bridged holding only its face–face record ([`bridge_posed`]): the
/// bridge's floor `z = 0.6`, pinched where the rod's wall meets the
/// plate's face, has two rim edges tangent at (0, 2, 0.6), the plate's line
/// and the rod's arc, inside both and at no vertex. The bridge's door
/// decides that meeting and its record cites the decision
/// (`DecisionSite::MintedEdgesMeet`), so the point is named, and the
/// question can cut both edges there (the arc is a circle on the floor's
/// plane and a coordinate line of the rod's cylinder). But the two edges
/// are tangent, so the meeting is not shown to cross at first order, and
/// the question would read the faces' second-order parting there as a
/// crossing (`work/embedgate/a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body.md`):
/// tier 3′ refuses it `SelfContactUnread { kind: EdgeMeetingTangent }`.
/// Behind it, tier 3′'s link at the point would not read the floor
/// holding both edges there
/// (`work/embedgate/tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face.md`).
/// The gate reports one finding per solid: this asserts the reported
/// one, not the full set, behind which the landed touch line's `FaceFace`
/// is unread too.
#[test]
fn a_bridges_floor_pinched_at_the_rods_touch_refuses_its_decided_tangent_typed() {
    let got = bridge_posed(1.0, 0.0, 0.0, false, true);
    let kinds: Vec<topo::UnreadTie> = match &got {
        Err(topo::BooleanError::ResultInvalid { findings }) => findings
            .as_slice()
            .iter()
            .filter_map(|f| match f {
                topo::ValidationError::SelfContactUnread { kind, .. } => Some(*kind),
                _ => None,
            })
            .collect(),
        other => panic!(
            "∪ bridge refuses at the gate: {:?}",
            other.as_ref().map(|_| ())
        ),
    };
    assert_eq!(
        kinds,
        [topo::UnreadTie::EdgeMeetingTangent],
        "∪ bridge: the decided tangent touch refuses typed: {:?}",
        got.as_ref().map(|_| ())
    );
}

/// The ends of `e`, from its half-edges' starts.
fn edge_ends(body: &Body<f64>, e: topo::EdgeKey) -> Vec<[f64; 3]> {
    body.half_edges()
        .filter(|(_, h)| h.edge == e)
        .map(|(_, h)| point(body, h.start))
        .collect()
}

/// **A cap circle's point touch is read where it is.** The union of the
/// rod and the plate passes its own 3′ on the cap circles' edge–face
/// records (the cross-solid curved search stays undecided, RESTREAD's
/// row, and is the only finding). A step block glued under the rod's
/// bottom cap, past x = 0.2, divides that cap's circle at (0.4, 2.2):
/// carrying every record, the union of the step lands the bottom cap's
/// record on the piece from (−0.5, 2.5) to (0.4, 2.2), which holds the
/// touch point (0, 2), and not on the piece past it.
#[test]
fn a_cap_circles_point_touch_is_read_and_lands_on_the_piece_holding_it() {
    let plate = finished(
        "plate",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.25, 0.5);
    let u = match topo::union(&plate, &rod, tol()) {
        Ok(BooleanResult::Body(u)) => u,
        other => panic!("plate ∪ rod: {:?}", other.map(|_| ())),
    };
    let caps: Vec<topo::EdgeKey> = u.contacts().edge_face().map(|(e, _)| e).collect();
    let findings = topo::validate_pseudomanifold(&u.body, u.contacts(), tol())
        .err()
        .unwrap_or_default();
    assert!(
        findings
            .iter()
            .all(|f| matches!(f, topo::ValidationError::CensusUndecidable { .. })),
        "plate ∪ rod: 3′ reads both cap records; only the cross-solid search is undecided: \
         {findings:?}"
    );
    assert_eq!(caps.len(), 2, "plate ∪ rod: two cap records");
    let step = finished(
        "step",
        brick::<f64>((0.2, 1.0), (2.2, 3.5), (-0.5, 0.25), tol()),
        tol(),
    );
    let r = match topo::boolean_op_with(
        topo::BooleanOp::Union,
        &u.body,
        &step,
        topo::SweepStrategy::Realized,
        tol(),
    ) {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("∪ step: {:?}", other.map(|_| ())),
    };
    let landed: Vec<Vec<[f64; 3]>> = r
        .contacts()
        .edge_face()
        .map(|(e, _)| edge_ends(&r.body, e))
        .filter(|ends| ends[0][2] == 0.25)
        .collect();
    let near = |p: [f64; 3], q: [f64; 3]| p.iter().zip(q).all(|(a, b)| (a - b).abs() < 1e-9);
    let holds = |ends: &Vec<[f64; 3]>| {
        let want = [[-0.5, 2.5, 0.25], [0.4, 2.2, 0.25]];
        (near(ends[0], want[0]) && near(ends[1], want[1]))
            || (near(ends[0], want[1]) && near(ends[1], want[0]))
    };
    assert!(
        landed.len() == 1 && holds(&landed[0]),
        "∪ step: the bottom cap's record is on the piece holding the touch point: {landed:?}"
    );
    let past = r.body.edges().any(|(e, _)| {
        let ends = edge_ends(&r.body, e);
        ends.iter().any(|&p| near(p, [0.5, 2.5, 0.25]))
            && ends.iter().any(|&p| near(p, [0.4, 2.2, 0.25]))
    });
    assert!(
        past,
        "∪ step: the cap circle's piece past the cut is an edge of the result"
    );
}

/// The n-ary union of `bodies`, ranked in list order: its judgements
/// and its steps.
fn nary_union(what: &str, bodies: &[&AtRestBody<f64>]) -> topo::NaryRun<f64> {
    let members: Vec<topo::NaryMember<'_, f64>> = bodies
        .iter()
        .zip(0..)
        .map(|(&body, rank)| topo::NaryMember { body, rank })
        .collect();
    let run = topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol(),
    );
    assert!(
        matches!(run.end, topo::NaryEnd::Built),
        "{what}: {:?}",
        run.end
    );
    run
}

/// **A step handed its tangency records the touch as the op that
/// decided it does**: the rod and the plate, beside a block far from
/// both, united by the n-ary door; the step joining the rod is given
/// the pair's tangency and carries the judgement's face–face record,
/// citing a row that restates the given decision on its margin.
#[test]
fn a_given_tangency_through_both_interiors_records_the_face_face_touch() {
    let plate = finished(
        "plate",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.25, 0.5);
    let far = finished(
        "far",
        brick::<f64>((10.0, 11.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    );
    let built = nary_union("plate ∪ rod ∪ far", &[&plate, &rod, &far]);
    let [judged] = &built.judgements[..] else {
        panic!("plate ∪ rod ∪ far: one judgement, the plate and the rod");
    };
    assert_eq!(
        judged.body.verdicts.len(),
        1,
        "plate ∪ rod: one verdict, the tangency"
    );
    let at = judged
        .body
        .coincidences
        .iter()
        .position(|row| row.relation == topo::Relation::SurfaceTangent)
        .unwrap();
    let decision = judged.body.coincidences[at];
    let stepped = &built.steps[0].body;
    assert_eq!(
        stepped.contacts().face_face().collect::<Vec<_>>(),
        judged.body.contacts().face_face().collect::<Vec<_>>(),
        "plate ∪ rod, given: the face–face record the judged union carries"
    );
    let cites: Vec<_> = stepped
        .contacts()
        .rows()
        .iter()
        .find(|r| matches!(r.kind(), topo::ContactKind::FaceFace(..)))
        .unwrap()
        .cites
        .iter()
        .collect();
    let [topo::Backing::Decided(k)] = cites[..] else {
        panic!("plate ∪ rod, given: the face–face record cites {cites:?}");
    };
    let row = stepped.coincidences[k as usize];
    assert_eq!(
        (row.cells, row.relation, row.site, row.margin),
        (
            decision.cells,
            decision.relation,
            decision.site,
            decision.margin
        ),
        "plate ∪ rod, given: the cited row restates the given decision"
    );
    assert_eq!(
        built.steps[0].restates(k as usize),
        Some(
            &[topo::JudgedRow {
                judgement: 0,
                row: at
            }][..]
        ),
        "plate ∪ rod, given: the door says the row stands for the judged tangency"
    );
}

/// **A carried edge–face or face–face row is validated at the door**,
/// as its siblings are: a key that does not resolve and an edge–face
/// row whose edge bounds its face (no record: their interiors cannot
/// meet) each refuse there, and a face–face row naming one face twice
/// is no record at all. No gate confirms such a row, so the operand
/// holds it unconfirmed (`topo::test_support::unconfirmed`).
#[test]
fn a_carried_curve_touch_row_with_a_bad_key_refuses_at_the_door() {
    let plate = finished(
        "plate",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.25, 0.5);
    let u = match topo::union(&plate, &rod, tol()) {
        Ok(BooleanResult::Body(u)) => u,
        other => panic!("plate ∪ rod: {:?}", other.map(|_| ())),
    };
    let far = finished(
        "far",
        brick::<f64>((-0.1, 0.1), (1.4, 1.6), (0.4, 0.6), tol()),
        tol(),
    );
    let (edge, face) = u.contacts().edge_face().next().unwrap();
    let (fa, _) = u.contacts().face_face().next().unwrap();
    let rim = u
        .body
        .half_edges()
        .find(|&(he, _)| u.body.face_of_half_edge(he) == Some(face))
        .map(|(_, h)| h.edge)
        .unwrap();
    // Each pair is built in an empty body, which holds no cell and so
    // bounds none: what the door reads off the operand is checked
    // against `u`.
    let one = |x, y| -> topo::ContactRecords {
        [topo::Cited::new(
            topo::Contact::new(&topo::Body::<f64>::new(), x, y).unwrap(),
            topo::Cites::decided(0),
        )]
        .into_iter()
        .collect()
    };
    let bare = keeping(&u.body, topo::ContactRecords::default());
    let (ef, ff) = (
        |edge, face| one(topo::Cell::Edge(edge), topo::Cell::Face(face)),
        |a, b| one(topo::Cell::Face(a), topo::Cell::Face(b)),
    );
    assert_eq!(
        topo::Contact::new(&u.body, topo::Cell::Face(fa), topo::Cell::Face(fa)),
        Err(topo::ContactPairError::OneCell(topo::Cell::Face(fa))),
        "a pair naming one face twice is no record to carry"
    );
    for (records_a, what) in [
        (
            ef(topo::EdgeKey::default(), face),
            "a carried record's edge key does not resolve",
        ),
        (
            ef(edge, topo::FaceKey::default()),
            "a carried record's face key does not resolve",
        ),
        (
            ef(rim, face),
            "a carried record's one cell bounds the other",
        ),
        (
            ff(fa, topo::FaceKey::default()),
            "a carried record's face key does not resolve",
        ),
    ] {
        let got = topo::boolean_op_with(
            topo::BooleanOp::Union,
            &topo::test_support::unconfirmed::holding(&bare, records_a),
            &far,
            topo::SweepStrategy::Realized,
            tol(),
        )
        .map(|_| ());
        assert!(
            matches!(
                got,
                Err(topo::BooleanError::InvalidInput {
                    operand: topo::Operand::A,
                    what: w,
                }) if w == what
            ),
            "{what}: {got:?}"
        );
    }
}
/// **A record on an arc-trimmed face confirms where the line runs
/// through it** (a face's extent along a tangent line is its true
/// extent, arcs included): a half-disc slab (chord on y = 0 from x = −1
/// to 1, arc through +y, z 0..1) and a rod lying on its top cap along
/// x = 0 over y ∈ (`y0`, 0.8), grafted into one body, with a face–face
/// record of the cap and each half of the rod's wall. The line x = 0,
/// z = 1 runs through the cap over y ∈ (0, 1) and through the bottom
/// half's interior over the rod's span: that record confirms, and the
/// top half's is stale, whether the rod's span starts inside the cap,
/// on its chord or past it, where both cap vertices project to y = 0.
#[test]
fn a_record_on_an_arc_trimmed_face_confirms_along_the_line_through_it() {
    let at = |x: f64, y: f64| Point2::new(x, y);
    let y1 = 0.8;
    for y0 in [0.2, 0.0, -0.5] {
        let slab = ext(
            "half disc",
            vec![bulge_loop(vec![(at(1.0, 0.0), 1.0), (at(-1.0, 0.0), 0.0)])],
            0.0,
            1.0,
        );
        let plane = SketchPlane::from_frame(RigidMotion::turned(
            geom_core::Point3::new(0.0, y1, 0.0),
            UnitVec3::exact_x(),
            Turns::quarters(1),
        ));
        let rod =
            sweep::test_support::extruded(plane, vec![circle(0.0, 1.5, 0.5, 0.0)], y1 - y0, tol());
        let mut body: Body<f64> = (*slab).clone();
        topo::graft_disjoint(&mut body, &rod).unwrap();
        let surface = |f: topo::FaceKey| body.face_surface(f).unwrap().clone();
        let cap = body
            .faces()
            .map(|(k, _)| k)
            .find(|&f| {
                matches!(surface(f), geom::Surface::Plane { frame, .. }
                    if frame.axis().z.abs() > 0.5 && frame.origin().z > 0.5)
            })
            .unwrap();
        let walls: Vec<_> = body
            .faces()
            .map(|(k, _)| k)
            .filter(|&f| {
                matches!(surface(f), geom::Surface::Cylinder { frame, .. } if frame.axis().y.abs() > 0.5)
            })
            .collect();
        assert_eq!(walls.len(), 2, "rod y {y0}..{y1}: two wall halves");
        let read: Vec<Result<(), Vec<topo::ValidationError>>> = walls
            .iter()
            .map(|&w| {
                let rec = topo::test_support::records(
                    &body,
                    [(topo::Cell::Face(cap), topo::Cell::Face(w))],
                );
                // The two solids' other touches are not this row's: the
                // cap circles' points and the curved pair in reach.
                topo::validate_pseudomanifold(&body, &rec, tol()).or_else(|es| {
                    let es: Vec<_> = es
                        .into_iter()
                        .filter(|e| {
                            !matches!(
                                e,
                                topo::ValidationError::CensusUndecidable { .. }
                                    | topo::ValidationError::UnrecordedContact { .. }
                            )
                        })
                        .collect();
                    if es.is_empty() { Ok(()) } else { Err(es) }
                })
            })
            .collect();
        let stale = |r: &Result<(), Vec<topo::ValidationError>>| matches!(r, Err(es) if matches!(es[..], [topo::ValidationError::StaleContactDeclaration { .. }]));
        assert!(
            read.iter().filter(|r| r.is_ok()).count() == 1
                && read.iter().filter(|r| stale(r)).count() == 1,
            "rod y {y0}..{y1}: the bottom half's record confirms and the top half's is stale: {read:?}"
        );
    }
}

/// **A given tangency whose faces' extents along its line are disjoint
/// is no touch**: a block standing across the plate's y = 2 face at
/// x ∈ [1, 1.5] divides it, and the rod tangent to that face along
/// x = 0 is given to both pieces (each holds area of the judged face);
/// the line runs through the left piece only, so the right piece's
/// pair places it in neither face's span and records nothing.
#[test]
fn a_given_tangency_whose_faces_part_along_its_line_records_nothing() {
    let plate = finished(
        "plate",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let block = finished(
        "block",
        brick::<f64>((1.0, 1.5), (1.5, 2.5), (0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.25, 0.5);
    let built = nary_union("plate ∪ block ∪ rod", &[&plate, &block, &rod]);
    let judged = &built.judgements[1];
    assert_eq!(
        (judged.a, judged.b, judged.body.verdicts.len()),
        (0, 2, 1),
        "plate ∪ rod: one verdict, the tangency"
    );
    let side = judged.body.verdicts[0].a();
    let step = &built.steps[1];
    let acc = &built.steps[0].body.body;
    let held: Vec<topo::FaceKey> = acc
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            built.steps[0]
                .holdings
                .of(f)
                .and_then(topo::Held::faces)
                .is_some_and(|m| m.contains(&(0, side)))
        })
        .collect();
    let ranges: Vec<(f64, f64)> = held.iter().map(|&f| face_x_range(acc, f)).collect();
    assert!(
        ranges.len() == 2 && ranges.contains(&(-2.0, 1.0)) && ranges.contains(&(1.5, 2.0)),
        "the block divides the plate's y = 2 face into two pieces, each given the tangency: \
         {ranges:?}"
    );
    let tangent: Vec<&topo::Coincidence> = step
        .body
        .coincidences
        .iter()
        .filter(|row| row.relation == topo::Relation::SurfaceTangent)
        .collect();
    let [row] = tangent[..] else {
        panic!("one restated tangency, the left piece's: {tangent:?}");
    };
    let (f, _) = row.face_pair().unwrap();
    assert_eq!(
        face_x_range(acc, f),
        (-2.0, 1.0),
        "the restated tangency is the left piece's; the right piece's records nothing"
    );
    assert_eq!(
        step.body.contacts().face_face().count(),
        1,
        "plate ∪ block ∪ rod: one face–face record, the left piece's"
    );
}

/// The points of `f`'s vertices.
fn face_points(body: &Body<f64>, f: topo::FaceKey) -> Vec<[f64; 3]> {
    body.half_edges()
        .filter(|(_, h)| body.get_loop(h.parent_loop).is_some_and(|l| l.face == f))
        .map(|(_, h)| point(body, h.start))
        .collect()
}

/// The x-range of `f`'s vertices.
fn face_x_range(body: &Body<f64>, f: topo::FaceKey) -> (f64, f64) {
    face_points(body, f)
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(v[0]), hi.max(v[0]))
        })
}

/// Two disjoint parts as one operand.
fn parts(what: &str, x: &AtRestBody<f64>, y: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(x, y, tol()) {
        Ok(BooleanResult::Body(u)) => finished(what, u.body.into_body(), tol()),
        other => panic!("{what}: {:?}", other.map(|_| ())),
    }
}

/// **A face–face record whose two faces the op divides lands on the
/// piece pair the line runs through, and passes every other.** The rod
/// on the plate's y = 2 face along the ruling x = 0, z ∈ [0.25, 0.75];
/// one block crosses the rod's far wall (y ∈ [2.8, 3.2]) and another
/// the plate's face at x ∈ [1, 1.5]. Outside: A = plate + far block,
/// B = rod + face block. Inside: A = a plate slotted through the rod's
/// wall near y = 1, B = a rod tangent to y = 2 from inside + the face
/// block. Each op's found row is confirmed on the result's piece pairs;
/// a pair on the record's carriers that the line does not reach (the
/// face block's cavity face, a piece of the plate's face past x = 1)
/// does not meet, whatever its material sides, and the row lands on
/// the pair that holds the line or nowhere. Red when such a pair reads
/// contradicted: the op then refuses `CarryRefused { Found, Unread }`.
///
/// Volumes are closed form: the far block takes from the rod
/// `0.5·∫₋.₁^.₁ (√(.25 − x²) − .3) dx`, and the slot takes the same
/// from the bore's rod.
#[test]
fn a_record_whose_faces_the_op_divides_lands_on_the_pair_holding_its_line() {
    let pi = core::f64::consts::PI;
    let brick_at = |what, x: (f64, f64), y: (f64, f64), z: (f64, f64)| {
        finished(what, brick::<f64>(x, y, z, tol()), tol())
    };
    let plate = brick_at("plate", (-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0));
    let far_block = brick_at("far block", (-0.1, 0.1), (2.8, 3.2), (0.0, 1.0));
    let face_block = brick_at("face block", (1.0, 1.5), (1.5, 2.5), (-0.5, 1.5));
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.25, 0.5);
    let slotted = ext(
        "slotted plate",
        vec![
            bulge_loop(
                [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)]
                    .map(|(x, y)| (Point2::new(x, y), 0.0))
                    .to_vec(),
            ),
            bulge_loop(
                [(-0.1, 0.8), (0.1, 0.8), (0.1, 1.2), (-0.1, 1.2)]
                    .map(|(x, y)| (Point2::new(x, y), 0.0))
                    .to_vec(),
            ),
        ],
        0.0,
        1.0,
    );
    let bore_rod = ext("bore rod", vec![circle(0.0, 1.5, 0.5, 0.0)], 0.25, 0.5);
    let notch = {
        let f = |x: f64| x * (0.25 - x * x).sqrt() / 2.0 + 0.125 * (2.0 * x).asin();
        0.5 * (2.0 * f(0.1) - 0.06)
    };
    let (rod_v, block_v, overlap) = (0.125 * pi, 0.5 * 1.0 * 2.0, 0.5 * 0.5 * 1.0);
    let out_a = parts("plate + far block", &plate, &far_block);
    let out_b = parts("rod + face block", &rod, &face_block);
    let in_b = parts("bore rod + face block", &bore_rod, &face_block);
    let (va, vb) = (16.0 + 0.08, rod_v + block_v);
    let (va_in, vb_in) = (16.0 - 0.08, rod_v + block_v);
    let (vi, vi_in) = (notch + overlap, rod_v - notch + overlap);
    // (label, x, y, op, solids, volume, face–face records)
    let rows = {
        use topo::BooleanOp::{Intersect, Subtract, Union};
        [
            ("out A∪B", &out_a, &out_b, Union, 2, va + vb - vi, 1),
            ("out B∪A", &out_b, &out_a, Union, 2, va + vb - vi, 1),
            ("out A∖B", &out_a, &out_b, Subtract, 2, va - vi, 0),
            ("out B∖A", &out_b, &out_a, Subtract, 2, vb - vi, 0),
            ("out A∩B", &out_a, &out_b, Intersect, 2, vi, 0),
            ("out B∩A", &out_b, &out_a, Intersect, 2, vi, 0),
            (
                "in A∪B",
                &slotted,
                &in_b,
                Union,
                1,
                va_in + vb_in - vi_in,
                0,
            ),
            ("in B∖A", &in_b, &slotted, Subtract, 2, vb_in - vi_in, 0),
            ("in A∩B", &slotted, &in_b, Intersect, 2, vi_in, 0),
            ("in B∩A", &in_b, &slotted, Intersect, 2, vi_in, 0),
        ]
    };
    for (label, x, y, op, solids, want_v, ff) in rows {
        let got = match op {
            topo::BooleanOp::Union => topo::union(x, y, tol()),
            topo::BooleanOp::Subtract => topo::subtract(x, y, tol()),
            topo::BooleanOp::Intersect => topo::intersect(x, y, tol()),
        };
        let r = match got {
            Ok(BooleanResult::Body(r)) => r,
            other => panic!("{label}: {:?}", other.map(|_| ())),
        };
        assert_eq!(r.body.solids().count(), solids, "{label}: solids");
        let v = topo::test_support::pinned_volume("the measured body", &r.body, tol()).volume;
        assert!(
            (v - want_v).abs() < tol().eps(),
            "{label}: volume {v}, want {want_v}"
        );
        assert_eq!(
            r.contacts().face_face().count(),
            ff,
            "{label}: face–face records"
        );
        for (p, q) in r.contacts().face_face() {
            let kind = |f: topo::FaceKey| r.body.face_surface(f).unwrap().kind();
            let (plane, wall) = if kind(p) == SurfaceKind::Plane {
                (p, q)
            } else {
                (q, p)
            };
            let walls: Vec<topo::FaceKey> = r
                .body
                .faces()
                .filter(|(fk, _)| r.body.face_surface(*fk).unwrap().kind() == SurfaceKind::Cylinder)
                .map(|(k, _)| k)
                .collect();
            let on_rod = face_points(&r.body, wall)
                .iter()
                .all(|v| ((v[0]).hypot(v[1] - 2.5) - 0.5).abs() < 1e-9);
            let beside = topo::point_in_solid(
                &r.body,
                geom_core::Point3::new(0.0, 2.01, 0.5),
                geom_core::Band::linear(tol()).unwrap(),
                tol(),
            );
            assert!(
                walls == [wall] && on_rod && beside == Ok(topo::SolidContainment::In),
                "{label}: the record's cylinder face is the rod's one wall piece, which bounds \
                 the rod's material beside the line: walls {walls:?}, record's {wall:?}, \
                 on the rod {on_rod}, (0, 2.01, 0.5) {beside:?}"
            );
            let (lo, hi) = face_x_range(&r.body, plane);
            assert!(
                lo < 0.0 && hi < 1.0 + 1e-9,
                "{label}: the record's plane face is the piece of the plate's face \
                 holding x = 0, not the one past the face block: x in [{lo}, {hi}]"
            );
        }
    }
}

/// The plate and a rod of radius 0.5 along z ∈ [0.25, 0.75] beside its
/// y = 2 face, its axis at `(0, 2.5 + gap)`, united in `rod_first` order,
/// then bridged into one solid by a box over both tops, handing the
/// bridge the first union's face–face records when `carry`.
fn bridged_rod(gap: f64, rod_first: bool, carry: bool) -> topo::BooleanBody<f64> {
    bridged_rod_posed(1.0, 0.0, gap, rod_first, carry)
}

/// [`bridged_rod`] scaled by `s` about the origin and moved by `d` along
/// each axis.
fn bridged_rod_posed(
    s: f64,
    d: f64,
    gap: f64,
    rod_first: bool,
    carry: bool,
) -> topo::BooleanBody<f64> {
    match bridge_posed(s, d, gap, rod_first, carry) {
        Ok(BooleanResult::Body(r)) => {
            assert_eq!(r.body.solids().count(), 1, "∪ bridge, gap {gap}: one solid");
            r
        }
        other => panic!("∪ bridge, gap {gap}: {:?}", other.map(|_| ())),
    }
}

/// The plate and the rod of [`bridged_rod_posed`], united and not yet
/// bridged: two solids, their face–face records with them.
fn plate_and_rod(s: f64, d: f64, gap: f64, rod_first: bool) -> topo::BooleanBody<f64> {
    let at = |lo: f64, hi: f64| (s * lo + d, s * hi + d);
    let plate = finished(
        "plate",
        brick::<f64>(at(-2.0, 2.0), at(-2.0, 2.0), at(0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext(
        "rod",
        vec![circle(d, s * 2.5 + gap + d, s * 0.5, 0.0)],
        s * 0.25 + d,
        s * 0.5,
    );
    let (x, y) = if rod_first {
        (&rod, &plate)
    } else {
        (&plate, &rod)
    };
    let u = match topo::union(x, y, tol()) {
        Ok(BooleanResult::Body(u)) => u,
        other => panic!("plate ∪ rod, gap {gap}: {:?}", other.map(|_| ())),
    };
    assert_eq!(
        u.body.solids().count(),
        2,
        "plate ∪ rod, gap {gap}: two solids"
    );
    u
}

/// The bridge of [`bridged_rod_posed`], as the union answers it.
fn bridge_posed(
    s: f64,
    d: f64,
    gap: f64,
    rod_first: bool,
    carry: bool,
) -> Result<BooleanResult<f64>, topo::BooleanError> {
    let u = plate_and_rod(s, d, gap, rod_first);
    bridge_over(&u, (s, d, gap), carry)
}

/// The box over both tops of `u`, a [`plate_and_rod`] at the same pose,
/// united with it, `u`'s face–face records handed on when `carry`.
fn bridge_over(
    u: &topo::BooleanBody<f64>,
    (s, d, gap): (f64, f64, f64),
    carry: bool,
) -> Result<BooleanResult<f64>, topo::BooleanError> {
    let at = |lo: f64, hi: f64| (s * lo + d, s * hi + d);
    let bridge = finished(
        "bridge",
        brick::<f64>(
            at(-1.0, 1.0),
            (s + d, s * 2.5 + gap + d),
            at(0.6, 1.6),
            tol(),
        ),
        tol(),
    );
    let records = if carry {
        face_face(u.contacts())
    } else {
        topo::ContactRecords::default()
    };
    topo::boolean_op_with(
        topo::BooleanOp::Union,
        &keeping(&u.body, records),
        &bridge,
        topo::SweepStrategy::Realized,
        tol(),
    )
}

/// **The bridge's unrecorded touch refuses at the union's finish**: the
/// one solid the bridge makes, at scale `s` and offset `d`, is pinched
/// along the tangent line with no record of it, which no finished body
/// holds, so the union returns no body. It refuses `ResultInvalid` with
/// exactly one finding, a `BoundaryMeetsItself`, that names the plate's face
/// and the rod's wall, or the rod's cap the line ends on: the question stops
/// at the first pair it finds meeting, and the cap's comes first here.
///
/// **The touch is a tangency by the body the bridge is built on**: the
/// finding carries no class
/// (`work/embedgate/boundary-meets-itself-cannot-tell-an-unrecorded-touch-from-a-crossing`),
/// and the refused union returns no body to read one off. The plate and
/// the rod united, whose keys the bridge's union keeps, record one face–face
/// contact and one tangency (`SurfaceTangent`), of a plane and a cylinder.
fn refused_unrecorded((s, d): (f64, f64), rod_first: bool, what: &str) {
    let u = plate_and_rod(s, d, 0.0, rod_first);
    let touches: Vec<_> = u.contacts().face_face().collect();
    let &[(a, b)] = touches.as_slice() else {
        panic!("{what}: the plate and the rod record one face–face contact: {touches:?}");
    };
    let tangent: Vec<_> = u
        .coincidences
        .iter()
        .filter(|row| row.relation == topo::Relation::SurfaceTangent)
        .collect();
    assert_eq!(
        tangent.len(),
        1,
        "{what}: the plate and the rod touch along one tangent line: {:?}",
        u.coincidences
    );
    assert_eq!(
        pair_kinds(&u.body, a, b),
        (SurfaceKind::Plane, SurfaceKind::Cylinder),
        "{what}: the plate's face and the rod's wall"
    );
    let kind = |f: topo::FaceKey| u.body.face_surface(f).unwrap().kind();
    let (plate, wall) = if kind(a) == SurfaceKind::Plane {
        (a, b)
    } else {
        (b, a)
    };
    let rod = u
        .body
        .solids()
        .filter_map(|(k, _)| u.body.faces_of_solid(k))
        .find(|faces| faces.contains(&wall))
        .expect("the rod's faces");
    // The wall, or a cap: a cap's rim touches the plate where the line ends.
    let touches =
        |f: topo::FaceKey| f == wall || (rod.contains(&f) && kind(f) == SurfaceKind::Plane);
    match bridge_over(&u, (s, d, 0.0), false) {
        Err(topo::BooleanError::ResultInvalid { findings }) => match findings.as_slice() {
            &[topo::ValidationError::BoundaryMeetsItself { faces: [f, g], .. }] => assert!(
                (f == plate && touches(g)) || (g == plate && touches(f)),
                "{what}: the finding names the plate's face {plate:?} and the rod's wall {wall:?} \
                 or a cap of it: {f:?}, {g:?}"
            ),
            other => panic!("{what}: the one unrecorded touch refuses: {other:?}"),
        },
        other => panic!(
            "{what}: the unrecorded touch refuses at the finish: {:?}",
            other.map(|_| ())
        ),
    }
}

/// The two faces a finding pairs, as their carriers' kinds, plane first.
fn pair_kinds(body: &Body<f64>, a: topo::FaceKey, b: topo::FaceKey) -> (SurfaceKind, SurfaceKind) {
    let kind = |f: topo::FaceKey| body.face_surface(f).unwrap().kind();
    let (p, q) = (kind(a), kind(b));
    if p == SurfaceKind::Plane {
        (p, q)
    } else {
        (q, p)
    }
}

/// One solid pinched along a tangent line through two of its own faces'
/// interiors, the crescent void (the rod bridged onto the plate) and no
/// record handed in: the bridge's union refuses at its finish, the touch
/// unrecorded ([`refused_unrecorded`]), in either operand order. Handed
/// the first union's record, the bridge lands it and 3′ passes.
#[test]
fn a_bridged_rods_unrecorded_tangent_line_refuses_and_its_carried_record_passes() {
    for rod_first in [false, true] {
        let label = format!("rod first {rod_first}");
        refused_unrecorded((1.0, 0.0), rod_first, &format!("{label}, no record"));
        let r = bridged_rod(0.0, rod_first, true);
        assert_eq!(
            topo::validate_pseudomanifold(&r.body, r.contacts(), tol()),
            Ok(()),
            "{label}, carried: 3′ confirms the landed record"
        );
    }
}

/// The same bridge with the rod standing off the plate's face by a few
/// escalation bands: the faces are near-tangent but apart, so there is
/// nothing to discover and 3′ passes with no record.
#[test]
fn a_bridged_rod_standing_off_the_plate_discovers_nothing() {
    let gap = 4.0 * Band::linear(tol()).unwrap().escalate();
    for rod_first in [false, true] {
        let r = bridged_rod(gap, rod_first, false);
        assert_eq!(
            topo::validate_pseudomanifold(&r.body, r.contacts(), tol()),
            Ok(()),
            "rod first {rod_first}: gap {gap}, nothing touches"
        );
    }
}

/// The plate minus a rod tangent to its y = 2 face from inside: one
/// solid pinched along x = 0 with its material in the crescents beside
/// the line, which owe two cusp edges and no record (D1 tier 3). No op
/// builds them, so the cut refuses at its gate: the finish confirms the
/// pair's record and reads the plate's face and the bore's wall missing
/// their cusp edges. Red where the record is read as a contradicted
/// contact (`ContactContradicted`), or the cut ships.
#[test]
fn a_bore_tangent_from_inside_refuses_on_its_missing_cusp_edges() {
    let plate = finished(
        "plate",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext("rod", vec![circle(0.0, 1.5, 0.5, 0.0)], 0.25, 0.5);
    assert_eq!(
        bore_refusal(&plate, &rod, "plate ∖ rod"),
        [(SurfaceKind::Plane, SurfaceKind::Cylinder)],
        "plate ∖ rod: the one pair missing its cusp edges is the plate's face on the bore's wall"
    );
}

/// The surface kinds of each pair `plate ∖ rod` refuses as missing its
/// cusp edges, the cut built on the plate's keys so its faces are read
/// off the plate and the rod.
///
/// # Panics
///
/// Where the cut builds, or refuses on anything but missing cusp edges.
fn bore_refusal(
    plate: &AtRestBody<f64>,
    rod: &AtRestBody<f64>,
    label: &str,
) -> Vec<(SurfaceKind, SurfaceKind)> {
    let findings = match topo::subtract(plate, rod, tol()) {
        Err(topo::BooleanError::ResultInvalid { findings }) => findings,
        other => panic!("{label}: refuses at its gate, got {:?}", other.map(|_| ())),
    };
    // A face of the cut is the plate's under its own key; any other is
    // grafted from the rod under a new key, and the one the rod can touch
    // the plate's face with is its curved wall.
    let wall = rod
        .faces()
        .filter_map(|(f, _)| rod.face_surface(f).ok().map(|s| s.kind()))
        .find(|k| *k != SurfaceKind::Plane)
        .unwrap_or_else(|| panic!("{label}: the rod has a curved wall"));
    let kind = |f: topo::FaceKey| plate.face_surface(f).map_or(wall, |s| s.kind());
    findings
        .iter()
        .map(|finding| match finding {
            topo::ValidationError::CuspEdgesMissing { a, b, .. } => {
                let (p, q) = (kind(*a), kind(*b));
                if p == SurfaceKind::Plane {
                    (p, q)
                } else {
                    (q, p)
                }
            }
            other => panic!("{label}: only its missing cusp edges refuse: {other:?}"),
        })
        .collect()
}

/// **A solid missing its cusp edges leaves the census's other solid
/// pairs read.** The plate with the bore tangent to its `y = 2` face
/// from inside, built by hand (the void door grafting the rod as a
/// cavity, no edge on the line), and a cube resting on the plate's top
/// face away from the bore. With no record the census reports the
/// plate's missing cusp edges and the cube's unrecorded rest; with the
/// rest recorded, the cusp edges alone; with a record of the cube's top
/// and the plate's bottom, which do not touch, the cusp edges, the rest
/// and the record refuted. Red where the pinch goes unread, and where a
/// cusp finding stops the census before its record confirmations, the
/// pass that reads the solids' pair after the same-solid sweep (the
/// rest is found before it). A cube in the bore is no fixture: the census cannot yet
/// read a planar face against the curved wall within its reach
/// (`CensusUndecidable { MayOverlap }`).
#[test]
fn a_solid_missing_its_cusp_edges_leaves_its_other_solid_pairs_read() {
    use topo::boolean::{VoidContainment, VoidEvidence, insert_void};
    let mut body = brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol());
    let (solid, _) = body.solids().next().unwrap();
    let rod = ext("rod", vec![circle(0.0, 1.5, 0.5, 0.0)], 0.25, 0.5).into_body();
    let evidence = VoidEvidence {
        shells: rod
            .shells()
            .map(|(k, _)| {
                (
                    k,
                    VoidContainment::Carried {
                        sign: geom_core::Sign::Positive,
                    },
                )
            })
            .collect(),
    };
    insert_void(&mut body, solid, rod, &evidence).expect("the void door grafts the bore");
    let cube = brick::<f64>((1.0, 1.5), (-1.5, -1.0), (1.0, 1.5), tol());
    topo::graft_disjoint_all_keyed(&mut body, &cube).unwrap();
    assert_eq!(body.solids().count(), 2, "the plate and the cube");
    let kind = |f: topo::FaceKey| body.face_surface(f).unwrap().kind();
    let at_z = |f: topo::FaceKey, z: f64| face_points(&body, f).iter().all(|p| p[2] == z);
    let top = |f: topo::FaceKey| kind(f) == SurfaceKind::Plane && at_z(f, 1.0);
    let read = |records: &topo::ContactRecords| {
        topo::validate_pseudomanifold(&body, records, tol())
            .err()
            .unwrap_or_default()
    };
    let cusp = |errors: &[topo::ValidationError]| {
        errors
            .iter()
            .filter_map(|e| match e {
                topo::ValidationError::CuspEdgesMissing { a, b, .. } => {
                    Some(pair_kinds(&body, *a, *b))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let bare = read(&topo::ContactRecords::default());
    assert_eq!(
        cusp(&bare),
        [(SurfaceKind::Plane, SurfaceKind::Cylinder)],
        "no record: the plate's face and the bore's wall miss their cusp edges: {bare:?}"
    );
    let rests: Vec<_> = bare
        .iter()
        .filter_map(|e| match e {
            topo::ValidationError::UnrecordedContact {
                contact: topo::CensusContact::ConformalPatch { finding },
                ..
            } => Some([finding.pair.a, finding.pair.b]),
            _ => None,
        })
        .collect();
    let [[x, y]] = rests[..] else {
        panic!("no record: the cube's rest on the plate is found, and only it: {bare:?}");
    };
    assert!(
        top(x) && top(y),
        "no record: the rest is of two faces at z = 1: {bare:?}"
    );
    assert_eq!(
        bare.len(),
        2,
        "no record: the cusp edges and the rest, nothing else: {bare:?}"
    );
    let rest = topo::ContactRecords::from_iter(vec![topo::Cited::new(
        topo::Contact::new(&body, topo::Cell::Face(x), topo::Cell::Face(y)).unwrap(),
        topo::Cites::decided(0),
    )]);
    let held = read(&rest);
    assert_eq!(
        (cusp(&held), held.len()),
        (vec![(SurfaceKind::Plane, SurfaceKind::Cylinder)], 1),
        "the rest recorded: the cusp edges alone: {held:?}"
    );
    // A record of the cube's top and the plate's bottom, which do not
    // touch: its confirmation is the census's last pass, after the
    // same-solid sweep that finds the cusp edges.
    let face_at = |z: f64| {
        body.faces()
            .map(|(f, _)| f)
            .find(|&f| kind(f) == SurfaceKind::Plane && at_z(f, z) && f != x && f != y)
            .unwrap_or_else(|| panic!("a plane face at z = {z}"))
    };
    let (lid, base) = (face_at(1.5), face_at(0.0));
    let stale = topo::ContactRecords::from_iter(vec![topo::Cited::new(
        topo::Contact::new(&body, topo::Cell::Face(lid), topo::Cell::Face(base)).unwrap(),
        topo::Cites::decided(0),
    )]);
    let last = read(&stale);
    let refuted: Vec<_> = last
        .iter()
        .filter_map(|e| match e {
            topo::ValidationError::ContactContradicted { record, .. } => Some([record.a, record.b]),
            _ => None,
        })
        .collect();
    assert!(
        cusp(&last) == [(SurfaceKind::Plane, SurfaceKind::Cylinder)]
            && (refuted == [[lid, base]] || refuted == [[base, lid]])
            && last.len() == 3,
        "a record of two faces apart: the cusp edges, the unrecorded rest and the record \
         refuted by its confirm: {last:?}"
    );
}

/// Whether `errors` holds a face–face tangent-line touch.
fn found_a_line_touch(errors: &[topo::ValidationError]) -> bool {
    errors.iter().any(|e| {
        matches!(
            e,
            topo::ValidationError::UnrecordedContact {
                contact: topo::CensusContact::FaceFaceTangent { .. },
                ..
            }
        )
    })
}

/// The rod resting on the plate before any bridge: two solids touching
/// along the line, read with no record. The touch is between solids, so
/// the same-solid pass says nothing of it, whatever else refuses. Red
/// when the pass drops its one-solid test. Both operand orders.
#[test]
fn a_rod_on_a_plate_as_two_solids_is_not_a_same_solid_touch() {
    let plate = finished(
        "plate",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.25, 0.5);
    for (x, y) in [(&plate, &rod), (&rod, &plate)] {
        let u = match topo::union(x, y, tol()) {
            Ok(BooleanResult::Body(u)) => u,
            other => panic!("plate ∪ rod: {:?}", other.map(|_| ())),
        };
        assert_eq!(u.body.solids().count(), 2, "plate ∪ rod: two solids");
        let errors =
            topo::validate_pseudomanifold(&u.body, &topo::ContactRecords::default(), tol())
                .err()
                .unwrap_or_default();
        assert!(
            !found_a_line_touch(&errors),
            "plate ∪ rod, no record: no same-solid finding: {errors:?}"
        );
    }
}

/// The bridged rod and the bore at other scales and far from the origin
/// (adopted from PR 5456's review probes): the void pinch is the one
/// unrecorded touch, refusing the bridge's union at its finish
/// ([`refused_unrecorded`]), and the material one refuses on its missing
/// cusp edges, at each pose. Other arms may escalate far off the origin
/// at a fine ε; this row reads only what the finish and the bore say.
#[test]
fn the_void_and_material_pinches_read_alike_at_every_pose() {
    for (s, d) in [(1.0e-2, 0.0), (1.0e2, 0.0), (1.0, 5.0e2)] {
        refused_unrecorded(
            (s, d),
            false,
            &format!("bridged rod, scale {s}, offset {d}"),
        );
        let at = |lo: f64, hi: f64| (s * lo + d, s * hi + d);
        let plate = finished(
            "plate",
            brick::<f64>(at(-2.0, 2.0), at(-2.0, 2.0), at(0.0, 1.0), tol()),
            tol(),
        );
        let rod = ext(
            "rod",
            vec![circle(d, s * 1.5 + d, s * 0.5, 0.0)],
            s * 0.25 + d,
            s * 0.5,
        );
        assert_eq!(
            bore_refusal(&plate, &rod, &format!("plate ∖ rod, scale {s}, offset {d}")),
            [(SurfaceKind::Plane, SurfaceKind::Cylinder)],
            "plate ∖ rod, scale {s}, offset {d}: the one pair missing its cusp edges refuses"
        );
    }
}

/// **A touch on the tangent line outside its overlap is its own pair.**
/// The plate's `y = 2` face is a C: a notch `x < 1`, `z ∈ (0.4, 0.6)`
/// cut into it. The rod lies along the face over `z ∈ [0.25, 0.6]`, so
/// the line contact runs `z ∈ [0.25, 0.4]` and the rod's top circle
/// rests on the notch's upper edge at `(0, 2, 0.6)`, where the line
/// leaves the plate downward and the rod upward: outside the closure of
/// the contact. With the face–face record alone, that touch is the one
/// thing reported, as an edge–edge touch of its own. Red if the line
/// arm lets the pair answer for it.
#[test]
fn a_rod_touching_a_notch_edge_off_its_tangent_run_is_its_own_pair() {
    let unite = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(u)) => u,
        other => panic!("union: {:?}", other.map(|_| ())),
    };
    let brick_at = |x, z, what| finished(what, brick::<f64>(x, (-2.0, 2.0), z, tol()), tol());
    let low = brick_at((-2.0, 2.0), (0.0, 0.4), "low");
    let high = brick_at((-2.0, 2.0), (0.6, 1.0), "high");
    let web = brick_at((1.0, 2.0), (0.4, 0.6), "web");
    let c = unite(&low, &web);
    let c = finished("c", c.body.into_body(), tol());
    let plate = unite(&c, &high);
    let plate = finished("plate", plate.body.into_body(), tol());
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.25, 0.35);
    let mut body = plate.into_body();
    topo::graft_disjoint_all_keyed(&mut body, &rod.into_body()).unwrap();
    let kind = |f: topo::FaceKey| body.face_surface(f).unwrap().kind();
    let side = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            kind(f) == SurfaceKind::Plane && face_points(&body, f).iter().all(|p| p[1] == 2.0)
        })
        .expect("the plate's y = 2 face");
    let record = |wall| {
        topo::ContactRecords::from_iter(vec![topo::Cited::new(
            topo::Contact::new(&body, topo::Cell::Face(wall), topo::Cell::Face(side)).unwrap(),
            topo::Cites::decided(0),
        )])
    };
    let read = |records: &topo::ContactRecords| {
        topo::validate_pseudomanifold(&body, records, tol())
            .err()
            .unwrap_or_default()
    };
    // The rod's wall is two half-cylinders; the one on the plate is the
    // one whose record confirms.
    let errors = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| kind(f) == SurfaceKind::Cylinder)
        .map(|wall| read(&record(wall)))
        .find(|errors| {
            !errors
                .iter()
                .any(|e| matches!(e, topo::ValidationError::StaleContactDeclaration { .. }))
        })
        .expect("the wall half on the plate confirms");
    let found: Vec<_> = errors
        .iter()
        .filter_map(|e| match e {
            topo::ValidationError::UnrecordedContact {
                contact, witness, ..
            } => Some((*contact, witness.clone())),
            _ => None,
        })
        .collect();
    assert!(
        found.iter().any(
            |(c, w)| matches!(c, topo::CensusContact::EdgeEdgeCross { .. }) && w.contains("0.6")
        ),
        "the notch touch is its own pair: {errors:?}"
    );
    assert!(
        found.iter().all(|(_, w)| w.contains("0.6")),
        "and the only one: the run's own touches are the pair's: {errors:?}"
    );
}

/// A rod along +x from `x0`, of length `len`, radius 0.5, its axis at
/// y = 2.5 and height `z`: tangent to the plane y = 2 along that height.
fn rod_along_x(x0: f64, len: f64, z: f64) -> AtRestBody<f64> {
    // A quarter turn about y maps the sketch's (u, v) to (0, v, -u) and
    // its normal to +x.
    let plane = SketchPlane::from_frame(RigidMotion::turned(
        geom_core::Point3::new(x0, 0.0, 0.0),
        UnitVec3::exact_y(),
        Turns::quarters(1),
    ));
    let body = sweep::test_support::extruded(plane, vec![circle(-z, 2.5, 0.5, 0.0)], len, tol());
    finished("rod", body, tol())
}

/// **CONTACTHOLD's open m2, pinned as it stands**
/// (`work/heldrecords/a-fold-steps-restated-tangency-takes-one-of-several-verdicts-margins.md`):
/// two plates overlapping in z whose y = 2 faces are coplanar (the
/// second raised ε/100 off it, inside the band) and merge, and a rod
/// along x tangent to the merged face along z = 0.75, through both
/// faces' interiors. The pass decides the rod's tangency against each
/// plate on its own margin; the step joining the rod is handed one
/// given pair for (merged face, rod wall), under the first verdict, so
/// its restated row carries that verdict's margin alone while it stands
/// for both judged rows. Fixing m2 flips the margin assertion.
#[test]
fn contacthold_m2_a_restated_tangency_carries_the_first_of_two_verdicts_margins() {
    let p1 = finished(
        "p1",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let p2 = finished(
        "p2",
        brick::<f64>(
            (-2.0, 2.0),
            (-2.0, 2.0 + 0.01 * tol().eps()),
            (0.5, 1.5),
            tol(),
        ),
        tol(),
    );
    let rod = rod_along_x(-1.0, 2.0, 0.75);
    let run = nary_union("p1 ∪ p2 ∪ rod", &[&p1, &p2, &rod]);
    let tangency = |j: &topo::NaryJudgement<f64>| {
        let row = j
            .body
            .coincidences
            .iter()
            .position(|r| r.relation == topo::Relation::SurfaceTangent)
            .unwrap_or_else(|| panic!("judgement ({}, {}) decides a tangency", j.a, j.b));
        (row, j.body.coincidences[row].margin)
    };
    let judged: Vec<(usize, usize, geom_core::MarginDiag)> = run
        .judgements
        .iter()
        .enumerate()
        .filter(|(_, j)| j.b == 2)
        .map(|(k, j)| {
            let (row, margin) = tangency(j);
            (k, row, margin)
        })
        .collect();
    let [(j0, r0, m0), (j1, r1, m1)] = judged[..] else {
        panic!("two judgements decide the rod's tangency: {judged:?}");
    };
    assert!(
        m0 != m1,
        "the two verdicts are decided on two margins: {m0:?} and {m1:?}"
    );
    let step = &run.steps[1];
    let restated: Vec<(usize, &[topo::JudgedRow])> = (0..step.body.coincidences.len())
        .filter_map(|k| step.restates(k).map(|r| (k, r)))
        .collect();
    let [(k, rows)] = restated[..] else {
        panic!("the step joining the rod restates one row: {restated:?}");
    };
    assert_eq!(
        rows,
        [
            topo::JudgedRow {
                judgement: j0,
                row: r0
            },
            topo::JudgedRow {
                judgement: j1,
                row: r1
            }
        ],
        "the restated row stands for both judged tangencies"
    );
    assert_eq!(
        step.body.coincidences[k].margin, m0,
        "m2 (open): the restated row carries the first verdict's margin alone"
    );
}

/// **A cut reads the records its tool's solids hold.** The tool is a
/// corner kiss far off, the bridged rod (one solid holding its tangent
/// record) and a block flush against the rod's plate, as one body of
/// four solids. The cut unites the rod and the block into its material,
/// each carved out of the tool holding the tool's records within it,
/// and the rod's void crescent is material in the cut, which owes two
/// cusp edges no op builds: the cut refuses on them alone, as a bore
/// tangent from inside does. Red where a carved member, or the
/// material, is finished without its records: an unrecorded touch of
/// the kiss or the block joins the refusal.
#[test]
fn a_cut_reads_the_records_its_tools_solids_hold() {
    let rod = bridged_rod(0.0, true, true).body;
    let block = finished(
        "block",
        brick::<f64>((2.0, 3.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let k = |c: f64| {
        finished(
            "k",
            brick::<f64>((c, c + 1.0), (c, c + 1.0), (c, c + 1.0), tol()),
            tol(),
        )
    };
    let kiss = match topo::union(&k(10.0), &k(11.0), tol()).unwrap() {
        BooleanResult::Body(kiss) => kiss.body,
        BooleanResult::Empty => panic!("the kiss is empty"),
    };
    let mut joined = topo::Assembled::<f64>::new();
    for arrival in [&kiss, &rod, &block] {
        joined.graft_finished(arrival, None, tol()).unwrap();
    }
    let tool = topo::finish_assembled(joined, tol()).unwrap().body;
    assert_eq!(tool.solids().count(), 4, "the tool's four solids");
    let big = finished(
        "big",
        brick::<f64>((-30.0, 30.0), (-30.0, 30.0), (-3.0, 3.0), tol()),
        tol(),
    );
    match topo::subtract(&big, &tool, tol()) {
        Err(topo::BooleanError::ResultInvalid { findings }) => assert!(
            matches!(
                findings.as_slice(),
                [topo::ValidationError::CuspEdgesMissing { .. }]
            ),
            "big ∖ tool refuses on the rod's material crescent alone: {findings:?}"
        ),
        other => panic!("big ∖ tool: {:?}", other.map(|_| ())),
    }
}

/// `records`' face–face records alone.
fn face_face(records: &topo::ContactRecords) -> topo::ContactRecords {
    records
        .rows()
        .iter()
        .filter(|r| matches!(r.kind(), topo::ContactKind::FaceFace(..)))
        .cloned()
        .collect()
}

/// `body` finished again holding `records` alone: an operand whose other
/// records are dropped.
fn keeping(body: &AtRestBody<f64>, records: topo::ContactRecords) -> AtRestBody<f64> {
    topo::finish(
        topo::Built::of(body.clone().into_body()).recording(records),
        tol(),
    )
    .unwrap_or_else(|e| panic!("the body finishes holding the records kept: {e}"))
}

/// The n-ary union of a full-height rod tangent to the plate's y = 2
/// face along x = 0 (radius 0.5 about (0, 2.5), z 0..1, its cap circles
/// on the face's top and bottom edges), a block flush on that face beside
/// the line (x 1..1.8, y 2..2.6) over `z`, and the plate, in that order:
/// the plate joins last, so the step reads the line against the plate's
/// face, which the flush block's contact divides. Asserts the union
/// builds, with the one face–face record of the rod's touch.
fn rod_flush_plate(what: &str, z: (f64, f64)) {
    let plate = finished(
        "plate",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.0, 1.0);
    let flush = finished(
        "flush",
        brick::<f64>((1.0, 1.8), (2.0, 2.6), z, tol()),
        tol(),
    );
    let built = nary_union(what, &[&rod, &flush, &plate]);
    let last = &built.steps.last().expect("a step").body;
    assert_eq!(
        last.contacts().face_face().count(),
        1,
        "{what}: the rod's touch on the plate's face is one face–face record: {:?}",
        last.contacts()
    );
}

/// **A section on the plate face's boundary is no cell of its
/// division** (`rod_flush_plate`, the flush block taller than the
/// plate): the cut's section along the face's top and bottom edges lies
/// on the face's boundary, so the face's division names it nowhere
/// among its minted cells, and the rod's record lands on the piece that
/// holds the line. Red where the division names that section: the
/// output stage merges it into the face beyond the plate's pieces, and
/// the boolean refuses the division as minting a face
/// (`JoinDesync`).
#[test]
fn a_tall_flush_block_leaves_the_rods_touch_on_the_plates_piece() {
    rod_flush_plate("tall flush (z 0..1.5)", (0.0, 1.5));
}

/// **A division mints only cells in its cell's interior**
/// (`topo::lineage::Division::minted`): the tall flush block's contact
/// patch on the plate's y = 2 face runs from the face's bottom edge to
/// its top, so the cut's section along z = 0 and z = 1 lies on the
/// face's boundary, and the plate face's division names only the
/// patch's two sides (x = 1, x = 1.8) between its pieces. Each division
/// of a face on y = 2 (the plate's, x −2..2 by z 0..1, and the flush
/// block's, x 1..1.8 by z 0..1.5, both rectangles) is read against its
/// pieces' extent. Red where a division names a cell on its face's
/// boundary: an edge along any of the four sides, or a vertex on one.
#[test]
fn a_tall_flush_blocks_division_names_no_edge_on_the_plate_faces_boundary() {
    topo::arm_carried_minted();
    rod_flush_plate("tall flush (z 0..1.5)", (0.0, 1.5));
    let divisions = topo::take_carried_minted().expect("the row arms its thread");
    let at = |c: &[String; 3]| c.clone().map(|x| x.parse::<f64>().expect("a coordinate"));
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    // Each division of a face on y = 2, its pieces' x and z extent beside
    // its minted cells' points.
    let faces: Vec<FaceDivision> = divisions
        .iter()
        .filter_map(|d| {
            let pieces: Vec<[f64; 3]> = d.pieces.iter().map(at).collect();
            let minted: Vec<Vec<[f64; 3]>> = d
                .minted
                .iter()
                .map(|c| c.iter().map(at).collect())
                .collect();
            let on_plane = |ps: &[[f64; 3]]| ps.iter().all(|p| near(p[1], 2.0));
            let ((x0, x1), (z0, z1)) = (lo_hi(&pieces, 0), lo_hi(&pieces, 2));
            // A face's pieces span both x and z; an edge's span one.
            let face = x1 - x0 > 1e-9 && z1 - z0 > 1e-9;
            (face && on_plane(&pieces) && minted.iter().all(|c| on_plane(c)))
                .then_some(([x0, x1, z0, z1], minted))
        })
        .collect();
    let extents: Vec<[f64; 4]> = faces.iter().map(|(e, _)| *e).collect();
    let plate = faces
        .iter()
        .find(|(e, _)| near(e[0], -2.0) && near(e[1], 2.0))
        .unwrap_or_else(|| panic!("the plate's y = 2 face is divided: {extents:?}"));
    assert!(
        plate
            .1
            .iter()
            .any(|c| c.len() == 2 && c.iter().all(|p| near(p[0], 1.0))),
        "the plate face's division names the patch's side at x = 1: {:?}",
        plate.1
    );
    for ([x0, x1, z0, z1], minted) in &faces {
        let sides = [(0, *x0), (0, *x1), (2, *z0), (2, *z1)];
        let on_boundary =
            |c: &Vec<[f64; 3]>| sides.iter().any(|&(k, v)| c.iter().all(|p| near(p[k], v)));
        assert!(
            !minted.iter().any(on_boundary),
            "the division of the y = 2 face over x {x0}..{x1}, z {z0}..{z1} names no cell on \
             the face's boundary: {minted:?}"
        );
    }
}

/// A face division as the pin reads it: its pieces' x and z extent
/// (`[x0, x1, z0, z1]`) and each minted cell's points.
type FaceDivision = ([f64; 4], Vec<Vec<[f64; 3]>>);

/// Each coordinate `k`'s least and greatest value over `points`.
fn lo_hi(points: &[[f64; 3]], k: usize) -> (f64, f64) {
    points
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p[k]), hi.max(p[k]))
        })
}

/// **A notch that takes the whole run of a recorded face–face touch
/// consumes the record on the plate face's removed member.** The rod
/// (z 0.25..0.75) on the plate's y = 2 face, its touch along x = 0 one
/// face–face record, and a notch x −0.3..0.3, y 1.5..2.6 through both
/// subtracted with that record carried: the notch divides the plate's
/// face, the strip under the line a removed member beside the two kept
/// pieces, and cuts the rod's wall off the line, so the record lands on
/// no kept pair, lands on the removed strip, and is consumed. Red where
/// the boolean's removed members are not read (the record then refuses
/// stale) or are read in the wrong operand's keys.
#[test]
fn a_notch_under_a_recorded_line_touch_consumes_it_on_the_removed_strip() {
    let plate = finished(
        "plate",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.25, 0.5);
    let u = match topo::union(&plate, &rod, tol()) {
        Ok(BooleanResult::Body(u)) => u,
        other => panic!("plate ∪ rod: {:?}", other.map(|_| ())),
    };
    assert_eq!(
        face_pairs(&u),
        [(SurfaceKind::Plane, SurfaceKind::Cylinder)],
        "plate ∪ rod: the face–face record of the plate's face and the rod's wall"
    );
    let notch = finished(
        "notch",
        brick::<f64>((-0.3, 0.3), (1.5, 2.6), (-0.5, 1.5), tol()),
        tol(),
    );
    let out = match topo::boolean_op_with(
        topo::BooleanOp::Subtract,
        &keeping(&u.body, face_face(u.contacts())),
        &notch,
        topo::SweepStrategy::Realized,
        tol(),
    ) {
        Ok(BooleanResult::Body(out)) => out,
        other => panic!("− notch: {:?}", other.map(|_| ())),
    };
    assert_eq!(
        out.contacts().face_face().count(),
        0,
        "− notch: the record is consumed: {:?}",
        out.contacts()
    );
    assert_eq!(
        topo::validate_pseudomanifold(&out.body, out.contacts(), tol()),
        Ok(()),
        "− notch: nothing of the touch is left"
    );
}

/// As [`a_tall_flush_block_leaves_the_rods_touch_on_the_plates_piece`],
/// the flush block standing below the plate, its top flush with the
/// plate's (z −0.5..1).
#[test]
fn a_deep_flush_block_leaves_the_rods_touch_on_the_plates_piece() {
    rod_flush_plate("deep flush (z −0.5..1)", (-0.5, 1.0));
}

/// As [`a_tall_flush_block_leaves_the_rods_touch_on_the_plates_piece`],
/// the flush block shorter than the plate (z 0..0.5).
#[test]
fn a_short_flush_block_leaves_the_rods_touch_on_the_plates_piece() {
    rod_flush_plate("short flush (z 0..0.5)", (0.0, 0.5));
}

/// **A split's arc and line on a recorded touch meet at one point; an op
/// with no one cut refuses them.** The rod on the plate, cut at
/// `z = 0.5` across its touch line: on the rod's wall the cut mints a half
/// circle and on the plate's face a line tangent to it at the touch line's
/// point. The split carries the face–face record onto the two, the cut's
/// one plane backing their meeting. The same lineage restated as an op's
/// that declares no one cut refuses the pair `MintedMeeting`, two edges.
/// Red where two minted edges meeting at a point are not a minted meeting.
#[test]
fn a_splits_arc_and_line_on_a_recorded_touch_meet_at_one_point() {
    let plate = finished(
        "plate",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let rod = ext("rod", vec![circle(0.0, 2.5, 0.5, 0.0)], 0.25, 0.5);
    let u = match topo::union(&plate, &rod, tol()) {
        Ok(BooleanResult::Body(u)) => u,
        other => panic!("plate ∪ rod: {:?}", other.map(|_| ())),
    };
    let ff = face_face(u.contacts());
    let body = keeping(&u.body, ff.clone());
    let plane = topo::test_support::split_plane(
        geom_core::Point3::new(0.0, 0.0, 0.5),
        geom_core::Vec3::new(0.0, 0.0, 1.0),
        tol(),
    );
    let split = topo::split(&body, &plane, tol()).expect("the rod on the plate splits");
    let above = split.above.body().expect("material above");
    let band = Band::linear(tol()).unwrap();
    let region = Some(topo::RegionLane::certified());
    let line = |e: topo::EdgeKey| {
        above
            .stored_curve(e)
            .is_ok_and(|c| c.carrier().as_line().is_some())
    };
    let carried = ff
        .carried_through(0, &split.lineage(), above, band, region)
        .expect("the split carries the record");
    let ee: Vec<_> = carried.edge_edge().collect();
    assert!(
        matches!(&ee[..], [(x, y)] if line(*x) != line(*y)),
        "the record lands on the cut's arc and its line: {ee:?}"
    );
    let cut = split.lineage();
    let mut restated = topo::Lineage::new();
    for c in ff.cell_pairs().flat_map(|(x, y)| [x, y]) {
        restated = restated.with(c, cut.fate(c)).expect("one fate per cell");
    }
    let refused = ff.carried_through(0, &restated, above, band, region);
    assert!(
        matches!(
            refused,
            Err(topo::CarryRefusal::MintedMeeting {
                record: 0,
                cells: [topo::Cell::Edge(x), topo::Cell::Edge(y)]
            }) if line(x) != line(y)
        ),
        "no one cut: the arc and the line meeting at a point refuse: {refused:?}"
    );
}
