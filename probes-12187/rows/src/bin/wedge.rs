//! REVIEW PROBE 12187: wedges of slim cones near a whole turn, by the file's own closed form.
#[path = "../../../../crates/sweep/tests/common/oracles.rs"]
#[allow(dead_code)]
mod oracles;
use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use std::f64::consts::PI;
use sweep::{Revolution, RevolveAxis, revolve};
fn main() {
    let tol = Tol::witness();
    std::panic::set_hook(Box::new(|_| {}));
    for r0 in [0.5, 0.2, 0.05, 0.02] {
        for deg in [200.0f64, 270.0, 330.0, 345.0, 355.0, 359.0] {
            for f in [0.0005, 0.005, 0.02, 0.06, 0.12] {
                let (h, turn, t) = (1.0, deg.to_radians(), f * r0);
                let got = std::panic::catch_unwind(|| {
                    let m = vec![
                        (Point2::new(0.0, 0.0), 0.0),
                        (Point2::new(r0, 0.0), 0.0),
                        (Point2::new(0.0, h), 0.0),
                    ];
                    let p = Profile::new(SketchPlane::xy(), vec![bulge_loop(m)])
                        .validate(tol)
                        .unwrap();
                    let axis = RevolveAxis {
                        origin: Point2::new(0.0, 0.0),
                        dir: Vec2::new(0.0, 1.0),
                    };
                    let b = revolve(&p, axis, Revolution::Partial(turn), tol)
                        .unwrap()
                        .body
                        .into_body();
                    topo::shell(
                        &topo::test_support::finished("wedge", b, tol),
                        t,
                        tol,
                        geom_core::WorkAllowance::ONE,
                    )
                });
                let word = match got {
                    Err(_) => "PANIC".into(),
                    Ok(Err(topo::ShellError::OffsetsCross { overlap, .. })) => {
                        format!("OffsetsCross {overlap:.2e}")
                    }
                    Ok(Err(topo::ShellError::Escalated { source })) => {
                        format!("Escalated {:?}", source.predicate)
                    }
                    Ok(Err(e)) => format!("{e:?}").chars().take(60).collect(),
                    Ok(Ok(s)) => {
                        let want = turn / (2.0 * PI) * PI * h * r0 * r0 / 3.0
                            - oracles::frustum_wedge_cavity(r0, 0.0, h, turn, t);
                        let got = topo::test_support::pinned_volume("hollow", &s.body, tol).volume;
                        format!("built, rel {:.1e}", (got - want) / want)
                    }
                };
                println!("r {r0} turn {deg} wall/r {f}: {word}");
            }
        }
    }
}
