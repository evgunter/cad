//! MEASUREMENT ONLY: the faces of the short-arc operands (STRIP2).
use core::f64::consts::{PI, TAU};
use geom_core::{Point2, Tol};
use geom_core::Arc2;
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
fn rim(c: (f64, f64), r: f64, az: &[f64]) -> profile::ProfileLoop<f64> {
    RawLoop::new(az.iter().enumerate().map(|(k, &a)| {
        let next = az.get(k + 1).copied().unwrap_or(az[0] + TAU);
        (Point2::new(c.0 + r * a.cos(), c.1 + r * a.sin()), Segment::Arc(Arc2 { centre: Point2::new(c.0, c.1), radius: r, sweep: next - a }))
    }))
}
fn main() {
    let tol = Tol::witness();
    for (what, c, r, az) in [
        ("review3 / crescent both s=1e-5: boss", (0.0, 0.0), 0.3, vec![-1e-5, 0.0, 1e-5, PI]),
        ("crescent s=1e-5: hole rim", (0.2, 0.0), 0.1, vec![-3e-5, 0.0, 3e-5, PI]),
        ("s=1e-4 boss", (0.0, 0.0), 0.3, vec![-1e-4, 0.0, 1e-4, PI]),
        ("s=1e-6 boss", (0.0, 0.0), 0.3, vec![-1e-6, 0.0, 1e-6, PI]),
        ("s=1e-6 boss swapped", (0.2, 0.0), 0.1, vec![-3e-6, 0.0, 3e-6, PI]),
        ("s=3e-7 boss", (0.0, 0.0), 0.3, vec![-3e-7, 0.0, 3e-7, PI]),
        ("s=1e-5 span", (0.0, 0.0), 0.3, vec![-1e-5, 1e-5, PI]),
        ("one side", (0.0, 0.0), 0.3, vec![0.0, 1e-5, PI]),
    ] {
        eprintln!("== {what} eps {:e}", tol.eps());
        let p = match Profile::new(SketchPlane::<f64>::xy(), vec![rim(c, r, &az)]).validate(tol) { Ok(p) => p, Err(_) => { eprintln!("  unprofiled"); continue } };
        let b = extrude(&p, Extrusion::Distance { depth: 1.0, side: ExtrudeSide::Along }, tol).unwrap().body;
        for (k, f) in b.faces() {
            eprintln!("  face {k:?} {}", format!("{:?}", b.get_surface(f.surface).unwrap()).chars().take(60).collect::<String>());
        }
        for (k, e) in b.edges() {
            let c = b.get_curve_geom(e.curve).and_then(|c| c.certified()).unwrap();
            let (curve, [lo, hi]) = (c.carrier(), [c.params().0, c.params().1]);
            let (p, q) = (curve.eval(lo), curve.eval(hi));
            eprintln!("  edge {k:?} {:.12e},{:.12e},{:.1} -> {:.12e},{:.12e},{:.1} {}", p.x, p.y, p.z, q.x, q.y, q.z, format!("{curve:?}").chars().take(8).collect::<String>());
        }
    }
}
