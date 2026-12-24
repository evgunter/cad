// Review probes, included at the end of `path_rows.rs`.
use crate::cell_region::{CellRegion, station_region, witness};
use crate::contain::FaceContainment;

fn rng_of(seed: u64) -> impl FnMut() -> f64 {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    }
}
fn env(k: &str, d: u64) -> u64 {
    std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d)
}
fn knots1(n: usize) -> Vec<f64> {
    let mut k = vec![0.0, 0.0];
    k.extend((1..n - 1).map(|i| i as f64 / (n - 1) as f64));
    k.extend([1.0, 1.0]);
    k
}
/// Degree 1 both ways, `net[i][j]`, `i` along `u`.
fn poly_net(net: &[Vec<Point3<f64>>]) -> NurbsSurface<f64> {
    let (n, m) = (net.len(), net[0].len());
    NurbsSurface::new(
        KnotVector::clamped(knots1(n), 1).unwrap(),
        KnotVector::clamped(knots1(m), 1).unwrap(),
        net.concat(),
        vec![1.0; n * m],
    )
    .unwrap()
}
type P2 = (f64, f64);
/// A closed polygon with a corner put wherever a side crosses a knot.
fn at_knots(poly: &[P2], n: usize, m: usize, closed: bool) -> Vec<P2> {
    let mut out = vec![];
    let last = if closed { poly.len() } else { poly.len() - 1 };
    for k in 0..last {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        out.push(a);
        let mut cuts: Vec<P2> = vec![];
        for i in 1..n - 1 {
            let x = i as f64 / (n - 1) as f64;
            if (a.0 < x) != (b.0 < x) && a.0 != x && b.0 != x { cuts.push((x, a.1)); }
        }
        for j in 1..m - 1 {
            let x = j as f64 / (m - 1) as f64;
            if (a.1 < x) != (b.1 < x) && a.1 != x && b.1 != x { cuts.push((a.0, x)); }
        }
        let d = |p: &P2| (p.0 - a.0).abs() + (p.1 - a.1).abs();
        cuts.sort_by(|p, q| d(p).total_cmp(&d(q)));
        out.extend(cuts);
    }
    if !closed { out.push(poly[poly.len() - 1]); }
    out
}
fn in_poly(poly: &[P2], p: P2) -> bool {
    let mut c = false;
    for k in 0..poly.len() {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) { c = !c; }
    }
    c
}
/// Whether the segment meets an axis-parallel side.
fn meets(poly: &[P2], p: P2, q: P2) -> bool {
    (0..poly.len()).any(|k| {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        let (s, t, u, v, swap) = if a.0 == b.0 { (p, q, a, b, false) } else {
            ((p.1, p.0), (q.1, q.0), (a.1, a.0), (b.1, b.0), true) };
        let _ = swap;
        let x = u.0;
        if (s.0 - x) * (t.0 - x) > 0.0 { return false; }
        if s.0 == t.0 { return s.0 == x && s.1.max(t.1) >= u.1.min(v.1) && s.1.min(t.1) <= u.1.max(v.1); }
        let y = s.1 + (t.1 - s.1) * (x - s.0) / (t.0 - s.0);
        y >= u.1.min(v.1) && y <= u.1.max(v.1)
    })
}
struct Case { name: String, chart: NurbsSurface<f64>, outer: Vec<P2>, ring: Option<Vec<P2>>, point_turn: bool, closed_u: bool }

fn cases(seed: u64) -> Vec<Case> {
    let mut r = rng_of(seed);
    let mut out = vec![];
    let l_shape = |r: &mut dyn FnMut() -> f64| {
        let (a, b, c) = (0.05 + 0.1 * r(), 0.4 + 0.2 * r(), 0.8 + 0.15 * r());
        let (d, e, f) = (0.05 + 0.1 * r(), 0.4 + 0.2 * r(), 0.8 + 0.15 * r());
        vec![(a, d), (c, d), (c, e), (b, e), (b, f), (a, f)]
    };
    let mut push = |name: String, net: Vec<Vec<Point3<f64>>>, outer: Vec<P2>, ring: Option<Vec<P2>>, pt: bool, cu: bool| {
        let (n, m) = (net.len(), net[0].len());
        let outer = at_knots(&outer, n, m, !pt);
        let ring = ring.map(|x| at_knots(&x, n, m, true));
        out.push(Case { name, chart: poly_net(&net), outer, ring, point_turn: pt, closed_u: cu });
    };
    // Ruled, crossing itself: the profile comes round and crosses.
    let prof = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.4, 1.0), (0.4 + 0.2 * r(), -0.7)];
    let ruled_net = |p: &[(f64, f64)], slant: f64| -> Vec<Vec<Point3<f64>>> {
        [0.0, 1.0].iter().map(|&x| p.iter().map(|&(y, z)| Point3::new(x + slant * y, y, z)).collect()).collect()
    };
    let o = l_shape(&mut r);
    push("crossing".into(), ruled_net(&prof, 0.0), o, None, false, false);
    // Folded flat back on itself.
    let fold = [(0.0, 0.0), (1.0, 0.0), (0.1, 0.0), (0.9, 0.0)];
    let o = l_shape(&mut r);
    push("folded".into(), ruled_net(&fold, 0.0), o, None, false, false);
    let slant = 5.0 + 30.0 * r();
    let o = l_shape(&mut r);
    push("slanted".into(), ruled_net(&[(0.0, 0.0), (1.0, 0.2)], slant), o, None, false, false);
    // A thin hole.
    let (hu, hv, w) = (0.3 + 0.3 * r(), 0.3 + 0.3 * r(), 10f64.powf(-6.0 + 5.0 * r()));
    let hole = |u: f64, v: f64, w: f64, l: f64| vec![(u, v), (u, v + l), (u + w, v + l), (u + w, v)];
    push("hole".into(), ruled_net(&[(0.0, 0.0), (1.0, 0.3)], 0.2), rect((0.1, 0.9), (0.1, 0.9)), Some(hole(hu, hv, w, 0.2)), false, false);
    // A side that is a point: u low, u high, v low, v high, with a hole near it.
    let ray = |a: f64, s: f64| Vec3::new(a.cos(), a.sin(), s);
    let rays = [ray(0.0, 0.1 * r()), ray(0.7, 0.3 * r()), ray(1.4 + 0.3 * r(), 0.0)];
    let c = Point3::new(0.1, 0.2, -0.1);
    let w = 10f64.powf(-5.0 + 4.0 * r());
    let near = 10f64.powf(-5.0 + 4.5 * r());
    for side in 0..4 {
        let two: Vec<Vec<Point3<f64>>> = vec![vec![c; 3], rays.iter().map(|&d| c + d).collect()];
        let (mut net, mut turn) = (two, vec![(0.0, 0.0), (0.9, 0.0), (0.9, 1.0), (0.0, 1.0)]);
        let mut ring = if r() < 0.5 { { let x = near * w.min(0.3); Some(vec![(near + x, 0.5), (near, 0.5), (near, 0.7), (near + x, 0.7)]) } } else { None };
        if side & 1 == 1 {
            net.reverse();
            turn = turn.into_iter().map(|(u, v)| (1.0 - u, v)).rev().collect();
            ring = ring.map(|x| x.into_iter().map(|(u, v)| (1.0 - u, v)).rev().collect::<Vec<_>>()).map(|mut x| { x.rotate_right(1); x });
        }
        if side >= 2 {
            let (n, m) = (net.len(), net[0].len());
            net = (0..m).map(|j| (0..n).map(|i| net[i][j]).collect()).collect();
            turn = turn.into_iter().map(|(u, v)| (v, u)).rev().collect();
            ring = ring.map(|x| x.into_iter().map(|(u, v)| (v, u)).rev().collect::<Vec<_>>()).map(|mut x| { x.rotate_right(1); x });
        }
        push(format!("point-side{side}"), net, turn, ring, true, false);
    }
    // Closed in u, the face over the seam (a crease of the tube).
    let v = (0.1 + 0.2 * r(), 0.6 + 0.3 * r());
    let (a, b) = (0.99 - 0.1 * r(), 1.01 + 0.1 * r());
    out.push(Case { name: "seam".into(), chart: square_tube(), outer: vec![(a, v.0), (1.0, v.0), (b, v.0), (b, v.1), (1.0, v.1), (a, v.1)], ring: None, point_turn: false, closed_u: true });
    out
}
fn built(c: &Case) -> Option<(crate::Body<f64>, crate::FaceKey)> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if c.point_turn { crate::spline_region::rows::turned_sheet(&c.chart, &c.outer, c.ring.as_deref()) }
        else { crate::spline_region::rows::ringed_sheet(&c.chart, &c.outer, c.ring.as_deref()) }
    })).ok()
}

#[test]
#[ignore = "review probe"]
fn review_stations_and_paths() {
    let (from, count, per) = (env("SEED", 1), env("SEEDS", 20), env("PER", 200));
    let mut tab: std::collections::BTreeMap<String, [u64; 16]> = Default::default();
    let (mut bad, mut spots) = (0, 0);
    for seed in from..from + count {
        for c in cases(seed) {
            let row = tab.entry(c.name.clone()).or_default();
            let Some((body, face)) = built(&c) else { row[15] += 1; continue };
            let stored = body.face(face).unwrap().surface().unwrap();
            let lifted = stored.fixture_at(geom_core::lift::Certified);
            let cert = lift_boundary(&body, face, band());
            let banded: Vec<BoundaryStop> = cert.iter().map(|s| match s {
                BoundaryStop::Vertex(p, _) => BoundaryStop::Vertex(*p, StopError::Band),
                BoundaryStop::Arc(e, _) => BoundaryStop::Arc(e.clone(), StopError::Band),
                BoundaryStop::Unreadable => BoundaryStop::Unreadable,
            }).collect();
            let truth = |p: P2| (in_poly(&c.outer, p) || c.closed_u && in_poly(&c.outer, (p.0 + 1.0, p.1))) && !c.ring.as_ref().is_some_and(|r| in_poly(r, p));
            let crosses = |p: P2, q: P2| {
                // the outer turn's closing side lies on the side that is a point
                meets(&c.outer, p, q) || c.closed_u && meets(&c.outer, (p.0 + 1.0, p.1), (q.0 + 1.0, q.1)) || c.ring.as_ref().is_some_and(|r| meets(r, p, q))
            };
            let mut r = rng_of(seed ^ 0xABCD);
            for _ in 0..per {
                // a place beside a corner or a side, or anywhere
                let all: Vec<P2> = c.outer.iter().chain(c.ring.iter().flatten()).copied().collect();
                let pick = all[(r() * all.len() as f64) as usize % all.len()];
                let next = all[(r() * all.len() as f64) as usize % all.len()];
                let f = if r() < 0.5 { 0.0 } else { r() };
                let base = if r() < 0.3 { (r(), r()) } else { (pick.0 % 1.0 + f * (next.0 - pick.0), pick.1) };
                let mut j = |r: &mut dyn FnMut() -> f64| 10f64.powf(-10.0 + 9.5 * r()) * if r() < 0.5 { 1.0 } else { -1.0 };
                let p = ((base.0 + j(&mut r)).clamp(0.0, 1.0), (base.1 + j(&mut r)).clamp(0.0, 1.0));
                let t = truth(p);
                for (k, stops) in [(0, &cert), (3, &banded)] {
                    let got = witness(&body, face, (stored, stops), p, band());
                    let wrong = match got { CellRegion::Inside => { row[k] += 1; !t } CellRegion::Outside => { row[k + 1] += 1; t } CellRegion::Undecided => { row[k + 2] += 1; false } };
                    if wrong { bad += 1; println!("WRONG STATION {} seed {seed} {p:?} {got:?} banded {}", c.name, k == 3); }
                    if k == 3 && env("OLD", 0) == 1 {
                        let old = station_region(&body, face, p, band());
                        let old = match old { Some(FaceContainment::In) => 1, Some(FaceContainment::Out) => 2, _ => 0 };
                        let new = match got { CellRegion::Inside => 1, CellRegion::Outside => 2, _ => 0 };
                        if old != 0 && new == 0 { row[6] += 1; if row[6] < 3 { println!("old {old}, new undecided: {} seed {seed} {p:?}", c.name); } }
                        if old == 0 && new != 0 { row[7] += 1; }
                        if old != 0 && new != 0 && old != new { row[8] += 1; }
                    }
                }
                let q = ((p.0 + j(&mut r)).clamp(0.0, 1.0), (p.1 + j(&mut r)).clamp(0.0, 1.0));
                let ok = t && truth(q) && !crosses(p, q);
                let path = FacePath::between(&lifted, [p, q]);
                for stops in [&cert, &banded] {
                    if path_on_face(&body, face, (stored, &lifted, stops), &FacePath::at(&lifted, p), band()) {
                        spots += 1;
                        if !t { bad += 1; println!("WRONG SPOT {} seed {seed} {p:?}", c.name); }
                    }
                }
                for (k, stops) in [(9, &cert), (12, &banded)] {
                    let got = path_on_face(&body, face, (stored, &lifted, stops), &path, band());
                    match (got, ok) { (true, true) => row[k] += 1, (false, true) => row[k + 1] += 1, (true, false) => {
                        bad += 1; println!("WRONG PATH {} seed {seed} {p:?} {q:?} banded {} ring {:?}", c.name, k == 12, c.ring); } _ => row[k + 2] += 1 }
                }
            }
        }
    }
    println!("case: cert in/out/und | band in/out/und | old-dec new-und, old-und new-dec, differ | cert path yes/lost/no | band path yes/lost/no | unbuilt");
    for (k, v) in &tab { println!("{k:12} {:?} {:?} {:?} {:?} {:?} {}", &v[0..3], &v[3..6], &v[6..9], &v[9..12], &v[12..15], v[15]); }
    println!("one-place paths held: {spots}");
    assert_eq!(bad, 0);
}

fn seg_off(p: Point3<f64>, a: Point3<f64>, b: Point3<f64>) -> f64 {
    let d = b - a;
    let f = ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
    (p - (a + d * if f.is_finite() { f } else { 0.0 })).norm()
}
fn tri_off(p: Point3<f64>, a: Point3<f64>, b: Point3<f64>, c: Point3<f64>) -> f64 {
    let n = (b - a).cross(c - a);
    let edge = seg_off(p, a, b).min(seg_off(p, b, c)).min(seg_off(p, c, a));
    if n.norm() == 0.0 { return edge; }
    let n = n.normalize();
    let side = |x: Point3<f64>, y: Point3<f64>| (y - x).cross(p - x).dot(n) >= 0.0;
    if side(a, b) && side(b, c) && side(c, a) { (p - a).dot(n).abs().min(edge) } else { edge }
}

/// Heads from a corner on a side that is a point, or nearly.
#[test]
#[ignore = "review probe"]
fn review_heads_at_a_point_side() {
    let (from, count) = (env("SEED", 1), env("SEEDS", 20));
    let short = std::env::var("SHORT").ok().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
    let both = env("BOTH", 0) == 1;
    let scale = std::env::var("SCALE").ok().and_then(|x| x.parse::<f64>().ok()).unwrap_or(1.0);
    let level = head_level(band());
    println!("level {level:e} top {:e}", band().escalate());
    let mut tab: std::collections::BTreeMap<String, [u64; 6]> = Default::default();
    let mut slowest = 0.0f64;
    let mut unsafe_heads = 0;
    for seed in from..from + count {
        let mut r = rng_of(seed);
        let n = 2 + (r() * 3.0) as usize;
        let c = Point3::new(0.1, 0.2, -0.1);
        let mut az = r();
        let rays: Vec<Vec3<f64>> = (0..n).map(|_| { az += 0.2 + 1.0 * r(); Vec3::new(az.cos(), az.sin(), 1.2 * r() - 0.6) * (0.5 + r()) * scale }).collect();
        let tip = c + rays.iter().fold(Vec3::zero(), |a, &b| a + b) * (2.0 / n as f64);
        for side in 0..4 {
            let mut net: Vec<Vec<Point3<f64>>> = vec![rays.iter().map(|&d| c + d * (short / scale)).collect(), rays.iter().map(|&d| c + d).collect()];
            let mut rows = vec![0.0, 0.9];
            if both { net.push(vec![tip; n]); rows = vec![0.0, 1.0]; }
            let nu = net.len();
            let top = rows[1];
            let mut turn = if both { vec![(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0), (0.0, 1.0)] } else { vec![(0.0, 0.0), (top, 0.0), (top, 1.0), (0.0, 1.0)] };
            // the trimmed face in space
            let at = |i: usize, j: usize| if i == 1 && !both { net[0][j] + (net[1][j] - net[0][j]) * 0.9 } else { net[i][j] };
            let mut tris = vec![];
            for i in 0..nu - 1 { for j in 0..n - 1 {
                let (a, b, cc, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                tris.push((a, b, cc)); tris.push((a, cc, d));
            } }
            if side & 1 == 1 { net.reverse(); turn = turn.into_iter().map(|(u, v)| (1.0 - u, v)).rev().collect(); }
            let (mut nn, mut mm) = (nu, n);
            if side >= 2 {
                net = (0..n).map(|j| (0..nu).map(|i| net[i][j]).collect()).collect();
                turn = turn.into_iter().map(|(u, v)| (v, u)).rev().collect();
                (nn, mm) = (n, nu);
            }
            let chart = poly_net(&net);
            let c0 = Case { name: String::new(), chart, outer: at_knots(&turn, nn, mm, short > 0.0), ring: None, point_turn: short == 0.0 && !both, closed_u: false };
            let body = if both { std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                // both ends are points: leave the far one's side out of the turn
                let t: Vec<P2> = turn.clone();
                crate::spline_region::rows::lens_sheet(&c0.chart, &at_knots(&t, nn, mm, false))
            })).ok() } else { built(&c0) };
            let name = format!("side{side}");
            let row = tab.entry(name.clone()).or_default();
            let Some((body, face)) = body else { row[5] += 1; continue };
            for corner in 0..if short > 0.0 { 2 } else { 1 } {
                let o = if short > 0.0 { c + rays[corner * (n - 1)] * (short / scale) } else { c };
                for k in 0..12 {
                    // a direction: on a ray, inside a triangle, on a side; tilted off
                    let j = (r() * (n - 1) as f64) as usize;
                    let f = match k % 4 { 0 => 0.0, 1 => 1.0, _ => r() };
                    let j = match k { 4 => 0, 5 => n - 2, _ => j };
                    let on = rays[j] * (1.0 - f) + rays[j + 1] * f;
                    let off = Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5).normalize();
                    let sine = 10f64.powf(-6.0 + 6.0 * r());
                    let d = if k == 11 { off } else { (on.normalize() + off * sine).normalize() };
                    let e = o + d * (0.1 * scale);
                    let (line, (_, length)) = exact_segment([o.x, o.y, o.z], [e.x, e.y, e.z]);
                    let len = super::place_mid(length);
                    let t0 = std::time::Instant::now();
                    let Ok(head) = crate::clearance::head_on(&body, face, &line, (0.0, len), band()) else { row[4] += 1; continue };
                    let took = t0.elapsed().as_secs_f64();
                    slowest = slowest.max(took);
                    let dist = |s: f64| tris.iter().map(|&(a, b, cc)| tri_off(o + d * s, a, b, cc)).fold(f64::INFINITY, f64::min);
                    let worst = (0..=400).map(|i| dist(head.reached * f64::from(i) / 400.0)).fold(0.0, f64::max);
                    if worst > level * (1.0 + 1e-6) { unsafe_heads += 1; println!("UNSAFE {name} seed {seed} k {k}: {worst:e} {head:?}"); }
                    let end = dist(head.reached);
                    let idx = if head.stop.is_none() { 0 } else if end >= 0.999 * head_least(band()) { 1 } else if end >= band().escalate() { 2 } else { 3 };
                    row[idx] += 1;
                    if idx >= 2 || took > 5.0 { println!("{} {name} seed {seed} n {n} k {k} corner {corner} sine {sine:e} f {f}: end {end:e} {head:?} {took:.2}s", if idx == 3 { "EARLY" } else { "note" }); }
                }
            }
        }
    }
    println!("whole / leave / past-short / early-in-band / - / unbuilt; slowest {slowest:.2}s");
    for (k, v) in &tab { println!("{k} {v:?}"); }
    assert_eq!(unsafe_heads, 0);
}

/// Heads from a point side of a smooth, curved fan: the truth by search.
#[test]
#[ignore = "review probe"]
fn review_heads_at_a_smooth_tip() {
    let (from, count) = (env("SEED", 1), env("SEEDS", 6));
    let scale = std::env::var("SCALE").ok().and_then(|x| x.parse::<f64>().ok()).unwrap_or(1.0);
    let level = head_level(band());
    let (mut tab, mut unbuilt, mut unread, mut high, mut slowest) = ([0u64; 4], 0, 0, 0, 0.0f64);
    for seed in from..from + count {
        let mut r = rng_of(seed);
        let cells = 1 + (r() * 3.0) as usize;
        let n = cells + 2;
        let o = Point3::new(0.1, 0.2, -0.1);
        let mut kv = vec![0.0; 3];
        kv.extend((1..cells).map(|i| i as f64 / cells as f64));
        kv.extend([1.0; 3]);
        let far = |f: f64| Vec3::new(1.0 - 1.4 * f, 0.2 + 0.8 * f, 0.1) * scale;
        let grev = |j: usize| (kv[j + 1] + kv[j + 2]) / 2.0;
        let mut rows = vec![o; n];
        for j in 0..n {
            let b = if j == 0 || j == n - 1 { Vec3::zero() } else { Vec3::new(0.3 * (r() - 0.5), 0.3 * (r() - 0.5), 0.8 * (r() - 0.5)) * scale };
            rows.push(o + far(grev(j)) * 0.5 + b);
        }
        rows.extend((0..n).map(|j| o + far(grev(j))));
        let chart = NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            KnotVector::clamped(kv.clone(), 2).unwrap(), rows, vec![1.0; 3 * n]).unwrap();
        let c = Case { name: String::new(), chart: chart.clone(), outer: vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], ring: None, point_turn: true, closed_u: false };
        let Some((body, face)) = built(&c) else { unbuilt += 1; continue };
        // the nearest over a ray, then over the rays
        let over = |p: Point3<f64>, v: f64| {
            let d = chart.ders(0.0, v).du;
            let mut u = ((p - o).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            for _ in 0..12 {
                let j = chart.ders(u, v);
                u = (u - (chart.eval(u, v) - p).dot(j.du) / j.du.dot(j.du)).clamp(0.0, 1.0);
            }
            (chart.eval(u, v) - p).norm().min((p - o).norm())
        };
        let dist = |p: Point3<f64>| {
            let g: Vec<f64> = (0..=300).map(|k| over(p, f64::from(k) / 300.0)).collect();
            let mut best = f64::INFINITY;
            for k in 0..=300usize {
                let low = |i: usize| g.get(i).copied().unwrap_or(f64::INFINITY);
                if g[k] <= low(k + 1) && (k == 0 || g[k] <= g[k - 1]) {
                    let (mut a, mut b) = ((k as f64 - 1.0).max(0.0) / 300.0, (k as f64 + 1.0).min(300.0) / 300.0);
                    for _ in 0..60 {
                        let (x, y) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
                        if over(p, x) < over(p, y) { b = y } else { a = x }
                    }
                    best = best.min(g[k]).min(over(p, 0.5 * (a + b)));
                }
            }
            best
        };
        for k in 0..16 {
            let v = match k % 8 { 0 => 0.0, 1 => 1.0, 2 => 1.0 / cells as f64, _ => r() };
            let off = Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5).normalize();
            let sine = 10f64.powf(-5.0 + 5.0 * r());
            let d = (chart.ders(0.0, v).du.normalize() + off * sine).normalize();
            let e = o + d * (0.1 * scale);
            let (line, (_, length)) = exact_segment([o.x, o.y, o.z], [e.x, e.y, e.z]);
            let t0 = std::time::Instant::now();
            let Ok(head) = crate::clearance::head_on(&body, face, &line, (0.0, super::place_mid(length)), band()) else { unread += 1; continue };
            let took = t0.elapsed().as_secs_f64();
            slowest = slowest.max(took);
            let worst = (1..=20).map(|i| dist(o + d * (head.reached * f64::from(i) / 20.0))).fold(0.0, f64::max);
            if worst > level * 1.001 { high += 1; println!("UNSAFE smooth seed {seed} k {k}: {worst:e} {head:?}"); }
            let end = dist(o + d * head.reached);
            let idx = if head.stop.is_none() { 0 } else if end >= 0.999 * head_least(band()) { 1 } else if end >= band().escalate() { 2 } else { 3 };
            tab[idx] += 1;
            if idx >= 2 { println!("{} smooth seed {seed} cells {cells} k {k} v {v} sine {sine:e}: end {end:e} {head:?} {took:.2}s", if idx == 3 { "EARLY" } else { "note" }); }
        }
    }
    println!("smooth: whole/leave/past-short/early {tab:?} unbuilt {unbuilt} unread {unread} slowest {slowest:.2}s");
    assert_eq!(high, 0);
}
