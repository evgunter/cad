//! Review probes of PR 11061: `rv11061 <scenario> [args]`.
#![allow(
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{ChartLine, Pcurve, PcurveCache, PcurveCertifyError};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session;
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, Tol, UnitVec3, Vec3,
};
use profile::{ProfileLoop, SketchPlane, test_support::bulge_loop};
use std::sync::Arc;

const BUDGET: SymBudget = SymBudget {
    max_terms: 4096,
    max_degree: 128,
};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// Bilinear patch: column `u = 0` is `(0,0,0)–(0,0,1)`, column `u = 1` is
/// `(1,0,0)–(1,0,w)`: `sup |S_v| = max(1, w)`, and 1 on the first column.
fn patch<T: Decide>(w: T) -> Surface<T> {
    let k = || {
        Knots::from(KnotVector::unit_segment(core::num::NonZeroUsize::MIN)).fixture_at(T::from_f64)
    };
    let (z, o) = (T::zero(), T::one());
    let c = vec![
        Point3::new(z, z, z),
        Point3::new(z, z, o),
        Point3::new(o, z, z),
        Point3::new(o, z, w),
    ];
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(k(), k(), c, vec![o; 4]).unwrap(),
    ))
}

fn show<T: Real>(r: &Result<PcurveCache<T>, PcurveCertifyError>) -> String {
    match r {
        Ok(_) => "CERTIFIED".into(),
        Err(PcurveCertifyError::Escalated { check, cause, .. }) => {
            format!(
                "undecided at {check:?} {:?} final={}",
                cause.predicate, cause.terminal_sliver
            )
        }
        Err(e) => format!("DEFINITE {e:?}").chars().take(150).collect(),
    }
}

/// The first column's image, run `over` past the chart's end.
fn overrun<T: Decide>(w: T, over: f64) -> String {
    let line = Curve3::line(
        Point3::new(T::zero(), T::zero(), T::zero()),
        UnitVec3::squared(Vec3::new(T::zero(), T::zero(), T::one())),
    );
    show(&PcurveCache::certify(
        Pcurve::IsoLine {
            line: ChartLine::column(T::zero()),
            at0: T::zero(),
            rate: T::one(),
        },
        T::zero(),
        T::one() + T::from_f64(over),
        &line,
        &patch(w),
        band(),
    ))
}

/// The same column's image held `off` outside the chart's side.
fn aside<T: Decide>(w: T, off: f64) -> String {
    let k = || {
        Knots::from(KnotVector::unit_segment(core::num::NonZeroUsize::MIN)).fixture_at(T::from_f64)
    };
    let (z, o) = (T::zero(), T::one());
    // `u = 0` fixed; the bottom row length 1, the top row length `w`.
    let c = vec![
        Point3::new(z, z, z),
        Point3::new(z, z, o),
        Point3::new(o, z, z),
        Point3::new(w, z, o),
    ];
    let s = Surface::Nurbs(Arc::new(
        NurbsSurface::new(k(), k(), c, vec![o; 4]).unwrap(),
    ));
    let line = Curve3::line(Point3::new(z, z, z), UnitVec3::squared(Vec3::new(z, z, o)));
    show(&PcurveCache::certify(
        Pcurve::IsoLine {
            line: ChartLine::column(T::from_f64(-off)),
            at0: z,
            rate: o,
        },
        z,
        o,
        &line,
        &s,
        band(),
    ))
}

fn boxes() {
    let eps = band().zero();
    for (what, f, g, h) in [
        (
            "overrun by eps/2",
            overrun::<f64> as fn(f64, f64) -> String,
            overrun::<Interval> as fn(Interval, f64) -> String,
            overrun::<Sym<Interval>> as fn(Sym<Interval>, f64) -> String,
        ),
        (
            "aside by eps/2",
            aside::<f64>,
            aside::<Interval>,
            aside::<Sym<Interval>>,
        ),
    ] {
        for (lo, hi) in [
            (1.0, 1.0),
            (1.0, 1.5),
            (1.0, 8.0),
            (1.0, 100.0),
            (50.0, 100.0),
        ] {
            println!("== {what}, w in [{lo}, {hi}]");
            println!("  member lo : {}", f(lo, 0.5 * eps));
            println!("  member hi : {}", f(hi, 0.5 * eps));
            println!(
                "  Interval  : {}",
                g(Interval::from_bounds(lo, hi), 0.5 * eps)
            );
            let (s, _) = with_session(BUDGET, || {
                let w: Sym<Interval> =
                    Sym::param_over(ParamSymbol::new(7), Interval::from_bounds(lo, hi), lo, hi);
                h(w, 0.5 * eps)
            });
            println!("  Sym<Intvl>: {s}");
        }
    }
}

/// A slack that is zero by identity but whose number is not a zero, beside
/// a rate that is no finite number.
fn poison() {
    use geom_core::{Held, Margin, SupSpeed, k_stats::decide, test_support::StandIn};
    let read = |what: &str, x: f64, a: f64, b: f64, rate: f64| {
        let (out, _) = with_session(BUDGET, || {
            type S = Sym<f64>;
            let x = S::param(ParamSymbol::new(9), x);
            let (a, b) = (S::from_f64(a), S::from_f64(b));
            let zero = (x + a) + b - ((b + a) + x);
            let slack = zero.abs();
            let h = Held::read(S::zero()) + Held::read(slack) * Held::bound(rate);
            let env = decide(StandIn::Reading, Margin::held(h).upper_bound(), band())
                .map(|s| format!("{s:?}"));
            let gap = decide(
                StandIn::Reading,
                Margin::metered_sup_at(zero, SupSpeed::new(rate)),
                band(),
            )
            .map(|s| format!("{s:?}"));
            let old = decide(
                StandIn::Reading,
                Margin::metered_sup(zero, SupSpeed::new(S::from_f64(rate))),
                band(),
            )
            .map(|s| format!("{s:?}"));
            format!(
                "number {:e}: envelope {:?} gap {:?} old-gap {:?}",
                geom_core::Bounds::ends(zero).unwrap().hi(),
                env.map_err(|_| "undecided"),
                gap.map_err(|_| "undecided"),
                old.map_err(|_| "undecided")
            )
        });
        println!("{what}: rate {rate}: {out}");
    };
    for rate in [2.0, 0.0, 5e-324, f64::MAX, f64::INFINITY, f64::NAN] {
        read("literal-like", 1.0, 1.0, 1.0, rate);
        read("rounded zero", 0.1, 0.2, 0.3, rate);
    }
}

/// The moving channel barely moves where the image runs: the first column is
/// `len` metres, the second one metre, so the sup says that it moves.
fn still() {
    for len in [0.0, 1e-15, 1e-12, 0.5e-9, 2e-9, 1e-8, 1e-6] {
        for back in [false, true] {
            let k = || KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
            let p = Point3::new;
            let net = |c: Vec<_>| NurbsSurface::new(k(), k(), c, vec![1.0; 4]).unwrap();
            let s = net(vec![
                p(0.0, 0.0, 0.0),
                p(0.0, 0.0, len),
                p(1.0, 0.0, 0.0),
                p(1.0, 0.0, 1.0),
            ]);
            let mut c = vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, len)];
            if back {
                c.reverse();
            }
            let carrier = geom::NurbsCurve3::new(k(), c, vec![1.0; 2]).unwrap();
            for wrong in [false, true] {
                let (at0, rate) = if back == wrong {
                    (0.0, 1.0)
                } else {
                    (1.0, -1.0)
                };
                let got = PcurveCache::certify(
                    Pcurve::IsoLine {
                        line: ChartLine::column(0.0),
                        at0,
                        rate,
                    },
                    0.0,
                    1.0,
                    &Curve3::Nurbs(Arc::new(carrier.clone())),
                    &Surface::Nurbs(Arc::new(s.clone())),
                    band(),
                );
                println!(
                    "len {len:e} back {back} wrong sense {wrong}: {}",
                    show(&got)
                );
            }
        }
    }
}

fn section<T: Decide>(b: T, turn: T, scale: T) -> Vec<ProfileLoop<T>> {
    let (s, c) = (turn.sin(), turn.cos());
    let p = |x: f64, y: f64| {
        let (x, y) = (T::from_f64(x) * scale, T::from_f64(y) * scale);
        Point2::new(x * c - y * s, x * s + y * c)
    };
    vec![bulge_loop(vec![
        (p(-1.0, -1.0), T::zero()),
        (p(1.0, -1.0), b),
        (p(1.0, 1.0), T::zero()),
        (p(-1.0, 1.0), T::zero()),
    ])]
}

fn loft<T: Decide + topo::AtRestPolicy>(b0: T, b1: T, turn: Option<T>, h: T, scale: T) -> String {
    let z = T::zero();
    let places = [SketchPlane::xy(), SketchPlane::xy_at(Point3::new(z, z, h))];
    let upper = match turn {
        Some(t) => section(b1, t, scale),
        None => vec![bulge_loop({
            let p = |x: f64, y: f64| Point2::new(T::from_f64(x) * scale, T::from_f64(y) * scale);
            vec![
                (p(-1.0, -1.0), z),
                (p(1.0, -1.0), b1),
                (p(1.0, 1.0), z),
                (p(-1.0, 1.0), z),
            ]
        })],
    };
    let lower = vec![bulge_loop({
        let p = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
        vec![
            (p(-1.0, -1.0), z),
            (p(1.0, -1.0), b0),
            (p(1.0, 1.0), z),
            (p(-1.0, 1.0), z),
        ]
    })];
    match sweep::loft_body::<T>(
        &[lower, upper],
        &places,
        &sweep::LoftMatch::InOrder,
        1,
        Tol::witness(),
    ) {
        Ok(l) => format!("built, {} faces", l.body.faces().count()),
        Err(e) => format!("REFUSED {e}"),
    }
}

fn solids() {
    use sweep::test_support::{brick, extruded, finished, revolved_about_y};
    let tol = Tol::witness();
    let op = |what: &str, a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>| {
        for (n, r) in [
            ("union", topo::union(a, b, tol)),
            ("subtract", topo::subtract(a, b, tol)),
        ] {
            println!(
                "{what} {n}: {}",
                match r {
                    Ok(_) => "ok".to_string(),
                    Err(e) => format!("{e}").chars().take(120).collect(),
                }
            );
        }
    };
    let _ = brick::<f64>;
    let sec = |b: f64, t: f64| section::<f64>(b, t, 1.0);
    let mut bodies = Vec::new();
    for (b0, b1, t) in [(0.0, 0.0, 0.3)] {
        let places = [
            SketchPlane::xy(),
            SketchPlane::xy_at(Point3::new(0.0, 0.0, 1.0)),
        ];
        match sweep::loft_body::<f64>(
            &[sec(b0, 0.0), sec(b1, t)],
            &places,
            &sweep::LoftMatch::InOrder,
            1,
            tol,
        ) {
            Ok(l) => bodies.push((
                format!("loft {b0} {b1} {t}"),
                finished("loft", l.body.into_body(), tol),
            )),
            Err(e) => println!("loft {b0} {b1} {t}: {e}"),
        }
    }
    for b in [0.0, 0.3, 1.0] {
        let e = extruded::<f64>(SketchPlane::xy(), sec(b, 0.1), 2.0, tol);
        bodies.push((format!("extrude {b}"), finished("extrude", e, tol)));
    }
    let r = revolved_about_y(
        vec![
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(2.0, 0.0), 0.4),
            (Point2::new(2.0, 1.0), 0.0),
            (Point2::new(1.0, 1.0), 0.0),
        ],
        sweep::Revolution::Full,
        tol,
    );
    bodies.push(("revolve".into(), finished("revolve", r, tol)));
    let c = extruded::<f64>(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.25)),
        vec![bulge_loop(
            [(-0.5, -1.6), (1.7, -1.6), (1.7, 0.35), (-0.5, 0.35)]
                .map(|(x, y)| (Point2::new(x, y), 0.0))
                .to_vec(),
        )],
        0.5,
        tol,
    );
    let cutter = finished("cutter", c, tol);
    for (n, b) in &bodies {
        op(n, b, &cutter);
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize| a.get(i).map_or(0.0, |x| x.parse::<f64>().unwrap());
    let t0 = std::time::Instant::now();
    match a[1].as_str() {
        "boxes" => boxes(),
        "poison" => poison(),
        "still" => still(),
        "work" => {
            geom_core::sym::profile::start_profile();
            let (out, _) = with_session(BUDGET, || {
                type S = Sym<f64>;
                loft::<S>(
                    S::param(ParamSymbol::new(0xb22), 3.0),
                    S::from_f64(2.9),
                    None,
                    S::from_f64(1.0),
                    S::from_f64(1.0),
                )
            });
            println!(
                "{out}: {} operations on rationals",
                geom_core::sym::profile::take_profile().rat_ops
            );
        }
        "solids" => solids(),
        // lane b0 b1 turn half which
        "loft" => {
            let (b0, b1, turn, half) = (n(3), n(4), n(5), n(6));
            let which = a.get(7).map_or("", String::as_str);
            let out = match a[2].as_str() {
                "f64" => loft::<f64>(b0, b1, (turn != 0.0).then_some(turn), 1.0, 1.0),
                "symf" => {
                    with_session(BUDGET, || {
                        type S = Sym<f64>;
                        loft::<S>(
                            S::param(ParamSymbol::new(1), b0),
                            S::from_f64(b1),
                            (turn != 0.0).then(|| S::param(ParamSymbol::new(2), turn)),
                            S::from_f64(1.0),
                            S::from_f64(1.0),
                        )
                    })
                    .0
                }
                "symi" => {
                    with_session(BUDGET, || {
                        type S = Sym<Interval>;
                        let p = |c: f64| {
                            S::param_over(
                                ParamSymbol::new(3),
                                Interval::from_bounds(c - half, c + half),
                                c - half,
                                c + half,
                            )
                        };
                        let on = |w: &str, c: f64| if which == w { p(c) } else { S::from_f64(c) };
                        loft::<S>(
                            S::from_f64(b0),
                            S::from_f64(b1),
                            (turn != 0.0).then(|| on("turn", turn)),
                            on("height", 1.0),
                            on("scale", 1.25),
                        )
                    })
                    .0
                }
                other => panic!("{other}"),
            };
            println!(
                "{} : {out} : {:.2}s",
                a[2..].join(" "),
                t0.elapsed().as_secs_f64()
            );
        }
        other => panic!("{other}"),
    }
}
