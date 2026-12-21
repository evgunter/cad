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
        super::AreaForm::Green,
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
/// stored nodes straddles zero: `Zero` where the band holds all of it,
/// an escalation where it reaches past the band's edge (which, depends
/// on the run's ε), exempt either way, and never a side.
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
    let read = signed_area_sign(chain);
    assert!(
        matches!(
            read,
            Err(ChartSideUnread::Thin | ChartSideUnread::Undecided)
        ),
        "the triangle reads no side: {read:?}"
    );
}

/// **A face thinner than the band is exempt, though its area has a
/// definite sign.** A counterclockwise rectangle `1` long and a thousandth
/// of the run's ε wide: its area is positive beyond doubt, and a raw sign
/// of it read `Positive`; its mean width is inside the witness band, so
/// its traversal encodes no side the gate holds a bit against.
#[test]
fn a_region_thinner_than_the_band_reads_no_side() {
    let w = geom_core::Tol::witness().eps() * 1e-3;
    at_both_scalars(|scalar, sign| {
        let thin = polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, w], [0.0, w]]);
        assert_eq!(sign(thin.clone()), Err(ChartSideUnread::Thin), "{scalar}");
        assert_eq!(sign(reversed(thin)), Err(ChartSideUnread::Thin), "{scalar}");
    });
}

/// **The side is held against the band in metres, through the chart's
/// lever.** The domed cube's top is a unit square of chart and of
/// metres, its mean width `2A/P = 0.5` chart units and a little under
/// that in metres (the lever is the least metres a chart unit is over
/// the dome, under one). At a band well under it the top reads its
/// side; at a band of `0.6` to `0.7` it is thinner than the band and
/// reads none. A lever read too large, or a perimeter read too short,
/// reads a side there.
#[test]
fn a_bodys_face_is_thin_where_the_band_is_wider_than_its_width_in_metres() {
    let (body, top) = crate::test_support_fixtures::domed_cube();
    let band = |zero, escalate| geom_core::Band::new(zero, escalate).unwrap();
    assert_eq!(
        super::chart_side(&body, top, band(0.2, 0.25)),
        Ok(Sign::Positive)
    );
    assert_eq!(
        super::chart_side(&body, top, band(0.6, 0.7)),
        Err(ChartSideUnread::Thin)
    );
    // The lever itself, not only its scale: the top's width in the chart
    // is exactly `0.5`, which a lever of one would read past a band that
    // ends at `0.49`. In metres it is under `0.46` (the dome's least
    // stretch is about `0.74`), so the top is thin there too.
    assert_eq!(
        super::chart_side(&body, top, band(0.46, 0.49)),
        Err(ChartSideUnread::Thin)
    );
}

/// `n` parabolic arches over `[0, 2]`, each bulging up by a tenth of its
/// span, run left to right.
fn arches(n: usize) -> Vec<Piece<f64>> {
    let step = 2.0 / n as f64;
    (0..n)
        .map(|i| {
            let (a, b) = (i as f64 * step, (i + 1) as f64 * step);
            curve(&[
                [a, 0.0, 1.0],
                [0.5 * (a + b), 0.1 * step, 1.0],
                [b, 0.0, 1.0],
            ])
        })
        .collect()
}

/// **A trim of more curved pieces than one reading may cut reads its
/// side off the finest cut it reaches.** A counterclockwise square whose
/// bottom side is `300` arches: the first rung would cut them into
/// `300·2⁴ = 4800` pieces, past [`super::AREA_PIECES`], so the reading
/// stays at the chains as stored, whose enclosure already decides.
#[test]
fn a_trim_past_the_piece_cap_reads_its_side_off_the_cut_it_reaches() {
    let mut chain = arches(300);
    chain.extend(polygon::<f64>(&[
        [2.0, 0.0],
        [2.0, 2.0],
        [0.0, 2.0],
        [0.0, 0.0],
    ]));
    chain.pop();
    at_both_scalars(|scalar, sign| {
        assert_eq!(sign(chain.clone()), Ok(Sign::Positive), "{scalar}");
        assert_eq!(
            sign(reversed(chain.clone())),
            Ok(Sign::Negative),
            "{scalar}"
        );
    });
}

/// **A trim still in band at the piece cap reads `Undecided`.** `150`
/// arches run out and back (no area between them) beside a separate
/// counterclockwise square of area `2·10⁻³`. Uncut, the arches' lune
/// bounds sum to about `5·10⁻³`, wider than the square: in band. The
/// first rung would cut `300` curved pieces into `4800`, past
/// [`super::AREA_PIECES`] (it would decide: their bounds fall sixteenfold),
/// so the reading stops uncut and escalates.
#[test]
fn a_trim_still_in_band_at_the_piece_cap_reads_undecided() {
    let out = arches(150);
    let mut chain = out.clone();
    chain.extend(reversed(out));
    let side = 2e-3_f64.sqrt();
    chain.extend(polygon::<f64>(&[
        [3.0, 0.0],
        [3.0 + side, 0.0],
        [3.0 + side, side],
        [3.0, side],
    ]));
    at_both_scalars(|scalar, sign| {
        assert_eq!(
            sign(chain.clone()),
            Err(ChartSideUnread::Undecided),
            "{scalar}"
        );
    });
}

/// **A chain of straight pieces is read whatever its count.** A regular
/// polygon of 5000 sides holds no curved piece, so no rung cuts
/// anything: its side is its chords' own sum.
#[test]
fn a_polygon_of_more_sides_than_the_piece_cap_reads_its_side() {
    let n = 5000;
    let ring: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let t = core::f64::consts::TAU * f64::from(i) / f64::from(n);
            [t.cos(), t.sin()]
        })
        .collect();
    at_both_scalars(|scalar, sign| {
        assert_eq!(sign(polygon(&ring)), Ok(Sign::Positive), "{scalar}");
    });
}

/// The domed cube's top (`test_support_fixtures::dome`) with its `u`
/// knots over `[0, span]`: the same surface on a chart rectangle
/// `span x 1`, a chart unit `1/span` of a metre along `u`.
fn cube_with_top_over(span: f64) -> (crate::Body<f64>, crate::FaceKey) {
    use geom_core::spline::KnotVector;
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, span, span, span], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control: Vec<_> = [0.0, 0.5, 1.0]
        .iter()
        .flat_map(|&x| {
            [0.0, 0.5, 1.0].map(move |y| {
                let z = if x == 0.5 && y == 0.5 { 1.4 } else { 1.0 };
                geom_core::Point3::new(x, y, z)
            })
        })
        .collect();
    let top = geom::NurbsSurface::new(ku, kv, control, vec![1.0; 9]).unwrap();
    crate::test_support_fixtures::cube_topped_by(top)
}

/// **The lever is the chart's least arm, and a chart unit is not a
/// metre.** The domed cube's top is half a metre in mean width however
/// its chart is cut, and at a band of `0.3` to `0.35` its chart-metered
/// width is under the band on both charts here, so it reads no side:
///
/// - over `u` in `[0, 4]` the chart rectangle's mean width is `0.8`
///   chart units and its least arm a quarter of a metre or less, inside
///   the band, so no lever gates (or, gated, the width is `0.2` m);
/// - over `u` in `[0, 1/4]` the chart mean width is `0.2`, its least arm
///   (along `v`) under a metre and its larger (along `u`) about four.
///
/// *Breaks if* the area is metered with no lever (`0.8` on the first
/// chart), or by the larger arm (`0.56` or more on the second).
#[test]
fn a_stretched_charts_face_is_metered_by_its_least_arm() {
    let band = |zero, escalate| geom_core::Band::new(zero, escalate).unwrap();
    for span in [4.0, 0.25] {
        let (body, top) = cube_with_top_over(span);
        assert_eq!(
            super::chart_side(&body, top, band(0.02, 0.03)),
            Ok(Sign::Positive),
            "u over [0, {span}]: well under its width"
        );
        let read = super::chart_side(&body, top, band(0.3, 0.35));
        assert!(
            matches!(read, Err(ChartSideUnread::Thin | ChartSideUnread::NoLever)),
            "u over [0, {span}]: thinner than the band in metres, got {read:?}"
        );
    }
}

/// The strip form's reading ([`super::AreaForm::Strip`]) of `chain` along
/// `along` about `anchor`, at both scalars, on a chart whose unit is a
/// metre, at the witness band.
fn strip_at_both_scalars(
    chain: &[Piece<f64>],
    along: super::Channel,
    anchor: f64,
) -> [(&'static str, Result<Sign, ChartSideUnread>); 2] {
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let form = super::AreaForm::Strip { along, anchor };
    let interval = chain
        .iter()
        .map(|p| Piece::<Interval> {
            net: p.net.iter().map(|h| h.map(Interval::from_f64)).collect(),
        })
        .collect();
    [
        ("f64", super::chart_winding(chain.to_vec(), 1.0, band, form)),
        ("Interval", super::chart_winding(interval, 1.0, band, form)),
    ]
}

/// `chain` with its channels swapped, which mirrors it.
fn transposed(chain: &[Piece<f64>]) -> Vec<Piece<f64>> {
    chain
        .iter()
        .map(|p| Piece {
            net: p.net.iter().map(|&[x, y, w]| [y, x, w]).collect(),
        })
        .collect()
}

/// A band of the chart closed along `u` with period 1, as its two
/// winding chains: its floor from `u = 0` once round in `+u`, a run
/// that dips through a curved piece and climbs through a kink, and its
/// roof at `v = h` once round in `−u`, starting at `u = 0.3` (where a
/// loop's chain starts is gauge). Its area is `h + 1/30 + 0.1`.
fn wound_band(h: f64) -> Vec<Piece<f64>> {
    vec![
        curve(&[[0.0, 0.0, 1.0], [0.25, -0.2, 1.0], [0.5, 0.0, 1.0]]),
        Piece::segment(node(0.5, 0.0, 1.0), node(0.7, -0.4, 1.0)),
        Piece::segment(node(0.7, -0.4, 1.0), node(1.0, 0.0, 1.0)),
        Piece::segment(node(0.3, h, 1.0), node(-0.7, h, 1.0)),
    ]
}

/// **A band whose loops each wind the closed channel reads its side by
/// the strip form**, `−∮ v du` along `u` and `∮ u dv` along `v`: the
/// band counterclockwise in the chart (its floor in `+u`, its roof in
/// `−u`) reads `Positive`, run the other way `Negative`, and mirrored
/// into a chart closed along `v` the opposite of each, at both scalars
/// and about any anchor (the runs' advances sum to zero).
///
/// *Breaks if* the form's sign is flipped on either channel, or the
/// reading leans on its anchor.
#[test]
fn two_winding_chains_read_their_bands_side_by_the_strip_form() {
    use super::Channel::{U, V};
    let band = wound_band(0.5);
    for anchor in [0.0, 0.25, -3.0, 40.0] {
        for (chain, along, want) in [
            (band.clone(), U, Sign::Positive),
            (reversed(band.clone()), U, Sign::Negative),
            (transposed(&band), V, Sign::Negative),
            (transposed(&reversed(band.clone())), V, Sign::Positive),
        ] {
            for (scalar, read) in strip_at_both_scalars(&chain, along, anchor) {
                assert_eq!(read, Ok(want), "{scalar}, along {along:?}, anchor {anchor}");
            }
        }
    }
}

/// **Each chord is a run at its ends' mean level.** Two wound bands
/// under a roof at `v = 0.3` run back: one whose floor climbs a ramp from
/// `(0, 0)` to `(1, 1)` and drops back to `(1, 0)`, one whose floor rises
/// to `(0, 1)` and ramps down to `(1, 0)`. Along each floor `−∮ v du` is
/// `−0.5` and along the roof `0.3`, so each reads `Negative` along `u`
/// and, mirrored into a chart closed along `v`, `Positive`, at both
/// scalars. Read at the ramp's first end the first floor adds `0`, and
/// at its last end the second does: either reads `Positive`.
///
/// *Breaks if* a run's level is read off one end of its chord, on
/// either channel.
#[test]
fn a_ramped_floor_reads_its_side_by_each_runs_mean_level() {
    use super::Channel::{U, V};
    let roof = Piece::segment(node(1.0, 0.3, 1.0), node(0.0, 0.3, 1.0));
    let climbs = vec![
        Piece::segment(node(0.0, 0.0, 1.0), node(1.0, 1.0, 1.0)),
        Piece::segment(node(1.0, 1.0, 1.0), node(1.0, 0.0, 1.0)),
        roof.clone(),
    ];
    let falls = vec![
        Piece::segment(node(0.0, 0.0, 1.0), node(0.0, 1.0, 1.0)),
        Piece::segment(node(0.0, 1.0, 1.0), node(1.0, 0.0, 1.0)),
        roof,
    ];
    for (floor, chain) in [("climbing", climbs), ("falling", falls)] {
        for (along, chain, want) in [
            (U, chain.clone(), Sign::Negative),
            (V, transposed(&chain), Sign::Positive),
        ] {
            for (scalar, read) in strip_at_both_scalars(&chain, along, 0.0) {
                assert_eq!(read, Ok(want), "{floor} ramp, {scalar}, along {along:?}");
            }
        }
    }
}

/// **A wound band thinner than the band reads no side by the strip form,
/// as a closed region does**: its floor and roof straight and `10⁻³ε`
/// apart are decided `Zero` (`Thin`), and a curved run and its reverse,
/// which bound no area, are still in band at the finest cut
/// (`Undecided`), along either channel and at both scalars.
///
/// *Breaks if* the strip form answers an enclosure holding zero as a
/// sign, or skips the band.
#[test]
fn a_wound_band_thinner_than_the_band_reads_no_side() {
    use super::Channel::{U, V};
    let w = geom_core::Tol::witness().eps() * 1e-3;
    let straight = vec![
        Piece::segment(node(0.0, 0.0, 1.0), node(1.0, 0.0, 1.0)),
        Piece::segment(node(1.0, w, 1.0), node(0.0, w, 1.0)),
    ];
    let arch = curve(&[[0.0, 0.0, 1.0], [0.5, 0.3, 1.0], [1.0, 0.0, 1.0]]);
    let curved = vec![arch.clone(), arch.reversed()];
    for (chain, want) in [
        (straight, ChartSideUnread::Thin),
        (curved, ChartSideUnread::Undecided),
    ] {
        for (along, chain) in [(U, chain.clone()), (V, transposed(&chain))] {
            for (scalar, read) in strip_at_both_scalars(&chain, along, 0.0) {
                assert_eq!(read, Err(want), "{scalar}, along {along:?}");
            }
        }
    }
}

/// **Which loops the strip form reads**, as a table of windings: loops
/// that all close take Green's form; loops winding one channel by
/// windings that sum to zero take the strip form along it, on a chart
/// open across it; and windings that do not sum to zero, wind both
/// channels, or wind one channel of a chart closed in both read nothing.
///
/// *Breaks if* a chart closed across the wound channel is read by its
/// loops' levels, which place each loop on its own sheet there: a band
/// between levels `0.9` and `1.1` lifted to `0.9` and `0.1` would read
/// the side of the other band.
#[test]
fn the_strip_form_reads_loops_winding_one_channel_of_a_chart_open_across_it() {
    use super::Channel::{U, V};
    let d = |u, v| crate::joint::Deck { u, v, twin: false };
    let open = [false, false];
    let none = Err(SplineTrimGap::NoClosedLift);
    for (decks, closed, want) in [
        (vec![d(0, 0), d(0, 0)], [true, true], Ok(None)),
        (vec![d(1, 0), d(-1, 0)], open, Ok(Some(U))),
        (vec![d(1, 0), d(0, 0), d(-1, 0)], [true, false], Ok(Some(U))),
        (vec![d(0, -1), d(0, 1)], [false, true], Ok(Some(V))),
        (vec![d(1, 0), d(-1, 0)], [true, true], none),
        (vec![d(0, 1), d(0, -1)], [true, true], none),
        (vec![d(1, 0)], open, none),
        (vec![d(1, 0), d(1, 0)], open, none),
        (vec![d(1, 1), d(-1, -1)], open, none),
        (vec![d(1, 0), d(-1, 0), d(0, 1), d(0, -1)], open, none),
        (vec![d(0, 1)], open, none),
        (vec![d(0, 1), d(0, 1)], [false, true], none),
        (vec![d(1, 0), d(-1, 0), d(0, 1)], [true, true], none),
    ] {
        assert_eq!(
            super::strip_channel(&decks, closed),
            want,
            "{decks:?} on a chart closed {closed:?}"
        );
    }
}
