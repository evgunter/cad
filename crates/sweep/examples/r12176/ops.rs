//! Claim 6: what the operations answer, on this tree and on its base.
use crate::common::*;
use geom_core::Tol;
use topo::AtRestBody;
type Op = fn(
    &AtRestBody<f64>,
    &AtRestBody<f64>,
    Tol,
) -> Result<topo::BooleanResult<f64>, topo::BooleanError>;
const OPS: [(&str, Op); 4] = [
    ("a+b", |a, b, t| topo::union(a, b, t)),
    ("a-b", |a, b, t| topo::subtract(a, b, t)),
    ("b-a", |a, b, t| topo::subtract(b, a, t)),
    ("a*b", |a, b, t| topo::intersect(a, b, t)),
];
fn all(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) {
    let (va, vb) = (vol(a).unwrap().0, vol(b).unwrap().0);
    let mut got = [f64::NAN; 4];
    for (i, (n, op)) in OPS.iter().enumerate() {
        let t = std::time::Instant::now();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| op(a, b, tol)));
        let s = match r {
            Err(_) => "PANIC".into(),
            Ok(Err(e)) => format!("refused {}", short(&e)),
            Ok(Ok(topo::BooleanResult::Empty)) => {
                got[i] = 0.0;
                "empty".into()
            }
            Ok(Ok(topo::BooleanResult::Body(x))) => match vol(&x.body) {
                Ok((v, p)) => {
                    got[i] = v;
                    format!("{v} ± {p:.1e}")
                }
                Err(e) => format!("unmeasured {e}"),
            },
        };
        println!("{what} {n}: {s} [{:.1}s]", t.elapsed().as_secs_f64());
    }
    let [u, d, e, x] = got;
    println!(
        "{what} closes: a+b {:.1e} a-b {:.1e} b-a {:.1e}",
        u - (va + vb - x),
        d - (va - x),
        e - (vb - x)
    );
}
fn brick(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> AtRestBody<f64> {
    topo::finish(
        topo::Built::of(sweep::test_support::brick::<f64>(x, y, z, tol)),
        tol,
    )
    .unwrap()
}
pub fn run(args: &[String]) {
    let tol = Tol::witness();
    let turn = match args.get(1).map(String::as_str) {
        Some("2") => Turn::Whole(2),
        Some("q") => Turn::Quarter,
        _ => Turn::Whole(4),
    };
    let egg4 = turned(&egg(), turn, tol);
    match args[0].as_str() {
        // The brick over the pole, clear of it by its faces.
        "over" => all(
            "brick over the north pole",
            &egg4,
            &brick((-0.31, 0.37), (-0.29, 0.33), (0.6, 2.0), tol),
            tol,
        ),
        "beside" => all(
            "brick beside the axis",
            &egg4,
            &brick((0.11, 2.0), (-0.3, 0.41), (-0.5, 0.7), tol),
            tol,
        ),
        "rests" => all(
            "brick resting on the pole",
            &egg4,
            &brick((-2.0, 2.0), (-2.0, 2.0), (1.3, 2.0), tol),
            tol,
        ),
        "corner" => all(
            "brick with a corner at the pole, above",
            &egg4,
            &brick((0.0, 2.0), (0.0, 2.0), (1.3, 2.0), tol),
            tol,
        ),
        "edge" => all(
            "brick with an edge through the pole",
            &egg4,
            &brick((0.0, 2.0), (-1.0, 2.0), (1.3, 2.0), tol),
            tol,
        ),
        "tips" => {
            let up = turned(&egg().placed(1.0, 1.0, 2.3), turn, tol);
            all("two eggs tip to tip", &egg4, &up, tol)
        }
        "apart" => {
            let up = turned(&egg().placed(0.8, 0.8, 0.9), turn, tol);
            all("two eggs overlapping on one axis", &egg4, &up, tol)
        }
        "face" => all(
            "brick with a face on the axis",
            &egg4,
            &brick((0.0, 2.0), (-2.0, 2.0), (-2.0, 2.0), tol),
            tol,
        ),
        "touches" => all(
            "brick whose face plane holds the axis, clear of the egg",
            &egg4,
            &brick((0.0, 2.0), (3.0, 4.0), (-2.0, 2.0), tol),
            tol,
        ),
        "near" => all(
            "brick whose face plane holds the axis, meeting the egg off it",
            &egg4,
            &brick((0.0, 0.3), (0.5, 4.0), (-0.3, 0.3), tol),
            tol,
        ),
        "halves" => {
            let d: f64 = args[2].parse().unwrap();
            let c = topo::split(&egg4, &axial(d, tol), tol).unwrap();
            let (a, b) = (
                c.above.body().unwrap().clone(),
                c.below.body().unwrap().clone(),
            );
            all(&format!("halves at {d}"), &a, &b, tol)
        }
        "sphere" => {
            let b = topo::finish::<f64>(
                topo::Built::of(sweep::test_support::ball_poled_z(
                    1.0,
                    geom_core::Vec3::new(0.0, 0.0, 0.0),
                    tol,
                )),
                tol,
            )
            .unwrap();
            for d in [0.0, 33.0, 90.0] {
                crate::split::cut(
                    &format!("ball at {d}"),
                    &b,
                    &axial(d, tol),
                    Some([2.0 / 3.0 * std::f64::consts::PI; 2]),
                    tol,
                );
            }
            all(
                "ball and brick on its axis",
                &b,
                &brick((0.0, 2.0), (-2.0, 2.0), (-2.0, 2.0), tol),
                tol,
            );
        }
        "half" => {
            let d: f64 = args[2].parse().unwrap();
            let c = topo::split(&egg4, &axial(d, tol), tol).unwrap();
            all(
                &format!("half at {d} and a brick clear of the axis"),
                c.above.body().unwrap(),
                &brick((-0.4, 0.5), (0.2, 2.0), (-0.3, 0.4), tol),
                tol,
            );
            all(
                &format!("half at {d} and a brick over the pole"),
                c.above.body().unwrap(),
                &brick((-0.4, 0.5), (-0.2, 2.0), (0.6, 2.4), tol),
                tol,
            );
        }
        x => panic!("{x}"),
    }
}
