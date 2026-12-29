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

/// The walls a rod of radius 1/2 is stood against from outside its material.
const OUTSIDE: [Against; 2] = [Against::Rod, Against::Bore];

#[test]
fn zz_table() {
    let eps = Tol::witness().eps();
    let say = |what: String, s: &Stand| {
        let from = std::time::Instant::now();
        let got = kept_from_rest(&s.body, &s.records());
        println!("ZZL {what}: {:.1}s {:.330}", from.elapsed().as_secs_f64(), format!("{got:?}"));
    };
    for against in [Against::Rod, Against::Bore] {
        for r in [0.3, 0.5, 0.79] {
            let s = stand(against, r, Pose::default());
            say(format!("{against:?} r {r}"), &s);
        }
        let mut s = stand(against, 0.5, Pose::default());
        s.body = turned(&s.body).0;
        say(format!("{against:?} turned"), &s);
        for k in [0.5, 0.9, 1.5, 3.0, 30.0, -0.5, -1.5, -30.0] {
            let sunk = k * eps;
            say(format!("{against:?} sunk {k}"), &stand(against, 0.5, Pose { sunk, ..Pose::default() }));
        }
        for about in [0.0, 0.5, 1.0] {
            for k in [0.5, 1.5, 5.0, 30.0, -0.5, -1.5, -5.0, -30.0] {
                let lean = k * eps;
                say(format!("{against:?} lean {k} about {about}"), &stand(against, 0.5, Pose { lean, about, sunk: 0.0 }));
            }
        }
    }
    for k in [0.0, 3.0, 30.0, 1e3] {
        say(format!("bore, r under by {k} eps"), &stand(Against::Bore, R * (1.0 - k * eps), Pose::default()));
    }
    say("material".into(), &stand(Against::Material, 0.5, Pose::default()));
}
