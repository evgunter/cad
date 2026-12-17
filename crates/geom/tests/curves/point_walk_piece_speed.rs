//! **The point walk levers each piece at its own speed**
//! (`work/embedgate/a-carriers-point-walk-levers-every-piece-at-the-whole-carriers-top-speed.md`):
//! a long, thin ellipse's slow stretch, walked against a point just off
//! it, settles well within `PIECE_BUDGET`. At the whole carrier's top
//! speed (the major semi-axis, `1e5`) the same walk needs about ten
//! thousand pieces and runs out.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to!["crates/geom/src/curves/on_carrier.rs"];

use geom::{Clearance, Curve3, PieceStep};
use geom_core::{Band, Point3, Vec3};

const MAJOR: f64 = 1e5;
const GAP: f64 = 0.01;
const SPAN: (f64, f64) = (-1e-3, 1e-3);

fn thin_ellipse() -> Curve3<f64> {
    Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        geom_core::Size::fixture(MAJOR),
        geom_core::Size::fixture(1.0),
    ))
}

/// `GAP` metres past the slow stretch's middle, outward.
fn just_off() -> Point3<f64> {
    Point3::new(MAJOR + GAP, 0.0, 0.0)
}

#[test]
fn a_thin_ellipses_slow_stretch_clears_within_the_budget() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let got = thin_ellipse().clear_of(just_off(), SPAN, band);
    assert!(matches!(got, Ok(Clearance::Clear)), "{got:?}");
}

#[test]
fn the_walk_reads_a_few_hundred_pieces_where_the_carriers_top_speed_needs_ten_thousand() {
    let mut pieces = 0_usize;
    let walked = thin_ellipse().point_walk(just_off(), SPAN, |p| {
        pieces += 1;
        if p.gap - p.reach > 0.0 {
            PieceStep::<()>::Settled
        } else {
            PieceStep::Halve
        }
    });
    assert!(matches!(walked, Ok(None)), "{walked:?}");
    // At the top speed a piece settles only once `MAJOR · run / 2 < GAP`,
    // a run of `2e-7`: `2e-3 / 2e-7` = 10,000 leaves, past the budget.
    let at_top_speed = (SPAN.1 - SPAN.0) * MAJOR / (2.0 * GAP);
    assert!(at_top_speed > geom_core::bisect::PIECE_BUDGET as f64);
    assert!(pieces < 1_000, "{pieces} pieces");
}
