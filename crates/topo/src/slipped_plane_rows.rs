//! **Two plane faces on one edge, each one's plane slipped off the edge into
//! the other**: each slip is within ε and tier 3 passes the body, while the
//! faces cross past the edge as deep as the two slips together.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::clearance::{
    Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, SharedCell, embedded,
};
use crate::construction::FaceSurface;
use crate::polyhedron_by_euler_ops::{Built, P, topology};
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use geom_core::{Band, Interval, Point3, Tol};

type Corners = Vec<(&'static str, P)>;
type Faces = &'static [(&'static str, &'static [&'static str])];

/// A wedge on a hinge a metre long, a metre wide, its top rising `rise`.
fn wedge(rise: f64) -> (Corners, Faces) {
    let corners = vec![
        ("H0", [0.0, 0.0, 0.0]),
        ("H1", [0.0, 1.0, 0.0]),
        ("B0", [1.0, 0.0, 0.0]),
        ("B1", [1.0, 1.0, 0.0]),
        ("T0", [1.0, 0.0, rise]),
        ("T1", [1.0, 1.0, rise]),
    ];
    let faces: Faces = &[
        ("bottom", &["H0", "H1", "B1", "B0"]),
        ("top", &["H0", "T0", "T1", "H1"]),
        ("back", &["B0", "B1", "T1", "T0"]),
        ("front", &["H0", "B0", "T0"]),
        ("behind", &["H1", "T1", "B1"]),
    ];
    (corners, faces)
}

/// A slab whose top is cut by a groove of triangular section `w` across,
/// closed at its inner end by the wall `End`, which rises `lean` for each
/// unit it runs back under the top.
fn grooved(w: f64, lean: f64) -> (Corners, Faces) {
    let back = -w / lean;
    let corners = vec![
        ("L0", [-20.0, -20.0, -5.0]),
        ("L1", [20.0, -20.0, -5.0]),
        ("L2", [20.0, 20.0, -5.0]),
        ("L3", [-20.0, 20.0, -5.0]),
        ("U0", [-20.0, -20.0, 0.0]),
        ("U1", [20.0, -20.0, 0.0]),
        ("U2", [20.0, 20.0, 0.0]),
        ("U3", [-20.0, 20.0, 0.0]),
        ("a0", [0.0, 0.0, 0.0]),
        ("a1", [back, 0.0, -w]),
        ("a2", [0.0, w, 0.0]),
        ("b0", [20.0, 0.0, 0.0]),
        ("b1", [20.0, 0.0, -w]),
        ("b2", [20.0, w, 0.0]),
    ];
    let faces: Faces = &[
        ("bottom", &["L0", "L3", "L2", "L1"]),
        ("front", &["L0", "L1", "U1", "U0"]),
        ("back", &["L2", "L3", "U3", "U2"]),
        ("left", &["L3", "L0", "U0", "U3"]),
        ("top", &["U0", "U1", "b0", "a0", "a2", "b2", "U2", "U3"]),
        ("End", &["a0", "a1", "a2"]),
        ("right", &["L1", "L2", "U2", "b2", "b1", "b0", "U1"]),
        ("s0", &["a0", "b0", "b1", "a1"]),
        ("s1", &["a1", "b1", "b2", "a2"]),
    ];
    (corners, faces)
}

macro_rules! at_scalar {
    ($module:ident, $scalar:ty) => {
        mod $module {
            use super::*;
            use geom_core::Real;

            /// The body with each named face's plane moved by `slip` ε along
            /// the vector given, and what the question says of that pair.
            fn asked(
                (corners, faces): (Corners, Faces),
                pair: [(&'static str, P); 2],
                slip: f64,
            ) -> Embedding {
                let tol = Tol::witness();
                let k = <$scalar>::from_f64;
                let at = |name: &str| {
                    let p = corners.iter().find(|(n, _)| *n == name).unwrap().1;
                    Point3::from_array(p.map(k))
                };
                let (mut built, _): (Built<$scalar>, _) =
                    topology(&corners, faces, &|a, b| line(at(a), at(b)));
                plane_every_face(&mut built.body, tol);
                for (name, way) in pair {
                    let face = built.faces[name];
                    let of = built.body.get_face(face).unwrap();
                    let (surface, sense) = (of.surface, of.sense);
                    let &geom::Surface::Plane { frame } = built.body.get_surface(surface).unwrap()
                    else {
                        unreachable!("a plane")
                    };
                    let [x, y, z] = way.map(|c| k(c * slip * tol.eps()));
                    let origin = frame.origin() + geom_core::Vec3::new(x, y, z);
                    let surface = geom::Surface::Plane {
                        frame: geom::Frame::new(origin, frame.axis(), frame.u_ref()),
                    };
                    let to = FaceSurface::New { surface, sense };
                    built.body.set_face_surface(face, to).unwrap();
                }
                describe_as_intersections(&mut built.body, tol);
                let geometric = crate::geometric(&built.body, tol).expect("tier 3 passes it");
                let budgets = Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                };
                let pair = pair.map(|(name, _)| built.faces[name]).to_vec();
                embedded(&geometric, pair, Band::linear(tol).unwrap(), budgets).verdict
            }

            /// What the question says of a wedge rising `rise`, its two planes
            /// slipped `slip` ε into each other.
            fn slipped_wedge(rise: f64, slip: f64) -> Embedding {
                let n = f64::hypot(rise, 1.0);
                let into = [
                    ("bottom", [0.0, 0.0, 1.0]),
                    ("top", [rise / n, 0.0, -1.0 / n]),
                ];
                asked(wedge(rise), into, slip)
            }

            /// What it says of a groove's leaning end wall and the top it runs
            /// under, slipped alike.
            fn slipped_wall(w: f64, lean: f64, slip: f64) -> Embedding {
                let n = f64::hypot(1.0, lean);
                let into = [
                    ("End", [-lean / n, 0.0, 1.0 / n]),
                    ("top", [0.0, 0.0, -1.0]),
                ];
                asked(grooved(w, lean), into, slip)
            }

            /// **Two planes slipped off their shared edge into each other by
            /// more than ε together are refused, at that edge and at once**: a
            /// wedge a metre long whose top rises 30 ε, and slopes of a
            /// hundredth to a half, and an end wall leaning back under a top,
            /// a metre across and 500 ε. Each plane is 0.95 ε off the edge and
            /// tier 3 passes the body. The same slip out of each other embeds,
            /// and so does three tenths of ε each. Red if a side on the edge a
            /// separator is built through is taken to be on it, or the edge's
            /// graph is not read as that plane is.
            #[test]
            fn two_planes_slipped_into_each_other_are_refused_past_one_eps() {
                let eps = Tol::witness().eps();
                let check = |what: &str, of: &dyn Fn(f64) -> Embedding| {
                    for slip in [0.0, 0.3, -0.95] {
                        let got = of(slip);
                        assert!(
                            matches!(got, Embedding::Embedded),
                            "{what}, {slip}: {got:?}"
                        );
                    }
                    let got = of(0.95);
                    assert!(
                        matches!(
                            got,
                            Embedding::Refused(EngineRefusal::Uncertified {
                                shared: SharedCell::Edge(_),
                                ..
                            })
                        ),
                        "{what}, slipped in: {got:?}"
                    );
                };
                for rise in [30.0 * eps, 0.01, 0.1, 0.5] {
                    check(&format!("a wedge of {rise}"), &|slip| {
                        slipped_wedge(rise, slip)
                    });
                }
                for w in [500.0 * eps, 1.0] {
                    for lean in [2.0, 0.5, 0.1] {
                        check(&format!("a wall {w} across, {lean}"), &|slip| {
                            slipped_wall(w, lean, slip)
                        });
                    }
                }
            }
        }
    };
}

at_scalar!(at_f64, f64);
at_scalar!(at_interval, Interval);
