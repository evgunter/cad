//! **Where the verdict door's walk cuts a touching cell**
//! (`topo::clearance`'s `split_by`, `shared_cut`), on two valid bodies
//! it read short of the pair budget only once it cut them there:
//!
//! - a hollow tube's bore of minor radius under `√2` bands, whose two halves
//!   share both seams. Halved across at their middles, the halves'
//!   eighths off a seam stand `r·sin(π/4)` off the plane through the
//!   seams, inside the band; cut just under the turn floor from the seam,
//!   about `0.98 r`, past it.
//! - a needle funnel cut `10⁻⁵` from its apex, whose cut disc, bounded
//!   by one closed edge, is read only in cells many times smaller than
//!   the cone's: the walk halves the disc's cells past the lean bound.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, revolved_about_y, tube_frame};
use sweep::{Revolution, TubeWindow, tube_along_arc_hollow};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

fn tol() -> Tol {
    Tol::witness()
}

/// The verdict door over every face of `body`, at the gate's budgets.
fn embedding(what: &str, body: &topo::AtRestBody<f64>) {
    let faces = body.faces().map(|(k, _)| k).collect();
    let report = topo::clearance::embedded(
        &body.geometric(),
        faces,
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    assert_eq!(
        report.verdict,
        Embedding::Embedded,
        "{what} is embedded ({:?})",
        report.receipt
    );
}

/// **A bore between one band and one and a half wide is embedded.** The
/// hollow tube of `verbs_tubewall_r2_probes`' bore ladder (major radius
/// 2, minor 0.5, the wall `0.5 − gap`, `gap` walked down from `10⁻²` by
/// `1/1.2`), at each rung whose `gap` lies between one band and one and a
/// half: each leaves a bore, a torus cavity of minor radius `gap`, whose
/// two halves share both seams. Two rungs at every ε.
#[test]
fn a_bore_a_band_or_two_wide_is_embedded() {
    let band = Band::linear(tol()).unwrap().escalate();
    let rungs: Vec<f64> = core::iter::successors(Some(1e-2_f64), |g| Some(g / 1.2))
        .take_while(|&g| g > band)
        .filter(|&g| g < 1.5 * band)
        .collect();
    assert_eq!(
        rungs.len(),
        2,
        "two rungs between 1 and 1.5 bands: {rungs:?}"
    );
    for gap in rungs {
        let what = format!("the bore of minor radius {gap:e}, band {band:e}");
        let made = tube_along_arc_hollow::<f64>(
            tube_frame(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::unit_y(),
                Vec3::unit_x(),
                tol(),
            ),
            2.0,
            TubeWindow::Full,
            0.5,
            0.5 - gap,
            tol(),
        )
        .unwrap_or_else(|e| panic!("{what}: builds, got {e:?}"));
        embedding(&what, &made.body);
    }
}

/// **A needle funnel cut `10⁻⁵` from its apex is embedded, both
/// halves.** The funnel of rim radius `0.02` and height 1 revolved about
/// `y`, apex at the origin, cut by the plane through `(0, 10⁻⁵, 0)`
/// tilted `0.3` off the axis (`mesh`'s
/// `a_needle_funnel_cut_at_its_apex_meshes_at_every_delta`); the cut
/// disc is about `4·10⁻⁷` across. Off the default ε the cut is within a
/// few hundred ε of the apex, and where the split refuses there the row
/// stands down.
#[test]
fn a_needle_funnel_cut_at_its_apex_is_embedded() {
    let p = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let body = finished(
        "the needle funnel",
        revolved_about_y(
            vec![p(0.0, 0.0), p(0.02, 1.0), p(0.0, 1.0)],
            Revolution::Full,
            tol(),
        ),
        tol(),
    );
    let n = Vec3::new(0.3f64.sin(), 0.3f64.cos(), 0.0);
    let plane = topo::test_support::split_plane(Point3::new(0.0, 1e-5, 0.0), n, tol());
    let split = match topo::splitting::split(&body, &plane, tol()) {
        Ok(split) => split,
        Err(e) => {
            assert!(
                tol().eps() != geom_core::tolerance::DEFAULT_EPS,
                "the cut splits at the default ε, got {e:?}"
            );
            test_utils::vacuity::stood_down(
                "the needle funnel cut at 1e-5",
                &format!(
                    "the halves' embedding: the split refuses at ε {:e}",
                    tol().eps()
                ),
            );
            return;
        }
    };
    for (side, part) in [("above", &split.above), ("below", &split.below)] {
        let what = format!("the needle funnel cut at 1e-5, {side}");
        let half = part.body().unwrap_or_else(|| panic!("{what}: a body"));
        embedding(&what, half);
    }
}
