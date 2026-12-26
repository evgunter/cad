//! Reviewer probe (claim 8): STEP text and counts of one-region bodies, to diff between two commits.
#![allow(warnings, clippy::all, clippy::pedantic)]
use core::f64::consts::PI;
use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};
use sweep::*;
fn poly(p: &[(f64, f64)]) -> ProfileLoop<f64> { ProfileLoop::polygon(p.iter().map(|&(x, y)| Point2::new(x, y)).collect::<Vec<_>>()) }
fn rect(x: f64, y: f64, w: f64, h: f64) -> ProfileLoop<f64> { poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]) }
fn disc(x: f64, y: f64, r: f64) -> ProfileLoop<f64> { bulge_loop(vec![(Point2::new(x - r, y), 1.0), (Point2::new(x + r, y), 1.0)]) }
fn main() {
    let tol = Tol::witness();
    let axis = || RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let cee = || poly(&[(0.0, 0.0), (3.0, 0.0), (3.0, 6.0), (0.0, 6.0), (0.0, 4.0), (1.0, 4.0), (1.0, 2.0), (0.0, 2.0)]);
    let ps: Vec<(&str, Vec<ProfileLoop<f64>>)> = vec![("plate", vec![rect(1.0, 0.0, 8.0, 6.0), rect(2.0, 1.0, 2.0, 2.0), disc(6.0, 3.0, 1.0)]), ("holes first", vec![disc(6.0, 3.0, 1.0), rect(1.0, 0.0, 8.0, 6.0), rect(2.0, 1.0, 2.0, 2.0)]), ("disc", vec![disc(4.0, 0.0, 1.0)]), ("ring", vec![disc(4.0, 0.0, 2.0), disc(4.0, 0.0, 1.0)]), ("cee", vec![cee(), rect(1.5, 0.5, 1.0, 1.0)])];
    for (n, ls) in ps {
        let vp = Profile::new(SketchPlane::xy(), ls).validate(tol).unwrap();
        let mut out = vec![("extrude", extrude(&vp, Extrusion::Distance { depth: 2.0, side: ExtrudeSide::Along, slide: Vec2::new(0.0, 0.0) }, tol).map(|e| e.body).map_err(|e| e.to_string())), ("against", extrude(&vp, Extrusion::Distance { depth: 2.0, side: ExtrudeSide::Against, slide: Vec2::new(0.0, 0.0) }, tol).map(|e| e.body).map_err(|e| e.to_string()))];
        for (w, r) in [("full", Revolution::Full), ("half", Revolution::Partial(PI)), ("-half", Revolution::Partial(-PI)), ("1", Revolution::Partial(1.0)), ("-1", Revolution::Partial(-1.0))] { out.push((w, revolve(&vp, axis(), r, tol).map(|e| e.body).map_err(|e| e.to_string()))); }
        out.push(("path", path_sweep(&vp, &[PathLeg::Line { length: 2.0 }, PathLeg::Turn { axis: RevolveAxis { origin: Point2::new(20.0, 0.0), dir: Vec2::new(0.0, 1.0) }, angle: 1.0 }], tol).map(|e| e.body).map_err(|e| e.to_string())));
        for (w, b) in out { println!("##### {n} / {w}"); match b { Err(e) => println!("REFUSED {e}"), Ok(b) => { println!("{:?}", b); } } }
    }
}
