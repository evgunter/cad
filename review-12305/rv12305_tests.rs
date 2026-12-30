//! review
#![allow(clippy::unwrap_used, missing_docs)]
use topo::spline_region::{FAULT, member_rows as m, review as r};
use geom_core::{Interval, Point2, Point3, Tol, Vec2, Decide};
use core::sync::atomic::Ordering;
use profile::{ConstructedProfile, SketchPlane, Start, ValidatedProfile, start};
fn set() { FAULT.store(std::env::var("FAULT").map_or(0, |x| x.parse().unwrap()), Ordering::Relaxed); r::CELLS.store(std::env::var("CELLS").map_or(600, |x| x.parse().unwrap()), Ordering::Relaxed); }
#[test] fn stops() { set(); r::stops(); }
#[test] fn finals() { set(); r::finals(); }
#[test] fn row_rests() { set(); m::a_moving_walls_reading_leaves_what_its_answer_rests_on(); }
#[test] fn row_middle() { set(); m::a_middle_that_straddles_stays_and_the_boxs_parts_answer(); }
#[test] fn row_unsettled() { set(); m::an_unsettled_box_is_split_by_the_name_it_leaves(); }
#[test] fn row_places() { set(); m::a_moving_wall_places_a_point_as_every_member_does(); }
#[test] fn draws() { set();
    let seed: u64 = std::env::var("SEED").map_or(1, |x| x.parse().unwrap());
    let mut g = r::run(seed, 10_000_000, std::env::var("SECS").map_or(60, |x| x.parse().unwrap()));
    let shown = core::mem::take(&mut g.shown);
    println!("DRAW eps {:e} seed {seed} {g:?}", Tol::witness().eps());
    for s in shown { println!("  {s}"); }
}
fn spring<T: Decide + topo::AtRestPolicy + geom::StoresFoot>() -> sweep::ScrewSwept<T> {
    let p = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    let (x, a) = (0.05, 0.01);
    let tol = Tol::witness();
    let path = start(p(x - a, -a)).line_to(p(x + a, -a), tol).unwrap().line_to(p(x + a, a), tol).unwrap().line_to(p(x - a, a), tol).unwrap();
    let wire: ValidatedProfile<T> = ConstructedProfile::new(SketchPlane::zx(), vec![path.line_to(Start, tol).unwrap().into()]).validate(tol).unwrap();
    sweep::screw_sweep(sweep::ScrewSection::Beside { profile: &wire, axis: sweep::RevolveAxis { origin: p(0.0, 0.0), dir: Vec2::new(T::zero(), T::one()) } },
        T::from_f64(0.04), sweep::ScrewExtent::Turns(T::from_f64(0.25)), tol).unwrap_or_else(|e| panic!("{e}"))
}
#[test] fn screw() { set();
    let eps = Tol::witness().eps();
    let (bf, bi) = (spring::<f64>(), spring::<Interval>());
    let mut d = geom_core::test_support::members::Draw(7);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    let (body_f, body_i): (&topo::Body<f64>, &topo::Body<Interval>) = (&bf.body, &bi.body);
    for wall in 0..4 {
        let t0 = std::time::Instant::now();
        let (ff, fi) = (bf.walls[0][wall][0], bi.walls[0][wall][0]);
        let chart = body_f.face(ff).unwrap().surface().unwrap().spline_chart().unwrap().clone();
        let (ku, kv) = (chart.knot_values_u().domain(), chart.knot_values_v().domain());
        println!("wall {wall}: chart {ku:?} {kv:?} control {}", chart.control().len());
        for n in 0..4000 {
            if t0.elapsed().as_secs() > 25 { println!("  after {n}"); break; }
            let share = |d: &mut geom_core::test_support::members::Draw| (d.word() % 100_003) as f64 / 100_003.0;
            let along_u = d.pick(&[true, false]);
            let (u, v) = (ku.0 + (ku.1 - ku.0) * (0.05 + 0.9 * share(&mut d)), kv.0 + (kv.1 - kv.0) * (0.05 + 0.9 * share(&mut d)));
            let far = d.pick(&[true, false]);
            // the point g in from an end of the chart, along the chart
            let place = |g: f64| { let h = 1e-6;
                if along_u { let e = if far { ku.1 - h } else { ku.0 }; let s = (chart.eval(e + h, v) - chart.eval(e, v)).norm() / h; (if far { ku.1 - g / s } else { ku.0 + g / s }, v) }
                else { let e = if far { kv.1 - h } else { kv.0 }; let s = (chart.eval(u, e + h) - chart.eval(u, e)).norm() / h; (u, if far { kv.1 - g / s } else { kv.0 + g / s }) } };
            // where the member turns from refused to in
            let says = |g: f64| { let (u, v) = place(g); r::key(&r::read_f(body_f, ff, chart.eval(u, v)).0).0 };
            let (mut lo, mut hi) = (5.0 * eps, 400.0 * eps);
            if says(lo) != "?" || says(hi) != "in" { *tally.entry(format!("no turn {} {}", says(lo), says(hi))).or_default() += 1; continue; }
            for _ in 0..18 { let m = 0.5 * (lo + hi); if says(m) == "in" { hi = m } else { lo = m } }
            let g = hi + d.pick(&[-1.0, -0.5, -0.2, -0.05, 0.05, 0.3]) * eps;
            let (u, v) = place(g);
            let s = chart.eval(u, v);
            let half = d.pick(&[1e-3, 0.03, 0.1]) * eps;
            let k = [(); 3].map(|()| d.pick(&[1.0, -1.0, 0.3]));
            let at = |p: f64| Point3::new(s.x + k[0] * p, s.y + k[1] * p, s.z + k[2] * p);
            let iv = |c: f64, k: f64| <Interval as geom_core::Real>::from_f64(c) + <Interval as geom_core::Real>::from_f64(k) * Interval::from_bounds(-half, half);
            let over = Point3::new(iv(s.x, k[0]), iv(s.y, k[1]), iv(s.z, k[2]));
            let (b, log) = r::read_i(body_i, fi, over);
            let open = log.left_open().any();
            let kb = r::key(&b);
            let ms: Vec<_> = [0.0, -half, half, 0.5 * half].iter().map(|&p| r::key(&r::read_f(body_f, ff, at(p)).0)).collect();
            let what = |m: &(&'static str, Option<(u64, u64)>)| if m.0 == "?" { "refused" } else if m.0 != kb.0 { "OTHER" } else if m != &kb { "foot" } else { "same" };
            let mut kinds: Vec<_> = ms.iter().map(what).collect(); kinds.sort(); kinds.dedup();
            let name = format!("box {} open {open} members {kinds:?}", kb.0);
            if !open && kb.0 != "?" && ms.iter().any(|m| m.0 != kb.0) && shown < 5 { shown += 1;
                println!("  SCREW wall {wall} along_u {along_u} far {far} g {:.4}eps turn {:.4}eps half {half:e} k {k:?} s {s:?}: {b:?} members {:?}", g / eps, hi / eps, ms.iter().map(|m| m.0).collect::<Vec<_>>());
                println!("    BASE {:?}", r::base_i(body_i, fi, over));
                println!("    member0 {:?}", r::read_f(body_f, ff, at(0.0)).0);
                let (pb, pl) = r::pis_i(body_i, bi.solid, over);
                println!("    solid box {pb} open {}", pl.left_open().any());
                for p in [0.0, -half, half] { println!("    solid member {p:e} {:.300}", r::pis_f(body_f, bf.solid, at(p)).0); }
            }
            let name = if !open && ms.iter().any(|m| m != &kb) { format!("{name} base open {}", r::base_i(body_i, fi, over).1) } else { name };
            *tally.entry(name).or_default() += 1;
        }
    }
    println!("SCREW eps {eps:e}");
    for (k, v) in tally { println!("  {v:5} {k}"); }
}
#[test] fn scan_stops() { 
    let e = Tol::witness().eps(); r::CELLS.store(8192, Ordering::Relaxed);
    let (s1, w) = (240.64, 0.173 * 512.0);
    let at = |x: f64, y: f64, z: f64| [(x * e, 0.0), (y * e, 1.0), (z * e, 0.0)];
    let mut n = 0;
    for i in 0..30 { for h in [0.003, 0.002] {
        let x = 0.78 + 0.0031 * i as f64;
        let pose = r::Pose { ku: (1, vec![0.5]), kv: (1, vec![]), c: vec![at(0.0, 0.0, 0.0), at(0.0, w, 0.0), at(s1, 0.0, 0.0), at(s1, w, 0.0), at(s1, 0.0, -3.0 * s1), at(s1, w, -3.0 * s1)], w: vec![1.0; 6],
            q: [((s1 + x) * e, 0.0), (256.5 * 0.173 * e, 0.0), (0.0, 0.0)], trim: [(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)].iter().map(|&(u, v)| [(u, 0.0), (v, 0.0)]).collect(), periodic: false };
        let mut both = vec![];
        for f in [0, 4] { FAULT.store(f, Ordering::Relaxed);
            let (b, log) = r::logged(|| pose.read(Interval::from_bounds(-h * e, h * e)));
            both.push((r::key(&b), log.left_open().any()));
            if i < 1 { println!("  x {x} h {h} fault {f} {:?} open {:?}", r::key(&b), log.escalations.iter().map(|x| format!("{:?}", x.source.margin)).collect::<Vec<_>>()); } }
        FAULT.store(0, Ordering::Relaxed);
        let part: Vec<_> = [-h, 0.0, h].iter().map(|p| r::key(&pose.read(p * e)) == both[0].0).collect();
        if both[0].1 && !both[1].1 && part.contains(&false) { n += 1; if n < 3 { println!("STOPROW x {x} h {h}: fault 0 open, fault 4 nothing open, members on the box's foot {part:?}, box {:?}", both[0].0); } }
    } }
    println!("STOPROWS {n} of 60");
}
#[test] fn scan_finals() {
    let e = Tol::witness().eps(); r::CELLS.store(8192, Ordering::Relaxed);
    let at = |x: f64, y: f64, z: f64| [(x * e, 0.0), (y * e, 0.0), (z * e, 1.0)];
    let mut n = 0;
    for l in [1000.0, 1.0e4, 1.0e5] { for gx in [4.0, 6.0, 8.0] { for h in [0.3, 1.0] {
        let pose = r::Pose { ku: (1, vec![0.5]), kv: (1, vec![]), c: vec![at(-l, 0.0, l), at(-l, l, l), at(0.0, 0.0, 0.0), at(0.0, l, 0.0), at(l, 0.0, 0.0), at(l, l, 0.0)], w: vec![1.0; 6],
            q: [(gx * e, 0.0), (0.51 * l * e, 0.0), (10.0 * e, 0.0)], trim: [(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)].iter().map(|&(u, v)| [(u, 0.0), (v, 0.0)]).collect(), periodic: false };
        let mut fin = vec![]; let mut named = vec![];
        for f in [0, 5] { FAULT.store(f, Ordering::Relaxed);
            let (b, log) = r::logged(|| pose.read(Interval::from_bounds(-h * e, h * e)));
            fin.push((r::key(&b).0, log.escalations.iter().map(|x| x.source.terminal_sliver).collect::<Vec<_>>())); named.push(format!("{b:?}").contains("terminal_sliver: true")); }
        FAULT.store(0, Ordering::Relaxed);
        let part = r::key(&r::logged(|| pose.read(Interval::from_bounds(-h * e, -0.3 * h * e))).0).0;
        println!("  l {l} gx {gx} h {h} fault 0/5 {fin:?} handed back final {named:?} part {part}");
        if fin[0] == ("?", vec![false]) && fin[1] == ("?", vec![true]) && part != "?" { n += 1; }
    } } }
    println!("FINALROWS {n} of 18");
}
