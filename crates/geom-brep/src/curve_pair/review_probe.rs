//! Review probe: draws joints, and writes what the plane reader says of each to a
//! file. `review/oracle.py` judges them in 80-bit arithmetic.
use std::io::Write as _;

use super::*;
use test_utils::fuzz::Rng;

fn env(name: &str, or: f64) -> f64 {
    std::env::var(name).map_or(or, |v| v.parse().unwrap())
}

fn sign(rng: &mut Rng) -> f64 {
    if rng.unit() < 0.5 { -1.0 } else { 1.0 }
}

fn row(s: Flat) -> String {
    match s {
        Flat::Line(a, b) => format!("L,{:e},{:e},{:e},{:e},0,0,0", a[0], a[1], b[0], b[1]),
        Flat::Arc(c, r, t0, sw) => format!("A,{:e},{:e},{r:e},{t0:e},{sw:e},0,0", c[0], c[1]),
        Flat::Ellipse(c, (p, q), tilt, (t0, t1)) => {
            format!("E,{:e},{:e},{p:e},{q:e},{tilt:e},{t0:e},{t1:e}", c[0], c[1])
        }
        _ => unreachable!(),
    }
}

/// A span through `v`, its unit tangent there `u`, its bend `k` to the left of `u`, going
/// on by about `long` along `u`; `true` where `v` is its start.
fn span(rng: &mut Rng, kind: u32, v: [f64; 2], u: [f64; 2], k: f64, long: f64) -> (Flat, bool) {
    let n = [-u[1], u[0]];
    if kind == 0 || k.abs() < 1e-4 {
        return (Flat::Line(v, [v[0] + long * u[0], v[1] + long * u[1]]), true);
    }
    let r = 1.0 / k.abs();
    let turn = k.signum();
    if kind == 1 {
        let c = [v[0] + n[0] / k, v[1] + n[1] / k];
        let start = (v[1] - c[1]).atan2(v[0] - c[0]);
        let sweep = (long / r).min(5.5);
        return (Flat::Arc(c, r, start, turn * sweep), true);
    }
    // An ellipse of axes (p, q), at the parameter s: bend pq/(p²sin²+q²cos²)^1.5.
    let ratio = rng.log_uniform(0.1, 10.0);
    let s = if rng.unit() < 0.3 {
        f64::from((rng.unit() * 4.0) as u32) * PI / 2.0
    } else {
        rng.range(-3.0, 3.0)
    };
    let sp = s.sin().hypot(ratio * s.cos());
    let p = r * ratio / sp.powi(3);
    let q = p * ratio;
    // Local tangent, counterclockwise.
    let d = [-p * s.sin(), q * s.cos()];
    let speed = d[0].hypot(d[1]);
    // Its bend is to the left run counterclockwise. Where `k` is negative the span
    // runs clockwise along `u`: it is stated counterclockwise, and stops at `v`.
    let to = [u[0] * turn, u[1] * turn];
    let tilt = to[1].atan2(to[0]) - d[1].atan2(d[0]);
    let (sin, cos) = tilt.sin_cos();
    let (x, y) = (p * s.cos(), q * s.sin());
    let c = [v[0] - (x * cos - y * sin), v[1] - (x * sin + y * cos)];
    let sweep = (long / speed).min(5.5);
    if turn > 0.0 {
        (Flat::Ellipse(c, (p, q), tilt, (s, s + sweep)), true)
    } else {
        (Flat::Ellipse(c, (p, q), tilt, (s - sweep, s)), false)
    }
}

fn say<T: Decide>(
    got: &Result<Meetings<T>, MeetRefusal<T>>,
    vertices: &[(SpanEnd, SpanEnd)],
) -> String {
    match got {
        Err(_) => "refuse".into(),
        Ok(m) if only_vertices(got, vertices) && m.points.len() == vertices.len() => {
            "excused".into()
        }
        Ok(m) if only_vertices(got, vertices) => format!("excused{}", m.points.len()),
        Ok(m) if m.shares_a_run() => "run".into(),
        Ok(m) if m.joined.is_empty() => format!("points{}", m.points.len()),
        Ok(m) => {
            let end = m.joined.iter().any(|(_, m)| {
                matches!(m.on_a, Hit::End(_)) || matches!(m.on_b, Hit::End(_))
            });
            if end { "joined-end".into() } else { "joined-root".into() }
        }
    }
}

fn read_all(
    pair: [Flat; 2],
    at: [[[f64; 2]; 2]; 2],
    vertices: &[(SpanEnd, SpanEnd)],
    band: Band,
    boxes: bool,
) -> Vec<String> {
    let swapped: Vec<_> = vertices.iter().map(|&(a, b)| (b, a)).collect();
    let mut out = Vec::new();
    for (pair, at, vertices) in [(pair, at, vertices), ([pair[1], pair[0]], [at[1], at[0]], &swapped[..])] {
        let frame = Place::Flat.frame();
        fn on<T: StoresFoot>(
            frame: Frame<T>, spans: [(Curve3<T>, (T, T)); 2], at: [[Point3<T>; 2]; 2],
            vertices: &[(SpanEnd, SpanEnd)], band: Band,
        ) -> String {
            let record = Charted::record(SurfaceKey::default(), &Surface::Plane { frame });
            let edges = [0, 1].map(|k| {
                let (c, p) = &spans[k];
                (record.key(), Span::new(c, *p)
                    .joined(SpanEnd::Start, at[k][0], band)
                    .joined(SpanEnd::Stop, at[k][1], band))
            });
            let pair = InOnePlane::on_record(&record, edges).unwrap();
            say(&pair.sharing(vertices, band).meet(band), vertices)
        }
        let spans = pair.map(|s| s.placed(&frame));
        let points = at.map(|v| v.map(|[x, y]| Point3::new(x, y, 0.0)));
        if boxes {
            let i = <Interval as Real>::from_f64;
            let spans = spans.map(|(c, (t0, t1))| (c.fixture_at(Stated(i)), (i(t0), i(t1))));
            let points = points.map(|v| v.map(|q| Point3::new(i(q.x), i(q.y), i(q.z))));
            out.push(on(frame.fixture_at(i), spans, points, vertices, band));
        } else {
            out.push(on(frame, spans, points, vertices, band));
        }
        let sketched = |s: Flat, [a, b]: [[f64; 2]; 2]| {
            let [a, b] = [a, b].map(|[x, y]| Point2::new(x, y));
            Some(match s {
                Flat::Line(..) => SketchSpan::line(&SketchLine::through(a, b).ok()?, b),
                Flat::Arc(c, r, _, sweep) => SketchSpan::arc(a, b, Arc2 { centre: Point2::new(c[0], c[1]), radius: r, sweep }).unwrap(),
                _ => return None,
            })
        };
        out.push(match (sketched(pair[0], at[0]), sketched(pair[1], at[1])) {
            (Some(a), Some(b)) => say(&InOnePlane::in_sketch(a, b).sharing(vertices, band).meet(band), vertices),
            _ => "-".into(),
        });
    }
    out
}

#[test]
#[ignore = "writes a file for the oracle"]
fn draw_joints() {
    let (n, seed, eps) = (env("N", 1e4) as u64, env("SEED", 1.0) as u64, env("EPS", 1e-9));
    let (far, only) = (env("FAR", 0.0), env("ONLY", -1.0) as i32);
    let loose = env("LOOSE", 0.0) > 0.0;
    let boxes = env("BOX", 0.0) > 0.0;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut out = std::io::BufWriter::new(std::fs::File::create(std::env::var("OUT").unwrap()).unwrap());
    for _ in 0..n {
        let family = if only >= 0 { only } else { (rng.unit() * 5.0) as i32 };
        let v = [far * rng.range(-1.0, 1.0), far * rng.range(-1.0, 1.0)];
        let dir = rng.range(-3.0, 3.0);
        let u = [dir.cos(), dir.sin()];
        let (hk, lk) = ((rng.unit() * 3.0) as u32, (rng.unit() * 3.0) as u32);
        let kh = if hk == 0 { 0.0 } else { sign(&mut rng) / rng.log_uniform(1e-2, 1e3) };
        // How far off the second crossing is, and the bends' difference.
        let x = rng.log_uniform(3.0 * eps, 1.0);
        let dk = sign(&mut rng) * rng.log_uniform(1e-11, 30.0);
        let long = match family { 3 => x, _ => (x * rng.log_uniform(1.05, 1e3)).min(3.0) };
        let (kl, turn, off) = match family {
            // A fold: again at x.
            0 | 3 => (kh + dk, dk * x / 2.0, 0.0),
            // The same, the vertex off one carrier by up to the zero.
            1 => (kh + dk, dk * x / 2.0, sign(&mut rng) * rng.log_uniform(1e-3, 0.95) * eps),
            // A sound cusp or corner: turned away.
            2 => (kh + dk, -dk.signum() * if rng.unit() < 0.3 { 0.0 } else { rng.log_uniform(1e-14, 0.5) }, 0.0),
            // Anything.
            _ => (kh + dk, sign(&mut rng) * rng.log_uniform(1e-15, 0.5), 0.0),
        };
        // The leg bends by `kl` to the left of `u`; turned right by `turn` it comes back at x.
        let (sin, cos) = turn.sin_cos();
        let ul = [u[0] * cos + u[1] * sin, u[1] * cos - u[0] * sin];
        let hl = rng.log_uniform(0.01, 3.0).max(1.1 * x);
        let vl = [v[0] - off * u[1], v[1] + off * u[0]];
        let (host, hs) = span(&mut rng, hk, v, u, kh, hl);
        let (leg, ls) = span(&mut rng, lk, vl, ul, kl, long);
        // The vertex stands at the host's point, the leg's, or between.
        let w = rng.unit();
        let shared = [v[0] + w * (vl[0] - v[0]), v[1] + w * (vl[1] - v[1])];
        // A sketch's line is through its stored vertex. An edge's need not be.
        let through = |s: Flat| match s {
            Flat::Line(_, b) if !loose => Flat::Line(shared, b),
            s => s,
        };
        let (host, leg) = (through(host), through(leg));
        let named = |s: Flat, starts: bool| {
            let [a, b] = s.ends();
            if starts { [shared, b] } else { [a, shared] }
        };
        let end = |starts| if starts { SpanEnd::Start } else { SpanEnd::Stop };
        let said = read_all([host, leg], [named(host, hs), named(leg, ls)], &[(end(hs), end(ls))], band, boxes);
        writeln!(out, "{family},{eps:e},{:e},{:e},{},{},{},{},{}", shared[0], shared[1], u8::from(hs), u8::from(ls), row(host), row(leg), said.join(",")).unwrap();
    }
}

/// A circle's or an ellipse's arc and one circle's arc (or the chord) back over it between
/// the same two vertices, its middle a drawn height off the host's.
#[test]
#[ignore = "writes a file for the oracle"]
fn draw_lenses() {
    let (n, seed, eps) = (env("N", 1e4) as u64, env("SEED", 1.0) as u64, env("EPS", 1e-9));
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut out = std::io::BufWriter::new(std::fs::File::create(std::env::var("OUT").unwrap()).unwrap());
    for _ in 0..n {
        let p = rng.log_uniform(1e-2, 1e2);
        let from = rng.range(-3.0, 3.0);
        let sweep = (rng.log_uniform(3e-6, 2.0)).max(30.0 * eps / p);
        let round = rng.unit() < 0.5;
        let q = p * rng.log_uniform(0.2, 5.0);
        let host = if round { Flat::Arc([0.0, 0.0], p, from, sweep) } else { Flat::Ellipse([0.0, 0.0], (p, q), 0.0, (from, from + sweep)) };
        let (carrier, (t0, t1)) = host.placed(&Place::Flat.frame());
        let at = |w: f64| carrier.eval(t0 + (t1 - t0) * w);
        // Through any point of the host's, or its middle, so that an ellipse is crossed there.
        let (a, b, m) = (at(0.0), at(1.0), at(if rng.unit() < 0.5 { 0.5 } else { rng.range(0.1, 0.9) }));
        let deep = sign(&mut rng) * rng.log_uniform(1e-4, 1e4) * eps * if rng.unit() < 0.2 { 0.0 } else { 1.0 };
        let (cx, cy) = (b.x - a.x, b.y - a.y);
        let chord = cx.hypot(cy);
        let nrm = [-cy / chord, cx / chord];
        let m = [m.x + deep * nrm[0] - b.x, m.y + deep * nrm[1] - b.y];
        let a0 = [a.x - b.x, a.y - b.y];
        let twice = 2.0 * (m[0] * a0[1] - m[1] * a0[0]);
        let (mm, aa) = (m[0].powi(2) + m[1].powi(2), a0[0].powi(2) + a0[1].powi(2));
        let c = [(mm * a0[1] - aa * m[1]) / twice, (m[0] * aa - a0[0] * mm) / twice];
        let r = c[0].hypot(c[1]);
        let leg = if !r.is_finite() || r > 1e4 { Flat::Line([b.x, b.y], [a.x, a.y]) } else {
            let (start, stop) = ((-c[1]).atan2(-c[0]), (a0[1] - c[1]).atan2(a0[0] - c[0]));
            Flat::Arc([b.x + c[0], b.y + c[1]], r, start, (stop - start + PI).rem_euclid(TAU) - PI)
        };
        // The carriers' own rounding off the stored vertices, against the band.
        let [s, t] = leg.ends();
        if (s[0] - b.x).hypot(s[1] - b.y).max((t[0] - a.x).hypot(t[1] - a.y)) > 0.01 * eps { continue; }
        let ends = [[[a.x, a.y], [b.x, b.y]], [[b.x, b.y], [a.x, a.y]]];
        let both = [(SpanEnd::Stop, SpanEnd::Start), (SpanEnd::Start, SpanEnd::Stop)];
        let said = read_all([host, leg], ends, &both, band, false);
        writeln!(out, "9,{eps:e},{:e},{:e},0,1,{},{},{}", b.x, b.y, row(host), row(leg), said.join(",")).unwrap();
    }
}

/// **What a box says holds of its members**: a line from an arc's end, its far end a box, folded
/// back over the arc or turned off it. Where the box excuses the joint, no member of it crosses
/// the arc again; and the same pair with a tangent (`Dual64`) reads as its value does.
#[test]
fn a_box_excuses_only_what_each_member_is() {
    use geom_core::Dual64;
    let eps = 1e-9;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut rng = Rng::from_seed(77);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let joint = [(SpanEnd::Stop, SpanEnd::Start)];
    fn span<T: StoresFoot>(c: T, r: T, a: Point2<T>, v: Point2<T>, sweep: T, b: Point2<T>) -> [SketchSpan<T>; 2] {
        let arc = Arc2 { centre: Point2::new(c, T::zero()), radius: r, sweep };
        [SketchSpan::arc(a, v, arc).unwrap(), SketchSpan::line(&SketchLine::through(v, b).unwrap(), b)]
    }
    for _ in 0..4000 {
        let r = rng.log_uniform(0.1, 10.0);
        // The circle about the origin, the vertex at (r, 0), the arc up to it from below.
        let from = -rng.range(0.3, 1.5);
        let a = [r * from.cos(), r * from.sin()];
        let turn = sign(&mut rng) * rng.log_uniform(1e-9, 1e-1);
        let len = r * 0.2;
        // Down the tangent, turned into the circle by `turn`, across it at 2r·sin(turn).
        let b = [r - len * turn.sin(), -len * turn.cos()];
        let w = rng.log_uniform(1e-15, 1e-4) * len;
        let i = Interval::from_f64;
        let wide = |x: f64| Interval::from_bounds(x - w, x + w);
        let [s, t] = span(i(0.0), i(r), Point2::new(i(a[0]), i(a[1])), Point2::new(i(r), i(0.0)), i(-from), Point2::new(wide(b[0]), wide(b[1])));
        let boxed = InOnePlane::in_sketch(s, t).sharing(&joint, band).meet(band);
        let of = |b: [f64; 2]| {
            let d = [b[0] - r, b[1]];
            // The other root of |v + x·d|² = r²: x = −2 v·d/|d|².
            let x = -2.0 * r * d[0] / (d[0] * d[0] + d[1] * d[1]);
            (x > 0.0 && x < 1.0).then(|| x * d[0].hypot(d[1]))
        };
        let members: Vec<Option<f64>> = (0..12).map(|k| of([b[0] + w * [-1.0, 1.0][k % 2], b[1] + w * rng.range(-1.0, 1.0)])).collect();
        let crosses = members.iter().flatten().fold(0.0f64, |m, &x| m.max(x));
        let f = |x: f64| x;
        let [s, t] = span(0.0, f(r), Point2::new(a[0], a[1]), Point2::new(r, 0.0), -from, Point2::new(b[0], b[1]));
        let point = say(&InOnePlane::in_sketch(s, t).sharing(&joint, band).meet(band), &joint);
        let d = |x: f64| Dual64::new(x, rng_free(x));
        let [s, t] = span(d(0.0), d(r), Point2::new(d(a[0]), d(a[1])), Point2::new(d(r), d(0.0)), d(-from), Point2::new(d(b[0]), d(b[1])));
        let dual = say(&InOnePlane::in_sketch(s, t).sharing(&joint, band).meet(band), &joint);
        assert_eq!(point, dual, "{r} {turn}");
        let said = say(&boxed, &joint);
        // A crossing within the escalation of the vertex is the vertex's ring.
        assert!(!(said == "excused" && crosses > 20.0 * eps), "r {r} turn {turn} w {w}: crosses {crosses}");
        *tally.entry(format!("box {said}, middle {point}, a member crosses {}", crosses > 20.0 * eps)).or_default() += 1;
    }
    println!("{tally:#?}");
}

fn rng_free(x: f64) -> f64 {
    (x * 12.9898).sin()
}
