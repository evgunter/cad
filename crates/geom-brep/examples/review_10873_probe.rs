//! Review probe of PR 10873: draws dumped, to compare builds draw by draw.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code)]

use geom::Curve3;
use geom_core::k_stats::Bracket;
use geom_core::{Interval, Point3, Sign, UnitVec3, Vec3};
use geom_core::test_support::RawEnds as _;
use std::io::Write as _;
use test_utils::fuzz;

use geom_brep::curve_pair::{EdgePairPose, Pose, Span, meet, pose};

type Seg<T> = (Point3<T>, Point3<T>);
const E: f64 = 1e-8;

fn on<T: geom::StoresFoot, R>(a: Seg<T>, b: Seg<T>, f: impl FnOnce(&Span<'_, T>, &Span<'_, T>) -> R) -> R {
    let c = |(p, q): Seg<T>| {
        let run: Vec3<T> = q - p;
        (Curve3::line(p, UnitVec3::squared(run)), run.norm())
    };
    let ((ca, la), (cb, lb)) = (c(a), c(b));
    f(&Span::new(&ca, (T::zero(), la)), &Span::new(&cb, (T::zero(), lb)))
}

/// (stands apart, end to end), pose word, open names, all names+signs.
fn posed<T: geom::StoresFoot>(a: Seg<T>, b: Seg<T>) -> ([Option<Sign>; 2], String, usize, Vec<String>) {
    let bracket = Bracket::open();
    let p = on(a, b, |a, b| pose(a, b, band()));
    let log = bracket.finish();
    let ans = [EdgePairPose::StandsApart, EdgePairPose::EndToEnd]
        .map(|q| log.verdicts.iter().find(|v| v.predicate == q.erased()).map(|v| v.sign));
    let w = match p {
        Ok(Pose::Apart) => "Apart".into(),
        Ok(Pose::Run { .. }) => "Run".into(),
        Ok(Pose::Coincident { .. }) => "Coincident".into(),
        Ok(Pose::Tangent(_)) => "Tangent".into(),
        Ok(Pose::Generic(v)) => format!("Generic{}", v.len()),
        Err(_) => "Refused".into(),
    };
    let names = log.verdicts.iter().map(|v| format!("{:?}{:?}", v.predicate, v.sign)).collect();
    (ans, w, log.escalations.len(), names)
}

fn met(a: Seg<f64>, b: Seg<f64>) -> String {
    let bracket = Bracket::open();
    let m = on(a, b, |a, b| meet(a, b, band()));
    let log = bracket.finish();
    let s = match m {
        Ok(m) => {
            let inside = m.points.iter().filter(|p| matches!((&p.on_a, &p.on_b), (geom_brep::curve_pair::Hit::On { .. }, geom_brep::curve_pair::Hit::On { .. }))).count();
            format!("ok shared={:?} points={} inside={inside} und={}", m.shared.is_some(), m.points.len(), m.undecided.is_some())
        }
        Err(r) => format!("REFUSED found={}", r.found.len()),
    };
    format!("{s} open={}", log.escalations.len())
}

fn rot(rng: &mut fuzz::Rng) -> [Vec3<f64>; 3] {
    if rng.below(3) == 0 {
        return [Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.), Vec3::new(0., 0., 1.)];
    }
    loop {
        let mut v = || Vec3::new(rng.range(-1., 1.), rng.range(-1., 1.), rng.range(-1., 1.));
        let (a, b) = (v(), v());
        if a.norm() > 0.2 && a.cross(b).norm() > 0.2 {
            let x = a * (1.0 / a.norm());
            let z = a.cross(b);
            let z = z * (1.0 / z.norm());
            return [x, z.cross(x), z];
        }
    }
}

/// An upper bound on the least distance, tight for segments: the least over
/// ends' feet and the crossing's own points, from differences.
fn dist((a0, a1): Seg<f64>, (b0, b1): Seg<f64>) -> f64 {
    let (da, db, w) = (a1 - a0, b1 - b0, b0 - a0);
    // |w + t db - s da|
    let at = |s: f64, t: f64| (w + db * t - da * s).norm();
    let (aa, bb, ab) = (da.dot(da), db.dot(db), da.dot(db));
    let cl = |x: f64| x.max(0.0).min(1.0);
    let mut d = f64::INFINITY;
    for t in [0.0, 1.0] {
        d = d.min(at(cl((w + db * t).dot(da) / aa), t));
    }
    for s in [0.0, 1.0] {
        d = d.min(at(s, cl((da * s - w).dot(db) / bb)));
    }
    let n = da.cross(db);
    let nn = n.dot(n);
    if nn > 0.0 {
        let mut s = cl(w.cross(db).dot(n) / nn);
        let mut t = cl(w.cross(da).dot(n) / nn);
        for _ in 0..4 {
            d = d.min(at(s, t));
            t = cl((s * ab - w.dot(db)) / bb);
            s = cl((t * ab + w.dot(da)) / aa);
        }
    }
    d
}

/// A pair about a near place: a kind of place, a gap, an angle, lengths.
fn near(rng: &mut fuzz::Rng, far: bool) -> (Seg<f64>, Seg<f64>, &'static str) {
    let [x, y, z] = rot(rng);
    let (lo, hi) = if std::env::var_os("PROBE_WILD").is_some() { (1e-7, 1e3) } else { (1e-3, 30.0) };
    let (la, lb) = (rng.log_uniform(lo, hi), rng.log_uniform(lo, hi));
    let turn = match rng.below(6) {
        0 => rng.log_uniform(1e-12, 1e-6),
        1 => rng.log_uniform(1e-9, 0.3),
        2 => std::f64::consts::FRAC_PI_2 + rng.log_uniform(1e-12, 1e-2) * if rng.below(2) == 0 { 1. } else { -1. },
        3 => std::f64::consts::FRAC_PI_2,
        4 => 0.0,
        _ => rng.range(0.0, std::f64::consts::PI),
    };
    let turn = if rng.below(2) == 0 { turn } else { std::f64::consts::PI - turn };
    let (s, c) = turn.sin_cos();
    let c = if turn == std::f64::consts::FRAC_PI_2 { 0.0 } else { c };
    let db = x * c + y * s;
    let mut place = || match rng.below(5) {
        0 => 0.0,
        1 => 1.0,
        2 => 0.5,
        3 => rng.range(0.0, 1.0),
        _ => rng.log_uniform(1e-9, 1e-2),
    };
    let (sa, sb) = (place(), place());
    let gap = match rng.below(6) {
        0 => 0.0,
        1 => E * (1.0 + rng.range(-1e-3, 1e-3)),
        2 => 1e-9 * (1.0 + rng.range(-1e-3, 1e-3)),
        3 => rng.log_uniform(1e-10, 1e-9),
        4 => rng.range(1e-9, 2e-8),
        _ => rng.log_uniform(1e-10, 1e-6),
    };
    let gap = if std::env::var_os("TIGHT").is_some() { [E, 1e-9][rng.below(2)] + rng.range(-4e-12, 4e-12) } else { gap };
    let dir = match rng.below(5) {
        0 => x,
        1 => y,
        2 => z,
        3 => db,
        _ => {
            let v = x * rng.range(-1., 1.) + y * rng.range(-1., 1.) + z * rng.range(-1., 1.);
            v * (1.0 / v.norm())
        }
    };
    let o = if far { rng.range(-1e3, 1e3) } else { 0.0 };
    let o = Point3::new(o, -o * 0.7, o * 0.3);
    let p = o + x * 0.25;
    let q = p + dir * gap;
    let kind = match (sa == 0. || sa == 1., sb == 0. || sb == 1.) {
        (true, true) => "endend",
        (false, false) => "inin",
        _ => "tee",
    };
    ((p - x * (la * sa), p + x * (la * (1. - sa))), (q - db * (lb * sb), q + db * (lb * (1. - sb))), kind)
}

/// Draws dumped for a comparison of two builds, and `Apart` against the distance.

fn probe_dump_f64() {
    let out = std::env::var("PROBE_OUT").unwrap();
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let n: usize = std::env::var("PROBE_N").unwrap().parse().unwrap();
    for far in [false, true] {
        let mut rng = fuzz::Rng::from_seed(fuzz::seed() ^ u64::from(far));
        let slack = if far { 3e-12 } else { 1e-14 };
        let (mut wrong, mut apart, mut worst) = (0, 0, f64::INFINITY);
        for i in 0..n {
            let (a, b, kind) = near(&mut rng, far);
            let ab = posed(a, b);
            let ba = posed(b, a);
            let d = dist(a, b);
            for r in [&ab, &ba] {
                if r.0[0] == Some(Sign::Positive) || r.1 == "Apart" {
                    apart += 1;
                    worst = worst.min(d);
                    if d < E - slack {
                        wrong += 1;
                        println!("WRONG far={far} {i} {kind} d={d:e} {a:?} {b:?}");
                    }
                }
            }
            writeln!(f, "{far} {i} {kind} d={d:.3e}\t{:?}\t{:?}\t{} {}\t{}\t{}\t{a:?}{b:?}",
                (ab.0, &ab.1, ab.2), (ba.0, &ba.1, ba.2),
                u8::from(ab.0 == ba.0), u8::from(ab.1 == ba.1), met(a, b), met(b, a)).unwrap();
        }
        println!("far={far}: apart {apart}, wrong {wrong}, least distance called apart {worst:e}");
    }
}

/// Boxes about near pairs: every member's answers are the box's, where the
/// box leaves nothing open; `StandsApart` and `EndToEnd` and the whole record.

fn probe_boxes() {
    let out = std::env::var("PROBE_OUT").unwrap();
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let n: usize = std::env::var("PROBE_N").unwrap().parse().unwrap();
    let mut rng = fuzz::Rng::from_seed(fuzz::seed());
    let (mut quiet, mut silent, mut silent_all) = (0, 0, 0);
    let mut seeds = fuzz::Rng::from_seed(fuzz::seed() ^ 0x55);
    for i in 0..n {
        rng = fuzz::Rng::from_seed(seeds.next_u64());
        let far = rng.below(3) == 0 || std::env::var_os("TIGHT").is_some();
        let (a, b, kind) = near(&mut rng, far);
        let half = if std::env::var_os("TIGHT").is_some() { rng.log_uniform(1e-14, 1e-11) } else if rng.below(4) == 0 { 0.0 } else { rng.log_uniform(1e-13, if std::env::var_os("PROBE_WILD").is_some() { 10.0 } else { 1e-2 }) };
        let ends = [a.0, a.1, b.0, b.1];
        let mut wide = |x: f64| {
            let h = if rng.below(3) == 0 { half } else { 0.0 };
            Interval::from_bounds(x - h, x + h)
        };
        let boxed = ends.map(|p| Point3::new(wide(p.x), wide(p.y), wide(p.z)));
        let over = posed((boxed[0], boxed[1]), (boxed[2], boxed[3]));
        // The members' own screens: how many different answers 200 of them give.
        let split = if std::env::var_os("PROBE_SPLIT").is_some() {
            let mut own = fuzz::Rng::from_seed(i as u64 + 1);
            let mut seen: Vec<String> = Vec::new();
            for k in 0..200 {
                let m = boxed.map(|q| {
                    let mut w = |x: Interval| match if k == 0 { 2 } else { own.below(4) } {
                        0 => x.lo(),
                        1 => x.hi(),
                        2 => 0.5 * (x.lo() + x.hi()),
                        _ => own.range(x.lo(), x.hi()),
                    };
                    Point3::new(w(q.x), w(q.y), w(q.z))
                });
                let one = format!("{:?}", posed((m[0], m[1]), (m[2], m[3])).0);
                if !seen.contains(&one) { seen.push(one); }
            }
            format!("{seen:?}").replace(' ', "")
        } else { String::new() };
        writeln!(f, "{i} {kind} {half:e} {:?} {} {}\t{split}\t{boxed:?}", over.0, over.1, over.2).unwrap();
        if over.2 > 0 {
            continue;
        }
        quiet += 1;
        for k in 0..6 {
            let m = boxed.map(|q| {
                let mut w = |x: Interval| match if k == 0 { 2 } else { rng.below(3) } {
                    0 => x.lo(),
                    1 => x.hi(),
                    _ => 0.5 * (x.lo() + x.hi()),
                };
                Point3::new(w(q.x), w(q.y), w(q.z))
            });
            let one = posed((m[0], m[1]), (m[2], m[3]));
            if one.0 != over.0 {
                silent += 1;
                if silent < 12 { println!("SILENT screens {i} {kind} half {half:e} far {far}: box {:?} {} member {:?} {}\n   {m:?}", over.0, over.1, one.0, one.1); }
                break;
            } else if one.3 != over.3 {
                silent_all += 1;
                if silent_all < 6 { println!("parts later {i} {kind} half {half:e}: {:?} | {:?}", over.3, one.3); }
                break;
            }
        }
    }
    println!("quiet {quiet} of {n}; silent at the screens {silent}; parts later in the record {silent_all}");
}

fn timed<T: geom::StoresFoot>(label: &str, k: usize, lift: impl Fn(f64) -> T) {
    let mut rng = fuzz::Rng::from_seed(7);
    let mut p = || Point3::new(lift(rng.range(0., 2.)), lift(rng.range(0., 2.)), lift(rng.range(0., 2.)));
    let pairs: Vec<_> = (0..k).map(|_| ((p(), p()), (p(), p()))).collect();
    let grid: Vec<_> = {
        let mut rng = fuzz::Rng::from_seed(9);
        let mut p = || Point3::new(lift(rng.below(3) as f64), lift(rng.below(3) as f64), lift(rng.below(3) as f64));
        (0..).map(|_| ((p(), p()), (p(), p()))).filter(|(a, b)| {
            let ok = |s: &Seg<T>| T::zero().max((s.1 - s.0).norm()).to_f64_mid() > 0.5;
            ok(a) && ok(b)
        }).take(k).collect()
    };
    for (what, set) in [("drawn", &pairs), ("grid", &grid)] {
        let mut best = f64::INFINITY;
        for _ in 0..7 {
            let t = std::time::Instant::now();
            for &(a, b) in set {
                std::hint::black_box(on(a, b, |a, b| pose(a, b, band())).is_ok());
            }
            best = best.min(t.elapsed().as_secs_f64());
        }
        println!("{label} {what}: {:.0} ns a pose", best / k as f64 * 1e9);
    }
}

trait Mid { fn to_f64_mid(self) -> f64; }
impl<T: geom_core::Real> Mid for T {
    fn to_f64_mid(self) -> f64 {
        // A debug print is the one scalar-generic way out.
        let s = format!("{self:?}");
        let mut v = s.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e')).filter_map(|w| w.parse::<f64>().ok());
        v.next().unwrap_or(1.0)
    }
}


fn probe_price() {
    timed::<f64>("f64", 4000, |x| x);
    timed::<Interval>("Interval", 1000, |x| Interval::from_bounds(x, x));
}

fn band() -> geom_core::Band {
    geom_core::Band::new(1e-9, 1e-8).unwrap()
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("dump") => probe_dump_f64(),
        Some("boxes") => probe_boxes(),
        Some("sym") => probe_sym(),
        _ => probe_price(),
    }
}

type S = geom_core::Sym<Interval>;

/// A pair whose ends move by one or two parameters, at any scalar.
fn moved<T: geom::StoresFoot>(ends: [Point3<f64>; 4], by: &[(usize, usize, Vec3<f64>)], t: [T; 2]) -> (Seg<T>, Seg<T>) {
    let mut e = ends.map(|p| p.map(T::from_f64));
    for &(end, k, d) in by {
        e[end] = e[end] + Vec3::new(T::from_f64(d.x), T::from_f64(d.y), T::from_f64(d.z)) * t[k];
    }
    ((e[0], e[1]), (e[2], e[3]))
}

/// Symbolic boxes, as a leaf runs them: an edge's end sliding along its own
/// line, or another way, or two of them. Every member's screens are the box's,
/// and its overlap where the box records one.
fn probe_sym() {
    use geom_core::sym::{ParamSymbol, SymBudget, SymRetry, SymRules, with_session_retry};
    let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("PROBE_OUT").unwrap()).unwrap());
    let n: usize = std::env::var("PROBE_N").unwrap().parse().unwrap();
    let mut seeds = fuzz::Rng::from_seed(fuzz::seed() ^ 0x77);
    let (mut quiet, mut screens, mut overlaps, mut touching) = (0, 0, 0, 0);
    for i in 0..n {
        let mut rng = fuzz::Rng::from_seed(seeds.next_u64());
        let far = rng.below(4) == 0;
        let (a, b, kind) = near(&mut rng, far);
        let ends = [a.0, a.1, b.0, b.1];
        let half = [rng.log_uniform(1e-10, 1e-7), rng.log_uniform(1e-7, 1e-3)][rng.below(2)];
        let mut by = Vec::new();
        for k in 0..1 + rng.below(2) {
            let end = rng.below(4);
            let own = ends[end ^ 1] - ends[end];
            let own = own * (1.0 / own.norm());
            let d = match rng.below(4) { 0 => Vec3::new(0.0, 0.0, 1.0), 1 => Vec3::new(rng.range(-1., 1.), rng.range(-1., 1.), 0.0), _ => own };
            by.push((end, k, d));
            if rng.below(3) == 0 { by.push((end ^ 1, k, d)); }
        }
        let budget = SymBudget { max_terms: 4096, max_degree: 128 };
        let (over, _) = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
            let t = [1, 2].map(|k| S::param_over(ParamSymbol::new(k), Interval::from_bounds(-half, half), -half, half));
            let (a, b) = moved::<S>(ends, &by, t);
            posed(a, b)
        });
        let of = |r: &Vec<String>| r.iter().filter(|v| v.contains("Overlap")).cloned().collect::<Vec<_>>();
        let mut seen: Vec<String> = Vec::new();
        for k in 0..40 {
            let mut one = || match if k == 0 { 2 } else { rng.below(4) } { 0 => -half, 1 => half, 2 => 0.0, _ => rng.range(-half, half) };
            let t = [one(), one()];
            let (a, b) = moved::<f64>(ends, &by, t);
            let m = posed(a, b);
            let word = format!("{:?}", m.0);
            if !seen.contains(&word) { seen.push(word); }
            if over.2 == 0 {
                if m.0 != over.0 { screens += 1; if screens < 8 { println!("SCREENS PART {i} {kind} {half:e}: box {:?} member {:?} {ends:?} {by:?} t {t:?}", over.0, m.0); } break; }
                if !of(&over.3).is_empty() && of(&over.3) != of(&m.3) { overlaps += 1; if overlaps < 8 { println!("OVERLAP PARTS {i} {kind} {half:e}: box {:?} member {:?} {ends:?} {by:?} t {t:?}", of(&over.3), of(&m.3)); } break; }
            }
        }
        quiet += usize::from(over.2 == 0);
        touching += usize::from(over.2 == 0 && over.0[0] == Some(Sign::Zero));
        writeln!(f, "{i} {kind} {half:e} {:?} {} {}\t{}\t{ends:?} {by:?}", over.0, over.1, over.2, format!("{seen:?}").replace(' ', "")).unwrap();
    }
    println!("sym: quiet {quiet} of {n}, {touching} of them not apart; screens part {screens}, overlap parts {overlaps}");
}
