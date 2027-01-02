//! A bar laid level across a slightly tapered shaft, sunk or clear by a
//! multiple of the band's zero: each op's answer and the geometry held, one
//! line a record, judged by `probe/rv-12440/judge.py`.
//!
//! `rv12440_solids <seed> <poses a half decade> <frame> <sunk|clear> [lo] [hi]`
//! (`lo..hi`: half decades from 1e-6). `CAD_TOLERANCE_EPS` sets the band.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, missing_docs)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{brick, finished, revolved_about_y};
use test_utils::fuzz::Rng;
use topo::{AtRestBody, BooleanError, BooleanResult, intersect, subtract, union};

type Fin = AtRestBody<f64>;

fn said(p: Box<dyn std::any::Any + Send>) -> String {
    let text = p
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default();
    text.chars().take(160).map(|c| if c == '"' || c == '\n' || c == '\\' { '\'' } else { c }).collect()
}

fn moved(body: &Fin, by: &Affine3<f64>, tol: Tol) -> Result<Fin, String> {
    let by = geom_core::test_support::rigid(by, tol);
    let body = topo::transform_rigid(body, &by).map_err(|e| format!("{e:?}").chars().take(60).collect::<String>())?;
    Ok(finished("moved", body, tol))
}

fn points(body: &Fin) -> String {
    let at: Vec<_> = body.vertex_points().map(|(_, p)| format!("[{:e},{:e},{:e}]", p.x, p.y, p.z)).collect();
    format!("[{}]", at.join(","))
}

fn measured(body: &Fin, tol: Tol) -> String {
    let asked = topo::test_support::resolution::<f64>(tol.eps());
    match catch_unwind(AssertUnwindSafe(|| topo::mass_properties(body, tol, asked))) {
        Ok(Ok(m)) => format!(
            "\"vol\":{:e},\"pad\":{:e},\"area\":{:e}",
            m.enclosure.volume, m.enclosure.volume_pad, m.enclosure.surface_area
        ),
        Ok(Err(e)) => format!("\"novol\":\"{}\"", said(Box::new(format!("{e:?}")))),
        Err(p) => format!("\"novol\":\"panic {}\"", said(p)),
    }
}

fn told(run: std::thread::Result<Result<BooleanResult<f64>, BooleanError>>, tol: Tol) -> String {
    match run {
        Err(p) => format!("\"is\":\"panic\",\"why\":\"{}\"", said(p)),
        Ok(Err(e)) => {
            let text = format!("{e:?}");
            let name: String = text.chars().take_while(|c| c.is_alphanumeric()).collect();
            format!("\"is\":\"refused\",\"why\":\"{name}\",\"text\":\"{}\"", said(Box::new(text)))
        }
        Ok(Ok(BooleanResult::Empty)) => "\"is\":\"empty\"".into(),
        Ok(Ok(BooleanResult::Body(b))) => format!(
            "\"is\":\"body\",\"solids\":{},\"faces\":{},\"at\":{},{}",
            b.body.solids().count(),
            b.body.faces().count(),
            points(&b.body),
            measured(&b.body, tol)
        ),
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| ()));
    let arg: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = arg[0].parse().unwrap();
    let count: usize = arg[1].parse().unwrap();
    let (frame, sunk) = (arg[2].as_str(), arg[3] == "sunk");
    let lo: usize = arg.get(4).map_or(0, |s| s.parse().unwrap());
    let hi: usize = arg.get(5).map_or(8, |s| s.parse().unwrap());
    let tol = Tol::witness();
    let eps = tol.eps();
    for half in lo..hi {
        for k in 0..count {
            let mut rng = Rng::from_seed(seed ^ ((half as u64) << 32) ^ ((k as u64) << 8) ^ u64::from(sunk));
            for _ in 0..4 { rng.next_u64(); }
            let from = 1e-6 * 10f64.powf(half as f64 / 2.0);
            let slope = rng.log_uniform(from, from * 10f64.sqrt());
            let base = rng.range(0.5, 5.0);
            let deep = rng.log_uniform(16.0, 1e4);
            let level = rng.range(0.25, 0.75);
            let lean = rng.range(0.35, 1.22);
            let about = rng.range(0.0, core::f64::consts::TAU);
            let axis = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)).normalize();
            let whirl = rng.range(0.3, 6.0);
            let signed = if sunk { deep } else { -deep };
            let head = format!(
                "\"eps\":{eps:e},\"frame\":\"{frame}\",\"sunk\":{sunk},\"half\":{half},\"k\":{k},\"seed\":{seed},\
                 \"slope\":{slope:e},\"base\":{base:e},\"deep\":{signed:e},\"level\":{level:e},\"lean\":{lean:e},\"about\":{about:e}"
            );
            let turn = |v: Vec3<f64>, by: f64| Affine3::rotation_about_axis(Point3::origin(), v, by);
            let right = core::f64::consts::FRAC_PI_2;
            let stand = match frame {
                "asis" | "y" => None,
                "x" => Some(turn(Vec3::unit_z(), -right)),
                "z" => Some(turn(Vec3::unit_x(), right)),
                "rand" => Some(turn(axis, whirl)),
                _ => panic!("frame"),
            };
            let build = || -> Result<(Fin, Fin), String> {
                let outline = [(0.0, 0.0), (base, 0.0), (base - slope, 1.0), (0.0, 1.0)];
                let outline = outline.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
                let mut shaft = finished("a shaft", revolved_about_y(outline, sweep::Revolution::Full, tol), tol);
                let bar = finished("a bar", brick::<f64>((0.0, 0.2), (0.0, 0.2), (-0.3, 0.3), tol), tol);
                let at = Vec3::new(base - slope * level - signed * eps, level, 0.0);
                let set = turn(Vec3::unit_y(), about) * Affine3::translation(at) * turn(Vec3::unit_z(), -lean);
                let mut bar = match stand {
                    Some(stand) => moved(&bar, &(stand * set), tol)?,
                    None => moved(&bar, &set, tol)?,
                };
                if let Some(stand) = stand {
                    shaft = moved(&shaft, &stand, tol)?;
                }
                let _ = &mut bar;
                Ok((shaft, bar))
            };
            let (shaft, bar) = match catch_unwind(AssertUnwindSafe(build)) {
                Ok(Ok(pair)) => pair,
                Ok(Err(why)) => { println!("{{{head},\"op\":\"none\",\"why\":\"{}\"}}", said(Box::new(why))); continue; }
                Err(p) => { println!("{{{head},\"op\":\"none\",\"why\":\"{}\"}}", said(p)); continue; }
            };
            let cone = shaft
                .faces()
                .find_map(|(f, _)| match shaft.face_surface(f) {
                    Ok(geom::Surface::Cone(c)) => Some(*c),
                    _ => None,
                });
            let Some(cone) = cone else { println!("{{{head},\"op\":\"none\",\"why\":\"no cone\"}}"); continue; };
            let (o, a) = (cone.apex(), cone.axis());
            println!(
                "{{{head},\"op\":\"pose\",\"apex\":[{:e},{:e},{:e}],\"axis\":[{:e},{:e},{:e}],\"tan\":{:e},\"shaft\":{},\"bar\":{},\"sf\":{},\"sv\":{{{}}},\"bv\":{{{}}}}}",
                o.x, o.y, o.z, a.x, a.y, a.z, cone.slope().get(), points(&shaft), points(&bar),
                shaft.faces().count(), measured(&shaft, tol), measured(&bar, tol)
            );
            for (op, run) in [
                ("meet sb", catch_unwind(AssertUnwindSafe(|| intersect(&shaft, &bar, tol)))),
                ("meet bs", catch_unwind(AssertUnwindSafe(|| intersect(&bar, &shaft, tol)))),
                ("join sb", catch_unwind(AssertUnwindSafe(|| union(&shaft, &bar, tol)))),
                ("join bs", catch_unwind(AssertUnwindSafe(|| union(&bar, &shaft, tol)))),
                ("less sb", catch_unwind(AssertUnwindSafe(|| subtract(&shaft, &bar, tol)))),
                ("less bs", catch_unwind(AssertUnwindSafe(|| subtract(&bar, &shaft, tol)))),
            ] {
                println!("{{{head},\"op\":\"{op}\",{}}}", told(run, tol));
            }
        }
    }
}
