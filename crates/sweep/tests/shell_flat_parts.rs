//! **Shells of flat-faced parts, against an oracle that shares nothing
//! with the door**: no cavity crosses itself, and a refusal is right.
//!
//! The oracle ([`crate::flat_parts`]) moves each wall's plane in by the
//! thickness, solves each corner from the planes at it, and reads the
//! polygons that come out. A body the shell serves has the oracle's
//! corners and nothing wrong with it, and where the shell says that a wall
//! this thick does not fit, the oracle finds what is wrong with the cavity.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::{Angle, Point3, UnitVec3, WorkAllowance};
use test_utils::fuzz::{Rng, effort, replay, scaled, start};
use topo::draft_faces;
use topo::{Body, Draft, FaceKey, NeutralPlane, ReplaceFaceError, ShellError, Shelled};

use crate::flat_parts::{
    Done, Flat, Outline, Polyhedron, at_rest, part, rect, slab, star, tol, winding,
};

test_utils::gated_to![
    "crates/topo/src/shell.rs",
    "crates/topo/src/edges_apart.rs",
    "crates/topo/src/replace_face.rs",
    "crates/topo/src/offset_together.rs",
    "crates/topo/src/loop_crossing.rs",
    "crates/sweep/tests/flat_parts/",
];

/// `walls` of `body` leaned by `degrees` about the level `z`, widening
/// upward where it is negative.
fn leaned(
    body: &Done,
    walls: &[FaceKey],
    degrees: f64,
    z: f64,
) -> Result<Done, topo::DraftError<f64>> {
    let draft = Draft {
        pull: UnitVec3::exact_z(),
        neutral: NeutralPlane {
            origin: Point3::new(0.0, 0.0, z),
            normal: UnitVec3::exact_z(),
        },
        angle: Angle::radians(degrees.to_radians()),
    };
    draft_faces(body, walls, draft, tol()).map(|out| out.body)
}

/// A place of the opened `face` that the cavity's own face there lies over,
/// if one of many read does.
fn overlap(
    before: &Polyhedron,
    cavity: &Polyhedron,
    face: FaceKey,
    rng: &mut Rng,
) -> Option<Point3<f64>> {
    let of = |all: &Polyhedron| all.faces.iter().position(|f| f.key == face).unwrap();
    let (own, hollow) = (&before.faces[of(before)], &cavity.faces[of(cavity)]);
    let corners: Vec<Point3<f64>> = own.loops.iter().flatten().map(|v| before.at[v]).collect();
    let mut inside = 0;
    for _ in 0..4000 {
        // Between three corners, so on the face's plane.
        let mut pick = || corners[rng.below(corners.len())];
        let (a, b, c) = (pick(), pick(), pick());
        let (s, t) = (rng.range(0.0, 1.0), rng.range(0.0, 1.0));
        let at = a + (b - a) * s + (c - a) * t;
        if winding(&own.seen_from(&before.at, at)) == 0 {
            continue;
        }
        inside += 1;
        if winding(&hollow.seen_from(&cavity.at, at)) != 0 {
            return Some(at);
        }
    }
    assert!(inside > 0, "no place of {face:?} was read");
    None
}

/// A block and a post through its top, their union, and its wall at `x`.
fn posted(block: (f64, f64), post: &[(f64, f64)], z: (f64, f64)) -> Option<(Done, FaceKey)> {
    let (x, y) = block;
    let block = at_rest(slab(&rect((0.0, x), (0.0, y)), (0.0, 2.0)))?;
    let post = at_rest(slab(post, z))?;
    let out = topo::union(&block, &post, tol()).ok()?;
    let both: &Body<f64> = &out.body()?.body;
    let both = at_rest(both.clone())?;
    let wall = Polyhedron::of(&both)
        .faces
        .iter()
        .find(|f| f.normal.x > 0.99 && (f.through.x - x).abs() < 1e-9)?
        .key;
    Some((both, wall))
}

fn shelled(body: &Done, t: f64, open: &[FaceKey]) -> Result<Shelled<f64>, ShellError<f64>> {
    crate::common::shell_flat(body, t, open, tol(), WorkAllowance::ONE)
}

/// **A wall that leans past a corner edge of a post, over a part of its
/// height, refuses to shell where the moved wall's sides cross.** The
/// post's faces are oblique to the wall, so its corner edge moves in by
/// `t·√2` while the wall moves in by `t`, and near the top of the wall the
/// corner ends up behind it. A thinner wall shells, and a thicker one takes
/// the length from an edge.
#[test]
fn a_wall_that_passes_a_corner_edge_refuses() {
    // The corner edge stands 0.05 out of the wall.
    let post = [(4.05, 1.5), (3.5, 2.05), (2.95, 1.5), (3.5, 0.95)];
    let (upright, wall) = posted((4.0, 3.0), &post, (1.0, 3.0)).unwrap();
    // Each lean, the thickest wall that shells, and the first and the last
    // whose sides cross with every edge still there.
    for (lean, sound, crossing) in [
        (0.8, 0.05, [0.06, 0.08]),
        (1.0, 0.03, [0.04, 0.075]),
        (1.1, 0.02, [0.03, 0.07]),
    ] {
        let body = leaned(&upright, &[wall], -lean, 0.0).unwrap();
        let flat = Polyhedron::of(&body);
        let level = |z: f64| {
            let at = |f: &&Flat| f.normal.z.abs() > 0.99 && (f.through.z - z).abs() < 1e-9;
            flat.faces.iter().find(at).unwrap().key
        };
        for open in [vec![], vec![level(0.0)], vec![level(3.0)]] {
            let at = |t: f64| format!("lean {lean}, open {open:?}, wall {t}");
            let out = shelled(&body, sound, &open)
                .unwrap_or_else(|e| panic!("{}: {e}", at(sound)))
                .body;
            let fault = Polyhedron::of(&out).wrong(&mut Rng::from_seed(1), 1500);
            assert_eq!(fault, None, "{}", at(sound));
            for t in crossing {
                let refused = shelled(&body, t, &open).map(|_| ()).unwrap_err();
                assert!(
                    matches!(&refused, ShellError::Face { error, .. }
                        if matches!(**error, ReplaceFaceError::MovedEdgesMeet { .. })),
                    "{}: {refused:?}",
                    at(t)
                );
                assert!(refused.to_string().contains("use a thinner wall"));
            }
            let refused = shelled(&body, 0.1, &open).map(|_| ()).unwrap_err();
            assert!(
                matches!(&refused, ShellError::Face { error, .. }
                    if matches!(**error, ReplaceFaceError::MovedCornersPass { .. })),
                "{}: {refused:?}",
                at(0.1)
            );
            assert!(refused.to_string().contains("use a thinner wall"));
        }
    }
}

/// `before` with each face moved in by its `depth`, solved from the planes
/// alone, and the corner that they do not place or the side that runs back
/// where there is one.
fn inset(before: &Polyhedron, depth: &dyn Fn(FaceKey) -> f64) -> (Polyhedron, Option<String>) {
    let mut out = before.clone();
    for face in &mut out.faces {
        face.through = face.through + face.normal * -depth(face.key);
    }
    let unsolved = out.solve_corners(&|_| true);
    let fault = unsolved.map(|v| format!("the planes at {v} meet at no one point"));
    let turned = || {
        let mut sides = before.faces.iter().flat_map(Flat::sides);
        sides.find_map(|(p, q)| {
            let run = |of: &Polyhedron| of.at[&q] - of.at[&p];
            (run(before).dot(run(&out)) <= 0.0).then(|| format!("side {p} {q} turns over"))
        })
    };
    let fault = fault.or_else(turned);
    (out, fault)
}

/// How far each face moves in under a wall `t` thick, the `open` ones not
/// at all.
fn depths(open: &[FaceKey], t: f64) -> impl Fn(FaceKey) -> f64 {
    move |f| if open.contains(&f) { 0.0 } else { t }
}

/// A wall thickness at which two sides of the cavity cross while each still
/// runs as it ran, where a few draws find one.
fn crossing_wall(before: &Polyhedron, open: &[FaceKey], rng: &mut Rng) -> Option<f64> {
    (0..20).map(|_| rng.log_uniform(0.01, 0.5)).find(|&t| {
        let (cavity, fault) = inset(before, &depths(open, t));
        fault.is_none() && cavity.sides_cross()
    })
}

/// A random part with some of its walls leaned.
fn leaning(rng: &mut Rng) -> Option<Done> {
    let mut body = part(rng)?;
    for _ in 0..rng.below(3) {
        let flat = Polyhedron::of(&body);
        let walls = flat.faces.iter().filter(|f| f.normal.z.abs() < 0.95);
        let walls: Vec<FaceKey> = walls.map(|f| f.key).collect();
        let wall = walls[rng.below(walls.len())];
        let (degrees, z) = (rng.range(-10.0, 10.0), rng.range(0.0, 2.0));
        // Not every wall can lean, and one that cannot stays upright.
        body = leaned(&body, &[wall], degrees, z).unwrap_or(body);
    }
    Some(body)
}

/// A post whose corner edge stands a little out of a leaning wall of the
/// block it is on, over a part of the wall's height.
fn beside_a_corner(rng: &mut Rng) -> Option<Done> {
    let post: Outline = star(rng, (0.0, 1.5), (0.3, 1.2));
    let far = post.iter().map(|p| p.0).fold(f64::MIN, f64::max);
    let out = 4.0 + rng.range(0.01, 0.15) - far;
    let post: Outline = post.iter().map(|p| (p.0 + out, p.1)).collect();
    let z = (rng.range(0.2, 1.8), rng.range(2.2, 3.5));
    let (body, wall) = posted((4.0, 3.0), &post, z)?;
    leaned(&body, &[wall], rng.range(-3.0, 3.0), 0.0).ok()
}

/// **No shell that is served is wrong, and one that is refused has no
/// sound cavity.** Draws until the sweep's count of shells has been served.
/// Each part's first wall is one that crosses two sides of the cavity, where
/// one is found, and it draws until a count of those has been refused.
///
/// A cavity two of whose sides cross is refused by the door that moved
/// them. That the finished body is not valid ([`ShellError::NotValid`]) says
/// nothing about the wall, and is no answer there.
///
/// Two refusals are not judged, since they say another thing: that a reading
/// fell in the band, and, where a face is opened, that its rim is no shape the
/// shell builds. Nor is one for two walls that are not parallel, whose gap is
/// taken short by their tilt
/// (`work/shell/a-tilted-pairs-clearance-refusal-says-a-gap-wider-than-the-need.md`).
#[test]
fn a_shell_of_flat_faces_is_the_oracles() {
    let mut rng = start("shell_flat_parts");
    let wanted = scaled(12);
    let (mut served, mut crossed, mut parts, mut overlapping) = (0, 0, 0, 0);
    let mut refused: BTreeMap<String, usize> = BTreeMap::new();
    while served < wanted || crossed < wanted.div_ceil(12) {
        parts += 1;
        assert!(
            parts <= 40 * wanted,
            "{served} shells served and {crossed} refused for sides that cross, of {parts} parts; {}",
            replay()
        );
        let operand = if rng.below(2) == 0 {
            beside_a_corner(&mut rng)
        } else {
            leaning(&mut rng)
        };
        let Some(operand) = operand else {
            continue;
        };
        let before = Polyhedron::of(&operand);
        // A wall may have leaned into a post that stands beside the block as a
        // solid of its own, so that the part itself overlaps before any shell.
        // Each solid is then shelled as if the other were not there, and the
        // polygons do not say whose a face is. Two that stand clear are asked.
        if operand.solids().count() > 1 && before.wrong(&mut rng, 600).is_some() {
            overlapping += 1;
            continue;
        }
        for turn in 0..4 {
            let open = match rng.below(2) {
                0 => vec![],
                _ => vec![before.faces[rng.below(before.faces.len())].key],
            };
            let mut t = rng.log_uniform(0.01, 0.5);
            if turn == 0 {
                // Unmoved where the part has none.
                t = crossing_wall(&before, &open, &mut rng).unwrap_or(t);
            }
            let what = format!(
                "part {parts}, shell {turn} by {t} with {open:?} open; {}",
                replay()
            );
            let out = shelled(&operand, t, &open);
            let (want, fault) = inset(&before, &depths(&open, t));
            let crosses = fault.is_none() && want.sides_cross();
            let fault = fault.or_else(|| want.wrong(&mut rng, 600));
            let out = match out {
                Ok(out) => out,
                Err(e) => {
                    let (kind, judged) = match &e {
                        ShellError::Face { error, .. } => match &**error {
                            ReplaceFaceError::MovedEdgesMeet { .. } => ("edges meet", true),
                            ReplaceFaceError::MovedCornersPass { .. } => ("corners pass", true),
                            ReplaceFaceError::Escalated { .. } => ("in band", false),
                            _ => ("a face", true),
                        },
                        ShellError::OffsetsCross { .. } => ("walls cross", true),
                        ShellError::NotValid { .. } => ("not valid", open.is_empty()),
                        ShellError::WallClearance { face, other, .. } => {
                            let normal = |key| {
                                let of = before.faces.iter().find(|flat| flat.key == key);
                                of.expect("a refused wall is the operand's").normal
                            };
                            let tilt = (normal(*face) + normal(*other)).norm();
                            if tilt < 1e-9 {
                                ("walls too near", true)
                            } else {
                                ("tilted walls too near", false)
                            }
                        }
                        ShellError::Escalated { .. } => ("in band", false),
                        ShellError::OpenFaceChartPartial { .. }
                        | ShellError::OpenFacesDisconnect { .. }
                        | ShellError::OpeningTouched { .. }
                        | ShellError::OpenFaceRimNotExpressible { .. } => ("the rim", false),
                        ShellError::OpeningFilled { face } => {
                            let clear = overlap(&before, &want, *face, &mut rng);
                            assert!(
                                clear.is_none(),
                                "{what}: said to be filled, and open at {clear:?}"
                            );
                            ("filled", false)
                        }
                        _ => ("another", true),
                    };
                    *refused.entry(kind.into()).or_default() += 1;
                    crossed += usize::from(kind == "edges meet");
                    assert!(
                        !crosses || !matches!(kind, "not valid" | "walls cross"),
                        "{what}: two sides of a moved wall cross, and the door that moved it \
                         does not say so: {e:?}"
                    );
                    assert!(
                        !judged || fault.is_some(),
                        "{what}: a sound cavity refused: {e:?}"
                    );
                    continue;
                }
            };
            served += 1;
            assert_eq!(fault, None, "{what}: served, and its cavity is wrong");
            let after = Polyhedron::of(&out.body);
            for (twin, source) in &out.naming.inner_vertices {
                // The rim surgery and the closing join retire some.
                let Some(at) = after.at.get(twin) else {
                    continue;
                };
                let source = source.vertex().expect("a flat body has no cut to move");
                let off = (*at - want.at[&source]).norm();
                assert!(
                    off < 1e-6,
                    "{what}: {twin} is {off} from the oracle's {source}"
                );
            }
            assert_eq!(
                after.wrong(&mut rng, 1500),
                None,
                "{what}: served, and wrong"
            );
        }
    }
    println!(
        "[fuzz] shell_flat_parts: {served} served of {parts} parts at effort {}, {overlapping} parts overlap \
         themselves and are not asked, refused {refused:?}",
        effort()
    );
}
