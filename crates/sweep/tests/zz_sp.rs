#![allow(clippy::all)]
thread_local!{ static OUT: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }
macro_rules! say { ($($t:tt)*) => { OUT.with(|o| o.borrow_mut().push(format!($($t)*))) }; }
pub(crate) use say;
use geom_core::{Point2, Tol};
use sweep::test_support::{loft_prism, lofted_cylinder, prism_at, brick};
use topo::{AtRestBody, BooleanResult};
type B = AtRestBody<f64>;
type R = Result<BooleanResult<f64>, topo::BooleanError>;
fn tol() -> Tol { Tol::witness() }
fn fin(b: topo::Body<f64>) -> B { topo::test_support::finished("p", b, tol()) }
fn said(r: &R) -> String { match r { Err(e) => format!("ERR {}", format!("{e:?}").chars().take(220).collect::<String>()), Ok(BooleanResult::Empty) => "EMPTY".into(), Ok(BooleanResult::Body(o)) => format!("solids {} shells {} faces {} V {:?}", o.body.solids().count(), o.body.shells().count(), o.body.faces().count(), topo::mass_properties_structural(&o.body, tol()).map(|m| m.volume).ok()) } }
fn b(n: &str, r: R) -> Option<B> { crate::zz_sp::say!("  {n}: {}", said(&r)); match r { Ok(BooleanResult::Body(o)) => Some(o.body), _ => None } }
fn meet(n: &str, x: &B, y: &B) { for (w, r) in [("x+y", topo::union(x, y, tol())), ("y+x", topo::union(y, x, tol())), ("x-y", topo::subtract(x, y, tol())), ("y-x", topo::subtract(y, x, tol())), ("x&y", topo::intersect(x, y, tol()))] { crate::zz_sp::say!("{n} {w} {}", said(&r)); } }
#[test]
fn probe_out() {
    let q = core::f64::consts::FRAC_PI_8.tan();
    let turn = |v: &[(f64, f64, f64)]| fin(sweep::test_support::revolved_about_y(v.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect(), sweep::Revolution::Full, tol()));
    let x = turn(&[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)]);
    let g = turn(&[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0.7, 1., q), (0.6, 0.9, 0.), (0.6, 0.8, 0.), (0.4, 0.8, 0.), (0.4, 0.9, q), (0.3, 1., 0.), (0., 1., 0.)]);
    crate::zz_sp::say!("x faces {} g faces {}", x.faces().count(), g.faces().count());
    meet("plate", &x, &g);
    for (n, a, c) in [("x-half", fin(brick((0.0, 2.0), (-1.0, 2.0), (-2.0, 2.0), tol())), fin(brick((-2.0, 0.0), (-1.0, 2.0), (-2.0, 2.0), tol()))), ("z-half", fin(brick((-2.0, 2.0), (-1.0, 2.0), (0.0, 2.0), tol())), fin(brick((-2.0, 2.0), (-1.0, 2.0), (-2.0, 0.0), tol()))), ("off", fin(brick((0.1, 2.0), (-1.0, 2.0), (-2.0, 2.0), tol())), fin(brick((-2.0, 0.1), (-1.0, 2.0), (-2.0, 2.0), tol())))] {
        let (Some(p), Some(r)) = (b("p", topo::subtract(&x, &a, tol())), b("q", topo::subtract(&x, &c, tol()))) else { continue };
        if let Some(h) = b("halves", topo::union(&p, &r, tol())) { meet(n, &h, &g); }
    }
    panic!("PROBE\n{}", OUT.with(|o| o.borrow().join("\n")));
}
