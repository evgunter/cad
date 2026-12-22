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

/// [`super::chart_winding_by`] on a chart whose unit is a metre, at the
/// witness band.
fn signed_area_sign<S: Decide<Value = S>>(chain: Vec<Piece<S>>) -> Result<Sign, ChartSideUnread> {
    // A chain with no box reads none before the tiles are asked.
    let window = super::Trim::reach_of(&chain).unwrap_or(super::Rect::point(0.0, 0.0));
    super::chart_winding_by(
        chain,
        super::Tiling::isometric(window),
        geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
        super::AreaForm::Green,
    )
}

/// A tile of chart area `area` whose area element is at least `element`,
/// on an isometric chart's speeds.
fn tile(area: f64, element: f64) -> super::Tile {
    super::Tile::anywhere(area, element, [1.0, 1.0])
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

/// **The side is held against the band in metres.** The domed cube's top
/// is a unit square of chart whose boundary is the unit square at the
/// cube's top: its metric mean width `2·A_m/P_m` is `2·1.0279/4 = 0.514`
/// (its area by quadrature, its boundary four straight unit edges). The
/// reading is a lower bound on it, so at a band of `0.52` to `0.55` the
/// top reads no side, nor at `0.6` to `0.7`; at `0.2` to `0.25` it reads
/// its side. *Breaks if* the area is read past its element or the length
/// short of its speeds.
#[test]
fn a_bodys_face_is_thin_where_the_band_is_wider_than_its_width_in_metres() {
    let (body, top) = crate::test_support_fixtures::domed_cube();
    let band = |zero, escalate| geom_core::Band::new(zero, escalate).unwrap();
    assert_eq!(
        super::chart_side(&body, top, band(0.2, 0.25)),
        Ok(Sign::Positive)
    );
    for (zero, escalate) in [(0.52, 0.55), (0.6, 0.7)] {
        assert_eq!(
            super::chart_side(&body, top, band(zero, escalate)),
            Err(ChartSideUnread::Thin),
            "past the top's width, {zero} to {escalate}"
        );
    }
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
/// bottom side is `1100` arches: the first rung that halves would cut
/// them into `1100·2² = 4400` pieces, past [`super::AREA_PIECES`], so the
/// reading stays at the chains as stored, whose enclosure already
/// decides.
#[test]
fn a_trim_past_the_piece_cap_reads_its_side_off_the_cut_it_reaches() {
    let mut chain = arches(1100);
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

/// **A trim still in band at the piece cap reads `Undecided`.** `550`
/// arches run out and back (no area between them) beside a separate
/// counterclockwise square of area `5·10⁻⁴`. Uncut, the arches' lune
/// bounds sum to about `1.4·10⁻³`, wider than the square: in band. The
/// first rung that halves would cut `1100` curved pieces into `4400`,
/// past [`super::AREA_PIECES`] (it would decide: their bounds fall
/// fourfold), so the reading stops uncut and escalates.
#[test]
fn a_trim_still_in_band_at_the_piece_cap_reads_undecided() {
    let out = arches(550);
    let mut chain = out.clone();
    chain.extend(reversed(out));
    let side = 5e-4_f64.sqrt();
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

/// **A chart unit is not a metre.** The domed cube's top on chart
/// rectangles `4 x 1`, `1 x 1` and `1/4 x 1` is one surface: its metric
/// mean width is `0.514` on each (the row above). Its chart mean width is
/// `0.8`, `0.5` and `0.2` chart units, and each chart's area element and
/// speeds scale with its unit, so the metric reading is one value on all
/// three: a side at a band of `0.4` to `0.42`, none at `0.52` to `0.55`.
///
/// *Breaks if* the area is metered in chart units (`0.8` reads past
/// `0.55` on the first chart, `0.2` none at `0.4` on the third), or an
/// element or a speed is read on one channel's scale alone.
#[test]
fn a_stretched_charts_face_reads_its_width_in_metres() {
    let band = |zero, escalate| geom_core::Band::new(zero, escalate).unwrap();
    for span in [4.0, 1.0, 0.25] {
        let (body, top) = cube_with_top_over(span);
        assert_eq!(
            super::chart_side(&body, top, band(0.4, 0.42)),
            Ok(Sign::Positive),
            "u over [0, {span}]: under its width"
        );
        assert_eq!(
            super::chart_side(&body, top, band(0.52, 0.55)),
            Err(ChartSideUnread::Thin),
            "u over [0, {span}]: past its width"
        );
    }
}

/// **A tile whose area element reads small holds back only its own
/// area.** The unit square, counterclockwise, over two tiles: three
/// quarters of it on an isometric chart (element `1`) and a quarter where
/// the element reads only `0.01`. The floor at `t = 1` is
/// `1·(1 ± 0.25)` (the quarter's area may be any of the region's), over
/// a metric length of `4`, so the margin is `[0.375, 0.625]`: a side at a
/// band of `0.3` to `0.35`, undecided at `0.4` to `0.45`, thin at `0.7`
/// to `0.8`. The floor at `t = 0.01` holds the whole square at a
/// hundredth of its weight and is not taken.
///
/// The same quarter as window no tile covers (where a window reaches past
/// the chart's cells) holds back as much.
///
/// *Breaks if* the small tile's or the uncovered area is not held back (a
/// margin of `0.5` decides at `0.4`), a tile is held back at its own element (both
/// floors fall to `0.01` or under), the smaller floor is taken, or the
/// length or the factor `2` is lost.
#[test]
fn a_tile_with_a_small_element_holds_back_only_its_own_area() {
    let band = |zero, escalate| geom_core::Band::new(zero, escalate).unwrap();
    let read = |chain: Vec<Piece<f64>>, band| {
        super::chart_winding_by(
            chain,
            super::Tiling::of_tiles(vec![tile(0.75, 1.0), tile(0.25, 0.01)]),
            band,
            super::AreaForm::Green,
        )
    };
    let square = || polygon::<f64>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    assert_eq!(read(square(), band(0.3, 0.35)), Ok(Sign::Positive));
    assert_eq!(
        read(reversed(square()), band(0.3, 0.35)),
        Ok(Sign::Negative)
    );
    assert_eq!(
        read(square(), band(0.4, 0.45)),
        Err(ChartSideUnread::Undecided)
    );
    assert_eq!(read(square(), band(0.7, 0.8)), Err(ChartSideUnread::Thin));
    // The quarter as window no tile covers holds back as much.
    let uncovered = || super::Tiling {
        uncovered: 0.25,
        ..super::Tiling::of_tiles(vec![tile(0.75, 1.0)])
    };
    assert_eq!(
        super::chart_winding_by(
            square(),
            uncovered(),
            band(0.3, 0.35),
            super::AreaForm::Green
        ),
        Ok(Sign::Positive),
        "uncovered"
    );
    assert_eq!(
        super::chart_winding_by(
            square(),
            uncovered(),
            band(0.4, 0.45),
            super::AreaForm::Green
        ),
        Err(ChartSideUnread::Undecided),
        "uncovered"
    );
    assert_eq!(
        super::chart_winding_by(
            square(),
            super::Tiling::of_tiles(vec![]),
            band(0.3, 0.35),
            super::AreaForm::Green
        ),
        Err(ChartSideUnread::NoLever),
        "no tile reads an element"
    );
}

/// **The floor's element is the level its hold-back was taken at.** The
/// unit square over a tile of nine tenths reading an element of `0.5`
/// and a tenth reading `1`. The floor at `t = 0.5` holds nothing back:
/// `0.5·1`. The floor at `t = 1` holds back the nine tenths: `1·0.1`.
/// The first is taken, a margin of `2·0.5/4 = 0.25`: thin at a band of
/// `0.3` to `0.35`, a side at `0.2` to `0.22`.
///
/// *Breaks if* the largest element is read with another level's
/// hold-back (`2·1·1/4 = 0.5`, a side at `0.3`).
#[test]
fn a_floor_reads_the_element_its_hold_back_was_taken_at() {
    let band = |zero, escalate| geom_core::Band::new(zero, escalate).unwrap();
    let read = |band| {
        super::chart_winding_by(
            polygon::<f64>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
            super::Tiling::of_tiles(vec![tile(0.9, 0.5), tile(0.1, 1.0)]),
            band,
            super::AreaForm::Green,
        )
    };
    assert_eq!(read(band(0.2, 0.22)), Ok(Sign::Positive));
    assert_eq!(read(band(0.3, 0.35)), Err(ChartSideUnread::Thin));
}

/// **A tile held back from the area still bounds the boundary's
/// speed.** The unit square over three quarters of an isometric chart
/// and a quarter whose element reads `0.01` and whose speeds reach `10`
/// either way. The boundary may run through the quarter, so its metric
/// length is at most `10·2 + 10·2 = 40`, and the margin is
/// `2·1·(1 ± 0.25)/40`, under `0.0625`: thin at a band of `0.1` to
/// `0.12`.
///
/// *Breaks if* the speeds are read over the tiles the floor keeps alone
/// (a length of `4`, a margin of `0.375`, a side at `0.1`).
#[test]
fn a_tile_held_back_from_the_area_still_bounds_the_boundarys_speed() {
    let band = |zero, escalate| geom_core::Band::new(zero, escalate).unwrap();
    let fast = super::Tile {
        sup: [10.0, 10.0],
        ..tile(0.25, 0.01)
    };
    let read = |band| {
        super::chart_winding_by(
            polygon::<f64>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
            super::Tiling::of_tiles(vec![tile(0.75, 1.0), fast]),
            band,
            super::AreaForm::Green,
        )
    };
    assert_eq!(read(band(0.1, 0.12)), Err(ChartSideUnread::Thin));
    assert_eq!(read(band(0.005, 0.006)), Ok(Sign::Positive));
}

/// The cells of `chart` at `Interval`, each control coordinate widened
/// by `pad` either way and each weight the point it is.
fn widened_cells(chart: &geom::NurbsSurface<f64>, pad: f64) -> Vec<super::Patch<Interval>> {
    let wide = |x: f64| Interval::from_bounds(x - pad, x + pad);
    super::bezier_cells(chart)
        .unwrap()
        .into_iter()
        .map(|cell| super::Patch {
            rect: cell.rect,
            pu: cell.pu,
            pv: cell.pv,
            net: cell
                .net
                .iter()
                .map(|h| [wide(h[0]), wide(h[1]), wide(h[2]), Interval::from_f64(h[3])])
                .collect(),
            centre: geom_core::Vec3::new(
                Interval::from_f64(cell.centre.x),
                Interval::from_f64(cell.centre.y),
                Interval::from_f64(cell.centre.z),
            ),
        })
        .collect()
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
        (
            "f64",
            super::chart_winding_by(chain.to_vec(), isometric_over(chain), band, form),
        ),
        (
            "Interval",
            super::chart_winding_by(interval, isometric_over(chain), band, form),
        ),
    ]
}

/// An isometric tile over `chain`'s window, at any scalar.
fn isometric_over<S: Decide<Value = S>>(chain: &[Piece<f64>]) -> super::Tiling<S> {
    super::Tiling::isometric(super::Trim::reach_of(chain).unwrap())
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

/// **At an enclosure scalar a tile reads its element's floor and its
/// speeds' ceilings.** The flat unit square as a bilinear chart whose
/// control coordinates are each held `0.01` wide either way: every
/// surface in the enclosure has its own area element and speeds, and the
/// tile's brackets hold them all. The loop is the unit square, so the
/// margin is `element / (sup_u + sup_v)`: the least any of those
/// surfaces reads is the bracket's floor over its ceilings. The band is
/// set between that and the nearer of the two readings that take one
/// bracket at its other end, so the face is thin there.
///
/// *Breaks if* the element is read at its bracket's top, or a speed at
/// its bracket's floor: either margin is past the band's zero.
#[test]
fn an_enclosures_tile_reads_its_elements_floor_and_its_speeds_ceilings() {
    use geom_core::spline::KnotVector;
    use geom_core::spline::SpanLocate;
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]]
        .map(|[x, y]| geom_core::Point3::new(x, y, 0.0))
        .to_vec();
    let flat = geom::NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap();
    let cells = widened_cells(&flat, 0.01);
    let window = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let inf = geom_brep::chart_stretch_inf(&cells[0].surface().unwrap());
    let bracket = |x: Interval| x.structure_bracket().unwrap();
    let ((e_lo, e_hi), (u_lo, u_hi), (v_lo, v_hi)) = (
        bracket(inf.area_inf),
        bracket(inf.sup_u),
        bracket(inf.sup_v),
    );
    assert!(
        e_lo > 0.0 && e_hi > 1.1 * e_lo && u_hi > 1.02 * u_lo && v_hi > 1.02 * v_lo,
        "the brackets are wide: {e_lo} {e_hi}, {u_lo} {u_hi}, {v_lo} {v_hi}"
    );
    let honest = e_lo / (u_hi + v_hi);
    let other = (e_hi / (u_hi + v_hi)).min(e_lo / (u_lo + v_lo));
    let zero = (honest * other).sqrt();
    let square =
        || -> Vec<Piece<Interval>> { polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]) };
    let read = |zero: f64| {
        super::chart_winding_by(
            square(),
            super::Tiling::of(&cells, window, [None, None]).unwrap(),
            geom_core::Band::new(zero, zero * 1.0001).unwrap(),
            super::AreaForm::Green,
        )
    };
    assert_eq!(read(zero), Err(ChartSideUnread::Thin), "at {zero}");
    assert_eq!(read(honest * 0.9), Ok(Sign::Positive), "under {honest}");
}

/// **Window no tile covers is held back at an enclosure scalar too.**
/// The unit square at `Interval` over three quarters of an isometric
/// chart and a quarter of window no tile covers: the margin is
/// `[0.375, 0.625]`, undecided at a band of `0.4` to `0.45`.
///
/// *Breaks if* the uncovered area is held back at `f64` alone (a margin
/// of `0.5`, a side at `0.4`).
#[test]
fn window_no_tile_covers_is_held_back_at_an_enclosure_scalar() {
    let tiling = super::Tiling::<Interval> {
        uncovered: 0.25,
        ..super::Tiling::of_tiles(vec![tile(0.75, 1.0)])
    };
    let square = polygon::<Interval>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    assert_eq!(
        super::chart_winding_by(
            square,
            tiling,
            geom_core::Band::new(0.4, 0.45).unwrap(),
            super::AreaForm::Green
        ),
        Err(ChartSideUnread::Undecided)
    );
}

/// **A wall of one cell with a collapsed side reads its side off its
/// quartered tiles.** A biquadratic triangle patch, its `u = 0` row one
/// point: the one tile the cell is reads no positive area element (it
/// holds the apex), so the side is read where the ladder has quartered
/// it and only the tiles along the collapsed side are held back. The
/// loop is the whole chart, counterclockwise.
///
/// *Breaks if* no tile is quartered, or a tile whose element is not
/// shown positive is filed as read: the wall reads no lever.
#[test]
fn a_one_cell_wall_with_a_collapsed_side_reads_its_side_off_its_quartered_tiles() {
    use geom_core::spline::KnotVector;
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.5, -0.25, 0.3],
        [0.5, 0.0, 0.5],
        [0.5, 0.25, 0.3],
        [1.0, -0.5, 0.0],
        [1.0, 0.0, 0.2],
        [1.0, 0.5, 0.0],
    ]
    .map(|[x, y, z]| geom_core::Point3::new(x, y, z))
    .to_vec();
    let wall = geom::NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap();
    let cells = super::bezier_cells(&wall).unwrap();
    let window = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let tiling = || super::Tiling::of(&cells, window, [None, None]).unwrap();
    assert!(
        tiling().read_tiles().is_empty() && tiling().unread_tiles().len() == 1,
        "the one tile holds the apex"
    );
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let square = || polygon::<f64>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    assert_eq!(
        super::chart_winding_by(square(), tiling(), band, super::AreaForm::Green),
        Ok(Sign::Positive)
    );
    assert_eq!(
        super::chart_winding_by(reversed(square()), tiling(), band, super::AreaForm::Green),
        Ok(Sign::Negative)
    );
}

/// **A window past a closed chart's seam reads no speed where no tile
/// is.** A tube closed along `u` (its first and last control rows one
/// row), ten cells: over `u` in `[0, 0.3]` it runs a thousand metres out
/// and back at a `v` speed of a millionth, and over the rest it rings
/// round at a `v` speed of one. The loop is the rectangle
/// `[0.4, 1.3] x [0, 1]`, a period past the seam as a lift holds it. Its
/// tiles are the cells under `[0.4, 1]`; the window past the seam,
/// `[1, 1.3]`, is the chart over `[0, 0.3]`, where the boundary runs four
/// thousand metres. The region's metric area is `1.91` and its boundary
/// `4007` (quadrature over the wrapped window), a mean width of
/// `9.5·10⁻⁴`: at a band of `0.01` the face is thinner than the band and
/// reads no side.
///
/// *Breaks if* the boundary's speed is bounded over the tiles alone
/// (`|S_u| ≤ 11` there, against `2·10⁴` past the seam): the reading
/// decides a side up to a band of `0.076`.
#[test]
fn a_window_past_a_closed_charts_seam_reads_no_width_its_boundary_does_not_have() {
    use geom_core::spline::KnotVector;
    let ring = [
        [0.0, 0.0],
        [1000.0, 0.0],
        [1000.0, 0.01],
        [0.0, 0.01],
        [-0.3, 0.1],
        [-0.6, 0.3],
        [-0.6, 0.6],
        [-0.3, 0.8],
        [0.3, 0.8],
        [0.6, 0.5],
        [0.4, 0.1],
        [0.0, 0.0],
    ];
    let rise = [
        1e-6, 1e-6, 1e-6, 1e-6, 1e-6, 1.0, 1.0, 1.0, 1.0, 1.0, 1e-6, 1e-6,
    ];
    let control: Vec<_> = (0..12)
        .flat_map(|i| {
            [0.0, rise[i]].map(move |z| geom_core::Point3::new(ring[i][0], ring[i][1], z))
        })
        .collect();
    let mut ku = vec![0.0; 3];
    ku.extend((1..10).map(|i| f64::from(i) / 10.0));
    ku.extend([1.0; 3]);
    let tube = geom::NurbsSurface::new(
        KnotVector::clamped(ku, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 24],
    )
    .unwrap();
    let cells = super::bezier_cells(&tube).unwrap();
    let window = super::Rect {
        u: (0.4, 1.3),
        v: (0.0, 1.0),
    };
    let read = super::chart_winding_by(
        polygon::<f64>(&[[0.4, 0.0], [1.3, 0.0], [1.3, 1.0], [0.4, 1.0]]),
        super::Tiling::of(&cells, window, [None, None]).unwrap(),
        geom_core::Band::new(0.01, 0.0101).unwrap(),
        super::AreaForm::Green,
    );
    assert!(
        !matches!(read, Ok(Sign::Positive | Sign::Negative)),
        "a face a tenth of the band wide reads a side: {read:?}"
    );
}

/// A bilinear chart from its four corners, `corner[i][j]` at `(u, v) =
/// (i, j)`.
fn bilinear(corner: [[[f64; 3]; 2]; 2]) -> geom::NurbsSurface<f64> {
    use geom_core::spline::KnotVector;
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = [corner[0][0], corner[0][1], corner[1][0], corner[1][1]]
        .map(|[x, y, z]| geom_core::Point3::new(x, y, z))
        .to_vec();
    geom::NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap()
}

/// The unit square read over `chart`'s own tiles at the witness band.
fn read_over(chart: &geom::NurbsSurface<f64>) -> Result<Sign, ChartSideUnread> {
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let cells = super::bezier_cells(chart).unwrap();
    super::chart_winding_by(
        polygon::<f64>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        super::Tiling::of(&cells, unit, [None, None]).unwrap(),
        geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
        super::AreaForm::Green,
    )
}

/// **A region across a fold reads no side.** A bilinear bow-tie in the
/// plane: `S_u × S_v` points up at `(0, 0)` and down at `(1, 1)`, so it
/// vanishes along a curve inside the square and turns there. The square's
/// chart area has a sign, but the chart's orientation is not one over it,
/// so the sign is not a side. The tiles along the curve are quartered while the budget lasts, so the
/// reading ends `Fold`, or `Spent` where the budget ran out first: no
/// side either way.
///
/// *Breaks if* a pair of tiles turned against each other is read past
/// (the square reads `Positive`).
#[test]
fn a_region_across_a_fold_reads_no_side() {
    let bow = bilinear([
        [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        [[1.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
    ]);
    let read = read_over(&bow);
    assert!(
        matches!(read, Err(ChartSideUnread::Fold | ChartSideUnread::Spent)),
        "{read:?}"
    );
}

/// **A chart with no area element is exempt when its budget is spent.**
/// A bilinear chart whose four corners lie on one line: its element is
/// zero everywhere, so every tile it is quartered into reads none. The
/// quartering stops at [`super::TILE_READS`] quarter reads, short of the
/// last rung's depth, and the reading is `Spent` (by the last rung's
/// depth alone it would be `NoLever`, after over five thousand reads).
///
/// *Breaks if* the quarter reads are not capped, or the budget's end is
/// read as a fold or as no lever.
#[test]
fn a_chart_with_no_area_element_is_exempt_when_its_budget_is_spent() {
    let flat = bilinear([
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
        [[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
    ]);
    assert_eq!(read_over(&flat), Err(ChartSideUnread::Spent));
}

/// **A piece is metered at the speeds of the tiles it meets, not the
/// window's fastest.** A bilinear chart of `2 x 2` cells, isometric but
/// for the top right cell, whose far corner is pulled out to
/// `(1000, 1000)`: its speeds run to thousands. The region is an L along
/// the bottom and left, a tenth wide: its window holds the fast cell, but
/// no piece of its boundary meets it. The region is `0.19` of area and
/// `4` of boundary, a mean width of `0.095`, every element at least one:
/// it reads its side at a band of `0.05` to `0.06`.
///
/// *Breaks if* every piece is metered at the window's greatest speeds
/// (a margin under `10⁻⁴`, thin there).
#[test]
fn a_piece_is_metered_at_the_speeds_of_the_tiles_it_meets() {
    use geom_core::spline::KnotVector;
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let control: Vec<_> = (0..3)
        .flat_map(|i| {
            (0..3).map(move |j| {
                let (x, y) = (0.5 * f64::from(i), 0.5 * f64::from(j));
                let far = i == 2 && j == 2;
                geom_core::Point3::new(
                    if far { 1000.0 } else { x },
                    if far { 1000.0 } else { y },
                    0.0,
                )
            })
        })
        .collect();
    let chart = geom::NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap();
    let ell = || {
        polygon::<f64>(&[
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 0.1],
            [0.1, 0.1],
            [0.1, 1.0],
            [0.0, 1.0],
        ])
    };
    let cells = super::bezier_cells(&chart).unwrap();
    let window = super::Trim::reach_of(&ell()).unwrap();
    let read = |chain| {
        super::chart_winding_by(
            chain,
            super::Tiling::of(&cells, window, [None, None]).unwrap(),
            geom_core::Band::new(0.05, 0.06).unwrap(),
            super::AreaForm::Green,
        )
    };
    assert_eq!(read(ell()), Ok(Sign::Positive));
    assert_eq!(read(reversed(ell())), Ok(Sign::Negative));
}

/// **A tile whose element reads small is quartered where it costs the
/// margin.** The one-cell wall of the collapsed-side row, but its `u = 0`
/// row spread a micrometre either way instead of one point: the cell's
/// element reads positive, a millionth or so of the rest of it, so no
/// tile reads zero. At the cell alone the floor is that millionth; the
/// ladder quarters the tile the floor holds back, and the quarters away
/// from the short side read their own elements, so the wall reads its
/// side at a band of a millimetre.
///
/// *Breaks if* only tiles that read no element are quartered: the cell
/// is read whole, and its millionth floor is thin at that band.
#[test]
fn a_small_element_is_quartered_where_it_costs_the_margin() {
    use geom_core::spline::KnotVector;
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = [
        [0.0, -1e-6, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 1e-6, 0.0],
        [0.5, -0.25, 0.3],
        [0.5, 0.0, 0.5],
        [0.5, 0.25, 0.3],
        [1.0, -0.5, 0.0],
        [1.0, 0.0, 0.2],
        [1.0, 0.5, 0.0],
    ]
    .map(|[x, y, z]| geom_core::Point3::new(x, y, z))
    .to_vec();
    let wall = geom::NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap();
    let cells = super::bezier_cells(&wall).unwrap();
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let whole = super::Tiling::of(&cells, unit, [None, None]).unwrap();
    let element = whole.tiles().next().unwrap().element;
    assert!(
        whole.leaves.len() == 1 && element > 0.0 && element < 1e-3,
        "the cell reads one small element: {element}"
    );
    let square = || polygon::<f64>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    assert_eq!(
        super::chart_winding_by(
            square(),
            whole,
            geom_core::Band::new(1e-3, 1.1e-3).unwrap(),
            super::AreaForm::Green
        ),
        Ok(Sign::Positive)
    );
}

/// **A window past a closed chart's seam reads its side through the cells
/// it wraps onto.** A ruled ring of height one over a regular decagon of
/// radius one, ten linear cells closed in `u` with period one: `|S_u|` is
/// ten edges `s = 2·sin(π/10)` long, `|S_v|` one, at right angles. The
/// loop is the rectangle `[0.5, 1.3] x [0, 1]`, eight edges wide, a
/// period past the seam as a lift holds it: a mean width of
/// `8s/(8s + 1) = 0.83`, which the reading meets exactly on this chart.
/// It reads its side at a band of `0.4` to `0.45`, and none at `0.9`.
///
/// *Breaks if* the window past the seam is not tiled by the cells it
/// wraps onto (the boundary there meets no tile and the reading has no
/// lever).
#[test]
fn a_window_past_a_closed_charts_seam_reads_its_side_through_the_cells_it_wraps_onto() {
    use geom_core::spline::KnotVector;
    let corner = |i: usize| {
        let a = core::f64::consts::TAU * (i % 10) as f64 / 10.0;
        [a.cos(), a.sin()]
    };
    let control: Vec<_> = (0..=10)
        .flat_map(|i| {
            let [x, y] = corner(i);
            [0.0, 1.0].map(move |z| geom_core::Point3::new(x, y, z))
        })
        .collect();
    let mut ku = vec![0.0; 2];
    ku.extend((1..10).map(|i| f64::from(i) / 10.0));
    ku.extend([1.0; 2]);
    let ring = geom::NurbsSurface::new(
        KnotVector::clamped(ku, 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 22],
    )
    .unwrap();
    let cells = super::bezier_cells(&ring).unwrap();
    let window = super::Rect {
        u: (0.5, 1.3),
        v: (0.0, 1.0),
    };
    let read = |zero: f64| {
        super::chart_winding_by(
            polygon::<f64>(&[[0.5, 0.0], [1.3, 0.0], [1.3, 1.0], [0.5, 1.0]]),
            super::Tiling::of(&cells, window, [Some(1.0), None]).unwrap(),
            geom_core::Band::new(zero, zero * 1.1).unwrap(),
            super::AreaForm::Green,
        )
    };
    assert_eq!(read(0.4), Ok(Sign::Positive));
    assert_eq!(read(0.9), Err(ChartSideUnread::Thin));
}

/// The dome over the unit square (`x = u`, `y = v` along its sides, a
/// bump of `0.4` at its middle) on `cells x cells` Bézier cells, its
/// knots over `[from, to]` either way: one surface whatever the cells and
/// the knots.
fn dome_on(cells: usize, (from, to): (f64, f64)) -> geom::NurbsSurface<f64> {
    use geom_core::spline::KnotVector;
    let unit: Vec<f64> = [0.0; 3]
        .into_iter()
        .chain((1..cells).map(|i| i as f64 / cells as f64))
        .chain([1.0; 3])
        .collect();
    // The Greville abscissae: a row of them is the line `x = u`.
    let at: Vec<f64> = (0..cells + 2)
        .map(|i| 0.5 * (unit[i + 1] + unit[i + 2]))
        .collect();
    let control: Vec<_> = at
        .iter()
        .flat_map(|&x| {
            at.iter().map(move |&y| {
                geom_core::Point3::new(x, y, 1.0 + 6.4 * x * (1.0 - x) * y * (1.0 - y))
            })
        })
        .collect();
    // Each end knot is the stated number, not `from + (to − from)`.
    let knots = || {
        let k = unit
            .iter()
            .map(|&t| match t {
                0.0 => from,
                1.0 => to,
                t => from + (to - from) * t,
            })
            .collect();
        KnotVector::clamped(k, 2).unwrap()
    };
    let count = control.len();
    geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; count]).unwrap()
}

/// **A face that runs along the far side of its chart is read whatever
/// the chart's knots.** The domed cube's top with its knots over
/// `[0.1, 0.7]` either way: the loop runs along the chart's four sides.
/// Its pieces are held about the domain's start, and `0.7 − 0.1` is not
/// a float, so the far side's held coordinate is not the far end moved
/// by any one rounding of the chart's coordinates. The face is the unit
/// dome all the same, and `main` reads its side.
///
/// *Breaks if* the box and the domain, or the box and the tiles, are
/// read in different coordinates: the far side's box is read past the
/// domain or past its tile, the face reads no lever, and its flipped bit
/// passes.
#[test]
fn a_face_along_the_far_side_of_a_chart_off_zero_reads_its_side() {
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    for knots in [
        (0.0, 1.0),
        (0.25, 1.0),
        (0.1, 0.7),
        (0.2, 0.8),
        (0.3, 1.3),
        (1.52, 9.3),
        (-2.45, -0.63),
    ] {
        let (body, top) = crate::test_support_fixtures::cube_topped_by(dome_on(1, knots));
        assert_eq!(
            super::chart_side(&body, top, band),
            Ok(Sign::Positive),
            "knots over {knots:?}"
        );
    }
}

/// **A fold inside a tile on a collapsed side is a fold.** The chart
/// `x = (u − 0.3)²`, `y = u·v`: its `u = 0` side is one point, and
/// `S_u × S_v = 2u(u − 0.3)·ẑ` turns at `u = 0.3`, so the chart's
/// orientation over `u < 0.3` is against the rest. The loop is the whole
/// chart. Quartered once, the tiles under `u < 0.5` hold both the
/// collapsed side and the fold and read no element; the others read one.
///
/// *Breaks if* a tile on a collapsed side is taken to vanish at that
/// side alone: the reading decides `Positive` off the other tiles.
#[test]
fn a_fold_in_a_tile_on_a_collapsed_side_reads_no_side() {
    use geom_core::spline::KnotVector;
    let c = 0.3_f64;
    // `(u − c)²` and `u` as quadratic Bézier rows.
    let (x, y) = ([c * c, c * c - c, (1.0 - c) * (1.0 - c)], [0.0, 0.5, 1.0]);
    let control: Vec<_> = (0..3)
        .flat_map(|i| [0.0, 1.0].map(move |v| geom_core::Point3::new(x[i], y[i] * v, 0.0)))
        .collect();
    let chart = geom::NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 6],
    )
    .unwrap();
    let cells = super::bezier_cells(&chart).unwrap();
    let window = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let read = super::chart_winding_by(
        polygon::<f64>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        super::Tiling::of(&cells, window, [None, None]).unwrap(),
        geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
        super::AreaForm::Green,
    );
    // `Fold`, or `Spent` where quartering the tiles along the fold ran
    // the budget out: no side either way.
    assert!(
        matches!(read, Err(ChartSideUnread::Fold | ChartSideUnread::Spent)),
        "{read:?}"
    );
}

/// **Boundary past the domain of a chart that is not closed has no
/// speed bound, though its box meets a tile.** The unit dome read under a
/// triangle with a corner half a unit past `u = 0`: each of its sides'
/// boxes meets the dome's one tile, and two of them run on past the
/// domain, on a channel the chart is not closed in, where no speed is
/// read.
///
/// *Breaks if* a box that reaches past an open channel's domain is
/// metered at the tiles it meets (the triangle reads a side).
#[test]
fn boundary_past_an_open_channels_domain_reads_no_lever() {
    let cells = super::bezier_cells(&dome_on(1, (0.0, 1.0))).unwrap();
    let window = super::Rect {
        u: (-0.5, 1.0),
        v: (0.0, 1.0),
    };
    let read = super::chart_winding_by(
        polygon::<f64>(&[[-0.5, 0.5], [1.0, 0.0], [1.0, 1.0]]),
        super::Tiling::of(&cells, window, [None, None]).unwrap(),
        geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
        super::AreaForm::Green,
    );
    assert_eq!(read, Err(ChartSideUnread::NoLever));
}

/// **A stated tile meters only the pieces whose boxes meet it.** The unit
/// square over an isometric tile under it, and beside it, past `u = 2`, a
/// tile whose speeds reach a hundred. No piece's box meets the fast tile,
/// so the square's margin is `2·1·1/4 = 0.5`: a side at a band of `0.4`
/// to `0.45`.
///
/// *Breaks if* a piece is metered at a tile its box does not meet (a
/// margin of `0.005`, thin there).
#[test]
fn a_stated_tile_meters_only_the_pieces_whose_boxes_meet_it() {
    let rect = |u0, u1| super::Rect {
        u: (u0, u1),
        v: (0.0, 1.0),
    };
    let tiling = super::Tiling::of_tiles(vec![
        super::Tile::over(rect(0.0, 1.0), 1.0, 1.0, [1.0, 1.0]),
        super::Tile::over(rect(2.0, 3.0), 1.0, 1.0, [100.0, 100.0]),
    ]);
    assert_eq!(
        super::chart_winding_by(
            polygon::<f64>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
            tiling,
            geom_core::Band::new(0.4, 0.45).unwrap(),
            super::AreaForm::Green,
        ),
        Ok(Sign::Positive)
    );
}

/// The unit dome on one cell, its knots `from` and `to` as stated: the
/// end knot is `to` itself, not `from + (to − from)`.
fn dome_between((from, to): (f64, f64)) -> geom::NurbsSurface<f64> {
    use geom_core::spline::KnotVector;
    let control: Vec<_> = [0.0, 0.5, 1.0]
        .iter()
        .flat_map(|&x| {
            [0.0, 0.5, 1.0].map(move |y| {
                geom_core::Point3::new(x, y, 1.0 + 6.4 * x * (1.0 - x) * y * (1.0 - y))
            })
        })
        .collect();
    let knots = || KnotVector::clamped(vec![from, from, from, to, to, to], 2).unwrap();
    geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap()
}

/// **A face along the far side of a chart whose domain ends nearer zero
/// than it is long is read.** The domed cube's top with its knots over
/// `[−2.45, −0.63]`, `[−0.7, −0.1]` and `[−1.83, 1.32]`, each end knot
/// the stated number. The chains are held about the domain's start, and
/// the far side's held coordinate `to − from` is rounded at a coarser
/// ulp than `to`'s own: moved back into the chart it would lie an ulp of
/// `to` past the domain. The box is read held, against the domain and the
/// tiles held by the same step, so it is not moved back. The face is the
/// unit dome all the same, and `main` reads its side.
///
/// ([`dome_on`] writes its end knot as `from + (to − from)`, the held
/// coordinate moved back, so
/// `a_face_along_the_far_side_of_a_chart_off_zero_reads_its_side` reads
/// these domains with that rounding already in the knots.)
///
/// *Breaks if* the far side's box is moved back into the chart to meet
/// the tiles: it meets none, the face reads no lever or spends its
/// budget, and its flipped bit passes.
#[test]
fn a_face_along_the_far_side_of_a_chart_ending_near_zero_reads_its_side() {
    use crate::validate::ValidationError;
    let tol = geom_core::Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    for knots in [(-2.45, -0.63), (-0.7, -0.1), (-1.83, 1.32)] {
        let (body, top) = crate::test_support_fixtures::cube_topped_by(dome_between(knots));
        assert_eq!(
            super::chart_side(&body, top, band),
            Ok(Sign::Positive),
            "knots over {knots:?}"
        );
        let flipped = body.flipped_face_sense_for_tests(top, tol).unwrap();
        let named = crate::validate_geometric(&flipped, tol)
            .err()
            .into_iter()
            .flatten()
            .any(|e| matches!(e, ValidationError::CurvedSenseInverted { face } if face == top));
        assert!(named, "the flipped top is named, knots over {knots:?}");
    }
}

/// **A straight far side written as a rational piece is read.** The
/// unit dome with its knots over `[0.2, 0.8]`, under the loop round its
/// whole chart, held about the domain's start; the far side `u = 0.8` is
/// a rational quadratic whose middle weight is `0.9`. Its middle node
/// out of homogeneous form, `(a·w)/w`, is not `a` at `f64`, so its box
/// ends an ulp past the domain as held. `main` reads the loop's side.
///
/// *Breaks if* a rational node's rounding out of homogeneous form is
/// read as boundary past an open channel's domain.
#[test]
#[ignore = "red at this PR's head: a rational node's division out of homogeneous form ends its box \
            an ulp past the held domain, and the face reads `NoLever`; held by BOXFINISH's \
            `a-rational-far-side-piece-reads-past-an-open-channels-domain`. \
            Run: cargo nextest run -p topo --run-ignored only -E \
            'test(=spline_trim::area_rows::a_rational_piece_along_the_far_side_reads_its_side)'"]
fn a_rational_piece_along_the_far_side_reads_its_side() {
    let (from, to) = (0.2, 0.8);
    let cells = super::bezier_cells(&dome_between((from, to))).unwrap();
    let window = super::Rect {
        u: (from, to),
        v: (from, to),
    };
    let a = to - from;
    let mut chain = polygon::<f64>(&[[0.0, 0.0], [a, 0.0], [a, a], [0.0, a]]);
    chain[1] = curve(&[[a, 0.0, 1.0], [a, a / 2.0, 0.9], [a, a, 1.0]]);
    let tiling = super::Tiling::of(&cells, window, [None, None])
        .unwrap()
        .held_about([(from, from), (from, from)]);
    assert_eq!(
        super::chart_winding_by(
            chain,
            tiling,
            geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
            super::AreaForm::Green
        ),
        Ok(Sign::Positive)
    );
}

/// **A wall drawn to an apex from a sharply turning rim reads its
/// side.** The cone from the apex `(0, 0, 10)` over the parabola through
/// `(1, 0)`, `(0, 20)`, `(−1, 0)`: one collapsed side, no fold, its
/// element positive off the apex, its normal turning by more than a
/// right angle between the two halves of the rim. The loop is the whole
/// chart.
///
/// *Breaks if* the tiles at a collapsed side, whose middles' normals
/// stand more than a right angle apart, are read as a fold's pair until
/// the budget is spent.
#[test]
#[ignore = "red at this PR's head: the apex tiles of an honest cone over a sharply turning rim \
            read as a fold's pair at every depth and the wall ends `Spent`; held by BOXFINISH's \
            `the-fold-evidence-is-a-point-sampled-normal-pair`. \
            Run: cargo nextest run -p topo --run-ignored only -E \
            'test(=spline_trim::area_rows::a_wall_to_an_apex_from_a_sharply_turning_rim_reads_its_side)'"]
fn a_wall_to_an_apex_from_a_sharply_turning_rim_reads_its_side() {
    use geom_core::spline::KnotVector;
    let rim = [[1.0, 0.0], [0.0, 20.0], [-1.0, 0.0]];
    let control: Vec<_> = (0..3)
        .map(|_| geom_core::Point3::new(0.0, 0.0, 10.0))
        .chain(rim.map(|[x, y]| geom_core::Point3::new(x, y, 0.0)))
        .collect();
    let wall = geom::NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        control,
        vec![1.0; 6],
    )
    .unwrap();
    let cells = super::bezier_cells(&wall).unwrap();
    let window = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let read = super::chart_winding_by(
        polygon::<f64>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        super::Tiling::of(&cells, window, [None, None]).unwrap(),
        geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
        super::AreaForm::Green,
    );
    assert_eq!(read, Ok(Sign::Positive));
}

/// **The first tiling is not charged against the budget.** The dome on
/// `9 x 9` cells over the unit square: its first tiling reads 81 tiles,
/// more than [`super::TILE_READS`], and leaves the whole budget for the
/// quartering.
///
/// *Breaks if* the first tiling's reads count against the budget (the
/// tiling starts spent, or at all).
#[test]
fn the_first_tiling_is_not_charged_against_the_budget() {
    let cells = super::bezier_cells(&dome_on(9, (0.0, 1.0))).unwrap();
    assert!(cells.len() > super::TILE_READS, "{} cells", cells.len());
    let unit = super::Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let tiling = super::Tiling::of(&cells, unit, [None, None]).unwrap();
    assert_eq!(
        (tiling.leaves.len(), tiling.spent, tiling.exhausted),
        (cells.len(), 0, false)
    );
}

/// **A fold read once the budget is spent is `Spent`, not `Fold`.** The
/// bow-tie of [`a_region_across_a_fold_reads_no_side`]: quartering the
/// tiles along its fold spends the budget before the last rung's depth,
/// so the pair it reads may rest on a tile the budget left whole.
///
/// *Breaks if* a fold pair read with the budget spent is named `Fold`.
#[test]
fn a_fold_read_with_the_budget_spent_is_spent() {
    let bow = bilinear([
        [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        [[1.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
    ]);
    assert_eq!(read_over(&bow), Err(ChartSideUnread::Spent));
}

/// **Tiles that meet at a corner alone are no fold's pair.** The unit
/// square over a stated tile under it, isometric, its normal up, and a
/// tile touching it at the corner `(1, 1)` alone that reads no element,
/// its normal down (stated at a hundredth of the area, so the floor
/// holds back little). They share no stretch of edge, so no fold is
/// read, and the square reads its side.
///
/// *Breaks if* a pair is read off tiles that touch at a corner.
#[test]
fn tiles_meeting_at_a_corner_alone_are_no_folds_pair() {
    let rect = |u0, v0| super::Rect {
        u: (u0, u0 + 1.0),
        v: (v0, v0 + 1.0),
    };
    let up = super::Tile {
        normal: Some([0.0, 0.0, 1.0]),
        ..super::Tile::over(rect(0.0, 0.0), 1.0, 1.0, [1.0, 1.0])
    };
    let down = super::Tile {
        normal: Some([0.0, 0.0, -1.0]),
        ..super::Tile::over(rect(1.0, 1.0), 0.01, 0.0, [1.0, 1.0])
    };
    assert_eq!(
        super::chart_winding_by(
            polygon::<f64>(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
            super::Tiling::of_tiles(vec![up, down]),
            geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
            super::AreaForm::Green,
        ),
        Ok(Sign::Positive)
    );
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

/// **A wound band reads its side through the tiles, beside a collapsed
/// side.** A decagonal pyramid of height one, closed along `u` with period
/// one (ten linear cells round), its `v = 0` side the apex. The band is
/// the whole chart: its floor along the apex in `+u`, its roof along the
/// base in `−u`, each once round. The strip form reads its area; the
/// tiles meter it, those at the apex reading no element and quartered
/// as a collapsed side's are. It reads `Positive`, run the other way
/// `Negative`.
///
/// *Breaks if* the strip form is read past the tiling (its sum skipped,
/// or its sign swapped). The window here is the domain itself, so no copy
/// through the period meets it: review 3's
/// `a_wound_band_beside_a_collapsed_side_reads_its_side_anywhere_on_the_period`
/// holds the copies.
#[test]
fn a_wound_band_beside_a_collapsed_side_reads_its_side_through_the_tiles() {
    use geom_core::spline::KnotVector;
    let corner = |i: usize| {
        let a = core::f64::consts::TAU * (i % 10) as f64 / 10.0;
        [a.cos(), a.sin()]
    };
    let control: Vec<_> = (0..=10)
        .flat_map(|i| {
            let [x, y] = corner(i);
            [
                geom_core::Point3::new(0.0, 0.0, 1.0),
                geom_core::Point3::new(x, y, 0.0),
            ]
        })
        .collect();
    let mut ku = vec![0.0; 2];
    ku.extend((1..10).map(|i| f64::from(i) / 10.0));
    ku.extend([1.0; 2]);
    let pyramid = geom::NurbsSurface::new(
        KnotVector::clamped(ku, 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 22],
    )
    .unwrap();
    let cells = super::bezier_cells(&pyramid).unwrap();
    let band = || {
        vec![
            Piece::segment(node(0.0, 0.0, 1.0), node(1.0, 0.0, 1.0)),
            Piece::segment(node(1.0, 1.0, 1.0), node(0.0, 1.0, 1.0)),
        ]
    };
    let read = |chain: Vec<Piece<f64>>| {
        let window = super::Trim::reach_of(&chain).unwrap();
        super::chart_winding_by(
            chain,
            super::Tiling::of(&cells, window, [Some(1.0), None]).unwrap(),
            geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
            super::AreaForm::Strip {
                along: super::Channel::U,
                anchor: 0.5,
            },
        )
    };
    assert_eq!(read(band()), Ok(Sign::Positive));
    assert_eq!(read(reversed(band())), Ok(Sign::Negative));
}

/// **The shift between held and chart coordinates rounds outward at an
/// origin that is a bracket.** `[1, 2]` held about an origin bracketed in
/// `[0.1, 0.3]` is every `x − o` for `x` in it and `o` in the bracket:
/// `[0.7, 1.9]`, which the held rect must enclose; moved back, `[1.1,
/// 2.3]`. An unbounded end stays unbounded.
///
/// *Breaks if* an end is moved by the bracket's nearer end (the held
/// rect `[0.9, 1.7]`, inside the truth).
#[test]
fn the_shift_between_held_and_chart_coordinates_rounds_outward_at_a_bracket() {
    let r = super::Rect {
        u: (1.0, 2.0),
        v: (f64::NEG_INFINITY, 5.0),
    };
    let origin = [(0.1, 0.3), (0.0, 0.0)];
    let held = super::held_out(r, origin);
    assert!(
        held.u.0 <= 0.7 && held.u.1 >= 1.9 && held.u.0 > 0.69 && held.u.1 < 1.91,
        "held {:?}",
        held.u
    );
    let chart = super::moved_out(r, origin);
    assert!(
        chart.u.0 <= 1.1 && chart.u.1 >= 2.3 && chart.u.0 > 1.09 && chart.u.1 < 2.31,
        "moved {:?}",
        chart.u
    );
    assert_eq!(held.v.0, f64::NEG_INFINITY, "an unbounded end");
}
