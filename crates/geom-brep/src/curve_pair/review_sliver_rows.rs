//! Review harness for PR 10598, claims 1, 2 and 4. `NEAR_E` puts back the
//! escalation as the bend's "near" distance, so one draw is read by both rules.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use core::f64::consts::TAU;
use geom::Curve3;
use geom_core::{Band, Point3, Vec3};
use test_utils::fuzz::{self, Rng};

use super::pose::review_switch;
use super::{Span, meet};

const Z: f64 = 1e-9;

struct Pose {
    c: Curve3<f64>,
    l: Curve3<f64>,
    arc: (f64, f64),
    seg: (f64, f64),
    /// centre-frame data for the oracle: semi-axes, line point and direction.
    ab: (f64, f64),
    o: [f64; 3],
    d: [f64; 3],
}

/// Least distance of the two spans, by the conic's angle: dense about the poles
/// of the small scale, then golden section. All in the conic's frame, whose
/// centre is the origin, and measured from the anchor `o` to keep digits.
fn dist_at(p: &Pose, th: f64, anchor: f64) -> f64 {
    // C(th) - C(anchor), by half angles, so small runs keep their digits.
    let (s, m) = (((th - anchor) / 2.0).sin(), (th + anchor) / 2.0);
    let q = [-2.0 * p.ab.0 * m.sin() * s, 2.0 * p.ab.1 * m.cos() * s, 0.0];
    // o is held relative to C(anchor).
    let w = [q[0] - p.o[0], q[1] - p.o[1], q[2] - p.o[2]];
    let t = (w[0] * p.d[0] + w[1] * p.d[1] + w[2] * p.d[2]).clamp(p.seg.0, p.seg.1);
    let r = [w[0] - t * p.d[0], w[1] - t * p.d[1], w[2] - t * p.d[2]];
    (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt()
}

fn least(p: &Pose, anchor: f64) -> f64 {
    let (a, b) = p.arc;
    let n = 400;
    let f = |t: f64| dist_at(p, t, anchor);
    let mut best = f64::INFINITY;
    let at = |k: usize| a + (b - a) * k as f64 / n as f64;
    let mut kb = 0;
    for k in 0..=n {
        let d = f(at(k));
        if d < best {
            best = d;
            kb = k;
        }
    }
    let (mut lo, mut hi) = (at(kb.saturating_sub(1)), at((kb + 1).min(n)));
    for _ in 0..60 {
        let (x, y) = (
            hi - 0.618_033_988_75 * (hi - lo),
            lo + 0.618_033_988_75 * (hi - lo),
        );
        if f(x) < f(y) { hi = y } else { lo = x }
    }
    best.min(f((lo + hi) / 2.0))
}

/// A short line by a conic, one end `h` off the conic's carrier in the last part
/// of the escalation, the arc stopping about that end's partner.
fn draw(rng: &mut Rng, k: f64) -> (Pose, f64) {
    let e = k * Z;
    let a = rng.log_uniform(1e-3, 1.0);
    let b = a * if rng.below(3) == 0 {
        1.0
    } else {
        rng.log_uniform(1e-3, 1.0)
    };
    let anchor = match rng.below(3) {
        0 => rng.range(-0.02, 0.02),
        1 => TAU / 4.0 + rng.range(-0.2, 0.2),
        _ => rng.range(0.0, TAU),
    };
    // Tangent and normal of the conic at the anchor.
    let (tx, ty) = (-a * anchor.sin(), b * anchor.cos());
    let speed = tx.hypot(ty);
    let (tx, ty) = (tx / speed, ty / speed);
    let phi = rng.log_uniform(1e-3, 0.7) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
    let sigma = match rng.below(4) {
        0 => rng.log_uniform(1e-9, 1e-6),
        1 => rng.log_uniform(1e-6, 1e-2),
        2 => rng.log_uniform(1e-2, 0.3),
        _ => rng.range(0.3, 0.98),
    };
    let cl = (1.0 - sigma * sigma).sqrt();
    let (c, s) = (phi.cos(), phi.sin());
    let d = [cl * (tx * c - ty * s), cl * (tx * s + ty * c), sigma];
    // The line through the anchor's point, off it by up to 1.5 z.
    let off = rng.range(-1.5, 1.5) * Z;
    let lift = rng.range(-1.0, 1.0) * Z;
    let o = [-ty * off, tx * off, lift];
    // The far end: the in-plane gap grows by sin phi, the height by sigma.
    let want = rng.range(0.93, 1.005) * e;
    let grow = (cl * s.abs()).hypot(sigma);
    let far = want / grow;
    let near = if rng.below(2) == 0 {
        rng.log_uniform(1.0, 60.0) * Z / grow
    } else {
        rng.range(-1.0, 3.0) * Z
    };
    // Root past the segment or on it.
    let seg = if rng.below(2) == 0 {
        (-far, -near)
    } else {
        (near.min(far * 0.9), far)
    };
    // The arc: one stop about the far end's partner.
    let run = |m: f64| m / speed;
    let side = if seg.0 < -0.5 * far { -1.0 } else { 1.0 };
    let part = side * far * cl * c + rng.range(-12.0, 12.0) * Z;
    let wide = rng.log_uniform(3.0 * Z, 0.3 * speed.min(b));
    let (x, y) = match rng.below(4) {
        0 => (part, part + wide),
        1 => (part - wide, part),
        2 => (
            part.min(0.0) - rng.range(0.0, 3.0) * Z,
            part.max(0.0) + rng.range(0.0, 3.0) * Z,
        ),
        _ => (-wide, wide),
    };
    let arc = (anchor + run(x), anchor + run(y));
    let l0 = [a * anchor.cos() + o[0], b * anchor.sin() + o[1], o[2]];
    let c = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    ));
    let c = if a == b {
        Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(a),
            Vec3::unit_x(),
        )
    } else {
        c
    };
    let l = Curve3::line(
        Point3::new(l0[0], l0[1], l0[2]),
        geom_core::UnitVec3::squared(Vec3::new(d[0], d[1], d[2])),
    );
    (
        Pose {
            c,
            l,
            arc,
            seg,
            ab: (a, b),
            o,
            d,
        },
        anchor,
    )
}

#[derive(Default, Debug)]
struct Tally {
    drawn: usize,
    /// The bend's bound alone, asked of a root: the rule under review.
    bend_alone: usize,
    /// Of those, the draws whose spans truly meet: what a miss could show on.
    bend_alone_met: usize,
    /// `[head, base]`.
    refused: [usize; 2],
    answered_none: [usize; 2],
    missed: [usize; 2],
    missed_near: [usize; 2],
    to_refusal: usize,
    to_refusal_apart: usize,
    from_refusal: usize,
    changed: usize,
    kept_apart_least: f64,
}

fn sweep(k: f64, n: usize, seed: u64) -> Tally {
    let band = Band::new(Z, k * Z).unwrap();
    let mut rng = fuzz::pinned("review_sliver", seed);
    let mut t = Tally {
        kept_apart_least: f64::INFINITY,
        ..Tally::default()
    };
    for _ in 0..n {
        let (p, anchor) = draw(&mut rng, k);
        if p.arc.1 - p.arc.0 > 6.0 || p.seg.0 >= p.seg.1 {
            continue;
        }
        let (arc, seg) = (Span::new(&p.c, p.arc), Span::new(&p.l, p.seg));
        let known = core::cell::OnceCell::new();
        // Asked only where a rule says "no meeting": the oracle is the dear part.
        let dist = || *known.get_or_init(|| least(&p, anchor));
        for (x, y) in [(&arc, &seg), (&seg, &arc)] {
            t.drawn += 1;
            let mut got = [None; 2];
            for (i, rule) in [None, Some("near-e")].into_iter().enumerate() {
                review_switch::set(rule);
                let r = meet(x, y, band);
                if i == 0 && review_switch::take() {
                    t.bend_alone += 1;
                    t.bend_alone_met += usize::from(dist() < 0.99 * Z);
                }
                got[i] = r.ok().map(|m| m.points.len());
                t.refused[i] += usize::from(got[i].is_none());
                if got[i] == Some(0) {
                    let d = dist();
                    t.answered_none[i] += 1;
                    t.missed[i] += usize::from(d < 0.99 * Z);
                    t.missed_near[i] += usize::from(d > 1.01 * Z && d < 0.99 * k * Z);
                    if d < 0.99 * Z {
                        println!(
                            "MISS rule {i} k {k} d {d:e} arc {:?} seg {:?} ab {:?} o {:?} d {:?}",
                            p.arc, p.seg, p.ab, p.o, p.d
                        );
                    }
                }
            }
            review_switch::set(None);
            if got[0] != got[1] {
                let d = dist();
                t.changed += 1;
                match got {
                    [None, Some(0)] => {
                        t.to_refusal += 1;
                        t.to_refusal_apart += usize::from(d > k * Z);
                        t.kept_apart_least = t.kept_apart_least.min(d / Z);
                    }
                    [None, Some(_)] => t.to_refusal += 1,
                    [Some(_), None] => t.from_refusal += 1,
                    _ => println!("ANSWERS DIFFER {got:?}"),
                }
            }
        }
    }
    t
}

/// Draws for one shard, `REVIEW_N`.
fn n() -> usize {
    std::env::var("REVIEW_N")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(2000)
}

/// The head's rule beside the base's, `[head, base]`, four shards at `K = 10`
/// and one of narrow bands.
#[test]
#[ignore = "review harness: REVIEW_N=20000 cargo nextest run -p geom-brep --lib -E 'test(review_sliver)' --run-ignored all --no-capture"]
fn sliver() {
    let shard: u64 = std::env::var("REVIEW_SHARD")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    for k in std::env::var("REVIEW_K").unwrap_or("10".into()).split(',') {
        let k: f64 = k.parse().unwrap();
        println!("shard {shard} k {k}: {:?}", sweep(k, n(), shard));
    }
}

/// **The other end, against the rule that reads what lies inside alone**: short
/// spans near a second curve they touch. Every read that changes is to go from a
/// refusal to one meeting whose whole short span lies in the other's zero.
#[test]
#[ignore = "review harness: as `sliver`"]
fn other_end() {
    let shard: u64 = std::env::var("REVIEW_SHARD")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    let band = Band::new(Z, 10.0 * Z).unwrap();
    let mut rng = fuzz::pinned("review_other_end", shard);
    let (mut drawn, mut same, mut cured, mut odd, mut off, mut closed) = (0, 0, 0, 0, 0, 0);
    for _ in 0..n() {
        // A circle through the origin, tangent to x there, its centre on y.
        let at = |r: f64, tilt: f64, dy: f64| {
            let y = Vec3::new(0.0, tilt.cos(), tilt.sin());
            let o = Point3::new(0.0, dy, 0.0) + y * r;
            Curve3::circle(
                o,
                Vec3::unit_x().cross(y),
                geom_core::Size::fixture(r.abs()),
                -y * r.signum(),
            )
        };
        let r = rng.log_uniform(1e-3, 1.0);
        let len = rng.log_uniform(8.0 * Z, 6.0 * (r * Z).sqrt());
        let from = -len * rng.range(-0.2, 1.2);
        let own = at(r, 0.0, 0.0);
        let sg = r.signum();
        let short = Span::new(&own, (sg * from / r, sg * (from + len) / r));
        let dy = rng.range(-1.2, 1.2) * Z;
        let tilt = if rng.below(2) == 0 {
            0.0
        } else {
            rng.log_uniform(1e-9, 1e-2)
        };
        let gap = rng.log_uniform(1.0, 200.0) * Z;
        let kind = rng.below(4);
        let q = if rng.below(2) == 0 { 1.0 } else { -1.0 } * rng.log_uniform(1e-3, 1.0);
        let (c, params) = match kind {
            0 => (
                Curve3::line(
                    Point3::new(0.0, dy, 0.0),
                    geom_core::UnitVec3::squared(Vec3::new(1.0, 0.0, tilt)),
                ),
                (-0.1, 0.1),
            ),
            // An arc that lies about the touch, one closed at it, and one that
            // leaves a gap there.
            1 => (at(q, tilt, dy), (-1.0, 1.0)),
            2 => {
                closed += 1;
                (at(q, tilt, dy), (0.0, TAU))
            }
            _ => (
                at(q, tilt, dy),
                (gap / q.abs(), TAU - gap / q.abs() * rng.range(0.0, 1.0)),
            ),
        };
        let other = Span::new(&c, params);
        for (x, y) in [(&short, &other), (&other, &short)] {
            drawn += 1;
            let read = |m: Option<&str>| {
                review_switch::set(m);
                let r = meet(x, y, band);
                review_switch::set(None);
                r
            };
            let (head, base) = (read(None), read(Some("inside-only")));
            let n = |r: &Result<super::Meetings<f64>, _>| r.as_ref().ok().map(|m| m.points.len());
            if n(&head) == n(&base) {
                same += 1;
                continue;
            }
            if (n(&head), n(&base)) != (Some(1), None) {
                odd += 1;
                println!("ODD kind {kind}: {:?} was {:?}", n(&head), n(&base));
                continue;
            }
            cured += 1;
            // Whether all the short span lies on the other span, ends included.
            let worst = (0..=64)
                .map(|k| {
                    let (a, b) = short.params();
                    let p = short.carrier().eval(a + (b - a) * f64::from(k) / 64.0);
                    off_by(&other, p)
                })
                .fold(0.0, f64::max);
            if worst > 1.01 * Z {
                off += 1;
                println!(
                    "OFF kind {kind}: {:e} r {r} q {q} len {len:e} from {from:e} gap {gap:e} tilt {tilt:e} dy {dy:e}",
                    worst / Z
                );
            }
        }
    }
    println!(
        "other end, shard {shard}: drawn {drawn} same {same} cured {cured} odd {odd} off {off} closed {closed}"
    );
}

/// A point's distance from a line's or a circle's span.
fn off_by(s: &Span<'_, f64>, q: Point3<f64>) -> f64 {
    let (t0, t1) = s.params();
    let ends = (s.carrier().eval(t0) - q)
        .norm()
        .min((s.carrier().eval(t1) - q).norm());
    let t = s.carrier().param_near(q, 0.5 * (t0 + t1)).unwrap();
    if t0 <= t && t <= t1 {
        (s.carrier().eval(t) - q).norm()
    } else {
        ends
    }
}

/// **Over a box** of where the line stands, at `Interval`: the sliver row's
/// pose, the end's gap from `9 ε` to `10 ε`, both rules beside each other.
#[test]
#[ignore = "review harness"]
fn boxes() {
    use geom_core::{Interval, Real};
    let k = Interval::from_f64;
    let (mut split, mut both, mut neither, mut other) = (0, 0, 0, 0);
    let mut lost: Vec<(f64, f64, f64)> = Vec::new();
    let band = Band::new(Z, 10.0 * Z).unwrap();
    for lean in [0.0, 1e-9, 3e-9, 1e-7, 1e-3, 0.1] {
        for turn in [0.01_f64, 0.1] {
            for i in 0..21 {
                let off = 9.0 + 0.05 * f64::from(i);
                for h in [0.0, 1e-12, 1e-11, 1e-10, 3e-10, 1e-9] {
                    let c = Curve3::circle(
                        Point3::new(k(0.0), k(0.0), k(0.0)),
                        Vec3::unit_z(),
                        geom_core::Size::fixture(k(0.5)),
                        Vec3::unit_x(),
                    );
                    let len = (turn.sin().powi(2) + lean * lean).sqrt();
                    let l = Curve3::line(
                        Point3::new(Interval::from_bounds(0.5 - h, 0.5 + h), k(0.0), k(0.0)),
                        geom_core::UnitVec3::squared(Vec3::new(
                            k(-turn.sin()),
                            k(turn.cos()),
                            k(lean),
                        )),
                    );
                    let arc = Span::new(&c, (k(0.0), k(1.0)));
                    let seg = Span::new(&l, (k(-off * Z / len), k(-2.5 * Z / len)));
                    let read = |m| {
                        review_switch::set(m);
                        let r = meet(&arc, &seg, band).ok().map(|m| m.points.len());
                        review_switch::set(None);
                        r
                    };
                    match (read(None), read(Some("near-e"))) {
                        (None, Some(_)) => {
                            split += 1;
                            lost.push((lean, off, h));
                        }
                        (Some(_), Some(_)) => both += 1,
                        (None, None) => neither += 1,
                        _ => other += 1,
                    }
                }
            }
        }
    }
    println!(
        "boxes: head refuses where base answers {split}, both answer {both}, neither {neither}, other {other}"
    );
    println!("lost (lean, off, h): {lost:?}");
}
