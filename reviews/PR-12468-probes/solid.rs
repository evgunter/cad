//! Solids from long outlines, through `pncad` alone.
use pncad::authoring::{p2, p3, real, validated};
use pncad::geom_core::{RigidMotion, Tol};
use pncad::prelude::*;
use pncad::profile::{ArcSide, AtX, AtY, ClosedLoop, PathError, SketchPlane, Sweep};
type L = Result<ClosedLoop<f64>, PathError<f64>>;
fn t() -> Tol { Tol::witness() }
fn res() -> pncad::topo::Question<f64> { pncad::topo::Settle::Resolution(pncad::quantity::Length::from_meters(1.024e-6)).within(pncad::topo::Budget::readings(65536.0)) }
fn cut(s: String) -> String { s.replace('\n', " ").chars().take(230).collect() }
fn solid(lp: ClosedLoop<f64>, z: f64, h: f64) -> Result<AtRestBody<f64>, String> {
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3::<f64>(0.0, 0.0, z)));
    let p = validated(plane, vec![lp.into()], t()).map_err(|e| cut(format!("validate: {e:?}")))?;
    extrude(&p, Extrusion::straight(real(h), ExtrudeSide::Along), t()).map(|b| b.body).map_err(|e| cut(format!("extrude: {e:?}")))
}
fn volume(b: &AtRestBody<f64>) -> Result<f64, String> {
    mass_properties(b, t(), res()).map(|m| m.enclosure.volume).map_err(|e| cut(format!("mass: {e:?}")))
}
/// A plot drawn from its far corner: a 850 m side to the origin, `n` legs of
/// `step` along a fall of `slope`, on to a written height, down and home.
fn plot(x0: f64, n: usize, step: f64, slope: f64, top: f64) -> L {
    let d = (2.0 * x0 * x0).sqrt();
    let mut p = start(p2(-x0, -x0)).toward(1.0, 1.0, t())?.line(d, t())?.toward(1.0, slope, t())?.line(step, t())?;
    for _ in 1..n { p = p.tangent().line(step, t())?; }
    p.tangent().line_to(AtY(top), t())?.toward(0.0, -1.0, t())?.line_to(AtY(-3.0), t())?.line_to(Start, t())
}
fn rect(x0: f64, x1: f64, y0: f64, y1: f64) -> L {
    start(p2(x0, y0)).line_to(p2(x1, y0), t())?.line_to(p2(x1, y1), t())?.line_to(p2(x0, y1), t())?.line_to(Start, t())
}
/// A road edge: `n` arcs on a radius, drawn from y = 600, and home round its back.
fn road(n: usize, r: f64, a: f64) -> L {
    let s = Sweep { r, side: ArcSide::Left, angle: a };
    let mut p = start(p2(-50.0, 600.037)).toward(1.0, 0.0, t())?.arc_to(s, t())?;
    for _ in 1..n { p = p.tangent().arc_to(s, t())?; }
    p.toward(0.0, 1.0, t())?.line_to(AtY(700.0), t())?.toward(-1.0, 0.0, t())?.line_to(AtX(-50.0), t())?.line_to(Start, t())
}
/// A long drain, 1:200 both ways, folded by turns.
fn drain(y0: f64, n: usize) -> L {
    let f = 0.005_f64;
    let mut p = start(p2(0.0, y0)).angle(-f, t())?.line(40.0, t())?;
    for k in 1..n { p = p.turn(if k % 2 == 0 { -2e-3 } else { 2e-3 }, t())?.line(10.0, t())?; }
    p.toward(0.0, -1.0, t())?.line_to(AtY(y0 - 20.0), t())?.toward(-1.0, 0.0, t())?.line_to(AtX(0.0), t())?.line_to(Start, t())
}
/// A keyhole slot: swept half-turns and lengths, filleted tab
fn slot(x: f64) -> L {
    let h = Sweep { r: 2.5, side: ArcSide::Left, angle: core::f64::consts::PI };
    start(p2(x, 0.0)).toward(1.0, 0.0, t())?.line(12.0, t())?.tangent().arc_to(h, t())?.tangent().line(24.0, t())?.tangent().arc_to(h, t())?.tangent().line_to(Start.arrives_tangent(), t())
}
/// a leg end filleted after many lengths
fn tabbed(x: f64, y: f64) -> L {
    let mut p = start(p2(x, y)).toward(1.0, 0.0, t())?.line(1.0, t())?;
    for _ in 0..20 { p = p.turn(core::f64::consts::FRAC_PI_2, t())?.line(0.5, t())?.turn(-core::f64::consts::FRAC_PI_2, t())?.line(0.5, t())?; }
    p.tangent().fillet(0.5, t())?.toward(0.0, -1.0, t())?.at(p2(x + 14.0, y), t())?.line(8.0, t())?.line_to(Start, t())
}
fn main() {
    println!("eps {:e}", t().eps());
    let show = |w: &str, l: L| match l {
        Err(e) => println!("{w}: refused {}", cut(format!("{e}"))),
        Ok(l) => match solid(l, 0.0, 1.0).and_then(|b| volume(&b)) { Ok(v) => println!("{w}: V {v:.12}"), Err(e) => println!("{w}: {e}") },
    };
    show("road 40x0.5m r900", road(40, 900.0, 0.5 / 900.0));
    show("road 100x0.5m r900", road(100, 900.0, 0.5 / 900.0));
    show("drain 600", drain(600.037, 12));
    show("drain 0", drain(0.0, 12));
    show("slot 0", slot(0.0));
    show("slot 600", slot(600.037));
    show("tab 0", tabbed(0.0, 0.0));
    show("tab 600", tabbed(600.037, 600.037));
    // the plot, and the neighbour whose west wall is where the written numbers put the plot's east wall
    for (n, step, slope, top) in [(20usize, 0.05, 1e-4, 0.002), (100, 0.05, 1e-4, 0.002), (200, 0.05, 1e-4, 0.002), (200, 0.01, 1e-3, 0.01)] {
        let x0 = 600.037;
        // exact: from the corner (the diagonal's end is the f64 length's, added in the test's reference)
        let d = (2.0_f64 * x0 * x0).sqrt();
        let (sq, sr) = (d * core::f64::consts::FRAC_1_SQRT_2, 0.0);
        let _ = (sq, sr);
        let east: f64 = std::env::var(format!("EAST{n}_{step}")).unwrap().parse().unwrap();
        let w = format!("plot {n}x{step} at {slope:e}");
        let a = match plot(x0, n, step, slope, top) { Ok(l) => l, Err(e) => { println!("{w}: refused {}", cut(format!("{e}"))); continue } };
        let corner = a.loop_.vertices()[n + 2];
        print!("{w}: corner {:.2e} m ({:.1} eps) off; ", corner.x - east, (corner.x - east) / t().eps());
        let b = solid(rect(east, east + 5.0, -2.0, -1.0).unwrap(), 0.0, 1.0).unwrap();
        match solid(a, 0.0, 1.0) {
            Err(e) => println!("{e}"),
            Ok(a) => match union(&a, &b, t()) {
                Err(e) => println!("union refused {}", cut(format!("{e}"))),
                Ok(BooleanResult::Body(r)) => println!("union: {} solid(s), {} faces", r.body.solids().count(), r.body.faces().count()),
                Ok(_) => println!("union: no body"),
            },
        }
    }
}
