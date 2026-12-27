//! The pair reading on heavy faces: main against head, interleaved and swapped.
use geom_core::{Interval, ParamSymbol, Point2, Real, RigidMotion, Sym, SymBudget, Tol, Vec3, Decide};
use topo::hunt11902::{MODE, read};
use topo::Body;
fn plate<T: Decide + topo::AtRestPolicy>(n: usize) -> Body<T> {
    let c = T::from_f64;
    let sq = |x0: f64, y0: f64, x1: f64, y1: f64| profile::test_support::bulge_loop([(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| (Point2::new(c(x), c(y)), T::zero())).to_vec());
    let mut loops = vec![sq(0.0, 0.0, n as f64, n as f64)];
    for i in 0..n { for j in 0..n { let (x, y) = (i as f64 + 0.5, j as f64 + 0.5);
        loops.push(profile::test_support::bulge_loop(vec![(Point2::new(c(x - 0.3), c(y)), T::one()), (Point2::new(c(x + 0.3), c(y)), T::one())])); } }
    sweep::test_support::extruded(profile::SketchPlane::xy(), loops, c(0.5), Tol::witness())
}
fn run<T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes>(what: &str, n: usize, by: T, z: f64) {
    let a = plate::<T>(n);
    let b = topo::transform_rigid(&a, &RigidMotion::translation(Vec3::new(by, T::zero(), T::from_f64(z))).unwrap()).unwrap();
    let heavy = |b: &Body<T>| b.faces().map(|x| x.0).max_by_key(|&f| b.get_face(f).unwrap().rings.len()).unwrap();
    let (fa, fb) = (heavy(&a), heavy(&b));
    let other = b.faces().map(|x| x.0).find(|&f| matches!(b.face_surface(f).unwrap().kind(), geom_kind::Cylinder)).unwrap();
    for (pair, fb) in [("plane/plane", fb), ("plane/bore", other)] {
        let mut t = [Vec::new(), Vec::new()];
        for k in 0..14 { for w in if k % 2 == 0 { [0, 1] } else { [1, 0] } {
            let s = std::time::Instant::now(); let r = read(w == 0, true, (&a, fa), (&b, fb), &[]); std::hint::black_box(r);
            t[w].push(s.elapsed().as_secs_f64() * 1e3); if k == 0 { print!("{r:?} "); } } }
        for x in &mut t { x.sort_by(f64::total_cmp); }
        println!("{what} {pair}: main median {:.2} min {:.2} ms, head median {:.2} min {:.2} ms", t[0][7], t[0][0], t[1][7], t[1][0]);
    }
}
use geom::SurfaceKind as geom_kind;
fn main() {
    MODE.store(0, std::sync::atomic::Ordering::Relaxed);
    for z in [0.5, 0.1, 0.9] { run::<f64>(&format!("f64 z {z}"), 6, 0.1, z); }
    geom_core::sym::with_session(SymBudget { max_terms: 256, max_degree: 16 }, || {
        let x = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(0.0999, 0.1001), 0.0999, 0.1001);
        run::<Sym<Interval>>("Sym z 0.1", 3, x, 0.1); });
}
