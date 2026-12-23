//! **Review probes, second review of PR 9771** (review lane `b`): an
//! exact-oracle census of the composite walk's end arms, and the rows it
//! found.
//!
//! The census (`#[ignore]`, run by name with `--nocapture`) prints one
//! line per walk: `CASE <label> | <normalized answer> | <arms> <arcs>`,
//! and `BAD` lines for a walk that breaks the contract:
//!
//! - `LOST`: an exact root inside the span that no window holds, no
//!   crossing's bracket holds, and no end meeting's arc reaches;
//! - `SHORT`: an end meeting whose arc is short of the exact root nearest
//!   the end.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::too_many_lines,
    clippy::type_complexity,
    clippy::too_many_arguments
)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Interval, Point3, Tol, Vec3};

use super::test_support_end_window::{FAR, NEAR, exact_root, exact_side, stepped, straight};
use crate::curve_face::Held;
use crate::curve_pair::Span;

type Dual = geom_core::Dual<f64, f64>;

fn ground() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

fn bezier(net: Vec<Point3<f64>>) -> NurbsCurve3<f64> {
    let p = net.len() - 1;
    let mut knots = vec![0.0; p + 1];
    knots.extend(vec![1.0; p + 1]);
    NurbsCurve3::new(
        KnotVector::clamped(knots, p).unwrap(),
        net,
        vec![1.0; p + 1],
    )
    .unwrap()
}

/// `flattening_end_rows::power`, reversed where `flip`.
fn power(p: i32, (m, r0): (f64, f64), (t0, off): (f64, f64), flip: bool) -> NurbsCurve3<f64> {
    let a = off / ((t0 - m).powi(p) - (r0 - m).powi(p));
    let mut net: Vec<_> = (0..=p)
        .map(|i| {
            let blossom = (-m).powi(p - i) * (1.0 - m).powi(i);
            let z = a * (blossom - (r0 - m).powi(p));
            let x = f64::from(i) / f64::from(p);
            Point3::new(if flip { 1.0 - x } else { x }, 0.0, z)
        })
        .collect();
    if flip {
        net.reverse();
    }
    bezier(net)
}

/// The end part of a held bracket at head: its parameter, run and arc.
fn end_parts<T: Copy>(held: &Held<T>) -> Option<(T, (T, T), T)> {
    match held {
        Held::Composite(super::Bracket::End { at, run, arc }) => Some((*at, *run, *arc)),
        _ => None,
    }
}

struct Case {
    label: String,
    net: NurbsCurve3<f64>,
    surface: Surface<f64>,
    span: (f64, f64),
    /// Exact roots near the end under test, each closed on adjacent floats.
    roots: Vec<(f64, f64)>,
    /// The end under test.
    end: f64,
    /// Metres per unit parameter, an upper bound near the end.
    speed: f64,
}

struct Tally {
    walks: usize,
    ends: usize,
    arms: std::collections::BTreeMap<String, usize>,
    bad: Vec<String>,
}

fn run_case<T: crate::ScalarLanes + std::fmt::Debug>(
    case: &Case,
    band: Band,
    scalar: &str,
    lift: &dyn Fn(f64) -> T,
    lo: &dyn Fn(T) -> f64,
    hi: &dyn Fn(T) -> f64,
    tally: &mut Tally,
) {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(case.net.clone()))
        .fixture_at(geom_core::lift::Stated(lift));
    let surface = case.surface.fixture_at(geom_core::lift::Stated(lift));
    let span = Span::new(&carrier, (lift(case.span.0), lift(case.span.1)));
    super::walk::ARMS.with(|a| a.borrow_mut().clear());
    let walked = super::method(&span, &surface, band);
    let arms = super::walk::ARMS.with(|a| a.borrow().join(","));
    tally.walks += 1;
    *tally.arms.entry(arms.clone()).or_default() += 1;
    // The f64 residual at the end against the band, the walk's own ON.
    let res = crate::implicit_residual(&case.surface, case.net.eval(case.end));
    let on = match geom_core::k_stats::decide(
        "spline_composite_root_on",
        geom_core::Margin::of(res),
        band,
    ) {
        Ok(geom_core::Sign::Zero) => "on",
        Ok(_) => "off",
        Err(_) => "gap",
    };
    let mut answer = String::new();
    let mut detail = String::new();
    let mut covered: Vec<bool> = case.roots.iter().map(|_| false).collect();
    for (t, held) in walked.roots.iter().zip(&walked.held) {
        if let Some((at, run, arc)) = end_parts(held) {
            tally.ends += 1;
            answer += &format!("End@{:e};", lo(at));
            detail += &format!(
                "run=({:e},{:e}) arc={:e};",
                lo(run.0),
                hi(run.1),
                hi(arc)
            );
            let at = lo(at);
            // The nearest exact root to the end.
            let nearest = case
                .roots
                .iter()
                .map(|r| (r.0 - at).abs().max((r.1 - at).abs()))
                .fold(f64::INFINITY, f64::min);
            if nearest.is_finite() && nearest * case.speed > hi(arc) {
                tally.bad.push(format!(
                    "SHORT {} {scalar} eps={:e} [{arms}] on={on}: arc {:e} < {:e} to the nearest root",
                    case.label,
                    band.zero(),
                    hi(arc),
                    nearest * case.speed
                ));
            }
            let inside: Vec<_> = case
                .roots
                .iter()
                .filter(|r| lo(run.0) <= r.0 && r.1 <= hi(run.1))
                .collect();
            if inside.len() > 1 {
                tally.bad.push(format!(
                    "TWO-IN-RUN {} {scalar} eps={:e} [{arms}]: {inside:?}",
                    case.label,
                    band.zero()
                ));
            }
            for (root, c) in case.roots.iter().zip(&mut covered) {
                let far = (root.0 - at).abs().max((root.1 - at).abs());
                *c |= far * case.speed <= hi(arc);
            }
        } else {
            let (a, b) = held.ends();
            let (a, b) = (lo(a).min(lo(b)), hi(a).max(hi(b)));
            answer += &format!("X@{:e};", lo(*t));
            detail += &format!("br=({a:e},{b:e});");
            for (root, c) in case.roots.iter().zip(&mut covered) {
                // A steep f64 bracket is two adjacent floats: allow the
                // band along the carrier.
                let slack = band.zero() / case.speed * 4.0;
                *c |= a - slack <= root.0 && root.1 <= b + slack;
            }
        }
    }
    for ((a, b), fault, _) in &walked.windows {
        answer += &format!("W({:e},{:e}):{fault:?};", lo(*a), hi(*b));
        for (root, c) in case.roots.iter().zip(&mut covered) {
            *c |= lo(*a) <= root.0 && root.1 <= hi(*b);
        }
    }
    for (root, c) in case.roots.iter().zip(&covered) {
        let inside = case.span.0 <= root.0 && root.1 <= case.span.1;
        if inside && !c {
            tally.bad.push(format!(
                "LOST {} {scalar} eps={:e} [{arms}] on={on}: root {root:?} inside the span {:?}: {answer} {detail}",
                case.label,
                band.zero(),
                case.span
            ));
        }
    }
    // An end the band reads ON with nothing answered at all.
    if on == "on" && walked.roots.is_empty() && walked.windows.is_empty() {
        tally.bad.push(format!(
            "SILENT-ON {} {scalar} eps={:e} [{arms}]",
            case.label,
            band.zero()
        ));
    }
    println!(
        "CASE {} {scalar} eps={:e} on={on} | {answer} | [{arms}] {detail}",
        case.label,
        band.zero()
    );
}

/// A straight cubic with one interior knot at `0.5`, uniform in its
/// parameter (control points at the Greville abscissae).
fn knotted(a: Point3<f64>, b: Point3<f64>) -> NurbsCurve3<f64> {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let greville = [0.0, 1.0 / 6.0, 0.5, 5.0 / 6.0, 1.0];
    NurbsCurve3::new(
        KnotVector::clamped(knots, 3).unwrap(),
        greville.iter().map(|g| a + (b - a) * *g).collect(),
        vec![1.0; 5],
    )
    .unwrap()
}

/// The exact root nearest `near`, searched over shrinking brackets.
fn root_near(net: &NurbsCurve3<f64>, surface: &Surface<f64>, near: f64) -> Option<(f64, f64)> {
    [5e-3, 5e-4, 5e-5, 5e-6, 5e-7]
        .iter()
        .find_map(|w| exact_root(net, surface, ((near - w).max(0.0), (near + w).min(1.0))))
}

/// The ends tried about a root: `(label, distance from the surface in
/// zero bands, float steps)`; negative puts the root outside the span.
const OFFSETS: [f64; 19] = [
    -6.0, -3.0, -1.5, -0.99, -0.9, -0.5, -0.1, -1e-3, -1e-6, 0.0, 1e-6, 1e-3, 0.1, 0.5, 0.9, 0.99,
    1.5, 3.0, 6.0,
];

fn straight_cases(zero: f64, full: bool) -> Vec<Case> {
    let mut out = Vec::new();
    let kinds: &[(&str, (f64, f64))] = &[
        ("plane", (0.0, 0.0)),
        ("cylinder", (1000.0, 0.0)),
        ("sphere", (50.0, 0.0)),
        ("torus", (100.0, 0.1)),
    ];
    let sines: &[f64] = if full {
        &[1e-1, 1e-2, 1e-3, 1e-4, 1e-5]
    } else {
        &[1e-2, 1e-4, 1e-5]
    };
    let lens: &[f64] = if full { &[0.002, 0.05, 1.0] } else { &[0.05] };
    let origins: &[(&str, Point3<f64>)] = if full {
        &[("near", NEAR), ("far", FAR)]
    } else {
        &[("near", NEAR)]
    };
    for &(kind, size) in kinds {
        for &sin in sines {
            for &len in lens {
                for &(oname, q) in origins {
                    let (net, surface) =
                        straight((kind, size), sin, (3, len, 0.37), (q, Tol::witness()));
                    let Some(root) = root_near(&net, &surface, 0.37) else {
                        continue;
                    };
                    for at_start in [true, false] {
                        for off in OFFSETS {
                            let steps: &[i32] = if off == 0.0 {
                                &[-3, -2, -1, 0, 1, 2, 3]
                            } else {
                                &[0]
                            };
                            for &k in steps {
                                // Positive `off`: the root inside the span.
                                let dt = off * zero / (sin * len);
                                let end = if at_start {
                                    stepped(root.0 - dt, -k)
                                } else {
                                    stepped(root.1 + dt, k)
                                };
                                if !(0.01 < end && end < 0.99) {
                                    continue;
                                }
                                let span = if at_start { (end, 1.0) } else { (0.0, end) };
                                out.push(Case {
                                    label: format!(
                                        "{kind} sin={sin:e} len={len} {oname} {} off={off} k={k}",
                                        if at_start { "start" } else { "stop" }
                                    ),
                                    net: net.clone(),
                                    surface: surface.clone(),
                                    span,
                                    roots: vec![root],
                                    end,
                                    speed: len,
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// Straight cubics with an interior knot at `0.5`: the root at offsets
/// about the knot, the span ending at the knot or a little past it.
fn knot_cases(zero: f64) -> Vec<Case> {
    let mut out = Vec::new();
    let d = Vec3::new(0.61, 0.33, -0.2);
    let d = d * (1.0 / d.norm());
    for (kind, size) in [("plane", (0.0, 0.0)), ("cylinder", (1000.0, 0.0))] {
        for sin in [1e-2, 1e-4, 1e-5] {
            for len in [0.05, 1.0] {
                for off in OFFSETS {
                    // The root stands `off` bands (across) from the knot.
                    let t_star = 0.5 + off * zero / (sin * len);
                    let (_, surface) =
                        straight((kind, size), sin, (3, len, t_star), (NEAR, Tol::witness()));
                    let (a, b) = (NEAR - d * (t_star * len), NEAR + d * ((1.0 - t_star) * len));
                    let net = knotted(a, b);
                    let Some(root) = root_near(&net, &surface, t_star) else {
                        continue;
                    };
                    for (name, span, end) in [
                        ("stop at knot", (0.0, 0.5), 0.5),
                        ("start at knot", (0.5, 1.0), 0.5),
                        (
                            "stop a band past the knot",
                            (0.0, 0.5 + zero / len),
                            0.5 + zero / len,
                        ),
                        (
                            "start a band before the knot",
                            (0.5 - zero / len, 1.0),
                            0.5 - zero / len,
                        ),
                    ] {
                        out.push(Case {
                            label: format!("knot {kind} sin={sin:e} len={len} {name} off={off}"),
                            net: net.clone(),
                            surface: surface.clone(),
                            span,
                            roots: vec![root],
                            end,
                            speed: len,
                        });
                    }
                }
            }
        }
    }
    out
}

/// Flattening ends on the ground: the power carrier at several degrees,
/// flat points and offsets, from either end.
fn power_cases(zero: f64) -> Vec<Case> {
    let mut out = Vec::new();
    for p in [2, 3, 5, 7] {
        for (r0, t0) in [(0.02, 0.32), (0.25, 0.6), (0.3, 0.9)] {
            for share in [-0.2, 0.0, 0.45, 0.8, 1.0, 1.3] {
                for off in [0.5, 0.95, -0.95] {
                    for flip in [false, true] {
                        let m = r0 + share * (t0 - r0);
                        
                        let net = power(p, (m, r0), (t0, off * zero), flip);
                        let z = |t: f64| exact_side(&net, &ground(), t);
                        // Every exact root on a grid of the whole domain.
                        let mut roots = Vec::new();
                        let n = 16;
                        let sides: Vec<i8> = (0..=n).map(|i| z(f64::from(i) / f64::from(n))).collect();
                        for i in 0..n {
                            let (a, b) = (f64::from(i) / f64::from(n), f64::from(i + 1) / f64::from(n));
                            let (sa, sb) = (sides[i as usize], sides[i as usize + 1]);
                            if sa != 0 && sa == -sb {
                                roots.extend(exact_root(&net, &ground(), (a, b)));
                            }
                        }
                        let (span, end) = if flip {
                            ((0.0, 1.0 - t0), 1.0 - t0)
                        } else {
                            ((t0, 1.0), t0)
                        };
                        out.push(Case {
                            label: format!(
                                "power p={p} r0={r0} t0={t0} share={share} off={off} flip={flip}"
                            ),
                            net,
                            surface: ground(),
                            span,
                            roots,
                            end,
                            speed: 1.0,
                        });
                    }
                }
            }
        }
    }
    out
}

fn census(which: &str, scalars: &[&str], zeros: &[f64], full: bool) {
    let mut tally = Tally {
        walks: 0,
        ends: 0,
        arms: std::collections::BTreeMap::new(),
        bad: Vec::new(),
    };
    for &zero in zeros {
        let band = Band::linear_at(Tol::witness(), zero).unwrap();
        let cases = match which {
            "straight" => straight_cases(zero, full),
            "knot" => knot_cases(zero),
            "power" => power_cases(zero),
            "farpower" => far_power_cases(zero),
            "farzero" => far_zero_cases(zero),
            "hard" => hard_cases(zero),
            _ => panic!("no census {which}"),
        };
        for case in &cases {
            for &scalar in scalars {
                match scalar {
                    "f64" => run_case(case, band, scalar, &|x| x, &|x| x, &|x| x, &mut tally),
                    "interval" => run_case(
                        case,
                        band,
                        scalar,
                        &|x| Interval::from_bounds(x, x),
                        &|x: Interval| x.lo(),
                        &|x: Interval| x.hi(),
                        &mut tally,
                    ),
                    "dual" => run_case(
                        case,
                        band,
                        scalar,
                        &|x| Dual::new(x, 0.25 * x + 0.5),
                        &|x: Dual| geom_core::SpanLocate::value_channel(x),
                        &|x: Dual| geom_core::SpanLocate::value_channel(x),
                        &mut tally,
                    ),
                    _ => panic!("no scalar {scalar}"),
                }
            }
        }
    }
    println!(
        "TALLY {which} {scalars:?}: {} walks, {} end meetings",
        tally.walks, tally.ends
    );
    for (arms, n) in &tally.arms {
        println!("ARMS [{arms}] {n}");
    }
    for bad in &tally.bad {
        println!("BAD {bad}");
    }
    println!("BADCOUNT {}", tally.bad.len());
}

const ZEROS: [f64; 3] = [1e-9, 1e-12, 2e-13];

#[test]
#[ignore = "review census: run by name with --nocapture"]
fn census_straight_f64() {
    census("straight", &["f64"], &ZEROS, true);
}

#[test]
#[ignore = "review census: run by name with --nocapture"]
fn census_straight_interval_dual() {
    census("straight", &["interval", "dual"], &ZEROS, false);
}

#[test]
#[ignore = "review census: run by name with --nocapture"]
fn census_knot() {
    census("knot", &["f64", "interval", "dual"], &ZEROS, true);
}

#[test]
#[ignore = "review census: run by name with --nocapture"]
fn census_power() {
    census("power", &["f64", "interval", "dual"], &ZEROS, true);
}

/// Flattening ends against a 1 km cylinder, where the residual rounds at
/// about `1e-13`: the carrier runs along a ruling, `h(t) = a(t - r0)^p`
/// off the wall, `a` putting it `top` zero bands off at `t = 1`; the span
/// ends where `h` is `c` zero bands (negative: the root inside the span).
fn far_power_cases(zero: f64) -> Vec<Case> {
    far_power_with(
        zero,
        &[3, 5, 7],
        &[1e2, 1e4, 1e6],
        &[-0.9, -0.3, -0.03, 0.0, 0.003, 0.03, 0.1, 0.3, 0.6, 0.9, 0.99],
        &[-2, 0, 2],
    )
}

/// The zero arm's hunt: ends a fraction of the band off a flat root.
fn far_zero_cases(zero: f64) -> Vec<Case> {
    let steps: Vec<i32> = (-24..=24).collect();
    far_power_with(
        zero,
        &[4, 5, 6],
        &[3e1, 1e2, 1e3, 1e4, 1e5, 1e6],
        &[0.25, 0.33, 0.4, 0.5, 0.6, 0.75],
        &steps,
    )
}

fn far_power_with(zero: f64, degrees: &[i32], tops: &[f64], cs: &[f64], steps: &[i32]) -> Vec<Case> {
    let unit = |v: Vec3<f64>| v * (1.0 / v.norm());
    let axis = unit(Vec3::new(0.3, 0.5, 0.81));
    let n = unit(axis.cross(Vec3::new(0.1, 0.9, 0.3)));
    let radius = 1000.0;
    let surface = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), axis, n),
        radius: geom::Radius::fixture(radius, Tol::witness()),
    };
    let q = Point3::origin() + n * radius;
    let r0 = 0.4f64;
    let mut out = Vec::new();
    for &p in degrees {
        for &top in tops {
            let a = top * zero / (1.0 - r0).powi(p);
            for flip in [false, true] {
                let mut net: Vec<_> = (0..=p)
                    .map(|i| {
                        let h = a * (-r0).powi(p - i) * (1.0 - r0).powi(i);
                        let x = f64::from(i) / f64::from(p);
                        q + axis * (if flip { 1.0 - x } else { x }) + n * h
                    })
                    .collect();
                if flip {
                    net.reverse();
                }
                let net = bezier(net);
                let side = |t: f64| exact_side(&net, &surface, t);
                let mut roots = Vec::new();
                let cuts = 16;
                let sides: Vec<i8> = (0..=cuts)
                    .map(|i| side(f64::from(i) / f64::from(cuts)))
                    .collect();
                for i in 0..cuts {
                    let (lo, hi) = (
                        f64::from(i) / f64::from(cuts),
                        f64::from(i + 1) / f64::from(cuts),
                    );
                    let (sa, sb) = (sides[i as usize], sides[i as usize + 1]);
                    if sa != 0 && sa == -sb {
                        roots.extend(exact_root(&net, &surface, (lo, hi)));
                    }
                }
                for &c in cs {
                    for &k in steps {
                        let eta = (f64::abs(c) * zero / a).powf(1.0 / f64::from(p))
                            * f64::signum(c);
                        let t0 = stepped(r0 + eta, k);
                        let (span, end) = if flip {
                            ((0.0, 1.0 - t0), 1.0 - t0)
                        } else {
                            ((t0, 1.0), t0)
                        };
                        out.push(Case {
                            label: format!("farpower p={p} top={top:e} c={c} k={k} flip={flip}"),
                            net: net.clone(),
                            surface: surface.clone(),
                            span,
                            roots: roots.clone(),
                            end,
                            speed: 1.0,
                        });
                    }
                }
            }
        }
    }
    out
}


/// The re-read's hunt: flattening ends on forms whose rounding is large
/// (a far-off origin, a thin ring a long way out, a kilometre sphere) and
/// at high degree. The carrier leaves the surface at `q` along `n` by
/// `h(t) = a(t - 0.4)^p` while it moves `s` metres along a tangent `d`.
fn hard_cases(zero: f64) -> Vec<Case> {
    let unit = |v: Vec3<f64>| v * (1.0 / v.norm());
    let axis = unit(Vec3::new(0.3, 0.5, 0.81));
    let n = unit(axis.cross(Vec3::new(0.1, 0.9, 0.3)));
    let d = axis.cross(n);
    let tol = Tol::witness();
    let o = Point3::origin();
    let cyl = |origin: Point3<f64>| Surface::Cylinder {
        frame: geom::Frame::new(origin, axis, n),
        radius: geom::Radius::fixture(1000.0, tol),
    };
    let torus = |q: Point3<f64>, big: f64, small: f64| Surface::Torus {
        frame: geom::Frame::new(q - n * (big + small), axis, n),
        ring: geom::RingTorus::fixture(big, small, tol),
    };
    let far = o + n * 500.0 + axis * 400.0;
    let configs: Vec<(&str, Surface<f64>, Point3<f64>, Vec3<f64>, f64, &[i32])> = vec![
        ("cyl-off", cyl(far - n * 1000.0), far, axis, 1.0, &[3, 5]),
        ("cyl-hi", cyl(o), o + n * 1000.0, axis, 1.0, &[9]),
        ("torus-900-0.1", torus(o + n * 900.1, 900.0, 0.1), o + n * 900.1, d, 1e-6, &[3]),
        ("torus-100-0.1-far", torus(far, 100.0, 0.1), far, d, 1e-6, &[3]),
        ("torus-600-300", torus(o + n * 900.0, 600.0, 300.0), o + n * 900.0, d, 1e-6, &[3]),
        (
            "sphere-1km",
            Surface::Sphere {
                frame: geom::Frame::new(o, axis, n),
                radius: geom::Radius::fixture(1000.0, tol),
            },
            o + n * 1000.0,
            d,
            1e-6,
            &[3, 5],
        ),
    ];
    let r0 = 0.4f64;
    let mut out = Vec::new();
    let only = std::env::var("HARD").unwrap_or_default();
    for (name, surface, q, along, s, degrees) in configs {
        if !name.contains(&only) {
            continue;
        }
        eprintln!("config {name}");
        for &p in degrees {
            for top in [1e2, 1e4, 1e6] {
                let a = top * zero / (1.0 - r0).powi(p);
                for flip in [false, true] {
                    let mut net: Vec<_> = (0..=p)
                        .map(|i| {
                            let h = a * (-r0).powi(p - i) * (1.0 - r0).powi(i);
                            let x = f64::from(i) / f64::from(p);
                            q + along * (s * if flip { 1.0 - x } else { x }) + n * h
                        })
                        .collect();
                    if flip {
                        net.reverse();
                    }
                    let net = bezier(net);
                    let side = |t: f64| exact_side(&net, &surface, t);
                    let mut roots = Vec::new();
                    let cuts = 8;
                    let sides: Vec<i8> = (0..=cuts)
                        .map(|i| side(f64::from(i) / f64::from(cuts)))
                        .collect();
                    for i in 0..cuts {
                        let (lo, hi) = (
                            f64::from(i) / f64::from(cuts),
                            f64::from(i + 1) / f64::from(cuts),
                        );
                        let (sa, sb) = (sides[i as usize], sides[i as usize + 1]);
                        if sa != 0 && sa == -sb {
                            roots.extend(exact_root(&net, &surface, (lo, hi)));
                        }
                    }
                    eprintln!("  {name} p={p} top={top:e} flip={flip}: roots {roots:?}");
                    for c in [0.03, 0.25, 0.5, 0.75, 0.9] {
                        for k in [-3, 0, 3, 22] {
                            let eta = (c * zero / a).powf(1.0 / f64::from(p));
                            let t0 = stepped(r0 + eta, k);
                            let (span, end) = if flip {
                                ((0.0, 1.0 - t0), 1.0 - t0)
                            } else {
                                ((t0, 1.0), t0)
                            };
                            out.push(Case {
                                label: format!("hard {name} p={p} top={top:e} c={c} k={k} flip={flip}"),
                                net: net.clone(),
                                surface: surface.clone(),
                                span,
                                roots: roots.clone(),
                                end,
                                speed: s,
                            });
                        }
                    }
                }
            }
        }
    }
    out
}

#[test]
#[ignore = "review census: run by name with --nocapture"]
fn census_hard() {
    census("hard", &["f64", "interval"], &[1e-12, 2e-13, 1e-9], true);
}

#[test]
#[ignore = "review census: run by name with --nocapture"]
fn census_far_power() {
    census("farpower", &["f64", "interval", "dual"], &ZEROS, true);
}

/// A cubic whose last two control points coincide (zero speed at its
/// end), ending `off` zero bands above the ground.
#[test]
#[ignore = "review probe: run by name with --nocapture"]
fn probe_zero_speed_end() {
    for zero in ZEROS {
        let band = Band::linear_at(Tol::witness(), zero).unwrap();
        for off in [0.0, 0.5, -0.5] {
            let z = |s: f64| 1e-3 * (1.0 - s) + off * zero * s;
            let net = bezier(vec![
                Point3::new(0.0, 0.0, z(0.0)),
                Point3::new(0.5, 0.0, z(0.5)),
                Point3::new(1.0, 0.0, z(1.0)),
                Point3::new(1.0, 0.0, z(1.0)),
            ]);
            let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
            let walked = super::method(&Span::new(&carrier, (0.0, 1.0)), &ground(), band);
            println!("ZEROSPEED eps={zero:e} off={off}: {walked:?}");
        }
    }
}

#[test]
#[ignore = "review census: run by name with --nocapture"]
fn census_far_zero() {
    census("farzero", &["f64"], &[2e-13, 1e-12], true);
}

/// **An end meeting's arc holds the exact crossing past a flattening end
/// a kilometre from the axis** (red at `6fd14e1f000`). A quintic along a
/// ruling of a 1 km cylinder, `h(t) = a(t - 0.4)^5` off the wall and
/// `10^6` zero bands off at `t = 1`, reversed; at `10^-12` the span stops
/// where `h` is `0.75` (or `0.5`) of the zero band, so the stop reads ON
/// and the crossing stands past it. The walk answers the stop's meeting
/// by `past_the_end` with a monotone continuation's bracket
/// (`walk::outward`). The exact oracle keeps the stop's side at every
/// sample from the stop to its root, which stands farther than the arc.
#[test]
fn an_end_meetings_arc_holds_the_exact_crossing_past_a_flat_end_a_kilometre_out() {
    let zero = 1e-12;
    let band = Band::linear_at(Tol::witness(), zero).unwrap();
    let mut bad = Vec::new();
    for (c, k) in [(0.75, 3), (0.5, 22)] {
        let cases = far_power_with(zero, &[5], &[1e6], &[c], &[k]);
        let case = cases.iter().find(|x| x.label.contains("flip=true")).unwrap();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(case.net.clone()));
        let walked = super::method(&Span::new(&carrier, case.span), &case.surface, band);
        let [held] = &walked.held[..] else {
            panic!("c {c}: one meeting, the stop's: {walked:?}");
        };
        let (at, run, arc) = end_parts(held).unwrap();
        assert!(at == case.end && walked.windows.is_empty(), "c {c}: {walked:?}");
        // The exact root nearest the stop, past it, with no change of the
        // exact side between the stop and it.
        let root = case
            .roots
            .iter()
            .copied()
            .filter(|r| r.0 > at)
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .unwrap();
        let side = exact_side(&case.net, &case.surface, at);
        assert_ne!(side, 0, "c {c}: the stop is exactly off the wall");
        let samples = 400;
        for i in 0..samples {
            let t = at + (root.0 - at) * f64::from(i) / f64::from(samples);
            assert_eq!(
                exact_side(&case.net, &case.surface, t),
                side,
                "c {c}: an exact root nearer the stop than {root:?}, at {t}"
            );
        }
        let apart = (root.1 - at) * case.speed;
        println!(
            "FLAT c={c} k={k}: stop {at}, run {run:?}, arc {arc:e}, exact root {root:?}, \
             {apart:e} past the stop; f64 residual at the stop {:e}",
            crate::implicit_residual(&case.surface, case.net.eval(at))
        );
        if arc < apart {
            bad.push(format!(
                "c {c}: the arc {arc:e} is short of the exact crossing {apart:e} past the stop"
            ));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// **At `Interval`, an end meeting's arc holds the exact crossing past a
/// flattening end** (red at `6fd14e1f000`, and at its base: the arm is
/// unchanged). A cubic along a ruling of a 1 km cylinder, `h(t) = a(t -
/// 0.4)^3` off the wall, reversed; at `10^-9` the span stops where `h` is
/// `0.003` of the zero band, so the stop reads ON and the crossing stands
/// 22 mm past it. At `Interval` the form's enclosure straddles zero at
/// the stop, and `near_end`'s unproved-sign arm answers the stop's
/// meeting with the band's escalation as its outward arc
/// (`walk::past_the_end_reach`), `10^-8` m.
#[test]
fn at_interval_an_end_meetings_arc_holds_the_exact_crossing_past_a_flat_end() {
    let zero = 1e-9;
    let band = Band::linear_at(Tol::witness(), zero).unwrap();
    let cases = far_power_with(zero, &[3], &[1e2], &[0.003], &[0]);
    let case = cases.iter().find(|x| x.label.contains("flip=true")).unwrap();
    let lift = |x: f64| Interval::from_bounds(x, x);
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(case.net.clone()))
        .fixture_at(geom_core::lift::Stated(&lift));
    let surface = case.surface.fixture_at(geom_core::lift::Stated(&lift));
    let span = Span::new(&carrier, (lift(case.span.0), lift(case.span.1)));
    super::walk::ARMS.with(|a| a.borrow_mut().clear());
    let walked = super::method(&span, &surface, band);
    let arms = super::walk::ARMS.with(|a| a.borrow().join(","));
    let [held] = &walked.held[..] else {
        panic!("one meeting, the stop's: {walked:?}");
    };
    let (at, _, arc) = end_parts(held).unwrap();
    assert!(at.lo() == case.end && walked.windows.is_empty(), "{walked:?}");
    let root = case
        .roots
        .iter()
        .copied()
        .filter(|r| r.0 > case.end)
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .unwrap();
    let side = exact_side(&case.net, &case.surface, case.end);
    for i in 0..400 {
        let t = case.end + (root.0 - case.end) * f64::from(i) / 400.0;
        assert_eq!(exact_side(&case.net, &case.surface, t), side, "a nearer root at {t}");
    }
    let apart = (root.1 - case.end) * case.speed;
    println!("FLAT interval [{arms}]: arc {:e}, exact root {apart:e} past the stop", arc.hi());
    assert!(
        arc.hi() >= apart,
        "[{arms}] the arc {:e} is short of the exact crossing {apart:e} past the stop",
        arc.hi()
    );
}

/// **An end the band decides off the surface is no meeting, though its
/// form reads within the band.** A straight cubic 1 m long meets the
/// thin ring at the sine `10^-4`; at `10^-9` the span starts six zero
/// bands short of the crossing by the residual, which decides the start
/// off the ring, while the composite's metered form reads it within the
/// band (`past_the_end`, its first arm). Nothing is answered and nothing
/// refuses. Red where an end decided off is answered as the end's
/// meeting (`past_the_end`'s and `settle`'s readings of
/// `spline_composite_root_on` both taken as ON): the mutant stays green
/// over the unit's rows.
#[test]
fn an_end_decided_off_the_surface_is_no_meeting() {
    let zero = 1e-9;
    let band = Band::linear_at(Tol::witness(), zero).unwrap();
    let (sin, len) = (1e-4, 1.0);
    let (net, surface) = straight(("torus", (100.0, 0.1)), sin, (3, len, 0.37), (NEAR, Tol::witness()));
    let root = root_near(&net, &surface, 0.37).unwrap();
    let start = root.0 + 6.0 * zero / (sin * len);
    let res = crate::implicit_residual(&surface, net.eval(start));
    assert!(
        matches!(
            geom_core::k_stats::decide("spline_composite_root_on", geom_core::Margin::of(res), band),
            Ok(geom_core::Sign::Positive | geom_core::Sign::Negative)
        ),
        "the start is decided off: {res:e}"
    );
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    super::walk::ARMS.with(|a| a.borrow_mut().clear());
    let walked = super::method(&Span::new(&carrier, (start, 1.0)), &surface, band);
    let arms = super::walk::ARMS.with(|a| a.borrow().join(","));
    assert_eq!(arms, "past:off", "the start is read by past_the_end's first arm");
    assert!(
        walked.roots.is_empty() && walked.windows.is_empty(),
        "no meeting and no refusal: {walked:?}"
    );
}
