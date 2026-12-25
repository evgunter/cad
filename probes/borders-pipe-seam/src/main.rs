//! Pose sets for a round pin through a revolved wall on or near its seam.
//!
//! `one` runs the pose of the P0 row alone (pipe, pin 0.2, seam 0, roll 0);
//! no argument runs every set. `ALL=1` adds union in both orders and the
//! intersection, `LONG=1` prints the whole error, `LOUD=1` shows panics.
//! `CAD_TOLERANCE_EPS` sets the tolerance. Run with `RUST_MIN_STACK=8388608`.
//!
//! `seam` is the angle in degrees from the hole's middle to the revolve's
//! seam. `roll` turns the pin's own two seams about its axis: at 0 they
//! stand level with the hole's middle, at pi/2 over and under it.
//!
//! - pipe: pin 0.05, 0.1, 0.2, 0.3 through both walls, at five seams;
//! - rod, cup, cone pipe, ring (a torus), ball: pin 0.2 through both sides;
//! - pipe through one wall, and rod through one side;
//! - pipe with the pin 0.1 off the axis;
//! - pipe with the pin 0.2 off the axis, whose side the seam grazes at 0
//!   and at 180 (its own row: "touches or crosses a curved face").
use geom_core::{Point2, Point3, Tol, Vec3, test_support::RawEnds as _};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{at_rest, extruded, revolved_about_y, sketch_from_axes};
use topo::{AtRestBody, validate_geometric};
type B = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
fn vol(b: &B) -> f64 { let p = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure; 0.5 * (p.volume.lo() + p.volume.hi()) }
fn turn(v: &[(f64, f64, f64)]) -> B { at_rest(&revolved_about_y(v.iter().map(|p| (Point2::new(p.0, p.1), p.2)).collect(), Revolution::Full, tol()), tol()) }
/// A pin of radius `r` along the azimuth `az` at height `h`, `off` aside of the axis, its own seams rolled by `roll`, from `lo` to `hi` along itself.
fn pin(r: f64, az: f64, h: f64, off: f64, roll: f64, lo: f64, hi: f64) -> B {
    let d = Vec3::new(az.cos(), 0.0, -az.sin()); let side = Vec3::new(az.sin(), 0.0, az.cos()); let up = Vec3::new(0.0, 1.0, 0.0);
    let (u, v) = (side * roll.cos() + up * roll.sin(), up * roll.cos() - side * roll.sin());
    // u x v = side x up; want it along d
    let n = u.cross(v); let (v, _) = if n.dot(d) > 0.0 { (v, 0) } else { (-v, 0) };
    let o = Point3::new(0.0, h, 0.0) + side * off + d * lo;
    at_rest(&extruded(sketch_from_axes(o, u, v, tol()), vec![bulge_loop(vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)])], hi - lo, tol()), tol())
}
fn ask(what: &str, b: &B, p: &B) {
    let show = |n: &str, r: std::thread::Result<Result<B, String>>| match r { Ok(Ok(x)) => format!("{n} {:.12}{}", vol(&x), if validate_geometric(&x, tol()).is_ok() && mesh::tessellate(&x, 1e-2, tol()).is_ok_and(|m| mesh::validate::check_mesh(&m).is_ok()) { "" } else { " UNSOUND" }), Ok(Err(e)) => format!("{n} {}", e.chars().take(420).collect::<String>()), Err(_) => format!("{n} PANIC") };
    let g = |f: &dyn Fn() -> Result<B, String>| std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    macro_rules! op { ($f:ident, $a:expr, $b:expr) => { g(&|| topo::boolean::$f($a, $b, tol()).map(|x| at_rest(&x.body().unwrap().body, tol())).map_err(|e| if std::env::var("LONG").is_ok() { format!("{e:?}") } else { e.to_string() })) } }
    println!("{what}: {}", show("sub", op!(subtract, b, p)));
    if std::env::var("ALL").is_ok() { println!("   {} | {} | {}", show("uni", op!(union, b, p)), show("uni'", op!(union, p, b)), show("int", op!(intersect, b, p))); }
}
fn pipe() -> B { turn(&[(0.55, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 2.0, 0.0), (0.55, 2.0, 0.0)]) }
fn main() {
    if std::env::var("LOUD").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    println!("eps {}", tol().eps()); let d = 1f64.to_radians(); use std::f64::consts::{FRAC_PI_2, PI};
    let which = std::env::args().nth(1).unwrap_or_default();
    let p = pipe();
    if which == "one" { ask("pipe r.2 seam 0", &p, &pin(0.2, 0.0, 1.0, 0.0, 0.0, -2.0, 2.0)); return; }
    for roll in [0.0, FRAC_PI_2, 0.3] { for r in [0.05, 0.1, 0.2, 0.3] { for az in [0.0, 0.001, 4.0, 90.0, 180.0] { ask(&format!("pipe r {r} seam {az} roll {roll:.2}"), &p, &pin(r, az * d, 1.0, 0.0, roll, -2.0, 2.0)); } } }
    let rod = turn(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 2.0, 0.0), (0.0, 2.0, 0.0)]);
    let cup = turn(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 2.0, 0.0), (0.55, 2.0, 0.0), (0.55, 0.3, 0.0), (0.0, 0.3, 0.0)]);
    let cone = turn(&[(0.75, 0.0, 0.0), (1.2, 0.0, 0.0), (0.9, 2.0, 0.0), (0.45, 2.0, 0.0)]);
    let ring = turn(&[(1.5, 1.0, 1.0), (2.5, 1.0, 1.0)]);
    let ball = turn(&[(0.0, 0.0, 1.0), (0.0, 2.0, 0.0)]);
    for roll in [0.0, FRAC_PI_2, 0.3] { for (n, b, l) in [("rod", &rod, 2.0), ("cup", &cup, 2.0), ("cone pipe", &cone, 2.0), ("ring", &ring, 4.0), ("ball", &ball, 2.0)] { for az in [0.0, 4.0, 180.0] { ask(&format!("{n} seam {az} roll {roll:.2}"), b, &pin(0.2, az * d, 1.0, 0.0, roll, -l, l)); } }
        for az in [0.0, 4.0, 180.0] { ask(&format!("pipe one wall seam {az} roll {roll:.2}"), &p, &pin(0.2, az * d, 1.0, 0.0, roll, 0.0, 2.0)); ask(&format!("pipe off .1 seam {az} roll {roll:.2}"), &p, &pin(0.2, az * d, 1.0, 0.1, roll, -2.0, 2.0)); ask(&format!("pipe off .2 (seam at the pin's side) {az} roll {roll:.2}"), &p, &pin(0.2, az * d, 1.0, 0.2, roll, -2.0, 2.0)); ask(&format!("rod one side seam {az} roll {roll:.2}"), &rod, &pin(0.2, az * d, 1.0, 0.0, roll, 0.0, 2.0)); } }
    let _ = PI;
}
