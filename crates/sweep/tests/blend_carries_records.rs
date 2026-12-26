//! **A blend carries its operand's contact records** through the cells
//! it keeps, and refuses a record on a cell it consumes rather than
//! dropping it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::cavity::{brick, edges_with_corners};
use geom_core::{Point3, Tol};
use sweep::blend::build::{Blended, fillet_edges};
use sweep::chamfer::chamfer_edges;
use sweep::test_support::finished;
use topo::test_support::unconfirmed::holding;
use topo::{Backing, BooleanBody, BooleanResult, ContactRecords, union, validate_pseudomanifold};

/// The blend size, meters.
const R: f64 = 0.1;

fn tol() -> Tol {
    Tol::witness()
}

/// Two unit cubes kissing at the corner `(1, 1, 1)`: one vertex–vertex
/// record.
fn kiss() -> BooleanBody<f64> {
    let a = finished(
        "box a",
        brick(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0)),
        tol(),
    );
    let b = finished(
        "box b",
        brick(Point3::new(1.0, 1.0, 1.0), Point3::new(2.0, 2.0, 2.0)),
        tol(),
    );
    match union(&a, &b, tol()) {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("the union builds: {other:?}"),
    }
}

/// The one edge of `body` between `p` and `q`.
fn edge_between(body: &topo::Body<f64>, p: Point3<f64>, q: Point3<f64>) -> topo::EdgeKey {
    let near = |a: Point3<f64>, b: Point3<f64>| (a - b).norm() < 1e-9;
    let found = edges_with_corners(body, |c| near(c, p) || near(c, q));
    let [e] = found[..] else {
        panic!("one edge between {p:?} and {q:?}: {found:?}")
    };
    e
}

/// `records`, a list over `base`'s cells, carried through `out`'s
/// lineage onto its body: the carry's own answer, which no gate reads.
fn carried_through(
    out: &Blended<f64>,
    records: &ContactRecords,
) -> Result<ContactRecords, topo::CarryRefusal> {
    records.carried_through(
        0,
        &out.lineage(),
        &out.body,
        geom_core::Band::linear(tol()).unwrap(),
        Some(topo::RegionLane::certified()),
    )
}

/// The kiss's record as `out` holds it, citing the operand's record 0.
fn carried_kiss(what: &str, out: &Blended<f64>) -> ContactRecords {
    let carried = out.body.records().clone();
    assert_eq!(carried.vertex_vertex().count(), 1, "{what}: {carried:?}");
    assert_eq!(carried.len(), 1, "{what}: {carried:?}");
    let cites: Vec<Backing> = carried.rows()[0].cites.iter().collect();
    assert_eq!(
        cites,
        [Backing::Carried {
            input: 0,
            record: 0
        }],
        "{what}: the record cites the operand's"
    );
    carried
}

/// **A fillet and a chamfer away from the kiss carry it.** Red if the
/// blend's carry drops the record or cites anything but the operand's.
/// The chamfer's result passes at rest with the carried record, and
/// without it too: the union put the kissing corners on one point key
/// (`ops::record_classes`), which the census reads as structure. The
/// record still carries the coincidence the `unproven-coincidence` lint
/// reads. The fillet's is not read
/// at rest: its curved band lies within reach of the other cube, which
/// the census cannot yet decide
/// (`work/restread/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
#[test]
fn a_blend_away_from_the_kiss_carries_it() {
    let base = kiss();
    let edge = edge_between(
        &base.body,
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
    );
    let filleted = fillet_edges(&base.body, &[edge], R, tol()).expect("the fillet builds");
    carried_kiss("fillet", &filleted);
    assert_eq!(
        filleted.body.bar(),
        topo::Bar::Tier3Prime,
        "fillet: its gate confirmed the kiss it carried"
    );

    let chamfered = chamfer_edges(&base.body, &[edge], R, tol()).expect("the chamfer builds");
    let carried = carried_kiss("chamfer", &chamfered);
    assert_eq!(
        validate_pseudomanifold(&chamfered.body, &carried, tol()),
        Ok(()),
        "chamfer: the carried record passes at rest"
    );
    assert_eq!(
        validate_pseudomanifold(&chamfered.body, &ContactRecords::default(), tol()),
        Ok(()),
        "chamfer: withheld, the kiss reads off its shared key: ratified on PR 4793: a vertex kiss's record is the lint's evidence, not the census's (an edge–edge overlap's is the census's: Ev, PR 5967, decision 3)"
    );
}

/// **A record on the edge a blend consumes is consumed with it** (D1).
/// The blend removes the edge it replaces with a band, and the band face
/// holds none of the edge's points, so it takes no record from it: the
/// record (bookkeeping against the far cube's top, no touch) lands on no
/// pair, and the lineage's stated removal consumes it, while the kiss
/// carries. Red on the carry that refuses the record `Unmapped`, or keeps
/// it on the excised edge or the band face. The record has no touch
/// behind it, so a finish handed it refuses it stale; the carry is put
/// the list directly, through the lineage of the blend of the operand.
#[test]
fn a_record_on_the_blended_edge_is_consumed() {
    let base = kiss();
    let edge = edge_between(
        &base.body,
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
    );
    let far = base
        .body
        .faces()
        .find(|(fk, _)| {
            matches!(
                base.body.face_surface(*fk),
                Ok(topo::Surface::Plane { frame, .. })
                    if frame.axis().z.abs() == 1.0 && frame.origin().z == 2.0
            )
        })
        .map(|(k, _)| k)
        .expect("the far cube's top");
    let mut records = base.contacts().clone();
    records.extend([topo::Cited::new(
        topo::Contact::new(&base.body, topo::Cell::Edge(edge), topo::Cell::Face(far)).unwrap(),
        topo::Cites::decided(7),
    )]);
    let refused = topo::finish(
        topo::Built::of(topo::Body::clone(&base.body)).recording(records.clone()),
        tol(),
    )
    .expect_err("a finish reads every record it is handed");
    assert!(
        matches!(
            refused.as_slice(),
            [topo::ValidationError::StaleContactDeclaration { .. }]
        ),
        "the record with no touch behind it is stale: {refused:?}"
    );
    for (what, out) in [
        (
            "fillet",
            fillet_edges(&base.body, &[edge], R, tol()).expect("the fillet builds"),
        ),
        (
            "chamfer",
            chamfer_edges(&base.body, &[edge], R, tol()).expect("the chamfer builds"),
        ),
    ] {
        assert_eq!(
            out.lineage().fate(topo::Cell::Edge(edge)),
            topo::Fate::Removed,
            "{what}: the band removes the edge"
        );
        let carried =
            carried_through(&out, &records).unwrap_or_else(|refusal| panic!("{what}: {refusal:?}"));
        assert_eq!(
            carried
                .cites()
                .map(|c| c.iter().collect())
                .collect::<Vec<Vec<_>>>(),
            [vec![topo::Backing::Carried {
                input: 0,
                record: 0
            }]],
            "{what}: the kiss alone carries"
        );
    }
}

/// **A turn's third edge lands a resting corner's record on the piece
/// the blend left.** In `a ∪ c` (bricks touching along an edge), `c`'s
/// corner (0.5, 0, 0) rests on `a`'s rim x ∈ (0, 1). Blending `a`'s two
/// edges at the origin along y and z turns there, and the band splits
/// the third edge, `a`'s rim, at the turn's foot: the piece at the turn is
/// carved away under the rim's key, and the surviving piece is a fresh
/// key (`BlendNaming::meridian_remnants`). The record lands on that
/// piece, and the result passes at rest. Red on the carry that reads the
/// rim by its key: the key is dead, and the record is refused
/// `Unmapped`. A bookkeeping record on the rim (no touch) refuses
/// stale: it lies neither on the piece nor on the span carved away.
#[test]
fn a_turns_third_edge_lands_a_resting_corners_record_on_the_surviving_piece() {
    let a = finished(
        "a",
        brick(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0)),
        tol(),
    );
    let c = finished(
        "c",
        brick(Point3::new(0.5, -1.0, -1.0), Point3::new(1.5, 0.0, 0.0)),
        tol(),
    );
    let base = match union(&a, &c, tol()) {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("the union builds: {other:?}"),
    };
    assert_eq!(
        base.contacts().vertex_edge().count(),
        2,
        "{:?}",
        base.contacts()
    );
    let corner = Point3::new(0.0, 0.0, 0.0);
    let y = edge_between(&base.body, corner, Point3::new(0.0, 1.0, 0.0));
    let z = edge_between(&base.body, corner, Point3::new(0.0, 0.0, 1.0));
    // A bookkeeping record on the rim, against a's far corner (no
    // touch): it lands nowhere, and not on the span the turn removed
    // either, so it refuses. Red where a division consumes a record it
    // removed nothing under.
    let rim = edge_between(&base.body, corner, Point3::new(1.0, 0.0, 0.0));
    let far = base
        .body
        .vertices()
        .find(|(_, v)| {
            let p = base.body.get_point(v.point).unwrap();
            (*p - Point3::new(1.0, 1.0, 1.0)).norm() < 1e-9
        })
        .map(|(k, _)| k)
        .unwrap();
    let mut records = base.contacts().clone();
    records.extend([topo::Cited::new(
        topo::Contact::new(&base.body, topo::Cell::Vertex(far), topo::Cell::Edge(rim)).unwrap(),
        topo::Cites::decided(7),
    )]);
    let operand = holding(&base.body, records);
    refuses_stale("fillet", fillet_edges(&operand, &[y, z], R, tol()), 3);
    refuses_stale("chamfer", chamfer_edges(&operand, &[y, z], R, tol()), 3);
    for (what, out) in [
        (
            "fillet",
            fillet_edges(&base.body, &[y, z], R, tol()).expect("the fillet builds"),
        ),
        (
            "chamfer",
            chamfer_edges(&base.body, &[y, z], R, tol()).expect("the chamfer builds"),
        ),
    ] {
        let remnants = &out.naming.meridian_remnants;
        let carried = carried_through(&out, base.contacts())
            .unwrap_or_else(|refusal| panic!("{what}: the records land: {refusal:?}"));
        let before: Vec<_> = base.contacts().vertex_edge().collect();
        let after: Vec<_> = carried.vertex_edge().collect();
        assert_eq!(after.len(), 2, "{what}: {carried:?}");
        let moved: Vec<_> = after.iter().filter(|r| !before.contains(r)).collect();
        assert!(
            matches!(moved[..], [&(_, piece)] if remnants
                .iter()
                .any(|&(p, source)| p == piece && p != source)),
            "{what}: one record moves onto a fresh surviving piece: {after:?} {remnants:?}"
        );
        assert_eq!(
            validate_pseudomanifold(&out.body, &carried, tol()),
            Ok(()),
            "{what}: the carried records pass at rest"
        );
    }
}

/// **A record touching nothing on a support face refuses stale.** A
/// bookkeeping record (the far cube's top corner against `a`'s bottom
/// face, no touch) through a fillet and a chamfer of `a`'s bottom front
/// edge, whose support the bottom face is: the face is divided into
/// itself and the trimline, and the strip between that and the edge is
/// removed. The record touches neither, so it refuses `Stale`. Red where a
/// division consumes a record it removed nothing under.
#[test]
fn a_record_touching_nothing_on_a_support_face_refuses_stale() {
    let base = kiss();
    let edge = edge_between(
        &base.body,
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
    );
    let face_at_z = |z: f64| {
        base.body
            .faces()
            .find(|(fk, _)| {
                matches!(
                    base.body.face_surface(*fk),
                    Ok(topo::Surface::Plane { frame, .. })
                        if frame.axis().z.abs() == 1.0 && frame.origin().z == z
                )
            })
            .map(|(k, _)| k)
            .unwrap()
    };
    let bottom = face_at_z(0.0);
    let far = base
        .body
        .vertices()
        .find(|(_, v)| {
            let p = base.body.get_point(v.point).unwrap();
            (*p - Point3::new(2.0, 2.0, 2.0)).norm() < 1e-9
        })
        .map(|(k, _)| k)
        .unwrap();
    let mut records = base.contacts().clone();
    records.extend([topo::Cited::new(
        topo::Contact::new(
            &base.body,
            topo::Cell::Vertex(far),
            topo::Cell::Face(bottom),
        )
        .unwrap(),
        topo::Cites::decided(7),
    )]);
    let operand = holding(&base.body, records);
    refuses_stale("fillet", fillet_edges(&operand, &[edge], R, tol()), 1);
    refuses_stale("chamfer", chamfer_edges(&operand, &[edge], R, tol()), 1);
}

/// Asserts that the blend `out` refuses record `at` of its operand as stale.
fn refuses_stale(what: &str, out: Result<Blended<f64>, sweep::blend::BlendRefusal>, at: u32) {
    let refused = out.map(drop).expect_err("the record holds no touch");
    let sweep::blend::BlendError::Carry { refusal } = refused.error else {
        panic!("{what}: the carry refuses: {:?}", refused.error)
    };
    assert_eq!(refusal, topo::CarryRefusal::Stale { record: at }, "{what}");
}

/// **The blend's own gate reads the records its carry lands.** A
/// finished operand holding a record with no touch behind it
/// (`topo::test_support::unconfirmed`: the first cube's `x = 0` face on
/// the second's `x = 2` face), blended along an edge of its `x = 1`
/// face, clear of both: the record lands by lineage, unread, and the
/// blended body's gate refuses it. Red where the blend finishes without
/// the records it carried, or its gate takes them on their word: the
/// blend builds.
#[test]
fn the_blend_refuses_a_carried_record_its_gate_does_not_confirm() {
    use topo::test_support::unconfirmed::{kiss_holding_a_false_record, the_false_record_alone};
    let operand = kiss_holding_a_false_record(tol());
    let edge = edge_between(
        &operand,
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 1.0),
    );
    for (what, got) in [
        ("fillet", fillet_edges(&operand, &[edge], R, tol())),
        ("chamfer", chamfer_edges(&operand, &[edge], R, tol())),
    ] {
        match got {
            Err(sweep::blend::BlendRefusal {
                error: sweep::blend::BlendError::NotFinished { findings },
                ..
            }) => {
                assert!(the_false_record_alone(&findings), "{what}: {findings:?}");
            }
            other => panic!(
                "{what}: the blend refuses at its gate: {:?}",
                other.map(|_| ())
            ),
        }
    }
}

/// What rests on what a blend removes, for
/// [`a_touch_on_what_a_blend_removes_goes_with_it`].
type Resting = (
    &'static str,
    BooleanBody<f64>,
    Vec<topo::EdgeKey>,
    &'static [&'static str],
);

/// **A touch on what a blend removes goes with it, and the rest of it stays.**
/// Against a unit cube:
///
/// - a cube kissing it along `x = y = 1`, whose top is level with it, under a
///   blend of either cube's kissing edge: the edges' touch and their ends' go;
/// - a cube balanced on its corner on the strip of the top that a blend of the
///   top front edge takes: the corner's touch goes;
/// - a cube along its front bottom edge, a corner of it at `x = 0.05`, under a
///   blend of the two other edges at the origin. The turn there cuts that edge
///   back to `x = 0.1`, so the corner's touch goes and the edges' stays. The
///   cube's far corner stands past the other's: its touch, the other way round,
///   stays too.
///
/// Red where the blend refuses the touch, and where a record is kept on what
/// is gone.
#[test]
fn a_touch_on_what_a_blend_removes_goes_with_it() {
    let boxed = |lo: [f64; 3], hi: [f64; 3]| {
        let at = |p: [f64; 3]| Point3::new(p[0], p[1], p[2]);
        finished("a box", brick(at(lo), at(hi)), tol())
    };
    let cube = boxed([0.0; 3], [1.0; 3]);
    let beside = |b: &<f64 as topo::AtRestPolicy>::Finished| match union(&cube, b, tol()) {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("the union builds: {other:?}"),
    };
    let (o, x) = (Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    let up = |p: Point3<f64>| Point3::new(p.x, p.y, p.z + 1.0);
    let mut cases: Vec<Resting> = Vec::new();

    let near = |a: Point3<f64>, b: Point3<f64>| (a - b).norm() < 1e-9;
    let kiss = Point3::new(1.0, 1.0, 0.0);
    let both = || beside(&boxed([1.0, 1.0, 0.0], [2.0, 2.0, 1.0]));
    let kissing = edges_with_corners(&both().body, |c| near(c, kiss) || near(c, up(kiss)));
    assert_eq!(kissing.len(), 2, "one edge of each cube");
    for edge in kissing {
        cases.push(("a kissing edge", both(), vec![edge], &[]));
    }

    let tilted = |a: f64, b: f64, c: f64| {
        Point3::new(
            0.5 + 0.9 * a - 0.2 * b - 0.3 * c,
            0.05 + 0.1 * a + 0.8 * b - 0.4 * c,
            1.0 + 0.3 * a + 0.45 * b + 0.85 * c,
        )
    };
    let tilted = topo::test_support::mapped_cube(tilted, tol());
    let balanced = beside(&finished("a tilted cube", tilted, tol()));
    let front = edge_between(&balanced.body, up(o), up(x));
    cases.push(("a corner on the strip", balanced, vec![front], &[]));

    let along = beside(&boxed([0.05, -1.0, -1.0], [1.05, 0.0, 0.0]));
    let y = edge_between(&along.body, o, Point3::new(0.0, 1.0, 0.0));
    let z = edge_between(&along.body, o, up(o));
    let kept = &["edge-edge", "vertex-edge"];
    cases.push(("a corner on the turn's cut", along, vec![y, z], kept));

    let kind = |cell| match cell {
        topo::Cell::Vertex(_) => "vertex",
        topo::Cell::Edge(_) => "edge",
        topo::Cell::Face(_) => "face",
    };
    for (what, base, edges, kept) in cases {
        assert!(
            base.contacts().len() > kept.len(),
            "{what}: a touch to lose"
        );
        for (verb, out) in [
            ("fillet", fillet_edges(&base.body, &edges, R, tol())),
            ("chamfer", chamfer_edges(&base.body, &edges, R, tol())),
        ] {
            let out = out.unwrap_or_else(|e| panic!("{what}, {verb}: {:?}", e.error));
            assert_eq!(out.body.solids().count(), 2, "{what}, {verb}");
            // The records carried; what the blend made and found touching is
            // its own.
            let carried = |r: &&topo::Cited<topo::Contact>| {
                r.cites.iter().any(|c| matches!(c, Backing::Carried { .. }))
            };
            let mut rows: Vec<String> = (out.body.records().rows().iter())
                .filter(carried)
                .map(|r| r.record.cells().map(kind).join("-"))
                .collect();
            rows.sort_unstable();
            assert_eq!(rows, kept, "{what}, {verb}");
        }
    }
}

/// **A corner resting where a fill goes is in the fill**: an L's concave edge
/// at `x = y = 1`, filled at 0.5, and a tilted cube whose corner rests on the
/// wall `x = 1` at `y = 1.2`. The corner's record goes and the one overlap is
/// said. At `y = 1.7`, past the fill, the record stays and nothing is said. Red
/// where the touch refuses, and where a corner's touch says no overlap.
#[test]
fn a_corner_resting_where_a_fill_goes_is_in_the_fill() {
    let joined = |a: &<f64 as topo::AtRestPolicy>::Finished, b: &_| match union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("the union builds: {other:?}"),
    };
    let boxed = |hi: Point3<f64>| finished("a leg", brick(Point3::origin(), hi), tol());
    let ell = joined(
        &boxed(Point3::new(2.0, 1.0, 1.0)),
        &boxed(Point3::new(1.0, 2.0, 1.0)),
    );
    let (p, q) = (Point3::new(1.0, 1.0, 0.0), Point3::new(1.0, 1.0, 1.0));
    for (y, overlaps, kept) in [(1.2, 1, 0), (1.7, 0, 1)] {
        let tip = |a: f64, b: f64, c: f64| {
            let (a, b, c) = (0.2 * a, 0.2 * b, 0.2 * c);
            Point3::new(
                1.0 + 0.6 * a + 0.5 * b + 0.6 * c,
                y + 0.7 * a - 0.7 * b,
                0.5 + 0.4 * a + 0.5 * b - 0.8 * c,
            )
        };
        let tilted = topo::test_support::mapped_cube(tip, tol());
        let base = joined(&ell.body, &finished("a tilted cube", tilted, tol()));
        assert_eq!(base.contacts().vertex_face().count(), 1, "y = {y}");
        let edge = edge_between(&base.body, p, q);
        for (verb, out) in [
            ("fillet", fillet_edges(&base.body, &[edge], 0.5, tol())),
            ("chamfer", chamfer_edges(&base.body, &[edge], 0.5, tol())),
        ] {
            let out = out.unwrap_or_else(|e| panic!("y = {y}, {verb}: {:?}", e.error));
            assert_eq!(out.made.overlaps.len(), overlaps, "y = {y}, {verb}");
            assert_eq!(out.body.records().len(), kept, "y = {y}, {verb}");
        }
    }
}

/// **A minted edge keeps the record of a touch that no rest holds**: a
/// cylinder lying on a box, its wall on the box's top along one line and its
/// rim on that top at the line's end. Through a hand lineage that divides the
/// wall, with the rim as a cell minted there, the wall's record lands on the
/// wall and on the rim. Red where any touch of the two faces is taken to hold
/// the wall's bound: a straight touch is confirmed by the records at its ends.
#[test]
fn a_minted_edge_beside_a_line_touch_keeps_its_record() {
    let wall = vec![
        (geom_core::Point2::new(0.0, 0.0), 0.0),
        (geom_core::Point2::new(0.5, 0.0), 0.0),
        (geom_core::Point2::new(0.5, 1.0), 0.0),
        (geom_core::Point2::new(0.0, 1.0), 0.0),
    ];
    let turn = sweep::Revolution::Full;
    let rod = sweep::test_support::revolved_about_y(wall, turn, tol());
    let slab = topo::test_support::brick::<f64>((-1.0, 1.0), (-0.5, 1.5), (-1.5, -0.5), tol());
    let both = match union(
        &finished("a rod", rod, tol()),
        &finished("a slab", slab, tol()),
        tol(),
    ) {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("the union builds: {other:?}"),
    };
    let rows = both.contacts().rows();
    let of_faces = rows.iter().find_map(|r| match r.record.cells() {
        [topo::Cell::Face(a), topo::Cell::Face(b)] => Some((r.clone(), [a, b])),
        _ => None,
    });
    let (row, faces) = of_faces.expect("the wall is recorded on the top");
    let curved = |f: &&topo::FaceKey| {
        !matches!(both.body.face_surface(**f), Ok(topo::Surface::Plane { .. }))
    };
    let wall = *faces.iter().find(curved).expect("one is the wall");
    let top = faces.into_iter().find(|f| *f != wall).unwrap();
    let rim = rows.iter().find_map(|r| match r.record.cells() {
        [topo::Cell::Edge(e), topo::Cell::Face(f)] if f == top => Some(e),
        _ => None,
    });
    let rim = topo::Cell::Edge(rim.expect("a rim is recorded on the top"));

    let one: ContactRecords = core::iter::once(row).collect();
    let fate = topo::Fate::Divided(topo::Division {
        pieces: vec![topo::Cell::Face(wall)],
        minted: vec![rim],
        removed: Vec::new(),
    });
    let lineage = topo::Lineage::new()
        .with(topo::Cell::Face(wall), fate)
        .unwrap();
    let band = geom_core::Band::linear(tol()).unwrap();
    let region = Some(topo::RegionLane::certified());
    let carried = one
        .carried_through(0, &lineage, &both.body, band, region)
        .expect("the record lands");
    let on_the_rim = carried.rows().iter().filter(|r| r.record.cells()[0] == rim);
    assert_eq!((carried.len(), on_the_rim.count()), (2, 1), "{carried:?}");
}
