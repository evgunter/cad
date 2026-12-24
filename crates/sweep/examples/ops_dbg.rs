//! PROBE: `ops_dbg <0..5 | d1 d2 d3>`: the donut O with the moved ball B under one op, or with itself placed.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve, test_support::finished};
use topo::clearance::{Budgets, Embedding, embedded};
fn main() {
    let tol = Tol::witness();
    let a = std::env::args().nth(1).unwrap();
    let axis = || RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let spin = |v: Vec<(Point2<f64>, f64)>| revolve(&Profile::new(SketchPlane::xy(), vec![bulge_loop(v)]).validate(tol).unwrap(), axis(), Revolution::Full, tol).unwrap().body.into_body();
    let ball = spin(vec![(Point2::new(0.0, -0.5), 1.0), (Point2::new(0.0, 0.5), 0.0)]);
    let donut = spin(vec![(Point2::new(0.6, -0.2), 1.0), (Point2::new(0.6, 0.2), 1.0)]);
    let place = |b: &topo::Body<f64>, about: Vec3<f64>, angle: f64, by: Vec3<f64>| {
        let r = Affine3::rotation_about_axis(Point3::origin(), about, angle);
        topo::transform_rigid(b, &geom_core::test_support::rigid(&Affine3::from_parts(r.linear, r.translation + by), tol)).unwrap()
    };
    let far = (Vec3::new(0.3, 1.0, 0.2), 1.1, Vec3::new(0.42, -0.15, 0.3));
    let other = match a.as_str() {
        "d1" => place(&donut, Vec3::unit_x(), 1.570_796_3, Vec3::new(0.3, 0.2, 0.1)),
        "d2" => place(&donut, Vec3::unit_x(), 0.7, Vec3::new(0.1, 0.35, 0.2)),
        "d3" => place(&donut, far.0.normalize(), far.1, far.2),
        _ => place(&ball, far.0, far.1, far.2),
    };
    let (o, b) = (finished("d", donut, tol), finished("b", other, tol));
    let t = std::time::Instant::now();
    let got = match a.as_str() {
        "1" => topo::intersect(&o, &b, tol), "2" => topo::subtract(&o, &b, tol), "3" => topo::union(&b, &o, tol),
        "4" => topo::intersect(&b, &o, tol), "5" => topo::subtract(&b, &o, tol), _ => topo::union(&o, &b, tol),
    };
    let Ok(topo::BooleanResult::Body(out)) = got else { println!("{a}: no body: {got:?}"); return };
    let body = out.body.into_body();
    println!("{a}: built in {:.0?}", t.elapsed());
    let g = topo::geometric(&body, tol).unwrap();
    let ask = |f| embedded(&g, f, Band::linear(tol).unwrap(), Budgets { max_cell_pairs: 1 << 16, ..Budgets::MIN_SEPARATION });
    for (solid, _) in body.solids() {
        let faces = body.faces_of_solid(solid).unwrap();
        let r = ask(faces.clone());
        let whole = matches!(r.verdict, Embedding::Embedded);
        println!("{a} ALL {} faces: {} splits {}", faces.len(), r.receipt.splits, if whole { "Embedded".into() } else { format!("{:?}", r.verdict).chars().take(230).collect::<String>() });
        if whole && std::env::var_os("PAIRS").is_none() { continue; }
        for (i, &x) in faces.iter().enumerate() { for &y in &faces[i + 1..] {
            let r = ask(vec![x, y]);
            if !matches!(r.verdict, Embedding::Embedded) { println!("  {x:?} {y:?}: {} splits {}", r.receipt.splits, format!("{:?}", r.verdict).chars().take(200).collect::<String>()); }
        } }
    }
}
