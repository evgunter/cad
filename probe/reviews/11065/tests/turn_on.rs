//! Claim 5: a piece of a periodic cubic whose parameter names the vertex a whole turn on.
//! `carried_far` asks `is_exact_zero(at_w - tw)` after moving `at_w` by the turn. At `f64` the
//! move rounds; at `Sym` it cancels. So the box carries where its witness walks.
use geom_core::{Interval, ParamSymbol, Real, Sym, SymBudget, Tol, Point2, Point3, Vec3, Affine3, Decide};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::period::Period;
use sweep::test_support as ts;
use topo::AtRestPolicy;

fn sym<R>(f: impl FnOnce() -> R) -> R {
    geom_core::sym::with_session(SymBudget { max_terms: 4096, max_degree: 128 }, f).0
}

/// The rule of `carried_far` for a kind that can pass a point twice.
fn names_alike<T: Decide>(gw: T, tw: T) -> bool {
    let p = Period::new(T::one());
    let k = p.near_turns(gw, tw).unwrap();
    let w = if k == 0 { gw } else { p.moved(gw, k) };
    // `carried_far`'s question at the fixed head, on a loop run at 7 metres a turn.
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let arc = geom_core::Margin::metered_sup(w - tw, geom_core::SupSpeed::new(T::from_f64(7.0)));
    matches!(geom_core::k_stats::decide(topo::boolean::EdgeJoinRead::OnePlace, arc, band), Ok(geom_core::Sign::Zero))
}

#[test]
fn rule_at_both_scalars() {
    let (mut witness, mut boxed, n) = (0, 0, 1000);
    for i in 0..n {
        let x = (f64::from(i) + 0.5) * 0.000_917 - 0.45;
        witness += usize::from(names_alike(x + 1.0, x));
        boxed += usize::from(sym(|| {
            let h = 1e-9;
            let by = <Sym<Interval>>::param_over(ParamSymbol::new(1), Interval::from_bounds(-h, h), -h, h);
            let x = <Sym<Interval>>::from_f64(x) + by;
            names_alike(x + <Sym<Interval>>::one(), x)
        }));
    }
    let same = sym(|| {
        let h = 1e-9;
        let by = <Sym<Interval>>::param_over(ParamSymbol::new(1), Interval::from_bounds(-h, h), -h, h);
        let x = <Sym<Interval>>::from_f64(0.3) + by;
        let one = <Sym<Interval>>::one();
        (names_alike(x, x), geom_core::is_exact_zero(((x + one) - one) - x), format!("{:?}", ((x + one) - one) - x),
         names_alike(-x, -x), geom_core::is_exact_zero(-(-x) - x))
    });
    println!("box: x beside x, (x+1)-1-x, its value, -x beside -x, -(-x)-x: {same:?}");
    println!("of {n}: the witness carries {witness}, the box carries {boxed}");
}

struct R(u64);
impl R {
    fn n(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn u(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.n() }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.u(-1.0, 1.0), self.u(-1.0, 1.0), self.u(-1.0, 1.0));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v / n; }
        }
    }
}
fn cyl<T: Decide + AtRestPolicy>(r: f64, h: T, tol: Tol) -> topo::Body<T> {
    let c = |x: f64| Point2::new(T::from_f64(x), T::zero());
    ts::prism(vec![(c(r), T::one()), (c(-r), T::one())], h, tol)
}
/// The hunt's mode-4 body of `seed` at `T`, the first cylinder's height moved by `by`.
fn boolean<T: Decide + AtRestPolicy + geom_brep::ScalarLanes>(seed: u64, op: usize, by: T) -> Result<Recorded, String>
where T::Finished: topo::FinishedBody<Scalar = T>, T: geom_core::Bounds {
    let tol = Tol::witness();
    let mut r = R(seed.wrapping_mul(0x1234_5678_9ABC_DEF1));
    let (rad, h) = (r.u(0.5, 2.0), r.u(0.5, 2.0));
    let a = cyl(rad, T::from_f64(h) + by, tol);
    let (rb, hb) = (r.u(0.2, 0.9) * rad, r.u(0.5, 3.0));
    let b = cyl(rb, T::from_f64(hb), tol);
    let t = Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.5), r.dir(), r.u(-3.0, 3.0));
    let lift = |v: Vec3<f64>| v.map(T::from_f64);
    let _ = lift;
    let t = t.map(T::from_f64);
    let b = topo::transform_rigid(&b, &geom_core::test_support::rigid(&t, tol)).map_err(|e| format!("{e:?}"))?;
    let fin = |b| topo::finish(topo::Built::of(b), tol).map_err(|e| format!("finish {e:?}"));
    let (a, b) = (fin(a)?, fin(b)?);
    let rec = Bracket::open();
    let got = match op { 0 => topo::union(&a, &b, tol), 1 => topo::subtract(&a, &b, tol), _ => topo::intersect(&a, &b, tol) };
    let rec = rec.finish();
    got.map(|_| rec).map_err(|e| format!("{e:?}").chars().take(200).collect())
}
#[test]
fn bodies() {
    for seed in [300010u64, 100072, 200032, 200038] {
        for op in 0..3 {
            eprintln!("== {seed} op {op} f64");
            let w = boolean::<f64>(seed, op, 0.0);
            eprintln!("== {seed} op {op} box");
            let b = sym(|| {
                let h = 1e-12;
                let by = <Sym<Interval>>::param_over(ParamSymbol::new(1), Interval::from_bounds(-h, h), -h, h);
                boolean::<Sym<Interval>>(seed, op, by)
            });
            match (w, b) {
                (Ok(w), Ok(b)) => {
                    let p = w.verdicts.iter().zip(&b.verdicts).position(|(x, y)| x != y);
                    println!("{seed} op {op}: verdicts {} / {}, part at {p:?}: {:?} / {:?}, escalations {}", w.verdicts.len(), b.verdicts.len(),
                        p.map(|p| format!("{:?}", w.verdicts[p])), p.map(|p| format!("{:?}", b.verdicts[p])), b.escalations.len());
                }
                (w, b) => println!("{seed} op {op}: witness {:?} box {:?}", w.err(), b.err()),
            }
        }
    }
}
