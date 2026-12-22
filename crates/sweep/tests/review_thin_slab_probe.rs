//! Review probe for PR 9814 (probe branch only): dumps stored vertices,
//! full verdicts and timings of the thin slab row's bodies.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds as _, Interval, Point2, Point3, Real as _, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{Extrusion, extrude};
use topo::clearance::{Budgets, embedded};
use topo::{AtRestBody, FaceKey, FinishedBody as _, Isometry, Reflection};

const MAX_CELL_PAIRS: usize = 65_536;
const SLABS: [(f64, f64); 5] = [(1.002, 1.0), (1.1, 1.0), (1.5, 1.0), (1.002, 1.01), (1.5, 1.1)];

fn name(face: FaceKey) -> String {
    format!("{face:?}").trim_start_matches("FaceKey(").trim_end_matches(')').to_owned()
}

fn on(var: &str) -> bool {
    std::env::var_os(var).is_some()
}

macro_rules! probe {
    ($t:ty, $c:expr, $b:expr, $label:expr) => {{
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("band");
        eprintln!("PROBE scalar {} eps {:?} k {:?} zero {:?} escalate {:?}", $label, tol.eps(), tol.k(), band.zero(), band.escalate());
        let c = $c;
        let b = $b;
        let lean: f64 = std::env::var("PROBE_LEAN").ok().map_or(0.9, |s| s.parse().unwrap());
        let v3 = |x: f64, y: f64, z: f64| Vec3::new(c(x), c(y), c(z));
        let p3 = |x: f64, y: f64, z: f64| Point3::new(c(x), c(y), c(z));
        let axis = UnitVec3::new(v3(1.0, 2.0, 3.0), "a slab's placement", band).expect("an axis");
        let turn = RigidMotion::<$t>::rotation(axis, c(0.7)).expect("a turn");
        let shift = |v| RigidMotion::<$t>::translation(v).expect("a shift");
        let (eps, k) = (tol.eps(), tol.k());
        let slab = |(f, h): (f64, f64), frame: RigidMotion<$t>| -> Result<AtRestBody<$t>, String> {
            let w = f * k * eps;
            let profile = Profile::new(
                SketchPlane::from_frame(frame),
                vec![ProfileLoop::polygon([
                    Point2::new(c(0.0), c(0.0)),
                    Point2::new(c(2.0), c(0.0)),
                    Point2::new(c(2.0), c(w)),
                    Point2::new(c(0.0), c(w)),
                ])],
            )
            .validate(tol)
            .expect("the rectangle validates");
            let along = frame.transform_vec(v3(lean * eps, 0.0, h * k * eps));
            let built = extrude(&profile, Extrusion::Vector(along), tol).map_err(|e| format!("EXTRUDE {e:?}"))?;
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                topo::test_support::finished("the slab", built.body, tol)
            }))
            .map_err(|p| {
                let s = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
                format!("FINISH {}", s.chars().take(1500).collect::<String>())
            })
        };
        let reflection = Reflection::across(p3(0.1, -0.2, 0.3), v3(1.0, 2.0, 3.0), tol).expect("a mirror");
        let budgets = Budgets { max_cell_pairs: MAX_CELL_PAIRS, ..Budgets::MIN_SEPARATION };
        let dump = |what: &str, body: &AtRestBody<$t>| {
            eprintln!("PROBE BODY {what}");
            for (key, p) in body.vertex_points() {
                let faces: Vec<String> = body.faces_of_vertex(key).unwrap_or_default().into_iter().map(name).collect();
                eprintln!("PROBE V {what} | {key:?} | {:?} {:?} {:?} | {}", b(p.x), b(p.y), b(p.z), faces.join(","));
            }
        };
        let ask = |what: &str, body: &AtRestBody<$t>, only: Option<(&str, &str)>| {
            let faces: Vec<FaceKey> = body
                .faces()
                .map(|(key, _)| key)
                .filter(|&key| only.is_none_or(|(x, y)| [x, y].contains(&name(key).as_str())))
                .collect();
            let t0 = std::time::Instant::now();
            let verdict = embedded(&body.geometric(), faces.into_iter().collect(), band, budgets).verdict;
            eprintln!("PROBE VERDICT {what} | {} | {:.2}s | {:?}", only.map_or("all".to_owned(), |(x, y)| format!("{x}/{y}")), t0.elapsed().as_secs_f64(), verdict);
        };
        for fh in SLABS {
            let as_built = slab(fh, RigidMotion::identity()).expect("as built");
            let mut bodies: Vec<(String, AtRestBody<$t>)> = Vec::new();
            for (how, frame) in [("turned-extruded", turn), ("far", shift(v3(100.0, -100.0, 100.0))), ("offgrid", shift(v3(1.0 / 3.0, 0.13, -0.7)))] {
                let t0 = std::time::Instant::now();
                match slab(fh, frame) {
                    Ok(body) => bodies.push((how.to_owned(), body)),
                    Err(e) => eprintln!("PROBE NOBODY {fh:?} {how} | {e}"),
                }
                eprintln!("PROBE BUILT {fh:?} {how} {:.2}s", t0.elapsed().as_secs_f64());
            }
            bodies.push(("turned-moved".to_owned(), as_built.moved_by(&Isometry::Proper(turn), tol).expect("turn")));
            bodies.push(("mirrored".to_owned(), as_built.mirrored(&reflection, tol).expect("mirror")));
            bodies.push(("asbuilt".to_owned(), as_built));
            for (how, body) in &bodies {
                let what = format!("{fh:?} {how}");
                dump(&what, body);
                if !on("PROBE_NO_WHOLE") {
                    ask(&what, body, None);
                }
                if on("PROBE_PAIRS") && (fh.1 == 1.0 || on("PROBE_PAIRS_ALL")) {
                    let keys: Vec<String> = body.faces().map(|(key, _)| name(key)).collect();
                    for i in 0..keys.len() {
                        for j in (i + 1)..keys.len() {
                            ask(&what, body, Some((&keys[i], &keys[j])));
                        }
                    }
                }
            }
        }
    }};
}

#[test]
fn review_probe_f64() {
    if !on("THIN_REVIEW") {
        return;
    }
    probe!(f64, |x: f64| x, |x: f64| (x, x), "f64");
}

#[test]
fn review_probe_interval() {
    if !on("THIN_REVIEW") {
        return;
    }
    probe!(Interval, Interval::from_f64, |x: Interval| (x.lo(), x.hi()), "Interval");
}
