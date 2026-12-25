//! **A rim whose weights are uneven, and that goes below the plate beside its
//! corner, is refused** (`census/stands_on.rs`, `rises`). A rational height's
//! derivative carries the squared weight, so where the weights fall away from
//! the cell's first one a descent of many zeros has small coefficients.
//!
//! The rim of `fixtures/uneven-weights/rim_below_its_corner.step` (degree 9,
//! weights 1, 0.05, 0.05, …) starts at height nought, goes to −8.4e-8 and
//! ends at 0.3; the prism is tilted about x, so that rim alone meets the plate.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Tol, Vec3};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support::{brick, turn_about};
use topo::{Body, Cited, Cites, Contact, ContactRecords, ValidationError};

fn moved(body: &Body<f64>, by: &Affine3<f64>) -> Body<f64> {
    topo::transform_rigid(body, &geom_core::test_support::rigid(by, Tol::witness())).unwrap()
}

#[test]
fn a_rim_below_its_corner_is_refused_with_what_the_census_asks_for() {
    let tol = Tol::witness();
    if tol.get().eps > 8e-9 {
        test_utils::vacuity::stood_down(
            "a_rim_below_its_corner_is_refused_with_what_the_census_asks_for",
            "the file's dip of 8.4e-8 is not decided at this epsilon",
        );
        return;
    }
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/uneven-weights/rim_below_its_corner.step"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let Ok(StepImport::Solid { body, .. }) = import_step(&text, &ImportOptions::default(), tol)
    else {
        panic!("the prism imports")
    };
    let post = moved(
        &body.into_body(),
        &turn_about([0.0; 3], [1.0, 0.0, 0.0], -PI / 2.0),
    );
    let post = moved(&post, &Affine3::translation(Vec3::new(0.0, 0.0, 1.0)));
    let post = moved(&post, &turn_about([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 0.3));
    let least = (post.edges())
        .filter_map(|(_, e)| post.get_curve_geom(e.curve).and_then(|g| g.certified()))
        .flat_map(|c| {
            let (t0, t1) = c.params();
            (0..=2000).map(move |k| c.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 2000.0).z)
        })
        .fold(f64::MAX, f64::min);
    assert!(least < 1.0 - 10.0 * tol.get().eps, "the premise: {least}");

    let mut both = brick((-3.0, 4.0), (-3.0, 3.0), (0.0, 1.0), tol);
    topo::graft_disjoint_all_keyed(&mut both, &post).unwrap();
    let mut records = ContactRecords::default();
    let mut asked = vec![];
    let left: Vec<ValidationError> = loop {
        let Err(left) = topo::validate_pseudomanifold(&both, &records, tol) else {
            panic!(
                "sound, {:e} below the plate, with {asked:?} on record",
                1.0 - least
            )
        };
        let more: Vec<_> = (left.iter().filter_map(topo::census_contact_row))
            .map(|row| row.cells)
            .filter(|c| !asked.contains(c))
            .collect();
        if more.is_empty() {
            break left;
        }
        for [a, b] in more {
            asked.push([a, b]);
            records.extend([Cited::new(
                Contact::new(&both, a, b).unwrap(),
                Cites::decided(0),
            )]);
        }
    };
    assert!(!left.is_empty());
}
