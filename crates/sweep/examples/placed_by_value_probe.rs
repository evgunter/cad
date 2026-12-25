//! Where points lie on faces of every kind, and what Booleans whose pairs
//! place a witness answer, at each scalar: outcome and decision log, printed
//! one line a case, for two trees to be compared.
//!
//! `cargo run -p sweep --features probe --example placed_by_value_probe -- <scalar> <place|bool> [pair]`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use geom_core::{
    Affine3, Band, Bounds, Decide, Dual64, DualInterval, Interval, Point2, Point3, Probe, Real,
    Sym, SymBudget, Tol, Vec3,
};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::{Revolution, test_support as ts};
use topo::Body;
use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};

trait Lane: Decide + Bounds + topo::AtRestPolicy + geom_brep::ScalarLanes {
    /// `x`, moving at `d` where the scalar has a tangent.
    fn moving(x: f64, d: f64) -> Self;
    /// `x`, a parameter over `x ± half` where the scalar holds a box.
    fn boxed(x: f64, _half: f64) -> Self {
        Self::moving(x, 1.0)
    }
}
macro_rules! still { ($($t:ty),*) => {$(impl Lane for $t {
    fn moving(x: f64, _: f64) -> Self { <$t>::from_f64(x) }
})*}; }
still!(f64, Probe, Sym<f64>);
impl Lane for Interval {
    fn moving(x: f64, _: f64) -> Self {
        Interval::from_f64(x)
    }
    fn boxed(x: f64, half: f64) -> Self {
        Interval::from_bounds(x - half, x + half)
    }
}
impl Lane for Sym<Interval> {
    fn moving(x: f64, _: f64) -> Self {
        Self::from_f64(x)
    }
    fn boxed(x: f64, half: f64) -> Self {
        let (lo, hi) = (x - half, x + half);
        Sym::param_over(
            geom_core::ParamSymbol::new(0x6d65),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        )
    }
}
impl Lane for Dual64 {
    fn moving(x: f64, d: f64) -> Self {
        Dual64::new(x, d)
    }
}
impl Lane for DualInterval {
    fn moving(x: f64, d: f64) -> Self {
        DualInterval::new(Interval::from_f64(x), Interval::from_f64(d))
    }
}

fn tol() -> Tol {
    Tol::witness()
}
fn verts<T: Lane>(v: &[(f64, f64, f64)]) -> Vec<(Point2<T>, T)> {
    // Every length grows at its own rate about the origin.
    v.iter()
        .map(|&(x, y, b)| {
            (
                Point2::new(T::moving(x, x), T::moving(y, y)),
                T::from_f64(b),
            )
        })
        .collect()
}
fn turned<T: Lane>(b: &Body<T>, axis: [f64; 3], by: f64, to: [f64; 3]) -> Body<T> {
    let v = Vec3::new(axis[0], axis[1], axis[2]).map(T::from_f64);
    let turn = Affine3::rotation_about_axis(Point3::origin(), v, T::from_f64(by));
    let b = topo::transform_rigid(b, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    let shift = Affine3::translation(Vec3::new(to[0], to[1], to[2]).map(|x| T::moving(x, 1.0)));
    topo::transform_rigid(&b, &geom_core::test_support::rigid(&shift, tol())).unwrap()
}
fn rev<T: Lane>(v: &[(f64, f64, f64)], part: Option<f64>) -> Body<T> {
    ts::revolved_about_y_at(
        verts::<T>(v),
        part.map_or(Revolution::Full, |a| Revolution::Partial(T::from_f64(a))),
        tol(),
    )
}
fn rod<T: Lane>(r: f64, h: f64) -> Body<T> {
    ts::prism_at(
        verts(&[(-r, 0.0, 1.0), (r, 0.0, 1.0)]),
        T::moving(-h, -h),
        T::moving(2.0 * h, 2.0 * h),
        tol(),
    )
}
fn wedge<T: Lane>() -> Body<T> {
    let third = core::f64::consts::FRAC_PI_3;
    let at = |a: f64| (a.cos(), a.sin());
    let (p, q) = (at(0.3 + third), at(0.3 + 5.0 * third));
    ts::prism_at(
        verts(&[(0.0, 0.0, 0.0), (p.0, p.1, third.tan()), (q.0, q.1, 0.0)]),
        T::from_f64(-1.0),
        T::from_f64(2.0),
        tol(),
    )
}
fn loft<T: Lane>() -> Body<T> {
    let section = |out: f64, s: f64| {
        vec![bulge_loop(verts::<T>(&[
            (0.0, 0.0, 0.0),
            (s, -out, 0.0),
            (2.0 * s, 0.0, 0.0),
            (s, 1.0, 0.0),
        ]))]
    };
    let places = [0.0, 1.0, 2.0]
        .map(|z| SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(z))));
    ts::loft_body_construction::<T>(
        &[section(0.1, 1.0), section(0.25, 1.1), section(0.2, 0.9)],
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .unwrap()
    .body
}

type Make<T> = (&'static str, fn() -> Body<T>);
fn bodies<T: Lane>() -> Vec<Make<T>> {
    vec![
        ("box", || {
            ts::prism(
                verts(&[(0., 0., 0.), (2., 0., 0.), (2., 1., 0.), (0., 1., 0.)]),
                T::moving(1.0, 1.0),
                tol(),
            )
        }),
        ("rod turned", || {
            turned(&rod(1.0, 1.0), [1.0, 2.0, 3.0], 0.7, [0.1, 0.2, 0.3])
        }),
        ("wedge", wedge),
        ("frustum", || {
            rev(
                &[(0., 0., 0.), (2., 0., 0.), (1., 1.5, 0.), (0., 1.5, 0.)],
                None,
            )
        }),
        ("cone apex part", || {
            rev(&[(0., 0., 0.), (1., 0., 0.), (0., 1.5, 0.)], Some(2.0))
        }),
        ("ball", || {
            ts::ball_poled_z_at(
                T::moving(1.0, 1.0),
                Vec3::new(0.2, 0.0, 0.1).map(T::from_f64),
                tol(),
            )
        }),
        ("ball part", || {
            rev(&[(0., -1., 1.0), (0., 1., 0.)], Some(2.5))
        }),
        ("torus", || rev(&[(1.5, 0., 1.0), (2.5, 0., 1.0)], None)),
        ("torus part", || {
            rev(&[(1.5, 0., 1.0), (2.5, 0., 1.0)], Some(4.0))
        }),
        ("apple", || rev(&[(0., -2., 1.6), (0., 2., 0.)], None)),
        ("lemon", || rev(&[(0., -3., 0.5), (0., 3., 0.)], None)),
        ("lemon part", || {
            rev(&[(0., -3., 0.5), (0., 3., 0.)], Some(2.0))
        }),
        ("loft", loft),
    ]
}

fn catch<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| {
        let m = e.downcast_ref::<String>().cloned();
        m.or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_default()
            .replace('\n', " ")
    })
}
fn logged<R>(f: impl FnOnce() -> R) -> (R, String) {
    let bracket = geom_core::k_stats::Bracket::open();
    let r = f();
    let log = bracket.finish();
    let v: Vec<String> = log
        .verdicts
        .iter()
        .map(|v| format!("{}{:?}{:?}", v.predicate, v.sign, v.role))
        .collect();
    let e: Vec<String> = log
        .escalations
        .iter()
        .map(|e| format!("{:?}", e.source.predicate))
        .collect();
    (
        r,
        format!("{}|{}|marks {}", v.join(","), e.join(","), log.marks.len()),
    )
}

/// The points asked, off the `f64` build: vertices, points of edges, points
/// of each chart, and each of them moved off by parts of the band.
fn points(body: &Body<f64>, band: Band) -> Vec<Point3<f64>> {
    let mut at: Vec<Point3<f64>> = Vec::new();
    for (k, _) in body.edges() {
        if let Some(c) = body.edge(k).and_then(|e| e.certified()) {
            let (a, b) = c.params();
            for s in [0.0, 0.31, 0.5, 1.0] {
                at.push(c.carrier().eval(a + (b - a) * s));
            }
        }
    }
    for (_, f) in body.faces() {
        let Ok(s) = body.get_surface(f.surface) else {
            continue;
        };
        let spline = s.spline_chart().is_some();
        for i in 0..5 {
            for j in 0..4 {
                let (u, v) = (f64::from(i) + 0.37, f64::from(j) * 0.7 - 0.9);
                let (u, v) = if spline {
                    ((u / 5.0), (f64::from(j) + 0.4) / 4.0)
                } else {
                    (u, v)
                };
                at.push(s.eval(u, v));
            }
        }
    }
    let dir = Vec3::new(0.36, -0.48, 0.8);
    let far = [
        0.0,
        0.4 * band.zero(),
        3.0 * band.zero(),
        40.0 * band.zero(),
        1e-2,
    ];
    at.into_iter()
        .flat_map(|p| far.map(|d| p + dir * d))
        .collect()
}

fn place<T: Lane>() {
    let band = Band::linear(tol()).unwrap();
    for ((name, make), (_, plain)) in bodies::<T>().into_iter().zip(bodies::<f64>()) {
        let body = match catch(make) {
            Ok(b) => b,
            Err(e) => {
                println!(
                    "{name}: not built: {}",
                    e.chars().take(200).collect::<String>()
                );
                continue;
            }
        };
        let at = points(&plain(), band);
        for (n, (face, f)) in body.faces().enumerate() {
            let plane = match body.get_surface(f.surface) {
                Ok(geom::Surface::Plane { frame }) => Some(frame.axis()),
                _ => None,
            };
            for (i, p) in at.iter().enumerate() {
                // The plain door asks no carrier of a plane; a point far off
                // it is still a question both trees answer.
                let q = Point3::new(
                    T::moving(p.x, 0.7),
                    T::moving(p.y, -1.3),
                    T::moving(p.z, 0.2),
                );
                let (r, log) = logged(|| {
                    catch(|| match plane {
                        Some(normal) => topo::contfp(&body, face, normal, q, band).map(Some),
                        None => topo::curved_face_containment(&body, face, q, band),
                    })
                });
                println!(
                    "{name} f{n} p{i}: {} # {log}",
                    format!("{r:?}").replace('\n', " ")
                );
            }
        }
    }
}

/// The thin rod through the wedge's gap, slid by `slide` across it.
fn gap_rod<T: Lane>(r: T, slide: T) -> Body<T> {
    let b = ts::prism_at(
        vec![
            (Point2::new(T::zero() - r, T::zero()), T::one()),
            (Point2::new(r, T::zero()), T::one()),
        ],
        T::from_f64(-1.2),
        T::from_f64(2.4),
        tol(),
    );
    let b = turned(&b, [1., 0., 0.], 1.5707963267948966, [0.; 3]);
    let shift = Affine3::translation(Vec3::new(T::from_f64(0.9) + slide, T::zero(), T::zero()));
    let b = topo::transform_rigid(&b, &geom_core::test_support::rigid(&shift, tol())).unwrap();
    turned(&b, [0., 0., 1.], 0.3, [0.; 3])
}

type Pair<T> = (&'static str, fn() -> Body<T>, fn() -> Body<T>);
fn pairs<T: Lane>() -> Vec<Pair<T>> {
    vec![
        (
            "rods crossing",
            || rod(1.0, 2.0),
            || {
                turned(
                    &rod(0.6, 2.0),
                    [1., 0., 0.],
                    1.5707963267948966,
                    [0.05, 0., 0.],
                )
            },
        ),
        ("wedge and rod in its gap", wedge, || {
            let r = turned(
                &rod::<T>(0.3, 1.2),
                [1., 0., 0.],
                1.5707963267948966,
                [0.9, 0., 0.],
            );
            turned(&r, [0., 0., 1.], 0.3, [0.; 3])
        }),
        ("wedge and ball in its gap", wedge, || {
            ts::ball_poled_z_at(
                T::moving(0.3, 0.1),
                Vec3::new(0.9 * 0.3f64.cos(), 0.9 * 0.3f64.sin(), 0.1).map(T::from_f64),
                tol(),
            )
        }),
        ("wedge and cone in its gap", wedge, || {
            let c = rev::<T>(
                &[
                    (0., -1.2, 0.),
                    (0.35, -1.2, 0.),
                    (0.2, 1.2, 0.),
                    (0., 1.2, 0.),
                ],
                None,
            );
            let c = turned(&c, [0., 0., 1.], 0.0, [0.95, 0., 0.]);
            turned(&c, [0., 0., 1.], 0.3, [0.; 3])
        }),
        (
            "rod and ball off axis",
            || rod(1.0, 2.0),
            || {
                ts::ball_poled_z_at(
                    T::from_f64(0.5),
                    Vec3::new(0.9, 0.0, 0.1).map(T::from_f64),
                    tol(),
                )
            },
        ),
        (
            "ball resting on a box",
            || {
                ts::prism(
                    verts(&[(-2., -2., 0.), (2., -2., 0.), (2., 2., 0.), (-2., 2., 0.)]),
                    T::from_f64(1.0),
                    tol(),
                )
            },
            || {
                ts::ball_poled_z_at(
                    T::from_f64(0.5),
                    Vec3::new(0.1, 0.2, 1.5).map(T::from_f64),
                    tol(),
                )
            },
        ),
        (
            "ball beside a box, its plane touched",
            || {
                ts::prism(
                    verts(&[(-2., -2., 0.), (2., -2., 0.), (2., 2., 0.), (-2., 2., 0.)]),
                    T::from_f64(1.0),
                    tol(),
                )
            },
            || {
                ts::ball_poled_z_at(
                    T::from_f64(0.5),
                    Vec3::new(2.3, 0.2, 1.5).map(T::from_f64),
                    tol(),
                )
            },
        ),
        (
            "rods beside, walls touching",
            || rod(1.0, 0.5),
            || {
                turned(
                    &rod(0.5, 1.0),
                    [1., 0., 0.],
                    1.5707963267948966,
                    [1.5, 0., 0.0],
                )
            },
        ),
        (
            "torus and box cut",
            || rev(&[(1.5, 0., 1.0), (2.5, 0., 1.0)], None),
            || {
                turned(
                    &ts::prism(
                        verts(&[(-4., -4., 0.), (4., -4., 0.), (4., 4., 0.), (-4., 4., 0.)]),
                        T::from_f64(3.0),
                        tol(),
                    ),
                    [0., 1., 0.],
                    0.4,
                    [0.1, 0.0, 0.2],
                )
            },
        ),
        ("wedge and rod, its radius boxed 1e-6", wedge, || {
            gap_rod(T::boxed(0.3, 1e-6), T::zero())
        }),
        ("wedge and rod, its radius boxed 1e-3", wedge, || {
            gap_rod(T::boxed(0.3, 1e-3), T::zero())
        }),
        ("wedge and rod, its place boxed 1e-4", wedge, || {
            gap_rod(T::from_f64(0.3), T::boxed(0.0, 1e-4))
        }),
        ("wedge and rod, its radius boxed 1e-2", wedge, || {
            gap_rod(T::boxed(0.3, 1e-2), T::zero())
        }),
        ("loft and box cut", loft, || {
            ts::prism_at(
                verts(&[(-1., 0.3, 0.), (4., 0.3, 0.), (4., 3., 0.), (-1., 3., 0.)]),
                T::from_f64(0.7),
                T::from_f64(3.0),
                tol(),
            )
        }),
    ]
}

fn bools<T: Lane>() {
    let only: Option<usize> = std::env::args().nth(3).and_then(|n| n.parse().ok());
    for (_, (name, a, b)) in pairs::<T>()
        .into_iter()
        .enumerate()
        .filter(|(i, _)| only.is_none_or(|n| n == *i))
    {
        let built = catch(|| (ts::at_rest(&a(), tol()), ts::at_rest(&b(), tol())));
        let (a, b) = match built {
            Ok(x) => x,
            Err(e) => {
                println!(
                    "{name}: not built: {}",
                    e.chars().take(200).collect::<String>()
                );
                continue;
            }
        };
        for op in [BooleanOp::Subtract, BooleanOp::Intersect] {
            let (r, log) = logged(|| {
                catch(|| {
                    boolean_op_with(op, &a, &b, SweepStrategy::Realized, tol())
                        .map(|r| {
                            use topo::FinishedBody as _;
                            r.body().map(|b| {
                                let b = b.body.clone().into_body();
                                (b.faces().count(), b.edges().count(), b.vertices().count())
                            })
                        })
                        .map_err(|e| format!("{e:?}"))
                })
            });
            println!(
                "{name} {op:?}: {} # {log}",
                format!("{r:?}").replace('\n', " ")
            );
        }
    }
}

fn run<T: Lane>(what: &str) {
    if what == "place" {
        place::<T>()
    } else {
        bools::<T>()
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let what = args[1].as_str();
    match args[0].as_str() {
        "f64" => run::<f64>(what),
        "interval" => run::<Interval>(what),
        "probe" => run::<Probe>(what),
        "sym" => {
            geom_core::sym::with_session(budget, || run::<Sym<f64>>(what));
        }
        "symi" => {
            geom_core::sym::with_session(budget, || run::<Sym<Interval>>(what));
        }
        "dual" => run::<Dual64>(what),
        "duali" => run::<DualInterval>(what),
        other => panic!("{other}"),
    }
}
