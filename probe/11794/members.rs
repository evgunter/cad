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
    let p = Pose { sides: vec![(0.4, 0.0), (0.7, 0.35), (0.6, 0.6), (0.4, 0.5)], z: (0.5, 1.0), op: 0, mv: 0 };
    let nominal = run_pose(&p, 6e-9);
    for by in [-2e-4, -1e-6, -6e-8, 0.0, 1e-9, 3e-9, 6e-9, 1.2e-8, 2.4e-8, 3e-8, 1e-6, 2e-4] {
        println!("member w = 0.4 + {:e}: {:.330}", 0.5 * by, verdict(&nominal, &run_pose(&p, by)));
    }
    for (lo, hi) in [(-2e-4, -1e-6), (-1e-6, -2.6e-8), (1e-6, 2e-4), (2.6e-8, 1e-6), (3e-9, 2.4e-8), (-2e-9, 2e-9)] {
        println!("head, leaf w - 0.4 in [{:e}, {:e}]: {:.330}", 0.5 * lo, 0.5 * hi, verdict(&nominal, &boxed_pose(&p, lo, hi)));
    }
    // M1's pose: which of the refused box's members read as the nominal
    let q = Pose { sides: vec![(0.346, 0.0), (0.589, 0.31), (0.346, 0.452)], z: (-0.3, 1.0), op: 1, mv: 0 };
    let w = run_pose(&q, 6e-9);
    for by in [3.102e-9, 3.2e-9, 3.3e-9, 3.34e-9, 3.5e-9, 5e-9, 8.985e-9] { println!("M1 member {by:e}: {:.60}", verdict(&w, &run_pose(&q, by))); }
}
