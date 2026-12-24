//! **A small convex wall that shares one edge with a wide face**: a
//! square slab 40 across whose top is cut by a groove half its length
//! long, closed at its inner end by the wall `End`. The wall's section is
//! about `500ε` across, far under the smallest cell the question reads of the
//! top, so every cell of the wall holds the whole of it. It is read as the
//! half-plane of its one shared edge (`injective`'s `present_plane`), and
//! the top's own plane signs it. The top runs on past that edge's two ends
//! along its line.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::polyhedron_by_euler_ops::{Built, P, topology};
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use geom_core::{Band, Interval, Point3, Tol};

const A: [&str; 8] = ["a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7"];
const B: [&str; 8] = ["b0", "b1", "b2", "b3", "b4", "b5", "b6", "b7"];
const SIDES: [&str; 7] = ["s0", "s1", "s2", "s3", "s4", "s5", "s6"];

/// The groove's section, `(y, z)` in units of about `500ε`, run with the groove
/// on its left from one end of the top's cut to the other, both at `z = 0`.
type Section = &'static [[f64; 2]];

/// A triangle, as a needle's tip leaves it.
const TRIANGLE: Section = &[[0.0, 0.0], [0.0, -1.0], [1.0, 0.0]];
/// A dovetail: convex, and wider than its shared edge below it.
const DOVETAIL: Section = &[[0.0, 0.0], [-1.0, -1.0], [2.0, -1.0], [1.0, 0.0]];
/// A hook: it leaves the shared edge downward and comes up through the
/// top's plane past the edge's end, so the wall crosses the top there.
const HOOK: Section = &[
    [0.0, 0.0],
    [0.0, -1.0],
    [3.0, -1.0],
    [3.0, 2.0],
    [2.0, 2.0],
    [2.0, -0.5],
    [1.0, 0.0],
];
/// The hook the other way round: it comes up past the edge's other end.
const HOOK_BACK: Section = &[
    [0.0, 0.0],
    [-1.0, -0.5],
    [-1.0, 2.0],
    [-2.0, 2.0],
    [-2.0, -1.0],
    [1.0, -1.0],
    [1.0, 0.0],
];

macro_rules! at_scalar {
    ($module:ident, $scalar:ty) => {
        mod $module {
            use super::*;

            fn grooved(section: Section) -> Built<$scalar> {
                // The power of two next under `500ε`, so that every corner
                // is a point of the grid and every face's plane is exact.
                let w = (500.0 * Tol::witness().eps()).log2().floor().exp2();
                let n = section.len();
                let mut corners: Vec<(&'static str, P)> = vec![
                    ("L0", [-20.0, -20.0, -5.0]),
                    ("L1", [20.0, -20.0, -5.0]),
                    ("L2", [20.0, 20.0, -5.0]),
                    ("L3", [-20.0, 20.0, -5.0]),
                    ("U0", [-20.0, -20.0, 0.0]),
                    ("U1", [20.0, -20.0, 0.0]),
                    ("U2", [20.0, 20.0, 0.0]),
                    ("U3", [-20.0, 20.0, 0.0]),
                ];
                for (i, &[y, z]) in section.iter().enumerate() {
                    corners.push((A[i], [0.0, y * w, z * w]));
                    corners.push((B[i], [20.0, y * w, z * w]));
                }
                let mut faces: Vec<(&'static str, Vec<&'static str>)> = vec![
                    ("bottom", vec!["L0", "L3", "L2", "L1"]),
                    ("front", vec!["L0", "L1", "U1", "U0"]),
                    ("back", vec!["L2", "L3", "U3", "U2"]),
                    ("left", vec!["L3", "L0", "U0", "U3"]),
                    (
                        "top",
                        vec!["U0", "U1", B[0], A[0], A[n - 1], B[n - 1], "U2", "U3"],
                    ),
                    ("End", A[..n].to_vec()),
                ];
                let mut right = vec!["L1", "L2", "U2"];
                right.extend(B[..n].iter().rev());
                right.push("U1");
                faces.push(("right", right));
                for i in 0..n - 1 {
                    faces.push((SIDES[i], vec![A[i], B[i], B[i + 1], A[i + 1]]));
                }
                let faces: Vec<(&'static str, &'static [&'static str])> = faces
                    .into_iter()
                    .map(|(name, cycle)| (name, &*cycle.leak()))
                    .collect();
                let at = |name: &str| {
                    let p = corners.iter().find(|(n, _)| *n == name).unwrap().1;
                    Point3::from_array(p.map(<$scalar as geom_core::Real>::from_f64))
                };
                let (mut built, _) = topology(&corners, &faces, &|a, b| line(at(a), at(b)));
                plane_every_face(&mut built.body, Tol::witness());
                describe_as_intersections(&mut built.body, Tol::witness());
                built
            }

            /// The question of the wall and the top alone.
            fn asked(section: Section) -> Embedding {
                let built = grooved(section);
                let geometric = crate::geometric(&built.body, Tol::witness())
                    .expect("tier 3 passes the grooved slab");
                let pair = vec![built.faces["End"], built.faces["top"]];
                let budgets = Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                };
                embedded(
                    &geometric,
                    pair,
                    Band::linear(Tol::witness()).unwrap(),
                    budgets,
                )
                .verdict
            }

            /// **The wall and the top are embedded**, the top's plane
            /// signing the whole wall though the top runs on along the
            /// shared edge's line: a triangle, and a dovetail wider than its
            /// edge. Red, `Uncertified`, where a convex
            /// wall held with three edges or more in every cell is read by
            /// nothing.
            #[test]
            fn a_small_convex_wall_is_embedded_beside_the_face_it_closes() {
                for (what, section) in [("triangle", TRIANGLE), ("dovetail", DOVETAIL)] {
                    let got = asked(section);
                    assert!(matches!(got, Embedding::Embedded), "{what}: {got:?}");
                }
            }

            /// **A wall that comes back through the top past its shared
            /// edge's end, either end, is never embedded.** The pair is
            /// refused as a sliver by its distance off the shared edge,
            /// before any presentation of the wall is asked, so this row
            /// stays green with no convexity decided. What holds the
            /// presentation itself is `injective`'s
            /// `a_whole_face_not_convex_or_shared_off_its_frame_is_local`.
            #[test]
            fn a_wall_that_crosses_the_top_past_its_edges_end_is_not_embedded() {
                let got = asked(HOOK);
                assert!(!matches!(got, Embedding::Embedded), "{got:?}");
            }

            /// The row above, the wall crossing past the edge's other end.
            #[test]
            fn a_wall_that_crosses_the_top_past_its_edges_other_end_is_not_embedded() {
                let got = asked(HOOK_BACK);
                assert!(!matches!(got, Embedding::Embedded), "{got:?}");
            }
        }
    };
}

at_scalar!(at_f64, f64);
at_scalar!(at_interval, Interval);
