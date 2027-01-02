//! Probe, never merged: rings on curved walls beside a cut, a box against its members.
#![allow(clippy::all, missing_docs)]
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, Tol, Vec3};
use sweep::test_support as st;
pub type X = Sym<Interval>;
pub struct R(pub u64);
impl R {
    pub fn n(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb); z ^ (z >> 31) }
    pub fn of<T: Copy>(&mut self, xs: &[T]) -> T { xs[(self.n() % xs.len() as u64) as usize] }
    pub fn f(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * ((self.n() >> 11) as f64 / (1u64 << 53) as f64) }
}
pub fn tol() -> Tol { Tol::witness() }
#[derive(Clone, Copy, Debug)]
pub enum Wall { Rod(f64), Cone, Ball, BallY, Torus, Loft }
/// A hole along +x from x = 0.3: its centre (y, z), half size, sides (0 = two arcs, 1 = four arcs), turn.
#[derive(Clone, Copy, Debug)]
pub struct Hole { pub at: (f64, f64), pub r: f64, pub n: usize, pub turn: f64, pub back: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op { Less, Meet, Split, Wedge }
#[derive(Clone, Copy, Debug)]
pub enum Moves { Cut, HoleUp, HoleSize, HoleSide }
#[derive(Clone, Debug)]
pub struct Scene { pub wall: Wall, pub holes: Vec<Hole>, pub normal: (f64, f64, f64), pub off: f64, pub op: Op, pub moves: Moves }
pub struct Got { pub what: Result<String, String>, pub vol: f64, pub log: Recorded, pub stage: usize }
pub trait S: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes + Bounds {}
impl<T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes + Bounds> S for T {}
pub fn sn(x: f64) -> f64 { (x * 1073741824.0).round() / 1073741824.0 }
fn p2<T: S>(x: f64, y: f64) -> Point2<T> { Point2::new(T::from_f64(x), T::from_f64(y)) }
fn wall<T: S>(w: Wall) -> T::Finished {
    let k = T::from_f64; let t = tol();
    let b = match w {
        Wall::Rod(a) => { let v = (0..4).map(|i| { let g = a + core::f64::consts::FRAC_PI_2 * i as f64; (p2(g.cos(), g.sin()), k((core::f64::consts::PI / 8.0).tan())) }).collect(); st::prism_at::<T>(v, k(-1.0), k(2.0), t) }
        // turned about y
        Wall::Cone => st::revolved_about_y_at::<T>(vec![(p2(0.0, -1.0), k(0.0)), (p2(1.25, -1.0), k(0.0)), (p2(0.75, 1.0), k(0.0)), (p2(0.0, 1.0), k(0.0))], sweep::Revolution::Full, t),
        Wall::Ball => st::ball_poled_z_at::<T>(k(1.0), Vec3::new(k(0.0), k(0.0), k(0.0)), t),
        Wall::BallY => st::ball_poled_y::<T>(k(1.0), Vec3::new(k(0.0), k(0.0), k(0.0)), t),
        Wall::Torus => { let b = (core::f64::consts::PI / 8.0).tan(); st::revolved_about_y_at::<T>(vec![(p2(1.0, -0.5), k(b)), (p2(1.5, 0.0), k(b)), (p2(1.0, 0.5), k(b)), (p2(0.5, 0.0), k(b))], sweep::Revolution::Full, t) }
        Wall::Loft => {
            let q = |s: f64| { let v = (0..4).map(|i| { let g = 0.4 + core::f64::consts::FRAC_PI_2 * i as f64; (Point2::new(s * g.cos(), s * g.sin()), 0.35) }).collect::<Vec<_>>(); vec![profile::test_support::bulge_loop(v)] };
            let secs = [q(1.0), q(0.9), q(1.0)];
            let b = st::loft_body_construction::<T>(&st::lift_sections::<T>(&secs), &st::lift_places::<T>(&st::stacked_at(&[-1.0, 0.0, 1.0]), t), &sweep::LoftMatch::InOrder, 2, t);
            match b { Ok(b) => b.body, Err(e) => panic!("loft {e:?}") }
        }
    };
    topo::test_support::finished("wall", b, t)
}
fn hole<T: S>(h: Hole, up: T, side: T, size: T) -> T::Finished {
    let k = T::from_f64; let z = k(0.0);
    if h.n == 9 { let x = if h.back { -1.0 } else { 1.0 }; let m = unit((x, h.at.0, h.at.1)); let mv = Vec3::new(k(m[0]), k(m[1]), k(m[2])); let d = k((1.0 - h.r * h.r).sqrt()) - size + up + side;
        let c = unit((-m[1], m[0], 0.0)); let w = [m[1] * c[2] - m[2] * c[1], m[2] * c[0] - m[0] * c[2], m[0] * c[1] - m[1] * c[0]];
        let v = |a: [f64; 3]| Vec3::new(k(a[0]), k(a[1]), k(a[2])); let l = profile::test_support::bulge_loop([(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)].map(|(x, y)| (p2::<T>(x, y), k(0.0))).to_vec());
        return topo::test_support::finished("cap", st::extruded(st::sketch_from_axes(Point3::new(mv.x * d, mv.y * d, mv.z * d), v(c), v(w), tol()), vec![l], k(2.0), tol()), tol()); }
    if h.n == 8 { return sector::<T>(h, up, side, size); }
    let (n, bulge) = match h.n { 0 => (2, 1.0), 1 => (4, (core::f64::consts::PI / 8.0).tan()), n => (n, 0.0) };
    let v = (0..n).map(|i| { let g = h.turn + core::f64::consts::TAU * i as f64 / n as f64; let sz = |c: f64| size * k(sn(c)); let (x, y) = (sn(h.at.0) + sn(h.r * g.cos()), sn(h.at.1) + sn(h.r * g.sin())); (Point2::new(k(x) + side + sz(g.cos()), k(y) + up + sz(g.sin())), k(bulge)) }).collect();
    let l = profile::test_support::bulge_loop(v);
    let x0 = if h.back { -3.0 } else { 0.1 };
    let b = st::extruded(st::sketch_from_axes(Point3::new(k(x0), z, z), Vec3::new(z, k(1.0), z), Vec3::new(z, z, k(1.0)), tol()), vec![l], k(if h.back { 2.9 } else { 2.9 }), tol());
    topo::test_support::finished("hole", b, tol())
}
fn sector<T: S>(h: Hole, up: T, side: T, size: T) -> T::Finished {
    let k = T::from_f64; let t = |x: f64| if h.back { -x } else { x }; let (a, b) = (h.at.1 - h.r, h.at.1 + h.r);
    let v = [(0.2, a), (3.0, a), (3.0, b), (0.2, b)].map(|(x, m)| (Point2::new(k(x) * (k(sn(m)) + side), k(t(x))), k(0.0))).to_vec(); // u = z, v = x, n = y
    let z = k(0.0); let v = if h.back { v.into_iter().rev().collect() } else { v };
    let l = profile::test_support::bulge_loop(v);
    let b = st::extruded(st::sketch_from_axes(Point3::new(z, k(sn(h.at.0 - h.r)) + up, z), Vec3::new(z, z, k(1.0)), Vec3::new(k(1.0), z, z), tol()), vec![l], k(2.0 * sn(h.r)) + size, tol());
    topo::test_support::finished("sector", b, tol())
}
fn unit(n: (f64, f64, f64)) -> [f64; 3] { let l = (n.0 * n.0 + n.1 * n.1 + n.2 * n.2).sqrt(); [n.0 / l, n.1 / l, n.2 / l] }
pub fn cells<T: S>(b: &topo::Body<T>) -> String {
    let mut f: Vec<_> = b.faces().map(|(_, f)| (b.loop_vertices(f.outer).map_or(0, |v| v.len()), f.rings.iter().map(|&r| b.loop_vertices(r).map_or(0, |v| v.len())).collect::<Vec<_>>())).collect();
    f.sort_unstable(); format!("{f:?} e{} v{}", b.edges().count(), b.vertices().count())
}
pub fn run<T: S>(sc: &Scene, s: T, vol: &dyn Fn(&T::Finished) -> f64) -> Got where T::Finished: std::ops::Deref<Target = topo::Body<T>> {
    let k = T::from_f64; let z = k(0.0); let t = tol();
    let mut stage = 0; let mut v = 0.0; let mut log = None;
    let mut open = Some(Bracket::open());
    let mut body = wall::<T>(sc.wall);
    let (mut up, mut side, mut size, mut cut) = (z, z, z, z);
    match sc.moves { Moves::Cut => cut = s, Moves::HoleUp => up = s, Moves::HoleSide => side = s, Moves::HoleSize => size = s }
    let e4 = |e: String| { let mut o = String::new(); let mut l = ' '; for c in e.chars() { let c = if c.is_ascii_digit() { '#' } else { c }; if !(c == '#' && l == '#') { o.push(c); } l = c; if o.len() > 260 { break } } o };
    let what = (|| {
        for (i, &h) in sc.holes.iter().enumerate() {
            let m = |x: T| if i == 0 { x } else { z };
            body = match topo::subtract(&body, &hole::<T>(h, m(up), m(side), m(size)), t) { Ok(topo::BooleanResult::Body(b)) => b.body, Ok(_) => return Err("empty".to_owned()), Err(e) => return Err(e4(format!("{e:?}"))) };
        }
        stage = 1;
        let n = unit(sc.normal); let nv = Vec3::new(k(n[0]), k(n[1]), k(n[2]));
        let o = k(sc.off) + cut; let at = Point3::new(nv.x * o, nv.y * o, nv.z * o);
        let a = if n[0].abs() > 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
        let c = [n[1] * a[2] - n[2] * a[1], n[2] * a[0] - n[0] * a[2], n[0] * a[1] - n[1] * a[0]]; let u = unit((c[0], c[1], c[2]));
        let w = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]];
        let (uv, wv) = (Vec3::new(k(u[0]), k(u[1]), k(u[2])), Vec3::new(k(w[0]), k(w[1]), k(w[2])));
        let slab = |far: f64| { let l = profile::test_support::bulge_loop([(-far, -4.0), (far, -4.0), (far, 4.0), (-far, 4.0)].map(|(x, y)| (p2::<T>(x, y), k(0.0))).to_vec()); topo::test_support::finished("cut", st::extruded(st::sketch_from_axes(at, uv, wv, t), vec![l], k(4.0), t), t) };
        if sc.op != Op::Split { let tool = slab(if sc.op == Op::Wedge { 0.5 } else { 4.0 });
            if let Some(b) = open.take() { b.finish(); } open = Some(Bracket::open());
            let r = if sc.op == Op::Meet { topo::intersect(&body, &tool, t) } else { topo::subtract(&body, &tool, t) };
            match r { Ok(topo::BooleanResult::Body(b)) => { stage = 2; log = open.take().map(|b| b.finish()); v = vol(&b.body); Ok(cells::<T>(&b.body)) } Ok(_) => Err("empty".into()), Err(e) => Err(e4(format!("{e:?}"))) }
        } else {
            let normal = geom_core::UnitVec3::along(nv); let plane = topo::SplitPlane { origin: at, normal };
            if let Some(b) = open.take() { b.finish(); } open = Some(Bracket::open());
            match topo::split(&body, &plane, t) { Ok(r) => { stage = 2; log = open.take().map(|b| b.finish()); let mut c = String::new(); for p in [&r.above, &r.below] { if let topo::SplitPart::Body(b) = p { v = v * 3.0 + vol(b); c += &cells::<T>(b); } c.push('/'); } Ok(c) } Err(e) => Err(e4(format!("{e:?}"))) }
        }
    })();
    Got { what, vol: v, log: log.unwrap_or_else(|| open.take().unwrap().finish()), stage }
}
pub fn member(sc: &Scene, s: f64) -> Result<Got, String> {
    let vol = |b: &topo::AtRestBody<f64>| topo::mass_properties(b, tol(), topo::test_support::resolution(1e-4)).map_or(-1.0, |m| match m.met() { Ok(m) => m.volume, Err(_) => -2.0 });
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run::<f64>(sc, s, &vol))).map_err(why)
}
fn why(e: Box<dyn std::any::Any + Send>) -> String { let s = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default(); format!("PANIC {}", s.chars().take(200).collect::<String>()) }
pub fn boxed(sc: &Scene, lo: f64, hi: f64) -> Result<Got, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| geom_core::sym::with_session(SymBudget { max_terms: 256, max_degree: 32 }, || {
        let y = ParamSymbol::new(test_utils::symbol_id("rv12000")); run::<X>(sc, Sym::param_over(y, Interval::from_bounds(lo, hi), lo, hi), &|_| 0.0)
    }).0)).map_err(why)
}
/// The ring's side's answers in a record, curved walls only.
pub fn sides(log: &Recorded) -> String {
    let mut o = String::new(); let mut it = log.verdicts.iter().peekable();
    while let Some(v) = it.next() { let p = v.predicate.to_string(); if p.contains("RingPathRead::RingSide") { o.push(match format!("{:?}", v.sign).as_str() { "Negative" => 'i', "Positive" => 'o', _ => { match it.peek().map(|v| format!("{:?}", v.sign)).as_deref() { Some("Negative") => 'U', Some("Positive") => 'T', _ => '?' } } }) } }
    o
}
pub fn draw(seed: u64) -> (Scene, f64, f64) {
    let mut r = R(seed.wrapping_mul(0x1234_5678_9abc_def1)); let eps = tol().eps();
    let wall = r.of(&[Wall::Rod(0.4), Wall::Rod(-core::f64::consts::FRAC_PI_4), Wall::Rod(0.0), Wall::Cone, Wall::Cone, Wall::Ball, Wall::Ball, Wall::BallY, Wall::Torus, Wall::Loft]);
    let nh = r.of(&[1, 1, 2, 3]); let mut holes = vec![];
    let slots = [(-0.3, -0.25), (0.3, 0.2), (0.0, 0.0), (-0.3, 0.25), (0.28, -0.3), (0.0, 0.33)]; let s0 = (r.n() % 6) as usize;
    for i in 0..nh { let at = slots[(s0 + i) % 6]; let q = 0.7853981633974483; let ball = matches!(wall, Wall::Ball | Wall::BallY); let turned = matches!(wall, Wall::Cone | Wall::Torus); let n = if turned { 8 } else if ball { r.of(&[9, 9, 9, 4, 3]) } else { r.of(&[3, 4, 4, 4, 4, 5]) }; let turn = match n { 4 => r.of(&[q, q, q, 0.0, 0.3]), 3 => r.of(&[0.0, 2.0 * q, -2.0 * q]), _ => r.of(&[0.0, 0.3]) }; holes.push(Hole { at, r: r.of(&[0.08, 0.1, 0.13]), n, turn, back: r.of(&[false, false, false, true]) }); }
    let normal = r.of(&[(0.0, 0.0, 1.0), (0.0, 0.0, 1.0), (0.0, 1.0, 0.0), (0.0, 0.0, -1.0), (0.0, -1.0, 0.0), (0.0, 0.3, 1.0), (0.4, 0.2, 1.0), (0.6, 1.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 1.0)]);
    // How far the first hole reaches along the normal: a cut there, about there, clear, or anywhere.
    let h = holes[0]; let u = unit(normal); let c = u[1] * h.at.0 + u[2] * h.at.1;
    let normal = if matches!(wall, Wall::Cone | Wall::Torus) { r.of(&[(0.0, 1.0, 0.0), (0.0, 1.0, 0.0), (0.0, -1.0, 0.0), (0.0, 0.0, 1.0)]) } else { normal }; let u = unit(normal); let c = u[1] * h.at.0 + u[2] * h.at.1;
    let reach = match h.n { 8 => if u[1] != 0.0 { sn(h.r) + (sn(h.at.0 - h.r) - (h.at.0 - h.r)) * u[1] } else { -c } 9 => { let m = unit((if h.back { -1.0 } else { 1.0 }, h.at.0, h.at.1)); let a = m[0] * u[0] + m[1] * u[1] + m[2] * u[2]; (1.0 - h.r * h.r).sqrt() * a + h.r * (1.0 - a * a).sqrt() - c } 0 | 1 => h.r * (u[1] * u[1] + u[2] * u[2]).sqrt(), n => (0..n).map(|i| { let g = h.turn + core::f64::consts::TAU * i as f64 / n as f64; h.r * (u[1] * g.cos() + u[2] * g.sin()) }).fold(f64::MIN, f64::max) };
    let far = r.of(&[0.0, 0.0, 0.0, 3.0 * eps, 30.0 * eps, -3.0 * eps, 1e-5, 0.01, 0.03, 0.03, 0.05, 0.1]);
    let off = if u[0] > 0.9 { r.of(&[0.0, 0.2, 0.5]) } else { c + reach + far + if r.of(&[true, false, false, false]) { -2.0 * reach } else { 0.0 } };
    let op = if matches!(wall, Wall::Ball | Wall::BallY) { r.of(&[Op::Less, Op::Meet, Op::Wedge]) } else { r.of(&[Op::Less, Op::Meet, Op::Split, Op::Split, Op::Wedge]) };
    let moves = r.of(&[Moves::Cut, Moves::Cut, Moves::Cut, Moves::Cut, Moves::Cut, Moves::Cut, Moves::Cut, Moves::HoleUp, Moves::HoleSize, Moves::HoleSide]);
    let half = r.of(&[0.4 * eps, 5.0 * eps, 100.0 * eps, 1e3 * eps, 1e4 * eps, 1e-4]); let mid = r.of(&[0.0, 0.0, half, -half]);
    (Scene { wall, holes, normal, off, op, moves }, mid - half, mid + half)
}
