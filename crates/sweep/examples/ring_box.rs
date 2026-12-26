//! REVIEW probe (PR 11263, never merged): a frame and a plug in its hole, flush
//! with a plate, over a box of one length, against its members.
//! `ring_box <half width>`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, SymRules, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support as st;
use topo::BooleanResult;
type P = (f64, f64);

fn cells<T: Decide + topo::AtRestPolicy>(b: &topo::Body<T>) -> String {
    let mut f: Vec<_> = b.faces().map(|(_, f)| (b.loop_vertices(f.outer).map_or(0, |v| v.len()), f.rings.len())).collect();
    f.sort_unstable();
    format!("{f:?} e{} v{} s{}", b.edges().count(), b.vertices().count(), b.solids().count())
}
/// What moves by `s`: 0 the plug along x, 1 the plug's corner along its side,
/// 2 the plate's top, 3 the plate's far side, 4 the plug's top.
fn run<T>(which: usize, base: f64, s: T, op: usize) -> (Result<String, String>, Recorded)
where
    T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes + geom_core::Bounds,
    T::Finished: std::ops::Deref<Target = topo::Body<T>>,
{
    let tol = Tol::witness();
    let c = T::from_f64;
    let s = c(base) + s;
    let at = |k: usize| if which == k { s } else { c(0.0) };
    let prism = |p: Vec<(T, T)>, z0: T, h: T| {
        let plane = st::sketch_from_axes(Point3::new(c(0.0), c(0.0), z0), Vec3::new(c(1.0), c(0.0), c(0.0)), Vec3::new(c(0.0), c(1.0), c(0.0)), tol);
        let l = bulge_loop(p.into_iter().map(|(x, y)| (Point2::new(x, y), T::zero())).collect());
        st::at_rest(&st::extruded(plane, vec![l], h, tol), tol)
    };
    let of = |p: &[P]| p.iter().map(|&(x, y)| (c(x), c(y))).collect::<Vec<_>>();
    let sq = |h: f64| vec![(h, 0.0), (0.0, h), (-h, 0.0), (0.0, -h)];
    let frame = Bracket::open();
    let r = (|| -> Result<String, String> {
        let say = |w: &str, e: topo::BooleanError| format!("{w}: {}", format!("{e:?}").chars().take(150).collect::<String>());
        let body = |w: &str, r| match r { Ok(BooleanResult::Body(b)) => Ok(b.body), Ok(BooleanResult::Empty) => Err("empty".to_owned()), Err(e) => Err(say(w, e)) };
        let f = body("frame", topo::subtract(&prism(of(&sq(2.0)), c(1.0), c(1.0)), &prism(of(&sq(1.5)), c(0.0), c(3.0)), tol))?;
        let mut plug = of(&[(0.75, 0.75), (-0.75, 0.75), (-0.75, -0.75), (0.75, -0.75)]);
        for p in &mut plug { p.0 = p.0 + at(0); }
        plug[0] = (plug[0].0 + at(1), plug[0].1 - at(1));
        let plug = prism(plug, c(1.0), c(1.0) + at(4));
        let lump = body("lump", topo::union(&f, &plug, tol))?;
        let w = c(3.0) + at(3);
        let plate = prism(vec![(c(-3.0), c(-3.0)), (w, c(-3.0)), (w, c(3.0)), (c(-3.0), c(3.0))], c(0.5), c(1.5) + at(2));
        let r = match op { 0 => topo::union(&lump, &plate, tol), 1 => topo::intersect(&lump, &plate, tol), 2 => topo::union(&plate, &lump, tol), _ => topo::intersect(&plate, &lump, tol) };
        body("op", r).map(|b| cells(&b))
    })();
    (r, frame.finish())
}
fn main() {
    let budget = SymBudget { max_terms: 64, max_degree: 8 };
    let signs = |r: &Recorded| r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>();
    let h: f64 = std::env::args().nth(1).unwrap().parse().unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    std::thread::scope(|sc| for which in 0..5 { std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(sc, move || {
        for base in [0.0, 1.5 * zero, -1.5 * zero] {
            for op in 0..4 {
                let members: Vec<_> = [-1.0, 0.0, 0.37, 1.0].iter().map(|s| run::<f64>(which, base, s * h, op)).collect();
                let said = std::panic::catch_unwind(|| geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
                    let s = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("s")), Interval::from_bounds(-h, h), -h, h);
                    let (got, rec) = run::<Sym<Interval>>(which, base, s, op);
                    let alike = signs(&rec) == signs(&members[1].1);
                    let ring = |r: &Recorded| r.verdicts.iter().filter(|v| format!("{:?}", v.predicate).contains("RingSide")).map(|v| v.sign).collect::<Vec<_>>();
                    let holds = got.is_ok() && alike && rec.escalations.is_empty();
                    let bad = holds && members.iter().any(|m| m.0 != got);
                    format!("{}box {} open {} alike {alike} ring {:?}/{:?}", if bad { "WRONG " } else if holds { "CERT " } else { "" }, got.as_ref().map_or_else(|e| format!("refuses {e}"), |_| "builds".into()), rec.escalations.len(), ring(&rec).len(), ring(&members[1].1).len())
                }).0);
                let m: Vec<_> = members.iter().map(|m| m.0.as_ref().map_or_else(|e| e.chars().take(60).collect::<String>(), |c| c[c.find('e').unwrap()..].to_owned())).collect();
                println!("which {which} base {base:e} ±{h:e} op {op}: {} | {m:?}", said.unwrap_or_else(|_| "PANIC".into()));
            }
        }
    }).unwrap(); });
}
