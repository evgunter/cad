mod thread;
use geom_core::{Point2, Point3, RigidMotion, Tol};
use profile::{ConstructedProfile, Open, SketchPlane, Start};
use std::collections::HashMap;
use std::time::Instant;
use thread::*;
use topo::{AtRestBody, BooleanResult};

fn sarg(k: &str) -> Option<String> {
    std::env::args().find_map(|a| a.strip_prefix(&format!("{k}=")).map(str::to_owned))
}
fn arg(k: &str, d: f64) -> f64 { sarg(k).map_or(d, |v| v.parse().unwrap()) }
fn secs(t: Instant) -> f64 { t.elapsed().as_secs_f64() }

fn finish(b: topo::Body<f64>, tol: Tol) -> Option<AtRestBody<f64>> {
    let t = Instant::now();
    match topo::finish(topo::Built::of(b), tol) {
        Ok(b) => { println!("FINISH {:.3}s ok", secs(t)); Some(b) }
        Err(e) => { println!("FINISH {:.3}s REFUSED {e:?} || {e}", secs(t)); None }
    }
}

fn measure(b: &AtRestBody<f64>, want: f64, tol: Tol) {
    if arg("vol", 1.0) > 0.0 {
        let t = Instant::now();
        let q = topo::Settle::Resolution(quantity::Length::from_meters(arg("width", 1e-8))).within(topo::Budget::readings(65536.0));
        match topo::mass_properties(b, tol, q) {
            Ok(m) => println!("VOLUME {:.3}s {:.9} mm3 +- {:.1e} {:?}; exact {:.9}, off {:+.2e} mm3", secs(t), m.enclosure.volume * 1e9, m.enclosure.volume_pad * 1e9, m.stop, want * 1e9, (m.enclosure.volume - want) * 1e9),
            Err(e) => println!("VOLUME {:.3}s REFUSED {e:?} || {e}", secs(t)),
        }
    }
    let t = Instant::now();
    let chord = arg("chord", 0.1) * 1e-3;
    match mesh::tessellate(b, chord, tol) {
        Ok(m) => {
            let s = secs(t);
            let n: usize = m.patches.iter().map(|p| p.triangles.len()).sum();
            let mut v = 0.0;
            let mut open: HashMap<(u32, u32), i32> = HashMap::new();
            for tri in m.patches.iter().flat_map(|p| &p.triangles) {
                let [a, b, c] = tri.map(|i| m.positions[i as usize] - Point3::origin());
                v += a.dot(b.cross(c)) / 6.0;
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    *open.entry((tri[i], tri[j])).or_default() += 1;
                    *open.entry((tri[j], tri[i])).or_default() -= 1;
                }
            }
            if arg("per", 0.0) > 0.0 { for p in &m.patches { println!("  patch {}", p.triangles.len()); } }
            println!("MESH {s:.3}s chord={}mm triangles={n} volume off {:+.2e} mm3, unpaired {}", chord * 1e3, (v - want) * 1e9, open.values().filter(|c| **c != 0).count());
        }
        Err(e) => println!("MESH {:.3}s REFUSED {e:?} || {e}", secs(t)),
    }
}

fn plate(half: (f64, f64), thick: f64, tol: Tol) -> AtRestBody<f64> {
    let (x, y) = half;
    let at = |x, y| Point2::new(x, y);
    let lp = Open.at(at(-x, -y)).line_to(at(x, -y), tol).unwrap().line_to(at(x, y), tol).unwrap().line_to(at(-x, y), tol).unwrap().line_to(Start, tol).unwrap();
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(Point3::origin()));
    let p = ConstructedProfile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    sweep::extrude(&p, sweep::Extrusion::Distance { depth: thick, side: sweep::ExtrudeSide::Along }, tol).unwrap().body
}

fn main() {
    let tol = Tol::witness();
    let (turns, a0) = (arg("turns", 1.0), arg("a0", 0.35));
    let fit = Fit { p: arg("p", 5.0) as usize, per_turn: arg("n", 24.0) as usize };
    let mode = sarg("mode").unwrap_or("rod".into());
    println!("CASE mode={mode} turns={turns} a0={a0} degree={} spans/turn={}", fit.p, fit.per_turn);
    let section = m6();
    let len = turns * P;
    // The flat section's area is every height's, so a volume is that by the length.
    let area: f64 = section.iter().map(|p| (p.a.1 - p.a.0) * (p.r.0 * p.r.0 + p.r.0 * p.r.1 + p.r.1 * p.r.1) / 6.0).sum();
    let over = if mode == "rod" { 0.0 } else { arg("over", 0.6) * P };
    let t = Instant::now();
    let r = rod(&section, (0.0, 0.0), a0, (-over, len + over), fit, tol).unwrap_or_else(|e| panic!("{e:?} || {e}"));
    println!("BUILD {:.3}s err={:.2e} poles={} ({} bytes)", secs(t), r.err, r.poles, r.poles * 32);
    let Some(b) = finish(r.body, tol) else { return };
    if mode == "rod" { measure(&b, area * len, tol); return; }
    let half = 5e-3;
    let block = plate((half, half), len, tol);
    let t = Instant::now();
    let out = topo::subtract(&block, &b, tol);
    match out {
        Err(e) => println!("CUT {:.3}s REFUSED {e:?} || {e}", secs(t)),
        Ok(BooleanResult::Empty) => println!("CUT empty"),
        Ok(BooleanResult::Body(o)) => {
            println!("CUT {:.3}s {:?} faces={} edges={}", secs(t), o.kind, o.body.faces().count(), o.body.edges().count());
            let raw = topo::FinishedBody::into_body(o.body.clone());
            finish(raw, tol);
            measure(&o.body, (4.0 * half * half - area) * len, tol);
        }
    }
}
