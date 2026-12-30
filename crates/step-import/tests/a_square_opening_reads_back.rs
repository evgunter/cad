//! **A shell whose walls end square, through a STEP file**: the opened body
//! read back is the body that was written, and the part read back opens as
//! the part does. The ends are planes, cones and rings of the kinds that the
//! file has, and their corners stand off the part's own surfaces.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, WorkAllowance};
use profile::SketchPlane;
use step_export::{StepOptions, step_string};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::blend::fillet_edges;
use sweep::test_support::{block, finished, prism_on, revolved_about_y};
use topo::readback::euler_counts;
use topo::{AtRestBody, Body, EdgeKey, FaceKey, Opening, OpeningMode};

fn read_back(what: &str, body: &AtRestBody<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let text = step_string(body, &StepOptions::default(), tol).unwrap();
    match import_step(&text, &ImportOptions::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => finished(what, body.into_body(), tol),
        other => panic!("{what}: a solid, and not {:?}", other.map(|_| ())),
    }
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}

/// The one flat face of `body` that faces along `way`, farthest along it.
fn flat(body: &AtRestBody<f64>, way: UnitVec3<f64>) -> Vec<FaceKey> {
    let far = |face| {
        let plane = topo::face_normal::face_plane(body, face)?;
        (plane.normal.dot(way.get()) > 1.0 - 1e-9)
            .then(|| (plane.origin - Point3::origin()).dot(way.get()))
    };
    let faces = body.faces().map(|(face, _)| face);
    faces
        .filter_map(|face| Some((face, far(face)?)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(face, _)| vec![face])
        .expect("a flat face that way")
}

/// Every face of `body` on a surface that `on` picks.
fn round(body: &AtRestBody<f64>, on: impl Fn(&geom::Surface<f64>) -> bool) -> Vec<FaceKey> {
    let faces = body.faces().map(|(face, _)| face);
    faces
        .filter(|&face| body.face_surface(face).is_ok_and(&on))
        .collect()
}

/// `body` with the edges that `takes` picks by their ends rounded at `r`.
fn rounded(
    body: &AtRestBody<f64>,
    r: f64,
    takes: impl Fn(Point3<f64>, Point3<f64>) -> bool,
) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let edges: Vec<EdgeKey> = body
        .edges()
        .map(|(edge, _)| edge)
        .filter(|&edge| {
            let (a, b) = body.edge_vertices(edge).unwrap();
            takes(at(a), at(b))
        })
        .collect();
    let round = fillet_edges(body, &edges, r, tol).expect("the edges round");
    finished("the rounded body", Body::clone(&round.body), tol)
}

/// A cup of walls that all lean out by `lean` from a foot of 6 by 4, 3 high.
fn drafted(lean: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let slab = |wide: f64, frame, turned: bool| {
        let (h, out) = (3.0, 3.0 * lean);
        let mut section = vec![(0.0, 0.0), (wide, 0.0), (wide + out, h), (-out, h)];
        if turned {
            section = section.iter().rev().map(|&(u, v)| (v, u)).collect();
        }
        let section = section.iter().map(|&(u, v)| (Point2::new(u, v), 0.0));
        let plane = SketchPlane::from_frame(frame);
        finished("a slab", prism_on(plane, section.collect(), 40.0, tol), tol)
    };
    let across = RigidMotion::axes_yz(Point3::new(-20.0, 0.0, 0.0));
    let along = RigidMotion::axes_zx(Point3::new(0.0, -20.0, 0.0));
    let met = topo::intersect(&slab(4.0, across, false), &slab(6.0, along, true), tol).unwrap();
    finished("the cup", Body::clone(&met.body().unwrap().body), tol)
}

/// A tube of radius 1/2 under a dome that is tangent to it.
fn domed() -> AtRestBody<f64> {
    let tol = Tol::witness();
    let quarter = (core::f64::consts::PI / 8.0).tan();
    let outline = [
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.5, 1.0, quarter),
        (0.0, 1.5, 0.0),
    ];
    let outline = outline.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let body = revolved_about_y(outline.collect(), sweep::Revolution::Full, tol);
    finished("the domed tube", body, tol)
}

#[test]
fn a_square_opening_survives_a_step_file() {
    let tol = Tol::witness();
    let sharp = finished("the block", block::<f64>(6.0, 4.0, 3.0, tol), tol);
    let (y, z) = (UnitVec3::exact_y(), UnitVec3::exact_z());
    let sphere = |s: &geom::Surface<f64>| matches!(s, geom::Surface::Sphere { .. });
    let cylinder = |s: &geom::Surface<f64>| matches!(s, geom::Surface::Cylinder { .. });
    let upright = |a: Point3<f64>, b: Point3<f64>| (a.z - b.z).abs() > 1.0;
    let one = |a: Point3<f64>, b: Point3<f64>| a.x + b.x + a.y + b.y < 1e-9;
    type Pick<'a> = &'a dyn Fn(&AtRestBody<f64>) -> Vec<FaceKey>;
    let rows: [(&str, AtRestBody<f64>, Pick<'_>, usize); 6] = [
        (
            "a block rounded all over, at its flat top",
            rounded(&sharp, 0.4, |_, _| true),
            &|body| flat(body, z),
            4,
        ),
        (
            "a box with round uprights, at a side",
            rounded(&sharp, 0.4, upright),
            &|body| flat(body, y),
            2,
        ),
        (
            "a box with one round upright, at the round",
            rounded(&sharp, 0.4, one),
            &|body| round(body, cylinder),
            2,
        ),
        (
            "a drafted cup, at its wide end",
            drafted(0.2),
            &|body| flat(body, z),
            0,
        ),
        (
            "a drafted cup, at its narrow end",
            drafted(-0.2),
            &|body| flat(body, z),
            4,
        ),
        (
            "a tube under a tangent dome, at the dome",
            domed(),
            &|body| round(body, sphere),
            1,
        ),
    ];
    for (what, body, pick, ends) in rows {
        let open = |body: &AtRestBody<f64>| {
            let faces = pick(body);
            let opening =
                Opening::of_list(faces, OpeningMode::SquareToWall).expect("an opened face");
            let made = topo::shell_open(body, 0.2, &opening, tol, WorkAllowance::ONE)
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(made.naming.ends.faces.len(), ends, "{what}");
            made.body
        };
        let native = open(&body);
        for (which, got) in [
            ("read back, then opened", open(&read_back(what, &body))),
            ("opened, then read back", read_back(what, &native)),
        ] {
            let (a, b) = (volume(&got), volume(&native));
            assert!(
                (a - b).abs() < 1e-9 * b,
                "{what}, {which}: {a}, and not {b}"
            );
            assert_eq!(euler_counts(&got), euler_counts(&native), "{what}, {which}");
            let mesh =
                mesh::tessellate(&got, 1e-3, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()), "{what}, {which}");
        }
    }
}
