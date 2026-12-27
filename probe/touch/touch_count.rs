//! PROBE: random lumps whose parts touch, on, in and through a plate.
use geom_core::{Point2, Tol};
use std::collections::BTreeMap;
use topo::test_support as fx;
use topo::{AtRestBody, BooleanError, BooleanResult};
type B = AtRestBody<f64>;
type P = (f64, f64);
fn tol() -> Tol {
    Tol::witness()
}
struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn n(&mut self, n: usize) -> usize {
        ((self.u() * n as f64) as usize).min(n - 1)
    }
}
#[derive(Clone)]
enum Sh {
    Poly(Vec<P>),
    Round(P, f64),
}
fn area(p: &[P]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        / 2.0
}
fn clip(p: &[P], (n, c): (P, f64)) -> Vec<P> {
    let d = |q: P| n.0 * q.0 + n.1 * q.1 - c;
    let k = p.len();
    let mut out = Vec::new();
    for i in 0..k {
        let (a, b) = (p[i], p[(i + 1) % k]);
        let (da, db) = (d(a), d(b));
        if da >= 0.0 {
            out.push(a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            let t = da / (da - db);
            out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
        }
    }
    out
}
impl Sh {
    fn poly(&self) -> Vec<P> {
        match self {
            Sh::Poly(p) => p.clone(),
            Sh::Round(c, r) => {
                let n = 200_000;
                (0..n)
                    .map(|i| {
                        let t = std::f64::consts::TAU * i as f64 / n as f64;
                        (c.0 + r * t.cos(), c.1 + r * t.sin())
                    })
                    .collect()
            }
        }
    }
    fn body(&self, z: P) -> B {
        match self {
            Sh::Poly(p) => topo::finish(
                topo::Built::of(fx::prism_z::<f64>(p, z.0, z.1, tol()).body),
                tol(),
            )
            .unwrap(),
            Sh::Round(c, r) => topo::finish(
                topo::Built::of(sweep::test_support::cylinder_of_arcs_at(
                    2,
                    *r,
                    Point2::new(c.0, c.1),
                    z.0,
                    z.1 - z.0,
                    tol(),
                )),
                tol(),
            )
            .unwrap(),
        }
    }
}
type Res = Result<BooleanResult<f64>, BooleanError>;
fn read(r: std::thread::Result<Res>, want: f64) -> (String, Option<B>) {
    match r {
        Err(_) => ("PANIC".into(), None),
        Ok(Err(e)) => {
            let s = format!("{e:?}");
            let head: String = s.chars().take_while(|c| *c != ' ' && *c != '(').collect();
            let mut inner = String::new();
            for w in [
                "RingMeetsOuter",
                "RingMeetsRing",
                "LoopMeetsItself",
                "LoopCrossesItself",
                "Overlap",
                "Unread",
                "Tangent",
                "Shared",
                "Redivided",
                "Unbacked",
                "MaterialOverlaps",
                "UnrecordedContact",
                "Escalated",
                "StaleContact",
            ] {
                if s.contains(w) {
                    inner = format!("/{w}");
                    break;
                }
            }
            (format!("ERR {head}{inner}"), None)
        }
        Ok(Ok(BooleanResult::Empty)) => (
            if want.abs() < 1e-9 {
                "ok"
            } else {
                "WRONG empty"
            }
            .into(),
            None,
        ),
        Ok(Ok(BooleanResult::Body(b))) => {
            if want.is_nan() {
                return ("built".into(), Some(b.body));
            }
            let undecided = match topo::validate_pseudomanifold(&b.body, b.contacts(), tol()) {
                Ok(()) => false,
                Err(e) => {
                    let t = format!("{e:?}");
                    if e.len() == 1 && t.contains("CensusUndecidable") {
                        true
                    } else {
                        return (format!("WRONG 3' {t:.90}"), None);
                    }
                }
            };
            match topo::mass_properties(&b.body, tol(), fx::pinned_resolution(tol())) {
                Ok(m) => {
                    let v = m.enclosure.volume;
                    if (v - want).abs() < 1e-7 {
                        (
                            if undecided { "ok, 3' undecided" } else { "ok" }.into(),
                            Some(b.body),
                        )
                    } else {
                        (format!("WRONG vol {v} want {want}"), Some(b.body))
                    }
                }
                Err(e) => (format!("WRONG mass {:.60}", format!("{e:?}")), None),
            }
        }
    }
}
fn go(f: impl FnOnce() -> Res, want: f64) -> (String, Option<B>) {
    read(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)),
        want,
    )
}
fn main() {
    if std::env::var("LOUD").is_err() {
        std::panic::set_hook(Box::new(|_| {}));
    }
    let a: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let (from, to) = (a[0], a[1]);
    let each = std::env::var("EACH").is_ok();
    let mut tally: BTreeMap<(String, &str, String), (usize, u64)> = BTreeMap::new();
    for seed in from..to {
        let mut g = R(seed.wrapping_mul(7919) + 13);
        let axis = g.n(4) == 0;
        let (th, off) = if axis {
            (0.0, (0.0, 0.0))
        } else {
            (g.r(0.0, 6.3), (g.r(-0.4, 0.4), g.r(-0.4, 0.4)))
        };
        let at = |p: P| -> P {
            let (s, c) = th.sin_cos();
            (off.0 + c * p.0 - s * p.1, off.1 + s * p.0 + c * p.1)
        };
        let hole: Vec<P> = (0..4)
            .map(|i| {
                let t = std::f64::consts::FRAC_PI_2 * i as f64 + g.r(-0.25, 0.25);
                let r = g.r(1.4, 1.8);
                (r * t.cos(), r * t.sin())
            })
            .collect();
        let outer: Vec<P> = vec![(2.6, 0.0), (0.0, 2.6), (-2.6, 0.0), (0.0, -2.6)];
        let lerp = |a: P, b: P, t: f64| (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
        let fan = |g: &mut R, p: P, from: f64, span: f64, k: usize| -> Vec<Vec<P>> {
            let w = span / k as f64;
            (0..k)
                .map(|i| {
                    let a0 = from + w * (i as f64 + g.r(0.1, 0.25));
                    let a1 = from + w * (i as f64 + g.r(0.75, 0.9));
                    let (r0, r1) = (g.r(0.3, 0.6), g.r(0.3, 0.6));
                    vec![
                        p,
                        (p.0 + r0 * a0.cos(), p.1 + r0 * a0.sin()),
                        (p.0 + r1 * a1.cos(), p.1 + r1 * a1.sin()),
                    ]
                })
                .collect()
        };
        let mut framed = true;
        let (kind, plugs): (String, Vec<Sh>) = match g.n(7) {
            0 | 1 => {
                let mask = g.n(16);
                let q: Vec<P> = (0..4)
                    .map(|i| {
                        let t = g.r(0.3, 0.7);
                        let p = lerp(hole[i], hole[(i + 1) % 4], t);
                        if mask >> i & 1 == 1 {
                            p
                        } else {
                            let s = g.r(0.5, 0.75);
                            (s * p.0, s * p.1)
                        }
                    })
                    .collect();
                (format!("plug{}", mask.count_ones()), vec![Sh::Poly(q)])
            }
            2 => {
                let i = g.n(4);
                let (a, l, r) = (hole[i], hole[(i + 1) % 4], hole[(i + 3) % 4]);
                let (t, u) = (g.r(0.2, 0.4), g.r(0.2, 0.4));
                let m = |p: P| (0.6 * p.0, 0.6 * p.1);
                (
                    "corner".into(),
                    vec![Sh::Poly(vec![a, m(lerp(a, l, t)), m(lerp(a, r, u))])],
                )
            }
            3 => {
                framed = g.n(2) == 0;
                let k = 2 + g.n(2);
                (
                    format!("fan{k}"),
                    fan(&mut g, (0.05, -0.1), 0.3, std::f64::consts::TAU, k)
                        .into_iter()
                        .map(Sh::Poly)
                        .collect(),
                )
            }
            4 => {
                let i = g.n(4);
                let (p, q) = (hole[i], hole[(i + 1) % 4]);
                let m = lerp(p, q, g.r(0.4, 0.6));
                let dir = (q.1 - p.1).atan2(q.0 - p.0);
                let k = 1 + g.n(2);
                (
                    format!("side-fan{k}"),
                    fan(&mut g, m, dir, std::f64::consts::PI, k)
                        .into_iter()
                        .map(Sh::Poly)
                        .collect(),
                )
            }
            5 => {
                // a square boss and another whose corner touches its side
                framed = g.n(2) == 0;
                let h = 0.35;
                let b = vec![(-0.6, -h), (0.0, -h), (0.0, h), (-0.6, h)];
                let y = if g.n(4) == 0 { h } else { g.r(-0.2, 0.2) };
                let (u, w) = (g.r(0.1, 0.4), g.r(0.1, 0.4));
                (
                    "side".into(),
                    vec![
                        Sh::Poly(b),
                        Sh::Poly(vec![(0.0, y), (0.6, y - u), (0.6, y + w)]),
                    ],
                )
            }
            _ => {
                // a round plug touching one or two sides
                let dist = |c: P, i: usize| {
                    let (p, q) = (hole[i], hole[(i + 1) % 4]);
                    let l = (q.0 - p.0).hypot(q.1 - p.1);
                    ((q.0 - p.0) * (c.1 - p.1) - (q.1 - p.1) * (c.0 - p.0)) / l
                };
                let c = (g.r(-0.2, 0.2), g.r(-0.2, 0.2));
                let r = (0..4).map(|i| dist(c, i)).fold(9.0, f64::min);
                ("round".into(), vec![Sh::Round(c, r)])
            }
        };
        let place = |s: &Sh| match s {
            Sh::Poly(p) => {
                let mut p: Vec<P> = p.iter().map(|&q| at(q)).collect();
                if area(&p) < 0.0 {
                    p.reverse();
                }
                Sh::Poly(p)
            }
            Sh::Round(c, r) => Sh::Round(at(*c), *r),
        };
        let plugs: Vec<Sh> = plugs.iter().map(place).collect();
        let (hole, outer) = (place(&Sh::Poly(hole)), place(&Sh::Poly(outer)));
        let mut parts: Vec<(f64, Vec<P>)> = plugs.iter().map(|p| (1.0, p.poly())).collect();
        if framed {
            parts.push((1.0, outer.poly()));
            parts.push((-1.0, hole.poly()));
        }
        let sum = |parts: &[(f64, Vec<P>)], cut: Option<(P, f64)>| -> f64 {
            parts
                .iter()
                .map(|(s, p)| {
                    s * match cut {
                        Some(h) => area(&clip(p, h)),
                        None => area(p),
                    }
                })
                .sum()
        };
        let z = (1.0, 2.0);
        // The lump.
        let mut lump: Option<B> = if framed {
            go(
                || topo::subtract(&outer.body(z), &hole.body((0.5, 2.5)), tol()),
                area(&outer.poly()) - area(&hole.poly()),
            )
            .1
        } else {
            None
        };
        let mut bad = None;
        for p in &plugs {
            let b = p.body(z);
            lump = match lump.take() {
                None => Some(b),
                Some(l) => {
                    let (s, n) = go(|| topo::union(&l, &b, tol()), f64::NAN);
                    match n {
                        Some(n) => Some(n),
                        None => {
                            bad = Some(s);
                            break;
                        }
                    }
                }
            };
        }
        let mut say = |op: &'static str, s: String| {
            if each {
                println!("{seed} {kind} {op} {s}");
            }
            let e = tally.entry((kind.clone(), op, s)).or_insert((0, seed));
            e.0 += 1;
        };
        if let Some(s) = bad {
            say("lump", s);
            continue;
        }
        let lump = lump.unwrap();
        let la = sum(&parts, None);
        // The plate, and at times a hole through it at the middle of a gap.
        let sq = |h: f64, c: P| {
            vec![
                (c.0 - h, c.1 - h),
                (c.0 + h, c.1 - h),
                (c.0 + h, c.1 + h),
                (c.0 - h, c.1 + h),
            ]
        };
        let whole = sq(3.6, (0.0, 0.0));
        let drilled = g.n(3) == 0;
        let dc = at((g.r(-1.0, 1.0), g.r(-1.0, 1.0)));
        let plate = |z: P| -> Option<B> {
            let p = Sh::Poly(whole.clone()).body(z);
            if drilled {
                go(
                    || {
                        topo::subtract(
                            &p,
                            &Sh::Poly(sq(0.07, dc)).body((z.0 - 0.5, z.1 + 0.5)),
                            tol(),
                        )
                    },
                    f64::NAN,
                )
                .1
            } else {
                Some(p)
            }
        };
        // The drill's area beside the lump: 0 or whole, or the case is dropped.
        let wind = |q: P| {
            let inside = |p: &[P]| {
                let n = p.len();
                (0..n)
                    .filter(|&i| {
                        let (a, b) = (p[i], p[(i + 1) % n]);
                        (a.1 > q.1) != (b.1 > q.1)
                            && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1) + a.0
                    })
                    .count()
                    % 2
                    == 1
            };
            parts
                .iter()
                .map(|(s, p)| if inside(p) { *s } else { 0.0 })
                .sum::<f64>()
        };
        let da = if drilled {
            let mut w: Vec<f64> = Vec::new();
            for i in 0..=8 {
                for j in 0..=8 {
                    w.push(wind((
                        dc.0 - 0.07 + 0.14 * i as f64 / 8.0,
                        dc.1 - 0.07 + 0.14 * j as f64 / 8.0,
                    )));
                }
            }
            if w.iter().any(|x| *x != w[0]) {
                continue;
            }
            if w[0] > 0.5 {
                continue;
            }
            4.0 * 0.07 * 0.07
        } else {
            0.0
        };
        let (Some(low), Some(deep), Some(even), Some(top)) = (
            plate((0.0, 1.0)),
            plate((0.5, 2.0)),
            plate(z),
            plate((2.0, 3.0)),
        ) else {
            continue;
        };
        let pa = area(&whole) - da;
        let half = {
            let t = g.r(0.0, 6.3);
            let n = (t.cos(), t.sin());
            let c = n.0 * off.0 + n.1 * off.1 + g.r(-0.8, 0.8);
            (n, c)
        };
        // Everything on the low side of the half plane.
        let slab = {
            let (n, c) = half;
            let q = (n.0 * c, n.1 * c);
            let u = (-n.1, n.0);
            let f = |a: f64, b: f64| (q.0 + a * u.0 + b * n.0, q.1 + a * u.1 + b * n.1);
            Sh::Poly(vec![
                f(-9.0, 0.0),
                f(9.0, 0.0),
                f(9.0, -12.0),
                f(-9.0, -12.0),
            ])
        }
        .body((-1.0, 4.0));
        let ca = area(&clip(&whole, half))
            - if drilled {
                area(&clip(&sq(0.07, dc), half))
            } else {
                0.0
            };
        let cl = sum(&parts, Some(half));
        let mut run = |op: &'static str,
                       then: [&'static str; 1],
                       f: &dyn Fn() -> Res,
                       vol: f64,
                       cut: f64|
         -> Option<B> {
            let (s, b) = go(f, vol);
            say(op, s);
            if let Some(b) = &b {
                let (s, _) = go(|| topo::subtract(b, &slab, tol()), cut);
                say(then[0], s);
            }
            b
        };
        let st = run(
            "stands",
            ["stands,cut"],
            &|| topo::union(&lump, &low, tol()),
            la + pa,
            cl + ca,
        );
        run(
            "stands'",
            ["stands',cut"],
            &|| topo::union(&low, &lump, tol()),
            la + pa,
            cl + ca,
        );
        run(
            "flush",
            ["flush,cut"],
            &|| topo::subtract(&deep, &lump, tol()),
            1.5 * pa - la,
            1.5 * ca - cl,
        );
        run(
            "through",
            ["through,cut"],
            &|| topo::subtract(&even, &lump, tol()),
            pa - la,
            ca - cl,
        );
        if let Some(st) = st {
            run(
                "lid",
                ["lid,cut"],
                &|| topo::union(&st, &top, tol()),
                la + 2.0 * pa,
                cl + 2.0 * ca,
            );
        }
        // One plug at a time, into a pocket and out of a block.
        let frame = if framed {
            go(
                || topo::subtract(&outer.body(z), &hole.body((0.5, 2.5)), tol()),
                f64::NAN,
            )
            .1
        } else {
            None
        };
        let steps: Vec<(B, f64, f64)> = plugs
            .iter()
            .map(|p| (p.body(z), area(&p.poly()), area(&clip(&p.poly(), half))))
            .collect();
        let fr = if framed {
            (
                area(&outer.poly()) - area(&hole.poly()),
                area(&clip(&outer.poly(), half)) - area(&clip(&hole.poly(), half)),
            )
        } else {
            (0.0, 0.0)
        };
        for (op, cut, sign) in [
            ("in", "in,cut", 1.0),
            ("in'", "in',cut", 1.0),
            ("out", "out,cut", -1.0),
            ("out-thru", "out-thru,cut", -1.0),
        ] {
            let base = match op {
                "out" => &deep,
                "out-thru" => &even,
                _ => &low,
            };
            let h = if op == "out" { 1.5 } else { 1.0 };
            let mut now = match &frame {
                Some(f) => {
                    if sign > 0.0 {
                        go(|| topo::union(base, f, tol()), f64::NAN).1
                    } else {
                        go(|| topo::subtract(base, f, tol()), f64::NAN).1
                    }
                }
                None => go(|| topo::union(base, base, tol()), f64::NAN).1,
            };
            let (mut v, mut vc) = (h * pa + sign * fr.0, h * ca + sign * fr.1);
            for (k, (p, ap, cp)) in steps.iter().enumerate() {
                let Some(n) = &now else { break };
                v += sign * ap;
                vc += sign * cp;
                let (s, b) = go(
                    || match op {
                        "in" => topo::union(n, p, tol()),
                        "in'" => topo::union(p, n, tol()),
                        _ => topo::subtract(n, p, tol()),
                    },
                    v,
                );
                if k + 1 == steps.len() || b.is_none() {
                    say(op, s);
                }
                now = b;
            }
            if let Some(b) = &now {
                let (s, _) = go(|| topo::subtract(b, &slab, tol()), vc);
                say(cut, s);
            }
        }
    }
    for ((k, o, s), (n, first)) in &tally {
        println!("{n:5} {k:10} {o:12} {s}  (first {first})");
    }
}
