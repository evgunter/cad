//! Two opposed faces at rest are one face–face record on either side of
//! the witness search's bound on segments, so every operation that reads
//! the record answers one way: a union that joins the two bodies elsewhere
//! refuses `TouchesItself`, and a cut reads the two as one material.
//! And one rule of what declares such a rest: the pair of faces.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::Tol;
use topo::test_support::{brick, prism_z};
use topo::{
    Assembled, AtRestBody, Bar, Body, BooleanErrorKind, BooleanOp, BooleanResult, Built, Cell,
    Cited, Cites, Contact, ContactRecords, FaceKey, SweepStrategy, ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The two seat outlines, each of `chords + 3` sides: a bar along x and one
/// across it along y, flush at `x = 0` and `y = 0`, the far end of each a
/// half circle of chords.
fn outlines(chords: usize) -> [Vec<(f64, f64)>; 2] {
    let round = |c: (f64, f64), from: f64| {
        (1..chords).map(move |i| {
            let t = from + PI * i as f64 / chords as f64;
            (c.0 + 0.5 * t.cos(), c.1 + 0.5 * t.sin())
        })
    };
    let mut a = vec![(0.0, 0.0), (10.0, 0.0)];
    a.extend(round((10.0, 0.5), -FRAC_PI_2));
    a.extend([(10.0, 1.0), (0.0, 1.0)]);
    let mut b = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 9.0)];
    b.extend(round((0.5, 9.0), 0.0));
    b.push((0.0, 9.0));
    [a, b]
}

fn area(outline: &[(f64, f64)]) -> f64 {
    let next = outline.iter().cycle().skip(1);
    let twice: f64 = outline
        .iter()
        .zip(next)
        .map(|(p, q)| p.0 * q.1 - q.0 * p.1)
        .sum();
    twice / 2.0
}

fn prism(outline: &[(f64, f64)], z0: f64, z1: f64) -> Body<f64> {
    prism_z::<f64>(outline, z0, z1, tol()).body
}

fn finished(body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(Built::of(body), tol()).unwrap()
}

/// One bar resting on the other, by the census.
fn bars([a, b]: &[Vec<(f64, f64)>; 2]) -> topo::Censused<f64> {
    let mut both = prism(a, 0.0, 1.0);
    topo::graft_disjoint_all_keyed(&mut both, &prism(b, 1.0, 2.0)).unwrap();
    topo::finish_assembled(Assembled::of_solids(both), tol()).unwrap()
}

/// The counts of sides: both faces' together within
/// [`topo::WITNESS_SEGMENT_CAP`], the least past it, and well past it.
const SIDES: [usize; 3] = [64, 67, 84];

#[test]
fn a_rest_is_recorded_on_both_sides_of_the_segment_bound() {
    for sides in SIDES {
        let outlines = outlines(sides - 3);
        assert_eq!(outlines.each_ref().map(Vec::len), [sides; 2]);
        let past = 2 * sides > topo::WITNESS_SEGMENT_CAP;
        assert_eq!(
            past,
            sides != 64,
            "the rows stand on both sides of the bound"
        );
        let done = bars(&outlines);
        assert_eq!(done.findings, [], "{sides} sides");
        assert_eq!(done.body.bar(), Bar::Tier3Prime, "{sides} sides");
        let records = done.body.records();
        assert_eq!(records.face_face().count(), 1, "{sides} sides");
        assert_eq!(records.rows().len(), 1, "{sides} sides: the pair alone");
    }
}

/// A U that joins the two bars away from their seat leaves the seat inside
/// one solid: refused, never built in as a crack.
#[test]
fn a_union_that_joins_two_bodies_at_rest_refuses_past_the_bound_too() {
    let u = [
        (4.5, -0.5),
        (5.5, -0.5),
        (5.5, 5.5),
        (-0.5, 5.5),
        (-0.5, 4.5),
        (4.5, 4.5),
    ];
    let target = finished(prism(&u, 0.5, 1.5));
    for sides in SIDES {
        let tool = bars(&outlines(sides - 3)).body;
        let joined = topo::boolean_op_with(
            BooleanOp::Union,
            &target,
            &tool,
            SweepStrategy::Realized,
            tol(),
        );
        assert_eq!(
            joined.map(|_| ()).map_err(|e| e.kind()),
            Err(BooleanErrorKind::TouchesItself),
            "{sides} sides"
        );
    }
}

/// A slab through both bars, less the two: the same cut on both sides of
/// the bound.
#[test]
fn a_cut_by_two_bodies_at_rest_is_the_cut_by_their_material_past_the_bound_too() {
    let slab = [(-2.0, -2.0), (12.0, -2.0), (12.0, 11.0), (-2.0, 11.0)];
    let target = finished(prism(&slab, 0.5, 1.5));
    for sides in SIDES {
        let outlines = outlines(sides - 3);
        let tool = bars(&outlines).body;
        let cut = topo::boolean_op_with(
            BooleanOp::Subtract,
            &target,
            &tool,
            SweepStrategy::Realized,
            tol(),
        );
        let cut = match cut {
            Ok(BooleanResult::Body(cut)) => cut,
            Ok(BooleanResult::Empty) => panic!("{sides} sides: empty"),
            Err(e) => panic!("{sides} sides: {e}"),
        };
        let volume = topo::props::mass_properties_structural(&cut.body, tol())
            .unwrap()
            .volume;
        let want = 14.0 * 13.0 - 0.5 * outlines.iter().map(|o| area(o)).sum::<f64>();
        assert!(
            (volume - want).abs() < 1e-9,
            "{sides} sides: {volume} for {want}"
        );
    }
}

/// The faces of `body` on the plane `z = 1`.
fn at_the_seat(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .filter(|&(f, _)| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                (frame.origin().z - 1.0).abs() < 1e-9 && frame.axis().z.abs() > 0.5
            }
            _ => false,
        })
        .map(|(f, _)| f)
        .collect()
}

/// A square boss standing on a plate, with the plate's top and the boss's
/// foot.
fn square_boss() -> (Body<f64>, [FaceKey; 2]) {
    let mut body = brick::<f64>((0.0, 4.0), (0.0, 4.0), (0.0, 1.0), tol());
    let [top] = at_the_seat(&body)[..] else {
        panic!("the plate has one top")
    };
    let boss = brick::<f64>((1.0, 2.0), (1.0, 2.0), (1.0, 2.0), tol());
    topo::graft_disjoint_all_keyed(&mut body, &boss).unwrap();
    let foot: Vec<_> = at_the_seat(&body)
        .into_iter()
        .filter(|&f| f != top)
        .collect();
    let [foot] = foot[..] else {
        panic!("the boss has one foot: {foot:?}")
    };
    (body, [top, foot])
}

fn records(body: &Body<f64>, pairs: impl IntoIterator<Item = (Cell, Cell)>) -> ContactRecords {
    let mut records = ContactRecords::default();
    records.extend(
        pairs
            .into_iter()
            .map(|(a, b)| Cited::new(Contact::new(body, a, b).unwrap(), Cites::decided(0))),
    );
    records
}

/// What declares a square boss's rest is its pair of faces. That pair alone
/// passes tier 3′, since its corners lie in the closure of the area it
/// names; its four corners alone leave the area unrecorded.
#[test]
fn a_square_boss_is_declared_by_its_faces_and_not_by_its_corners() {
    let (body, [x, y]) = square_boss();
    let gate = |records: &ContactRecords| topo::validate_pseudomanifold(&body, records, tol());
    let faces = records(&body, [(Cell::Face(x), Cell::Face(y))]);
    assert_eq!(gate(&faces), Ok(()));
    let corners: Vec<_> = body
        .vertex_points()
        .filter(|(_, p)| {
            (p.z - 1.0).abs() < 1e-9 && (0.5..3.0).contains(&p.x) && (0.5..3.0).contains(&p.y)
        })
        .map(|(v, _)| (Cell::Vertex(v), Cell::Face(x)))
        .collect();
    assert_eq!(corners.len(), 4);
    let refused = gate(&records(&body, corners)).unwrap_err();
    assert!(
        refused.iter().any(|e| matches!(
            e,
            ValidationError::UnrecordedContact {
                contact: topo::CensusContact::ConformalPatch { finding },
                ..
            } if [finding.pair.a, finding.pair.b] == [x, y]
                || [finding.pair.a, finding.pair.b] == [y, x]
        )),
        "{refused:?}"
    );
}

/// Two bodies whose seat faces lap by less than the band reads, past the
/// segment bound: the pair of faces is a finding that carries the region
/// door's refusal. Both outlines are of lines, so no other arm names the
/// refusal. Red where an unread rest is dropped.
#[test]
fn a_rest_that_does_not_read_is_a_finding_that_names_its_faces() {
    let lap = 5.0 * tol().eps();
    let wave =
        |lift: f64| (0..=100).map(move |i| (0.1 * f64::from(i), lift + 0.05 * f64::from(i % 2)));
    let mut below: Vec<_> = wave(0.0).collect();
    below.reverse();
    below.extend([(0.0, -3.0), (10.0, -3.0)]);
    let mut above: Vec<_> = wave(-lap).collect();
    above.extend([(10.0, 3.0), (0.0, 3.0)]);
    assert!(below.len() + above.len() > topo::WITNESS_SEGMENT_CAP);
    let mut both = prism(&below, 0.0, 1.0);
    topo::graft_disjoint_all_keyed(&mut both, &prism(&above, 1.0, 2.0)).unwrap();
    let done = topo::finish_assembled(Assembled::of_solids(both), tol()).unwrap();
    let seat = at_the_seat(&done.body);
    let named = done.findings.iter().any(|e| {
        matches!(
            e,
            ValidationError::CensusUnsupported {
                subject: topo::CensusSubject::FacePair(a, b),
                cause: topo::CensusUnsupportedCause::ChartRegion(
                    topo::ChartRegionError::WitnessSegmentCapExceeded { .. }
                ),
            } if seat.contains(a) && seat.contains(b)
        )
    });
    assert!(named, "{:?}", done.findings);
}
