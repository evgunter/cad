use super::*;
use crate::solid_contain::FaceReach;
use crate::test_support_fixtures::*;
use geom_core::{
    Interval, ParamSymbol, RigidMotion, Sym, SymBudget, SymRetry, SymRules, Tol,
};
use std::time::Instant;

fn set(m: u8) {
    MODE.with(|c| c.set(m));
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn turn<T: Decide>(axis: (f64, f64, f64), angle: T) -> RigidMotion<T> {
    let axis = Vec3::new(axis.0, axis.1, axis.2).map(T::from_f64);
    RigidMotion::rotation(UnitVec3::new(axis, PAIR_AXIS, band()).unwrap(), angle).unwrap()
}
fn by<T: crate::props::AtRestPolicy>(b: &Body<T>, m: &RigidMotion<T>) -> Body<T> {
    crate::transform::transform_rigid(b, m).unwrap()
}

fn pair<T: crate::props::AtRestPolicy>(v: u32, t: T) -> (Body<T>, Body<T>) {
    let tol = Tol::witness();
    let eps = band().zero();
    let c = T::from_f64;
    let ax = (1.0, 2.0, 3.0);
    let bx = (3.0, -1.0, 2.0);
    let cube = || geometric_cube::<T>(tol).body;
    let rotz = |t: T, k: T| {
        mapped_cube::<T>(
            move |x, y, z| {
                let (x, y, z) = (T::from_f64(x), T::from_f64(y), T::from_f64(z));
                let (s, co) = t.sin_cos();
                Point3::new((x * co - y * s) * k, (x * s + y * co) * k, z * k)
            },
            tol,
        )
    };
    let hex = |s: T| {
        mapped_cube::<T>(
            move |x, y, z| {
                // a sheared block whose opposite walls are parallel and whose
                // slope is driven
                Point3::new(T::from_f64(x) + s * T::from_f64(y), T::from_f64(y) * s, T::from_f64(z))
            },
            tol,
        )
    };
    match v {
        // one turned cube, twice
        0 => (by(&cube(), &turn(ax, t)), by(&cube(), &turn(ax, t))),
        // the PR's
        1 => (
            by(&cube(), &turn(ax, t)),
            by(&by(&cube(), &turn(ax, c(0.3))), &turn(ax, t - c(0.3))),
        ),
        // built turned, against turned after
        2 => (rotz(t, c(1.0)), by(&cube(), &turn((0.0, 0.0, 1.0), t))),
        // built turned at another size
        3 => (rotz(t, c(1.0)), rotz(t, c(1.7))),
        // sheared by the variable, two copies one turned constant and back
        4 => (
            hex(t),
            by(&by(&hex(t), &turn(bx, c(0.4))), &turn(bx, c(-0.4))),
        ),
        // turned about two axes, one body in one step after the other
        5 => (
            by(&by(&cube(), &turn(ax, t)), &turn(bx, t)),
            by(
                &by(&by(&cube(), &turn(ax, t * c(0.5))), &turn(ax, t * c(0.5))),
                &turn(bx, t),
            ),
        ),
        // the PR's known limit
        6 => (
            by(&cube(), &turn(ax, t)),
            by(&by(&cube(), &turn(ax, t)), &turn(bx, c(eps * 1e-2))),
        ),
        // the size driven, no turn: a far apart copy
        7 => (rotz(c(0.3), t), rotz(c(0.3), t + c(1.0))),
        // a constant tilt under eps, the size driven alone
        8 => (rotz(c(0.3), t), rotz(c(0.3 + eps * 1e-2), t)),
        // between eps and K eps
        9 => (
            by(&cube(), &turn(ax, t)),
            by(&by(&cube(), &turn(ax, t)), &turn(bx, c(eps * 1.0))),
        ),
        // walls parallel but for their literals' rounding, the place driven
        10 => {
            let b = mapped_cube::<T>(
                move |x, y, z| {
                    let up = if y > 0.5 { (0.3, 1.2) } else { (0.0, 0.9) };
                    let h = if x > 0.5 { up.1 } else { up.0 };
                    Point3::new(T::from_f64(3.0 * x - 1.0), t + T::from_f64(h), T::from_f64(z))
                },
                tol,
            );
            (cube(), b)
        }
        _ => unreachable!(),
    }
}
fn count<T: crate::props::AtRestPolicy>(v: u32, t: impl Fn() -> T) -> String {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (a, b) = pair::<T>(v, t());
        [0u8, 1, 2].map(|m| {
            set(m);
            let n = OperandAxes::new().of(&a, &b, band()).len();
            set(0);
            n
        })
    }));
    r.map_or("panic".into(), |n| format!("{n:?}"))
}

#[test]
fn p_counts() {
    println!("variant: [this change, base, no merge]");
    for v in 0..=10 {
        let (lo, hi) = (0.7, 0.701);
        let f = count(v, || 0.7f64);
        let z = count(v, || Interval::from_bounds(0.7, 0.7));
        let w = count(v, || Interval::from_bounds(lo, hi));
        let budget = SymBudget { max_terms: 4096, max_degree: 128 };
        let sym = |rules, retry, lo: f64, hi: f64| {
            geom_core::sym::with_session_retry(budget, rules, retry, || {
                count(v, || {
                    Sym::param_over(
                        ParamSymbol::new(test_utils::symbol_id("turn")),
                        Interval::from_bounds(lo, hi),
                        lo,
                        hi,
                    )
                })
            })
            .0
        };
        let s = sym(SymRules::shipped(), SymRetry::kept_atom(), lo, hi);
        let n = sym(SymRules::shipped(), SymRetry::kept_atom(), 0.7, 0.7);
        let zero = geom_core::sym::with_session(SymBudget { max_terms: 0, max_degree: 0 }, || {
            count(v, || Sym::param_over(ParamSymbol::new(test_utils::symbol_id("turn")), Interval::from_bounds(lo, hi), lo, hi))
        }).0;
        println!("v{v} wide Sym with no budget {zero}");
        println!("v{v}: f64 {f} | pt {z} | wide Interval {w} | wide Sym {s} | pt Sym {n}");
    }
}

fn ngon(n: usize, r: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let a = core::f64::consts::TAU * (i as f64 + 0.137) / n as f64;
            (r * a.cos(), r * a.sin())
        })
        .collect()
}

fn cost<T: crate::props::AtRestPolicy + geom_core::Bounds>(label: &str, ns: &[usize]) {
    let tol = Tol::witness();
    for &n in ns {
        let t = Instant::now();
        let mut a = Body::<T>::new();
        let _ = prism_ops(&mut a, &ngon(n, 1.0), (0.0, 1.0), identity_map, FaceGeometry::Certified, tol);
        let b = seamed_drum::<T>(0.9, 0.5, tol);
        let built = t.elapsed();
        let mut line = format!("{label} n={n} built {built:.1?}:");
        for m in [2, 1, 0] {
            set(m);
            let t = Instant::now();
            let k = OperandAxes::new().of(&a, &b, band()).len();
            line += &format!(" mode{m} {k} axes {:.1?};", t.elapsed());
        }
        if n <= 400 {
            let faces: Vec<_> = a.faces().map(|(k, _)| k).collect();
            for m in [1, 0] {
                set(m);
                let t = Instant::now();
                let _ = FaceReach::of(&a, &faces, band());
                line += &format!(" reach-mode{m} {:.1?};", t.elapsed());
            }
        }
        set(0);
        println!("{line}");
    }
}
#[test]
fn p_cost_f64() {
    cost::<f64>("f64", &[100, 400, 1000, 3000]);
}
#[test]
fn p_cost_interval() {
    cost::<Interval>("Interval", &[100, 400, 1000]);
}
#[test]
fn p_cost_op() {
    let tol = Tol::witness();
    for n in [50usize, 150] {
        let a = prism::<f64>(&ngon(n, 1.0), 1.0, tol).body;
        let mut b = seamed_drum::<f64>(0.5, 2.0, tol);
        describe_as_intersections(&mut b, tol);
        let b = by(&b, &RigidMotion::translation(Vec3::new(0.0, 0.0, -0.5)).unwrap());
        let t = Instant::now();
        let a = crate::test_support::finished("a", a, tol);
        let b = crate::test_support::finished("b", b, tol);
        println!("finished n={n} {:.1?}", t.elapsed());
        for m in [1, 0, 1, 0] {
            set(m);
            let t = Instant::now();
            let r = crate::boolean::subtract(&a, &b, tol);
            println!("subtract n={n} mode{m}: ok={} {:.1?}", r.is_ok(), t.elapsed());
        }
        set(0);
    }
}

/// Two bricks nearly parallel, the gap swept: where the merged set parts
/// less than every normal does.
#[test]
fn p_flip_pairs() {
    let tol = Tol::witness();
    let b = band();
    let (eps, k, pad) = (b.zero(), b.escalate(), crate::boxes::sweep_pad(b));
    let mut flips = Vec::new();
    let mut asked = 0;
    for frac in [0.2, 0.5, 0.9] {
        for side in [-1.0, 1.0] {
            let plate = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-0.1, 0.0), tol);
            let tilt = side * frac * eps / 2.9;
            let plate = by(&plate, &turn((0.0, 1.0, 0.0), tilt));
            for i in 0..60 {
                let g = 2.0 * pad + k + eps * (f64::from(i) * 0.1 - 2.0);
                let small = brick::<f64>((0.9, 1.0), (-1.0, 1.0), (g, 0.1), tol);
                let (f, h) = (
                    plate.faces().map(|f| f.0).find(|&f| planar_axis(&plate, f, b).unwrap().get().z > 0.5).unwrap(),
                    small.faces().map(|f| f.0).find(|&f| planar_axis(&small, f, b).unwrap().get().z < -0.5).unwrap(),
                );
                let ask = |m| {
                    set(m);
                    let axes = OperandAxes::new();
                    let r = apart((&small, Item::Face(h)), (&plate, Item::Face(f)), axes.of(&small, &plate, b), pad, b);
                    set(0);
                    r
                };
                asked += 1;
                if ask(0) != ask(2) {
                    flips.push((frac, side, (g - 2.0 * pad - k) / eps));
                }
            }
        }
    }
    println!("asked {asked}, flips (tilt, side, gap past the escalation in eps): {flips:?}");
}

/// A prism with two walls out of parallel by less than eps at its reach; a
/// point beside one, `r` along it.
#[test]
fn p_flip_points() {
    let tol = Tol::witness();
    let b = band();
    let (eps, k, pad) = (b.zero(), b.escalate(), crate::boxes::sweep_pad(b));
    let th = 0.9 * eps / 4.0;
    let body = quad_prism(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0 + th), (-1.0, 1.0 - th)], 1.0, tol);
    let faces: Vec<_> = body.faces().map(|f| f.0).collect();
    let all = { set(2); FaceReach::of(&body, &faces, b) };
    let new = { set(0); FaceReach::of(&body, &faces, b) };
    let (mut far, mut high, mut n, mut asked) = (0.0f64, 0.0f64, 0, 0);
    for e in -40..=140 {
        for s in [-1.0, 1.0] {
            let x = s * 10f64.powf(f64::from(e) * 0.05);
            for i in -40..400 {
                let past = eps * f64::from(i) * 0.05;
                let q = Point3::new(x, 1.0 + th * x + pad + k + past, 0.5);
                asked += 1;
                if all.past(q) != new.past(q) {
                    n += 1;
                    far = far.max(x.abs());
                    high = high.max(past / eps);
                }
            }
        }
    }
    println!("asked {asked}: {n} flips, farthest {far}, most past the escalation {high} eps");
}
