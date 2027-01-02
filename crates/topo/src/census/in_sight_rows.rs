//! **What arm 1 no longer refuses, some other finding holds**: a half-round
//! post beside a block at random poses, and each of the post's two flat ends
//! against each side of the block. Where the two share a run of points, read
//! here off the drawing, the census says something of cells of both.
//!
//! The run is the block side's section by the end's plane, clipped to the
//! half disc in closed form. It uses nothing of the census's.

#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::collections::BTreeSet;

use geom_core::{Band, Point3, Tol};
use test_utils::fuzz::{self, Rng};

use super::super::Named;
use super::{edge_end_point, loops, proven};
use crate::entity::EdgeKey;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use crate::{Body, ContactRecords, EntityId, FaceKey};

const R: f64 = 0.5;
const HIGH: f64 = 0.7;

/// A block that stands on the post's end, its sides passed by; and two, one
/// of whose sides the arc of an end dips through between its ends, and nothing
/// else of the end does: what the two share is then on no vertex and no
/// straight edge of either.
const PLACED: [([f64; 3], Pose); 3] = [
    (
        [0.2, 0.2, 0.3],
        Pose {
            turn: 0.0,
            tilt: 0.0,
            at: [0.1, 0.1, HIGH],
        },
    ),
    (
        [
            1.146_596_126_744_551_5,
            1.376_880_268_379_698_8,
            0.440_916_132_186_124_13,
        ],
        Pose {
            turn: core::f64::consts::PI,
            tilt: core::f64::consts::FRAC_PI_2,
            at: [
                0.431_344_885_632_560_7,
                0.809_910_569_588_389_6,
                0.109_260_220_549_453_83,
            ],
        },
    ),
    (
        [
            0.785_980_070_235_736_5,
            0.861_819_278_496_943_4,
            0.502_915_769_955_038_1,
        ],
        Pose {
            turn: 1.727_725_906_083_911_6,
            tilt: 0.504_249_626_239_580_8,
            at: [
                0.508_972_503_487_574_4,
                -0.066_987_753_626_502_56,
                -0.547_863_604_388_804_9,
            ],
        },
    ),
];

/// A turn about `z` and then a tilt about `x`.
#[derive(Clone, Copy, Debug)]
struct Pose {
    turn: f64,
    tilt: f64,
    at: [f64; 3],
}

impl Pose {
    fn put(self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let ((s, c), (st, ct)) = (libm::sincos(self.turn), libm::sincos(self.tilt));
        let (x, y) = (x * c - y * s, x * s + y * c);
        [
            self.at[0] + x,
            self.at[1] + y * ct - z * st,
            self.at[2] + y * st + z * ct,
        ]
    }
}

fn pose(r: &mut Rng, size: [f64; 3]) -> Pose {
    use core::f64::consts::FRAC_PI_2;
    let quarter = |r: &mut Rng| [0.0, 1.0, 2.0, 3.0][r.below(4)] * FRAC_PI_2;
    let square = r.below(3) == 0;
    let mut pose = Pose {
        turn: if square {
            quarter(r)
        } else {
            r.range(0.0, 6.0)
        },
        tilt: match r.below(3) {
            0 => 0.0,
            1 => quarter(r),
            _ => r.range(0.0, 6.0),
        },
        at: [r.range(-0.9, 0.9), r.range(-0.6, 0.9), r.range(-0.6, 1.0)],
    };
    // As often as not its lowest corner is level with the post's top.
    if r.below(2) == 0 {
        let low = corners(size).map(|p| pose.put(p)[2]);
        pose.at[2] += HIGH - low.into_iter().fold(f64::INFINITY, f64::min);
    }
    pose
}

fn corners([w, d, h]: [f64; 3]) -> [[f64; 3]; 8] {
    core::array::from_fn(|i| {
        let on = |bit: usize, x: f64| if i & bit == 0 { 0.0 } else { x };
        [on(1, w), on(2, d), on(4, h)]
    })
}

/// The post and the block, in one body.
fn scene(size: [f64; 3], pose: Pose) -> Body<f64> {
    let tol = Tol::witness();
    let mut body = crate::tier3_tests::half_disc(R, HIGH, (0.0, 0.0, 0.0), false, tol);
    let mut block = Body::<f64>::new();
    let [w, d, h] = size;
    prism_ops(
        &mut block,
        &[(0.0, 0.0), (w, 0.0), (w, d), (0.0, d)],
        (0.0, h),
        move |x, y, z| {
            let [x, y, z] = pose.put([x, y, z]);
            Point3::new(x, y, z)
        },
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut block, tol);
    crate::graft_disjoint_all_keyed(&mut body, &block).unwrap();
    body
}

/// The corners of a flat face's outer loop.
fn outline(body: &Body<f64>, f: FaceKey) -> Vec<[f64; 3]> {
    let cycle = body.proven_face(f).boundary_by_loop().next().unwrap().1;
    let ends = cycle.iter().filter_map(|m| m.half_edge()).map(|h| {
        let e = proven(&body.half_edges, h, EntityId::HalfEdge).edge;
        let p = edge_end_point(body, e, h, "start");
        [p.x, p.y, p.z]
    });
    ends.collect()
}

/// How far the side with these corners runs through the post's half disc at
/// the height `z`. `None` for one that lies level.
fn shared_run(side: &[[f64; 3]], z: f64) -> Option<f64> {
    if side.iter().all(|p| (p[2] - side[0][2]).abs() < 1e-9) {
        return None;
    }
    let mut cut = Vec::new();
    for (i, p) in side.iter().enumerate() {
        let q = side[(i + 1) % side.len()];
        let (a, b) = (p[2] - z, q[2] - z);
        if a.abs() < 1e-12 {
            cut.push([p[0], p[1]]);
        } else if a * b < 0.0 && b.abs() >= 1e-12 {
            let t = a / (a - b);
            cut.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
        }
    }
    let (Some(p), Some(q)) = (cut.first(), cut.last()) else {
        return Some(0.0);
    };
    // `p + t·d` in `y ≥ 0` and in the disc.
    let d = [q[0] - p[0], q[1] - p[1]];
    let long = libm::hypot(d[0], d[1]);
    if long < 1e-9 {
        return Some(0.0);
    }
    let d = [d[0] / long, d[1] / long];
    let (mid, off) = (-(p[0] * d[0] + p[1] * d[1]), p[0] * d[1] - p[1] * d[0]);
    let half = libm::sqrt((R * R - off * off).max(0.0));
    let (mut lo, mut hi) = ((mid - half).max(0.0), (mid + half).min(long));
    if d[1].abs() < 1e-12 {
        if p[1] < -1e-12 {
            return Some(0.0);
        }
    } else if d[1] > 0.0 {
        lo = lo.max(-p[1] / d[1]);
    } else {
        hi = hi.min(-p[1] / d[1]);
    }
    Some((hi - lo).max(0.0))
}

fn edges(body: &Body<f64>, f: FaceKey) -> BTreeSet<EdgeKey> {
    let loops = loops(body, f).unwrap();
    loops.into_iter().flat_map(|l| l.edges).collect()
}

/// The faces a cell bounds.
fn faces_of(body: &Body<f64>, id: EntityId) -> BTreeSet<FaceKey> {
    let holds = |f: FaceKey| match id {
        EntityId::Face(g) => f == g,
        EntityId::Edge(e) => edges(body, f).contains(&e),
        EntityId::Vertex(v) => super::super::face_vertices(body, f).contains(&v),
        _ => false,
    };
    body.faces().map(|(f, _)| f).filter(|&f| holds(f)).collect()
}

/// **Every run that a flat end of the post shares with a side of the block is
/// in some finding.** Red where a pair is passed by that no sweep reads.
#[test]
fn a_flat_pair_passed_by_hides_no_run_the_two_share() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut r = fuzz::pinned("arcs_in_sight", 0x1A5C);
    let (mut passed, mut met, mut hidden) = (0, 0, 0);
    let mut scenes = PLACED.to_vec();
    scenes.extend((0..fuzz::scaled(3)).map(|_| {
        let size = [r.range(0.2, 1.4), r.range(0.2, 1.4), r.range(0.2, 1.4)];
        (size, pose(&mut r, size))
    }));
    for (i, (size, pose)) in scenes.into_iter().enumerate() {
        let body = scene(size, pose);
        let findings = super::super::census_and_certify(
            &body,
            &ContactRecords::default(),
            band,
            Tol::witness(),
            <f64 as crate::props::AtRestPolicy>::region_lane(),
        );
        let named: Vec<_> = findings
            .iter()
            .filter_map(|e| match Named::of(e) {
                Named::Two(x, y, _) => Some([faces_of(&body, x), faces_of(&body, y)]),
                _ => None,
            })
            .collect();
        let flat = |f: &FaceKey| {
            let surface = body.proven_face(*f).surface().unwrap().kind();
            surface == geom::SurfaceKind::Plane
        };
        let mut solids: Vec<Vec<FaceKey>> = Vec::new();
        for (s, _) in body.solids() {
            let of = body.faces().map(|(f, _)| f);
            solids.push(
                of.filter(|&f| body.solid_of_face(f) == Some(s) && flat(&f))
                    .collect(),
            );
        }
        solids.sort_by_key(Vec::len);
        let [post, block] = &solids[..] else {
            panic!("two solids")
        };
        for &end in post {
            let rim = outline(&body, end);
            if rim.iter().any(|p| p[2] != rim[0][2]) {
                continue; // the post's flat side
            }
            for &side in block {
                let Some(run) = shared_run(&outline(&body, side), rim[0][2]) else {
                    continue;
                };
                let sight = super::arcs_in_sight((&body, end), (&body, side), band) == Some(true);
                passed += usize::from(sight);
                if run < 1e-4 {
                    continue;
                }
                met += usize::from(sight);
                let said = |a: FaceKey, b: FaceKey| {
                    let of = |[x, y]: &[BTreeSet<FaceKey>; 2]| x.contains(&a) && y.contains(&b);
                    named
                        .iter()
                        .any(|f| of(f) || of(&[f[1].clone(), f[0].clone()]))
                };
                // Where the side stands on the end along an edge, the block's
                // face across that edge may lie on the end, and their rest
                // holds the edge: it is on the rest's own boundary.
                let foot = |f: &FaceKey| {
                    let level = outline(&body, *f);
                    let lies = level.iter().all(|p| (p[2] - rim[0][2]).abs() < 1e-12);
                    let shares = !edges(&body, *f).is_disjoint(&edges(&body, side));
                    lies && shares && said(end, *f)
                };
                let held = said(end, side) || block.iter().any(foot);
                if !held {
                    hidden += 1;
                    eprintln!(
                        "HIDDEN {i}: a run of {run} ({sight}) of {size:?} at {pose:?}: {named:?}"
                    );
                }
            }
        }
    }
    println!("passed by {passed}, of them meeting {met}, hidden {hidden}");
    assert!(
        passed > 0 && met > 0,
        "some pairs are passed by, and some meet"
    );
    assert_eq!(hidden, 0);
}
