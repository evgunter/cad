//! Review probe: random boxy bodies, opened at a random flat face, held to a
//! voxel model of the operand less its hollow, cell by cell on every plane.
//! args: survey SEED N [step]
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use geom_core::{Point2, Tol};
use std::collections::BTreeMap;
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, Body, FaceKey};

const N: usize = 38; // cells an axis, 4 of margin
const M: i32 = 4;
#[derive(Clone)]
struct Vox(Vec<bool>);
fn ix(p: [i32; 3]) -> Option<usize> {
    if p.iter().any(|&c| c < 0 || c >= N as i32) { return None; }
    Some((p[0] as usize * N + p[1] as usize) * N + p[2] as usize)
}
impl Vox {
    fn new() -> Self { Vox(vec![false; N * N * N]) }
    fn at(&self, p: [i32; 3]) -> bool { ix(p).is_some_and(|i| self.0[i]) }
    fn fill(&mut self, b: [[i32; 2]; 3], v: bool) {
        for x in b[0][0]..b[0][1] { for y in b[1][0]..b[1][1] { for z in b[2][0]..b[2][1] {
            if let Some(i) = ix([x + M, y + M, z + M]) { self.0[i] = v; }
        }}}
    }
    fn vol(&self) -> usize { self.0.iter().filter(|&&b| b).count() }
    fn erode(&self, t: i32) -> Self {
        let mut cur = self.clone();
        for a in 0..3 {
            let mut out = Vox::new();
            for p in cells() {
                let ok = (-t..=t).all(|d| { let mut q = p; q[a] += d; cur.at(q) });
                out.0[ix(p).unwrap()] = ok;
            }
            cur = out;
        }
        cur
    }
    fn parts(&self) -> usize {
        let mut seen = vec![false; self.0.len()];
        let mut n = 0;
        for p in cells() {
            let i = ix(p).unwrap();
            if !self.0[i] || seen[i] { continue; }
            n += 1;
            let mut st = vec![p]; seen[i] = true;
            while let Some(q) = st.pop() {
                for a in 0..3 { for s in [-1, 1] {
                    let mut r = q; r[a] += s;
                    if let Some(j) = ix(r) { if self.0[j] && !seen[j] { seen[j] = true; st.push(r); } }
                }}
            }
        }
        n
    }
}
fn cells() -> impl Iterator<Item = [i32; 3]> {
    (0..N as i32).flat_map(|x| (0..N as i32).flat_map(move |y| (0..N as i32).map(move |z| [x, y, z])))
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: i32) -> i32 { (self.next() % n as u64) as i32 }
    fn span(&mut self, lo: i32, hi: i32, min: i32) -> [i32; 2] {
        loop { let (a, b) = (lo + self.below(hi - lo + 1), lo + self.below(hi - lo + 1)); if b - a >= min { return [a, b]; } }
    }
}
type Bx = [[i32; 2]; 3];
fn block(b: Bx) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let c = |v: i32| f64::from(v) * 1e-3;
    let v = [(0, 0), (1, 0), (1, 1), (0, 1)].iter().map(|&(i, j)| (Point2::new(c(b[0][i]), c(b[1][j])), 0.0)).collect();
    finished("block", prism_at(v, c(b[2][0]), c(b[2][1] - b[2][0]), tol), tol)
}
type Cover = BTreeMap<(usize, i32, i32, i32), Vec<(i32, FaceKey)>>;
/// Which triangles cover each cell of each whole plane, with the way they face.
fn cover(mesh: &mesh::Mesh) -> (Cover, usize) {
    let mut out: Cover = BTreeMap::new();
    let mut off = 0;
    for patch in &mesh.patches { for tri in &patch.triangles {
        let p: Vec<[f64; 3]> = tri.iter().map(|&i| { let q = mesh.positions[i as usize]; [q.x * 1e3, q.y * 1e3, q.z * 1e3] }).collect();
        let Some(a) = (0..3).find(|&a| (p[0][a] - p[1][a]).abs() < 1e-6 && (p[0][a] - p[2][a]).abs() < 1e-6 && (p[0][a] - p[0][a].round()).abs() < 1e-6) else { off += 1; continue };
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        let area = |p: [f64; 3], q: [f64; 3], r: [f64; 3]| (q[u] - p[u]) * (r[v] - p[v]) - (q[v] - p[v]) * (r[u] - p[u]);
        let s = area(p[0], p[1], p[2]).signum();
        let lo = |a: usize| p.iter().map(|q| q[a]).fold(f64::MAX, f64::min).floor() as i32;
        let hi = |a: usize| p.iter().map(|q| q[a]).fold(f64::MIN, f64::max).ceil() as i32;
        for i in lo(u)..hi(u) { for j in lo(v)..hi(v) {
            let mut c = [0.0; 3]; c[u] = f64::from(i) + 0.3713; c[v] = f64::from(j) + 0.4391;
            if (0..3).all(|k| area(p[k], p[(k + 1) % 3], c) * s > 0.0) {
                out.entry((a, p[0][a].round() as i32, i, j)).or_default().push((s as i32, patch.face));
            }
        }}
    }}
    (out, off)
}
fn want(v: &Vox) -> BTreeMap<(usize, i32, i32, i32), i32> {
    let mut out = BTreeMap::new();
    for p in cells() { if !v.at(p) { continue; } for a in 0..3 { for s in [-1i32, 1] {
        let mut q = p; q[a] += s;
        if !v.at(q) { out.insert((a, p[a] - M + i32::from(s > 0), p[(a + 1) % 3] - M, p[(a + 2) % 3] - M), s); }
    }}}
    out
}
/// The cells where the mesh and the model differ, and how many are covered more than once.
fn differ(m: &mesh::Mesh, v: &Vox) -> (usize, usize, usize) {
    let (got, off) = cover(m);
    let want = want(v);
    let twice = got.values().filter(|c| c.len() > 1).count();
    let bad = want.iter().filter(|(k, s)| got.get(k).map(|c| c.iter().map(|x| x.0).collect::<Vec<_>>()) != Some(vec![**s])).count()
        + got.keys().filter(|k| !want.contains_key(k)).count();
    (bad, twice, off)
}
fn volume(b: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure.volume * 1e9
}
fn back(b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    let tol = Tol::witness();
    let text = step_export::step_string(b, &step_export::StepOptions::default(), tol).map_err(|e| format!("export {e:?}"))?;
    match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
        Ok(step_import::StepImport::Solid { body, .. }) => Ok(body),
        Ok(_) => Err("import: not a solid".into()),
        Err(e) => Err(format!("import {}", e.render())),
    }
}
/// The region of the boundary that holds a boundary cell: 4-connected, one plane and way.
fn region(v: &Vox, at: ([i32; 3], usize, i32)) -> Vec<[i32; 3]> {
    let (p, a, s) = at;
    let on = |q: [i32; 3]| { let mut r = q; r[a] += s; v.at(q) && !v.at(r) };
    let mut seen = vec![p]; let mut st = vec![p];
    while let Some(q) = st.pop() { for b in [(a + 1) % 3, (a + 2) % 3] { for d in [-1, 1] {
        let mut r = q; r[b] += d;
        if on(r) && !seen.contains(&r) { seen.push(r); st.push(r); }
    }}}
    seen
}
fn short(e: &str) -> String { e.chars().take(1200).collect::<String>().replace('\n', " ") }

fn run(tag: &str, ops: &[(bool, Bx)], cell: Option<([i32; 3], usize, i32)>, rng: &mut Rng, t: i32, step: bool) {
    let tol = Tol::witness();
    let mut v = Vox::new();
    let mut body: Option<AtRestBody<f64>> = None;
    for &(add, b) in ops {
        v.fill(b, add);
        let tool = block(b);
        body = match body {
            None => Some(tool),
            Some(old) => {
                let made = if add { topo::union(&old, &tool, tol) } else { topo::subtract(&old, &tool, tol) };
                let Ok(made) = made else { println!("{tag} SKIP boolean"); return };
                let Some(made) = made.body() else { println!("{tag} SKIP empty"); return };
                Some(finished("part", Body::clone(&made.body), tol))
            }
        };
    }
    let mut body = body.unwrap();
    if v.parts() != 1 { println!("{tag} SKIP parts"); return; }
    if step { body = match back(&body) { Ok(b) => b, Err(e) => { println!("{tag} SKIP step {}", short(&e)); return } }; }
    let Ok(m) = mesh::tessellate(&body, 1e-4, tol) else { println!("{tag} SKIP mesh"); return };
    if differ(&m, &v) != (0, 0, 0) { println!("{tag} SKIP operand differs {:?}", differ(&m, &v)); return; }
    let cell = cell.unwrap_or_else(|| {
        let all: Vec<_> = cells().filter(|&p| v.at(p)).flat_map(|p| (0..3).flat_map(move |a| [-1, 1].map(|s| (p, a, s)))).filter(|&(p, a, s)| { let mut q = p; q[a] += s; !v.at(q) }).collect();
        all[rng.below(all.len() as i32) as usize]
    });
    let (p, a, s) = cell;
    let (cov, _) = cover(&m);
    let key = (a, p[a] - M + i32::from(s > 0), p[(a + 1) % 3] - M, p[(a + 2) % 3] - M);
    let face = cov[&key][0].1;
    let part = region(&v, cell);
    // How many of the region's sides a wall rises from.
    let mut rises = 0; let mut falls = 0;
    for q in &part { for b in [(a + 1) % 3, (a + 2) % 3] { for d in [-1, 1] {
        let mut r = *q; r[b] += d; if part.contains(&r) { continue; }
        if v.at(r) { rises += 1 } else { falls += 1 }
    }}}
    let mut grown = v.clone();
    for q in &part { for k in 1..=t { let mut r = *q; r[a] += s * k; if let Some(i) = ix(r) { grown.0[i] = true; } } }
    let hollow = grown.erode(t);
    let mut left = v.clone();
    for (l, h) in left.0.iter_mut().zip(&hollow.0) { *l &= !h; }
    let mut hol = v.clone(); for (l, h) in hol.0.iter_mut().zip(&hollow.0) { *l &= h; }
    let kind = if rises == 0 { "falls" } else if falls == 0 { "rises" } else { "mixed" };
    let desc = format!("{tag} t={t} {kind} hollow_parts={} left_parts={} cell={cell:?} ops={ops:?}", hol.parts(), left.parts());
    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::shell_open(&body, f64::from(t) * 1e-3, &[face], tol, geom_core::WorkAllowance::ONE)));
    match made {
        Err(_) => println!("PANIC {desc}"),
        Ok(Err(e)) => println!("REFUSED {desc} :: {}", short(&e.to_string())),
        Ok(Ok(made)) => {
            let cup = &made.body;
            let tier3 = topo::validate_geometric(cup, tol).is_ok();
            let vol = volume(cup);
            let good = (vol - left.vol() as f64).abs() < 1e-6 * vol;
            match mesh::tessellate(cup, 1e-4, tol) {
                Err(e) => println!("NOMESH {desc} tier3={tier3} vol={vol} want={} :: {}", left.vol(), short(&format!("{e:?}"))),
                Ok(m) => {
                    let d = differ(&m, &left);
                    let ck = mesh::validate::check_mesh(&m).is_ok();
                    let trip = match back(cup) { Ok(b) => ((volume(&b) - vol).abs() < 1e-6 * vol).to_string(), Err(e) => short(&e) };
                    let word = if good && d == (0, 0, 0) && ck && tier3 { "OK" } else { "WRONG" };
                    println!("{word} {desc} tier3={tier3} mesh={ck} vol={vol:.4} want={} bad/twice/off={d:?} cells={}/{}/{} step={trip}", left.vol(), cup.faces().count(), cup.edges().count(), cup.vertices().count());
                }
            }
        }
    }
}
fn c(x: i32, y: i32, z: i32, a: usize, s: i32) -> Option<([i32; 3], usize, i32)> { Some(([x + M, y + M, z + M], a, s)) }
fn main() {
    std::panic::set_hook(Box::new(|i| println!("  panic: {}", short(&i.to_string()))));
    let args: Vec<String> = std::env::args().collect();
    let step = args.iter().any(|a| a == "step");
    if args[1] == "named" {
        let r = &mut Rng(1);
        let ell = [(true, [[0, 30], [0, 12], [0, 20]]), (true, [[0, 12], [0, 30], [0, 20]])];
        for t in [1, 2] {
            run("ell", &ell, c(20, 11, 10, 1, 1), r, t, step);
            // a square hole down through the foot, k from the leg's wall
            for k in 1..6 {
                let mut o = ell.to_vec(); o.push((false, [[12 + k, 12 + k + 6], [-1, 13], [7, 13]]));
                run(&format!("ell-hole-{k}"), &o, c(28, 11, 10, 1, 1), r, t, step);
                // a blind pocket in the same place
                let mut o = ell.to_vec(); o.push((false, [[12 + k, 12 + k + 6], [6, 13], [7, 13]]));
                run(&format!("ell-pocket-{k}"), &o, c(28, 11, 10, 1, 1), r, t, step);
            }
            // a step of height h
            for h in 1..5 {
                run(&format!("step-{h}"), &[(true, [[0, 30], [0, 12], [0, 20]]), (true, [[0, 12], [0, 12 + h], [0, 20]])], c(20, 11, 10, 1, 1), r, t, step);
            }
            // an arm's foot, k from the plate's side
            for k in 1..5 {
                run(&format!("arm-foot-{k}"), &[(true, [[0, 20], [0, 30], [0, 10]]), (true, [[12, 20 - k], [8, 22], [5, 26]]), (true, [[12, 30], [8, 22], [18, 26]]), (true, [[23, 30], [8, 22], [2, 26]]), (true, [[18, 30], [8, 22], [1, 8]])], c(2, 2, 9, 2, 1), r, t, step);
            }
            // a boss k from a rising wall, that is joined to it higher up
            for k in 1..6 {
                run(&format!("handle-{k}"), &[(true, [[0, 30], [0, 30], [0, 8]]), (true, [[0, 8], [0, 30], [0, 28]]), (true, [[8 + k, 16 + k], [8, 22], [5, 28]]), (true, [[4, 16 + k], [8, 22], [20, 28]])], c(28, 28, 7, 2, 1), r, t, step);
            }
        }
        return;
    }
    let seed: u64 = args[2].parse().unwrap();
    let n: u64 = args[3].parse().unwrap();
    for k in seed..seed + n {
        let mut r = Rng(k.wrapping_mul(0x1234567));
        let mut ops: Vec<(bool, Bx)> = vec![(true, [r.span(0, 30, 16), r.span(0, 30, 16), r.span(0, 30, 12)])];
        for _ in 0..1 + r.below(4) {
            let add = r.below(2) == 0;
            let b = [r.span(0, 30, 6), r.span(0, 30, 6), r.span(0, 30, 6)];
            ops.push((add, b));
        }
        let t = if r.below(5) == 0 { 2 } else { 1 };
        run(&format!("s{k}"), &ops, None, &mut r, t, step);
    }
}
