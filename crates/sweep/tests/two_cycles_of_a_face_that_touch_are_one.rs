//! **Where two cycles of one face of a union touch, the face has one cycle
//! that passes the point twice** (DESIGN `[topology.tiers]`: a face's
//! cycles do not meet). Two parts that touch along a line are joined first,
//! and a slab that crosses the line after them: on the slab's face each
//! part leaves its own section, and the sections touch where the line
//! passes through.
//!
//! Each pose is built in every fold order, in both operand orders of the
//! last step. Where the slab goes on before the second part, the join meets
//! the point as a crossing and splices there itself, so those orders say
//! what the others owe: one volume, one count of each cell, one vertex at
//! each touch. The volume is the parts' own, less what each shares with the
//! slab. Each result is read at tier 3′ with its records, and meshed.
//!
//! The poses: two edges that touch inside both (a rod on a plate's side,
//! two rods), a vertex on an edge and two vertices (posts by their corners,
//! a rod on a ridge), parts standing on the slab's face, several parts round
//! one line, the slab's face a cylinder, parts a fraction of ε
//! apart or into each other, and touches that close a round, whose last cuts
//! the face apart (`crates/topo/src/boolean/cut_apart.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished, prism_at};
use topo::{AtRestBody, BooleanBody, BooleanResult, Cell, FaceKey, VertexKey};

type Solid = AtRestBody<f64>;

fn tol() -> Tol {
    Tol::witness()
}

fn eps() -> f64 {
    tol().eps()
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Solid {
    finished("block", brick::<f64>(x, y, z, tol()), tol())
}

/// The plate whose side `y = 2` the parts touch.
fn plate() -> Solid {
    block((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0))
}

/// A prism over `ring` (each corner with its side's bulge), z from −0.5
/// to 1.5.
fn upright(ring: Vec<(Point2<f64>, f64)>) -> Solid {
    finished("upright", prism_at(ring, -0.5, 2.0, tol()), tol())
}

/// A rod of radius `r` about `(x, y)`, its two seams turned by `spin`.
fn rod_of(r: f64, (x, y): (f64, f64), spin: f64) -> Solid {
    let at = |a: f64| (Point2::new(x + r * a.cos(), y + r * a.sin()), 1.0);
    upright(vec![at(spin), at(spin + PI)])
}

fn rod(at: (f64, f64), spin: f64) -> Solid {
    rod_of(0.5, at, spin)
}

/// A square post about `(x, y)`, a corner on each axis.
fn post((x, y): (f64, f64)) -> Solid {
    let corner = |a: f64| (Point2::new(x + 0.5 * a.cos(), y + 0.5 * a.sin()), 0.0);
    upright((0..4).map(|k| corner(FRAC_PI_2 * f64::from(k))).collect())
}

fn moved(solid: &topo::Body<f64>, by: &Affine3<f64>) -> Solid {
    let by = geom_core::test_support::rigid(by, tol());
    finished("moved", topo::transform_rigid(solid, &by).unwrap(), tol())
}

fn volume(solid: &Solid) -> f64 {
    topo::test_support::pinned_volume("a part", solid, tol()).volume
}

fn union(a: &Solid, b: &Solid) -> Result<BooleanBody<f64>, String> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(b)) => Ok(b),
        Ok(BooleanResult::Empty) => panic!("a union is not empty"),
        Err(e) => Err(format!("{e:?}")),
    }
}

/// What `a` and `b` share.
fn shared(a: &Solid, b: &Solid) -> f64 {
    match topo::intersect(a, b, tol()).unwrap() {
        BooleanResult::Body(b) => volume(&b.body),
        BooleanResult::Empty => 0.0,
    }
}

/// The union of `parts` in the fold order `order`, the last step taken
/// with its new member second, then first.
fn folds(parts: &[Solid], order: &[usize]) -> [(String, Result<BooleanBody<f64>, String>); 2] {
    let (&last, before) = order.split_last().unwrap();
    let joined = before[1..]
        .iter()
        .fold(parts[before[0]].clone(), |all, &k| {
            union(&all, &parts[k])
                .unwrap_or_else(|e| panic!("{order:?}, before the last step: {e}"))
                .body
        });
    [
        (format!("{order:?}"), union(&joined, &parts[last])),
        (
            format!("{order:?}, last first"),
            union(&parts[last], &joined),
        ),
    ]
}

/// The body's cells: solids, faces, rings, edges and vertices.
fn counts(body: &Solid) -> [usize; 5] {
    [
        body.solids().count(),
        body.faces().count(),
        body.faces().map(|(_, f)| f.rings.len()).sum(),
        body.edges().count(),
        body.vertices().count(),
    ]
}

fn vertices_at(body: &Solid, at: Point3<f64>) -> Vec<VertexKey> {
    body.vertex_points()
        .filter(|&(_, p)| (p - at).norm() < 1e-4)
        .map(|(v, _)| v)
        .collect()
}

/// The most often any one cycle of the body passes `v`.
fn most_passes(body: &Solid, v: VertexKey) -> usize {
    body.loops()
        .map(|(l, _)| {
            let on = body.loop_vertices(l).unwrap();
            on.iter().filter(|&&u| u == v).count()
        })
        .max()
        .unwrap()
}

/// `built` holds `volume` and passes tier 3′ with its own records.
fn valid(what: &str, built: &BooleanBody<f64>, volume_wanted: f64) {
    let read = topo::test_support::pinned_volume("the union", &built.body, tol());
    let within = 2.0 * eps() * read.surface_area + 1e-9;
    assert!(
        (read.volume - volume_wanted).abs() < within,
        "{what}: volume {}, want {volume_wanted}",
        read.volume
    );
    topo::validate_pseudomanifold(&built.body, built.contacts(), tol())
        .unwrap_or_else(|e| panic!("{what}: tier 3′: {e:?}"));
}

/// [`valid`], and meshes.
fn sound(what: &str, built: &BooleanBody<f64>, volume_wanted: f64) {
    valid(what, built, volume_wanted);
    let mesh = mesh::tessellate(&built.body, 5e-3, tol())
        .unwrap_or_else(|e| panic!("{what}: meshes: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: watertight: {e:?}"));
}

/// Every edge between a face of one operand's alone and a face of the other's
/// is a seam the naming lists, the pieces of a divided one too.
fn lists_its_seams(what: &str, built: &BooleanBody<f64>) {
    let operand = |f: FaceKey| {
        let held = built.holdings.of(f).unwrap().faces().unwrap();
        let mut of = held.iter().map(|&(operand, _)| operand);
        let first = of.next().unwrap();
        of.all(|operand| operand == first).then_some(first)
    };
    for (e, edge) in built.body.edges() {
        let sides = [edge.he_plus, edge.he_minus]
            .map(|h| operand(built.body.face_of_half_edge(h).unwrap()));
        if let [Some(x), Some(y)] = sides
            && x != y
        {
            let listed = built.naming.seam_edges.contains(&e);
            assert!(listed, "{what}: {e:?} is a seam of the two operands");
        }
    }
}

/// The naming tells of `joins` closed edges joined over the one vertex that each
/// had, and follows each: what is gone reads back to the edge it was split from
/// and forward to the one that holds it, and is a listed seam where that one is.
fn follows_its_joins(what: &str, built: &BooleanBody<f64>, joins: usize) {
    let (body, naming) = (&built.body, &built.naming);
    // The output stage closed the circle at the vertex that the touch took over.
    let closed_at = |v| (naming.edge_joins.iter()).any(|j| j.conventional == Some(v));
    let over: Vec<_> = (naming.edge_joins.iter())
        .filter(|j| closed_at(j.vertex))
        .collect();
    assert_eq!(over.len(), joins, "{what}: {:?}", naming.edge_joins);
    for j in over {
        assert!(body.get_edge(j.kept).is_some(), "{what}: {j:?}");
        assert!(naming.killed_lineage.contains_key(&j.gone), "{what}: {j:?}");
        let [gone, kept] = [j.gone, j.kept].map(|e| naming.seam_edges.contains(&e));
        assert_eq!(gone, kept, "{what}: a seam is listed whole: {j:?}");
        for dead in [Cell::Vertex(j.vertex), Cell::Edge(j.gone)] {
            let to = naming.substitutions.rows().iter();
            let to: Vec<_> = to.filter(|(from, _)| *from == dead).collect();
            assert_eq!(to, [&(dead, Cell::Edge(j.kept))], "{what}: {j:?}");
        }
    }
}

/// The volume of `parts` and `slab` in one, the parts sharing none.
fn in_one(parts: &[Solid], slab: &Solid) -> f64 {
    volume(slab)
        + parts
            .iter()
            .map(|p| volume(p) - shared(p, slab))
            .sum::<f64>()
}

/// Every fold order of the two parts and the slab builds one body: one
/// volume and one count of each cell; at each of `touches` one vertex,
/// which one cycle passes twice.
fn every_order_builds_one_body(
    what: &str,
    parts: [Solid; 2],
    slab: Solid,
    touches: &[Point3<f64>],
) {
    let want = in_one(&parts, &slab);
    let [p, q] = parts;
    let all = [p, q, slab];
    let mut cells = None;
    // The slab last, then the two orders that splice in the join.
    for order in [[0, 1, 2], [0, 2, 1], [1, 2, 0]] {
        for (how, built) in folds(&all, &order) {
            let what = format!("{what}, {how}");
            let built = built.unwrap_or_else(|e| panic!("{what}: {e}"));
            sound(&what, &built, want);
            lists_its_seams(&what, &built);
            assert_eq!(
                *cells.get_or_insert(counts(&built.body)),
                counts(&built.body),
                "{what}: solids, faces, rings, edges and vertices"
            );
            for &at in touches {
                let on = vertices_at(&built.body, at);
                assert_eq!(on.len(), 1, "{what}: one vertex at {at:?}");
                assert_eq!(most_passes(&built.body, on[0]), 2, "{what}: at {at:?}");
            }
        }
    }
}

/// `(x, y)` on the slab's top and on its bottom.
fn both_faces(x: f64, y: f64) -> [Point3<f64>; 2] {
    [Point3::new(x, y, 0.3), Point3::new(x, y, 0.6)]
}

/// The slab the two parts at `y = 2` go through, half as wide as the plate.
fn slab_at_the_side() -> Solid {
    block((-1.0, 1.0), (1.0, 3.5), (0.3, 0.6))
}

/// The slab two parts that touch on the z axis go through.
fn slab_about_the_axis() -> Solid {
    block((-2.0, 2.0), (-1.5, 1.5), (0.3, 0.6))
}

/// A rod rests on a plate's side. The slab's section of the plate is part
/// of its outline where the slab is narrower than the plate's side, and
/// parts its faces where it is wider; the rod's is a circle, or an ellipse
/// on the tilted slab.
#[test]
fn a_rods_hole_joins_the_outline_it_touches() {
    for (width, half) in [("narrow", 1.0), ("wide", 3.0)] {
        for (pose, tilt) in [("level", 0.0), ("tilted", 0.1)] {
            let about = Point3::new(0.0, 2.0, 0.45);
            let slab = moved(
                &brick::<f64>((-half, half), (1.0, 3.5), (0.3, 0.6), tol()),
                &Affine3::rotation_about_axis(about, Vec3::unit_x(), tilt),
            );
            let up = 0.15 / f64::cos(tilt);
            every_order_builds_one_body(
                &format!("{width}, {pose}"),
                [plate(), rod((0.0, 2.5), 0.0)],
                slab,
                &[-up, up].map(|z| Point3::new(0.0, 2.0, 0.45 + z)),
            );
        }
    }
}

/// Two holes that touch are one ring: two rods through the slab, and two
/// standing on it, where the slab's face takes the parts' caps whole.
#[test]
fn two_holes_that_touch_are_one_ring() {
    let rods = || [rod((-0.5, 0.0), 0.7), rod((0.5, 0.0), 0.7)];
    every_order_builds_one_body(
        "through",
        rods(),
        slab_about_the_axis(),
        &both_faces(0.0, 0.0),
    );
    every_order_builds_one_body(
        "standing",
        rods(),
        block((-2.0, 2.0), (-1.5, 1.5), (-0.8, -0.5)),
        &[Point3::new(0.0, 0.0, -0.5)],
    );
}

/// Two balls that touch at a point, the slab's top through it. The slab
/// with one ball in it does not take the other
/// (`CurvedPierceUnsupported`), so the volume is the closed form's: two
/// balls and the slab, less a zone of each ball 0.2 deep from its middle.
#[test]
fn two_balls_that_touch_on_the_slabs_face_leave_one_ring() {
    let ball = |x: f64| {
        let turned = sweep::test_support::revolved_about_y(
            vec![(Point2::new(0.0, -0.5), 1.0), (Point2::new(0.0, 0.5), 0.0)],
            sweep::Revolution::Full,
            tol(),
        );
        let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.7)
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 0.4);
        moved(
            &turned,
            &(Affine3::translation(Vec3::new(x, 0.0, 0.0)) * spin),
        )
    };
    let slab = block((-2.0, 2.0), (-1.5, 1.5), (-0.2, 0.0));
    let zone = PI * (0.25 * 0.2 - 0.2f64.powi(3) / 3.0);
    let want = 2.4 + 2.0 * (PI / 6.0 - zone);
    for (how, built) in folds(&[ball(-0.5), ball(0.5), slab], &[0, 1, 2]) {
        let built = built.unwrap_or_else(|e| panic!("{how}: {e}"));
        sound(&how, &built, want);
        let on = vertices_at(&built.body, Point3::origin());
        assert_eq!(on.len(), 1, "{how}: one vertex at the touch");
        assert_eq!(most_passes(&built.body, on[0]), 2, "{how}");
    }
}

/// A circle that crosses no seam has one vertex, wherever the op put it. The
/// touch puts one on the circle too, and the op's own goes: a vertex between
/// two pieces of one circle is no vertex at rest.
#[test]
fn a_circle_that_touches_has_its_one_vertex_at_the_touch() {
    // Its poles on a line along x, which the slab's top does not cross, and
    // its seams turned by `seams` about that line.
    let ball = |r: f64, y: f64, seams: f64| {
        let poled = sweep::test_support::ball_poled_z(r, Vec3::new(0.0, 0.0, 0.0), tol());
        let laid = Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::unit_y(),
            core::f64::consts::FRAC_PI_2,
        );
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), seams);
        let there = Affine3::translation(Vec3::new(0.0, y, 0.0));
        moved(&poled, &(there * turn * laid))
    };
    // Of a ball of radius `r`, what lies between two planes `t0` and `t1` from
    // its middle.
    let between = |r: f64, t0: f64, t1: f64| {
        let below = |t: f64| {
            let t = t.clamp(-r, r);
            PI * (r * r * t - t.powi(3) / 3.0)
        };
        below(t1) - below(t0)
    };
    // Seams at 0.7 leave one of the two circles uncrossed, and at 1.9 both.
    for (lean, seams, joins) in [(0.3, 0.7, 1), (0.3, 1.9, 2), (0.7, 1.9, 2), (1.0, 1.9, 2)] {
        let slab = moved(
            &brick::<f64>((-1.6, 1.6), (-1.5, 1.7), (-0.2, 0.0), tol()),
            &Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), lean),
        );
        // A ball's middle stands `up` over the slab's top.
        let alone = |r: f64, y: f64| {
            let up = -y * f64::sin(lean);
            between(r, -r, r) - between(r, -0.2 - up, -up)
        };
        let want = 3.2 * 3.2 * 0.2 + alone(0.4, -0.4) + alone(0.5, 0.5);
        let parts = [ball(0.4, -0.4, seams), ball(0.5, 0.5, seams), slab];
        for (how, built) in folds(&parts, &[0, 1, 2]) {
            let what = format!("leaned {lean}, seams at {seams}, {how}");
            let built = built.unwrap_or_else(|e| panic!("{what}: {e}"));
            sound(&what, &built, want);
            lists_its_seams(&what, &built);
            let on = vertices_at(&built.body, Point3::origin());
            assert_eq!(on.len(), 1, "{what}: one vertex at the touch");
            follows_its_joins(&what, &built, joins);
            assert_eq!(most_passes(&built.body, on[0]), 2, "{what}");
        }
    }
}

/// The floor the parts stand on, its top at z −0.5: it takes their feet
/// whole, so nothing cuts them.
fn floor() -> Solid {
    block((-3.0, 3.0), (-3.0, 4.0), (-0.8, -0.5))
}

/// The plate as high as the posts, its side at y = 2.
fn standing_plate() -> Solid {
    block((-2.0, 2.0), (-2.0, 2.0), (-0.5, 1.5))
}

fn polygon(ring: &[(f64, f64)]) -> Solid {
    upright(
        ring.iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    )
}

/// The touch at a vertex one cycle or both already have: a post's corner on
/// a plate's side, a rod on a ridge, a post's corner on a ridge and on
/// another's. The vertex is used, and none is minted beside it. Where the
/// slab goes through the parts, the join meets the vertex itself; where they
/// stand on it, it does not.
#[test]
fn a_vertex_already_at_the_touch_is_the_one_used() {
    let ridge = || {
        polygon(&[
            (-2.0, -2.0),
            (2.0, -2.0),
            (2.0, 1.0),
            (0.0, 2.0),
            (-2.0, 1.0),
        ])
    };
    let at = (0.0, 2.5);
    let side = Point3::new(0.0, 2.0, -0.5);
    for (what, parts) in [
        ("a post on a side", [standing_plate(), post(at)]),
        ("a rod on a ridge", [ridge(), rod(at, 0.0)]),
        ("a post on a ridge", [ridge(), post(at)]),
    ] {
        every_order_builds_one_body(
            what,
            parts.clone(),
            slab_at_the_side(),
            &both_faces(0.0, 2.0),
        );
        every_order_builds_one_body(&format!("{what}, standing"), parts, floor(), &[side]);
    }
    for (what, parts) in [
        ("two posts", [post((-0.5, 0.0)), post((0.5, 0.0))]),
        (
            "a rod and a post",
            [rod((-0.5, 0.0), 0.7), post((0.5, 0.0))],
        ),
    ] {
        let foot = Point3::new(0.0, 0.0, -0.5);
        every_order_builds_one_body(
            what,
            parts.clone(),
            slab_about_the_axis(),
            &both_faces(0.0, 0.0),
        );
        every_order_builds_one_body(&format!("{what}, standing"), parts, floor(), &[foot]);
    }
}

/// Wedges with their edges on one line of a plate's side: their feet are
/// one cycle that passes the vertex once for each, and the plate's joins it
/// at the pass whose corner holds it, in whatever order the wedges were
/// joined.
#[test]
fn a_cycle_joins_the_pass_whose_corner_holds_it() {
    let wedge = |a: f64| {
        let tip = |d: f64| (0.8 * (a + d).cos(), 2.0 + 0.8 * (a + d).sin());
        polygon(&[(0.0, 2.0), tip(-0.2), tip(0.2)])
    };
    let foot = Point3::new(0.0, 2.0, -0.5);
    for angles in [
        &[0.6, 1.8][..],
        &[1.8, 0.6],
        &[0.4, 1.3, 2.5],
        &[1.3, 2.5, 0.4],
        &[2.5, 0.4, 1.3],
    ] {
        let mut parts: Vec<Solid> = angles.iter().map(|&a| wedge(a)).collect();
        parts.push(standing_plate());
        let want = in_one(&parts, &floor());
        parts.push(floor());
        let n = angles.len();
        // The wedges, then the plate, and the plate first.
        let plate_last: Vec<usize> = (0..n + 2).collect();
        let plate_first: Vec<usize> = [n].into_iter().chain(0..n).chain([n + 1]).collect();
        for order in [plate_last, plate_first] {
            for (how, built) in folds(&parts, &order) {
                let what = format!("wedges at {angles:?}, {how}");
                let built = built.unwrap_or_else(|e| panic!("{what}: {e}"));
                sound(&what, &built, want);
                assert_eq!(counts(&built.body)[2], 1, "{what}: one ring on the floor");
                let on = vertices_at(&built.body, foot);
                assert_eq!(on.len(), 1, "{what}: one vertex");
                assert_eq!(most_passes(&built.body, on[0]), n + 1, "{what}");
            }
        }
    }
}

/// A round log about the line along x through `(y, 0.5)`, and where it
/// meets the line `back` short of `y` across it, below and above.
fn log_beside(y: f64, back: f64) -> (Solid, [Point3<f64>; 2]) {
    let round = [0.9, -0.9].map(|y| (Point2::new(0.0, y), 1.0));
    let turned = Affine3::translation(Vec3::new(0.0, y, 0.5))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
    let log = moved(&prism_at(round.to_vec(), -2.5, 5.0, tol()), &turned);
    let up = f64::sqrt(0.9 * 0.9 - back * back);
    (log, [-up, up].map(|z| Point3::new(0.0, y - back, 0.5 + z)))
}

/// On a curved face the join itself makes the one cycle, since it meets the
/// vertex: a cylinder lies across the edge two posts share, and across the
/// line a post's corner touches a plate's side along. The plate only dips into
/// it, so neither section reaches the cylinder's seams.
#[test]
fn the_join_makes_one_cycle_on_a_curved_face() {
    let (log, touches) = log_beside(0.05, 0.05);
    let posts = [post((-0.5, 0.0)), post((0.5, 0.0))];
    every_order_builds_one_body("two posts", posts, log, &touches);
    let (log, touches) = log_beside(2.4, 0.4);
    let parts = [
        block((-2.0, 2.0), (-2.0, 2.0), (1.2, 1.5)),
        post((0.0, 2.5)),
    ];
    every_order_builds_one_body("a post on a side", parts, log, &touches[1..]);
}

/// A rod in a square tube touches all four walls, each touch on record: the
/// slab leaves a piece of each wall and of the rod on either side of it, and
/// what lies above it is joined with what lies below.
#[test]
fn a_rod_in_a_square_tube_builds_in_every_order() {
    let around = upright(
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .to_vec(),
    );
    let bore = block((-0.5, 0.5), (-0.5, 0.5), (-1.0, 2.0));
    let Ok(BooleanResult::Body(tube)) = topo::subtract(&around, &bore, tol()) else {
        panic!("the tube")
    };
    let parts = [tube.body, rod((0.0, 0.0), 0.7), slab_about_the_axis()];
    let want = in_one(&parts[..2], &parts[2]);
    for order in [[0, 1, 2], [0, 2, 1], [1, 2, 0]] {
        for (how, built) in folds(&parts, &order) {
            let built = built.unwrap_or_else(|e| panic!("{how}: {e}"));
            sound(&how, &built, want);
            lists_its_seams(&how, &built);
        }
    }
}

/// A round closed at a vertex: a post between the arms of a U, a corner on
/// each, both standing on the floor. One touch makes the two feet one
/// cycle, and the other, the post's vertex on an arm's edge, cuts the floor's
/// top apart: what the arms and the post close in is a face. Every fold order
/// gives that body, no record names either vertex, and it meshes.
#[test]
fn a_round_closed_at_a_vertex_closes_a_face() {
    let u = polygon(&[
        (-1.5, -1.0),
        (1.5, -1.0),
        (1.5, 1.0),
        (0.5, 1.0),
        (0.5, -0.7),
        (-0.5, -0.7),
        (-0.5, 1.0),
        (-1.5, 1.0),
    ]);
    let parts = [u, post((0.0, 0.0)), floor()];
    let want = in_one(&parts[..2], &parts[2]);
    let mut cells = None;
    for order in [[0, 1, 2], [0, 2, 1], [1, 2, 0]] {
        for (how, built) in folds(&parts, &order) {
            let built = built.unwrap_or_else(|e| panic!("{how}: {e}"));
            sound(&how, &built, want);
            assert_eq!(
                *cells.get_or_insert(counts(&built.body)),
                counts(&built.body),
                "{how}: solids, faces, rings, edges and vertices"
            );
            for x in [-0.5, 0.5] {
                let on = vertices_at(&built.body, Point3::new(x, 0.0, -0.5));
                assert_eq!(on.len(), 1, "{how}: one vertex at x {x}");
                let named = built.contacts().vertex_edge().any(|(v, _)| v == on[0]);
                assert!(!named, "{how}: a record names the vertex at x {x}");
            }
        }
    }
}

/// A rod or a post a fraction of ε off the plate's side, or into it, is on
/// it: the vertex is put where the record says the two meet.
#[test]
fn a_touch_within_the_band_is_one_vertex_too() {
    for gap in [-0.9, -0.3, 0.3, 0.9] {
        every_order_builds_one_body(
            &format!("a rod {gap} ε off"),
            [plate(), rod((0.0, 2.5 + gap * eps()), 0.0)],
            slab_at_the_side(),
            &both_faces(0.0, 2.0),
        );
    }
    for gap in [-0.3, 0.3] {
        every_order_builds_one_body(
            &format!("a post {gap} ε off"),
            [plate(), post((0.0, 2.5 + gap * eps()))],
            slab_at_the_side(),
            &both_faces(0.0, 2.0),
        );
    }
}

/// Touches that close a round: three rods, each on the other two, and a rod
/// that fills the gap between two walls. All but one touch on each face of
/// the slab make one cycle of two, and the last cuts the face apart: each
/// touch is a vertex, whichever comes last, and no edge–edge record is left
/// on the slab's faces.
#[test]
fn the_last_touch_of_a_round_cuts_the_face_apart() {
    let high = f64::sqrt(0.75);
    let three = [
        rod((-0.5, 0.0), 0.7),
        rod((0.5, 0.0), 0.7),
        rod((0.0, high), 0.7),
    ];
    let wall = |x: (f64, f64)| block(x, (-1.0, 1.0), (0.0, 1.0));
    let gap = [wall((-2.0, -0.5)), rod((0.0, 0.0), 0.7), wall((0.5, 2.0))];
    let across = block((-1.0, 1.0), (-2.0, 2.0), (0.3, 0.6));
    for (what, parts, slab, touches) in [
        (
            "three rods",
            three,
            slab_about_the_axis(),
            &[(0.0, 0.0), (-0.25, high / 2.0), (0.25, high / 2.0)][..],
        ),
        (
            "a rod between walls",
            gap,
            across,
            &[(-0.5, 0.0), (0.5, 0.0)],
        ),
    ] {
        let want = in_one(&parts, &slab);
        let parts: Vec<Solid> = parts.into_iter().chain([slab]).collect();
        let mut cells = None;
        for order in [[0, 1, 2, 3], [2, 1, 0, 3], [1, 2, 0, 3]] {
            for (how, built) in folds(&parts, &order) {
                let what = format!("{what}, {how}");
                let built = built.unwrap_or_else(|e| panic!("{what}: {e}"));
                sound(&what, &built, want);
                assert_eq!(
                    *cells.get_or_insert(counts(&built.body)),
                    counts(&built.body),
                    "{what}: solids, faces, rings, edges and vertices"
                );
                for z in [0.3, 0.6] {
                    for &(x, y) in touches {
                        let at = Point3::new(x, y, z);
                        let on = vertices_at(&built.body, at);
                        assert_eq!(on.len(), 1, "{what}: one vertex at {at:?}");
                        let named = built.contacts().edge_edge().any(|(e, f)| {
                            topo::test_support::edges_meet_at_a_point(&built.body, e, f, tol())
                                .is_some_and(|p| (p - at).norm() < 1e-4)
                        });
                        assert!(!named, "{what}: a record names the touch at {at:?}");
                    }
                }
            }
        }
    }
}

/// The vertex is an operand's like any other: a box over it, and a cut
/// level through the slab below it, give what they give of the body whose
/// join spliced it, whichever operand the body is, and the results' volumes
/// add up to the operands'. The tool less the body refuses for both.
#[test]
fn a_cut_after_reads_the_vertex() {
    let parts = [plate(), rod((0.0, 2.5), 0.0), slab_at_the_side()];
    let [spliced, joined] = [[0, 1, 2], [0, 2, 1]].map(|order| {
        let [(how, built), _] = folds(&parts, &order);
        built.unwrap_or_else(|e| panic!("{how}: {e}")).body
    });
    for (what, tool) in [
        ("a box over it", block((-0.3, 0.3), (1.7, 2.3), (0.5, 0.8))),
        ("a level cut", block((-3.0, 3.0), (-3.0, 5.0), (0.45, 3.0))),
    ] {
        type Op = fn(&Solid, &Solid, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;
        let ops: [(&str, Op); 3] = [
            ("∖", |a, b, t| topo::subtract(a, b, t)),
            ("∩", |a, b, t| topo::intersect(a, b, t)),
            ("∪", |a, b, t| topo::union(a, b, t)),
        ];
        let whole = volume(&spliced);
        let alone = volume(&tool);
        for swap in [false, true] {
            let first = if swap { alone } else { whole };
            let results = ops.map(|(name, op)| {
                let what = format!("{name} {what}, the tool first: {swap}");
                let [x, y] = [&spliced, &joined].map(|body| {
                    let (a, b) = if swap { (&tool, body) } else { (body, &tool) };
                    op(a, b, tol())
                });
                match (x, y) {
                    (Ok(BooleanResult::Body(x)), Ok(BooleanResult::Body(y))) => {
                        sound(&what, &x, volume(&y.body));
                        assert_eq!(counts(&x.body), counts(&y.body), "{what}");
                        Some(volume(&x.body))
                    }
                    (
                        Err(topo::BooleanError::CarryRefused { .. }),
                        Err(topo::BooleanError::CarryRefused { .. }),
                    ) => None,
                    (x, y) => panic!("{what}: {:?}, {:?}", x.map(|_| ()), y.map(|_| ())),
                }
            });
            let [less, Some(common), Some(both)] = results else {
                panic!("{what}, the tool first: {swap}: {results:?}");
            };
            assert!(
                (both + common - whole - alone).abs() < 1e-6,
                "{what}: {swap}"
            );
            // work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md:
            // the tool less the two parts is two crescents along their touch.
            assert_eq!(less.is_none(), swap, "{what}: {results:?}");
            assert!(
                less.is_none_or(|v| (v + common - first).abs() < 1e-6),
                "{what}: {swap}"
            );
        }
    }
}
