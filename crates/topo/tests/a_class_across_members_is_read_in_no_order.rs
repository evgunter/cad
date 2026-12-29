//! **A class glued across a fold's members is decided once, before any
//! fold step** (DESIGN `[operations.operators]`, `[verdicts.closeness]`;
//! this crate's README `[topo.one-record.nary]`).
//!
//! Three or four slabs side by side, their tops each within ε of the
//! next. Each scene is folded in every member order: the class of the
//! tops glues where some member's top plane holds every top cell within
//! ε, whichever order lists it, so every order builds or every order
//! refuses, and every order that builds leaves one top. Member order
//! chooses only which of the holding descriptions is kept: the first
//! listed that holds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol};
use topo::test_support::{
    FaceGeometry, brick, describe_as_intersections, finished, prism_ops, prism_z,
};
use topo::{AtRestBody, Body, NaryEnd, NaryRefusal};

fn tol() -> Tol {
    Tol::witness()
}

/// How many faces of `body` lie on a plane square to `up`.
fn faces_across(body: &Body<f64>, up: [f64; 3]) -> usize {
    body.faces()
        .filter(|(_, face)| match body.get_surface(face.surface) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let n = frame.axis();
                (n.x * up[0] + n.y * up[1] + n.z * up[2]).abs() > 0.9
            }
            _ => false,
        })
        .count()
}

/// The outward normals of `body`'s planar faces that face along `up`.
fn up_normals(body: &Body<f64>, up: [f64; 3]) -> Vec<[f64; 3]> {
    body.faces()
        .filter_map(|(_, face)| match body.get_surface(face.surface) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let n = frame.axis();
                let n = if face.sense.same_sense() {
                    [n.x, n.y, n.z]
                } else {
                    [-n.x, -n.y, -n.z]
                };
                (n[0] * up[0] + n[1] * up[1] + n[2] * up[2] > 0.9).then_some(n)
            }
            _ => None,
        })
        .collect()
}

/// How far apart two normals stand.
fn apart(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f64::max)
}

/// Every order of `n` members.
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for rest in orders(n - 1) {
        for at in 0..=rest.len() {
            let mut order = rest.clone();
            order.insert(at, n - 1);
            out.push(order);
        }
    }
    out
}

/// A scene: its members, the axis its tops face along, whether a fold of
/// it builds, and the members whose top description does not hold every
/// top cell of the others (worked out by hand beside each scene).
struct Scene {
    name: &'static str,
    blocks: Vec<AtRestBody<f64>>,
    up: [f64; 3],
    builds: bool,
    unheld: &'static [usize],
}

/// The tilt across y: a long block, a unit block, and a unit block whose
/// top tilts `s` per unit across the blocks' depth.
fn tilt(s: f64) -> Vec<AtRestBody<f64>> {
    let tol = tol();
    let block = |x0: f64, x1: f64, fall: f64| {
        let profile = [(x0, 0.0), (x1, 0.0), (x1, 1.0), (x0, 1.0)];
        let mut body = Body::<f64>::new();
        prism_ops(
            &mut body,
            &profile,
            (-1.0, 0.0),
            |u, v, w| Point3::new(u, -w, if v > 0.5 { v + fall * w } else { v }),
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        finished("a block", body, tol)
    };
    vec![
        block(-10.0, 1.0, 0.0),
        block(1.0, 2.0, 0.0),
        block(2.0, 3.0, s),
    ]
}

/// A slab over `[x0, x1]` under the top `z`.
fn slab(x0: f64, x1: f64, z: impl Fn(f64) -> f64) -> AtRestBody<f64> {
    let profile = [(x0, 0.0), (x1, 0.0), (x1, z(x1)), (x0, z(x0))];
    finished(
        "a slab",
        prism_z::<f64>(&profile, 0.0, 1.0, tol()).body,
        tol(),
    )
}

/// The lever: A flat over `[0, 1]`, B falling `s` per unit from A's edge
/// over `[1, 2]`, and C continuing B's plane for `len`, so C's far top
/// corner stands `s·(1 + len)` off A's plane while B's plane holds A's
/// far corner within `s`.
fn lever(len: f64, s: f64) -> Vec<AtRestBody<f64>> {
    let z = move |x: f64| if x <= 1.0 { 1.0 } else { 1.0 - s * (x - 1.0) };
    vec![
        slab(0.0, 1.0, z),
        slab(1.0, 2.0, z),
        slab(2.0, 2.0 + len, z),
    ]
}

/// The fall: A flat, B and C falling `s` per unit from A's edge.
fn fall(s: f64) -> Vec<AtRestBody<f64>> {
    let falling = move |x: f64| 1.0 + s * (x - 1.0);
    vec![
        slab(0.0, 1.0, |_| 1.0),
        slab(1.0, 2.0, falling),
        slab(2.0, 3.0, falling),
    ]
}

/// A staircase of four level slabs, each `step` above the last: each
/// neighbour within ε, while every top plane misses the slab two steps
/// along or more by `2·step` or more.
fn stairs(step: f64) -> Vec<AtRestBody<f64>> {
    (0..4)
        .map(|i| {
            let top = 1.0 + step * f64::from(i);
            slab(f64::from(i), f64::from(i + 1), move |_| top)
        })
        .collect()
}

fn scenes() -> Vec<Scene> {
    let eps = tol().eps();
    let z = [0.0, 0.0, 1.0];
    let y = [0.0, 1.0, 0.0];
    vec![
        Scene {
            name: "tilt across y, s = 0.4ε",
            blocks: tilt(0.4 * eps),
            up: z,
            builds: true,
            // Every corner stands within 0.4ε of every top plane.
            unheld: &[],
        },
        Scene {
            name: "fall along x, s = -0.48ε",
            blocks: fall(-0.48 * eps),
            up: z,
            builds: true,
            // The flat top misses C's far corner by 0.96ε; the fall
            // misses A's near corner by 0.48ε.
            unheld: &[],
        },
        Scene {
            name: "lever, length 1",
            blocks: lever(1.0, -0.4 * eps),
            up: y,
            builds: true,
            // A's plane misses C's far corner by 0.8ε.
            unheld: &[],
        },
        Scene {
            name: "lever, length 3",
            blocks: lever(3.0, -0.4 * eps),
            up: y,
            builds: true,
            // A's plane misses C's far corner by 0.4ε·(1 + length).
            unheld: &[0],
        },
        Scene {
            name: "lever, length 30",
            blocks: lever(30.0, -0.4 * eps),
            up: y,
            builds: true,
            // A's plane misses C's far corner by 0.4ε·(1 + length).
            unheld: &[0],
        },
        Scene {
            name: "lever, length 100",
            blocks: lever(100.0, -0.4 * eps),
            up: y,
            builds: true,
            // A's plane misses C's far corner by 0.4ε·(1 + length).
            unheld: &[0],
        },
        Scene {
            name: "four stairs, 0.9ε each",
            blocks: stairs(0.9 * eps),
            up: y,
            builds: false,
            unheld: &[0, 1, 2, 3],
        },
    ]
}

/// A fold's end: (faces across the tops' normal, faces) and the outward
/// normals of its faces facing along the tops' normal, or its refusal.
type End = Result<([usize; 2], Vec<[f64; 3]>), String>;

/// The n-ary union of `blocks` in `order`: its faces square to `up` and
/// its faces in all, or its refusal.
fn nary(blocks: &[AtRestBody<f64>], order: &[usize], up: [f64; 3]) -> End {
    let members: Vec<topo::NaryMember<'_, f64>> = order
        .iter()
        .zip(0..)
        .map(|(&i, rank)| topo::NaryMember {
            body: &blocks[i],
            rank,
        })
        .collect();
    let run = topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol(),
    );
    match (&run.end, run.result()) {
        (NaryEnd::Built, Some(result)) => {
            topo::validate_geometric(&result.body, tol())
                .map_err(|e| format!("built and fails tier 3: {e:?}"))?;
            Ok((
                [faces_across(&result.body, up), result.body.faces().count()],
                up_normals(&result.body, up),
            ))
        }
        (end, _) => Err(format!("{end:?}")),
    }
}

/// The binary chain `((m0 ∪ m1) ∪ m2) ∪ …` of `blocks` in `order`, as
/// [`nary`] reports.
fn chain(blocks: &[AtRestBody<f64>], order: &[usize], up: [f64; 3]) -> End {
    let mut acc = blocks[order[0]].clone();
    for &i in &order[1..] {
        acc = match topo::union(&acc, &blocks[i], tol()) {
            Ok(topo::BooleanResult::Body(b)) => b.body,
            Ok(other) => return Err(format!("{other:?}")),
            Err(e) => return Err(format!("refused at member {i}: {e}")),
        };
    }
    Ok((
        [faces_across(&acc, up), acc.faces().count()],
        up_normals(&acc, up),
    ))
}

/// **Every member order of each scene builds, or every one refuses.**
/// Each scene that builds leaves one top in every order, with as many
/// faces, on the description of the first member in that order whose top
/// plane holds every top cell, to the bit; the four stairs refuse in
/// every order, typed: no member's top plane holds every top cell. Red
/// where a class is read step by step (the lever of length 3, 30 or 100
/// then refuses where the middle slab's plane holds every top), where a
/// step reads its accumulation's record in place of the members' (the
/// orders then part), or where another holding description than the
/// first listed is kept (the lever of length 1 in list order then wears
/// C's plane).
#[test]
fn every_member_order_of_each_scene_builds_or_refuses_alike() {
    for scene in scenes() {
        let ends: Vec<(Vec<usize>, End)> = orders(scene.blocks.len())
            .into_iter()
            .map(|order| {
                let end = nary(&scene.blocks, &order, scene.up);
                (order, end)
            })
            .collect();
        for (order, end) in &ends {
            match end {
                Ok(([tops, faces], normals)) => {
                    assert!(
                        scene.builds,
                        "{}: {order:?} builds, {faces} faces",
                        scene.name
                    );
                    assert_eq!(*tops, 2, "{}: {order:?} leaves one top", scene.name);
                    assert_eq!(
                        Some([*tops, *faces]),
                        ends[0].1.as_ref().ok().map(|e| e.0),
                        "{}: {order:?} builds as the first order does",
                        scene.name
                    );
                    let first = order
                        .iter()
                        .copied()
                        .find(|m| !scene.unheld.contains(m))
                        .expect("a scene that builds has a member that holds");
                    let want = up_normals(&scene.blocks[first], scene.up);
                    let [top] = normals[..] else {
                        panic!("{}: {order:?} has one top: {normals:?}", scene.name);
                    };
                    assert!(
                        apart(top, want[0]) == 0.0,
                        "{}: {order:?} wears member {first}'s top plane, the first listed that \
                         holds: {top:?} against {want:?}",
                        scene.name
                    );
                }
                Err(e) => {
                    assert!(!scene.builds, "{}: {order:?} refuses: {e}", scene.name);
                    assert!(
                        e.contains("Class") && e.contains("ClassUnheld"),
                        "{}: {order:?} refuses at the class read across members: {e}",
                        scene.name
                    );
                }
            }
        }
    }
}

/// **A member whose top record is also worn outside the class builds in
/// every order** (DESIGN `[operations.operators]`: the first listed
/// description that holds is kept). The lever of length 3, its first
/// member a U: a slab over `[-3, 1]` with a notch cut out of its top
/// over `[-2, 0]`, so its top is two faces on one record, the right
/// prong in the class and the left one outside it. The U's plane misses
/// C's far corner by 1.6ε; B's and C's hold every top cell. Every order
/// builds, tier-3 valid, with the class on the plane of whichever of B
/// and C it lists first, to the bit; the left prong keeps the U's own
/// level record, and the notch floor its own. Red where a record worn
/// outside the class is kept, or refuses, before a later one that holds.
#[test]
fn a_member_whose_top_is_worn_outside_the_class_builds_in_every_order() {
    let eps = tol().eps();
    let s = -0.4 * eps;
    let z = move |x: f64| if x <= 1.0 { 1.0 } else { 1.0 - s * (x - 1.0) };
    let up = [0.0, 1.0, 0.0];
    let u = {
        let notch = finished(
            "the notch",
            brick::<f64>((-2.0, 0.0), (0.5, 2.0), (-1.0, 2.0), tol()),
            tol(),
        );
        match topo::subtract(&slab(-3.0, 1.0, z), &notch, tol()) {
            Ok(topo::BooleanResult::Body(b)) => b.body,
            other => panic!("the U: {other:?}"),
        }
    };
    let level = [0.0, 1.0, 0.0];
    assert_eq!(
        up_normals(&u, up)
            .iter()
            .filter(|&&n| apart(n, level) == 0.0)
            .count(),
        3,
        "the U's two prongs and its notch floor face up level"
    );
    let blocks = vec![u, slab(1.0, 2.0, z), slab(2.0, 5.0, z)];
    for order in orders(3) {
        let end = nary(&blocks, &order, up);
        let Ok((_, normals)) = &end else {
            panic!("{order:?} builds: {end:?}");
        };
        let first = order.iter().copied().find(|&m| m != 0).unwrap();
        let sloped = up_normals(&blocks[first], up)[0];
        assert_eq!(
            normals.iter().filter(|&&n| apart(n, level) == 0.0).count(),
            2,
            "{order:?}: the left prong and the notch floor keep their level records: {normals:?}"
        );
        assert_eq!(
            normals
                .iter()
                .filter(|&&n| apart(n, level) != 0.0)
                .map(|&n| apart(n, sloped))
                .collect::<Vec<_>>(),
            vec![0.0],
            "{order:?}: the class wears member {first}'s plane, the first listed that holds"
        );
    }
}

/// **A class that joins a Rest pair and a Continuation pair folds alike
/// in every order.** Slab A's top continues slab B's, `s` above it, and
/// a box sits on A's top, its bottom resting on it: one class whose
/// records face two ways (the box's bottom against the slabs' tops).
/// Every order builds, tier-3 valid, with as many faces, at `s` of 0,
/// 0.4ε and 0.8ε: the class's facing, read across both relations,
/// leaves every member valid and the orders alike.
#[test]
fn a_rest_and_a_continuation_in_one_class_fold_alike() {
    let eps = tol().eps();
    let boxed = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| {
        let profile = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
        finished(
            "a box",
            prism_z::<f64>(&profile, z.0, z.1, tol()).body,
            tol(),
        )
    };
    for k in [0.0, 0.4, 0.8] {
        let s = k * eps;
        let blocks = vec![
            slab(0.0, 1.0, |_| 1.0),
            slab(1.0, 2.0, move |_| 1.0 + s),
            boxed((0.25, 0.75), (1.0 + 0.5 * s, 2.0), (0.25, 0.75)),
        ];
        let ends: Vec<(Vec<usize>, End)> = orders(3)
            .into_iter()
            .map(|order| {
                let end = nary(&blocks, &order, [0.0, 1.0, 0.0]);
                (order, end)
            })
            .collect();
        for (order, end) in &ends {
            let Ok((counts, _)) = end else {
                panic!("{k}ε: {order:?} builds: {end:?}");
            };
            assert_eq!(
                Some(*counts),
                ends[0].1.as_ref().ok().map(|e| e.0),
                "{k}ε: {order:?} builds as the first order does"
            );
        }
    }
}

/// **The refusal of a class no member's description holds names its
/// members.** The four stairs in list order: the class of the tops
/// refuses before any fold step, naming a face of one member and a cell
/// of another, in band. Red where it refuses at a step instead.
#[test]
fn a_class_no_member_holds_refuses_before_any_step() {
    let blocks = stairs(0.9 * tol().eps());
    let members: Vec<topo::NaryMember<'_, f64>> = blocks
        .iter()
        .zip(0..)
        .map(|(body, rank)| topo::NaryMember { body, rank })
        .collect();
    let run = topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol(),
    );
    let NaryEnd::Refused(NaryRefusal::Class {
        kept,
        member,
        error,
    }) = &run.end
    else {
        panic!("the tops' class refuses: {:?}", run.end);
    };
    assert!(run.steps.is_empty(), "no step ran: {}", run.steps.len());
    assert_ne!(kept, member, "the face and the cell are two members'");
    let topo::BooleanError::ClassUnheld { refusal } = &**error else {
        panic!("the class reading refuses: {error}");
    };
    assert!(
        matches!(refusal.reading, topo::ClassReading::InBand(_)),
        "the worst cell stands in band: {error}"
    );
}

/// The member-order row's measurement: each scene in every order, n-ary
/// and as its binary chain. Reports; asserts nothing.
#[test]
#[ignore = "probe: reports the member-order measurement, run by hand"]
fn member_order_probe() {
    for scene in scenes() {
        for order in orders(scene.blocks.len()) {
            println!(
                "ORDER [{}] {order:?}: n-ary {:?}; binary chain {:?}",
                scene.name,
                nary(&scene.blocks, &order, scene.up),
                chain(&scene.blocks, &order, scene.up)
            );
        }
    }
}
