//! A solid that an op makes of several pieces of an operand is made by the op,
//! and so is every meeting inside it (`docs/DESIGN.md`, `[topology.tiers]`).
//! While the pieces are two solids the at-rest census says that they touch, or
//! that it could not look. Inside one solid it says neither, so an op that
//! joins two pieces whose touch no record states refuses and names them, and
//! one whose pieces a reading parts builds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::rigid;
use geom_core::{Affine3, Point2, Point3, RigidMotion, Tol, Vec3, WorkAllowance};
use sweep::blend::build::fillet_edges;
use sweep::test_support::{
    ball_poled_z, brick, cylinder_of_arcs_at, lofted_cylinder, revolved_about_y,
};
use topo::{
    Assembled, AtRestBody, Body, BooleanError, BooleanOp, BooleanResult, Built, Cell, Cited, Cites,
    Contact, ContactRecords, Operand, SweepStrategy,
};

fn tol() -> Tol {
    Tol::witness()
}

fn finished(body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(Built::of(body), tol()).unwrap()
}

/// `solids` as one operand: each stands as it is, whatever the census says
/// of how they meet.
fn assembled(solids: impl IntoIterator<Item = Body<f64>>) -> AtRestBody<f64> {
    let mut solids = solids.into_iter();
    let mut all = solids.next().unwrap();
    for s in solids {
        topo::graft_disjoint_all_keyed(&mut all, &s).unwrap();
    }
    topo::finish_assembled(Assembled::of_solids(all), tol())
        .unwrap()
        .body
}

type Ran = Result<BooleanResult<f64>, BooleanError>;

fn op(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Ran {
    topo::boolean_op_with(op, a, b, SweepStrategy::Realized, tol())
}

fn built(what: &str, ran: Ran) -> AtRestBody<f64> {
    match ran {
        Ok(BooleanResult::Body(out)) => out.body,
        Ok(BooleanResult::Empty) => panic!("{what}: empty"),
        Err(e) => panic!("{what}: {e}"),
    }
}

/// `ran` built one solid, which passes the at-rest gate.
fn one_sound_solid(what: &str, ran: Ran) {
    let body = built(what, ran);
    assert_eq!(body.solids().count(), 1, "{what}");
    topo::validate_pseudomanifold(&body, body.records(), tol())
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
}

/// `ran` refuses the two solids of `of`, its operand `side`, for a touch that
/// nothing states, and names a face of each. `seen` is whether the operand's
/// census finds the touch, or only could not look.
fn refuses_the_touch(what: &str, side: Operand, of: &AtRestBody<f64>, seen: bool, ran: Ran) {
    let refused = ran.map(|_| ()).unwrap_err();
    let BooleanError::JoinedTouchUnsettled {
        operand,
        solids,
        faces,
        finding,
    } = &refused
    else {
        panic!("{what}: {refused}")
    };
    assert_eq!(*operand, side, "{what}");
    assert_ne!(solids[0], solids[1], "{what}");
    let of_faces = faces.map(|f| of.solid_of_face(f).unwrap());
    assert_eq!(of_faces, *solids, "{what}");
    let found = matches!(**finding, topo::ValidationError::UnrecordedContact { .. });
    assert_eq!(found, seen, "{what}: {finding:?}");
}

fn moved(body: &Body<f64>, by: &RigidMotion<f64>) -> Body<f64> {
    topo::transform_rigid(body, by).unwrap()
}

fn lifted(body: &Body<f64>, z: f64) -> Body<f64> {
    moved(
        body,
        &RigidMotion::translation(Vec3::new(0.0, 0.0, z)).unwrap(),
    )
}

/// An upright rod of radius `r` about `(x, y)`.
fn rod(r: f64, (x, y): (f64, f64), z: (f64, f64)) -> Body<f64> {
    cylinder_of_arcs_at(2, r, Point2::new(x, y), z.0, z.1 - z.0, tol())
}

/// `body` turned about the z axis, so that no seam of it lies where it
/// touches another piece.
fn rolled(body: &Body<f64>) -> Body<f64> {
    let z = Vec3::new(0.0, 0.0, 1.0);
    let turn = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), z, 0.3);
    moved(body, &rigid(&turn, tol()))
}

/// A rod of radius `r` about the origin's y axis, lifted to height `z`.
fn along_y(r: f64, z: f64) -> Body<f64> {
    let upright = rolled(&rod(r, (0.0, 0.0), (-2.5, 2.5)));
    lifted(&moved(&upright, &RigidMotion::axes_zx(Point3::origin())), z)
}

/// A rod of radius `r` about the origin's x axis, lifted to height `z`.
fn along_x(r: f64, z: f64) -> Body<f64> {
    let upright = rolled(&rod(r, (0.0, 0.0), (-2.5, 2.5)));
    lifted(&moved(&upright, &RigidMotion::axes_yz(Point3::origin())), z)
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished(brick(x, y, z, tol()))
}

/// `body` with the rod along y of radius `r` cut from it.
fn coped(body: Body<f64>, r: f64) -> Body<f64> {
    let cut = op(
        BooleanOp::Subtract,
        &finished(body),
        &finished(along_y(r, 0.0)),
    );
    Body::clone(&built("a cope", cut))
}

/// Two rods side by side, `gap` apart, along the line `x = 0.5, y = 0`.
fn side_by_side(gap: f64) -> AtRestBody<f64> {
    let at = 0.5 + gap / 2.0;
    assembled([
        rod(0.5, (0.5, -at), (-1.0, 1.0)),
        rod(0.5, (0.5, at), (-1.0, 1.0)),
    ])
}

/// The halves of a rod whose middle a rod of its own radius is cut from, which
/// touch at two points, moved `gap` apart.
fn halves(gap: f64) -> AtRestBody<f64> {
    let upper = coped(rod(0.5, (0.0, 0.0), (0.0, 1.5)), 0.5);
    let lower = coped(rod(0.5, (0.0, 0.0), (-1.5, 0.0)), 0.5);
    assembled([upper, lifted(&lower, -gap)])
}

#[test]
fn a_cut_whose_tool_joins_two_rods_that_touch_along_a_line_refuses() {
    let from = block((0.2, 2.0), (-2.0, 2.0), (-2.0, 2.0));
    let rods = side_by_side(0.0);
    let cut = op(BooleanOp::Subtract, &from, &rods);
    refuses_the_touch("rods that touch", Operand::B, &rods, true, cut);
}

/// A cut unites the overlapping solids of its tool before it reads the tool,
/// and the refusal is still in the tool's keys: a fused solid is no one of the
/// tool's, so it reads as the null key, and the rod left alone as itself.
#[test]
fn a_refusal_of_a_tool_whose_solids_a_cut_fused_names_the_tools_own_cells() {
    let from = block((0.2, 2.0), (-2.0, 2.0), (-2.0, 2.0));
    let through = brick((0.3, 0.7), (-1.5, -0.3), (-0.5, 0.5), tol());
    let tool = assembled([
        rod(0.5, (0.5, -0.5), (-1.0, 1.0)),
        through,
        rod(0.5, (0.5, 0.5), (-1.0, 1.0)),
    ]);
    let alone = tool.solids().last().unwrap().0;
    let refused = op(BooleanOp::Subtract, &from, &tool)
        .map(|_| ())
        .unwrap_err();
    let BooleanError::JoinedTouchUnsettled {
        operand: Operand::B,
        solids,
        faces,
        finding,
    } = refused
    else {
        panic!("{refused}")
    };
    let null = topo::SolidKey::default();
    assert!(
        solids == [alone, null] || solids == [null, alone],
        "{solids:?}"
    );
    for (solid, face) in solids.into_iter().zip(faces) {
        let of = tool.solid_of_face(face);
        assert_eq!(of == Some(alone), solid == alone, "{faces:?}");
        assert!(of.is_some() || face == topo::FaceKey::default(), "{face:?}");
    }
    let row = topo::census_contact_row(&finding).unwrap_or_else(|| panic!("{finding:?}"));
    let on = row.cells.map(|cell| topo::census_cell_solid(&tool, cell));
    assert!(on.contains(&Some(alone)), "{finding:?}");
    assert!(on.iter().any(|&s| s != Some(alone)), "{finding:?}");
}

/// Two pieces within the band of each other cannot be told from two that touch.
#[test]
fn rods_within_the_band_of_each_other_refuse_and_rods_past_it_are_cut() {
    let from = block((0.2, 2.0), (-2.0, 2.0), (-2.0, 2.0));
    let near = side_by_side(5.0 * tol().eps());
    let cut = op(BooleanOp::Subtract, &from, &near);
    refuses_the_touch("rods 5 ε apart", Operand::B, &near, false, cut);
    let past = side_by_side(1e3 * tol().eps());
    one_sound_solid("rods past the band", op(BooleanOp::Subtract, &from, &past));
}

/// The op need not reach the touch: the solid it makes holds it all the same.
#[test]
fn a_union_that_joins_two_halves_that_touch_at_points_refuses() {
    let touching = halves(0.0);
    let bar = block((-0.1, 0.1), (-0.1, 0.1), (-1.0, 1.0));
    let joined = op(BooleanOp::Union, &touching, &bar);
    refuses_the_touch("a bar", Operand::A, &touching, true, joined);
    // This one takes in one of the two points.
    let side = block((0.2, 2.0), (-2.0, 2.0), (-2.0, 2.0));
    let joined = op(BooleanOp::Union, &touching, &side);
    refuses_the_touch("a block", Operand::A, &touching, true, joined);
}

/// Cut from one rod, the halves are tied where they touch: the cut gives the
/// two vertices there one point, and adds a record only where both rods have a
/// seam. Either says the touch, so an op joins the halves wherever the seams
/// are.
#[test]
fn halves_that_the_cut_itself_tied_are_joined_wherever_the_seams_lie() {
    let bar = block((-0.1, 0.1), (-0.1, 0.1), (-1.0, 1.0));
    let side = block((0.2, 2.0), (-2.0, 2.0), (-2.0, 2.0));
    let seams_at_the_touch = rod(0.5, (0.0, 0.0), (-2.5, 2.5));
    let laid = |upright: &Body<f64>| {
        let x = Vec3::new(1.0, 0.0, 0.0);
        let quarter = core::f64::consts::FRAC_PI_2;
        let turn = Affine3::rotation_about_axis(Point3::origin(), x, quarter);
        finished(moved(upright, &rigid(&turn, tol())))
    };
    let host = rod(0.5, (0.0, 0.0), (-1.5, 1.5));
    for (what, host, tool, records) in [
        ("both", host.clone(), seams_at_the_touch.clone(), 2),
        ("the host's", host.clone(), rolled(&seams_at_the_touch), 0),
        ("the tool's", rolled(&host), seams_at_the_touch.clone(), 0),
        ("neither", rolled(&host), rolled(&seams_at_the_touch), 0),
    ] {
        let cut = op(BooleanOp::Subtract, &finished(host), &laid(&tool));
        let halves = built(what, cut);
        assert_eq!(halves.solids().count(), 2, "{what}");
        assert_eq!(halves.records().rows().len(), records, "{what}");
        one_sound_solid(what, op(BooleanOp::Union, &halves, &bar));
        one_sound_solid(what, op(BooleanOp::Union, &bar, &halves));
        one_sound_solid(what, op(BooleanOp::Union, &halves, &side));
        one_sound_solid(what, op(BooleanOp::Subtract, &side, &halves));
    }
}

/// A tie at one place says nothing of another that the census finds. The halves
/// touch at two points, on the same faces: with one of the two on record they
/// refuse, though every two faces have a tie, and with both they are joined.
#[test]
fn halves_with_one_of_their_two_touches_on_record_refuse() {
    let bar = block((-0.1, 0.1), (-0.1, 0.1), (-1.0, 1.0));
    let raw = Body::clone(&halves(0.0));
    let unsaid = topo::validate_pseudomanifold(&raw, &ContactRecords::default(), tol());
    let touches: Vec<[Cell; 2]> = (unsaid.unwrap_err().iter())
        .filter_map(|finding| topo::census_contact_row(finding).map(|row| row.cells))
        .collect();
    assert_eq!(touches.len(), 2, "{touches:?}");
    let recording = |touches: &[[Cell; 2]]| {
        let records = touches.iter().map(|&[a, b]| {
            let contact = Contact::new(&raw, a, b).unwrap();
            Cited::new(contact, Cites::decided(0))
        });
        let body = Built::of(raw.clone()).recording(records.collect());
        topo::finish(body, tol()).unwrap()
    };
    for one in touches.chunks(1) {
        let halves = recording(one);
        let joined = op(BooleanOp::Union, &halves, &bar);
        refuses_the_touch("one on record", Operand::A, &halves, true, joined);
    }
    let both = op(BooleanOp::Union, &recording(&touches), &bar);
    one_sound_solid("both on record", both);
}

/// **A record of one touch says nothing of a second that the census cannot
/// see.** A rod lies along x on a ring and touches it at two places: at the
/// ridge its end is cut to, whose lowest corner is a vertex on the ring's wall,
/// and across the ring from there, inside both walls. The first is on record.
/// An op refuses that makes one solid of the two and keeps the second touch on
/// faces that hold nothing of the first. One that keeps both touches on one
/// pair of faces builds
/// (`work/importgate/two-joined-faces-recorded-at-one-place-may-touch-unsaid-at-another.md`).
#[test]
fn a_ring_and_a_rod_with_one_of_their_two_touches_on_record_refuse() {
    let turned = |body: &Body<f64>, about: Vec3<f64>, by: f64| {
        let turn = Affine3::rotation_about_axis(Point3::origin(), about, by);
        moved(body, &rigid(&turn, tol()))
    };
    let tube = [0.7, 1.3].map(|x| (Point2::new(x, 0.0), 1.0));
    let upright = revolved_about_y(tube.to_vec(), sweep::Revolution::Full, tol());
    let quarter = core::f64::consts::FRAC_PI_2;
    let flat = turned(&upright, Vec3::unit_x(), quarter);
    let ring = turned(&flat, Vec3::unit_z(), 0.4);
    let ridge = [
        (-1.6, -0.5),
        (0.5, -0.5),
        (1.0, 0.0),
        (0.5, 0.5),
        (-1.6, 0.5),
    ]
    .map(|(x, y)| (Point2::new(x, y), 0.0));
    let ends = finished(sweep::test_support::prism_at(
        ridge.to_vec(),
        0.0,
        1.0,
        tol(),
    ));
    let long = finished(along_x(0.25, 0.55));
    let rod = built("the rod", op(BooleanOp::Intersect, &long, &ends)).into_body();

    let mut raw = ring;
    topo::graft_disjoint_all_keyed(&mut raw, &rod).unwrap();
    let at = Point3::new(1.0, 0.0, 0.3);
    let corner = (raw.vertex_points()).find(|(_, p)| (*p - at).norm() < 1e-6);
    let (corner, _) = corner.expect("the ridge's lowest corner");
    let on_ring: Vec<_> = (raw.faces().map(|(f, _)| f))
        .filter(|&f| raw.face_surface(f).unwrap().kind() == geom::SurfaceKind::Torus)
        .filter_map(|f| Contact::new(&raw, Cell::Vertex(corner), Cell::Face(f)).ok())
        .collect();
    let both = (on_ring.iter())
        .find_map(|&touch| {
            let records = [Cited::new(touch, Cites::decided(0))].into_iter().collect();
            let body = Built::of(raw.clone()).recording(records);
            topo::finish(body, tol()).ok()
        })
        .expect("the record names the wall that holds the corner");

    // The host's sides at y ±0.6 cut the ring's walls between the two touches.
    let host = block((-2.0, 2.0), (-0.6, 0.6), (-0.7, 1.2));
    let deep = block((-2.0, 2.0), (-0.6, 0.6), (-1.4, 1.2));
    let gap = block((-0.3, 0.3), (-1.0, 1.0), (-0.7, 2.0));
    let bent = finished(built("the bent host", op(BooleanOp::Subtract, &deep, &gap)).into_body());
    for (what, host) in [("a block", &host), ("a bent block", &bent)] {
        let cut = op(BooleanOp::Subtract, host, &both);
        refuses_the_touch(what, Operand::B, &both, false, cut);
    }
    for (what, over) in [
        ("a slab", block((-0.3, 0.3), (-2.0, 2.0), (-1.0, 0.5))),
        ("a tall slab", block((-0.3, 0.3), (-2.0, 2.0), (-1.0, 1.5))),
        ("a low slab", block((-0.3, 0.3), (-2.0, 2.0), (-1.0, 0.31))),
        ("an arm", block((-0.4, -0.2), (-1.0, 0.5), (0.0, 0.9))),
    ] {
        let joined = op(BooleanOp::Union, &both, &over);
        refuses_the_touch(what, Operand::A, &both, false, joined);
    }
}

/// The two ways out that the refusal names.
#[test]
fn halves_moved_apart_or_whose_touch_is_taken_in_are_joined() {
    let bar = block((-0.1, 0.1), (-0.1, 0.1), (-1.2, 1.0));
    let apart = op(BooleanOp::Union, &halves(0.1), &bar);
    one_sound_solid("moved apart", apart);
    let over = block((-2.0, 2.0), (-2.0, 2.0), (-0.3, 0.3));
    let taken_in = op(BooleanOp::Union, &halves(0.0), &over);
    one_sound_solid("both points taken in", taken_in);
}

/// **Two pieces whose touch an op takes in are joined, though faces of theirs
/// elsewhere are twenty tolerances apart.** Each is a rod, the two touching along
/// a line, with a neck up to a head, and the heads all but meet. That gap is past
/// the band and what the two faces can be off by, so the touch, which the operand
/// left open, is the only place that it was. Red where the heads are asked to be
/// clear by the boxes' pads as well.
#[test]
fn pieces_near_each_other_beside_a_touch_that_is_taken_in_are_joined() {
    let half_gap = 10.0 * tol().eps();
    // The heads share no plane but the two that face each other.
    let piece = |side: f64, y: (f64, f64), z: (f64, f64)| {
        let across = |near: f64, far: f64| {
            (
                f64::min(side * near, side * far),
                f64::max(side * near, side * far),
            )
        };
        let neck = block(across(0.2, 0.8), (-0.2, 0.2), (0.5, 1.7));
        let head = block(across(half_gap, 0.9), y, z);
        let rod = finished(rod(0.5, (side * 0.5, 0.0), (0.0, 1.0)));
        [neck, head].into_iter().fold(rod, |all, part| {
            built("a piece", op(BooleanOp::Union, &all, &part))
        })
    };
    let two = assembled(
        [
            piece(-1.0, (-0.3, 0.3), (1.5, 2.0)),
            piece(1.0, (-0.4, 0.4), (1.4, 2.1)),
        ]
        .map(AtRestBody::into_body),
    );
    let over = block((-2.0, 2.0), (-1.0, 1.0), (-0.5, 1.2));
    one_sound_solid("the rods taken in", op(BooleanOp::Union, &two, &over));
}

/// Two walls that touch at a point inside both leave no edge or vertex for the
/// census to find, which says no more than that it could not look: the same as
/// it says of two that are clear.
#[test]
fn walls_that_kiss_inside_both_refuse_and_walls_clear_of_each_other_are_joined() {
    let crossed = |gap: f64| assembled([along_y(0.5, 0.0), along_x(0.5, 1.0 + gap)]);
    let post = block((0.05, 0.25), (0.05, 0.25), (-0.2, 1.2));
    let kissing = crossed(0.0);
    let joined = op(BooleanOp::Union, &kissing, &post);
    refuses_the_touch("crossed rods", Operand::A, &kissing, false, joined);
    one_sound_solid(
        "crossed rods apart",
        op(BooleanOp::Union, &crossed(1e-3), &post),
    );

    let ball = |x: f64| {
        let ball = rolled(&ball_poled_z(0.5, Vec3::new(0.0, 0.0, 0.0), tol()));
        let to = RigidMotion::translation(Vec3::new(x, 0.0, 0.0)).unwrap();
        moved(&ball, &to)
    };
    let balls = |gap: f64| assembled([ball(0.0), ball(1.0 + gap)]);
    let bar = block((-0.2, 1.2), (0.1, 0.3), (0.1, 0.3));
    let kissing = balls(0.0);
    let joined = op(BooleanOp::Union, &kissing, &bar);
    refuses_the_touch("two balls", Operand::A, &kissing, false, joined);
    one_sound_solid("two balls apart", op(BooleanOp::Union, &balls(1e-3), &bar));
}

/// As [`walls_that_kiss_inside_both_refuse_and_walls_clear_of_each_other_are_joined`],
/// of a ring's wall that a rod kisses. The two are cut from a block: a union
/// asks first whether they overlap, which it does not read of the ring.
#[test]
fn a_ring_that_a_rod_kisses_refuses_and_clear_of_it_is_cut() {
    // A ring about y, its tube of radius 0.3, under a rod along z.
    let ring = |gap: f64| {
        let tube = vec![(Point2::new(0.7, 0.0), 1.0), (Point2::new(1.3, 0.0), 1.0)];
        let ring = revolved_about_y(tube, sweep::Revolution::Full, tol());
        let y = Vec3::new(0.0, 1.0, 0.0);
        let turn = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), y, 0.3);
        let ring = moved(&ring, &rigid(&turn, tol()));
        assembled([ring, rod(0.5, (1.0, 0.8 + gap), (-1.0, 1.0))])
    };
    let from = block((0.0, 2.0), (-1.0, 2.0), (-0.9, 0.9));
    let kissing = ring(0.0);
    let cut = op(BooleanOp::Subtract, &from, &kissing);
    refuses_the_touch("a ring", Operand::B, &kissing, false, cut);
    let clear = op(BooleanOp::Subtract, &from, &ring(1e-3));
    one_sound_solid("a ring apart", clear);
}

/// The same of a lofted wall. The union refuses the kiss before it asks how
/// the two meet, since it does not read whether they overlap.
#[test]
fn a_lofted_wall_that_a_rod_kisses_refuses_and_clear_of_it_is_joined() {
    // A lofted cylinder of radius 1, beside a level rod turned to kiss it
    // between two of its seams.
    let lofted = |gap: f64| {
        let level = along_y(0.5, 1.0);
        let beside = RigidMotion::translation(Vec3::new(1.5 + gap, 0.0, 0.0)).unwrap();
        let z = Vec3::new(0.0, 0.0, 1.0);
        let turn = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), z, 0.8);
        let level = moved(&moved(&level, &beside), &rigid(&turn, tol()));
        assembled([lofted_cylinder(2.0, tol()), level])
    };
    let over = block((0.1, 3.0), (0.1, 3.0), (0.2, 1.8));
    let refused = op(BooleanOp::Union, &lofted(0.0), &over).map(|_| ());
    let refused = refused.unwrap_err();
    assert!(
        matches!(
            refused,
            BooleanError::SolidsOverlap {
                operand: Operand::A,
                unread: Some(_),
                ..
            }
        ),
        "{refused}"
    );
    let clear = op(BooleanOp::Union, &lofted(1e-3), &over);
    one_sound_solid("a lofted wall apart", clear);
}

/// A rod's end coped to a rod that it clears lies in no box apart from it, so
/// the census could not look. An op reads the two walls against each other, as
/// it does where they are its two operands.
#[test]
fn a_coped_end_that_clears_its_rod_is_joined_in_every_order() {
    let bar = block((-0.1, 0.1), (-0.1, 0.1), (-0.3, 1.0));
    let end = coped(rod(0.4, (0.0, 0.0), (0.0, 1.5)), 0.6);
    let host = along_y(0.5, 0.0);
    let pair = assembled([end.clone(), host.clone()]);
    one_sound_solid("assembled", op(BooleanOp::Union, &pair, &bar));

    let (end, host) = (finished(end), finished(host));
    let loose = built("the two", op(BooleanOp::Union, &host, &end));
    assert_eq!(loose.solids().count(), 2);
    one_sound_solid("the bar last", op(BooleanOp::Union, &loose, &bar));
    let loose = built("the two, turned about", op(BooleanOp::Union, &end, &host));
    one_sound_solid("the end first", op(BooleanOp::Union, &loose, &bar));
    let on_the_bar = built("the bar", op(BooleanOp::Union, &host, &bar));
    one_sound_solid("the end last", op(BooleanOp::Union, &on_the_bar, &end));

    let backed_off = coped(rod(0.5, (0.0, 0.0), (0.0, 1.5)), 0.5);
    let pair = assembled([backed_off, along_y(0.5, -0.1)]);
    one_sound_solid("backed off", op(BooleanOp::Union, &pair, &bar));
}

/// Two pieces that stay two solids are the operand's own affair.
#[test]
fn pieces_that_an_op_leaves_apart_are_not_asked_about() {
    let rods = side_by_side(0.0);
    let far = block((5.0, 6.0), (5.0, 6.0), (0.0, 1.0));
    let beside = built("a block apart", op(BooleanOp::Union, &rods, &far));
    assert_eq!(beside.solids().count(), 3);
}

/// **No door but the Boolean joins two solids**: each keeps a rod and a block
/// that touch, with nothing to say so, two.
#[test]
fn the_other_doors_keep_two_pieces_that_touch_two_solids() {
    let pair = || {
        assembled([
            brick((-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0), tol()),
            rod(0.5, (1.5, 0.0), (0.2, 0.8)),
        ])
    };
    let of = pair();
    // The brick's face at x = -1, which no part of the touch is on.
    let far = (of.faces())
        .map(|(f, _)| f)
        .find(|&f| topo::face_normal::face_plane(&of, f).is_some_and(|p| p.normal.x < -0.5))
        .unwrap();
    let on_far = |v| topo::readback::vertex_point(&of, v).unwrap().x < -0.5;
    let edge = (of.edges())
        .map(|(e, _)| e)
        .find(|&e| {
            let (a, b) = of.edge_vertices(e).unwrap();
            on_far(a) && on_far(b)
        })
        .unwrap();
    let two = |what: &str, body: &Body<f64>| assert_eq!(body.solids().count(), 2, "{what}");

    let round = fillet_edges(&of, &[edge], 0.1, tol()).unwrap();
    two("a fillet", &round.body);
    let hollow = crate::common::shell_flat(&of, 0.05, &[far], tol(), WorkAllowance::ONE);
    two("a shell", &hollow.unwrap().body);
    let mut pushed = Body::clone(&of);
    topo::replace_face_offset(&mut pushed, far, 0.1, tol(), WorkAllowance::ONE).unwrap();
    two("a face moved", &pushed);
}
