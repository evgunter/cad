//! **A curve's pieces cut to a cell's columns** ([`super::Pieces::cut_to`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Interval;
use geom_core::test_support::RawEnds as _;

use super::{
    Axis, CUT_HALVINGS, CUTS, ChartCurve, End, PIECES, Pieces, Run, TURN, general_net,
    monotone_run, runs,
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

/// **The cutting stops**: over columns no piece can be cut down to, at the
/// [`CUT_HALVINGS`]th halving of a piece.
#[test]
fn over_columns_too_narrow_to_reach_the_cutting_stops() {
    let c = row(&[(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)]);
    let p = Pieces::of(&c, Axis::U, SPAN, false);
    let columns = (0.3, 0.3 + 1e-13);
    let all = runs(&p, &plane(), columns).expect("runs");
    let cut = p.cut_to(&all, columns).expect("every piece is wider");
    assert_covers(&cut);
    #[allow(clippy::cast_precision_loss)]
    let least = 0.5_f64.powi(CUT_HALVINGS as i32) / PIECES as f64;
    let shortest = cut.t.iter().map(|t| t.hi() - t.lo()).fold(1.0, f64::min);
    assert!(
        (shortest / least - 1.0).abs() < 1e-6,
        "halved to the least length and no further: {shortest:e} of {least:e}"
    );
}

/// **A cell's cuts are counted**: a curve that crosses the columns eighteen
/// times would take nine halvings at each, and gets [`CUTS`] in all, the
/// pieces still one after another.
#[test]
fn a_curve_that_crosses_again_and_again_is_cut_a_bounded_number_of_times() {
    let zigzag: Vec<(f64, f64)> = (0..20)
        .map(|i| (f64::from(i % 2), f64::from(i) / 19.0))
        .collect();
    let c = row(&zigzag);
    let p = Pieces::of(&c, Axis::U, SPAN, false);
    let columns = (0.5, 0.5005);
    let all = runs(&p, &plane(), columns).expect("runs");
    let cut = p.cut_to(&all, columns).expect("every piece is wider");
    assert_covers(&cut);
    assert_eq!(cut.t.len(), PIECES + CUTS);
}

/// **A curve cut finer still ends at its ends**: one that stops inside the
/// columns is read up to its own end there ([`super::reaches_end`]), which is
/// past the [`PIECES`]th piece once any is cut. Red where the end is looked for
/// at the span's own count.
#[test]
fn a_curve_cut_finer_ends_at_its_own_end() {
    let c = row(&[(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)]);
    let p = Pieces::of(&c, Axis::U, SPAN, false);
    for (columns, stop) in [((-0.01, 0.005), End::Start), ((0.995, 1.01), End::Finish)] {
        let all = runs(&p, &plane(), columns).expect("runs");
        let cut = p.cut_to(&all, columns).expect("a piece past the columns");
        let mut all = runs(&cut, &plane(), columns).expect("runs");
        assert_eq!(all.len(), 1, "{stop:?}: {all:?}");
        let run = all.swap_remove(0);
        assert!(monotone_run(&cut, run.clone(), columns, Some(stop)).is_some());
        assert!(
            monotone_run(&cut, run, columns, None).is_none(),
            "{stop:?}: it stops inside the columns"
        );
    }
}

/// **A closed curve cut finer runs on through its join from its last piece to
/// its first, and none between is passed over.** The curve goes once round a
/// cylinder and dips back just before its join, inside the columns: no graph.
/// The pieces beside the join are cut, so the last is past the [`PIECES`]th.
/// Red, and a curve that turns back read as a graph, where [`Pieces::next`] or
/// [`Pieces::prev`] steps over the join at the span's own count: the dip lies
/// in the pieces stepped over.
#[test]
fn a_dip_before_the_join_of_a_curve_cut_finer_is_no_graph() {
    // A turn in 256 steps, the last four up, back down and up again.
    let mut pts: Vec<(f64, f64)> = (0..256)
        .map(|i| (TURN * f64::from(i) / 255.0, 0.0))
        .collect();
    for (at, u) in [(251, -0.06), (252, -0.005), (253, -0.025), (254, -0.01)] {
        pts[at].0 = TURN + u;
    }
    let c = ChartCurve::of(general_net(&pts, SPAN).0, SPAN, true).expect("a chart curve");
    let surface = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            geom_core::Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
    .fixture_at(geom_core::lift::Embed);
    let columns = (TURN - 0.04, TURN + 0.01);
    let p = Pieces::of(&c, Axis::U, SPAN, true);
    assert_eq!(p.wind, 1, "the premise: once round");
    let whole = runs(&p, &surface, columns).expect("runs");
    let cut = p.cut_to(&whole, columns).expect("a piece past the columns");
    assert_covers(&cut);
    let all = runs(&cut, &surface, columns).expect("runs");
    let mut joined = 0;
    for run in all {
        assert!(
            monotone_run(&cut, run.clone(), columns, None).is_none(),
            "a run that dips back is no graph: {run:?}"
        );
        // Its part from the join on, read back over the join from there.
        let Some(join) = run.iter().position(|&((_, i), _)| i == 0) else {
            continue;
        };
        let on: Run = run[join..].iter().map(|&(node, _)| (node, 0)).collect();
        assert!(
            monotone_run(&cut, on.clone(), columns, None).is_none(),
            "one piece back it is in the dip still: {on:?}"
        );
        joined += 1;
    }
    assert_eq!(joined, 1, "the premise: one run through the join");
}
