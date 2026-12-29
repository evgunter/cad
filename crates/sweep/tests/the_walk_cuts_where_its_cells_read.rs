//! **Where the verdict door's walk cuts a touching cell**
//! (`topo::clearance`'s `split_by`, `shared_cut`, `split_axis`), on
//! three valid bodies it read short of the pair budget only once it cut
//! them there:
//!
//! - a hollow tube's bore of minor radius under `√2` bands, whose two halves
//!   share both seams. Halved across at their middles, the halves'
//!   eighths off a seam stand `r·sin(π/4)` off the plane through the
//!   seams, inside the band. Cut `3π/8` of turn from the seam, the part
//!   off it stands `r·sin(3π/8)`, about `0.92 r`, off the plane: past the
//!   band for a bore over about `1.08` bands. Below that the parts are read
//!   apart round the tube.
//! - a needle funnel cut `10⁻⁵` from its apex, whose cut disc, bounded
//!   by one closed edge, is read only in cells many times smaller than
//!   the cone's: the walk halves the disc's cells past the lean bound.
//! - a needle cone cut near its apex, whose cone cells beside the cut
//!   run far longer down the ruling than round the cone: the walk cuts
//!   a cell off the apex by its metres, down the ruling.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, revolved_about_y, tube_frame};
use sweep::{Revolution, TubeWindow, tube_along_arc_hollow};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

fn tol() -> Tol {
    Tol::witness()
}

/// The verdict door's report over every face of `body`, at the gate's
/// budgets.
fn report(body: &topo::AtRestBody<f64>) -> topo::clearance::EmbeddingReport {
    let faces = body.faces().map(|(k, _)| k).collect();
    topo::clearance::embedded(
        &body.geometric(),
        faces,
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    )
}

/// The verdict door over every face of `body` reads `Embedded`.
fn embedding(what: &str, body: &topo::AtRestBody<f64>) {
    let report = report(body);
    assert_eq!(
        report.verdict,
        Embedding::Embedded,
        "{what} is embedded ({:?})",
        report.receipt
    );
}

/// The hollow tube of `verbs_tubewall_r2_probes`' bore ladder (major
/// radius 2, minor 0.5, the wall `0.5 − gap`): a bore, a torus cavity of
/// minor radius `gap`, whose two halves share both seams.
fn bore(gap: f64) -> topo::AtRestBody<f64> {
    tube_along_arc_hollow::<f64>(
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
    .unwrap_or_else(|e| panic!("the bore of minor radius {gap:e}: builds, got {e:?}"))
    .body
}

/// **A bore between `1.08` bands and one and a half wide is embedded.**
/// [`bore`] at each rung of its ladder (`gap` walked down from `10⁻²` by
/// `1/1.2`) between `1.1` bands and one and a half, one or two by the
/// band's phase against the ladder, and at `1.15` and `1.4` bands
/// themselves.
#[test]
fn a_bore_a_band_or_two_wide_is_embedded() {
    let band = Band::linear(tol()).unwrap().escalate();
    let mut rungs: Vec<f64> = core::iter::successors(Some(1e-2_f64), |g| Some(g / 1.2))
        .take_while(|&g| g > 1.1 * band)
        .filter(|&g| g < 1.5 * band)
        .collect();
    assert!(
        !rungs.is_empty() && rungs.len() <= 2,
        "one or two rungs between 1.1 and 1.5 bands: {rungs:?}"
    );
    rungs.extend([1.15 * band, 1.4 * band]);
    for gap in rungs {
        let what = format!("the bore of minor radius {gap:e}, band {band:e}");
        embedding(&what, &bore(gap));
    }
}

/// **A bore just over one band wide is embedded**: [`bore`] at `1.01`, `1.04` and
/// `1.07` bands. The halves' part off a seam, cut `3π/8` from it, stands
/// `r·sin(3π/8)`, inside the band, off the plane through the seams, so the
/// departure parts it from the partner's part on a seam at no cut. The two are read
/// apart round the tube instead (`topo::clearance`'s `one_torus`), at the chord
/// between their angles.
///
/// That the body is valid is measured here apart from the kernel: two points of the
/// halves, off the seam by the walk's own cuts, are sampled on the bore's circle,
/// and no two parts that meet at no seam stand closer than `1.11` radii, past the
/// band at each of these widths and at every width a tube is built at. Red where
/// the parts off the seams are read by the seams' plane alone: the walk spends the
/// pair budget between the two halves.
#[test]
fn a_bore_just_over_a_band_wide_is_embedded() {
    use core::f64::consts::PI;
    // Each half's parts across the tube, on the bore's circle of radius 1: the
    // upper half's, and the lower's their mirror.
    let cuts = [0.0, 3.0 * PI / 8.0, PI / 2.0, 5.0 * PI / 8.0, PI];
    let parts = || cuts.windows(2).map(|w| (w[0], w[1]));
    let nearest = |(a, b): (f64, f64), (c, d): (f64, f64)| {
        let on = |lo: f64, hi: f64, k: u32| lo + (hi - lo) * f64::from(k) / 64.0;
        (0..=64)
            .flat_map(|i| (0..=64).map(move |j| (i, j)))
            .map(|(i, j)| {
                let (p, q) = (on(a, b, i), -on(c, d, j));
                (p.cos() - q.cos()).hypot(p.sin() - q.sin())
            })
            .fold(f64::INFINITY, f64::min)
    };
    let least = parts()
        .flat_map(|a| parts().map(move |b| (a, b)))
        .filter(|&(a, b)| !((a.0 == 0.0 && b.0 == 0.0) || (a.1 == PI && b.1 == PI)))
        .map(|(a, b)| nearest(a, b))
        .fold(f64::INFINITY, f64::min);
    assert!(
        (1.11..1.12).contains(&least),
        "parts that meet at no seam stand {least} radii apart"
    );
    let band = Band::linear(tol()).unwrap().escalate();
    for bands in [1.01, 1.04, 1.07] {
        let gap = bands * band;
        assert!(gap * least > band && gap * cuts[1].sin() < band, "{bands}");
        let what = format!("the bore of minor radius {gap:e}, band {band:e}");
        embedding(&what, &bore(gap));
    }
}

/// **A needle funnel cut `10⁻⁵` from its apex is embedded, both
/// halves.** The funnel of rim radius `0.02` and height 1 revolved about
/// `y`, apex at the origin, cut by the plane through `(0, 10⁻⁵, 0)`
/// tilted `0.3` off the axis (`mesh`'s
/// `a_needle_funnel_cut_at_its_apex_meshes_at_every_delta`); the cut
/// disc is about `4·10⁻⁷` across. At ε `1e-6` the cut is ten ε from the
/// apex, and the split refuses the apex vertex
/// (`SliverVertex`, `topo::SplitClassifyRead::VertexSide`); the row stands down there and
/// only there. It discriminates at the default ε and `1e-12`.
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
                tol().eps() == 1e-6
                    && matches!(
                        e,
                        topo::splitting::SplitError::Reduce(
                            topo::splitting::SplitReduceError::SliverVertex { .. }
                        )
                    )
                    && format!("{e:?}").contains(topo::SplitClassifyRead::VertexSide.key()),
                "the cut splits at ε {:e}, got {e:?}",
                tol().eps()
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

/// **A needle cone cut near its apex is embedded below the cut.** The 3°
/// needle (`revolve_common::needle`) cut by the plane of
/// `a_plane_near_a_needle_cones_apex`'s closed forms: through the point
/// `10⁵ ε` down the seam ruling from the apex, its normal tilted `1.5`
/// off the axis toward azimuth `0` and `2`. Below the cut is the rest of
/// the cone and a long thin ellipse. The cone's cells that reach the cut
/// run far longer down the ruling than round the cone, and its speed
/// round them varies more than eightfold. Such a cell does not meet the
/// apex, so the walk cuts it by its metres at its centre, down the
/// ruling, not by its fraction of the window round its turn.
///
/// At ε `1e-12` (the least ε until PR 9580 moved it to `1.37e-12`,
/// where it is `Embedded`) spin `0` is pinned at its refusal, `Uncertified` at the
/// departure, so a move either way is seen: the cone's cells reach the
/// depth floor about ten bands across, still unparted from the ellipse's
/// (`work/embedcone/a-needle-cone-cut-a-hundred-thousand-eps-from-its-apex-is-refused-against-its-cut-ellipse-in-cells-a-few-bands-across.md`).
#[test]
fn a_needle_cone_cut_near_its_apex_is_embedded_below_the_cut() {
    let a = 3.0f64.to_radians();
    let apex = Point3::new(0.0, 1.0, 0.0);
    let down_seam = Vec3::new(a.sin(), -a.cos(), 0.0);
    let needle = crate::revolve_common::needle(3.0, None, tol());
    for spin in [0.0f64, 2.0] {
        let tilt = 1.5f64;
        let what = format!("the 3° needle cut at tilt {tilt}, spin {spin}, below");
        let n = Vec3::new(tilt.sin() * spin.cos(), tilt.cos(), tilt.sin() * spin.sin());
        let plane =
            topo::test_support::split_plane(apex + down_seam * (1e5 * tol().eps()), n, tol());
        let split = topo::splitting::split(&needle, &plane, tol())
            .unwrap_or_else(|e| panic!("{what}: splits, got {e:?}"));
        let below = split
            .below
            .body()
            .unwrap_or_else(|| panic!("{what}: a body"));
        // Keyed on 1e-12, where it refuses, and not on the least ε: since
        // PR 9580 moved the least ε to 1.37e-12, spin `0` is `Embedded`
        // there, as at the larger ε.
        if spin == 0.0 && tol().eps() <= 1e-12 {
            let report = report(below);
            assert!(
                matches!(
                    report.verdict,
                    Embedding::Refused(topo::clearance::EngineRefusal::Uncertified {
                        arm: topo::clearance::CertificateArm::Departure,
                        ..
                    })
                ),
                "{what} refuses at the departure: {:?} {:?}",
                report.verdict,
                report.receipt
            );
        } else {
            embedding(&what, below);
        }
    }
}
