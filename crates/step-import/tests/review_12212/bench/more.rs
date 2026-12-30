use super::net::{Net, double_point, hairpin, strip, uniform};
use super::proof::ask;
use std::f64::consts::{PI, TAU};
fn sheet(n: usize, f: impl Fn(f64, f64) -> [f64; 3]) -> Net {
    let c = (0..n * n).map(|k| f((k / n) as f64 / (n - 1) as f64, (k % n) as f64 / (n - 1) as f64)).collect();
    Net { pu: 2, pv: 2, ku: uniform(n, 2), kv: uniform(n, 2), nu: n, nv: n, c, w: vec![1.0; n * n] }
}
fn skew() {
    for a in [60.0f64, 45.0, 30.0, 26.0, 25.0, 24.0, 23.0, 22.0, 20.0, 15.0, 10.0, 5.0] {
        let (s, c) = a.to_radians().sin_cos();
        let (r, t) = ask(&sheet(5, |u, v| [u + c * v, s * v, 0.0]));
        eprintln!("SKEW flat parallelogram, sides {a} degrees apart: {r:?} {t:.3}s");
    }
}
fn crease() {
    for turn in [30.0f64, 60.0, 75.0, 80.0, 82.0, 85.0, 90.0, 100.0, 120.0, 150.0] {
        let (s, c) = turn.to_radians().sin_cos();
        let mut two = strip(&[[0., 0.], [0.5, 0.], [1., 0.], [1. + 0.5 * c, 0.5 * s], [1. + c, s]], 2);
        two.ku = vec![0., 0., 0., 0.5, 0.5, 1., 1., 1.];
        let one = strip(&[[0., 0.], [1., 0.], [1. + c, s]], 1);
        eprintln!("CREASE turning {turn} degrees: degree 2 {:?}, degree 1 {:?}", ask(&two), ask(&one));
    }
}
pub fn torus(r: f64, k: f64) -> Net {
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let round: [[f64; 2]; 9] = [[1., 0.], [1., 1.], [0., 1.], [-1., 1.], [-1., 0.], [-1., -1.], [0., -1.], [1., -1.], [1., 0.]];
    let ku = vec![0., 0., 0., 1., 1., 2., 2., 3., 3., 4., 4., 4.];
    let (mut c, mut ws) = (vec![], vec![]);
    for i in 0..9 { for j in 0..9 {
        let rr = 1.0 + r * round[j][0];
        c.push([k * rr * round[i][0], k * rr * round[i][1], k * r * round[j][1]]);
        ws.push([1.0, w][i % 2] * [1.0, w][j % 2]);
    } }
    Net { pu: 2, pv: 2, ku: ku.clone(), kv: ku, nu: 9, nv: 9, c, w: ws }
}
fn size() {
    for k in [1e-3, 0.1, 1.0, 3.0, 10.0, 20.0, 30.0, 50.0, 100.0, 1000.0] {
        let (r, t) = ask(&torus(0.3, k));
        eprintln!("SIZE torus of {k} m: {r:?} {t:.2}s; at eps scaled along: {:?}", super::proof::ask_at(&torus(0.3, k), 1e-9 * k));
    }
}
/// A bar of round section along a coil: one wall in four, each rational by cubic; and whole.
fn spring() {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    for turns in [1usize, 2, 3, 4, 5, 6, 8, 10] { for (what, wire) in [("thin", 0.05), ("thick", 0.15)] {
        let n = 12 * turns + 1;
        let round: [[f64; 2]; 9] = [[1., 0.], [1., 1.], [0., 1.], [-1., 1.], [-1., 0.], [-1., -1.], [0., -1.], [1., -1.], [1., 0.]];
        let make = |cols: std::ops::Range<usize>| {
            let nv = cols.len();
            let (mut c, mut w) = (vec![], vec![]);
            for i in 0..n { for j in cols.clone() {
                let a = TAU * i as f64 / 12.0;
                let r = 1.0 + wire * round[j][0];
                c.push([r * a.cos(), r * a.sin(), 0.5 * i as f64 / 12.0 + wire * round[j][1]]);
                w.push(if j % 2 == 1 { h } else { 1.0 });
            } }
            let mut kv = vec![0., 0., 0.];
            for k in 1..nv / 2 { kv.extend([k as f64; 2]); }
            kv.extend([(nv / 2) as f64; 3]);
            Net { pu: 3, pv: 2, ku: uniform(n, 3), kv, nu: n, nv, c, w }
        };
        let (q, all) = (ask(&make(0..3)), ask(&make(0..9)));
        eprintln!("SPRING {turns} turns, {what}: a quarter {:?} {:.2}s, whole {:?} {:.2}s", q.0, q.1, all.0, all.1);
    } }
}
fn near() {
    for g in [0.05, 0.02, 0.01, 5e-3, 1e-3, 1e-5] { for arch in [0.0, 0.06] {
        let n = hairpin(g, arch);
        eprintln!("NEAR legs {g}, arch {arch}: {:?}; search {:?}", ask(&n), double_point(&n, [false; 2], 60, 0.2).0);
    } }
}
pub fn all(a: &str) {
    for (n, f) in [("skew", skew as fn()), ("crease", crease), ("size", size), ("spring", spring), ("near", near), ("barrels", barrels), ("diagonal", diagonal), ("lofts", lofts), ("bends", bends)] {
        if !a.is_empty() && n.contains(a) { f() }
    }
}
/// The round barrel of one net of the first review's files, larger.
pub fn barrels() {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let round: [[f64; 2]; 9] = [[1., 0.], [1., 1.], [0., 1.], [-1., 1.], [-1., 0.], [-1., -1.], [0., -1.], [1., -1.], [1., 0.]];
    let rowsets: [(&str, Vec<[f64; 2]>); 4] = [
        ("barrel", vec![[1., 0.], [1.4, 1.], [1., 2.]]),
        ("vase", vec![[1., 0.], [1.6, 1.], [0.4, 2.], [0.9, 3.]]),
        ("dished end", vec![[1., 0.], [0.95, 0.3], [0.5, 0.5], [0.1, 0.5]]),
        ("long barrel", vec![[1., 0.], [1.1, 5.], [1., 10.]]),
    ];
    for (name, rows) in &rowsets { for cols in [3usize, 9] {
        for k in [0.01, 1.0, 3.0, 10.0, 30.0, 100.0, 400.0] {
            let nv = rows.len();
            let (mut c, mut w) = (vec![], vec![]);
            for i in 0..cols { for r in rows { c.push([k * r[0] * round[i][0], k * r[0] * round[i][1], k * r[1]]); w.push(if i % 2 == 1 { h } else { 1.0 }); } }
            let mut ku = vec![0., 0., 0.]; for q in 1..cols / 2 { ku.extend([q as f64; 2]); } ku.extend([(cols / 2) as f64; 3]);
            let n = Net { pu: 2, pv: nv.min(3).min(nv - 1), ku, kv: uniform(nv, (nv - 1).min(3)), nu: cols, nv, c, w };
            let (r, t) = ask(&n);
            eprintln!("BARREL {name}, {} turn, {k} m: {r:?} {t:.2}s", if cols == 3 { "a quarter" } else { "the whole" });
        }
    } }
}
/// A loop laid across the chart's diagonals: the crossing's two places differ in u and v opposite ways (or alike).
/// `S = (x(s), t, z(s))`, with `s = (u - v + 1) / 2` and `t = u + v`, or the two exchanged.
pub fn diagonal() {
    let loops = [("loop", [[0.0, 0.0], [2.0, 1.0], [-1.0, 1.0], [1.0, 0.0]], false), ("arch", [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]], true)];
    for (name, row, fine) in loops { for alike in [false, true] { for tall in [0.2, 1.0, 5.0] {
        let bez = |s: f64, x: usize| { let r = 1.0 - s; r*r*r*row[0][x] + 3.0*r*r*s*row[1][x] + 3.0*r*s*s*row[2][x] + s*s*s*row[3][x] };
        // Blossom of the cubic in s, s affine in (u, v): coefficient (i, j) of bidegree (3, 3) by averaging.
        let blossom = |a: [f64; 3], x: usize| {
            let mut c = row.map(|p| p[x]);
            for (k, t) in a.into_iter().enumerate() { for i in 0..3 - k { c[i] = (1.0 - t) * c[i] + t * c[i + 1]; } }
            c[0]
        };
        // b_ij = E over ways of picking 3 slots, each from u (0/1 for i of 3) paired with v (0/1 for j of 3).
        let mut c = vec![];
        for i in 0..4usize { for j in 0..4usize {
            let us = [0, 1, 2].map(|k| if k < i { 1.0 } else { 0.0 });
            let mut p = [0.0; 3];
            let perms = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
            for q in perms {
                let vs = q.map(|k| if k < j { 1.0 } else { 0.0 });
                let sign = if alike { 1.0 } else { -1.0 };
                let s = [0, 1, 2].map(|k| if alike { 0.5 * (us[k] + vs[k]) } else { 0.5 * (us[k] - vs[k] + 1.0) });
                p[0] += blossom(s, 0) / 6.0; p[2] += blossom(s, 1) / 6.0;
            }
            let (u, v) = (i as f64 / 3.0, j as f64 / 3.0);
            p[1] = tall * if alike { u - v } else { u + v };
            c.push(p);
        } }
        let n = Net { pu: 3, pv: 3, ku: uniform(4, 3), kv: uniform(4, 3), nu: 4, nv: 4, c, w: vec![1.0; 16] };
        let m = n.eval(0.7, 0.2); let s = if alike { 0.45 } else { 0.75 };
        assert!((m[0] - bez(s, 0)).abs() < 1e-12, "{} {}", m[0], bez(s, 0));
        for (h, n) in [("", n.clone()), (" turned", n.turned())] {
            let (r, _) = ask(&n);
            println!("DIAG {name}{h}, alike {alike}, tall {tall}: {r:?} {}", if r.is_ok() && !fine { "FALSE CLEARANCE" } else { "" });
        }
    } } }
}
/// The nets a loft of squares makes, by its lean.
pub fn lofts() {
    for lean in [0.0, 1.0, 1.5, 2.0, 2.2, 2.3, 2.4, 2.6, 3.0, 5.0] {
        for width in [0.1, 2.0] {
            let c = [0.0, width].iter().flat_map(|w| (0..3).map(move |i| [w + lean * i as f64 + 0.1 * (i * i) as f64, 0.0, i as f64])).collect();
            let n = Net { pu: 1, pv: 2, ku: uniform(2, 1), kv: uniform(3, 2), nu: 2, nv: 3, c, w: vec![1.0; 6] };
            let (r, t) = ask(&n);
            eprintln!("LOFT WALL leaning {lean} to 1 ({:.0} degrees), {width} wide: {r:?} {t:.3}s", f64::atan(lean).to_degrees());
        }
    }
}
/// A round pipe lofted round a bend of 90 or 180 degrees, one of its four walls, by size.
pub fn bends() {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    for (deg, n) in [(90.0f64, 5usize), (90.0, 9), (180.0, 9), (180.0, 13), (270.0, 13), (360.0, 25), (720.0, 25)] { for r in [0.1, 0.3] { for from in [0, 2] {
        let mut say = format!("BEND {deg} degrees, {n} stations, pipe {r} on 1, wall {from}:");
        for k in [0.01, 0.1, 1.0, 3.0, 10.0, 30.0, 100.0, 300.0] {
            let round: [[f64; 2]; 9] = [[1., 0.], [1., 1.], [0., 1.], [-1., 1.], [-1., 0.], [-1., -1.], [0., -1.], [1., -1.], [1., 0.]];
            let (mut c, mut w) = (vec![], vec![]);
            for i in 0..n { for j in from..from + 3 {
                let a = deg.to_radians() * i as f64 / (n - 1) as f64;
                let q = 1.0 + r * round[j][0];
                c.push([k * q * a.cos(), k * q * a.sin(), k * (r * round[j][1] + if deg > 350.0 { 0.12 * a } else { 0.0 })]);
                w.push(if j % 2 == 1 { h } else { 1.0 });
            } }
            let m = Net { pu: 3, pv: 2, ku: uniform(n, 3), kv: uniform(3, 2), nu: n, nv: 3, c, w };
            let (g, t) = ask(&m);
            say += &format!(" {k}m {}{t:.2}", match g { Ok(()) => "ok", Err(e) => if e == crate::SheetUnshown::Spent { "SPENT" } else { "NEAR" } });
        }
        eprintln!("{say}");
    } } }
}
