//! **A row with no form past its vertex folds back past a curved next edge**
//! ([`graph_read`]'s fold-back, its curved arm). Each face is
//! [`spline_corner`]'s on [`floor`], whose chart is the plane's own, of
//! speed one: the read curve (edge 0) a Bézier from the vertex `(1, 0)`, and
//! the next edge (20) a Bézier from `(0, 0)` to the vertex, so every point
//! the rows hold is read off the two control polygons.
//!
//! The square corner is [`SQUARE`]'s: the curve leaves the vertex straight up
//! the `v` axis, so it is read over `v`, coming down to the vertex; the next
//! edge leaves it along `v = 0`, so it holds the vertex's own column and
//! advances along none. No run reads that corner (the run's advance is of
//! one strict sign, [`curve_onward`]): it is the corner the fold-back reads.

use super::*;

test_utils::gated_to![
    "crates/topo/src/injective.rs",
    "crates/topo/src/injective/presentation_rows/curved_fold_rows.rs",
];

/// The curve leaving `(1, 0)` up the `v` axis, then over to `(0, 1)`: square
/// to the chart's axes at the vertex, its face toward the origin.
const SQUARE: [(f64, f64); 3] = [(1.0, 0.0), (1.0, 0.6), (0.0, 1.0)];

/// The Bézier on `ctrl`, run forward, as edge `n` of [`floor`] from vertex
/// `ends[0]` to `ends[1]`: a spline with no form past its span, as
/// [`spline_corner`]'s curve is.
fn spline_rim(n: u64, ends: [u64; 2], ctrl: &[(f64, f64)]) -> Rim {
    let degree = ctrl.len() - 1;
    let knots: Vec<f64> = core::iter::repeat_n(0.0, ctrl.len())
        .chain(core::iter::repeat_n(1.0, ctrl.len()))
        .collect();
    let net = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(knots, degree).expect("knots"),
        ctrl.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        vec![1.0; ctrl.len()],
    )
    .expect("the curve");
    let carrier = Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed);
    Rim {
        stated: None,
        key: edge(n),
        arc: Some(RunEdge::new(carrier, (iv0(0.0), iv0(1.0)))),
        ends: ends.map(vertex),
        uses: vec![Use {
            plus: true,
            image: None,
            iso: None,
            curve: None,
        }],
        ..Rim::bare()
    }
}

/// The next edge, a cubic from `(0, 0)` to the vertex along `v = 0`, its two
/// inner control points lifted by `lift` and `lift_near` (the one nearer the
/// vertex): of `0`, `0`, a straight spline in the vertex's own column.
fn next_edge(lift: f64, lift_near: f64) -> Rim {
    spline_rim(
        20,
        [3, 1],
        &[
            (0.0, 0.0),
            (1.0 / 3.0, lift),
            (2.0 / 3.0, lift_near),
            (1.0, 0.0),
        ],
    )
}

/// The cell about the vertex every row reads.
const CELL: ((f64, f64), (f64, f64)) = ((0.98, 1.02), (-0.02, 0.02));

/// A presented rectangle's `v` range, whether its curve is read past nothing
/// (no `past`, no `run`), and its `u` range.
type Folded = ((f64, f64), bool, (f64, f64));

/// The cell about the vertex as [`Folded`], or why it is not presented.
fn read(b: &Boundary) -> Result<Folded, Unpresented> {
    at_spline_corner(b, CELL.0, CELL.1, |p| {
        let p = p?;
        let Presentation::Of(q) = &p else {
            panic!("one piece: {:?}", p.pieces().len());
        };
        let Zero::Curve(Side::XHi, c) = &q.zero else {
            panic!("the curve is the zero, read over `v`: {:?}", q.zero);
        };
        assert!(
            q.x.0 <= 0.99 && 0.99 <= q.x.1,
            "R holds the face's columns beside the vertex: {:?}",
            q.x
        );
        Ok((q.y, c.past.is_none() && c.run.is_none(), q.x))
    })
}

/// `R` stops at the vertex's column `v = 0`, within the band of it.
fn stops_at_column(v: (f64, f64)) -> bool {
    -1e-9 < v.0 && v.0 <= 0.0
}

/// **A square corner of two splines folds back at the vertex's column.**
/// [`SQUARE`]'s curve and the straight spline along `v = 0`: the next edge
/// leaves the vertex onto the face's side (`u` falls off the curve's graph
/// `u = g(v)` toward the origin) and holds the vertex's column `v = 0`, so
/// the face has no point below it. The cell is presented by `R` stopping
/// at that column, the curve down to the vertex its zero, read past
/// nothing; `R` holds the face's points above it.
///
/// Red if the fold-back past a curved edge is dropped (no run reads the
/// corner: the next edge advances along no column), or if it asks the
/// run's advance of the next edge.
#[test]
fn a_square_corner_of_two_splines_folds_back_at_the_vertexs_column() {
    let b = spline_corner(&SQUARE, next_edge(0.0, 0.0), Vec::new());
    let (v, alone, _) = read(&b).expect("the corner is presented");
    assert!(alone, "the curve is read up to the vertex and past nothing");
    assert!(stops_at_column(v), "R stops at the vertex's column: {v:?}");
    assert!(v.1 >= 0.01, "R holds the face above the column: {v:?}");
}

/// **The fold-back with the vertex at the curve's finish.** As
/// [`a_square_corner_of_two_splines_folds_back_at_the_vertexs_column`], the
/// curve's parameter reversed, so the run read comes to the vertex the
/// other way along its parameter; the same rectangle.
///
/// Red if the fold-back reads the next edge's reach only one way along the
/// columns, or the vertex only at the curve's start.
#[test]
fn a_square_corner_of_two_splines_folds_back_at_the_curves_finish() {
    let b = spline_corner_at_finish(&SQUARE, next_edge(0.0, 0.0), Vec::new());
    let (v, alone, _) = read(&b).expect("the corner is presented");
    assert!(alone, "the curve is read up to the vertex and past nothing");
    assert!(stops_at_column(v), "R stops at the vertex's column: {v:?}");
}

/// **A next edge that bows back over the curve's columns folds back.** The
/// next edge's inner points lifted to `v = 0.004`: it leaves the vertex onto
/// the face's side and up into the columns the curve came down, turning back
/// across them, so its advance changes sign; every piece of it in `R` is
/// above the vertex's column. `R` stops at that column.
///
/// Red if the fold-back asks the next edge to stay in the vertex's column
/// rather than behind it.
#[test]
fn a_next_edge_bowed_back_over_the_curves_columns_folds_back() {
    let b = spline_corner(&SQUARE, next_edge(0.004, 0.004), Vec::new());
    let (v, alone, _) = read(&b).expect("the corner is presented");
    assert!(alone, "the curve is read up to the vertex and past nothing");
    assert!(stops_at_column(v), "R stops at the vertex's column: {v:?}");
}

/// **A next edge that bows past the vertex's column within the band folds
/// back at its farthest piece.** The inner point nearer the vertex dropped
/// to `v = −3·10⁻¹³`: the next edge, `(t, 3t²(1 − t)·lift)` (its control
/// points' `u` evenly spaced), dips below the vertex's column, by some
/// hundredths of a picometre where it is in the cell's columns, well within
/// the band of the vertex, and the face reaches down there with it. `R`
/// stops past that dip, so it holds the face's points there.
///
/// Red if `R` stops at the vertex's column, not at the next edge's reach.
#[test]
fn a_next_edge_bowed_past_the_column_within_the_band_folds_back_at_its_reach() {
    let lift = -3e-13;
    let b = spline_corner(&SQUARE, next_edge(0.0, lift), Vec::new());
    let (v, alone, u) = read(&b).expect("the corner is presented");
    assert!(alone, "the curve is read up to the vertex and past nothing");
    // Over `R`'s columns `u ≥ u₀ > ⅔` the edge's height is least at `u₀`.
    let dip = height(u.0, lift);
    assert!(dip < 0.0, "the edge dips in R's columns: {dip} at {u:?}");
    assert!(v.0 <= dip, "R reaches the next edge's dip {dip}: {v:?}");
    assert!(v.0 > -1e-9, "R stops within the band of the column: {v:?}");
}

/// The next edge's height `3u²(1 − u)·lift` at `u`, where its inner point
/// nearer the vertex is lifted by `lift` ([`next_edge`]).
fn height(u: f64, lift: f64) -> f64 {
    3.0 * u * u * (1.0 - u) * lift
}

/// **A next edge that bows past the vertex's column beyond the band is not
/// folded back.** The inner point nearer the vertex dropped to `v = −0.004`:
/// the next edge leaves the vertex onto the face's side but down past the
/// vertex's column, by about two thousandths at its deepest, and comes back
/// up to `(0, 0)`, so the face reaches below the column by that much; nor
/// is it one run with the curve, its advance changing sign. The cell is not
/// presented.
///
/// Red if the fold-back drops its "within the band of the column" test: it
/// would present `R` past the curve's end, over columns the curve has no
/// point in.
#[test]
fn a_next_edge_bowed_past_the_column_beyond_the_band_is_not_folded_back() {
    let b = spline_corner(&SQUARE, next_edge(0.0, -0.004), Vec::new());
    assert_eq!(
        read(&b).map(|(v, ..)| v),
        Err(Unpresented::Local(None)),
        "the corner is not presented"
    );
}

/// **A reflex square corner of two splines is not folded back.** The next
/// edge comes to the vertex from `(2, 0)` along `v = 0`, so it leaves the
/// vertex away from the face, which is the three quarters about it. No
/// reading holds at any depth.
///
/// Red if the fold-back drops its "onto the face's side" test: it would
/// present `R` stopped at the vertex's column, where the face runs on.
#[test]
fn a_reflex_square_corner_of_two_splines_is_not_folded_back() {
    let b = spline_corner(
        &SQUARE,
        spline_rim(
            20,
            [3, 1],
            &[(2.0, 0.0), (5.0 / 3.0, 0.0), (4.0 / 3.0, 0.0), (1.0, 0.0)],
        ),
        Vec::new(),
    );
    let got = read(&b);
    assert!(got.is_err(), "the corner is not presented: {got:?}");
}

/// A degree-1 next edge on [`SQUARE`]'s corner from `(0, 0)` to the vertex
/// that, run from the vertex, leaves `R` toward the face, goes round below
/// the vertex outside `R`, comes back into `R` on the curve's far side at
/// `u ≈ 1.005…1.02`, `v ≈ 0.01`, moving onto the face's side the whole time
/// it is in `R`, then leaves `R` up `v` and goes on round to `(0, 0)`,
/// crossing nothing.
fn returning_next_edge() -> Rim {
    let ctrl = [
        (0.0, 0.0),
        (0.9, 0.0),
        (0.9, -0.15),
        (1.15, -0.15),
        (1.15, 0.025),
        (1.001, 0.025),
        (1.005, 0.01),
        (1.1, 0.01),
        (1.1, -0.1),
        (0.95, -0.1),
        (0.95, 0.0),
        (1.0, 0.0),
    ];
    let n = ctrl.len();
    let knots: Vec<f64> = [0.0, 0.0]
        .into_iter()
        .chain((1..n - 1).map(|i| i as f64 / (n - 1) as f64))
        .chain([1.0, 1.0])
        .collect();
    let net = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(knots, 1).expect("knots"),
        ctrl.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        vec![1.0; n],
    )
    .expect("the curve");
    let carrier = Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed);
    Rim {
        stated: None,
        key: edge(20),
        arc: Some(RunEdge::new(carrier, (iv0(0.0), iv0(1.0)))),
        ends: [vertex(3), vertex(1)],
        uses: vec![Use {
            plus: true,
            image: None,
            iso: None,
            curve: None,
        }],
        ..Rim::bare()
    }
}

/// **A next edge that comes back into `R` on the curve's far side is not
/// folded back.** [`returning_next_edge`]: where it comes back into `R` the
/// face holds points on the curve's far side (`(1.01, 0.012)`), so `R`
/// stopped at the vertex's column, the curve its zero, would misread them.
/// The fold-back asks no column advance of the next edge, so the walk's
/// `gone` is the one guard that refuses the return ([`walk_from_vertex`]).
///
/// Red if `gone` is dropped on the fold-back's walk.
#[test]
fn a_next_edge_returning_into_r_on_the_curves_far_side_is_not_folded_back() {
    let b = spline_corner(&SQUARE, returning_next_edge(), Vec::new());
    assert_eq!(
        read(&b).map(|(v, ..)| v),
        Err(Unpresented::Local(None)),
        "the corner is not presented"
    );
}

/// **A wall in reach below the vertex's column refuses the fold-back.** As
/// [`a_square_corner_of_two_splines_folds_back_at_the_vertexs_column`], with
/// a third edge across the cell at `v = −0.01`: it bounds the face below the
/// column, where `R` stopped at that column would miss it. Step 2 reads it
/// beside the curve, and [`graph_beside`] admits no wall on a chart with no
/// harmonic form; the fold-back's own "no wall beside" is a second guard.
///
/// An end-to-end row: red only if both give way.
#[test]
fn a_wall_in_reach_below_the_column_refuses_the_curved_fold_back() {
    let b = spline_corner(
        &SQUARE,
        next_edge(0.0, 0.0),
        vec![segment(21, [4, 5], (0.5, -0.01), (1.5, -0.01))],
    );
    let got = read(&b);
    assert!(got.is_err(), "the corner is not presented: {got:?}");
}

/// [`SQUARE`] mirrored across `v = 0` and run toward the vertex, so the run
/// read comes up to the vertex and the face is the quarter below `v = 0`
/// toward the origin; the next edge runs from the vertex to `(0, 0)` along
/// `v = 0`, its inner point nearer the vertex lifted by `lift`.
fn from_below(lift: f64) -> Boundary {
    let mirrored: Vec<(f64, f64)> = SQUARE.iter().map(|&(u, v)| (u, -v)).collect();
    let next = spline_rim(
        20,
        [1, 3],
        &[(1.0, 0.0), (2.0 / 3.0, lift), (1.0 / 3.0, 0.0), (0.0, 0.0)],
    );
    let mut b = spline_corner(&mirrored, next, Vec::new());
    b.edges[0].uses[0].plus = false;
    b.with_tier_3_read()
}

/// **The fold-back the other way along the columns.** [`from_below`]: the
/// run read comes up to the vertex, so the way onward past it is up `v`, and
/// `R` stops at the vertex's column from below. The next edge's inner point
/// nearer the vertex lifted to `3·10⁻¹³`: it rises past the column by some
/// hundredths of a picometre in the cell's columns, within the band, and `R`
/// reaches up past it.
///
/// Red if the reach is read the same way whichever way the run comes to the
/// vertex.
#[test]
fn a_square_corner_folds_back_the_other_way_along_the_columns() {
    let lift = 3e-13;
    let (v, alone, u) = read(&from_below(lift)).expect("the corner is presented");
    assert!(alone, "the curve is read up to the vertex and past nothing");
    // Run from the vertex, the edge is `(1 − s, 3s(1 − s)²·lift)`, so at `u`
    // its height is [`height`]'s, greatest over `R`'s columns at their least.
    let rise = height(u.0, lift);
    assert!(rise > 0.0, "the edge rises in R's columns: {rise} at {u:?}");
    assert!(v.1 >= rise, "R reaches the next edge's rise {rise}: {v:?}");
    assert!(v.1 < 1e-9, "R stops within the band of the column: {v:?}");
    assert!(v.0 <= -0.01, "R holds the face below the column: {v:?}");
}

/// Whether the cell about the vertex is presented where the corner's second
/// presentation is asked for ([`Piece::folded`]).
fn read_asked_folded(b: &Boundary) -> bool {
    let (s, local) = (
        floor(),
        Local {
            edges: (0..b.edges.len()).collect(),
            vertices: vec![vertex(1)],
        },
    );
    let piece = Piece {
        toward: None,
        folded: true,
        face: FaceKey::default(),
        surface: &s,
        whole: false,
        boundary: b,
        u: CELL.0,
        v: CELL.1,
        local: &local,
        ball: Ball::holding(origin(), origin()),
    };
    present_plane(&piece, &[0], &[], band()).is_ok()
}

/// **Asked for its second presentation, a corner is folded back no more freely**:
/// a next edge that comes back into `R` on the curve's far side
/// ([`returning_next_edge`]), one that dips past the vertex's column beyond the
/// band, and a horn, whose next edge leaves back along the curve's own ray, tied
/// there by tier 3 or not, are not presented; the square corner is. Red if the
/// request drops a guard of the fold-back.
#[test]
fn a_corner_asked_for_its_second_presentation_keeps_every_guard() {
    let of = |next: Rim| spline_corner(&SQUARE, next, Vec::new());
    assert!(read_asked_folded(&of(next_edge(0.0, 0.0))), "square");
    assert!(!read_asked_folded(&of(returning_next_edge())), "returning");
    assert!(!read_asked_folded(&of(next_edge(0.0, -0.004))), "dipping");
    let horn = || {
        let ctrl = [(0.0, 0.0), (0.5, 0.6), (1.0, 0.3), (1.0, 0.0)];
        of(spline_rim(20, [3, 1], &ctrl))
    };
    assert!(!read_asked_folded(&horn()), "a horn");
    let way = |x: f64, y: f64| Vec3::new(iv0(x), iv0(y), iv0(0.0));
    let edges = [edge(0), edge(20)];
    let tied = horn().with_tie_between(vertex(1), edges, way(0.0, 1.0), way(-1.0, 0.0));
    assert!(!read_asked_folded(&tied), "a tied horn");
}
