//! **The ring composite's windows** ([`crate::curve_face::cross()`]'s
//! refusal on a spline span against an analytic face): a piece the walk
//! cannot settle, a knot it cannot read and a meeting at a crease are
//! each a window over a proper part of the span, the walk reading on
//! past it.
//!
//! The oracle is a dense sample of the carrier's own distance from the
//! plane, `(C(t) − o)·n` on `NurbsCurve3::eval`, with roots closed by
//! bisection on that sample: none of the walk's Bernstein rows, cuts or
//! brackets.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_precision_loss
)]

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Vec3};
use test_utils::fuzz;

use crate::curve_face::{CrossRefusal, CrossWhy, Crossings, Door, OnSpan, cross};
use crate::curve_pair::{MeetFault, Span, SpanEnd};
use crate::roots::Unsettled;

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/composite.rs",
    "crates/geom-brep/src/curve_face/composite/",
    "crates/geom-brep/src/curve_face/cross.rs",
];

const ZERO: f64 = 1e-9;
/// The samples of a dense reading over one stretch.
const SAMPLES: usize = 20_000;
/// The fuzzer's, per stretch and case.
const FUZZ_SAMPLES: usize = 3_000;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

/// A plane through `o` with unit normal along `n`.
#[derive(Clone, Copy)]
struct Tilted {
    o: Point3<f64>,
    n: Vec3<f64>,
}

impl Tilted {
    fn new(o: Point3<f64>, n: Vec3<f64>) -> Self {
        Self { o, n: n / n.norm() }
    }

    /// The same plane moved `by` along its normal.
    fn raised(self, by: f64) -> Self {
        Self {
            o: self.o + self.n * by,
            n: self.n,
        }
    }

    fn surface(self) -> Surface<f64> {
        let across = self.n.cross(Vec3::new(0.3, 1.0, -0.2));
        Surface::Plane {
            frame: geom::Frame::new(self.o, self.n, across / across.norm()),
        }
    }

    /// The oracle's distance: the carrier's point against the plane.
    fn dist(self, net: &NurbsCurve3<f64>, t: f64) -> f64 {
        (net.eval(t) - self.o).dot(self.n)
    }
}

fn spline(degree: usize, knots: &[f64], points: &[[f64; 3]]) -> NurbsCurve3<f64> {
    let kv = KnotVector::clamped(knots.to_vec(), degree).unwrap();
    let control = points
        .iter()
        .map(|&[x, y, z]| Point3::new(x, y, z))
        .collect();
    NurbsCurve3::new(kv, control, vec![1.0; points.len()]).unwrap()
}

/// A dense reading's stretch and its sample count.
type Dense = ((f64, f64), usize);

fn sample((span, n): Dense, k: usize) -> f64 {
    span.0 + (span.1 - span.0) * k as f64 / n as f64
}

/// The least distance over `span`, by the dense sample then a ternary
/// search about its least sample.
fn least(plane: Tilted, net: &NurbsCurve3<f64>, span: Dense) -> (f64, f64) {
    let k = (0..=span.1)
        .min_by(|&i, &j| {
            plane
                .dist(net, sample(span, i))
                .total_cmp(&plane.dist(net, sample(span, j)))
        })
        .unwrap();
    let (mut lo, mut hi) = (
        sample(span, k.saturating_sub(1)),
        sample(span, (k + 1).min(span.1)),
    );
    for _ in 0..200 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if plane.dist(net, a) < plane.dist(net, b) {
            hi = b;
        } else {
            lo = a;
        }
    }
    let t = 0.5 * (lo + hi);
    (t, plane.dist(net, t))
}

/// The oracle's sign changes over `span`: each closed by bisection on the
/// distance between two samples clear of the plane.
fn sign_changes(plane: Tilted, net: &NurbsCurve3<f64>, span: Dense, clear: f64) -> Vec<f64> {
    (0..span.1)
        .filter_map(|k| {
            let (mut a, mut b) = (sample(span, k), sample(span, k + 1));
            let (da, db) = (plane.dist(net, a), plane.dist(net, b));
            if !(da.abs() > clear && db.abs() > clear && (da > 0.0) != (db > 0.0)) {
                return None;
            }
            for _ in 0..80 {
                let m = 0.5 * (a + b);
                if (plane.dist(net, m) > 0.0) == (da > 0.0) {
                    a = m;
                } else {
                    b = m;
                }
            }
            Some(0.5 * (a + b))
        })
        .collect()
}

/// The oracle's one crossing between `a` and `b`, the distance there on
/// opposite sides: by bisection on the distance.
fn root_between(plane: Tilted, net: &NurbsCurve3<f64>, (mut a, mut b): (f64, f64)) -> f64 {
    let rising = plane.dist(net, a) < 0.0;
    assert!(rising != (plane.dist(net, b) < 0.0), "opposite sides");
    for _ in 0..80 {
        let m = 0.5 * (a + b);
        if (plane.dist(net, m) < 0.0) == rising {
            a = m;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

/// The oracle's samples within `within` of the plane.
fn near(plane: Tilted, net: &NurbsCurve3<f64>, span: Dense, within: f64) -> Vec<f64> {
    (0..=span.1)
        .map(|k| sample(span, k))
        .filter(|&t| plane.dist(net, t).abs() <= within)
        .collect()
}

fn answer(
    net: &NurbsCurve3<f64>,
    span: (f64, f64),
    plane: Tilted,
    band: Band,
) -> Result<Crossings<f64>, CrossRefusal<f64>> {
    let carrier = Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    cross(&Span::new(&carrier, span), &plane.surface(), band)
}

fn inside(meetings: &[crate::curve_face::Meeting<f64>]) -> Vec<f64> {
    meetings
        .iter()
        .filter_map(|m| match m.on_span {
            OnSpan::Inside => Some(m.place.value()),
            OnSpan::End(_) | OnSpan::Joined { .. } => None,
        })
        .collect()
}

fn composite_fault(why: CrossWhy) -> MeetFault {
    match why {
        CrossWhy::Method {
            door: Door::SplineComposite,
            fault,
        } => fault,
        why => panic!("the arm's windows are its method's: {why:?}"),
    }
}

/// A quadratic B-spline on three knot spans, off every symmetry: it rises
/// through the plane on its first span and dips to its least height at
/// `t ≈ 2.44` on its third.
fn rise_then_dip() -> NurbsCurve3<f64> {
    spline(
        2,
        &[0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0],
        &[
            [0.0, 0.0, -1.0],
            [0.3, 0.2, 0.7],
            [1.1, -0.1, 1.3],
            [1.6, 0.3, 0.2],
            [2.5, 0.0, 0.9],
        ],
    )
}

fn leaning() -> Tilted {
    Tilted::new(Point3::new(0.2, -0.1, 0.0), Vec3::new(0.1, -0.2, 1.0))
}

/// A crossing on one knot span and a pass a tenth of the zero band above
/// the plane on another: the crossing is found, and the pass is one
/// window over a hundredth of a knot span that holds every sample within
/// the band's escalation of the plane.
#[test]
fn an_in_band_pass_is_a_local_window_and_the_crossing_beside_it_is_found() {
    let net = rise_then_dip();
    let span = (0.0, 3.0);
    let (at, low) = least(leaning(), &net, ((2.0, 3.0), SAMPLES));
    let plane = leaning().raised(low - 0.1 * ZERO);
    let roots = sign_changes(plane, &net, (span, SAMPLES), 100.0 * ZERO);
    assert_eq!(roots.len(), 1, "the oracle's crossings: {roots:?}");
    let refusal = answer(&net, span, plane, band()).expect_err("an in-band pass refuses");
    let found = inside(&refusal.found);
    assert_eq!(found.len(), 1, "the crossing outside the window: {found:?}");
    assert!(
        plane.dist(&net, found[0]).abs() <= ZERO && (found[0] - roots[0]).abs() < 1e-6,
        "found {found:?}, the oracle's {roots:?}"
    );
    let [w] = &refusal.windows[..] else {
        panic!("one window: {:?}", refusal.windows);
    };
    assert!(
        matches!(
            composite_fault(w.why),
            MeetFault::Touch(_) | MeetFault::Unsettled(Unsettled::Tangency)
        ),
        "{:?}",
        w.why
    );
    let (lo, hi) = w.window;
    assert!(
        2.0 < lo && lo < at && at < hi && hi < 3.0 && hi - lo < 0.01,
        "a window about the dip at {at}: {:?}",
        w.window
    );
    let about = ((at - 0.01, at + 0.01), SAMPLES);
    let in_band = near(plane, &net, about, band().escalate());
    assert!(
        in_band.len() > 100 && in_band.len() < SAMPLES / 2,
        "the sample resolves the pass: {}",
        in_band.len()
    );
    for t in in_band {
        assert!(
            lo <= t && t <= hi,
            "t {t} is within the band's escalation of the plane, outside {:?}",
            w.window
        );
    }
}

/// A carrier whose least height, a tenth of the zero band above the
/// plane, falls a millionth of a knot span past a knot: the piece before
/// the knot ends within the band and nothing after it reads it. Its run
/// at the knot is in the window: every sample within the band's
/// escalation, before the knot as after it, lies in it.
#[test]
fn a_pass_beside_a_knot_holds_the_run_before_the_knot() {
    let eta = 2e-6;
    let net = spline(
        2,
        &[0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0],
        &[
            [0.0, 0.1, 1.4],
            [0.4, -0.2, 1.1],
            [1.0, 0.2, 0.5],
            [1.7, 0.0, 0.5 - eta],
            [2.2, 0.1, 1.3],
        ],
    );
    let flat = Tilted::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let span = (0.0, 3.0);
    let (at, low) = least(flat, &net, (span, SAMPLES));
    assert!(
        2.0 < at && at < 2.0 + 1e-5,
        "the least height just past the knot: {at}"
    );
    let plane = flat.raised(low - 0.1 * ZERO);
    let refusal = answer(&net, span, plane, band()).expect_err("an in-band pass refuses");
    assert!(
        refusal.found.is_empty() && refusal.windows.iter().all(|w| w.why.fault().is_none()),
        "{refusal:?}"
    );
    let in_band = near(plane, &net, ((1.99, 2.01), SAMPLES), band().escalate());
    let before = in_band.iter().filter(|&&t| t < 2.0).count();
    assert!(
        before > 10 && in_band.len() > before + 10,
        "the pass spans the knot: {before} of {}",
        in_band.len()
    );
    for t in in_band {
        assert!(
            refusal
                .windows
                .iter()
                .any(|w| w.window.0 <= t && t <= w.window.1),
            "t {t} is within the band's escalation, outside {:?}",
            refusal.windows
        );
    }
    let (lo, hi) = (
        refusal.windows[0].window.0,
        refusal.windows[refusal.windows.len() - 1].window.1,
    );
    assert!(
        1.9 < lo && hi < 2.1,
        "windows about the knot: {:?}",
        refusal.windows
    );
}

/// `(t − a)³`, `a = 0.37`, through the plane: one crossing, flat for a
/// thousandth of the span about it, which no piece settles. The ends
/// stand on opposite sides and no crossing is found, which is no
/// contradiction while a window is open: the answer is that window, and
/// no fault.
#[test]
fn a_flat_crossing_is_a_window_and_no_parity_fault() {
    let a = 0.37_f64;
    let b = 1.0 - a;
    let heights = [-a * a * a, a * a * b, -a * b * b, b * b * b];
    let points: Vec<[f64; 3]> = heights
        .iter()
        .enumerate()
        .map(|(i, &z)| [i as f64 / 3.0, 0.05 * (i as f64) * (i as f64), z])
        .collect();
    let net = spline(3, &[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], &points);
    let plane = Tilted::new(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
    let span = (0.0, 1.0);
    let root = root_between(plane, &net, span);
    assert!((root - a).abs() < 1e-4, "the crossing at {a}: {root}");
    let refusal = answer(&net, span, plane, band()).expect_err("a flat crossing refuses");
    assert!(
        refusal.windows.iter().all(|w| w.why.fault().is_none()),
        "no fault: {:?}",
        refusal.windows
    );
    assert!(refusal.found.is_empty(), "{:?}", refusal.found);
    let (lo, hi) = (
        refusal.windows[0].window.0,
        refusal.windows[refusal.windows.len() - 1].window.1,
    );
    assert!(
        0.3 < lo && lo < root && root < hi && hi < 0.45,
        "windows about the crossing at {root}: {:?}",
        refusal.windows
    );
    let in_band = near(
        plane,
        &net,
        ((a - 0.02, a + 0.02), SAMPLES),
        band().escalate(),
    );
    assert!(in_band.len() > 100 && in_band.len() < SAMPLES / 2);
    for t in in_band {
        assert!(
            refusal
                .windows
                .iter()
                .any(|w| w.window.0 <= t && t <= w.window.1),
            "t {t} is within the band's escalation, outside {:?}",
            refusal.windows
        );
    }
}

/// A crossing on a crease and one a knot span away: the crossing away is
/// found, and the one on the crease is a window about the crease, a
/// millionth of the span at most.
#[test]
fn a_crossing_on_a_crease_is_a_window_about_the_crease() {
    let net = spline(
        2,
        &[0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0],
        &[
            [0.0, 0.0, -1.0],
            [0.4, 0.1, -0.5],
            [1.0, 0.3, 0.0],
            [1.3, 0.2, 0.8],
            [2.1, 0.0, -0.6],
        ],
    );
    let plane = Tilted::new(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
    let span = (0.0, 2.0);
    assert!(
        plane.dist(&net, 1.0).abs() < 1e-15
            && plane.dist(&net, 0.999) < 0.0
            && plane.dist(&net, 1.001) > 0.0,
        "the carrier crosses at its crease"
    );
    let away = root_between(plane, &net, (1.5, 2.0));
    let refusal = answer(&net, span, plane, band()).expect_err("a crossing on a crease refuses");
    let found = inside(&refusal.found);
    assert!(
        matches!(found[..], [t] if (t - away).abs() < 1e-6),
        "found {found:?}, the oracle's {away}"
    );
    let [w] = &refusal.windows[..] else {
        panic!("one window: {:?}", refusal.windows);
    };
    assert!(
        matches!(
            composite_fault(w.why),
            MeetFault::Unsettled(Unsettled::Crease)
        ),
        "{:?}",
        w.why
    );
    assert!(
        w.window.0 <= 1.0 && 1.0 <= w.window.1 && w.window.1 - w.window.0 < 2e-6,
        "{:?}",
        w.window
    );
}

/// **A carrier that comes down on the plane at a grazing slope, and ends
/// a little short of it, meets it at that end**: one meeting, the end's,
/// and no window. The carrier is within the zero band far past the
/// escalation's reach of the end, and that whole run is the end's.
#[test]
fn a_grazing_run_short_of_the_plane_is_its_ends_meeting() {
    let (off, slope) = (0.13 * ZERO, 0.02);
    for (end, at) in [(SpanEnd::Start, 0.0), (SpanEnd::Stop, 1.0)] {
        let height = |x: f64| off + slope * (x - at).abs();
        let net = spline(
            3,
            &[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].map(|x| [x, 0.0, height(x)]),
        );
        let plane = Tilted::new(Point3::origin(), Vec3::unit_z());
        let far = (at - 0.8 * ZERO / slope).abs();
        assert!(plane.dist(&net, far) < ZERO);
        assert!((net.eval(far) - net.eval(at)).norm() > 2.0 * band().escalate());
        let found = answer(&net, (0.0, 1.0), plane, band())
            .expect("no window")
            .meetings;
        let ends: Vec<_> = found.iter().map(|m| m.on_span.end()).collect();
        assert_eq!(ends, [Some(end)], "{found:?}");
    }
}

/// A clamped cubic over `[0, 1]` on `n` control points, `x` rising and
/// `y`, `z` drawn within `scale`.
fn random_carrier(rng: &mut fuzz::Rng, n: usize, scale: f64) -> NurbsCurve3<f64> {
    let p = 3;
    let mut knots = vec![0.0; p + 1];
    knots.extend((1..n - p).map(|k| k as f64 / (n - p) as f64));
    knots.extend([1.0; 4]);
    let points: Vec<[f64; 3]> = (0..n)
        .map(|i| {
            [
                i as f64 / (n - 1) as f64,
                rng.range(-scale, scale),
                rng.range(-scale, scale),
            ]
        })
        .collect();
    spline(p, &knots, &points)
}

/// W1–W4 on random spans, each against a plane moved to pass a random
/// share of the band from one of the carrier's own height extremes (a
/// near pass, a shallow double crossing, or a clean crossing), read
/// against the dense oracle:
///
/// - every oracle sign change outside every window is a found meeting,
///   and no found meeting lies in a window (W1);
/// - every sample within the zero band of the plane lies in a window, or
///   by a found crossing, or on the run, within the zero band throughout,
///   from an end that is found as a meeting (W2);
/// - each window lies on the span, and they ascend apart (W3, W4);
/// - no window is a fault.
#[test]
fn random_near_passes_answer_windows_that_hold_what_the_walk_did_not_read() {
    let mut rng = fuzz::start("ring composite windows");
    let cases = fuzz::scaled(10);
    let (mut windowed, mut local, mut bad) = (0, 0, Vec::new());
    for case in 0..cases {
        let eps = [1e-6, 1e-9][rng.below(2)];
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let count = 5 + rng.below(4);
        let net = random_carrier(&mut rng, count, 0.4);
        let span = (0.0, 1.0);
        let n = Vec3::new(rng.range(-0.3, 0.3), rng.range(-0.3, 0.3), 1.0);
        let base = Tilted::new(Point3::new(0.0, 0.0, 0.0), n);
        let (at, low) = least(base, &net, (span, FUZZ_SAMPLES));
        // From half a band past the extreme (a shallow double crossing) to
        // twenty bands short of it (clear), and a plane through the
        // carrier's middle heights one case in four.
        let offset = if rng.below(4) == 0 {
            rng.range(0.05, 0.3)
        } else {
            eps * rng.range(-20.0, 0.5)
        };
        let plane = base.raised(low + offset);
        let label = format!("case {case} eps {eps:e} offset {offset:e}");
        let (found, windows) = match answer(&net, span, plane, band) {
            Ok(found) => (found.meetings, Vec::new()),
            Err(refusal) => (refusal.found, refusal.windows),
        };
        if let Some(w) = windows.iter().find(|w| w.why.fault().is_some()) {
            bad.push(format!("{label}: a fault window {w:?}"));
            continue;
        }
        if !windows.is_empty() {
            windowed += 1;
            if windows.iter().all(|w| w.window.1 - w.window.0 < 0.5) {
                local += 1;
            }
        }
        let in_window = |t: f64| windows.iter().any(|w| w.window.0 <= t && t <= w.window.1);
        let ts = inside(&found);
        // An end's meeting stands for the carrier's run from the end, as far
        // as every point of it lies within the zero band: at a grazing slope
        // that is many bands of arc.
        let by_end = |t: f64| {
            found.iter().filter_map(|m| m.on_span.end()).any(|end| {
                let at = if end == SpanEnd::Start {
                    span.0
                } else {
                    span.1
                };
                (0..=FUZZ_SAMPLES).all(|k| {
                    let along = sample(((t.min(at), t.max(at)), FUZZ_SAMPLES), k);
                    plane.dist(&net, along).abs() <= band.zero()
                })
            })
        };
        let by_found = |t: f64, within: f64| {
            ts.iter()
                .any(|&f| (net.eval(t) - net.eval(f)).norm() <= within)
        };
        for root in sign_changes(plane, &net, (span, FUZZ_SAMPLES), 100.0 * band.escalate()) {
            if !in_window(root) && !by_found(root, 10.0 * band.escalate()) {
                bad.push(format!(
                    "{label}: the crossing at {root} is in no window and not found ({ts:?}, {windows:?})"
                ));
            }
        }
        for &t in &ts {
            if in_window(t) {
                bad.push(format!("{label}: found {t} lies in a window {windows:?}"));
            }
            if plane.dist(&net, t).abs() > band.escalate() {
                bad.push(format!("{label}: found {t} is off the plane"));
            }
        }
        // A point within the zero band lies within its distance over the
        // crossing's sine of a crossing: a found crossing accounts for the
        // samples a thousand bands about it.
        let about = (
            ((at - 0.01).max(span.0), (at + 0.01).min(span.1)),
            FUZZ_SAMPLES,
        );
        for t in near(plane, &net, about, band.zero()) {
            if !in_window(t) && !by_found(t, 1e3 * band.escalate()) && !by_end(t) {
                bad.push(format!(
                    "{label}: t {t} within the zero band is in no window ({ts:?}, {windows:?})"
                ));
                break;
            }
        }
        for pair in windows.windows(2) {
            if pair[0].window.1 >= pair[1].window.0 {
                bad.push(format!("{label}: windows not apart {windows:?}"));
            }
        }
        if windows
            .iter()
            .any(|w| !(span.0 <= w.window.0 && w.window.0 < w.window.1 && w.window.1 <= span.1))
        {
            bad.push(format!("{label}: a window off the span {windows:?}"));
        }
    }
    assert!(
        bad.is_empty(),
        "{} wrong ({}):\n{}",
        bad.len(),
        fuzz::replay(),
        bad.iter().take(6).cloned().collect::<Vec<_>>().join("\n")
    );
    // Anti-vacuity is the static rows': this only reports the mix.
    println!(
        "{windowed} of {cases} cases answered windows, {local} of them all local ({})",
        fuzz::replay()
    );
}
