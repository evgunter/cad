//! Review probe of PR 9249 (a refused end's window holds the root it
//! refuses): the walk read from spans that end a few float steps, or a
//! few bands, from a crossing the exact oracle places, on carriers and
//! sines the PR's row does not read, at the start and the stop, at a
//! knot, and at `f64`, `Interval` and `Dual64`.
//!
//! `review_census` prints what each family answers; the `review_red_*`
//! rows assert.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::cast_precision_loss
)]

use std::collections::BTreeMap;

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Dual64, Interval, Point3, Tol, Vec3};

use super::enclosure_rows::exact_side;
use crate::curve_face::Held;
use crate::curve_pair::Span;

pub(super) const ZEROS: [f64; 3] = [1e-9, 1e-12, 2e-13];

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v * (1.0 / v.norm())
}

pub(super) struct Fx {
    pub label: String,
    pub net: NurbsCurve3<f64>,
    pub surface: Surface<f64>,
    /// Where the crossing was built, to seed the oracle.
    pub near: f64,
    /// Half-width of the oracle's seed bracket.
    pub seed: f64,
}

fn through(kind: &str, p: Point3<f64>, n: Vec3<f64>, size: (f64, f64)) -> Surface<f64> {
    let n = unit(n);
    let helper = if n.z.abs() < 0.9 {
        Vec3::unit_z()
    } else {
        Vec3::unit_x()
    };
    let a = unit(n.cross(helper));
    match kind {
        "plane" => Surface::Plane {
            frame: geom::Frame::new(p, n, a),
        },
        "cylinder" => Surface::Cylinder {
            frame: geom::Frame::new(p - n * size.0, a, n),
            radius: geom::Radius::fixture(size.0, Tol::witness()),
        },
        "sphere" => Surface::Sphere {
            frame: geom::Frame::new(p - n * size.0, a, n),
            radius: geom::Radius::fixture(size.0, Tol::witness()),
        },
        "torus" => Surface::Torus {
            frame: geom::Frame::new(p - n * (size.0 + size.1), a, n),
            ring: geom::RingTorus::fixture(size.0, size.1, Tol::witness()),
        },
        _ => panic!("kind"),
    }
}

fn bezier(control: Vec<Point3<f64>>, weights: Vec<f64>) -> NurbsCurve3<f64> {
    let p = control.len() - 1;
    let mut k = vec![0.0; p + 1];
    k.extend(vec![1.0; p + 1]);
    NurbsCurve3::new(KnotVector::clamped(k, p).unwrap(), control, weights).unwrap()
}

/// A straight carrier of `degree` through `q` at the share `t_star`, of
/// length `len`, meeting a surface of `kind` there at the sine `sin`.
pub(super) fn straight(
    kind: &str,
    size: (f64, f64),
    sin: f64,
    degree: usize,
    len: f64,
    t_star: f64,
    q: Point3<f64>,
) -> Fx {
    let d = unit(Vec3::new(0.61, 0.33, -0.2));
    let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
    let n = d * sin + side * (1.0f64 - sin * sin).sqrt();
    let (a, b) = (q - d * (t_star * len), q + d * ((1.0 - t_star) * len));
    let control = (0..=degree)
        .map(|i| a + (b - a) * (i as f64 / degree as f64))
        .collect();
    Fx {
        label: format!(
            "straight {kind} {size:?} sin={sin:e} deg={degree} len={len} t*={t_star} q={:?}",
            q.x
        ),
        net: bezier(control, vec![1.0; degree + 1]),
        surface: through(kind, q, n, size),
        near: t_star,
        seed: 1e-3,
    }
}

/// A curved rational cubic against a surface through its point at
/// `t_star`.
pub(super) fn curved(kind: &str, size: (f64, f64), sin: f64, t_star: f64, scale: f64) -> Fx {
    let control: Vec<Point3<f64>> = [
        (0.0, 0.0, 0.0),
        (1.0, 2.0, 0.5),
        (3.0, -1.0, 1.5),
        (4.0, 1.0, 0.2),
    ]
    .iter()
    .map(|&(x, y, z)| Point3::new(x * scale, y * scale, z * scale))
    .collect();
    let net = bezier(control, vec![1.0, 0.7, 1.3, 1.0]);
    let p = net.eval(t_star);
    let h = 1e-6;
    let d = unit(net.eval(t_star + h) - net.eval(t_star - h));
    let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
    let n = d * sin + side * (1.0f64 - sin * sin).sqrt();
    Fx {
        label: format!("curved {kind} {size:?} sin={sin:e} t*={t_star} scale={scale}"),
        surface: through(kind, p, n, size),
        net,
        near: t_star,
        seed: 1e-4 * sin.min(1e-2) / 1e-2,
    }
}

/// A cubic B-spline with one interior knot at 1/2, against a surface
/// through its point at `1/2 + delta`.
pub(super) fn knotted(kind: &str, size: (f64, f64), sin: f64, delta: f64) -> Fx {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let xs = [0.0, 0.1, 0.5, 2.0, 6.0];
    let ys = [0.0, 0.3, -0.2, 0.4, 0.0];
    let zs = [0.0, 0.05, 0.15, 0.2, 0.5];
    let control = (0..5).map(|i| Point3::new(xs[i], ys[i], zs[i])).collect();
    let net = NurbsCurve3::new(
        KnotVector::clamped(knots, 3).unwrap(),
        control,
        vec![1.0; 5],
    )
    .unwrap();
    let t = 0.5 + delta;
    let p = net.eval(t);
    let h = 1e-6;
    let d = unit(net.eval(0.5 + h) - net.eval(0.5 - h));
    let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
    let n = d * sin + side * (1.0f64 - sin * sin).sqrt();
    Fx {
        label: format!("knotted {kind} {size:?} sin={sin:e} delta={delta:e}"),
        surface: through(kind, p, n, size),
        net,
        near: t,
        seed: 1e-4 * sin.min(1e-2) / 1e-2,
    }
}

/// The exact root about `fx.near`, closed on adjacent `f64`s: `None`
/// where the seed bracket shows no change.
pub(super) fn exact_root(fx: &Fx) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = ((fx.near - fx.seed).max(0.0), (fx.near + fx.seed).min(1.0));
    let below = exact_side(&fx.net, &fx.surface, lo);
    if below == 0 || below != -exact_side(&fx.net, &fx.surface, hi) {
        return None;
    }
    loop {
        let m = 0.5 * (lo + hi);
        if !(lo < m && m < hi) {
            return Some((lo, hi));
        }
        match exact_side(&fx.net, &fx.surface, m) {
            0 => return Some((m, m)),
            side if side == below => lo = m,
            _ => hi = m,
        }
    }
}

pub(super) fn stepped(mut t: f64, k: i32) -> f64 {
    for _ in 0..k.abs() {
        t = if k > 0 { t.next_up() } else { t.next_down() };
    }
    t
}

/// What a scalar's walk answered, on `f64` bounds.
pub(super) struct Answer {
    /// Each window's outer bounds and its fault.
    pub windows: Vec<((f64, f64), String)>,
    /// Each proposal's candidate, its bracket's outer bounds, and whether
    /// it is an end's.
    pub roots: Vec<(f64, (f64, f64), bool)>,
    /// Each `Meeting::End`'s run, on the value channel.
    pub end_runs: Vec<(f64, f64)>,
}

/// The end runs `settle` read since the last call (head only).
fn take_end_runs() -> Vec<(f64, f64)> {
    super::walk::REVIEW_END_RUNS.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

pub(super) fn walk<T: crate::ScalarLanes>(
    net: &NurbsCurve3<T>,
    surface: &Surface<T>,
    span: (T, T),
    band: Band,
    b: &dyn Fn(T) -> (f64, f64),
) -> Answer {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    take_end_runs();
    let walked = super::method(&Span::new(&carrier, span), surface, band);
    Answer {
        end_runs: take_end_runs(),
        windows: walked
            .windows
            .iter()
            .map(|((lo, hi), fault)| ((b(*lo).0, b(*hi).1), format!("{fault:?}")))
            .collect(),
        roots: walked
            .roots
            .iter()
            .zip(&walked.held)
            .map(|(t, held)| {
                let Held::Composite(bracket) = held else {
                    panic!("composite");
                };
                let (lo, hi) = bracket.ends();
                (
                    b(*t).0,
                    (b(lo).0, b(hi).1),
                    matches!(bracket, super::Bracket::End(_)),
                )
            })
            .collect(),
    }
}

pub(super) fn answers(fx: &Fx, span: (f64, f64), band: Band) -> [(&'static str, Answer); 3] {
    let point = |x: f64| Interval::from_bounds(x, x);
    let lift = |x: f64| Dual64::new(x, 0.37 + x);
    [
        ("f64", walk(&fx.net, &fx.surface, span, band, &|x| (x, x))),
        (
            "interval",
            walk(
                &fx.net.map_scalar(point),
                &fx.surface.map_scalar(geom_core::lift::Stated(&point)),
                (point(span.0), point(span.1)),
                band,
                &|x| (x.lo(), x.hi()),
            ),
        ),
        (
            "dual",
            walk(
                &fx.net.map_scalar(lift),
                &fx.surface.map_scalar(geom_core::lift::Stated(&lift)),
                (lift(span.0), lift(span.1)),
                band,
                &|x| (x.value, x.value),
            ),
        ),
    ]
}

fn holds((lo, hi): (f64, f64), root: (f64, f64)) -> bool {
    lo <= root.0 && root.1 <= hi
}

/// How a span whose one root the oracle places is answered.
///
/// - `bracket`: a proposal's bracket holds the root;
/// - `window`: a window holds it;
/// - `end-in-band`: the end proposed, the root within the band of it by
///   the chord;
/// - `end-far`: the end proposed, the root past the band of it (the end
///   rule's reading of a shallow crossing);
/// - `WINDOW-MISS`: refused, and no window holds the root;
/// - `LOST`: nothing proposed and nothing refused.
/// - `out-*`: the root is past the span's end; what was answered.
pub(super) fn verdict(
    fx: &Fx,
    a: &Answer,
    root: (f64, f64),
    (end, at_start): (f64, bool),
    zero: f64,
) -> &'static str {
    let inside = if at_start {
        end <= root.0
    } else {
        root.1 <= end
    };
    let chord = (fx.net.eval(root.0) - fx.net.eval(end)).norm();
    if !inside {
        return match (a.roots.is_empty(), a.windows.is_empty()) {
            (true, true) => "out-nothing",
            (false, true) if chord <= zero => "out-end-in-band",
            (false, true) => "out-proposal-far",
            (_, false) => "out-window",
        };
    }
    if a.roots.iter().any(|r| !r.2 && holds(r.1, root)) {
        return "bracket";
    }
    // A steep bracket a few float steps off the oracle's root: where a
    // searched root stands at `f64`, another unit's question.
    if a.roots
        .iter()
        .any(|r| !r.2 && holds((stepped(r.1.0, -64), stepped(r.1.1, 64)), root))
    {
        return "bracket~64ulp";
    }
    if a.windows.iter().any(|w| holds(w.0, root)) {
        return "window";
    }
    if !a.windows.is_empty() {
        return "WINDOW-MISS";
    }
    if a.roots.iter().any(|r| r.2) {
        let run_holds = a.end_runs.iter().any(|run| holds(*run, root));
        return match (chord <= zero, run_holds) {
            (true, true) => "end-in-band",
            (true, false) => "end-in-band-RUN-MISS",
            (false, true) => "end-far",
            (false, false) => "END-FAR-RUN-MISS",
        };
    }
    if a.roots.is_empty() {
        "LOST"
    } else {
        "OTHER-BRACKET"
    }
}

/// The ends a fixture is read from: float steps about the root, and
/// bands of arc into the span and out of it.
pub(super) fn ends(fx: &Fx, root: (f64, f64), at_start: bool, zero: f64) -> Vec<f64> {
    let mut out: Vec<f64> = (-12..=12).map(|k| stepped(root.0, k)).collect();
    // The carrier's speed at the root, for a band of arc as a parameter.
    let h = 1e-7;
    let speed = (fx.net.eval(root.0 + h) - fx.net.eval(root.0 - h)).norm() / (2.0 * h);
    let band_t = zero / speed;
    for m in [0.3, 0.9, 2.4, 6.0, 9.5, 11.0, 40.0, 400.0, 1500.0] {
        let into = if at_start { -1.0 } else { 1.0 };
        out.push(root.0 + into * m * band_t);
        out.push(root.0 - into * m * band_t);
    }
    out.retain(|t| (0.0..=1.0).contains(t));
    out
}

pub(super) fn fixtures() -> Vec<(&'static str, Fx)> {
    let q0 = Point3::new(0.13, -0.27, 0.41);
    let mut out = Vec::new();
    // The PR's carrier, and its neighbours in sine.
    for sin in [1e-2, 1e-3, 1e-4, 1e-5] {
        out.push((
            "ring100x0.1",
            straight("torus", (100.0, 0.1), sin, 3, 0.05 * sin / 1e-2, 0.37, q0),
        ));
    }
    for (kind, size, len) in [
        ("plane", (0.0, 0.0), 0.2),
        ("cylinder", (0.25, 0.0), 0.02),
        ("cylinder", (1000.0, 0.0), 0.2),
        ("sphere", (50.0, 0.0), 0.2),
        ("sphere", (1000.0, 0.0), 0.2),
        ("torus", (2.0, 0.5), 0.05),
        ("torus", (100.0, 0.01), 0.004),
        ("torus", (900.0, 50.0), 0.2),
    ] {
        for sin in [1.0, 0.3, 1e-2, 1e-3, 1e-4, 1e-5] {
            let family = match kind {
                "plane" => "plane",
                "cylinder" => "cylinder",
                "sphere" => "sphere",
                _ => "torus",
            };
            // Short enough to cross a curved surface once near the root.
            let len = if sin < 1e-2 { len * sin / 1e-2 } else { len };
            out.push((family, straight(kind, size, sin, 3, len, 0.37, q0)));
        }
    }
    // Far from the world's origin, inside the session box.
    for (kind, size) in [
        ("plane", (0.0, 0.0)),
        ("cylinder", (1000.0, 0.0)),
        ("torus", (100.0, 0.1)),
    ] {
        for sin in [0.3, 1e-2, 1e-4] {
            let len = if sin < 1e-2 { 0.05 * sin / 1e-2 } else { 0.05 };
            out.push((
                "far-from-origin",
                straight(
                    kind,
                    size,
                    sin,
                    3,
                    len,
                    0.37,
                    Point3::new(613.0, -527.0, 441.0),
                ),
            ));
        }
    }
    // Higher degree, and a root near parameter zero and one.
    for degree in [2, 5] {
        for sin in [0.3, 1e-2, 1e-4] {
            let len = if sin < 1e-2 { 0.05 * sin / 1e-2 } else { 0.05 };
            out.push((
                "degree",
                straight("torus", (100.0, 0.1), sin, degree, len, 0.37, q0),
            ));
            out.push(("degree", straight("plane", (0.0, 0.0), sin, degree, 0.2, 0.37, q0)));
        }
    }
    for t_star in [1e-3, 0.999] {
        for sin in [0.3, 1e-2, 1e-4] {
            let mut fx = straight("torus", (2.0, 0.5), sin, 3, 0.05, t_star, q0);
            fx.seed = 5e-4;
            out.push(("near-domain-end", fx));
        }
    }
    // Curved rational carriers.
    for (kind, size) in [
        ("plane", (0.0, 0.0)),
        ("cylinder", (30.0, 0.0)),
        ("sphere", (50.0, 0.0)),
        ("torus", (100.0, 0.1)),
        ("torus", (20.0, 5.0)),
    ] {
        for sin in [0.7, 1e-2, 1e-3, 1e-4] {
            for t_star in [0.31, 0.77] {
                out.push(("curved", curved(kind, size, sin, t_star, 1.0)));
            }
        }
    }
    out
}

fn tally(census: &mut BTreeMap<String, usize>, key: String) {
    *census.entry(key).or_default() += 1;
}

/// **What each family answers**, by ε and scalar, and every flagged span.
#[test]
fn review_census() {
    let mut census: BTreeMap<String, usize> = BTreeMap::new();
    let mut skipped = 0;
    for (family, fx) in fixtures() {
        let Some(root) = exact_root(&fx) else {
            skipped += 1;
            println!("SKIP|{}", fx.label);
            continue;
        };
        for zero in ZEROS {
            let band = Band::linear_at(Tol::witness(), zero).unwrap();
            for at_start in [true, false] {
                for end in ends(&fx, root, at_start, zero) {
                    let span = if at_start { (end, 1.0) } else { (0.0, end) };
                    if !(span.0 < span.1) {
                        continue;
                    }
                    for (scalar, a) in answers(&fx, span, band) {
                        let v = verdict(&fx, &a, root, (end, at_start), zero);
                        let side = if at_start { "start" } else { "stop" };
                        tally(&mut census, format!("{family}|{zero:e}|{scalar}|{side}|{v}"));
                        if matches!(
                            v,
                            "WINDOW-MISS"
                                | "LOST"
                                | "OTHER-BRACKET"
                                | "end-far"
                                | "END-FAR-RUN-MISS"
                                | "end-in-band-RUN-MISS"
                        ) {
                            let chord = (fx.net.eval(root.0) - fx.net.eval(end)).norm() / zero;
                            println!(
                                "FLAG|{v}|{}|eps={zero:e}|{scalar}|{side}|end={end:?}|root={root:?}|chord_bands={chord:.2}|windows={:?}|roots={:?}|end_runs={:?}",
                                fx.label, a.windows, a.roots, a.end_runs
                            );
                        }
                    }
                }
            }
        }
    }
    for (k, n) in &census {
        println!("CENSUS|{k}|{n}");
    }
    println!("SITES|{}", hits());
    println!("SKIPPED|{skipped}");
}

/// **A span that starts or stops at a knot beside a crossing.**
#[test]
fn review_knot_census() {
    let mut census: BTreeMap<String, usize> = BTreeMap::new();
    for (kind, size) in [
        ("plane", (0.0, 0.0)),
        ("cylinder", (30.0, 0.0)),
        ("torus", (100.0, 0.1)),
    ] {
        for sin in [0.7, 1e-2, 1e-3] {
            for zero in ZEROS {
                let band = Band::linear_at(Tol::witness(), zero).unwrap();
                // The root a few float steps, and a few bands, either
                // side of the knot. The carrier's speed at the knot is
                // about 5.
                let mut deltas: Vec<f64> = (-6..=6).map(|k| stepped(0.5, k) - 0.5).collect();
                for m in [0.3, 0.9, 2.4, 6.0, 11.0, 40.0, 400.0] {
                    deltas.push(m * zero / 5.0);
                    deltas.push(-m * zero / 5.0);
                }
                for delta in deltas {
                    let fx = knotted(kind, size, sin, delta);
                    let Some(root) = exact_root(&fx) else {
                        tally(&mut census, format!("{kind}|{zero:e}|-|-|no-oracle-root"));
                        continue;
                    };
                    let near = 2.0 * zero / 5.0;
                    for (span, at_start, name) in [
                        ((0.5, 1.0), true, "start@knot"),
                        ((0.0, 0.5), false, "stop@knot"),
                        ((0.0, 1.0), true, "knot-inside"),
                        ((stepped(0.5, -2), 1.0), true, "start<knot"),
                        ((0.5 - near, 1.0), true, "start<knot"),
                        ((0.5 - 30.0 * near, 1.0), true, "start<knot"),
                        ((0.0, stepped(0.5, 2)), false, "stop>knot"),
                        ((0.0, 0.5 + near), false, "stop>knot"),
                        ((0.0, 0.5 + 30.0 * near), false, "stop>knot"),
                    ] {
                        for (scalar, a) in answers(&fx, span, band) {
                            let end = if name == "knot-inside" {
                                0.0
                            } else if at_start {
                                span.0
                            } else {
                                span.1
                            };
                            let v = verdict(&fx, &a, root, (end, at_start), zero);
                            tally(&mut census, format!("{kind}|{zero:e}|{scalar}|{name}|{v}"));
                            if matches!(v, "WINDOW-MISS" | "LOST" | "OTHER-BRACKET") {
                                println!(
                                    "FLAG|{v}|{}|eps={zero:e}|{scalar}|{name}|root={root:?}|windows={:?}|roots={:?}",
                                    fx.label, a.windows, a.roots
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    for (k, n) in &census {
        println!("CENSUS|{k}|{n}");
    }
    println!("SITES|{}", hits());
}

/// **The run's length in bands**, on the PR's carrier from its eighty
/// starts, and through `cross` what a reader sees.
#[test]
fn review_run_lengths() {
    let fx = straight(
        "torus",
        (100.0, 0.1),
        1e-2,
        3,
        0.05,
        0.37,
        Point3::new(0.13, -0.27, 0.41),
    );
    let root = exact_root(&fx).unwrap();
    println!("ROOT|{root:?}");
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(fx.net.clone()));
    for zero in ZEROS {
        let band = Band::linear_at(Tol::witness(), zero).unwrap();
        let (mut least, mut most, mut n) = (f64::INFINITY, 0.0f64, 0);
        let mut at_end = 0;
        let mut refused = 0;
        for k in -40..40 {
            let t0 = stepped(0.37, k);
            let a = walk(&fx.net, &fx.surface, (t0, 1.0), band, &|x| (x, x));
            for ((lo, hi), _) in &a.windows {
                let bands = (hi - lo) * 0.05 / zero;
                least = least.min(bands);
                most = most.max(bands);
                n += 1;
            }
            let span = Span::new(&carrier, (t0, 1.0));
            if let Err(refusal) = crate::curve_face::cross(&span, &fx.surface, band) {
                refused += 1;
                if refusal
                    .windows
                    .iter()
                    .all(|w| crate::curve_face::window_at_an_end(&span, w, band))
                {
                    at_end += 1;
                }
            }
        }
        println!(
            "RUNLEN|eps={zero:e}|windows={n}|bands {least:.1}..{most:.1}|cross refused={refused}|all windows at an end={at_end}"
        );
    }
}

/// A straight cubic `len` long that dips `depth` into a sphere or a
/// cylinder of radius `r` (a secant), its two roots either side of the
/// share `0.5`.
pub(super) fn secant(kind: &str, r: f64, depth: f64, len: f64) -> Fx {
    let q = Point3::new(0.13, -0.27, 0.41);
    let n = unit(Vec3::new(0.2, -0.5, 0.84));
    let d = unit(n.cross(Vec3::new(0.3, 0.1, 0.9)));
    // The surface's point nearest the line is `q`; the line passes
    // `depth` inside it.
    let mid = q - n * depth;
    let (a, b) = (mid - d * (0.5 * len), mid + d * (0.5 * len));
    let control = (0..=3).map(|i| a + (b - a) * (f64::from(i) / 3.0)).collect();
    Fx {
        label: format!("secant {kind} r={r} depth={depth:e} len={len}"),
        net: bezier(control, vec![1.0; 4]),
        surface: through(kind, q, n, (r, 0.0)),
        near: 0.5,
        seed: 0.0,
    }
}

/// The exact root on `(lo, hi)`, where the oracle's sides change.
fn exact_root_on(fx: &Fx, (mut lo, mut hi): (f64, f64)) -> Option<(f64, f64)> {
    let below = exact_side(&fx.net, &fx.surface, lo);
    if below == 0 || below != -exact_side(&fx.net, &fx.surface, hi) {
        return None;
    }
    loop {
        let m = 0.5 * (lo + hi);
        if !(lo < m && m < hi) {
            return Some((lo, hi));
        }
        match exact_side(&fx.net, &fx.surface, m) {
            0 => return Some((m, m)),
            side if side == below => lo = m,
            _ => hi = m,
        }
    }
}

/// **Two roots a dip apart, the span starting or stopping beside one**:
/// every root of the span is in a window, in a bracket, or on an end's
/// run.
#[test]
fn review_secant_census() {
    let mut census: BTreeMap<String, usize> = BTreeMap::new();
    for (kind, r) in [("sphere", 1.0), ("cylinder", 30.0), ("sphere", 500.0)] {
        for zero in ZEROS {
            let band = Band::linear_at(Tol::witness(), zero).unwrap();
            for depth_bands in [0.3, 0.9, 3.0, 9.0, 12.0, 30.0, 300.0, 1e4, 1e6] {
                let depth = depth_bands * zero;
                // Half the chord, and a carrier a few chords long.
                let half = (2.0 * r * depth).sqrt();
                let len = (40.0 * half).max(1e-3);
                let fx = secant(kind, r, depth, len);
                let (Some(first), Some(second)) =
                    (exact_root_on(&fx, (0.0, 0.5)), exact_root_on(&fx, (0.5, 1.0)))
                else {
                    tally(&mut census, format!("{kind} r={r}|{zero:e}|-|no-oracle-roots"));
                    continue;
                };
                let band_t = zero / len;
                let mut spans = Vec::new();
                for k in [-3, -1, 0, 1, 3] {
                    spans.push((stepped(first.0, k), 1.0));
                    spans.push((0.0, stepped(second.1, k)));
                }
                for m in [0.5, 2.4, 9.5, 40.0, 1500.0] {
                    spans.push((first.0 - m * band_t, 1.0));
                    spans.push((first.0 + m * band_t, 1.0));
                    spans.push((0.0, second.1 + m * band_t));
                    spans.push((0.0, second.1 - m * band_t));
                }
                for span in spans {
                    if !(0.0 <= span.0 && span.0 < span.1 && span.1 <= 1.0) {
                        continue;
                    }
                    for (scalar, a) in answers(&fx, span, band) {
                        for root in [first, second] {
                            if !(span.0 <= root.0 && root.1 <= span.1) {
                                continue;
                            }
                            let v = if a.roots.iter().any(|r| {
                                !r.2 && holds((stepped(r.1.0, -64), stepped(r.1.1, 64)), root)
                            }) {
                                "bracket"
                            } else if a.windows.iter().any(|w| holds(w.0, root)) {
                                "window"
                            } else if a.end_runs.iter().any(|run| holds(*run, root))
                                && a.roots.iter().any(|r| r.2)
                            {
                                "end-run"
                            } else if a.roots.iter().any(|r| r.2) {
                                "END-RUN-MISS"
                            } else if a.windows.is_empty() && a.roots.is_empty() {
                                "LOST"
                            } else {
                                "MISS"
                            };
                            tally(&mut census, format!("{kind} r={r}|{zero:e}|{scalar}|{v}"));
                            if matches!(v, "END-RUN-MISS" | "LOST" | "MISS") {
                                println!(
                                    "FLAG|{v}|{}|eps={zero:e}|{scalar}|span={span:?}|root={root:?}|roots2={first:?},{second:?}|windows={:?}|roots={:?}|end_runs={:?}",
                                    fx.label, a.windows, a.roots, a.end_runs
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    for (k, n) in &census {
        println!("CENSUS|{k}|{n}");
    }
    println!("SITES|{}", hits());
}

fn cross_lines<T: crate::ScalarLanes>(
    net: &NurbsCurve3<T>,
    surface: &Surface<T>,
    span: (T, T),
    band: Band,
    b: &dyn Fn(T) -> (f64, f64),
) -> (String, String) {
    use crate::curve_face::{CrossWhy, MeetingKind, OnSpan};
    use crate::curve_pair::MeetFault;
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let span = Span::new(&carrier, span);
    let mut extents = String::new();
    let verdict = match crate::curve_face::cross(&span, surface, band) {
        Ok(found) => {
            let mut v = "ok:".to_owned();
            for m in &found.meetings {
                let on = match m.on_span {
                    OnSpan::Inside => "inside".to_owned(),
                    OnSpan::End(e) => format!("end({e:?})"),
                    OnSpan::Joined { end, .. } => format!("joined({end:?})"),
                };
                let kind = match m.kind {
                    MeetingKind::Cross => "cross",
                    MeetingKind::Touch { .. } => "touch",
                };
                v += &format!("{on}/{kind};");
            }
            v
        }
        Err(refusal) => {
            let mut v = format!("refused:found={};", refusal.found.len());
            for w in &refusal.windows {
                let why = match w.why {
                    CrossWhy::Method { door, fault } => {
                        let fault = match fault {
                            MeetFault::Escalated(_) => "Escalated".to_owned(),
                            MeetFault::Touch(_) => "Touch".to_owned(),
                            MeetFault::Unsettled(u) => format!("Unsettled::{u:?}"),
                            other => format!("{other:?}").chars().take(24).collect(),
                        };
                        format!("{door:?}/{fault}")
                    }
                    other => format!("{other:?}").chars().take(16).collect(),
                };
                v += &format!("{why};");
                extents += &format!("{:?}..{:?};", b(w.window.0).0, b(w.window.1).1);
            }
            v
        }
    };
    (verdict, extents)
}

/// **`cross`'s verdict on every probe span**, one line each, for a
/// differential of the head against its base (`V` lines: the verdict;
/// `W` lines: the windows' extents).
#[test]
fn review_cross_dump() {
    let point = |x: f64| Interval::from_bounds(x, x);
    let lift = |x: f64| Dual64::new(x, 0.37 + x);
    for (_, fx) in fixtures() {
        let Some(root) = exact_root(&fx) else {
            continue;
        };
        for zero in ZEROS {
            let band = Band::linear_at(Tol::witness(), zero).unwrap();
            for at_start in [true, false] {
                for end in ends(&fx, root, at_start, zero) {
                    let span = if at_start { (end, 1.0) } else { (0.0, end) };
                    if !(span.0 < span.1) {
                        continue;
                    }
                    let lines = [
                        ("f64", cross_lines(&fx.net, &fx.surface, span, band, &|x| (x, x))),
                        (
                            "interval",
                            cross_lines(
                                &fx.net.map_scalar(point),
                                &fx.surface.map_scalar(geom_core::lift::Stated(&point)),
                                (point(span.0), point(span.1)),
                                band,
                                &|x| (x.lo(), x.hi()),
                            ),
                        ),
                        (
                            "dual",
                            cross_lines(
                                &fx.net.map_scalar(lift),
                                &fx.surface.map_scalar(geom_core::lift::Stated(&lift)),
                                (lift(span.0), lift(span.1)),
                                band,
                                &|x| (x.value, x.value),
                            ),
                        ),
                    ];
                    for (scalar, (v, w)) in lines {
                        let key = format!("{}|{zero:e}|{scalar}|{at_start}|{end:?}", fx.label);
                        println!("V|{key}|{v}");
                        println!("W|{key}|{w}");
                    }
                }
            }
        }
    }
}

fn hits() -> String {
    b"abcdefh"
        .iter()
        .map(|&c| {
            format!(
                "{}={} ",
                char::from(c),
                super::walk::REVIEW_HITS[usize::from(c)].load(std::sync::atomic::Ordering::Relaxed)
            )
        })
        .collect()
}

/// **Which end-window sites the PR's own row reaches**: its eighty
/// starts at its three bands, at `f64` as it reads them, then at all
/// three scalars. Sites: a `past_the_end` `ROOT_ON` gap, b tangency, c
/// reach gap, d `near_end` steep gap, e `settle` crease at an end, f
/// `settle` `ROOT_ON` gap at an end, h the interval arm's end.
#[test]
fn review_sites_the_prs_row_reaches() {
    let fx = straight(
        "torus",
        (100.0, 0.1),
        1e-2,
        3,
        0.05,
        0.37,
        Point3::new(0.13, -0.27, 0.41),
    );
    println!("SITES|before|{}", hits());
    for zero in ZEROS {
        let band = Band::linear_at(Tol::witness(), zero).unwrap();
        for k in -40..40 {
            walk(&fx.net, &fx.surface, (stepped(0.37, k), 1.0), band, &|x| (x, x));
        }
        println!("SITES|f64 through eps={zero:e}|{}", hits());
    }
    for zero in ZEROS {
        let band = Band::linear_at(Tol::witness(), zero).unwrap();
        for k in -40..40 {
            answers(&fx, (stepped(0.37, k), 1.0), band);
        }
        println!("SITES|all scalars through eps={zero:e}|{}", hits());
    }
}

/// `window_at_an_end`, copied so the base (where it is topo's) runs the
/// same reading.
fn review_window_at_an_end(
    span: &Span<'_, f64>,
    w: &crate::curve_face::Undecided<f64, crate::curve_face::CrossWhy>,
    band: Band,
) -> bool {
    use crate::curve_face::{CrossWhy, Door};
    use crate::curve_pair::{MeetFault, Place};
    let CrossWhy::Method { door, fault } = w.why else {
        return false;
    };
    if !matches!(
        fault,
        MeetFault::Escalated(_) | MeetFault::Unsettled(crate::roots::Unsettled::Tangency)
    ) {
        return false;
    }
    let centre = geom::mid_param(w.window.0, w.window.1);
    let read: &[f64] = match door {
        Door::PlaneCrossing => &[centre],
        Door::SplineComposite => &[w.window.0, centre, w.window.1],
        _ => return false,
    };
    let mut end = None;
    read.iter().all(|&t| match span.place_param(t, band) {
        Ok(Place::Inside | Place::Past) => false,
        Ok(Place::End(which)) => *end.get_or_insert(which) == which,
        Err(_) => true,
    })
}

/// **What a reader that holds the end's record reads of each refusal**
/// (`edge_roots`' rule: every window at an end reads `found` as the
/// answer), at `f64`, one line per refused span, for the differential.
#[test]
fn review_reader_dump() {
    let mut all: Vec<(&'static str, Fx)> = fixtures();
    for (kind, size) in [("plane", (0.0, 0.0)), ("torus", (100.0, 0.1))] {
        for sin in [0.7, 1e-2] {
            for delta in [0.0, 1e-13, -1e-13, 3e-10, -3e-10] {
                all.push(("knotted", knotted(kind, size, sin, delta)));
            }
        }
    }
    for (family, fx) in all {
        let Some(root) = exact_root(&fx) else {
            continue;
        };
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(fx.net.clone()));
        for zero in ZEROS {
            let band = Band::linear_at(Tol::witness(), zero).unwrap();
            for at_start in [true, false] {
                for end in ends(&fx, root, at_start, zero) {
                    let params = if at_start { (end, 1.0) } else { (0.0, end) };
                    if !(params.0 < params.1) {
                        continue;
                    }
                    let span = Span::new(&carrier, params);
                    let inside = if at_start {
                        end <= root.0
                    } else {
                        root.1 <= end
                    };
                    let chord = (fx.net.eval(root.0) - fx.net.eval(end)).norm() / zero;
                    let key = format!(
                        "{family}|{}|{zero:e}|{at_start}|{end:?}|root_inside={inside}|chord_bands={chord:.3}",
                        fx.label
                    );
                    match crate::curve_face::cross(&span, &fx.surface, band) {
                        Ok(found) => println!("R|{key}|ok:{}", found.meetings.len()),
                        Err(refusal) => {
                            let at_end = refusal
                                .windows
                                .iter()
                                .all(|w| review_window_at_an_end(&span, w, band));
                            println!(
                                "R|{key}|refused:found={}:{}",
                                refusal.found.len(),
                                if at_end { "READ-AS-THE-ENDS" } else { "typed" }
                            );
                        }
                    }
                }
            }
        }
    }
}

/// **Three more refused ends, each window holding the oracle's root**:
/// one per site of the walk the PR's own row does not reach. Each is red
/// where its site's window is the end alone (`REVIEW_MUTANT=a`, `b`,
/// `f`), and green at `e84f3d669`.
///
/// - `past_the_end`, the end's `ROOT_ON` in the gap: a 1 km cylinder at
///   the sine `10⁻⁴`, far from the origin, at `2·10⁻¹³`;
/// - `past_the_end`, a tangency: the ring of 100 × 0.1 at the sine
///   `10⁻³`, at `10⁻¹²`;
/// - `settle`, an end's `ROOT_ON` in the gap: a 1 km cylinder at the
///   sine `10⁻²`, far from the origin, at `2·10⁻¹³`, the root eleven
///   bands inside the span.
#[test]
fn review_pin_a_refused_ends_window_holds_its_root_at_three_more_sites() {
    let far = Point3::new(613.0, -527.0, 441.0);
    let near = Point3::new(0.13, -0.27, 0.41);
    for (site, fx, zero, start) in [
        (
            "past_the_end ROOT_ON gap",
            straight("cylinder", (1000.0, 0.0), 1e-4, 3, 0.0005, 0.37, far),
            2e-13,
            0.369_995_985_076_832,
        ),
        (
            "past_the_end tangency",
            straight("torus", (100.0, 0.1), 1e-3, 3, 0.005, 0.37, near),
            1e-12,
            0.369_999_999_877_151_54,
        ),
        (
            "settle ROOT_ON gap",
            straight("cylinder", (1000.0, 0.0), 1e-2, 3, 0.05, 0.37, far),
            2e-13,
            0.369_999_999_817_024_25,
        ),
    ] {
        let root = exact_root(&fx).unwrap();
        assert!(start < root.0, "{site}: the span holds the root");
        let band = Band::linear_at(Tol::witness(), zero).unwrap();
        let a = walk(&fx.net, &fx.surface, (start, 1.0), band, &|x| (x, x));
        assert!(!a.windows.is_empty(), "{site}: the end refuses, the row's mode");
        for (window, fault) in &a.windows {
            assert!(
                holds(*window, root),
                "{site}: the window {window:?} ({fault}) misses the root {root:?}"
            );
        }
    }
}

/// **What `carrier_distance::departure` reads from a refused start**: the
/// fifth reader of a refusal window's extent (a tangency window whose
/// near end is in band of the span's end is the end's meeting, and the
/// stretch starts past its far end). Printed for the differential.
#[test]
fn review_departure_dump() {
    use crate::curve_face::carrier_distance::departure;
    use crate::curve_pair::SpanEnd;
    let far = Point3::new(613.0, -527.0, 441.0);
    let near = Point3::new(0.13, -0.27, 0.41);
    let mut all = vec![
        straight("cylinder", (1000.0, 0.0), 1e-4, 3, 0.0005, 0.37, far),
        straight("cylinder", (1000.0, 0.0), 1e-2, 3, 0.05, 0.37, far),
    ];
    for sin in [1e-2, 1e-3, 1e-4, 1e-5] {
        all.push(straight("torus", (100.0, 0.1), sin, 3, 0.05 * sin / 1e-2, 0.37, near));
        all.push(straight("sphere", (50.0, 0.0), sin, 3, 0.2 * sin / 1e-2, 0.37, near));
    }
    for fx in all {
        let Some(root) = exact_root(&fx) else {
            continue;
        };
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(fx.net.clone()));
        // The oracle's side of the surface well past the root, as the
        // residual's sign.
        let past = exact_side(&fx.net, &fx.surface, (root.1 + 0.1).min(1.0));
        for zero in ZEROS {
            let band = Band::linear_at(Tol::witness(), zero).unwrap();
            for end in ends(&fx, root, true, zero) {
                if !(end < 0.9) {
                    continue;
                }
                let span = Span::new(&carrier, (end, 1.0));
                let refused = crate::curve_face::cross(&span, &fx.surface, band)
                    .err()
                    .map(|r| {
                        r.windows
                            .iter()
                            .map(|w| format!("{:?}", w.why).chars().take(60).collect::<String>())
                            .collect::<Vec<_>>()
                            .join(";")
                    });
                let Some(refused) = refused else {
                    continue;
                };
                let got = departure(&span, SpanEnd::Start, &fx.surface, band);
                let got = match got {
                    Ok(leaves) => format!("{leaves:?}"),
                    Err(e) => format!("refused:{}", format!("{e:?}").chars().take(24).collect::<String>()),
                };
                println!(
                    "D|{}|{zero:e}|{end:?}|oracle side past the root={past}|{got}|{refused}",
                    fx.label
                );
            }
        }
    }
}
