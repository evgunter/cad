//! Review probe of PR 10819: unions on a shared rim, drawn poses, one line
//! per outcome, to be diffed between the merge base and the head.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::PI;
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use std::io::Write as _;
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{AtRestBody, BooleanResult, FinishedBody as _};

fn body(verts: &[(f64, f64, f64)], rev: Revolution<f64>) -> AtRestBody<f64> {
    let v = verts.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
    finished("probe", revolved_about_y(v, rev, Tol::witness()), Tol::witness())
}
fn q() -> f64 {
    (PI / 8.0).tan()
}
fn describe(r: Result<BooleanResult<f64>, topo::BooleanError>) -> (String, Option<f64>, Option<AtRestBody<f64>>) {
    match r {
        Ok(BooleanResult::Body(bb)) => {
            let n = bb.body.solids().count();
            let t3 = topo::validate_geometric(&bb.body, Tol::witness()).is_ok();
            let t3p = topo::validate_pseudomanifold(&bb.body, bb.contacts(), Tol::witness()).is_ok();
            if !t3 || !t3p {
                return (format!("UNSOUND n{n} {t3} {t3p}"), None, None);
            }
            let b = topo::test_support::finished("probe", bb.body, Tol::witness());
            let v = topo::test_support::pinned_volume("probe", &b, Tol::witness()).volume;
            (format!("built n{n} v{v:.8}"), Some(v), Some(b))
        }
        Ok(BooleanResult::Empty) => ("empty".into(), Some(0.0), None),
        Ok(_) => ("other".into(), None, None),
        Err(e) => {
            let d = format!("{e:?}");
            let gap = d.find("gap: ").map_or("", |i| &d[i..(i + 14).min(d.len())]);
            (format!("refused {:?} {gap}", e.kind()), None, None)
        }
    }
}

#[test]
fn drawn_poses() {
    let rho = 0.5_f64;
    let a = 1.5_f64;
    let bell_v = PI * (a * a * rho - a * PI * rho * rho / 2.0 + 2.0 / 3.0 * rho.powi(3));
    let rod = body(&[(0., -2., 0.), (1., -2., 0.), (1., 0., 0.), (0., 0., 0.)], Revolution::Full);
    let bell = body(&[(0., 0., 0.), (1., 0., -q()), (1.5, 0.5, 0.), (0., 0.5, 0.)], Revolution::Full);
    let half = body(&[(0., 0., 0.), (1., 0., q()), (0., 1., 0.)], Revolution::Full);
    let flare = body(&[(0., 0., 0.), (1., 0., -q()), (2., 1., 0.), (0., 1., 0.)], Revolution::Full);
    let quarter = body(&[(0., 0., 0.), (1., 0., q()), (0., 1., 0.)], Revolution::Partial(PI / 2.0));
    let qbell = body(&[(0., 0., 0.), (1., 0., -q()), (1.5, 0.5, 0.), (0., 0.5, 0.)], Revolution::Partial(1.9));
    let rodv = 2.0 * PI;
    let pairs: [(&str, &AtRestBody<f64>, f64); 5] = [
        ("bell", &bell, bell_v),
        ("half", &half, 2.0 / 3.0 * PI),
        ("flare", &flare, PI * (14.0 / 3.0 - PI)),
        ("quarter", &quarter, PI / 6.0),
        ("qbell", &qbell, bell_v * 1.9 / (2.0 * PI)),
    ];
    // Fixed poses: base and head must be asked the same.
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut jobs = Vec::new();
    let draws: usize = std::env::var("RV_DRAWS").ok().and_then(|s| s.parse().ok()).unwrap_or(16);
    for i in 0..draws {
        let at = match i {
            0 => [0.0; 3],
            1 => [5.0, 0.0, 5.0],
            2 => [100.0, 7.0, -30.0],
            _ => { let s = [1.0, 10.0, 0.1][i % 3]; [0, 1, 2].map(|_| (rnd() * 2.0 - 1.0) * s) }
        };
        let axis = [0, 1, 2].map(|_| rnd() * 2.0 - 1.0);
        let turn = if i < 3 || i % 4 == 3 { 0.0 } else { rnd() * 6.0 };
        let spin = if i % 2 == 0 { 0.0 } else { rnd() * 6.0 };
        let mirrored = i % 5 == 4;
        for k in 0..pairs.len() {
            jobs.push((i, at, axis, turn, spin, mirrored, k));
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::new());
    let wrong = std::sync::Mutex::new(Vec::new());
    let work = || loop {
        let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(&(i, at, axis, turn, spin, mirrored, k)) = jobs.get(j) else { break };
        let tol = Tol::witness();
        let motion = RigidMotion::rotation_about_normalized_axis(
            Point3::new(0.3, 0.1, -0.2), Vec3::new(axis[0], axis[1], axis[2]), turn).unwrap();
        let shift = RigidMotion::translation(Vec3::new(at[0], at[1], at[2])).unwrap();
        let spun = RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::new(0., 1., 0.), spin).unwrap();
        let glass = topo::Reflection::across(Point3::new(0.1, -0.2, 0.3), Vec3::new(1., 2., 3.), tol).unwrap();
        let place = |b: &AtRestBody<f64>| -> Result<AtRestBody<f64>, String> {
            let mut b = b.clone();
            if mirrored { b = b.mirrored(&glass, tol).map_err(|e| format!("{e:?}"))?; }
            if turn != 0.0 { b = b.moved(&motion, tol).map_err(|e| format!("{e:?}"))?; }
            if at != [0.0; 3] { b = b.moved(&shift, tol).map_err(|e| format!("{e:?}"))?; }
            Ok(b)
        };
        let (name, other, v) = pairs[k];
        let other = if spin == 0.0 { other.clone() } else { other.moved(&spun, tol).unwrap() };
        let (Ok(x), Ok(y)) = (place(&rod), place(&other)) else {
            out.lock().unwrap().push(format!("{i:03} {name} unplaced"));
            continue;
        };
        for (op, r, want) in [
            ("x+y", topo::union(&x, &y, tol), rodv + v),
            ("y+x", topo::union(&y, &x, tol), rodv + v),
            ("x-y", topo::subtract(&x, &y, tol), rodv),
            ("y-x", topo::subtract(&y, &x, tol), v),
            ("x*y", topo::intersect(&x, &y, tol), 0.0),
            ("y*x", topo::intersect(&y, &x, tol), 0.0),
        ] {
            let (line, got, built) = describe(r);
            let line = format!("{i:03} {name} m{} s{} {op}: {line}", u8::from(mirrored), u8::from(spin != 0.0));
            if got.is_some_and(|g| (g - want).abs() > 1e-7 * want.max(1.0)) || line.contains("UNSOUND") {
                wrong.lock().unwrap().push(format!("{line} want {want}"));
            }
            out.lock().unwrap().push(line);
            // A second flared body on the far cap, mirrored: a body the
            // Boolean built is an operand.
            if op == "x+y" && k < 3 && let Some(b) = built {
                let far = topo::Reflection::across(Point3::new(0., -1., 0.), Vec3::new(0., 1., 0.), tol).unwrap();
                if let Ok(z) = place(&bell.mirrored(&far, tol).unwrap()) {
                    for (o, r) in [("b+z", topo::union(&b, &z, tol)), ("z+b", topo::union(&z, &b, tol))] {
                        let (l, got, _) = describe(r);
                        let l = format!("{i:03} {name} m{} s{} {o}: {l}", u8::from(mirrored), u8::from(spin != 0.0));
                        let want = rodv + v + bell_v;
                        if got.is_some_and(|g| (g - want).abs() > 1e-7 * want) || l.contains("UNSOUND") {
                            wrong.lock().unwrap().push(format!("{l} want {want}"));
                        }
                        out.lock().unwrap().push(l);
                    }
                }
            }
        }
    };
    std::thread::scope(|s| {
        for _ in 0..4 {
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, work).unwrap();
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort();
    let mut f = std::fs::File::create(std::env::var("RV_OUT").unwrap()).unwrap();
    for l in &out { writeln!(f, "{l}").unwrap(); }
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
