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
use sweep::{RevolveAxis, ScrewExtent, ScrewSection, ScrewSwept, screw_sweep};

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
    screw_sweep(section, climb, ScrewExtent::Turns(turns), tol()).unwrap()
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
        .filter(|v| v.len() == 2)
        .map(|v| v[0] + v[1])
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
fn a_threads_triangles_are_few_for_each_turn() {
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

/// **A square wire's spring is meshed along its walls too**: four turns of a
/// 20 mm wire 50 mm from the axis, climbing 40 mm a turn, take 15,518 triangles
/// at a millimetre. On its fits' charts they take 210,038. *Red where* a wall of it is
/// laid there.
#[test]
fn a_square_wires_spring_is_meshed_along_its_walls() {
    let p = |x: f64, y: f64| p2(50.0e-3 + 10.0e-3 * x, 10.0e-3 * y);
    let square = start(p(-1.0, -1.0))
        .line_to(p(1.0, -1.0), tol())
        .and_then(|o| o.line_to(p(1.0, 1.0), tol()))
        .and_then(|o| o.line_to(p(-1.0, 1.0), tol()))
        .and_then(|o| o.line_to(profile::Start, tol()))
        .unwrap();
    let profile = profile::ConstructedProfile::new(SketchPlane::zx(), vec![square.into()])
        .validate(tol())
        .unwrap();
    let section = ScrewSection::Beside {
        profile: &profile,
        axis: RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
    };
    let spring = screw_sweep(section, 40.0e-3, ScrewExtent::Turns(4.0), tol()).unwrap();
    let mesh = meshed(&spring, 1.0e-3);
    closed("a spring", &mesh);
    let n = count(&mesh);
    assert!(n <= 23_000, "{n} triangles");
}

/// **The mesh is within δ of the thread, and no finer for that than it need
/// be**, at the corners of its triangles and at the middles of their sides and
/// of themselves: a corner is as far off as the walls' fits and no further, and
/// between them the mesh reaches a fair part of δ. The steep thread's reaches
/// more, since its walls bend more along their cells. *Red where* a corner
/// is put back on the wrong chart, a wall leans the wrong way or its bound
/// is too small.
#[test]
fn a_threads_mesh_is_within_delta_where_it_is_measured() {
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

/// **A tolerance finer than the fit is refused before any work.** A wall is
/// charged twice what its fit is off its screw, so at that much no lattice
/// certifies, and the refusal names the charge. *Red where* the two are not
/// compared: the lattice then grows until memory or time runs out.
#[test]
fn a_tolerance_under_what_the_fit_is_off_by_is_refused() {
    let rod = rod(P, 1.0);
    let strays = rod.walls.iter().flatten().flatten().map(|&face| {
        let surface = rod.body.face_surface(face).unwrap();
        let net = surface.approx().unwrap().screw_net().unwrap();
        net.straight().unwrap().stray
    });
    let delta = 2.0 * strays.fold(f64::MAX, f64::min);
    match mesh::tessellate(&rod.body, delta, tol()) {
        Err(mesh::TessellateError::CertificateExceeded {
            bound, requested, ..
        }) => assert!(bound >= delta && requested.to_bits() == delta.to_bits()),
        other => panic!("{delta:e}: {:?}", other.map(|_| ())),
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

/// A bar about the thread's axis from `from` to `to` along it, of a circle's
/// section or of a square's, `radius` from the axis to its side.
fn bar(round: bool, radius: f64, (from, to): (f64, f64)) -> topo::AtRestBody<f64> {
    let plane = sweep::test_support::sketch_from_axes(
        Point3::new(from, 0.0, 0.0),
        geom_core::Vec3::new(0.0, 1.0, 0.0),
        geom_core::Vec3::new(0.0, 0.0, 1.0),
        tol(),
    );
    let outline = if round {
        profile::circle(p2(0.0, 0.0), radius, tol()).unwrap().loop_
    } else {
        let a = radius;
        let square = start(p2(-a, -a))
            .line_to(p2(a, -a), tol())
            .and_then(|o| o.line_to(p2(a, a), tol()))
            .and_then(|o| o.line_to(p2(-a, a), tol()))
            .and_then(|o| o.line_to(profile::Start, tol()));
        square.unwrap().into()
    };
    let section = profile::ConstructedProfile::new(plane, vec![outline]);
    let along = sweep::Extrusion::straight(to - from, sweep::ExtrudeSide::Along);
    sweep::extrude(&section.validate(tol()).unwrap(), along, tol())
        .unwrap()
        .body
}

/// **A cut thread closes against what it was cut with**, laid on its leaning
/// chart as a whole one is: a tapped plate and a die, whose walls end square
/// on the planes that cut them, and a bar joined on a thread's end. Every
/// corner of a thread's wall is on the thread. Each ceiling is half as much
/// again as what the body takes. *Red where* a cut wall is laid on its fit's
/// own chart, or its rim is chorded for one of its two faces alone.
#[test]
fn a_cut_thread_closes_against_what_cuts_it() {
    let (over, up) = (0.6 * P, 1.6 * P);
    for climb in [P, -P] {
        let (tap, stud) = (rod(climb, 2.2).body, rod(climb, 1.37).body);
        let made = [
            (
                "a tapped plate",
                topo::subtract(&bar(false, 5.0e-3, (over, up)), &tap, tol()),
            ),
            (
                "a die",
                topo::subtract(&bar(true, 4.0e-3, (over, up)), &tap, tol()),
            ),
            (
                "a stud",
                topo::union(&bar(true, 3.5e-3, (-2.0e-3, 0.0)), &stud, tol()),
            ),
        ];
        for ((what, made), ceilings) in made.into_iter().zip(CUT_CEILINGS) {
            let made = made.unwrap_or_else(|e| panic!("{what}: {e}"));
            let body = &made.body().unwrap().body;
            for (delta, ceiling) in [DELTA, 0.1 * DELTA].into_iter().zip(ceilings) {
                let mesh = mesh::tessellate(body, delta, tol()).unwrap();
                closed(what, &mesh);
                let n = count(&mesh);
                assert!(n <= ceiling, "{what} at {delta:e}: {n} triangles");
                let mut screws = 0;
                for patch in &mesh.patches {
                    if body.face_surface(patch.face).unwrap().screw().is_none() {
                        continue;
                    }
                    screws += 1;
                    for &i in patch.triangles.iter().flatten() {
                        let off = off(mesh.positions[i as usize], climb);
                        assert!(off <= tol().eps() / 2.0, "{what} at {delta:e}: {off:e}");
                    }
                }
                assert_eq!(screws, 4, "{what}");
            }
        }
    }
}

/// The most triangles that each body of
/// [`a_cut_thread_closes_against_what_cuts_it`] may take at each tolerance.
const CUT_CEILINGS: [[usize; 2]; 3] = [[2_700, 15_200], [2_800, 15_400], [3_550, 20_400]];
