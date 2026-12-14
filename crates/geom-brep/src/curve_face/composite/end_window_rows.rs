//! **A refused span end's window holds the root it refuses**: a span
//! that starts a float step or a few from a thin ring's crossing, at a
//! band where the end's reading cannot place the meeting, refuses it
//! with a window that holds the root the exact oracle places inside the
//! span, and no root of the span is lost.
//!
//! The oracle is the surface's residual at the carrier's point in exact
//! rational arithmetic on the model's `f64` data
//! ([`super::enclosure_rows::exact_side`]), its sign change closed on
//! adjacent `f64` parameters.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use super::enclosure_rows::exact_side;
use crate::curve_face::Held;
use crate::curve_pair::Span;

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/composite.rs",
    "crates/geom-brep/src/curve_face/composite/",
    "crates/geom-brep/src/curve_face/cross.rs",
];

/// The thin ring's crossing near `t = 0.37`, as the oracle closes it:
/// `9.7·10⁻¹²` of parameter, `4.9·10⁻¹³` of arc, past `0.37`. topo's
/// `splitting::classify` `end_window_rows` reads the same carrier against
/// this pin.
const ROOT: (f64, f64) = (0.370_000_000_009_704_34, 0.370_000_000_009_704_4);

/// The carrier's length: a straight cubic, so its speed is constant.
const LEN: f64 = 0.05;

/// The bands the rows read at: the CI's rows and review r1's finest.
const ZEROS: [f64; 3] = [1e-9, 1e-12, 2e-13];

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v * (1.0 / v.norm())
}

/// Review r1's `ulp-start torus` carrier: a cubic Bézier that is the
/// straight segment `LEN` long through a ring of 100 × 0.1 at the sine
/// `10⁻²`, the ring's surface built through its point at `t = 0.37`.
fn thin_ring() -> (NurbsCurve3<f64>, Surface<f64>) {
    let (major, minor, sin, t_star) = (100.0, 0.1, 1e-2, 0.37);
    let q = Point3::new(0.13, -0.27, 0.41);
    let d = unit(Vec3::new(0.61, 0.33, -0.2));
    let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
    let n = unit(d * sin + side * (1.0f64 - sin * sin).sqrt());
    let across = unit(n.cross(Vec3::unit_z()));
    let ring = Surface::Torus {
        frame: geom::Frame::new(q - n * (major + minor), across, n),
        ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
    };
    let (a, b) = (q - d * (t_star * LEN), q + d * ((1.0 - t_star) * LEN));
    let control = (0..=3)
        .map(|i| a + (b - a) * (f64::from(i) / 3.0))
        .collect();
    let net = NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
        control,
        vec![1.0; 4],
    )
    .unwrap();
    (net, ring)
}

/// The exact root on `(lo, hi)`, closed on adjacent `f64`s.
fn exact_root(
    net: &NurbsCurve3<f64>,
    s: &Surface<f64>,
    (mut lo, mut hi): (f64, f64),
) -> (f64, f64) {
    let below = exact_side(net, s, lo);
    assert!(
        below != 0 && below == -exact_side(net, s, hi),
        "the oracle's sides at {lo} and {hi} change"
    );
    loop {
        let m = 0.5 * (lo + hi);
        if !(lo < m && m < hi) {
            return (lo, hi);
        }
        match exact_side(net, s, m) {
            0 => return (m, m),
            side if side == below => lo = m,
            _ => hi = m,
        }
    }
}

/// The eighty float steps about `0.37`, review r1's forty `ulp-start`
/// starts among them.
fn steps() -> impl Iterator<Item = f64> {
    let mut t = 0.37f64;
    for _ in 0..40 {
        t = t.next_down();
    }
    (0..80).map(move |_| {
        let here = t;
        t = t.next_up();
        here
    })
}

/// Whether `(lo, hi)` holds the exact root `root`.
fn holds((lo, hi): (f64, f64), root: (f64, f64)) -> bool {
    lo <= root.0 && root.1 <= hi
}

/// **Every refusal on a span that starts a few float steps short of the
/// crossing holds the exact root, and the root is never lost**: each
/// window the walk reports holds it, each root it proposes is a crossing
/// whose bracket holds it or the start's meeting within the band of it,
/// and one of the two answers it. At `2·10⁻¹³` the root stands 2.4 bands
/// inside every such span and the start's reading refuses on most of
/// them (the continuation's chord falls in the band's gap). Red where a
/// refused end's window is the end alone.
#[test]
fn a_refused_start_holds_the_crossing_inside_the_span() {
    let (net, ring) = thin_ring();
    assert_eq!(
        exact_root(&net, &ring, (0.369, 0.371)),
        ROOT,
        "the oracle's root"
    );
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    for zero in ZEROS {
        let band = Band::linear_at(Tol::witness(), zero).unwrap();
        let mut refused = 0;
        for t0 in steps() {
            assert!(t0 < ROOT.0, "the span from {t0} holds the root");
            let walked = super::method(&Span::new(&carrier, (t0, 1.0)), &ring, band);
            for (window, fault) in &walked.windows {
                assert!(
                    holds(*window, ROOT),
                    "ε {zero:e}, start {t0}: the window {window:?} ({fault:?}) misses the root \
                     {ROOT:?}"
                );
            }
            refused += walked.windows.len();
            for (t, held) in walked.roots.iter().zip(&walked.held) {
                let Held::Composite(bracket) = held else {
                    panic!("the walk holds its roots by brackets");
                };
                let within = (ROOT.0 - t).abs() * LEN <= zero;
                assert!(
                    holds(bracket.ends(), ROOT) || (*t == t0 && within),
                    "ε {zero:e}, start {t0}: the root {t} (bracket {:?}) is not the crossing's",
                    bracket.ends()
                );
            }
            assert!(
                !walked.roots.is_empty() || !walked.windows.is_empty(),
                "ε {zero:e}, start {t0}: the crossing is neither read nor refused"
            );
        }
        // Review r1 measured three refusals at this band.
        if zero == 2e-13 {
            assert!(
                refused >= 3,
                "ε {zero:e}: {refused} refusals, the row's mode"
            );
        }
    }
}
