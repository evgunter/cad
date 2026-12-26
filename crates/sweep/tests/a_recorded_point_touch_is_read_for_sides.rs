//! **A recorded touch of two faces is read for its sides**, at a point inside
//! both and beside an area they share. A record, or a confirmed pair of
//! faces, says that the two meet there, and nothing of their materials.
#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::test_support::{RawEnds as _, rigid};
use geom_core::{Affine3, CertifiedBounds, Interval, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use sweep::test_support::{ball_poled_z_at, brick, extruded, prism_on, sketch_from_axes};
use topo::{
    AtRestBody, AtRestPolicy, Body, Cell, CertifiedPolicy, ContactRecords, FaceKey, SolidKey,
    ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

/// A scalar both doors take.
trait Doors: CertifiedPolicy + CertifiedBounds + AtRestPolicy<Finished = AtRestBody<Self>> {}
impl<T: CertifiedPolicy + CertifiedBounds + AtRestPolicy<Finished = AtRestBody<T>>> Doors for T {}

fn finished<T: Doors>(body: Body<T>) -> AtRestBody<T> {
    topo::finish(topo::Built::of(body), tol()).unwrap()
}

/// The ball of radius `r` about `(x, 0, 0)`, turned so that no pole, seam or
/// rim of its faces is at a touch.
fn ball<T: Doors>(r: f64, x: f64) -> AtRestBody<T> {
    let zero = Vec3::new(T::zero(), T::zero(), T::zero());
    let ball = ball_poled_z_at(T::from_f64(r), zero, tol());
    let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
    let turn = Affine3::rotation_about_axis(
        Point3::new(T::zero(), T::zero(), T::zero()),
        Vec3::new(
            T::from_f64(axis.x),
            T::from_f64(axis.y),
            T::from_f64(axis.z),
        ),
        T::from_f64(0.7),
    );
    let turned = topo::transform_rigid(&ball, &rigid(&turn, tol())).unwrap();
    let c = Vec3::new(T::from_f64(x), T::zero(), T::zero());
    let to = RigidMotion::translation(c).unwrap();
    finished(topo::transform_rigid(&turned, &to).unwrap())
}

fn block<T: Doors>(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<T> {
    finished(brick(x, y, z, tol()))
}

/// `host` with `part` cut out of its inside.
fn hollow<T: Doors>(host: &AtRestBody<T>, part: &AtRestBody<T>) -> Body<T> {
    let s = host.solids().next().unwrap().0;
    topo::test_support::grafted_reverted_unrefused(host, s, part)
}

fn two<T: Doors>(a: &AtRestBody<T>, b: &AtRestBody<T>) -> Body<T> {
    let mut j = topo::Assembled::<T>::new();
    j.graft_finished(a, None, tol()).unwrap();
    j.graft_finished(b, None, tol()).unwrap();
    Body::clone(j.body())
}

/// What the census and the gate say of `body` holding `records`.
fn read<T: Doors>(
    body: &Body<T>,
    records: ContactRecords,
) -> [(&'static str, Vec<ValidationError>); 2] {
    let census = topo::validate_pseudomanifold(body, &records, tol());
    let gate = topo::finish(topo::Built::of(Body::clone(body)).recording(records), tol());
    [
        ("census", census.err().unwrap_or_default()),
        (
            "gate",
            gate.err().map_or_else(Vec::new, |e| e.as_slice().to_vec()),
        ),
    ]
}

/// The faces whose carriers pass through (1, 0, 0), where every touch is.
fn at_the_touch<T: Doors>(body: &Body<T>) -> Vec<(SolidKey, FaceKey)> {
    let p = Point3::new(T::one(), T::zero(), T::zero());
    let off = |s: &geom::Surface<T>| match s {
        geom::Surface::Plane { frame } => (p - frame.origin()).dot(frame.axis()),
        geom::Surface::Sphere { frame, radius, .. } => (p - frame.origin()).norm() - radius.get(),
        other => panic!("no row has a {other:?}"),
    };
    body.faces()
        .filter(|&(f, _)| off(body.face_surface(f).unwrap()).abs().lo() < 1e-6)
        .map(|(f, _)| (body.solid_of_face(f).unwrap(), f))
        .collect()
}

/// A record of every two faces that touch at (1, 0, 0).
fn touching<T: Doors>(what: &str, body: &Body<T>) -> ContactRecords {
    let at = at_the_touch(body);
    assert!(at.len() > 1, "{what}: {at:?}");
    let pairs = at.iter().enumerate().flat_map(|(i, &(_, x))| {
        let rest = at[i + 1..].iter();
        rest.map(move |&(_, y)| (Cell::Face(x), Cell::Face(y)))
    });
    topo::test_support::records(body, pairs)
}

fn point_touches<T: Doors>() {
    let wide = (-4.0, 4.0);
    let host = || block::<T>((-5.0, 5.0), (-5.0, 5.0), (-5.0, 5.0));
    let right = || block::<T>((1.0, 4.0), wide, wide);
    let left = || block::<T>((-4.0, 1.0), wide, wide);
    // A ball cut out of the host, its wall at (1, 0, 0) from inside.
    let cut = |r: f64| finished(hollow(&host(), &ball(r, 1.0 - r)));
    let b = ball::<T>;
    // A block with a void at its wall, touching a third thing past the wall
    // at the same point: the void's wall and that thing's have their
    // materials on one side, and the block's wall between them.
    let voided = || hollow(&left(), &b(1.0, 0.0));
    let past = |third: AtRestBody<T>| {
        let records = touching("the block alone", &voided());
        let built = topo::Built::of(voided()).recording(records);
        two(&topo::finish(built, tol()).unwrap(), &third)
    };

    let rests = [
        ("a ball on a plane", two(&b(1.0, 0.0), &right())),
        ("two balls", two(&b(1.0, 0.0), &b(2.0, 3.0))),
        ("a ball in a wider hollow", two(&cut(2.0), &b(1.0, 0.0))),
        ("a void at its own wall", voided()),
        ("a ball past a void's wall", past(b(1.0, 2.0))),
        ("a plane past a void's wall", past(right())),
        ("two voids", hollow(&cut(1.0), &b(1.0, 2.0))),
    ];
    for (what, body) in rests {
        for (door, found) in read(&body, touching(what, &body)) {
            assert!(found.is_empty(), "{what}, at the {door}: {found:?}");
        }
    }

    let overlaps = [
        ("a ball inside its plane", two(&b(1.0, 0.0), &left())),
        ("a ball in a ball", two(&b(1.0, 0.0), &b(2.0, -1.0))),
        ("a ball about a hollow", two(&cut(0.5), &b(1.0, 0.0))),
        ("a plane by a hollow", two(&cut(1.0), &left())),
        ("a ball past a hollow's wall", two(&cut(1.0), &b(1.0, 2.0))),
    ];
    for (what, body) in overlaps {
        for (door, found) in read(&body, touching(what, &body)) {
            let named =
                |e: &ValidationError| matches!(e, ValidationError::TouchInterference { .. });
            assert!(found.iter().any(named), "{what}, at the {door}: {found:?}");
        }
    }
}

#[test]
fn two_faces_touching_at_a_point_are_read_at_a_point_scalar() {
    point_touches::<f64>();
}

#[test]
fn two_faces_touching_at_a_point_are_read_over_boxes() {
    point_touches::<Interval>();
}

/// **An edge touching a round face inside both**, the edge of a square prism
/// stood on its corner against a ball: two solids, and two voids of one,
/// whose link is read with both faces of the edge and the ball's. Between two
/// solids the census refuses every flat face in the ball's reach, whatever the
/// record says of an edge, so only the gate is asked there.
#[test]
fn an_edge_touching_a_face_inside_both_rests() {
    let corner = |x: f64| {
        prism(
            &[(x, 0.0), (x + 1.0, -1.0), (x + 2.0, 0.0), (x + 1.0, 1.0)],
            (-1.0, 1.0),
        )
    };
    let b = ball::<f64>(1.0, 0.0);
    let host = block::<f64>((-5.0, 5.0), (-5.0, 5.0), (-5.0, 5.0));
    let rests = [
        ("two solids", 1, two(&b, &corner(1.0))),
        (
            "two voids",
            0,
            hollow(&finished(hollow(&host, &b)), &corner(1.0)),
        ),
    ];
    for (what, first, body) in rests {
        let near = |v| {
            let p = topo::readback::vertex_point(&body, v).unwrap();
            (p.x - 1.0).abs() + p.y.abs() < 1e-9
        };
        let (edge, _) = body
            .edges()
            .find(|&(e, _)| {
                body.edge_vertices(e)
                    .is_some_and(|(a, b)| near(a) && near(b))
            })
            .unwrap();
        let round = body
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Sphere { .. })));
        // The ball's face that holds the point takes the record, and it alone.
        let read: Vec<_> = round
            .map(|f| {
                let pair = [(Cell::Edge(edge), Cell::Face(f))];
                read(&body, topo::test_support::records(&body, pair))
            })
            .collect();
        let held =
            |doors: &&[(_, Vec<_>); 2]| doors[first..].iter().all(|(_, found)| found.is_empty());
        assert_eq!(read.iter().filter(held).count(), 1, "{what}: {read:?}");
    }
}

fn prism(outline: &[(f64, f64)], z: (f64, f64)) -> AtRestBody<f64> {
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0));
    let outline = ProfileLoop::polygon(outline.iter().map(|&(x, y)| Point2::new(x, y)));
    finished(extruded(plane, vec![outline], z.1 - z.0, tol()))
}

/// A record of each pair of planar faces of the two solids that lie in one
/// plane `y = 0` or `y = 1` and face one another.
fn seats(body: &Body<f64>) -> ContactRecords {
    let flat: Vec<_> = body
        .faces()
        .filter_map(|(f, face)| {
            let geom::Surface::Plane { frame } = body.face_surface(f).unwrap() else {
                return None;
            };
            let up = frame.axis().y * if face.sense.same_sense() { 1.0 } else { -1.0 };
            let y = frame.origin().y;
            (up.abs() > 0.5 && (y.abs() < 1e-9 || (y - 1.0).abs() < 1e-9))
                .then(|| (body.solid_of_face(f).unwrap(), f, y > 0.5, up > 0.0))
        })
        .collect();
    let mut pairs = Vec::new();
    for (i, a) in flat.iter().enumerate() {
        for b in &flat[i + 1..] {
            if a.0 != b.0 && a.2 == b.2 && a.3 != b.3 {
                pairs.push((Cell::Face(a.1), Cell::Face(b.1)));
            }
        }
    }
    topo::test_support::records(body, pairs)
}

/// A slab 10 wide and 1 thick, and a beam's end seated on it: at rest, or an
/// I-profile whose head and foot are both seated on it and whose web runs
/// through it. No vertex is inside either solid and no edge pierces a face:
/// only the sides where the seats end say that the web is in the slab, or,
/// where the slab is a round one inside the I-profile's length, the sides of
/// the web's edges along its faces.
#[test]
fn a_confirmed_seat_does_not_answer_for_the_web_through_it() {
    let slab = prism(
        &[(-5.0, 0.0), (5.0, 0.0), (5.0, 1.0), (-5.0, 1.0)],
        (-1.0, 3.0),
    );
    let beam = prism(
        &[(0.0, 1.0), (2.0, 1.0), (2.0, 2.0), (0.0, 2.0)],
        (0.0, 2.0),
    );
    let web = [
        (0.0, -1.0),
        (2.0, -1.0),
        (2.0, 0.0),
        (1.5, 0.0),
        (1.5, 1.0),
        (2.0, 1.0),
        (2.0, 2.0),
        (0.0, 2.0),
        (0.0, 1.0),
        (0.5, 1.0),
        (0.5, 0.0),
        (0.0, 0.0),
    ];
    let seated = two(&slab, &beam);
    let records = seats(&seated);
    assert_eq!(records.rows().len(), 1, "one seat");
    for (door, found) in read(&seated, records) {
        assert!(found.is_empty(), "a seated beam, at the {door}: {found:?}");
    }
    let round = vec![(Point2::new(0.1, 1.0), 1.0), (Point2::new(1.9, 1.0), 1.0)];
    let down = sketch_from_axes(
        Point3::new(0.0, 1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        tol(),
    );
    let round = finished(prism_on(down, round, 1.0, tol()));
    for (what, slab) in [("the slab", slab), ("a round slab", round)] {
        let through = two(&slab, &prism(&web, (0.0, 2.0)));
        let records = seats(&through);
        assert_eq!(
            records.rows().len(),
            4,
            "{what}: the head's two seats and the foot's"
        );
        let [(_, census), _] = read(&through, records);
        let named = |e: &ValidationError| matches!(e, ValidationError::TouchInterference { .. });
        assert!(census.iter().any(named), "a web through {what}: {census:?}");
    }
}

/// `body` and `part` assembled, and what the census says of the pair.
fn assembled(body: &AtRestBody<f64>, part: &AtRestBody<f64>) -> Vec<ValidationError> {
    let mut j = topo::Assembled::<f64>::new();
    j.graft_finished(body, None, tol()).unwrap();
    j.graft_finished(part, None, tol()).unwrap();
    topo::finish_assembled(j, tol()).unwrap().findings
}

/// **A staple across a bar rests, however near its crown's height is to its
/// seat's width.** The legs stand clear of the bar on either side, so the
/// faces beside the seat's end run past the bar's top, and the edges that
/// meet there are read by themselves. Which reading takes them turns on
/// whether a wall runs as far as the edge is long: 5 up against 5 across,
/// in the band of each other or not, and either reading finds the rest.
#[test]
fn a_staple_as_high_as_its_seat_is_wide_rests_on_its_bar() {
    let bar = block((-2.0, 2.0), (-1.0, 0.0), (-4.0, 4.0));
    for past in [0.0, 3.0, 9.0, 1e3] {
        let crown = 5.0 + past * tol().eps();
        let staple = prism(
            &[
                (-3.0, -0.5),
                (-2.5, -0.5),
                (-2.5, 0.0),
                (2.5, 0.0),
                (2.5, -0.5),
                (3.0, -0.5),
                (3.0, crown),
                (-3.0, crown),
            ],
            (-0.5, 0.5),
        );
        let found = assembled(&bar, &staple);
        assert!(found.is_empty(), "a crown 5 + {past} eps high: {found:?}");
    }
}

/// **A hook whose end runs by a plate's reflex corner rests on the plate.**
/// The plate's top has a notch whose point stands in the hook's seat, in the
/// band of the seat's edge or just past it. So the corner's faces see the
/// seat's edge too near to place, or over no more than those few bands, where
/// little reads clear. The hook's legs stand clear of the plate on either
/// side, and its seat lies on the top.
#[test]
fn a_hook_whose_end_runs_by_a_reflex_corner_rests_on_its_plate() {
    let down = sketch_from_axes(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        tol(),
    );
    let plan = [
        (-2.0, -3.0),
        (2.0, -3.0),
        (2.0, 3.0),
        (0.0, 1.0),
        (-2.0, 3.0),
    ];
    let plan = plan.map(|(x, z)| (Point2::new(x, z), 0.0));
    let plate = finished(prism_on(down, plan.to_vec(), 1.0, tol()));
    for past in [-0.5, 0.0, 0.5, 20.0, 1e3] {
        let hook = prism(
            &[
                (-3.0, -0.5),
                (-2.5, -0.5),
                (-2.5, 0.0),
                (2.5, 0.0),
                (2.5, -0.5),
                (3.0, -0.5),
                (3.0, 1.0),
                (-3.0, 1.0),
            ],
            (-1.0, 1.0 + past * tol().eps()),
        );
        let found = assembled(&plate, &hook);
        assert!(found.is_empty(), "{past} eps past the corner: {found:?}");
    }
}

/// A pyramid on its tip at `(x, 1, 0)`, rising to `z = 1`.
fn on_its_tip(x: f64) -> AtRestBody<f64> {
    use topo::test_support::meeting::{Pose, posed_pyramid};
    let base = [
        [x - 0.2, 1.35, 1.0],
        [x + 0.3, 1.1, 1.0],
        [x - 0.15, 0.7, 1.0],
    ];
    posed_pyramid(&base, [x, 1.0, 0.0], &Pose::rest(), tol())
}

fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(a, b, tol()).unwrap() {
        topo::BooleanResult::Body(united) => united.body,
        topo::BooleanResult::Empty => panic!("a union of two solids is a body"),
    }
}

/// **A pyramid on its tip near the centre of a block's top unites with it,
/// and the union's census is clean.** The tip sees the top's opposite corners
/// along one line, in the band of it, so nothing there says which comes first
/// around the tip, and nothing has to. A tooth of the same solid that goes
/// into the block beside the tip is still found, however near: the tip's
/// reading answers for the tip.
#[test]
fn a_pyramid_on_its_tip_near_the_centre_of_a_face_unites_clean() {
    let block = block::<f64>((0.0, 2.0), (0.0, 2.0), (-1.0, 0.0));
    let eps = tol().eps();
    for off in [0.0, 1.5 * eps, 3.0 * eps, 0.1] {
        let x = 1.0 + off;
        let pyramid = on_its_tip(x);
        let body = united(&block, &pyramid);
        let census = body.validate_pseudomanifold(body.records(), tol());
        assert!(census.is_ok(), "{off:e} off the centre: {census:?}");
        for beside in [20.0 * eps, 1e-3, 0.1] {
            let tooth = finished(brick(
                (x + beside, x + beside + 0.1),
                (0.9, 1.1),
                (-0.5, 1.0),
                tol(),
            ));
            let found = assembled(&block, &united(&pyramid, &tooth));
            assert!(
                !found.is_empty(),
                "{off:e} off the centre, a tooth {beside:e} beside the tip"
            );
        }
    }
}

/// **Two bricks edge to edge rest, the second's underside a hair off level.**
/// The faces beside the edge stand over nothing of each other. One brick's
/// are far longer than the other's, and read out there against the leaning
/// one they come to the band; read as far as each face runs, they do not.
#[test]
fn bricks_edge_to_edge_rest_under_a_lean_of_half_the_tolerance() {
    let lower = block((-2.0, 2.0), (-1.0, 0.0), (-2.0, 2.0));
    for lean in [-0.5, 0.0, 0.5] {
        let under = lean * tol().eps();
        let upper = prism(
            &[(2.0, 0.0), (3.0, under), (3.0, 1.0), (2.0, 1.0)],
            (-1.0, 1.0),
        );
        let found = assembled(&lower, &upper);
        assert!(found.is_empty(), "a lean of {lean} eps: {found:?}");
    }
}

/// **Two voids that touch at a point are called no crossing for what their
/// faces' planes do farther out.** A tetrahedron stands on its tip on a
/// block's sloping top, a few ε in from the top's edge, and one of its lower
/// edges runs out over that edge, well inside the band of it. The two part by
/// far more than the band a metre off, where only the plane of the
/// tetrahedron's side goes on, into the block: at the crossing itself its
/// side is a few ε wide. Nothing there decides, so the point stays undecided,
/// and neither door may call it a crossing.
#[test]
fn a_plane_that_enters_past_its_faces_end_is_no_crossing() {
    use topo::CensusContact as C;
    let slope = 1e-3;
    let wide = (-10.0, 10.0);
    let host = block::<f64>(wide, wide, wide);
    let base = prism(
        &[
            (-2.0, -1.0),
            (2.0, -1.0),
            (2.0, 2.0 * slope),
            (-2.0, -2.0 * slope),
        ],
        (-1.0, 0.0),
    );
    for (inside, angle) in [(12.0, 0.8_f64), (200.0, 1.2)] {
        let z = -inside * tol().eps();
        let spike = topo::test_support::meeting::posed_pyramid(
            &[
                [-angle.cos(), 0.0, z + angle.sin()],
                [-0.7, 0.0, z - 0.7],
                [-0.6, 1.0, z],
            ],
            [0.0, 0.0, z],
            &topo::test_support::meeting::Pose::rest(),
            tol(),
        );
        // The first cut leaves one solid with one void, and the second is
        // made beside it.
        let voids = hollow(&finished(hollow(&host, &base)), &spike);
        let bare = topo::validate_pseudomanifold(&voids, &ContactRecords::default(), tol());
        let met = bare.unwrap_err().into_iter().filter_map(|e| match e {
            ValidationError::UnrecordedContact { contact, .. } => Some(match contact {
                C::VertexOnFace { vertex, face } => (Cell::Vertex(vertex), Cell::Face(face)),
                C::EdgeEdgeCross { a, b, .. } => (Cell::Edge(a), Cell::Edge(b)),
                other => panic!("{inside} eps in: {other:?}"),
            }),
            _ => None,
        });
        let records = topo::test_support::records(&voids, met);
        assert_eq!(
            records.rows().len(),
            2,
            "the tip, and the edge over the rim"
        );
        for (door, found) in read(&voids, records) {
            let crossing =
                |e: &ValidationError| matches!(e, ValidationError::BoundaryCrossesItself { .. });
            assert!(
                !found.iter().any(crossing),
                "{inside} eps in, at the {door}: {found:?}"
            );
        }
    }
}
