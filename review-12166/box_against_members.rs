#![allow(clippy::all)]
use geom::{Circle, Curve3, Ellipse, Frame, NurbsCurve3, StoresFoot};
use geom_brep::curve_pair::{meet, Hit, InOnePlane, Span, SpanEnd};
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, ParamSymbol, Point3, Real, Size, Sym, SymBudget, SymRules, UnitVec3, Vec3};
use geom_core::spline::KnotVector;
use std::sync::Arc;
use test_utils::fuzz::Rng;

fn eps() -> f64 { std::env::var("REVIEW_EPS").map_or(1e-9, |e| e.parse().unwrap()) }
fn band() -> Band { Band::new(eps(), 10.0 * eps()).unwrap() }

#[derive(Clone, Debug)]
enum Shape {
    Line([f64; 2], f64),
    Round([f64; 2], [f64; 2], f64),
    Net(usize, Vec<[f64; 2]>, Vec<f64>),
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Moved { X, Y, Turned, Longer, Along, Across }

#[derive(Clone, Debug)]
struct Pair { curves: [Shape; 2], spans: [(f64, f64); 2], moved: Moved, flip: bool, plane: bool }
/// answer: places sorted; open
type Said = (Option<Vec<[u8; 2]>>, usize);

fn curve<T: StoresFoot>(shape: &Shape, mv: Option<(Moved, T)>) -> Curve3<T> {
    let k = T::from_f64;
    let z = T::zero();
    let (mut slid, mut up, mut turned, mut longer) = (z, z, z, z);
    if let Some((m, by)) = mv {
        match m {
            Moved::X => slid = by,
            Moved::Y => up = by,
            Moved::Turned => turned = by,
            Moved::Longer => longer = by,
            Moved::Along | Moved::Across => {
                let a = match shape { Shape::Line(_, a) => *a, Shape::Round(_, _, a) => *a, _ => 0.0 };
                let (s, c) = a.sin_cos();
                if m == Moved::Along { slid = k(c) * by; up = k(s) * by } else { slid = k(-s) * by; up = k(c) * by }
            }
        }
    }
    let (s, c) = (turned.sin(), turned.cos());
    let at = |[x, y]: [f64; 2]| Point3::new(k(x) * c - k(y) * s + slid, k(x) * s + k(y) * c + up, z);
    let way = |angle: f64| { let (y, x) = angle.sin_cos(); Vec3::new(k(x) * c - k(y) * s, k(x) * s + k(y) * c, z) };
    match shape {
        Shape::Line(from, a) => Curve3::line(at(*from), UnitVec3::along(way(*a))),
        Shape::Round(ctr, [a, b], ang) => {
            let frame = Frame::new(at(*ctr), Vec3::unit_z(), way(*ang));
            let (p, q) = (Size::fixture(k(*a) + longer), Size::fixture(k(*b)));
            if a == b { Curve3::Circle(Circle::new(frame, p)) } else { Curve3::Ellipse(Ellipse::new(frame, p, q)) }
        }
        Shape::Net(d, net, inner) => {
            let mut knots = vec![0.0; d + 1];
            knots.extend(inner);
            knots.extend(vec![1.0; d + 1]);
            let ones = vec![Point3::origin(); net.len()];
            let flat = NurbsCurve3::<f64>::new(KnotVector::clamped(knots, *d).unwrap(), ones, vec![1.0; net.len()]).unwrap();
            let w = vec![k(1.0); net.len()];
            Curve3::Nurbs(Arc::new(NurbsCurve3::new(flat.knot_values().fixture_at(k), net.iter().map(|&p| at(p)).collect(), w).unwrap()))
        }
    }
}

impl Pair {
    fn with<T: StoresFoot, R>(&self, by: T, f: impl FnOnce(&Span<'_, T>, &Span<'_, T>) -> R) -> R {
        let k = T::from_f64;
        let own = curve(&self.curves[0], Some((self.moved, by)));
        let other = curve(&self.curves[1], None);
        let [(a0, a1), (b0, b1)] = self.spans;
        let own = Span::new(&own, (k(a0), k(a1)));
        let other = Span::new(&other, (k(b0), k(b1)));
        if self.flip { f(&other, &own) } else { f(&own, &other) }
    }
    fn full<T: StoresFoot>(&self, by: T) -> (Said, String, String) where T: core::fmt::Debug {
        self.with(by, |a, b| {
            let bracket = Bracket::open();
            let met = if self.plane { plane(a, b) } else { meet(a, b, band()) };
            let rec = bracket.finish();
            let place = |h: &Hit<T>| match h { Hit::On { .. } => b'o', Hit::End(SpanEnd::Start) => b'S', Hit::End(SpanEnd::Stop) => b'T' };
            let said = (met.as_ref().ok().map(|m| {
                let mut v: Vec<_> = m.points.iter().map(|m| [place(&m.on_a), place(&m.on_b)]).collect();
                v.sort_unstable();
                v
            }), rec.escalations.len());
            if std::env::var("FULL").is_ok() { (said, format!("{met:?}"), format!("{rec:?}")) } else {
                (said, match &met { Ok(_) => String::new(), Err(e) => format!("{:?}", e.fault) }, String::new()) }
        })
    }
    fn read<T: StoresFoot + core::fmt::Debug>(&self, by: T) -> Said { self.full(by).0 }
}
fn plane<T: StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>) -> Result<geom_brep::curve_pair::Meetings<T>, geom_brep::curve_pair::MeetRefusal<T>> {
    use geom_brep::keys::SurfaceKey;
    let key = SurfaceKey::default();
    let frame = Frame::new(Point3::new(T::zero(), T::zero(), T::zero()), Vec3::unit_z(), Vec3::unit_x());
    let s = geom::Surface::Plane { frame };
    let c = geom_brep::curve_pair::on_surface::Charted::record(key, &s);
    InOnePlane::on_record(&c, [(key, *a), (key, *b)]).unwrap().meet(band())
}
fn leaf<R>(lo: f64, hi: f64, f: impl FnOnce(Sym<Interval>) -> R) -> R {
    with_session_rules(SymBudget { max_terms: 4096, max_degree: 128 }, SymRules::shipped(), || {
        f(Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi))
    }).0
}

fn round(rng: &mut Rng, circle: bool, thin: bool) -> (Shape, f64, f64) {
    let a = rng.log_uniform(0.05, 3.0);
    let b = if circle { a } else if thin { a * rng.log_uniform(1e-4, 0.95) } else { a * rng.log_uniform(0.2, 0.95) };
    let t = [0.0, 1.5707963267948966, rng.range(0.0, 6.283185307179586)][rng.below(3)];
    let (s, c) = t.sin_cos();
    let (dx, dy) = (-a * s, b * c);
    let turn = -dy.atan2(dx);
    let (ts, tc) = turn.sin_cos();
    let (x, y) = (a * c, b * s);
    (Shape::Round([-(x * tc - y * ts), -(x * ts + y * tc)], [a, b], turn), t, dx.hypot(dy))
}
/// The author's draw.
fn drawn(rng: &mut Rng, thin: bool, plane: bool) -> Pair {
    let z = eps();
    let x = rng.log_uniform(8.0, 200.0) * z;
    let (own, at, sp) = match rng.below(3) {
        0 => (Shape::Line([0.0, 0.0], 0.0), 0.0, 1.0),
        kind => round(rng, kind == 1, thin),
    };
    let circle = rng.below(3) == 0;
    let (other, on, speed) = round(rng, circle, thin);
    let (near, far) = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
    let most = z * 0.7071067811865476 * (1.0 - rng.log_uniform(1e-4, 0.3)) / near.abs().max(far.abs());
    let (lean, off) = ((far - near) * most / x, near * most);
    let leant = |[px, py]: [f64; 2]| { let (s, c) = lean.sin_cos(); [px * c - py * s, px * s + py * c + off] };
    let own = match own {
        Shape::Line(f, a) => Shape::Line(leant(f), a + lean),
        Shape::Round(c, ax, a) => Shape::Round(leant(c), ax, a + lean),
        o => o,
    };
    let _ = sp;
    let long = rng.range(0.1, 0.9);
    let spans = if rng.below(2) == 0 { [(at, at + long), (on - long, on + x / speed)] } else { [(at - long, at), (on - x / speed, on + long)] };
    let moved = [Moved::X, Moved::Y, Moved::Turned, Moved::Longer][rng.below(4)];
    let moved = if matches!(own, Shape::Line(..)) && moved == Moved::Longer { Moved::Y } else { moved };
    Pair { curves: [own, other], spans, moved, flip: rng.below(2) == 0, plane }
}
/// A line's start beside a thin ellipse's sharp end, its stop on a flank.
fn tip(rng: &mut Rng, plane: bool) -> Pair {
    let z = eps();
    let tight = std::env::var("TIGHT").is_ok();
    let c = if tight { rng.log_uniform(1.3, 6.0) } else { rng.log_uniform(0.3, 12.0) };
    let rho = z / c;
    let a = rng.log_uniform(1e-2, 3.0) * (z / 1e-9).sqrt().min(1.0);
    let b = (rho * a).sqrt();
    let per = b / a;
    let t0 = if tight { rng.range(-1.5, 2.0) } else { rng.range(-1.0, 3.0) };
    let t1 = (20.0 * c * rng.log_uniform(1.0, 4.0)).sqrt();
    let on = |t: f64| { let (s, co) = (t * per).sin_cos(); [a * (co - 1.0), b * s] };
    let (p, q) = (on(t0), on(t1));
    let r = |rng: &mut Rng| rng.range(-1.0, 1.0) * z;
    let from = [p[0] + r(rng), p[1] + r(rng)];
    let to = [q[0], q[1] + 0.8 * r(rng)];
    let ang = (to[1] - from[1]).atan2(to[0] - from[0]);
    let long = rng.range(0.2, 0.9);
    Pair {
        curves: [Shape::Line(from, ang), Shape::Round([-a, 0.0], [a, b], 0.0)],
        spans: [(0.0, long * a), (-long, t1 * per)],
        moved: [Moved::Along, Moved::Along, Moved::Across, Moved::X, Moved::Y][rng.below(5)],
        flip: rng.below(2) == 0,
        plane,
    }
}
/// A wavy spline beside a line: on it at its ends' feet and halfway, off it between by about the escalation.
fn wavy(rng: &mut Rng) -> Pair {
    let z = eps();
    let d = 3;
    let n = 5 + rng.below(4);
    let len = rng.log_uniform(1e-3, 1.0);
    let amp = z * rng.log_uniform(3.0, 60.0);
    let mut net: Vec<[f64; 2]> = (0..n).map(|i| [len * i as f64 / (n - 1) as f64, amp * rng.range(-1.0, 1.0)]).collect();
    if rng.below(2) == 0 { for i in 0..n { net[i][1] = if i % 2 == 0 { -amp } else { amp } * rng.range(0.7, 1.3); } }
    let inner = (1..n - d).map(|i| i as f64 / (n - d) as f64).collect();
    let u = rng.range(-0.1, 0.45) * len;
    let y = |rng: &mut Rng| rng.range(-1.0, 1.0) * amp * 0.6;
    let (y0, y1) = (y(rng), y(rng));
    let ang = ((y1 - y0) / len).atan();
    Pair { curves: [Shape::Line([u, y0], ang), Shape::Net(d, net, inner)], spans: [(0.0, rng.range(0.3, 1.2) * len), (0.0, 1.0)],
        moved: [Moved::Along, Moved::X, Moved::Y, Moved::Turned][rng.below(4)], flip: rng.below(2) == 0, plane: false }
}
/// Long spans that meet at several places.
fn wide(rng: &mut Rng) -> Pair {
    let one = |rng: &mut Rng| {
        let c = [rng.range(-0.6, 0.6), rng.range(-0.6, 0.6)];
        let ang = rng.range(0.0, 6.28);
        match rng.below(4) {
            0 => (Shape::Line(c, ang), (-rng.range(0.5, 3.0), rng.range(0.5, 3.0))),
            3 => { let n = 4 + rng.below(4); let net = (0..n).map(|_| [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)]).collect();
                (Shape::Net(3, net, (1..n - 3).map(|i| i as f64 / (n - 3) as f64).collect()), (0.0, 1.0)) }
            k => { let a = rng.range(0.4, 1.2); let b = if k == 1 { a } else { a * rng.range(0.3, 0.95) }; let t = rng.range(-3.0, 3.0); (Shape::Round(c, [a, b], ang), (t, t + rng.range(2.0, 6.2))) }
        }
    };
    let (a, b) = (one(rng), one(rng));
    Pair { curves: [a.0, b.0], spans: [a.1, b.1], moved: [Moved::X, Moved::Y, Moved::Turned][rng.below(3)], flip: false, plane: false }
}
fn draw(rng: &mut Rng, mode: &str) -> Pair {
    match mode { "author" => drawn(rng, false, false), "thin" => drawn(rng, true, false), "plane" => drawn(rng, false, true), "thinplane" => drawn(rng, true, true),
        "tip" => tip(rng, false), "tipplane" => tip(rng, true), "wavy" => wavy(rng), "wide" => wide(rng), "nettouch" => {
            // Two splines, or a spline and a round, that cross at a shallow angle or all but touch.
            let len = rng.log_uniform(1e-2, 1.0);
            let net = |rng: &mut Rng, bow: f64, lean: f64, off: f64| { let n = 4 + rng.below(3); let v: Vec<[f64; 2]> = (0..n).map(|i| { let u = i as f64 / (n - 1) as f64 * 2.0 - 1.0; [len * u, len * (bow * u * u + lean * u) + off + 0.02 * bow * len * rng.range(-1.0, 1.0)] }).collect(); Shape::Net(3, v, (1..n - 3).map(|i| i as f64 / (n - 3) as f64).collect()) };
            let lean = rng.log_uniform(1e-6, 0.3); let bow = rng.range(0.05, 0.4); let off = eps() * rng.log_uniform(1e-3, 1e3);
            let own = net(rng, bow, lean, -off);
            let (other, span) = if rng.below(2) == 0 { (net(rng, -0.7 * bow, 0.0, 0.0), (0.0, 1.0)) } else { (Shape::Line([0.0, 0.0], 0.0), (-len, len)) };
            Pair { curves: [own, other], spans: [(0.0, 1.0), span], moved: [Moved::X, Moved::Y, Moved::Turned][rng.below(3)], flip: false, plane: false }
        }
        "onecurve" => {
            let (own, _, _) = round(rng, false, false);
            let t = rng.range(0.0, 3.0);
            Pair { curves: [own.clone(), own], spans: [(t, t + rng.range(0.6, 2.0)), (t + rng.range(-1.0, 0.4), t + rng.range(0.7, 2.5))],
                moved: [Moved::X, Moved::Y, Moved::Turned, Moved::Longer][rng.below(4)], flip: false, plane: rng.below(2) == 0 }
        }
        "joinplane" => {
            // A circle that runs on both ways, and an ellipse that stops some tens of zeros past the shallow root.
            let z = eps();
            let x = rng.log_uniform(8.0, 3000.0) * z;
            let ((own, at, _), (other, on, so)) = (round(rng, true, false), round(rng, false, false));
            let most = z * 0.7071067811865476 * (1.0 - rng.log_uniform(1e-4, 0.5));
            let (s, c) = (most / x).sin_cos();
            let own = match own { Shape::Round([p, q], ax, a) => Shape::Round([p * c - q * s, p * s + q * c], ax, a + most / x), o => o };
            let mut spans = [(at - 0.3, at + 0.3), (on - 0.3, on + x / so)];
            if rng.below(2) == 0 { spans[1] = (on - x / so, on + 0.3) }
            Pair { curves: [own, other], spans, moved: [Moved::X, Moved::Y, Moved::Turned, Moved::Longer][rng.below(4)], flip: rng.below(4) == 0, plane: true }
        }
        "wideplane" => { let mut p = wide(rng); while p.curves.iter().any(|c| matches!(c, Shape::Net(..))) { p = wide(rng) } p.plane = true; p } "touchend" => {
            let z = eps();
            let ((own, at, sp), (other, on, so)) = (round(rng, false, false), if rng.below(3) == 0 { (Shape::Line([0.0, 0.0], 0.0), 0.0, 1.0) } else { round(rng, true, false) });
            let bend = |s: &Shape, t: f64, v: f64| match s { Shape::Round(_, [a, b], _) => a * b / (v * v * v), _ => 0.0 };
            let k = (bend(&own, at, sp) - bend(&other, on, so)).abs().max(1e-3);
            let x = (2.0 * z * rng.range(0.1, 2.0) / k).sqrt();
            let off = z * rng.range(-1.0, 1.0);
            let own = match own { Shape::Round([p, q], ax, a) => Shape::Round([p, q + off], ax, a), o => o };
            let mut spans = [(at - 0.3, at + x / sp), (on - 0.3, on + 0.3)];
            match rng.below(3) { 0 => spans[1] = (on - x * rng.range(0.1, 1.5) / so, on + 0.3), 1 => spans[1] = (on - 0.3, on + x * rng.range(0.1, 1.5) / so), _ => {} }
            Pair { curves: [own, other], spans, moved: [Moved::X, Moved::Y, Moved::Turned, Moved::Longer][rng.below(4)], flip: rng.below(2) == 0, plane: rng.below(2) == 0 }
        } "touch" | "touchplane" | "touchthin" | "touchthinplane" => {
            let c = [rng.below(2) == 0, rng.below(2) == 0];
            let ((own, at, _), (other, on, _)) = (round(rng, c[0], mode.contains("thin")), round(rng, c[1], mode.contains("thin")));
            let off = eps() * rng.range(-0.5, 0.5);
            let own = match own { Shape::Round([x, y], ax, a) => Shape::Round([x, y + off], ax, a), o => o };
            Pair { curves: [own, other], spans: [(at - 0.3, at + 0.3), (on - 0.3, on + 0.3)], moved: [Moved::X, Moved::Turned][rng.below(2)], flip: false, plane: mode.ends_with("plane") }
        } _ => panic!("{mode}") }
}

/// The text less a hit's new field.
fn bare(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find(", reach: ") {
        out.push_str(&rest[..i]);
        let tail = &rest[i + 9..];
        if let Some(t) = tail.strip_prefix("None") { rest = t } else if tail.starts_with("Some(Reach(") { rest = &tail[tail.find("))").unwrap() + 2..] } else { out.push_str(", reach: "); rest = tail }
    }
    out.push_str(rest);
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (what, mode, seed, n) = (args[1].as_str(), args.get(2).map_or("author", |s| s), args.get(3).map_or(1, |s| s.parse::<u64>().unwrap()), args.get(4).map_or(1000, |s| s.parse::<usize>().unwrap()));
    let mut rng = Rng::from_seed(seed);
    std::thread::Builder::new().stack_size(64 << 20).spawn({ let (what, mode) = (what.to_string(), mode.to_string()); move || run(&what, &mode, seed, n, &mut rng) }).unwrap().join().unwrap();
}
fn turn(pair: &Pair, middle: &Said, side: f64) -> Option<(f64, f64)> {
    let turned = |by: f64| pair.read(side * by) != *middle;
    let mut hi = (0..26).map(|k| 1e-3 * eps() * 2f64.powi(k)).find(|&by| turned(by))?;
    let mut lo = 0.0;
    for _ in 0..22 { let by = 0.5 * (lo + hi); if turned(by) { hi = by } else { lo = by } }
    Some((lo, hi))
}
fn run(what: &str, mode: &str, seed: u64, n: usize, rng: &mut Rng) {
    match what {
        "identity" => {
            use std::hash::{Hash, Hasher};
            for i in 0..n {
                let pair = draw(rng, mode);
                let (said, met, rec) = pair.full(0.0);
                let mut h = std::collections::hash_map::DefaultHasher::new();
                (bare(&met), rec).hash(&mut h);
                println!("{i} {said:?} {:x}", h.finish());
            }
        }
        // Each box against its members.
        "members" => {
            let (mut mid, mut turns, mut closed, mut bad, mut shown) = (0, 0, 0, 0, 0);
            let past_hi: f64 = std::env::var("PAST").map_or(3e-2, |e| e.parse().unwrap());
            for i in 0..n {
                let pair = draw(rng, mode);
                let middle = pair.read(0.0);
                let side = [1.0, -1.0][rng.below(2)];
                let past = rng.log_uniform(1e-6, past_hi);
                if middle.0.as_ref().is_none_or(|v| v.is_empty()) || middle.1 > 0 { continue }
                mid += 1;
                let Some((_, hi)) = turn(&pair, &middle, side) else { continue };
                turns += 1;
                let half = if std::env::var("ANY").is_ok() { hi * rng.log_uniform(0.02, 1.03) } else { hi * (1.0 + past) };
                let sym = std::env::var("SYM").is_ok();
                let boxed = if sym { leaf(-half, half, |p| pair.read(p)) } else { pair.read(Interval::from_bounds(-half, half)) };
                if boxed.0.is_none() || boxed.1 > 0 { continue }
                closed += 1;
                for by in [-1.0, -0.999, -0.5, 0.0, 0.5, 0.999, 1.0] {
                    let (member, why, _) = pair.full(by * half);
                    if member.0 != boxed.0 {
                        bad += 1;
                        if shown < 4 { shown += 1; println!("BAD #{i} by {by} of {half:e} box {boxed:?} member {member:?} {why}\n  {pair:?}"); }
                        break;
                    }
                }
            }
            println!("{what} {mode} seed {seed}: {mid} middles, {turns} turns, {closed} boxes answer, {bad} with a member that differs");
        }
        // The widths a box answers at, a line a pose: a share of the way to the turn.
        "cost" => {
            for i in 0..n {
                let pair = draw(rng, mode);
                let middle = pair.read(0.0);
                if middle.0.as_ref().is_none_or(|v| v.is_empty()) || middle.1 > 0 { continue }
                let Some((lo, _)) = [1.0, -1.0].map(|s| turn(&pair, &middle, s)).into_iter().flatten().min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
                let ok = |share: f64| { let h = lo * share; let b = if std::env::var("SYM").is_ok() { leaf(-h, h, |p| pair.read(p)) } else { pair.read(Interval::from_bounds(-h, h)) }; b.0.is_some() && b.1 == 0 };
                let s: String = [0.99, 0.9, 0.5, 0.1, 0.01, 1e-3, 1e-4, 1e-5, 1e-7, 0.0].map(|x| if ok(x) { '1' } else { '0' }).iter().collect();
                println!("{i} {s} {lo:e} {:?} {}", middle.0, if s.contains('1') { "" } else { "never" });
            }
        }
        // Each meeting of a box, its place as the join has it, against each member's own.
        #[cfg(feature = "head")]
        "listed" => {
            let (mut asked, mut out, mut worst, mut shown, mut und) = (0, [0, 0], 0.0f64, 0, 0usize);
            for i in 0..n {
                let mut pair = draw(rng, mode);
                pair.flip = false;
                if std::env::var("NETS").is_err() && pair.curves.iter().any(|c| matches!(c, Shape::Net(..))) { continue }
                let h = eps() * rng.log_uniform(1e-3, 0.3);
                let places = pair.with(Interval::from_bounds(-h, h), |a, b| (if pair.plane { plane(a, b) } else { meet(a, b, band()) }).ok().map(|m| m.points.iter().map(|m| {
                    let at = |s: &Span<'_, Interval>, hit: Hit<Interval>| { let p = geom_brep::curve_pair::review_place(s, hit); (p.lo(), p.hi()) };
                    (at(a, m.on_a), at(b, m.on_b), matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. })), matches!(m.kind, geom_brep::curve_pair::MeetingKind::Undecided))
                }).collect::<Vec<_>>()));
                let Some(places) = places else { continue };
                for by in [-1.0, -0.5, 0.5, 1.0] {
                    let own = pair.with(by * h, |a, b| (if pair.plane { plane(a, b) } else { meet(a, b, band()) }).ok().map(|m| m.points.iter().map(|m| (a.at(m.on_a), b.at(m.on_b))).collect::<Vec<_>>()));
                    let Some(own) = own else { continue };
                    if own.len() != places.len() { continue }
                    for (o, p) in own.iter().zip(&places).filter(|(_, p)| p.2) {
                        asked += 1; und += usize::from(p.3);
                        for (side, t, (lo, hi)) in [(0, o.0, p.0), (1, o.1, p.1)] {
                            let past = (lo - t).max(t - hi);
                            if past > 1e-15 + 4e-16 * t.abs() && past < 0.01 { out[side] += 1; worst = worst.max(past);
                                if shown < 3 { shown += 1; println!("OUT #{i} side {side} by {by} of {h:e}: member {t:e}, place {lo:e}..{hi:e}, past {past:e}: {pair:?}") } }
                        }
                    }
                }
            }
            println!("listed {mode}: {asked} members' meetings asked ({und} of no decided kind), {out:?} places missed, by at most {worst:e}");
        }
        #[cfg(feature = "head")]
        "hold" => hold(rng, n),
        "one" => {
            let mut p = draw(rng, mode);
            for _ in 0..n { p = draw(rng, mode) }
            let h: f64 = std::env::var("HALF").unwrap().parse().unwrap();
            println!("{p:?}");
            println!("box {:?}", p.full(Interval::from_bounds(-h, h)));
            for by in [-1.0, -0.5, 0.0, 0.5, 1.0] { println!("{by} {:?}", p.full(by * h)); }
        }
        _ => panic!("{what}"),
    }
}

#[cfg(feature = "head")]
fn hold(rng: &mut Rng, n: usize) {
    use geom_brep::curve_pair::review_place;
    let z = eps();
    let (mut asked, mut unb, mut out, mut worst, mut shown) = ([0; 3], [0; 3], [0; 3], [0.0f64; 3], 0);
    let least: f64 = std::env::var("BEND").map_or(0.15, |e| e.parse().unwrap());
    let most: f64 = std::env::var("BENDHI").map_or(1e4, |e| e.parse().unwrap());
    for _ in 0..n {
        let which = rng.below(3);
        let bend = z * rng.log_uniform(least, most);
        let far = [0.0, 0.0, 10.0, 1000.0][rng.below(4)];
        fn oval<T: StoresFoot>(far: f64, a: f64, b: f64) -> Curve3<T> { let k = T::from_f64; Curve3::Ellipse(Ellipse::new(Frame::new(Point3::new(k(far), k(far), k(0.0)), Vec3::unit_z(), Vec3::unit_x()), Size::fixture(k(a)), Size::fixture(k(b)))) }
        fn spiric<T: StoresFoot + geom_core::Decide>(far: f64, big: f64, small: f64, off: f64) -> Curve3<T> { let k = T::from_f64; Curve3::Spiric { frame: Frame::new(Point3::new(k(far), k(far), k(0.0)), Vec3::unit_z(), Vec3::unit_x()), ring: geom::RingTorus::fixture(k(big), k(small), geom_core::Tol::witness()), offset: k(off) } }
        let (own, boxed, mid, run, what): (Curve3<f64>, Curve3<Interval>, f64, (f64, f64), String) = match which {
            0 => {
                let a = rng.log_uniform(1e-2, 3.0);
                let b = (bend * a).sqrt().min(0.99 * a);
                if b < 10.0 * z { continue }
                let mid = rng.range(-3.0, 3.0) * b / a;
                (oval(far, a, b), oval(far, a, b), mid, (mid - 0.1, mid + 0.1), format!("oval {a:e} {b:e}"))
            }
            1 => {
                let small = rng.log_uniform(0.01, 1.0);
                let big = small * rng.log_uniform(1.05, 5.0);
                let gap = rng.log_uniform(1e-9, 0.5);
                let off = (big - small) * (1.0 - gap);
                let mid = core::f64::consts::PI + rng.range(-3.0, 3.0) * gap.sqrt();
                (spiric(far, big, small, off), spiric(far, big, small, off), mid, (mid - 0.1, mid + 0.1), format!("spiric {big:e} {small:e} {off:e}"))
            }
            _ => {
                let d = 2 + rng.below(2);
                let n = d + 1 + rng.below(4);
                let thin = (bend * 0.5).sqrt();
                let net = (0..n).map(|i| { let u = 2.0 * i as f64 / (n - 1) as f64 - 1.0; [far + 0.7 * u * u + 0.05 * rng.range(-1.0, 1.0), far + thin * u * rng.range(0.5, 1.5)] }).collect();
                let inner = (1..n - d).map(|i| i as f64 / (n - d) as f64).collect();
                let s = Shape::Net(d, net, inner);
                // Beside its slowest place, half the time.
                let c = curve::<f64>(&s, None);
                let slow = (1..1000).map(|i| i as f64 / 1000.0).min_by(|&a, &b| c.deriv(a).norm().total_cmp(&c.deriv(b).norm())).unwrap();
                let mid = if rng.below(2) == 0 { rng.range(0.1, 0.9) } else { (slow + rng.range(-3.0, 3.0) * thin).clamp(0.01, 0.99) };
                (c, curve(&s, None), mid, (0.0, 1.0), format!("{s:?}"))
            }
        };
        let (p, d) = own.ders1(mid);
        let speed = d.norm();
        if !(speed > 0.0) { continue }
        let along = d * (1.0 / speed);
        let across = Vec3::unit_z().cross(along);
        let across = if which == 1 { let c = own.deriv2(mid); let c = c - along * c.dot(along); c * (1.0 / c.norm()) } else { across };
        let middle = p + across * (z * rng.range(-1.0, 1.0));
        let ang = rng.range(0.0, 6.283185307179586);
        let way = along * ang.cos() + across * ang.sin();
        let half = z * rng.log_uniform(1e-3, 1.5);
        let k = Interval::from_f64;
        let span = Span::new(&boxed, (k(run.0), k(run.1)));
        let own_span = Span::new(&own, run);
        let point = Point3::new(k(middle.x), k(middle.y), k(middle.z)) + Vec3::new(k(way.x), k(way.y), k(way.z)) * Interval::from_bounds(-half, half);
        let Ok(Some(hit @ Hit::On { t, .. })) = span.contact(point, k(mid), band()) else { continue };
        asked[which] += 1;
        let place = review_place(&span, hit);
        if !(place.lo().is_finite() && place.hi().is_finite()) { unb[which] += 1; continue }
        let wide = 0.5 * (place.hi() - place.lo());
        for by in [-1.0, -0.8, -0.6, -0.3, 0.3, 0.6, 0.8, 1.0] {
            let q = middle + way * (by * half);
            let Ok(Some(Hit::On { t: foot, .. })) = own_span.contact(q, mid, band()) else { continue };
            let gone = (foot - t.lo()).abs();
            if gone * speed < 1e-4 * z { continue }
            let past = gone / wide;
            worst[which] = worst[which].max(past);
            if past > 1.0 + 1e-6 {
                out[which] += 1;
                if shown < 60 { shown += 1; if gone * speed < 3.0 * bend && which == 0 { println!("PIN middle {middle:?} way {way:?} half {half:e} mid {mid:e}") } println!("OUT x{past:.3}: {what} far {far} at {mid:e}; bend {:.3} zeros; half {:.3} zeros, by {by}; held {:e} member {foot:e} place {:e}..{:e}; {:.3} zeros past", bend / z, half / z, t.lo(), place.lo(), place.hi(), (gone - wide) * speed / z); }
                break;
            }
        }
    }
    println!("hold eps {z:e} bend {least}..{most}: oval, spiric, spline: asked {asked:?} unbounded {unb:?} out {out:?} worst {worst:?}");
}
