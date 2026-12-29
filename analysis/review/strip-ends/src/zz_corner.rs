//! Review: a hole beside a boss's corner whose foot and upright edges are blended together (PR 12249).
use super::band_bolt_holes::*;
use super::band_round_turn::{edges_where, tol, volume, VERBS, Outline};
use topo::{validate_geometric, validate_pseudomanifold, ContactRecords};
pub fn corner() {
    let get = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    for (pi, frame) in poses().into_iter().enumerate() { for boss in [true, false] { for uprights in 0..=4usize {
        for (nm, at) in [("none", None), ("by the corner", Some(round(2.1, -0.1, 0.03))), ("by it, further", Some(round(2.17, -0.17, 0.03))), ("past the arc", Some(round(2.3, -0.3, 0.05))), ("in line", Some(round(3.0, -0.1, 0.1))), ("in a strip", Some(round(1.0, -0.2, 0.05)))] {
            let feats: Vec<(Outline, Feature)> = at.into_iter().map(|o| (o, Feature::Hole)).collect();
            let (body, rim) = scene((&post(), boss), &feats, frame);
            let (foot, u, v) = frame; let n = u.cross(v); let c = [(2., 0.), (0., 0.), (2., 2.), (0., 2.)];
            let ups: Vec<_> = c[..uprights].iter().flat_map(|&(x, y)| edges_where(&body, |p| { let d = p - foot; (d.dot(u) - x).abs() < 1e-7 && (d.dot(v) - y).abs() < 1e-7 })).collect();
            let all: Vec<_> = rim.iter().chain(&ups).copied().collect();
            for verb in VERBS { for size in [0.15, 0.4] {
                let r = verb.apply::<f64>(&body, &all, size);
                let w = match r { Err(e) => format!("refuses {}", { let s = format!("{e:?}"); s.split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string() }), Ok(o) => format!("BUILT moved {:.6} geo {:?} pm {}", volume::<f64>(&o.body).0 - volume::<f64>(&body).0, validate_geometric(&o.body, tol()).map_err(|e| format!("{e:?}").chars().take(160).collect::<String>()), validate_pseudomanifold(&o.body, &ContactRecords::default(), tol()).is_ok()) };
                println!("pose {pi} boss {boss} uprights {uprights}/{} hole {nm:15} {verb:?} {size}: {w}", ups.len());
            } }
        } } } }
}
/// A wide hole whose rim comes `d` sizes off the post's corner, along the diagonal, in the corner that the upright's blend rounds; its two arcs' vertices turned by `by` degrees.
pub fn wide() {
    let mut t = std::collections::BTreeMap::<String, usize>::new();
    for (pi, frame) in poses().into_iter().enumerate() { for boss in [true, false] { for uprights in [1usize] { for big in [0.5, 1.5] { for size in [0.05, 0.2] {
        // the fillet's corner reaches 0.586 sizes off the old one, the chamfer's 0.293
        for d in [0.05, 0.2, 0.28, 0.3, 0.5, 0.57, 0.6, 0.9] { for by in [0., 11.25, 22.5, 45., 78.75, 84.375] {
            let q = (d * size + big) / 2f64.sqrt(); let (cx, cy) = (2. + q, -q); let (s, c) = (by as f64).to_radians().sin_cos();
            let hole = vec![(cx - big * c, cy - big * s, 1.), (cx + big * c, cy + big * s, 1.)]; 
            if hole.iter().any(|h| false) { continue }
            let made = std::panic::catch_unwind(|| scene((&post(), boss), &[(hole.clone(), Feature::Hole)], frame)); let Ok((body, rim)) = made else { *t.entry("fixture".into()).or_default() += 1; continue };
            let (foot, u, v) = frame; let ups: Vec<_> = [(2., 0.), (0., 0.), (2., 2.), (0., 2.)][..uprights].iter().flat_map(|&(x, y)| edges_where(&body, |p| { let d = p - foot; (d.dot(u) - x).abs() < 1e-7 && (d.dot(v) - y).abs() < 1e-7 })).collect(); let all: Vec<_> = rim.iter().chain(&ups).copied().collect();
            for verb in VERBS { let r = [0u8, 8].map(|z| { sweep::blend::ZZ.store(z, core::sync::atomic::Ordering::Relaxed); verb.apply::<f64>(&body, &all, size) }); let main = if r[1].is_ok() { "built" } else { "refused" }; let arc = if matches!(verb, super::band_round_turn::Verb::Chamfer) { 0.2928 } else { 0.5857 }; let inside = if d < arc { "IN THE CORNER" } else { "clear" };
                let k = match &r[0] { Err(e) => format!("{inside} {verb:?} main {main} here {}", format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap()), Ok(o) => { let ok = validate_geometric(&o.body, tol()).is_ok(); let pm = validate_pseudomanifold(&o.body, &ContactRecords::default(), tol()).is_ok(); let vol = volume::<f64>(&o.body).0 - volume::<f64>(&body).0; if inside != "clear" { println!("BUILT pose {pi} boss {boss} uprights {uprights} R {big} size {size} d {d} by {by} {verb:?} main {main} geo {ok} pm {pm} moved {vol:.6}"); } format!("{inside} {verb:?} main {main} here BUILT geo {ok} pm {pm}") } }; *t.entry(k).or_default() += 1; }
        } } } } } } }
    for (k, v) in t { println!("{v:6} {k}") }
}
/// The blend's outline on the face near the post's corner, with no hole.
pub fn outline() {
    let frame = poses()[0]; let (body, rim) = scene((&post(), true), &[], frame);
    let ups = edges_where(&body, |p| (p.x - 2.).abs() < 1e-7 && p.y.abs() < 1e-7); let all: Vec<_> = rim.iter().chain(&ups).copied().collect();
    for verb in VERBS { let o = verb.apply::<f64>(&body, &all, 0.1).unwrap(); println!("{verb:?} 0.1");
        for (k, e) in o.body.edges() { if let Some((a, b)) = o.body.edge_vertices(k) { let p = |v| super::band_round_turn::point(&o.body, v); let (p, q) = (p(a), p(b)); if (p.z - 1.).abs() < 1e-9 && (q.z - 1.).abs() < 1e-9 && p.x > 1.5 && q.x > 1.5 && p.y < 0.6 && q.y < 0.6 { println!("  on the face: {:?} -> {:?}", p, q) } } } }
}
/// Round holes at exact gaps `g` from what the post's foot takes: past a mitre's tip, square off a strip, and beside its corner past the tip's line.
pub fn hair() {
    let mut t = std::collections::BTreeMap::<String, usize>::new();
    for frame in poses() { for boss in [true, false] { for size in [0.1f64, 0.4] { for r in [0.03f64, 0.3, 1.2] { for ways in 0..5 { for g in [1e-7f64, 1e-6, 1e-5, -1e-7, -1e-6, -1e-5, -1e-4] {
        // the foot's outline is the square from -s to 2+s; the hole's centre stands (r+g) from it
        let a = [0f64, 15., 45., 80., 90.][ways].to_radians(); let at = if ways == 4 { (1.3, -size - r - g) } else { (2. + size + (r + g) * a.cos(), -size - (r + g) * a.sin()) };
        let turn = [0f64, 0.7][(r * 100.) as usize % 2]; let hole = vec![(at.0 - r * turn.cos(), at.1 - r * turn.sin(), 1.), (at.0 + r * turn.cos(), at.1 + r * turn.sin(), 1.)];
        let made = std::panic::catch_unwind(|| scene((&post(), boss), &[(hole.clone(), Feature::Hole)], frame)); let Ok((body, rim)) = made else { *t.entry("fixture".into()).or_default() += 1; continue };
        for verb in VERBS { sweep::blend::ZZ.store(0, core::sync::atomic::Ordering::Relaxed); let k = match verb.apply::<f64>(&body, &rim, size) { Err(e) => format!("refuses {}", format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap()), Ok(o) => { if g < 0. { println!("BUILT OVER size {size} r {r} way {ways} g {g:e} {verb:?} geo {}", validate_geometric(&o.body, tol()).is_ok()); } format!("BUILT geo {}", validate_geometric(&o.body, tol()).is_ok()) } }; *t.entry(format!("gap {g:9.0e} {k}")).or_default() += 1; }
    } } } } } }
    for (k, v) in t { println!("{v:6} {k}") }
}
