//! Review draws, never-merge.
#![allow(clippy::all, missing_docs, unused)]
use geom_core::{Interval, Point3, Real, Tol, Vec3};
use topo::Body;
use topo::FinishedBody;
type B = geom_core::Sym<Interval>;
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
    /// in [lo, hi], short decimal or full mantissa
    fn c(&mut self, lo: f64, hi: f64, short: bool) -> f64 { let x = lo + self.u() * (hi - lo); if short { (x * 1e3).round() / 1e3 } else { x } }
}
#[derive(Clone, Debug)]
struct Draw { half: f64, sq: [(f64, f64); 4], h: f64, kind: usize, op: usize, base: (f64, f64, f64), cut: (f64, f64, f64, f64, f64), cut2: f64, other: [f64; 6], short: bool, turn: f64 }
fn draw(r: &mut R) -> Draw {
    let short = r.n(2) == 0;
    let s = [1.0, 1.0, 10.0, 50.0][r.n(4)];
    let j = 0.2 * s;
    let sq = [(r.c(-j, j, short), r.c(-j, j, short)), (s + r.c(-j, j, short), r.c(-j, j, short)), (s + r.c(-j, j, short), s + r.c(-j, j, short)), (r.c(-j, j, short), s + r.c(-j, j, short))];
    let sq = if r.n(3) == 0 { let (a, b) = (sq[2].0, sq[2].1); [(0.0, 0.0), (a, 0.0), (a, b), (0.0, b)] } else { sq };
    let h = r.c(0.5, 1.5, short) * s;
    let far = [0.0, 0.0, 5.0, 200.0][r.n(4)];
    let level = r.n(2) == 0;
    Draw { half: 10f64.powf(-6.0 + 4.0 * r.u()), sq, h, kind: r.n(7), op: r.n(5),
        base: (r.c(-far, far, short), r.c(-far, far, short), r.c(-far, far, short)),
        cut: (r.c(0.3, 0.7, short) * s, r.c(0.3, 0.7, short) * s, r.c(0.4, 0.6, short) * h, if level { 0.0 } else { r.c(-0.25, 0.25, short) }, if level { 0.0 } else { r.c(-0.25, 0.25, short) }),
        cut2: r.c(0.35, 0.65, short) * s,
        other: [r.c(0.2, 0.4, short) * s, r.c(0.6, 1.4, short) * s, r.c(0.25, 0.4, short) * s, r.c(0.6, 0.7, short) * s, r.c(0.3, 0.6, short) * h, r.c(0.8, 1.4, short) * h],
        short, turn: if r.n(2) == 0 { 0.0 } else { r.c(-0.7, 0.7, short) } }
}
fn run(d: &Draw, tol: Tol) -> Result<(), String> {
    use topo::test_support as fx;
    let k = B::from_f64;
    let budget = geom_core::SymBudget { max_terms: 4096, max_degree: 128 };
    let (out, _) = geom_core::sym::with_session_rules(budget, geom_core::SymRules::shipped(), || {
        let t = B::param_over(geom_core::ParamSymbol::new(0xe7), Interval::from_bounds(-d.half, d.half), -d.half, d.half);
        let zero = k(0.0);
        let (c, s) = if d.kind == 2 { (t + k(d.turn)).sin_cos() } else { k(d.turn).sin_cos() };
        let (s, c) = (c, s);
        let place = |x: B, y: B, z: B| {
            let (x, y) = if d.turn == 0.0 && d.kind != 2 { (x, y) } else { (x * c - y * s, x * s + y * c) };
            Point3::new(x + k(d.base.0) + if d.kind == 4 { t } else { zero }, y + k(d.base.1), z + k(d.base.2))
        };
        let prism = |sq: [(f64, f64); 4], z: (f64, f64), moves: bool, what: &str| {
            let mut body = Body::<B>::new();
            fx::prism_ops(&mut body, &sq, z, |x, y, zz| {
                let i = sq.iter().position(|&q| q == (x, y)).unwrap();
                let (mut bx, by, mut bz) = (k(x), k(y), k(zz));
                if moves && d.kind == 0 && i == 2 { bx = bx + t; }
                if moves && d.kind == 1 && (i == 1 || i == 2) { bx = bx + t; }
                if moves && d.kind == 3 && zz == z.1 { bz = bz + t; }
                place(bx, by, bz)
            }, fx::FaceGeometry::Certified, tol);
            fx::describe_as_intersections(&mut body, tol);
            fx::finished(what, body, tol)
        };
        let body = prism(d.sq, (0.0, d.h), true, "prism");
        let at = place(k(d.cut.0), k(d.cut.1), k(d.cut.2) + if d.kind == 5 { t } else { zero });
        let nx = if d.kind == 6 { k(d.cut.3) + t } else { k(d.cut.3) };
        let e = |e: &dyn core::fmt::Debug| format!("{e:?}").chars().take(420).collect::<String>();
        let cut = |b: &<B as topo::AtRestPolicy>::Finished, at, n| topo::split(b, &fx::split_plane(at, n, tol), tol);
        let other = || { let o = d.other; prism([(o[0], o[2]), (o[1], o[2]), (o[1], o[3]), (o[0], o[3])], (o[4], o[5]), false, "other") };
        match d.op {
            0 | 1 => {
                let r = cut(&body, at, Vec3::new(nx, k(d.cut.4), k(1.0))).map_err(|x| format!("split1 {}", e(&x)))?;
                if d.op == 1 {
                    let low = r.below.body().ok_or("no below")?;
                    let at = place(k(d.cut2), k(d.cut2), zero);
                    cut(low, at, Vec3::new(k(1.0), k(d.cut.4), nx)).map_err(|x| format!("split2 {}", e(&x)))?;
                }
            }
            2 => { topo::union(&body, &other(), tol).map_err(|x| format!("union {}", e(&x)))?; }
            3 => { topo::subtract(&body, &other(), tol).map_err(|x| format!("subtract {}", e(&x)))?; }
            _ => {
                let topo::BooleanResult::Body(u) = topo::subtract(&body, &other(), tol).map_err(|x| format!("subtract {}", e(&x)))? else { return Err("empty".into()) };
                cut(&u.body, at, Vec3::new(nx, k(d.cut.4), k(1.0))).map_err(|x| format!("sub+split {}", e(&x)))?;
            }
        }
        Ok(())
    });
    out
}
#[test]
fn rev_draws() {
    let seed: u64 = std::env::var("REV_SEED").unwrap().parse().unwrap();
    let count: usize = std::env::var("REV_COUNT").unwrap().parse().unwrap();
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..20 { r.u(); }
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness();
    for i in 0..count {
        let d = draw(&mut r);
        let got = std::panic::catch_unwind(|| run(&d, tol)).unwrap_or_else(|p| Err(format!("PANIC {}", p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(400).collect::<String>())));
        println!("RUN {seed} {i} op{} kind{} short{} half {:.1e} | {}", d.op, d.kind, d.short, d.half, got.err().unwrap_or("OK".into()));
    }
}
