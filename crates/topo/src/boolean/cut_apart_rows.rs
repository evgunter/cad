//! **[`cut_apart::divide`] on faces drawn by hand**, whose touches a row
//! states and no operation made: which ones it divides, and what of. The
//! operations that leave such a face are `sweep`'s rows
//! (`a_face_is_one_region`).
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom_core::{Band, Tol};

use super::cut_apart::{CutApartGap, Divided, DividedEdge, divide};
use super::ops::ReadBack;
use super::slit::span_of;
use super::{BooleanError, LostStretch, Operand};
use crate::coincidence::{Backing, Cited, Cites};
use crate::contact_records::{Contact, ContactRecords};
use crate::loop_crossing_rows::{NOTCH, holed, sheet, tip_on_a_slab};
use crate::test_support_fixtures::prism;
use crate::{Body, Cell, EdgeKey, FaceKey, LoopKey};

/// [`divide`] on `body` with a record of each of `pairs`, and the records it
/// leaves.
fn divided(
    body: &mut Body<f64>,
    pairs: &[[Cell; 2]],
) -> Result<(Divided<f64>, ContactRecords), BooleanError> {
    let mut records = ContactRecords::default();
    for &[x, y] in pairs {
        let record = Contact::new(body, x, y).unwrap();
        records.push(Cited::new(record, Cites::one(Backing::Decided(0))));
    }
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut read_back = ReadBack::new(|c| Ok((Operand::A, c)));
    let made = divide(body, &mut records, &mut read_back, (band, tol))?;
    crate::validate(body).unwrap();
    Ok((made, records))
}

/// A loop's corners in x and y, in whole tenths.
type Corners = Vec<(i64, i64)>;

/// The corners of `loop`, in its order, from its least.
fn around(body: &Body<f64>, r#loop: LoopKey) -> Corners {
    let mut at: Corners = (body.loop_vertices(r#loop).unwrap().into_iter())
        .map(|v| {
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            #[expect(clippy::cast_possible_truncation, reason = "whole tenths, by hand")]
            let tenths = |x: f64| (x * 10.0).round() as i64;
            (tenths(p.x), tenths(p.y))
        })
        .collect();
    let least = (0..at.len()).min_by_key(|&k| at[k]).unwrap();
    at.rotate_left(least);
    at
}

/// The outline and the holes of `face`.
fn face(body: &Body<f64>, face: FaceKey) -> (Corners, Vec<Corners>) {
    let data = body.get_face(face).unwrap();
    let mut rings: Vec<_> = data.rings.iter().map(|&r| around(body, r)).collect();
    rings.sort();
    (around(body, data.outer), rings)
}

/// A hole that runs round `(3, 3)` and back to itself at `(0.5, 3)`, the two
/// ends of its run meeting there at a corner each: it closes round an island.
const ROUND: [(f64, f64); 10] = [
    (0.0, 0.0),
    (6.0, 0.0),
    (6.0, 6.0),
    (0.0, 6.0),
    (0.5, 3.0),
    (1.0, 5.0),
    (5.0, 5.0),
    (5.0, 1.0),
    (1.0, 1.0),
    (0.5, 3.0),
];

/// **An outline drawn in to a point is two.** The caps of a notched slab
/// whose notch reaches the far side at a corner are two triangles each, and
/// the record at each is the joint now. An arm whose tip rests on the slab's
/// edge touches with the void between: one region, left with its record.
#[test]
fn an_outline_drawn_in_to_a_point_is_two() {
    // The caps' own two cells there, on each cap.
    let caps = |profile: &[(f64, f64)], corner: usize, edge: usize| {
        let body = prism::<f64>(profile, 1.0, Tol::witness()).body.clone();
        let point = |v| body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let is = |v, z: f64, k: usize| {
            let (p, (x, y)) = (point(v), profile[k % profile.len()]);
            (p.x - x).abs() + (p.y - y).abs() + (p.z - z).abs() < 1e-9
        };
        let pairs: Vec<[Cell; 2]> = [0.0, 1.0]
            .into_iter()
            .map(|z| {
                let v = (body.vertices().map(|(v, _)| v))
                    .find(|&v| is(v, z, corner))
                    .unwrap();
                let e = (body.edges().map(|(e, _)| e))
                    .find(|&e| {
                        let (a, b) = body.edge_vertices(e).unwrap();
                        (is(a, z, edge) && is(b, z, edge + 1))
                            || (is(b, z, edge) && is(a, z, edge + 1))
                    })
                    .unwrap();
                [Cell::Vertex(v), Cell::Edge(e)]
            })
            .collect();
        (body, pairs)
    };
    let (mut body, pairs) = caps(&NOTCH, 3, 0);
    let before = body.faces().count();
    let (made, left) = divided(&mut body, &pairs).unwrap();
    assert_eq!(body.faces().count(), before + 2, "one more face a cap");
    assert_eq!(
        (made.faces.len(), made.edges.len(), made.fused.rows().len()),
        (2, 2, 2)
    );
    assert!(left.rows().is_empty(), "structure now: {left:?}");
    for &(piece, of) in &made.faces {
        for f in [piece, of] {
            let (outline, holes) = face(&body, f);
            assert_eq!(
                (outline.len(), holes.len()),
                (3, 0),
                "a triangle: {outline:?}"
            );
        }
    }

    let (mut body, pairs) = caps(&tip_on_a_slab(0.0), 4, 7);
    let before = body.faces().count();
    let (made, left) = divided(&mut body, &pairs).unwrap();
    assert_eq!(body.faces().count(), before, "the tip leaves one region");
    assert!(made.faces.is_empty() && made.edges.is_empty() && made.fused.rows().is_empty());
    assert_eq!(left.rows().len(), 2, "and stays recorded");
}

/// **A hole that closes round an island has it as a face of its own**,
/// whichever run of the hole's loop the joint names first, and the hole
/// keeps its outside. The face that covers the hole touches itself with the
/// void between, and stays one.
#[test]
fn a_hole_closed_round_an_island_leaves_a_face_in_it() {
    for flip in [false, true] {
        let mut rim = ROUND.to_vec();
        if flip {
            rim.rotate_left(5);
        }
        let (mut body, ring, v, _) = holed(&rim);
        let host = body.get_loop(ring).unwrap().face;
        let before = body.faces().count();
        let at = |c| rim.iter().position(|&p| p == c).unwrap();
        let first = at((0.5, 3.0));
        let last = rim.iter().rposition(|&p| p == (0.5, 3.0)).unwrap();
        let (made, left) = divided(&mut body, &[[v[first], v[last]].map(Cell::Vertex)]).unwrap();
        assert_eq!(body.faces().count(), before + 1, "flip {flip}");
        assert!(left.rows().is_empty(), "flip {flip}: {left:?}");
        let [(island, of)] = made.faces[..] else {
            panic!("flip {flip}: one face divided: {:?}", made.faces);
        };
        assert_eq!(of, host, "flip {flip}");
        let (outline, holes) = face(&body, island);
        assert_eq!(
            (outline.len(), holes.len()),
            (5, 0),
            "flip {flip}: {outline:?}"
        );
        assert!(
            outline.contains(&(50, 50)),
            "flip {flip}: the island: {outline:?}"
        );
        let (outline, holes) = face(&body, host);
        assert_eq!(outline.len(), 4, "flip {flip}: the square");
        assert!(
            matches!(&holes[..], [hole] if hole.len() == 5 && hole.contains(&(60, 60))),
            "flip {flip}: the hole's outside: {holes:?}"
        );
    }
}

/// **A hole pinched to two holes stays one loop**: the notch as a hole
/// leaves the face around it whole, and only the face that covers it, drawn
/// in to a point there, is divided.
#[test]
fn a_hole_pinched_to_a_point_leaves_its_face_whole() {
    let (mut body, ring, v, e) = holed(&NOTCH);
    let host = body.get_loop(ring).unwrap().face;
    let (made, _) = divided(&mut body, &[[Cell::Vertex(v[3]), Cell::Edge(e[0])]]).unwrap();
    assert!(
        matches!(made.faces[..], [(_, of)] if of != host),
        "the cover alone: {:?}",
        made.faces
    );
    assert_eq!(body.get_face(host).unwrap().rings, [ring]);
}

/// **A hole that touches its face's outline is no hole**: its loop and the
/// outline are one, which runs round both.
#[test]
fn a_hole_touching_the_outline_joins_it() {
    let (mut body, ring, v, _) = holed(&[(-9.0, 0.0), (-5.0, -2.0), (-5.0, 2.0)]);
    let host = body.get_loop(ring).unwrap().face;
    let side = (body.edges().map(|(e, _)| e))
        .find(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            [a, b]
                .iter()
                .all(|&v| body.get_point(body.get_vertex(v).unwrap().point).unwrap().x < -8.0)
        })
        .unwrap();
    let before = body.faces().count();
    let (made, left) = divided(&mut body, &[[Cell::Vertex(v[0]), Cell::Edge(side)]]).unwrap();
    assert!(left.rows().is_empty() && made.faces.is_empty());
    assert_eq!(body.faces().count(), before);
    let (outline, holes) = face(&body, host);
    assert_eq!(
        (outline.len(), holes.len()),
        (8, 0),
        "one loop: {outline:?}"
    );
    assert_eq!(
        made.fused.survivor(v[0]),
        v[0],
        "the hole's own corner stands"
    );
}

/// **Two faces cut apart by one meeting refuse**: a sheet's two sides,
/// neither of which the joint of the other divides.
#[test]
fn two_faces_cut_apart_at_one_meeting_refuse() {
    let (mut body, v, e) = sheet(&NOTCH, &[]);
    let got = divided(&mut body, &[[Cell::Vertex(v[3]), Cell::Edge(e[0])]]);
    assert!(
        matches!(
            got,
            Err(BooleanError::FaceCutApart {
                gap: CutApartGap::TwoFaces,
                ..
            })
        ),
        "{:?}",
        got.map(|_| ())
    );
}

/// **A place that is not read is refused after the gate, and always**: the
/// record rests a corner on an edge that does not reach it. The gate's own
/// refusal stands before it, and a body that the gate passes is refused by it.
/// Red where the unread place speaks first, or where it is let out unsaid.
#[test]
fn a_place_not_read_is_refused_where_the_gate_passes_the_body() {
    let gated = |gate: Result<(), BooleanError>| {
        let (mut body, v, e) = sheet(&NOTCH, &[]);
        let before = body.faces().count();
        let (mut made, left) =
            divided(&mut body, &[[Cell::Vertex(v[3]), Cell::Edge(e[1])]]).unwrap();
        assert_eq!((body.faces().count(), left.rows().len()), (before, 1));
        made.or_unread(gate)
    };
    let own = BooleanError::JoinDesync { what: "the gate's" };
    assert!(matches!(
        gated(Err(own)),
        Err(BooleanError::JoinDesync { what: "the gate's" })
    ));
    assert!(matches!(
        gated(Ok(())),
        Err(BooleanError::FaceCutApart {
            gap: CutApartGap::Unplaced,
            ..
        })
    ));
}

/// **A lost region's stretch along a divided edge is stated on the pieces it
/// borders.** The edge runs over x from 0 to 4 and is divided at 2. The
/// region's own edge runs over all of it, over a part of one piece, and over a
/// part of each; and up to the division from one side. Red where a stretch is
/// put on a piece that the region does not border, or is said to run to an end
/// that it does not reach.
#[test]
fn a_stretch_along_a_divided_edge_is_stated_on_the_pieces_it_borders() {
    // The edge of a slab over x from `from` to `to` along y = z = 0.
    let run = |from: f64, to: f64| {
        let outline = [(from, 0.0), (to, 0.0), (to, 1.0), (from, 1.0)];
        let body = prism::<f64>(&outline, 1.0, Tol::witness()).body.clone();
        let at = |v| body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let low = |v| at(v).y.abs() + at(v).z.abs() < 1e-9;
        let (edge, _) = (body.edges())
            .find(|&(e, _)| {
                let (v, w) = body.edge_vertices(e).unwrap();
                low(v) && low(w)
            })
            .unwrap();
        (body, edge)
    };
    let (first, second) = (run(0.0, 2.0), run(2.0, 4.0));
    let span = |(body, edge): &(Body<f64>, EdgeKey)| span_of(body, *edge).unwrap();
    // Keys of one body, as the reading tells them apart alone.
    let keys: Vec<_> = first.0.vertices().map(|(v, _)| v).take(3).collect();
    let [start, at, end] = keys[..] else {
        panic!("three vertices")
    };
    let mut edges = first.0.edges().map(|(e, _)| e);
    let (edge, piece) = (edges.next().unwrap(), edges.next().unwrap());
    let divided = DividedEdge {
        piece,
        edge,
        at,
        ends: [start, end],
        spans: [span(&first), span(&second)],
    };
    let on = |v| vec![Cell::Vertex(v)];
    // An end that a join removed settles on the edge.
    let inside = vec![Cell::Edge(edge)];
    let (one, two) = ((start, at), (at, end));
    let (none, all) = ((false, false), (true, true));
    for (from, to, settled, reaches, want) in [
        (
            0.0,
            4.0,
            [on(start), on(end)],
            all,
            vec![(one, all), (two, all)],
        ),
        // The stretch's ends are the edge's, which the region stops short of.
        (0.5, 1.0, [on(start), on(end)], none, vec![(one, none)]),
        (3.0, 3.5, [on(start), on(end)], none, vec![(two, none)]),
        (
            0.0,
            3.0,
            [on(start), inside.clone()],
            all,
            vec![(one, all), (two, (true, false))],
        ),
        (
            2.0,
            3.0,
            [inside.clone(), inside.clone()],
            all,
            vec![(two, (true, false))],
        ),
        (
            0.5,
            2.0,
            [inside.clone(), inside.clone()],
            all,
            vec![(one, (false, true))],
        ),
    ] {
        let (lost, own) = run(from, to);
        let stretch = LostStretch {
            edge: own,
            ends: (start, end),
            reaches,
        };
        let far = [Cell::Vertex(start), Cell::Vertex(end)];
        let face = lost.faces().next().unwrap().0;
        let got = divided
            .restated(
                &stretch,
                (&settled, far),
                &lost,
                (face, Band::linear(Tol::witness()).unwrap()),
            )
            .unwrap()
            .expect("it runs along the edge");
        let got: Vec<_> = (got.into_iter().flatten())
            .map(|s| (s.ends, s.reaches))
            .collect();
        assert_eq!(got, want, "over {from} to {to}");
    }
}
