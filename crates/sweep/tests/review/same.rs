//! What must answer as the base does: one solid's drafts, and every blend. Compiles on both trees and
//! prints one line a draw, to be compared.
use super::probe::*;
use test_utils::fuzz::Rng;
use topo::Body;

fn brief(e: &str) -> String {
    e.replace('\n', " ").chars().take(700).collect()
}

fn secs(var: &str, or: u64) -> u64 {
    std::env::var(var).ok().and_then(|s| s.parse().ok()).unwrap_or(or)
}

/// One solid with pockets, holes and voids, its walls drafted: what is refused, in what words.
#[test]
fn one_solid() {
    let n = secs("REVIEW_DRAWS", 400);
    for draw in 0..n {
        let mut rng = Rng::from_seed(9000 + draw);
        let mut own = block::<f64>();
        for _ in 0..rng.below(4) {
            let r = |rng: &mut Rng, lo: f64, hi: f64| { let a = rng.range(lo, hi); (a, a + rng.range(0.05, 0.9)) };
            let mut z = [(0.6, 3.0), (-1.0, 3.0), (0.7, 1.3)][rng.below(3)];
            if rng.below(3) == 0 { z.0 += rng.range(-0.2, 0.2); }
            let (x, y) = (r(&mut rng, 0.05, 3.1), r(&mut rng, 0.05, 2.1));
            let tool = if rng.below(3) == 0 {
                sweep::test_support::cylinder_of_arcs_at(3, rng.range(0.05, 0.3), geom_core::Point2::new(x.0 + 0.35, y.0 + 0.35), z.0, z.1 - z.0, tol())
            } else { boxed(x, y, z) };
            let (a, b) = (sweep::test_support::at_rest(&own, tol()), sweep::test_support::at_rest(&tool, tol()));
            if let Ok(o) = topo::subtract(&a, &b, tol()) && let Some(b) = o.body() { let b: &Body<f64> = &b.body; if b.solids().count() == 1 { own = b.clone(); } }
        }
        let op = beside::<f64>(&[own]).body;
        let walls: Vec<_> = { let b: &Body<f64> = &op; b.faces().map(|(f, _)| f).filter(|&f| topo::face_normal::face_plane(b, f).is_some_and(|p| p.normal.z.abs() < 1e-9)).filter(|_| rng.below(3) == 0).collect() };
        let (z0, by) = (rng.range(0.7, 1.3), rng.range(-0.7, 0.7));
        match draft::<f64>(&op, &walls, out(z0, by)) {
            Ok(o) => println!("draft {draw}: {:.12} records {}", volume(&o.body), records::<f64>(&o.body).len()),
            Err(e) => println!("draft {draw}: {} | {}", brief(&format!("{e:?}")), brief(&e.to_string())),
        }
    }
}

/// Fillets and chamfers beside other pieces.
#[test]
fn blends() {
    let n = secs("REVIEW_DRAWS", 250);
    for draw in 0..n {
        let mut rng = Rng::from_seed(77_000 + draw);
        // An L, whose concave edge a fillet fills.
        let ell = prism::<f64>(&[(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (1.0, 1.0), (1.0, 3.0), (0.0, 3.0)], (0.0, 2.0));
        let r = rng.range(0.1, 0.6);
        let mut parts = vec![ell];
        for _ in 0..1 + rng.below(2) {
            let s = rng.log_uniform(0.03, 0.8);
            let c = [1.0 + rng.range(-0.1, 0.8), 1.0 + rng.range(-0.1, 0.8), rng.range(-0.2, 2.2)];
            let ring: Vec<_> = (0..3 + rng.below(3)).map(|k| { let a = f64::from(u32::try_from(k).unwrap()) * 1.25 + 0.3; (s * a.cos(), s * a.sin()) }).collect();
            let h = rng.log_uniform(0.05, 2.0);
            let mut q = prism::<f64>(&ring, (-h / 2.0, h / 2.0));
            if rng.below(3) == 0 { q = less(q, boxed((-s * 0.2, s * 0.2), (-s * 0.2, s * 0.2), (-h, h))); }
            let axis = [rng.unit(), rng.unit(), rng.unit() + 0.1];
            let by = if rng.below(2) == 0 { 0.0 } else { rng.range(0.0, 2.0) };
            parts.push(turned(&q, axis, by, c));
        }
        let Ok(op) = try_beside(&parts) else { println!("blend {draw}: assembly refuses"); continue };
        let body: &Body<f64> = &op.body;
        let edge = body.edges().map(|(e, _)| e).find(|&e| {
            let c = body.stored_curve(e).unwrap();
            let (a, b) = c.params();
            [a, b].into_iter().all(|t| { let p = c.carrier().eval(t); (p.x - 1.0).abs() < 1e-9 && (p.y - 1.0).abs() < 1e-9 })
        }).unwrap();
        for fillet in [true, false] {
            let out = if fillet { sweep::blend::fillet_edges(&op.body, &[edge], r, tol()) } else { sweep::chamfer::chamfer_edges(&op.body, &[edge], r, tol()) };
            match out {
                Ok(o) => println!("blend {draw} {fillet}: over {:?} undecided {:?} unread {}", o.made.overlaps, o.made.undecided, o.made.unread.len()),
                Err(e) => println!("blend {draw} {fillet}: {}", brief(&format!("{e:?}"))),
            }
        }
    }
}

/// How long a draft takes, the pieces apart from it.
#[test]
fn costs() {
    let time = |what: &str, op: &Done<f64>| {
        let w = right(&**op);
        let mut all: Vec<_> = (0..15).map(|_| { let t = std::time::Instant::now(); draft::<f64>(op, &[w], out(0.0, 0.1)).unwrap(); t.elapsed() }).collect();
        all.sort();
        println!("{what}: least {:?} median {:?}", all[0], all[7]);
    };
    for n in [0, 1, 20, 60, 150] {
        let mut parts = vec![block::<f64>()];
        for i in 0..n {
            let (x, y) = (6.0 + 2.0 * f64::from(i % 10), 2.0 * f64::from(i / 10));
            parts.push(boxed((x, x + 1.0), (y, y + 1.0), (0.0, 1.0)));
        }
        time(&format!("{n} others"), &beside(&parts).body);
    }
    let mut plate = block::<f64>();
    for i in 0..6 { for j in 0..3 {
        let (x, y) = (0.4 + 0.55 * f64::from(i), 0.5 + 0.8 * f64::from(j));
        plate = less(plate, boxed((x, x + 0.2), (y, y + 0.2), (1.0, 3.0)));
    } }
    time("18 pockets, one solid", &beside(&[plate]).body);
}

/// A touch within one solid: a pocket and a void corner to corner, and a pocket's floor edge on a void's.
#[test]
fn touch_within_one_solid() {
    let voids = [
        ("corner to corner", ((2.0, 3.0), (2.0, 2.8), (0.5, 1.5))),
        ("an edge along an edge", ((2.0, 3.0), (1.0, 2.0), (0.5, 1.5))),
        ("a corner on the floor's edge", ((2.0, 3.0), (1.5, 2.8), (0.5, 1.5))),
    ];
    for (what, (x, y, z)) in voids {
        let at = |b: &Body<f64>| sweep::test_support::at_rest(b, tol());
        let first = topo::subtract(&at(&block()), &at(&boxed((1.0, 2.0), (1.0, 2.0), (1.5, 3.0))), tol()).unwrap();
        let first = &first.body().unwrap().body;
        let two = match topo::subtract(first, &at(&boxed(x, y, z)), tol()) {
            Ok(two) => two,
            Err(e) => { println!("touch {what}: the cut refuses {}", brief(&format!("{e:?}"))); continue }
        };
        let two = &two.body().unwrap().body;
        println!("touch {what}: solids {} records {:?}", two.solids().count(), records::<f64>(two));
        for (n, a) in [([-1.0, 0.0, 0.0], [2.0, 0.0, 0.0]), ([1.0, 0.0, 0.0], [4.0, 0.0, 0.0])] {
            for z0 in [1.75, 1.0] {
                let Some(&w) = facing(&**two, n, a).first() else { println!("touch {what}: no wall"); continue };
                match draft::<f64>(two, &[w], out(z0, 0.1)) {
                    Ok(o) => println!("touch {what} {n:?} {z0}: drafts, records {}", records::<f64>(&o.body).len()),
                    Err(e) => println!("touch {what} {n:?} {z0}: {} | {}", brief(&format!("{e:?}")), brief(&e.to_string())),
                }
            }
        }
    }
}
