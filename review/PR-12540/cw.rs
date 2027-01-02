//! Review driver. cw WALL x0,x1,y0,y1,z0,z1 [rx=ANG] [rz=ANG] [at=x,y,z] [out=F] [mv=x|y|z,POS,D]... [slab=z0,z1]
//! WALL: round | lens:W,K (sheared ellipse) | pea:D (peanut, 4 rows) | egg:E
#![allow(warnings, clippy::all)]
use geom::Surface;
use geom_core::{Affine3, Point3, Tol, Vec3, WorkAllowance};
use std::panic::{AssertUnwindSafe, catch_unwind};
use step_import::{ImportOptions, StepImport, import_step};
use topo::test_support::{barrel_solid, brick, straight_barrel, straight_wall};
use topo::{AtRestBody, Body, BooleanResult};
fn tol() -> Tol { Tol::witness() }
fn rest(b: &Body<f64>) -> AtRestBody<f64> { topo::test_support::finished("body", b.clone(), tol()) }
fn one(r: Result<BooleanResult<f64>, topo::BooleanError>) -> Body<f64> {
    match r { Ok(BooleanResult::Body(r)) => (*r.body).clone(), Ok(o) => panic!("no one body"), Err(e) => panic!("boolean: {e}") }
}
fn mv(b: &Body<f64>, a: &Affine3<f64>) -> Body<f64> {
    let a = geom_core::test_support::rigid(a, tol());
    topo::transform_rigid(&rest(b), &a).unwrap()
}
fn nums(s: &str) -> Vec<f64> { s.split(',').map(|x| x.parse().unwrap()).collect() }
fn wall(s: &str) -> Body<f64> {
    let (k, a) = s.split_once(':').unwrap_or((s, ""));
    let f: Box<dyn Fn(f64) -> (f64, f64)> = match k {
        "round" => return barrel_solid(&straight_barrel(), (0.2, 0.7), tol()),
        "lens" => { let a = nums(a); Box::new(move |t: f64| (a[0] * t.cos() + a[1] * t.sin(), t.sin())) }
        "pea" => { let a = nums(a); Box::new(move |t: f64| { let (s, c) = t.sin_cos(); (1.2 * c, 0.6 * s * (1.0 - a[0] * (1.0 - c * c).powi(2))) }) }
        _ => panic!("wall"),
    };
    let p: Vec<_> = (0..16).map(|i| f(f64::from(2 * i + 1) * std::f64::consts::PI / 16.0)).collect();
    let s = ((p[0].0 + p[15].0) / 2.0, (p[0].1 + p[15].1) / 2.0);
    let mut c = [(0.0, 0.0); 18];
    c[0] = s; c[17] = s; c[1..17].copy_from_slice(&p);
    barrel_solid(&straight_wall(&c), (0.2, 0.7), tol())
}
fn census(b: &AtRestBody<f64>) -> String { let c = topo::test_support::arena_counts(b); format!("{}/{}/{}/{}/{}", c.solids, c.shells, c.faces, c.edges, c.vertices) }
fn vol(b: &AtRestBody<f64>) -> f64 { topo::test_support::volume_at("v", b, tol(), 1e-6).volume }
fn say(s: String) -> String { s.replace(['\n', '\t'], " ").chars().take(260).collect() }
fn msg(e: Box<dyn std::any::Any + Send>) -> String { e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default() }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    let x = nums(&a[2]);
    let made = catch_unwind(AssertUnwindSafe(|| {
        if let Some(n) = a[1].strip_prefix("ball:").map(nums) {
            // ball:R,BORE,OFFX,OFFY
            use sweep::test_support as ts;
            let ball = ts::ball_poled_z(n[0], Vec3::new(0.0, 0.0, 0.0), tol());
            let y = n.get(3).copied().unwrap_or(0.0);
            let round = [n[2] - n[1], n[2] + n[1]].map(|x| (geom_core::Point2::new(x, y), 1.0));
            let rod = ts::prism_at(round.to_vec(), -2.0 * n[0], 4.0 * n[0], tol());
            return one(topo::subtract(&rest(&ball), &rest(&rod), tol()));
        }
        let mut b = brick((x[0], x[1]), (x[2], x[3]), (x[4], x[5]), tol());
        for o in &a[3..] { let Some((k, v)) = o.split_once('=') else { continue };
            let o0 = Point3::origin();
            match k {
                "rx" => b = mv(&b, &Affine3::rotation_about_axis(o0, Vec3::unit_x(), v.parse().unwrap())),
                "ry" => b = mv(&b, &Affine3::rotation_about_axis(o0, Vec3::unit_y(), v.parse().unwrap())),
                "rz" => b = mv(&b, &Affine3::rotation_about_axis(o0, Vec3::unit_z(), v.parse().unwrap())),
                "at" => { let n = nums(v); b = mv(&b, &Affine3::translation(Vec3::new(n[0], n[1], n[2]))) }
                _ => {} } }
        let c = one(topo::intersect(&rest(&wall(&a[1])), &rest(&b), tol()));
        match a[3..].iter().find_map(|o| o.strip_prefix("slab=")) { None => c, Some(v) => { let n = nums(v);
            one(topo::intersect(&rest(&c), &rest(&brick((-3., 3.), (-3., 3.), (n[0], n[1]), tol())), tol())) } }
    }));
    let body = match made { Ok(b) => rest(&b), Err(e) => { println!("KERNEL {}", say(msg(e))); return } };
    println!("BUILT {} v={:.12}", census(&body), vol(&body));
    for o in &a[3..] { let Some((k, v)) = o.split_once('=') else { continue }; match k {
        "out" => {
            let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol()).unwrap();
            std::fs::write(v, &text).unwrap();
            let r = catch_unwind(AssertUnwindSafe(|| import_step(text, &ImportOptions::default(), tol())));
            match r { Ok(Ok(StepImport::Solid { body: b, .. })) => { let b = rest(&b.into_body()); println!("READ {} v={:.12} dv={:.1e}", census(&b), vol(&b), vol(&b) - vol(&body)) }
                Ok(Ok(_)) => println!("OTHER"), Ok(Err(e)) => println!("ERR {}", say(e.render())), Err(e) => println!("PANIC {}", say(msg(e))) }
        }
        "mv" => { let n = v.split(',').collect::<Vec<_>>(); let (pos, d): (f64, f64) = (n[1].parse().unwrap(), n[2].parse().unwrap());
            let of = |p: Vec3<f64>| match n[0] { "x" => p.x, "y" => p.y, _ => p.z };
            let mut b = (*body).clone();
            let Some(f) = b.faces().map(|(f, _)| f).find(|&f| matches!(b.face_surface(f), Ok(Surface::Plane { frame, .. }) if of(frame.axis()).abs() > 0.99 && (of(frame.origin() - Point3::origin()) - pos).abs() < 1e-9)) else { println!("MV no face"); continue };
            let r = catch_unwind(AssertUnwindSafe(|| topo::replace_face_offset(&mut b, f, d, tol(), WorkAllowance::ONE).map(|_| ()).map_err(|e| format!("{e}"))));
            match r { Ok(Ok(())) => match catch_unwind(AssertUnwindSafe(|| { let r = rest(&b); (census(&r), vol(&r)) })) { Ok((c, w)) => println!("MV {v} {c} v={w:.12}"), Err(e) => println!("MV {v} NOT-AT-REST {}", say(msg(e))) },
                Ok(Err(e)) => println!("MV {v} ERR {}", say(e)), Err(e) => println!("MV {v} PANIC {}", say(msg(e))) }
        }
        _ => {} } }
}
