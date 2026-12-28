//! **A section beside a ball's pole, or beside its own turn, is read in the
//! cells it passes through.** Its curve is a graph over the chart's axes in
//! every small enough cell, and the pieces it is read in are cut to the cell's
//! columns: read in pieces of a fixed share of the whole curve, one piece by
//! the pole turns through most of a half turn of azimuth, no cell on it is
//! certified at any depth, and the pair splits to the budget.
//! Each solid is asked as the at-rest gate asks it (depth 40, 65,536 cell
//! pairs).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Affine3, Band, Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EmbeddingReport, embedded};
use topo::{AtRestBody, Body, Geometric};

use crate::quadric_pair_sections::donut;
use crate::reach_probes::ball;
use crate::spline_section_trims::rod_by_the_pole;

fn tol() -> Tol {
    Tol::witness()
}

fn asked(of: &Geometric<'_, f64>) -> EmbeddingReport {
    embedded(
        of,
        of.body().faces().map(|(k, _)| k).collect(),
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    )
}

/// Whether the bodies build at the run's ε: at `10⁻⁶` neither does, the rod's gap is
/// inside the band, and the donut's section is not cut in
/// (`spline_section_trims` and `quadric_pair_sections` pin the two refusals).
fn builds_at_this_eps(what: &str) -> bool {
    let stands_down = test_utils::kernel_limit::at_row(tol().eps(), &[1e-6]);
    if stands_down {
        test_utils::vacuity::stood_down(
            what,
            "that the solid is embedded: its op refuses at this ε, and the row is read \
             at ε 1e-9 and 1e-12",
        );
    }
    !stands_down
}

/// `body` is embedded, in no more than `most` splits.
fn holds_within(what: &str, body: &AtRestBody<f64>, most: usize) {
    let read = asked(&body.geometric());
    assert_eq!(read.verdict, Embedding::Embedded, "{what}");
    let splits = read.receipt.splits;
    assert!(splits <= most, "{what}: {splits} splits, at most {most}");
}

/// **A ball and a rod whose wall is a millionth short of its pole**, united:
/// the section passes 7.7e-4 from the pole, where the ball's azimuth turns by
/// 1.2 rad within a millimetre of it, and the two faces part there by 2.6e-3
/// rad. Red, out of cell pairs, where the section's pieces are its span's.
#[test]
fn a_rod_a_millionth_short_of_a_balls_pole_is_embedded() {
    if !builds_at_this_eps("the rod a millionth short of the pole at ε 1e-6") {
        return;
    }
    let (ball, rod) = rod_by_the_pole(1e-6);
    let union = topo::union(&ball, &rod, tol()).unwrap();
    holds_within("the rod by the pole", &union.body().unwrap().body, 9_000);
}

/// **A ball against a donut turned a quarter**, united: the section turns
/// back on the ball's latitude. Red as the row above.
#[test]
fn a_ball_against_a_donut_turned_a_quarter_is_embedded() {
    if !builds_at_this_eps("the ball and the donut turned a quarter at ε 1e-6") {
        return;
    }
    #[allow(clippy::approx_constant)] // the pose the refusal was found at
    let turned = Affine3::translation(Vec3::new(0.05, 0.0, 0.30))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), 1.570_796_3);
    let ring = finished(
        "the donut",
        topo::transform_rigid(
            &donut(0.6, 0.2),
            &geom_core::test_support::rigid(&turned, tol()),
        )
        .unwrap(),
        tol(),
    );
    let union = topo::union(&finished("the ball", ball(0.5), tol()), &ring, tol()).unwrap();
    holds_within(
        "the ball and the turned donut",
        &union.body().unwrap().body,
        9_000,
    );
}

/// `body` with its ball's sphere moved by `by`, every edge left where it was.
fn with_its_ball_moved(body: &Body<f64>, by: Vec3<f64>) -> Body<f64> {
    let (key, sphere) = body
        .faces()
        .find_map(|(f, face)| match body.face_surface(f) {
            Ok(Surface::Sphere { frame, radius }) => {
                let to = geom::Frame::new(frame.origin() + by, frame.axis(), frame.u_ref());
                Some((
                    face.surface,
                    Surface::Sphere {
                        frame: to,
                        radius: *radius,
                    },
                ))
            }
            _ => None,
        })
        .expect("the ball's face");
    body.with_surface_moved_for_tests(key, sphere).unwrap()
}

/// **Two faces that cross beside the section are never read embedded.** Less
/// the rod, the ball keeps a millionth of itself over the rod's wall between
/// the section's two branches, so its cap and the rod's wall lie one over the
/// other there. Its sphere sunk by `by`, the two cross where the ball stood
/// `by` over the wall: beside the shared edge, from the branch at the pole
/// outward. Sunk by a few ε, by half its millionth, and by twenty of them,
/// where the crossing stands a millimetre off the edge a few millimetres from
/// the pole.
///
/// Asked on fixture facts, since tier 3 refuses each of these bodies: the
/// sphere has left the section.
#[test]
fn a_crossing_beside_the_section_by_the_pole_is_never_embedded() {
    if !builds_at_this_eps("a crossing by the pole at ε 1e-6") {
        return;
    }
    let (ball, rod) = rod_by_the_pole(1e-6);
    let cut = topo::subtract(&ball, &rod, tol()).unwrap();
    let cut = &cut.body().unwrap().body;
    assert_eq!(
        asked(&Geometric::fixture(cut)).verdict,
        Embedding::Embedded,
        "the premise: unmoved"
    );
    for by in [5.0 * tol().eps(), 5e-7, 2e-5] {
        let moved = with_its_ball_moved(cut, Vec3::new(0.0, -by, 0.0));
        assert!(topo::geometric(&moved, tol()).is_err(), "sunk by {by:e}");
        let verdict = asked(&Geometric::fixture(&moved)).verdict;
        assert_ne!(verdict, Embedding::Embedded, "sunk by {by:e}");
    }
}
