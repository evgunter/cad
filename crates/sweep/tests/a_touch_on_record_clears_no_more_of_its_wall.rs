//! **A record clears the touch that it names, and not the wall that
//! touches.** A post's wall leaves its foot, and what is on record of the
//! foot says nothing of where the wall goes from there: back through the
//! plate, or to a second touch.
//!
//! Every pose is read with nothing recorded, with its seat's faces, with its
//! foot's corners, with both, and with what the census asks for until it
//! names no more; in both orders of the solids, and turned out of the axes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::cap_rims::face_edges;
use core::f64::consts::{PI, TAU};
use geom_core::{Affine3, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::test_support::{
    ball_poled, brick, extruded, finished, lofted_cylinder, revolved_about_y, sketch_at, turn_about,
};
use topo::{
    Body, Cell, CensusContact, Cited, Cites, Contact, ContactRecords, CurveKind, EntityId, FaceKey,
    ValidationError, validate_pseudomanifold,
};

type Outline = Vec<(f64, f64, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

fn moved(body: &Body<f64>, by: &Affine3<f64>) -> Body<f64> {
    topo::transform_rigid(body, &geom_core::test_support::rigid(by, tol())).unwrap()
}

/// The plate, its top at `z = 1`.
fn plate() -> Body<f64> {
    brick((-3.0, 4.0), (-3.0, 3.0), (0.0, 1.0), tol())
}

/// `outline`, radius and height, revolved whole about the z axis.
fn revolved(outline: &[(f64, f64, f64)]) -> Body<f64> {
    let verts = (outline.iter())
        .map(|&(x, y, b)| (Point2::new(x, y), b))
        .collect();
    let body = revolved_about_y(verts, sweep::Revolution::Full, tol());
    moved(&body, &turn_about([0.0; 3], [1.0, 0.0, 0.0], PI / 2.0))
}

/// `loops` extruded up from the plate.
fn standing(loops: &[Outline]) -> Body<f64> {
    let loops = (loops.iter())
        .map(|l| bulge_loop(l.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect()))
        .collect();
    extruded(sketch_at(1.0), loops, 0.8, tol())
}

/// `outline`, along x and up, extruded along y.
fn lying(outline: &Outline) -> Body<f64> {
    let plane = SketchPlane::from_frame(RigidMotion::squared(
        Point3::new(0.0, 0.5, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
    ));
    let verts = outline
        .iter()
        .map(|&(x, z, b)| (Point2::new(x, z), b))
        .collect();
    extruded(plane, vec![bulge_loop(verts)], 1.0, tol())
}

/// A circle of three arcs, from azimuth `from`.
fn round((x, y): (f64, f64), r: f64, from: f64) -> Outline {
    (0..3)
        .map(|i| {
            let t = from + TAU * f64::from(i) / 3.0;
            (x + r * t.cos(), y + r * t.sin(), (TAU / 12.0).tan())
        })
        .collect()
}

/// A round tube skinned along a bent path that comes down over the plate a
/// second time, its axis to `low` there.
fn bent_tube(low: f64) -> Body<f64> {
    let path = [
        (0.0, 1.0, 0.0, 1.0),
        (0.1, 1.6, 0.4, 0.9),
        (0.6, 1.9, 1.0, 0.0),
        (1.1, low + 0.35, 0.6, -0.8),
        (1.6, low, 1.0, 0.0),
        (2.1, low + 0.35, 0.6, 0.8),
        (2.3, 2.2, 0.0, 1.0),
    ];
    let places: Vec<_> = (path.iter())
        .map(|&(x, z, tx, tz)| {
            SketchPlane::from_frame(RigidMotion::squared(
                Point3::new(x, 0.0, z),
                Vec3::new(tx, 0.0, tz),
                Vec3::new(tz, 0.0, -tx),
            ))
        })
        .collect();
    let section = || {
        let ring = round((0.0, 0.0), 0.2, TAU / 6.0);
        vec![bulge_loop(
            ring.into_iter()
                .map(|(x, y, b)| (Point2::new(x, y), b))
                .collect(),
        )]
    };
    let sections: Vec<_> = path.iter().map(|_| section()).collect();
    sweep::loft_body(&sections, &places, &sweep::LoftMatch::InOrder, 3, tol())
        .unwrap()
        .body
        .into_body()
}

/// A ring on a flat foot whose torus wall goes `dip` below the plate's top
/// beside the foot's rim, and comes up again.
fn dipping_ring(dip: f64) -> Body<f64> {
    let r = 0.3;
    let out = (2.0 * r * dip - dip.powi(2)).sqrt();
    let from = (dip - r).atan2(-out);
    revolved(&[
        (0.0, 1.0, 0.0),
        (0.3, 1.0, (-from / 4.0).tan()),
        (0.3 + out + r, 1.0 - dip + r, 0.0),
        (0.3 + out + r, 1.8, 0.0),
        (0.0, 1.8, 0.0),
    ])
}

/// The plate and `post` in one body, `post` first where `swapped`, both
/// placed by `by`; the contacts of its foot: the seat's faces, and the
/// corners at the plate's top.
struct Stood {
    body: Body<f64>,
    top: FaceKey,
    seat: Vec<(Cell, Cell)>,
    corners: Vec<(Cell, Cell)>,
}

fn stood(post: &Body<f64>, swapped: bool, by: &Affine3<f64>) -> Stood {
    let plate = plate();
    let at_top = |p: Point3<f64>| (p.z - 1.0).abs() < 1e-12;
    let level = |body: &Body<f64>| -> Vec<_> {
        (body.faces().map(|(f, _)| f))
            .filter(|&f| {
                matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                    if frame.axis().z.abs() > 0.9 && at_top(frame.origin()))
            })
            .collect()
    };
    let (first, second) = if swapped {
        (post, &plate)
    } else {
        (&plate, post)
    };
    let mut body = first.clone();
    topo::graft_disjoint_all_keyed(&mut body, second).unwrap();
    let (tops, seat): (Vec<_>, Vec<_>) = level(&body).into_iter().partition(|&f| {
        let corner = Point3::new(4.0, 3.0, 1.0);
        (body.vertex_points()).any(|(v, p)| {
            (p - corner).norm() < 1e-12 && body.faces_of_vertex(v).unwrap().contains(&f)
        })
    });
    let [top] = tops[..] else {
        panic!("the plate has one top: {tops:?}")
    };
    let corners = (body.vertex_points())
        .filter(|&(v, p)| at_top(p) && !body.faces_of_vertex(v).unwrap().contains(&top))
        .map(|(v, _)| (Cell::Vertex(v), Cell::Face(top)))
        .collect();
    let seat = seat
        .into_iter()
        .map(|f| (Cell::Face(top), Cell::Face(f)))
        .collect();
    // The keys are the same in a moved body.
    Stood {
        body: moved(&body, by),
        top,
        seat,
        corners,
    }
}

fn records(body: &Body<f64>, cells: &[(Cell, Cell)]) -> ContactRecords {
    let mut out = ContactRecords::default();
    out.extend(
        (cells.iter())
            .map(|&(a, b)| Cited::new(Contact::new(body, a, b).unwrap(), Cites::decided(0))),
    );
    out
}

type Verdict = Result<(), Vec<ValidationError>>;

/// Whether `e` is of the plate's top and a face that is not at the seat.
fn names_a_wall(e: &ValidationError, s: &Stood) -> bool {
    let ValidationError::CensusUndecidable {
        a: EntityId::Face(a),
        b: EntityId::Face(b),
        ..
    } = *e
    else {
        return false;
    };
    let seat = |f| (s.seat.iter()).any(|&(x, y)| x == Cell::Face(f) || y == Cell::Face(f));
    (a == s.top && !seat(b)) || (b == s.top && !seat(a))
}

/// The body's verdicts by what is recorded.
fn verdicts(s: &Stood) -> Vec<(&'static str, Verdict)> {
    let read = |held: &[(Cell, Cell)]| {
        validate_pseudomanifold(&s.body, &records(&s.body, held), tol()).map(|_| ())
    };
    let mut asked: Vec<(Cell, Cell)> = vec![];
    let answered = loop {
        let verdict = read(&asked);
        let more: Vec<_> = (verdict.as_ref().err().into_iter().flatten())
            .filter_map(topo::census_contact_row)
            .map(|row| (row.cells[0], row.cells[1]))
            .filter(|c| !asked.contains(c))
            .collect();
        if more.is_empty() {
            break verdict;
        }
        asked.extend(more);
    };
    vec![
        ("nothing", read(&[])),
        ("the seat", read(&s.seat)),
        ("the corners", read(&s.corners)),
        ("both", read(&[s.seat.clone(), s.corners.clone()].concat())),
        ("what is asked for", answered),
    ]
}

/// `post` in both orders, as built and turned out of the axes; a post with a
/// spline wall, which reads slowly, as built and then swapped and turned.
fn poses(post: &Body<f64>) -> Vec<(String, Stood)> {
    let turned = turn_about([0.3, -0.2, 0.7], [0.48, 0.6, 0.64], 0.7);
    let spline =
        (post.faces()).any(|(f, _)| matches!(post.face_surface(f), Ok(geom::Surface::Nurbs(_))));
    let mut out = vec![];
    for swapped in [false, true] {
        for (how, by) in [("as built", Affine3::identity()), ("turned", turned)] {
            if spline && swapped != (how == "turned") {
                continue;
            }
            out.push((
                format!("{how}, swapped {swapped}"),
                stood(post, swapped, &by),
            ));
        }
    }
    out
}

/// `post`'s lowest point is `sunk` below the plate's top, within `give`:
/// lifted by so much and no less, every wall of it is clear of the top.
fn lowest(what: &str, post: &Body<f64>, sunk: f64, give: f64) {
    let plate = plate();
    let top = (plate.faces().map(|(f, _)| f))
        .find(|&f| {
            matches!(plate.face_surface(f), Ok(geom::Surface::Plane { frame })
                if frame.axis().z.abs() > 0.9 && (frame.origin().z - 1.0).abs() < 1e-12)
        })
        .unwrap();
    let clear = |by: f64| {
        let post = moved(post, &Affine3::translation(Vec3::new(0.0, 0.0, by)));
        (post.faces()).all(|(w, _)| {
            topo::test_support::stands_as_recorded(
                (&post, w),
                (&plate, top),
                (&[], &[], &[]),
                tol(),
            )
        })
    };
    assert!(clear(sunk + give), "{what}: it goes below {sunk}");
    assert!(!clear(sunk - give), "{what}: it does not reach {sunk}");
}

/// `post`, its lowest point `sunk` below the plate's top within `give`, is
/// refused whatever is on record, and with every contact there the plate's
/// top and a wall are among what is refused.
fn never_sound(what: &str, (sunk, give): (f64, f64), post: &Body<f64>) {
    lowest(what, post, sunk, give);
    let mut wrong = vec![];
    for (pose, s) in poses(post) {
        for (held, verdict) in verdicts(&s) {
            let told = match (&verdict, held) {
                (Ok(()), _) => false,
                (Err(left), "both" | "what is asked for") => {
                    (left.iter()).any(|e| names_a_wall(e, &s))
                }
                (Err(_), _) => true,
            };
            if !told {
                wrong.push(format!("{pose}: {held}: {verdict:?}"));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{what} is sound, or its wall is not named, with these on record: {wrong:#?}"
    );
}

fn sound(what: &str, post: &Body<f64>) {
    reads(what, post, Result::is_ok);
}

/// Every wall clears with the touch on record. The body is refused all the
/// same: each corner of the post is on the plate, so none places the one
/// solid against the other
/// (`work/inside/the-census-material-probe-reads-only-vertices-so-a-flush-nested-solid-is-undecided.md`).
fn unplaced(what: &str, post: &Body<f64>) {
    reads(what, post, |verdict| {
        matches!(
            verdict.as_ref().map_err(|left| &left[..]),
            Err([ValidationError::CensusUndecidable {
                a: EntityId::Solid(_),
                b: EntityId::Solid(_),
                ..
            },])
        )
    });
}

/// `post` is refused with nothing on record, and with its touches there its
/// verdict is `wanted`.
fn reads(what: &str, post: &Body<f64>, wanted: impl Fn(&Verdict) -> bool) {
    let mut wrong = vec![];
    for (pose, s) in poses(post) {
        for (held, verdict) in verdicts(&s) {
            let right = match held {
                "both" | "what is asked for" => wanted(&verdict),
                "nothing" => verdict.is_err(),
                _ => true,
            };
            if !right {
                wrong.push(format!("{pose}: {held}: {verdict:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{what}: {wrong:#?}");
}

/// A revolved post on a flat foot of radius 0.3, its wall an arc of `bulge`
/// out to a wider rim.
fn ring(bulge: f64) -> Body<f64> {
    revolved(&[
        (0.0, 1.0, 0.0),
        (0.3, 1.0, bulge),
        (0.9, 1.2, 0.0),
        (0.9, 1.6, 0.0),
        (0.0, 1.6, 0.0),
    ])
}

/// A round bar lying across the plate, one line of its outline on the top
/// and the rest of it below: 0.2 deep.
fn sunk_bar() -> Body<f64> {
    lying(&round((0.5, 1.3), 0.5, (-0.6_f64).asin()))
}

/// A bar whose outline comes to the plate at a corner, and again inside a
/// half circle that touches it.
fn corner_and_tangent() -> Body<f64> {
    lying(&vec![
        (0.0, 1.0, 0.0),
        (0.3, 1.3, 1.0),
        (0.9, 1.3, 0.0),
        (0.9, 1.8, 0.0),
        (0.0, 1.8, 0.0),
    ])
}

/// The part of a ball of radius 0.5 about height `z` between the heights of
/// `kept`, its poles cut away with the rest: its round wall is one face, and
/// its rim the whole of that face's boundary.
fn cap(z: f64, kept: (f64, f64)) -> Body<f64> {
    let (centre, pole) = (Vec3::new(0.0, 0.0, z), Vec3::new(1.0, 0.0, 0.0));
    let ball = finished("the ball", ball_poled(0.5, centre, pole, tol()), tol());
    let part = brick::<f64>((-2.0, 2.0), (-2.0, 2.0), kept, tol());
    let part = finished("the part kept", part, tol());
    match topo::intersect(&ball, &part, tol()) {
        Ok(topo::BooleanResult::Body(b)) => b.body.into_body(),
        other => panic!("the cap: {:?}", other.map(|_| "empty")),
    }
}

/// Half a torus on its two rims at the plate's top, `up` from it or down.
fn half_torus(up: bool) -> Body<f64> {
    let outline = [(0.4, 1.0, 0.0), (1.0, 1.0, 1.0)];
    let under = [(0.4, 1.0, 1.0), (1.0, 1.0, 0.0)];
    revolved(if up { &outline } else { &under })
}

/// How many of the body's vertices, a pole that is one included, are off the
/// plate's top.
fn off_the_top(body: &Body<f64>) -> usize {
    let on = |p: Point3<f64>| (p.z - 1.0).abs() < 1e-9;
    (body.vertex_points()).filter(|&(_, p)| !on(p)).count()
}

#[test]
fn a_wall_on_the_plate_by_its_whole_boundary_clears() {
    for (what, post) in [
        ("a dome on its rim", cap(0.8, (1.0, 3.0))),
        ("half a torus on its two rims", half_torus(true)),
    ] {
        assert_eq!(off_the_top(&post), 0, "{what}: its boundary is on the top");
        unplaced(what, &post);
    }
    let up = Vec3::new(0.0, 0.0, 1.0);
    sound(
        "a ball on its pole",
        &ball_poled(0.5, Vec3::new(0.0, 0.0, 1.5), up, tol()),
    );
}

#[test]
fn a_wall_below_the_plate_by_its_whole_boundary_is_never_sound() {
    for (what, post) in [
        ("a bowl 0.3 below its rim", cap(1.2, (-1.0, 1.0))),
        ("half a torus 0.3 below its two rims", half_torus(false)),
    ] {
        assert_eq!(off_the_top(&post), 0, "{what}: its boundary is on the top");
        never_sound(what, (0.3, 1e-3), &post);
    }
}

#[test]
fn a_wall_back_through_the_plate_is_never_sound() {
    never_sound("a ring sunk 0.157", (0.1566, 1e-3), &ring(0.8));
    never_sound("a bar sunk 0.2", (0.2, 1e-3), &sunk_bar());
}

#[test]
fn a_spline_wall_back_through_the_plate_is_never_sound() {
    never_sound("a tube sunk 0.05", (0.05, 0.03), &bent_tube(1.15));
}

#[test]
fn a_second_touch_is_not_sound_for_the_corner_on_record() {
    // No corner of a bar is below the plate: none decides the answer by itself.
    let least = |body: &Body<f64>| (body.vertex_points()).fold(f64::MAX, |z, (_, p)| z.min(p.z));
    for bar in [corner_and_tangent(), sunk_bar()] {
        assert!((least(&bar) - 1.0).abs() < 1e-12);
    }
    never_sound(
        "a corner and a tangency",
        (0.0, 1e-3),
        &corner_and_tangent(),
    );
}

#[test]
fn a_wall_that_dips_beside_its_foot_is_never_sound() {
    let eps = tol().get().eps;
    // Nearer than this a sketch does not tell the arc from one along the foot.
    let least = 100.0 * eps;
    for dip in [1e-3_f64.max(least), 1e-5_f64.max(least), least] {
        never_sound(
            &format!("a dip of {dip:e}"),
            (dip, 0.5 * dip),
            &dipping_ring(dip),
        );
    }
}

#[test]
fn a_post_on_its_foot_is_sound() {
    sound("a round post", &standing(&[round((0.0, 0.0), 0.5, 0.2)]));
    sound(
        "a tube",
        &standing(&[
            round((0.0, 0.0), 0.5, 0.2),
            round((0.0, 0.0), 0.3, 0.9)
                .into_iter()
                .rev()
                .map(|(x, y, b)| (x, y, -b))
                .collect(),
        ]),
    );
    let (r, b) = (0.2, (PI / 8.0).tan());
    sound(
        "a block with rounded corners",
        &standing(&[vec![
            (r, 0.0, 0.0),
            (1.0 - r, 0.0, b),
            (1.0, r, 0.0),
            (1.0, 1.0 - r, b),
            (1.0 - r, 1.0, 0.0),
            (r, 1.0, b),
            (0.0, 1.0 - r, 0.0),
            (0.0, r, b),
        ]]),
    );
}

#[test]
fn a_turned_post_on_its_foot_is_sound() {
    sound("a ring that flares up", &ring(-0.2));
    sound(
        "a cone",
        &revolved(&[
            (0.0, 1.0, 0.0),
            (0.5, 1.0, 0.0),
            (0.2, 1.6, 0.0),
            (0.0, 1.6, 0.0),
        ]),
    );
    sound(
        "a shallow cone",
        &revolved(&[
            (0.0, 1.0, 0.0),
            (0.9, 1.0, 0.0),
            (0.2, 1.05, 0.0),
            (0.0, 1.05, 0.0),
        ]),
    );
    let sweep = PI / 2.0 + 0.3_f64.atan2(0.4);
    sound(
        "a ball cut flat below its middle",
        &revolved(&[
            (0.0, 1.0, 0.0),
            (0.4, 1.0, (sweep / 4.0).tan()),
            (0.0, 1.8, 0.0),
        ]),
    );
    // The torus's lowest circle is the foot's own rim.
    sound(
        "a foot flaring out tangent to the plate",
        &revolved(&[
            (0.0, 1.0, 0.0),
            (0.6, 1.0, -(PI / 8.0).tan()),
            (0.3, 1.3, 0.0),
            (0.3, 1.8, 0.0),
            (0.0, 1.8, 0.0),
        ]),
    );
}

#[test]
fn a_skinned_post_on_its_foot_is_sound() {
    let up = Affine3::translation(Vec3::new(0.0, 0.0, 1.0));
    sound("a skinned post", &moved(&lofted_cylinder(1.0, tol()), &up));
    sound("a bent tube that stays clear", &bent_tube(1.5));
}

/// A ball about height 1.3 less a wedge whose upright edge is 0.4 out: a
/// corner of its wall is on the plate's top, and the wall goes 0.2 below it
/// inside itself, with no edge there. Every other vertex is above the top.
#[test]
fn a_ball_that_dips_beside_its_corner_is_never_sound() {
    let (centre, pole) = (Vec3::new(0.0, 0.0, 1.3), Vec3::new(0.0, 1.0, 0.0));
    let ball = finished("the ball", ball_poled(0.5, centre, pole, tol()), tol());
    let wedge = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 3.0), tol());
    let wedge = moved(&wedge, &turn_about([0.0; 3], [0.0, 0.0, 1.0], -PI / 4.0));
    let wedge = moved(&wedge, &Affine3::translation(Vec3::new(0.4, 0.0, 0.0)));
    let wedge = finished("the wedge", wedge, tol());
    let post = match topo::subtract(&ball, &wedge, tol()) {
        Ok(topo::BooleanResult::Body(b)) => b.body.into_body(),
        other => panic!("the notched ball: {:?}", other.map(|_| "empty")),
    };
    let least = (post.vertex_points()).fold(f64::MAX, |z, (_, p)| z.min(p.z));
    assert!((least - 1.0).abs() < 1e-9, "no vertex is below the top");
    never_sound("a ball 0.2 below its corner", (0.2, 1e-3), &post);
}

/// **A bar lying on the plate, with the pair of its wall and the top on
/// record**: each end of the bar touches the top at the lowest point of its
/// arc, which is on the line that the pair's record is of. So nothing more is
/// asked of the wall. What bounds the touch is asked: a record at each end of
/// the line, which is the arc's on the top.
#[test]
fn a_bar_lying_on_its_wall_needs_no_more_on_record_than_its_ends() {
    for turned in [
        Affine3::identity(),
        turn_about([0.3, -0.2, 0.7], [0.48, 0.6, 0.64], 0.7),
    ] {
        for swapped in [false, true] {
            let s = stood(&lying(&round((0.5, 1.5), 0.5, PI / 2.0)), swapped, &turned);
            let read = |cells: &[(Cell, Cell)]| {
                validate_pseudomanifold(&s.body, &records(&s.body, cells), tol()).map(|_| ())
            };
            let is_end = |e: &ValidationError| {
                let end = |c: &CensusContact| matches!(c, CensusContact::FaceFaceTangentEnd { .. });
                matches!(e, ValidationError::UnrecordedContact { contact, .. } if end(contact))
            };
            let walls = (s.body.faces().map(|(f, _)| f))
                .filter(|&f| !matches!(s.body.face_surface(f), Ok(geom::Surface::Plane { .. })));
            let lies: Vec<_> = walls
                .filter(|&w| {
                    let found = read(&[(Cell::Face(s.top), Cell::Face(w))]);
                    matches!(found, Err(found) if found.len() == 2 && found.iter().all(is_end))
                })
                .collect();
            let [wall] = lies[..] else {
                panic!("the one wall that lies on the top: {lies:?}");
            };
            let arcs = (face_edges(&s.body, wall).into_iter())
                .filter(|&e| topo::query::edge_carrier_kind(&s.body, e) == Some(CurveKind::Circle));
            let ended = [Cell::Face(wall)].into_iter().chain(arcs.map(Cell::Edge));
            let ended: Vec<_> = ended.map(|c| (Cell::Face(s.top), c)).collect();
            assert_eq!(ended.len(), 3, "an arc at each end of the bar");
            assert_eq!(read(&ended), Ok(()));
        }
    }
}
