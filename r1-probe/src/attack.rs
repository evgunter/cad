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
    let b = match quiet(|| flatbar(o, h)) { Ok(b) => b, Err(e) => { println!("NOBODY {what} {}", e.chars().take(120).collect::<String>()); return None } };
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

/// A needle, point down, over the sliver a leaning wall adds above the mouth:
/// it stands `gap` over the mouth's plane at `x` thicknesses from the edge.
fn needles() {
    let lean = 3.0;
    let o = [(0., 0.), (30., 0.), (30. + lean, 10.), (-lean, 10.)];
    for t in [1.0, 2.0] {
        for x in [0.5, 0.97, 1.0, 1.02, 1.2] {
            for gap in [0.0, 0.02] {
                let b = flatbar(&o, 40.);
                let at = [(-lean + x * t) * 1e-3, (10. + gap * t) * 1e-3, 0.02];
                // A slim four-sided pyramid, apex at `at`, base 20 mm above.
                let w = 0.004;
                let base = [[at[0] - w * 0.1, 0.030, at[2] - w], [at[0] + 1.9 * w, 0.030, at[2]], [at[0] - w * 0.1, 0.030, at[2] + w]];
                let what = format!("needle at {x}t gap {gap}t");
                let mut turned = base; turned.reverse();
                let n = quiet(|| topo::test_support::meeting::posed_pyramid(&base, at, &Pose::rest(), tol()))
                    .or_else(|_| quiet(|| topo::test_support::meeting::posed_pyramid(&turned, at, &Pose::rest(), tol())));
                let n = match n { Ok(n) => n, Err(e) => { println!("NOBODY {what} {e}"); continue } };
                let u = match quiet(|| topo::union(&b, &n, tol())) { Ok(Ok(u)) => u, Ok(Err(e)) => { println!("NOBODY {what} {e}"); continue } Err(e) => { println!("NOBODY {what} {e}"); continue } };
                let Some(u) = u.body() else { continue };
                let f = on_plane(&u.body, [0., 10., 0.], [0., 1., 0.]);
                audit(&format!("{what} solids {}", u.body.solids().count()), &u.body, &f, t, None, None);
            }
        }
    }
}

/// A plate with a neck between two notches, whose far ends lean in by more:
/// the opened face goes into the cavity by the far ends' depth, so the gates
/// read the neck's sides only up to there.
fn necks() {
    for (far, near) in [(0.0, 0.3), (1.2, 0.3), (1.2, 0.05), (1.2, -0.05), (3.0, 0.1), (3.0, -0.1)] {
        let (h, half) = (8.0, 2.0);
        let Some(plate) = frustum([40., 40., 20., 20.], [-far, -far, 0., 0.], h) else { println!("NOBODY neck"); continue };
        // each notch: |x| < 6, from y = half + lean to beyond, its back leaning by `near`
        let notch = |side: f64| {
            let b = posed_box("notch", [(-0.006, 0.006), (-0.1, 0.1), (0.0, 0.08)],
                &Pose::turn("back", [1., 0., 0.], -side * (std::f64::consts::FRAC_PI_2 - side * 0.0) + side * (near as f64).atan(), [0., side * half * 1e-3, h * 1e-3]), tol());
            b
        };
        let cut = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| quiet(|| topo::subtract(a, b, tol())).ok().and_then(|r| r.ok()).and_then(|r| r.body().map(|b| redo(&b.body)));
        let Some(b) = cut(&plate, &notch(1.)).and_then(|b| cut(&b, &notch(-1.))) else { println!("NOBODY neck {far} {near}"); continue };
        let f = on_plane(&b, [0., 0., h], [0., 0., 1.]);
        println!("neck far {far} near {near}: vol {:.2} faces {} mouth {}", volume(&b), b.faces().count(), f.len());
        for t in [1.0, 1.7, 1.85, 1.95, 1.99, 2.05, 2.2, 2.6] {
            audit(&format!("neck far {far} near {near}"), &b, &f, t, None, None);
        }
    }
}

pub fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    match std::env::args().nth(2).as_deref() { Some("needles") => return needles(), Some("necks") => return necks(), _ => {} }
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
                for (dn, up) in [(0.004, 0.2), (0.01, 0.2), (0.03, 0.25), (0.05, 0.4), (0.1, 0.5)] {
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
