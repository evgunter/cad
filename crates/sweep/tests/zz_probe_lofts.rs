//! probe
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::RawLoop;
use sweep::test_support::{brick, finished, stacked_at};
use topo::{AtRestBody, BooleanBody, BooleanError, BooleanResult};

use test_utils::fuzz::{self, Rng};

type Q = [(f64, f64); 4];

/// A loft on `quad` over `z`, each section but the pinned one jiggled.
fn loft(
    rng: &mut Rng,
    quad: Q,
    z: &[f64],
    pin: usize,
    by: f64,
    tol: Tol,
) -> Option<AtRestBody<f64>> {
    let mut sections: Vec<sweep::Section> = Vec::new();
    for i in 0..z.len() {
        let mut pts = quad;
        if i != pin {
            for p in &mut pts {
                p.0 += rng.range(-by, by);
                p.1 += rng.range(-by, by);
            }
        }
        sections.push(vec![RawLoop::polygon(pts.map(|(x, y)| Point2::new(x, y)))]);
    }
    let degree = 1 + rng.below(z.len() - 1);
    let built = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(z),
        &sweep::LoftMatch::InOrder,
        degree,
        tol,
    )
    .ok()?;
    quiet(|| finished("a loft", built.body.into_body(), tol))
}

fn quiet<R>(f: impl FnOnce() -> R) -> Option<R> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
}

fn cuboid(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> AtRestBody<f64> {
    finished("a brick", brick::<f64>(x, y, z, tol), tol)
}

fn one(got: Result<BooleanResult<f64>, BooleanError>) -> Result<BooleanBody<f64>, String> {
    match got {
        Ok(BooleanResult::Body(b)) => Ok(b),
        other => {
            let s = format!("{other:?}");
            Err(s.chars().take(160).collect())
        }
    }
}

fn verdict(b: Result<BooleanBody<f64>, String>, tol: Tol) -> String {
    match b {
        Err(e) => format!("op {e}"),
        Ok(b) => match topo::validate_pseudomanifold(&b.body, b.contacts(), tol) {
            Ok(_) => format!("passes ({} touches)", b.contacts().len()),
            Err(e) => {
                let s = format!("{e:?}");
                s.chars().take(300).collect()
            }
        },
    }
}

#[test]
fn probe_lofts() {
    let tol = Tol::witness();
    let mut rng = fuzz::start("probe_lofts");
    let t0 = std::time::Instant::now();
    for case in 0..fuzz::scaled(30) {
        let by = rng.log_uniform(1e-3, 0.3);
        let square = |a: f64, b: f64| [(a, a), (b, a), (b, b), (a, b)];
        let spread = 2 + rng.below(3);
        let up = |lo: f64, hi: f64| {
            (0..=spread)
                .map(|i| lo + (hi - lo) * i as f64 / spread as f64)
                .collect::<Vec<_>>()
        };
        let block = cuboid((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol);
        let below = cuboid((-1.0, 0.0), (-1.0, 0.0), (-0.5, 0.5), tol);
        if let Some(p) = loft(&mut rng, square(0.0, 0.7), &up(0.5, 1.5), 0, by, tol) {
            let got = one(topo::subtract(&block, &p, tol))
                .and_then(|x| one(topo::subtract(&x.body, &below, tol)));
            println!("ROW {case} pockets by {by:.4}: {}", verdict(got, tol));
        } else {
            println!("ROW {case} pockets: no loft");
        }
        let across = Vec3::new(1.0, -1.0, 0.0).normalize();
        let tip = Affine3::rotation_about_axis(Point3::origin(), across, rng.range(0.1, 0.9));
        let tip = geom_core::test_support::rigid(&tip, tol);
        let wide = cuboid((-3.0, 3.0), (-3.0, 3.0), (0.0, 1.0), tol);
        if let Some(p) = loft(&mut rng, square(0.0, 0.7), &up(0.0, 2.0), 0, by * 0.5, tol) {
            let got = topo::transform_rigid(&p, &tip)
                .map_err(|e| format!("{e:?}"))
                .and_then(|t| {
                    quiet(|| finished("tipped", t, tol)).ok_or("tipped: unfinished".to_string())
                })
                .and_then(|t| one(topo::subtract(&wide, &t, tol)));
            println!("ROW {case} tipped by {by:.4}: {}", verdict(got, tol));
        } else {
            println!("ROW {case} tipped: no loft");
        }
        let post = cuboid((-0.4, 0.4), (-0.4, 0.4), (1.5, 3.2), tol);
        let far = cuboid((1.0, 2.0), (1.0, 2.0), (2.0, 3.0), tol);
        let arm = cuboid((-0.6, 1.7), (-0.6, 1.7), (2.7, 3.4), tol);
        let z = up(0.0, 2.0);
        if let Some(p) = loft(&mut rng, square(-1.0, 1.0), &z, z.len() - 1, by, tol) {
            let got = one(topo::union(&far, &arm, tol)).and_then(|h| {
                one(topo::union(&p, &post, tol))
                    .and_then(|s| one(topo::union(&s.body, &h.body, tol)))
            });
            println!("ROW {case} joined by {by:.4}: {}", verdict(got, tol));
        } else {
            println!("ROW {case} joined: no loft");
        }
    }
    println!("TIME {:?}", t0.elapsed());
}

/// N×N lofts, each touching a brick's corner; the validator's time alone.
#[test]
fn probe_time() {
    let tol = Tol::witness();
    let mut said = String::new();
    for n in [2_i32, 3] {
        let s = f64::from(n);
        let mut body = cuboid((-1.0, s + 1.0), (-1.0, s + 1.0), (0.0, 1.0), tol);
        let mut records = None;
        for i in 0..n {
            for j in 0..n {
                let (x, y) = (f64::from(i), f64::from(j));
                let mut rng = fuzz::start("probe_time");
                let quad = [(x, y), (x + 0.6, y), (x + 0.6, y + 0.6), (x, y + 0.6)];
                let p = loft(&mut rng, quad, &[0.5, 0.8, 1.1, 1.4], 0, 0.05, tol).expect("a loft");
                let b = cuboid((x - 0.3, x), (y - 0.3, y), (-0.5, 0.5), tol);
                for tool in [&p, &b] {
                    let got = one(topo::subtract(&body, tool, tol)).expect("cut");
                    records = Some(got.contacts().clone());
                    body = finished("cut", got.body, tol);
                }
            }
        }
        let records = records.unwrap();
        let mut best = [f64::MAX; 2];
        let mut ok = [false; 2];
        for _ in 0..7 {
            for base in [true, false] {
                topo::PROBE_BASE.store(base, core::sync::atomic::Ordering::Relaxed);
                let (body, records) = (body.clone(), records.clone());
                let (time, passes) = std::thread::spawn(move || {
                    let t = std::time::Instant::now();
                    let passes = topo::validate_pseudomanifold(&body, &records, tol).is_ok();
                    (t.elapsed().as_secs_f64(), passes)
                })
                .join()
                .unwrap();
                let i = usize::from(!base);
                best[i] = best[i].min(time);
                ok[i] = passes;
            }
        }
        said.push_str(&format!(
            "n {n}: base {:.4} s, head {:.4} s, ok {ok:?}, {} touches, {} edges\n",
            best[0],
            best[1],
            records.len(),
            body.edges().count()
        ));
    }
    panic!("TIME\n{said}");
}
