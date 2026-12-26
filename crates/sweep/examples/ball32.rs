//! REVIEW probe: ball 32 of PR 11263 at each pair of its squares' first corners.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::{Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_z, finished};
use topo::test_support as fx;
use topo::{AtRestBody, Body, BooleanResult};
fn main() {
    let tol = Tol::witness();
    let (y, z) = (0.07693879425916597, -0.10678091399722386);
    let square = |half: f64, from: usize, x: (f64, f64)| -> AtRestBody<f64> {
        let mut p = [(y - half, z - half), (y + half, z - half), (y + half, z + half), (y - half, z + half)];
        p.rotate_left(from);
        let mut b = Body::<f64>::new();
        fx::prism_ops(&mut b, &p, x, |y, z, x| Point3::new(x, y, z), fx::FaceGeometry::Certified, tol);
        fx::describe_as_intersections(&mut b, tol);
        finished("a bar", b, tol)
    };
    let ball = finished("ball", ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol), tol);
    for i in 0..4 {
        for j in 0..4 {
            let Ok(BooleanResult::Body(t)) = topo::subtract(&square(0.21493150007761103, i, (-3.0, 3.0)), &square(0.049596587968348836, j, (-4.0, 4.0)), tol) else { panic!() };
            let say = |r: Result<BooleanResult<f64>, topo::BooleanError>| match r { Ok(BooleanResult::Body(b)) => format!("f{}", b.body.faces().count()), Ok(_) => "empty".into(), Err(e) => format!("{e:?}").chars().take(60).collect::<String>() };
            println!("{i} {j}: less {} | common {} | tube less {}", say(topo::subtract(&ball, &t.body, tol)), say(topo::intersect(&ball, &t.body, tol)), say(topo::subtract(&t.body, &ball, tol)));
        }
    }
}
