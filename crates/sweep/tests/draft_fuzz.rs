//! **Random drafts of random flat-faced parts, against an oracle that
//! shares nothing with the door** (`docs/DRAFT-DESIGN.md`).
//!
//! A part is a prism with pockets, slots, posts and loose neighbours. The
//! oracle turns each wall's plane itself, solves each corner from the
//! planes at it, and asks four questions of the polygons that come out:
//! whether two sides of one face cross, whether a hole is outside its
//! face, whether a side runs through a face it is not on, and whether any
//! point near them is wound other than none or once. A body the draft
//! serves has the oracle's corners and none of the four.
//!
//! A refusal is not judged: the oracle samples, so it cannot say that a
//! draft it finds nothing wrong with was one to serve.
//!
//! **It seldom reaches a hole's or a nested shell's own readings**: a
//! draft that compares no two loops of a face, or asks two shells one way
//! only, passes it. The named rows of `draft_plane_walls.rs` hold those.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Angle, Band, Point3, UnitVec3, Vec3};
use sweep::test_support::finished;
use test_utils::fuzz::{Rng, effort, replay, scaled, start};
use topo::{Body, Draft, FaceKey, NeutralPlane, VertexKey, draft_faces};

use crate::flat_parts::{Flat, Polyhedron, part, rect, slab, tol};

test_utils::gated_to![
    "crates/topo/src/draft.rs",
    "crates/topo/src/shell.rs",
    "crates/topo/src/validate.rs",
    "crates/topo/src/offset_together.rs",
    "crates/topo/src/solid_contain.rs",
    "crates/topo/src/edges_apart.rs",
    "crates/sweep/tests/flat_parts/",
];

/// `before` with `walls` drafted, solved from the planes alone.
fn drafted(before: &Polyhedron, walls: &[FaceKey], draft: &Draft<f64>) -> Polyhedron {
    let (pull, up) = (draft.pull.get(), draft.neutral.normal.get());
    let mut out = before.clone();
    for face in out.faces.iter_mut().filter(|f| walls.contains(&f.key)) {
        let n = face.normal;
        let line = n.cross(up);
        let line = line * (1.0 / line.norm());
        let climb = up - n * n.dot(up);
        let pivot =
            face.through + climb * ((draft.neutral.origin - face.through).dot(up) / climb.dot(up));
        // Turned by φ the normal is n·cos φ + g·sin φ, and its part
        // along the pull is r·cos(φ − base).
        let g = line.cross(n);
        let (c, s) = (n.dot(pull), g.dot(pull));
        let base = s.atan2(c);
        let off = (draft.angle.get().sin() / c.hypot(s)).acos();
        let wrap = |x: f64| x.sin().atan2(x.cos());
        let (one, two) = (wrap(base + off), wrap(base - off));
        let phi = if one.abs() < two.abs() { one } else { two };
        face.normal = n * phi.cos() + g * phi.sin();
        face.through = pivot;
    }
    out.solve_corners(&|f| walls.contains(&f));
    out
}

/// A draft, and some of the walls its neutral plane crosses.
fn asked(rng: &mut Rng, part: &Polyhedron) -> (Vec<FaceKey>, Draft<f64>) {
    let unit = |v: Vec3<f64>| {
        UnitVec3::new(
            v,
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol()).unwrap(),
        )
        .unwrap()
    };
    let mut tilted = || {
        if rng.below(2) == 0 {
            UnitVec3::exact_z()
        } else {
            unit(Vec3::new(rng.range(-0.4, 0.4), rng.range(-0.4, 0.4), 1.0))
        }
    };
    let (pull, normal) = (tilted(), tilted());
    let neutral = NeutralPlane {
        origin: Point3::new(0.0, 0.0, rng.range(0.0, 2.0)),
        normal,
    };
    let steepest = [3.0, 15.0, 45.0, 85.0][rng.below(4)];
    let angle = rng.range(-steepest, steepest).to_radians();
    let crossed = |face: &&Flat| {
        let heights = || {
            let of = |v: &VertexKey| (part.at[v] - neutral.origin).dot(normal.get());
            face.loops.iter().flatten().map(of)
        };
        face.normal.z.abs() < 0.95 && heights().any(|h| h > 1e-3) && heights().any(|h| h < -1e-3)
    };
    let mut walls: Vec<FaceKey> = part.faces.iter().filter(crossed).map(|f| f.key).collect();
    match rng.below(3) {
        0 => {}
        1 if !walls.is_empty() => walls = vec![walls[rng.below(walls.len())]],
        _ => walls.retain(|_| rng.below(2) == 0),
    }
    let draft = Draft {
        pull,
        neutral,
        angle: Angle::radians(angle),
    };
    (walls, draft)
}

/// **No draft that is served is wrong.** Draws until the sweep's count of
/// drafts has been served, so a run that served none fails.
#[test]
fn a_served_draft_is_the_oracles() {
    let mut rng = start("draft_fuzz");
    let wanted = scaled(12);
    let (mut served, mut parts) = (0, 0);
    while served < wanted {
        parts += 1;
        assert!(
            parts <= 40 * wanted,
            "{served} drafts served of {parts} parts; {}",
            replay()
        );
        let Some(operand) = part(&mut rng) else {
            continue;
        };
        let before = Polyhedron::of(&operand);
        if let Some(fault) = before.wrong(&mut rng, 200) {
            panic!("part {parts} before any draft: {fault}; {}", replay());
        }
        for turn in 0..4 {
            let (walls, draft) = asked(&mut rng, &before);
            if walls.is_empty() {
                continue;
            }
            let Ok(out) = draft_faces(&operand, &walls, draft, tol()) else {
                continue;
            };
            served += 1;
            let what = || format!("part {parts}, draft {turn} of {walls:?} by {draft:?}");
            let after = Polyhedron::of(&out.body);
            let want = drafted(&before, &walls, &draft);
            for (v, at) in &after.at {
                let off = (*at - want.at[v]).norm();
                assert!(
                    off < 1e-6,
                    "{}: {v} is {off} from the oracle's; {}",
                    what(),
                    replay()
                );
            }
            if let Some(fault) = after.wrong(&mut rng, 1500) {
                panic!("{}: {fault}; {}", what(), replay());
            }
        }
    }
    println!(
        "[fuzz] draft_fuzz: {served} served of {parts} parts at effort {}",
        effort()
    );
}

/// The oracle finds each of the faults it looks for, in bodies drafted by
/// it past what the door serves.
#[test]
fn the_oracle_finds_a_wrong_body() {
    let mut rng = Rng::from_seed(1);
    let level = |angle: f64| Draft {
        pull: UnitVec3::exact_z(),
        neutral: NeutralPlane {
            origin: Point3::origin(),
            normal: UnitVec3::exact_z(),
        },
        angle: Angle::radians(angle),
    };
    let block = || slab(&rect((0.0, 4.0), (0.0, 3.0)), (0.0, 2.0));
    let join = |a: Body<f64>, b: Body<f64>| {
        let (a, b) = (
            finished("the block", a, tol()),
            finished("the post", b, tol()),
        );
        let out = topo::union(&a, &b, tol()).unwrap();
        let body: &Body<f64> = &out.body().unwrap().body;
        body.clone()
    };
    let right = |body: &Polyhedron| {
        let wall = body
            .faces
            .iter()
            .find(|f| f.normal.x > 0.99 && (f.through.x - 4.0).abs() < 1e-9);
        vec![wall.unwrap().key]
    };
    // A post whose corner edge stands 0.05 out of the wall.
    let post = [(4.05, 1.5), (3.5, 2.05), (2.95, 1.5), (3.5, 0.95)];
    let post = Polyhedron::of(&join(block(), slab(&post, (1.0, 3.0))));
    let crossed = drafted(&post, &right(&post), &level(-0.035));
    assert!(crossed.sides_cross());
    assert_eq!(
        drafted(&post, &right(&post), &level(-0.017)).wrong(&mut rng, 1500),
        None
    );
    // A pocket [3.8, 3.9] at the top, which the wall passes whole.
    let cut = topo::subtract(
        &finished("the block", block(), tol()),
        &finished(
            "the pocket",
            slab(&rect((3.8, 3.9), (1.0, 2.0)), (1.9, 3.0)),
            tol(),
        ),
        tol(),
    )
    .unwrap();
    let cut: &Body<f64> = &cut.body().unwrap().body;
    let cut = Polyhedron::of(cut);
    let passed = drafted(&cut, &right(&cut), &level(0.2));
    assert!(passed.a_hole_is_outside() && !passed.sides_cross());
    // A block 0.1 off the wall, and one that the wall takes in whole.
    let near = Polyhedron::of(&join(
        block(),
        slab(&rect((4.1, 5.0), (1.0, 2.0)), (0.0, 2.0)),
    ));
    assert!(drafted(&near, &right(&near), &level(-0.1)).a_side_runs_through());
    let small = Polyhedron::of(&join(
        block(),
        slab(&rect((4.1, 4.2), (1.0, 2.0)), (1.4, 1.8)),
    ));
    let taken_in = drafted(&small, &right(&small), &level(-(0.5_f64.atan())));
    assert!(!taken_in.sides_cross() && !taken_in.a_side_runs_through());
    let fault = taken_in.wrong(&mut rng, 1500).expect("a block in a block");
    assert!(fault.contains("winds 2 times"), "{fault}");
}
