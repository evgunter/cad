//! Review probe: the PR's random row, its draws and its oracle, with every
//! refusal logged beside what the oracle says of the cavity.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused_imports)]


use std::collections::BTreeMap;

use geom_core::{Angle, Point3, UnitVec3, WorkAllowance};
use test_utils::fuzz::{Rng, effort, replay, scaled, start};
use topo::{Body, Draft, FaceKey, NeutralPlane, ReplaceFaceError, ShellError, Shelled};
use topo::{draft_faces, shell_open};

use crate::flat_parts::{Done, Flat, Outline, Polyhedron, at_rest, part, rect, slab, star, tol};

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
    shell_open(body, t, open, tol(), WorkAllowance::ONE)
}

/// `before` with each face moved in by its `depth`, solved from the planes
/// alone, and what is wrong with it where something is.
fn inset(
    before: &Polyhedron,
    depth: &dyn Fn(FaceKey) -> f64,
    rng: &mut Rng,
) -> (Polyhedron, Option<String>) {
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
    let fault = fault.or_else(turned).or_else(|| out.wrong(rng, 600));
    (out, fault)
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


#[test]
fn r16a_flat() {
    let env = |n: &str, d: f64| std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (from, count) = (env("R16_FROM", 0.0) as u64, env("R16_COUNT", 5.0) as u64);
    for seed in from..from + count {
        let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9).wrapping_add(17));
        let operand = if rng.below(2) == 0 { beside_a_corner(&mut rng) } else { leaning(&mut rng) };
        let Some(operand) = operand else { continue };
        let before = Polyhedron::of(&operand);
        for turn in 0..4 {
            let t = rng.log_uniform(0.01, 0.5);
            let open = match rng.below(2) {
                0 => vec![],
                _ => vec![before.faces[rng.below(before.faces.len())].key],
            };
            let depth = |f: FaceKey| if open.contains(&f) { 0.0 } else { t };
            let out = shelled(&operand, t, &open);
            let mut r2 = Rng::from_seed(seed + 1);
            let (_, fault) = inset(&before, &depth, &mut r2);
            let fault = fault.map_or("SOUND".to_string(), |f| f.chars().filter(|c| !c.is_ascii_digit()).take(26).collect());
            let op = if open.is_empty() { "closed" } else { "open" };
            let line = match &out {
                Ok(o) => format!("SERVED wrong {:?}", Polyhedron::of(&o.body).wrong(&mut r2, 1500)),
                Err(ShellError::Face { error, .. }) => {
                    format!("Face/{}", format!("{error:?}").split([' ', '(', '{']).next().unwrap())
                }
                Err(e) => format!("{e:?}").split([' ', '(', '{']).next().unwrap().to_string(),
            };
            println!("F {seed} {turn} t={t:.5} {op} | {line} | {fault}");
            if fault == "SOUND" && out.is_err() {
                println!("#  {:.400}", format!("{:?}", out.err().unwrap()));
            }
        }
    }
}
