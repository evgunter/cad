#![allow(warnings)]
use std::sync::Arc;
use std::io::Write as _;
use geom_core::k_stats::{Bracket, Role, Verdict, Mark, CandidateRead};
use geom_core::sym::with_session_rules;
use geom_core::{Affine3, Bounds, Decide, Interval, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, SymRules, Tol, Vec3};
use sweep::test_support::{prism_at, try_revolved_about_y_at};
use topo::{AtRestPolicy, BooleanResult};
type S = Sym<Interval>;
struct R(u64);
impl R {
    fn w(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15); let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb); z ^ (z >> 31) }
    fn u(&mut self) -> f64 { (self.w() >> 11) as f64 / (1u64 << 53) as f64 }
    fn n(&mut self, n: usize) -> usize { (self.w() % n as u64) as usize }
    fn p<X: Copy>(&mut self, x: &[X]) -> X { x[self.n(x.len())] }
}
/// Which number moves with the box: (vertex, coord) / base / height / slide axis.
#[derive(Clone, Copy, Debug, PartialEq)]
enum M { No, Vx(usize, usize), Base, Height, Slide(usize) }
#[derive(Clone, Debug)]
enum Sh {
    /// profile verts (x, y, bulge), z0, h; turned: extrusion axis along +x after a turn.
    Pr { v: Vec<(f64, f64, f64)>, z0: f64, h: f64 },
    /// verts revolved about y.
    Rv { v: Vec<(f64, f64, f64)>, dy: f64, turn: Option<f64> },
}
#[derive(Clone, Debug)]
struct Bd { s: Sh, m: M, lay: bool }
#[derive(Clone, Debug)]
struct Case { a: Bd, b: Bd, half: f64 }
trait Take: Decide + AtRestPolicy + Bounds {}
impl Take for f64 {} impl Take for S {} impl Take for Interval {}
fn build<T: Take>(b: &Bd, p: T, tol: Tol) -> Option<Arc<T::Finished>> {
    let k = T::from_f64;
    let verts = |v: &Vec<(f64, f64, f64)>| v.iter().enumerate().map(|(i, &(x, y, g))| {
        let (mut x, mut y) = (k(x), k(y));
        match b.m { M::Vx(j, 0) if i == j => x = x + p, M::Vx(j, _) if i == j => y = y + p, M::Slide(0) if matches!(b.s, Sh::Pr{..}) => x = x + p, M::Slide(1) if matches!(b.s, Sh::Pr{..}) => y = y + p, _ => {} }
        (Point2::new(x, y), k(g)) }).collect::<Vec<_>>();
    let mut body = match &b.s {
        Sh::Pr { v, z0, h } => {
            let z = if b.m == M::Base { k(*z0) + p } else { k(*z0) };
            let h = if b.m == M::Height { k(*h) + p } else { k(*h) };
            prism_at(verts(v), z, h, tol)
        }
        Sh::Rv { v, dy, turn } => {
            let rev = match turn { None => sweep::Revolution::Full, Some(a) => sweep::Revolution::Partial(k(*a)) };
            let r = try_revolved_about_y_at(verts(v), rev, tol).ok()?;
            let mut y = k(*dy); if matches!(b.m, M::Slide(_)) { y = y + p; }
            topo::transform_rigid(&r, &geom_core::RigidMotion::translation(Vec3::new(k(0.0), y, k(0.0))).ok()?).ok()?
        }
    };
    if b.lay {
        // (x,y,z) -> (z,x,y): the extrusion axis along +x, exactly
        let o = Point3::new(k(0.), k(0.), k(0.));
        let f = geom_core::RigidMotion::axes_yz(o);
        body = topo::transform_rigid(&body, &f).ok()?;
    }
    let leaf = T::leaf(topo::Built::of(body), tol).ok()?;
    topo::take::<T>(&Arc::new(leaf), tol).ok()
}
struct Out { verdicts: Vec<Verdict>, marks: Vec<Mark>, open: usize, key: String, vol: Option<f64>, stands: usize, why: String }
fn run<T: Take>(c: &Case, op: usize, p: T, look: impl Fn(&topo::BooleanBody<T>) -> (bool, Option<f64>)) -> Option<Out> {
    let tol = Tol::witness();
    let (a, b) = (build::<T>(&c.a, p, tol)?, build::<T>(&c.b, p, tol)?);
    let (a, b): (&T::Finished, &T::Finished) = (&a, &b);
    let br = Bracket::open();
    let got = match op { 0 => topo::union(a, b, tol), 1 => topo::union(b, a, tol), 2 => topo::intersect(a, b, tol), 3 => topo::intersect(b, a, tol), 4 => topo::subtract(a, b, tol), _ => topo::subtract(b, a, tol) };
    let rec = br.finish();
    let stands = rec.marks.iter().filter(|m| m.site.name == "bool_glue_pairs" && matches!(m.candidate(), Some((CandidateRead::Stands, _)))).count();
    let (key, v, why) = match &got {
        Ok(BooleanResult::Body(b)) => { let (ok, v) = look(b);
            (format!("body {} {} {} rest={}", b.body.faces().count(), b.body.edges().count(), b.body.vertices().count(), ok), v, String::new()) }
        Ok(_) => ("empty".into(), Some(0.0), String::new()),
        Err(e) => { let s = format!("{e:?}"); (format!("ERR {}", s.chars().take_while(|c| c.is_alphanumeric()).collect::<String>()), None, s.chars().take(300).collect()) }
    };
    Some(Out { open: rec.escalations.len(), verdicts: rec.verdicts.into_iter().filter(|v| v.role == Role::Choice).collect(), marks: rec.marks, key, vol: v, stands, why })
}
fn fvol(b: &topo::BooleanBody<f64>) -> (bool, Option<f64>) { let tol = Tol::witness(); (topo::validate_pseudomanifold(&b.body, b.contacts(), tol).is_ok(), topo::mass_properties(&b.body, tol, topo::test_support::pinned_resolution(tol)).ok().map(|m| m.enclosure.volume)) }

fn rod(r: &mut R, cx: f64, cy: f64, rad: f64) -> Vec<(f64, f64, f64)> {
    let (n, ph) = if std::env::var("BOXY").is_ok() { (4, 0.0) } else { (r.p(&[2usize, 3, 4, 4, 5]), r.p(&[0.0, 0.0, 0.3, 0.7853981633974483, 1.1])) };
    let g = (core::f64::consts::PI / (2.0 * n as f64)).tan();
    (0..n).map(|i| { let t = ph + 2.0 * core::f64::consts::PI * i as f64 / n as f64; (cx + rad * t.cos(), cy + rad * t.sin(), g) }).collect()
}
/// A sector or a segment of a disc: a trimmed wall that reaches the touch or not.
fn chunk(r: &mut R, cx: f64, cy: f64, rad: f64) -> Vec<(f64, f64, f64)> {
    let q = core::f64::consts::FRAC_PI_2; if std::env::var("BOXY").is_ok() { let g = (q / 4.0).tan(); let k = r.n(4); let c = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]; let at = |i: usize, g: f64| (cx + rad * c[i % 4].0, cy + rad * c[i % 4].1, g); let m = 1 + r.n(3); let mut v: Vec<_> = (0..=m).map(|i| at(k + i, if i < m { g } else { 0.0 })).collect(); if m != 2 && r.n(2) == 0 { v.push((cx, cy, 0.0)); } return v; }
    let t0 = r.p(&[0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 0.2, 2.9]) * q; let w = r.p(&[0.5, 1.0, 1.5]) * q;
    let at = |t: f64, g: f64| (cx + rad * t.cos(), cy + rad * t.sin(), g);
    if r.n(2) == 0 { vec![at(t0, (w / 4.0).tan()), at(t0 + w, 0.0), (cx, cy, 0.0)] } else { vec![at(t0, (w / 4.0).tan()), at(t0 + w, 0.0)] }
}
const G: [f64; 5] = [0.0, 0.5, 1.0, 1.5, 2.0];
fn span(r: &mut R) -> (f64, f64) { let i = r.n(4); (G[i], G[i + 1 + r.n(4 - i)]) }
fn poly(r: &mut R) -> Vec<(f64, f64, f64)> {
    let ((x0, x1), (y0, y1)) = (span(r), span(r));
    let (w, h) = (x1 - x0, y1 - y0);
    let f = |v: &[(f64, f64)]| v.iter().map(|&(a, b)| (x0 + w * a, y0 + h * b, 0.0)).collect::<Vec<_>>();
    match r.n(8) {
        0 | 1 => f(&[(0., 0.), (1., 0.), (1., 1.), (0., 1.)]),
        2 => f(&[(0., 0.), (1., 0.), (0., 1.)]),
        3 => f(&[(1., 0.), (1., 1.), (0., 1.)]),
        // U
        4 => f(&[(0., 0.), (1., 0.), (1., 1.), (0.75, 1.), (0.75, 0.5), (0.25, 0.5), (0.25, 1.), (0., 1.)]),
        // a tab: a line at the top or the side is held on a short stretch, between stations
        5 => f(&[(0., 0.), (1., 0.), (1., 0.4), (0.44, 0.4), (0.44, 1.), (0.3, 1.), (0.3, 0.4), (0., 0.4)]),
        6 => f(&[(0., 0.), (0.55, 0.), (0.55, 0.3), (1., 0.3), (1., 0.45), (0.55, 0.45), (0.55, 1.), (0., 1.)]),
        _ => f(&[(0., 0.), (1., 0.), (1., 0.5), (0.5, 0.5), (0.5, 1.), (0., 1.)]),
    }
}
fn mv(r: &mut R, s: &Sh) -> M { match s {
    Sh::Pr { v, .. } => match r.n(6) { 0 => M::Base, 1 => M::Height, 2 | 3 => M::Slide(r.n(2)), _ if v[0].2 == 0.0 => M::Vx(r.n(v.len()), r.n(2)), _ => M::Slide(r.n(2)) },
    Sh::Rv { .. } => M::Slide(1) } }
/// A touch along x = 1, y = 1.75 whose end, across or along, moves with the box.
fn tight(seed: u64) -> Case {
    let r = &mut R(seed.wrapping_mul(0x5851_f42d_4c95_7f2d) ^ 0x7197);
    let g = (core::f64::consts::PI / 8.0).tan();
    let ring = |cx: f64, cy: f64, q: f64| vec![(cx + q, cy, g), (cx, cy + q, g), (cx - q, cy, g), (cx, cy - q, g)];
    let half_ring = |cx: f64, cy: f64, q: f64, up: bool| if up { vec![(cx + q, cy, g), (cx, cy + q, g), (cx - q, cy, 0.0)] } else { vec![(cx - q, cy, g), (cx, cy - q, g), (cx + q, cy, 0.0)] };
    let b = match r.n(4) { 0 | 1 => ring(1.25, 1.75, 0.25), 2 => half_ring(1.25, 1.75, 0.25, r.n(2) == 0), _ => ring(0.75, 1.75, 0.25) };
    // where the flat ends: at the line, short, past it
    let end = r.p(&[1.75, 1.75, 1.75, 2.5, 1.5]);
    let (a, vs): (Vec<(f64, f64, f64)>, Vec<usize>) = match r.n(6) {
        0 | 1 => (vec![(0.0, 0.5, 0.0), (1.0, 0.5, 0.0), (1.0, end, 0.0), (0.0, end, 0.0)], vec![2]),
        2 => (vec![(0.0, 0.5, 0.0), (1.0, 0.5, 0.0), (1.0, end, 0.0)], vec![2]),
        3 => (vec![(1.0, 0.5, 0.0), (2.0, 0.5, 0.0), (1.0, 1.5, 0.0)], vec![2]),
        4 => (ring(0.5, 1.75, 0.5), vec![]),
        _ => (half_ring(1.5, 1.75, 0.5, r.n(2) == 0), vec![]),
    };
    // along the line
    let (z0, h, w0, k) = r.p(&[(0.0, 1.0, 1.0, 1.0), (0.0, 1.0, 1.0, 1.0), (0.0, 2.0, 0.5, 1.0), (0.0, 1.0, 0.5, 1.0), (0.0, 1.0, 0.0, 1.0)]);
    let m = |r: &mut R, vs: &Vec<usize>| match r.n(5) { 0 => M::Base, 1 => M::Height, 2 => M::Slide(1), 3 if !vs.is_empty() => M::Vx(vs[0], 1), _ => M::Slide(r.n(2)) };
    let (ma, mb) = if r.n(2) == 0 { (m(r, &vs), M::No) } else { (M::No, m(r, &vec![])) };
    let e = r.p(&[0.0, 0.5e-9, 2e-9, 5e-9, 1.1e-8, 1.5e-8, 3e-8, 1e-7, 1e-6, 1e-4]) * r.p(&[-1.0, 1.0]);
    OFF.with(|o| o.set(e));
    let half = r.p(&[2e-10, 2e-9, 1e-8, 2e-8, e.abs().max(1e-10) * 0.5, e.abs().max(1e-10) * 1.5, 1e-6]);
    Case { a: Bd { s: Sh::Pr { v: a, z0, h }, m: ma, lay: false }, b: Bd { s: Sh::Pr { v: b, z0: w0, h: k }, m: mb, lay: false }, half }
}
fn case(seed: u64) -> Case {
    if std::env::var("RINR").is_ok() {
        // the PR's rod in a thicker rod, the seams of each turned about its own axis
        let r = &mut R(seed ^ 0xabc);
        let ring = |cx: f64, cy: f64, q: f64, n: usize, ph: f64| { let g = (core::f64::consts::PI / (2.0 * n as f64)).tan();
            (0..n).map(|i| { let t = ph + 2.0 * core::f64::consts::PI * i as f64 / n as f64; (cx + q * t.cos(), cy + q * t.sin(), g) }).collect::<Vec<_>>() };
        let (n, m) = (2 + r.n(3), 2 + r.n(3)); let (p, q) = (r.u() * 1.5, r.u() * 1.5);
        let (p, q) = if seed % 4 == 0 { (0.0, 0.0) } else { (p, q) };
        OFF.with(|o| o.set(0.0));
        return Case { a: Bd { s: Sh::Pr { v: ring(0.75, 1.25, 0.75, n, p), z0: 1.0, h: 0.5 }, m: M::No, lay: false }, b: Bd { s: Sh::Pr { v: ring(0.75, 0.75, 0.25, m, q), z0: if std::env::var("FLUSH").is_ok() { 1.0 } else { 0.0 }, h: if std::env::var("FLUSH").is_ok() { 0.25 } else { 2.0 } }, m: M::No, lay: false }, half: 1e-6 };
    }
    if std::env::var("SLOT").is_ok() {
        // a U whose slot is open at the top; a rod that comes down into it
        let g = (core::f64::consts::PI / 8.0).tan();
        let u = vec![(0.25, 0.0, 0.0), (3.0, 0.0, 0.0), (3.0, 3.0, 0.0), (2.25, 3.0, 0.0), (2.25, 1.0, 0.0), (1.25, 1.0, 0.0), (1.25, 3.0, 0.0), (0.25, 3.0, 0.0)];
        let ring = vec![(1.5, 1.75, g), (1.25, 2.0, g), (1.0, 1.75, g), (1.25, 1.5, g)];
        let half = [1e-7, 1e-5, 1e-3][(seed / 7) as usize % 3];
        OFF.with(|o| o.set([-0.5, 0.5][(seed % 2) as usize] * half));
        return Case { a: Bd { s: Sh::Pr { v: u, z0: 1.0, h: 1.0 }, m: M::No, lay: true }, b: Bd { s: Sh::Pr { v: ring, z0: 3.0, h: 1.0 }, m: M::Base, lay: false }, half };
    }
    if std::env::var("TIGHT").is_ok() { return tight(seed); }
    let r = &mut R(seed.wrapping_mul(0x5851_f42d_4c95_7f2d) ^ 0x11907);
    let fam = r.n(10);
    let pr = |r: &mut R, v| { let (z0, z1) = span(r); Sh::Pr { v, z0, h: z1 - z0 } };
    let (a, b, lay) = if fam < 5 {
        // parallel prisms: walls and flats on one lattice, tangent often
        let round = |r: &mut R| { let (x, y, q) = (r.p(&G), r.p(&G), r.p(&[0.25, 0.5, 0.5, 0.75, 1.0])); if r.n(3) == 0 { chunk(r, x, y, q) } else { rod(r, x, y, q) } };
        let a = { let v = if r.n(2) == 0 { round(r) } else { poly(r) }; pr(r, v) };
        let b = { let v = round(r); pr(r, v) };
        (a, b, false)
    } else if fam < 8 {
        // a rod laid along x over the caps of a prism whose profile holds the line in part
        let a = { let v = poly(r); pr(r, v) };
        let (y, q) = (r.p(&[0.0, 0.25, 0.4, 0.5, 0.75, 1.0, 1.25, 1.5]), r.p(&[0.25, 0.5]));
        let top = r.p(&G); let up = r.p(&[-1.0, 1.0]);
        let v = if r.n(3) == 0 { chunk(r, y, top + up * q, q) } else { rod(r, y, top + up * q, q) };
        (a, pr(r, v), true)
    } else {
        // coaxial surfaces of revolution: circles
        let prof = |r: &mut R| -> Vec<(f64, f64, f64)> {
            let q = core::f64::consts::PI; let h = (q / 8.0).tan();
            match r.n(7) {
                0 => vec![(0.0, 0.0, 0.0), (r.p(&[0.5, 1.0, 1.5]), 0.0, 0.0), (r.p(&[0.5, 1.0, 1.5]), 0.0, 0.0)],
                1 => { let c = r.p(&[0.5, 1.0]); let s = r.p(&[0.25, 0.5]); if s >= c { vec![(0.0, -s, 1.0), (0.0, s, 0.0)] } else { vec![(c, -s, 1.0), (c, s, 1.0)] } }
                2 => { let s = r.p(&[0.5, 1.0]); vec![(0.0, -s, 1.0), (0.0, s, 0.0)] }
                3 => { let (i, o) = (r.p(&[0.5, 1.0]), 1.5); vec![(i, 0.0, 0.0), (o, 0.0, 0.0), (o, r.p(&[0.5, 1.0]), 0.0), (i, 0.5, 0.0)] }
                4 => { let o = r.p(&[0.5, 1.0, 1.5]); vec![(0.0, 0.0, 0.0), (o, 0.0, 0.0), (0.0, o, 0.0)] }
                5 => { let (i, s) = (r.p(&[0.5, 1.0]), 0.25); vec![(i, -s, 0.0), (i + s, 0.0, 0.0), (i, s, 0.0)] }
                _ => { let o = r.p(&[0.5, 1.0, 1.5]); vec![(0.0, 0.0, 0.0), (o, 0.0, 0.0), (o, r.p(&[0.5, 1.0]), 0.0), (0.0, 1.0, 0.0)] }
            } };
        let mut one = |r: &mut R| { let mut v = prof(r); if v.len() == 3 && v[1].1 == 0.0 && v[2].1 == 0.0 { let o = v[1].0; v = vec![(0.0, 0.0, 0.0), (o, 0.0, 0.0), (o, 0.5, 0.0), (0.0, 0.5, 0.0)]; }
            let dy = r.p(&[-1.0, -0.5, -0.25, 0.0, 0.0, 0.25, 0.5, 1.0]); let turn = r.p(&[None, None, Some(1.5707963267948966), Some(2.0)]); Sh::Rv { v, dy, turn } };
        (one(r), one(r), false)
    };
    let (ma, mb) = if r.n(2) == 0 { (mv(r, &a), M::No) } else { (M::No, mv(r, &b)) };
    let half = r.p(&[3e-10, 3e-9, 1.2e-8, 1e-7, 1e-6, 1e-5, 1e-4]);
    // MODE near: the moving number is set off by a gap about the band
    let near = std::env::var("NEAR").is_ok();
    let mut c = Case { a: Bd { s: a, m: ma, lay: false }, b: Bd { s: b, m: mb, lay }, half };
    if near { let e = r.p(&[0.0, 0.5e-9, 5e-9, 1.1e-8, 1.5e-8, 3e-8, 1e-6, 1e-4]) * r.p(&[-1.0, 1.0]); OFF.with(|o| o.set(e)); } else { OFF.with(|o| o.set(0.0)); }
    c
}
thread_local! { static OFF: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) }; }
const OPS: [&str; 6] = ["AuB", "BuA", "AnB", "BnA", "A-B", "B-A"];
fn quiet<X>(f: impl FnOnce() -> X) -> Result<X, String> { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(120).collect()) }
/// membership of a point, by formulas of our own
fn inside(b: &Bd, q: [f64; 3]) -> bool {
    let q = if b.lay { [q[1], q[2], q[0]] } else { q };
    let flat = |v: &Vec<(f64, f64, f64)>, x: f64, y: f64| {
        let mut n = false;
        let mut arcs = 0;
        for i in 0..v.len() { let (p, r) = (v[i], v[(i + 1) % v.len()]);
            if (p.1 > y) != (r.1 > y) && x < p.0 + (y - p.1) / (r.1 - p.1) * (r.0 - p.0) { n = !n; }
            if p.2 != 0.0 { // the circular segment beyond the chord
                let (dx, dy) = (r.0 - p.0, r.1 - p.1); let l = dx.hypot(dy); let g = p.2;
                let rad = l * (1.0 + g * g) / (4.0 * g); let s = l * g / 2.0; let (nx, ny) = (dy / l, -dx / l);
                let (mx, my) = ((p.0 + r.0) / 2.0 + nx * (s - rad), (p.1 + r.1) / 2.0 + ny * (s - rad));
                let beyond = (x - p.0) * nx + (y - p.1) * ny > 0.0;
                if beyond && (x - mx).hypot(y - my) < rad { arcs += 1; }
            } }
        n ^ (arcs % 2 == 1) };
    match &b.s { Sh::Pr { v, z0, h } => q[2] > *z0 && q[2] < z0 + h && flat(v, q[0], q[1]),
        Sh::Rv { v, dy, turn } => { let rr = q[0].hypot(q[2]); let ok = match turn { None => true, Some(a) => { let t = (-q[2]).atan2(q[0]); let t = if t < 0.0 { t + 2.0 * core::f64::consts::PI } else { t }; let s = std::env::var("TSIGN").is_err(); let t = if s { t } else { 2.0 * core::f64::consts::PI - t }; t < *a } }; ok && flat(v, rr, q[1] - dy) } }
}
fn mc(c: &Case, op: usize, n: usize) -> f64 {
    let (g1, g2, g3) = (0.8191725133961645, 0.6710436067037893, 0.5497004779019703); let mut hit = 0usize;
    for i in 1..=n { let f = |g: f64| ((i as f64) * g).fract(); let q = [-1.6 + 5.2 * f(g1), -2.1 + 5.7 * f(g2), -1.6 + 5.2 * f(g3)];
        let (a, b) = (inside(&c.a, q), inside(&c.b, q));
        if match op { 0 | 1 => a || b, 2 | 3 => a && b, 4 => a && !b, _ => b && !a } { hit += 1; } }
    hit as f64 / n as f64 * 5.2 * 5.7 * 5.2
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    let (mode, lo, hi) = (a[1].as_str(), a[2].parse::<u64>().unwrap(), a[3].parse::<u64>().unwrap());
    let only: Option<usize> = a.get(4).and_then(|s| s.parse().ok());
    let next = std::sync::atomic::AtomicU64::new(lo);
    let j: usize = std::env::var("J").ok().and_then(|s| s.parse().ok()).unwrap_or(2);
    std::thread::scope(|sc| { for _ in 0..j { std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(sc, || loop {
        let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if seed >= hi { break; }
        let c = case(seed); let off = OFF.with(|o| o.get());
        let mut lines = String::new();
        if mode == "show" { lines += &format!("{seed} {c:?} off {off:e}\n"); }
        for op in 0..6 { if only.is_some_and(|o| o != op) { continue; }
            if mode == "box" && op != (seed as usize / 7) % 6 && only.is_none() { continue; }
            let t = std::time::Instant::now();
            let nominal = quiet(|| run::<f64>(&c, op, off, fvol));
            let ms = t.elapsed().as_secs_f64() * 1e3;
            let n = match nominal { Err(e) => { lines += &format!("{seed} {} PANIC {e}\n", OPS[op]); continue; } Ok(None) => { lines += &format!("{seed} {} noop\n", OPS[op]); continue; } Ok(Some(n)) => n };
            if mode != "box" { lines += &format!("{seed} {} {} vol {} open {} stands {} nv {}{}{}\n", OPS[op], n.key, n.vol.map_or("-".into(), |v| format!("{v:.6}")), n.open, n.stands, n.verdicts.len(), if mode == "f64ms" { format!(" ms {ms:.2}") } else { String::new() }, if mode == "show" { format!(" ms {ms:.1} mc {:.3} {}", mc(&c, op, 400000), n.why) } else if mode == "mc" && n.vol.is_some() { format!(" mc {:.3}", mc(&c, op, 60000)) } else { String::new() }); }
            if mode == "f64" || mode == "f64ms" || mode == "mc" { continue; }
            let over = quiet(|| with_session_rules(SymBudget { max_terms: 4096, max_degree: 128 }, SymRules::shipped(), || { let p = ParamSymbol::new(0xd1); run::<S>(&c, op, Sym::param_over(p, Interval::from_bounds(off - c.half, off + c.half), off - c.half, off + c.half), |_| (true, None)) }).0);
            let l = match over { Ok(Some(l)) => l, Ok(None) => { lines += &format!("{seed} {} BOX noop\n", OPS[op]); continue; } Err(e) => { lines += &format!("{seed} {} BOX PANIC {e}\n", OPS[op]); continue; } };
            let mut parts = 0; let mut mopen = 0; let mut first = String::new(); let mut stands = vec![];
            for f in [-1.0, -0.6, 0.0, 0.37, 1.0] { if let Ok(Some(m)) = quiet(|| run::<f64>(&c, op, off + f * c.half, |_| (true, None))) {
                stands.push(m.stands); if m.open > 0 { mopen += 1; }
                if m.verdicts != l.verdicts || m.marks != l.marks { parts += 1; if first.is_empty() { let i = m.verdicts.iter().zip(&l.verdicts).position(|(a, b)| a != b);
                    let gm = m.marks.iter().filter(|x| x.site.name == "bool_glue_pairs" ).ne(l.marks.iter().filter(|x| x.site.name == "bool_glue_pairs"));
                    first = format!("at {f} {} gluemarks_differ={gm} {:?} / {:?}", m.key, i.map(|i| m.verdicts[i]), i.map(|i| l.verdicts[i])); } } } }
            let nominal_same = n.verdicts == l.verdicts && n.marks == l.marks;
            let tag = if l.open > 0 { "OPEN" } else if parts == 0 { "CERT" } else if nominal_same { "FALSECERT" } else { "PARTED" };
            lines += &format!("{seed} {} {tag} box {} open {} stands {} members {stands:?} parts {parts} mopen {mopen} half {:e} {first}\n", OPS[op], l.key, l.open, l.stands, c.half);
        }
        print!("{lines}"); std::io::stdout().flush().unwrap();
    }).unwrap(); } });
}
