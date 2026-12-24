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

fn plate(half: (f64, f64), z0: f64, thick: f64, tol: Tol) -> AtRestBody<f64> {
    let (x, y) = half;
    let at = |x, y| Point2::new(x, y);
    let lp = Open.at(at(-x, -y)).line_to(at(x, -y), tol).unwrap().line_to(at(x, y), tol).unwrap().line_to(at(-x, y), tol).unwrap().line_to(Start, tol).unwrap();
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(0.0, 0.0, z0)));
    let p = ConstructedProfile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    sweep::extrude(&p, sweep::Extrusion::Distance { depth: thick, side: sweep::ExtrudeSide::Along }, tol).unwrap().body
}

/// A round bar about the `z` axis from `z0`, of two half cylinders.
fn bar(r: f64, z0: f64, h: f64, tol: Tol) -> AtRestBody<f64> { bar_at((0.0, 0.0), r, z0, h, tol) }

fn bar_at(at: (f64, f64), r: f64, z0: f64, h: f64, tol: Tol) -> AtRestBody<f64> {
    let lp = profile::circle_split(Point2::new(at.0, at.1), r, 2, 0.1, tol).unwrap();
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(0.0, 0.0, z0)));
    let p = ConstructedProfile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    sweep::extrude(&p, sweep::Extrusion::Distance { depth: h, side: sweep::ExtrudeSide::Along }, tol).unwrap().body
}

/// One boolean, timed apart from the finish it ends in.
fn join(what: &str, r: Result<BooleanResult<f64>, topo::BooleanError>, t: Instant, loud: bool) -> Option<AtRestBody<f64>> {
    match r {
        Err(e) => { println!("{what} {:.3}s REFUSED {e:?} || {e}", secs(t)); None }
        Ok(BooleanResult::Empty) => { println!("{what} empty"); None }
        Ok(BooleanResult::Body(o)) => {
            if loud { println!("{what} {:.3}s {:?} faces={} edges={}", secs(t), o.kind, o.body.faces().count(), o.body.edges().count()); }
            Some(o.body)
        }
    }
}

fn walls(b: &AtRestBody<f64>) {
    let (mut kept, mut other) = (0, 0);
    let mut seen: Vec<*const geom::NurbsSurface<f64>> = Vec::new();
    let mut bytes = 0;
    for (_, f) in b.faces() {
        let Ok(s) = b.get_surface(f.surface) else { continue };
        if let geom::Surface::Nurbs(n) = s {
            if n.screw().is_some() { kept += 1 } else { other += 1 }
            let p = std::sync::Arc::as_ptr(n);
            if !seen.contains(&p) { seen.push(p); bytes += n.control().len() * 32; }
        }
    }
    println!("WALLS screws={kept} plain splines={other} stored={bytes} bytes");
}

fn one(mode: &str, turns: f64, a0: f64, fit: Fit, tol: Tol) {
    println!("CASE mode={mode} turns={turns} a0={a0} degree={} spans/turn={}", fit.p, fit.per_turn);
    let trim = if mode == "inside" { 0.05e-3 } else { 0.0 };
    let mut section = m6();
    for p in &mut section { p.r = (p.r.0 - trim, p.r.1 - trim); }
    let len = turns * P;
    // The flat section's area is every height's, so a volume is that by the length.
    let area: f64 = section.iter().map(|p| (p.a.1 - p.a.0) * (p.r.0 * p.r.0 + p.r.0 * p.r.1 + p.r.1 * p.r.1) / 6.0).sum();
    let over = arg("over", 0.6) * P;
    let ends = match mode { "rod" => (0.0, len), "blind" => (-len, over), _ => (-over, len + over) };
    let t = Instant::now();
    let r = rod(&section, (0.0, 0.0), a0, ends, fit, tol).unwrap_or_else(|e| panic!("{e:?} || {e}"));
    println!("BUILD {:.3}s err={:.2e} poles={} ({} bytes)", secs(t), r.err, r.poles, r.poles * 32);
    let Some(b) = finish(r.body, tol) else { return };
    let (body, want) = match mode {
        "rod" => (b, area * len),
        "inside" => {
            let h = 2e-3;
            let (lo, hi) = (bar(R, -h, h, tol), bar(R, len, h, tol));
            let t = Instant::now();
            let Some(x) = join("JOIN", topo::union(&b, &lo, tol), t, true) else { return };
            let t = Instant::now();
            let Some(x) = join("JOIN", topo::union(&x, &hi, tol), t, true) else { return };
            (x, area * len + 2.0 * std::f64::consts::PI * R * R * h)
        }
        // A shank by the die: a ring outside the thread, longer than the
        // bar, itself cut by the long tap, then taken from a plain bar.
        "die" => {
            let gap = 0.3 * P;
            let ring = bar(4e-3, -gap, len + 2.0 * gap, tol);
            let t = Instant::now();
            let Some(die) = join("DIE", topo::subtract(&ring, &b, tol), t, true) else { return };
            let blank = bar(3.3e-3, 0.0, len, tol);
            let t = Instant::now();
            let Some(x) = join("CUT", topo::subtract(&blank, &die, tol), t, true) else { return };
            (x, area * len)
        }
        _ => {
            let half = 5e-3;
            let (z0, thick) = if mode == "blind" { (-len - 2e-3, len + 2e-3) } else { (0.0, len) };
            let block = plate((half, half), z0, thick, tol);
            let t = Instant::now();
            let Some(x) = join("CUT", topo::subtract(&block, &b, tol), t, true) else { return };
            (x, 4.0 * half * half * thick - area * len)
        }
    };
    walls(&body);
    if mode != "rod" { finish(topo::FinishedBody::into_body(body.clone()), tol); }
    measure(&body, want, tol);
}

/// `n` tapped holes in one plate, cut one after another.
fn holes(n: usize, turns: f64, a0: f64, fit: Fit, tol: Tol) {
    println!("CASE mode=holes holes={n} turns={turns}");
    let section = m6();
    let len = turns * P;
    let area: f64 = if arg("plain", 0.0) > 0.0 { std::f64::consts::PI * 2.5e-3 * 2.5e-3 } else {
        section.iter().map(|p| (p.a.1 - p.a.0) * (p.r.0 * p.r.0 + p.r.0 * p.r.1 + p.r.1 * p.r.1) / 6.0).sum()
    };
    let cols = n.min(10);
    let rows = n.div_ceil(cols);
    let pitch = 9e-3;
    let half = (cols as f64 * pitch / 2.0, rows as f64 * pitch / 2.0);
    let mut body = plate(half, 0.0, len, tol);
    let (mut build, mut cut, mut last) = (0.0, 0.0, 0.0);
    let mut tools: Vec<AtRestBody<f64>> = Vec::new();
    for k in 0..n {
        let at = ((k % cols) as f64 * pitch + pitch / 2.0 - half.0, (k / cols) as f64 * pitch + pitch / 2.0 - half.1);
        let t = Instant::now();
        // `plain=1`: the control, a drilled hole.
        let tool = if arg("plain", 0.0) > 0.0 {
            bar_at(at, 2.5e-3, -0.6 * P, len + 1.2 * P, tol)
        } else {
            let r = rod(&section, at, a0 + k as f64 * 0.37, (-0.6 * P, len + 0.6 * P), fit, tol).unwrap();
            topo::finish(topo::Built::of(r.body), tol).unwrap()
        };
        build += secs(t);
        if arg("one", 0.0) > 0.0 { tools.push(tool); continue; }
        let t = Instant::now();
        let Some(x) = join("CUT", topo::subtract(&body, &tool, tol), t, false) else { return };
        last = secs(t);
        cut += last;
        body = x;
    }
    // One cut: the taps, clear of each other, gathered pair by pair first.
    if !tools.is_empty() {
        let t = Instant::now();
        while tools.len() > 1 {
            let mut next = Vec::new();
            let mut it = tools.into_iter();
            while let Some(a) = it.next() {
                next.push(match it.next() {
                    None => a,
                    Some(b) => { let Some(x) = join("GATHER", topo::union(&a, &b, tol), Instant::now(), false) else { return }; x }
                });
            }
            tools = next;
        }
        println!("GATHER {:.3}s", secs(t));
        let t = Instant::now();
        let Some(x) = join("CUT", topo::subtract(&body, &tools[0], tol), t, true) else { return };
        body = x;
    }
    println!("CUTS total {cut:.3}s, last {last:.3}s; tools built and finished {build:.3}s");
    walls(&body);
    finish(topo::FinishedBody::into_body(body.clone()), tol);
    measure(&body, 4.0 * half.0 * half.1 * len - n as f64 * area * len, tol);
}

fn main() {
    let tol = Tol::witness();
    let (turns, a0) = (arg("turns", 1.0), arg("a0", 0.35));
    let fit = Fit { p: arg("p", 5.0) as usize, per_turn: arg("n", 24.0) as usize };
    let mode = sarg("mode").unwrap_or("rod".into());
    if mode == "holes" { return holes(arg("holes", 1.0) as usize, turns, a0, fit, tol); }
    let k = arg("angles", 1.0) as usize;
    for i in 0..k {
        one(&mode, turns, a0 + std::f64::consts::TAU * i as f64 / k as f64, fit, tol);
    }
}
