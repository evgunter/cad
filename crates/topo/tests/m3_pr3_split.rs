//! M3 PR 3 acceptance: the public `split` op end to end — generic /
//! vertex-grazing / face-coplanar planes on asymmetric solids, the
//! Fig. 14.2 notched block (Above disconnected, coplanar artifacts),
//! the PR 2 carry-forwards (tangent tip + BOB mirror through full
//! split; one-sided tangency classified with its material), ring re-homing through a
//! genus-1 fixture, slicing (`plane_section`), mirror-check pins
//! (section-face normals; heads-join-heads), D9 byte-identical
//! replay, and the interval lane.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use geom_core::test_support::RawEnds as _;
use topo::construction::Construct;

use common::{brick, prism};
use geom_core::Tol;
use geom_core::{Point3, Vec3};
use topo::readback::euler_counts;
use topo::{
    Body, JoinError, SplitError, SplitFinishError, SplitPart, SplitPlane, SplitReduceError,
    Surface, mass_properties, plane_section, split, validate_closed, validate_geometric,
};

/// The split plane y = c, Above = +y.
fn plane_y<T: geom_core::Decide>(c: f64) -> SplitPlane<T> {
    topo::test_support::split_plane(
        Point3::new(T::from_f64(0.0), T::from_f64(c), T::from_f64(0.0)),
        Vec3::new(T::from_f64(0.0), T::from_f64(1.0), T::from_f64(0.0)),
        geom_core::Tol::witness(),
    )
}

/// Fig. 14.2 analogue (PR 2's fixture, restated): flat notch floor ON
/// the plane + V-notch tip ON the plane; Above = three disconnected
/// prisms.
const NOTCHED: &[(f64, f64)] = &[
    (0.0, 0.0),
    (8.0, 0.0),
    (8.0, 2.0),
    (7.0, 1.0),
    (6.0, 1.0),
    (5.0, 2.0),
    (4.0, 1.0),
    (3.0, 2.0),
    (0.0, 2.0),
];

/// The BOB mirror (touching-wedge) fixture.
const MIRRORED: &[(f64, f64)] = &[
    (0.0, 0.0),
    (3.0, 0.0),
    (4.0, 1.0),
    (5.0, 0.0),
    (6.0, 1.0),
    (7.0, 1.0),
    (8.0, 0.0),
    (8.0, 2.0),
    (0.0, 2.0),
];

/// Tier 3 directly at rest (D6, M3 PR 6a): split results carry honest
/// `Intersection` descriptions natively — no upgrade pass exists.
fn assert_tier3_after_upgrade(body: &Body<f64>) {
    assert_eq!(validate_geometric(body, Tol::witness()), Ok(()));
}

fn body_of<T: topo::AtRestPolicy>(part: &SplitPart<T>) -> &Body<T> {
    part.body().expect("side has material")
}

/// The four arena lengths a split side is pinned by.
///
/// Deliberately a projection, not `topo::test_support::ArenaCounts`:
/// the six expectations below are hand-derived for exactly these four,
/// so pinning the other three arenas would be three new claims per
/// site rather than the same claim spelled once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SideCensus {
    shells: usize,
    faces: usize,
    edges: usize,
    vertices: usize,
}

fn census<T: geom_core::Real>(b: &Body<T>) -> SideCensus {
    SideCensus {
        shells: b.shells().count(),
        faces: b.faces().count(),
        edges: b.edges().count(),
        vertices: b.vertices().count(),
    }
}

/// Vertices of `body` at exactly (x, y, z), bitwise.
fn vertices_at(body: &Body<f64>, x: f64, y: f64, z: f64) -> Vec<topo::VertexKey> {
    body.vertex_points()
        .filter(|(_, p)| {
            let p = *p;
            p.x == x && p.y == y && p.z == z
        })
        .map(|(k, _)| k)
        .collect()
}

/// The faces of `body` whose surface is a Plane with bitwise normal
/// `n` and origin `o` — the section-face identification (mirror pin).
fn section_faces_with(body: &Body<f64>, o: Point3<f64>, n: Vec3<f64>) -> Vec<topo::FaceKey> {
    body.faces()
        .filter(|(fk, _)| match body.face_surface(*fk) {
            Ok(Surface::Plane { frame, .. }) => {
                let (origin, normal) = (frame.origin(), frame.axis());
                origin.equals_exactly(o) && normal.equals_exactly(n)
            }
            _ => false,
        })
        .map(|(k, _)| k)
        .collect()
}

/// A geometric genus-1 box: outer 4×2×2, square 1×1 hole through z at
/// (0.5..1.5)², every face on its own outward Newell plane
/// ([`common::holed_block`]), and the construction-final description
/// step (D6) run — the fixture is a split operand, tier-3-grade by
/// construction.
fn holed_box_geometric() -> Body<f64> {
    let mut body = common::holed_block::<f64>(4.0, &[1.0], Tol::witness());
    common::describe_as_intersections(&mut body, Tol::witness());
    body
}

/// (i) Generic plane on an asymmetric pentagon prism: exact result
/// censuses, tier 2 both sides, volume conservation, the section-face
/// orientation mirror pin, and D9 byte-identical replay.
#[test]
fn generic_plane_asymmetric() {
    let profile = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (2.0, 3.0), (0.0, 2.0)];
    let fx = prism::<f64>(&profile, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let plane = plane_y(1.0);
    let result = split(&operand, &plane, Tol::witness()).unwrap();
    let (above, below) = (body_of(&result.above), body_of(&result.below));

    // Tier 1 is validated inside every operator (debug asserts); tier 2
    // at rest, both sides — including the per-shell E–P ledger; tier 3
    // where the geometry qualifies (manifold, coincidence-free within
    // each body), after the prefer-intrinsic description upgrade (the
    // M2 posture: tier 3's TransverseNotIntrinsic check wants
    // Intersection descriptions, which the split's minted chord edges
    // do not carry — documented in the PR writeup).
    assert_eq!(validate_closed(above), Ok(()));
    assert_eq!(validate_closed(below), Ok(()));
    assert_tier3_after_upgrade(above);
    assert_tier3_after_upgrade(below);

    // Census, derived by hand: below = quad prism (V8 E12 F6); above =
    // pentagon prism (V10 E15 F7). One shell each.
    assert_eq!(
        census(below),
        SideCensus {
            shells: 1,
            faces: 6,
            edges: 12,
            vertices: 8
        }
    );
    assert_eq!(
        census(above),
        SideCensus {
            shells: 1,
            faces: 7,
            edges: 15,
            vertices: 10
        }
    );

    // Volume conservation (evaluation-lane check).
    let (va, vb, v0) = (
        mass_properties(
            &topo::test_support::finished("the measured body", (above).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        mass_properties(
            &topo::test_support::finished("the measured body", (below).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        mass_properties(
            &topo::test_support::finished("the measured body", fx.body.clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
    );
    assert!((va + vb - v0).abs() <= 1e-12 * v0);

    // Mirror pin — section-face orientation, derived from
    // enters_material: above section face normal is bitwise −n_SP,
    // below is +n_SP, both at the split-plane origin.
    let o = Point3::new(0.0, 1.0, 0.0);
    assert_eq!(
        section_faces_with(above, o, Vec3::new(0.0, -1.0, 0.0)).len(),
        1
    );
    assert_eq!(
        section_faces_with(below, o, Vec3::new(0.0, 1.0, 0.0)).len(),
        1
    );
    // ... and the wrong signs identify nothing.
    assert!(section_faces_with(above, o, Vec3::new(0.0, 1.0, 0.0)).is_empty());
    assert!(section_faces_with(below, o, Vec3::new(0.0, -1.0, 0.0)).is_empty());

    // Mirror pin — heads join heads / tails join tails (the lmef/lmekr
    // arg-pair outcome): every vertex of the above body lies at
    // y ≥ 1, every vertex of the below body at y ≤ 1 (a mixed-side
    // connecting edge would violate one of these).
    for (b, above_side) in [(above, true), (below, false)] {
        for (_, p) in b.vertex_points() {
            assert!(if above_side { p.y >= 1.0 } else { p.y <= 1.0 });
        }
    }

    // D9: byte-identical replay (Debug dump of the full arenas).
    let again = split(&operand, &plane, Tol::witness()).unwrap();
    assert_eq!(format!("{above:?}"), format!("{:?}", body_of(&again.above)));
    assert_eq!(format!("{below:?}"), format!("{:?}", body_of(&again.below)));
}

/// (ii) Vertex-grazing plane: two profile vertices exactly ON, no
/// proper edge crossings — the section runs through existing vertices.
#[test]
fn vertex_grazing_plane() {
    let profile = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 3.0), (0.0, 2.0)];
    let fx = prism::<f64>(&profile, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let result = split(&operand, &plane_y(2.0), Tol::witness()).unwrap();
    let (above, below) = (body_of(&result.above), body_of(&result.below));
    // Tier 3 qualifies: each body alone is manifold and
    // coincidence-free (the grazed corners coincide only ACROSS the
    // two bodies).
    assert_eq!(validate_closed(above), Ok(()));
    assert_eq!(validate_closed(below), Ok(()));
    assert_tier3_after_upgrade(above);
    assert_tier3_after_upgrade(below);
    // Below = quad prism; above = triangle prism.
    assert_eq!(
        census(below),
        SideCensus {
            shells: 1,
            faces: 6,
            edges: 12,
            vertices: 8
        }
    );
    assert_eq!(
        census(above),
        SideCensus {
            shells: 1,
            faces: 5,
            edges: 9,
            vertices: 6
        }
    );
    // The grazed corners: one vertex per side at each ON position
    // (coincident across bodies — distinct entities in distinct
    // bodies).
    for z in [0.0, 1.0] {
        for x in [0.0, 4.0] {
            assert_eq!(vertices_at(above, x, 2.0, z).len(), 1);
            assert_eq!(vertices_at(below, x, 2.0, z).len(), 1);
        }
    }
    let (va, vb, v0) = (
        mass_properties(
            &topo::test_support::finished("the measured body", (above).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        mass_properties(
            &topo::test_support::finished("the measured body", (below).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        mass_properties(
            &topo::test_support::finished("the measured body", fx.body.clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
    );
    assert!((va + vb - v0).abs() <= 1e-12 * v0);
}

/// (iii) + the Fig. 14.2 story: the notched block at the face-coplanar
/// plane — Above lands as THREE disconnected prisms; Below's coplanar
/// notch floor and section faces merge into one top face; the tangent
/// tip disconnects via distinct vertex copies.
#[test]
fn notched_block_end_to_end() {
    let fx = prism::<f64>(NOTCHED, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let result = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    let (above, below) = (body_of(&result.above), body_of(&result.below));
    assert_eq!(validate_closed(above), Ok(()));
    assert_eq!(validate_closed(below), Ok(()));
    // Tier 3 on the verb's own products — the coplanar row's boundary
    // edges sit between flush y = 1 planes, where a citation the split
    // reassigned must have been restated, not kept (issue 1152).
    assert_tier3_after_upgrade(above);
    assert_tier3_after_upgrade(below);

    // Above: three disconnected prisms, one shell each, one solid each
    // (a solid is one piece of material; touching tips do not join).
    assert_eq!(above.shells().count(), 3);
    assert_eq!(above.solids().count(), 3);
    assert_eq!(below.shells().count(), 1);

    // Tangent-tip carry-forward: the Above side holds TWO distinct
    // coincident vertices at each tip position (one per flanking
    // prism), in different shells. Below ends with maximal faces: its
    // top at y = 1 is one face, the notch floor and the three section
    // faces merged, so no vertex is left at the tip.
    for z in [0.0, 1.0] {
        let above_tips = vertices_at(above, 4.0, 1.0, z);
        assert_eq!(above_tips.len(), 2, "two coincident distinct copies");
        let shell_of = |b: &Body<f64>, v: topo::VertexKey| {
            let he = b.get_vertex(v).unwrap().emanating.unwrap();
            let l = b.get_half_edge(he).unwrap().parent_loop;
            let f = b.get_loop(l).unwrap().face;
            b.get_face(f).unwrap().shell
        };
        assert_ne!(
            shell_of(above, above_tips[0]),
            shell_of(above, above_tips[1]),
            "the copies live in different components"
        );
        assert_eq!(
            vertices_at(below, 4.0, 1.0, z).len(),
            0,
            "no tip vertex below"
        );
    }
    let up_faces = below
        .faces()
        .filter(|(fk, _)| match below.face_surface(*fk) {
            Ok(Surface::Plane { frame, .. }) => {
                let normal = frame.axis();
                normal.x == 0.0 && normal.y == 1.0 && normal.z == 0.0
            }
            _ => false,
        })
        .count();
    assert_eq!(up_faces, 1, "the floor and the sections are one top face");
    assert_eq!(
        (
            below.faces().count(),
            below.edges().count(),
            below.vertices().count()
        ),
        (6, 12, 8),
        "below is the box a plane just under the tip gives"
    );

    // Volume conservation.
    let (va, vb, v0) = (
        mass_properties(
            &topo::test_support::finished("the measured body", (above).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        mass_properties(
            &topo::test_support::finished("the measured body", (below).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        mass_properties(
            &topo::test_support::finished("the measured body", fx.body.clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
    );
    assert!((va + vb - v0).abs() <= 1e-12 * v0);
}

/// The pseudomanifold door at rest (tiers 1–3, then the tier-3′
/// census) over `body`, against `records`.
fn pseudomanifold_door(
    body: &Body<f64>,
    records: &topo::ContactRecords,
) -> Result<(), Vec<topo::ValidationError>> {
    topo::validate_pseudomanifold(body, records, Tol::witness())
}

/// `part`'s own records.
fn records_of(part: &SplitPart<f64>) -> topo::ContactRecords {
    part.body().expect("side has material").records().clone()
}

/// **A pinch half passes the pseudomanifold door over its own records**
/// (D1 tier 3′: an op's copies of one vertex share its point). Above's
/// two tip copies at each end of the tip line are distinct vertices on
/// ONE point, so the census clears the vertex pairs as structural
/// sharing; the collinear tip edges between them read the half's
/// edge–edge record, the census inferring none from shared bounds.
#[test]
fn notched_block_halves_pass_the_pseudomanifold_door_over_their_records() {
    let fx = prism::<f64>(NOTCHED, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let result = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    let (above, below) = (body_of(&result.above), body_of(&result.below));
    for z in [0.0, 1.0] {
        let tips = vertices_at(above, 4.0, 1.0, z);
        assert_eq!(tips.len(), 2, "two copies at the tip, z = {z}");
        assert_eq!(
            above.get_vertex(tips[0]).unwrap().point,
            above.get_vertex(tips[1]).unwrap().point,
            "the copies share the cut vertex's point, z = {z}"
        );
    }
    assert_eq!(
        pseudomanifold_door(above, &records_of(&result.above)),
        Ok(()),
        "above (the pinch half)"
    );
    assert_eq!(
        pseudomanifold_door(below, &records_of(&result.below)),
        Ok(()),
        "below"
    );
}

/// **The pinch half's tip line is owed its record, its ends shared.**
/// The notched block's half above, its tip copies on one point key at
/// each end, with its one edge–edge record withheld (its vertex rows
/// kept): the overlap between the two shared keys refuses unrecorded,
/// naming the record's two edges, and nothing else does, as the census
/// infers no record from shared bounds.
#[test]
fn a_pinch_halfs_tip_line_without_its_record_refuses_unrecorded() {
    let fx = prism::<f64>(NOTCHED, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let result = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    let above = body_of(&result.above);
    let records = records_of(&result.above);
    let [(a, b)] = records.edge_edge().collect::<Vec<_>>()[..] else {
        panic!("the half holds one edge–edge record: {records:?}");
    };
    let withheld: topo::ContactRecords = records
        .rows()
        .iter()
        .filter(|c| !matches!(c.record.kind(), topo::ContactKind::EdgeEdge(..)))
        .cloned()
        .collect();
    let errors = pseudomanifold_door(above, &withheld).expect_err("the tip line is owed its row");
    assert!(
        matches!(
            errors[..],
            [topo::ValidationError::UnrecordedContact {
                contact: topo::CensusContact::EdgeEdgeOverlap { a: x, b: y },
                ..
            }] if [x, y] == [a, b] || [x, y] == [b, a]
        ),
        "the tip line refuses unrecorded, naming the record's edges: {errors:?}"
    );
}

/// **The split records its pinch, and nothing where it only cuts**
/// (D10; INTENT stage 4 spec §11 row 6). The notch's tip lies ON
/// `y = 1` with both its neighbours above, so the two wedges above
/// touch along it: one `OnCarrier` row per tip vertex, the operand's
/// vertex on the tool, at the Zero margin its side verdict read, and one
/// of the tip line between them, the operand edge whose two copies the
/// pinch side holds, which that side's one edge–edge record cites. The
/// floor's vertices are ON too and leave one run each, so they record
/// nothing; a block cut through its middle records nothing at all.
#[test]
fn a_split_records_its_pinch_and_nothing_where_it_only_cuts() {
    let fx = prism::<f64>(NOTCHED, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let result = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    let tips: Vec<topo::VertexKey> = [0.0, 1.0]
        .into_iter()
        .flat_map(|z| vertices_at(&fx.body, 4.0, 1.0, z))
        .collect();
    assert_eq!(tips.len(), 2, "the operand's tip vertices");
    assert_eq!(
        result.coincidences.len(),
        3,
        "one row per tip vertex and one of the tip line: {:?}",
        result.coincidences
    );
    let mut line = None;
    for (k, row) in result.coincidences.iter().enumerate() {
        assert_eq!(
            (row.relation, row.site, row.cells[1]),
            (
                topo::Relation::OnCarrier,
                topo::DecisionSite::SplitOn,
                topo::RowCell::Tool
            )
        );
        match row.cells[0] {
            topo::RowCell::Input {
                input: topo::Operand::A,
                cell: topo::Cell::Vertex(v),
            } => assert!(tips.contains(&v), "{v:?} is a tip vertex of the operand"),
            topo::RowCell::Input {
                input: topo::Operand::A,
                cell: topo::Cell::Edge(e),
            } => {
                let (from, to) = fx.body.edge_vertices(e).unwrap();
                assert!(
                    tips.contains(&from) && tips.contains(&to),
                    "{e:?} is the tip line between the tip vertices"
                );
                line = Some(k);
            }
            _ => panic!("a pinch row is an operand vertex or edge: {row:?}"),
        }
        assert_eq!(
            row.margin.kind(),
            geom_core::MarginKind::Value,
            "the side verdict's own margin"
        );
    }
    let line = line.expect("the tip line's row");
    let SplitPart::Body(above) = &result.above else {
        panic!("the pinch side holds material");
    };
    let records: Vec<_> = topo::FinishedBody::records(above).rows().to_vec();
    assert!(
        matches!(records.as_slice(), [r] if matches!(r.kind(), topo::ContactKind::EdgeEdge(..))
            && r.cites.iter().eq([topo::Backing::Decided(u32::try_from(line).unwrap())])),
        "the pinch side's one edge–edge record cites the tip line's row: {records:?}"
    );
    // A plane that misses the tip by a tenth of ε reads it ON all the
    // same (D1 tier 3′ (i): a value coincidence however small), and the
    // pinch it makes is recorded just as one at the tip is.
    let near = split(
        &operand,
        &plane_y(1.0 + Tol::witness().eps() / 10.0),
        Tol::witness(),
    )
    .unwrap();
    assert_eq!(
        near.coincidences.len(),
        3,
        "the near pinch is recorded too: {:?}",
        near.coincidences
    );
    let block = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), Tol::witness());
    let operand = topo::test_support::finished("the block", block, Tol::witness());
    let cut = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    assert!(
        cut.coincidences.is_empty(),
        "a transversal cut is no pinch: {:?}",
        cut.coincidences
    );
}

/// **A plane within ε of a pinch cuts as one through it does**, at every
/// offset inside ε and from either side: the vertices it misses read ON,
/// the halves come out valid with the pinch recorded, and each section
/// face's chart lies in the plane. The family is the four pinch
/// presentations — the pinch above or below the cut (`NOTCHED` and
/// `MIRRORED`, each under `±n`) — at offsets from an eighth of ε to
/// just under it.
///
/// A section face is charted by its loop's first chord, which can run
/// from a crossing minted on the plane to a corner `δ` off it; a chart
/// axis read off that chord unprojected leans `δ` per unit length out of
/// the plane, and the image of an edge `L` along it misses its carrier
/// by `L·δ`, so this fixture's 8-long section refused as soon as `8δ`
/// passed ε. In the `y = c` plane the in-plane axis has no `y` part at
/// all, which is what the chart check pins.
#[test]
fn a_plane_within_eps_of_a_pinch_cuts_it_and_records_the_pinch() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for (label, profile) in [("NOTCHED", NOTCHED), ("MIRRORED", MIRRORED)] {
        let fx = prism::<f64>(profile, 1.0, tol);
        let operand = topo::test_support::finished("the fixture", fx.body.clone(), tol);
        let v0 = mass_properties(
            &topo::test_support::finished("the measured body", fx.body.clone(), tol),
            tol,
            topo::test_support::pinned_resolution(tol),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume;
        for up in [1.0, -1.0] {
            let n = Vec3::new(0.0, up, 0.0);
            for k in [0.13, 0.5, 0.9, 0.99, -0.13, -0.5, -0.9, -0.99] {
                let at = format!("{label}, n = {up:+}y, δ = {k}ε");
                let o = Point3::new(0.0, 1.0 + k * eps, 0.0);
                let plane = topo::test_support::split_plane(o, n, tol);
                let r = split(&operand, &plane, tol).unwrap_or_else(|e| {
                    panic!(
                        "{at}: {e_at}",
                        e_at = e.render(geom_brep::recourse::Reading::Build)
                    )
                });
                assert_eq!(
                    r.coincidences.len(),
                    3,
                    "{at}: the pinch is recorded, its two tip vertices and the line"
                );
                let mut volume = 0.0;
                let mut sections = 0;
                for part in [&r.above, &r.below] {
                    let body = body_of(part);
                    assert_eq!(validate_closed(body), Ok(()), "{at}");
                    assert_eq!(validate_geometric(body, tol), Ok(()), "{at}");
                    volume += mass_properties(
                        &topo::test_support::finished("the measured body", (body).clone(), tol),
                        tol,
                        topo::test_support::pinned_resolution(tol),
                    )
                    .unwrap()
                    .met()
                    .expect("the pinned resolution is met")
                    .volume;
                    for face in [n, -n]
                        .into_iter()
                        .flat_map(|m| section_faces_with(body, o, m))
                    {
                        let surface = body.get_face(face).unwrap().surface;
                        let Ok(Surface::Plane { frame, .. }) = body.get_surface(surface) else {
                            panic!("{at}: a section face is a plane")
                        };
                        let u_ref = frame.u_ref();
                        assert_eq!(u_ref.y, 0.0, "{at}: the section chart's u axis {u_ref:?}");
                        sections += 1;
                    }
                }
                assert!(sections > 0, "{at}: the halves carry section faces");
                // A half's top merges the floor at y = 1 with the
                // sections at y = 1 + δ into one face on one of the two
                // planes, so the halves may hold `δ` times the 8 × 1 top
                // more or less.
                assert!(
                    (volume - v0).abs() <= 1e-12 * v0 + 8.0 * k.abs() * eps,
                    "{at}: the halves hold the operand's volume ({volume} vs {v0})"
                );
            }
        }
    }
}

/// **A vertex beyond ε of the split plane but inside the band refuses as
/// undecided**, naming its margin: the refusal says the question is
/// open and why, never that the vertex lies within tolerance. The
/// `NOTCHED` tip line and floor sit at `y = 1`; the plane misses them by
/// `|δ|` from just past ε to just short of the band's edge, on either
/// side.
#[test]
fn a_vertex_in_the_band_of_the_split_plane_refuses_as_undecided() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let (eps, k_eps) = (band.zero(), band.escalate());
    let fx = prism::<f64>(NOTCHED, 1.0, tol);
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), tol);
    for k in [1.01, 2.0, 5.0, 9.9, -1.01, -2.0, -5.0, -9.9] {
        let delta = k * eps;
        let err = split(&operand, &plane_y(1.0 + delta), tol).unwrap_err();
        let SplitError::Reduce(SplitReduceError::SliverVertex { vertex, diag }) = &err else {
            panic!("δ = {k}ε: {err:?}")
        };
        let p = fx
            .body
            .vertex_points()
            .find(|(v, _)| v == vertex)
            .unwrap()
            .1;
        assert_eq!(p.y, 1.0, "δ = {k}ε: the vertex named sits on y = 1");
        let margin = diag
            .margin
            .diagnostic_f64_for_error_text()
            .value()
            .expect("a point margin");
        assert!(
            eps < margin.abs() && margin.abs() < k_eps,
            "δ = {k}ε: margin {margin:e} lies beyond ε, inside the band"
        );
        assert!(
            (margin + delta).abs() <= 4.0 * f64::EPSILON,
            "δ = {k}ε: the margin is the vertex's offset from the plane ({margin:e})"
        );
        assert_eq!(
            err.render(geom_brep::recourse::Reading::Build),
            format!(
                "whether a vertex lies on the split plane is undecided: margin {margin:e} lies \
                 inside the ambiguity band ({eps:e}, {k_eps:e}). Recourse: {}",
                geom_core::SPLIT_PLANE_RECOURSE
            ),
            "δ = {k}ε"
        );
    }
}

/// **Moving one copy parts it from its twin**: offsetting the middle
/// wedge's tip-side flank inward moves that wedge's tip copies through
/// the door that mints a fresh point for every moved vertex, so the
/// twins no longer share a point, the wedges no longer touch, and the
/// half still passes with no records.
#[test]
fn moving_one_tip_copy_parts_it_from_its_twin() {
    let fx = prism::<f64>(NOTCHED, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let result = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    let mut above = body_of(&result.above).clone();
    let tip_points: Vec<topo::PointKey> = [0.0, 1.0]
        .map(|z| {
            above
                .get_vertex(vertices_at(&above, 4.0, 1.0, z)[0])
                .unwrap()
                .point
        })
        .to_vec();
    // The middle wedge's flank from (4, 1) to (5, 2): outward normal
    // (-1, 1)/√2, its plane through the tip.
    offset_one_plane(
        &mut above,
        |o, n| n.x < 0.0 && n.y > 0.0 && n.dot(Point3::new(4.0, 1.0, 0.0) - o).abs() < 1e-12,
        -0.1,
    );
    for (z, point) in [0.0, 1.0].into_iter().zip(tip_points) {
        let stayed = vertices_at(&above, 4.0, 1.0, z);
        assert_eq!(stayed.len(), 1, "one copy stays at the tip, z = {z}");
        assert_eq!(
            above.get_vertex(stayed[0]).unwrap().point,
            point,
            "the copy the offset does not move keeps the original point, z = {z}"
        );
    }
    let points: std::collections::BTreeSet<_> = above.vertices().map(|(_, v)| v.point).collect();
    assert_eq!(
        points.len(),
        above.vertices().count(),
        "no two vertices share a point once the copies part"
    );
    assert_eq!(
        pseudomanifold_door(&above, &topo::ContactRecords::default()),
        Ok(())
    );
}

/// One-sided pure tangency: a wedge touching the plane along its apex
/// edge only, from above, from below and leaning, in both plane
/// orientations.
/// The apex is a convex edge whose material is all on one side, so the
/// whole wedge lands there, the other side is `Empty`, the apex stays
/// an ordinary edge, and the section has no polygon.
#[test]
fn one_sided_tangency_classifies_with_its_material() {
    let from_above = [(3.0, 4.0), (6.0, 1.0), (9.0, 4.0)];
    let from_below = [(3.0, -2.0), (9.0, -2.0), (6.0, 1.0)];
    // Its flanking faces' outward normals point one up and one down.
    let leaning = [(6.0, 1.0), (8.0, 4.0), (7.0, 4.0)];
    for (label, profile, material_above) in [
        ("from above", &from_above, true),
        ("from below", &from_below, false),
        ("leaning, from above", &leaning, true),
    ] {
        let fx = prism::<f64>(profile, 1.0, Tol::witness());
        let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
        let v0 = mass_properties(
            &topo::test_support::finished("the measured body", fx.body.clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume;
        for s in [1.0, -1.0] {
            let plane = topo::test_support::split_plane(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, s, 0.0),
                Tol::witness(),
            );
            let r = split(&operand, &plane, Tol::witness()).unwrap();
            let (full, empty) = if material_above == (s > 0.0) {
                (&r.above, &r.below)
            } else {
                (&r.below, &r.above)
            };
            assert!(matches!(empty, SplitPart::Empty), "{label}, s = {s}");
            let body = body_of(full);
            assert_eq!(validate_closed(body), Ok(()), "{label}, s = {s}");
            assert_eq!(census(body), census(&fx.body), "{label}, s = {s}");
            let v = mass_properties(
                &topo::test_support::finished("the measured body", (body).clone(), Tol::witness()),
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness()),
            )
            .unwrap()
            .met()
            .expect("the pinned resolution is met")
            .volume;
            assert!(
                (v - v0).abs() <= 1e-12 * v0,
                "{label}, s = {s}: {v} vs {v0}"
            );
            let section = plane_section(&operand, &plane, Tol::witness()).unwrap();
            assert!(section.regions.is_empty(), "{label}, s = {s}");
        }
    }
}

/// The BOB mirror (PR 2 carry-forward 1b): full split of the
/// touching-wedge fixture succeeds in both orientations — the pinch
/// below the normal gets its below-vertex copies from the reduction's
/// tree of corners (`splitting::insert`). This test pins the two
/// presentations whose pinch lies below the normal — (MIRRORED, +n) and
/// (NOTCHED, −n) — with the equal-volume oracle and the piece-assignment
/// check (pinched pieces land on the correct SIDE for this call's
/// normal).
#[test]
fn bob_mirror_pinch_refuses_typed() {
    // MIRRORED under +n: pinched floor pieces are BELOW.
    let fx = prism::<f64>(MIRRORED, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let r = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    let (slab, pieces) = (body_of(&r.above), body_of(&r.below));
    assert_eq!(validate_closed(slab), Ok(()));
    assert_eq!(validate_closed(pieces), Ok(()));
    assert_eq!(pieces.shells().count(), 3, "three pinched floor pieces");
    assert_eq!(slab.shells().count(), 1);
    // Distinct coincident tip copies on the pieces side; none on the
    // slab side, whose top at y = 1 is one maximal face.
    for z in [0.0, 1.0] {
        assert_eq!(vertices_at(pieces, 4.0, 1.0, z).len(), 2);
        assert_eq!(vertices_at(slab, 4.0, 1.0, z).len(), 0);
    }
    let v0 = mass_properties(
        &topo::test_support::finished("the measured body", fx.body.clone(), Tol::witness()),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap()
    .met()
    .expect("the pinned resolution is met")
    .volume;
    let (vs, vp) = (
        mass_properties(
            &topo::test_support::finished("the measured body", (slab).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        mass_properties(
            &topo::test_support::finished("the measured body", (pieces).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
    );
    assert!((vs + vp - v0).abs() <= 1e-12 * v0, "{vs} + {vp} vs {v0}");

    // NOTCHED under −n: pinched prisms are BELOW the flipped normal.
    let fx = prism::<f64>(NOTCHED, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let flipped = topo::test_support::split_plane(
        Point3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        geom_core::Tol::witness(),
    );
    let r = split(&operand, &flipped, Tol::witness()).unwrap();
    // Below the flipped normal = the y > 1 pinched prisms.
    let (pieces, slab) = (body_of(&r.below), body_of(&r.above));
    assert_eq!(validate_closed(pieces), Ok(()));
    assert_eq!(validate_closed(slab), Ok(()));
    assert_eq!(pieces.shells().count(), 3);
    assert_eq!(slab.shells().count(), 1);
    let v0 = mass_properties(
        &topo::test_support::finished("the measured body", fx.body.clone(), Tol::witness()),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap()
    .met()
    .expect("the pinned resolution is met")
    .volume;
    let (vs, vp) = (
        mass_properties(
            &topo::test_support::finished("the measured body", (slab).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        mass_properties(
            &topo::test_support::finished("the measured body", (pieces).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
    );
    assert!((vs + vp - v0).abs() <= 1e-12 * v0, "{vs} + {vp} vs {v0}");
}

/// Slicing (§14.9): `plane_section` returns the section polygons
/// without building bodies — the notched block yields THREE polygons
/// with in-plane (u, v) coordinates; a missing plane yields the empty
/// typed success; the operand is untouched.
#[test]
fn plane_section_slicing() {
    let fx = prism::<f64>(NOTCHED, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let before = format!("{:?}", fx.body);
    let section = plane_section(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    assert_eq!(format!("{:?}", fx.body), before, "operand untouched");
    assert_eq!(section.regions.len(), 3);
    assert!(section.regions.iter().all(|r| r.holes.is_empty()));
    let (u, v) = (section.u_ref.unwrap(), section.v_ref.unwrap());
    // The frame is in-plane and orthonormal (exact for these axes).
    assert_eq!(u.dot(section.plane.normal.get()), 0.0);
    assert_eq!(v.dot(section.plane.normal.get()), 0.0);
    for poly in section.regions.iter().map(|r| &r.outline) {
        assert_eq!(poly.points().len(), poly.uv().len());
        assert!(poly.points().len() >= 4);
        for (p, q) in poly.points().iter().zip(poly.uv()) {
            // Every corner lies ON the plane, and uv reproduces it.
            assert_eq!(p.y, 1.0);
            let back = section.plane.origin + u * q.x + v * q.y;
            assert_eq!((back.x, back.y, back.z), (p.x, p.y, p.z));
        }
    }
    // Total section area = the y = 1 material cross-section: the
    // notched block's slice is x ∈ [0,4] ∪ [4,6] ∪ [7,8], z ∈ [0,1].
    // Outlines wind counter-clockwise, so the signed areas sum to it.
    let mut total = 0.0;
    for poly in section.regions.iter().map(|r| &r.outline) {
        let mut twice = 0.0;
        for i in 0..poly.uv().len() {
            let a = poly.uv()[i];
            let b = poly.uv()[(i + 1) % poly.uv().len()];
            twice += a.x * b.y - b.x * a.y;
        }
        total += twice / 2.0;
    }
    assert!((total - 7.0).abs() < 1e-12);

    // A plane that misses the body: zero regions, typed success.
    let empty = plane_section(&operand, &plane_y(9.0), Tol::witness()).unwrap();
    assert!(empty.regions.is_empty());
    assert!(empty.u_ref.is_none());
}

/// Ring re-homing through the join (`laringmv`, the lkemr
/// ring-placement mirror site): a genus-1 box (through-hole along z)
/// split beside the hole — the top and bottom faces carry rings and
/// are divided by the join, and each ring must land in the piece that
/// geometrically contains it (decided by the trilean point-in-loop).
#[test]
fn ring_rehoming_genus_one() {
    let body = holed_box_geometric();
    let body = topo::test_support::finished("the body", body, Tol::witness());
    assert_eq!(validate_closed(&body), Ok(()));
    // Split at x = 3: the hole (x ∈ [0.5, 1.5]) is entirely below.
    let plane = topo::test_support::split_plane(
        Point3::new(3.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        geom_core::Tol::witness(),
    );
    let result = split(&body, &plane, Tol::witness()).unwrap();
    let (above, below) = (body_of(&result.above), body_of(&result.below));
    assert_eq!(validate_closed(above), Ok(()));
    assert_eq!(validate_closed(below), Ok(()));
    assert_tier3_after_upgrade(above);
    assert_tier3_after_upgrade(below);
    // The hole went below: genus bookkeeping via census. Below: the
    // holed slab [0,3] — V16 E24 F10 (8 outer + hole rim ×2 … as the
    // holed box, x-cut): outer box 8 + 8 hole verts = 16; above: plain
    // slab V8 E12 F6.
    assert_eq!(
        census(above),
        SideCensus {
            shells: 1,
            faces: 6,
            edges: 12,
            vertices: 8
        }
    );
    assert_eq!(census(below).shells, 1);
    assert_eq!(census(below).vertices, 16);
    // Rings: below's top/bottom faces keep exactly one ring each;
    // above has none.
    let rings = |b: &Body<f64>| euler_counts(b).r;
    assert_eq!(rings(below), 2);
    assert_eq!(rings(above), 0);
    // Volume: 4×2×2 box minus 1×1×2 hole = 14; above slab 1×2×2 = 4.
    let (va, vb) = (
        mass_properties(
            &topo::test_support::finished("the measured body", (above).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
        mass_properties(
            &topo::test_support::finished("the measured body", (below).clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume,
    );
    assert!((va - 4.0).abs() < 1e-12, "above {va}");
    assert!((vb - 10.0).abs() < 1e-12, "below {vb}");
}

/// The trilean point-in-loop predicate itself (the F8 containment
/// seed): In / Out / OnBoundary on a real face loop, plus the
/// escalation posture on the interval lane is covered by the interval
/// acceptance below.
#[test]
fn point_in_loop_trilean() {
    use topo::{LoopContainment, point_in_loop};
    let fx = prism::<f64>(
        &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)],
        1.0,
        Tol::witness(),
    );
    let body = &fx.body;
    let top = body.get_face(fx.top_face).unwrap();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let n = geom::Frame::new(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let q = |x: f64, y: f64| Point3::new(x, y, 1.0);
    assert_eq!(
        point_in_loop(body, top.outer, n, q(1.0, 1.0), band).unwrap(),
        LoopContainment::In
    );
    assert_eq!(
        point_in_loop(body, top.outer, n, q(5.0, 5.0), band).unwrap(),
        LoopContainment::Out
    );
    assert_eq!(
        point_in_loop(body, top.outer, n, q(2.0, 1.0), band).unwrap(),
        LoopContainment::OnBoundary
    );
    assert_eq!(
        point_in_loop(body, top.outer, n, q(0.0, 0.0), band).unwrap(),
        LoopContainment::OnBoundary
    );
}

/// The interval lane: the acceptance fixtures replayed at `Interval` —
/// declared/structural coincidences decide exactly (dyadic fixture
/// coordinates ⇒ singleton enclosures), the splits land with the same
/// structure as the f64 lane, and the degenerate refusals hold.
#[test]
fn interval_lane_acceptance() {
    use geom_core::Interval;
    // Generic asymmetric split.
    let profile = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (2.0, 3.0), (0.0, 2.0)];
    let fx = prism::<Interval>(&profile, 1.0, geom_core::Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let r = split(&operand, &plane_y::<Interval>(1.0), Tol::witness()).unwrap();
    let (above, below) = (body_of(&r.above), body_of(&r.below));
    assert_eq!(validate_closed(above), Ok(()));
    assert_eq!(validate_closed(below), Ok(()));
    assert_eq!(
        census(below),
        SideCensus {
            shells: 1,
            faces: 6,
            edges: 12,
            vertices: 8
        }
    );
    assert_eq!(
        census(above),
        SideCensus {
            shells: 1,
            faces: 7,
            edges: 15,
            vertices: 10
        }
    );

    // The notched block: three disconnected Above prisms, as at f64.
    let fx = prism::<Interval>(NOTCHED, 1.0, geom_core::Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let r = split(&operand, &plane_y::<Interval>(1.0), Tol::witness()).unwrap();
    assert_eq!(body_of(&r.above).shells().count(), 3);
    assert_eq!(body_of(&r.below).shells().count(), 1);

    // Slicing: three regions, corners on the plane (containment).
    let s = plane_section(&operand, &plane_y::<Interval>(1.0), Tol::witness()).unwrap();
    assert_eq!(s.regions.len(), 3);

    // One-sided tangency classifies with its material on this lane too.
    let fx = prism::<Interval>(
        &[(3.0, 4.0), (6.0, 1.0), (9.0, 4.0)],
        1.0,
        geom_core::Tol::witness(),
    );
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let r = split(&operand, &plane_y::<Interval>(1.0), Tol::witness()).unwrap();
    assert!(matches!(r.below, SplitPart::Empty));
    assert_eq!(census(body_of(&r.above)), census(&fx.body));
}

/// ∅ sides are typed variants: a plane missing the body entirely, and
/// a plane touching a face without cutting.
#[test]
fn empty_sides_are_typed() {
    let fx = brick::<f64>((0.0, 2.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
    let fx = topo::test_support::finished("the fx", fx, Tol::witness());
    // Plane far above: everything Below.
    let r = split(&fx, &plane_y(5.0), Tol::witness()).unwrap();
    assert!(matches!(r.above, SplitPart::Empty));
    let below = body_of(&r.below);
    assert_eq!(validate_closed(below), Ok(()));
    assert_eq!(census(below), census(&fx));
    // Plane coplanar with the top face: ON contact, no cut — still a
    // typed Empty above.
    let r = split(&fx, &plane_y(1.0), Tol::witness()).unwrap();
    assert!(matches!(r.above, SplitPart::Empty));
    assert_eq!(validate_closed(body_of(&r.below)), Ok(()));
}

/// **No arm of [`SplitError`] names a stage or the door.**
///
/// The layer that raised the split names it once — the recipe layer's
/// "the split op refused:" — so a stage prefix here (`split_reduce:`,
/// `split join:`) would say "split" twice on the feature tree's line,
/// and reads as developer detail to the person holding the mouse. A
/// forwarded refusal (the band's, here) renders its own sentence and
/// nothing in front of it.
#[test]
fn no_split_refusal_names_a_stage() {
    let band = geom_core::BandError::Empty {
        zero: 1.0,
        escalate: 0.5,
    };
    let cases = [
        SplitError::Reduce(topo::splitting::SplitReduceError::Band(band)),
        SplitError::Join(JoinError::Band(band)),
        SplitError::Finish(SplitFinishError::Band(band)),
    ];
    for e in cases {
        let msg = e.render(geom_brep::recourse::Reading::Build);
        assert_eq!(
            msg,
            band.to_string(),
            "a forwarded refusal renders its own sentence and no stage: {msg}"
        );
        assert!(!msg.contains('{'), "Debug guts leaked: {msg}");
    }
}

/// `body`'s tier-2 findings, where no split door takes it: every
/// scalar's finish refuses it (tier 2 is the first act of tier 3, and the
/// whole of a dual's finish).
fn refused_at_the_door<T: geom_core::Decide + topo::AtRestPolicy>(
    what: &str,
    body: &Body<T>,
    _plane: &SplitPlane<T>,
) -> Vec<topo::ValidationError> {
    let errors = match topo::finish(topo::Built::of(body.clone()), Tol::witness()) {
        Err(errors) => errors.into_findings(),
        Ok(_) => panic!("{what}: the finish took a body tier 2 refuses"),
    };
    assert_eq!(
        Err(errors.clone()),
        validate_closed(body),
        "{what}: the refusal carries tier 2's verdict"
    );
    errors
}

/// The `mvfs` seed with its face on the plane z = 0: tier-1 sound, but
/// its empty loop is tier-2 scaffolding.
fn seed<T: geom_core::Decide + topo::AtRestPolicy>() -> (Body<T>, topo::LoopKey) {
    let mut body = Body::<T>::new();
    let seed = body
        .mvfs(Point3::origin(), geom_brep::FaceSense::ALONG)
        .unwrap();
    body.set_face_surface(
        seed.face,
        topo::construction::FaceSurface::New {
            surface: Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    assert_eq!(topo::validate(&body), Ok(()), "tier 1 accepts the seed");
    (body, seed.r#loop)
}

/// **No scaffolded operand reaches the split.** An `mvfs` seed is
/// tier-1 sound and would pass the carrier gate (no edge, a plane
/// face), but its empty loop is tier-2 scaffolding, and the split
/// serves finished bodies only.
#[test]
fn a_seed_operand_refuses_at_the_door() {
    let (body, loop_) = seed::<f64>();
    assert_eq!(
        refused_at_the_door("the seed", &body, &plane_y(1.0)),
        vec![topo::ValidationError::ScaffoldingEmptyLoop { loop_ }],
    );
    let (body, loop_) = seed::<geom_core::Dual64>();
    assert_eq!(
        refused_at_the_door("the seed at a dual", &body, &plane_y(1.0)),
        vec![topo::ValidationError::ScaffoldingEmptyLoop { loop_ }],
    );
}

/// The unit brick with a strut from its top corner `(0, 0, 1)` into the
/// top face, ending at `(0.2, 0.2, 1)`: tier-1 sound, every edge a
/// certified line, the tip a valence-1 vertex.
fn strutted_brick<T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy>() -> Body<T> {
    let tol = Tol::witness();
    let mut body: Body<T> = common::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let at = |v: topo::VertexKey| {
        let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        (p.x.lo(), p.y.lo(), p.z.lo())
    };
    let on_top = |he: topo::HalfEdgeKey| at(body.get_half_edge(he).unwrap().start).2 == 1.0;
    let he = body
        .half_edges()
        .find(|&(_, h)| at(h.start) == (0.0, 0.0, 1.0) && on_top(h.next) && on_top(h.prev))
        .map(|(k, _)| k)
        .expect("the top face's half-edge leaving the corner");
    body.mev_line(
        topo::construction::MevSite::Fan { he1: he, he2: he },
        Point3::new(0.2, 0.2, 1.0).map(T::from_f64),
        tol,
    )
    .unwrap();
    assert_eq!(topo::validate(&body), Ok(()), "tier 1 accepts the strut");
    body
}

/// **— nor a strut-bearing one**, the brick cut across its strut.
#[test]
fn a_strut_bearing_operand_refuses_at_the_door() {
    for errors in [
        refused_at_the_door(
            "the strutted brick",
            &strutted_brick::<f64>(),
            &plane_y(0.5),
        ),
        refused_at_the_door(
            "the strutted brick at a dual",
            &strutted_brick::<geom_core::Dual64>(),
            &plane_y(0.5),
        ),
    ] {
        assert!(
            matches!(
                errors.as_slice(),
                [topo::ValidationError::ScaffoldingStrutVertex { .. }]
            ),
            "the strut tip is the one finding: {errors:?}"
        );
    }
}

/// **A dual's finish refuses the strut**: tier 2 is the whole of it, so
/// no split door is handed the strut tip.
#[test]
fn a_strut_bearing_body_does_not_finish_at_a_dual() {
    let errors = topo::finish(
        topo::Built::of(strutted_brick::<geom_core::Dual64>()),
        Tol::witness(),
    )
    .map(|_| ())
    .expect_err("a strut is tier 2's scaffolding");
    assert!(
        matches!(
            &errors[..],
            [topo::ValidationError::ScaffoldingStrutVertex { .. }]
        ),
        "the strut tip is the one finding: {errors:?}"
    );
}

/// `above` with every chart offset by zero save the one plane `pick`
/// names, offset by `distance` (`offset_planes_together`).
fn offset_one_plane(
    above: &mut Body<f64>,
    pick: impl Fn(Point3<f64>, Vec3<f64>) -> bool,
    distance: f64,
) {
    let mut by_surface: std::collections::BTreeMap<_, Vec<topo::FaceKey>> = Default::default();
    for (k, f) in above.faces() {
        by_surface.entry(f.surface).or_default().push(k);
    }
    let moves: Vec<topo::ChartMove<f64>> = by_surface
        .into_values()
        .map(|faces| {
            let hit = match above.face_surface(faces[0]) {
                Ok(Surface::Plane { frame, .. }) => {
                    let (origin, normal) = (frame.origin(), frame.axis());
                    pick(origin, normal)
                }
                _ => false,
            };
            topo::ChartMove {
                faces,
                distance: if hit { distance } else { 0.0 },
            }
        })
        .collect();
    assert_eq!(moves.iter().filter(|m| m.distance != 0.0).count(), 1);
    topo::offset_planes_together(
        above,
        &moves,
        geom_core::Band::linear(Tol::witness()).unwrap(),
        Tol::witness(),
    )
    .expect("the offset runs");
}

/// **An offset that moves neither tip copy keeps them on one point.**
/// Offsetting the x = 0 end face, far from the pinch, leaves both tip
/// copies where they were: a vertex the offset does not move keeps its
/// point, so the half still passes the pseudomanifold door over the
/// records the split gave it, carried onto the offset clone, whose
/// keys the offset keeps.
#[test]
fn an_offset_that_moves_neither_tip_copy_keeps_them_on_one_point() {
    let fx = prism::<f64>(NOTCHED, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let result = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    let mut above = body_of(&result.above).clone();
    let records = records_of(&result.above);
    assert_eq!(
        pseudomanifold_door(&above, &records),
        Ok(()),
        "before the offset"
    );
    offset_one_plane(&mut above, |o, n| n.x < -0.5 && o.x == 0.0, 0.1);
    for z in [0.0, 1.0] {
        let tips = vertices_at(&above, 4.0, 1.0, z);
        assert_eq!(tips.len(), 2, "both copies stay at the tip, z = {z}");
        assert_eq!(
            above.get_vertex(tips[0]).unwrap().point,
            above.get_vertex(tips[1]).unwrap().point,
            "the unmoved copies still share a point, z = {z}"
        );
    }
    assert_eq!(
        pseudomanifold_door(&above, &records),
        Ok(()),
        "after the offset"
    );
}

/// **An offset that moves both tip copies together keeps them
/// touching.** Offsetting the z = 0 cap moves both copies at z = 0:
/// the copies on one point are solved once, over both prongs' planes,
/// and land on one new point. Solved per copy, each from its own
/// prong's planes, they land one ulp apart in x on two points.
#[test]
fn an_offset_that_moves_both_tip_copies_together_keeps_them_touching() {
    let fx = prism::<f64>(NOTCHED, 1.0, Tol::witness());
    let operand = topo::test_support::finished("the fixture", fx.body.clone(), Tol::witness());
    let result = split(&operand, &plane_y(1.0), Tol::witness()).unwrap();
    let mut above = body_of(&result.above).clone();
    let records = records_of(&result.above);
    offset_one_plane(&mut above, |o, n| n.z < -0.5 && o.z == 0.0, 0.1);
    let tips: Vec<topo::VertexKey> = above
        .vertex_points()
        .filter(|(_, p)| {
            let p = *p;
            (p.x - 4.0).abs() < 1e-9 && p.y == 1.0 && p.z == -0.1
        })
        .map(|(k, _)| k)
        .collect();
    assert_eq!(tips.len(), 2, "both copies moved to the new cap");
    assert_eq!(
        above.get_vertex(tips[0]).unwrap().point,
        above.get_vertex(tips[1]).unwrap().point,
        "the copies moved together share one new point"
    );
    assert_eq!(
        pseudomanifold_door(&above, &records),
        Ok(()),
        "after the cap offset"
    );
}
