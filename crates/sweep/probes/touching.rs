#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic, dead_code)]
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use geom_core::k_stats::{Bracket, Role};
use geom_core::sym::with_session_rules;
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point2, Sym, SymBudget, SymRules, Tol};
use sweep::test_support::{prism_at, try_revolved_about_y_at};
use topo::AtRestPolicy;
type S = Sym<Interval>;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.next() % of.len() as u64) as usize]
    }
    fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }
}


/// Which number of a body the box moves.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Moves { None, Corner(usize, bool), Base, Height, Slide(bool) }
/// A prism over lattice corners with bulges, or a turned ball or drum.
#[derive(Clone, Debug)]
enum Shape { Prism { verts: Vec<(f64, f64, f64)>, z0: f64, h: f64 }, Ball { c: (f64, f64, f64), r: f64 } }
#[derive(Clone, Debug)]
struct Body { shape: Shape, moves: Moves }
#[derive(Clone, Debug)]
struct Case { a: Body, b: Body, half: f64, op: u8 }
trait Take: Decide + AtRestPolicy + Bounds {}
impl Take for f64 {}
impl Take for S {}
fn build<T: Take>(b: &Body, v: T, tol: Tol) -> Option<Arc<T::Finished>> {
    let k = T::from_f64;
    let body = match &b.shape {
        Shape::Prism { verts, z0, h } => {
            let verts = verts.iter().enumerate().map(|(i, &(x, y, bulge))| {
                let (mut x, mut y) = (k(x), k(y));
                match b.moves {
                    Moves::Corner(at, true) if at == i => x = x + v,
                    Moves::Corner(at, false) if at == i => y = y + v,
                    Moves::Slide(true) => x = x + v,
                    Moves::Slide(false) => y = y + v,
                    _ => {}
                }
                (Point2::new(x, y), k(bulge))
            }).collect();
            let z0 = if b.moves == Moves::Base { k(*z0) + v } else { k(*z0) };
            let h = if b.moves == Moves::Height { k(*h) + v } else { k(*h) };
            prism_at(verts, z0, h, tol)
        }
        Shape::Ball { c, r } => {
            let verts = vec![(Point2::new(k(0.0), k(-r)), k(1.0)), (Point2::new(k(0.0), k(*r)), k(0.0))];
            let ball = try_revolved_about_y_at(verts, sweep::Revolution::Full, tol).ok()?;
            let (mut x, y, mut z) = (k(c.0), k(c.1), k(c.2));
            match b.moves { Moves::Slide(true) => x = x + v, Moves::Base | Moves::Height => z = z + v, _ => {} }
            let by = geom_core::RigidMotion::translation(geom_core::Vec3::new(x, y, z)).ok()?;
            topo::transform_rigid(&ball, &by).ok()?
        }
    };
    let leaf = T::leaf(topo::Built::of(body), tol).ok()?;
    topo::take::<T>(&Arc::new(leaf), tol).ok()
}
struct Rec { verdicts: Vec<String>, whole: Vec<String>, open: usize, out: String, body: String, glued: Vec<String> }
fn run<T: Take>(c: &Case, v: T) -> Option<Rec> {
    let tol = Tol::witness();
    let (a, b) = (build::<T>(&c.a, v, tol)?, build::<T>(&c.b, v, tol)?); let (a, b): (&T::Finished, &T::Finished) = (&a, &b);
    let _ = topo::glued_probe_take();
    let bracket = Bracket::open();
    let built = match c.op { 0 => topo::union(a, b, tol), 1 => topo::subtract(a, b, tol), _ => topo::intersect(a, b, tol) };
    let record = bracket.finish();
    let glued = topo::glued_probe_take();
    let body = match &built { Ok(topo::BooleanResult::Body(b)) => format!("{:?} rows {:?} contacts {:?} glue verdicts {}", b.kind, b.coincidences, b.contacts(), b.verdicts.len()), Ok(_) => "empty".into(), Err(e) => format!("{e:?}") };
    let out = match &built {
        Ok(topo::BooleanResult::Body(b)) => format!("body {}f {}e {}v", b.body.faces().count(), b.body.edges().count(), b.body.vertices().count()),
        Ok(_) => "body none".into(),
        Err(e) => format!("{e:?}").chars().take_while(|c| c.is_alphanumeric()).collect(),
    };
    let mut whole = Vec::new();
    let mut marks = record.marks.iter().filter(|m| m.candidate().is_some()).peekable();
    let mut verdicts = Vec::new();
    for (i, v) in record.verdicts.iter().enumerate() {
        while let Some(m) = marks.next_if(|m| m.before <= i) { whole.push(format!("{:?} {:?}", m.site, m.item)); }
        if v.role == Role::Choice { let s = format!("{} {:?}", v.predicate, v.sign); whole.push(s.clone()); verdicts.push(s); }
    }
    whole.extend(marks.map(|m| format!("{:?} {:?}", m.site, m.item)));
    Some(Rec { verdicts, whole, open: record.escalations.len(), out, body, glued })
}
fn over(c: &Case) -> Option<Rec> {
    with_session_rules(SymBudget { max_terms: 4096, max_degree: 128 }, SymRules::shipped(), || {
        run::<S>(c, Sym::param_over(ParamSymbol::new(0xd1), Interval::from_bounds(-c.half, c.half), -c.half, c.half))
    }).0
}
const GRID: [f64; 5] = [0.0, 0.5, 1.0, 1.5, 2.0];
fn prism(r: &mut Rng, round: bool) -> Shape {
    let (i, j) = ((r.next() % 4) as usize, (r.next() % 4) as usize);
    let (x0, x1) = (GRID[i], GRID[i + 1 + (r.next() as usize % (4 - i))]);
    let (y0, y1) = (GRID[j], GRID[j + 1 + (r.next() as usize % (4 - j))]);
    let k = (r.next() % 4) as usize;
    let (z0, z1) = (GRID[k], GRID[k + 1 + (r.next() as usize % (4 - k))]);
    let verts = if round {
        let rad = 0.5 * (x1 - x0).min(y1 - y0); let (cx, cy) = (0.5 * (x0 + x1), 0.5 * (y0 + y1));
        let q = (core::f64::consts::PI / 8.0).tan();
        vec![(cx + rad, cy, q), (cx, cy + rad, q), (cx - rad, cy, q), (cx, cy - rad, q)]
    } else {
        let mut v = vec![(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)];
        if r.chance(0.2) { v.remove((r.next() % 4) as usize); }
        v
    };
    Shape::Prism { verts, z0, h: z1 - z0 }
}
fn case(seed: u64) -> Case {
    let r = &mut Rng(seed);
    let shape = |r: &mut Rng| if r.chance(0.6) { prism(r, false) } else if r.chance(0.6) { prism(r, true) } else {
        Shape::Ball { c: (r.pick(&GRID), r.pick(&GRID), r.pick(&GRID)), r: r.pick(&[0.25, 0.5, 0.5, 1.0]) } };
    let (a, b) = (shape(r), shape(r));
    let moves = |r: &mut Rng, s: &Shape| match s {
        Shape::Prism { verts, .. } if verts[0].2 == 0.0 => match r.next() % 6 { 0 => Moves::Base, 1 => Moves::Height, 2 => Moves::Slide(r.chance(0.5)), _ => Moves::Corner((r.next() % verts.len() as u64) as usize, r.chance(0.5)) },
        Shape::Prism { .. } => r.pick(&[Moves::Base, Moves::Height, Moves::Slide(true), Moves::Slide(false)]),
        Shape::Ball { .. } => r.pick(&[Moves::Slide(true), Moves::Base]),
    };
    let first = r.chance(0.5);
    let (ma, mb) = if first { (moves(r, &a), Moves::None) } else { (Moves::None, moves(r, &b)) };
    Case { a: Body { shape: a, moves: ma }, b: Body { shape: b, moves: mb }, half: 10f64.powf(-r.range(2.0, 7.0)), op: (r.next() % 3) as u8 }
}

#[test]
fn glued() {
    std::panic::set_hook(Box::new(|_| {}));
    let seed: u64 = std::env::var("SEED").unwrap().parse().unwrap();
    let c = case(seed);
    if std::env::var("SHOW").is_ok() { println!("{c:?}"); }
    for d in [0.0, c.half, -c.half] {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run::<f64>(&c, d)));
        match r { Err(_) => println!("AT {d:e} panics"), Ok(None) => println!("AT {d:e} no operand"),
            Ok(Some(r)) => { println!("AT {d:e} {} open {} verdicts {}", r.out, r.open, r.verdicts.len()); println!("BODY {}", r.body); for g in r.glued { println!("GLUED {g}"); } } }
    }
    let over = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| over(&c)));
    if let Ok(Some(leaf)) = over {
        let same = [0.0, c.half, -c.half].map(|d| run::<f64>(&c, d).map(|m| m.verdicts == leaf.verdicts && m.open == 0));
        println!("LEAF {} open {} equal to nominal, high, low: {same:?}", leaf.out, leaf.open);
    }
}
