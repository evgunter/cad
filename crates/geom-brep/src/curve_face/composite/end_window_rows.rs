//! **A refused span end's window holds the root it refuses**: a span
//! that starts or stops a few float steps or bands from a shallow
//! crossing, where the end's reading cannot place the meeting, refuses
//! it with a window that holds the root the exact oracle places inside
//! the span, and no root of the span is lost.
//!
//! The oracle is the surface's residual at the carrier's point in exact
//! rational arithmetic on the model's `f64` data
//! ([`super::test_support_end_window::exact_side`]), its sign change closed
//! on adjacent `f64`s.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::{Band, Tol};

use super::test_support_end_window::{
    FAR, NEAR, THIN_RING_LEN, exact_root, stepped, straight, thin_ring,
};
use crate::curve_face::Held;
use crate::curve_pair::Span;

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/composite.rs",
    "crates/geom-brep/src/curve_face/composite/",
    "crates/geom-brep/src/curve_face/cross.rs",
    "crates/geom-brep/src/curve_pair/span.rs",
];

/// The thin ring's crossing near `t = 0.37`, as the oracle closes it:
/// `9.7·10⁻¹²` of parameter, `4.9·10⁻¹³` of arc, past `0.37`.
const ROOT: (f64, f64) = (0.370_000_000_009_704_34, 0.370_000_000_009_704_4);

/// The bands the rows read at: the CI's rows and review r1's finest.
const ZEROS: [f64; 3] = [1e-9, 1e-12, 2e-13];

/// Whether `(lo, hi)` holds the exact root `root`.
fn holds((lo, hi): (f64, f64), root: (f64, f64)) -> bool {
    lo <= root.0 && root.1 <= hi
}

/// The walk over `span`: its windows, and each proposal with its
/// bracket's ends.
fn walk(
    (net, surface): &(NurbsCurve3<f64>, Surface<f64>),
    span: (f64, f64),
    band: Band,
) -> super::super::cross::Walked<f64> {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    super::method(&Span::new(&carrier, span), surface, band)
}

fn bracket(held: &Held<f64>) -> (f64, f64) {
    let Held::Composite(bracket) = held else {
        panic!("the walk holds its roots by brackets");
    };
    bracket.ends()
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
    let fx = thin_ring(Tol::witness());
    assert_eq!(
        exact_root(&fx.0, &fx.1, (0.369, 0.371)),
        Some(ROOT),
        "the oracle's root"
    );
    for zero in ZEROS {
        let band = Band::linear_at(Tol::witness(), zero).unwrap();
        let mut refused = 0;
        for t0 in (-40..40).map(|k| stepped(0.37, k)) {
            assert!(t0 < ROOT.0, "the span from {t0} holds the root");
            let walked = walk(&fx, (t0, 1.0), band);
            for (window, fault, _) in &walked.windows {
                assert!(
                    holds(*window, ROOT),
                    "ε {zero:e}, start {t0}: the window {window:?} ({fault:?}) misses the root \
                     {ROOT:?}"
                );
            }
            refused += walked.windows.len();
            for (t, held) in walked.roots.iter().zip(&walked.held) {
                let within = (ROOT.0 - t).abs() * THIN_RING_LEN <= zero;
                assert!(
                    holds(bracket(held), ROOT) || (*t == t0 && within),
                    "ε {zero:e}, start {t0}: the root {t} (bracket {:?}) is not the crossing's",
                    bracket(held)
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

/// **Each of the end's other refusing readings holds the root**, at a
/// start a fixture of review PR 9249's census reaches it from:
///
/// - `past_the_end`, the end's `CompositeRead::RootOn` in the gap: a 1 km cylinder at
///   the sine `10⁻⁴`, far from the origin, at `2·10⁻¹³`;
/// - `past_the_end`, a tangency (no continuation crosses, or its reach
///   reads past the band): the thin ring at the sine `10⁻³`, at
///   `10⁻¹²`;
/// - `settle`, an end's `CompositeRead::RootOn` in the gap: a 1 km cylinder at the sine
///   `10⁻²`, far from the origin, at `2·10⁻¹³`, the root eleven bands
///   inside the span.
///
/// Red at each where its window is the end alone.
#[test]
fn a_refused_starts_window_holds_the_root_at_each_refusing_reading() {
    for (site, fx, zero, start) in [
        (
            "past_the_end, ROOT_ON in the gap",
            straight(
                ("cylinder", (1000.0, 0.0)),
                1e-4,
                (3, 0.0005, 0.37),
                (FAR, Tol::witness()),
            ),
            2e-13,
            0.369_995_985_076_832,
        ),
        (
            "past_the_end, a tangency",
            straight(
                ("torus", (100.0, 0.1)),
                1e-3,
                (3, 0.005, 0.37),
                (NEAR, Tol::witness()),
            ),
            1e-12,
            0.369_999_999_877_151_54,
        ),
        (
            "settle, an end's ROOT_ON in the gap",
            straight(
                ("cylinder", (1000.0, 0.0)),
                1e-2,
                (3, 0.05, 0.37),
                (FAR, Tol::witness()),
            ),
            2e-13,
            0.369_999_999_817_024_25,
        ),
    ] {
        let root = exact_root(&fx.0, &fx.1, (0.369, 0.371)).unwrap();
        assert!(start < root.0, "{site}: the span holds the root");
        let band = Band::linear_at(Tol::witness(), zero).unwrap();
        let walked = walk(&fx, (start, 1.0), band);
        assert!(
            !walked.windows.is_empty(),
            "{site}: the start refuses, the row's mode"
        );
        for (window, fault, _) in &walked.windows {
            assert!(
                holds(*window, root),
                "{site}: the window {window:?} ({fault:?}) misses the root {root:?}"
            );
        }
    }
}

/// **A span that stops short of a shallow crossing answers its root at
/// every stop**: a cylinder of radius `0.25` met at the sine `10⁻⁵`, read
/// at `2·10⁻¹³` to 41 stops past the crossing, `2·10⁻¹⁰` of parameter
/// apart from one review PR 9249's census reached `past_the_end`'s
/// tangency from. The carrier is `2·10⁻⁵` long, so every stop stands
/// within the band's zero of the crossing along it. At each, the crossing
/// is read by a bracket that holds it, or stood for by the end's meeting
/// (the end read ON, the crossing within the band's zero of it along the
/// carrier), or refused over a window that holds it. Which of the three a
/// stop answers moves with the carrier's and the surface's last bits (on
/// one spelling of the cylinder's frame 11 of the 41 refuse, on another
/// none); none loses the crossing.
#[test]
fn a_span_stopped_short_of_a_shallow_crossing_answers_its_root() {
    let fx = straight(
        ("cylinder", (0.25, 0.0)),
        1e-5,
        (3, 2e-5, 0.37),
        (NEAR, Tol::witness()),
    );
    let root = exact_root(&fx.0, &fx.1, (0.369, 0.371)).unwrap();
    let band = Band::linear_at(Tol::witness(), 2e-13).unwrap();
    let at_root = fx.0.eval(root.0);
    for k in 0..=40 {
        let stop = 0.369_999_985_700_528_2 + f64::from(k) * 2e-10;
        assert!(root.1 < stop, "stop {k}: the span holds the root {root:?}");
        let walked = walk(&fx, (0.0, stop), band);
        let read = walked.held.iter().any(|held| {
            let (lo, hi) = bracket(held);
            holds((lo, hi), root)
                || (lo == stop && hi == stop && (fx.0.eval(stop) - at_root).norm() <= band.zero())
        });
        let refused = walked.windows.iter().any(|&(w, _, _)| holds(w, root));
        assert!(
            read || refused,
            "stop {k} ({stop:e}): the crossing {root:?} is neither read nor refused: held {:?}, \
             windows {:?}",
            walked.held.iter().map(bracket).collect::<Vec<_>>(),
            walked.windows
        );
    }
}

/// **A span stopped where the crossing's run passes the band refuses it
/// over a window that holds it**: the cylinder of
/// [`a_span_stopped_short_of_a_shallow_crossing_answers_its_root`],
/// stopped at `0.3715`, where the carrier has run `3·10⁻⁸` past the
/// crossing, past the band's zero of it along the carrier. The walk
/// refuses there (a touch at the end), and the window holds the crossing
/// the oracle places. The refusing stops run from `0.371` to past `0.373`,
/// alike on both spellings of the cylinder's frame the sweep's doc names.
#[test]
fn a_span_stopped_past_the_band_refuses_its_root_over_a_window_that_holds_it() {
    let fx = straight(
        ("cylinder", (0.25, 0.0)),
        1e-5,
        (3, 2e-5, 0.37),
        (NEAR, Tol::witness()),
    );
    let root = exact_root(&fx.0, &fx.1, (0.369, 0.371)).unwrap();
    let band = Band::linear_at(Tol::witness(), 2e-13).unwrap();
    let walked = walk(&fx, (0.0, 0.3715), band);
    assert!(
        walked.windows.iter().any(|&(w, _, _)| holds(w, root)),
        "the stop refuses over a window holding the crossing {root:?}: held {:?}, windows {:?}",
        walked.held.iter().map(bracket).collect::<Vec<_>>(),
        walked.windows
    );
}
