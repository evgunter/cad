use crate::*;

fn inside(ring: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut w = 0i32;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let c = (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
        if a.1 <= y && b.1 > y && c > 0.0 { w += 1 }
        if a.1 > y && b.1 <= y && c < 0.0 { w -= 1 }
    }
    w != 0
}
/// The ring of a run of walls (material to the left), square at both ends.
fn ring(path: &[(f64, f64)], t: f64) -> Vec<(f64, f64)> {
    let ns: Vec<_> = path.windows(2).map(|w| {
        let d = (w[1].0 - w[0].0, w[1].1 - w[0].1); let l = d.0.hypot(d.1); (-d.1 / l, d.0 / l)
    }).collect();
    let k = path.len() - 1;
    let inn: Vec<_> = (0..=k).map(|i| {
        let (m, n) = (ns[i.saturating_sub(1)], ns[i.min(k - 1)]);
        let s = t / (1.0 + m.0 * n.0 + m.1 * n.1);
        (path[i].0 + (m.0 + n.0) * s, path[i].1 + (m.1 + n.1) * s)
    }).collect();
    path.iter().copied().chain(inn.into_iter().rev()).collect()
}
fn at2(o: &[(f64, f64)], i: usize) -> ([f64; 3], [f64; 3]) {
    let (a, b) = (o[i], o[(i + 1) % o.len()]);
    ([a.0, a.1, 0.0], [b.1 - a.1, a.0 - b.0, 0.0])
}
/// Opens the sides `sides` (indices of the outline's edges) of a bar and
/// checks membership between the flat ends against the 2D rings.
fn section(what: &str, o: &[(f64, f64)], sides: &[usize], t: f64) -> Option<AtRestBody<f64>> {
    let h = 40.0;
    let b = flatbar(o, h);
    let mut f = vec![];
    for &i in sides { let (p, n) = at2(o, i); f.extend(on_plane(&b, p, n)); }
    let k = o.len();
    let mut rings = vec![];
    for &s in sides {
        if sides.contains(&((s + 1) % k)) { continue }
        let mut path = vec![o[(s + 1) % k]];
        let mut i = (s + 1) % k;
        while !sides.contains(&i) { i = (i + 1) % k; path.push(o[i]); }
        rings.push(ring(&path, t));
    }
    let member = |q: [f64; 3]| (q[2] > t * 1.5 && q[2] < h - t * 1.5).then(|| rings.iter().any(|r| inside(r, q[0], q[1])));
    audit(what, &b, &f, t, None, Some(&member))
}

pub fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    // Sanity: the oracle agrees on plain leaning walls.
    section("lean in", &[(0., 0.), (30., 0.), (20., 40.), (10., 40.)], &[2], 2.0);
    section("lean out", &[(10., 0.), (20., 0.), (30., 40.), (0., 40.)], &[2], 2.0);
    section("two openings", &[(0., 0.), (25., 0.), (30., 20.), (0., 20.)], &[1, 2], 2.0);
    // A spike that pokes through the lengthened inner wall and not the end.
    // The wall leans out, foot (0,0) to (-L,10); the sliver above the mouth
    // is bounded by the end, the mouth's plane and the inner wall's run-on.
    for lean in [3.0, 5.0, 10.0] {
        for t in [1.0, 2.0] {
            let l = f64::hypot(lean, 10.0);
            let n = (10.0 / l, lean / l);
            // inner corner of the end, and where the inner wall crosses y = 10
            let p = (-lean + t * n.0, 10.0 + t * n.1);
            let c = (-lean + t / n.0, 10.0);
            // tip: inside the triangle, near the middle of the inner side
            let m = (0.5 * (p.0 + c.0), 0.5 * (p.1 + c.1));
            for depth in [0.05, 0.15] {
                let tip = (m.0 - depth * t, m.1);
                for (dn, up) in [(-0.01, 0.10), (0.01, 0.2), (0.0, 0.05)] {
                    let x1 = 25.0;
                    let o = [
                        (-lean, 10.), (0., 0.), (60., 0.), (60., 30.), (x1, tip.1 + 0.5 * 14.0 + up * (x1 - tip.0)),
                        tip, (45., tip.1 + dn * (45. - tip.0)), (45., 5.), (40., 5.), (40., 10.),
                    ];
                    section(&format!("spike lean {lean} depth {depth} dn {dn} up {up}"), &o, &[9], t);
                    let o = [
                        (-lean, 10.), (0., 0.), (60., 0.), (60., 30.), (50., tip.1 + up * (50. - tip.0)),
                        tip, (45., tip.1 + dn * (45. - tip.0)), (45., 5.), (40., 5.), (40., 10.),
                    ];
                    section(&format!("thin spike lean {lean} depth {depth} dn {dn} up {up}"), &o, &[9], t);
                }
            }
        }
    }
}
