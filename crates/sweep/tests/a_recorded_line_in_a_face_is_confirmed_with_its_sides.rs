//! **The gate confirms a recorded line edge lying in a face along the
//! edge, its sides included** (`census::confirm_edge_face`, C3's curve
//! touch and D1's one check at every contact). Each pose is two solids
//! grafted side by side with the records of the touch written by hand:
//! one's edge along `z` lying in the other's face, a cylinder or a plane,
//! and its two ends in that face.
//!
//! - Material on the face's far side: the gate finishes the body.
//! - Material overlapping the face's: `TouchInterference`.
//! - A wall in the band of the face over its whole run, or before it
//!   bends back, or a spline wall: `FaceThroughEdgeWedgeUndecided`.
//! - A wall that leaves clear and is through the face's cylinder again
//!   beside the line: `TouchInterference`.
//! - An end no record bounds, on a curved face:
//!   `UnrecordedContact(EdgeFaceOverlap)`.
//! - The edge outside the face: a stale record.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::line_contact_support::{circle, rect, tol};
use crate::mate2_common::boolean_body;

use geom_core::{Band, Decide, Point2, Point3, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::Revolution;
use sweep::test_support::{
    corners, extruded, loft_prism_on_nets, prism_on, revolved_about_y, sketch_from_axes,
};
use topo::{
    AtRestBody, Bar, Body, Built, Cell, CensusContact, ContactRecords, CurvedUnread, EdgeKey,
    FaceKey, NotFinished, TouchUnread, ValidationError, VertexKey, validate_pseudomanifold,
};

/// `loops` extruded over `z ∈ [z0, z0 + h]`.
fn over(loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> Body<f64> {
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    extruded(plane, loops, h, tol())
}

/// A piece over the middle of its host: `[0.2, 0.8]` of `[0, 1]`.
fn piece(section: ProfileLoop<f64>) -> Body<f64> {
    over(vec![section], 0.2, 0.6)
}

/// `host` and a piece grafted, the piece's edge on the line, its ends,
/// and the face of the host that holds the line.
struct Pose {
    body: Body<f64>,
    edge: EdgeKey,
    ends: [VertexKey; 2],
    face: FaceKey,
}

/// `piece`'s edge along `z` at `(x, 0)` in a face of `host`.
fn posed(host: &Body<f64>, piece: &Body<f64>, x: f64) -> Pose {
    posed_at(host, piece, (x, 0.0))
}

/// `piece`'s edge along `z` at `at` in a face of `host`.
fn posed_at(host: &Body<f64>, piece: &Body<f64>, (x, y): (f64, f64)) -> Pose {
    posed_along(host, piece, [0.2, 0.8].map(|z| Point3::new(x, y, z)))
}

/// `piece`'s edge between the points `line` in a face of `host`.
fn posed_along(host: &Body<f64>, piece: &Body<f64>, line: [Point3<f64>; 2]) -> Pose {
    let mut body = host.clone();
    topo::graft_disjoint(&mut body, piece).unwrap();
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let on = |a, b| {
        [a, b]
            .into_iter()
            .zip(line)
            .all(|(v, p)| (at(v) - p).norm() < 1e-6)
    };
    let pieces: Vec<_> = body
        .edges()
        .filter_map(|(e, _)| Some((e, body.edge_vertices(e)?)))
        .filter(|&(_, (a, b))| on(a, b) || on(b, a))
        .collect();
    let [(edge, (a, b))] = pieces[..] else {
        panic!("one edge of the piece on the line: {pieces:?}");
    };
    // The host is grafted into, so its faces keep their keys.
    let mid = line[0] + (line[1] - line[0]) * 0.5;
    let faces: Vec<FaceKey> = host
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            let held = topo::test_support::face_holds(host, f, mid, Band::linear(tol()).unwrap());
            matches!(held, Ok(Some(topo::FaceContainment::In)))
        })
        .collect();
    let [face] = faces[..] else {
        panic!("one face of the host holds the line: {faces:?}");
    };
    Pose {
        body,
        edge,
        ends: [a, b],
        face,
    }
}

/// What the gate finds of `pose`, handed the line's record and `ends` of
/// its two end records.
fn gate(pose: &Pose, ends: usize) -> Vec<ValidationError> {
    match finished(pose, ends) {
        Ok(_) => Vec::new(),
        Err(refused) => refused.as_slice().to_vec(),
    }
}

/// [`gate`]'s body, where it finishes.
fn finished(pose: &Pose, ends: usize) -> Result<AtRestBody<f64>, NotFinished> {
    topo::finish(
        Built::of(pose.body.clone()).recording(recorded(pose, ends)),
        tol(),
    )
}

/// The line's record and `ends` of its two end records.
fn recorded(pose: &Pose, ends: usize) -> ContactRecords {
    let line = (Cell::Edge(pose.edge), Cell::Face(pose.face));
    let rests = pose
        .ends
        .iter()
        .take(ends)
        .map(|&v| (Cell::Vertex(v), Cell::Face(pose.face)));
    topo::test_support::records(&pose.body, core::iter::once(line).chain(rests))
}

/// The unit rod, its seams at `±y`.
fn rod() -> Body<f64> {
    over(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0)
}

/// The plate below `y = 0`.
fn plate() -> Body<f64> {
    over(vec![rect(-2.0, -1.0, 2.0, 0.0)], 0.0, 1.0)
}

/// The block with a bore of radius `r` about the origin, its seams at
/// `±y`.
fn bore(r: f64) -> Body<f64> {
    let block = rect(-2.0, -2.0, 2.0, 2.0);
    over(vec![block, circle((0.0, 0.0), r, PI / 2.0)], 0.0, 1.0)
}

fn prism(section: &[(f64, f64)]) -> Body<f64> {
    piece(bulge_loop(corners(section)))
}

/// One pose of a touch: its name, the host, the piece, and the `x` its
/// edge lies at.
type Row = (&'static str, Body<f64>, Body<f64>, f64);

/// The gate finishes each pose: the piece's material lies clear of the
/// host's.
fn rests(rows: impl IntoIterator<Item = Row>) {
    for (what, host, piece, x) in rows {
        let found = gate(&posed(&host, &piece, x), 2);
        assert!(found.is_empty(), "{what}: {found:?}");
    }
}

#[test]
fn material_clear_of_a_rod_finishes() {
    rests([
        (
            "a rod's seam on a rod",
            rod(),
            piece(circle((1.5, 0.0), 0.5, 0.0)),
            1.0,
        ),
        (
            "a prism's edge on a rod",
            rod(),
            prism(&[(1.0, 0.0), (1.5, -0.3), (1.5, 0.3)]),
            1.0,
        ),
        (
            "a box's face tangent to a rod",
            rod(),
            prism(&[(1.0, 0.0), (1.5, 0.0), (1.5, 0.5), (1.0, 0.5)]),
            1.0,
        ),
    ]);
}

#[test]
fn material_clear_of_a_bore_finishes() {
    rests([(
        "a rod's seam on a bore",
        bore(1.0),
        piece(circle((0.5, 0.0), 0.5, 0.0)),
        1.0,
    )]);
}

#[test]
fn material_clear_of_a_plate_finishes() {
    rests([
        (
            "a rod's seam on a plate",
            plate(),
            piece(circle((0.0, 0.5), 0.5, PI / 2.0)),
            0.0,
        ),
        (
            "a prism's edge on a plate",
            plate(),
            prism(&[(0.0, 0.0), (0.5, 0.5), (-0.5, 0.5)]),
            0.0,
        ),
    ]);
}

/// The gate refuses each pose on its line alone: the piece's material
/// overlaps the host's beside it.
fn overlaps(rows: impl IntoIterator<Item = Row>) {
    for (what, host, piece, x) in rows {
        let pose = posed(&host, &piece, x);
        let found = gate(&pose, 2);
        assert!(
            matches!(
                found[..],
                [ValidationError::TouchInterference { a: Cell::Edge(edge), b: Cell::Face(face), .. }]
                    if (edge, face) == (pose.edge, pose.face)
            ),
            "{what}: {found:?}"
        );
    }
}

#[test]
fn material_overlapping_a_rod_refuses() {
    overlaps([
        (
            "a rod inside a rod",
            rod(),
            piece(circle((0.5, 0.0), 0.5, 0.0)),
            1.0,
        ),
        (
            "a prism inside a rod",
            rod(),
            prism(&[(1.0, 0.0), (0.5, 0.3), (0.5, -0.3)]),
            1.0,
        ),
        (
            "a prism astride a rod's wall",
            rod(),
            prism(&[(1.0, 0.0), (1.5, 0.2), (0.7, 0.4)]),
            1.0,
        ),
    ]);
}

#[test]
fn material_overlapping_a_bore_refuses() {
    overlaps([
        (
            "a rod wider than its bore",
            bore(1.0),
            piece(circle((-0.1, 0.0), 1.1, 0.0)),
            1.0,
        ),
        (
            "a rod in a bore's wall",
            bore(1.0),
            piece(circle((1.3, 0.0), 0.3, 0.0)),
            1.0,
        ),
    ]);
}

#[test]
fn material_overlapping_a_plate_refuses() {
    overlaps([
        (
            "a rod under a plate's face",
            plate(),
            piece(circle((0.0, -0.25), 0.25, PI / 2.0)),
            0.0,
        ),
        (
            "a prism dipping under a plate's face",
            plate(),
            prism(&[(0.0, 0.0), (0.5, -0.2), (0.5, 0.5)]),
            0.0,
        ),
    ]);
}

/// A rod a few bands narrower than its bore hugs it all the way round,
/// and a prism's face leaning a few bands into the plate runs along it: in
/// neither is it decided whether the materials share more than the line.
#[test]
fn a_wall_grazing_the_face_in_band_refuses_undecided() {
    let band = Band::linear(tol()).unwrap();
    let graze = (band.zero() * band.escalate()).sqrt();
    for (what, host, piece, x) in [
        (
            "a rod in a bore of its own radius",
            bore(1.0 + graze),
            piece(circle((graze, 0.0), 1.0, 0.0)),
            1.0 + graze,
        ),
        (
            "a prism's face leaning into a plate",
            plate(),
            prism(&[(0.0, 0.0), (1.0, -graze), (0.5, 0.5)]),
            0.0,
        ),
    ] {
        let pose = posed(&host, &piece, x);
        let found = gate(&pose, 2);
        assert!(
            matches!(
                found[..],
                [ValidationError::FaceThroughEdgeWedgeUndecided { edge, face, .. }]
                    if (edge, face) == (pose.edge, pose.face)
            ),
            "{what}: {found:?}"
        );
    }
}

/// **A prism's face that leans a few bands off the plate rests on it**: the
/// gap is in band, and flush and clear are both a rest.
#[test]
fn a_flat_wall_leaving_the_face_by_a_gap_in_band_finishes() {
    let band = Band::linear(tol()).unwrap();
    let gap = (band.zero() * band.escalate()).sqrt();
    rests([(
        "a prism's face leaning off a plate",
        plate(),
        prism(&[(0.0, 0.0), (1.0, gap), (0.5, 0.5)]),
        0.0,
    )]);
}

/// The unit vector at `t`.
fn turned(t: f64) -> (f64, f64) {
    (t.cos(), t.sin())
}

/// A dart with its tip at `(1, 0)`, its material from the direction `t1`
/// counter-clockwise to `t2`, each wall `0.3` long.
fn dart(t1: f64, t2: f64) -> Body<f64> {
    let to = |t: f64, r: f64| (1.0 + r * turned(t).0, r * turned(t).1);
    prism(&[
        (1.0, 0.0),
        to(t1, 0.3),
        to((t1 + t2) / 2.0, 0.6),
        to(t2, 0.3),
    ])
}

/// Darts whose two walls lean clear of the face at the line, nothing of
/// its material between them.
#[test]
fn a_wedge_clear_of_the_face_on_both_walls_finishes() {
    let clear = |what, host, (t1, t2)| (what, host, dart(t1, t2), 1.0);
    rests([
        clear("a rod", rod(), (-PI / 2.0 + 1e-2, PI / 2.0 - 1e-2)),
        clear("a bore", bore(1.0), (PI / 2.0 + 0.3, 3.0 * PI / 2.0 - 0.3)),
    ]);
}

/// A dart with one wall into a rod, and reflex darts holding the face's
/// whole material between two walls clear of it.
#[test]
fn a_wedge_holding_the_faces_material_refuses() {
    let over = |what, host, (t1, t2)| (what, host, dart(t1, t2), 1.0);
    let round = (PI + 0.5, 3.0 * PI - 0.5);
    overlaps([
        over("one wall in", rod(), (0.0, PI / 2.0 + 1e-2)),
        over(
            "round a rod",
            rod(),
            (PI / 2.0 - 1e-2, 3.0 * PI / 2.0 + 1e-2),
        ),
        over("round a bore's block", bore(1.0), round),
    ]);
}

/// The square plug of a unit bore, its side at `y = 0.8` running `past`
/// the bore's wall at its far end, and its edge at `(0.6, 0.8)`.
fn plug(host: &Body<f64>, past: f64) -> Pose {
    let section = [(0.6, 0.8), (-0.6 - past, 0.8), (-0.6, -0.8), (0.6, -0.8)];
    posed_at(host, &prism(&section), (0.6, 0.8))
}

/// The block with a unit bore whose seams stand at `seam`.
fn seamed_bore(seam: f64) -> Body<f64> {
    let block = rect(-2.0, -2.0, 2.0, 2.0);
    over(vec![block, circle((0.0, 0.0), 1.0, seam)], 0.0, 1.0)
}

/// A plug's flat side is a chord of its bore: it leaves the wall at one
/// edge and ends on it at the other, wherever the bore's seams fall
/// between them, and within the band past it.
#[test]
fn a_wall_ending_on_the_bore_it_left_finishes() {
    let eps = Band::linear(tol()).unwrap().zero();
    for (seam, past) in [(0.0, 0.0), (PI / 2.0, eps)] {
        let found = gate(&plug(&seamed_bore(seam), past), 2);
        assert!(found.is_empty(), "seam {seam}, past {past}: {found:?}");
    }
}

/// A flat wall that leaves the bore clear and is back through it: one
/// leaning a hundredth off it, and a plug's side running on past the bore
/// in the other half of its wall.
#[test]
fn a_wall_back_through_the_bore_it_left_refuses() {
    for (what, pose) in [
        ("a lean", posed(&bore(1.0), &dart(PI / 2.0 + 1e-2, PI), 1.0)),
        ("a plug", plug(&seamed_bore(PI / 2.0), 0.05)),
    ] {
        let found = gate(&pose, 2);
        assert!(
            matches!(found[..], [ValidationError::TouchInterference { .. }]),
            "{what}: {found:?}"
        );
    }
}

/// The block with a unit bore and its square plug grafted, the plug's side at
/// `y = 0.8` running `past` the bore's wall at its far end.
fn plugged<T: Decide + topo::AtRestPolicy>(past: T) -> Body<T> {
    let c = geom_core::test_support::fixture::<T>;
    let at = |x: f64, y: f64| Point2::new(c(x), c(y));
    let on = |z: f64| SketchPlane::xy_at(Point3::new(c(0.0), c(0.0), c(z)));
    let block = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
    let bore = vec![(at(0.0, 1.0), c(1.0)), (at(0.0, -1.0), c(1.0))];
    let loops = vec![bulge_loop(corners(&block)), bulge_loop(bore)];
    let mut body = extruded(on(0.0), loops, c(1.0), tol());
    let mut side = corners(&[(0.6, 0.8), (-0.6, 0.8), (-0.6, -0.8), (0.6, -0.8)]);
    side[1].0.x = side[1].0.x - past;
    let plug = extruded(on(0.2), vec![bulge_loop(side)], c(0.6), tol());
    topo::graft_disjoint(&mut body, &plug).unwrap();
    body
}

/// The plug's edge at `(0.6, 0.8)`, its ends, and the bore's face that holds it.
type Contact = (EdgeKey, [VertexKey; 2], FaceKey);

/// Whether the gate finishes [`plugged`] beside its contact's records, and how
/// many readings it leaves undecided.
fn plugged_gate<T: Decide + topo::AtRestPolicy>(past: T, contact: Contact) -> (bool, usize) {
    let body = plugged(past);
    let (edge, ends, face) = contact;
    let line = (Cell::Edge(edge), Cell::Face(face));
    let ends = ends.map(|v| (Cell::Vertex(v), Cell::Face(face)));
    let records = topo::test_support::records(&body, core::iter::once(line).chain(ends));
    let frame = geom_core::k_stats::Bracket::open();
    let read = topo::finish(Built::of(body).recording(records), tol());
    let left = frame.finish().escalations;
    (read.is_ok(), left.len())
}

/// **A box over which a wall may come back through its bore does not read at
/// rest alone**: a plug's side runs past the bore, by less than the reading
/// calls through at one end of some boxes and by more at the other. No box that
/// finishes with nothing open holds a member that refuses, and every box clear
/// of that turn, by less than its own width, finishes so. Red where the
/// undecided reading is dropped, or where every one is kept.
#[test]
fn a_box_whose_wall_may_come_back_leaves_it_undecided() {
    use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
    use geom_core::{Interval, Sym};
    let eps = Band::linear(tol()).unwrap().zero();
    // Every scalar's body has one set of keys, so the contact is found at `f64`.
    let twin = plugged(0.0);
    let line = [0.2, 0.8].map(|z| Point3::new(0.6, 0.8, z));
    let on = |v: VertexKey| {
        let at = *twin.get_point(twin.get_vertex(v).unwrap().point).unwrap();
        line.iter().any(|&p| (at - p).norm() < 1e-6)
    };
    let edges = twin
        .edges()
        .map(|(e, _)| (e, twin.edge_vertices(e).unwrap()));
    let (edge, (a, b)) = edges
        .into_iter()
        .find(|&(_, (a, b))| on(a) && on(b))
        .unwrap();
    let mid = line[0] + (line[1] - line[0]) * 0.5;
    let holds = |&f: &FaceKey| {
        let read = topo::test_support::face_holds(&twin, f, mid, Band::linear(tol()).unwrap());
        matches!(read, Ok(Some(topo::FaceContainment::In)))
    };
    let face = twin.faces().map(|(f, _)| f).find(holds).unwrap();
    let contact = (edge, [a, b], face);

    let member = |past: f64| {
        let (rests, left) = plugged_gate(past * eps, contact);
        // A number has no other member for a reading to part.
        assert!(!rests || left == 0, "{past} leaves {left} open");
        rests
    };
    let over = |lo: f64, hi: f64| {
        let (lo, hi) = (lo * eps, hi * eps);
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let read = || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("past"));
            let past = Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
            plugged_gate(past, contact)
        };
        with_session_rules(budget, SymRules::shipped(), read).0
    };
    for (lo, hi, finishes) in [
        (10.0, 14.0, true),
        (30.0, 34.0, true),
        (38.0, 44.0, false),
        (41.0, 60.0, false),
    ] {
        let clean = over(lo, hi) == (true, 0);
        let rest = [lo, f64::midpoint(lo, hi), hi].map(member);
        assert!(
            !clean || rest == [true; 3],
            "{lo} to {hi} finishes over {rest:?}"
        );
        assert!(clean || !finishes, "{lo} to {hi} does not finish");
    }
    for past in [38.0, 39.0, 40.0, 41.0, 42.0, 43.0] {
        assert!(member(past), "{past} finishes");
    }
}

/// `host` and `piece` grafted, the piece's edge at `(x, y)` in the host's face
/// recorded along `z` over `[0.2, 0.8]`: what the gate says, and its record.
fn read_at<T: Decide + topo::AtRestPolicy>(
    (mut host, piece): (Body<T>, Body<T>),
    contact: Contact,
) -> (bool, geom_core::k_stats::Recorded) {
    topo::graft_disjoint(&mut host, &piece).unwrap();
    let (edge, ends, face) = contact;
    let line = (Cell::Edge(edge), Cell::Face(face));
    let ends = ends.map(|v| (Cell::Vertex(v), Cell::Face(face)));
    let records = topo::test_support::records(&host, core::iter::once(line).chain(ends));
    let frame = geom_core::k_stats::Bracket::open();
    let read = topo::finish(Built::of(host).recording(records), tol());
    (read.is_ok(), frame.finish())
}

/// What the gate says of the box `lo` to `hi` of a pose, and its record, by the
/// contact found at `middle`.
macro_rules! read_box {
    ($pose:ident, $at:expr, $middle:expr, $lo:expr, $hi:expr) => {{
        use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
        use geom_core::{Interval, Sym};
        let (lo, hi): (f64, f64) = ($lo, $hi);
        let (host, piece) = $pose::<f64>($middle);
        let pose = posed_at(&host, &piece, $at);
        let contact = (pose.edge, pose.ends, pose.face);
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let over = || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("v"));
            let v = Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
            read_at($pose(v), contact)
        };
        (
            with_session_rules(budget, SymRules::shipped(), over).0,
            contact,
        )
    }};
}

/// The box `lo` to `hi` of a pose, one of whose ends refuses: whether it
/// finishes with nothing open, and whether its decisions are then the middle's
/// too, as a certified leaf's are. It finishes, or it would hide no member.
macro_rules! box_hides_a_refusal {
    ($pose:ident, $at:expr, $middle:expr, $lo:expr, $hi:expr) => {{
        let (lo, hi): (f64, f64) = ($lo, $hi);
        let ((rests, record), contact) = read_box!($pose, $at, $middle, lo, hi);
        let ends = [lo, hi].map(|v| {
            let (rests, own) = read_at($pose::<f64>(v), contact);
            // A number has no other member for a reading to part.
            assert!(!rests || own.escalations.is_empty(), "{v}: {own:?}");
            rests
        });
        assert!(!(ends[0] && ends[1]), "a member of the box refuses");
        assert!(rests, "the box finishes");
        let clean = record.escalations.is_empty();
        let middle = read_at($pose::<f64>(f64::midpoint(lo, hi)), contact);
        (
            clean,
            clean && middle.0 && middle.1.verdicts == record.verdicts,
        )
    }};
}

/// A bore whose half about `-x` bulges by `21 eps`, and a plug whose side, a
/// chord of half width `v`, runs far past it.
fn chord<T: Decide + topo::AtRestPolicy>(v: T) -> (Body<T>, Body<T>) {
    chord_of(21.0, v)
}

/// [`chord`] of a round bore.
fn round_chord<T: Decide + topo::AtRestPolicy>(v: T) -> (Body<T>, Body<T>) {
    chord_of(0.0, v)
}

/// [`chord`], the far half bulging by `bulge eps`.
fn chord_of<T: Decide + topo::AtRestPolicy>(bulge: f64, v: T) -> (Body<T>, Body<T>) {
    let c = geom_core::test_support::fixture::<T>;
    let at = |x: f64, y: f64| Point2::new(c(x), c(y));
    let on = |z: f64| SketchPlane::xy_at(Point3::new(c(0.0), c(0.0), c(z)));
    let eps = Band::linear(tol()).unwrap().zero();
    let block = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
    let bore = vec![
        (at(0.0, 1.0), c(1.0 + bulge * eps)),
        (at(0.0, -1.0), c(1.0)),
    ];
    let loops = vec![bulge_loop(corners(&block)), bulge_loop(bore)];
    let y = (c(1.0) - v * v).sqrt();
    let side = vec![
        (Point2::new(v, y), c(0.0)),
        (Point2::new(-v - c(6000.0 * eps), y), c(0.0)),
        (at(-0.05, 0.2), c(0.0)),
        (at(0.05, 0.2), c(0.0)),
    ];
    let plug = extruded(on(0.2), vec![bulge_loop(side)], c(0.6), tol());
    (extruded(on(0.0), loops, c(1.0), tol()), plug)
}

/// **A reading that is zero at some members and in the band at the others
/// parts them, though none of it is past the band**: the plug's side is
/// through the bore's other half where that half's cylinder holds the second
/// meeting to within `eps`. Red where a box wholly in the band is passed by.
#[test]
fn a_box_from_the_bands_zero_into_its_gap_leaves_the_wall_undecided() {
    let at = |v: f64| (v, (1.0 - v * v).sqrt());
    let refuses = |v: f64| {
        let (host, plug) = chord::<f64>(v);
        !gate(&posed_at(&host, &plug, at(v)), 2).is_empty()
    };
    // How far the second meeting's bounds stand apart goes by the square of the
    // box's width, and it has to stay within the band.
    let fine = (Band::linear(tol()).unwrap().zero() / 1e-9).sqrt().min(1.0);
    // The chord at which the wall stops reading through.
    let (mut lo, mut hi) = (0.046, 0.049);
    assert!(
        refuses(lo) && !refuses(hi),
        "the wall turns between the two"
    );
    while hi - lo > 1e-6 * fine {
        let mid = f64::midpoint(lo, hi);
        *(if refuses(mid) { &mut lo } else { &mut hi }) = mid;
    }
    // Its middle on the side that finishes, as a certified leaf's is.
    let (lo, hi) = (lo - 8e-6 * fine, hi + 1.2e-5 * fine);
    let middle = f64::midpoint(lo, hi);
    let (clean, certified) = box_hides_a_refusal!(chord, at(middle), middle, lo, hi);
    assert!(
        !clean,
        "nothing open, and the middle's decisions: {certified}"
    );
}

/// **How deep the wall turns back is asked of every member**: the plug's side
/// is through the bore at each, by far, and the chord's box is too wide for the
/// depth of its turning to be read. Red where that reading is passed by.
#[test]
fn a_box_too_wide_to_read_how_a_wall_turns_back_leaves_it_undecided() {
    let at = (0.3_f64, (1.0 - 0.09_f64).sqrt());
    // How far the depth's bounds stand apart goes by the square of the width.
    let wide = (10.0 * Band::linear(tol()).unwrap().zero()).sqrt();
    let (clean, _) = box_hides_a_refusal!(round_chord, at, 0.3, 0.3 - wide, 0.3 + wide);
    assert!(!clean, "nothing open");
}

/// The bore with a pocket over `z` in `[0.1, 0.4]` where a plug's side can come
/// back, and a plug whose side at `y = 0.8`, over `z` in `[0.2, 0.8]`, ends along
/// `far`, corners `(x, z)` from its top down.
fn pocketed_by<T: Decide + topo::AtRestPolicy + geom_core::Bounds>(
    far: &[(T, T)],
) -> (Body<T>, Body<T>) {
    use topo::FinishedBody as _;
    let c = geom_core::test_support::fixture::<T>;
    let at = |x: f64, y: f64| Point2::new(c(x), c(y));
    let on = |z: f64| SketchPlane::xy_at(Point3::new(c(0.0), c(0.0), c(z)));
    let block = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
    let bore = vec![(at(0.0, 1.0), c(1.0)), (at(0.0, -1.0), c(1.0))];
    let loops = vec![bulge_loop(corners(&block)), bulge_loop(bore)];
    let pocket = corners(&[(-1.6, 0.5), (-0.2, 0.5), (-0.2, 0.95), (-1.6, 0.95)]);
    let [host, pocket] = [
        extruded(on(0.0), loops, c(1.0), tol()),
        extruded(on(0.1), vec![bulge_loop(pocket)], c(0.3), tol()),
    ]
    .map(|b| topo::finish(Built::of(b), tol()).unwrap());
    let topo::BooleanResult::Body(host) = topo::subtract(&host, &pocket, tol()).unwrap() else {
        panic!("a pocket leaves the block");
    };
    let mut wall = corners(&[(0.6, 0.2), (0.6, 0.8)]);
    wall.extend(far.iter().map(|&(x, z)| (Point2::new(x, z), c(0.0))));
    let plane = sketch_from_axes(
        Point3::new(c(0.0), c(0.8), c(0.0)),
        Vec3::new(c(1.0), c(0.0), c(0.0)),
        Vec3::new(c(0.0), c(0.0), c(1.0)),
        tol(),
    );
    let plug = extruded(plane, vec![bulge_loop(wall)], c(0.2), tol());
    (host.body.into_body(), plug)
}

/// `n` of the band's zero.
fn zeros<T: Decide>(n: T) -> T {
    n * T::from_f64(Band::linear(tol()).unwrap().zero())
}

/// A plug's side that runs far into the pocket, and `past` eps past the bore's
/// wall above it.
fn pocketed<T: Decide + topo::AtRestPolicy + geom_core::Bounds>(past: T) -> (Body<T>, Body<T>) {
    let c = geom_core::test_support::fixture::<T>;
    let over = c(-0.6) - zeros(past);
    pocketed_by(&[
        (over, c(0.8)),
        (over, c(0.5)),
        (c(-0.3), c(0.5)),
        (c(-0.3), c(0.3)),
        (c(-1.0), c(0.3)),
        (c(-1.0), c(0.2)),
    ])
}

/// A plug's side that runs far past the bore's wall as high as `lap` eps over
/// the pocket's lip, and stops short of it above.
fn lapped<T: Decide + topo::AtRestPolicy + geom_core::Bounds>(lap: T) -> (Body<T>, Body<T>) {
    let c = geom_core::test_support::fixture::<T>;
    let lip = c(0.4) + zeros(lap);
    pocketed_by(&[
        (c(-0.3), c(0.8)),
        (c(-0.3), lip),
        (c(-1.0), lip),
        (c(-1.0), c(0.2)),
    ])
}

/// **How far the wall's run and the bore's go together is asked of every
/// member**: over the pocket's lip by less than the band's edge at one end of the
/// box and by more at the other. Red where that reading is passed by.
#[test]
fn a_box_whose_wall_may_lap_the_bores_leaves_it_undecided() {
    let (clean, _) = box_hides_a_refusal!(lapped, (0.6, 0.8), 0.0, 0.0, 20.0);
    assert!(!clean, "nothing open");
}

/// **A lap that no member of the box has past the band leaves nothing**: up to
/// the lip, and over it by less than the band's edge. Red where every
/// undecided lap is kept.
#[test]
fn a_box_whose_wall_laps_the_bores_by_less_than_the_band_finishes() {
    for (lo, hi) in [(-5.0, 0.0), (1.0, 4.0)] {
        let ((rests, record), _) = read_box!(lapped, (0.6, 0.8), 0.0, lo, hi);
        assert!(rests, "{lo} to {hi}");
        assert!(record.escalations.is_empty(), "{lo} to {hi}: {record:?}");
    }
}

/// **A run the wall is shown to hold does not hide one left undecided**: the
/// wall holds the second meeting in the pocket, where the bore has no wall, and
/// may hold it above, where it has. Red where the runs read are handed back
/// without the reading that left the other open.
#[test]
fn a_box_whose_wall_holds_one_run_and_may_hold_another_leaves_it_undecided() {
    let (clean, _) = box_hides_a_refusal!(pocketed, (0.6, 0.8), 0.0, 36.0, 46.0);
    assert!(!clean, "nothing open");
}

/// The bore with a window across the line at `(0.6, 0.8)` over `z` in
/// `[0.45, 0.6]`, and a plug whose edge there runs from `0.2` to `top` eps past the
/// window: one run on the bore's wall below it, and another above it where the
/// top is far enough past.
fn past_a_window<T: Decide + topo::AtRestPolicy + geom_core::Bounds>(top: T) -> (Body<T>, Body<T>) {
    use topo::FinishedBody as _;
    let c = geom_core::test_support::fixture::<T>;
    let at = |x: f64, y: f64| Point2::new(c(x), c(y));
    let on = |z: f64| SketchPlane::xy_at(Point3::new(c(0.0), c(0.0), c(z)));
    let block = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
    let bore = vec![(at(0.0, 1.0), c(1.0)), (at(0.0, -1.0), c(1.0))];
    let loops = vec![bulge_loop(corners(&block)), bulge_loop(bore)];
    let window = corners(&[(0.3, 0.7), (1.6, 0.7), (1.6, 0.9), (0.3, 0.9)]);
    let [host, window] = [
        extruded(on(0.0), loops, c(1.0), tol()),
        extruded(on(0.45), vec![bulge_loop(window)], c(0.15), tol()),
    ]
    .map(|b| topo::finish(Built::of(b), tol()).unwrap());
    let topo::BooleanResult::Body(host) = topo::subtract(&host, &window, tol()).unwrap() else {
        panic!("a window leaves the block");
    };
    let side = corners(&[(0.6, 0.8), (-0.3, 0.8), (-0.3, 0.6), (0.6, 0.6)]);
    let height = c(0.6) - c(0.2) + zeros(top);
    let plug = extruded(on(0.2), vec![bulge_loop(side)], height, tol());
    (host.body.into_body(), plug)
}

/// **A recorded line confirmed on one run leaves another open where a member
/// may run along it**: the edge's records hold for its run below the window, and
/// a member whose edge runs on above the window has a contact there that nothing
/// records, which refuses. The box may finish on the first run, and keeps what
/// it was not read for on the second. Red where the runs' record is dropped once
/// one of them answers.
#[test]
fn a_box_whose_edge_may_run_on_past_a_window_leaves_it_open() {
    use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
    use geom_core::{Interval, Sym};
    let (host, piece) = past_a_window::<f64>(0.0);
    let pose = posed_along(&host, &piece, [0.2, 0.6].map(|z| Point3::new(0.6, 0.8, z)));
    let at = |v| {
        *pose
            .body
            .get_point(pose.body.get_vertex(v).unwrap().point)
            .unwrap()
    };
    let foot = pose.ends.into_iter().find(|&v| at(v).z < 0.3).unwrap();
    // The window's lower rim, which the edge crosses.
    let crosses = |&e: &EdgeKey| {
        let (a, b) = pose.body.edge_vertices(e).unwrap();
        let (p, q) = (at(a), at(b));
        let rim = |p: Point3<f64>| (p.z - 0.45).abs() < 1e-9 && (p.x.hypot(p.y) - 1.0).abs() < 1e-9;
        rim(p) && rim(q) && (p.y - 0.8) * (q.y - 0.8) < 0.0
    };
    let rim = pose.body.edges().map(|(e, _)| e).find(crosses).unwrap();
    let rows = [
        (Cell::Edge(pose.edge), Cell::Face(pose.face)),
        (Cell::Vertex(foot), Cell::Face(pose.face)),
        (
            Cell::Edge(rim.min(pose.edge)),
            Cell::Edge(rim.max(pose.edge)),
        ),
    ];
    fn read<T: Decide + topo::AtRestPolicy>(
        (mut host, piece): (Body<T>, Body<T>),
        rows: &[(Cell, Cell)],
    ) -> (bool, usize) {
        topo::graft_disjoint(&mut host, &piece).unwrap();
        let records = topo::test_support::records(&host, rows.iter().copied());
        let frame = geom_core::k_stats::Bracket::open();
        let read = topo::finish(Built::of(host).recording(records), tol());
        (read.is_ok(), frame.finish().escalations.len())
    }
    let member = |top: f64| read(past_a_window(top), &rows).0;
    let mut hidden = 0;
    for (lo, hi) in [(12.0, 40.0), (19.9, 20.1)] {
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let over = || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("top"));
            let top = Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
            read(past_a_window(top), &rows)
        };
        let (rests, open) = with_session_rules(budget, SymRules::shipped(), over).0;
        let members = [lo, hi].map(member);
        let refuses = members.contains(&false);
        assert!(
            !(rests && open == 0 && refuses),
            "{lo} to {hi} over {members:?}"
        );
        hidden += usize::from(rests && refuses);
    }
    assert!(hidden > 0, "no box finishes over a member that refuses");
}

/// The unit bore, its wall opened by a keyway about `-x` over `z`.
fn keyed_bore((z0, z1): (f64, f64)) -> AtRestBody<f64> {
    let key = over(vec![rect(-1.6, -0.5, -0.8, 0.5)], z0, z1 - z0);
    cut(bore(1.0), key)
}

fn cut(from: Body<f64>, tool: Body<f64>) -> AtRestBody<f64> {
    let [from, tool] = [from, tool].map(|b| topo::finish(Built::of(b), tol()).unwrap());
    boolean_body(topo::subtract(&from, &tool, tol()).unwrap()).body
}

/// A piece whose flat wall runs from the bore's edge to `1.2` of its
/// radius at `170°`, its material above it, less the box `gone`.
fn notched_chord(gone: ([f64; 2], [f64; 2])) -> Body<f64> {
    let to = |r: f64, degrees: f64| {
        (
            r * degrees.to_radians().cos(),
            r * degrees.to_radians().sin(),
        )
    };
    let whole = prism(&[(1.0, 0.0), to(0.5, 136.0), to(1.2, 170.0)]);
    let ([x0, x1], [z0, z1]) = gone;
    let notch = over(vec![rect(x0, -1.0, x1, 1.0)], z0, z1 - z0);
    cut(whole, notch).into_body()
}

/// **A wall past the bore where no wall of the bore stands beside it is
/// clear.** The keyway takes the bore's wall away over `z < 0.5`, where
/// the piece runs out into it; over the bore's wall the piece ends inside
/// the cavity. The wall and the bore's face each hold the second meeting,
/// over no common stretch of the line.
#[test]
fn a_wall_past_the_bore_over_another_stretch_of_the_line_finishes() {
    let host = keyed_bore((0.1, 0.5));
    let piece = notched_chord(([-2.0, -0.7], [0.4, 1.0]));
    let found = gate(&posed(&host, &piece, 1.0), 2);
    assert!(found.is_empty(), "{found:?}");
}

/// **A slight lean off a rod is clear of it, and of a lip over it.** A
/// flat wall leaning a millionth off a rod bends away from it, and the
/// step that would pass a second meeting lands centimetres along the wall,
/// a tenth of a millimetre and more off the rod. It is not through the
/// rod's own wall there; nor, where the rod has a lip standing over a
/// groove, the lip's inner wall on the same cylinder and the lip thinner
/// than the wall stands off it, through the lip.
#[test]
fn a_slight_lean_off_a_rod_finishes() {
    let to = |r: f64, a: f64| Point2::new(r * a.cos(), r * a.sin());
    let arc = |from: f64, to: f64| ((to - from) / 4.0).tan();
    let (root, tip, near, lip) = (0.1, 0.01, 0.005, 1.0 + 3e-5);
    let section = vec![
        (to(1.0, PI), arc(PI, 2.0 * PI + near)),
        (to(1.0, near), 0.0),
        (to(0.9, near), 0.0),
        (to(0.9, root), 0.0),
        (to(1.0, root), arc(root, tip)),
        (to(1.0, tip), 0.0),
        (to(lip, tip), arc(tip, root + 0.05)),
        (to(lip, root + 0.05), 0.0),
        (to(1.0, root + 0.05), arc(root + 0.05, PI)),
    ];
    let lipped = over(vec![bulge_loop(section)], 0.0, 1.0);
    let slight = || dart(0.0, PI / 2.0 - 1e-6);
    rests([
        ("a rod", rod(), slight(), 1.0),
        ("a rod with a lip", lipped, slight(), 1.0),
    ]);
}

/// A round wall from the line to a point `0.6, 0.8` of the bore: the
/// flatter one runs inside the bore, the fuller one is back through it.
#[test]
fn a_round_wall_ending_on_the_bore_reads_where_it_ran() {
    let lens = |bulge: f64| {
        let at = |x, y| Point2::new(x, y);
        let section = vec![
            (at(1.0, 0.0), bulge),
            (at(0.6, 0.8), 0.0),
            (at(0.2, 0.0), 0.0),
        ];
        gate(&posed(&bore(1.0), &piece(bulge_loop(section)), 1.0), 2)
    };
    let found = lens(0.1);
    assert!(found.is_empty(), "inside the bore: {found:?}");
    let found = lens(0.3);
    assert!(
        matches!(found[..], [ValidationError::TouchInterference { .. }]),
        "through it: {found:?}"
    );
}

/// The finding of a pose whose line's side is not decided, on its edge and
/// face.
fn undecided(what: &str, pose: &Pose) -> TouchUnread {
    let found = gate(pose, 2);
    match found[..] {
        [
            ValidationError::FaceThroughEdgeWedgeUndecided {
                edge, face, why, ..
            },
        ] if (edge, face) == (pose.edge, pose.face) => why,
        _ => panic!("{what}: {found:?}"),
    }
}

/// A lean decided over the wall's run whose parting is not: the bore turns
/// back on the wall within the band. And a lean decided only over a run
/// longer than the wall's own.
#[test]
fn a_lean_that_parts_in_band_refuses_undecided() {
    let band = Band::linear(tol()).unwrap();
    let parts = (band.zero() * band.escalate()).sqrt();
    let lean = (2.0 * parts).sqrt();
    let bent = posed(&bore(1.0), &dart(PI / 2.0 + lean, PI), 1.0);
    assert_eq!(undecided("a bore", &bent), TouchUnread::InBand);
    let short = prism(&[(1.0, 0.0), (1.5, 0.0), (1.5, 0.01), (1.0 + parts, 0.01)]);
    let short = posed(&rod(), &short, 1.0);
    assert_eq!(undecided("a short wall", &short), TouchUnread::InBand);
}

/// A round wall leaning into a plate and back out of it overlaps the plate
/// where it dips past the band, and is not clear of it where it dips less.
#[test]
fn a_round_wall_back_through_a_plate_overlaps_it_past_the_band() {
    let band = Band::linear(tol()).unwrap();
    // A rod of radius `r` leaning by `t` dips `r·t²/2`.
    let dipping = |depth: f64| {
        let lean = -PI / 2.0 + (4.0 * depth).sqrt();
        let (x, y) = turned(lean);
        posed(
            &plate(),
            &piece(circle((-0.5 * x, -0.5 * y), 0.5, lean)),
            0.0,
        )
    };
    let deep = dipping(1e3 * band.escalate());
    let found = gate(&deep, 2);
    assert!(
        matches!(found[..], [ValidationError::TouchInterference { .. }]),
        "past the band: {found:?}"
    );
    let shallow = dipping(0.1 * band.zero());
    assert_eq!(undecided("within the band", &shallow), TouchUnread::InBand);
}

/// A loft's straight edge on a rod and on a plate: one of its walls is a
/// spline, whose side nothing reads.
#[test]
fn a_spline_wall_refuses_undecided() {
    let loft = loft_prism_on_nets(tol());
    let line = [-1.0, 1.0].map(|x| Point3::new(x, -1.0, 0.0));
    let plane = sketch_from_axes(
        Point3::new(-2.0, 0.0, 0.0),
        Vec3::unit_y(),
        Vec3::unit_z(),
        tol(),
    );
    let under = |section| extruded(plane, vec![section], 4.0, tol());
    let unreadable = TouchUnread::Curved(CurvedUnread::Unreadable);
    for (what, host) in [
        ("a rod", under(circle((-1.0, -0.5), 0.5, 0.0))),
        ("a plate", under(rect(-3.0, -1.0, 3.0, 0.0))),
    ] {
        let pose = posed_along(&host, &loft, line);
        assert_eq!(undecided(what, &pose), unreadable, "{what}");
    }
}

/// The full census reads a recorded line's sides too, where the edge and
/// the face are two solids'.
#[test]
fn the_census_reads_the_sides_of_a_line_between_two_solids() {
    let crossing = |piece: Body<f64>| {
        let pose = posed(&rod(), &piece, 1.0);
        let checked = validate_pseudomanifold(&pose.body, &recorded(&pose, 2), tol());
        let found = checked.err().unwrap_or_default();
        found.iter().any(|finding| {
            matches!(
                *finding,
                ValidationError::TouchInterference { a: Cell::Edge(edge), b: Cell::Face(face), .. }
                    if (edge, face) == (pose.edge, pose.face)
            )
        })
    };
    assert!(crossing(dart(2.0, 4.0)), "a prism inside the rod");
    assert!(!crossing(dart(-0.5, 0.5)), "a prism outside it");
}

#[test]
fn an_end_no_record_bounds_refuses_the_overlap_unrecorded() {
    let pose = posed(&rod(), &piece(circle((1.5, 0.0), 0.5, 0.0)), 1.0);
    for ends in [0, 1] {
        let found = gate(&pose, ends);
        assert!(
            matches!(
                found[..],
                [ValidationError::UnrecordedContact {
                    contact: CensusContact::EdgeFaceOverlap { edge, face },
                    ..
                }] if (edge, face) == (pose.edge, pose.face)
            ),
            "{ends} of the ends recorded: {found:?}"
        );
    }
}

/// The rod's other wall piece lies on the same carrier and holds no part
/// of the line; the record naming it is stale.
#[test]
fn a_line_outside_the_face_is_stale() {
    let mut pose = posed(&rod(), &piece(circle((1.5, 0.0), 0.5, 0.0)), 1.0);
    let holds = pose.face;
    pose.face = rod()
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            f != holds
                && matches!(
                    pose.body.face_surface(f),
                    Ok(geom::Surface::Cylinder { .. })
                )
        })
        .expect("the rod's wall is two faces");
    let found = gate(&pose, 0);
    assert!(
        matches!(found[..], [ValidationError::StaleContactDeclaration { .. }]),
        "{found:?}"
    );
}

/// The frustum about `y` from radius 1 at `y = 0` to `0.5` at `y = 2`,
/// with a prism of `section` whose edge is its ruling at azimuth 0.7
/// between `y = 0.5` and `y = 1.5`: the section's `x` runs round the
/// cone and its `y` into it.
fn on_a_cone(section: &[(f64, f64)]) -> Pose {
    let profile = [(0.0, 0.0), (1.0, 0.0), (0.5, 2.0), (0.0, 2.0)];
    let cone = revolved_about_y(
        profile.map(|(r, y)| (Point2::new(r, y), 0.0)).to_vec(),
        Revolution::Full,
        tol(),
    );
    let (sin, cos) = 0.7_f64.sin_cos();
    let turn = |p: Vec3<f64>| Vec3::new(p.x * cos + p.z * sin, p.y, p.z * cos - p.x * sin);
    let [top, foot] =
        [(0.625, 1.5), (0.875, 0.5)].map(|(r, y)| Point3::origin() + turn(Vec3::new(r, y, 0.0)));
    let inward = turn(Vec3::new(-2.0, -0.5, 0.0)).normalize();
    let round = turn(Vec3::unit_z());
    // The sketch's normal, `round × inward`, runs down the ruling.
    let plane = sketch_from_axes(top, round, inward, tol());
    let prism = prism_on(plane, corners(section), (top - foot).norm(), tol());
    posed_along(&cone, &prism, [top, foot])
}

/// Where neither wall is tangent to the cone each is read by its lean:
/// clear outside it, overlapping inside it. A wall tangent to it is on a
/// pair of carriers no lane reads the side of, so the record is held on
/// its citation and the body stands at tier 3
/// (`work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`).
#[test]
fn a_line_along_a_cones_ruling_reads_its_walls_lean() {
    let bar = |pose: &Pose| finished(pose, 2).map(|body| body.bar());
    let outside = on_a_cone(&[(0.0, 0.0), (-0.3, -0.3), (0.3, -0.3)]);
    assert_eq!(bar(&outside).ok(), Some(Bar::Tier3Prime), "outside");
    let inside = gate(&on_a_cone(&[(0.0, 0.0), (0.2, 0.2), (-0.2, 0.2)]), 2);
    assert!(
        matches!(inside[..], [ValidationError::TouchInterference { .. }]),
        "inside: {inside:?}"
    );
    let tangent = on_a_cone(&[(0.0, 0.0), (0.0, -0.3), (0.3, -0.3), (0.3, 0.0)]);
    assert_eq!(bar(&tangent).ok(), Some(Bar::Tier3), "a tangent wall");
}

/// **A line record is carried across a cut that divides its face**: a
/// wedge stands on its edge along the whole face, and a tunnel whose ridge
/// reaches the face beside it parts the face in two along the ridge. The
/// wedge's edge is in one of the two, which its record names after.
///
/// `stand` and `ridge` are the two tips, each with the outward normal.
fn a_dividing_cut_carries_the_line(
    what: &str,
    host: Body<f64>,
    [stand, ridge]: [((f64, f64), (f64, f64)); 2],
) {
    let at_rest = |body| topo::test_support::finished("an operand", body, tol());
    // Wedge and tunnel run past the host at both ends. Each is a triangle
    // with its tip on the face and its base `along` the outward normal.
    let triangle = |tip: (f64, f64), normal: (f64, f64), along: f64| {
        let base = |side: f64| {
            (
                tip.0 + along * normal.0 - side * normal.1,
                tip.1 + along * normal.1 + side * normal.0,
            )
        };
        let side = 0.2 * along.signum();
        let section = [tip, base(-side), base(side)];
        at_rest(over(vec![bulge_loop(corners(&section))], -0.5, 2.0))
    };
    let wedge = triangle(stand.0, stand.1, 0.5);
    let both = boolean_body(topo::union(&at_rest(host), &wedge, tol()).unwrap());
    assert_eq!(both.contacts().edge_face().count(), 1, "{what}: standing");
    let tunnel = triangle(ridge.0, ridge.1, -0.5);
    let cut = topo::subtract(&both.body, &tunnel, tol())
        .unwrap_or_else(|e| panic!("{what}: the cut builds: {e:?}"));
    let cut = boolean_body(cut);
    assert_eq!(cut.body.solids().count(), 2, "{what}");
    assert_eq!(cut.contacts().edge_face().count(), 1, "{what}: carried");
}

#[test]
fn a_cut_dividing_a_plates_face_carries_the_line() {
    let up = (0.0, 1.0);
    a_dividing_cut_carries_the_line("a plate", plate(), [((1.0, 0.0), up), ((-1.0, 0.0), up)]);
}

#[test]
fn a_cut_dividing_a_rods_wall_carries_the_line() {
    let tips = [0.6, -0.6].map(|angle| (turned(angle), turned(angle)));
    a_dividing_cut_carries_the_line("a rod", rod(), tips);
}

/// A wedge's edge runs over a pocket in a rod's wall: two runs in the
/// face, each ending inside the edge where the pocket's ring crosses it.
/// Each of those ends is bounded by its own crossing's record alone.
#[test]
fn a_run_ending_at_a_ring_is_bounded_by_that_crossings_record() {
    let at_rest = |body| topo::test_support::finished("an operand", body, tol());
    let pocket = at_rest(over(vec![rect(0.8, -0.1, 1.2, 0.1)], 0.4, 0.2));
    let wedge = [(1.0, 0.0), (1.5, -0.2), (1.5, 0.2)];
    let wedge = at_rest(over(vec![bulge_loop(corners(&wedge))], 0.1, 0.8));
    let pocketed = boolean_body(topo::subtract(&at_rest(rod()), &pocket, tol()).unwrap()).body;
    let both = boolean_body(topo::union(&pocketed, &wedge, tol()).unwrap());
    let rows: Vec<[Cell; 2]> = both
        .contacts()
        .rows()
        .iter()
        .map(|row| row.record.cells())
        .collect();
    let body: &Body<f64> = &both.body;
    let gate = |without: Option<[Cell; 2]>| {
        let kept = rows.iter().filter(|&&row| Some(row) != without);
        let records = topo::test_support::records(body, kept.map(|&[a, b]| (a, b)));
        topo::finish(Built::of(body.clone()).recording(records), tol())
    };
    assert_eq!(gate(None).map(|b| b.bar()).ok(), Some(Bar::Tier3Prime));
    let crossings = rows
        .iter()
        .filter(|row| matches!(row, [Cell::Edge(_), Cell::Edge(_)]));
    let mut read = 0;
    for &crossing in crossings {
        let refused = gate(Some(crossing)).expect_err("an end no record bounds");
        assert!(
            matches!(
                refused.as_slice(),
                [ValidationError::UnrecordedContact {
                    contact: CensusContact::EdgeFaceOverlap { .. },
                    ..
                }]
            ),
            "{refused:?}"
        );
        read += 1;
    }
    assert_eq!(read, 2, "the ring crosses the edge twice: {rows:?}");
}
