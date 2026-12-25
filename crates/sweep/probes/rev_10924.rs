//! Review probe for PR 10924 (never merged): everyday junctions united under the head's end window and the merge base's.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::restriction)]
use geom_brep::curve_face::end_root::REV;
use geom_core::{Point2, Tol};
use std::f64::consts::PI;
use std::sync::atomic::Ordering::Relaxed;
use sweep::Revolution;
use sweep::test_support::{extruded, finished, try_revolved_about_y_at};
use topo::{AtRestBody, BooleanResult};

type V = Vec<(Point2<f64>, f64)>;
fn p(x: f64, y: f64, b: f64) -> (Point2<f64>, f64) { (Point2::new(x, y), b) }
fn rev(v: V, r: Revolution<f64>) -> AtRestBody<f64> {
    let t = Tol::witness();
    finished("b", try_revolved_about_y_at(v, r, t).unwrap(), t)
}
fn rod(r: f64, l: f64) -> AtRestBody<f64> { rev(vec![p(0., -l, 0.), p(r, -l, 0.), p(r, 0., 0.), p(0., 0., 0.)], Revolution::Full) }
fn said(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> String {
    [(a, b), (b, a)].map(|(x, y)| match topo::union(x, y, Tol::witness()) {
        Ok(BooleanResult::Body(bb)) => format!("built {}", bb.body.solids().count()),
        Ok(_) => "other".into(),
        Err(e) => format!("{:?} {}", e.kind(), e.to_string().chars().take(110).collect::<String>()),
    }).join(" | ")
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let eps = Tol::witness().eps();
    let start = std::time::Instant::now();
    let (mut n, mut differ, mut built) = (0, 0, 0);
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let mut go = |what: String, make: &dyn Fn() -> (AtRestBody<f64>, AtRestBody<f64>)| {
        let Ok((a, b)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(make)) else { println!("no operands: {what}"); return };
        let mut ask = |m| { REV.store(m, Relaxed); std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| said(&a, &b))).unwrap_or("panic".into()) };
        let (old, new) = (ask(100), ask(0));
        n += 1;
        if new == "built 1 | built 1" { built += 1; } else { *seen.entry(format!("{}: {new}", what.split(' ').next().unwrap())).or_default() += 1; }
        if old != new { differ += 1; println!("DIFFERS {what}\n   base {old}\n   head {new}"); }
    };
    let q = (PI / 8.0).tan();
    // the centre of a ball above the cap by `x` band zeros: its meridian runs a quarter turn and `x·eps/r`
    for r in [1.0, 0.037] {
        for x in [-3.0, 0.5, 1.5, 3.0, 9.0, 12.0, 40.0] {
            go(format!("lifted-ball r={r} x={x}"), &|| {
                let d = x * eps;
                let rim = (r * r - d * d).sqrt();
                let turn = PI / 2.0 + (d / r).asin();
                (rod(rim, 2.0 * r), rev(vec![p(0., 0., 0.), p(rim, 0., (turn / 4.0).tan()), p(0., d + r, 0.)], Revolution::Full))
            });
        }
    }
    for e in -6..=6 {
        for f in [1.0, 1.7320508, 7.3 / 3.0] {
            let r = f * 10f64.powf(e as f64 / 2.0);
            if r > 1.2e3 { continue; }
            go(format!("ball r={r:e}"), &|| (rod(r, 1.3 * r), rev(vec![p(0., 0., 0.), p(r, 0., q), p(0., r, 0.)], Revolution::Full)));
            let rho = 0.5 * r;
            go(format!("bell r={r:e}"), &|| (rod(r, 1.3 * r), rev(vec![p(0., 0., 0.), p(r, 0., -q), p(r + rho, rho, 0.), p(0., rho, 0.)], Revolution::Full)));
            let rho = 1.1 * r;
            go(format!("flare r={r:e}"), &|| (rod(r, 1.3 * r), rev(vec![p(0., 0., 0.), p(r, 0., -q), p(r + rho, rho, 0.), p(0., rho, 0.)], Revolution::Full)));
            let c = 0.2 * r;
            go(format!("rounded-end r={r:e}"), &|| (rod(r, 1.3 * r), rev(vec![p(0., 0., 0.), p(r, 0., q), p(r - c, c, 0.), p(0., c, 0.)], Revolution::Full)));
            let bend = 3.0 * r;
            go(format!("elbow r={r:e}"), &|| {
                let t = Tol::witness();
                let disc = || vec![p(bend - r, 0., 1.0), p(bend + r, 0., 1.0)];
                (finished("rod", extruded(profile::SketchPlane::xy(), vec![profile::test_support::bulge_loop(disc())], 2.0 * r, t), t), rev(disc(), Revolution::Partial(PI / 2.0)))
            });
        }
        if start.elapsed().as_secs() > 240 { println!("cut short at e={e}"); break; }
    }
    println!("eps {eps:e}: {n} poses, {built} built in both orders on the head, {differ} answered otherwise than the base, {:?}\n{seen:#?}", start.elapsed());
}
