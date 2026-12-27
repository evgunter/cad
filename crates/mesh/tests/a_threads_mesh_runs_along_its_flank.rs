//! **A thread is meshed along its straight flank.** A wall that a straight
//! section sweeps along a screw is laid on the chart that it is straight
//! along, so that one side of its triangles pays for no curvature
//! (`crates/mesh/README.md`, "The sizing rule"): how many triangles that
//! takes, their shape, how far they stand from the screw itself, and that
//! they close against walls and ends that are laid otherwise.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;
use std::collections::HashMap;

use geom_core::{Point2, Point3, Tol, Vec2};
use mesh::Mesh;
use profile::{End, PlanarChain, SketchPlane, start};
use sweep::{RevolveAxis, ScrewSection, ScrewSwept, screw_sweep};

/// M6 x 1: the major radius, the climb and the depth of the thread.
const R: f64 = 3.0e-3;
const P: f64 = 1.0e-3;
const DEPTH: f64 = 0.541_265_877e-3;
/// A tolerance that a viewer asks for.
const DELTA: f64 = 1.0e-4;

fn tol() -> Tol {
    Tol::witness()
}

fn p2(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

/// The thread's outline over one climb: distance from the axis, and height.
fn section(climb: f64) -> [(f64, f64); 5] {
    let low = R - DEPTH;
    [(R, 0.0), (R, 0.125), (low, 0.4375), (low, 0.6875), (R, 1.0)]
        .map(|(r, h)| (r, h * climb.abs()))
}

fn swept(outline: &PlanarChain<f64>, climb: f64, turns: f64) -> ScrewSwept<f64> {
    let section = ScrewSection::Around {
        outline,
        plane: SketchPlane::zx(),
        axis: RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
    };
    screw_sweep(section, climb, turns, tol()).unwrap()
}

/// A rod of M6's depth and any climb.
fn rod(climb: f64, turns: f64) -> ScrewSwept<f64> {
    let [a, b, c, d, e] = section(climb).map(|(r, h)| p2(r, h));
    let outline = start(a)
        .line_to(b, tol())
        .and_then(|o| o.line_to(c, tol()))
        .and_then(|o| o.line_to(d, tol()))
        .and_then(|o| o.line_to(e, tol()))
        .unwrap()
        .end(tol())
        .unwrap()
        .chain;
    swept(&outline, climb, turns)
}

fn meshed(of: &ScrewSwept<f64>, delta: f64) -> Mesh {
    mesh::tessellate(&of.body, delta, tol()).unwrap()
}

/// The triangles of the walls, each by its corners.
fn walls(of: &ScrewSwept<f64>, mesh: &Mesh) -> Vec<Vec<[u32; 3]>> {
    let faces: Vec<_> = of.walls.iter().flatten().flatten().collect();
    let on: Vec<_> = (mesh.patches.iter())
        .filter(|p| faces.contains(&&p.face))
        .map(|p| p.triangles.clone())
        .collect();
    assert_eq!(on.len(), faces.len(), "a patch for each wall");
    on
}

/// The angles of a triangle, in degrees.
fn angles(at: [Point3<f64>; 3]) -> [f64; 3] {
    core::array::from_fn(|k| {
        let (a, b) = (at[(k + 1) % 3] - at[k], at[(k + 2) % 3] - at[k]);
        a.cross(b).norm().atan2(a.dot(b)).to_degrees()
    })
}

/// Every edge is walked once each way.
fn closed(what: &str, mesh: &Mesh) {
    let mut open: HashMap<(u32, u32), i64> = HashMap::new();
    for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            *open.entry((t[i], t[j])).or_default() += 1;
            *open.entry((t[j], t[i])).or_default() -= 1;
        }
    }
    assert!(!open.is_empty() && open.values().all(|n| *n == 0), "{what}");
}

/// How far `p` is from the thread itself, read in the half-plane that the
/// axis (the world's `x`) and `p` span: the section's own legs, brought
/// there by the screw. The nearest point of the wall is no further.
fn off(p: Point3<f64>, climb: f64) -> f64 {
    let turn = (-p.y).atan2(p.z) / TAU;
    let (r, step) = (p.y.hypot(p.z), climb.abs());
    let h = (p.x - climb * turn).rem_euclid(step);
    let mut least = f64::MAX;
    for leg in section(climb).windows(2) {
        for up in [-step, 0.0, step] {
            let ((ra, ha), (rb, hb)) = (leg[0], leg[1]);
            let (dr, dh) = (rb - ra, hb - ha);
            let (x, y) = (r - ra, h - ha - up);
            let t = ((x * dr + y * dh) / (dr * dr + dh * dh)).clamp(0.0, 1.0);
            least = least.min((x - t * dr).hypot(y - t * dh));
        }
    }
    least
}

/// The most that a triangle of the walls is off the thread: at its corners,
/// and at its edges' middles and its own.
fn strays(of: &ScrewSwept<f64>, mesh: &Mesh, climb: f64) -> (f64, f64) {
    let (mut corner, mut inside) = (0.0_f64, 0.0_f64);
    for t in walls(of, mesh).iter().flatten() {
        let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
        for p in [a, b, c] {
            corner = corner.max(off(p, climb));
        }
        let (ab, ac) = (b - a, c - a);
        for q in [ab * 0.5, ac * 0.5, (ab + ac) * 0.5, (ab + ac) / 3.0] {
            inside = inside.max(off(a + q, climb));
        }
    }
    (corner, inside)
}

/// A wall's least angle, in degrees, and the most that the two angles
/// across an inner edge add to: at most half a turn where of each two
/// triangles the better pair is taken.
fn shape(wall: &[[u32; 3]], mesh: &Mesh) -> (f64, f64) {
    let mut least = f64::MAX;
    let mut across: HashMap<(u32, u32), Vec<f64>> = HashMap::new();
    for t in wall {
        let held = angles(t.map(|i| mesh.positions[i as usize]));
        for (k, angle) in held.into_iter().enumerate() {
            least = least.min(angle);
            let (a, b) = (t[(k + 1) % 3], t[(k + 2) % 3]);
            across.entry((a.min(b), a.max(b))).or_default().push(angle);
        }
    }
    let most = (across.values())
        .filter_map(|v| (v.len() == 2).then(|| v[0] + v[1]))
        .fold(0.0, f64::max);
    (least, most)
}

fn count(mesh: &Mesh) -> usize {
    mesh.patches.iter().map(|p| p.triangles.len()).sum()
}

/// **What an M6 thread costs at a viewer's tolerance**: each ceiling is half
/// as much again as what it takes, 1,780 triangles for a turn and 1,420 for
/// each after. On the chart of its fit the same thread takes 26,310 and
/// 26,000. *Red where* a wall is laid on that chart, or its step along the
/// flank is longer than the flank.
#[test]
fn a_thread_takes_a_thousand_triangles_a_turn() {
    for (turns, ceiling) in [(1.0, 2_700), (3.0, 6_900)] {
        for climb in [P, -P] {
            let n = count(&meshed(&rod(climb, turns), DELTA));
            assert!(n <= ceiling, "{turns} turns of {climb}: {n} triangles");
        }
    }
}

/// The same of a rod of twenty turns, which takes 28,744.
#[test]
fn a_rod_of_twenty_turns_is_meshed_at_a_viewers_cost() {
    let rod = rod(P, 20.0);
    let mesh = meshed(&rod, DELTA);
    closed("twenty turns", &mesh);
    let n = count(&mesh);
    assert!(n <= 43_000, "{n} triangles");
}

/// **The mesh is within δ of the thread, and no finer for that than it need
/// be**: its corners are as far off as the walls' fits and no further, and
/// between them it reaches a fair part of δ. The steep thread's reaches
/// more, since its walls bend more along their cells. *Red where* a corner
/// is put back on the wrong chart, a wall leans the wrong way or its bound
/// is too small.
#[test]
fn a_threads_mesh_is_within_delta_of_the_thread() {
    for (climb, turns, part) in [(P, 1.0, 25.0), (-P, 1.37, 25.0), (12.0 * P, 1.37, 5.0)] {
        for delta in [DELTA, 0.1 * DELTA] {
            let rod = rod(climb, turns);
            let mesh = meshed(&rod, delta);
            closed("a rod", &mesh);
            let (corner, inside) = strays(&rod, &mesh, climb);
            let what = format!("{turns} turns of {climb} at {delta:e}: {corner:e}, {inside:e}");
            assert!(corner <= tol().eps() / 2.0, "{what}");
            assert!(inside <= delta && delta <= part * inside, "{what}");
        }
    }
}

/// **A thread's triangles are well shaped**: the flanks', the crest's and the
/// root's least angles, in degrees, for M6 and for a thread of twelve times
/// its climb, whose walls cross their chart at sixty degrees. On M6 a crest
/// meets its end at three, which is the least that any mesh of it has. And of
/// a cell's two diagonals the one taken is the shorter in space. *Red where*
/// the triangulation runs in the chart and not in the plane that shows the
/// wall as it is.
#[test]
fn a_threads_triangles_are_well_shaped() {
    for (climb, least) in [(P, 2.0), (-P, 2.0), (12.0 * P, 10.0)] {
        for delta in [DELTA, 0.1 * DELTA] {
            let rod = rod(climb, 1.0);
            let mesh = meshed(&rod, delta);
            for wall in walls(&rod, &mesh) {
                let (angle, across) = shape(&wall, &mesh);
                assert!(angle >= least, "{climb} at {delta:e}: {angle}");
                assert!(across <= 200.0, "{climb} at {delta:e}: {across}");
            }
        }
    }
}

/// **A leaning wall closes against one laid otherwise**: an arc's, whose
/// chart is its fit's, along the strut that the two share, and the rod's
/// square ends along their rims. *Red where* an edge is chorded for one of
/// its two faces alone.
#[test]
fn a_flank_closes_against_a_rounded_root() {
    // The root's radius, on flanks that lean thirty degrees.
    let (r, half, depth) = (0.144e-3, 30.0_f64.to_radians(), 0.4e-3);
    let end = r * half.cos();
    let up = depth - r + r * half.sin();
    let run = up * half.tan();
    let (mid, foot) = (0.5 * P, R - up);
    let outline = start(p2(R, 0.0))
        .line_to(p2(R, mid - end - run), tol())
        .and_then(|o| o.line_to(p2(foot, mid - end), tol()))
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: p2(foot, mid + end),
            },
            tol(),
        )
        .unwrap()
        .tangent()
        .line(up / half.cos(), tol())
        .and_then(|o| o.line_to(p2(R, P), tol()))
        .unwrap()
        .end(tol())
        .unwrap()
        .chain;
    for climb in [P, -P] {
        let rod = swept(&outline, climb, 1.37);
        for delta in [DELTA, 0.3 * DELTA] {
            closed("a rounded root", &meshed(&rod, delta));
        }
    }
}
