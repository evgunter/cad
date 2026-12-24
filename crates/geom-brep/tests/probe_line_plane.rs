//! Reviewer's draws of a line against a plane, printed one code a draw, so two
//! trees' answers can be set side by side; plus a member check of each answer.
//! `PROBE_N` draws a cell (default 400), `PROBE_OUT` a directory for the codes.
#![allow(clippy::all, clippy::disallowed_methods, clippy::unwrap_used)]
use geom::{Curve3, Surface};
use geom_brep::{AnalyticRung3Refusal as A, BandReading, BandRefusal, Reader, ScalarLanes};
use geom_core::{Band, Bounds as _, Interval, ParamSymbol, Point3, Real, Sym, SymBudget, UnitVec3, Vec3};
use std::fmt::Write as _;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn u(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn s(&mut self) -> f64 { 2.0 * self.u() - 1.0 }
    fn pick<X: Copy>(&mut self, xs: &[X]) -> X { xs[(self.next() % xs.len() as u64) as usize] }
}
fn iv(c: f64, r: f64) -> Interval { Interval::from_bounds(c - r, c + r) }
fn pt(x: f64) -> Interval { Interval::from_bounds(x, x) }

fn code(r: &Result<BandReading, BandRefusal>) -> &'static str {
    match r {
        Ok(BandReading::Within { .. }) => "W",
        Ok(BandReading::Off { .. }) => "O",
        Err(BandRefusal::Gap(c)) if c.terminal_sliver => "Gt",
        Err(BandRefusal::Gap(_)) => "Gd",
        Err(BandRefusal::Limit(A::Stalled { cause, .. })) if cause.terminal_sliver => "St",
        Err(BandRefusal::Limit(A::Stalled { .. })) => "Sd",
        Err(BandRefusal::Limit(A::KernelLimit { .. })) => "K",
        Err(BandRefusal::Limit(A::CarrierEnclosure(_))) => "C",
        Err(BandRefusal::Limit(_)) => "other",
    }
}
fn ask<T: ScalarLanes<Value = T>>(o: [T; 3], n: [T; 3], u: [T; 3], q: [T; 3], d: [T; 3], t: (T, T), b: Band)
 -> Result<BandReading, BandRefusal> {
    let v = |a: [T; 3]| Vec3::new(a[0], a[1], a[2]);
    let p = |a: [T; 3]| Point3::new(a[0], a[1], a[2]);
    let plane = Surface::Plane { frame: geom::Frame::new(p(o), v(n), v(u)) };
    let line = Curve3::line(p(q), UnitVec3::checked(v(d)));
    T::within_band(Reader::EdgeOperand, &line, t, &plane, b)
}
#[derive(Clone, Copy, Debug)]
struct Draw { o: [f64; 3], n: [f64; 3], u: [f64; 3], q: [f64; 3], d: [f64; 3], t: (f64, f64), r: [f64; 5] }
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn unit(a: [f64; 3]) -> [f64; 3] { let l = dot(a,a).sqrt(); a.map(|x| x / l) }
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
/// `cell`: which of (line, plane origin, normal, span ends) move; bit 4: all scales big.
fn draw(g: &mut Rng, eps: f64, cell: u32) -> Draw {
    let n = if g.u() < 0.3 { [0.0, 0.0, 1.0] } else { unit([g.s(), g.s(), g.s()]) };
    let w = unit(cross(n, if n[0].abs() < 0.6 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
    let v = cross(n, w);
    let far = g.pick(&[0.0, 1.0, 1000.0]);
    let o = [g.s() * far, g.s() * far, g.s() * far];
    let len = 10f64.powf(-6.0 + 9.0 * g.u());
    let h = g.pick(&[0.0, 0.0, 0.5, 0.99, 1.0, 1.01, 2.0, 5.0, 9.9, 10.1, 50.0, 1e4]) * eps * g.pick(&[1.0, -1.0]);
    let k = g.pick(&[0.0, 0.0, 0.5, 1.0, 2.0, 8.0, 20.0, 1e3]) * eps * g.pick(&[1.0, -1.0]) / len;
    let th = 6.28 * g.u();
    let (c, s) = (th.cos(), th.sin());
    let d = unit([0, 1, 2].map(|i| w[i] * c + v[i] * s + n[i] * k));
    // the line's own point: at an end, the middle, or far along it
    let t0 = match g.next() % 4 { 0 => 0.0, 1 => -len / 2.0, 2 => -len * g.u(), _ => 1000.0 * g.s() };
    let (a, b) = (g.s() * 10.0, g.s() * 10.0);
    let q = [0, 1, 2].map(|i| o[i] + w[i] * a + v[i] * b + n[i] * h);
    let wide = [0.0, 0.1 * eps, eps, 5.0 * eps, 100.0 * eps, 1e-6, 1e-3];
    let ang = [0.1 * eps / len, eps / len, 10.0 * eps / len, 60.0 * eps / len, 1e-9, 1e-6];
    let mut r = [0.0; 5];
    if cell & 1 != 0 { r[0] = g.pick(&wide); r[4] = g.pick(&ang); }
    if cell & 2 != 0 { r[1] = g.pick(&wide); }
    if cell & 4 != 0 { r[2] = g.pick(&ang); }
    if cell & 8 != 0 { r[3] = g.pick(&[1e-9, 1e-6, 1e-3, 0.1, 0.4]) * len; }
    Draw { o, n, u: w, q, d, t: (t0, t0 + len), r }
}
fn count() -> usize { std::env::var("PROBE_N").ok().and_then(|s| s.parse().ok()).unwrap_or(400) }
const EPS: [f64; 3] = [1e-9, 1e-6, 1.37e-12];
fn emit(name: &str, text: &str) {
    if let Ok(dir) = std::env::var("PROBE_OUT") { std::fs::write(format!("{dir}/{name}.txt"), text).unwrap(); }
}
/// The member's true end heights, enclosed on point data, on the frame's own axis.
fn heights(x: &Draw, jig: impl Fn(f64, f64, usize) -> f64) -> [Interval; 2] {
    let g3 = |a: [f64; 3], r: f64, at: usize| [0, 1, 2].map(|i| pt(jig(a[i], r, at + i)));
    let (o, q, n, d) = (g3(x.o, x.r[1], 0), g3(x.q, x.r[0], 3), g3(x.n, x.r[2], 6), g3(x.d, x.r[4], 9));
    let l = (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt();
    let on = |v: [Interval; 3]| (v[0]*n[0] + v[1]*n[1] + v[2]*n[2]) / l;
    let base = on([q[0]-o[0], q[1]-o[1], q[2]-o[2]]);
    let sl = on(d);
    [x.t.0, x.t.1].map(|t| base + sl * pt(jig(t, x.r[3], 12 + usize::from(t == x.t.1))))
}
fn check(x: &Draw, eps: f64, c: &str, g: &mut Rng, bad: &mut Vec<String>) {
    for k in 0..6 {
        let js: Vec<f64> = (0..14).map(|_| if k < 3 { g.s().signum() } else { g.s() }).collect();
        let hs = heights(x, |c, r, i| if r == 0.0 { c } else { c + 0.999 * r * js[i] });
        let e = hs.map(|h| h.abs().ends().unwrap());
        let wrong = match c {
            "W" => e.iter().any(|e| e.lo() > eps * (1.0 + 1e-9)),
            "O" => e.iter().all(|e| e.hi() < 10.0 * eps * (1.0 - 1e-9)),
            _ => false,
        };
        if wrong { bad.push(format!("{c} at {x:?}: {e:?}")); break; }
    }
}
fn over_boxes(name: &str, cells: &[u32]) {
    let n = count();
    let (mut out, mut bad) = (String::new(), vec![]);
    for (ei, eps) in EPS.into_iter().enumerate() {
        let b = Band::new(eps, 10.0 * eps).unwrap();
        for &cell in cells {
            let mut g = Rng(7919 * u64::from(cell) + ei as u64 + 1);
            let mut m = Rng(99);
            for i in 0..n {
                let x = draw(&mut g, eps, cell);
                let l = |a: [f64; 3], r: f64| a.map(|c| iv(c, r));
                let r = ask(l(x.o, x.r[1]), l(x.n, x.r[2]), l(x.u, 0.0), l(x.q, x.r[0]), l(x.d, x.r[4]),
                    (iv(x.t.0, x.r[3]), iv(x.t.1, x.r[3])), b);
                let c = code(&r);
                check(&x, eps, c, &mut m, &mut bad);
                writeln!(out, "{eps:e} cell{cell:02} {i} {c}").unwrap();
            }
        }
    }
    emit(name, &out);
    assert!(bad.is_empty(), "{} unsound, first {}", bad.len(), bad[0]);
}
#[test] fn boxes_a() { over_boxes("boxes_a", &[0, 1, 2, 3]); }
#[test] fn boxes_b() { over_boxes("boxes_b", &[4, 5, 6, 7]); }
#[test] fn boxes_c() { over_boxes("boxes_c", &[8, 9, 10, 11]); }
#[test] fn boxes_d() { over_boxes("boxes_d", &[12, 13, 14, 15]); }
#[test] fn points() {
    let n = 4 * count();
    let (mut out, mut bad) = (String::new(), vec![]);
    for (ei, eps) in EPS.into_iter().enumerate() {
        let b = Band::new(eps, 10.0 * eps).unwrap();
        let mut g = Rng(1234 + ei as u64);
        let mut m = Rng(99);
        for i in 0..n {
            let x = draw(&mut g, eps, 0);
            let c = code(&ask(x.o, x.n, x.u, x.q, x.d, x.t, b));
            check(&x, eps, c, &mut m, &mut bad);
            writeln!(out, "{eps:e} f64 {i} {c}").unwrap();
        }
    }
    emit("points", &out);
    assert!(bad.is_empty(), "{} unsound, first {}", bad.len(), bad[0]);
}
/// Symbolic boxes: the plane tilts and the line is a chord between two points
/// carried on it (or `h` off it), cut at shares of its length.
#[test] fn symbolic() {
    type S = Sym<Interval>;
    let n = count() / 4;
    let mut out = String::new();
    for (ei, eps) in EPS.into_iter().enumerate() {
        let b = Band::new(eps, 10.0 * eps).unwrap();
        for shape in 0..5u32 {
            let mut g = Rng(555 + ei as u64 + 17 * u64::from(shape));
            for i in 0..n {
                let (ca, ra) = (g.s(), g.pick(&[1e-9, 1e-6, 1e-3, 0.05]));
                let (cb, rb) = (1.0 + g.u(), g.pick(&[1e-9, 1e-6, 1e-3, 0.05]));
                let h = g.pick(&[0.0, 0.0, 0.5, 2.0, 20.0]) * eps;
                let ks: Vec<f64> = (0..6).map(|_| (g.s() * 8.0).round() / 4.0).collect();
                let far = g.pick(&[0.0, 1000.0]);
                let budget = SymBudget { max_terms: 4096, max_degree: 128 };
                let (c, _) = geom_core::sym::with_session(budget, || {
                    let f = S::from_f64;
                    let a = S::param_over(ParamSymbol::new(1), iv(ca, ra), ca - ra, ca + ra);
                    let w = S::param_over(ParamSymbol::new(2), iv(cb, rb), cb - rb, cb + rb);
                    let one = S::one(); let zero = S::zero();
                    // plane z = a x + w y (or tilt by an angle), through (0,0,far)
                    let (sx, sy) = match shape {
                        0 => (a, zero),
                        1 => (a, w),
                        2 => (a.sin() / a.cos(), zero),
                        3 => ((one + a * a).sqrt(), w * a),
                        _ => (a / w, w.sqrt()),
                    };
                    let frame = geom::Frame::new(Point3::new(zero, zero, f(far)),
                        Vec3::new(zero - sx, zero - sy, one), Vec3::new(one, zero, sx));
                    let on = |x: S, y: S| Point3::new(x, y, f(far) + sx * x + sy * y + f(h));
                    let p = on(f(ks[0]), f(ks[1]) * w);
                    let q = on(f(ks[2]) + w * f(3.0), f(ks[3]));
                    let (line, len) = geom::Line::chord(p, q);
                    S::within_band(Reader::EdgeOperand, &Curve3::Line(line),
                        (len * f(0.25 * ks[4].abs()), len), &Surface::Plane { frame }, b)
                });
                writeln!(out, "{eps:e} shape{shape} {i} {}", code(&c)).unwrap();
            }
        }
    }
    emit("symbolic", &out);
}
/// A line through a point 50ε (or a millimetre) over the plane, told from that
/// point, turning by the box: every member's middle is that far off.
#[test] fn a_turning_line_off_at_its_middle() {
    let b = Band::new(1e-9, 1e-8).unwrap();
    for (h, turn) in [(5e-8, 1e-8), (1e-3, 2e-4)] {
        let z = pt(0.0);
        for halves in 0..6 {
            let r = turn / 2f64.powi(halves);
            let got = ask([z; 3], [z, z, pt(1.0)], [pt(1.0), z, z], [z, z, pt(h)], [pt(1.0), z, iv(0.0, r)],
                (pt(-5.0), pt(5.0)), b);
            println!("h {h:e} turn ±{r:e}: {}  {got:?}", code(&got));
        }
    }
}

/// The drive in small: a box whose first logged escalation is a terminal
/// sliver is refused for good, any other refusal halves it. Shares of the box
/// answered, refused for good and left at the floor, and the replays.
fn drive(lo: f64, hi: f64, depth: u32, ask: &impl Fn(Interval) -> Result<BandReading, BandRefusal>, tally: &mut [f64; 4]) {
    let (got, rec) = geom_core::k_stats::detached(|| ask(Interval::from_bounds(lo, hi)));
    tally[3] += 1.0;
    let size = hi - lo;
    if got.is_ok() { tally[0] += size; return; }
    if rec.recorded().escalations.first().is_some_and(|e| e.source.terminal_sliver) { tally[1] += size; return; }
    if depth == 0 { tally[2] += size; return; }
    let mid = lo + (hi - lo) / 2.0;
    drive(lo, mid, depth - 1, ask, tally);
    drive(mid, hi, depth - 1, ask, tally);
}
/// Ends of a ten metre line at `a + s·da` and `b + s·db` (in ε) over `s` in [0, 1].
fn family((a, da): (f64, f64), (b, db): (f64, f64), s: Interval, flip: bool) -> Result<BandReading, BandRefusal> {
    let eps = 1e-9;
    let z = pt(0.0);
    let start = (pt(a) + s * pt(da)) * pt(eps);
    let slope = (pt(b - a) + s * pt(db - da)) * pt(eps) / pt(10.0);
    let t = if flip { (pt(10.0), z) } else { (z, pt(10.0)) };
    ask([z; 3], [z, z, pt(1.0)], [pt(1.0), z, z], [z, z, start], [pt(1.0), z, slope], t, Band::new(eps, 1e-8).unwrap())
}
#[test] fn one_end_in_the_gap_and_the_other_leaving_it() {
    for flip in [false, true] {
        let ask = |s| family((4.0, 0.0), (2.0, 52.0), s, flip);
        let mut t = [0.0; 4];
        drive(0.0, 1.0, 10, &ask, &mut t);
        println!("flip {flip}: whole {}, upper half {}; answered {:.3}, refused for good {:.3}, floor {:.3}, replays {}",
            code(&ask(Interval::from_bounds(0.0, 1.0))), code(&ask(Interval::from_bounds(0.5, 1.0))), t[0], t[1], t[2], t[3]);
    }
}
#[test] fn families_driven() {
    let mut g = Rng(4242);
    let mut out = String::new();
    let mut sum = [0.0; 4];
    let at = [0.0, 0.5, 2.0, 4.0, 8.0, 12.0, 40.0];
    for i in 0..count() {
        let mut e = || (g.pick(&at) * g.pick(&[1.0, -1.0]), g.pick(&[0.0, 0.0, 1.0, 5.0, 50.0]) * g.s());
        let (a, b) = (e(), e());
        let mut t = [0.0; 4];
        drive(0.0, 1.0, 8, &|s| family(a, b, s, false), &mut t);
        for (s, t) in sum.iter_mut().zip(t) { *s += t; }
        writeln!(out, "{i} {a:?} {b:?} | {:.4} {:.4} {:.4} {}", t[0], t[1], t[2], t[3]).unwrap();
    }
    emit("families", &out);
    println!("answered {:.2} for good {:.2} floor {:.2} replays {} of {}", sum[0], sum[1], sum[2], sum[3], count());
}
/// A line `2ε` off a boxed tilting plane: what the reader makes of an end that
/// the classifier reads wholly in the gap.
#[test] fn a_terminal_stall() {
    type S = Sym<Interval>;
    let b = Band::new(1e-9, 1e-8).unwrap();
    for r in [1e-9, 1e-6, 1e-3, 0.05] {
        let budget = SymBudget { max_terms: 4096, max_degree: 128 };
        let ((got, rec), _) = geom_core::sym::with_session(budget, || {
            let a = S::param_over(ParamSymbol::new(1), iv(0.3, r), 0.3 - r, 0.3 + r);
            let (o, z) = (S::one(), S::zero()); let f = S::from_f64;
            let frame = geom::Frame::new(Point3::origin(), Vec3::new(z - a, z, o), Vec3::new(o, z, a));
            let on = |x: S, y: S| Point3::new(x, y, a * x + f(2e-9));
            let (line, len) = geom::Line::chord(on(f(1.0), z), on(f(2.0), f(1.0)));
            geom_core::k_stats::detached(|| S::within_band(Reader::EdgeOperand, &Curve3::Line(line), (z, len), &Surface::Plane { frame }, b))
        });
        println!("±{r:e}: {} {got:?}\n   log {:?}", code(&got), rec.recorded().escalations.iter().map(|e| (e.predicate(), e.source.terminal_sliver)).collect::<Vec<_>>());
    }
}
/// The words of each refusal of a line against a plane at `f64`.
#[test] fn words() {
    let b = Band::new(1e-9, 1e-8).unwrap();
    let z = Point3::<f64>::origin();
    let plane = |h: f64| Surface::Plane { frame: geom::Frame::new(z + Vec3::new(0.0, 0.0, h), Vec3::unit_z(), Vec3::unit_x()) };
    let line = Curve3::line(z, UnitVec3::checked(Vec3::unit_x()));
    for h in [0.5e-8, 1e-6, f64::NAN] {
        let e = geom_brep::analytic_edge_limbs(&line, (0.0, 1.0), &plane(h), &plane(0.0), b).unwrap_err();
        println!("{h:e}: {e}\n");
    }
    let n = Vec3::new(1.0, 2.0, 3.0); let u = Vec3::new(3.0, 0.0, -1.0);
    let s = Surface::Plane { frame: geom::Frame::new(z, n, u) };
    let l = Curve3::line(z, UnitVec3::checked(u / 10f64.sqrt()));
    let tiny = Band::new(1e-14, 1e-13).unwrap();
    println!("{:?}", geom_brep::analytic_edge_limbs(&l, (-1200.0, 1200.0), &s, &s, tiny).map_err(|e| e.to_string()));
}
/// What an unread box refuses as.
#[test] fn unread_boxes() {
    let b = Band::new(1e-9, 1e-8).unwrap(); let z = pt(0.0);
    let got = ask([z; 3], [z, z, iv(0.0, 2.0)], [pt(1.0), z, z], [z; 3], [pt(1.0), z, z], (z, pt(1.0)), b);
    println!("{} {got:?}", code(&got));
}
/// A strut along a leaning boxed vector on a turned sketch, against its wall:
/// the shape the sweep row guards, with no body. Counts the walls not within.
#[test] fn a_strut_on_its_wall() {
    type S = Sym<Interval>;
    for eps in [1e-6, 1e-9] {
        let b = Band::new(eps, 10.0 * eps).unwrap();
        for lean in [0.5 * eps, 2.0 * eps, 1e-3, 0.3] {
            let mut codes = vec![];
            for (ex, ey) in [(1.0, 0.0), (0.0, 1.0), (0.6, 0.8), (-0.3, 1.0), (1.0, 0.7)] {
                let budget = SymBudget { max_terms: 4096, max_degree: 128 };
                let (c, _) = geom_core::sym::with_session(budget, || {
                    let f = S::from_f64; let z = S::zero();
                    let m = geom_core::RigidMotion::rotation(UnitVec3::exact_x(), f(0.4)).unwrap();
                    let rise = S::param_over(ParamSymbol::new(1), Interval::from_bounds(0.95, 1.05), 0.95, 1.05);
                    let v = m.transform_vec(Vec3::new(f(lean), z, rise));
                    let e = m.transform_vec(Vec3::new(f(ex), f(ey), z));
                    let at = Point3::origin() + m.transform_vec(Vec3::new(f(0.7), f(-0.4), z));
                    let frame = geom::Frame::new(at, e.cross(v), e);
                    let p = at + e;
                    let (line, len) = geom::Line::chord(p, p + v);
                    S::within_band(Reader::EdgeOperand, &Curve3::Line(line), (z, len), &Surface::Plane { frame }, b)
                });
                codes.push(code(&c));
            }
            println!("eps {eps:e} lean {lean:e}: {codes:?}");
        }
    }
}
/// No smaller box answers a line that a box refuses for good: boxes in which
/// everything moves, each terminal one shrunk at random. Also: a refusal for
/// good is told as the gap, never as a stall.
#[test] fn a_terminal_refusal_is_no_smaller_boxs_answer() {
    let (mut terminal, mut bad, mut stalls) = (0, vec![], 0);
    for (ei, eps) in EPS.into_iter().enumerate() {
        let b = Band::new(eps, 10.0 * eps).unwrap();
        for cell in 1..16u32 {
            let mut g = Rng(31337 * u64::from(cell) + ei as u64);
            for _ in 0..count() {
                let x = draw(&mut g, eps, cell);
                // each datum's box is a share [a, b] of its whole
                let run = |s: &mut dyn FnMut() -> (f64, f64)| {
                    let mut l = |c: f64, r: f64| { let (a, b) = s(); if r == 0.0 { pt(c) } else { Interval::from_bounds(c + r * a, c + r * b) } };
                    let mut v = |c: [f64; 3], r: f64| { let y = [l(c[0], r), l(c[1], r), l(c[2], r)]; y };
                    let (o, n, u, q, d) = (v(x.o, x.r[1]), v(x.n, x.r[2]), v(x.u, 0.0), v(x.q, x.r[0]), v(x.d, x.r[4]));
                    let t = (l(x.t.0, x.r[3]), l(x.t.1, x.r[3]));
                    geom_core::k_stats::detached(|| ask(o, n, u, q, d, t, b))
                };
                let (whole, rec) = run(&mut || (-1.0, 1.0));
                if !rec.recorded().escalations.first().is_some_and(|e| e.source.terminal_sliver) { continue; }
                terminal += 1;
                if !matches!(whole, Err(BandRefusal::Gap(_))) { stalls += 1; }
                for k in 0..12 {
                    let small = run(&mut || {
                        if k < 6 { let c = g.s(); (c, c) } else { let (a, b) = (g.s(), g.s()); (a.min(b), a.max(b)) }
                    }).0;
                    if small.is_ok() { bad.push(format!("{eps:e} cell{cell}: {whole:?} then {small:?}")); break; }
                }
            }
        }
    }
    println!("terminal {terminal}, told as a stall {stalls}, answered on a smaller box {}", bad.len());
    if let Some(b) = bad.first() { println!("{b}"); }
}
