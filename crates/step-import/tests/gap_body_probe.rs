//! Scratch, not for main: closed solids whose own flat faces cross, for PR 12100's fault.
//!
//! Two prisms on either side of `y = 0`: their faces there are one face `B`, and their faces on
//! the plane through a line `L` are one face `A`. `A` and `B` share an edge at each end of `L`
//! and pass through each other between the two corners `V` and `V'`, where the next edge is round
//! and starts a fraction of ε off the corner. Each is written as STEP, imported (tier 3) and
//! asked for its embedding. A crossing can only end where the two faces share an edge's end, so a
//! solid that hides one needs a bad corner at both ends.
//!
//! `GB_SCAN=<seed>` draws shapes, `GB_FAR=1` those whose shared edges end out of the bad cell's
//! reach, `GB_SECS`, `GB_PAIRS`; `GB_ONLY=1` asks the crossing pair alone, `GB_WHOLE=1` the body,
//! and `GB_TRACE=1` prints each pair of cells. A line `HOLDS` is a crossing certified apart.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Band, Tol};
use std::collections::BTreeMap;
use step_import::{ImportOptions, StepImport, import_step};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

type P = [f64; 3];
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: P, b: P) -> P { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: P) -> P { let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt(); [a[0] / n, a[1] / n, a[2] / n] }

struct W(Vec<String>);
impl W {
    fn emit(&mut self, s: String) -> usize { let n = self.0.len() + 1; self.0.push(format!("#{n} = {s};")); n }
    fn triple(p: P) -> String { format!("({:.17e}, {:.17e}, {:.17e})", p[0], p[1], p[2]) }
    fn pt(&mut self, p: P) -> usize { self.emit(format!("CARTESIAN_POINT('', {})", Self::triple(p))) }
    fn dir(&mut self, p: P) -> usize { self.emit(format!("DIRECTION('', {})", Self::triple(p))) }
    fn place(&mut self, at: P, z: P, x: P) -> usize { let (p, z, x) = (self.pt(at), self.dir(z), self.dir(x)); self.emit(format!("AXIS2_PLACEMENT_3D('', #{p}, #{z}, #{x})")) }
}

/// Two prisms on either side of the plane `y = 0`, whose faces there are one face `B` and whose
/// faces on the plane through `L` are one face `A`: `A` and `B` share an edge at each end of `L`
/// and pass through each other between `V` and `V'`.
#[derive(Clone, Copy, Debug)]
struct Shape { r: f64, phi: f64, gap: f64, a: [f64; 2], e: f64, h: f64, k: f64 }

impl Shape {
    fn step(self) -> String {
        let Self { r, phi, gap, a, e, h, k } = self;
        let half = 0.25f64;
        let dz = h * k;
        let vv = [-half, dz];
        let n = (half * half + dz * dz).sqrt();
        let d = [half / n, -dz / n];
        // The round edge from `V`: leaves along `phi`, turns with radius `r` (its sign the side), and
        // starts `gap` left of `V`. It ends on x = -0.5.
        let t0 = [phi.cos(), phi.sin()];
        let c = [vv[0] - gap - t0[1] * r, vv[1] + t0[0] * r];
        let out = {
            let dx = -0.5 - c[0];
            let q = (r * r - dx * dx).sqrt();
            let (p, m) = (c[1] + q, c[1] - q);
            if (p - vv[1]).abs() < (m - vv[1]).abs() { p } else { m }
        };
        let g = [-0.5, 0.75 * h / 2.0];
        let es = [vv[0] - e * d[0], vv[1] - e * d[1]];
        // `B`, counter-clockwise in (x, z) or not: the walk below orients it.
        let b2: [[f64; 2]; 12] = [vv, es, g, [-0.5, h / 2.0], [0.5, h / 2.0], [0.5, -out], [-vv[0], -vv[1]], [-es[0], -es[1]], [0.5, -g[1]], [0.5, -h / 2.0], [-0.5, -h / 2.0], [-0.5, out]];
        let mut v: Vec<P> = b2.iter().map(|p| [p[0], 0.0, p[1]]).collect();
        let lower = [0usize, 11, 10, 9, 8, 7];
        let upper = [6usize, 5, 4, 3, 2, 1];
        for &k in &lower { v.push([b2[k][0], -a[0], b2[k][1]]); }
        for &k in &upper { v.push([b2[k][0], a[1], b2[k][1]]); }
        let (lo, up) = (|i: usize| 12 + i, |i: usize| 18 + i);
        let mut faces: Vec<Vec<usize>> = vec![
            vec![0, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1],
            vec![0, lo(0), lo(5), 7, 6, up(0), up(5), 1],
            (0..6).map(lo).collect(),
            (0..6).map(up).collect(),
        ];
        for i in 0..5 { faces.push(vec![lower[i], lower[i + 1], lo(i + 1), lo(i)]); }
        for i in 0..5 { faces.push(vec![upper[i], upper[i + 1], up(i + 1), up(i)]); }
        let mut done = vec![0usize];
        let uses = |f: &Vec<usize>| -> Vec<(usize, usize)> { (0..f.len()).map(|i| (f[i], f[(i + 1) % f.len()])).collect() };
        if std::env::var_os("GB_FLIP").is_some() { faces[0].reverse(); }
        while done.len() < faces.len() {
            for f in 0..faces.len() {
                if done.contains(&f) { continue; }
                let known: Vec<(usize, usize)> = done.iter().flat_map(|&g| uses(&faces[g])).collect();
                let mine = uses(&faces[f]);
                if mine.iter().any(|e| known.contains(e)) { faces[f].reverse(); done.push(f); }
                else if mine.iter().any(|&(a, b)| known.contains(&(b, a))) { done.push(f); }
            }
        }
        let mut w = W(Vec::new());
        let vp: Vec<usize> = v.iter().map(|&p| { let c = w.pt(p); w.emit(format!("VERTEX_POINT('', #{c})")) }).collect();
        let mut edges = BTreeMap::<(usize, usize), usize>::new();
        for (p, q, y, s) in [(0, 11, 0.0, 1.0), (lo(0), lo(1), -a[0], 1.0), (6, 5, 0.0, -1.0), (up(0), up(1), a[1], -1.0)] {
            let centre = [s * c[0], y, s * c[1]];
            let refd = unit([s * (vv[0] - gap - c[0]), 0.0, s * (vv[1] - c[1])]);
            let axis = cross(refd, [s * t0[0], 0.0, s * t0[1]]);
            let pl = w.place(centre, [0.0, axis[1].signum(), 0.0], refd);
            let circ = w.emit(format!("CIRCLE('', #{pl}, {:.17e})", r.abs()));
            edges.insert((p, q), w.emit(format!("EDGE_CURVE('', #{}, #{}, #{circ}, .T.)", vp[p], vp[q])));
        }
        let mut ids = Vec::new();
        // The prism whose skin faces outward, first.
        let first: Vec<usize> = match std::env::var("GB_FIRST").ok().and_then(|s| s.parse::<usize>().ok()) { Some(k) => vec![k], None => if a[1] > a[0] { vec![3, 11, 12, 10, 13] } else { vec![2, 6, 7, 5, 8] } };
        let order: Vec<usize> = first.iter().copied().chain((0..faces.len()).filter(|i| !first.contains(i))).collect();
        for n in order {
            let f = &faces[n];
            let mut oriented = Vec::new();
            for (a, b) in uses(f) {
                let (e, along) = if let Some(&e) = edges.get(&(a, b)) { (e, true) } else if let Some(&e) = edges.get(&(b, a)) { (e, false) } else {
                    let dv = unit(sub(v[b], v[a]));
                    let (p, q) = (w.pt(v[a]), w.dir(dv));
                    let vec = w.emit(format!("VECTOR('', #{q}, 1.0)"));
                    let l = w.emit(format!("LINE('', #{p}, #{vec})"));
                    let e = w.emit(format!("EDGE_CURVE('', #{}, #{}, #{l}, .T.)", vp[a], vp[b]));
                    edges.insert((a, b), e); (e, true)
                };
                oriented.push(w.emit(format!("ORIENTED_EDGE('', *, *, #{e}, {})", if along { ".T." } else { ".F." })));
            }
            let newell = f.iter().enumerate().fold([0.0; 3], |s, (i, &a)| { let c = cross(sub(v[a], v[f[0]]), sub(v[f[(i + 1) % f.len()]], v[f[0]])); [s[0] + c[0], s[1] + c[1], s[2] + c[2]] });
            let normal = unit(newell);
            let (surface, sense) = if n == 4 || n == 9 {
                let s = if n == 4 { 1.0 } else { -1.0 };
                let centre = [s * c[0], 0.0, s * c[1]];
                let mid = v[f[0]];
                let radial = sub(mid, [centre[0], mid[1], centre[2]]);
                let p = w.place(centre, [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
                (w.emit(format!("CYLINDRICAL_SURFACE('', #{p}, {:.17e})", r.abs())), normal[0] * radial[0] + normal[2] * radial[2] > 0.0)
            } else {
                let (at, z, x) = match n {
                    0 | 2 | 3 => ([0.0, v[f[0]][1], 0.0], [0.0, normal[1].signum(), 0.0], [1.0, 0.0, 0.0]),
                    1 => (v[0], unit([normal[0], 0.0, normal[2]]), [d[0], 0.0, d[1]]),
                    _ => { let e = unit(sub(v[f[1]], v[f[0]])); (v[f[0]], normal.map(|x| if x.abs() < 1e-12 { 0.0 } else { x }), e.map(|x| if x.abs() < 1e-12 { 0.0 } else { x })) }
                };
                let p = w.place(at, z, x);
                (w.emit(format!("PLANE('', #{p})")), true)
            };
            let list = oriented.iter().map(|o| format!("#{o}")).collect::<Vec<_>>().join(", ");
            let l = w.emit(format!("EDGE_LOOP('', ({list}))"));
            let b = w.emit(format!("FACE_OUTER_BOUND('', #{l}, .T.)"));
            ids.push(w.emit(format!("ADVANCED_FACE('', (#{b}), #{surface}, {})", if sense { ".T." } else { ".F." })));
        }
        let list = ids.iter().map(|o| format!("#{o}")).collect::<Vec<_>>().join(", ");
        let shell = w.emit(format!("CLOSED_SHELL('', ({list}))"));
        let solid = w.emit(format!("MANIFOLD_SOLID_BREP('', #{shell})"));
        let length = w.emit("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($, .METRE.) )".into());
        let angle = w.emit("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) )".into());
        let ball = w.emit("( NAMED_UNIT(*) SI_UNIT($, .STERADIAN.) SOLID_ANGLE_UNIT() )".into());
        let near = w.emit(format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({:?}), #{length}, 'accuracy', '')", Tol::witness().eps()));
        let context = w.emit(format!("( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{near})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{length}, #{angle}, #{ball})) REPRESENTATION_CONTEXT('', '') )"));
        let origin = w.place([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        w.emit(format!("ADVANCED_BREP_SHAPE_REPRESENTATION('', (#{origin}, #{solid}), #{context})"));
        format!("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''), '2;1');\nFILE_NAME('', '', (''), (''), '', '', '');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n", w.0.join("\n"))
    }
}

#[test]
fn gap_body() {
    let eps = Tol::witness().eps();
    let mut shapes = Vec::new();
    for r in [-1.5, 1.5] { for phi in [200.0f64, 215.0] { for g in [0.1, 0.0, 0.5] { for a in [[0.06, 0.03], [0.03, 0.06]] {
        shapes.push(Shape { r, phi: phi.to_radians(), gap: g * eps, a, e: 0.05, h: 0.4, k: 0.125 });
    } } } }
    let few = std::env::var("GB_FEW").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(usize::MAX);
    let scan = std::env::var("GB_SCAN").ok().and_then(|s| s.parse::<u64>().ok());
    if let Some(seed) = scan {
        shapes.clear();
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut u = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 11) as f64 / (1u64 << 53) as f64 };
        for _ in 0..100_000 {
            let h = 0.08 * 10f64.powf(u());
            let t = h.min(0.4) * 0.3 * 10f64.powf(-1.3 * u());
            let q = 1.2 + 2.0 * u();
            let h = if std::env::var_os("GB_FAR").is_some() { 0.06 * 6f64.powf(u()) } else { h };
            let far = (0.015625 + h * h / 4.0).sqrt() - 0.125;
            shapes.push(Shape { r: (if u() < 0.5 { 1.0 } else { -1.0 }) * 0.6 * 10f64.powf(u()), phi: (184.0 + 70.0 * u()).to_radians(), gap: [0.1, 0.5, 1e-3][(u() * 3.0) as usize] * eps, a: [t / q, t], e: if std::env::var_os("GB_FAR").is_some() { far * (1.02 + u()) + 0.005 } else { 0.01 * 25f64.powf(u()) }, h, k: [0.125, 0.25, 0.0625, 0.0][(u() * 4.0) as usize] });
        }
    }
    let started = std::time::Instant::now();
    let secs = std::env::var("GB_SECS").ok().and_then(|s| s.parse::<f64>().ok()).unwrap_or(1e9);
    let mut tally = BTreeMap::<String, u32>::new();
    for s in shapes.into_iter().take(few) {
        if started.elapsed().as_secs_f64() > secs { break; }
        if s.e >= 0.24 || (scan.is_some() && !(0.75 * s.h / 2.0 > s.h * s.k + 0.25 * s.e)) { continue; }
        let Ok(text) = std::panic::catch_unwind(|| s.step()) else { continue };
        let what = format!("r {} phi {:.0} a {:?} gap {:.2} eps", s.r, s.phi.to_degrees(), s.a, s.gap / eps);
        let body = match import_step(&text, &ImportOptions::default(), Tol::witness()) {
            Ok(StepImport::Solid { body, .. }) => body,
            Ok(_) => { println!("BODY {what}: a wireframe"); continue; }
            Err(e) if scan.is_some() => { *tally.entry(format!("import {}", format!("{e:?}").split(|c: char| c == '[').nth(1).unwrap_or("?").chars().take(24).collect::<String>())).or_default() += 1; continue; }
            Err(e) => { println!("BODY {what}: import refuses {}", format!("{e:?}").chars().take(700).collect::<String>()); continue; }
        };
        if scan.is_none() { println!("BODY {what}: imports and finishes, {} faces", body.faces().count()); }
        let name = |f: topo::FaceKey| -> String {
            match body.face_surface(f) { Ok(geom::Surface::Plane { frame }) => { let (o, a) = (frame.origin(), frame.axis()); let k = o.x * a.x + o.y * a.y + o.z * a.z; format!("{}{}={:.2}", if a.x + a.y + a.z > 0.0 { '+' } else { '-' }, if a.x.abs() > 0.5 { 'x' } else if a.y.abs() > 0.5 { 'y' } else { 'z' }, k.abs()) } Ok(_) => "round".into(), Err(_) => "?".into() }
        };
        if std::env::var_os("GB_TRACE").is_some() { eprintln!("SHAPE e {:.4} h {:.4} k {} a {:.4} {:.4} gap {:.3} phi {:.1} r {:.2}", s.e, s.h, s.k, s.a[0], s.a[1], s.gap / eps, s.phi.to_degrees(), s.r); }
        let budget = std::env::var("GB_PAIRS").ok().and_then(|s| s.parse().ok()).unwrap_or(1500);
        let fs: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let sweep = topo::clearance::Sweep { bound: topo::clearance::ClearanceBound::StrictlyPositive, band: Band::linear(Tol::witness()).unwrap(), budgets: Budgets { max_cell_depth: std::env::var("GB_DEPTH").ok().and_then(|s| s.parse().ok()).unwrap_or(DEFAULT_MAX_CELL_DEPTH), max_cell_pairs: budget } };
        let geometric = body.geometric();
        let only = std::env::var("GB_ONLY").is_ok();
        for a in 0..fs.len() { for b in a + 1..fs.len() {
            let pair = [name(fs[a]), name(fs[b])];
            let through = |f: topo::FaceKey| match body.face_surface(f) { Ok(geom::Surface::Plane { frame }) => { let (o, a) = (frame.origin(), frame.axis()); let k = (o.x * a.x + o.y * a.y + o.z * a.z).abs() < 1e-9; if k && a.y.abs() > 0.9 { 1 } else if k && a.y.abs() < 1e-9 { 2 } else { 0 } } _ => 0 };
            let cross = through(fs[a]) + through(fs[b]) == 3;
            if only && !cross { continue; }
            let w = |f, which| topo::clearance::Side::windows_of(&geometric, vec![f], which).expect("a window");
            let r = sweep.run(&w(fs[a], topo::clearance::Which::First), &w(fs[b], topo::clearance::Which::Second), true, |_| Err::<(), _>("none".to_owned()));
            let v = format!("{:?}", r.verdict);
            if scan.is_some() { *tally.entry(format!("pair {}", v.chars().take(28).collect::<String>())).or_default() += 1; if v.starts_with("Holds") { println!("HOLDS {s:?} splits {} discharged {}", r.receipt.splits, r.receipt.discharged); } }
            else if cross || !v.starts_with("Holds") { println!("  {}{} x {}: {} splits {} discharged {} refused {} violated {}", if cross { "THE CROSSING PAIR " } else { "" }, pair[0], pair[1], v.chars().take(1500).collect::<String>(), r.receipt.splits, r.receipt.discharged, r.receipt.refused, r.receipt.violated); }
        } }
        if std::env::var("GB_WHOLE").is_ok() {
            let r = topo::clearance::embedded(&geometric, fs, Band::linear(Tol::witness()).unwrap(), Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 });
            println!("  WHOLE {}", match &r.verdict { Embedding::Embedded => "EMBEDDED, AND IT CROSSES ITSELF".into(), v => format!("{v:?}").chars().take(400).collect::<String>() });
        }
    }
    println!("TALLY {tally:#?}");
}
