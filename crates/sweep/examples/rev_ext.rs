use geom_core::{Point2, Tol};
use profile::*;
use std::f64::consts::PI;
fn main() {
    let tol = Tol::witness(); let eps = tol.eps(); let p = Point2::new;
    let go = |what: String, st: Vec<Step<f64>>| {
        let lp = match replay(&st, tol) { Ok(l) => l, Err(e) => { println!("{what}: replay {e}"); return } };
        let v = match ConstructedProfile::new(SketchPlane::xy(), vec![lp]).validate(tol) { Ok(v) => v, Err(e) => { println!("{what}: validate {}", e.to_string().chars().take(160).collect::<String>()); return } };
        match sweep::extrude(&v, sweep::Extrusion::Distance { depth: 1.0, side: sweep::ExtrudeSide::Along }, tol) {
            Ok(b) => { let body = topo::test_support::finished(&what, b.body.clone(), tol); println!("{what}: BUILT faces {} edges {}", body.faces().count(), body.edges().count()); }
            Err(e) => println!("{what}: extrude refuses {}", e.to_string().chars().take(200).collect::<String>()) }
    };
    for c in [0.5, 1e-2, 1e-3, 1e-4] { for k in [0.0, 0.5, 0.95] {
        let half = (c / 2.0f64).asin(); let sw = 2.0 * half; let tilt = k * eps / c; let rest = 2.0 * PI - sw - 2.0 * tilt;
        go(format!("two-arc chord {c} slack {k}"), vec![Step::At(p(0.0, 0.0)), Step::Toward { dx: 1.0, dy: 0.0 }, Step::ArcTo(ArcData::Sweep { r: 1.0, side: ArcSide::Left, angle: sw }), Step::Tangent, Step::ArcTo(ArcData::Bulge { target: Target::StartArriving, b: (rest / 4.0).tan() })]);
    } }
    // three pieces: short arc continued by an arc of a slack circle, then a chord home
    for c in [0.5, 1e-2, 1e-3] { for k in [0.0, 0.5, 0.95] {
        let sw = 2.0 * (c / 2.0f64).asin(); let e = p(sw.sin(), 1.0 - sw.cos());
        let th = sw + k * eps / c; // leaves e at th, radius r, quarter
        let r = 1.0; let ctr = p(e.x - th.sin() * r, e.y + th.cos() * r); let t2 = th + PI / 2.0;
        let q = p(ctr.x + t2.sin() * r, ctr.y - t2.cos() * r);
        go(format!("run of two arcs chord {c} slack {k}"), vec![Step::At(p(0.0, 0.0)), Step::ArcTo(ArcData::Center { c: p(0.0, 1.0), winding: ArcSweep::Ccw, target: Target::Point(e) }), Step::Tangent, Step::ArcTo(ArcData::Center { c: ctr, winding: ArcSweep::Ccw, target: Target::Point(q) }), Step::LineTo(Target::Point(p(-1.0, 0.5))), Step::LineTo(Target::Start)]);
        go(format!("line then slack arc, line {c} slack {k}"), vec![Step::At(p(0.0, 0.0)), Step::LineTo(Target::Point(p(c, 0.0))), Step::Tangent, Step::ArcTo({ let th = k * eps / c; let ct = p(c - th.sin(), th.cos()); ArcData::Center { c: ct, winding: ArcSweep::Ccw, target: Target::Point(p(ct.x + th.cos(), ct.y + th.sin())) } }), Step::LineTo(Target::Point(p(-1.0, 1.5))), Step::LineTo(Target::Start)]);
    } }
}
