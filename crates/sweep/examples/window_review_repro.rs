//! Review repro: a ball beside a lemon it does not meet, at a run of gaps.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use geom_core::{Point2, RigidMotion, Tol, Vec3};
use sweep::Revolution;
fn main() {
    let tol = Tol::witness();
    let rev = |b: f64| {
        sweep::test_support::revolved_about_y(
            vec![(Point2::new(0.0, -1.0), b), (Point2::new(0.0, 1.0), 0.0)],
            Revolution::Full,
            tol,
        )
    };
    let at = |b: topo::Body<f64>, x: f64| {
        topo::finish(
            topo::Built::of(
                topo::transform_rigid(
                    &b,
                    &RigidMotion::translation(Vec3::new(x, 0.0, 0.0)).unwrap(),
                )
                .unwrap(),
            ),
            tol,
        )
        .unwrap()
    };
    // the ball reaches x = 1, the lemon x = d − 0.4
    for (name, bulge) in [("ball", 1.0), ("lemon", 0.4)] {
        for d in [1.41, 1.6, 2.0, 2.5, 3.0, 3.6, 5.0] {
            let r = topo::union(&at(rev(bulge), 0.0), &at(rev(0.4), d), tol);
            println!(
                "{name} u lemon at {d}: {}",
                match r {
                    Ok(r) => format!("ok {} faces", r.body().unwrap().body.faces().count()),
                    Err(e) => format!("{e:?}").chars().take(170).collect(),
                }
            );
        }
    }
}
