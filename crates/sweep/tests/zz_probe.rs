//! A line into an arc it is drawn tangent to, corners typed to 4 to 9 decimals, extruded: counts by outcome. A scan, not a gate.
#![allow(clippy::all, unused_imports, dead_code)]
use geom_core::{Arc2, Band, Point2, Tol};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::validate_geometric;
/// The line `l` long, the arc of radius `r` through `s` radians, and two
/// lines home, turned by `turn` and typed to `decimals`. The arc keeps
/// its radius and runs through its typed ends.
fn typed(l: f64, r: f64, s: f64, turn: f64, decimals: i32) -> Profile<f64> {
    let corners = [
        (0.0, 0.0),
        (0.0, l),
        (r * s.cos() - r, l + r * s.sin()),
        (r * s.cos() - r - 0.3, 0.0),
    ]
    .map(|(x, y): (f64, f64)| {
        let (sin, cos) = turn.sin_cos();
        let places = 10_f64.powi(decimals);
        let to = |v: f64| (v * places).round() / places;
        Point2::new(to(x * cos - y * sin), to(x * sin + y * cos))
    });
    let [a, p, q, z] = corners;
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    let chord = dx.hypot(dy);
    let off = (r * r - chord * chord / 4.0).sqrt();
    let arc = Arc2 {
        centre: Point2::new(
            f64::midpoint(p.x, q.x) - dy / chord * off,
            f64::midpoint(p.y, q.y) + dx / chord * off,
        ),
        radius: r,
        sweep: 2.0 * (chord / 2.0 / r).asin(),
    };
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (a, Segment::Line),
            (p, Segment::Arc(arc)),
            (q, Segment::Line),
            (z, Segment::Line),
        ])],
    )
}


#[test]
fn table() {
    let tol = Tol::witness();
    for d in [4, 5, 6, 7, 8, 9] {
        let (mut n, mut inval, mut ok, mut bad) = (0, 0, 0, 0);
        let mut why = std::collections::BTreeMap::<String, usize>::new();
        let mut ex = vec![];
        for l in [0.05, 0.2, 1.0] { for r in [0.02, 0.05, 0.2, 1.0, 5.0] { for s in [0.3, 0.7, 1.2] { for turn in [0.0, 0.3, 0.7, 1.1] {
            n += 1;
            let p = typed(l, r, s, turn, d);
            let v = match p.validate(tol) { Ok(v) => v, Err(_) => { inval += 1; continue } };
            match extrude(&v, Extrusion::Distance { depth: 0.5, side: ExtrudeSide::Along }, tol) {
                Ok(b) => if validate_geometric(&b.body, tol).is_ok() { ok += 1 } else { bad += 1 },
                Err(e) => { let k = format!("{e:?}"); let k = k.split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string(); *why.entry(k).or_default() += 1; if ex.len() < 4 { ex.push((l, r, s, turn)); } }
            }
        }}}}
        println!("TABLE decimals {d}: {n} sketches, profile refused {inval}, sound {ok}, unsound {bad}, refused {why:?} e.g. {ex:?}");
    }
}
