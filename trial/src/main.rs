//! The trial of a thread's crest as one cylinder face that winds round many
//! turns. A turned thread is one: the cylinder that turns it leaves its crest.
#![allow(warnings)]
mod a;
mod b;
use a::*;
use b::{DEPTH, P, R, tol};
use core::f64::consts::PI;
use std::collections::HashMap;
use std::time::Instant;
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The crest's radius.
#[allow(non_snake_case)]
fn C() -> f64 { if own() { R } else { 2.9e-3 } }

/// Whether the crest is the one that the sweep makes (`CREST` set), and not
/// one that a cylinder turned.
fn own() -> bool { std::env::var_os("CREST").is_some() }

/// Volume, and side area, of one climb whose crest is cut to `r`.
fn climb(r: f64) -> (f64, f64) {
    let low = R - DEPTH;
    let c = 0.3125 * (R - r) / DEPTH;
    let v = P * (PI * ((0.125 + 2.0 * c) * r * r + 0.25 * low * low)
        + 2.0 * PI * (0.3125 - c) * (r * r + r * low + low * low) / 3.0);
    let p = P / (2.0 * PI);
    let n = 200_000;
    let flank: f64 = (0..n)
        .map(|i| {
            let x = low + (r - low) * (i as f64 + 0.5) / n as f64;
            let (dr, dh) = ((r - low) / n as f64, (0.3125 - c) * P / n as f64);
            ((x * dh).powi(2) + (dr * p).powi(2) + (dr * x).powi(2)).sqrt()
        })
        .sum::<f64>() * 2.0 * PI;
    (v, 2.0 * PI * P * ((0.125 + 2.0 * c) * r + 0.25 * low) + 2.0 * flank)
}

fn cut(s: String) -> String { s.chars().take(420).collect() }

/// What a body is, against `want` volume and area.
fn read(what: &str, body: &AtRestBody<f64>, want: (f64, f64), show: bool) {
    let mut kinds: HashMap<String, usize> = HashMap::new();
    for (f, _) in body.faces() { *kinds.entry(format!("{:?}", body.face_surface(f).unwrap().kind())).or_default() += 1; }
    println!("## {what}: faces {kinds:?} edges {}", body.edges().count());
    if show {
        let (mut spans, mut n) = (Vec::new(), 0);
        for e in body.edge_views() {
            let sides = topo::readback::edge_sides(body, e.key()).unwrap();
            let on = [sides.plus.face, sides.minus.face];
            let kinds = on.map(|f| format!("{:?}", body.face_surface(f).unwrap().kind()));
            if !kinds.iter().any(|k| k.contains("Cylinder")) { continue }
            let c = e.certified().unwrap();
            let (a, z) = c.params();
            n += 1;
            if n <= 8 { println!("     {:?} [{a:.4},{z:.4}] {kinds:?} {}", c.carrier().kind(), format!("{:?}", c.description()).chars().take(110).collect::<String>()); }
            spans.push(z - a);
        }
        println!("   the cylinder has {n} edges");
    }
    let t = Instant::now();
    let v = topo::validate_geometric(body, tol());
    println!("   valid: {} {:.2?}", v.map_or_else(|e| cut(format!("{e:?}")), |_| "yes".into()), t.elapsed());
    let t = Instant::now();
    match topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol())).map(|m| m.met().map(|m| m.enclosure())) {
        Ok(Ok(m)) => {
            let (lo, hi) = m.volume.unwrap().pair();
            let by = tol().eps() * m.surface_area;
            println!("   volume {} [{lo:e}, {hi:e}] want {:e}; area off by {:.2e} of it; {:.2?}", if lo - by <= want.0 && want.0 <= hi + by { "RIGHT" } else { "WRONG" }, want.0, m.surface_area / want.1 - 1.0, t.elapsed());
        }
        other => println!("   volume: {}", cut(format!("{other:?}"))),
    }
    let t = Instant::now();
    match mesh::tessellate(body, 1.0e-4, tol()) {
        Ok(m) => {
            let mut open: HashMap<(u32, u32), i64> = HashMap::new();
            let (mut vol, mut area, mut n) = (0.0, 0.0, 0);
            for t in m.patches.iter().flat_map(|p| &p.triangles) {
                n += 1;
                let [a, b, c] = t.map(|i| m.positions[i as usize] - geom_core::Point3::origin());
                vol += a.dot(b.cross(c)) / 6.0;
                area += (b - a).cross(c - a).norm() / 2.0;
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    *open.entry((t[i], t[j])).or_default() += 1;
                    *open.entry((t[j], t[i])).or_default() -= 1;
                }
            }
            println!("   mesh: {n} triangles, open {}, volume off {:.2e}, area off {:.2e}, {:.2?}", open.values().filter(|n| **n != 0).count(), vol / want.0 - 1.0, area / want.1 - 1.0, t.elapsed());
        }
        Err(e) => println!("   mesh: {}", cut(format!("{e}"))),
    }
}

fn step(what: &str, body: &AtRestBody<f64>, want: (f64, f64)) {
    let t = Instant::now();
    match step_export::step_string(body, &Default::default(), tol()) {
        Err(e) => println!("## {what}: STEP out: {}", cut(format!("{e}"))),
        Ok(s) => {
            println!("## {what}: STEP out {} kB {:.2?}", s.len() / 1000, t.elapsed());
            if let Ok(p) = std::env::var("OUT") { std::fs::write(format!("{p}/{}.step", what.replace(' ', "_")), &s).unwrap(); }
            let t = Instant::now();
            match step_import::import_step(&s, &Default::default(), tol()) {
                Ok(step_import::StepImport::Solid { body, .. }) => {
                    println!("   STEP in {:.2?}", t.elapsed());
                    read(&format!("{what} back"), &body, want, false);
                }
                Ok(_) => println!("   STEP in: a wireframe"),
                Err(e) => println!("   STEP in: {} // {}", cut(format!("{e}")), cut(format!("{e:?}"))),
            }
        }
    }
}

fn op(what: &str, want: (f64, f64), f: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>) -> Option<AtRestBody<f64>> {
    let t = Instant::now();
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Err(_) => { println!("## {what}: PANIC"); None }
        Ok(Ok(BooleanResult::Body(b))) => { println!("## {what}: made in {:.2?}", t.elapsed()); read(what, &b.body, want, false); Some(b.body) }
        Ok(Ok(_)) => { println!("## {what}: EMPTY"); None }
        Ok(Err(e)) => { println!("## {what}: REFUSED {:.2?} {}\n   {}", t.elapsed(), cut(format!("{e}")), cut(format!("{e:?}"))); None }
    }
}

fn main() {
    let on = |k: &str| std::env::var("DO").map_or(true, |d| d.split(',').any(|w| w == k));
    let turns: Vec<f64> = std::env::var("TURNS").unwrap_or("3 20".into()).split(' ').map(|x| x.parse().unwrap()).collect();
    let start: f64 = std::env::var("START").map_or(0.1, |x| x.parse().unwrap());
    let pose = if std::env::var("LEAN").is_ok() { Pose::leaning() } else { Pose::upright() };
    let (k, side) = climb(C());
    let round = PI * C() * C();
    for &n in &turns {
        for hand in [1.0, -1.0] {
            let len = n * P;
            let t = Instant::now();
            let thread = pose.thread((start * P, hand), (0.0, len));
            let what = format!("{n} turns hand {hand}");
            let all = (n * k, n * side + 2.0 * k / P);
            let turned = |from: f64, to: f64| {
                let whole = pose.thread((start * P, hand), (from, to));
                if own() { return Ok(whole) }
                match topo::intersect(&whole, &pose.bar(C(), (from - P, to + P)), tol())? { BooleanResult::Body(b) => Ok::<_, BooleanError>(b.body), _ => panic!() }
            };
            let t = Instant::now();
            let crown = match std::panic::catch_unwind(|| turned(0.0, len)) { Ok(Ok(b)) => b, _ => { println!("## {what}: NO CREST"); continue } };
            read(&format!("{what} crest, made in {:.2?}", t.elapsed()), &crown, all, false);
            if on("plain") {
                let (k, side) = climb(R);
                let all = (n * k, n * side + 2.0 * k / P);
                read(&format!("{what} uncut"), &thread, all, false);
                step(&format!("{what} uncut"), &thread, all);
            }
            if on("show") { read(&what, &crown, all, true); }
            if on("step") { step(&what, &crown, all); }
            if on("shank") {
                let l = 2.0 * P;
                op(&format!("{what} shank on the end"), (all.0 + round * l, all.1 - 2.0 * k / P + 2.0 * round + 2.0 * PI * C() * l), || topo::union(&crown, &pose.bar(C(), (len, len + l)), tol()));
                let (x, y) = (len - P, len + P);
                op(&format!("{what} shank over a turn"), ((n - 1.0) * k + round * l, (n - 1.0) * side + 2.0 * round + 2.0 * PI * C() * l), || topo::union(&crown, &pose.bar(C(), (x, y)), tol()));
            }
            if on("census") {
                let t = Instant::now();
                let v = topo::validate_pseudomanifold(&crown, &Default::default(), tol());
                println!("## {what} census: {} {:.2?}", v.map_or_else(|e| cut(format!("{e:?}")), |_| "yes".into()), t.elapsed());
            }
            if on("seat") {
                // The crest against each cylinder face of a tool, by the door
                // that says whether two seated faces share an area.
                let band = geom_core::Band::new(tol().eps(), 10.0 * tol().eps()).unwrap();
                let rounds = |b: &AtRestBody<f64>, r: f64| b.faces().map(|(f, _)| f).filter(|&f| matches!(b.face_surface(f).unwrap(), geom::Surface::Cylinder { radius, .. } if (radius.get() - r).abs() < 1e-9)).collect::<Vec<_>>();
                let bore = |from: f64, to: f64| match topo::subtract(&pose.bar(4e-3, (from, to)), &pose.bar(C(), (from - P, to + P)), tol()).unwrap() { BooleanResult::Body(b) => b.body, _ => panic!() };
                let mut ask = |name: &str, tool: &AtRestBody<f64>, facing| {
                    for &a in &rounds(&crown, C()) { for &b in &rounds(tool, C()) {
                        let premise = topo::CarrierPremise::Decided(facing);
                        println!("## {what} seat {name}: {:?} | other way {:?}", topo::glued_pair_overlap(&crown, a, tool, b, premise, band), topo::glued_pair_overlap(tool, b, &crown, a, premise, band));
                    } }
                };
                use topo::Facing::*;
                ask("in a bore over all of it (shares)", &bore(0.0, len), Opposite);
                ask("in a bore past its end (apart)", &bore(len + P, len + 2.0 * P), Opposite);
                ask("in a bore on its end (touches)", &bore(len, len + 2.0 * P), Opposite);
                ask("beside a bar over one turn (shares)", &pose.bar(C(), (len - P, len + P)), Same);
                if let Ok(other) = turned(-P, len + P) { ask("on a longer crest of its own (shares)", &other, Same); }
                // The crest of the same screw moved half a climb on lies in the groove.
                let c = 0.3125 * (R - C()) / DEPTH;
                let other = pose.thread(((start + 0.5) * P, hand), (0.0, len));
                let other = if own() { other } else { match topo::intersect(&other, &pose.bar(C(), (-P, len + P)), tol()).unwrap() { BooleanResult::Body(b) => b.body, _ => panic!() } };
                ask("on the crest half a climb on (apart)", &other, Same);
            }
            if on("mate") {
                let out = 4e-3;
                op(&format!("{what} in a sleeve of its width"), (all.0 + PI * (out * out - C() * C()) * len, 0.0), || {
                    let sleeve = match topo::subtract(&pose.bar(out, (0.0, len)), &pose.bar(C(), (-P, len + P)), tol())? { BooleanResult::Body(b) => b.body, _ => panic!() };
                    topo::union(&crown, &sleeve, tol())
                });
                op(&format!("{what} and a bar of its width"), all, || topo::intersect(&crown, &pose.bar(C(), (-P, len + P)), tol()));
                op(&format!("{what} and a bar of its width and length"), all, || topo::intersect(&crown, &pose.bar(C(), (0.0, len)), tol()));
                let die = op(&format!("{what} die"), (PI * out * out * len - all.0, 0.0), || topo::subtract(&pose.bar(out, (0.0, len)), &crown, tol()));
                let die = turned(-P, len + P).ok().and_then(|l| op(&format!("{what} long die"), (PI * out * out * len - all.0, 0.0), || topo::subtract(&pose.bar(out, (0.0, len)), &l, tol())));
                if let Some(die) = die {
                    op(&format!("{what} blank of its width less the die"), all, || topo::subtract(&pose.bar(C(), (0.0, len)), &die, tol()));
                }
            }
            if on("bore") {
                let r = 1.5e-3;
                op(&format!("{what} bored"), (all.0 - PI * r * r * len, all.1 - 2.0 * PI * r * r + 2.0 * PI * r * len), || topo::subtract(&crown, &pose.bar(r, (-P, len + P)), tol()));
            }
            if on("plane") {
                for h in [0.43 * len, 0.5 * len] {
                    op(&format!("{what} cut at {h:e}"), (all.0 * h / len, side * h / P + 2.0 * k / P), || topo::subtract(&crown, &pose.plate((h, len + P)), tol()));
                }
            }
        }
    }
}
