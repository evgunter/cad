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
use sweep::test_support::try_revolved_about_y_at;

/// The lemon of half-length 1 and bulge `bulge`, revolved by `rev`; `None`
/// where the revolve door refuses it, which it does at ε `10⁻¹²` alone,
/// typed: the profile's sliver clearance undecided at its apex end
/// (`SliverAxisClearance { ApexEnd }`) or the spindle's description past
/// its kernel limit (`KernelLimit` on a `Spindle`). The row stands that
/// body down saying so; any other refusal, or one at any other ε, is red.
fn lemon(bulge: f64, rev: Revolution<f64>, tol: Tol) -> Option<topo::AtRestBody<f64>> {
    match try_revolved_about_y_at(
        vec![
            (Point2::new(0.0, -1.0), bulge),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        rev,
        tol,
    ) {
        Ok(body) => Some(topo::test_support::finished(
            "the body",
            body,
            geom_core::Tol::witness(),
        )),
        Err(e) => {
            let read = format!("{e:?}");
            let sliver = read.contains("SliverAxisClearance") && read.contains("ApexEnd");
            let limit = read.contains("KernelLimit") && read.contains("Spindle");
            // The measured cells at ε 1e-12: bulge 0.002, whole or a wedge,
            // refuses the apex end's clearance; bulge 0.02 in a wedge refuses
            // its cap edge's kernel limit. Bulge 0.02 whole builds. Any other
            // cell, refusal or ε is red.
            #[allow(clippy::float_cmp)]
            let measured = if bulge == 0.002 {
                sliver
            } else {
                bulge == 0.02 && matches!(rev, Revolution::Partial(_)) && limit
            };
            assert!(
                tol.eps() == test_utils::least_eps() && measured,
                "bulge {bulge}: the revolve refuses at ε {}, pinned to refuse only at 1e-12 on \
                 the profile's apex-end sliver clearance or the spindle's kernel limit: {e:?}",
                tol.eps()
            );
            test_utils::vacuity::stood_down(
                "the revolve door refuses the lemon at ε 1e-12",
                "nothing about this lemon's mesh at this ε",
            );
            None
        }
    }
}

#[test]
fn a_thin_lemon_meshes_at_its_poles() {
    let tol = Tol::witness();
    for bulge in [0.02, 0.002] {
        for (name, rev) in [
            ("whole", Revolution::Full),
            ("a wedge of π + 0.5", Revolution::Partial(PI + 0.5)),
        ] {
            let Some(body) = lemon(bulge, rev, tol) else {
                continue;
            };
            for delta in [0.3, 0.01] {
                let mesh = mesh::tessellate(&body, delta, tol)
                    .unwrap_or_else(|e| panic!("bulge {bulge}, {name}, δ {delta}: {e:?}"));
                mesh::validate::check_mesh(&mesh)
                    .unwrap_or_else(|e| panic!("bulge {bulge}, {name}, δ {delta}: {e:?}"));
            }
        }
    }
}

/// **A strip on one meridian takes one row: the one-row floor.** The
/// whole lemon is one band whose sides are its one wrap meridian and
/// whose ends are its poles, so every point of its boundary is on that
/// meridian (`trimmed::on_one_meridian`). At a δ where the band's angular
/// span is under the lattice step the rows ask none; with none, every
/// triangle of the band joins copies of one meridian point and the band
/// has no patch. The floor lays one row at the middle of the window
/// (`chart_table::AnalyticRow::lattice_rows`), and the band meshes as
/// the octagonal bipyramid: 16 triangles, at δ ten and two lengths and
/// at 10⁹.
#[test]
fn a_thin_lemon_takes_one_row_where_its_steps_ask_none() {
    let tol = Tol::witness();
    let Some(body) = lemon(0.002, Revolution::Full, tol) else {
        return;
    };
    for delta in [10.0, 2.0, 1e9] {
        let mesh = mesh::tessellate(&body, delta, tol)
            .unwrap_or_else(|e| panic!("δ {delta}: the floor's row meshes the band: {e:?}"));
        mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("δ {delta}: {e:?}"));
        let band: usize = mesh.patches.iter().map(|p| p.triangles.len()).sum();
        assert_eq!(band, 16, "δ {delta}: one row, the octagonal bipyramid");
    }
}
