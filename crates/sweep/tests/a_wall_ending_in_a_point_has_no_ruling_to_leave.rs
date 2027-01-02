//! **Where a wall ends in a point, a plane that touches it there leaves no
//! edge.** A wedge of a bar comes to a line, and a bore of radius 1 crosses
//! that line square: the wall of the bore ends in a point there, between
//! two rims that both rise, and no ruling of it runs out of the vertex. Cut
//! by the plane tangent to the bore at the point, leant along the bore by
//! `1.3·ε` over the radius, both rims leave the plane on one side of it, so
//! no edge is there to be read (`[topo.split-face]`,
//! `crates/topo/README.md`), and both parts stand.
//!
//! Red, in band, where the line that the plane meets the wall's tangent
//! plane in is read all the same.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};

const WIDE: f64 = 1.3;
const SLOPES: [f64; 2] = [0.1, 0.3];

fn prism(outline: &[((f64, f64), f64)], depth: f64, tol: Tol) -> topo::AtRestBody<f64> {
    let outline = outline.iter().map(|&((x, y), b)| (Point2::new(x, y), b));
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(outline.collect())]);
    let along = Extrusion::Distance {
        depth,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let body = extrude(&profile.validate(tol).unwrap(), along, tol).unwrap();
    sweep::test_support::finished("a prism", body.body, tol)
}

fn raised(body: &topo::AtRestBody<f64>, z: f64, tol: Tol) -> topo::AtRestBody<f64> {
    let up = Affine3::translation(Vec3::unit_z() * z);
    let up = geom_core::test_support::rigid(&up, tol);
    let body = topo::transform_rigid(body, &up).expect("moved along z");
    sweep::test_support::finished("moved", body, tol)
}

fn less(
    body: &topo::AtRestBody<f64>,
    tool: &topo::AtRestBody<f64>,
    tol: Tol,
) -> topo::AtRestBody<f64> {
    let topo::BooleanResult::Body(body) = topo::subtract(body, tool, tol).unwrap() else {
        panic!("the tool cuts the body");
    };
    body.body
}

#[test]
fn a_wall_ending_in_a_point_has_no_ruling_to_leave() {
    let tol = Tol::witness();
    let [low, high] = SLOPES.map(|slope| (WIDE, slope * WIDE));
    let bar = prism(&[(0.0, 0.0), low, high].map(|c| (c, 0.0)), 2.0 * WIDE, tol);
    let bar = raised(&bar, -WIDE, tol);
    let pin = [(0.0, -20.0), (1.0, -20.0), (1.0, 20.0), (0.0, 20.0)];
    let pin = pin.map(|(x, y)| (Point2::new(x, y), 0.0));
    let pin =
        sweep::test_support::try_revolved_about_y_at(pin.to_vec(), Revolution::Full, tol).unwrap();
    let pin = sweep::test_support::finished("the pin", pin, tol);
    let body = less(&bar, &pin, tol);
    let volume = |label: &str, part: &topo::AtRestBody<f64>| {
        topo::test_support::pinned_volume(label, part, tol).volume
    };
    let whole = volume("the bar", &body);
    for lean in [1.3, -1.3] {
        for s in [1.0, -1.0] {
            let label = format!("leant {lean}·ε, normal {s}");
            let normal = Vec3::unit_y() * (lean * tol.eps()) - Vec3::unit_z();
            let p = Point3::new(0.0, 0.0, -1.0);
            let plane = topo::test_support::split_plane(p, normal.normalize() * s, tol);
            let cut = topo::split(&body, &plane, tol).unwrap_or_else(|e| panic!("{label}: {e:?}"));
            let parts = [&cut.above, &cut.below]
                .map(|part| volume(&label, part.body().expect("two parts")));
            assert!(
                (parts[0] + parts[1] - whole).abs() <= 1e-6 * whole,
                "{label}: {parts:?} against {whole}"
            );
        }
    }
}
