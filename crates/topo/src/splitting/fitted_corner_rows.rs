//! rows
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::census::fitted_slope_rows::{HALF, Keel, keeled};
use crate::test_support_fixtures::{brick, split_plane};
use crate::{AtRestBody, BooleanResult};
use geom_core::{Point3, Tol, Vec3};

fn volume(body: &AtRestBody<f64>, tol: Tol) -> f64 {
    let read = crate::mass_properties(body, tol, crate::test_support::pinned_resolution(tol));
    read.unwrap().enclosure.volume
}

fn solid(angle: f64, slope: f64, down: bool, over: bool, tol: Tol) -> AtRestBody<f64> {
    let k = Keel {
        angle,
        slope,
        fit: if slope == 0.0 {
            1e-3
        } else {
            0.4 * tol.eps() / (4.0 / 27.0 * slope.abs() * 2.0 * HALF)
        },
    };
    let mut body = keeled::<f64>(k, down, slope, over);
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    crate::finish::finish(crate::Built::of(body), tol).unwrap()
}

#[test]
fn explore() {
    let tol = Tol::witness();
    for angle in [2e-3, 0.3] {
        for down in [true, false] {
            for over in [true, false] {
                for slope in [0.0, 2.2 * angle, -2.2 * angle, 1.0] {
                    let what = format!("angle {angle} down {down} over {over} slope {slope}");
                    let body =
                        match std::panic::catch_unwind(|| solid(angle, slope, down, over, tol)) {
                            Ok(b) => b,
                            Err(_) => {
                                println!("{what}: NO BODY");
                                continue;
                            }
                        };
                    println!("{what}: whole {}", volume(&body, tol));
                    for (dy, name) in [(0.0, "level"), (0.3, "tilted")] {
                        let plane = split_plane(Point3::origin(), Vec3::new(0.0, dy, 1.0), tol);
                        let got =
                            std::panic::catch_unwind(|| match super::split(&body, &plane, tol) {
                                Ok(r) => format!(
                                    "below {:?} above {:?}",
                                    r.below.body().map(|b| volume(b, tol)),
                                    r.above.body().map(|b| volume(b, tol))
                                ),
                                Err(e) => format!("REFUSED {e:?}").chars().take(300).collect(),
                            });
                        println!("   split {name}: {got:?}");
                    }
                    let lower = crate::finish::finish(
                        crate::Built::of(brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (-3.0, 0.0), tol)),
                        tol,
                    )
                    .unwrap();
                    let say = |r: Result<BooleanResult<f64>, _>| match r {
                        Ok(BooleanResult::Body(b)) => format!("{:?}", volume(&b.body, tol)),
                        Ok(BooleanResult::Empty) => "empty".into(),
                        Err(e) => {
                            let e: crate::BooleanError = e;
                            format!("REFUSED {e:?}").chars().take(300).collect()
                        }
                    };
                    let op =
                        |f: &(
                              dyn Fn() -> Result<BooleanResult<f64>, crate::BooleanError>
                                  + std::panic::RefUnwindSafe
                          )| std::panic::catch_unwind(|| say(f()));
                    println!(
                        "   inter {:?}",
                        op(&|| crate::intersect(&body, &lower, tol))
                    );
                    println!("   minus {:?}", op(&|| crate::subtract(&body, &lower, tol)));
                    println!(
                        "   lower minus {:?}",
                        op(&|| crate::subtract(&lower, &body, tol))
                    );
                    println!("   union {:?}", op(&|| crate::union(&body, &lower, tol)));
                }
            }
        }
    }
}
