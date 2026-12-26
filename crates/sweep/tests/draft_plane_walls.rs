//! **`topo::draft_faces` on plane walls** (`docs/DRAFT-DESIGN.md`).
//!
//! The closed forms are of the part's sections, and read nothing the
//! door computes. A wall drafted by `α` from the plane `z = z₀` stands at
//! height `z` by `(z − z₀)·tan α` further into its material, so the
//! section of a drafted box is the box's rectangle less twice that on
//! each side, a pocket's section is its rectangle plus twice that, and a
//! volume is the integral of the section over the height.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Angle, Interval, Point2, Point3, Real, Tol, UnitVec3, Vec3};
use sweep::blend::build::fillet_edges;
use sweep::test_support::{corners, extruded, finished, sketch_at, sketch_from_axes};
use topo::{
    Body, CornerFault, Draft, DraftError, DraftQuestion, EdgeKey, FaceKey, NeutralPlane,
    draft_faces,
};

pub(super) fn tol() -> Tol {
    Tol::witness()
}

/// The scalars the acceptance rows run at.
pub(super) trait Lane: topo::props::CertifiedPolicy + geom_core::CertifiedBounds {}
impl Lane for f64 {}
impl Lane for Interval {}

pub(super) type Done<T> = <T as topo::AtRestPolicy>::Finished;

pub(super) const DEG: f64 = core::f64::consts::PI / 180.0;
/// The acceptance row's angle.
pub(super) const TWO: f64 = 2.0 * DEG;

/// A closed loop of straight sides.
pub(super) fn ring<T: Lane>(pts: &[(f64, f64)]) -> profile::ProfileLoop<T> {
    let verts: Vec<(Point2<T>, T)> = corners(pts);
    profile::test_support::bulge_loop(verts)
}

/// The rectangle `[x0, x1] × [y0, y1]`, counterclockwise.
pub(super) fn rect(x: (f64, f64), y: (f64, f64)) -> [(f64, f64); 4] {
    [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// The loops extruded over `z`, the first the outline.
pub(super) fn slab<T: Lane>(loops: &[&[(f64, f64)]], z: (f64, f64)) -> Body<T> {
    extruded(
        sketch_at(T::from_f64(z.0)),
        loops.iter().map(|l| ring(l)).collect(),
        T::from_f64(z.1 - z.0),
        tol(),
    )
}

/// `base` less `tool`.
pub(super) fn less<T: Lane>(base: Body<T>, tool: Body<T>) -> Body<T> {
    let (base, tool) = (
        finished("the cut's base", base, tol()),
        finished("the cut's tool", tool, tol()),
    );
    let out = topo::subtract(&base, &tool, tol()).expect("the fixture's cut succeeds");
    let cut: &Body<T> = &out.body().expect("the fixture's cut leaves material").body;
    cut.clone()
}

pub(super) fn at_rest<T: Lane>(body: Body<T>) -> Done<T> {
    finished("the operand", body, tol())
}

/// `[0,4] × [0,3] × [0,2]`.
pub(super) fn block<T: Lane>() -> Body<T> {
    slab(&[&rect((0.0, 4.0), (0.0, 3.0))], (0.0, 2.0))
}

/// The block with the pocket `[1,3] × [1,2]` cut from the top down to
/// `z = 0.5`.
fn pocketed<T: Lane>() -> Body<T> {
    less(block(), slab(&[&rect((1.0, 3.0), (1.0, 2.0))], (0.5, 3.0)))
}

pub(super) fn mid<T: Lane>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

pub(super) fn normal_of<T: Lane>(body: &Body<T>, face: FaceKey) -> Option<[f64; 3]> {
    topo::face_normal::face_plane(body, face)
        .map(|p| [mid(p.normal.x), mid(p.normal.y), mid(p.normal.z)])
}

/// The plane faces whose outward normal is more than 60° from `z`.
pub(super) fn upright<T: Lane>(body: &Body<T>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| normal_of(body, f).is_some_and(|n| n[2].abs() < 0.5))
        .collect()
}

/// The one plane face with outward normal `n` through `at`.
pub(super) fn facing<T: Lane>(body: &Body<T>, n: [f64; 3], at: [f64; 3]) -> FaceKey {
    let mut found = body.faces().map(|(f, _)| f).filter(|&f| {
        topo::face_normal::face_plane(body, f).is_some_and(|p| {
            let m = [mid(p.normal.x), mid(p.normal.y), mid(p.normal.z)];
            let o = [mid(p.origin.x), mid(p.origin.y), mid(p.origin.z)];
            let off: f64 = (0..3).map(|i| m[i] * (at[i] - o[i])).sum();
            (0..3).all(|i| (m[i] - n[i]).abs() < 1e-6) && off.abs() < 1e-6
        })
    });
    let face = found.next().expect("a face stands there");
    assert!(found.next().is_none(), "one face stands there");
    face
}

/// Pulled along `+z`, from the level plane at `z0`, by `angle`.
pub(super) fn from_level<T: Lane>(z0: f64, angle: f64) -> Draft<T> {
    Draft {
        pull: UnitVec3::exact_z(),
        neutral: NeutralPlane {
            origin: Point3::new(T::zero(), T::zero(), T::from_f64(z0)),
            normal: UnitVec3::exact_z(),
        },
        angle: Angle::radians(T::from_f64(angle)),
    }
}

/// The body's volume holds `want`, to the rounding the fixture's own
/// dimensions carry.
#[track_caller]
pub(super) fn volume_is<T: Lane>(body: &Done<T>, want: f64) {
    let v = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("the drafted body measures")
        .enclosure
        .volume_bracket();
    let slack = 1e-10;
    assert!(
        v.lo() - slack <= want && want <= v.hi() + slack && v.hi() - v.lo() <= 1e-6,
        "volume [{}, {}], closed form {want}",
        v.lo(),
        v.hi()
    );
}

/// The keys of a body's faces, edges and vertices.
pub(super) fn keys<T: Real>(body: &Body<T>) -> (Vec<FaceKey>, Vec<EdgeKey>, Vec<topo::VertexKey>) {
    (
        body.faces().map(|(k, _)| k).collect(),
        body.edges().map(|(k, _)| k).collect(),
        body.vertices().map(|(k, _)| k).collect(),
    )
}

/// `∫ (a + p·s)(b + p·s) ds` over `s` in `from..to`: a rectangle
/// growing by `p` on each side pair with height.
fn frustum(a: f64, b: f64, p: f64, from: f64, to: f64) -> f64 {
    let at = |s: f64| a * b * s + (a + b) * p * s * s / 2.0 + p * p * s * s * s / 3.0;
    at(to) - at(from)
}

/// The drafted block's volume, all four walls, neutral at `z0`.
pub(super) fn block_volume(z0: f64, angle: f64) -> f64 {
    frustum(4.0, 3.0, -2.0 * angle.tan(), -z0, 2.0 - z0)
}

// ---- The acceptance rows, at both scalars; the three ε are the run's. ----

/// A box drafted at 2° from its base, its middle, its top and a plane
/// between, matches its closed form, and every key survives.
fn a_drafted_box<T: Lane>() {
    for z0 in [0.0, 0.7, 1.0, 2.0] {
        for angle in [TWO, -TWO] {
            let operand = at_rest(block::<T>());
            let out = draft_faces(&operand, &upright(&operand), from_level(z0, angle), tol())
                .unwrap_or_else(|e| panic!("z0 = {z0}, {angle}: {e:?}"));
            volume_is::<T>(&out.body, block_volume(z0, angle));
            assert_eq!(keys::<T>(&operand), keys::<T>(&out.body));
        }
    }
}

#[test]
fn a_drafted_box_matches_its_frustum() {
    a_drafted_box::<f64>();
}

#[test]
fn a_drafted_box_matches_its_frustum_at_interval() {
    a_drafted_box::<Interval>();
}

/// The pocketed box with every upright wall drafted from the top: the
/// block widens downward, and the pocket narrows downward to its floor.
fn a_drafted_pocket<T: Lane>() {
    for z0 in [2.0, 1.2] {
        let operand = at_rest(pocketed::<T>());
        let walls = upright(&operand);
        assert_eq!(walls.len(), 8);
        let out = draft_faces(&operand, &walls, from_level(z0, TWO), tol()).unwrap();
        let hole = frustum(2.0, 1.0, 2.0 * TWO.tan(), 0.5 - z0, 2.0 - z0);
        volume_is::<T>(&out.body, block_volume(z0, TWO) - hole);
        assert_eq!(keys::<T>(&operand), keys::<T>(&out.body));
    }
}

#[test]
fn a_drafted_pocket_matches_its_frusta() {
    a_drafted_pocket::<f64>();
}

#[test]
fn a_drafted_pocket_matches_its_frusta_at_interval() {
    a_drafted_pocket::<Interval>();
}

/// **The sign, wall by wall**: at a positive angle every drafted wall's
/// outward normal has `sin α` along the pull, the block's and the
/// pocket's alike, and the neutral plane's section stands still.
#[test]
fn a_positive_angle_turns_every_wall_to_face_the_pull() {
    for angle in [TWO, -TWO, 30.0 * DEG] {
        let operand = at_rest(slab::<f64>(
            &[
                &rect((0.0, 40.0), (0.0, 30.0)),
                &rect((10.0, 30.0), (10.0, 20.0)),
            ],
            (0.0, 2.0),
        ));
        let walls = upright(&operand);
        let out = draft_faces(&operand, &walls, from_level(1.0, angle), tol()).unwrap();
        for &wall in &walls {
            let p = topo::face_normal::face_plane(&out.body, wall).unwrap();
            assert!((p.normal.z - angle.sin()).abs() < 1e-12);
            // The wall before met z = 1 where the wall after does.
            let was = topo::face_normal::face_plane(&operand, wall).unwrap();
            let edge = was.origin + Vec3::unit_z() * (1.0 - was.origin.z);
            assert!((edge - p.origin).dot(p.normal).abs() < 1e-12);
        }
    }
}

/// **A fillet rounds an edge of the drafted part**: an edge between two
/// drafted walls, and the pocket's.
fn a_fillet_afterwards<T: Lane>() {
    let operand = at_rest(pocketed::<T>());
    let walls = upright(&operand);
    let out = draft_faces(&operand, &walls, from_level(2.0, TWO), tol()).unwrap();
    let steep: Vec<EdgeKey> = out
        .body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            topo::edge_faces(&out.body, e)
                .iter()
                .all(|f| walls.contains(f))
        })
        .collect();
    assert_eq!(steep.len(), 8);
    for edge in steep {
        fillet_edges(&out.body, &[edge], T::from_f64(0.1), tol())
            .map_err(|e| e.error)
            .unwrap_or_else(|e| panic!("{edge:?}: {e:?}"));
    }
}

#[test]
fn a_drafted_part_can_be_filleted() {
    a_fillet_afterwards::<f64>();
}

#[test]
fn a_drafted_part_can_be_filleted_at_interval() {
    a_fillet_afterwards::<Interval>();
}

// ---- The angle and the neutral plane. ----

/// Angle zero leaves an upright wall where it was, and stands a leaning
/// one up: a draft and then a draft by zero gives the box back.
#[test]
fn angle_zero_makes_a_wall_parallel_to_the_pull() {
    let operand = at_rest(block::<f64>());
    let walls = upright(&operand);
    let still = draft_faces(&operand, &walls, from_level(0.0, 0.0), tol()).unwrap();
    for ((v, was), (w, is)) in operand.vertex_points().zip(still.body.vertex_points()) {
        assert!(v == w && (was - is).norm() < 1e-14);
    }
    let leaning = draft_faces(&operand, &walls, from_level(0.5, TWO), tol()).unwrap();
    let back = draft_faces(&leaning.body, &walls, from_level(0.5, 0.0), tol()).unwrap();
    volume_is::<f64>(&back.body, 24.0);
}

/// The angle is the wall's own with the pull, not a turn added to its
/// lean: drafting twice is drafting once.
#[test]
fn a_leaning_wall_is_set_to_the_angle() {
    let operand = at_rest(block::<f64>());
    let walls = upright(&operand);
    let once = draft_faces(&operand, &walls, from_level(0.5, 5.0 * DEG), tol()).unwrap();
    let twice = draft_faces(&once.body, &walls, from_level(0.5, TWO), tol()).unwrap();
    volume_is::<f64>(&twice.body, block_volume(0.5, TWO));
}

/// An angle at or past 90°, or no number, refuses; one close to it builds
/// where the walls have the room.
#[test]
fn an_angle_near_ninety_degrees() {
    // 20 across and 0.2 high: at 88° the walls close by 11.5 in all.
    let operand = at_rest(slab::<f64>(&[&rect((0.0, 20.0), (0.0, 20.0))], (0.0, 0.2)));
    let walls = upright(&operand);
    for angle in [
        90.0 * DEG,
        -90.0 * DEG,
        120.0 * DEG,
        362.0 * DEG,
        f64::NAN,
        f64::INFINITY,
    ] {
        assert!(matches!(
            draft_faces(&operand, &walls, from_level(0.0, angle), tol()),
            Err(DraftError::Angle { .. })
        ));
    }
    let steep = 88.0 * DEG;
    let out = draft_faces(&operand, &walls, from_level(0.0, steep), tol()).unwrap();
    volume_is::<f64>(&out.body, frustum(20.0, 20.0, -2.0 * steep.tan(), 0.0, 0.2));
}

/// **A neutral plane that is not square to the pull**: the wall turns
/// about its line in that plane, and ends at the angle with the pull.
/// The plane `z = 1 + x/4` cuts the block's `y` walls in lines that lean
/// on the pull, and its `x` walls in level ones.
#[test]
fn a_tilted_neutral_plane_still_sets_the_angle_with_the_pull() {
    let operand = at_rest(block::<f64>());
    let walls = upright(&operand);
    let m = Vec3::new(-0.25, 0.0, 1.0);
    let draft = Draft {
        neutral: NeutralPlane {
            origin: Point3::new(0.0, 0.0, 1.0),
            normal: UnitVec3::new(
                m,
                geom_core::test_support::StandIn::Reading,
                geom_core::Band::linear(tol()).unwrap(),
            )
            .unwrap(),
        },
        ..from_level(0.0, 5.0 * DEG)
    };
    let out = draft_faces(&operand, &walls, draft, tol()).unwrap();
    for (at, n) in [
        ([0.0, 1.5, 1.0], [-1.0, 0.0, 0.0]),
        ([4.0, 1.5, 2.0], [1.0, 0.0, 0.0]),
        ([2.0, 0.0, 1.5], [0.0, -1.0, 0.0]),
        ([1.0, 3.0, 1.25], [0.0, 1.0, 0.0]),
    ] {
        let wall = facing(&operand, n, at);
        let p = topo::face_normal::face_plane(&out.body, wall).unwrap();
        assert!((p.normal.z - (5.0 * DEG).sin()).abs() < 1e-12);
        let off = Point3::new(at[0], at[1], at[2]) - p.origin;
        assert!(
            off.dot(p.normal).abs() < 1e-12,
            "the pivot line stands still"
        );
    }
}

/// A pivot line that leans on the pull caps the angle: a wall through a
/// line at slope `1/4` reaches no angle past the line's own with the
/// horizontal, `90° − atan(1/4)`.
#[test]
fn a_leaning_pivot_line_caps_the_angle() {
    let operand = at_rest(block::<f64>());
    let wall = facing(&operand, [0.0, -1.0, 0.0], [2.0, 0.0, 1.0]);
    let draft = Draft {
        neutral: NeutralPlane {
            origin: Point3::new(0.0, 0.0, 0.5),
            normal: UnitVec3::new(
                Vec3::new(-0.25, 0.0, 1.0),
                geom_core::test_support::StandIn::Reading,
                geom_core::Band::linear(tol()).unwrap(),
            )
            .unwrap(),
        },
        ..from_level(0.0, 80.0 * DEG)
    };
    let Err(DraftError::TooSteep {
        wall: named,
        steepest_sine,
    }) = draft_faces(&operand, &[wall], draft, tol())
    else {
        panic!("no wall through that line leans 80°");
    };
    assert_eq!(named, wall);
    assert!((steepest_sine - 1.0 / 1.0625_f64.sqrt()).abs() < 1e-12);
}

// ---- DR2's three failures. ----

/// The neutral plane passes the wall by; one through its end is served.
#[test]
fn a_pivot_line_off_the_wall_refuses_naming_it() {
    let operand = at_rest(block::<f64>());
    let wall = facing(&operand, [1.0, 0.0, 0.0], [4.0, 1.0, 1.0]);
    for (z0, gap) in [(-0.25, 0.25), (2.5, 0.5)] {
        let Err(DraftError::PivotMissesWall {
            wall: named,
            gap: g,
        }) = draft_faces(&operand, &[wall], from_level(z0, TWO), tol())
        else {
            panic!("the plane at {z0} misses the wall");
        };
        assert_eq!(named, wall);
        assert!((g - gap).abs() < 1e-12);
    }
    let one = draft_faces(&operand, &[wall], from_level(2.0, TWO), tol()).unwrap();
    volume_is::<f64>(&one.body, 24.0 + 3.0 * 2.0 * 2.0 * TWO.tan() / 2.0);
}

/// Two opposite walls close on each other: past the apex the edge between
/// them would run backwards, and the refusal names the two.
#[test]
fn walls_that_pass_each_other_refuse_naming_both() {
    let operand = at_rest(slab::<f64>(&[&rect((0.0, 1.0), (0.0, 10.0))], (0.0, 2.0)));
    let (a, b) = (
        facing(&operand, [-1.0, 0.0, 0.0], [0.0, 5.0, 1.0]),
        facing(&operand, [1.0, 0.0, 0.0], [1.0, 5.0, 1.0]),
    );
    // They meet at the top where 2·2·tan α = 1.
    let apex = 0.25_f64.atan();
    draft_faces(&operand, &[a, b], from_level(0.0, apex - 1e-3), tol()).unwrap();
    for angle in [apex, apex + 1e-3, 60.0 * DEG] {
        match draft_faces(&operand, &[a, b], from_level(0.0, angle), tol()) {
            Err(DraftError::SweptPast {
                wall, neighbour, ..
            }) => assert!((wall, neighbour) == (a, b) || (wall, neighbour) == (b, a)),
            // At the apex exactly the enclosure of the length is about 0.
            Err(DraftError::Undecided {
                question: DraftQuestion::Sweep,
                ..
            }) if angle == apex => {}
            other => panic!("{angle}: {other:?}"),
        }
    }
}

/// A pocket's wall leans out through the block's own wall: no edge
/// between them loses its length, and the refusal names the two.
#[test]
fn a_pocket_wall_that_runs_into_the_outside_refuses_naming_both() {
    // A pocket 0.1 inside the block's x = 4 wall.
    let operand = at_rest(less(
        block::<f64>(),
        slab(&[&rect((1.0, 3.9), (1.0, 2.0))], (0.5, 3.0)),
    ));
    let outside = facing(&operand, [1.0, 0.0, 0.0], [4.0, 1.5, 1.0]);
    let inside = facing(&operand, [-1.0, 0.0, 0.0], [3.9, 1.5, 1.0]);
    // From the pocket's floor, 1.5 below the top, the wall reaches the
    // block's where 1.5·tan α = 0.1.
    let meets = (0.1_f64 / 1.5).atan();
    draft_faces(&operand, &[inside], from_level(0.5, meets - 1e-3), tol()).unwrap();
    let Err(DraftError::Interfere { wall, other, .. }) =
        draft_faces(&operand, &[inside], from_level(0.5, meets + 1e-3), tol())
    else {
        panic!("the pocket's wall reaches the block's");
    };
    assert_eq!((wall, other), (inside, outside));
}

/// The outer wall leans in past a whole shallow pocket and crosses
/// nothing of it: at every height the pocket has, the wall is beyond it.
#[test]
fn a_wall_that_passes_a_whole_pocket_refuses() {
    // 20 high; the pocket [9.8, 9.9] is 1 deep at the top, by x = 10.
    let operand = at_rest(less(
        slab::<f64>(&[&rect((0.0, 10.0), (0.0, 3.0))], (0.0, 20.0)),
        slab(&[&rect((9.8, 9.9), (1.0, 2.0))], (19.0, 21.0)),
    ));
    let wall = facing(&operand, [1.0, 0.0, 0.0], [10.0, 0.5, 1.0]);
    // By 19 up the wall is 0.95 in, past the pocket's far side.
    let Err(DraftError::Passes { wall: named, .. }) =
        draft_faces(&operand, &[wall], from_level(0.0, 0.05_f64.atan()), tol())
    else {
        panic!("the wall passed the pocket");
    };
    assert_eq!(named, Some(wall));
}

/// The same past a sealed void, which no edge joins to the wall.
#[test]
fn a_wall_that_passes_a_whole_void_refuses() {
    let operand = at_rest(less(
        slab::<f64>(&[&rect((0.0, 10.0), (0.0, 3.0))], (0.0, 20.0)),
        slab(&[&rect((9.8, 9.9), (1.0, 2.0))], (18.0, 19.0)),
    ));
    assert_eq!(operand.shells().count(), 2);
    let wall = facing(&operand, [1.0, 0.0, 0.0], [10.0, 0.5, 1.0]);
    let Err(DraftError::Passes { wall: named, .. }) =
        draft_faces(&operand, &[wall], from_level(0.0, 0.05_f64.atan()), tol())
    else {
        panic!("the wall passed the void");
    };
    assert_eq!(named, Some(wall));
    // Leaning the other way it leaves the void where it was.
    let out = draft_faces(
        &operand,
        &[wall],
        from_level(0.0, -(0.05_f64.atan())),
        tol(),
    )
    .unwrap();
    volume_is::<f64>(&out.body, 600.0 - 0.1 + 3.0 * 20.0 * 1.0 / 2.0);
}

// ---- What is a wall, and what may stand beside one. ----

/// A cap, parallel to the neutral plane, has no pivot line.
#[test]
fn a_wall_parallel_to_the_neutral_plane_refuses() {
    let operand = at_rest(block::<f64>());
    let top = facing(&operand, [0.0, 0.0, 1.0], [1.0, 1.0, 2.0]);
    for z0 in [1.0, 2.0] {
        assert!(matches!(
            draft_faces(&operand, &[top], from_level(z0, TWO), tol()),
            Err(DraftError::ParallelToNeutral { wall }) if wall == top
        ));
    }
}

/// A wall that faces straight along the pull, crossed by an upright
/// neutral plane, could turn either way.
#[test]
fn a_wall_facing_the_pull_refuses() {
    let operand = at_rest(block::<f64>());
    let top = facing(&operand, [0.0, 0.0, 1.0], [1.0, 1.0, 2.0]);
    let draft = Draft {
        neutral: NeutralPlane {
            origin: Point3::new(2.0, 0.0, 0.0),
            normal: UnitVec3::exact_x(),
        },
        ..from_level(0.0, TWO)
    };
    assert!(matches!(
        draft_faces(&operand, &[top], draft, tol()),
        Err(DraftError::FacesPull { wall }) if wall == top
    ));
}

/// The block with a round hole, axis `z`, through its middle.
fn bored() -> Body<f64> {
    let hole = vec![(Point2::new(1.5, 1.5), 1.0), (Point2::new(2.5, 1.5), 1.0)];
    extruded(
        sketch_at(0.0),
        vec![
            ring(&rect((0.0, 4.0), (0.0, 3.0))),
            profile::test_support::bulge_loop(hole),
        ],
        2.0,
        tol(),
    )
}

/// A cylinder wall refuses naming its kind, and so does a plane wall that
/// meets one.
#[test]
fn a_curved_wall_and_a_curved_neighbour_refuse_naming_the_kind() {
    let operand = at_rest(bored());
    let round = operand
        .faces()
        .map(|(f, _)| f)
        .find(|&f| topo::face_normal::face_plane(&operand, f).is_none())
        .unwrap();
    assert!(matches!(
        draft_faces(&operand, &[round], from_level(0.0, TWO), tol()),
        Err(DraftError::NotPlanar { wall, kind: geom::SurfaceKind::Cylinder }) if wall == round
    ));
    // A quarter-round on one upright edge: its two walls meet a cylinder.
    let plain = at_rest(block::<f64>());
    let edge = plain
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            topo::edge_faces(&plain, e)
                .iter()
                .all(|&f| normal_of::<f64>(&plain, f).unwrap()[2].abs() < 0.5)
        })
        .unwrap();
    let rounded = fillet_edges(&plain, &[edge], 0.2, tol())
        .map_err(|e| e.error)
        .unwrap()
        .body;
    let beside = topo::edge_faces(&plain, edge)[0];
    assert!(matches!(
        draft_faces(&rounded, &[beside], from_level(0.0, TWO), tol()),
        Err(DraftError::NeighbourTangent { wall, kind: geom::SurfaceKind::Cylinder, .. })
            if wall == beside
    ));
}

/// **A curved face that no drafted wall meets is no obstacle**: the bored
/// block's four walls draft, and a wall that reaches the bore refuses.
#[test]
fn a_bore_elsewhere_in_the_part_does_not_stop_a_draft() {
    let operand = at_rest(bored());
    let walls = upright(&operand);
    assert_eq!(walls.len(), 4);
    let out = draft_faces(&operand, &walls, from_level(0.0, TWO), tol())
        .unwrap_or_else(|e| panic!("{e:?}"));
    let bore = core::f64::consts::PI * 0.25 * 2.0;
    volume_is::<f64>(&out.body, block_volume(0.0, TWO) - bore);
    // From the base the x = 4 wall is in to 2.5 at the top at 36.9°.
    let near = facing(&operand, [1.0, 0.0, 0.0], [4.0, 1.0, 1.0]);
    match draft_faces(&operand, &[near], from_level(0.0, 40.0 * DEG), tol()) {
        Err(DraftError::Interfere { wall, .. }) => assert_eq!(wall, near),
        other => panic!("the wall reaches the bore: {other:?}"),
    }
}

/// **A curved void, which no face joins to the wall**: the drafted wall
/// is read against the sphere itself. A wall clear of the ball builds, one
/// that reaches it refuses, and one that passes it whole refuses.
#[test]
fn a_ball_shaped_void_is_read_against_the_wall() {
    // The ball of radius 0.25 at (9, 1.5, 15), in a block 10 across and 20
    // high.
    let operand = at_rest(less(
        slab::<f64>(&[&rect((0.0, 10.0), (0.0, 3.0))], (0.0, 20.0)),
        sweep::test_support::ball_poled_z(0.25, Vec3::new(9.0, 1.5, 15.0), tol()),
    ));
    let wall = facing(&operand, [1.0, 0.0, 0.0], [10.0, 0.5, 1.0]);
    // At the ball's height the wall is in by 15·tan α.
    let draft = |inward: f64| {
        draft_faces(
            &operand,
            &[wall],
            from_level(0.0, (inward / 15.0).atan()),
            tol(),
        )
    };
    draft(0.5).unwrap_or_else(|e| panic!("clear of the ball: {e:?}"));
    assert!(matches!(draft(1.0), Err(DraftError::Interfere { wall: w, .. }) if w == wall));
    assert!(matches!(draft(1.5), Err(DraftError::Passes { wall: Some(w), .. }) if w == wall));
}

/// The block with a slot across its `x = 4` wall, which leaves that wall
/// in two faces, one below the slot and one above.
fn slotted() -> Body<f64> {
    less(block(), slab(&[&rect((3.0, 5.0), (-1.0, 4.0))], (0.8, 1.2)))
}

/// **A wall split in two faces is one wall**: they turn about the one
/// line, which crosses only the lower, or neither where it lies in the
/// slot between them. Selected alone, each holds its own.
#[test]
fn a_wall_in_two_faces_turns_as_one() {
    let operand = at_rest(slotted());
    let halves: Vec<FaceKey> = operand
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            topo::face_normal::face_plane(&operand, f)
                .is_some_and(|p| p.normal.x > 0.9 && (p.origin.x - 4.0).abs() < 1e-9)
        })
        .collect();
    assert_eq!(halves.len(), 2);
    let k = TWO.tan();
    for z0 in [0.4, 1.0] {
        let out = draft_faces(&operand, &halves, from_level(z0, TWO), tol()).unwrap();
        // Less the wedge ∫ 3·k·(z − z0) over the two halves' heights.
        let wedge = |a: f64, b: f64| 1.5 * k * ((b - z0).powi(2) - (a - z0).powi(2));
        volume_is::<f64>(
            &out.body,
            24.0 - 3.0 * 0.4 - wedge(0.0, 0.8) - wedge(1.2, 2.0),
        );
    }
    let served = halves
        .iter()
        .filter(
            |&&half| match draft_faces(&operand, &[half], from_level(0.2, TWO), tol()) {
                Ok(out) => {
                    volume_is::<f64>(&out.body, 24.0 - 1.2 - 1.5 * k * (0.36 - 0.04));
                    true
                }
                Err(DraftError::PivotMissesWall { wall, .. }) => {
                    assert_eq!(wall, half);
                    false
                }
                other => panic!("{other:?}"),
            },
        )
        .count();
    assert_eq!(served, 1, "the plane crosses the lower half alone");
}

/// A square pyramid's frustum has only three-face corners; its full
/// pyramid's apex has four. Drafted together by one angle the four walls
/// still meet in one point, and one alone would split the apex.
#[test]
fn a_vertex_of_four_faces_moves_whole_or_refuses() {
    let operand = at_rest(pyramid());
    let sides: Vec<FaceKey> = operand
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| normal_of::<f64>(&operand, f).unwrap()[2] > 0.1)
        .collect();
    assert_eq!(sides.len(), 4);
    // Base side 2, walls at 45°: at 30° from the pull the apex is √3 up.
    let out = draft_faces(&operand, &sides, from_level(0.0, 30.0 * DEG), tol()).unwrap();
    volume_is::<f64>(&out.body, 4.0 * 3.0_f64.sqrt() / 3.0);
    let Err(DraftError::Corner { walls, fault, .. }) =
        draft_faces(&operand, &sides[..1], from_level(0.0, 30.0 * DEG), tol())
    else {
        panic!("one wall alone splits the apex");
    };
    assert_eq!((walls, fault), (vec![sides[0]], CornerFault::Splits));
}

/// The pyramid over `[-1,1]²` with its apex at `(0,0,1)`: what two roof
/// prisms have in common.
fn pyramid() -> Body<f64> {
    let roof = |u: Vec3<f64>| {
        let w = Vec3::unit_z();
        // The sketch's own normal is u × z, so start on the far side.
        let along = u.cross(w);
        let origin = Point3::origin() - along * 2.0;
        extruded(
            sketch_from_axes(origin, u, w, tol()),
            vec![ring(&[(-1.0, 0.0), (1.0, 0.0), (0.0, 1.0)])],
            4.0,
            tol(),
        )
    };
    let (a, b) = (at_rest(roof(Vec3::unit_x())), at_rest(roof(Vec3::unit_y())));
    let out = topo::intersect(&a, &b, tol()).expect("the roofs meet");
    let body: &Body<f64> = &out.body().expect("in a pyramid").body;
    body.clone()
}

/// **Convex and concave corners together**: an L, its walls drafted from
/// a level inside it. The oracle moves each side of the outline inward
/// and intersects neighbours, a shoelace area at three heights, and
/// Simpson's rule, exact on a section quadratic in the height.
#[test]
fn an_l_shaped_part_matches_its_sections() {
    let outline = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 1.0),
        (1.5, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ];
    let operand = at_rest(slab::<f64>(&[&outline], (0.0, 2.0)));
    let (z0, angle) = (0.5, 4.0 * DEG);
    let area = |z: f64| {
        let d = (z - z0) * angle.tan();
        let n = outline.len();
        // Side i as (unit inward normal, offset).
        let side = |i: usize| {
            let (p, q) = (outline[i % n], outline[(i + 1) % n]);
            let (x, y) = (q.0 - p.0, q.1 - p.1);
            let l = x.hypot(y);
            let m = (-y / l, x / l);
            (m, m.0 * p.0 + m.1 * p.1 + d)
        };
        let corner = |i: usize| {
            let ((a, b), (c, e)) = (side(i + n - 1), side(i));
            let det = a.0 * c.1 - a.1 * c.0;
            ((b * c.1 - e * a.1) / det, (a.0 * e - c.0 * b) / det)
        };
        let pts: Vec<_> = (0..n).map(corner).collect();
        (0..n)
            .map(|i| {
                let (p, q) = (pts[i], pts[(i + 1) % n]);
                p.0 * q.1 - p.1 * q.0
            })
            .sum::<f64>()
            / 2.0
    };
    let out = draft_faces(&operand, &upright(&operand), from_level(z0, angle), tol()).unwrap();
    volume_is::<f64>(&out.body, (area(0.0) + 4.0 * area(1.0) + area(2.0)) / 3.0);
    // Some of the walls alone: the others hold their planes.
    let some = [facing(&operand, [0.0, 1.0, 0.0], [2.0, 1.0, 1.0])];
    let one = draft_faces(&operand, &some, from_level(z0, angle), tol()).unwrap();
    for (f, _) in operand.faces().filter(|(f, _)| !some.contains(f)) {
        assert_eq!(
            normal_of::<f64>(&operand, f),
            normal_of::<f64>(&one.body, f)
        );
    }
}

/// **Another solid of the body is read too**: a wall that leans out over
/// the gap reaches its neighbour, or passes a small one whole.
#[test]
fn a_wall_that_reaches_another_solid_refuses() {
    let beside = |x: (f64, f64), z: (f64, f64)| {
        at_rest(crate::shell8_common::beside(
            &block(),
            &slab(&[&rect((0.0, x.1 - x.0), (1.0, 2.0))], z),
            x.0,
        ))
    };
    let near = beside((4.1, 5.0), (0.0, 2.0));
    let wall = facing(&near, [1.0, 0.0, 0.0], [4.0, 0.5, 1.0]);
    draft_faces(&near, &[wall], from_level(0.0, -TWO), tol()).unwrap();
    assert!(matches!(
        draft_faces(&near, &[wall], from_level(0.0, -5.0 * DEG), tol()),
        Err(DraftError::Interfere { wall: w, .. }) if w == wall
    ));
    // Within x 4.1..4.2 and z 1.4..1.8, where the wall is 0.5 out at 1.
    let small = beside((4.1, 4.2), (1.4, 1.8));
    let wall = facing(&small, [1.0, 0.0, 0.0], [4.0, 0.5, 1.0]);
    assert!(matches!(
        draft_faces(&small, &[wall], from_level(0.0, -(0.5_f64.atan())), tol()),
        Err(DraftError::Passes { wall: Some(w), .. }) if w == wall
    ));
}

/// **A recorded touch refuses unread where the draft changes a face at
/// it**, and is carried where it does not: a pyramid whose apex stands on
/// a block's underside, and a second block apart from both.
#[test]
fn a_recorded_touch_refuses_where_the_draft_changes_its_face() {
    let join = |a: &Done<f64>, b: Body<f64>| {
        let out = topo::union(a, &at_rest(b), tol()).unwrap();
        out.body().unwrap().body.clone()
    };
    let over = boxed((-2.0, 2.0), (-2.0, 2.0), (1.0, 3.0));
    let touching = join(&at_rest(pyramid()), over);
    let operand = join(&touching, boxed((20.0, 21.0), (0.0, 1.0), (0.0, 1.0)));
    let records = topo::FinishedBody::records(&operand).len();
    assert!(records > 0, "the touch is recorded");
    let wall = facing(&operand, [1.0, 0.0, 0.0], [2.0, 0.0, 2.0]);
    assert!(matches!(
        draft_faces(&operand, &[wall], from_level(2.0, TWO), tol()),
        Err(DraftError::RecordedTouch { wall: w, .. }) if w == wall
    ));
    let away = facing(&operand, [1.0, 0.0, 0.0], [21.0, 0.5, 0.5]);
    let out = draft_faces(&operand, &[away], from_level(0.5, TWO), tol()).unwrap();
    assert_eq!(topo::FinishedBody::records(&out.body).len(), records);
}

/// **Two corners on one point refuse unread**, where a body carries them
/// with no record: two blocks that touch corner to corner, taken bare.
#[test]
fn a_shared_point_refuses_where_the_draft_changes_a_face_at_it() {
    let operand = at_rest(joined(block(), boxed((4.0, 6.0), (3.0, 5.0), (2.0, 4.0))));
    assert_eq!(topo::FinishedBody::records(&operand).len(), 0);
    for at in [[4.0, 0.5, 1.0], [6.0, 4.0, 3.0]] {
        let wall = facing(&operand, [1.0, 0.0, 0.0], at);
        assert!(matches!(
            draft_faces(&operand, &[wall], from_level(at[2], TWO), tol()),
            Err(DraftError::SharedPoint { wall: w, .. }) if w == wall
        ));
    }
}

/// The selection's own faults.
#[test]
fn an_empty_a_repeated_and_a_stale_selection_refuse() {
    let operand = at_rest(block::<f64>());
    let wall = upright(&operand)[0];
    let draft = |walls: &[FaceKey]| draft_faces(&operand, walls, from_level(0.0, TWO), tol());
    assert!(matches!(draft(&[]), Err(DraftError::NoWalls)));
    assert!(matches!(
        draft(&[wall, wall]),
        Err(DraftError::WallRepeated { wall: w }) if w == wall
    ));
    assert!(matches!(
        draft(&[FaceKey::default()]),
        Err(DraftError::WallStale { .. })
    ));
}

// ---- A boundary that would cross itself. ----

/// `a` and `b` as one body, where they stand apart.
fn with(a: &Body<f64>, b: &Body<f64>) -> Done<f64> {
    at_rest(crate::shell8_common::beside(a, b, 0.0))
}

/// A box.
fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    slab(&[&rect(x, y)], z)
}

/// `a` joined to `b`.
fn joined(a: Body<f64>, b: Body<f64>) -> Body<f64> {
    let out = topo::union(&at_rest(a), &at_rest(b), tol()).expect("the fixture's union succeeds");
    let body: &Body<f64> = &out.body().expect("a union holds material").body;
    body.clone()
}

/// The profile in `x` and `z`, extruded over `y`.
fn on_its_side<T: Lane>(profile: &[(f64, f64)], y: (f64, f64)) -> Body<T> {
    let origin = Point3::new(0.0, y.1, 0.0).map(T::from_f64);
    let sketch = sketch_from_axes(origin, Vec3::unit_x(), Vec3::unit_z(), tol());
    extruded(sketch, vec![ring(profile)], T::from_f64(y.1 - y.0), tol())
}

/// **A wall that passes the plane of the wall above it** turns their edge
/// from convex to concave. It drafts where the neutral plane is level with
/// that edge, and refuses where the plane is tilted along it, though the
/// body would be sound
/// (`work/newverbs/a-draft-that-turns-a-convex-edge-concave-refuses.md`).
#[test]
fn a_wall_that_passes_its_neighbours_plane_drafts_from_a_level_plane_alone() {
    let (lean, turn) = (TWO.tan(), (3.0 * DEG).tan());
    let outline = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 1.0),
        (4.0 - lean, 2.0),
        (0.0, 2.0),
    ];
    let operand = at_rest::<f64>(on_its_side(&outline, (0.0, 3.0)));
    let lower = facing(&operand, [1.0, 0.0, 0.0], [4.0, 1.5, 0.5]);
    let tilted = |by: f64| Draft {
        neutral: NeutralPlane {
            origin: Point3::new(4.0, 1.5, 1.0),
            normal: UnitVec3::new(
                Vec3::new(0.0, -by, 1.0),
                geom_core::test_support::StandIn::Reading,
                geom_core::Band::linear(tol()).unwrap(),
            )
            .unwrap(),
        },
        ..from_level(0.0, 3.0 * DEG)
    };
    let out = draft_faces(&operand, &[lower], tilted(0.0), tol()).unwrap();
    volume_is::<f64>(&out.body, 3.0 * (8.0 - lean / 2.0 + turn / 2.0));
    for by in [1e-3, 0.02, 0.1] {
        let got = draft_faces(&operand, &[lower], tilted(by), tol());
        assert!(
            matches!(got, Err(DraftError::SweptPast { wall, .. }) if wall == lower),
            "{by}: {got:?}"
        );
    }
}

/// A square turned 45° about `(3.5, 1.5)`, with a corner 0.05 beyond the
/// block's `x = 4` wall.
const TURNED: [(f64, f64); 4] = [(4.05, 1.5), (3.5, 2.05), (2.95, 1.5), (3.5, 0.95)];

/// **A wall that passes a post's corner edge refuses**, though no edge
/// loses its length and the wall meets the post where the two are joined:
/// the wall's own boundary would cross itself. The same of a bay with
/// that corner, whose mouth in the wall would close.
#[test]
fn a_wall_that_passes_a_corner_edge_refuses() {
    let post = || slab::<f64>(&[&TURNED], (1.0, 3.0));
    for (what, body) in [
        ("post", joined(block(), post())),
        ("bay", less(block(), post())),
    ] {
        let operand = at_rest(body);
        let wall = facing(&operand, [1.0, 0.0, 0.0], [4.0, 0.5, 1.0]);
        let draft = |deg: f64| draft_faces(&operand, &[wall], from_level(0.0, deg * DEG), tol());
        draft(-1.0).unwrap_or_else(|e| panic!("{what}: the corner stands clear: {e:?}"));
        for deg in [-2.0, -2.5] {
            assert!(
                matches!(draft(deg), Err(DraftError::Interfere { wall: w, .. }) if w == wall),
                "{what} at {deg}"
            );
        }
    }
}

/// The same, as a fuzz found it: an uneven prism, a six-sided post and an
/// oblique pull.
#[test]
fn a_wall_that_passes_a_corner_edge_refuses_as_a_fuzz_found_it() {
    let prism = [
        (0.481_727_153_637_178_55, 2.001_916_612_392_159),
        (-0.893_773_674_346_262_5, 1.209_135_083_394_873_3),
        (-0.732_095_474_372_392_9, -1.708_696_982_225_589),
        (1.505_427_468_192_028_3, -1.111_222_866_787_395_8),
    ];
    let post = [
        (1.385_518_227_565_006, 0.319_337_810_828_006_6),
        (0.898_790_449_431_497_1, 0.527_583_670_920_4),
        (0.468_287_327_299_314_8, 0.582_160_973_300_692_8),
        (0.394_713_914_097_493_9, 0.073_317_258_495_574_23),
        (0.578_381_919_647_743_1, -0.262_617_243_707_820_36),
        (1.166_737_857_211_135_8, -0.143_348_405_320_555_6),
    ];
    let operand = at_rest(joined(
        slab(&[&prism], (0.0, 2.0)),
        slab(&[&post], (1.5, 2.487_912_897_534_788)),
    ));
    let (p, q) = (prism[3], prism[0]);
    let long = (q.0 - p.0).hypot(q.1 - p.1);
    let wall = facing(
        &operand,
        [(q.1 - p.1) / long, (p.0 - q.0) / long, 0.0],
        [p.0, p.1, 0.0],
    );
    let pull = Vec3::new(0.359_596_827_748_831_06, -0.017_929_628_672_338_438, 1.0);
    let draft = Draft {
        pull: UnitVec3::chord(pull).0,
        ..from_level(0.540_270_881_046_349_9, 1.393_600_086_130_217 * DEG)
    };
    assert!(matches!(
        draft_faces(&operand, &[wall], draft, tol()),
        Err(DraftError::Interfere { wall: w, .. }) if w == wall
    ));
}

/// A bar between `x = z` and `x = z + 1`, cut across the middle, which leaves
/// two solids whose leaning walls are on the same two planes.
fn cut_bar<T: Lane>() -> Body<T> {
    let bar = on_its_side(
        &[(0.0, 0.0), (1.0, 0.0), (11.0, 10.0), (10.0, 10.0)],
        (0.0, 1.0),
    );
    less(bar, slab(&[&rect((-5.0, 20.0), (-1.0, 2.0))], (2.0, 8.0)))
}

/// [`cut_bar`], and a third solid that its upper half stands inside once the
/// walls are upright.
fn cut_bar_by_a_block() -> Done<f64> {
    with(&cut_bar(), &boxed((-3.0, 4.0), (-2.0, 3.0), (7.0, 12.0)))
}

/// **A solid that moves whole into another refuses.** No vertex of the
/// block it ends in changes side of it, so its own are asked.
#[test]
fn a_solid_that_moves_whole_into_another_refuses() {
    let operand = cut_bar_by_a_block();
    let leaning: Vec<FaceKey> = operand
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            normal_of::<f64>(&operand, f).is_some_and(|n| (0.1..0.9).contains(&n[0].abs()))
        })
        .collect();
    assert_eq!(leaning.len(), 4);
    for z0 in [0.0, 1.0] {
        let Err(DraftError::Passes {
            wall: Some(wall),
            feature,
        }) = draft_faces(&operand, &leaning, from_level(z0, 0.0), tol())
        else {
            panic!("from {z0} the upper half stands in the block");
        };
        assert!(leaning.contains(&wall));
        let block = facing(&operand, [0.0, 0.0, 1.0], [0.0, 0.0, 12.0]);
        let shell = |f: FaceKey| operand.get_face(f).unwrap().shell;
        assert_eq!(shell(feature), shell(block), "the block is what it passed");
    }
}

/// The walls of `body` that lean.
fn leaning<T: Lane>(body: &Body<T>) -> Vec<FaceKey> {
    let leans =
        |&f: &FaceKey| normal_of(body, f).is_some_and(|n| n[0].abs() > 0.1 && n[2].abs() > 0.1);
    body.faces().map(|(f, _)| f).filter(leans).collect()
}

/// **A wall that may have turned over a corner leaves the refusal without a
/// name for the wall**: the bar's upper half moves into the block, its corner at
/// `x = 8` on one drafted wall. That one is named, but not where another
/// selected wall, far off, stands in the band's gap from the corner.
#[test]
fn a_wall_left_open_at_a_corner_leaves_the_pass_unnamed() {
    let gap = 5.0 * tol().eps();
    let far = boxed((8.0 + gap, 14.0), (50.0, 51.0), (0.0, 2.0));
    let operand = with(&cut_bar_by_a_block(), &far);
    let mut walls = leaning(&operand);
    let draft = |walls: &[FaceKey]| draft_faces(&operand, walls, from_level(1.0, 0.0), tol());
    let named = draft(&walls);
    assert!(
        matches!(named, Err(DraftError::Passes { wall: Some(w), .. }) if walls.contains(&w)),
        "{:?}",
        named.err()
    );
    walls.push(facing(&operand, [-1.0, 0.0, 0.0], [8.0 + gap, 50.5, 1.0]));
    let Err(DraftError::Passes {
        wall: None,
        feature,
    }) = draft(&walls)
    else {
        panic!("the far wall may have turned over the corner");
    };
    let block = facing(&operand, [0.0, 0.0, 1.0], [0.0, 0.0, 12.0]);
    let shell = |f: FaceKey| operand.get_face(f).unwrap().shell;
    assert_eq!(shell(feature), shell(block), "the block stood still");
}

/// [`cut_bar`] beside a block whose wall `x = 10 - z` leans away from it, and the
/// walls that lean, the block's first. From the level `z0` the bar's upper half
/// ends inside the block, and the block's wall ends at `x = 10 - z0`: whether it
/// turned over the half's corner at `x = 9` is whether `z0` is under 1.
fn a_bar_and_a_block_that_close<T: Lane>() -> (Done<T>, Vec<FaceKey>) {
    let block: Body<T> = on_its_side(
        &[(-5.0, 0.0), (10.0, 0.0), (-2.0, 12.0), (-5.0, 12.0)],
        (-2.0, 3.0),
    );
    // Under the half, only a leg of the block, beside the bar.
    let mut both = less(
        block,
        slab(&[&rect((-6.0, 20.0), (-3.0, 1.5))], (-1.0, 7.0)),
    );
    topo::graft_disjoint_all(&mut both, &cut_bar()).expect("they stand apart");
    let operand: Done<T> = at_rest(both);
    let mut walls = leaning(&operand);
    let of_the_block =
        |f| normal_of(&operand, f).is_some_and(|n: [f64; 3]| n[0] > 0.0 && n[2] > 0.0);
    walls.sort_by_key(|&f| !of_the_block(f));
    assert_eq!((walls.len(), of_the_block(walls[1])), (5, false));
    (operand, walls)
}

/// **Two shells that both moved are named as a pair where which passed the
/// other is not known**, by their keys: where the block's wall ends in the
/// band's gap from the corner, over a box of neutral planes and at a member. The
/// box is narrower than the zero: a wider one leaves open where the corners go,
/// which refuses first. Clear of the gap on either side, a draft names its own
/// wall, and a face of the other shell.
#[test]
fn shells_that_pass_each_other_are_named_as_a_pair() {
    fn drafted<T: Lane>(z0: T) -> (Option<FaceKey>, [FaceKey; 2], bool) {
        let (operand, walls) = a_bar_and_a_block_that_close::<T>();
        let mut draft = from_level(0.0, 0.0);
        draft.neutral.origin.z = z0;
        let shell = |f: FaceKey| operand.get_face(f).unwrap().shell;
        match draft_faces(&operand, &walls, draft, tol()) {
            Err(DraftError::Passes {
                wall: Some(wall),
                feature,
            }) => {
                assert_ne!(shell(wall), shell(feature));
                (Some(wall), [wall, feature], wall == walls[0])
            }
            Err(DraftError::PassEachOther { shell: one, other }) => {
                assert!(one < other);
                assert_ne!(shell(one), shell(other));
                (None, [one, other], false)
            }
            other => panic!("the half stands in the block: {:?}", other.err()),
        }
    }
    let eps = tol().eps();
    let near = 1.0 + 5.0 * eps;
    let over = drafted(Interval::from_bounds(near - eps / 32.0, near + eps / 32.0));
    let member = drafted(near);
    assert_eq!((over.0, member.0), (None, None));
    let h = 1e-3;
    // Under the level the block's wall turned over the corner; over it, the
    // bar's own wall did.
    let [under, past] = [1.0 - h, 1.0 + h].map(drafted::<f64>);
    assert!(under.0.is_some() && under.2, "{under:?}");
    assert!(past.0.is_some() && !past.2, "{past:?}");
}

/// **A pocket that grows over another whole refuses**: neither rim
/// crosses the other, and both are still inside the top.
#[test]
fn a_pocket_that_grows_over_another_refuses() {
    let operand = at_rest(less(
        less(block(), boxed((1.0, 1.5), (1.0, 2.0), (0.5, 3.0))),
        boxed((1.7, 1.8), (1.2, 1.8), (1.5, 3.0)),
    ));
    let wall = facing(&operand, [-1.0, 0.0, 0.0], [1.5, 1.1, 1.0]);
    assert!(matches!(
        draft_faces(&operand, &[wall], from_level(0.5, 30.0 * DEG), tol()),
        Err(DraftError::Passes { wall: Some(w), .. }) if w == wall
    ));
}

/// **A wall that comes flush with another solid's leaning face refuses**:
/// the two faces are on one plane, and the faces beside the other's read
/// the overlap.
#[test]
fn a_wall_that_comes_flush_with_another_solid_refuses() {
    let k = (5.0 * DEG).tan();
    let leaning = [
        (4.0 + 0.5 * k, 0.5),
        (6.0, 0.5),
        (6.0, 1.5),
        (4.0 + 1.5 * k, 1.5),
    ];
    let operand = with(&block(), &on_its_side(&leaning, (1.0, 2.0)));
    let wall = facing(&operand, [1.0, 0.0, 0.0], [4.0, 0.5, 1.0]);
    draft_faces(&operand, &[wall], from_level(0.0, -4.0 * DEG), tol()).unwrap();
    assert!(matches!(
        draft_faces(&operand, &[wall], from_level(0.0, -5.0 * DEG), tol()),
        Err(DraftError::Interfere { wall: w, .. }) if w == wall
    ));
}

/// **A refusal names the wall that passed the feature**, and not another
/// drafted one whose plane, run on past its face, passes it too.
#[test]
fn a_passed_feature_names_the_wall_that_passed_it() {
    let outline = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ];
    let operand = with(
        &slab(&[&outline], (0.0, 2.0)),
        &boxed((-0.2, -0.1), (1.1, 1.2), (1.4, 1.8)),
    );
    let step = facing(&operand, [0.0, 1.0, 0.0], [2.0, 1.0, 1.0]);
    let side = facing(&operand, [-1.0, 0.0, 0.0], [0.0, 0.5, 1.0]);
    let draft =
        |walls: &[FaceKey]| draft_faces(&operand, walls, from_level(0.0, -(0.5_f64.atan())), tol());
    draft(&[step]).unwrap_or_else(|e| panic!("the step passes nothing: {e:?}"));
    for walls in [[step, side], [side, step]] {
        assert!(matches!(
            draft(&walls),
            Err(DraftError::Passes { wall: Some(w), .. }) if w == side
        ));
    }
}

/// **The neutral plane's normal may point either way.**
#[test]
fn a_neutral_normal_against_the_pull_drafts_the_same() {
    let operand = at_rest(block::<f64>());
    let mut down = from_level(0.5, TWO);
    down.neutral.normal = -down.neutral.normal;
    let out = draft_faces(&operand, &upright(&operand), down, tol()).unwrap();
    volume_is::<f64>(&out.body, block_volume(0.5, TWO));
}

/// **An edge may turn past a right angle and still run forward**: a wall
/// that leans out 60° over its foot, drafted to lean in 60°.
#[test]
fn an_edge_that_turns_past_a_right_angle_is_served() {
    let k = (60.0 * DEG).tan();
    let operand = at_rest::<f64>(on_its_side(
        &[(0.0, 0.0), (9.0, 0.0), (9.0 + k, 1.0), (0.0, 1.0)],
        (0.0, 1.0),
    ));
    let s = 60.0 * DEG;
    let wall = facing(&operand, [s.cos(), 0.0, -s.sin()], [9.0, 0.0, 0.0]);
    let out = draft_faces(&operand, &[wall], from_level(0.0, s), tol()).unwrap();
    volume_is::<f64>(&out.body, 9.0 - 0.5 * k);
}

/// **A level edge that the neutral plane is tilted from by a hair keeps
/// its length**, whether the hair is under the band, in it or over it.
#[test]
fn a_neutral_plane_a_hair_off_level_drafts() {
    let operand = at_rest(block::<f64>());
    for hairs in [0.01, 0.25, 0.5, 1.0, 2.0, 10.0] {
        let mut draft = from_level(1.0, TWO);
        draft.neutral.normal = UnitVec3::chord(Vec3::new(hairs * tol().eps(), 0.0, 1.0)).0;
        let out = draft_faces(&operand, &upright(&operand), draft, tol())
            .unwrap_or_else(|e| panic!("{hairs}: {e:?}"));
        let off = topo::mass_properties(
            &out.body,
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap()
        .enclosure
        .volume
            - block_volume(1.0, TWO);
        assert!(off.abs() < 1e3 * tol().eps(), "{hairs}: {off}");
    }
}

/// **How long a wall is along its pivot line is no part of its reach**: a
/// low wall that faces all but along the pull is not one to draft, at any
/// length.
#[test]
fn a_long_low_wall_reaches_no_further_than_a_short_one() {
    for length in [0.02, 1.0, 100.0] {
        let operand = at_rest(boxed((0.0, length), (0.0, 0.2), (0.0, 2.0)));
        let top = facing(&operand, [0.0, 0.0, 1.0], [0.0, 0.0, 2.0]);
        let lean = tol().eps();
        let draft = Draft {
            pull: UnitVec3::chord(Vec3::new(0.0, lean, 1.0)).0,
            neutral: NeutralPlane {
                origin: Point3::new(0.0, 0.1, 0.0),
                normal: UnitVec3::exact_y(),
            },
            angle: Angle::radians(89.0 * DEG),
        };
        assert!(matches!(
            draft_faces(&operand, &[top], draft, tol()),
            Err(DraftError::FacesPull { wall }) if wall == top
        ));
    }
}

/// **A wall that would turn through the neutral plane refuses**: from a
/// pull 30° off upright, 70° the other way is 100° round.
#[test]
fn a_wall_that_would_turn_through_the_neutral_plane_refuses() {
    let operand = at_rest(block::<f64>());
    let wall = facing(&operand, [1.0, 0.0, 0.0], [4.0, 1.0, 1.0]);
    let (sin, cos) = (30.0 * DEG).sin_cos();
    let draft = Draft {
        pull: UnitVec3::chord(Vec3::new(sin, 0.0, cos)).0,
        ..from_level(1.0, -70.0 * DEG)
    };
    assert!(matches!(
        draft_faces(&operand, &[wall], draft, tol()),
        Err(DraftError::MeetsNeutral { wall: w }) if w == wall
    ));
}

/// **One face of a wall alone refuses where another meets it at a
/// corner**: a groove that runs out at the wall's far edge leaves the wall
/// in two faces that share the corner there.
#[test]
fn a_wall_selected_in_part_refuses() {
    // The groove's root runs from (4, 3, 1) down into the block, 0.2 in at
    // y = 0.
    let root = Vec3::new(-0.2, -3.0, 0.0);
    let along = root * (1.0 / root.norm());
    let out = Vec3::unit_z().cross(along);
    let out = if out.x > 0.0 { out } else { -out };
    let (u, v) = (out, along.cross(out));
    let sketch = sketch_from_axes(Point3::new(4.0, 3.0, 1.0) - along * 2.0, u, v, tol());
    let tool = extruded(
        sketch,
        vec![ring(&[(0.0, 0.0), (1.0, -1.0), (1.0, 1.0)])],
        8.0,
        tol(),
    );
    let operand = at_rest(less(block(), tool));
    let halves: Vec<FaceKey> = operand
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| normal_of::<f64>(&operand, f).is_some_and(|n| n[0] > 0.999))
        .collect();
    assert_eq!(halves.len(), 2);
    for (one, rest) in [(halves[0], halves[1]), (halves[1], halves[0])] {
        assert!(matches!(
            draft_faces(&operand, &[one], from_level(1.0, TWO), tol()),
            Err(DraftError::WallInPart { wall, left_out }) if (wall, left_out) == (one, rest)
        ));
    }
}

/// Every refusal a user meets says what to do.
#[test]
fn a_refusal_names_its_wall_and_its_recourse() {
    let operand = at_rest(block::<f64>());
    let wall = facing(&operand, [1.0, 0.0, 0.0], [4.0, 1.0, 1.0]);
    let refused = draft_faces(&operand, &[wall], from_level(5.0, TWO), tol()).unwrap_err();
    let said = refused.render(geom_brep::recourse::Reading::Build);
    assert_eq!(
        said,
        format!(
            "the neutral plane does not cross face {wall}: it passes 3 m from it. Recourse: move \
             the neutral plane so that it crosses the wall"
        )
    );
}
