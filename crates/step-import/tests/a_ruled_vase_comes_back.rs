//! **A ruled vase goes out as STEP and comes back**, unless its middle
//! section's sides turn.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support::stacked_at;
use sweep::{LoftMatch, Lofted, Section, loft_body};
use topo::{AtRestBody, EdgeKey, EdgeRun};

fn circle(n: u32, r: f64, start: f64) -> ProfileLoop<f64> {
    let step = core::f64::consts::TAU / f64::from(n);
    bulge_loop(
        (0..n)
            .map(|k| {
                let a = start + step * f64::from(k);
                (Point2::new(r * a.cos(), r * a.sin()), (step / 4.0).tan())
            })
            .collect(),
    )
}

fn polygon(points: &[(f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(
        points
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    )
}

fn volume(body: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let e = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    (e.volume, e.volume_pad)
}

/// Every parted edge's pieces.
fn turned(built: &Lofted<f64>) -> Vec<EdgeKey> {
    let seams = built.seam_edges.iter().flatten().flatten();
    let seams = seams.filter_map(sweep::Seam::own);
    let rims = built.rim_edges.iter().flatten().flatten().flatten();
    seams
        .chain(rims.flatten())
        .filter(|run| run.is_parted())
        .flat_map(EdgeRun::pieces)
        .collect()
}

/// **Three sections of six corners, ruled, whose middle one's sides turn
/// between the slabs, or do not, by its size.** The importer refuses the
/// ones that turn: at a turn the two walls are tangent, and it builds no
/// section of two spline walls there
/// (`work/importgate/a-ruled-vase-whose-ring-turns-does-not-re-import.md`).
/// Red when those come back: that item is then done.
#[test]
fn a_ruled_vase_whose_ring_turns_comes_back() {
    let tol = Tol::witness();
    let start = -0.75 * core::f64::consts::PI;
    let square = || {
        polygon(&[
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (-1.0, 1.0),
        ])
    };
    let hexagon = |r: f64| {
        let at = |k: u32| start + core::f64::consts::FRAC_PI_3 * f64::from(k);
        let points: Vec<_> = (0..6).map(|k| (r * at(k).cos(), r * at(k).sin())).collect();
        polygon(&points)
    };
    let mut turning = 0;
    for r in [0.5, 0.7, 0.9, 1.0, 1.1, 1.6] {
        let sections: Vec<Section> = [circle(6, 1.0, start), hexagon(r), square()]
            .map(|s| vec![s])
            .to_vec();
        let built = loft_body::<f64>(
            &sections,
            &stacked_at(&[0.0, 1.0, 2.0]),
            &LoftMatch::InOrder,
            1,
            tol,
        )
        .unwrap_or_else(|e| panic!("{r}: {e}"));
        let pieces = turned(&built).len();
        let body = topo::test_support::finished("a vase", built.body.into_body(), tol);
        let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol)
            .expect("it exports");
        match import_step(&text, &ImportOptions::default(), tol) {
            Ok(StepImport::Solid { body: back, .. }) => {
                assert_eq!(body.edges().count(), back.edges().count(), "{r}");
                assert!((volume(&back).0 - volume(&body).0).abs() < 1e-5, "{r}");
                assert_eq!(pieces, 0, "{r}: the importer reads a turned ring now");
            }
            Ok(_) => panic!("{r}: one solid"),
            Err(e) => {
                assert!(pieces > 0, "{r}: {}", e.render());
                assert!(
                    matches!(e, step_import::StepImportError::NotYetSupported { .. }),
                    "{r}: {}",
                    e.render()
                );
                turning += 1;
            }
        }
    }
    assert_eq!(turning, 2, "two of these turn");
}
