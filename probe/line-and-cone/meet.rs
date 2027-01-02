use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{AtRestBody, BooleanResult};
type F = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
fn ring(pts: &[(f64, f64)]) -> F { finished("ring", revolved_about_y(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(), Revolution::Full, tol()), tol()) }
fn turned(b: &F, a: f64) -> F { let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0., 1., 0.), a); finished("t", topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol())).unwrap(), tol()) }
fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> F { finished("box", brick::<f64>(x, y, z, tol()), tol()) }
fn say(r: Result<BooleanResult<f64>, topo::BooleanError>) -> String { match r { Ok(BooleanResult::Empty) => "empty".into(), Ok(BooleanResult::Body(b)) => format!("{} solids, {} faces", b.body.solids().count(), b.body.faces().count()), Err(e) => format!("ERR {}", format!("{e:?}").chars().take(420).collect::<String>()) } }
fn main() {
    for (l, r) in [(0.15, 0.15), (0.15, 0.2), (0.15, 0.0)] { for a in [0.3, 0.0] {
        let plate = bx((-2., 2.), (0., 1.), (-2., 2.)); let wide = bx((-3., 3.), (0., 1.), (-3., 3.));
        let v = turned(&ring(&[(1., 1.), (1. - l, -0.5), (1. + r, -0.5)]), a);
        let Ok(BooleanResult::Body(m)) = topo::subtract(&wide, &v, tol()) else { println!("no"); continue };
        println!("l {l} r {r} turn {a}\n  meet {}\n  teem {}", say(topo::intersect(&plate, &m.body, tol())), say(topo::intersect(&m.body, &plate, tol())));
        println!("  plate less it {}", say(topo::subtract(&plate, &m.body, tol())));
        println!("  united {}", say(topo::union(&plate, &m.body, tol())));
        println!("  united, the other {}", say(topo::union(&m.body, &plate, tol())));
    } }
}
