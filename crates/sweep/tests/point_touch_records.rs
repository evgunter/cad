//! **A point touch is read where its carriers touch** (`crates/topo/README.md`
//! C3): a ball resting on a slab's face, on another ball, or on a slab's
//! edge. Each body is the two solids grafted side by side with one
//! record of the touching cells, and tier 3′ reads that record: the
//! touch point on the carriers' closed-form lane, coincident within ε,
//! strictly inside both cells, `κ_rel` definitely positive.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_core::{Band, Bounds, Decide, Interval, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{ball_poled_y, brick, extruded, finished, sketch_from_axes};
use topo::construction::Construct;
use topo::{
    AtRestBody, AtRestPolicy, Body, BooleanResult, Cell, ContactRecords, EdgeKey, StaleDeclaration,
    ValidationError, VertexKey,
};

use crate::line_contact_support::circle;

fn tol() -> Tol {
    Tol::witness()
}

/// `a` with `b` grafted beside it, and `b`'s sphere faces in `a`'s keys.
fn graft(mut a: Body<f64>, b: &Body<f64>) -> (Body<f64>, Vec<topo::FaceKey>) {
    let keys = topo::graft_disjoint_all_keyed(&mut a, b).unwrap();
    let spheres = b
        .faces()
        .filter(|(fk, _)| b.face_surface(*fk).unwrap().kind() == SurfaceKind::Sphere)
        .map(|(k, _)| keys.face(k).unwrap())
        .collect();
    (a, spheres)
}

/// The face of `body` on the plane z = `z`, outward up.
fn top(body: &Body<f64>, z: f64) -> topo::FaceKey {
    body.faces()
        .find(|(fk, _)| {
            matches!(body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if frame.axis().z.abs() > 0.5 && (frame.origin().z - z).abs() < 1e-12)
        })
        .map(|(k, _)| k)
        .unwrap()
}

/// What tier 3′ says of the one record of `x` and `y`.
#[derive(Debug, PartialEq, Eq)]
enum Read {
    /// No finding on the record.
    Confirmed,
    /// The record's stale finding, alone.
    Stale,
    /// Escalations only.
    Escalated,
    /// Typed refusals only.
    Unsupported,
}

/// The record's reading among tier 3′'s findings, read exactly: beside
/// it the census reports two solids' curved faces in reach undecidable
/// whatever the record (RESTREAD's row), and any other finding panics.
fn read(body: &Body<f64>, x: Cell, y: Cell) -> Read {
    let mine = findings(body, &[(x, y)]);
    let all = |f: fn(&ValidationError) -> bool| !mine.is_empty() && mine.iter().all(f);
    match mine.as_slice() {
        [] => Read::Confirmed,
        [ValidationError::StaleContactDeclaration { .. }] => Read::Stale,
        _ if all(|e| matches!(e, ValidationError::CensusEscalated { .. })) => Read::Escalated,
        _ if all(|e| matches!(e, ValidationError::CensusUnsupported { .. })) => Read::Unsupported,
        _ => panic!("findings beside the record's reading: {mine:?}"),
    }
}

/// Each record of a ball's faces against `cell`, sorted.
fn reads(body: &Body<f64>, balls: &[topo::FaceKey], cell: Cell) -> Vec<String> {
    let mut out: Vec<String> = balls
        .iter()
        .map(|&f| format!("{:?}", read(body, Cell::Face(f), cell)))
        .collect();
    out.sort();
    out
}

fn slab() -> Body<f64> {
    brick::<f64>((0.0, 4.0), (0.0, 4.0), (0.0, 1.0), tol())
}

/// A half-unit ball whose bottom is `lift` above the slab's top face at
/// (2, 2, 1): touching, the ball's one sphere face's record is
/// confirmed; lifted half a metre, or sunk five centimetres (the sphere
/// crossing the plane), it is stale; lifted 3ε, it escalates. Red where the census has no sphere–plane lane
/// (every record refused typed).
#[test]
fn a_ball_on_a_slab_face_is_read_at_its_touch_point() {
    let eps = tol().eps();
    for (what, lift, want) in [
        ("touching", 0.0, ["Confirmed"]),
        ("half a metre up", 0.5, ["Stale"]),
        ("sunk 5 cm", -0.05, ["Stale"]),
        ("3ε up", 3.0 * eps, ["Escalated"]),
    ] {
        let ball = ball_poled_y(0.5, Vec3::new(2.0, 2.0, 1.5 + lift), tol());
        let (body, balls) = graft(slab(), &ball);
        let face = top(&body, 1.0);
        assert_eq!(reads(&body, &balls, Cell::Face(face)), want, "{what}");
    }
}

/// The pairs of `fa` and `fb`'s faces, each read, sorted.
fn pair_reads(body: &Body<f64>, fa: &[topo::FaceKey], fb: &[topo::FaceKey]) -> Vec<String> {
    let mut got: Vec<String> = fa
        .iter()
        .flat_map(|&x| fb.iter().map(move |&y| (x, y)))
        .map(|(x, y)| format!("{:?}", read(body, Cell::Face(x), Cell::Face(y))))
        .collect();
    got.sort();
    got
}

/// Two half-unit balls touching at (2, 2, 2): their one pair of faces
/// holds the point and is confirmed. (Each ball's seam meridian runs
/// through its +x side, so the point is put on z.)
#[test]
fn two_balls_touching_are_read_at_their_touch_point() {
    let a = ball_poled_y(0.5, Vec3::new(2.0, 2.0, 1.5), tol());
    let b = ball_poled_y(0.5, Vec3::new(2.0, 2.0, 2.5), tol());
    let (body, fa) = graft(Body::new(), &a);
    let (body, fb) = graft(body, &b);
    let fa: Vec<_> = fa.into_iter().filter(|f| !fb.contains(f)).collect();
    assert_eq!(
        pair_reads(&body, &fa, &fb),
        ["Confirmed"],
        "the one pair of faces holds the touch point"
    );
}

/// A ball of radius 0.25 in a unit ball's cavity in a block, touching
/// the cavity's wall from inside at (2, 2, 2.5): one pair of the two
/// spheres' faces holds the point and is confirmed, the rest stale.
#[test]
fn a_ball_touching_its_cavity_from_inside_is_read_at_its_touch_point() {
    let block = finished(
        "the block",
        brick::<f64>((0.0, 4.0), (0.0, 4.0), (0.0, 3.0), tol()),
        tol(),
    );
    let hollow = ball_poled_y(1.0, Vec3::new(2.0, 2.0, 1.5), tol());
    let cavity = match topo::subtract(&block, &finished("the hollow", hollow, tol()), tol()) {
        Ok(topo::BooleanResult::Body(b)) => b.body.into_body(),
        other => panic!("the block less the hollow: {:?}", other.map(|_| ())),
    };
    let ball = ball_poled_y(0.25, Vec3::new(2.0, 2.0, 2.25), tol());
    let walls: Vec<_> = cavity
        .faces()
        .filter(|(fk, _)| cavity.face_surface(*fk).unwrap().kind() == SurfaceKind::Sphere)
        .map(|(k, _)| k)
        .collect();
    let (body, fb) = graft(cavity, &ball);
    let mut want = vec!["Confirmed"];
    want.resize(walls.len() * fb.len(), "Stale");
    assert_eq!(pair_reads(&body, &walls, &fb), want);
}

/// A half-unit ball touching the slab's top face at the face's
/// boundary: on its edge x = 0 and at its corner the record is stale
/// (the point is not inside the face); 3ε inside the edge it escalates
/// where the band is wider than 3ε.
#[test]
fn a_ball_touching_a_slab_face_at_its_boundary_is_read_there() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let (eps, k) = (band.zero(), band.k());
    let near = if k > 3.0 { "Escalated" } else { "Confirmed" };
    for (what, (x, y), want) in [
        ("on the face's edge", (0.0, 2.0), ["Stale"]),
        ("at the face's corner", (0.0, 0.0), ["Stale"]),
        ("3ε inside the face's edge", (3.0 * eps, 2.0), [near]),
    ] {
        let ball = ball_poled_y(0.5, Vec3::new(x, y, 1.5), tol());
        let (body, balls) = graft(slab(), &ball);
        let face = top(&body, 1.0);
        assert_eq!(reads(&body, &balls, Cell::Face(face)), want, "{what}");
    }
}

/// A half-unit ball resting on the slab's top edge along y = 0, its
/// centre off the slab at 45°: the record of its one sphere face and
/// that edge, which hold (2, 0, 1), is confirmed.
#[test]
fn a_ball_on_a_slab_edge_is_read_at_its_touch_point() {
    let h = 0.5 / 2.0_f64.sqrt();
    let ball = ball_poled_y(0.5, Vec3::new(2.0, -h, 1.0 + h), tol());
    let (body, balls) = graft(slab(), &ball);
    let edge = edge_between(
        &body,
        Point3::new(0.0, 0.0, 1.0),
        Point3::new(4.0, 0.0, 1.0),
    );
    assert_eq!(reads(&body, &balls, Cell::Edge(edge)), ["Confirmed"]);
}

/// Tier 3′'s findings on `body` beside `pairs`' records.
fn all_findings(body: &Body<f64>, pairs: &[(Cell, Cell)]) -> Vec<ValidationError> {
    topo::validate_pseudomanifold(body, &records(body, pairs), tol())
        .err()
        .unwrap_or_default()
}

/// [`all_findings`], but for the pairs in reach that it leaves unread, which
/// [`unread`] names.
fn findings(body: &Body<f64>, pairs: &[(Cell, Cell)]) -> Vec<ValidationError> {
    let mut found = all_findings(body, pairs);
    found.retain(|e| !matches!(e, ValidationError::CensusUndecidable { .. }));
    found
}

/// The pairs that [`all_findings`] leaves unread: two faces by the kinds of
/// their carriers, two solids as such.
fn unread(body: &Body<f64>, pairs: &[(Cell, Cell)]) -> Vec<String> {
    let kind = |x: topo::EntityId| match x {
        topo::EntityId::Face(f) => format!("{:?}", body.face_surface(f).unwrap().kind()),
        topo::EntityId::Solid(_) => "Solid".to_owned(),
        x => format!("{x:?}"),
    };
    let mut out: Vec<_> = (all_findings(body, pairs).iter())
        .filter_map(|e| match e {
            ValidationError::CensusUndecidable { a, b, .. } => {
                let mut pair = [kind(*a), kind(*b)];
                pair.sort();
                Some(pair.join("-"))
            }
            _ => None,
        })
        .collect();
    out.sort();
    out
}

/// How far along a curve that bends as a half-unit circle a touch can be from
/// a point of it that stands within ε: from on the point to nearly the
/// farthest, as the point's height.
fn heights_within() -> [f64; 5] {
    let e = tol().eps();
    [0.0, 6.0 * e * e, 60.0 * e * e, 0.1 * e, 0.9 * e]
}

/// **A touch beside a corner on record is that corner's for the whole gate**
/// (C5's end rule): a disc on its rim, whose lowest point is up to a few
/// hundred ε from the rim's corner, is asked for the corner's record alone and
/// is sound with it. Past the band the touch is the edge's own, and its
/// corner's record clears nothing. The two solids are left unread with their
/// faces and are read once those are: no reading of their own holds them.
///
/// Mutant: the edge's record is asked for unless the lowest point is at the
/// corner itself, red: two faces and the solids are left unread, and a record
/// of the edge would be stale.
#[test]
fn a_disc_beside_its_corner_is_sound_with_the_corner_on_record() {
    let faces = ["Cylinder-Plane", "Plane-Plane", "Solid-Solid"];
    for height in heights_within() {
        let (body, _, end) = disc_on_its_rim(|_| (2.0, 2.0), height);
        let corner = (Cell::Vertex(end), Cell::Face(top(&body, 1.0)));
        let asked: Vec<_> = (all_findings(&body, &[]).iter())
            .filter_map(topo::census_contact_row)
            .collect();
        assert_eq!(asked.len(), 1, "{height:e}: {asked:?}");
        assert!(!unread(&body, &[]).is_empty(), "{height:e}: off the record");
        assert_eq!(all_findings(&body, &[corner]), [], "{height:e}");
    }
    let (body, arc, end) = disc_on_its_rim(|_| (2.0, 2.0), End::Off.height());
    let top = Cell::Face(top(&body, 1.0));
    assert_eq!(unread(&body, &[(Cell::Vertex(end), top)]), faces);
    assert_eq!(all_findings(&body, &[(Cell::Edge(arc), top)]), []);
}

/// A ball standing on the slab's top, its pole `height` over its lowest point
/// and towards `(x, y)` of it, and the pole.
fn ball_beside_its_pole(height: f64, (x, y): (f64, f64)) -> (Body<f64>, VertexKey) {
    // The pole stands r·(1 − cos) over the lowest point.
    let lean = 2.0 * height.sqrt();
    let pole = Vec3::new(lean * x, lean * y, 1.0);
    let centre = Vec3::new(2.0, 2.0, 1.5);
    let ball = sweep::test_support::ball_poled(0.5, centre, pole, tol());
    let (body, _) = graft(slab(), &ball);
    let low = Point3::new(2.0 - 0.5 * lean * x, 2.0 - 0.5 * lean * y, 1.0);
    let near = |p: Point3<f64>| (p - low).norm();
    let (end, _) = (body.vertex_points())
        .min_by(|a, b| near(a.1).total_cmp(&near(b.1)))
        .unwrap();
    (body, end)
}

/// **So is a touch inside a face beside its corner**: a ball whose pole is
/// up to a few hundred ε from its lowest point.
///
/// Mutant: a lowest point inside the face is never on record, red.
#[test]
fn a_ball_beside_its_pole_is_sound_with_the_pole_on_record() {
    let e = tol().eps();
    // A half-unit ball is `along²` over its lowest point, `along` from it.
    let steps = [1.0, 5.0, 50.0].map(|along: f64| (along * e).powi(2));
    for height in heights_within().into_iter().chain(steps) {
        for towards in [(1.0, 0.0), (0.0, 1.0), (0.6, 0.8)] {
            let (body, end) = ball_beside_its_pole(height, towards);
            let corner = (Cell::Vertex(end), Cell::Face(top(&body, 1.0)));
            let what = format!("{height:e} towards {towards:?}");
            let off = unread(&body, &[]);
            assert_eq!(off, ["Plane-Sphere", "Solid-Solid"], "{what}: no record");
            assert_eq!(all_findings(&body, &[corner]), [], "{what}");
        }
    }
}

/// **A corner on record holds no touch that the band does not join to it, and
/// none with another face**: a ball whose pole is on record and past the band,
/// and one whose pole is on record with the slab's bottom.
///
/// Mutant: a lowest point is held wherever anything is on record, red: the
/// ball is read with its pole past the band.
#[test]
fn a_ball_is_not_held_by_a_corner_past_the_band_or_of_another_face() {
    let left = ["Plane-Sphere", "Solid-Solid"];
    let (body, end) = ball_beside_its_pole(End::Off.height(), (0.0, 1.0));
    let far = (Cell::Vertex(end), Cell::Face(top(&body, 1.0)));
    assert_eq!(unread(&body, &[far]), left, "past the band");
    let (body, end) = ball_beside_its_pole(End::On.height(), (0.0, 1.0));
    let floor = body.faces().map(|(f, _)| f).find(|&f| {
        matches!(body.face_surface(f).unwrap(), geom::Surface::Plane { frame, .. }
            if frame.origin().z.abs() < 1e-9 && frame.axis().z.abs() > 0.9)
    });
    let other = (Cell::Vertex(end), Cell::Face(floor.unwrap()));
    assert_eq!(unread(&body, &[other]), left, "with the slab's bottom");
}

/// **A corner on record clears its own touch and no other of the same face**:
/// a plate on two round feet, leaning, the one foot's lowest point beside a
/// corner and the other's far from any.
///
/// Mutant: a corner on record holds every lowest point of the wall, red.
#[test]
fn a_corner_holds_the_touch_beside_it_and_not_the_next_foots() {
    let r = 0.4;
    // How far past the corner the first foot's lowest point is, in radians.
    let past = angle_past_the_end(End::On.height());
    let up = Vec3::new(0.0, 0.6, 0.8);
    let plane = sketch_from_axes(
        Point3::new(2.0, 2.0, 1.0) + up * r,
        Vec3::unit_x(),
        up,
        tol(),
    );
    let half = core::f64::consts::FRAC_PI_2;
    let on_foot = |a: f64| (-0.5 + r * a.cos(), r * a.sin());
    let outline = [
        ((-0.9, 0.0), 0.0),
        (on_foot(-half - past), ((half + past) / 4.0).tan()),
        ((-0.1, 0.0), 0.0),
        ((0.1, 0.0), 1.0),
        ((0.9, 0.0), 0.0),
        ((0.9, 1.0), 0.0),
        ((-0.9, 1.0), 0.0),
    ]
    .map(|((x, y), b)| (Point2::new(x, y), b));
    let feet = extruded(plane, vec![bulge_loop(outline.to_vec())], 0.25, tol());
    let (body, _) = graft(slab(), &feet);
    let at = |(x, y): (f64, f64)| Point3::new(2.0, 2.0, 1.0) + up * (r + y) + Vec3::unit_x() * x;
    let slab = Cell::Face(top(&body, 1.0));
    let corner = (
        Cell::Vertex(vertex_at(&body, at(on_foot(-half - past)))),
        slab,
    );
    let next = edge_between(&body, at((0.1, 0.0)), at((0.9, 0.0)));
    let next = (Cell::Edge(next), slab);
    let wall_and_end = ["Cylinder-Plane", "Plane-Plane", "Solid-Solid"];
    assert_eq!(unread(&body, &[corner]), wall_and_end, "the next foot's");
    assert_eq!(unread(&body, &[next]), wall_and_end, "the corner's");
    assert_eq!(all_findings(&body, &[corner, next]), []);
}

fn vertex_at(body: &Body<f64>, p: Point3<f64>) -> VertexKey {
    let (v, at) = body
        .vertex_points()
        .min_by(|(_, a), (_, b)| (*a - p).norm().total_cmp(&(*b - p).norm()))
        .unwrap();
    assert!((at - p).norm() < 1e-9, "no vertex at {p:?}: {at:?}");
    v
}

fn edge_between(body: &Body<f64>, p: Point3<f64>, q: Point3<f64>) -> EdgeKey {
    let (a, b) = (vertex_at(body, p), vertex_at(body, q));
    let ends = |k| <[_; 2]>::from(body.edge_vertices(k).unwrap());
    let mut edges = body.edges().map(|(k, _)| k);
    edges
        .find(|&k| ends(k) == [a, b] || ends(k) == [b, a])
        .unwrap()
}

/// How far an edge that touches a face stands off it at its near end.
#[derive(Clone, Copy, Debug)]
enum End {
    /// Within ε, though the touch is many ε along the edge from it.
    On,
    /// In the band's gap.
    Gap,
    /// Past the band.
    Off,
}

impl End {
    const ALL: [Self; 3] = [Self::On, Self::Gap, Self::Off];

    fn height(self) -> f64 {
        let band = Band::linear(tol()).unwrap();
        match self {
            Self::On => 0.1 * band.zero(),
            Self::Gap => band.zero() * band.k().sqrt(),
            Self::Off => 20.0 * band.escalate(),
        }
    }
}

/// How far round the disc's rim from an end that stands `height` off its
/// touch is.
fn angle_past_the_end(height: f64) -> f64 {
    (2.0 * height / (0.8 * 0.5)).sqrt()
}

/// The half-unit disc standing on the slab's top on its tilted rim, its
/// lowest point at `foot` along the top, and the rim's arc that touches the
/// top `along` past its end, a seam of the disc, which stands `height` off.
/// On the top's edge y = 0 the disc leans out over the slab's side. Answers
/// the arc and its end.
fn disc_on_its_rim(
    foot: impl Fn(f64) -> (f64, f64),
    height: f64,
) -> (Body<f64>, EdgeKey, VertexKey) {
    let r = 0.5;
    let along = r * angle_past_the_end(height);
    let (x, y) = foot(along);
    let up = Vec3::new(0.0, if y > 0.0 { 0.6 } else { -0.6 }, 0.8);
    let centre = Point3::new(x, y, 1.0) + up * r;
    let plane = sketch_from_axes(centre, Vec3::unit_x(), up, tol());
    let seam = -core::f64::consts::FRAC_PI_2 - along / r;
    let disc = extruded(plane, vec![circle((0.0, 0.0), r, seam)], 0.25, tol());
    let (body, _) = graft(slab(), &disc);
    let rim = |a: f64| centre + (Vec3::unit_x() * a.cos() + up * a.sin()) * r;
    let end = vertex_at(&body, rim(seam));
    let other = vertex_at(&body, rim(seam + core::f64::consts::PI));
    let arc = body
        .edges()
        .find(|&(k, e)| {
            let ends = <[_; 2]>::from(body.edge_vertices(k).unwrap());
            let curve = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
            let (a, b) = curve.params();
            ends.contains(&end)
                && ends.contains(&other)
                && (curve.carrier().eval(0.5 * (a + b)) - rim(seam + 0.5 * core::f64::consts::PI))
                    .norm()
                    < 1e-9
        })
        .unwrap()
        .0;
    (body, arc, end)
}

/// **A touch that a run on the face joins to the edge's end is the end
/// vertex's** (C5's end rule): the vertex's record alone answers for it,
/// and an edge–face record of it is stale. An end past the band leaves the
/// touch the edge's own, and one in the band's gap escalates. A straight
/// edge on a ball, and an arc on a plane.
///
/// Mutant: the touch read again at its own place by its chord to the ends,
/// red: the edge's record is confirmed at an end on the face.
#[test]
fn a_touch_joined_to_an_edges_end_is_the_end_vertexs() {
    for at in End::ALL {
        let h = 0.5 / 2.0_f64.sqrt();
        let along = at.height().sqrt();
        let ball = ball_poled_y(0.5, Vec3::new(4.0 - along, -h, 1.0 + h), tol());
        let (body, balls) = graft(slab(), &ball);
        let (near, far) = (Point3::new(4.0, 0.0, 1.0), Point3::new(0.0, 0.0, 1.0));
        let line = (edge_between(&body, near, far), balls[0]);
        let on_ball = (vertex_at(&body, near), line, body);
        let (body, arc, end) = disc_on_its_rim(|_| (2.0, 2.0), at.height());
        let top = top(&body, 1.0);
        for (what, (vertex, (edge, face), body)) in
            [("the ball", on_ball), ("the disc", (end, (arc, top), body))]
        {
            let by_vertex = [(Cell::Vertex(vertex), Cell::Face(face))];
            let by_edge = [(Cell::Edge(edge), Cell::Face(face))];
            let of_vertex = findings(&body, &by_vertex);
            let of_edge = findings(&body, &by_edge);
            // What is left unread, which `findings` drops: nothing about the
            // disc with the touch on record. The ball leans over the slab's
            // edge, and is read against the plane of the top beside it.
            let (curved, disc) = match what {
                "the ball" => ("Plane-Sphere", false),
                _ => ("Cylinder-Plane", true),
            };
            let left = |curved_pairs: usize| {
                let mut left = vec![curved; curved_pairs];
                left.extend(disc.then_some("Plane-Plane"));
                left.extend(["Solid-Solid"]);
                left
            };
            let (vertexs, edges) = match (at, disc) {
                (End::On, true) => (vec![], left(2)),
                (End::Gap, true) => (left(2), left(2)),
                (End::Off, true) => (left(1), vec![]),
                (End::On | End::Gap, false) => (left(3), left(3)),
                (End::Off, false) => (left(2), left(2)),
            };
            assert_eq!(unread(&body, &by_vertex), vertexs, "{what}, its end {at:?}");
            assert_eq!(unread(&body, &by_edge), edges, "{what}, its end {at:?}");
            let stale = |e: &ValidationError| {
                matches!(e, ValidationError::StaleContactDeclaration {
                    declaration: StaleDeclaration::EdgeFace { edge: k, face: f },
                } if (*k, *f) == (edge, face))
            };
            let in_band =
                |e: &ValidationError| matches!(e, ValidationError::CensusEscalated { .. });
            let what = format!("{what}, its end {at:?}");
            match at {
                End::On => {
                    assert_eq!(of_vertex, [], "{what}: the vertex's record");
                    assert!(of_edge.iter().any(stale), "{what}: {of_edge:?}");
                }
                End::Gap => {
                    assert!(of_edge.iter().any(in_band), "{what}: {of_edge:?}");
                    assert!(!of_edge.iter().any(stale), "{what}: {of_edge:?}");
                    assert!(of_vertex.iter().any(in_band), "{what}: {of_vertex:?}");
                }
                End::Off => {
                    assert_eq!(of_edge, [], "{what}: the edge's record");
                    let stale = ValidationError::StaleContactDeclaration {
                        declaration: StaleDeclaration::VertexOnFace { vertex, face },
                    };
                    assert!(of_vertex.contains(&stale), "{what}: {of_vertex:?}");
                }
            }
        }
    }
}

/// **Where the run passes over the face's boundary, the touch is that
/// boundary's** (C5: the span is split there, and each piece's end owns
/// what its own run joins), whichever side of it the touch falls on: the
/// record of the two edges alone answers, and the edge–face one is stale.
///
/// Mutant: as above, red where the touch falls inside the face.
#[test]
fn a_touch_whose_run_passes_over_the_faces_edge_is_that_edges() {
    for (what, side) in [("inside", 0.5), ("outside", -0.5)] {
        let (body, arc, _) = disc_on_its_rim(|along| (side * along, 2.0), End::On.height());
        let top = top(&body, 1.0);
        let (p, q) = (Point3::new(0.0, 0.0, 1.0), Point3::new(0.0, 4.0, 1.0));
        let bound = edge_between(&body, p, q);
        let edges = (Cell::Edge(arc), Cell::Edge(bound));
        assert_eq!(findings(&body, &[edges]), [], "the touch {what} the face");
        let stale = ValidationError::StaleContactDeclaration {
            declaration: StaleDeclaration::EdgeFace {
                edge: arc,
                face: top,
            },
        };
        let both = findings(&body, &[edges, (Cell::Edge(arc), Cell::Face(top))]);
        assert_eq!(both, [stale], "the touch {what} the face");
    }
}

/// A scalar the operations' rows are run at.
trait Scalar: Decide + Bounds + AtRestPolicy<Finished = AtRestBody<Self>> {}

impl<T: Decide + Bounds + AtRestPolicy<Finished = AtRestBody<T>>> Scalar for T {}

/// Half a unit disc's piece over the arc from `lo` to `hi` along the rim
/// from its lowest point, standing on its tilted rim on the slab's top at
/// (2, 2, 1): the arc, and straight up from its ends to the centre's
/// height.
fn piece<T: Scalar>(lo: f64, hi: f64) -> AtRestBody<T> {
    let f = T::from_f64;
    let r = 0.5;
    let up = Vec3::new(f(0.0), f(0.6), f(0.8));
    let centre = Point3::new(f(2.0), f(2.0), f(1.0)) + up * f(r);
    let at = |a: f64| (r * (a / r).sin(), -r * (a / r).cos());
    let (p, q) = (at(lo), at(hi));
    let bulge = ((hi - lo) / r / 4.0).tan();
    let outline = [(p, bulge), (q, 0.0), ((q.0, 0.0), 0.0), ((p.0, 0.0), 0.0)]
        .map(|((x, y), b)| (Point2::new(f(x), f(y)), f(b)));
    let plane = sketch_from_axes(centre, Vec3::unit_x(), up, tol());
    let made = extruded(plane, vec![bulge_loop(outline.to_vec())], f(0.25), tol());
    finished("the disc's piece", made, tol())
}

fn block<T: Scalar>(x: (f64, f64), z: (f64, f64)) -> AtRestBody<T> {
    finished("the block", brick::<T>(x, (-3.0, 7.0), z, tol()), tol())
}

fn slab_at_rest<T: Scalar>() -> AtRestBody<T> {
    let slab = brick::<T>((0.0, 4.0), (0.0, 4.0), (0.0, 1.0), tol());
    finished("the slab", slab, tol())
}

/// How far along the rim from its touch it stands a tenth of ε off.
fn within_eps() -> f64 {
    (2.0 * 0.5 * End::On.height() / 0.8).sqrt()
}

fn made<T: Scalar>(
    what: &str,
    r: Result<BooleanResult<T>, topo::BooleanError>,
) -> topo::BooleanBody<T> {
    match r {
        Ok(BooleanResult::Body(b)) => b,
        other => panic!("{what}: {:?}", other.map(|_| "no body")),
    }
}

/// The records of `b`, each cell but a face by where its vertices stand
/// along x from the touch, in units of [`within_eps`].
fn held<T: Scalar>(b: &topo::BooleanBody<T>) -> Vec<String> {
    let at = |v: VertexKey| {
        let (_, p) = b.body.vertex_points().find(|(k, _)| *k == v).unwrap();
        (p.x.ends().unwrap().hi() - 2.0) / within_eps()
    };
    let cell = |c: Cell| match c {
        Cell::Vertex(v) => format!("vertex {:.1}", at(v)),
        Cell::Edge(e) => {
            let mut ends = <[_; 2]>::from(b.body.edge_vertices(e).unwrap()).map(at);
            ends.sort_by(f64::total_cmp);
            format!("edge {:.1} {:.1}", ends[0], ends[1])
        }
        Cell::Face(_) => "face".into(),
    };
    let rows = b.contacts().rows().iter();
    let mut out: Vec<_> = rows
        .map(|r| r.record.cells().map(cell).join(", "))
        .collect();
    out.sort();
    out
}

/// **An end that a join takes away hands its touch to the joined edge's
/// end** (C5's end rule), and not to the edge: a disc's piece in two, their
/// arcs meeting within ε of the slab and past the touch or short of it, is
/// joined on the slab into one arc whose own end is within ε of it.
///
/// Mutant: the carry lands the dissolved vertex's record on the joined arc
/// unread, red: the union refuses its own record as stale.
fn a_join_hands_the_touch_on<T: Scalar>() {
    let s = within_eps();
    for (v, w) in [(-0.9, 1.0), (-0.5, 1.0), (-0.5, 0.5)] {
        let what = format!("the pieces meet at {v}, the arc ends at {w}");
        let past = block((2.0 + w * s, 6.0), (-4.0, 4.0));
        let right = made(&what, topo::subtract(&piece::<T>(v * s, 0.4), &past, tol()));
        let left = topo::union(&slab_at_rest::<T>(), &piece(-0.4, v * s), tol());
        let left = made(&what, left);
        assert_eq!(held(&left), [format!("vertex {v:.1}, face")], "{what}");
        let both = made(&what, topo::union(&left.body, &right.body, tol()));
        assert_eq!(held(&both), [format!("vertex {w:.1}, face")], "{what}");
    }
}

#[test]
fn a_join_hands_the_touch_on_f64() {
    a_join_hands_the_touch_on::<f64>();
}

#[test]
fn a_join_hands_the_touch_on_interval() {
    a_join_hands_the_touch_on::<Interval>();
}

/// **A cut through an arc's run to its touch leaves the touch to the end
/// it cuts**: the disc's piece and the slab cut off square together within
/// ε of the touch, by a subtraction and by an intersection, hold it as the
/// arc's new end on the slab's new edge, and hold no record of the arc.
///
/// Mutant: the census's edge–face reading placing the touch again by its
/// chord to the ends, red: the cut arc's record is confirmed beside its
/// end's. The carry's reading of a grown cell off, green: a cut reads its
/// pieces whatever they grew into.
fn a_cut_takes_the_touch_from_the_arc<T: Scalar>() {
    let s = within_eps();
    let whole = topo::union(&slab_at_rest::<T>(), &piece(-0.4, 0.4), tol());
    let whole = made("the piece on the slab", whole);
    let [arc] = held(&whole).try_into().unwrap();
    assert!(arc.starts_with("edge") && arc.ends_with("face"), "{arc}");
    let z = (-4.0, 4.0);
    for (what, cut) in [
        (
            "less what is past the cut",
            topo::subtract(&whole.body, &block((2.0 + s, 6.0), z), tol()),
        ),
        (
            "what is short of the cut",
            topo::intersect(&whole.body, &block((-2.0, 2.0 + s), z), tol()),
        ),
    ] {
        let cut = made(what, cut);
        assert_eq!(held(&cut), ["vertex 1.0, edge 1.0 1.0"], "{what}");
    }
}

#[test]
fn a_cut_takes_the_touch_from_the_arc_f64() {
    a_cut_takes_the_touch_from_the_arc::<f64>();
}

#[test]
fn a_cut_takes_the_touch_from_the_arc_interval() {
    a_cut_takes_the_touch_from_the_arc::<Interval>();
}

fn records(body: &Body<f64>, pairs: &[(Cell, Cell)]) -> ContactRecords {
    let cited = |&(x, y): &(Cell, Cell)| {
        topo::Cited::new(
            topo::Contact::new(body, x, y).unwrap(),
            topo::Cites::decided(0),
        )
    };
    pairs.iter().map(cited).collect()
}

/// `arc` of [`disc_on_its_rim`] split `times` as far from its end as its
/// touch is: the piece at the end, and the splitting vertex.
fn split_past_the_end(
    body: &mut Body<f64>,
    (arc, end): (EdgeKey, VertexKey),
    height: End,
    times: f64,
) -> (EdgeKey, VertexKey) {
    let ends = |body: &Body<f64>, e| <[_; 2]>::from(body.edge_vertices(e).unwrap());
    let curve = body.get_curve_geom(body.get_edge(arc).unwrap().curve);
    let (t0, t1) = curve.unwrap().certified().unwrap().params();
    let past = times * angle_past_the_end(height.height());
    let from_start = ends(body, arc)[0] == end;
    let at = if from_start { t0 + past } else { t1 - past };
    let vertex = body.split_edge(arc, at, tol()).unwrap().vertex;
    let mut edges = body.edges().map(|(e, _)| e);
    let near = edges.find(|&e| {
        let ends = ends(body, e);
        ends.contains(&end) && ends.contains(&vertex)
    });
    (near.unwrap(), vertex)
}

/// The merge of `body`, which joins the edges at `vertex`: the joined edge,
/// and `records` carried.
fn merged(
    body: &mut Body<f64>,
    vertex: VertexKey,
    records: &ContactRecords,
) -> (EdgeKey, ContactRecords) {
    let merged = body.merge_coplanar_faces(tol()).unwrap();
    let joined = topo::joined_cell(&merged.joins, Cell::Vertex(vertex));
    let Cell::Edge(arc) = joined else {
        panic!("the splitting vertex is joined away: {joined:?}");
    };
    let band = Band::linear(tol()).unwrap();
    let region = Some(topo::RegionLane::certified());
    let carried = merged.carry_contacts(records, body, band, region);
    (arc, carried.unwrap())
}

fn pairs(records: &ContactRecords) -> Vec<topo::Contact> {
    records.rows().iter().map(|r| r.record).collect()
}

/// **Every op's lineage places a restated touch by the end rule**, shown at
/// the merge's door: the disc's arc is split near its touch, on the slab's
/// top or its edge, and joined again by the merge. The record is the
/// splitting vertex's where that is at the touch, and where the split is
/// past the touch it is the piece's own that holds it. It lands on the
/// cells that own the touch: the arc's where its end stands off the slab,
/// the end vertex's where it is within ε, and the arc's with the edge it
/// crosses where the run to the end passes over the top's boundary.
///
/// Mutants: the carry reads no grown cell, red on each row whose end is
/// within ε of the slab; it reads only an image larger than the record's
/// cell, red on those from the piece's own record.
#[test]
fn a_merge_that_joins_an_arc_leaves_its_touch_to_the_cells_that_own_it() {
    let in_top = |_| (2.0, 2.0);
    let on_edge = |_| (2.0, 0.0);
    let over = |along: f64| (0.5 * along, 2.0);
    let over_the_corner = |along: f64| (0.5 * along, 0.0);
    type Foot = fn(f64) -> (f64, f64);
    type Holders = fn(Cells) -> [Cell; 2];
    let rows: [(&str, Foot, End, Holders); 7] = [
        ("inside, off", in_top, End::Off, |c| [c.arc, c.top]),
        ("inside, on", in_top, End::On, |c| [c.end, c.top]),
        ("over its boundary", over, End::On, |c| [c.arc, c.side]),
        ("the edge, on", on_edge, End::On, |c| [c.end, c.edge]),
        ("over the corner", over_the_corner, End::On, |c| {
            [c.corner, c.arc]
        }),
        ("inside, in the gap", in_top, End::Gap, |c| [c.arc, c.top]),
        ("the edge, off", on_edge, End::Off, |c| [c.arc, c.edge]),
    ];
    for (what, foot, height, want) in rows {
        for times in [1.0, 1.4, 1.9] {
            let what = format!("{what}, split {times} of the way to the touch");
            let (mut body, arc, end) = disc_on_its_rim(foot, height.height());
            let at = |x, y| Point3::new(x, y, 1.0);
            let cells = |body: &Body<f64>, arc| Cells {
                arc: Cell::Edge(arc),
                end: Cell::Vertex(end),
                top: Cell::Face(top(body, 1.0)),
                edge: Cell::Edge(edge_between(body, at(0.0, 0.0), at(4.0, 0.0))),
                side: Cell::Edge(edge_between(body, at(0.0, 0.0), at(0.0, 4.0))),
                corner: Cell::Vertex(vertex_at(body, at(0.0, 0.0))),
            };
            let (near, vertex) = split_past_the_end(&mut body, (arc, end), height, times);
            let before = cells(&body, arc);
            let on = if foot(0.0).1 > 0.0 {
                before.top
            } else {
                before.edge
            };
            let holder = if times > 1.0 {
                Cell::Edge(near)
            } else {
                Cell::Vertex(vertex)
            };
            let record = records(&body, &[(holder, on)]);
            let (arc, carried) = merged(&mut body, vertex, &record);
            let [x, y] = want(cells(&body, arc));
            let want = topo::Contact::new(&body, x, y).unwrap();
            assert_eq!(pairs(&carried), [want], "{what}");
        }
    }
}

/// **A join that lengthens an edge gives its own touch to the end that owns
/// it now** (C5's end rule). Both ends of a short piece of the disc's arc
/// are within ε of the slab, so the touch between them is the piece's own,
/// beside each end's. The merge takes one end away, and the touch is the
/// other's, on the slab's top and on its edge: the gate confirms the records
/// before and after.
///
/// Mutant: the carry reads only an image larger than the record's cell, red:
/// the arc's record lands beside its end's, stale.
#[test]
fn a_join_that_lengthens_an_arc_gives_its_touch_to_its_end() {
    for (what, y) in [("the top", 2.0), ("its edge", 0.0)] {
        for times in [1.4, 1.9] {
            let (mut body, arc, end) = disc_on_its_rim(|_| (2.0, y), End::On.height());
            let (near, vertex) = split_past_the_end(&mut body, (arc, end), End::On, times);
            let on = if y > 0.0 {
                Cell::Face(top(&body, 1.0))
            } else {
                let at = |x| Point3::new(x, 0.0, 1.0);
                Cell::Edge(edge_between(&body, at(0.0), at(4.0)))
            };
            let what = format!("on {what}, split {times} of the way to the touch");
            let held = [
                (Cell::Edge(near), on),
                (Cell::Vertex(end), on),
                (Cell::Vertex(vertex), on),
            ];
            // The gate takes the records, and names the split alone.
            let split = ValidationError::JoinableVertexAtRest { vertex };
            assert_eq!(all_findings(&body, &held), [split], "{what}: before");
            let held = records(&body, &held);
            let (_, carried) = merged(&mut body, vertex, &held);
            let at_end = (Cell::Vertex(end), on);
            let want = topo::Contact::new(&body, at_end.0, at_end.1).unwrap();
            assert_eq!(pairs(&carried), [want], "{what}");
            assert_eq!(findings(&body, &[at_end]), [], "{what}: after");
            // On the slab's edge the disc leans out over its side, and the
            // record of two edges' cells says nothing of the faces beside them:
            // two walls and an end against the slab's top and its side.
            let (wall, end, solids) = ("Cylinder-Plane", "Plane-Plane", "Solid-Solid");
            let left = match on {
                Cell::Face(_) => vec![],
                _ => vec![wall, wall, wall, wall, end, end, solids],
            };
            assert_eq!(unread(&body, &[at_end]), left, "{what}: after");
        }
    }
}

/// **A touch of two edges that meet twice is given to neither meeting's
/// end**: an arc whose two ends both stand on the slab's edge, far apart,
/// took in a vertex that touched it. No reading says which end's touch that
/// was, so the record stands, and no second one is written beside it citing
/// a decision made at the other end.
///
/// Mutant: every end that a record of the edge is confirmed at takes one,
/// red: two records.
#[test]
fn a_touch_restated_on_an_arc_that_meets_the_edge_twice_stands() {
    let r = 0.5;
    let half = 30.0 * (2.0 * r * tol().eps()).sqrt();
    let up = Vec3::new(0.0, -0.6, 0.8);
    let a = (half / r).asin();
    let centre = Point3::new(2.0, 0.0, 1.0) + up * (r * a.cos());
    let plane = sketch_from_axes(centre, Vec3::unit_x(), up, tol());
    let low = -r * a.cos();
    let outline = [
        ((-half, low), (a / 2.0).tan()),
        ((half, low), 0.0),
        ((half, 0.0), 0.0),
        ((-half, 0.0), 0.0),
    ]
    .map(|((x, y), b)| (Point2::new(x, y), b));
    let piece = extruded(plane, vec![bulge_loop(outline.to_vec())], 0.25, tol());
    let (body, _) = graft(slab(), &piece);
    let at = |x| Point3::new(x, 0.0, 1.0);
    let line = Cell::Edge(edge_between(&body, at(0.0), at(4.0)));
    let arc = Cell::Edge(edge_between(&body, at(2.0 - half), at(2.0 + half)));
    let gone = Cell::Vertex(VertexKey::default());
    let held = topo::Fate::Held(topo::Holders::one(arc));
    let lineage = topo::Lineage::new().with(gone, held).unwrap();
    let record = records(&body, &[(gone, line)]);
    let band = Band::linear(tol()).unwrap();
    let region = Some(topo::RegionLane::certified());
    let carried = record.carried_through(0, &lineage, &body, band, region);
    let want = topo::Contact::new(&body, arc, line).unwrap();
    assert_eq!(pairs(&carried.unwrap()), [want]);
    for x in [2.0 - half, 2.0 + half] {
        let end = Cell::Vertex(vertex_at(&body, at(x)));
        let of_end = findings(&body, &[(end, line)]);
        let stale =
            |e: &ValidationError| matches!(e, ValidationError::StaleContactDeclaration { .. });
        assert!(!of_end.iter().any(stale), "the end at {x}: {of_end:?}");
    }
}

/// The cells a record of the disc's touch can name.
struct Cells {
    arc: Cell,
    end: Cell,
    top: Cell,
    /// The top's edges y = 0 and x = 0, and the corner between them.
    edge: Cell,
    side: Cell,
    corner: Cell,
}

/// **A face that takes in the edge a touch was on takes the touch by the
/// end rule too**: a record of the disc's arc and an edge that a merge took
/// into the slab's top lands on the arc's end where that end is on the top
/// now. A record that no cell of its images' closures holds is refused.
///
/// Mutant: as above, red on both.
#[test]
fn a_touch_on_an_edge_a_face_took_in_is_the_arcs_ends() {
    let taken = Cell::Edge(EdgeKey::default());
    let carry = |foot: fn(f64) -> (f64, f64)| {
        let (body, arc, end) = disc_on_its_rim(foot, End::On.height());
        let top = Cell::Face(top(&body, 1.0));
        let held = topo::Fate::Held(topo::Holders::one(top));
        let lineage = topo::Lineage::new().with(taken, held).unwrap();
        let record = records(&body, &[(Cell::Edge(arc), taken)]);
        let band = Band::linear(tol()).unwrap();
        let region = Some(topo::RegionLane::certified());
        let carried = record.carried_through(0, &lineage, &body, band, region);
        let at_end = topo::Contact::new(&body, Cell::Vertex(end), top).unwrap();
        (carried.map(|c| pairs(&c)), at_end)
    };
    let (carried, at_end) = carry(|_| (2.0, 2.0));
    assert_eq!(carried, Ok(vec![at_end]));
    let (carried, _) = carry(|_| (2.0, 6.0));
    assert_eq!(carried, Err(topo::CarryRefusal::Stale { record: 0 }));
}

fn zz_rigid(m: &geom_core::Affine3<f64>, b: &Body<f64>) -> Body<f64> {
    topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol())).unwrap()
}

/// `b` about z, the corner `v` turned to azimuth -π/2 + `past`, leaned by
/// `lean`, and `low` (its own lowest point then) set at (2, 2, 1).
fn zz_stand(b: &Body<f64>, v: VertexKey, past: f64, lean: f64, low: Point3<f64>) -> (Body<f64>, f64) {
    use sweep::test_support::turn_about;
    let at = b.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let spin = turn_about([0.0; 3], [0.0, 0.0, 1.0], -core::f64::consts::FRAC_PI_2 + past - at.y.atan2(at.x));
    let tilt = turn_about([0.0; 3], [1.0, 0.0, 0.0], lean);
    let b = zz_rigid(&tilt, &zz_rigid(&spin, b));
    let low = tilt.transform_point(low);
    let t = geom_core::Affine3::translation(Vec3::new(2.0 - low.x, 2.0 - low.y, 1.0 - low.z));
    let b = zz_rigid(&t, &b);
    let least = b.vertex_points().map(|(_, p)| p.z).fold(f64::INFINITY, f64::min);
    (b, least - 1.0)
}

fn zz_ask(shape: &str, how: &str, b: &Body<f64>, h: f64) {
    let (body, _) = graft(slab(), b);
    let kind = |c: Cell| match c { Cell::Face(f) => format!("F:{:?}", body.face_surface(f).unwrap().kind()), Cell::Edge(_) => "E".into(), Cell::Vertex(_) => "V".into(), };
    let mut held: Vec<(Cell, Cell)> = vec![];
    let mut asked = String::new();
    let end = loop {
        let found = all_findings(&body, &held);
        if found.is_empty() { break "OK".to_owned(); }
        let more: Vec<_> = found.iter().filter_map(topo::census_contact_row).map(|r| (r.cells[0], r.cells[1])).filter(|c| !held.contains(c)).collect();
        if more.is_empty() {
            let mut k: Vec<String> = found.iter().map(|e| { let d = format!("{e:?}"); let n: String = d.chars().take_while(|c| c.is_alphanumeric()).collect(); if n == "CensusUndecidable" { "Und".into() } else { n } }).collect();
            k.sort(); let mut out = String::new(); let n = k.len(); k.dedup_by(|a, b| a == b); out += &format!("{n}:{}", k.join("+"));
            break format!("{out} {:?}", unread(&body, &held));
        }
        for m in &more { asked += &format!("{}-{} ", kind(m.0), kind(m.1)); }
        held.extend(more);
    };
    println!("SW\t{shape}\t{how}\t{h:.1e}\t[{}]\t{end}", asked.trim());
}

fn zz_low_corner(b: &Body<f64>, near: impl Fn(Point3<f64>) -> f64) -> VertexKey {
    b.vertex_points().min_by(|x, y| near(x.1).total_cmp(&near(y.1))).unwrap().0
}

#[test]
fn zz_sweep() {
    use sweep::test_support::{lofted_cylinder, revolved_about_y, turn_about};
    let e = tol().eps();
    let mut steps: Vec<(String, f64)> = [0.0, 1.0, 2.0, 5.0, 10.0, 30.0, 100.0].map(|k| (format!("{k}e"), k * e)).into();
    steps.extend([0.03, 0.1, 0.3, 0.6].map(|k| (format!("{k}rt"), k * e.sqrt())));
    let up = turn_about([0.0; 3], [1.0, 0.0, 0.0], core::f64::consts::FRAC_PI_2);
    let flat = sketch_from_axes(Point3::new(0.0, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y(), tol());
    let lean: f64 = 0.6;
    let rims = [
        ("disc rim", extruded(flat, vec![circle((0.0, 0.0), 0.5, 0.0)], 0.05, tol()), 0.5),
        ("cylinder rim", extruded(flat, vec![circle((0.0, 0.0), 0.5, 0.0)], 0.6, tol()), 0.5),
        ("cone rim", zz_rigid(&up, &revolved_about_y([(0.0, 0.0), (0.5, 0.0), (0.3, 0.5), (0.0, 0.5)].map(|(x, y)| (Point2::new(x, y), 0.0)).into(), sweep::Revolution::Full, tol())), 0.5),
        ("spline rim", lofted_cylinder(0.6, tol()), 1.0),
    ];
    for (shape, b, r) in &rims {
        let v = zz_low_corner(b, |p| if (p.x.hypot(p.y) - r).abs() < 1e-9 { p.z.abs() } else { 9.0 });
        for (how, d) in &steps { for side in [1.0, -1.0] {
            let (b, h) = zz_stand(b, v, side * d / r, lean, Point3::new(0.0, -r, 0.0));
            zz_ask(shape, &format!("{how}{}", if side > 0.0 { "+" } else { "-" }), &b, h);
        } }
    }
    let (big, small) = (0.5, 0.2);
    for (how, d) in &steps { for (way, a, b) in [("along", 0.0, 1.0), ("along-", 0.0, -1.0), ("round", 1.0, 0.0), ("round-", -1.0, 0.0), ("both", 0.7, 0.7)] {
        let from = (-lean.cos()).atan2(lean.sin());
        let torus = zz_rigid(&up, &revolved_about_y(bulge_vec(big, small, from + a * d / small), sweep::Revolution::Full, tol()));
        let (r, z) = (big + small * lean.sin(), -small * lean.cos());
        let v = zz_low_corner(&torus, |p| (p.x.hypot(p.y) - r).hypot(p.z - z));
        let (torus, h) = zz_stand(&torus, v, b * d / r, lean, Point3::new(0.0, -r, z));
        zz_ask("torus", &format!("{how} {way}"), &torus, h);
    } }
    for (how, d) in &steps { for (way, x, y) in [("x", 1.0, 0.0), ("y", 0.0, 1.0), ("xy", 0.6, 0.8)] {
        let ball = sweep::test_support::ball_poled(0.5, Vec3::new(2.0, 2.0, 1.5), Vec3::new(2.0 * d * x, 2.0 * d * y, 1.0), tol());
        zz_ask("ball", &format!("{how} {way}"), &ball, d * d);
    } }
    // A spline tube that rises from its end, its keel an edge: turned so that
    // the keel's lowest point is `d` in from the end.
    let path = [(0.0, 0.0, 1.0, 0.0), (0.5, 0.15, 0.9, 0.4), (1.0, 0.7, 0.6, 0.8)];
    let places: Vec<_> = path.iter().map(|&(x, z, tx, tz): &(f64, f64, f64, f64)| {
        let n = tx.hypot(tz); let (tx, tz) = (tx / n, tz / n);
        sketch_from_axes(Point3::new(x, 0.0, z), Vec3::new(tz, 0.0, -tx), Vec3::unit_y(), tol())
    }).collect();
    let sections: Vec<_> = path.iter().map(|_| vec![circle((0.0, 0.0), 0.2, 0.0)]).collect();
    let made = sweep::loft_body(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol());
    let tube = match made { Ok(t) => t.body.into_body(), Err(e) => { println!("SW\ttube\t-\t-\t-\tno loft {e:?}"); return; } };
    let v = zz_low_corner(&tube, |p| p.x.abs() + (p.z + 0.2).abs());
    let start = tube.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let keel = |b: &Body<f64>| {
        let c = b.edges().map(|(k, _)| k).filter(|&k| <[_; 2]>::from(b.edge_vertices(k).unwrap()).contains(&v)).find_map(|k| {
            let c = b.edge(k).unwrap().certified().unwrap();
            let (t0, t1) = c.params(); let (p, q) = (c.carrier().eval(t0), c.carrier().eval(t1));
            ((p - q).x.abs() > 0.3).then(|| (c.carrier().clone(), t0, t1))
        }).unwrap(); c
    };
    let (c, t0, t1) = keel(&tube);
    let (from, dir) = if (c.eval(t0) - start).norm() < 1e-9 { (t0, 1.0) } else { (t1, -1.0) };
    for (how, d) in &steps {
        // The slope `d` in, by a central difference.
        let s = |x: f64| c.eval(from + dir * x);
        let speed = (s(1e-4) - s(0.0)).norm() / 1e-4;
        let x = d / speed;
        let slope = |x: f64| { let k = 1e-4; let (p, q, m) = (s(x + 2.0 * k), s(x + k), s(x)); let v = (q - m) * 4.0 - (p - m); v.z.atan2(v.x) };
        let turn = turn_about([start.x, 0.0, start.z], [0.0, 1.0, 0.0], slope(x));
        let b = zz_rigid(&turn, &tube);
        let low = turn.transform_point(s(x));
        let b = zz_rigid(&geom_core::Affine3::translation(Vec3::new(2.0 - low.x, 2.0 - low.y, 1.0 - low.z)), &b);
        let h = b.vertex_points().map(|(_, p)| p.z).fold(f64::INFINITY, f64::min) - 1.0;
        zz_ask("spline keel", how, &b, h);
    }
}

fn bulge_vec(big: f64, small: f64, from: f64) -> Vec<(Point2<f64>, f64)> {
    let third = 2.0 * core::f64::consts::PI / 3.0;
    (0..3).map(|i| { let a = from + third * f64::from(i); (Point2::new(big + small * a.cos(), small * a.sin()), (third / 4.0).tan()) }).collect()
}
