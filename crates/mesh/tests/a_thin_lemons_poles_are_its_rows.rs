//! **A thin lemon's poles are its chart's rows.** A spindle sheet's two
//! poles are the vertices its meridians meet at, each the end of two
//! images that hold `u` (no row of the chart meets them there), so each
//! image places the pole where its own map ends, an ulp either side of
//! the pole's row. The chart lane decides each such vertex the singular
//! point at the run's band and reads its chart points on that row
//! (`trimmed::on_their_rows`); read off the images' ends, a pole lies an
//! ulp past the row and the face refuses `SphereTrimShape { PastPole }`.
//! Whole and in a wedge wider than half a turn, at two bulges, each
//! meshes closed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;

#[test]
fn a_thin_lemon_meshes_at_its_poles() {
    let tol = Tol::witness();
    for bulge in [0.02, 0.002] {
        for (name, rev) in [
            ("whole", Revolution::Full),
            ("a wedge of π + 0.5", Revolution::Partial(PI + 0.5)),
        ] {
            let body = revolved_about_y(
                vec![
                    (Point2::new(0.0, -1.0), bulge),
                    (Point2::new(0.0, 1.0), 0.0),
                ],
                rev,
                tol,
            );
            for delta in [0.3, 0.01] {
                let mesh = mesh::tessellate(&body, delta, tol)
                    .unwrap_or_else(|e| panic!("bulge {bulge}, {name}, δ {delta}: {e:?}"));
                mesh::validate::check_mesh(&mesh)
                    .unwrap_or_else(|e| panic!("bulge {bulge}, {name}, δ {delta}: {e:?}"));
            }
        }
    }
}
