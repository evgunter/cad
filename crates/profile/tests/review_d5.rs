//! Review probes of `ellipse_to` (PR 10480). Not for merge: each prints
//! what it measured (`--nocapture`), and asserts only the oracle.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use core::f64::consts::{PI, TAU};
use std::collections::BTreeMap;

use geom_core::sym::{SymBudget, SymRules, with_session_rules};
use geom_core::test_support::RawEnds;
use geom_core::{ArcSweep, Decide, Ellipse2, Interval, Point2, Sym, Tol, UnitVec2, Vec2};
use profile::lift::{LiftOutcome, lift_checked};
use profile::{
    Center, ConstructedLoop, ConstructedProfile, ConstructedSegment, Open, PathErrorKind,
    ProfileLoop, RawLoop, Segment, SketchPlane, Start, Step, Stretched, replay,
};

fn tol() -> Tol {
    Tol::witness()
}
fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}
struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (self.r(a.ln(), b.ln())).exp()
    }
}
/// The oracle's ellipse: centre, direction angle, size along, size across.
#[derive(Clone, Copy, Debug)]
struct O {
    c: (f64, f64),
    th: f64,
    a: f64,
    b: f64,
}
impl O {
    fn at(&self, t: f64) -> Point2<f64> {
        let (x, y) = (self.a * t.cos(), self.b * t.sin());
        let (s, k) = self.th.sin_cos();
        p(self.c.0 + k * x - s * y, self.c.1 + s * x + k * y)
    }
    fn d(&self, t: f64) -> (f64, f64) {
        let (x, y) = (-self.a * t.sin(), self.b * t.cos());
        let (s, k) = self.th.sin_cos();
        (k * x - s * y, s * x + k * y)
    }
    fn spec(&self, w: ArcSweep, e: Point2<f64>) -> Stretched<f64, Point2<f64>> {
        Stretched {
            c: p(self.c.0, self.c.1),
            along: Vec2::new(self.th.cos(), self.th.sin()),
            factor: self.a / self.b,
            winding: w,
            p: e,
        }
    }
}
fn way(s: f64) -> ArcSweep {
    if s > 0.0 { ArcSweep::Ccw } else { ArcSweep::Cw }
}
fn ell<T: geom_core::Real>(lp: &ConstructedLoop<T>, k: usize) -> Ellipse2<T> {
    match lp.segments()[k] {
        ConstructedSegment::Ellipse { ellipse } => ellipse,
        ref o => panic!("{o:?}"),
    }
}
fn draw_one(r: &mut R, far: f64) -> (O, f64, f64) {
    let f = r.log(0.01, 100.0);
    let b = r.log(0.1, 10.0);
    let o = O {
        c: (r.r(-far, far), r.r(-far, far)),
        th: r.r(-PI, PI),
        a: b * f,
        b,
    };
    let t0 = r.r(-PI, PI);
    let s = match (r.u() * 4.0) as u32 {
        0 => r.log(1e-4, 1e-1),
        1 => TAU - r.log(1e-3, 0.3),
        _ => r.r(0.1, 6.0),
    } * if r.u() < 0.5 { 1.0 } else { -1.0 };
    (o, t0, s)
}

/// Claim 1, f64.
#[test]
fn d5_oracle_f64() {
    for far in [0.0, 10.0, 1e3, 1e5] {
        let mut r = R(77);
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        let (mut worst, mut wsweep, mut wdir) = (0.0f64, 0.0f64, 0.0f64);
        for _ in 0..20_000 {
            let (o, t0, s) = draw_one(&mut r, far);
            let (a, b) = (o.at(t0), o.at(t0 + s));
            let got = Open
                .at(a)
                .ellipse_to(o.spec(way(s), b), tol())
                .and_then(|t| t.line_to(Start, tol()));
            let lp = match got {
                Ok(l) => l.loop_,
                Err(e) => {
                    *seen.entry(format!("{:?}", e.kind())).or_default() += 1;
                    continue;
                }
            };
            *seen.entry("drawn".into()).or_default() += 1;
            let e = ell(&lp, 0);
            assert_eq!((lp.vertices()[0].x, lp.vertices()[1].y), (a.x, b.y));
            wsweep = wsweep.max((e.sweep - s).abs());
            assert!((e.sweep - s).abs() < 1e-3, "{o:?} {t0} {s} {e:?}");
            assert!(
                (e.semi_u / o.a - 1.0).abs() < 1e-3 && (e.semi_v / o.b - 1.0).abs() < 1e-3,
                "{o:?} {e:?}"
            );
            for i in 0..=8 {
                let u = f64::from(i) / 8.0;
                worst = worst.max(e.point_from(a, u).distance(o.at(t0 + s * u)));
            }
            let h = e.heading(e.phase_at(a), way(s)).get();
            let d = o.d(t0);
            let n = d.0.hypot(d.1) * s.signum();
            wdir = wdir.max((h.x - d.0 / n).hypot(h.y - d.1 / n));
        }
        println!(
            "eps {:e} far {far:e}: {seen:?} worst point {worst:e} sweep {wsweep:e} heading {wdir:e}",
            tol().eps()
        );
    }
}

fn lane<T: Decide + RawEnds>() {
    let l = T::from_f64;
    let pt = |q: Point2<f64>| Point2::new(l(q.x), l(q.y));
    let mut r = R(5);
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let (mut wide, mut out) = (0.0f64, 0);
    for _ in 0..400 {
        let (o, t0, s) = draw_one(&mut r, 10.0);
        let (a, b) = (o.at(t0), o.at(t0 + s));
        let q = o.spec(way(s), b);
        let spec = Stretched {
            c: pt(q.c),
            along: Vec2::new(l(q.along.x), l(q.along.y)),
            factor: l(q.factor),
            winding: q.winding,
            p: pt(b),
        };
        match Open
            .at(pt(a))
            .ellipse_to(spec, tol())
            .and_then(|t| t.line_to(Start, tol()))
        {
            Err(e) => *seen.entry(format!("{:?}", e.kind())).or_default() += 1,
            Ok(lp) => {
                *seen.entry("drawn".into()).or_default() += 1;
                let e = ell(&lp.loop_, 0);
                wide = wide.max(e.sweep.hi() - e.sweep.lo());
                // the oracle's own rounding is not in the box: pad
                if s < e.sweep.lo() - 1e-9 || s > e.sweep.hi() + 1e-9 {
                    out += 1;
                }
            }
        }
    }
    println!(
        "{} eps {:e}: {seen:?} widest sweep {wide:e}, oracle outside {out}",
        core::any::type_name::<T>(),
        tol().eps()
    );
    assert_eq!(out, 0);
}
#[test]
fn d5_oracle_lanes() {
    let b = || SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    lane::<f64>();
    lane::<Interval>();
    let _ = with_session_rules(b(), SymRules::shipped(), lane::<Sym<f64>>);
    let _ = with_session_rules(b(), SymRules::shipped(), lane::<Sym<Interval>>);
}

/// True distance from `q` to the oracle's ellipse (dense then refine).
fn dist(o: &O, q: Point2<f64>) -> f64 {
    let f = |t: f64| o.at(t).distance(q);
    let n = 40_000;
    let k = (0..n)
        .min_by(|&i, &j| {
            f(TAU * f64::from(i) / f64::from(n)).total_cmp(&f(TAU * f64::from(j) / f64::from(n)))
        })
        .unwrap();
    let (mut lo, mut hi) = (
        TAU * f64::from(k - 1) / f64::from(n),
        TAU * f64::from(k + 1) / f64::from(n),
    );
    for _ in 0..200 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if f(a) < f(b) { hi = b } else { lo = a }
    }
    f((lo + hi) / 2.0)
}

/// Claim 2: verdict against the true distance, and the reading said.
#[test]
fn d5_end_off_the_ellipse() {
    let eps = tol().eps();
    println!("eps {eps:e} k {}", tol().k());
    for (name, a, b) in [
        ("2:1", 2.0, 1.0),
        ("1000:1", 1000.0, 1.0),
        ("1:1000", 1.0, 1000.0),
        ("1e4:1", 1e4, 1.0),
    ] {
        let o = O {
            c: (0.0, 0.0),
            th: 0.0,
            a,
            b,
        };
        for (side, q, n) in [
            ("major+", p(a, 0.0), (1.0, 0.0)),
            ("minor+", p(0.0, b), (0.0, 1.0)),
            ("oblique", o.at(0.7), {
                let d = o.d(0.7);
                let m = d.0.hypot(d.1);
                (d.1 / m, -d.0 / m)
            }),
        ] {
            let mut row = vec![];
            for k in [0.5, 0.99, 1.01, 3.0, 9.0, 11.0, 100.0, -0.99, -11.0] {
                let e = p(q.x + n.0 * k * eps, q.y + n.1 * k * eps);
                let g = Open
                    .at(o.at(2.5))
                    .ellipse_to(o.spec(ArcSweep::Cw, e), tol())
                    .err()
                    .map(|e| e.kind());
                row.push(format!(
                    "{k}:{}",
                    g.map_or("ok".into(), |k| format!("{k:?}"))
                ));
            }
            println!("{name} {side}: {}", row.join(" "));
        }
    }
    let o = O {
        c: (0.0, 0.0),
        th: 0.0,
        a: 1000.0,
        b: 1.0,
    };
    for q in [
        p(500.0, 0.0),
        p(999.0, 0.0),
        p(999.99, 0.0),
        p(1000.0, 0.01),
        p(0.0, 0.5),
        p(700.0, 0.3),
        p(1000.0, 1.0),
        p(1000.0, 1e-4),
    ] {
        let g = Open
            .at(p(0.0, 1.0))
            .ellipse_to(o.spec(ArcSweep::Cw, q), tol())
            .err()
            .map(|e| e.to_string()[..60].to_string());
        println!("({}, {}): true {:.6} said {g:?}", q.x, q.y, dist(&o, q));
    }
    let o = O {
        c: (0.0, 0.0),
        th: 0.0,
        a: 2.0,
        b: 1.0,
    };
    for q in [p(1.0, 0.0), p(1.9, 0.0), p(0.0, 0.5), p(3.0, 0.0)] {
        let g = Open
            .at(p(0.0, 1.0))
            .ellipse_to(o.spec(ArcSweep::Cw, q), tol())
            .err()
            .map(|e| e.to_string());
        println!("2:1 ({}, {}): true {:.6} said {g:?}", q.x, q.y, dist(&o, q));
    }
}

fn head() -> Stretched<f64, Point2<f64>> {
    Stretched {
        c: p(0.0, 5.0),
        along: Vec2::new(1.0, 0.0),
        factor: 2.0,
        winding: ArcSweep::Ccw,
        p: p(0.0, 6.0),
    }
}

/// Claims 3 and 5: the short leg before, the two readings, the recourses.
#[test]
fn d5_departures() {
    let eps = tol().eps();
    for wall in [5.0, 1.0, 1e-2, 1e-3] {
        for k in [0.5, 2.0, 11.0, 50.0] {
            // the wall arrives tilted by k eps (over the head's arm of 1).
            let d = k * eps;
            let from = p(2.0 - wall * d, 5.0 - wall);
            let w = || {
                Open.at(p(0.0, -3.0))
                    .line_to(from, tol())
                    .unwrap()
                    .line_to(p(2.0, 5.0), tol())
                    .unwrap()
            };
            let bare = w()
                .ellipse_to(head(), tol())
                .map(|_| ())
                .map_err(|e| e.kind());
            let said = w()
                .tangent()
                .ellipse_to(head(), tol())
                .map(|_| ())
                .map_err(|e| e.kind());
            let table = RawLoop::new([
                (p(0.0, -3.0), Segment::Line),
                (from, Segment::Line),
                (
                    p(2.0, 5.0),
                    Segment::Ellipse(Ellipse2 {
                        centre: p(0.0, 5.0),
                        principal: UnitVec2::of_angle(0.0),
                        semi_u: 2.0,
                        semi_v: 1.0,
                        sweep: PI / 2.0,
                    }),
                ),
                (p(0.0, 6.0), Segment::Line),
            ]);
            let lifted = brief(&lift_checked(&table, tol()));
            println!(
                "wall {wall:e} tilt {k} eps: bare {bare:?} | .tangent() {said:?} | lift {lifted}"
            );
        }
    }
}
fn brief(o: &LiftOutcome) -> String {
    match o {
        LiftOutcome::Lifted {
            rotation,
            fidelity,
            worst_abs,
            ..
        } => format!("Lifted rot {rotation} {fidelity:?} {worst_abs:e}"),
        LiftOutcome::Refused(r) => format!("Refused {r:?}"),
        LiftOutcome::ReplayRefused { error, .. } => format!("ReplayRefused {error}"),
        LiftOutcome::Mismatch { worst_ulps, .. } => format!("Mismatch {worst_ulps}"),
        #[allow(unreachable_patterns)]
        o => format!("{o:?}"),
    }
}

#[test]
fn d5_messages_and_recourses() {
    let wall = || Open.at(p(2.0, 0.0)).line_to(p(2.0, 5.0), tol()).unwrap();
    let back = Stretched {
        winding: ArcSweep::Cw,
        p: p(0.0, 4.0),
        ..head()
    };
    let say = |w: &str, e: Option<String>| println!("## {w}: {}", e.unwrap_or("DRAWS".into()));
    say(
        "cusp() then a smooth leg",
        wall()
            .cusp()
            .ellipse_to(head(), tol())
            .err()
            .map(|e| e.to_string()),
    );
    say(
        "tangent() reversed",
        wall()
            .tangent()
            .ellipse_to(back, tol())
            .err()
            .map(|e| e.to_string()),
    );
    say(
        "entry toward, reversed",
        Open.at(p(2.0, 5.0))
            .toward(0.0, -1.0, tol())
            .unwrap()
            .ellipse_to(head(), tol())
            .err()
            .map(|e| e.to_string()),
    );
    let floor = || Open.at(p(0.0, 5.0)).line_to(p(2.0, 5.0), tol()).unwrap();
    say(
        "floor turn -90, reversed",
        floor()
            .turn(-PI / 2.0, tol())
            .unwrap()
            .ellipse_to(head(), tol())
            .err()
            .map(|e| e.to_string()),
    );
    let round = Stretched {
        factor: 1.0,
        p: p(0.0, 7.0),
        ..head()
    };
    say(
        "tangent() then near circle",
        wall()
            .tangent()
            .ellipse_to(round, tol())
            .err()
            .map(|e| e.to_string()),
    );
    let steps = [
        Step::At(p(2.0, 0.0)),
        Step::LineTo(profile::Target::Point(p(2.0, 5.0))),
        Step::Tangent,
        Step::ArcTo(profile::ArcData::Center {
            c: p(0.0, 5.0),
            winding: ArcSweep::Ccw,
            target: profile::Target::Point(p(0.0, 7.0)),
        }),
    ];
    say(
        ".. its recourse, arc_to after tangent()",
        replay(&steps, tol()).err().map(|e| e.to_string()),
    );
    say(
        ".. its recourse without tangent()",
        wall()
            .arc_to(
                Center {
                    c: p(0.0, 5.0),
                    winding: ArcSweep::Ccw,
                    p: p(0.0, 7.0),
                },
                tol(),
            )
            .err()
            .map(|e| e.to_string()),
    );
    let at = |a: Point2<f64>, s: Stretched<f64, Point2<f64>>| {
        Open.at(a)
            .ellipse_to(s, tol())
            .err()
            .map(|e: profile::PathError<f64>| e.to_string())
    };
    let o = Stretched {
        c: p(0.0, 0.0),
        along: Vec2::new(1.0, 0.0),
        factor: 2.0,
        winding: ArcSweep::Ccw,
        p: p(0.0, 1.0),
    };
    say(
        "tiny positive factor",
        at(
            p(1.0, 0.0),
            Stretched {
                factor: 1e-12,
                p: p(0.0, 1e12),
                ..o
            },
        ),
    );
    say(
        "factor 1e-10",
        at(
            p(1.0, 0.0),
            Stretched {
                factor: 1e-10,
                p: p(0.0, 1e10),
                ..o
            },
        ),
    );
    say(
        "huge factor",
        at(p(2.0, 0.0), Stretched { factor: 1e30, ..o }),
    );
    say(
        "huge factor inf",
        at(
            p(2.0, 0.0),
            Stretched {
                factor: f64::INFINITY,
                ..o
            },
        ),
    );
    say(
        "nan factor",
        at(
            p(2.0, 0.0),
            Stretched {
                factor: f64::NAN,
                ..o
            },
        ),
    );
    say(
        "along nearly unit",
        at(
            p(2.0, 0.0),
            Stretched {
                along: Vec2::new(1.0 + 40.0 * tol().eps(), 0.0),
                ..o
            },
        ),
    );
    say(
        "along two digits",
        at(
            p(2.0, 0.0),
            Stretched {
                along: Vec2::new(0.707, 0.707),
                ..o
            },
        ),
    );
    say(
        "centre on end",
        at(
            p(2.0, 0.0),
            Stretched {
                p: p(0.0, 0.0),
                ..o
            },
        ),
    );
    say(
        "bad end",
        at(
            p(2.0, 0.0),
            Stretched {
                p: p(0.0, 1.0 + 20.0 * tol().eps()),
                ..o
            },
        ),
    );
    say(
        "in-band end",
        at(
            p(2.0, 0.0),
            Stretched {
                p: p(0.0, 1.0 + 4.0 * tol().eps()),
                ..o
            },
        ),
    );
    say(
        "in-band departure",
        wall()
            .turn(4.0 * tol().eps(), tol())
            .err()
            .map(|e| e.to_string()),
    );
    say(
        "angle in band",
        Open.at(p(2.0, 5.0))
            .angle(PI / 2.0 + 4.0 * tol().eps(), tol())
            .unwrap()
            .ellipse_to(head(), tol())
            .err()
            .map(|e| e.to_string()),
    );
    say(
        "off direction",
        wall()
            .tangent()
            .ellipse_to(
                Stretched {
                    c: p(1.0, 5.0 - 0.75f64.sqrt()),
                    p: p(-1.0, 5.0 - 0.75f64.sqrt()),
                    ..head()
                },
                tol(),
            )
            .err()
            .map(|e| e.to_string()),
    );
}

/// Claim 6: draw, lift, replay, over random loops with one, or two smooth, ellipse arcs.
#[test]
fn d5_lift_round_trip() {
    for far in [0.0, 10.0, 1e3] {
        let mut r = R(9);
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        let mut example: BTreeMap<String, String> = BTreeMap::new();
        for i in 0..4000 {
            let (o, t0, s) = draw_one(&mut r, far);
            let (a, b) = (o.at(t0), o.at(t0 + s));
            let shape = i % 4;
            let lp = match shape {
                0 => Open
                    .at(a)
                    .ellipse_to(o.spec(way(s), b), tol())
                    .and_then(|t| t.line_to(Start, tol())),
                1 => Open.at(b).line_to(a, tol()).and_then(|t| {
                    t.ellipse_to(
                        Stretched {
                            c: p(o.c.0, o.c.1),
                            along: Vec2::new(o.th.cos(), o.th.sin()),
                            factor: o.a / o.b,
                            winding: way(s),
                            p: Start,
                        },
                        tol(),
                    )
                }),
                // out of a tangent line, into the arc
                2 => {
                    let d = o.d(t0);
                    let n = d.0.hypot(d.1) * s.signum();
                    let q = p(a.x - d.0 / n, a.y - d.1 / n);
                    Open.at(q)
                        .line_to(a, tol())
                        .and_then(|t| t.tangent().ellipse_to(o.spec(way(s), b), tol()))
                        .and_then(|t| t.line_to(Start, tol()))
                }
                // two pieces of one ellipse, whole
                _ => {
                    let w = way(s);
                    Open.at(a).ellipse_to(o.spec(w, b), tol()).and_then(|t| {
                        t.tangent().ellipse_to(
                            Stretched {
                                c: p(o.c.0, o.c.1),
                                along: Vec2::new(o.th.cos(), o.th.sin()),
                                factor: o.a / o.b,
                                winding: w,
                                p: Start.arrives_tangent(),
                            },
                            tol(),
                        )
                    })
                }
            };
            let lp = match lp {
                Ok(l) => l.loop_,
                Err(e) => {
                    *seen
                        .entry(format!("{shape} not drawn {:?}", e.kind()))
                        .or_default() += 1;
                    continue;
                }
            };
            for (rev, table) in [("", lp.clone().into_loop()), ("rev ", reversed(&lp))] {
                let out = brief(&lift_checked(&table, tol()));
                let key = format!(
                    "{shape} {rev}{}",
                    out.split_whitespace().take(4).collect::<Vec<_>>().join(" ")
                );
                example
                    .entry(key.clone())
                    .or_insert_with(|| format!("{o:?} t0 {t0} s {s}: {out}"));
                *seen.entry(key).or_default() += 1;
            }
        }
        println!("eps {:e} far {far:e}", tol().eps());
        for (k, v) in &seen {
            println!(
                "  {v:5} {k}   e.g. {}",
                example
                    .get(k)
                    .filter(|_| !k.contains("Lifted"))
                    .map_or("", |s| s)
            );
        }
    }
}
fn reversed(lp: &ConstructedLoop<f64>) -> ProfileLoop<f64> {
    let v = lp.vertices();
    let s = lp.segments();
    let n = v.len();
    RawLoop::new((0..n).map(|i| {
        let k = (n - i) % n;
        (v[k], s[(n - 1 - i) % n].reversed().segment())
    }))
}

/// Claim 6: a lone validating ellipse loop and nearly-tangent halves.
#[test]
fn d5_validates_whole() {
    let whole = RawLoop::new([(
        p(2.0, 0.0),
        Segment::Ellipse(Ellipse2 {
            centre: p(0.0, 0.0),
            principal: UnitVec2::of_angle(0.0),
            semi_u: 2.0,
            semi_v: 1.0,
            sweep: TAU,
        }),
    )]);
    println!("whole lift {}", brief(&lift_checked(&whole, tol())));
    let lp = Open
        .at(p(2.0, 0.0))
        .ellipse_to(head_o(), tol())
        .unwrap()
        .line_to(Start, tol())
        .unwrap()
        .loop_;
    println!(
        "half {:?}",
        ConstructedProfile::new(SketchPlane::xy(), vec![lp])
            .validate(tol())
            .err()
            .map(|e| e.to_string())
    );
    let _ = PathErrorKind::Escalated;
}
fn head_o() -> Stretched<f64, Point2<f64>> {
    Stretched {
        c: p(0.0, 0.0),
        along: Vec2::new(1.0, 0.0),
        factor: 2.0,
        winding: ArcSweep::Ccw,
        p: p(-2.0, 0.0),
    }
}

/// Follow-ups: the wall-5 escalation, the squeezed ellipse both ways, true distance of accepted ends.
#[test]
fn d5_follow_ups() {
    let eps = tol().eps();
    for (wall, k) in [(5.0, 0.5), (5.0, 0.9), (4.0, 0.5), (1.0, 0.5)] {
        let from = p(2.0 - wall * k * eps, 5.0 - wall);
        let w = Open
            .at(p(0.0, -3.0))
            .line_to(from, tol())
            .unwrap()
            .line_to(p(2.0, 5.0), tol())
            .unwrap();
        println!(
            "wall {wall} k {k}: {:?}",
            w.ellipse_to(head(), tol()).err().map(|e| e.to_string())
        );
    }
    for (short, long) in [(1e-3, 1.0), (1e-3, 100.0), (1e-2, 0.3), (1e-2, 10.0)] {
        // semi `short` along x, `long` along y: factor short/long.
        let s = |w, q| Stretched {
            c: p(0.0, 0.0),
            along: Vec2::new(1.0, 0.0),
            factor: short / long,
            winding: w,
            p: q,
        };
        let t = |r: Option<profile::PathError<f64>>| {
            r.map_or("DRAWS".into(), |e| {
                e.to_string().chars().take(110).collect::<String>()
            })
        };
        println!(
            "eps {eps:e} semi {short:e} x {long:e}: from the flat side: {}",
            t(Open
                .at(p(short, 0.0))
                .ellipse_to(s(ArcSweep::Ccw, p(0.0, long)), tol())
                .err())
        );
        println!(
            "      from the sharp end: {}",
            t(Open
                .at(p(0.0, long))
                .ellipse_to(s(ArcSweep::Cw, p(short, 0.0)), tol())
                .err())
        );
        // the same ellipse named along its long axis
        println!(
            "      the same, along y: {}",
            t(Open
                .at(p(short, 0.0))
                .ellipse_to(
                    Stretched {
                        along: Vec2::new(0.0, 1.0),
                        factor: long / short,
                        ..s(ArcSweep::Ccw, p(0.0, long))
                    },
                    tol()
                )
                .err())
        );
        let lp = Open
            .at(p(0.0, long))
            .ellipse_to(s(ArcSweep::Cw, p(short, 0.0)), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap()
            .loop_;
        println!(
            "      lift {} | reversed {}",
            brief(&lift_checked(&lp.clone().into_loop(), tol())),
            brief(&lift_checked(&reversed(&lp), tol()))
        );
    }
    // accepted ends far off, by true distance
    let mut r = R(3);
    let (mut worst, mut at) = (0.0f64, String::new());
    for _ in 0..300 {
        let o = O {
            c: (0.0, 0.0),
            th: 0.0,
            a: 1.0,
            b: r.log(30.0 * eps, 1e-1),
        };
        let t = r.log(1e-6, 1.5);
        let q = o.at(t);
        let d = o.d(t);
        let m = d.0.hypot(d.1);
        for k in [1.0, 1.5, 2.0, 3.0, 6.0] {
            for sgn in [1.0, -1.0] {
                let e = p(q.x + sgn * d.1 / m * k * eps, q.y - sgn * d.0 / m * k * eps);
                if Open
                    .at(p(-1.0, 0.0))
                    .ellipse_to(o.spec(ArcSweep::Ccw, e), tol())
                    .is_ok()
                {
                    let dd = dist(&o, e) / eps;
                    if dd > worst {
                        worst = dd;
                        at = format!("{o:?} t {t} k {k} {sgn}");
                    }
                }
            }
        }
    }
    println!("eps {eps:e}: the farthest accepted end stands {worst} eps off: {at}");
}

/// A corner bound just past the band, and a leg just off the direction: what the door accepts, validation cannot decide.
#[test]
fn d5_a_corner_accepted_in_validations_band() {
    let eps = tol().eps();
    for (turn, off) in [(10.5, 0.0), (10.5, -0.9), (10.5, 0.9)] {
        // The leg leaves at `turn + off` eps from the wall, over an arm of 1.
        let t = (turn + off) * eps;
        let c = p(2.0 - 2.0 * t.cos(), 5.0 - 2.0 * t.sin());
        let s = Stretched {
            c,
            along: Vec2::new(t.cos(), t.sin()),
            factor: 2.0,
            winding: ArcSweep::Ccw,
            p: p(c.x - t.sin(), c.y + t.cos()),
        };
        let got = Open
            .at(p(2.0, 0.0))
            .line_to(p(2.0, 5.0), tol())
            .unwrap()
            .turn(turn * eps, tol())
            .and_then(|t| t.ellipse_to(s, tol()))
            .and_then(|t| t.line_to(Start, tol()));
        println!(
            "turn {turn} off {off}: {}",
            match got {
                Ok(l) => format!(
                    "drawn; read back by the lift: {}",
                    brief(&lift_checked(&l.loop_.into_loop(), tol()))
                ),
                Err(e) => format!("{e}"),
            }
        );
    }
}

/// How far off an accepted end stands, by the ellipse's slenderness and size; and what the leg then draws there.
#[test]
fn d5_accepted_ends_by_slenderness() {
    let eps = tol().eps();
    for ratio in [1e1, 1e2, 1e3, 1e4, 1e5] {
        for a in [1.0, 0.1, 0.01] {
            let o = O {
                c: (0.0, 0.0),
                th: 0.0,
                a,
                b: a / ratio,
            };
            if o.b < 20.0 * eps {
                continue;
            }
            let (mut worst, mut at) = (0.0f64, String::new());
            for i in 0..60 {
                let t = 1e-9 * (1.5e9f64).powf(f64::from(i) / 59.0);
                let (q, d) = (o.at(t), o.d(t));
                let m = d.0.hypot(d.1);
                for (nx, ny) in [(d.1 / m, -d.0 / m), (0.0, 1.0), (1.0, 0.0), (0.7, 0.7)] {
                    for k in [1.05, 2.0, 5.0, 12.0, 30.0, 100.0, 300.0] {
                        let e = p(q.x + nx * k * eps, q.y + ny * k * eps);
                        if e.distance(p(-a, 0.0)) < a {
                            continue;
                        }
                        if let Ok(tip) = Open
                            .at(p(-a, 0.0))
                            .ellipse_to(o.spec(ArcSweep::Ccw, e), tol())
                        {
                            let dd = dist(&o, e) / eps;
                            if dd > worst {
                                worst = dd;
                                at = match tip
                                    .line_to(p(-3.0, -7.0), tol())
                                    .and_then(|t| t.line_to(Start, tol()))
                                {
                                    Ok(l) => format!(
                                        "end ({}, {}); the stored arc lands {:e} m from it",
                                        e.x,
                                        e.y,
                                        ell(&l.loop_, 0).landing(p(-a, 0.0)).distance(e)
                                    ),
                                    Err(x) => {
                                        format!("end ({}, {}); closing: {:?}", e.x, e.y, x.kind())
                                    }
                                };
                            }
                        }
                    }
                }
            }
            println!(
                "eps {eps:e} {ratio}:1 a {a} (rho {:e}): worst accepted {worst:.3} eps, {at}",
                o.b * o.b / a
            );
        }
    }
}
/// The reversed lift of the same legs as ellipses and, at factor 1, as circles.
#[test]
fn d5_reversed_far_lift() {
    for far in [10.0, 100.0, 1e3] {
        for lo in [0.01, 0.1, 0.5, 0.0] {
            let mut r = R(9);
            let (mut bad, mut n, mut worst) = (0, 0, 0.0f64);
            for _ in 0..1000 {
                let (mut o, t0, s) = draw_one(&mut r, far);
                let f = if lo == 0.0 { 1.0 } else { lo };
                o.a = o.b * f;
                let (a, b) = (o.at(t0), o.at(t0 + s));
                let got = if lo == 0.0 {
                    Open.at(a).arc_to(
                        Center {
                            c: p(o.c.0, o.c.1),
                            winding: way(s),
                            p: b,
                        },
                        tol(),
                    )
                } else {
                    Open.at(a).ellipse_to(o.spec(way(s), b), tol())
                }
                .and_then(|t| t.line_to(Start, tol()));
                let Ok(lp) = got else { continue };
                n += 1;
                match lift_checked(&reversed(&lp.loop_), tol()) {
                    LiftOutcome::Mismatch { .. } => bad += 1,
                    LiftOutcome::Lifted { worst_abs, .. } => worst = worst.max(worst_abs),
                    _ => {}
                }
            }
            println!(
                "far {far:e} factor {lo} (0 = a circle): {bad} mismatch of {n}; worst accepted {worst:e}"
            );
        }
    }
}
