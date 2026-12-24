#![allow(clippy::all)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane};
use std::panic::{catch_unwind, AssertUnwindSafe};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanResult};
type B = AtRestBody<f64>;
fn turn(b: &topo::Body<f64>, o: Point3<f64>, ax: Vec3<f64>, a: f64, t: Tol) -> topo::Body<f64> {
    topo::transform_rigid(b, &geom_core::test_support::rigid(&Affine3::rotation_about_axis(o, ax, a), t)).unwrap()
}
fn shift(b: &topo::Body<f64>, v: Vec3<f64>, t: Tol) -> topo::Body<f64> {
    topo::transform_rigid(b, &geom_core::test_support::rigid(&Affine3::translation(v), t)).unwrap()
}
fn vol(b: &B, t: Tol) -> Result<(f64, f64), String> {
    topo::mass_properties(b, t, topo::test_support::pinned_resolution(t))
        .map(|m| (m.enclosure.volume, m.enclosure.volume_pad))
        .map_err(|e| cut(format!("{e:?}")))
}
fn cut(s: String) -> String { s.chars().take(900).collect() }
fn run(r: impl FnOnce() -> Result<BooleanResult<f64>, topo::BooleanError>, t: Tol) -> Result<(Option<B>, f64, f64), String> {
    match catch_unwind(AssertUnwindSafe(r)) {
        Err(_) => Err("PANIC".into()),
        Ok(Err(e)) => Err(cut(format!("{e} ## {e:?}"))),
        Ok(Ok(BooleanResult::Body(o))) => {
            if let Err(e) = topo::validate_geometric(&o.body, t) { return Err(cut(format!("TIER3 {e:?}"))); }
            if let Err(e) = topo::validate_pseudomanifold(&o.body, o.contacts(), t) { return Err(cut(format!("TIER3' {e:?}"))); }
            let (v, p) = vol(&o.body, t).map_err(|e| format!("VOLUME {e}"))?;
            Ok((Some(o.body), v, p))
        }
        Ok(Ok(_)) => Ok((None, 0.0, 0.0)),
    }
}
fn sweep_it(seam: f64) {
    let t = Tol::witness();
    let e = t.eps();
    std::panic::set_hook(Box::new(|_| {}));
    let c = profile::circle(Point2::new(0.0, 0.0), 1.0, t).unwrap();
    let s = Profile::new(SketchPlane::yz(), vec![c.into()]).validate(t).unwrap();
    let pipe = extrude(&s, Extrusion::Distance { depth: 4.0, side: ExtrudeSide::Along }, t).unwrap().body;
    let pipe = finished("pipe", turn(&pipe, Point3::origin(), Vec3::new(1.0, 0.0, 0.0), seam, t), t);
    let (vp, _) = vol(&pipe, t).unwrap();
    let rect = |w: f64, l: f64| vec![(-w / 2.0, -l / 2.0), (w / 2.0, -l / 2.0), (w / 2.0, l / 2.0), (-w / 2.0, l / 2.0)];
    let tri = |w: f64, l: f64| vec![(0.0, 0.0), (l, 0.0), (l, w)];
    let mut shapes = vec![
        ("wide", rect(0.3, 0.4)), ("bar30e", rect(30.0 * e, 0.2)), ("bar30e-x", rect(0.2, 30.0 * e)),
        ("bar15e", rect(15.0 * e, 0.01)), ("tri24e", tri(24.0 * e, 60.0 * e)), ("tri14e", tri(14.0 * e, 1e-3)),
        ("mm", rect(0.001, 0.5)),
    ];
    shapes.push(("L", vec![(0.0, 0.0), (0.3, 0.0), (0.3, 20.0 * e), (20.0 * e, 20.0 * e), (20.0 * e, 0.3), (0.0, 0.3)]));
    let (mut ok, mut bad, mut refused) = (0, 0, 0);
    for (name, sh) in &shapes {
        for (ax, ay, az) in [(0.0, 0.0, 0.0), (0.3, 0.5, 0.0), (0.0, 0.0, 0.7), (0.9, -0.2, 0.4), (0.05, 1.2, 0.2)] {
            let o = Point3::new(2.0, 0.0, 0.0);
            let at: Vec<_> = sh.iter().map(|&(x, y)| (x + 2.0, y + 0.02)).collect();
            let mut b = topo::test_support::prism_z::<f64>(&at, 0.2, 1.7, t).body;
            b = turn(&b, o, Vec3::new(0.0, 0.0, 1.0), az, t);
            b = turn(&b, o, Vec3::new(1.0, 0.0, 0.0), ax, t);
            b = turn(&b, o, Vec3::new(0.0, 1.0, 0.0), ay, t);
            let bar = match catch_unwind(AssertUnwindSafe(|| finished("bar", b, t))) { Ok(b) => b, _ => { println!("{name} {ax},{ay},{az} BAR refused"); continue } };
            for (what, piece) in [("plug", run(|| topo::intersect(&bar, &pipe, t), t)), ("foot", run(|| topo::subtract(&bar, &pipe, t), t))] {
                let (piece, v) = match piece { Ok((Some(p), v, _)) => (p, v), Ok(_) => { println!("{name} {what} empty"); continue } Err(m) => { println!("{name} {ax},{ay},{az} {what} NOTBUILT {m}"); continue } };
                for (d, dv) in [("", Vec3::new(0.0, 0.0, 0.0)), ("+x.6e", Vec3::new(0.6 * e, 0.0, 0.0)), ("+y.6e", Vec3::new(0.0, 0.6 * e, 0.0))] {
                    let piece = if d.is_empty() { piece.clone() } else {
                        match catch_unwind(AssertUnwindSafe(|| finished("moved", shift(&piece, dv, t), t))) { Ok(b) => b, _ => continue } };
                    let inside = *(&what) == "plug";
                    let wants = [if inside { v } else { 0.0 }, if inside { v } else { 0.0 }, if inside { vp } else { vp + v }, if inside { vp } else { vp + v }, if inside { vp - v } else { vp }, if inside { 0.0 } else { v }];
                    let ops: [(&str, Box<dyn Fn() -> Result<BooleanResult<f64>, topo::BooleanError>>); 6] = [
                        ("pipe∩p", Box::new(|| topo::intersect(&pipe, &piece, t))), ("p∩pipe", Box::new(|| topo::intersect(&piece, &pipe, t))),
                        ("pipe∪p", Box::new(|| topo::union(&pipe, &piece, t))), ("p∪pipe", Box::new(|| topo::union(&piece, &pipe, t))),
                        ("pipe∖p", Box::new(|| topo::subtract(&pipe, &piece, t))), ("p∖pipe", Box::new(|| topo::subtract(&piece, &pipe, t)))];
                    for ((op, f), want) in ops.iter().zip(wants) {
                        let l = format!("{name} {ax},{ay},{az} {what}{d} {op}");
                        match run(|| f(), t) {
                            Ok((_, got, pad)) => {
                                let slack = pad + 1e-9 * v + 1e-14 * vp + if d.is_empty() { 0.0 } else { 8.0 * e };
                                if (got - want).abs() <= slack { ok += 1; println!("{l}: OK") } else { bad += 1; println!("{l}: WRONG {got} want {want} pad {pad}") }
                            }
                            Err(m) => { refused += 1; println!("{l}: REFUSED {m}") }
                        }
                    }
                }
            }
        }
    }
    println!("TOTAL ok {ok} wrong {bad} refused {refused}");
}
#[test] fn seam_a() { sweep_it(0.0) }
#[test] fn seam_b() { sweep_it(1.5707963267948966) }
#[test] fn seam_c() { sweep_it(3.3) }

#[test] fn shallow() {
    let t = Tol::witness(); let e = t.eps();
    std::panic::set_hook(Box::new(|_| {}));
    let c = profile::circle(Point2::new(0.0, 0.0), 1.0, t).unwrap();
    let s = Profile::new(SketchPlane::yz(), vec![c.into()]).validate(t).unwrap();
    let pipe = extrude(&s, Extrusion::Distance { depth: 4.0, side: ExtrudeSide::Along }, t).unwrap().body;
    let mut full = false;
    let (mut ok, mut bad, mut refused, mut nb) = (0, 0, 0, 0);
    for seam in [1.5707963267948966, 3.3] {
    let pipe = finished("pipe", turn(&pipe, Point3::origin(), Vec3::new(1.0, 0.0, 0.0), seam, t), t);
    let (vp, _) = vol(&pipe, t).unwrap();
    for a in [0.05, 0.01, 2e-3, 5e-4] { for a2 in [0.0, 1e-4, 1e-3] { for thick in [0.3, 1e-4, 40.0 * e] {
        // a slab whose lower face dips into the pipe's crest by h, its far end clear of the wall
        let o = Point3::new(2.0, 0.0, 1.0);
        let b = topo::test_support::prism_z::<f64>(&[(0.5, -0.4), (2.0, -0.4), (2.0, 0.4), (0.5, 0.4)], 1.0, 1.0 + thick, t).body;
        let b = turn(&turn(&b, o, Vec3::new(1.0, 0.0, 0.0), a2, t), o, Vec3::new(0.0, 1.0, 0.0), -a, t);
        let bar = match catch_unwind(AssertUnwindSafe(|| finished("bar", b, t))) { Ok(b) => b, _ => { nb += 1; continue } };
        for (what, piece) in [("plug", run(|| topo::intersect(&bar, &pipe, t), t)), ("foot", run(|| topo::subtract(&bar, &pipe, t), t))] {
            let (piece, v) = match piece { Ok((Some(p), v, _)) => (p, v), Ok(_) => { nb += 1; continue } Err(m) => { nb += 1; println!("{a} {a2} {thick} {what} NOTBUILT {m}"); continue } };
            for (d, dv) in [("0", [0.0, 0.0, 0.0]), ("+y", [0.0, 0.7 * e, 0.0]), ("-y", [0.0, -0.7 * e, 0.0]), ("-x", [-0.7 * e, 0.0, 0.0]), ("+z", [0.0, 0.0, 0.7 * e]), ("-z", [0.0, 0.0, -0.7 * e])] {
                let piece = match catch_unwind(AssertUnwindSafe(|| finished("moved", shift(&piece, Vec3::new(dv[0], dv[1], dv[2]), t), t))) { Ok(b) => b, _ => { nb += 1; continue } };
                let inside = what == "plug";
                for (op, r, want) in [("and", run(|| topo::intersect(&piece, &pipe, t), t), if inside { v } else { 0.0 }), ("or", run(|| topo::union(&pipe, &piece, t), t), if inside { vp } else { vp + v }), ("cut", run(|| topo::subtract(&pipe, &piece, t), t), if inside { vp - v } else { vp })] {
                    match r { Ok((_, got, pad)) => if (got - want).abs() <= pad + 1e-9 * v + 1e-14 * vp + 8.0 * e { ok += 1 } else { bad += 1; println!("{a} {a2} {thick} {what} {d} {op}: WRONG {got} want {want} pad {pad}") },
                        Err(m) => { refused += 1; println!("{a} {a2} {thick} {what} {d} {op}: REFUSED {m}"); if !full && m.contains("not a finished") { full = true; if let Err(x) = topo::union(&pipe, &piece, t) { println!("FULL {x}"); } } } }
                }
            }
        }
    }}}}
    println!("TOTAL ok {ok} wrong {bad} refused {refused} notbuilt {nb}");
}
#[test] fn thinnest_wall() {
    let t = Tol::witness();
    std::panic::set_hook(Box::new(|_| {}));
    for k in [1.0, 2.0, 5.0, 9.0, 11.0, 20.0] {
        let r = catch_unwind(AssertUnwindSafe(|| {
            let c = profile::circle(Point2::new(0.0, 0.0), k * t.eps(), t).map_err(|e| format!("circle {e:?}"))?;
            let s = Profile::new(SketchPlane::yz(), vec![c.into()]).validate(t).map_err(|e| format!("profile {e:?}"))?;
            extrude(&s, Extrusion::Distance { depth: 4.0, side: ExtrudeSide::Along }, t).map(|_| ()).map_err(|e| format!("extrude {e:?}"))
        }));
        println!("radius {k} eps: {}", cut(format!("{r:?}")));
    }
}
