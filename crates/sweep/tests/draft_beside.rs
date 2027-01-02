//! **A draft of one solid beside others**: it drafts as it would alone,
//! and what it adds that another solid holds is stated, never refused
//! (`docs/DESIGN.md` `[operations.operators]`, `[topology.tiers]`).
//!
//! The operand is a `⊔` of a drafted part and its neighbours. A wall drafted
//! by `α` from the level `z₀` stands, at height `z`, `(z − z₀)·tan α`
//! further into its material, so what it adds has a closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Interval, Point2, Vec3};
use sweep::test_support::ball_poled_z_at;
use test_utils::fuzz::{Rng, effort, replay, scaled, start};
use topo::{
    AddedPair, Assembled, Backing, Body, Draft, DraftError, Drafted, FaceKey, FinishedBody,
    MadeRead, draft_faces,
};

use crate::common::beside::{Said, said};
use crate::common::draft_scene::{
    DEG, Done, Lane, all_facing, block, boxed, facing, from_level, less, slab, tol,
};

test_utils::gated_to![
    "crates/topo/src/draft.rs",
    "crates/topo/src/draft/added.rs",
    "crates/topo/src/flat_region.rs",
    "crates/topo/src/made.rs",
    "crates/topo/src/solid_contain.rs",
    "crates/sweep/tests/common/",
];

/// The `⊔` of `parts`, each its own solids, however they meet.
fn beside<T: Lane>(parts: &[Body<T>]) -> topo::Censused<T> {
    let mut all = parts[0].clone();
    for part in &parts[1..] {
        topo::graft_disjoint(&mut all, part).unwrap();
    }
    topo::finish_assembled(Assembled::of_solids(all), tol()).unwrap()
}

/// The first solid's `x = 4` wall.
fn right<T: Lane>(body: &Body<T>) -> FaceKey {
    all_facing(body, [1.0, 0.0, 0.0], [4.0, 0.0, 0.0])[0]
}

#[track_caller]
fn drafted<T: Lane>(body: &Done<T>, walls: &[FaceKey], draft: Draft<T>) -> Drafted<T> {
    let out = draft_faces(body, walls, draft, tol()).unwrap_or_else(|e| panic!("{e:?}"));
    let made: &Body<T> = &out.body;
    assert_eq!(made.solids().count(), body.solids().count());
    out
}

/// What the block's `x = 4` wall, leaning out by `slope` from the base, says
/// of `others`.
#[track_caller]
fn leaned_at<T: Lane>(others: &[Body<T>], slope: f64) -> MadeRead {
    let mut parts = vec![block::<T>()];
    parts.extend_from_slice(others);
    let operand = beside(&parts).body;
    let wall = right::<T>(&operand);
    let out = drafted::<T>(&operand, &[wall], from_level(0.0, -slope.atan()));
    let body: &Body<T> = &out.body;
    for pair in out.made.overlaps.iter().chain(&out.made.undecided) {
        assert_eq!(pair.added, wall, "the drafted wall added it");
        assert_ne!(
            body.solid_of_face(pair.reached),
            body.solid_of_face(wall),
            "another solid is reached"
        );
    }
    out.made
}

/// At both scalars.
#[track_caller]
fn leaned(others: &[Body<f64>], enclosed: &[Body<Interval>], slope: f64, want: Said) {
    let read = leaned_at(others, slope);
    assert_eq!(said(&read), want, "at f64: {read:?}");
    let read = leaned_at(enclosed, slope);
    assert_eq!(said(&read), want, "at Interval: {read:?}");
}

/// **Each way a wall that leans out meets another solid.** The wall is
/// `slope·z` out, so the wedge it adds is `4 < x < 4 + z/2`, 3 wide.
#[test]
fn what_a_leaning_wall_adds_is_read_against_each_solid() {
    type Spans = [(f64, f64); 3];
    let rows: [(&str, Spans, Said); 10] = [
        (
            "one it reaches",
            [(4.5, 6.0), (1.0, 2.0), (0.0, 2.0)],
            Said::Overlap,
        ),
        (
            "a small one inside the wedge",
            [(4.1, 4.2), (1.4, 1.6), (1.4, 1.6)],
            Said::Overlap,
        ),
        (
            "a slab through the wedge",
            [(3.0, 9.0), (-1.0, 4.0), (1.0, 1.2)],
            Said::Overlap,
        ),
        (
            "a slab above the wedge",
            [(3.0, 9.0), (-1.0, 4.0), (2.5, 3.0)],
            Said::Clear,
        ),
        (
            "a slab across the wedge",
            [(4.2, 4.3), (-9.0, 9.0), (-9.0, 9.0)],
            Said::Overlap,
        ),
        (
            "one that holds the wedge whole",
            [(4.0, 9.0), (-9.0, 9.0), (-9.0, 9.0)],
            Said::Overlap,
        ),
        (
            "one it stops short of",
            [(5.1, 6.0), (1.0, 2.0), (0.0, 2.0)],
            Said::Clear,
        ),
        (
            "one below its lean",
            [(4.6, 6.0), (1.0, 2.0), (0.0, 1.0)],
            Said::Clear,
        ),
        (
            "one it comes to the edge of",
            [(5.0, 6.0), (1.0, 2.0), (0.0, 3.0)],
            Said::Clear,
        ),
        (
            "one on the block's end plane",
            [(4.1, 6.0), (3.0, 4.0), (0.0, 2.0)],
            Said::Clear,
        ),
    ];
    for (what, [x, y, z], want) in rows {
        println!("{what}");
        leaned(&[boxed(x, y, z)], &[boxed(x, y, z)], 0.5, want);
    }
}

/// A slab that crosses the block's own material too, whose overlap the
/// operand already holds: only what the wedge adds is said, and a draft that
/// takes material away says nothing.
#[test]
fn an_overlap_the_operand_holds_is_not_said_again() {
    let within = || boxed::<f64>((1.0, 2.0), (1.0, 2.0), (0.5, 3.0));
    let through = || boxed::<f64>((-1.0, 9.0), (1.0, 2.0), (0.5, 1.5));
    for (other, want) in [(within(), Said::Clear), (through(), Said::Overlap)] {
        let held = beside(&[block(), other.clone()]);
        assert!(!held.findings.is_empty(), "the operand's own overlap");
        assert_eq!(said(&leaned_at(std::slice::from_ref(&other), 0.5)), want);
        // Leaning in, the wall takes material away.
        assert_eq!(said(&leaned_at(&[other], -0.5)), Said::Clear);
    }
}

/// **A hollow solid whose cavity holds the wedge** overlaps nothing; one
/// whose cavity is thinner than the wedge does.
#[test]
fn a_cavity_that_holds_the_wedge_is_clear() {
    fn hollow<T: Lane>(x: f64) -> Body<T> {
        less(
            boxed((-9.0, 9.0), (-9.0, 9.0), (-9.0, 9.0)),
            boxed((-1.0, x), (-1.0, 4.0), (-1.0, 3.0)),
        )
    }
    leaned(&[hollow(5.5)], &[hollow(5.5)], 0.5, Said::Clear);
    leaned(&[hollow(4.5)], &[hollow(4.5)], 0.5, Said::Overlap);
}

/// **A pocket's wall that leans into the pocket** is read against an island
/// that stands in it, and leaning the other way says nothing.
#[test]
fn an_island_in_a_pocket_is_read_against_its_walls() {
    fn at<T: Lane>(slope: f64) -> Said {
        let pocketed = less(block(), boxed((1.0, 3.0), (1.0, 2.0), (0.5, 3.0)));
        let island = boxed((1.3, 1.5), (1.3, 1.6), (1.0, 4.0));
        let operand = beside::<T>(&[pocketed, island]).body;
        let wall = facing::<T>(&operand, [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        said(&drafted::<T>(&operand, &[wall], from_level(0.5, f64::atan(slope))).made)
    }
    for (slope, want) in [
        (-0.3, Said::Overlap),
        (-0.15, Said::Clear),
        (0.3, Said::Clear),
    ] {
        assert_eq!(at::<f64>(slope), want, "{slope}");
        assert_eq!(at::<Interval>(slope), want, "{slope} at Interval");
    }
}

/// **A tube whole in the wedge**: its middle is in neither its wall nor any
/// flat face, and no face of it comes near one that the draft changed.
#[test]
fn a_tube_whole_in_the_wedge_is_found() {
    let round = |r: f64, z: f64, h: f64| {
        let at = Point2::new(4.35, 1.5);
        sweep::test_support::cylinder_of_arcs_at(3, r, at, z, h, tol())
    };
    let tube = less(round(0.1, 1.5, 0.3), round(0.08, 1.0, 1.0));
    assert_eq!(said(&leaned_at::<f64>(&[tube], 0.5)), Said::Overlap);
}

/// **A round hollow of the other solid, in the block's own material**, tells
/// nothing of the wedge: a solid round both, whose ball-shaped void is about
/// the middle of all that the draft changed.
#[test]
fn a_void_about_the_middle_does_not_hide_an_overlap() {
    fn holed<T: Lane>() -> Body<T> {
        let at = [2.5, 1.5, 1.0].map(T::from_f64);
        let ball = ball_poled_z_at(T::from_f64(0.3), Vec3::new(at[0], at[1], at[2]), tol());
        less(boxed((-9.0, 9.0), (-9.0, 9.0), (-9.0, 9.0)), ball)
    }
    leaned(&[holed()], &[holed()], 0.5, Said::Overlap);
}

/// **A round neighbour**: a ball deep in the wedge, one the wall reaches,
/// one clear of it, and one that holds the wedge.
#[test]
fn a_ball_is_read_against_the_wedge() {
    fn ball<T: Lane>(r: f64, x: f64, z: f64) -> Body<T> {
        let at = Vec3::new(T::from_f64(x), T::from_f64(1.5), T::from_f64(z));
        ball_poled_z_at(T::from_f64(r), at, tol())
    }
    for (r, x, z, want) in [
        (0.1, 4.3, 1.5, Said::Overlap),
        (0.3, 5.1, 1.7, Said::Overlap),
        (0.3, 6.0, 1.5, Said::Clear),
        (20.0, 15.0, 1.0, Said::Overlap),
    ] {
        println!("r {r}, x {x}, z {z}");
        leaned(&[ball(r, x, z)], &[ball(r, x, z)], 0.5, want);
    }
}

/// **A ball that dips into the wedge by little** is never passed over: over
/// its slope and over its top edge, `dip` deep and as far off. A dip of a
/// third of its radius is found, and one as far off is clear.
#[test]
fn a_ball_that_dips_into_the_wedge_does_not_go_unsaid() {
    let k = 1.25_f64.sqrt();
    let diagonal = core::f64::consts::FRAC_1_SQRT_2;
    for dip in [1e-1_f64, 1e-2, 1e-4] {
        for (r, sign) in [(0.3, 1.0), (0.3, -1.0), (0.05, 1.0), (0.05, -1.0)] {
            let away = r - sign * dip.min(r / 2.0);
            for [x, z] in [
                [4.85 + away * k, 1.7],
                [5.0 + away * diagonal, 2.0 + away * diagonal],
            ] {
                let ball = ball_poled_z_at(r, Vec3::new(x, 1.5, z), tol());
                let read = leaned_at::<f64>(&[ball], 0.5);
                if sign > 0.0 {
                    assert_ne!(said(&read), Said::Clear, "r {r} by {dip}: {read:?}");
                    let found = said(&read) == Said::Overlap;
                    println!("a ball of radius {r}, {dip} deep: found {found}");
                    assert!(found || dip < 1e-1, "r {r} by {dip}: {read:?}");
                } else {
                    assert_eq!(said(&read), Said::Clear, "r {r} by {dip}: {read:?}");
                }
            }
        }
    }
}

/// **A wall with a round hole that leans out**: the draft changes the bore
/// too, and what the two add together is the wedge less the bore. A box over
/// the hole is in the wedge, one past the wedge is clear of it, a plate across
/// the bore is in the wedge though its middle is not, and one in the bore's
/// own way is never said to be in the material.
#[test]
fn a_holed_wall_that_leans_out_is_read_with_its_bore() {
    fn at<T: Lane>(other: [(f64, f64); 3]) -> Said {
        let bore = super::draft_curved_neighbours::bar([-1.0, 1.5, 1.0], [7.0, 1.5, 1.0], 0.3);
        let [x, y, z] = other;
        let operand = beside::<T>(&[less(block(), bore), boxed(x, y, z)]).body;
        let wall = right::<T>(&operand);
        said(&drafted::<T>(&operand, &[wall], from_level(0.0, -f64::atan(0.5))).made)
    }
    let over = [(4.1, 4.2), (1.4, 1.6), (1.5, 1.6)];
    let past = [(5.1, 6.0), (1.4, 1.6), (0.5, 1.6)];
    let within = [(4.1, 4.2), (1.45, 1.55), (0.95, 1.05)];
    let across = [(4.1, 4.2), (0.5, 2.5), (0.5, 1.5)];
    for (other, want) in [
        (over, Said::Overlap),
        (past, Said::Clear),
        (across, Said::Overlap),
    ] {
        assert_eq!(at::<f64>(other), want, "{other:?}");
        assert_eq!(at::<Interval>(other), want, "{other:?} at Interval");
    }
    assert_ne!(at::<f64>(within), Said::Overlap);
    assert_ne!(at::<Interval>(within), Said::Overlap);
}

/// **A solid at the corner of two drafted walls**: it is past both walls and
/// inside the corner they turn to, and neither wall alone reaches it.
#[test]
fn a_solid_at_a_corner_of_two_drafted_walls_is_found() {
    fn at<T: Lane>() -> (Said, Said) {
        let post = boxed((4.3, 4.4), (3.3, 3.4), (1.5, 1.8));
        let operand = beside::<T>(&[block(), post]).body;
        let wall = right::<T>(&operand);
        let back = facing::<T>(&operand, [0.0, 1.0, 0.0], [0.0, 3.0, 0.0]);
        let lean = || from_level(0.0, -(0.5_f64.atan()));
        let of = |walls: &[FaceKey]| said(&drafted::<T>(&operand, walls, lean()).made);
        (of(&[wall]), of(&[wall, back]))
    }
    assert_eq!(at::<f64>(), (Said::Clear, Said::Overlap));
    assert_eq!(at::<Interval>(), (Said::Clear, Said::Overlap));
}

/// **Two solids drafted in one request** lean into each other, each clear of
/// where the other stood; and one that is drafted out of the way is read
/// where it went.
#[test]
fn two_solids_drafted_together_are_read_where_they_end() {
    fn at<T: Lane>(gap: f64, angles: f64) -> Said {
        let operand = beside::<T>(&[block(), boxed((4.0 + gap, 8.0), (1.0, 2.0), (0.0, 2.0))]).body;
        let mine = right::<T>(&operand);
        let theirs = facing::<T>(&operand, [-1.0, 0.0, 0.0], [4.0 + gap, 0.0, 0.0]);
        let draft = from_level(0.0, -(angles.atan()));
        let of = |walls: &[FaceKey]| said(&drafted::<T>(&operand, walls, draft).made);
        assert_eq!(of(&[mine]), Said::Clear);
        of(&[mine, theirs])
    }
    for (gap, want) in [(1.5, Said::Overlap), (2.5, Said::Clear)] {
        assert_eq!(at::<f64>(gap, 0.5), want);
        assert_eq!(at::<Interval>(gap, 0.5), want);
    }
}

/// **Two solids that come to overlap are said once**, whichever was drafted:
/// the block's wall into the neighbour, the neighbour's into the block, both in
/// one request, and where the two meet in two places.
#[test]
fn two_solids_that_come_to_overlap_are_said_once() {
    fn at<T: Lane>() {
        let comb = less(
            boxed((5.0, 8.0), (0.5, 2.5), (0.0, 2.0)),
            boxed((4.0, 6.0), (1.0, 2.0), (-1.0, 3.0)),
        );
        let bar = boxed((5.0, 8.0), (1.0, 2.0), (0.0, 2.0));
        for (what, other, y) in [("a bar", bar, 1.5), ("a comb", comb, 0.75)] {
            let operand = beside::<T>(&[block(), other]).body;
            let mine = right::<T>(&operand);
            let theirs = all_facing::<T>(&operand, [-1.0, 0.0, 0.0], [5.0, y, 0.0]);
            for (walls, slope) in [
                (vec![mine], 0.8),
                (theirs.clone(), 0.8),
                ([&[mine], theirs.as_slice()].concat(), 0.4),
            ] {
                let out = drafted::<T>(&operand, &walls, from_level(0.0, -f64::atan(slope)));
                let [pair] = out.made.overlaps[..] else {
                    panic!("{what}, {walls:?}: {:?}", out.made)
                };
                assert!(out.made.undecided.is_empty(), "{what}: {:?}", out.made);
                assert!(walls.contains(&pair.added), "{what}: {pair:?}");
            }
        }
    }
    at::<f64>();
    at::<Interval>();
}

/// **A finding names the wall that put the material there, and the face it
/// came to**: a post by each of two walls drafted together, and one past the
/// end of its wall.
#[test]
fn a_finding_names_its_wall_and_the_face_beside_it() {
    type Spans = [(f64, f64); 3];
    let posts: [(Spans, f64); 3] = [
        ([(-3.0, -0.7), (1.0, 2.0), (0.5, 3.5)], -1.0),
        ([(4.7, 7.0), (1.0, 2.0), (0.5, 3.5)], 1.0),
        ([(-3.0, -0.7), (-1.0, 0.5), (0.5, 3.5)], -1.0),
    ];
    for ([x, y, z], side) in posts {
        let operand = beside::<f64>(&[block(), boxed(x, y, z)]).body;
        let wall =
            |side: f64| facing::<f64>(&operand, [side, 0.0, 0.0], [2.0 + 2.0 * side, 0.0, 0.0]);
        let near = if side < 0.0 { x.1 } else { x.0 };
        let want = AddedPair {
            added: wall(side),
            reached: facing::<f64>(&operand, [-side, 0.0, 0.0], [near, 0.0, 0.0]),
        };
        for walls in [[wall(-1.0), wall(1.0)], [wall(1.0), wall(-1.0)]] {
            let out = drafted::<f64>(&operand, &walls, from_level(0.0, -(0.5_f64.atan())));
            assert_eq!(out.made.overlaps, [want], "{x:?} {y:?}");
        }
    }
}

/// How thick a plate is whose every place is too near a face to be read inside
/// it: its middle is 6 ε from both, well inside the band's 1 to 10. A plate
/// 20 ε thick has its middle at 10, where a rounding says whether it reads.
fn too_thin() -> f64 {
    12.0 * tol().eps()
}

/// **A finding names its wall where the walls' planes do not tell**: two
/// prongs that end on one plane, both drafted, with a post by one; and a plate
/// on one wall's old plane, too thin to say on which side of it, which leaves
/// open whether the wall turned over it.
#[test]
fn a_finding_names_the_wall_by_its_place_and_by_its_planes() {
    let slot = || boxed((2.0, 5.0), (1.0, 2.0), (-1.0, 3.0));
    let pronged = || less(block::<f64>(), slot());
    let post = boxed((4.7, 7.0), (2.2, 2.8), (0.5, 3.5));
    let operand = beside::<f64>(&[pronged(), post]).body;
    let ends = all_facing::<f64>(&operand, [1.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
    let by = |wall: FaceKey| {
        let corners = operand.face(wall).unwrap();
        let vertices = operand.vertices().filter(|&(v, _)| {
            let faces = operand.faces_of_vertex(v).unwrap();
            faces.contains(&corners.key())
        });
        vertices.fold(f64::INFINITY, |y, (_, v)| {
            y.min(operand.get_point(v.point).unwrap().y)
        })
    };
    assert_eq!(ends.len(), 2, "each prong's end is a face");
    let want = *ends.iter().find(|&&wall| by(wall) > 1.5).unwrap();
    let plate = boxed((4.0, 4.0 + too_thin()), (1.0, 2.0), (1.0, 1.8));
    let plated = beside::<f64>(&[block(), plate]).body;
    let left = facing::<f64>(&plated, [-1.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
    let on_it = right::<f64>(&plated);
    for (body, walls, want, says) in [
        (&operand, [ends[0], ends[1]], want, Said::Overlap),
        (&plated, [left, on_it], on_it, Said::Undecided),
    ] {
        for walls in [walls, [walls[1], walls[0]]] {
            let out = drafted::<f64>(body, &walls, from_level(0.0, -(0.5_f64.atan())));
            assert_eq!(said(&out.made), says, "{:?}", out.made);
            let pairs = [out.made.overlaps, out.made.undecided].concat();
            assert_eq!(pairs.len(), 1);
            assert_eq!(pairs[0].added, want, "{walls:?}");
        }
    }
}

/// **A face that the draft leaves and that runs through a cell's middle bounds
/// nothing in it**: a box half in the upper step of an L, about the middle of
/// the step's wall, whose lower end is drafted away from it.
#[test]
fn a_box_about_a_wall_the_draft_leaves_is_clear() {
    let step = || boxed((2.0, 5.0), (-1.0, 4.0), (1.0, 3.0));
    let about = boxed((1.5, 2.5), (1.0, 2.0), (1.25, 1.75));
    let operand = beside::<f64>(&[less(block(), step()), about]).body;
    let out = drafted::<f64>(&operand, &[right::<f64>(&operand)], from_level(0.0, -0.4));
    assert_eq!(said(&out.made), Said::Clear, "{:?}", out.made);
}

/// **A plate as thin as the band, inside the wedge, does not go unsaid**: free
/// in it, and on the old wall's plane. One that a place inside reads in is an
/// overlap; one too thin for that is undecided.
#[test]
fn a_plate_as_thin_as_the_band_does_not_go_unsaid() {
    let eps = tol().eps();
    let mut undecided = 0;
    for thick in [1e-3, 1e4 * eps, 100.0 * eps, too_thin()] {
        for x in [4.1, 4.0] {
            let plate = boxed::<f64>((x, x + thick), (1.0, 2.0), (1.0, 1.8));
            let read = leaned_at(&[plate], 0.5);
            assert_ne!(said(&read), Said::Clear, "{thick:e} at {x}: {read:?}");
            assert!(
                said(&read) == Said::Overlap || thick < 1e4 * eps,
                "{thick:e} at {x}"
            );
            undecided += usize::from(said(&read) == Said::Undecided);
        }
    }
    assert!(undecided > 0, "the premise: one is too thin to read");
}

/// The corners of `n` sides, `r` from the origin.
fn outline(n: usize, r: f64) -> Vec<(f64, f64)> {
    let at = |i: usize| (i as f64 + 0.37) / n as f64 * core::f64::consts::TAU;
    (0..n).map(|i| (r * at(i).cos(), r * at(i).sin())).collect()
}

/// A prism of `n` sides about the axis, `r` round and 2 high.
fn many_sided<T: Lane>(n: usize, r: f64) -> Body<T> {
    slab(&[&outline(n, r)], (0.0, 2.0))
}

/// The upright faces of the first solid.
fn walls_of_the_first<T: Lane>(body: &Body<T>) -> Vec<FaceKey> {
    let (first, _) = body.solids().next().unwrap();
    let faces = body.faces_of_solid(first).unwrap().into_iter();
    faces
        .filter(|&f| {
            topo::face_normal::face_plane(body, f)
                .is_some_and(|p| crate::common::draft_scene::mid(p.normal.z).abs() < 0.5)
        })
        .collect()
}

/// **A part of many drafted walls is read against a cavity that clears it
/// without a cell for each wall**: 160 walls in a cavity that clears the part's box, where the
/// box is parted by none of them, one whose walls cut the box's corners off, and
/// one that follows the part.
#[test]
fn a_part_of_many_walls_in_a_cavity_that_clears_it_is_parted_little() {
    fn at(n: usize, cavity: Body<f64>) -> usize {
        let housing = less(boxed((-3.0, 3.0), (-3.0, 3.0), (-1.0, 3.0)), cavity);
        let operand = beside(&[many_sided(n, 1.0), housing]).body;
        let walls = walls_of_the_first::<f64>(&operand);
        assert_eq!(walls.len(), n);
        let bracket = geom_core::k_stats::Bracket::open();
        let out = drafted::<f64>(&operand, &walls, from_level(0.0, -(0.2_f64.atan())));
        let marks = bracket.finish().marks;
        assert_eq!(said(&out.made), Said::Clear, "{n} walls: {:?}", out.made);
        let asked = |m: &&geom_core::k_stats::Mark| m.site.name == "draft::added::enters";
        marks.iter().filter(asked).count()
    }
    let roomy = || boxed((-2.0, 2.0), (-2.0, 2.0), (-0.5, 2.5));
    let few = at(6, roomy());
    assert!(few > 0, "the premise: the reading marks what it asks");
    assert_eq!(at(160, roomy()), few);
    // Its walls cut the corners off the part's box: parted by them, and not by
    // the part's own.
    let (n, d) = (160, 2.2);
    let clipped = slab(&[&[(-d, 0.0), (0.0, -d), (d, 0.0), (0.0, d)]], (-0.5, 2.5));
    let asked = at(n, clipped);
    assert!(few < asked && asked < 40 * n, "{asked} asked of {n} walls");
    let snug = slab(&[&outline(24, 1.6)], (-0.5, 2.5));
    assert!(at(24, snug) > few);
}

/// **Far from the origin** the same rows say the same.
#[test]
fn a_part_far_from_the_origin_is_read_alike() {
    let far = 900.0;
    for (x, want) in [(0.4, Said::Overlap), (1.2, Said::Clear)] {
        let operand = beside::<f64>(&[
            boxed((far - 4.0, far), (far, far + 3.0), (far, far + 2.0)),
            boxed(
                (far + x, far + 3.0),
                (far + 1.0, far + 2.0),
                (far, far + 2.0),
            ),
        ])
        .body;
        let wall = facing::<f64>(&operand, [1.0, 0.0, 0.0], [far, far, far]);
        let out = drafted::<f64>(&operand, &[wall], from_level(far, -(0.5_f64.atan())));
        assert_eq!(said(&out.made), want, "{x}: {:?}", out.made);
    }
}

/// **A wall that comes nearly flush with a leaning neighbour**, a hair short
/// of it, on it, and a hair in: a touch is recorded, and the hair in is said.
#[test]
fn a_wall_nearly_flush_with_a_leaning_neighbour() {
    let k = (5.0 * DEG).tan();
    let leaning = |k: f64| {
        // A box whose face at `x = 4` leans as `4 + k·z`.
        let plain = beside::<f64>(&[boxed((4.0, 6.0), (1.0, 2.0), (0.0, 2.0))]).body;
        let face = facing::<f64>(&plain, [-1.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
        let out = drafted::<f64>(&plain, &[face], from_level(0.0, k.atan()));
        let body: &Body<f64> = &out.body;
        body.clone()
    };
    for (short, want, touches) in [
        (1e-3, Said::Clear, false),
        (0.0, Said::Clear, true),
        (-1e-3, Said::Overlap, false),
    ] {
        let mut parts = vec![block::<f64>()];
        parts.push(leaning(k + short));
        let operand = beside(&parts).body;
        let wall = right::<f64>(&operand);
        let out = drafted::<f64>(&operand, &[wall], from_level(0.0, -k.atan()));
        assert_eq!(said(&out.made), want, "{short}: {:?}", out.made);
        if touches {
            assert!(
                !FinishedBody::records(&out.body).is_empty(),
                "the seat is recorded: {:?}",
                out.made
            );
        }
    }
}

/// **A record of two solids follows the draft.** A post stands on the
/// block's top, another block against its wall and a third against the wall
/// opposite, whose record is carried and cites the operand's. The wall drafted
/// away leaves the post's record, drops the seat's and records no touch but the
/// line the two still share; a wall turned about the seat's plane out of it
/// changes no more.
#[test]
fn a_seated_pair_drafts_and_its_turned_touch_is_read_again() {
    fn at<T: Lane>() {
        let post = boxed((1.0, 2.0), (1.0, 2.0), (2.0, 3.0));
        let against = boxed((4.0, 5.0), (1.0, 2.0), (0.5, 1.5));
        let opposite = boxed((-1.0, 0.0), (1.0, 2.0), (0.5, 1.5));
        let operand = beside::<T>(&[block(), post, against, opposite]).body;
        let before = FinishedBody::records(&operand);
        assert!(before.len() >= 3, "each seat is recorded");
        let wall = right::<T>(&operand);
        for (slope, want) in [(0.1, Said::Clear), (-0.1, Said::Overlap)] {
            let out = drafted::<T>(&operand, &[wall], from_level(0.0, f64::atan(slope)));
            assert_eq!(said(&out.made), want, "{slope}: {:?}", out.made);
            let records = FinishedBody::records(&out.body);
            assert!(out.made.unread.is_empty(), "{:?}", out.made.unread);
            assert!(!records.is_empty(), "the post still stands on the block");
            let mut carried = Vec::new();
            for row in records.rows() {
                for cited in row.cites.iter() {
                    if let Backing::Carried { record, .. } = cited {
                        let old = &before.rows()[record as usize];
                        assert_eq!(old.record, row.record, "it cites its own");
                        carried.push(record);
                    }
                }
            }
            assert!(carried.iter().any(|&k| k > 0), "{carried:?}");
            let holds = |(a, b): (topo::Cell, topo::Cell)| [a, b].contains(&topo::Cell::Face(wall));
            assert!(
                !records.cell_pairs().any(holds),
                "the drafted wall lies on nothing"
            );
        }
    }
    at::<f64>();
    at::<Interval>();
}

/// **A record carried apart from the others is cited, and refused, by its
/// place among them.**
#[test]
fn a_record_carried_alone_keeps_its_place() {
    let stacked = [2.0, 3.0].map(|z| boxed((1.0, 2.0), (1.0, 2.0), (z, z + 1.0)));
    let [low, high] = stacked;
    let operand = beside::<f64>(&[block(), low, high]).body;
    let records = FinishedBody::records(&operand);
    let last = records.len() - 1;
    assert!(last > 0);
    let band = geom_core::Band::linear(tol()).unwrap();
    let carry = |lineage: &topo::Lineage| {
        let region = <f64 as topo::AtRestPolicy>::region_lane();
        records.carried_through_only::<f64>(&[last], 0, lineage, &operand, band, region)
    };
    let place = u32::try_from(last).unwrap();
    let kept = carry(&topo::Lineage::new()).unwrap();
    let [row] = kept.rows() else {
        panic!("one was carried: {kept:?}")
    };
    let cited: Vec<_> = row.cites.iter().collect();
    assert_eq!(row.record, records.rows()[last].record);
    assert_eq!(
        cited,
        [Backing::Carried {
            input: 0,
            record: place
        }]
    );
    let (cell, _) = records.cell_pairs().nth(last).unwrap();
    let nowhere = match cell {
        topo::Cell::Vertex(_) => topo::Cell::Vertex(topo::VertexKey::default()),
        topo::Cell::Edge(_) => topo::Cell::Edge(topo::EdgeKey::default()),
        topo::Cell::Face(_) => topo::Cell::Face(FaceKey::default()),
    };
    let held = topo::Fate::Held(topo::Holders::of([nowhere]).unwrap());
    let without = topo::Lineage::new().with(cell, held).unwrap();
    assert!(matches!(
        carry(&without),
        Err(topo::CarryRefusal::Unmapped { record, .. }) if record == place
    ));
}

/// **A flat seat stays on record where the cap's outline moves**: a round pin
/// on the block's top, and a box on the top of a block with a round hole.
#[test]
fn a_seat_beside_a_round_edge_stays_recorded() {
    let round = |r: f64, at: (f64, f64), z: f64, h: f64| {
        sweep::test_support::cylinder_of_arcs_at(3, r, Point2::new(at.0, at.1), z, h, tol())
    };
    let pinned = [block::<f64>(), round(0.4, (2.0, 1.5), 2.0, 1.0)];
    let bored = less(block(), round(0.3, (1.0, 1.0), -1.0, 5.0));
    let boxed = [bored, boxed((2.0, 3.0), (1.0, 2.0), (2.0, 3.0))];
    for parts in [pinned, boxed] {
        let operand = beside::<f64>(&parts).body;
        assert_eq!(FinishedBody::records(&operand).len(), 1);
        for slope in [0.1, -0.1] {
            let draft = from_level(0.0, f64::atan(slope));
            let out = drafted::<f64>(&operand, &[right::<f64>(&operand)], draft);
            assert_eq!(said(&out.made), Said::Clear, "{slope}: {:?}", out.made);
            assert!(out.made.unread.is_empty(), "{slope}: {:?}", out.made.unread);
            assert_eq!(FinishedBody::records(&out.body).len(), 1, "{slope}");
        }
    }
}

/// **A ball that rests on the block's top is said undecided** where the draft
/// changes the top's outline, as the assembly said it, and is not passed over.
#[test]
fn a_ball_on_a_drafted_block_is_said_undecided() {
    let ball = ball_poled_z_at(0.4, Vec3::new(2.0, 1.5, 2.4), tol());
    let operand = beside::<f64>(&[block(), ball]);
    assert!(!operand.findings.is_empty(), "the assembly says it");
    let wall = right::<f64>(&operand.body);
    for slope in [0.1, -0.1] {
        let out = drafted::<f64>(&operand.body, &[wall], from_level(0.0, f64::atan(slope)));
        assert_eq!(said(&out.made), Said::Clear, "{slope}: {:?}", out.made);
        assert!(!out.made.unread.is_empty(), "{slope}: the rest is said");
    }
}

// ---- A random comparison. ----

/// A half-space `n·x ≤ d`, `n` unit.
type Half = ([f64; 3], f64);

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// How deep the middle of the bounded set `halves` leave is in each, or a
/// negative number where they leave none: from every corner three of them
/// make.
fn depth(halves: &[Half]) -> f64 {
    let mut kept: Vec<[f64; 3]> = Vec::new();
    for (i, a) in halves.iter().enumerate() {
        for (j, b) in halves.iter().enumerate().skip(i + 1) {
            for c in &halves[j + 1..] {
                let det = dot(a.0, cross(b.0, c.0));
                if det.abs() < 1e-9 {
                    continue;
                }
                let (bc, ca, ab) = (cross(b.0, c.0), cross(c.0, a.0), cross(a.0, b.0));
                let x: [f64; 3] =
                    core::array::from_fn(|k| (bc[k] * a.1 + ca[k] * b.1 + ab[k] * c.1) / det);
                if halves.iter().all(|h| dot(h.0, x) - h.1 <= 1e-9) {
                    kept.push(x);
                }
            }
        }
    }
    if kept.is_empty() {
        return -1.0;
    }
    let share = 1.0 / kept.len() as f64;
    let middle: [f64; 3] = core::array::from_fn(|k| kept.iter().map(|x| x[k]).sum::<f64>() * share);
    halves
        .iter()
        .map(|h| h.1 - dot(h.0, middle))
        .fold(f64::INFINITY, f64::min)
}

/// A turn by the slope `.0` about the level `.1`.
type Lean = (f64, f64);

/// A convex prism over `z`, its outline counterclockwise, with the walls that
/// `turned` says drafted.
#[derive(Clone, Debug)]
struct Prism {
    outline: Vec<(f64, f64)>,
    z: (f64, f64),
    turned: Vec<bool>,
}

impl Prism {
    fn draw(rng: &mut Rng, centre: (f64, f64), radius: (f64, f64), z: (f64, f64)) -> Self {
        let n = 3 + rng.below(4);
        let phase = rng.unit();
        let r = rng.range(radius.0, radius.1);
        // Corners on one circle, so convex.
        let outline = (0..n).map(|i| {
            let share = (i as f64 + phase + rng.range(-0.25, 0.25)) / n as f64;
            let (sin, cos) = (share * core::f64::consts::TAU).sin_cos();
            (centre.0 + r * cos, centre.1 + r * sin)
        });
        Self {
            outline: outline.collect(),
            z,
            turned: vec![false; n],
        }
    }

    fn body<T: Lane>(&self) -> Body<T> {
        slab(&[&self.outline], self.z)
    }

    /// Each wall's outward normal and offset.
    fn walls(&self) -> Vec<([f64; 2], f64)> {
        let n = self.outline.len();
        (0..n)
            .map(|i| {
                let (a, b) = (self.outline[i], self.outline[(i + 1) % n]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let long = dx.hypot(dy);
                let out = [dy / long, -dx / long];
                (out, out[0] * a.0 + out[1] * a.1)
            })
            .collect()
    }

    fn faces<T: Lane>(&self, body: &Body<T>) -> Vec<FaceKey> {
        let turned = self.walls().into_iter().zip(&self.turned);
        turned
            .filter(|(_, turned)| **turned)
            .map(|((n, d), _)| facing(body, [n[0], n[1], 0.0], [n[0] * d, n[1] * d, 0.0]))
            .collect()
    }

    fn caps(&self) -> [Half; 2] {
        [([0.0, 0.0, 1.0], self.z.1), ([0.0, 0.0, -1.0], -self.z.0)]
    }

    /// Its half-spaces once drafted.
    fn halves(&self, (slope, z0): Lean) -> Vec<Half> {
        let long = 1.0_f64.hypot(slope);
        let walls = self.walls().into_iter().zip(&self.turned);
        walls
            .map(|((n, d), &turned)| {
                if turned {
                    (
                        [n[0] / long, n[1] / long, slope / long],
                        (d + slope * z0) / long,
                    )
                } else {
                    ([n[0], n[1], 0.0], d)
                }
            })
            .chain(self.caps())
            .collect()
    }

    /// The convex parts of what the draft adds.
    fn added(&self, lean: Lean) -> Vec<Vec<Half>> {
        let walls = self.walls().into_iter().zip(&self.turned);
        walls
            .filter(|(_, turned)| **turned)
            .map(|((n, d), _)| {
                let mut part = self.halves(lean);
                part.push(([-n[0], -n[1], 0.0], -d));
                part
            })
            .collect()
    }
}

/// The neighbour by its kind: hollowed by the box `inner`, the ball of a
/// centre and a radius, or `solid` itself.
fn neighbour<T: Lane>(
    kind: usize,
    solid: &Prism,
    inner: [(f64, f64); 3],
    (at, r): ([f64; 3], f64),
) -> Body<T> {
    match kind {
        2 => less(solid.body(), boxed(inner[0], inner[1], inner[2])),
        3 => {
            let [x, y, z] = at.map(T::from_f64);
            ball_poled_z_at(T::from_f64(r), Vec3::new(x, y, z), tol())
        }
        _ => solid.body(),
    }
}

/// How deep any of `parts` is in `solid`.
fn deepest(parts: &[Vec<Half>], solid: &[Half]) -> f64 {
    parts
        .iter()
        .map(|part| depth(&[part.as_slice(), solid].concat()))
        .fold(-1.0, f64::max)
}

/// The distance from `c` to the convex set `halves` leave, by projecting on
/// each in turn (Dykstra).
fn distance(c: [f64; 3], halves: &[Half]) -> f64 {
    let mut x = c;
    let mut kept = vec![[0.0; 3]; halves.len()];
    for _ in 0..4000 {
        for (h, back) in halves.iter().zip(&mut kept) {
            let y: [f64; 3] = core::array::from_fn(|k| x[k] + back[k]);
            let past = (dot(h.0, y) - h.1).max(0.0);
            x = core::array::from_fn(|k| y[k] - h.0[k] * past);
            *back = core::array::from_fn(|k| y[k] - x[k]);
        }
    }
    (0..3).map(|k| (x[k] - c[k]).powi(2)).sum::<f64>().sqrt()
}

/// The volumes of a body's solids together.
fn volume(body: &Done<f64>) -> f64 {
    topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap()
        .enclosure
        .volume
}

/// **`draft(p ⊔ q)` is `draft(p) ⊔ q`**, and it says an overlap where the
/// closed form has one. The neighbour is a prism, drafted in the same
/// request or not, a hollow one, or a ball. Only of a ball may it say that
/// it did not decide.
#[test]
fn a_random_draft_beside_another_solid_is_the_draft_alone() {
    let mut rng = start("draft_beside");
    let wanted = scaled(60);
    let (mut served, mut overlapped, mut undecided, mut balls) = (0, 0, 0, 0);
    let mut drawn = 0;
    while served < wanted {
        drawn += 1;
        assert!(drawn <= 20 * wanted, "{served} served; {}", replay());
        let own = Prism::draw(&mut rng, (0.0, 0.0), (1.5, 2.5), (0.0, 2.0));
        let mut own = own;
        own.turned.fill_with(|| rng.below(2) == 0);
        if !own.turned.contains(&true) {
            continue;
        }
        let slope = rng.range(-0.6, 0.6);
        let z0 = [0.0, 1.0, rng.range(0.1, 1.9)][rng.below(3)];
        let lean = (slope, z0);
        let (sin, cos) = (rng.unit() * core::f64::consts::TAU).sin_cos();
        // Mostly about where the walls are.
        let from = rng.range(0.8, 2.8);
        let centre = (from * cos, from * sin);
        let foot = rng.range(-0.5, 1.8);
        let z = (foot, foot + rng.log_uniform(0.05, 2.0));
        let size = rng.log_uniform(0.03, 1.2);
        let mut other = Prism::draw(&mut rng, centre, (size, size), z);
        let kind = rng.below(4);
        let ball = ([centre.0, centre.1, foot + 0.5], size);
        let share = rng.range(0.2, 0.7);
        // The hollow one's inside, a box within the prism's inscribed circle.
        let inner = {
            let (cx, cy) = centre;
            let walls = other.walls().into_iter();
            let near = walls.map(|(n, d)| d - n[0] * cx - n[1] * cy);
            let r = near.fold(f64::INFINITY, f64::min) * share;
            let tall = z.1 - z.0;
            [
                (centre.0 - r * 0.7, centre.0 + r * 0.7),
                (centre.1 - r * 0.7, centre.1 + r * 0.7),
                (z.0 + 0.2 * tall, z.1 - 0.2 * tall),
            ]
        };
        if kind == 2 && inner[0].1 - inner[0].0 < 1e-3 {
            continue;
        }
        let q = neighbour::<f64>(kind, &other, inner, ball);
        if kind == 1 && z.0 < z0 - 1e-3 && z.1 > z0 + 1e-3 {
            other.turned.fill(true);
        }
        let together = beside(&[own.body(), q.clone()]).body;
        let mut walls = own.faces(&*together);
        walls.extend(other.faces(&*together));
        let draft = || from_level(z0, f64::atan(slope));
        let alone = beside::<f64>(&[own.body()]).body;
        let mine = draft_faces(&alone, &own.faces(&*alone), draft(), tol());
        let rest = beside(&[q]).body;
        let theirs = other.faces(&*rest);
        let theirs = (!theirs.is_empty()).then(|| draft_faces(&rest, &theirs, draft(), tol()));
        let what = || {
            format!(
                "draw {drawn}: {own:?} by {lean:?} beside {kind} {other:?} {ball:?} {inner:?}; {}",
                replay()
            )
        };
        let both = match draft_faces(&together, &walls, draft(), tol()) {
            Ok(both) => both,
            Err(refused) => {
                assert!(
                    mine.is_err() || theirs.is_some_and(|t| t.is_err()),
                    "each drafts alone, and together {refused:?}: {}",
                    what()
                );
                assert!(
                    !matches!(refused, DraftError::NotValid { .. }),
                    "{refused:?}: {}",
                    what()
                );
                continue;
            }
        };
        served += 1;
        let mine = mine.unwrap_or_else(|e| panic!("alone {e:?}: {}", what()));
        let rest = match theirs {
            None => rest,
            Some(t) => t.unwrap_or_else(|e| panic!("alone {e:?}: {}", what())).body,
        };
        let (one, two): (&Body<f64>, &Body<f64>) = (&mine.body, &rest);
        let apart = beside(&[one.clone(), two.clone()]);
        assert!(
            (volume(&both.body) - volume(&apart.body)).abs() < 1e-9 * (1.0 + volume(&both.body)),
            "{}",
            what()
        );
        assert_eq!(
            FinishedBody::records(&both.body).len(),
            FinishedBody::records(&apart.body).len(),
            "the same touches: {}",
            what()
        );

        let (added, theirs) = (own.added(lean), other.halves(lean));
        let deep = match kind {
            3 => added
                .iter()
                .filter(|part| depth(part) > 0.0)
                .map(|part| ball.1 - distance(ball.0, part))
                .fold(-1.0, f64::max),
            2 => {
                let sides = (0..3).flat_map(|k| {
                    let mut n = [0.0; 3];
                    n[k] = 1.0;
                    // Out of the hollow, past one of its sides.
                    [(n.map(|x| -x), -inner[k].1), (n, inner[k].0)]
                });
                sides
                    .map(|past| {
                        let mut solid = theirs.clone();
                        solid.push(past);
                        deepest(&added, &solid)
                    })
                    .fold(-1.0, f64::max)
            }
            _ => deepest(&added, &theirs).max(deepest(&other.added(lean), &own.halves(lean))),
        };
        let says = said(&both.made);
        if says == Said::Overlap {
            overlapped += 1;
            assert!(deep > -1e-5, "said overlap, {deep}: {}", what());
        }
        if deep > 1e-5 {
            assert_ne!(says, Said::Clear, "silent, {deep}: {}", what());
        }
        balls += usize::from(kind == 3);
        // The enclosures say the same, away from the band.
        if served % 5 == 0 && deep.abs() > 1e-5 {
            let q = neighbour::<Interval>(kind, &other, inner, ball);
            let operand = beside::<Interval>(&[own.body(), q]).body;
            let mut walls = own.faces(&*operand);
            walls.extend(other.faces(&*operand));
            let draft = from_level(z0, f64::atan(slope));
            let out = draft_faces(&operand, &walls, draft, tol())
                .unwrap_or_else(|e| panic!("at Interval {e:?}: {}", what()));
            let enclosed = said(&out.made);
            let ball = kind == 3 && [says, enclosed].contains(&Said::Undecided);
            assert!(
                enclosed == says || ball,
                "{enclosed:?} at Interval: {}",
                what()
            );
        }
        if says == Said::Undecided {
            undecided += 1;
            assert!(
                kind == 3 || deep.abs() < 1e-5,
                "undecided, {deep}: {}",
                what()
            );
        }
        // A seat the draft moved is unread only where the ⊔ of the two reads
        // none either.
        assert!(
            both.made.unread.is_empty() || (kind == 3 && !apart.findings.is_empty()),
            "{:?}: {}",
            both.made.unread,
            what()
        );
    }
    println!(
        "[fuzz] draft_beside: {served} served of {drawn} drawn, {overlapped} overlapping, \
         {undecided} undecided, {balls} balls, at effort {}",
        effort()
    );
    assert!(
        overlapped > 0,
        "no draft reached its neighbour; {}",
        replay()
    );
}
