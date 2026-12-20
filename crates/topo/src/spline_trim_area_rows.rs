//! **The signed chart area's sign, read off stated chains**
//! ([`super::signed_area_sign`], the reading under
//! [`super::chart_side`]): the orientation it takes, the lune term's
//! part in the enclosure, rings, rational pieces, and the chains it
//! reads no sign off.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{ChartSideUnread, Node, Piece};
use crate::pcurves::SplineTrimGap;
use geom_core::{Decide, Interval, Real, Sign};

/// The node at `(u, v)` with weight `w`, in homogeneous form.
fn node<S: Decide<Value = S>>(u: f64, v: f64, w: f64) -> Node<S> {
    [S::from_f64(u * w), S::from_f64(v * w), S::from_f64(w)]
}

/// The closed polygon through `points`, as segments.
fn polygon<S: Decide<Value = S>>(points: &[[f64; 2]]) -> Vec<Piece<S>> {
    (0..points.len())
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            Piece::segment(node(a[0], a[1], 1.0), node(b[0], b[1], 1.0))
        })
        .collect()
}

/// The piece through `net`, each node `(u, v, w)`.
fn curve<S: Decide<Value = S>>(net: &[[f64; 3]]) -> Piece<S> {
    Piece {
        net: net.iter().map(|&[u, v, w]| node(u, v, w)).collect(),
    }
}

/// `chain` run the other way.
fn reversed<S: Decide<Value = S>>(chain: Vec<Piece<S>>) -> Vec<Piece<S>> {
    chain.into_iter().rev().map(Piece::reversed).collect()
}

/// [`super::chart_winding`] on a chart whose unit is a metre, at the
/// witness band.
fn signed_area_sign<S: Decide<Value = S>>(chain: Vec<Piece<S>>) -> Result<Sign, ChartSideUnread> {
    super::chart_winding(
        chain,
        1.0,
        geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
    )
}

const SQUARE: [[f64; 2]; 4] = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];

/// Both scalars a chart's pieces are held at.
fn at_both_scalars(row: impl Fn(&str, &dyn Fn(Vec<Piece<f64>>) -> Result<Sign, ChartSideUnread>)) {
    row("f64", &|chain| signed_area_sign(chain));
    row("Interval", &|chain| {
        signed_area_sign(
            chain
                .into_iter()
                .map(|p| Piece::<Interval> {
                    net: p.net.iter().map(|h| h.map(Interval::from_f64)).collect(),
                })
                .collect(),
        )
    });
}

/// **A counterclockwise loop reads `Positive` and its reverse
/// `Negative`**: the orientation check 6 holds against the sense bit.
#[test]
fn a_counterclockwise_loop_reads_positive_and_its_reverse_negative() {
    at_both_scalars(|scalar, sign| {
        assert_eq!(sign(polygon(&SQUARE)), Ok(Sign::Positive), "{scalar}");
        assert_eq!(
            sign(reversed(polygon(&SQUARE))),
            Ok(Sign::Negative),
            "{scalar}"
        );
    });
}

/// **A ring enters once, with its own sign.** A square of area 4 with a
/// clockwise ring of area 3 inside it reads the outer loop's side on
/// the area 1 left; a ring counted twice would read the other.
#[test]
fn a_ring_takes_its_area_off_the_outer_loop_once() {
    let ring = [[0.25, 0.25], [0.25, 1.75], [2.25, 1.75], [2.25, 0.25]];
    at_both_scalars(|scalar, sign| {
        let mut chains = polygon(&SQUARE);
        chains.extend(polygon(&ring));
        assert_eq!(sign(chains), Ok(Sign::Positive), "{scalar}");
    });
}

/// **A curved piece's lune is part of the area.** The chords of this
/// loop run counterclockwise round an area of `0.1`; its one curved
/// side, a parabola over the chord from `(0, 0)` to `(1, 0)` with its
/// middle control point at `(0.5, 4)`, sweeps `4/3` the other way. The
/// loop's area is `0.1 − 4/3`, so it reads `Negative`: an enclosure of
/// the chords alone would read `Positive`.
#[test]
fn a_lune_larger_than_the_chords_area_decides_the_side() {
    at_both_scalars(|scalar, sign| {
        let mut chain = vec![curve(&[[0.0, 0.0, 1.0], [0.5, 4.0, 1.0], [1.0, 0.0, 1.0]])];
        // The polygon's last segment is the chord itself: left out.
        chain.extend(polygon::<f64>(&[
            [1.0, 0.0],
            [1.0, 0.1],
            [0.0, 0.1],
            [0.0, 0.0],
        ]));
        chain.pop();
        assert_eq!(sign(chain.clone()), Ok(Sign::Negative), "{scalar}");
        assert_eq!(sign(reversed(chain)), Ok(Sign::Positive), "{scalar}");
    });
}

/// **A loop that is one lune.** A cubic arch over the chord from
/// `(0, 0)` to `(3, 0)`, closed by the chord alone: the chord terms
/// cancel, so the sign is read off the halved arch, the arch's side.
#[test]
fn a_loop_that_is_one_lune_reads_the_lunes_side() {
    at_both_scalars(|scalar, sign| {
        let arch = curve(&[
            [0.0, 0.0, 1.0],
            [1.0, 3.0, 1.0],
            [2.0, 3.0, 1.0],
            [3.0, 0.0, 1.0],
        ]);
        let chord = Piece::segment(node(3.0, 0.0, 1.0), node(0.0, 0.0, 1.0));
        // Left to right over the arch and back along the chord is
        // clockwise.
        assert_eq!(
            sign(vec![arch.clone(), chord.clone()]),
            Ok(Sign::Negative),
            "{scalar}"
        );
        assert_eq!(
            sign(reversed(vec![arch, chord])),
            Ok(Sign::Positive),
            "{scalar}"
        );
    });
}

/// **Rational pieces.** The unit disc as four rational quarter arcs,
/// counterclockwise, and a square of area 3.2 with the disc as its ring
/// (`π < 3.2 < 4`, so the sign rests on the arcs' lunes, each
/// `π/4 − 1/2` past its chord).
#[test]
fn rational_arcs_read_their_discs_side() {
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let corners = [
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
        [-1.0, 1.0],
        [-1.0, 0.0],
        [-1.0, -1.0],
        [0.0, -1.0],
        [1.0, -1.0],
    ];
    let disc = || -> Vec<Piece<f64>> {
        (0..4)
            .map(|q| {
                let (a, m, b) = (corners[2 * q], corners[2 * q + 1], corners[(2 * q + 2) % 8]);
                curve(&[[a[0], a[1], 1.0], [m[0], m[1], w], [b[0], b[1], 1.0]])
            })
            .collect()
    };
    let h = 3.2_f64.sqrt() / 2.0;
    let square = [[-h, -h], [h, -h], [h, h], [-h, h]];
    at_both_scalars(|scalar, sign| {
        assert_eq!(sign(disc()), Ok(Sign::Positive), "{scalar}");
        assert_eq!(sign(reversed(disc())), Ok(Sign::Negative), "{scalar}");
        // The square is wider than the disc is (`h < 1`): the chains
        // cross, which the area does not mind. Square less disc.
        let mut holed = polygon(&square);
        holed.extend(reversed(disc()));
        assert_eq!(sign(holed), Ok(Sign::Positive), "{scalar}");
        // Disc less square: the other side.
        let mut holed = disc();
        holed.extend(reversed(polygon(&square)));
        assert_eq!(sign(holed), Ok(Sign::Negative), "{scalar}");
    });
}

/// **A chain that bounds no area reads no side**: a curve run out and
/// back escalates (its lune bounds at the finest cut still straddle zero
/// wider than the band), and a polygon of collinear points is thinner
/// than any band (`Thin`, the winding decided `Zero`).
#[test]
fn a_chain_of_no_area_is_undecided() {
    at_both_scalars(|scalar, sign| {
        let out = curve(&[[0.0, 0.0, 1.0], [0.5, 4.0, 1.0], [1.0, 0.0, 1.0]]);
        let back = out.clone().reversed();
        assert_eq!(
            sign(vec![out, back]),
            Err(ChartSideUnread::Undecided),
            "{scalar}"
        );
        assert_eq!(
            sign(polygon(&[[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]])),
            Err(ChartSideUnread::Thin),
            "{scalar}"
        );
    });
}

/// **A weight not shown positive reads no side**, at an end or inside a
/// piece: the control box holds the piece only where every weight is
/// positive.
#[test]
fn a_weight_not_shown_positive_is_unread() {
    let gap = Err(ChartSideUnread::Chain(SplineTrimGap::NoBox));
    at_both_scalars(|scalar, sign| {
        for w in [0.0, -1.0] {
            let inside = curve(&[[0.0, 0.0, 1.0], [0.5, 4.0, w], [1.0, 0.0, 1.0]]);
            let chord = Piece::segment(node(1.0, 0.0, 1.0), node(0.0, 0.0, 1.0));
            assert_eq!(
                sign(vec![inside, chord]),
                gap,
                "{scalar}, weight {w} inside"
            );
        }
        let mut chain = polygon::<f64>(&SQUARE);
        chain[0].net[1][2] = 0.0;
        assert_eq!(sign(chain), gap, "{scalar}, weight 0 at an end");
    });
}

/// **A body's spline face, through the gate.** The domed cube's top
/// (`crate::test_support_fixtures::domed_cube`): its loop runs
/// counterclockwise in the dome's chart, whose normal points up and out,
/// so the chart side is `Positive` and the gate names no face; with the
/// top's bit flipped the gate's sense check names the top, and it alone.
#[test]
fn a_domed_cubes_top_reads_its_charts_side_and_its_flip_is_refused() {
    use crate::validate::ValidationError;
    let (body, top) = crate::test_support_fixtures::domed_cube();
    let tol = geom_core::Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    assert_eq!(super::chart_side(&body, top, band), Ok(Sign::Positive));
    let named = |b: &crate::Body<f64>| -> Vec<crate::FaceKey> {
        crate::validate_geometric(b, tol)
            .err()
            .into_iter()
            .flatten()
            .filter_map(|e| match e {
                ValidationError::CurvedSenseInverted { face } => Some(face),
                _ => None,
            })
            .collect()
    };
    assert_eq!(named(&body), vec![], "the honest top");
    let flipped = body.flipped_face_sense_for_tests(top, tol).unwrap();
    assert_eq!(
        super::chart_side(&flipped, top, band),
        Ok(Sign::Positive),
        "the flip leaves the traversal as it was"
    );
    assert_eq!(named(&flipped), vec![top], "the flipped top");
}

/// **A thin rational triangle whose stored nodes bound a positive area
/// never reads `Negative`.** The triangle through the origin and the
/// homogeneous nodes `[F₄₅, F₄₄, 83]` and `[F₄₄, F₄₃, 91]` (Fibonacci
/// numbers, each exact in `f64`): its area is
/// `(F₄₅·F₄₃ − F₄₄²) / (2·83·91) = 1 / 15106`, positive, in integers.
/// It is `10⁻¹⁸` of the chord terms, under the rounding of each node's
/// division out of homogeneous form; a raw sign of the rounded points
/// read it `Negative`. Metered by its perimeter, the enclosure of the
/// stored nodes straddles zero and reaches past the band's edge, so the
/// winding escalates: exempt, and never a side.
#[test]
fn a_thin_rational_triangle_never_reads_the_side_its_nodes_do_not_have() {
    let (f45, f44, f43) = (1_134_903_170.0_f64, 701_408_733.0_f64, 433_494_437.0_f64);
    let o = node::<f64>(0.0, 0.0, 1.0);
    let (p1, p2): (Node<f64>, Node<f64>) = ([f45, f44, 83.0], [f44, f43, 91.0]);
    let chain = vec![
        Piece::segment(o, p1),
        Piece::segment(p1, p2),
        Piece::segment(p2, o),
    ];
    assert_eq!(signed_area_sign(chain), Err(ChartSideUnread::Undecided));
}

/// **A face thinner than the band is exempt, though its area has a
/// definite sign.** A counterclockwise rectangle `1` long and `10⁻¹²`
/// wide, its nodes exact: its area `10⁻¹²` is positive beyond doubt, and
/// a raw sign of it read `Positive`; its mean width `≈ 10⁻¹²` m is
/// inside the witness band, so its traversal encodes no side the gate
/// holds a bit against.
#[test]
fn a_region_thinner_than_the_band_reads_no_side() {
    let w = 1e-12;
    at_both_scalars(|scalar, sign| {
        let thin = polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, w], [0.0, w]]);
        assert_eq!(sign(thin.clone()), Err(ChartSideUnread::Thin), "{scalar}");
        assert_eq!(sign(reversed(thin)), Err(ChartSideUnread::Thin), "{scalar}");
    });
}
