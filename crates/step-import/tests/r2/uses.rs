//! What an opened body does afterwards: STEP out and back, cut, united,
//! moved, shelled again. Each answer is held to a volume identity.
use crate::*;

fn said(e: impl std::fmt::Display) -> String { e.to_string().replace(['\n', '\t'], " ").chars().take(230).collect() }

/// A box across the first corner of the rim, a little tilted.
fn tool(at: V, w: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let sq = vec![(Point2::new(-w, -w * 0.83), 0.0), (Point2::new(w * 1.07, -w * 0.83), 0.0), (Point2::new(w * 1.07, w * 0.91), 0.0), (Point2::new(-w, w * 0.91), 0.0)];
    let b = rest(prism(sq, 1.9 * w, tol)).unwrap();
    let m = RigidMotion::squared(Point3::new(at[0], at[1], at[2] - 0.87 * w), Vec3::new(0.05, 0.03, 1.0), Vec3::new(1.0, 0.31, 0.0));
    b.moved_by(&topo::Isometry::Proper(m), tol).unwrap()
}

#[test]
fn uses() {
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness();
    let fams = env("FAM", "P,R,V,H,S,C".to_string());
    let (seed, count, step): (u64, u64, u64) = (env("SEED", 0), env("COUNT", 5), env("STEP", 1));
    for fam in fams.split(',') {
        for s in (0..count).map(|i| seed + i * step) {
            let mut r = Rng(s.wrapping_mul(1_000_003) ^ u64::from(fam.as_bytes()[0]) << 40);
            let Ok(Ok((what, b))) = catch_unwind(AssertUnwindSafe(|| make(fam, &mut r, 1.0))) else { continue };
            let ch = charts(&b);
            // The highest flat face, or any.
            let top = ch.iter().filter(|g| matches!(b.face_surface(g[0]), Ok(Surface::Plane { .. })))
                .max_by_key(|g| { let Ok(Surface::Plane { frame }) = b.face_surface(g[0]) else { unreachable!() }; ((if fam == "V" { frame.origin().y } else { frame.origin().z }) * 1e7) as i64 }).cloned();
            let Some(faces) = top else { continue };
            let t = r.pick(&[1.0, 2.0]) * 1e-3;
            let Ok(Ok(cup)) = catch_unwind(AssertUnwindSafe(|| open(&b, t, &faces))) else { continue };
            let cup = cup.body;
            let Ok((v, pad)) = vol(&cup) else { println!("USE\t{fam}{s}\tvol\tFAIL\t{what}"); continue };
            let near = |a: f64, b: f64, p: f64| (a - b).abs() <= 1e-7 * v + p;
            let say = |op: &str, res: std::thread::Result<Result<bool, String>>| {
                let w = match res { Err(p) => format!("PANIC {}", p.downcast_ref::<String>().cloned().unwrap_or_default().replace('\n', " ")), Ok(Err(e)) => format!("REFUSED {e}"), Ok(Ok(true)) => "OK".into(), Ok(Ok(false)) => "WRONG".into() };
                println!("USE\t{fam}{s}\t{op}\t{w}\t{what} t{t}");
            };
            let run = |f: &dyn Fn() -> Result<bool, String>| catch_unwind(AssertUnwindSafe(f));
            say("mesh", run(&|| skin(&cup, 1e-5).map(|_| true)));
            say("step", run(&|| {
                let text = step_export::step_string(&cup, &step_export::StepOptions::default(), tol).map_err(|e| format!("export {}", said(e)))?;
                match step_import::import_step(&text, &step_import::ImportOptions::default(), tol).map_err(said)? {
                    step_import::StepImport::Solid { body, .. } => { let (w, q) = vol(&body)?; Ok(near(v, w, pad + q)) }
                    _ => Err("not a solid".into()),
                }
            }));
            say("move", run(&|| {
                let m = RigidMotion::squared(Point3::new(3.0, -8.0, 5.0), Vec3::new(0.3, 0.7, 0.2), Vec3::new(1.0, 0.0, 0.1));
                let c = cup.moved_by(&topo::Isometry::Proper(m), tol).map_err(|e| format!("{e:?}"))?;
                let (w, q) = vol(&c)?;
                let again = topo::validate_geometric(&c, tol).is_ok();
                Ok(near(v, w, pad + q) && again)
            }));
            say("shell again", run(&|| {
                let c = open(&cup, t / 5.0, &[]).map_err(said)?.body;
                let (w, _) = vol(&c)?; Ok(w > 0.0 && w < v && c.shells().count() == 2)
            }));
            // Where the rim is: the opened face's outline.
            let sb = skin(&b, 1e-5).unwrap();
            let first = sb.edges.iter().find(|(e, _)| {
                let rec = b.get_edge(**e).unwrap();
                let of = |he| { let l = b.get_half_edge(he).unwrap().parent_loop; b.get_loop(l).unwrap().face };
                faces.contains(&of(rec.he_plus)) || faces.contains(&of(rec.he_minus))
            }).map(|(_, l)| l.clone());
            let Some(line) = first else { continue };
            for (name, at) in [("corner", line[0]), ("side", line[line.len() / 2])] {
                let brick = tool(at, 2.6 * t);
                let vb = vol(&brick).unwrap().0;
                let read = |x: Result<topo::BooleanResult<f64>, topo::BooleanError>| -> Result<(f64, f64), String> { match x.map_err(said)?.body() { None => Ok((0.0, 0.0)), Some(b) => vol(&b.body) } };
                let clock = Instant::now();
                let both = run(&|| {
                    let (u, a) = read(topo::union(&cup, &brick, tol))?;
                    let (i, c) = read(topo::intersect(&cup, &brick, tol))?;
                    let (d, e) = read(topo::subtract(&cup, &brick, tol))?;
                    Ok(near(u + i, v + vb, pad + a + c) && near(d + i, v, pad + c + e))
                });
                let secs = clock.elapsed().as_secs_f64();
                say(&format!("boolean at {name} {secs:.2}s"), both);
            }
            for (name, n) in [("slanted", [0.4, 0.23, if fam == "V" { 0.3 } else { 1.0 }]), ("across", [1.0, 0.4, 0.3])] {
                say(&format!("cut {name}"), run(&|| {
                    let n = unit(n);
                    let plane = topo::SplitPlane { origin: Point3::new(line[0][0] + t * 0.3, line[0][1] + 0.2 * t, line[0][2] - t * 0.4), normal: UnitVec3::squared(Vec3::new(n[0], n[1], n[2])) };
                    let s = topo::split(&cup, &plane, tol).map_err(said)?;
                    let part = |p: &topo::SplitPart<f64>| match p { topo::SplitPart::Body(b) => vol(b), topo::SplitPart::Empty => Ok((0.0, 0.0)) };
                    let ((a, p), (b, q)) = (part(&s.above)?, part(&s.below)?);
                    Ok(near(a + b, v, pad + p + q))
                }));
            }
        }
    }
}
