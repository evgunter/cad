//! Named scenes.
use super::probe::*;
use geom_core::Interval;
use topo::Body;

fn show<T: Lane>(what: &str, parts: &[Body<T>], pick: impl Fn(&Body<T>) -> Vec<topo::FaceKey>, d: topo::Draft<T>) {
    let op = match try_beside(parts) {
        Ok(op) => op,
        Err(e) => return println!("{what}: the assembly refuses {}", &e[..e.len().min(200)]),
    };
    let walls = pick(&op.body);
    match draft(&op.body, &walls, d) {
        Ok(o) => {
            // The same drafted piece, assembled afterwards.
            let body: &Body<T> = &o.body;
            println!(
                "{what}: pairs {:?} unread {} records {} -> {} rows {} (solids {}, ⊔ findings {})",
                pairs(&o), o.made.unread.len(), records::<T>(&op.body).len(), records::<T>(&o.body).len(),
                o.made.rows.len(), body.solids().count(), op.findings.len()
            );
            against(parts, &pick, d, &o);
        }
        Err(e) => {
            let e = format!("{e:?}");
            println!("{what}: REFUSES {}", &e[..e.len().min(300)]);
        }
    }
}

/// The pieces drafted alone and assembled afterwards, against the draft of the assembly.
fn against<T: Lane>(parts: &[Body<T>], pick: &impl Fn(&Body<T>) -> Vec<topo::FaceKey>, d: topo::Draft<T>, o: &topo::Drafted<T>) {
    let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let alone = beside(&[parts[0].clone()]).body;
        let walls = pick(&alone);
        let mine = draft(&alone, &walls, d).map_err(|e| format!("{e:?}"))?;
        let mine: &Body<T> = &mine.body;
        let mut later = vec![mine.clone()];
        later.extend(parts[1..].iter().cloned());
        let apart = try_beside(&later)?;
        let (a, b) = (records::<T>(&o.body), records::<T>(&apart.body));
        let kinds: Vec<String> = apart.findings.iter().map(|f| format!("{f:?}").chars().take(60).collect()).collect();
        let bad = if a == b { "" } else { "  <<<< records differ" };
        println!("      drafted alone, then ⊔: records {}{bad}; findings {kinds:?}", b.len());
        if a != b { println!("      only here {:?}\n      only ⊔ {:?}", a.iter().filter(|x| !b.contains(x)).collect::<Vec<_>>(), b.iter().filter(|x| !a.contains(x)).collect::<Vec<_>>()); }
        for u in &o.made.unread { println!("      unread {}", format!("{u:?}").chars().take(170).collect::<String>()); }
        Ok::<(), String>(())
    }));
    match ok {
        Ok(Ok(())) => {}
        Ok(Err(e)) => println!("      alone: {}", e.chars().take(200).collect::<String>()),
        Err(_) => println!("      (picks are not all of the first piece)"),
    }
}

fn both(what: &str, mk: (Vec<Body<f64>>, Vec<Body<Interval>>), ns: &[([f64; 3], [f64; 3])], z0: f64, slope: f64) {
    fn pick<T: Lane>(b: &Body<T>, ns: &[([f64; 3], [f64; 3])]) -> Vec<topo::FaceKey> {
        ns.iter().map(|&(n, at)| facing(b, n, at)[0]).collect()
    }
    show(what, &mk.0, |b| pick(b, ns), out(z0, slope));
    show(&format!("{what} [I]"), &mk.1, |b| pick(b, ns), out(z0, slope));
}
macro_rules! parts { ($($e:expr),* $(,)?) => { (vec![$($e),*], vec![$($e),*]) } }

const R: ([f64; 3], [f64; 3]) = ([1.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
const B: ([f64; 3], [f64; 3]) = ([0.0, 1.0, 0.0], [0.0, 3.0, 0.0]);

/// Each a scene whose answer is known by hand (in the text).
#[test]
fn named() {
    both("mutual lean into each other (want one pair or two?)",
        parts![block(), boxed((5.5, 8.0), (1.0, 2.0), (0.0, 2.0))],
        &[R, ([-1.0, 0.0, 0.0], [5.5, 0.0, 0.0])], 0.0, 0.5);
    both("corner post, both walls", parts![block(), boxed((4.3, 4.4), (3.3, 3.4), (1.5, 1.8))], &[R, B], 0.0, 0.5);
    both("corner sliver post at the very corner", parts![block(), boxed((4.9, 4.99), (3.9, 3.99), (1.985, 3.0))], &[R, B], 0.0, 0.5);
    both("tiny cube deep in the wedge 1e-5", parts![block(), boxed((4.5, 4.50001), (1.5, 1.50001), (1.5, 1.50001))], &[R], 0.0, 0.5);
    both("tiny cube 1e-7", parts![block(), boxed((4.5, 4.5000001), (1.5, 1.5000001), (1.5, 1.5000001))], &[R], 0.0, 0.5);
    both("seated on the old wall, leaning out", parts![block(), boxed((4.0, 5.0), (1.0, 2.0), (0.5, 1.5))], &[R], 0.0, 0.5);
    both("seated on the old wall, thin plate 1e-4", parts![block(), boxed((4.0, 4.0001), (1.0, 2.0), (0.5, 1.5))], &[R], 0.0, 0.5);
    both("seated on the old wall, pivot through its middle", parts![block(), boxed((4.0, 5.0), (1.0, 2.0), (0.5, 1.5))], &[R], 1.0, 0.5);
    both("angle 1e-5", parts![block(), boxed((4.0, 5.0), (1.0, 2.0), (0.5, 1.5))], &[R], 0.0, 1e-5);
    both("angle 1e-7", parts![block(), boxed((4.0, 5.0), (1.0, 2.0), (0.5, 1.5))], &[R], 0.0, 1e-7);
    both("cap post near the edge, leaning in", parts![block(), boxed((3.0, 3.99), (1.0, 2.0), (2.0, 3.0))], &[R], 0.0, -0.2);
    both("cap post, leaning in off it wholly", parts![block(), boxed((3.8, 3.99), (1.0, 2.0), (2.0, 3.0))], &[R], 0.0, -0.2);
    both("cap post over the wedge, not yet seated", parts![block(), boxed((4.2, 4.6), (1.0, 2.0), (2.0, 3.0))], &[R], 0.0, 0.5);
    both("cap post edge-aligned", parts![block(), boxed((3.0, 4.0), (1.0, 2.0), (2.0, 3.0))], &[R], 0.0, 0.2);
    both("neighbour on the pivot line (z0=0) seat", parts![block(), boxed((4.0, 5.0), (1.0, 2.0), (-1.0, 0.0))], &[R], 0.0, 0.2);
    both("swallowed whole at a corner of three", parts![block(), boxed((-0.2, -0.1), (3.1, 3.2), (1.5, 1.6))],
        &[R, B, ([-1.0, 0.0, 0.0], [0.0, 0.0, 0.0])], 0.0, 0.5);
    both("old overlap larger", parts![block(), boxed((3.5, 6.0), (1.0, 2.0), (0.0, 2.0))], &[R], 0.0, 0.5);
    both("two others and a pair between them", parts![block(), boxed((20.0, 21.0), (0.0, 1.0), (0.0, 1.0)), boxed((21.0, 22.0), (0.0, 1.0), (0.0, 1.0)), boxed((4.5, 6.0), (1.0, 2.0), (0.0, 2.0))], &[R], 0.0, 0.5);
}

/// A comb of `n` teeth beside the wall, near it and clear of it, and into it.
#[test]
fn combs() {
    for (n, gap) in [(8, 1.01), (8, 0.9), (24, 1.01), (24, 0.9), (48, 1.01), (48, 0.9)] {
        let mut ring = vec![(8.0, 0.0), (8.0, 3.0)];
        let w = 3.0 / f64::from(n);
        for k in (0..n).rev() {
            let y = f64::from(k) * w;
            ring.extend([(6.0, y + 0.8 * w), (4.0 + gap, y + 0.5 * w), (6.0, y + 0.2 * w)]);
        }
        let comb = || prism::<f64>(&ring, (0.0, 2.0));
        let t = std::time::Instant::now();
        show(&format!("comb {n} at {gap}, sharp in y"), &[block(), comb()], |b| vec![right(b)], out(0.0, 0.5));
        println!("   {:?}", t.elapsed());
    }
    // Teeth across the slope: ridges along y, stepped just under the leaning wall.
    for n in [10, 40, 80] {
        for short in [0.02, -0.02] {
            let h = 2.0 / f64::from(n);
            let mut ring = vec![(8.0, 0.0), (8.0, 2.0)];
            for k in (0..n).rev() {
                let (z0, z1) = (f64::from(k) * h, f64::from(k + 1) * h);
                let x = 4.0 + 0.5 * z1 + short;
                ring.extend([(x, z1), (x, z0)]);
            }
            // Drawn in xz, extruded, then stood up: (x, z, -y) -> x, y, z.
            ring.dedup();
            let stair = turned(&prism::<f64>(&ring, (0.0, 1.0)), [1.0, 0.0, 0.0], core::f64::consts::FRAC_PI_2, [0.0, 2.0, 0.0]);
            let t = std::time::Instant::now();
            show(&format!("stair {n} short {short}"), &[block(), stair], |b| vec![right(b)], out(0.0, 0.5));
            println!("   {:?}", t.elapsed());
        }
    }
}

/// Two solids whose walls are on one surface record: a block cut through.
#[test]
fn halves_on_one_surface() {
    let cut = || less(block::<f64>(), boxed((-1.0, 5.0), (-1.0, 4.0), (0.9, 1.1)));
    let low = || boxed::<f64>((0.0, 4.0), (0.0, 3.0), (0.0, 0.9));
    let high = || boxed::<f64>((0.0, 4.0), (0.0, 3.0), (1.1, 2.0));
    for z0 in [0.0, 0.5, 1.0, 1.5] {
        for (what, parts) in [("cut", vec![cut()]), ("two boxes", vec![low(), high()])] {
            let all = |b: &Body<f64>| facing(b, [1.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
            show(&format!("{what} z0 {z0} both"), &parts, all, out(z0, 0.3));
            show(&format!("{what} z0 {z0} first"), &parts, |b| vec![all(b)[0]], out(z0, 0.3));
            show(&format!("{what} z0 {z0} second"), &parts, |b| vec![all(b)[1]], out(z0, 0.3));
        }
        show(&format!("low alone z0 {z0}"), &[low()], |b| vec![right(b)], out(z0, 0.3));
        show(&format!("high alone z0 {z0}"), &[high()], |b| vec![right(b)], out(z0, 0.3));
    }
}

/// Seats: flat, along a line, at a point, round.
#[test]
fn seats() {
    let k = 0.2_f64;
    let ball = |r: f64, at: [f64; 3]| sweep::test_support::ball_poled_z_at(r, geom_core::Vec3::new(at[0], at[1], at[2]), tol());
    let pin = |r: f64, at: (f64, f64), z0: f64, h: f64| sweep::test_support::cylinder_of_arcs_at(3, r, geom_core::Point2::new(at.0, at.1), z0, h, tol());
    let wall = |b: &Body<f64>| vec![right(b)];
    let lean = |k: f64| {
        let plain = beside::<f64>(&[boxed((4.0, 6.0), (1.0, 2.0), (0.0, 2.0))]).body;
        let f = facing(&*plain, [-1.0, 0.0, 0.0], [4.0, 0.0, 0.0])[0];
        let o = draft::<f64>(&plain, &[f], out(0.0, -k)).unwrap();
        let b: &Body<f64> = &o.body;
        b.clone()
    };
    for s in [k, -k] {
        let d = || out::<f64>(0.0, s);
        show(&format!("flat seat on the wall, {s}"), &[block(), boxed((4.0, 5.0), (1.0, 2.0), (0.0, 1.0))], wall, d());
        show(&format!("post on the cap, {s}"), &[block(), boxed((1.0, 2.0), (1.0, 2.0), (2.0, 3.0))], wall, d());
        show(&format!("post on the cap past its edge, {s}"), &[block(), boxed((3.0, 6.0), (1.0, 2.0), (2.0, 3.0))], wall, d());
        show(&format!("post on the side wall y=3, {s}"), &[block(), boxed((3.5, 3.9), (3.0, 4.0), (0.5, 1.5))], wall, d());
        show(&format!("round pin on the cap, {s}"), &[block(), pin(0.4, (2.0, 1.5), 2.0, 1.0)], wall, d());
        show(&format!("round pin on the far wall's cap, {s}"), &[block(), pin(0.4, (0.6, 1.5), 2.0, 1.0)], wall, d());
        show(&format!("ball touching the wall, {s}"), &[block(), ball(0.5, [4.5, 1.5, 1.0])], wall, d());
        show(&format!("ball touching the cap, {s}"), &[block(), ball(0.5, [2.0, 1.5, 2.5])], wall, d());
        show(&format!("ball sunk in the cap, {s}"), &[block(), ball(0.5, [2.0, 1.5, 2.3])], wall, d());
        show(&format!("pin through a bore, {s}"), &[less(block(), pin(0.5, (2.0, 1.5), -1.0, 4.0)), pin(0.4, (2.0, 1.5), -1.0, 4.0)], wall, d());
        show(&format!("round post near the wall's edge, free, {s}"), &[block(), pin(0.4, (4.9, 1.5), -1.0, 4.0)], wall, d());
        show(&format!("round post in the wedge's box, clear of it, {s}"), &[block(), pin(0.05, (4.3, 1.5), -1.0, 1.4)], wall, d());
        show(&format!("edge on edge at the pivot, {s}"), &[block(), boxed((4.0, 5.0), (1.0, 2.0), (-1.0, 0.0))], wall, d());
        show(&format!("corner on the wall's top corner, {s}"), &[block(), boxed((4.0, 5.0), (3.0, 4.0), (2.0, 3.0))], wall, d());
    }
    show("flush with a leaning neighbour", &[block(), lean(k)], wall, out(0.0, k));
    show("flush, and a post on the cap", &[block(), lean(k), boxed((1.0, 2.0), (1.0, 2.0), (2.0, 3.0))], wall, out(0.0, k));
    show("flush, and an unrelated touching pair", &[block(), lean(k), boxed((20.0, 21.0), (0.0, 1.0), (0.0, 1.0)), boxed((21.0, 22.0), (0.0, 1.0), (0.0, 1.0))], wall, out(0.0, k));
    show("top edge of the leaning wall comes to a face", &[block(), boxed((4.4, 6.0), (1.0, 2.0), (0.0, 3.0))], wall, out(0.0, k));
    show("top corner comes to a point of a wedge", &[block(), prism(&[(4.4, 3.0), (6.0, 2.5), (6.0, 3.5)], (0.0, 3.0))], wall, out(0.0, k));
}


/// A gear of `n` teeth, every flank drafted, in a pocket that clears it and in one that it runs into.
#[test]
fn gears() {
    let secs = std::env::var("REVIEW_TEETH").ok().and_then(|s| s.parse().ok()).unwrap_or(12_u32);
    let n = secs;
    let gear = |r0: f64, r1: f64, z: (f64, f64)| {
        let ring: Vec<_> = (0..4 * n).map(|k| {
            let a = (f64::from(k) + 0.5) / f64::from(4 * n) * core::f64::consts::TAU;
            let r = if k % 4 < 2 { r1 } else { r0 };
            (r * a.cos(), r * a.sin())
        }).collect();
        prism::<f64>(&ring, z)
    };
    let side = |b: &Body<f64>| {
        let first = b.solids().next().unwrap().0;
        b.faces_of_solid(first).unwrap().into_iter().filter(|&f| topo::face_normal::face_plane(b, f).is_some_and(|p| p.normal.z.abs() < 1e-9)).collect::<Vec<_>>()
    };
    let slope = 0.02;
    let time = |what: &str, parts: &[Body<f64>]| {
        let op = beside(parts).body;
        let walls = side(&op);
        let t = std::time::Instant::now();
        let o = draft::<f64>(&op, &walls, out(0.0, slope));
        let t = t.elapsed();
        match o {
            Ok(o) => println!("{n} teeth, {} walls, {what}: {t:?} pairs {:?} unread {}", walls.len(), pairs(&o), o.made.unread.len()),
            Err(e) => println!("{n} teeth, {what}: {t:?} {}", format!("{e:?}").chars().take(200).collect::<String>()),
        }
    };
    let own = || gear(3.0, 3.5, (0.0, 1.0));
    time("alone", &[own()]);
    time("a far box", &[own(), boxed((9.0, 10.0), (0.0, 1.0), (0.0, 1.0))]);
    time("a small box beside a gap", &[own(), boxed((3.55, 3.8), (-0.1, 0.1), (0.0, 1.0))]);
    time("in a round-ish cavity, clear", &[own(), less(boxed((-5.0, 5.0), (-5.0, 5.0), (-1.0, 0.9)), gear(3.6, 3.6, (-0.5, 2.0)))]);
    time("in a cavity it runs into", &[own(), less(boxed((-5.0, 5.0), (-5.0, 5.0), (-1.0, 0.9)), gear(3.51, 3.51, (-0.5, 2.0)))]);
    time("in its own shape, clear", &[own(), less(boxed((-5.0, 5.0), (-5.0, 5.0), (-1.0, 0.9)), gear(3.05, 3.55, (-0.5, 2.0)))]);
}

/// Round touches that a union decided and recorded, on a cap whose far edge the draft moves.
#[test]
fn a_decided_round_touch() {
    let ball = sweep::test_support::ball_poled_z_at(0.5, geom_core::Vec3::new(1.0, 1.5, 2.5), tol());
    let cone = |lift: f64| { let _ = lift; ball.clone() };
    for (what, tool) in [("ball on the cap", cone(0.0))] {
        let (a, b) = (sweep::test_support::at_rest(&block::<f64>(), tol()), sweep::test_support::at_rest(&tool, tol()));
        match topo::union(&a, &b, tol()) {
            Ok(u) => {
                let u = &u.body().unwrap().body;
                println!("{what}: solids {} records {:?}", u.solids().count(), records::<f64>(u));
                for s in [0.1, -0.1] {
                    match draft::<f64>(u, &[right(u)], out(0.0, s)) {
                        Ok(o) => println!("  {s}: records {:?} pairs {:?} unread {:?}", records::<f64>(&o.body), pairs(&o), o.made.unread.iter().map(|u| format!("{u:?}").chars().take(120).collect::<String>()).collect::<Vec<_>>()),
                        Err(e) => println!("  {s}: {e:?}"),
                    }
                }
            }
            Err(e) => println!("{what}: {}", format!("{e:?}").chars().take(300).collect::<String>()),
        }
    }
}

/// Far from the origin, the same scene asked again.
#[test]
fn far() {
    for at in [0.0, 100.0, 900.0, 5000.0] {
        for (x, want) in [(0.4, "overlap"), (0.999, "overlap"), (0.999_999, "overlap"), (1.000_001, "clear"), (1.2, "clear")] {
            let parts = [boxed::<f64>((at - 4.0, at), (at, at + 3.0), (at, at + 2.0)), boxed((at + x, at + 3.0), (at + 1.0, at + 2.0), (at, at + 3.0))];
            let Ok(op) = try_beside(&parts) else { println!("{at}: assembly refuses"); continue };
            let w = facing(&*op.body, [1.0, 0.0, 0.0], [at, at, at])[0];
            match draft::<f64>(&op.body, &[w], out(at, 0.5)) {
                Ok(o) => println!("at {at}, box from {x} ({want}): {:?} unread {}", pairs(&o), o.made.unread.len()),
                Err(e) => println!("at {at}: {}", format!("{e:?}").chars().take(200).collect::<String>()),
            }
        }
    }
}
