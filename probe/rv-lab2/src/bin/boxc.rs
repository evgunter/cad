//! Probe, never merged: a wide plate with two holes that stand on a square's side,
//! met with the square, over a box of one length, against its members: the whole
//! decision record, the cells and every contact record. `edge_box <half width>`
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
/// `pose`: 0 a hole and a wedge that ends on its edge, the wedge's end moves; 1 the same, both move along the side;
/// 2 the same, a far corner moves; 3 three holes on one side, the middle one moves; 4 holes on two sides, one moves;
/// 5 two holes that touch at a corner on the side, their far corner moves; 6 two wedges from below, one apex's place moves;
/// 7 as 6, one apex's height; 8 as 0 with the edge cut first (its record is read on its pieces), the wedge's height moves.
fn run<T>(pose: usize, base: f64, s: T, op: usize) -> (Result<String, String>, Recorded)
where
    T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes + geom_core::Bounds,
    T::Finished: std::ops::Deref<Target = topo::Body<T>>,
{
    let tol = Tol::witness();
    let c = T::from_f64;
    let s = c(base) + s;
    let z = c(0.0);
    let solid = |o: Point3<T>, u: Vec3<T>, v: Vec3<T>, p: Vec<(T, T)>, h: f64| {
        let l = bulge_loop(p.into_iter().map(|(x, y)| (Point2::new(x, y), T::zero())).collect());
        st::at_rest(&st::extruded(st::sketch_from_axes(o, u, v, tol), vec![l], c(h), tol), tol)
    };
    let up = |p: Vec<(T, T)>, z0: f64, h: f64| solid(Point3::new(z, z, c(z0)), Vec3::new(c(1.0), z, z), Vec3::new(z, c(1.0), z), p, h);
    let ax = |p: Vec<(T, T)>, x0: T, h: f64| solid(Point3::new(x0, z, z), Vec3::new(z, c(1.0), z), Vec3::new(z, z, c(1.0)), p, h);
    let f = |x: f64, y: f64| (c(x), c(y));
    let frame = Bracket::open();
    let r = (|| -> Result<String, String> {
        let body = |w: &str, r| match r { Ok(BooleanResult::Body(b)) => Ok(b), Ok(BooleanResult::Empty) => Err("empty".to_owned()), Err(e) => Err(format!("{w}: {}", format!("{e:?}").chars().take(170).collect::<String>())) };
        let plate = up(vec![f(0.0, 0.0), f(4.0, 0.0), f(4.0, 4.0), f(0.0, 4.0)], 0.0, 1.0);
        let tri = |x: T, y: f64, w: f64| up(vec![(x, z), (x + c(w), c(y)), (x - c(w), c(y))], -1.0, 3.0);
        let mut tools: Vec<_> = match pose {
            0 | 1 | 2 | 8 => {
                let m = if pose == 1 { s } else { z };
                let e = if pose == 0 { s } else { z };
                let k = if pose == 2 { s } else { z };
                let hz = if pose == 8 { s } else { z };
                let v = up(vec![(c(1.5) + m, z), (c(3.0) + k, c(0.5)), f(2.0, 1.5)], -1.0, 3.0);
                let w = ax(vec![(z, c(0.5) + hz), (c(1.0), c(0.25) + hz), (c(1.0), c(0.75) + hz)], c(0.5) + m + e, 1.0);
                vec![v, w]
            }
            3 => vec![tri(c(1.0), 1.0, 0.25), tri(c(2.0) + s, 1.0, 0.25), tri(c(3.0), 1.0, 0.25)],
            4 => vec![tri(c(1.0), 1.0, 0.25), tri(c(2.0), 1.0, 0.25), up(vec![(z, c(2.0) + s), (c(1.0), c(1.75) + s), (c(1.0), c(2.25) + s)], -1.0, 3.0)],
            5 => vec![up(vec![f(2.0, 0.0), (c(1.75) + s, c(1.0)), f(1.0, 1.0)], -1.0, 3.0), up(vec![f(2.0, 0.0), f(3.0, 1.0), f(2.25, 1.0)], -1.0, 3.0)],
            _ => { let (y, h) = if pose == 6 { (s, z) } else { (z, s) }; vec![ax(vec![(c(1.0) + y, c(1.0) + h), f(0.8, -0.5), f(1.2, -0.5)], c(-1.0), 6.0), ax(vec![f(3.0, 1.0), f(2.8, -0.5), f(3.2, -0.5)], c(-1.0), 6.0)] }
        };
        if op % 2 == 1 { tools.reverse(); }
        let out = if op / 2 == 0 {
            // one after the other
            let mut it = tools.iter(); let mut p = body("cut0", topo::subtract(&plate, it.next().unwrap(), tol))?;
            for t in it { p = body("cut", topo::subtract(&p.body, t, tol))?; }
            p
        } else {
            let mut it = tools.iter(); let first = it.next().unwrap(); let mut t = body("u", topo::union(first, it.next().unwrap(), tol))?;
            for x in it { t = body("u", topo::union(&t.body, x, tol))?; }
            body("less", topo::subtract(&plate, &t.body, tol))?
        };
        Ok(format!("{} contacts {:?}", cells(&out.body), out.contacts().rows().iter().map(|r| (r.record.cells(), r.cites.iter().collect::<Vec<_>>())).collect::<Vec<_>>()))
    })();
    (r, frame.finish())
}
fn main() {
    let budget = SymBudget { max_terms: 64, max_degree: 8 };
    let signs = |r: &Recorded| r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>();
    let h: f64 = std::env::args().nth(1).unwrap().parse().unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    std::thread::scope(|sc| for which in [0usize,1,2,8] { std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(sc, move || {
        for base in [0.0, 1.5 * zero, 3e-3] {
            for op in 0..4 {
                let members: Vec<_> = [-1.0, 0.0, 0.37, -0.713, 0.0091, 1.0].iter().map(|s| run::<f64>(which, base, s * h, op)).collect();
                let said = std::panic::catch_unwind(|| geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
                    let s = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("s")), Interval::from_bounds(-h, h), -h, h);
                    let (got, rec) = run::<Sym<Interval>>(which, base, s, op);
                    let alike = signs(&rec) == signs(&members[1].1);
                    let ring = |r: &Recorded| r.verdicts.clone();
                    let holds = got.is_ok() && alike && rec.escalations.is_empty();
                    let bad = holds && members.iter().any(|m| m.0 != got);
                    format!("{}box {} open {} alike {alike} decisions {}/{}", if bad { "WRONG " } else if holds { "CERT " } else { "" }, got.as_ref().map_or_else(|e| format!("refuses {e}"), |_| "builds".into()), rec.escalations.len(), ring(&rec).len(), ring(&members[1].1).len())
                }).0);
                let m: Vec<_> = members.iter().map(|m| m.0.as_ref().map_or_else(|e| e.chars().take(60).collect::<String>(), |c| c[c.find('e').unwrap()..].chars().take(60).collect())).collect();
                println!("which {which} base {base:e} ±{h:e} op {op}: {} | {m:?}", said.unwrap_or_else(|_| "PANIC".into()));
            }
        }
    }).unwrap(); });
}
