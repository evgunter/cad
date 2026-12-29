//! Probe of PR 12142 at `Interval`: what the glue door and the union say of a
//! box of poses, against its members. The box is the gap between the two cut
//! planes in eps, or the piece's shift.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use core::f64::consts::PI;
use geom_core::{Interval, Point2, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::{PathLeg, RevolveAxis, path_sweep};
use topo::BooleanResult;

macro_rules! lane {
    ($name:ident, $t:ty, $of:expr, $wrap:expr) => {
        mod $name {
            use super::*;
            type T = $t;
            fn n(x: f64) -> T {
                $of(x)
            }
            fn slab(y0: T, y1: T) -> <T as topo::AtRestPolicy>::Finished {
                let far = 20.0;
                let at = |x: f64, y: T| (Point2::new(n(x), y), n(0.0));
                let outline = vec![at(-far, y0), at(far, y0), at(far, y1), at(-far, y1)];
                let plane = SketchPlane::from_frame(
                    geom_core::RigidMotion::world_at(geom_core::Point3::new(
                        n(0.0),
                        n(0.0),
                        n(-far),
                    ))
                    .unwrap(),
                );
                let p = Profile::new(plane, vec![bulge_loop(outline)])
                    .validate(Tol::witness())
                    .unwrap();
                let d = sweep::Extrusion::Distance {
                    depth: n(2.0 * far),
                    side: sweep::ExtrudeSide::Along,
                    slide: None,
                };
                let b = sweep::extrude(&p, d, Tol::witness()).unwrap().body;
                $wrap("the slab", b)
            }
            fn elbow(r: T) -> <T as topo::AtRestPolicy>::Finished {
                let at = |a: f64| Point2::new(r * n(a.cos()), r * n(a.sin()));
                let s = vec![(at(0.3), n(1.0)), (at(0.3 + PI), n(1.0))];
                let s = Profile::new(SketchPlane::xy(), vec![bulge_loop(s)])
                    .validate(Tol::witness())
                    .unwrap();
                let turn = PathLeg::Turn {
                    axis: RevolveAxis {
                        origin: Point2::new(n(1.0), n(0.0)),
                        dir: Vec2::new(n(0.0), n(1.0)),
                    },
                    angle: n(1.0),
                };
                let b = path_sweep(
                    &s,
                    &[PathLeg::Line { length: n(1.0) }, turn],
                    Tol::witness(),
                )
                .unwrap()
                .body;
                $wrap("the elbow", b)
            }
            pub fn run(r: T, y: f64, gap: T) -> (String, String, String) {
                let tol = Tol::witness();
                let body = elbow(r);
                let (near, far) = (n(y), n(20.0));
                let met = topo::intersect(&body, &slab(near, far), tol);
                let cut = topo::subtract(&body, &slab(near + gap, far), tol);
                let (Ok(BooleanResult::Body(met)), Ok(BooleanResult::Body(cut))) = (&met, &cut)
                else {
                    let said = |r: &Result<BooleanResult<T>, _>| {
                        r.as_ref().err().map(|e: &topo::BooleanError| {
                            format!("{e:?}").chars().take(90).collect::<String>()
                        })
                    };
                    return (
                        format!("parts {:?} {:?}", said(&met), said(&cut)),
                        String::new(),
                        String::new(),
                    );
                };
                let (met, cut) = (
                    $wrap("met", met.body.clone()),
                    $wrap("cut", cut.body.clone()),
                );
                let mut doors: Vec<String> = topo::boolean::rim_door(&cut, &met, tol)
                    .iter()
                    .filter(|(k, _)| {
                        format!("{k:?}").contains("Torus") && format!("{k:?}").contains("Cyl")
                    })
                    .map(|(k, d)| format!("{:?}{d:?}", k.0))
                    .collect();
                doors.sort();
                let say = |r: Result<BooleanResult<T>, topo::BooleanError>| match r {
                    Ok(BooleanResult::Empty) => "Empty".into(),
                    Ok(BooleanResult::Body(b)) => format!(
                        "Body {} faces, {} edges, {} solids",
                        b.body.faces().count(),
                        b.body.edges().count(),
                        b.body.solids().count()
                    ),
                    Err(e) => format!(
                        "ERR {}",
                        format!("{e:?}").chars().take(100).collect::<String>()
                    ),
                };
                (
                    doors.join(","),
                    say(topo::union(&cut, &met, tol)),
                    say(topo::union(&met, &cut, tol)),
                )
            }
        }
    };
}
fn wrap<B: topo::test_support::Finishing>(
    what: &str,
    b: B,
) -> <B::Scalar as topo::AtRestPolicy>::Finished {
    topo::test_support::finished(what, b, Tol::witness())
}
lane!(plain, f64, |x: f64| x, wrap);
lane!(boxed, Interval, geom_core::Real::from_f64, wrap);

type Said = (String, String, String);
/// A fixture's own refusal is no outcome of the probe.
fn caught(f: impl FnOnce() -> Said) -> Said {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .unwrap_or_else(|_| ("fixture refuses".into(), String::new(), String::new()))
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = Tol::witness().eps();
    for y in [0.1, 0.0] {
        for (lo, hi) in [
            (0.0, 0.0),
            (0.0, 0.1),
            (0.0, 0.4),
            (-0.2, 0.2),
            (0.0, 0.9),
            (0.0, 2.0),
            (-2.0, 0.0),
            (12.0, 13.0),
            (30.0, 40.0),
            (5.0, 60.0),
            (-60.0, -5.0),
            (-40.0, -30.0),
        ] {
            let got = caught(|| {
                boxed::run(
                    geom_core::Real::from_f64(0.25),
                    y,
                    Interval::from_bounds(lo * e, hi * e),
                )
            });
            println!("y={y} gap [{lo}, {hi}] BOX    {got:?}");
            for i in 0..5 {
                let k = lo + (hi - lo) * f64::from(i) / 4.0;
                println!(
                    "y={y} gap [{lo}, {hi}] {k:<6} {:?}",
                    caught(|| plain::run(0.25, y, k * e))
                );
                if lo == hi {
                    break;
                }
            }
        }
        for w in [0.1, 0.5, 3.0, 1e3, 1e5] {
            let got = caught(|| {
                boxed::run(
                    Interval::from_bounds(0.25, 0.25 + w * e),
                    y,
                    geom_core::Real::from_f64(0.0),
                )
            });
            println!("y={y} radius +{w} eps BOX {got:?}");
        }
    }
}
