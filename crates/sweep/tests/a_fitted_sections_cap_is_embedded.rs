//! **A cap bounded by one fitted section has a run from it**
//! (`topo::wedge_reach::spanned`), so the embedding question levers it.
//!
//! A ball through a drum's wall meets it in one closed curve, no conic,
//! and each op leaves a face whose whole boundary is that one fitted
//! edge. Every boundary station of such a face lies on the edge it runs
//! from, so its stations read no run at all, no cell along the edge could
//! be certified at any size, and the walk halved the edge until a budget
//! stopped it. The run is the section's distance from a line it goes
//! round.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::germ_pair::cyl;
use crate::conic_edge_curved_face::ball;
use geom::Surface;
use geom_core::{Affine3, Band, Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EmbeddingReport, embedded};
use topo::{AtRestBody, Body, Geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// The ball's centre, on the drum's wall, and its radius.
const AT: [f64; 3] = [0.5, 0.0, 0.0];
const R: f64 = 0.3;

fn asked(of: &Geometric<'_, f64>) -> EmbeddingReport {
    embedded(
        of,
        of.body().faces().map(|(k, _)| k).collect(),
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 4_096,
        },
    )
}

/// The three ops that leave a face on the section alone.
fn bodies(pose: &str) -> Vec<(&'static str, AtRestBody<f64>)> {
    let posed = |what: &str, body: &Body<f64>| {
        let body = match pose {
            "as built" => body.clone(),
            _ => topo::transform_rigid(
                body,
                &geom_core::test_support::rigid(
                    &(Affine3::translation(Vec3::new(0.3, -0.7, 1.1))
                        * Affine3::rotation_about_axis(
                            Point3::origin(),
                            Vec3::new(1.0, 0.4, -0.7),
                            0.9,
                        )),
                    tol(),
                ),
            )
            .unwrap(),
        };
        finished(what, body, tol())
    };
    let (drum, ball) = (
        posed("the drum", &cyl(0.5, 1.0)),
        posed("the ball", &ball(R, AT)),
    );
    [
        ("drum ∩ ball", topo::intersect(&drum, &ball, tol())),
        ("ball ∖ drum", topo::subtract(&ball, &drum, tol())),
        ("drum ∖ ball", topo::subtract(&drum, &ball, tol())),
    ]
    .into_iter()
    .map(|(op, run)| {
        let out = run.unwrap_or_else(|e| panic!("{pose}, {op}: {e:?}"));
        (op, out.body().unwrap().body.clone())
    })
    .collect()
}

/// **Each op of the ball and the drum is embedded, as built and turned.**
/// Red, refused at the pair budget, where a fitted section lends no run.
#[test]
fn a_ball_through_a_wall_is_embedded_in_every_op() {
    for pose in ["as built", "turned"] {
        for (op, body) in bodies(pose) {
            let report = asked(&body.geometric());
            println!("{pose}, {op}: {} splits", report.receipt.splits);
            assert_eq!(
                report.verdict,
                Embedding::Embedded,
                "{pose}, {op}: {:?}",
                report.receipt
            );
        }
    }
}

/// `lens`, whose cap is on a ball at `at`, with the ball moved `by` along
/// `axis`: the cap's surface alone, its edge left where it was.
fn with_its_ball_moved(lens: &Body<f64>, at: [f64; 3], (axis, by): (usize, f64)) -> Body<f64> {
    let cap = lens
        .faces()
        .find(|&(f, _)| matches!(lens.face_surface(f), Ok(Surface::Sphere { .. })))
        .map(|(_, face)| face.surface)
        .expect("the cap");
    let mut to = at;
    to[axis] += by;
    let there = ball(R, to);
    let sphere = there
        .faces()
        .find_map(|(f, _)| there.face_surface(f).ok().cloned())
        .unwrap();
    lens.with_surface_moved_for_tests(cap, sphere).unwrap()
}

/// **With the run in hand a crossing is still told as one**: the lens
/// `drum ∩ ball` with its ball's sphere moved a hundredth across the drum's
/// wall, either way along it and up it, so that the cap passes through the
/// patch. Red if the longer lever certifies the pair there.
///
/// Asked on fixture facts, which hold the runs, since tier 3 refuses every
/// one of these bodies: the moved sphere has left the section.
#[test]
fn a_ball_moved_through_its_patch_is_told_to_cross() {
    let (_, lens) = bodies("as built").swap_remove(0);
    assert_eq!(
        asked(&Geometric::fixture(&lens)).verdict,
        Embedding::Embedded,
        "unmoved"
    );
    for by in [(1, 1e-2), (1, -1e-2), (2, 1e-2), (2, -1e-2)] {
        let moved = with_its_ball_moved(&lens, AT, by);
        assert!(topo::geometric(&moved, tol()).is_err(), "moved {by:?}");
        let verdict = asked(&Geometric::fixture(&moved)).verdict;
        assert!(
            matches!(verdict, Embedding::Crosses(_)),
            "the ball moved {by:?}: {verdict:?}"
        );
    }
}

/// **A cap whose edge has left its ball is tier 3's to refuse, and it
/// does.** That an edge lies on both its faces is a premise of the question
/// and is not asked again there: with its ball moved a thousandth the lens
/// reads embedded on fixture facts along some axes, whether a fitted
/// section bounds its cap or a circle does. Tier 3 refuses each such body,
/// so none reaches the question at rest. Red, and a body wrongly held
/// valid, if one passes tier 3.
#[test]
fn a_cap_off_its_edge_never_passes_tier_3() {
    let on_the_axis = [0.0, 0.0, 1.0];
    let half = topo::intersect(
        &finished("the drum", cyl(0.5, 1.0), tol()),
        &ball(R, on_the_axis),
        tol(),
    )
    .unwrap();
    let half = half.body().unwrap().body.clone();
    let (_, lens) = bodies("as built").swap_remove(0);
    let mut read_embedded = [0; 2];
    for (k, (what, body, at)) in [("a circle", half, on_the_axis), ("a section", lens, AT)]
        .into_iter()
        .enumerate()
    {
        for axis in 0..3 {
            for by in [1e-3, -1e-3] {
                let moved = with_its_ball_moved(&body, at, (axis, by));
                assert!(
                    topo::geometric(&moved, tol()).is_err(),
                    "{what}: the ball moved {by} along axis {axis} passes tier 3"
                );
                let verdict = asked(&Geometric::fixture(&moved)).verdict;
                read_embedded[k] += usize::from(verdict == Embedding::Embedded);
            }
        }
    }
    assert!(
        read_embedded.iter().all(|&n| n > 0),
        "the premise is what holds these: {read_embedded:?}"
    );
}
