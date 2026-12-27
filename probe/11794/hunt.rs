use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymRetry, SymRules, Tol, Vec3};
use std::sync::atomic::Ordering::Relaxed;
use topo::test_support::{describe_as_intersections, finished, prism_ops, FaceGeometry};
use topo::{AtRestPolicy, Body};

/// `slope` of the post's free side against the square; the moving value is it.
fn run<T: AtRestPolicy + Decide + Bounds>(case: &str, by: T) -> Result<Recorded, String> {
    let tol = Tol::witness();
    let k = T::from_f64;
    let prism = |sides: &[(f64, f64)], z: (f64, f64), f: &dyn Fn(f64, f64, f64) -> Point3<T>| {
        let mut body = Body::<T>::new();
        prism_ops(&mut body, sides, z, f, FaceGeometry::Certified, tol);
        describe_as_intersections(&mut body, tol);
        finished("a prism", body, tol)
    };
    let plain = |x: f64, y: f64, z: f64| Point3::new(k(x), k(y), k(z));
    // shear in y: the sides along y turn by the value.
    let shear = |x: f64, y: f64, z: f64| Point3::new(k(x) + k(y) * by, k(y), k(z));
    let lean = |x: f64, y: f64, z: f64| Point3::new(k(x) + k(z - 0.5) * by, k(y), k(z));
    // only the side at x=.4 turns
    let one = |x: f64, y: f64, z: f64| if x == 0.4 { shear(x, y, z) } else { plain(x, y, z) };
    let unit = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let post = [(0.4, 0.0), (0.7, 0.0), (0.7, 0.3), (0.4, 0.3)];
    let kite = [(0.4, 0.0), (0.7, 0.35), (0.4, 0.6), (0.2, 0.3)];
    let dart = [(0.4, 0.0), (0.7, 0.35), (0.6, 0.6), (0.4, 0.5)];
    let wing = [(0.4, 0.0), (0.8, 0.2), (0.75, 0.6), (0.4, 0.5)];
    let inner = [(0.4, 0.3), (0.7, 0.3), (0.7, 0.6), (0.4, 0.6)];
    let plate = prism(&unit, (0.0, 0.5), &plain);
    let (z, sides): ((f64, f64), &[(f64, f64)]) = match case.split('/').next().unwrap() {
        "stand" => ((0.5, 1.0), &post),
        "sunk" => ((0.2, 1.0), &post),
        "through" => ((-0.3, 1.0), &post),
        "kite" => ((0.5, 1.0), &kite),
        "kitesunk" => ((0.2, 1.0), &kite),
        "inner" => ((0.2, 1.0), &inner),
        "dart" => ((0.5, 1.0), &dart),
        "dartsunk" => ((0.2, 1.0), &dart),
        "dartthrough" => ((-0.3, 1.0), &dart),
        "dartflush" => ((0.2, 0.5), &dart),
        "wing" => ((0.2, 1.0), &wing),
        x => panic!("{x}"),
    };
    let f: &dyn Fn(f64, f64, f64) -> Point3<T> = match case.split('/').nth(1).unwrap() {
        "shear" => &shear, "lean" => &lean, "one" => &one, x => panic!("{x}") };
    let second = prism(sides, z, f);
    let op = case.split('/').nth(2).unwrap();
    let bracket = Bracket::open();
    let mut err = None;
    match op {
        "union" => err = topo::union(&plate, &second, tol).err().map(|e| e.to_string()),
        "sub" => err = topo::subtract(&plate, &second, tol).err().map(|e| e.to_string()),
        "rsub" => err = topo::subtract(&second, &plate, tol).err().map(|e| e.to_string()),
        "and" => err = topo::intersect(&plate, &second, tol).err().map(|e| e.to_string()),
        x => panic!("{x}"),
    }
    let r = bracket.finish();
    let _ = Vec3::<f64>::zero();
    match err { Some(e) => Err(e.chars().take(160).collect()), None => Ok(r) }
}

fn boxed(case: &str, at: f64, half: f64) -> Result<Recorded, String> {
    let budget = geom_core::SymBudget { max_terms: 4096, max_degree: 128 };
    let (lo, hi) = (at - half, at + half);
    geom_core::sym::with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        run(case, Sym::param_over(ParamSymbol::new(77), Interval::from_bounds(lo, hi), lo, hi))
    }).0
}


struct Pose { sides: Vec<(f64,f64)>, z: (f64,f64), op: u8, mv: u8 }
fn run_pose<T: AtRestPolicy + Decide + Bounds>(p: &Pose, by: T) -> Result<Recorded, String> {
    let tol = Tol::witness(); let k = T::from_f64;
    let prism = |sides: &[(f64, f64)], z: (f64, f64), f: &dyn Fn(f64, f64, f64) -> Point3<T>| {
        let mut body = Body::<T>::new();
        prism_ops(&mut body, sides, z, f, FaceGeometry::Certified, tol);
        describe_as_intersections(&mut body, tol);
        finished("a prism", body, tol)
    };
    let plain = |x: f64, y: f64, z: f64| Point3::new(k(x), k(y), k(z));
    let shear = |x: f64, y: f64, z: f64| Point3::new(k(x) + k(y) * by, k(y), k(z));
    let lean = |x: f64, y: f64, z: f64| Point3::new(k(x) + k(z - 0.5) * by, k(y), k(z));
    let last = p.sides[p.sides.len()-1];
    let one = |x: f64, y: f64, z: f64| if (x, y) == last { shear(x, y, z) } else { plain(x, y, z) };
    let plate = prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], (0.0, 0.5), &plain);
    let f: &dyn Fn(f64, f64, f64) -> Point3<T> = match p.mv { 0 => &one, 1 => &shear, _ => &lean };
    let second = prism(&p.sides, p.z, f);
    let bracket = Bracket::open();
    let r = match p.op { 0 => topo::union(&plate, &second, tol), 1 => topo::intersect(&plate, &second, tol), 2 => topo::subtract(&plate, &second, tol), _ => topo::subtract(&second, &plate, tol) };
    let rec = bracket.finish();
    match r { Err(e) => Err(e.to_string().chars().take(100).collect()), Ok(_) => Ok(rec) }
}
fn boxed_pose(p: &Pose, lo: f64, hi: f64) -> Result<Recorded, String> {
    let budget = geom_core::SymBudget { max_terms: 4096, max_degree: 128 };
    geom_core::sym::with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        run_pose(p, Sym::param_over(ParamSymbol::new(77), Interval::from_bounds(lo, hi), lo, hi))
    }).0
}
fn random(seed: u64, secs: u64) {
    let mut x = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let mut u = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 11) as f64 / (1u64 << 53) as f64 };
    let t = std::time::Instant::now();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    while t.elapsed().as_secs() < secs {
        let r = |v: f64| (v * 1000.0).round() / 1000.0;
        // corner on the plate's edge; the last side runs up from it (nearly square), or at a turn
        let (a, h) = (r(0.3 + 0.3 * u()), r(0.3 + 0.3 * u()));
        let mut sides = vec![(a, 0.0), (r(a + 0.1 + 0.25 * u()), r(0.05 + 0.3 * u()))];
        if u() < 0.5 { sides.push((r(a + 0.05 + 0.15 * u()), r(h + 0.05 + 0.2 * u()))); }
        sides.push((a, h));
        let z = [(0.5, 1.0), (0.2, 1.0), (-0.3, 1.0), (0.2, 0.5), (0.0, 0.5), (-0.3, 0.2)][(u() * 6.0) as usize];
        let p = Pose { sides, z, op: (u() * 4.0) as u8, mv: (u() * 3.0) as u8 };
        let at = [0.0, 3e-9, 6e-9, 1.2e-8, 2.4e-8, -6e-9][(u() * 6.0) as usize];
        let half = 10f64.powf(-10.0 + 7.0 * u());
        let lo = at - half * if u() < 0.5 { 1.0 } else { u() };
        let hi = at + half * if u() < 0.5 { 1.0 } else { u() };
        let nominal = run_pose(&p, at);
        let mut got = Vec::new();
        for mode in [1u8, 0] {
            topo::PROBE_MODE.store(mode, Relaxed);
            let go = || verdict(&nominal, &boxed_pose(&p, lo, hi));
            got.push(std::panic::catch_unwind(std::panic::AssertUnwindSafe(go)).unwrap_or("PANIC".into()));
        }
        let w = |s: &str| s.split(' ').next().unwrap().to_string();
        *tally.entry(format!("{} -> {}", w(&got[0]), w(&got[1]))).or_insert(0) += 1;
        if w(&got[1]) == "PARTED" || got.iter().any(|g| w(g) == "PANIC") {
            println!("{:?} z {:?} op {} mv {} at {at:e} in [{lo:e}, {hi:e}]\n   old {:.200}\n   new {:.200}", p.sides, p.z, p.op, p.mv, got[0], got[1]);
        }
    }
    println!("TALLY {tally:?}");
}
fn verdict(w: &Result<Recorded, String>, b: &Result<Recorded, String>) -> String {
    match (w, b) {
        (Err(e), _) => format!("nominal refuses: {e}"),
        (_, Err(e)) => format!("box refuses: {e}"),
        (Ok(w), Ok(b)) => {
            if !b.escalations.is_empty() { return format!("SPLIT ({} open, first {:?})", b.escalations.len(), b.escalations[0].source.predicate) }
            let first = w.verdicts.iter().zip(&b.verdicts).position(|(a, b)| a != b);
            match first {
                None if w.verdicts.len() == b.verdicts.len() => format!("CERTIFIES {}", w.verdicts.len()),
                f => format!("PARTED at {f:?} of {}/{}: {:?} | {:?}", w.verdicts.len(), b.verdicts.len(), f.map(|i| &w.verdicts[i]), f.map(|i| &b.verdicts[i])),
            }
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let args: Vec<String> = std::env::args().collect();
    if args[1] == "one" {
        // one <mode> <lo> <hi> : the pose whose box keeps a cut its nominal moves
        let (lo, hi): (f64, f64) = (args[3].parse().unwrap(), args[4].parse().unwrap());
        let p = Pose { sides: vec![(0.346, 0.0), (0.589, 0.31), (0.346, 0.452)], z: (-0.3, 1.0), op: args[5].parse().unwrap(), mv: 0 };
        topo::PROBE_MODE.store(args[2].parse().unwrap(), Relaxed);
        if args.len() > 6 { topo::PROBE_SAY.store(true, Relaxed); }
        println!("NOMINAL"); let w = run_pose(&p, 6e-9);
        println!("BOX"); let b = boxed_pose(&p, lo, hi);
        println!("{}", verdict(&w, &b));
        topo::PROBE_SAY.store(false, Relaxed);
        for at in [lo, 0.5 * (lo + hi), hi] { println!("member {at:e}: {}", verdict(&w, &run_pose(&p, at))); }
        if let (Ok(w), Ok(b)) = (&w, &b) { if let Some(i) = w.verdicts.iter().zip(&b.verdicts).position(|(a, b)| a != b) {
            for j in i.saturating_sub(3)..i + 6 { println!("  {j}: {:?} {:?} | {:?} {:?}", w.verdicts[j].predicate, w.verdicts[j].sign, b.verdicts[j].predicate, b.verdicts[j].sign); } } }
        return;
    }
    if args[1] == "random" { return random(args[2].parse().unwrap(), args[3].parse().unwrap()) }
    if args.len() > 3 {
        topo::PROBE_SAY.store(true, Relaxed);
        topo::PROBE_MODE.store(args[4].parse().unwrap(), Relaxed);
        println!("NOMINAL"); let w = run(&args[1], args[2].parse::<f64>().unwrap());
        println!("BOX"); let b = boxed(&args[1], args[2].parse().unwrap(), args[3].parse().unwrap());
        println!("{}", verdict(&w, &b));
        return;
    }
    for shape in ["stand", "sunk", "through", "kite", "kitesunk", "inner", "dart", "dartsunk", "dartthrough", "dartflush", "wing"] { if args.get(1).is_some_and(|a| a != shape) { continue } for mv in ["shear", "one", "lean"] {
        if mv == "one" && shape.starts_with("kite") { continue }
        for op in ["union", "sub", "rsub", "and"] {
        let case = format!("{shape}/{mv}/{op}");
        for (at, half) in [(0.0, 1e-4), (3e-9, 1e-10), (3e-9, 1e-8), (3e-9, 1e-4), (1.2e-8, 1e-10), (1.2e-8, 1e-8), (1.2e-8, 1e-4), (0.1, 1e-4)] {
            let mut got = Vec::new();
            for mode in [1u8, 0] {
                topo::PROBE_MODE.store(mode, Relaxed);
                let go = || verdict(&run(&case, at), &boxed(&case, at, half));
                got.push(std::panic::catch_unwind(std::panic::AssertUnwindSafe(go)).unwrap_or("PANIC".into()));
            }
            let mark = if got[0].split(' ').next() != got[1].split(' ').next() { "<<<<" } else { "" };
            println!("{case} at {at:e} ± {half:e}: old {} || new {} {mark}", got[0], got[1]);
        }
    }}}
}
