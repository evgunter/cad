//! **The signed chart area's sign, read off stated chains**
//! ([`super::signed_area_sign`], the reading under
//! [`super::chart_side`]): the orientation it takes, the lune term's
//! part in the enclosure, rings, rational pieces, and the chains it
//! reads no sign off.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{ChartSideUnread, Node, Piece};
use crate::pcurves::SplineTrimGap;
use geom_core::{Bounds, Decide, Interval, Real, Sign};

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
        super::Tiling::isometric(),
        geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
    )
}

/// A tile of chart area `area` whose area element is at least `element`,
/// on an isometric chart's speeds.
fn tile(area: f64, element: f64) -> super::Tile {
    super::Tile {
        area: Interval::from_f64(area),
        element,
        sup: [1.0, 1.0],
    }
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
        super::chart_winding(
            chain,
            super::Tiling::of_tiles(vec![tile(0.75, 1.0), tile(0.25, 0.01)]),
            band,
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
        super::chart_winding(square(), uncovered(), band(0.3, 0.35)),
        Ok(Sign::Positive),
        "uncovered"
    );
    assert_eq!(
        super::chart_winding(square(), uncovered(), band(0.4, 0.45)),
        Err(ChartSideUnread::Undecided),
        "uncovered"
    );
    assert_eq!(
        super::chart_winding(square(), super::Tiling::of_tiles(vec![]), band(0.3, 0.35)),
        Err(ChartSideUnread::NoLever),
        "no tile reads an element"
    );
}

/// **A window past the chart's cells is tiled where the cells are, and
/// the rest is held back.** The domed cube's top on `[0, 1]²` read over
/// the window `[−0.5, 1] x [0, 1]`: its tiles hold the unit square, and
/// the half of the window left of it is uncovered.
///
/// *Breaks if* the uncovered part is read as zero, or as the whole
/// window.
#[test]
fn a_window_past_the_charts_cells_holds_back_what_no_tile_covers() {
    let (body, top) = cube_with_top_over(1.0);
    let surface = body.face_surface(top).unwrap();
    let chart = surface.spline_chart().unwrap();
    let cells = super::bezier_cells(&chart.value_view()).unwrap();
    let window = super::Rect {
        u: (-0.5, 1.0),
        v: (0.0, 1.0),
    };
    let tiling = super::Tiling::of(&cells, window).unwrap();
    let held: f64 = tiling.read.iter().map(|t| t.area.hi()).sum();
    assert!(
        (held - 1.0).abs() < 1e-12,
        "the tiles hold the chart: {held}"
    );
    assert!(
        (0.5..0.5 + 1e-12).contains(&tiling.uncovered),
        "the rest of the window: {}",
        tiling.uncovered
    );
}
