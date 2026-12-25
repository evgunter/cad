//! **A point touch is read where its carriers touch** (`crates/topo/README.md`
//! C3): a ball resting on a slab's face, on another ball, or on a slab's
//! edge. Each body is the two solids grafted side by side with one
//! record of the touching cells, and tier 3′ reads that record: the
//! touch point on the carriers' closed-form lane, coincident within ε,
//! strictly inside both cells, `κ_rel` definitely positive.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_core::{Band, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_y, brick, extruded, finished, sketch_from_axes};
use topo::{Body, Cell, ContactRecords, EdgeKey, StaleDeclaration, ValidationError, VertexKey};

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
    let mut records = ContactRecords::default();
    records.extend([topo::Cited::new(
        topo::Contact::new(body, x, y).unwrap(),
        topo::Cites::decided(0),
    )]);
    let errors = topo::validate_pseudomanifold(body, &records, tol())
        .err()
        .unwrap_or_default();
    let mine: Vec<_> = errors
        .iter()
        .filter(|e| !matches!(e, ValidationError::CensusUndecidable { .. }))
        .collect();
    let all = |f: fn(&ValidationError) -> bool| !mine.is_empty() && mine.iter().all(|e| f(e));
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
    let at = |v: topo::VertexKey| {
        let (_, p) = body.vertex_points().find(|(k, _)| *k == v).unwrap();
        [p.x, p.y, p.z]
    };
    let edge = body
        .edges()
        .map(|(k, _)| k)
        .find(|&k| {
            let ends = <[_; 2]>::from(body.edge_vertices(k).expect("a live edge")).map(at);
            let (p, q) = ([0.0, 0.0, 1.0], [4.0, 0.0, 1.0]);
            ends == [p, q] || ends == [q, p]
        })
        .unwrap();
    assert_eq!(reads(&body, &balls, Cell::Edge(edge)), ["Confirmed"]);
}

/// Tier 3′'s findings on `body` beside `pairs`' records, but for the
/// curved faces in reach that it leaves undecidable whatever the records.
fn findings(body: &Body<f64>, pairs: &[(Cell, Cell)]) -> Vec<ValidationError> {
    let mut records = ContactRecords::default();
    records.extend(pairs.iter().map(|&(x, y)| {
        topo::Cited::new(
            topo::Contact::new(body, x, y).unwrap(),
            topo::Cites::decided(0),
        )
    }));
    let mut found = topo::validate_pseudomanifold(body, &records, tol())
        .err()
        .unwrap_or_default();
    found.retain(|e| !matches!(e, ValidationError::CensusUndecidable { .. }));
    found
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

/// The half-unit disc standing on the slab's top at `x` on its tilted rim,
/// and the rim's arc that touches the top `along` past its end, a seam of
/// the disc, which stands `height` off. Answers the arc and its end.
fn disc_on_its_rim(x: impl Fn(f64) -> f64, height: f64) -> (Body<f64>, EdgeKey, VertexKey) {
    let (r, up) = (0.5, Vec3::new(0.0, 0.6, 0.8));
    let along = (2.0 * r * height / up.z).sqrt();
    let centre = Point3::new(x(along), 2.0, 1.0) + up * r;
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
        let (body, arc, end) = disc_on_its_rim(|_| 2.0, at.height());
        let top = top(&body, 1.0);
        for (what, (vertex, (edge, face), body)) in
            [("the ball", on_ball), ("the disc", (end, (arc, top), body))]
        {
            let what = format!("{what}, its end {at:?}");
            let of_vertex = findings(&body, &[(Cell::Vertex(vertex), Cell::Face(face))]);
            let of_edge = findings(&body, &[(Cell::Edge(edge), Cell::Face(face))]);
            let stale = |e: &ValidationError| {
                matches!(e, ValidationError::StaleContactDeclaration {
                    declaration: StaleDeclaration::EdgeFace { edge: k, face: f },
                } if (*k, *f) == (edge, face))
            };
            let in_band =
                |e: &ValidationError| matches!(e, ValidationError::CensusEscalated { .. });
            match at {
                End::On => {
                    assert_eq!(of_vertex, [], "{what}: the vertex's record");
                    assert!(of_edge.iter().any(stale), "{what}: {of_edge:?}");
                }
                End::Gap => {
                    assert!(of_edge.iter().any(in_band), "{what}: {of_edge:?}");
                    assert!(!of_edge.iter().any(stale), "{what}: {of_edge:?}");
                }
                End::Off => {
                    assert_eq!(of_edge, [], "{what}: the edge's record");
                    assert!(!of_vertex.is_empty(), "{what}: the vertex's record");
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
        let (body, arc, _) = disc_on_its_rim(|along| side * along, End::On.height());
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
