//! What a gate does with a record the census reads past the tangent
//! locus's line: a lane's verdict where one reads the pair, a pair
//! decided apart where none does, and never a false record held.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::ExtrudeSide;
use sweep::test_support::{finished, sketch_at};
use sweep::{Extrusion, extrude};
use topo::{
    Assembled, AtRestBody, Body, Built, Cell, Cited, Cites, Contact, ContactRecords, EdgeKey,
    FaceKey, NotFinished,
};

fn tol() -> Tol {
    Tol::witness()
}

fn rod(cx: f64, cy: f64, r: f64, z0: f64, h: f64) -> AtRestBody<f64> {
    let at = |t: f64| Point2::new(cx + r * t.cos(), cy + r * t.sin());
    let circle: ProfileLoop<f64> =
        bulge_loop(vec![(at(0.0), 1.0), (at(core::f64::consts::PI), 1.0)]);
    let profile = Profile::new(sketch_at(z0), vec![circle])
        .validate(tol())
        .unwrap();
    let body: Body<f64> = extrude(&profile, Extrusion::straight(h, ExtrudeSide::Along), tol())
        .unwrap()
        .body
        .into_body();
    finished("rod", body, tol())
}

/// A prism on the triangle `(1.5, 0), (1.5, 1.5), (0, 1.5)`, from
/// `z0` up by one: its slanted side is the plane `x + y = 1.5`, and
/// that side's box is the square `[0, 1.5]²`.
fn wedge(z0: f64) -> AtRestBody<f64> {
    let corner = |x, y| (Point2::new(x, y), 0.0);
    let body: Body<f64> = sweep::test_support::prism_at(
        vec![corner(1.5, 0.0), corner(1.5, 1.5), corner(0.0, 1.5)],
        z0,
        1.0,
        tol(),
    );
    finished("wedge", body, tol())
}

/// A body's faces and edges.
type Cells = (Vec<FaceKey>, Vec<EdgeKey>);

/// Two bodies joined, and each one's faces and edges in the joined
/// body's keys.
fn joined(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> (Body<f64>, [Cells; 2]) {
    let mut join = Assembled::<f64>::new();
    let ka = join.graft_finished(a, None, tol()).unwrap();
    let kb = join.graft_finished(b, None, tol()).unwrap();
    let done = topo::finish_assembled(join, tol()).unwrap();
    let body = topo::FinishedBody::into_body(done.body);
    let cells = |src: &AtRestBody<f64>, k: &topo::GraftKeys| {
        (
            src.faces().filter_map(|(f, _)| k.face(f)).collect(),
            src.edges().filter_map(|(e, _)| k.edge(e)).collect(),
        )
    };
    (body.clone(), [cells(a, &ka), cells(b, &kb)])
}

fn kind(body: &Body<f64>, f: FaceKey) -> geom::SurfaceKind {
    body.face_surface(f).map(geom::Surface::kind).unwrap()
}

/// The gate's answer to `body` holding the one record `x`–`y`.
fn handed(body: &Body<f64>, x: Cell, y: Cell) -> Result<AtRestBody<f64>, NotFinished> {
    handed_all(body, &[(x, y)])
}

/// The gate's answer to `body` holding a record of each of `pairs`.
fn handed_all(body: &Body<f64>, pairs: &[(Cell, Cell)]) -> Result<AtRestBody<f64>, NotFinished> {
    let mut records = ContactRecords::default();
    records.extend(
        pairs
            .iter()
            .map(|&(x, y)| Cited::new(Contact::new(body, x, y).unwrap(), Cites::decided(0))),
    );
    topo::finish(Built::of(body.clone()).recording(records), tol())
}

/// The edge of `edges` whose span has its middle at `p`.
fn mid_at(body: &Body<f64>, edges: &[EdgeKey], p: [f64; 3]) -> Cell {
    let p = geom_core::Point3::new(p[0], p[1], p[2]);
    let found = edges.iter().copied().find(|&e| {
        let curve = body.stored_curve(e).unwrap();
        let (a, b) = curve.params();
        (curve.carrier().eval(0.5 * (a + b)) - p).norm() < 1e-9
    });
    Cell::Edge(found.expect("an edge with its middle there"))
}

/// The records of the two ends of a touch along `(0, 0.5, z)`, `z` from 0
/// to 1: of each end's two edges, each with its middle there.
fn at_both_ends(body: &Body<f64>, a: &[EdgeKey], b: &[EdgeKey]) -> [(Cell, Cell); 2] {
    [0.0, 1.0].map(|z| {
        let p = [0.0, 0.5, z];
        (mid_at(body, a, p), mid_at(body, b, p))
    })
}

fn names(r: &Result<AtRestBody<f64>, NotFinished>) -> String {
    match r {
        Ok(done) => format!("HELD {:?}", done.bar()),
        Err(e) => format!(
            "refused {:?}",
            e.as_slice()
                .iter()
                .map(|f| format!("{f:?}").chars().take(160).collect::<String>())
                .collect::<Vec<_>>()
        ),
    }
}

fn wall(body: &Body<f64>, faces: &[FaceKey]) -> FaceKey {
    *faces
        .iter()
        .find(|&&f| kind(body, f) == geom::SurfaceKind::Cylinder)
        .expect("a rod has a wall")
}

fn stale(r: &Result<AtRestBody<f64>, NotFinished>) -> bool {
    matches!(r, Err(e) if matches!(
        e.as_slice(),
        [.., topo::ValidationError::StaleContactDeclaration { .. }]
    ))
}

/// Whether `f` is a plane across the z axis, the axis of every rod here.
fn crosses_the_axis(body: &Body<f64>, f: FaceKey) -> bool {
    kind(body, f) == geom::SurfaceKind::Plane
        && body
            .face_surface(f)
            .is_ok_and(|s| s.normal(0.0, 0.0).z.abs() > 0.5)
}

/// What the gate answers on one record.
type Answer = Result<AtRestBody<f64>, NotFinished>;

/// The gate's answer to each of `pairs`, asserting none is held: each
/// refuses.
fn none_held(body: &Body<f64>, pairs: &[(Cell, Cell)]) -> Vec<((Cell, Cell), Answer)> {
    pairs
        .iter()
        .map(|&(x, y)| {
            let got = handed(body, x, y);
            assert!(got.is_err(), "{x:?} and {y:?}: {}", names(&got));
            ((x, y), got)
        })
        .collect()
}

fn contradicted(r: &Result<AtRestBody<f64>, NotFinished>) -> bool {
    matches!(r, Err(e) if matches!(
        e.as_slice(),
        [topo::ValidationError::ContactContradicted { .. }]
    ))
}

/// A rod's wall and each face of a wedge standing 0.56 off it, their
/// world boxes overlapping, recorded as touching. The two caps cross
/// the rod's axis: a cylinder's normals are all square to its axis and
/// a cap's is not, so the two are tangent nowhere and the record is
/// contradicted. The three sides are parallel to the axis, where the
/// certifier reads the carriers' gap and contradicts the record too.
#[test]
fn a_wall_and_a_plane_that_do_not_touch_refuse_whatever_the_planes_tilt() {
    let (body, [(rod_faces, _), (wedge_faces, _)]) =
        joined(&rod(0.0, 0.0, 0.5, 0.0, 1.0), &wedge(0.0));
    let wall = wall(&body, &rod_faces);
    for &f in &wedge_faces {
        let got = handed(&body, Cell::Face(wall), Cell::Face(f));
        assert!(
            contradicted(&got),
            "the wall and wedge face {f:?} ({:?}): {}",
            kind(&body, f),
            names(&got)
        );
    }
}

/// Two parallel rods 0.27 apart, their world boxes overlapping, the
/// walls recorded as touching: the certifier reads the gap between the
/// axes and contradicts the record.
#[test]
fn parallel_walls_that_do_not_touch_refuse() {
    let (body, [(a, _), (b, _)]) =
        joined(&rod(0.0, 0.0, 0.5, 0.0, 1.0), &rod(0.9, 0.9, 0.5, 0.0, 1.0));
    let got = handed(
        &body,
        Cell::Face(wall(&body, &a)),
        Cell::Face(wall(&body, &b)),
    );
    assert!(contradicted(&got), "{}", names(&got));
}

/// A rod's foot circle on the carrier plane of a wedge's top, beside
/// the top, their world boxes overlapping, recorded as touching: no
/// lane is built along an edge's carrier, and the gate reads the two
/// apart along the axis between them and refuses. Red on a gate that
/// holds what a lane declines.
#[test]
fn an_edge_on_a_faces_carrier_beside_the_face_refuses() {
    let (body, [(_, rod_edges), (wedge_faces, _)]) =
        joined(&rod(0.3, 0.3, 0.25, 0.0, 1.0), &wedge(-1.0));
    let mut read = 0;
    for &e in &rod_edges {
        for &f in &wedge_faces {
            let got = handed(&body, Cell::Edge(e), Cell::Face(f));
            assert!(got.is_err(), "edge {e:?} and face {f:?}: {}", names(&got));
            read += 1;
        }
    }
    assert!(read > 0, "pairs were read");
}

/// A true tangency of each shape the certifier holds confirms, and the
/// body names tier 3′: a rod against a block's side along a ruling,
/// and two rods side by side along a generator. Each touches along
/// `(0, 0.5, z)`, and holds a record of each end, where an edge of one
/// touches an edge of the other. It lies inside the walls: a rod's wall is two faces meeting
/// at `y = 0`, and a touch along that seam is the seam edge's record,
/// not the faces'. Without either end's record none confirms.
#[test]
fn a_true_tangency_of_each_certified_shape_confirms() {
    let block = finished(
        "block",
        sweep::test_support::brick::<f64>((-1.0, 1.0), (0.5, 1.5), (0.0, 1.0), tol()),
        tol(),
    );
    let confirms = |body: &Body<f64>, pair, ends: [_; 2]| {
        let confirms = |pairs: &[_]| {
            handed_all(body, pairs).is_ok_and(|done| done.bar() == topo::Bar::Tier3Prime)
        };
        for short in [&[pair][..], &[pair, ends[0]], &[pair, ends[1]]] {
            assert!(!confirms(short), "an end with no record: {short:?}");
        }
        confirms(&[pair, ends[0], ends[1]])
    };
    let (body, [(a, ae), (b, be)]) = joined(&rod(0.0, 0.0, 0.5, 0.0, 1.0), &block);
    let ends = at_both_ends(&body, &ae, &be);
    let wall = Cell::Face(wall(&body, &a));
    let confirmed = b
        .iter()
        .filter(|&&f| confirms(&body, (wall, Cell::Face(f)), ends))
        .count();
    assert_eq!(
        confirmed, 1,
        "the block's side at y = 0.5, and no other face"
    );
    let (body, [(a, ae), (b, be)]) =
        joined(&rod(0.0, 0.0, 0.5, 0.0, 1.0), &rod(0.0, 1.0, 0.5, 0.0, 1.0));
    let ends = at_both_ends(&body, &ae, &be);
    let walls = |faces: &[FaceKey]| -> Vec<FaceKey> {
        faces
            .iter()
            .copied()
            .filter(|&f| kind(&body, f) == geom::SurfaceKind::Cylinder)
            .collect()
    };
    let confirmed = walls(&a)
        .into_iter()
        .flat_map(|x| walls(&b).into_iter().map(move |y| (x, y)))
        .filter(|&(x, y)| confirms(&body, (Cell::Face(x), Cell::Face(y)), ends))
        .count();
    assert_eq!(
        confirmed, 1,
        "the two half walls that face each other, and no other pair"
    );
}

/// An L-shaped prism: the square `[0, 2]²` less its corner `[1, 2]²`,
/// from `z = -1` up to `z = 0`.
fn ell() -> AtRestBody<f64> {
    let corner = |x, y| (Point2::new(x, y), 0.0);
    let body: Body<f64> = sweep::test_support::prism_at(
        vec![
            corner(0.0, 0.0),
            corner(2.0, 0.0),
            corner(2.0, 1.0),
            corner(1.0, 1.0),
            corner(1.0, 2.0),
            corner(0.0, 2.0),
        ],
        -1.0,
        1.0,
        tol(),
    );
    finished("ell", body, tol())
}

/// **An edge on a face's carrier, in the face's notch.** A rod stands in
/// the notch of an L-shaped prism, its foot circle on the carrier plane
/// of the prism's top and 0.25 clear of the top itself. No direction
/// parts a circle from the L around it, so the separation reading
/// decides nothing; the curve × face reading finds the circle lying on
/// the top's plane, and reads it in the plane: apart from every edge of
/// the top's boundary, and a point of it outside the top, so the whole
/// circle is outside. The record of the foot circle touching the top is
/// stale, and no record of a rod's edge on a face of the L is held.
#[test]
fn a_false_record_of_an_edge_in_the_notch_of_its_carrier_is_stale() {
    let (body, [(_, rod_edges), (ell_faces, _)]) = joined(&rod(1.5, 1.5, 0.25, 0.0, 1.0), &ell());
    let pairs: Vec<(Cell, Cell)> = rod_edges
        .iter()
        .flat_map(|&e| {
            ell_faces
                .iter()
                .map(move |&f| (Cell::Edge(e), Cell::Face(f)))
        })
        .collect();
    let read_stale = none_held(&body, &pairs)
        .iter()
        .filter(|(_, got)| stale(got))
        .count();
    assert!(read_stale > 0, "the foot circle on the top reads stale");
}

/// **A wall against the cap of a block it touches along a ruling.** A
/// rod against a block's side touches it along a ruling. The rod's wall
/// and either cap of the block meet only at that ruling's end, a point
/// on both boundaries, so a record of the wall touching a cap is false.
/// The cap crosses the rod's axis, so the two carriers are tangent
/// nowhere: the record is contradicted, and no record of the wall on a
/// face of the block but the side it rests on finishes.
#[test]
fn a_wall_against_the_cap_of_a_block_it_touches_along_a_ruling_is_contradicted() {
    let block = finished(
        "block",
        sweep::test_support::brick::<f64>((-1.0, 1.0), (0.5, 1.5), (0.0, 1.0), tol()),
        tol(),
    );
    let (body, [(rod_faces, _), (block_faces, _)]) = joined(&rod(0.0, 0.0, 0.5, 0.0, 1.0), &block);
    let mut caps = 0;
    for &x in rod_faces
        .iter()
        .filter(|&&f| kind(&body, f) == geom::SurfaceKind::Cylinder)
    {
        for &y in &block_faces {
            let got = handed(&body, Cell::Face(x), Cell::Face(y));
            assert!(
                !matches!(&got, Ok(done) if done.bar() == topo::Bar::Tier3),
                "no record is held: {}",
                names(&got)
            );
            let across = crosses_the_axis(&body, y);
            if across {
                assert!(contradicted(&got), "a cap: {}", names(&got));
                caps += 1;
            }
        }
    }
    assert_eq!(caps, 4, "each half wall against each of the two caps");
}

/// **A cap nested in a bore.** A tube, and a block wholly inside its
/// bore, 0.3 clear all round: no separating direction parts a cap of the
/// block from the tube's walls round it, but each cap is a plane across
/// the walls' axis, tangent to them nowhere, so a record of a wall
/// touching a cap is contradicted. The same holds of a thin rod in the
/// bore, along the tube's axis: its caps against the tube's walls are
/// contradicted, and its own walls are parallel to the tube's, whose gap
/// the certifier reads. No record of a tube's wall on a face of either
/// is held.
#[test]
fn a_cap_nested_in_a_bore_is_contradicted_against_every_wall() {
    let topo::BooleanResult::Body(tube) = topo::subtract(
        &rod(0.0, 0.0, 1.0, 0.0, 1.0),
        &rod(0.0, 0.0, 0.5, -0.5, 2.0),
        tol(),
    )
    .unwrap() else {
        panic!("a rod less its core is a tube")
    };
    let block = finished(
        "inner",
        sweep::test_support::brick::<f64>((-0.2, 0.2), (-0.2, 0.2), (0.4, 0.6), tol()),
        tol(),
    );
    for (what, inner, expected) in [
        ("a block", block, 8),
        ("a thin rod", rod(0.0, 0.0, 0.2, 0.4, 0.2), 8),
    ] {
        let (body, [(tube_faces, _), (inner_faces, _)]) = joined(&tube.body, &inner);
        let walls: Vec<FaceKey> = tube_faces
            .iter()
            .copied()
            .filter(|&f| kind(&body, f) == geom::SurfaceKind::Cylinder)
            .collect();
        assert_eq!(
            walls.len(),
            4,
            "{what}: the tube's two walls, two halves each"
        );
        let pairs: Vec<(Cell, Cell)> = walls
            .iter()
            .flat_map(|&w| {
                inner_faces
                    .iter()
                    .map(move |&f| (Cell::Face(w), Cell::Face(f)))
            })
            .collect();
        let caps = none_held(&body, &pairs)
            .iter()
            .filter(|((_, y), _)| matches!(*y, Cell::Face(f) if crosses_the_axis(&body, f)))
            .filter(|(_, got)| contradicted(got))
            .count();
        assert_eq!(caps, expected, "{what}: each wall against each of two caps");
    }
}

/// **A wall in a notch.** The rod standing in the notch of the L-shaped
/// prism again, its foot on the carrier plane of the prism's top: the
/// rod's wall and that top, a plane across the wall's axis that the L
/// wraps round the rod, tangent to it nowhere. A record of the wall
/// touching any face of the L is refused, the top's contradicted.
#[test]
fn a_wall_in_the_notch_of_a_plane_across_its_axis_is_contradicted() {
    let (body, [(rod_faces, _), (ell_faces, _)]) = joined(&rod(1.5, 1.5, 0.25, 0.0, 1.0), &ell());
    let pairs: Vec<(Cell, Cell)> = rod_faces
        .iter()
        .filter(|&&f| kind(&body, f) == geom::SurfaceKind::Cylinder)
        .flat_map(|&w| {
            ell_faces
                .iter()
                .map(move |&f| (Cell::Face(w), Cell::Face(f)))
        })
        .collect();
    let across: Vec<bool> = none_held(&body, &pairs)
        .iter()
        .filter(|((_, y), _)| matches!(*y, Cell::Face(f) if crosses_the_axis(&body, f)))
        .map(|(_, got)| contradicted(got))
        .collect();
    assert!(
        !across.is_empty() && across.iter().all(|&c| c),
        "a wall on a face across its axis is contradicted: {across:?}"
    );
}

/// **The residual, demonstrated: a false record that is still held.** A
/// ball of radius 0.2 inside a tube's bore of radius 0.5, its centre 0.1
/// off the tube's axis, so 0.2 clear of the bore's wall. A sphere and a
/// cylinder off its axis have no tangent locus, no coaxial circle and no
/// point lane, and no separating direction parts a ball from the wall
/// round it: a record of the bore's wall touching the ball is held on
/// its citation at tier 3, and it is false.
///
/// This row asserts the hold. It goes red when the census reads the
/// pair, which
/// `work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`
/// owes; the assertion then turns to a refusal.
#[test]
fn a_ball_off_the_axis_of_a_bore_is_still_held_against_its_wall() {
    let topo::BooleanResult::Body(tube) = topo::subtract(
        &rod(0.0, 0.0, 1.0, 0.0, 1.0),
        &rod(0.0, 0.0, 0.5, -0.5, 2.0),
        tol(),
    )
    .unwrap() else {
        panic!("a rod less its core is a tube")
    };
    let ball = finished(
        "ball",
        sweep::test_support::ball_poled_z(0.2, geom_core::Vec3::new(0.1, 0.0, 0.5), tol()),
        tol(),
    );
    let (body, [(tube_faces, _), (ball_faces, _)]) = joined(&tube.body, &ball);
    let held = tube_faces
        .iter()
        .filter(|&&f| kind(&body, f) == geom::SurfaceKind::Cylinder)
        .flat_map(|&w| ball_faces.iter().map(move |&f| (w, f)))
        .filter(|&(w, f)| {
            handed(&body, Cell::Face(w), Cell::Face(f))
                .is_ok_and(|done| done.bar() == topo::Bar::Tier3)
        })
        .count();
    assert!(held > 0, "a false record of the wall on the ball is held");
}

/// A cone of half-angle 30°, its apex at `(0, 1, 0)`.
fn cone() -> AtRestBody<f64> {
    let r = 30.0_f64.to_radians().tan();
    let body = sweep::test_support::revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r, 0.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        sweep::Revolution::Full,
        tol(),
    );
    finished("cone", body, tol())
}

/// **A reading that ran and did not decide refuses at the gate.** A
/// block stands on a cone's apex, an edge of it running through the
/// apex. That edge and the cone's face, recorded as touching: the
/// curve × face reading runs, finds the edge through the apex, where the
/// cone has no tangent plane, and does not decide
/// (`ContactReach::Unread`), so `finish` refuses the body. Red on a gate
/// that takes every `NotCertifiable` as "no lane": it held the record.
#[test]
fn a_record_a_reading_ran_on_and_did_not_decide_refuses_at_the_gate() {
    let block = finished(
        "block",
        sweep::test_support::brick::<f64>((-1.0, 1.0), (1.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let (body, [(cone_faces, _), (_, block_edges)]) = joined(&cone(), &block);
    let unread = |r: &Result<AtRestBody<f64>, NotFinished>| {
        matches!(r, Err(e) if e.as_slice().iter().any(|f| matches!(
            f,
            topo::ValidationError::CensusUnsupported {
                cause: topo::CensusUnsupportedCause::ContactLane(
                    topo::ContactRefusal::NotCertifiable {
                        reach: topo::ContactReach::Unread,
                        ..
                    }
                ),
                ..
            }
        )))
    };
    let refused = cone_faces
        .iter()
        .filter(|&&f| kind(&body, f) == geom::SurfaceKind::Cone)
        .flat_map(|&f| block_edges.iter().map(move |&e| (e, f)))
        .filter(|&(e, f)| unread(&handed(&body, Cell::Edge(e), Cell::Face(f))))
        .count();
    assert!(
        refused > 0,
        "the edge through the apex refuses on a reading that did not decide"
    );
}
