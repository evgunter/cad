use std::sync::atomic::Ordering::Relaxed;
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymRetry, SymRules, Tol};
use topo::test_support::{describe_as_intersections, finished, prism_ops, FaceGeometry};
use topo::{AtRestPolicy, Body};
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
    let a: Vec<String> = std::env::args().collect();
    let (seed, secs): (u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut x = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let mut u = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 11) as f64 / (1u64 << 53) as f64 };
    let t = std::time::Instant::now();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = std::collections::BTreeMap::<String, usize>::new();
    while t.elapsed().as_secs() < secs {
        // On a tenth's grid, so that gaps tie and sides line up.
        let mut g = |lo: i32, hi: i32| f64::from(lo + (u() * f64::from(hi - lo + 1)) as i32) / 10.0;
        let (ax, h) = (g(2, 6), g(2, 7));
        let mut sides = vec![(ax, 0.0)];
        match g(0, 3) as f64 {
            k if k < 0.05 => sides.extend([(ax + 0.2, 0.0), (ax + 0.2, h)]),
            k if k < 0.15 => sides.extend([(ax + 0.2, 0.2), (ax, 0.4), (ax - 0.2, 0.2)]),
            k if k < 0.25 => sides.extend([(ax + g(1, 3), g(1, 4)), (ax + 0.1, 0.8)]),
            _ => sides.push((ax + g(1, 3), g(1, 3))),
        }
        if sides.len() != 4 { sides.push((ax, h)); }
        let z = [(0.5, 1.0), (0.2, 1.0), (-0.3, 1.0), (0.2, 0.5), (0.0, 0.5), (-0.3, 0.2)][(g(0, 5) * 10.0) as usize];
        let p = Pose { sides, z, op: (g(0, 3) * 10.0) as u8, mv: (g(0, 2) * 10.0) as u8 };
        let at = [0.0, 0.0, 6e-9, 0.1][(g(0, 3) * 10.0) as usize];
        let half = [1e-9, 1e-6, 1e-4][(g(0, 2) * 10.0) as usize];
        let go = |mode: u8| {
            topo::PROBE_MODE.store(mode, Relaxed);
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let w = run_pose(&p, at);
                (w.as_ref().err().cloned(), verdict(&w, &boxed_pose(&p, at - half, at + half)))
            })).unwrap_or((Some("PANIC".into()), "PANIC".into()))
        };
        let (now, anew) = (go(0), go(6));
        let c = |r: &(Option<String>, String)| if r.0.is_some() { "refuses-f64".into() } else { r.1.split(' ').next().unwrap().to_string() };
        let k = format!("{} -> {}", c(&now), c(&anew));
        *tally.entry(k.clone()).or_insert(0) += 1;
        let n = shown.entry(k).or_insert(0); *n += 1;
        if c(&now) != c(&anew) && *n <= 2 || c(&anew) == "PARTED" && *n <= 3 {
            println!("{:?} z {:?} op {} mv {} at {at:e} ± {half:e}\n   head {:?} {:.230}\n   anew {:?} {:.230}", p.sides, p.z, p.op, p.mv, now.0, now.1, anew.0, anew.1);
        }
    }
    println!("TALLY {tally:?}");
}
