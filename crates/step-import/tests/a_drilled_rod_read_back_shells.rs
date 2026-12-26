//! **A drilled rod read back from STEP shells as the one it was written
//! from**: a hole crossing a run at a slant, whose loop on the run is
//! long and thin. The records of an imported body are not the ones the
//! cut makes, and `shell` moves each corner of the loop by them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use step_export::{StepOptions, step_string};
use step_import::{StepImport, import_step};
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, BooleanResult};

use crate::common;

/// The run's radius and half its length.
const RUN: (f64, f64) = (0.010, 0.080);

/// A run less a through hole of radius `hole` crossing its axis at
/// `degrees`, both seams at 0.
fn drilled(degrees: f64, hole: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let rod = |r: f64| {
        let section = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
        finished("a rod", prism_at(section, -RUN.1, 2.0 * RUN.1, tol), tol)
    };
    let slant =
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), degrees.to_radians());
    let slant = geom_core::test_support::rigid(&slant, tol);
    let thin = topo::transform_rigid(&rod(hole), &slant).expect("the hole's rod turns");
    match topo::subtract(&rod(RUN.0), &finished("the hole", thin, tol), tol) {
        Ok(BooleanResult::Body(cut)) => cut.body,
        other => panic!("the cut builds: {other:?}"),
    }
}

/// What a hole of radius `r` takes of a rod of radius `big` that it
/// crosses square: the chord `2√(big² − y²)` over the hole's section, by
/// the midpoint rule in the section's angle, a periodic integrand.
fn taken(big: f64, r: f64) -> f64 {
    let n = 2000;
    let step = PI / f64::from(n);
    (0..n)
        .map(|k| {
            let (s, c) = ((f64::from(k) + 0.5) * step).sin_cos();
            4.0 * (r * s).powi(2) * (big * big - (r * c).powi(2)).sqrt() * step
        })
        .sum()
}

/// [`drilled`] written out, read back and shelled by `t`, against the
/// wall's closed volume.
fn read_back_shells(degrees: f64, hole: f64, t: f64) {
    let tol = Tol::witness();
    let name = format!("{degrees} degrees, a hole of {hole}, by {t}");
    let text = step_string(&drilled(degrees, hole), &StepOptions::default(), tol)
        .unwrap_or_else(|e| panic!("{name}: export: {e:?}"));
    let back = match import_step(&text, &common::own_import_options(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(other) => panic!("{name}: imported as no solid: {other:?}"),
        Err(e) => panic!("{name}: import: {}", e.render()),
    };
    let shelled = topo::shell(&back, t, tol, geom_core::WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("{name}: shell: {e}"));
    topo::validate_geometric(&shelled.body, tol)
        .unwrap_or_else(|e| panic!("{name}: tier 3 refuses it: {e:?}"));
    let of = |inset: f64| {
        let (big, half) = (RUN.0 - inset, RUN.1 - inset);
        2.0 * PI * big * big * half - taken(big, hole + inset) / degrees.to_radians().sin()
    };
    let want = of(0.0) - of(t);
    let got = shelled
        .body
        .measure(topo::test_support::pinned_resolution::<f64>(tol))
        .expect("the shell measures")
        .enclosure;
    assert!(
        (got.volume - want).abs() <= got.volume_pad + 1e-7 * want,
        "{name}: {} ± {} against {want}",
        got.volume,
        got.volume_pad
    );
}

/// A corner at the loop's tip lands past the reach that its edge's middle
/// asks for.
#[test]
fn a_tip_that_outruns_its_edges_middle() {
    read_back_shells(25.0, 0.003, 0.0005);
}

/// A corner's old place is nearer the widened hole's far side.
#[test]
fn a_corner_nearer_the_far_side() {
    read_back_shells(45.0, 0.0015, 0.0025);
}

/// An edge's old end stands between the widened loop's two sides.
#[test]
fn an_end_between_the_loops_two_sides() {
    read_back_shells(28.0, 0.0015, 0.0025);
}
