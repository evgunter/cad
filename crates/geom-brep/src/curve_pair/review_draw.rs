//! A review's draws of `meet` over boxes against their members. Ignored: run by hand
//! with `RV_N`, `RV_SEED`, `RV_FAMILY`, `RV_FAULT`, `RV_WIDE`.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
#![allow(clippy::disallowed_methods, clippy::disallowed_macros, clippy::cast_precision_loss)]

use std::collections::BTreeMap;

use geom::{Circle, Curve3, Ellipse, Frame, StoresFoot};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::test_support::members::Draw;
use geom_core::{
    Arc2, Band, Decide, Ellipse2, Interval, Point2, Point3, Size, Tol, UnitVec2, UnitVec3, Vec2,
    Vec3,
};

use super::pose::fault;
use super::{Hit, InOnePlane, MeetingKind, SketchSpan, Span, SpanEnd, meet};
use crate::SketchLine;

/// A stated number and how it moves with the box's parameter.
type M = (f64, f64);

fn m<T: Decide>(p: T, (at, k): M) -> T {
    if k == 0.0 {
        T::from_f64(at)
    } else {
        T::from_f64(at) + T::from_f64(k) * p
    }
}

/// One side: a line, or a conic by its vertex on the extreme's normal.
#[derive(Clone, Copy, Debug)]
struct Side {
    /// `None` for a line. Else the semi-axis along the tangent and along the normal.
    axes: Option<(M, M)>,
    /// Whether it opens down (its centre below its vertex).
    down: bool,
    /// The vertex.
    x: M,
    y: M,
    /// The run, in metres along the tangent at the vertex.
    run: [M; 2],
    /// Each end's stand off the carrier, along y.
    off: [M; 2],
    /// Its height over the plane, and its slope along x and y.
    z: M,
    lean: (M, M),
}

#[derive(Clone, Copy, Debug)]
struct Pose {
    a: Side,
    b: Side,
    given: bool,
    /// An end of each that is one vertex, the first's.
    shared: Option<(bool, bool)>,
    /// How the frame is turned.
    turn: f64,
}

struct Built<T: geom_core::Real> {
    ends: [Point3<T>; 2],
    centre: Point3<T>,
    params: [T; 2],
}

fn built<T: Decide>(p: T, s: &Side) -> Built<T> {
    let (x, y) = (m(p, s.x), m(p, s.y));
    let quarter = T::from_f64(core::f64::consts::FRAC_PI_2);
    match s.axes {
        None => {
            let ends = [0, 1].map(|i| {
                Point3::new(x + m(p, s.run[i]), y + m(p, s.off[i]), T::zero())
            });
            Built { ends, centre: ends[0], params: [T::zero(), T::zero()] }
        }
        Some((along, across)) => {
            let (al, ac) = (m(p, along), m(p, across));
            let way = if s.down { T::one() } else { -T::one() };
            let centre = Point3::new(x, y - way * ac, T::zero());
            // From the vertex, positive x: down opens at 90 deg and turns clockwise.
            let params = [0, 1].map(|i| {
                let turn = m(p, s.run[i]) / al;
                way * quarter - way * turn
            });
            let ends = [0, 1].map(|i| {
                let t = params[i];
                Point3::new(
                    x + al * t.cos(),
                    centre.y + ac * t.sin() + m(p, s.off[i]),
                    T::zero(),
                )
            });
            Built { ends, centre, params }
        }
    }
}

fn hit<T: geom_core::Real>(h: &Hit<T>) -> String {
    match h {
        Hit::End(end) => format!("{end:?}"),
        Hit::On { .. } => "in".to_owned(),
    }
}

fn told<T: StoresFoot + Decide>(p: T, pose: &Pose, tol: Tol) -> Result<String, String> {
    let band = Band::linear(tol).unwrap();
    let k = T::from_f64;
    let (sin, cos) = pose.turn.sin_cos();
    let spin = |q: Point3<T>| {
        if pose.turn == 0.0 {
            q
        } else {
            Point3::new(q.x * k(cos) - q.y * k(sin), q.x * k(sin) + q.y * k(cos), q.z)
        }
    };
    let (mut a, mut b) = (built(p, &pose.a), built(p, &pose.b));
    if let Some((ea, eb)) = pose.shared {
        let v = a.ends[usize::from(ea)];
        b.ends[usize::from(eb)] = v;
    }
    for s in [&mut a, &mut b] {
        s.ends = s.ends.map(spin);
        s.centre = spin(s.centre);
    }
    let met = if pose.given {
        let span = |s: &Side, b: &Built<T>| -> Result<SketchSpan<T>, String> {
            let [q0, q1] = b.ends.map(|q| Point2::new(q.x, q.y));
            let sweep = b.params[1] - b.params[0];
            let centre = Point2::new(b.centre.x, b.centre.y);
            match s.axes {
                None => {
                    let line = SketchLine::through(q0, q1).map_err(|_| "build".to_owned())?;
                    Ok(SketchSpan::line(&line, q1))
                }
                Some((along, across)) if along == across => {
                    let arc = Arc2 { centre, radius: m(p, along), sweep };
                    SketchSpan::arc(q0, q1, arc).map_err(|e| format!("build {}", e.sentence()))
                }
                Some((along, across)) => {
                    let e = Ellipse2 {
                        centre,
                        principal: UnitVec2::normalized(Vec2::new(k(cos), k(sin))),
                        semi_u: m(p, along),
                        semi_v: m(p, across),
                        sweep,
                    };
                    SketchSpan::ellipse(q0, q1, e).map_err(|e| format!("build {}", e.sentence()))
                }
            }
        };
        let pair = InOnePlane::in_sketch(span(&pose.a, &a)?, span(&pose.b, &b)?);
        let end = |stop: bool| if stop { SpanEnd::Stop } else { SpanEnd::Start };
        let pair = match pose.shared {
            Some((ea, eb)) => pair.sharing(&[(end(ea), end(eb))], band),
            None => pair,
        };
        pair.meet(band)
    } else {
        let span = |s: &Side, b: &Built<T>| {
            let z = m(p, s.z);
            let lift = |q: Point3<T>| {
                let (lx, ly) = (m(p, s.lean.0), m(p, s.lean.1));
                Point3::new(q.x, q.y, z + q.x * lx + q.y * ly)
            };
            match s.axes {
                None => {
                    let [q0, q1] = b.ends.map(lift);
                    let d = q1 - q0;
                    (Curve3::line(q0, UnitVec3::along(d)), (T::zero(), d.norm()))
                }
                Some((along, across)) => {
                    let back = !(b.params[1] - b.params[0]).structure_positive();
                    let way = if back { -T::one() } else { T::one() };
                    let (lx, ly) = (m(p, s.lean.0), m(p, s.lean.1));
                    let u = Vec3::new(k(cos), k(sin), k(cos) * lx + k(sin) * ly);
                    let n = Vec3::new(-lx, -ly, T::one()) * way;
                    let frame = if s.lean == ((0.0, 0.0), (0.0, 0.0)) {
                        Frame::new(lift(b.centre), Vec3::new(k(0.0), k(0.0), way), u)
                    } else {
                        Frame::new(lift(b.centre), n.normalize(), u.normalize())
                    };
                    let span = (way * b.params[0], way * b.params[1]);
                    let carrier = if along == across {
                        Curve3::Circle(Circle::new(frame, Size::fixture(m(p, along))))
                    } else {
                        Curve3::Ellipse(Ellipse::new(
                            frame,
                            Size::fixture(m(p, along)),
                            Size::fixture(m(p, across)),
                        ))
                    };
                    (carrier, span)
                }
            }
        };
        let (ca, cb) = (span(&pose.a, &a), span(&pose.b, &b));
        meet(&Span::new(&ca.0, ca.1), &Span::new(&cb.0, cb.1), band)
    };
    let met = met.map_err(|r| {
        let f = format!("{:?}", r.fault);
        f.chars().take(160).collect::<String>()
    })?;
    let one = |m: &super::Meeting<T>| {
        let kind = match m.kind {
            MeetingKind::Crossing => "crossing",
            MeetingKind::Touch { .. } => "touch",
            MeetingKind::AtEnd => "end",
            MeetingKind::Along => "along",
            MeetingKind::Undecided => "undecided",
        };
        format!("{kind} {}/{}", hit(&m.on_a), hit(&m.on_b))
    };
    let points: Vec<_> = met.points.iter().map(one).collect();
    let took: Vec<_> = met.took_in.iter().map(|(i, m)| (*i, one(m))).collect();
    let beside: Vec<_> = met.beside.iter().map(one).collect();
    Ok(format!(
        "shared {:?} {points:?} took {took:?} beside {beside:?} open {}",
        met.shared,
        met.undecided.is_some()
    ))
}

/// All of an answer but `shared`.
fn tail(o: &str) -> &str {
    o.find('[').map_or(o, |at| &o[at..])
}

fn read<R>(work: impl FnOnce() -> R) -> (R, Recorded) {
    let bracket = Bracket::open();
    let got = work();
    (got, bracket.finish())
}

fn env(name: &str, or: u64) -> u64 {
    std::env::var(name).ok().and_then(|x| x.parse().ok()).unwrap_or(or)
}

/// How far apart two conics' bends are, as the pair's stretch reads them.
fn bend(s: &Side) -> f64 {
    s.axes.map_or(0.0, |((al, _), (ac, _))| {
        let k = ac / (al * al);
        if s.down { k } else { -k }
    })
}

fn drawn(d: &mut Draw, tol: Tol, family: u64, wide: bool) -> (Pose, f64) {
    let eps = tol.eps();
    let mv = |d: &mut Draw, scale: f64| -> f64 {
        d.pick(&[0.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.3, -0.5]) * scale
    };
    let r = if env("RV_BIG", 0) == 1 {
        d.pick(&[1e2, 1e3, 1e4, 1e5, 1e6])
    } else {
        d.pick(&[1.0, 0.03, 40.0, 1e3 * eps, 40.0 * eps, 1e4 * eps, 3.0, 0.2])
    };
    let share = d.pick(&[0.5, 0.98, 3.0, 1.02, 10.0, 0.9]);
    let ell = d.pick(&[1.0, 1.0, 1.0, 2.0, 0.5, 1.1]);
    let conic = |d: &mut Draw, r: f64, e: f64| {
        let both = mv(d, 1.0);
        if e == 1.0 {
            ((r, both), (r, both))
        } else {
            ((r * e, both), (r, mv(d, 1.0)))
        }
    };
    let kinds = match family % 10 {
        0 | 3 => d.pick(&[(true, false), (false, true)]),
        1 | 2 | 4 => (true, true),
        _ => d.pick(&[(true, false), (true, true)]),
    };
    // Tens digit: ellipses or not.
    let (ea, eb) = if family / 10 % 10 == 1 {
        d.pick(&[(ell, 1.0), (1.0, ell), (ell, 2.0), (2.0, ell), (2.0, 1.0)])
    } else {
        (1.0, 1.0)
    };
    // Hundreds: given, in space, or either.
    let given = match family / 100 % 10 {
        0 => true,
        1 => false,
        _ => d.pick(&[true, false]),
    };
    let axes_a = kinds.0.then(|| conic(d, r, ea));
    let axes_b = kinds.1.then(|| conic(d, r * share, eb));
    let still = Side {
        axes: None,
        down: true,
        x: (0.0, 0.0),
        y: (0.0, 0.0),
        run: [(0.0, 0.0); 2],
        off: [(0.0, 0.0); 2],
        z: (0.0, 0.0),
        lean: ((0.0, 0.0), (0.0, 0.0)),
    };
    let mut a = Side { axes: axes_a, ..still };
    let mut b = Side { axes: axes_b, down: d.pick(&[true, false]), ..still };
    let deep = eps
        * d.pick(&[
            0.0, 0.0, 1e-7, 0.05, 0.5, 0.9, 0.95, 0.99, 1.0, 1.0, 1.0, 1.01, 1.1, 2.0, 5.0, 9.9,
            10.0, 10.1, 30.0,
        ]);
    let deep = d.pick(&[1.0, 1.0, -1.0]) * deep;
    let rootless = env("RV_TOUCH", 0) == 1;
    // About no depth at all, where a pair's roots are its rounding's or its own.
    let deep = if rootless {
        eps * d.pick(&[0.0, 0.0, 1e-9, -1e-9, 1e-7, -1e-7, 1e-4, -1e-4, 0.01, -0.01, 0.2, -0.2])
    } else {
        deep
    };
    // A pair drawn to stand at the zero itself is open at every width, and says
    // nothing of what a box costs: `RV_TIE=0` puts it beside.
    let deep = if env("RV_TIE", 1) == 0 && (deep.abs() / eps - 1.0).abs() < 1e-3 {
        deep * d.pick(&[0.97, 1.03])
    } else {
        deep
    };
    let kappa = (bend(&a) - bend(&b)).abs().max(1e-3 / r);
    let half = (2.0 * deep.abs().max(0.3 * eps) / kappa).sqrt();
    // The one that bends down the more is moved up by `deep`.
    let up = if bend(&a) > bend(&b) { -deep } else { deep };
    b.y = (up, mv(d, 1.0));
    b.x = (d.pick(&[0.0, 0.0, 0.3, -1.0, 5.0]) * eps, mv(d, 1.0));
    if d.pick(&[true, false]) {
        a.y.1 = mv(d, 1.0);
    }
    for s in [&mut a, &mut b] {
        let from = d.pick(&[-1.0, -1.0, 0.0, 1.0, -0.5, 0.3, -20.0, -3.0, -1.4])
            + d.pick(&[0.0, 0.0, 1e-3, -1e-3]);
        let long = d.pick(&[0.6, 1.0, 1.3, 2.0, 3.0, 10.0, 60.0]) * d.pick(&[1.0, -1.0]);
        let lim = s.axes.map_or(f64::INFINITY, |((al, _), _)| 3.0 * al);
        let from = (from * half).clamp(-lim, lim);
        let to = from + (long * half).clamp(-lim, lim);
        s.run = [
            (from + d.pick(&[0.0, 0.0, 0.0, 0.9, 1.0, 10.0, -1.0]) * eps, mv(d, 1.0)),
            (to, mv(d, 1.0)),
        ];
        if given {
            for i in [0, 1] {
                s.off[i] = (d.pick(&[0.0, 0.0, 0.0, 0.0, 0.5, 0.9, -0.9]) * eps, mv(d, 0.3));
            }
        } else {
            s.z = (d.pick(&[0.0, 0.0, 0.3, 0.9, 1.0]) * eps, mv(d, 1.0));
            let l = d.pick(&[0.0, 0.0, 0.0, 1e-7, 1e-5, 1e-3, 0.3, eps / half, eps / r]);
            let l2 = d.pick(&[0.0, 0.0, 0.0, 0.0, 1e-7, eps / r, eps / half]);
            s.lean = ((l, 0.0), (l2, 0.0));
        }
    }
    if !given && d.pick(&[true, false]) {
        a.lean = still.lean;
    }
    // Both start short of the extreme and run away from it, past their near root.
    if family % 10 < 2 && d.pick(&[true, false]) {
        let way = d.pick(&[1.0, -1.0]);
        let from = d.pick(&[0.1, 0.3, 0.5, 0.7, -0.3]);
        for s in [&mut a, &mut b] {
            let stand = d.pick(&[0.0, 0.0, 0.0, 0.1, 0.3]);
            let to = from + d.pick(&[0.6, 1.0, 1.5, 3.0]);
            s.run = [(way * (from + stand) * half, mv(d, 1.0)), (way * to * half, mv(d, 1.0))];
            if d.pick(&[true, false]) {
                s.run = [s.run[1], s.run[0]];
            }
        }
    }
    // The one runs over the whole stretch and the other from short of the extreme
    // away from it, at the edge of the zero, in boxes that a root's own width leaves
    // closed: where a member shown to touch lists less than its box.
    let aimed = family % 10 == 3 || family % 10 == 4;
    if aimed {
        let edge = d.pick(&[1.0, 1.0, 1.0, 1.0 + 1e-6, 1.0 - 1e-6, 1.0 + 1e-3]) * eps;
        let l = (2.0 * edge / kappa).sqrt();
        b.y = (if bend(&a) > bend(&b) { -edge } else { edge }, d.pick(&[1.0, -1.0, 0.0, 0.3]));
        b.x.1 = d.pick(&[0.0, 0.0, 1.0]);
        let way = d.pick(&[1.0, -1.0]);
        let short = way * d.pick(&[0.1, 0.3, 0.5, 0.7, -0.3]) * l;
        let to = short + way * d.pick(&[0.6, 1.0, 3.0, 10.0]) * l;
        let whole = [-way * d.pick(&[0.5, 1.0, 2.0, 0.0]) * l, way * d.pick(&[1.5, 3.0, 9.0]) * l];
        let runs = [whole, [short, to]].map(|[x, y]| if d.pick(&[true, false]) { [x, y] } else { [y, x] });
        let swap = d.pick(&[true, false]);
        for (s, i) in [(&mut a, usize::from(swap)), (&mut b, usize::from(!swap))] {
            let k = d.pick(&[0.0, 0.0, 1.0]);
            s.run = runs[i].map(|x| (x, k));
            if d.pick(&[true, true, false]) {
                s.off = [(0.0, 0.0); 2];
                s.z = (0.0, s.z.1);
                s.lean = still.lean;
            }
        }
    }
    if family % 10 == 2 {
        // Two conics about one curve, their runs apart, end to end, or lapped.
        let near = [0.0, 0.0, 0.3, 0.5, 0.9, 0.97, 1.03, 1.1, -0.5, -0.97, -1.03, 3.0];
        let ((al, _), (ac, kc)) = a.axes.unwrap();
        let (dl, dc) = (d.pick(&near) * eps, d.pick(&near) * eps);
        let dc = if al == ac { dl } else { dc };
        let kb = d.pick(&[0.0, 1.0, -1.0, 0.5]);
        b.axes = Some(((al + dl, kb), (ac + dc, if al == ac { kb } else { kc })));
        b.down = true;
        b.y = (dc + d.pick(&[0.0, 0.0, 0.3, -0.97]) * eps, d.pick(&[0.0, 1.0, 0.5]));
        let from = d.pick(&[0.0, 0.5, -1.0, 2.0]) * al;
        let long = d.pick(&[0.1, 0.7, 1.5]) * al;
        a.run = [(from, mv(d, 1.0)), (from + long, mv(d, 1.0))];
        let gap = d.pick(&[0.0, 9.0 * eps, 12.0 * eps, 50.0 * eps, 0.3 * al, 1.0 * al, -0.05 * al]);
        let to = from + long + gap;
        b.run = [(to, mv(d, 1.0)), (to + d.pick(&[0.1, 0.7, 1.5]) * al, mv(d, 1.0))];
        if d.pick(&[true, false]) {
            b.run = [b.run[1], b.run[0]];
        }
    }
    let shared = (given && !aimed && d.pick(&[true, false])).then(|| {
        let (ea, eb) = (d.pick(&[true, false]), d.pick(&[true, false]));
        // The second's end stands at the first's, but for its own stand.
        let to = a.run[usize::from(ea)].0;
        let by = to - b.run[usize::from(eb)].0;
        for run in &mut b.run {
            run.0 += by;
        }
        (ea, eb)
    });
    let turn = d.pick(&[0.0, 0.0, 0.4, 2.0]);
    let half = if aimed {
        d.pick(&[1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 0.02])
    } else if rootless {
        d.pick(&[1e-9, 1e-7, 1e-5, 1e-3, 0.02, 0.1, 0.3, 0.5])
    } else if wide {
        d.pick(&[0.2, 1.0, 3.0, 10.0, 1e2, 1e3, 1e5])
    } else {
        d.pick(&[1e-7, 1e-5, 1e-3, 0.02, 0.06, 0.2, 1.0])
    };
    (Pose { a, b, given, shared, turn }, half * eps)
}

struct Seen {
    out: Option<String>,
    open: bool,
    log: Recorded,
}

fn over(pose: &Pose, half: f64, tol: Tol, mode: u32) -> Seen {
    fault::set(mode);
    let (out, log) = read(|| told(Interval::from_bounds(-half, half), pose, tol));
    fault::set(0);
    let open = log.left_open().any();
    Seen { out: out.ok(), open, log }
}

fn fuzz(tol: Tol, family: u64, n: u64, seed: u64, mode: u32, wide: bool) {
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown: BTreeMap<String, usize> = BTreeMap::new();
    let mut digest = 0xcbf2_9ce4_8422_2325_u64;
    let mut boxes = digest;
    let mut d = Draw(seed);
    for i in 0..n {
        let (pose, half) = drawn(&mut d, tol, family, wide);
        let mut add = |k: &str| *count.entry(k.to_owned()).or_default() += 1;
        let (mid, own) = read(|| told(0.0_f64, &pose, tol));
        // What the f64 leaves, for one build against another.
        for byte in format!("{mid:?}{:?}{:?}", own.verdicts, own.escalations).bytes() {
            digest = (digest ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        }
        let seen = over(&pose, half, tol, mode);
        let base = u32::try_from(env("RV_BASE", 1)).unwrap();
        let main = over(&pose, half, tol, base);
        // The box's as the plant has it, against main's own build.
        let log = &main.log;
        let of_box = format!("{:?}{}{:?}{:?}", main.out, main.open, log.verdicts, log.escalations);
        for byte in of_box.bytes() {
            boxes = (boxes ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        }
        let Some(got) = &main.out else {
            add("refused");
            continue;
        };
        if main.open {
            add("open");
            continue;
        }
        add("answered by main");
        let clean = seen.out.is_some() && !seen.open;
        if clean {
            add("answered");
        }
        let certifies = mid.as_ref().ok() == Some(got) && own.verdicts == main.log.verdicts;
        if clean && certifies {
            add("certified");
        }
        let mut kinds = Vec::new();
        for j in -12..=12 {
            let p = half * f64::from(j) / 12.0;
            let one = told(p, &pose, tol);
            let what = match &one {
                Ok(o) if o == got => continue,
                Ok(o) if tail(o) == tail(got) && got.contains("[]") => format!("shared, no meeting:{o}"),
                Ok(o) if tail(o) == tail(got) => format!("shared, beside a meeting:{o}"),
                Ok(o) => format!("other:{o}"),
                Err(e) if e.contains("end-off") || e.contains("EndOff") => "EndOff".to_owned(),
                Err(e) => format!("refuses:{e}"),
            };
            kinds.push((p, what));
        }
        let word = |w: &str| w.split(':').next().unwrap().to_owned();
        for (k, m) in [("main", true), ("head", clean)] {
            if !m {
                continue;
            }
            let mut ws: Vec<_> = kinds.iter().map(|(_, w)| word(w)).collect();
            ws.sort();
            ws.dedup();
            for w in ws {
                add(&format!("{k} {w}{}", if certifies { " CERTIFIED" } else { "" }));
            }
        }
        if let Some((p, w)) = kinds.iter().find(|(_, w)| w != "EndOff")
            && clean
            && (certifies || !w.starts_with("shared"))
        {
            let n = shown.entry(word(w)).or_default();
            *n += 1;
            if *n <= 4 {
                println!("#{i} certifies {certifies} {pose:?} half {half:e} at {p:e}\n   box {got}\n   {w}");
            }
        }
        if !clean && kinds.is_empty() && env("RV_COST", 1) == 0 {
            add("COST: main answers, all members agree, head open");
        } else if !clean && kinds.is_empty() {
            add("COST: main answers, all members agree, head open");
            if certifies {
                add("COST certified");
            }
            // How far it has to be cut, about its middle.
            let mut at = None;
            for cut in 1..=48 {
                let half = half * 0.5_f64.powi(cut);
                let head = over(&pose, half, tol, mode);
                if head.out.is_some() && !head.open {
                    at = Some(cut);
                    break;
                }
            }
            let main_too = over(&pose, half * 0.5_f64.powi(48), tol, 1);
            let main_too = main_too.out.is_some() && !main_too.open;
            match at {
                Some(cut) => add(&format!("COST cuts {cut:02}")),
                None => {
                    add(&format!("COST never, main narrow answers {main_too}"));
                    let n = shown.entry("never".to_owned()).or_default();
                    *n += 1;
                    if *n <= 6 {
                        println!("NEVER #{i} certifies {certifies} {pose:?} half {half:e}\n   {got}\n  {:?}", seen.log.escalations.iter().map(|e| format!("{e:?}").chars().take(300).collect::<String>()).collect::<Vec<_>>());
                    }
                }
            }
        }
    }
    println!("eps {:e} family {family} mode {mode} wide {wide} n {n} seed {seed} f64 digest {digest:x} boxes {boxes:x}", tol.eps());
    for (k, v) in count {
        println!("   {v:7} {k}");
    }
}

#[test]
#[ignore = "a review's draw, by hand"]
fn rv_fuzz() {
    let tol = Tol::witness();
    let mode = u32::try_from(env("RV_FAULT", 0)).unwrap();
    fuzz(
        tol,
        env("RV_FAMILY", 0),
        env("RV_N", 10_000),
        env("RV_SEED", 7),
        mode,
        env("RV_WIDE", 0) == 1,
    );
}

/// Two arcs of circles that turn from two curves to one inside the box: `gap` between
/// their runs, or the first's end the second's start.
fn about_one_circle<T: StoresFoot + Decide>(
    p: T,
    (given, gap): (bool, Option<f64>),
) -> Result<(bool, usize), String> {
    let eps = Tol::witness().eps();
    let still = ((0.0, 0.0), (0.0, 0.0));
    let side = |axes: M, run: [f64; 2]| Side {
        axes: Some((axes, axes)),
        down: true,
        x: (0.0, 0.0),
        y: axes,
        run: run.map(|r| (r, 0.0)),
        off: [(0.0, 0.0); 2],
        z: (0.0, 0.0),
        lean: still,
    };
    let from = 0.5 + gap.unwrap_or(0.0);
    let pose = Pose {
        a: side((1.0, 0.0), [0.0, 0.5]),
        b: side((1.0 + 1.1 * eps, 1.0), [from, from + 0.5]),
        given,
        shared: gap.is_none().then_some((true, false)),
        turn: 0.0,
    };
    told(p, &pose, Tol::witness()).map(|o| {
        let sense = o.contains("Some(Same)");
        (sense, o.matches("end S").count())
    })
}

/// **Whether two arcs are one curve is left unsaid over a box whose members part on
/// it**: apart along the circle (`conic_conic` drops the one-curve reading where
/// `SpanClear` answers), and at a shared vertex (`closed_or_parted` drops the
/// carriers' refusal). Red on main and on this branch.
#[test]
#[ignore = "red: a review's finding, on main too"]
fn a_box_says_where_its_members_part_on_whether_two_arcs_are_one_curve() {
    let eps = Tol::witness().eps();
    let mut wrong = Vec::new();
    for pose in [(true, Some(0.5)), (false, Some(0.5)), (true, None)] {
        let half = 0.2 * eps;
        let (got, log) = read(|| about_one_circle(Interval::from_bounds(-half, half), pose));
        let open = log.left_open().any();
        let members = [-1.0, -0.6, 0.0, 0.6, 1.0].map(|s| {
            let (one, own) = read(|| about_one_circle(s * half, pose));
            (one, own.verdicts == log.verdicts)
        });
        println!("{pose:?}: box {got:?} open {open} {:?}", log.verdicts);
        println!("   members (answer, the box's record): {members:?}");
        if got.is_ok() && !open && members.iter().any(|(one, _)| *one != got) {
            wrong.push((pose, members[2].0 == got && members[2].1));
        }
    }
    assert!(wrong.is_empty(), "(given, apart), whether it certifies: {wrong:?}");
}

/// The author's own draw under a plant (`RV_FAULT`, on the box alone), its tally.
#[test]
#[ignore = "a review's draw, by hand"]
fn rv_row() {
    use geom_core::test_support::members::{Tally, trial};
    let tol = Tol::witness();
    let mode = u32::try_from(env("RV_FAULT", 0)).unwrap();
    let mut draw = Draw(env("RV_SEED", 0x0b0d_2912));
    let mut tally = Tally::default();
    for _ in 0..env("RV_N", 2_000) {
        let (pose, half) = super::roots_owed_rows::drawn(&mut draw, tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                fault::set(mode);
                let got = super::roots_owed_rows::told(p, pose);
                fault::set(0);
                got
            },
            |p| super::roots_owed_rows::told(p, pose),
            || format!("{pose:?} {half:e}"),
        );
    }
    println!("eps {:e} mode {mode}: {tally:?}", tol.eps());
}
