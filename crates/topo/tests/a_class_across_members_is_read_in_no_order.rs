//! **A class glued across a fold's members is decided once, before any
//! fold step** (DESIGN `[operations.operators]`, `[verdicts.closeness]`;
//! this crate's README `[topo.one-record.nary]`).
//!
//! Three or four slabs side by side, their tops each within ε of the
//! next. Each scene is folded in every member order: the class of the
//! tops glues where some member's top plane holds every top cell within
//! ε, whichever order lists it, so every order builds or every order
//! refuses, and every order that builds leaves one top. Member order
//! chooses only which of the holding descriptions is kept.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops, prism_z};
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

/// A scene: its members, the axis its tops face along, and whether a
/// fold of it builds.
struct Scene {
    name: &'static str,
    blocks: Vec<AtRestBody<f64>>,
    up: [f64; 3],
    builds: bool,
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
        },
        Scene {
            name: "fall along x, s = -0.48ε",
            blocks: fall(-0.48 * eps),
            up: z,
            builds: true,
        },
        Scene {
            name: "lever, length 1",
            blocks: lever(1.0, -0.4 * eps),
            up: y,
            builds: true,
        },
        Scene {
            name: "lever, length 3",
            blocks: lever(3.0, -0.4 * eps),
            up: y,
            builds: true,
        },
        Scene {
            name: "lever, length 30",
            blocks: lever(30.0, -0.4 * eps),
            up: y,
            builds: true,
        },
        Scene {
            name: "lever, length 100",
            blocks: lever(100.0, -0.4 * eps),
            up: y,
            builds: true,
        },
        Scene {
            name: "four stairs, 0.9ε each",
            blocks: stairs(0.9 * eps),
            up: y,
            builds: false,
        },
    ]
}

/// A fold's end: (faces across the tops' normal, faces), or its refusal.
type End = Result<[usize; 2], String>;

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
            Ok([faces_across(&result.body, up), result.body.faces().count()])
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
    Ok([faces_across(&acc, up), acc.faces().count()])
}

/// **Every member order of each scene builds, or every one refuses.**
/// Each scene that builds leaves one top in every order, with as many
/// faces; the four stairs refuse in every order, typed: no member's top
/// plane holds every top cell. Red where a class is read step by step
/// (the lever of length 3, 30 or 100 then refuses where the middle
/// slab's plane holds every top), or a step reads its accumulation's
/// record in place of the members' (the orders then part).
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
                Ok([tops, faces]) => {
                    assert!(
                        scene.builds,
                        "{}: {order:?} builds, {faces} faces",
                        scene.name
                    );
                    assert_eq!(*tops, 2, "{}: {order:?} leaves one top", scene.name);
                    assert_eq!(
                        Ok([*tops, *faces]),
                        ends[0].1,
                        "{}: {order:?} builds as the first order does",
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
