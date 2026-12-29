//! **A touch line that ends inside a cylinder's face, over the gate's whole
//! answer** ([`super::edge_touch_rows::kept_from_rest`]): a half-disc rod a
//! metre tall against a wall that runs half a metre past it each way, another
//! rod's or a bore's, the two touching along `x = 0`, `z` from 0 to 1. Each
//! end of the line is a point of the rod's rim inside the wall's face.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::edge_touch_rows::{kept_from_rest, on, told, turned};
use super::*;
use geom_core::{Affine3, Tol, Vec3};

/// The wall's radius.
const R: f64 = 0.8;

/// What the rod stands against.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Against {
    /// A longer rod's wall, from outside.
    Rod,
    /// A longer bore's, from inside it: a cavity of a block.
    Bore,
    /// A longer rod's, from inside its material.
    Material,
}

/// How the rod stands, but for touching along the whole line.
#[derive(Clone, Copy, Debug, Default)]
struct Pose {
    /// How far into the wall it is moved.
    sunk: f64,
    /// How far it leans into the wall over its metre, about the point of the
    /// line at height `about`.
    lean: f64,
    about: f64,
}

struct Stand {
    body: Body<f64>,
    /// The wall, and the rod's own.
    walls: [FaceKey; 2],
    /// The rod's arcs, the lower first.
    arcs: [EdgeKey; 2],
}

impl Stand {
    /// The records of the touch: the two walls', and each arc's on the wall.
    fn records(&self) -> [(crate::Cell, crate::Cell); 3] {
        let [wall, own] = self.walls;
        let line = (crate::Cell::Face(wall), crate::Cell::Face(own));
        [line, on(self.arcs[0], wall), on(self.arcs[1], wall)]
    }
}

/// `part` put in `body`'s one solid, with nothing joined.
fn put_in(body: &mut Body<f64>, part: &Body<f64>) {
    let keep = body.solids.keys().next().unwrap();
    let gone = crate::instance::graft_disjoint(body, part).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
}

/// A rod of radius `r` against a wall, as `pose` says.
fn stand(against: Against, r: f64, pose: Pose) -> Stand {
    let tol = Tol::witness();
    let half_disc = |r, h, z| crate::tier3_tests::half_disc(r, h, (0.0, 0.0, z), false, tol);
    let long = half_disc(R, 2.0, -0.5);
    let mut body = if against == Against::Bore {
        let block = crate::test_support_fixtures::brick::<f64>;
        let mut block = block((-2.0, 2.0), (-2.0, 2.0), (-1.0, 2.0), tol);
        put_in(&mut block, &long.revert().unwrap());
        block
    } else {
        long
    };
    let (held, bounded): (BTreeSet<FaceKey>, BTreeSet<EdgeKey>) =
        (body.faces.keys().collect(), body.edges.keys().collect());
    // The rod's arc faces the wall: out of the bore or the material, or back
    // at the longer rod.
    let (turn, y) = if against == Against::Rod {
        (core::f64::consts::PI, R + r - pose.sunk)
    } else {
        (0.0, R - r + pose.sunk)
    };
    let pivot = Point3::new(0.0, R, pose.about);
    let side = if against == Against::Rod { 1.0 } else { -1.0 };
    let maps = [
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), turn),
        Affine3::translation(Vec3::new(0.0, y, 0.0)),
        Affine3::rotation_about_axis(pivot, Vec3::unit_x(), side * pose.lean),
    ];
    let rod = maps.iter().fold(half_disc(r, 1.0, 0.0), |rod, map| {
        crate::transform_rigid(&rod, &geom_core::test_support::rigid(map, tol)).unwrap()
    });
    put_in(&mut body, &rod);
    let round = |f: FaceKey| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. }));
    let wall = |own: bool| {
        (body.faces.keys())
            .find(|&f| round(f) && held.contains(&f) != own)
            .unwrap()
    };
    let height = |e: EdgeKey| {
        let (v, _) = body.edge_vertices(e).unwrap();
        body.points[body.vertices[v].point].z
    };
    let mut arcs: Vec<EdgeKey> = (body.edges.keys())
        .filter(|&e| !bounded.contains(&e) && on_circle(&body, e))
        .collect();
    arcs.sort_by(|&a, &b| height(a).total_cmp(&height(b)));
    Stand {
        walls: [wall(false), wall(true)],
        arcs: arcs.try_into().unwrap(),
        body,
    }
}

/// The gate's answer on the rod of radius 1/2 against the wall, as `pose` says.
fn asked(against: Against, pose: Pose) -> Option<String> {
    let s = stand(against, 0.5, pose);
    kept_from_rest(&s.body, &s.records())
}

/// The walls a rod can touch from outside its material.
const OUTSIDE: [Against; 2] = [Against::Rod, Against::Bore];

/// **A rod shorter than the wall it touches is certified**, against a longer
/// rod or in a longer bore, thin and thick, and turned off every axis; and as
/// near to touching as a record says two cells are, 0.9 ε into the wall or off
/// it, or leaning by ε/2. Red where a wall is not cut behind the line.
#[test]
fn a_rod_that_ends_inside_a_wall_is_certified() {
    let eps = Tol::witness().eps();
    for against in OUTSIDE {
        for r in [0.3, 0.7] {
            let mut s = stand(against, r, Pose::default());
            let got = kept_from_rest(&s.body, &s.records());
            assert_eq!(got, None, "{against:?}, {r}");
            s.body = turned(&s.body).0;
            let got = kept_from_rest(&s.body, &s.records());
            assert_eq!(got, None, "{against:?}, {r}, turned");
        }
        for way in [eps, -eps] {
            let sunk = Pose {
                sunk: 0.9 * way,
                ..Pose::default()
            };
            let lean = Pose {
                lean: 0.5 * way,
                about: 0.5,
                ..Pose::default()
            };
            for pose in [sunk, lean] {
                assert_eq!(asked(against, pose), None, "{against:?}, {pose:?}");
            }
        }
    }
}

/// **Past ε a rod is not**, and the confirm refuses it: 1.5 ε, 3 ε and 30 ε
/// into the wall or off it, or leaning by that much over its length about
/// either end of the line or its middle, so that it comes back to the wall, or
/// into it, past one end. What it is sunk and what it leans are one ε: 0.9 ε
/// of each, into the wall at one end by the two together, is refused.
#[test]
fn a_rod_past_eps_into_a_wall_or_off_it_is_refused() {
    let eps = Tol::witness().eps();
    for against in OUTSIDE {
        for by in [1.5, 3.0, 30.0, -1.5, -3.0, -30.0].map(|k| k * eps) {
            let sunk = Pose {
                sunk: by,
                ..Pose::default()
            };
            let leans = [0.0, 0.5, 1.0].map(|about| Pose {
                lean: by,
                about,
                sunk: 0.0,
            });
            for pose in [sunk].into_iter().chain(leans) {
                let got = asked(against, pose);
                assert!(told(&got, "confirm"), "{against:?}, {pose:?}: {got:?}");
            }
        }
        for (sunk, lean, about) in [(0.9, 0.9, 0.0), (0.9, -0.9, 1.0), (-0.9, -0.9, 0.0)] {
            let pose = Pose {
                sunk: sunk * eps,
                lean: lean * eps,
                about,
            };
            let got = asked(against, pose);
            assert!(told(&got, "confirm"), "{against:?}, {pose:?}: {got:?}");
        }
    }
}

/// **A rod in the wall's own material is refused**, touching it from inside:
/// the confirm reads material on both sides of the line.
#[test]
fn a_rod_inside_the_walls_material_is_refused() {
    let got = asked(Against::Material, Pose::default());
    assert!(told(&got, "confirm"), "{got:?}");
}

/// **A rod nearly as thick as its bore is refused**: of its own radius, and
/// under it by 3 ε, the confirm's to refuse; under it by 30 ε, where the rim
/// does not clear the wall within its own run and makes no tie.
#[test]
fn a_rod_nearly_as_thick_as_its_bore_is_refused() {
    let eps = Tol::witness().eps();
    for (under, by) in [(0.0, "confirm"), (3.0, "confirm"), (30.0, "no tie")] {
        let s = stand(Against::Bore, R * (1.0 - under * eps), Pose::default());
        let got = kept_from_rest(&s.body, &s.records());
        assert!(told(&got, by), "{under} eps under: {got:?}");
    }
}

/// **A block on the ray behind the line is refused**: under the rod, with a
/// side on the wall's tangent plane, so that it touches the wall along the
/// ruling past the line's end. No record names that touch, and the question
/// finds it.
#[test]
fn a_block_on_the_ray_behind_the_line_is_refused() {
    let mut s = stand(Against::Rod, 0.5, Pose::default());
    for top in [0.0, -0.1] {
        let block = crate::test_support_fixtures::brick::<f64>;
        let block = block((-0.1, 0.1), (R, R + 0.3), (-0.3, top), Tol::witness());
        put_in(&mut s.body, &block);
        let got = kept_from_rest(&s.body, &s.records());
        assert!(told(&got, "question"), "a block up to {top}: {got:?}");
    }
}
