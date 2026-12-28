//! **A curve's pieces cut to a cell's columns** ([`super::Pieces::cut_to`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Interval;
use geom_core::test_support::RawEnds as _;

use super::{
    Axis, CUTS, ChartCurve, PIECES, Pieces, RATE_SPAN, Run, general_net, monotone_run, runs,
};

const SPAN: (f64, f64) = (0.0, 1.0);

fn row(pts: &[(f64, f64)]) -> ChartCurve {
    ChartCurve::of(general_net(pts, SPAN).0, SPAN, false).expect("a chart curve")
}

/// A plane, whose chart repeats on neither axis.
fn plane() -> geom::Surface<Interval> {
    geom::Surface::Plane {
        frame: geom::Frame::new(
            geom_core::Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        ),
    }
    .fixture_at(geom_core::lift::Embed)
}

/// The pieces follow one another from the span's start to its end.
fn assert_covers(p: &Pieces<'_>) {
    let ends: Vec<(f64, f64)> = p.t.iter().map(|t| (t.lo(), t.hi())).collect();
    assert_eq!((ends[0].0, ends[ends.len() - 1].1), SPAN);
    for pair in ends.windows(2) {
        assert_eq!(
            pair[0].1.to_bits(),
            pair[1].0.to_bits(),
            "each piece starts where the one before it ends: {pair:?}"
        );
    }
}

/// **A turn just outside the columns leaves two runs, one either side.**
/// `u = 4t(1 − t)` turns at 1, and the columns end at 0.9995. The span's own
/// pieces beside the turn reach from below the columns to past them, so the
/// two passes over the columns are one run, which turns back and is no graph.
/// Cut to the columns, the turn's pieces miss them: one run rises across them
/// and the other falls. Red where the pieces are the span's alone, or where a
/// piece past the columns stays in the run.
#[test]
fn a_turn_just_outside_the_columns_leaves_two_runs() {
    let c = row(&[(0.0, 0.0), (2.0, 0.5), (0.0, 1.0)]);
    let (columns, surface) = ((0.9990, 0.9995), plane());
    let p = Pieces::of(&c, Axis::U, SPAN, false);
    let senses = |p: &Pieces<'_>, all: Vec<Run>| -> Vec<Option<bool>> {
        all.into_iter()
            .map(|run| monotone_run(p, run, columns, None).map(|(_, rising)| rising))
            .collect()
    };
    let whole = runs(&p, &surface, columns).expect("runs");
    let cut = p.cut_to(&whole, columns).expect("a piece past the columns");
    assert_eq!(senses(&p, whole), [None], "the premise: one run that turns");
    assert_covers(&cut);
    let all = runs(&cut, &surface, columns).expect("runs");
    assert_eq!(senses(&cut, all), [Some(true), Some(false)]);
}

/// **A turn inside the columns is no graph, however fine the pieces.** Red
/// where the cut drops the piece the curve turns in.
#[test]
fn a_turn_inside_the_columns_is_no_graph() {
    let c = row(&[(0.0, 0.0), (2.0, 0.5), (0.0, 1.0)]);
    let (columns, surface) = ((0.9990, 1.0001), plane());
    let p = Pieces::of(&c, Axis::U, SPAN, false);
    let whole = runs(&p, &surface, columns).expect("runs");
    let cut = p.cut_to(&whole, columns).expect("pieces past the columns");
    assert_covers(&cut);
    let all = runs(&cut, &surface, columns).expect("runs");
    assert_eq!(all.len(), 1, "one run, through the turn: {all:?}");
    assert!(monotone_run(&cut, all[0].clone(), columns, None).is_none());
}

/// **Pieces that fit the columns are left as they are**, and nothing is cut.
#[test]
fn pieces_that_fit_the_columns_are_not_cut() {
    let c = row(&[(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)]);
    let p = Pieces::of(&c, Axis::U, SPAN, false);
    let columns = (0.4, 0.5);
    let all = runs(&p, &plane(), columns).expect("runs");
    assert!(p.cut_to(&all, columns).is_none());
}

/// **A curve that keeps to one column is not cut**: no piece of it is ever told
/// to advance, and none reaches wider than the columns.
#[test]
fn a_curve_that_keeps_to_one_column_is_not_cut() {
    let c = row(&[(0.5, 0.0), (0.5, 0.5), (0.5, 1.0)]);
    let p = Pieces::of(&c, Axis::U, SPAN, false);
    let columns = (0.4, 0.6);
    let all = runs(&p, &plane(), columns).expect("runs");
    assert!(p.cut_to(&all, columns).is_none());
}

/// **The cutting stops**: over columns no piece can be cut down to, at
/// [`RATE_SPAN`] of a piece, and never past [`CUTS`] cuts.
#[test]
fn over_columns_too_narrow_to_reach_the_cutting_stops() {
    let c = row(&[(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)]);
    let p = Pieces::of(&c, Axis::U, SPAN, false);
    let columns = (0.3, 0.3 + 1e-13);
    let all = runs(&p, &plane(), columns).expect("runs");
    let cut = p.cut_to(&all, columns).expect("every piece is wider");
    assert_covers(&cut);
    assert!(cut.t.len() <= PIECES + CUTS, "{} pieces", cut.t.len());
    #[allow(clippy::cast_precision_loss)]
    let least = RATE_SPAN / PIECES as f64;
    let shortest = cut.t.iter().map(|t| t.hi() - t.lo()).fold(1.0, f64::min);
    assert!(
        (0.5 * least..=least).contains(&shortest),
        "halved to the least length and no further: {shortest:e}"
    );
}
