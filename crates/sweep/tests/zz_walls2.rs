//! Probe. **A union leaves no planar face of two regions, whatever order its members
//! come in.** Members that meet a face's boundary at one point from two sides
//! cut the face apart there: a post between a wall and its plate's edge, a rod
//! bridged onto a plate, two walls that close a ring at a corner. Each scene
//! is united in every order, and each order gives the counts and the volume
//! of the others, and a mesh.
//!
//! The mesher is the reader that no other row replaces: a face of two regions
//! in one passes every tier of the validator where its touch is recorded.
#![allow(clippy::unwrap_used, clippy::panic, dead_code, unused_imports)]

use geom_core::{Point2, Point3, Tol};
use profile::Profile;
use sweep::test_support::{brick, finished, sketch_at};
use topo::test_support as fixtures;
use topo::{AtRestBody, Body, BooleanBody, BooleanOp, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The prism of `profile`, drawn in the plane of `y` and `z`, along `x`.
fn prism(profile: &[(f64, f64)], x: (f64, f64)) -> AtRestBody<f64> {
    let mut body = Body::<f64>::new();
    let at = |y, z, x| Point3::new(x, y, z);
    let geometry = fixtures::FaceGeometry::Certified;
    fixtures::prism_ops(&mut body, profile, x, at, geometry, tol());
    fixtures::describe_as_intersections(&mut body, tol());
    finished("a prism", body, tol())
}

/// The rectangle over `z` and `x`, as [`prism`] takes a profile.
fn rect(z: (f64, f64), x: (f64, f64)) -> Vec<(f64, f64)> {
    vec![(z.0, x.0), (z.1, x.0), (z.1, x.1), (z.0, x.1)]
}

/// The round rod about `(x, y)` along `z`, from `from` by `height`.
fn rod((x, y): (f64, f64), radius: f64, (from, height): (f64, f64)) -> AtRestBody<f64> {
    let circle =
        [(x + radius, 1.0), (x - radius, 1.0)].map(|(x, bulge)| (Point2::new(x, y), bulge));
    let circle = profile::test_support::bulge_loop(circle.to_vec());
    let disc = Profile::new(sketch_at(from), vec![circle])
        .validate(tol())
        .unwrap();
    let along = sweep::Extrusion::straight(height, sweep::ExtrudeSide::Along);
    let body: Body<f64> = sweep::extrude(&disc, along, tol())
        .unwrap()
        .body
        .into_body();
    finished("a rod", body, tol())
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn unite(label: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> BooleanBody<f64> {
    match topo::boolean_op_with(BooleanOp::Union, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(body)) => body,
        Ok(_) => panic!("{label}: a union of solids is a body"),
        Err(why) => panic!("{label}: {why}"),
    }
}

#[test]
fn walls2() {
    let members = [
        prism(&rect((0.0, 2.0), (0.0, 4.0)), (0.0, 3.0)),
        prism(&rect((2.0, 4.0), (0.0, 4.0)), (0.0, 3.0)),
        prism(&rect((0.0, 4.0), (0.0, 6.0)), (-1.0, 0.0)),
        prism(
            &[(1.0, 5.0), (2.0, 4.0), (3.0, 5.0), (2.0, 6.0)],
            (0.0, 3.0),
        ),
    ];
    let mut out = String::new();
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                for l in 0..4 {
                    let o = [i, j, k, l];
                    let mut s = o;
                    s.sort();
                    if s != [0, 1, 2, 3] {
                        continue;
                    }
                    let mut body = members[i].clone();
                    let mut said = String::new();
                    for &m in &o[1..] {
                        match topo::boolean_op_with(
                            BooleanOp::Union,
                            &body,
                            &members[m],
                            topo::SweepStrategy::Realized,
                            tol(),
                        ) {
                            Ok(BooleanResult::Body(b)) => body = b.body.clone(),
                            Ok(_) => {
                                said = "empty".into();
                                break;
                            }
                            Err(e) => {
                                said = format!("{e:?}").chars().take(80).collect();
                                break;
                            }
                        }
                    }
                    let top = body
                        .vertices()
                        .filter(|(_, v)| {
                            let p = body.get_point(v.point).unwrap();
                            (p.x - 4.0).abs() + (p.y - 2.0).abs() + (p.z - 3.0).abs() < 1e-9
                                || (p.y - 4.0).abs() + (p.x - 2.0).abs() + (p.z - 3.0).abs() < 1e-9
                        })
                        .count();
                    out += &format!(
                        "\nW2 {}{}{}{} V{} E{} F{} top{top} {said}",
                        ["w", "v", "p", "t"][i],
                        ["w", "v", "p", "t"][j],
                        ["w", "v", "p", "t"][k],
                        ["w", "v", "p", "t"][l],
                        body.vertices().count(),
                        body.edges().count(),
                        body.faces().count()
                    );
                }
            }
        }
    }
    panic!("{out}");
}
