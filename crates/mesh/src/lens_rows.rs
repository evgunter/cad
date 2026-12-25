//! Rows of the chord's lens (`crate::lens`): the bodies whose boundary
//! points stand in a chord's lens mesh right once the chords are cut, the
//! cut lands at the foot and halves a lens about its deepest point, the
//! bodies that mesh right today take no cut, the read costs what its
//! regions hold, and the budget refuses typed when it is spent.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::HashMap;

use geom_core::{Point2, Point3, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, RawLoop as _, SketchPlane};
use topo::{AtRestBody, EdgeKey};

use super::{Chain, MAX_LENS_ROUNDS, Pass};
use crate::TessellateError;

/// The chord pass's chains of `body` at `delta`, cut by the lens at
/// `budget` rounds, as a run reads them: what the pass made, and the
/// chains.
fn cut_at(
    body: &AtRestBody<f64>,
    delta: f64,
    budget: usize,
) -> (Result<Pass, TessellateError>, HashMap<EdgeKey, Chain<'_>>) {
    let mut positions = Vec::new();
    let mut vids = HashMap::new();
    for (vk, p) in body.vertex_points() {
        #[allow(clippy::cast_possible_truncation)]
        vids.insert(vk, positions.len() as u32);
        positions.push(p);
    }
    let mut bounds = crate::nurbs_cert::FaceBounds::new();
    let routes = crate::tessellate::Routes::witness(body);
    let (mut chains, _) = crate::chords::chains(
        body,
        delta,
        &std::collections::HashSet::new(),
        &routes,
        &vids,
        &positions,
        &mut bounds,
    )
    .expect("the chains");
    let pass = super::cut(body, &routes, &mut chains, budget);
    (pass, chains)
}

/// What the lens made of `body` at `delta`, at the run's budget.
fn pass(body: &AtRestBody<f64>, delta: f64) -> Pass {
    cut_at(body, delta, MAX_LENS_ROUNDS)
        .0
        .unwrap_or_else(|e| panic!("δ {delta}: the lens refused {e:?}"))
}

/// `delta`'s mesh of `body`, closed, wound and enclosing the body's
/// volume to within its chordal deficit (`validate::check_volume`).
fn right(what: &str, body: &AtRestBody<f64>, delta: f64) -> crate::Mesh {
    let mesh = crate::tessellate(body, delta, Tol::witness())
        .unwrap_or_else(|e| panic!("{what} at δ {delta}: refused {e:?}"));
    assert_eq!(
        crate::validate::check_mesh(&mesh),
        Ok(()),
        "{what} at δ {delta}: closed and wound"
    );
    let props = topo::test_support::pinned_volume(what, body, Tol::witness());
    assert_eq!(
        crate::validate::check_volume(&mesh, props.volume, props.surface_area, delta),
        Ok(()),
        "{what} at δ {delta}: the volume"
    );
    mesh
}

/// How many triangles of `mesh` cover `(cx, cy)` in the xy plane.
fn covering(mesh: &crate::Mesh, (cx, cy): (f64, f64)) -> usize {
    mesh.patches
        .iter()
        .flat_map(|p| &p.triangles)
        .filter(|t| {
            let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
            let side = |p: Point3<f64>, q: Point3<f64>| {
                (q.x - p.x) * (cy - p.y) - (q.y - p.y) * (cx - p.x)
            };
            let s = [side(a, b), side(b, c), side(c, a)];
            s.iter().all(|&x| x > 0.0) || s.iter().all(|&x| x < 0.0)
        })
        .count()
}

fn validated(loops: Vec<ProfileLoop<f64>>) -> profile::ValidatedProfile<f64> {
    Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .expect("the profile validates")
}

/// The polygon `pts` revolved a full turn about `y`.
fn turned(pts: &[(f64, f64)]) -> AtRestBody<f64> {
    let lp = ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    sweep::revolve(
        &validated(vec![lp]),
        axis,
        sweep::Revolution::Full,
        Tol::witness(),
    )
    .expect("the profile revolves")
    .body
}

/// `loops` in the xy plane, extruded `depth`.
fn plate(loops: Vec<ProfileLoop<f64>>, depth: f64) -> AtRestBody<f64> {
    let extrusion = sweep::Extrusion::straight(depth, sweep::ExtrudeSide::Along);
    sweep::extrude(&validated(loops), extrusion, Tol::witness())
        .expect("the plate extrudes")
        .body
}

/// A circle of radius `r` about `(cx, cy)`, wound `sense` (`1` outer,
/// `−1` a hole).
fn circle(cx: f64, cy: f64, r: f64, sense: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(cx + r, cy), sense),
        (Point2::new(cx - r, cy), sense),
    ])
}

/// The point at radius `r` and azimuth `deg` degrees.
fn polar(r: f64, deg: f64) -> (f64, f64) {
    let a = deg.to_radians();
    (r * a.cos(), r * a.sin())
}

/// The polygon `pts`, given counter-clockwise, wound as a hole.
fn polygon_hole(pts: &[(f64, f64)]) -> ProfileLoop<f64> {
    ProfileLoop::polygon(pts.iter().rev().map(|&(x, y)| Point2::new(x, y)))
}

/// A square hole of half-side `h` about `c`.
fn square_hole(c: (f64, f64), h: f64) -> ProfileLoop<f64> {
    let (x, y) = c;
    polygon_hole(&[
        (x - h, y - h),
        (x + h, y - h),
        (x + h, y + h),
        (x - h, y + h),
    ])
}

/// The unit disc 0.1 thick less `holes`.
fn disc_less(holes: Vec<ProfileLoop<f64>>) -> AtRestBody<f64> {
    let mut loops = vec![circle(0.0, 0.0, 1.0, 1.0)];
    loops.extend(holes);
    plate(loops, 0.1)
}

/// A tube whose outer wall steps out from radius 0.95 to 1 through a cone
/// face of height `h` (half-angle 78.7° at `h` 0.01): at δ 0.0728 the
/// large rim takes 9 chords of 40° and the small rim 8 of 45°, and three
/// small-rim points stand in the large rim's chords' lenses.
fn frustum(h: f64) -> AtRestBody<f64> {
    turned(&[(0.5, 0.0), (0.95, 0.0), (1.0, h), (1.0, 0.5), (0.5, 0.5)])
}

/// The δs where the shallow frustum's and the ring's rims take 9 and 8
/// chords and three small-rim points stand in the large rim's lenses.
const UNEQUAL: [f64; 2] = [0.0728, 0.075];

/// **The shallow frustum meshes where its rims take different counts.**
/// Uncut, the walk folds a large-rim chord over the small-rim point in its
/// lens (`FoldedTriangle`, at δ 0.0728 and 0.075); at height 0.0231 the
/// fold is strict in space though the unrolled chords do not cross. The
/// cut gives each of the three chords a point in one round, at the foot of
/// the small-rim point in its lens: the large rim then holds a point
/// square to each, where a cut at a chord's middle would not (the chord
/// 120°–160° holds the point at 135°).
#[test]
fn a_shallow_frustum_meshes_once_its_chords_are_cut_at_the_feet() {
    for (h, delta, cuts) in [
        (0.01, UNEQUAL[0], 3),
        (0.01, UNEQUAL[1], 3),
        (0.0231, UNEQUAL[0], 1),
    ] {
        let body = frustum(h);
        let what = format!("the frustum of height {h}");
        let (made, chains) = cut_at(&body, delta, MAX_LENS_ROUNDS);
        assert_eq!(
            made.expect("the lens").cuts,
            vec![cuts],
            "{what} at δ {delta}: the cuts"
        );
        let rim = |r: f64, y: f64| {
            chains
                .values()
                .find(|c| {
                    c.points
                        .iter()
                        .all(|p| (p.y - y).abs() < 1e-12 && (p.x.hypot(p.z) - r).abs() < 1e-12)
                })
                .expect("the rim's chain")
        };
        let (small, large) = (rim(0.95, 0.0), rim(1.0, h));
        let square = |p: &Point3<f64>| {
            small
                .points
                .iter()
                .any(|q| (p.x - q.x / 0.95).abs() < 1e-12 && (p.z - q.z / 0.95).abs() < 1e-12)
        };
        let squared = large.points.iter().filter(|p| square(p)).count();
        assert_eq!(
            squared,
            2 + cuts,
            "{what} at δ {delta}: the large rim's points square to a small rim's (the seam's two ends and the cuts')"
        );
        right(&what, &body, delta);
    }
}

/// **The flat shoulder ring meshes at the same δs.** Uncut, three points
/// of its small rim lie outside the large rim's 9-gon, the loops cross and
/// the planar lane refuses `Triangulation`.
#[test]
fn a_flat_ring_whose_rims_cross_meshes_once_its_chords_are_cut() {
    let body = turned(&[
        (0.5, 0.0),
        (0.95, 0.0),
        (0.95, 0.3),
        (1.0, 0.3),
        (1.0, 0.5),
        (0.5, 0.5),
    ]);
    for delta in UNEQUAL {
        assert_eq!(pass(&body, delta).cuts, vec![3], "δ {delta}: the cuts");
        right("the shoulder ring", &body, delta);
    }
}

/// **A hole wholly inside a rim chord's lens is open once the chord is
/// cut.** A hole of radius 0.01 centred 0.97 from the axis at azimuth
/// 22.5°: at a coarse δ the rim's octagon passes 0.924 from the axis
/// there, so the hole lies outside it, and the even-odd fill would mesh
/// the hole as face. One round cuts the chord of each of the two rims, and
/// no triangle of the plate covers the hole's centre (its volume is not
/// read at these δs, whose deficit bound exceeds the plate).
#[test]
fn a_hole_in_a_rim_chords_lens_is_open_once_the_chord_is_cut() {
    let centre = polar(0.97, 22.5);
    let body = disc_less(vec![circle(centre.0, centre.1, 0.01, -1.0)]);
    for delta in [1e9, 1.0, 0.1] {
        assert_eq!(pass(&body, delta).cuts, vec![2], "δ {delta}: the cuts");
        let mesh = crate::tessellate(&body, delta, Tol::witness())
            .unwrap_or_else(|e| panic!("δ {delta}: refused {e:?}"));
        assert_eq!(
            crate::validate::check_mesh(&mesh),
            Ok(()),
            "δ {delta}: closed and wound"
        );
        assert_eq!(
            covering(&mesh, centre),
            0,
            "δ {delta}: triangles covering the hole"
        );
    }
}

/// `n` square holes of half-side 0.0008 at radius `r`, from azimuth 2° at
/// `step`° apart: all in the lens of the rim's first chord at a coarse δ.
fn saw(n: u32, r: f64, step: f64) -> (AtRestBody<f64>, Vec<(f64, f64)>) {
    let centres: Vec<_> = (0..n)
        .map(|i| polar(r, 2.0 + step * f64::from(i)))
        .collect();
    let holes = centres.iter().map(|&c| square_hole(c, 0.0008)).collect();
    (disc_less(holes), centres)
}

/// **Forty holes in one chord's lens clear in four rounds.** Forty square
/// holes hug the rim at radius 0.998 along the first chord at δ 1e9. Each
/// round cuts every chord holding a point in its lens at the foot nearest
/// the chord's middle, halving the lens about its deepest point: 2, 4, 8
/// and 12 cuts. Cut instead at the foot farthest from the middle, a round
/// clears a hole at a time and the budget refuses. Twenty-four at radius
/// 0.995 clear in three, and refuse so reversed. Both plates mesh closed
/// with every hole open.
#[test]
fn forty_holes_in_one_lens_clear_in_four_rounds() {
    for (n, r, step, cuts) in [
        (40, 0.998, 1.05, vec![2, 4, 8, 12]),
        (24, 0.995, 1.7, vec![2, 4, 8]),
    ] {
        let (body, centres) = saw(n, r, step);
        assert_eq!(
            pass(&body, 1e9).cuts,
            cuts,
            "{n} holes: the cuts each round"
        );
        let mesh = crate::tessellate(&body, 1e9, Tol::witness())
            .unwrap_or_else(|e| panic!("{n} holes: refused {e:?}"));
        assert_eq!(
            crate::validate::check_mesh(&mesh),
            Ok(()),
            "{n} holes: closed and wound"
        );
        let covered = centres.iter().filter(|&&c| covering(&mesh, c) > 0).count();
        assert_eq!(covered, 0, "{n} holes: holes covered");
    }
}

/// **A point on a chord itself stands in its lens.** A triangular hole
/// whose tip is on the rim's first chord at δ 1e9, at its middle (radius
/// `cos 22.5°`, azimuth 22.5°): the fold read reads the tip's triangle
/// with the chord as a tie, and the tip is the sagitta from its foot,
/// so the chord is cut there and the plate meshes, where uncut the tip's
/// sides cross the chord's constraint (`Triangulation`).
#[test]
fn a_point_on_a_chord_stands_in_its_lens() {
    let tip = polar(22.5f64.to_radians().cos(), 22.5);
    let body = disc_less(vec![polygon_hole(&[
        polar(0.85, 20.0),
        tip,
        polar(0.85, 25.0),
    ])]);
    for delta in [1e9, 0.1] {
        assert_eq!(pass(&body, delta).cuts, vec![2], "δ {delta}: the cuts");
        let mesh = crate::tessellate(&body, delta, Tol::witness())
            .unwrap_or_else(|e| panic!("δ {delta}: refused {e:?}"));
        assert_eq!(
            crate::validate::check_mesh(&mesh),
            Ok(()),
            "δ {delta}: closed and wound"
        );
        assert_eq!(
            covering(&mesh, polar(0.86, 22.5)),
            0,
            "δ {delta}: the hole covered"
        );
    }
}

/// A cylinder of radius 0.5 and length 6 about `axis`, through the origin.
fn rod_about(axis: geom_core::Vec3<f64>, radius: f64, half: f64) -> AtRestBody<f64> {
    let axis = axis * (1.0 / axis.norm());
    let seed = if axis.z.abs() < 0.9 {
        geom_core::Vec3::new(0.0, 0.0, 1.0)
    } else {
        geom_core::Vec3::new(1.0, 0.0, 0.0)
    };
    let u = seed.cross(axis);
    let u = u * (1.0 / u.norm());
    let frame = geom_core::RigidMotion::squared(Point3::origin(), u.cross(axis), u);
    let profile = ProfileLoop::polygon([
        Point2::new(0.0, -half),
        Point2::new(radius, -half),
        Point2::new(radius, half),
        Point2::new(0.0, half),
    ]);
    let vp = Profile::new(SketchPlane::from_frame(frame), vec![profile])
        .validate(Tol::witness())
        .expect("the profile validates");
    let about = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    sweep::revolve(&vp, about, sweep::Revolution::Full, Tol::witness())
        .expect("the profile revolves")
        .body
}

/// `op` of two bodies.
fn boolean(op: topo::BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, Tol::witness())
        .expect("the boolean builds")
        .body()
        .expect("a body")
        .body
        .clone()
}

/// **No point is found on the faces that mesh right.** Bodies where a
/// weaker read finds one: a dovetail plate, plain and with its slot's floor
/// crowned either way (a point past a chord's line with its foot inside
/// the curve); a pipe notched by a box, a plain cylinder, a plate with a
/// round hole (a cylinder's other rim within a chord's span); and a rod
/// cut by a plane 60° to its axis (a point far across a curved face whose
/// long triangle with an oblique rim's chord reads folded at its far
/// corner: with condition (3) gone from both the read and its region, the
/// rod's chords are cut). No cut at any δ read.
#[test]
fn the_lens_finds_no_point_on_faces_that_mesh_right() {
    let dovetail = |crown: f64| {
        bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(3.0, 0.0), 0.0),
            (Point2::new(3.0, 1.0), 0.0),
            (Point2::new(1.7, 1.0), 0.0),
            (Point2::new(2.0, 0.5), crown),
            (Point2::new(1.0, 0.5), 0.0),
            (Point2::new(1.3, 1.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ])
    };
    let finished = |what, b| topo::test_support::finished(what, b, Tol::witness());
    let brick = |x, y, z| {
        finished(
            "a box",
            sweep::test_support::brick::<f64>(x, y, z, Tol::witness()),
        )
    };
    let pipe = turned(&[(0.8, -2.0), (1.0, -2.0), (1.0, 2.0), (0.8, 2.0)]);
    let notched = boolean(
        topo::BooleanOp::Subtract,
        &pipe,
        &brick((0.0, 3.0), (0.5, 3.0), (0.0, 3.0)),
    );
    let square = ProfileLoop::polygon([
        Point2::new(-1.0, -1.0),
        Point2::new(1.0, -1.0),
        Point2::new(1.0, 1.0),
        Point2::new(-1.0, 1.0),
    ]);
    let tilt = 60f64.to_radians();
    let oblique = boolean(
        topo::BooleanOp::Subtract,
        &rod_about(geom_core::Vec3::new(tilt.sin(), 0.0, tilt.cos()), 0.5, 3.0),
        &brick((-9.0, 9.0), (-9.0, 9.0), (0.1, 9.0)),
    );
    let bodies = [
        ("the dovetail plate", plate(vec![dovetail(0.0)], 1.0)),
        ("the dovetail crowned in", plate(vec![dovetail(0.1)], 1.0)),
        ("the dovetail crowned out", plate(vec![dovetail(-0.1)], 1.0)),
        ("the notched pipe", notched),
        (
            "the plain cylinder",
            turned(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        ),
        (
            "the plate with a hole",
            plate(vec![square, circle(0.2, 0.1, 0.5, -1.0)], 0.2),
        ),
        ("the rod cut at 60°", oblique),
    ];
    for (what, body) in &bodies {
        for delta in [1e9, 1.0, 0.1, 0.03, 0.01] {
            let made = pass(body, delta);
            assert_eq!(
                made.cuts,
                Vec::<usize>::new(),
                "{what} at δ {delta}: the cuts"
            );
        }
    }
}

/// **A half pinched at a touch meshes**: a bored block split by a plane that
/// touches the bore's bottom rim at one point and leans into the bore. The
/// half that holds the rim has two vertices at that point, one per cone, and
/// faces that pass both; the mesh keeps both. *Breaks if* a chord that starts
/// at one reads the other in its lens, which no cut clears, or adds a point
/// beside it.
#[test]
fn a_half_pinched_at_a_touched_bore_rim_meshes_right() {
    let bored = plate(
        vec![
            ProfileLoop::polygon(
                [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)]
                    .map(|(x, y)| Point2::new(x, y)),
            ),
            circle(0.0, 0.0, 0.5, -1.0),
        ],
        1.0,
    );
    for (lean, azimuth) in [(0.05_f64, 0.4_f64), (0.3, 0.4), (0.3, 4.0), (0.7, 2.2)] {
        let ((sl, cl), (sa, ca)) = (lean.sin_cos(), azimuth.sin_cos());
        let plane = topo::test_support::split_plane(
            Point3::new(0.5 * ca, 0.5 * sa, 0.0),
            geom_core::Vec3::new(cl * ca, cl * sa, sl),
            Tol::witness(),
        );
        let split = topo::splitting::split(&bored, &plane, Tol::witness()).expect("it splits");
        for (part, side, at_the_touch) in [(split.above, "above", 1), (split.below, "below", 2)] {
            let topo::splitting::SplitPart::Body(half) = part else {
                panic!("the {side} half is empty");
            };
            for delta in [0.05, 0.004] {
                let what = format!("{side}, lean {lean} at {azimuth}");
                let mesh = right(&what, &half, delta);
                let touch = Point3::new(0.5 * ca, 0.5 * sa, 0.0);
                let stored = half
                    .vertex_points()
                    .map(|(_, p)| p)
                    .min_by(|p, q| (*p - touch).norm().total_cmp(&(*q - touch).norm()))
                    .expect("the half has vertices");
                let bits = |p: Point3<f64>| p.to_array().map(f64::to_bits);
                let there = |p: &&Point3<f64>| bits(**p) == bits(stored);
                let held = mesh.positions.iter().filter(there).count();
                assert_eq!(held, at_the_touch, "{what}: a mesh vertex per cone");
            }
        }
    }
}

/// A square plate `2n × 2n`, 0.1 thick, with an `n × n` grid of holes of
/// radius 0.5 at the centres of its unit-2 cells.
fn perforated(n: u32) -> AtRestBody<f64> {
    let side = 2.0 * f64::from(n);
    let mut loops = vec![ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(side, 0.0),
        Point2::new(side, side),
        Point2::new(0.0, side),
    ])];
    let at = |c: u32| 2.0 * f64::from(c) + 1.0;
    for i in 0..n {
        for k in 0..n {
            loops.push(circle(at(i), at(k), 0.5, -1.0));
        }
    }
    plate(loops, 0.1)
}

/// **The lens read costs what its regions hold, not the face's points
/// times its chords.** A perforated plate of one hole and of sixteen (a
/// 4 × 4 grid) at δ 1e9: neither takes a cut, and the pairs the regions
/// hand to the read on the sixteen holes are sixteen times those on the
/// one (every hole is read alike, and a chord's region holds the points
/// beside it alone). Read without the regions, each of a plane face's
/// points would be read against each of its arcs: sixteen times as many
/// again.
#[test]
fn the_lens_read_grows_with_the_holes_not_their_square() {
    let [one, many] = [1, 4].map(|n| {
        let made = pass(&perforated(n), 1e9);
        assert_eq!(made.cuts, Vec::<usize>::new(), "{n}×{n} holes: no cut");
        made.read
    });
    assert!(one > 0, "the one hole's chords are read");
    assert_eq!(many, 16 * one, "the pairs read on 16 holes against 1");
}

/// **A region is answered with the boundary points it holds, each by its
/// place among the face's.** On every face of a perforated plate and of a
/// frustum, at a δ whose rims' chains are longer than a run: the points
/// are the walk's, each identity once at its first place, and every
/// chord's region hands on exactly the ones a read of each point's own box
/// finds, in that order, as does the region a chord with no box reads. A
/// walk that takes every edge again, as a seam's is taken, has the same
/// points.
#[test]
fn a_region_is_answered_with_the_points_it_holds() {
    for (what, body) in [("plate", perforated(2)), ("frustum", frustum(0.1))] {
        let (made, chains) = cut_at(&body, 1e-3, MAX_LENS_ROUNDS);
        made.expect("the lens passes");
        let routes = crate::tessellate::Routes::witness(&body);
        let mut culled = 0;
        for face in super::faces_read(&body, &routes).expect("the faces") {
            let mut once = Vec::new();
            for &(ek, _) in &face.walk {
                let chain = &chains[&ek];
                for (i, &p) in chain.points().iter().enumerate() {
                    if once.iter().all(|&(id, _)| id != chain.id(ek, i)) {
                        once.push((chain.id(ek, i), p));
                    }
                }
            }
            let boundary = super::Boundary::of(&face.walk, &chains);
            let bits = |of: &[(super::Id, Point3<f64>)]| -> Vec<_> {
                of.iter()
                    .map(|&(id, p)| (id, [p.x, p.y, p.z].map(f64::to_bits)))
                    .collect()
            };
            assert!(
                bits(&boundary.points) == bits(&once),
                "{what}: the points, each once"
            );
            let again = super::Boundary::of(&[&face.walk[..], &face.walk[..]].concat(), &chains);
            assert!(
                bits(&again.points) == bits(&once),
                "{what}: an edge walked again adds no point"
            );
            assert_eq!(
                boundary.meeting(&bvh::Aabb::poison()),
                (0..once.len()).collect::<Vec<_>>(),
                "{what}: a poison region holds every point"
            );
            for &(ek, _) in &face.walk {
                let chain = &chains[&ek];
                for j in 0..chain.ts().len() - 1 {
                    let region = super::lens_region(chain, j, super::sagitta(chain, j));
                    let held: Vec<usize> = (0..once.len())
                        .filter(|&k| holds(&region, once[k].1))
                        .collect();
                    assert_eq!(boundary.meeting(&region), held, "{what}: chord {j}");
                    culled += once.len() - held.len();
                }
            }
        }
        assert!(culled > 0, "{what}: the regions leave points out");
    }
}

/// **A point that does not certify is answered to every region, and alone
/// of its run**: with one coordinate of one point inside a rim's chain NaN,
/// a region far from the face is handed that point and no other.
#[test]
fn a_poison_point_is_answered_without_its_run() {
    let body = perforated(1);
    let (made, mut chains) = cut_at(&body, 1e-3, MAX_LENS_ROUNDS);
    made.expect("the lens passes");
    let routes = crate::tessellate::Routes::witness(&body);
    let faces = super::faces_read(&body, &routes).expect("the faces");
    let (face, ek) = faces
        .iter()
        .find_map(|face| {
            let long = |ek: &EdgeKey| chains[ek].points.len() > 2 * super::RUN;
            Some((face, face.walk.iter().map(|&(ek, _)| ek).find(long)?))
        })
        .expect("a rim's chain is longer than a run");
    let i = super::RUN / 2;
    chains.get_mut(&ek).expect("the rim").points[i].y = f64::NAN;
    let boundary = super::Boundary::of(&face.walk, &chains);
    let far = bvh::Aabb::from_points([Point3::new(1e3, 1e3, 1e3)]).expect("a finite point");
    let met = boundary.meeting(&far);
    let met: Vec<_> = met.iter().map(|&k| boundary.points[k].0).collect();
    assert!(met == [super::Id::Chord(ek, i)], "the poison point alone");
}

/// **The budget refuses typed when it is spent.** The frustum's cut takes
/// one round, so a budget of none refuses `ChordLensUncut` on its cone face
/// and its large rim, and a budget of one passes; the forty holes' four
/// rounds, less one, refuse.
#[test]
fn the_lens_budget_refuses_typed_when_it_is_spent() {
    let body = frustum(0.01);
    match cut_at(&body, UNEQUAL[0], 0).0 {
        Err(TessellateError::ChordLensUncut { face, edge }) => {
            assert!(
                matches!(body.face_surface(face), Ok(geom::Surface::Cone { .. })),
                "the refusing face {face:?} is the cone"
            );
            let carrier = crate::boundary::edge_curve(&body, edge)
                .expect("the edge")
                .carrier();
            assert!(
                carrier
                    .as_circle()
                    .is_some_and(|c| (c.radius() - 1.0).abs() < 1e-12),
                "the refusing edge {edge:?} is the large rim"
            );
        }
        other => panic!("a budget of none: {:?}", other.map(|p| p.cuts)),
    }
    assert!(
        cut_at(&body, UNEQUAL[0], 1).0.is_ok(),
        "a budget of one passes"
    );
    let (saw, _) = saw(40, 0.998, 1.05);
    assert!(
        matches!(
            cut_at(&saw, 1e9, 3).0,
            Err(TessellateError::ChordLensUncut { .. })
        ),
        "the forty holes' four rounds, less one, refuse"
    );
}

/// Chord `j` of the chain of a curved edge of `face`, with the face and
/// the edge's traversal on it.
fn chord_on<'a>(
    faces: &'a [super::Face<'a>],
    body: &'a AtRestBody<f64>,
    carrier_is: impl Fn(&geom::Curve3<f64>) -> bool,
) -> (&'a super::Face<'a>, EdgeKey, bool) {
    faces
        .iter()
        .find_map(|face| {
            face.walk.iter().find_map(|&(ek, forward)| {
                let curve = crate::boundary::edge_curve(body, ek).expect("a certified edge");
                carrier_is(curve.carrier()).then_some((face, ek, forward))
            })
        })
        .expect("a face with such an edge")
}

/// The chain of `ek` over `ts` (its carrier's own points at its ends).
fn chain_over(body: &AtRestBody<f64>, ek: EdgeKey, ts: Vec<f64>) -> Chain<'_> {
    let carrier = crate::boundary::edge_curve(body, ek)
        .expect("the edge")
        .carrier();
    let ends = crate::chords::edge_ends(body, ek).expect("the edge's ends");
    let at = (carrier.eval(ts[0]), carrier.eval(ts[ts.len() - 1]));
    Chain::new(carrier, ends, ts, at)
}

/// Whether `region` holds `p`.
fn holds(region: &bvh::Aabb, p: Point3<f64>) -> bool {
    (region.min_x..=region.max_x).contains(&p.x)
        && (region.min_y..=region.max_y).contains(&p.y)
        && (region.min_z..=region.max_z).contains(&p.z)
}

/// **A point the chord's region holds past the sagitta's reach stands in
/// no lens.** On the unit disc plate's top face, one rim chord a quarter
/// turn wide: the point under the arc's middle one and a half sagittas
/// outside the arc is past the chord (its triangle reads folded), its
/// foot is inside the arc, and the region, grown by twice the sagitta
/// about the chord, holds it; it is farther than the sagitta from its
/// foot, and condition (3) leaves it out. Half a sagitta inside the arc
/// it stands in the lens.
#[test]
fn a_point_the_region_holds_past_the_sagitta_is_in_no_lens() {
    let body = plate(vec![circle(0.0, 0.0, 1.0, 1.0)], 0.1);
    let routes = crate::tessellate::Routes::witness(&body);
    let faces = super::faces_read(&body, &routes).expect("the faces read");
    let (face, ek, forward) = chord_on(&faces, &body, |c| c.as_circle().is_some());
    let (t0, t1) = crate::boundary::edge_curve(&body, ek)
        .expect("the edge")
        .params();
    let quarter = 0.25 * core::f64::consts::TAU;
    let chain = chain_over(&body, ek, vec![t0, t0 + quarter, t1]);
    let foot = chain.carrier.eval(t0 + 0.5 * quarter);
    let centre = Point3::new(0.0, 0.0, foot.z);
    let sag = super::sagitta(&chain, 0);
    let region = super::lens_region(&chain, 0, sag);
    let at = |r: f64| centre + (foot - centre) * r;
    let read = |p| {
        let t = super::foot_on(&chain, 0, p, face.band).expect("a foot inside the first chord");
        super::in_lens(face, &chain, 0, forward, p, t, sag)
    };
    let past = at(1.0 + 1.5 * sag);
    assert!(
        holds(&region, past),
        "the region holds the point past the sagitta"
    );
    let (a, b) = if forward {
        (chain.points[0], chain.points[1])
    } else {
        (chain.points[1], chain.points[0])
    };
    assert!(
        face.folded([a, b, past]),
        "the point past the chord reads folded"
    );
    assert!(!read(past), "the point past the sagitta stands in no lens");
    assert!(
        read(at(1.0 - 0.5 * sag)),
        "the point inside the arc stands in the lens"
    );
}

/// **A chord's region holds every point within its sagitta of its arc**,
/// the claim the cull rests on (`lens_region`), enumerated at its edges: on
/// each arm, chords of several spans, points at nine places along each
/// arc moved by the sagitta along each of the 26 directions of a cube's
/// faces, edges and corners. The circle arm on the unit disc plate's rim,
/// chords of an eighth, a quarter, three eighths and a half of a turn;
/// the cover arm on the elliptic rim of a rod cut 60° to its axis.
#[test]
fn a_chords_region_holds_every_point_within_its_sagitta_of_its_arc() {
    let disc = plate(vec![circle(0.0, 0.0, 1.0, 1.0)], 0.1);
    let tilt = 60f64.to_radians();
    let finished = |what, b| topo::test_support::finished(what, b, Tol::witness());
    let rod = boolean(
        topo::BooleanOp::Subtract,
        &rod_about(geom_core::Vec3::new(tilt.sin(), 0.0, tilt.cos()), 0.5, 3.0),
        &finished(
            "a box",
            sweep::test_support::brick::<f64>((-9.0, 9.0), (-9.0, 9.0), (0.1, 9.0), Tol::witness()),
        ),
    );
    let mut directions = Vec::new();
    for x in [-1.0f64, 0.0, 1.0] {
        for y in [-1.0f64, 0.0, 1.0] {
            for z in [-1.0f64, 0.0, 1.0] {
                let d = geom_core::Vec3::new(x, y, z);
                if d.norm() > 0.0 {
                    directions.push(d * (1.0 / d.norm()));
                }
            }
        }
    }
    let mut read = 0;
    for (what, body, is_arm, spans) in [
        ("the circle", &disc, true, vec![0.125, 0.25, 0.375, 0.5]),
        ("the ellipse", &rod, false, vec![0.03, 0.06, 0.125]),
    ] {
        let edge = body
            .edges()
            .map(|(ek, _)| ek)
            .find(|&ek| {
                let c = crate::boundary::edge_curve(body, ek)
                    .expect("the edge")
                    .carrier();
                if is_arm {
                    c.as_circle().is_some()
                } else {
                    c.as_ellipse().is_some()
                }
            })
            .expect("the rim");
        let (t0, t1) = crate::boundary::edge_curve(body, edge)
            .expect("the edge")
            .params();
        for span in spans {
            let b = t0 + span * core::f64::consts::TAU;
            assert!(b <= t1, "{what}: a span of {span} turn fits the edge");
            let chain = chain_over(body, edge, vec![t0, b, t1]);
            let sag = super::sagitta(&chain, 0);
            let region = super::lens_region(&chain, 0, sag);
            for i in 0..=8 {
                let arc = chain.carrier.eval(t0 + (b - t0) * f64::from(i) / 8.0);
                for d in &directions {
                    read += 1;
                    let p = arc + *d * sag;
                    assert!(
                        holds(&region, p),
                        "{what}, a {span} turn chord: {p:?}, the sagitta {sag} from {arc:?}, is outside {region:?}"
                    );
                }
            }
        }
    }
    assert_eq!(read, 7 * 9 * 26, "points read");
}
