//! **A rim that comes back to the plate off the record is refused**
//! (`census/stands_on.rs`, `rises`). A cell of a spline whose control heights
//! are a zero below the plane between two high ends is above the plane at
//! those ends and on it between them.
//!
//! The rim of `fixtures/flat-foot/rim_back_on_the_plate.step` (degree 5, no
//! weights) starts on the plate at x = -1, rises by 12 cm, is within a zero of
//! the plate from x = 0.489 to 0.495, and ends 6 cm up; the prism is tilted
//! about x, so that rim alone meets the plate.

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
fn a_second_touch_inside_a_rim_is_refused_with_what_the_census_asks_for() {
    let tol = Tol::witness();
    if (tol.get().eps - 1e-9).abs() > 1e-12 {
        test_utils::vacuity::stood_down(
            "a_second_touch_inside_a_rim_is_refused_with_what_the_census_asks_for",
            "the file's foot is as flat as the band at 1e-9 alone",
        );
        return;
    }
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/flat-foot/rim_back_on_the_plate.step"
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
    let eps = tol.get().eps;
    let rim: Vec<Vec<f64>> = (post.edges())
        .filter_map(|(_, e)| post.get_curve_geom(e.curve).and_then(|g| g.certified()))
        .map(|c| {
            let (t0, t1) = c.params();
            (0..=20_000)
                .map(|k| c.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 20_000.0))
                .map(|p| p.z - 1.0)
                .collect()
        })
        .collect();
    assert!(
        rim.iter().flatten().all(|&h| h > -eps),
        "the premise: nowhere below"
    );
    let back = |h: &Vec<f64>| {
        let up = h.iter().position(|&h| h > 0.1);
        h[0].abs() < eps && up.is_some_and(|k| h[k..].iter().any(|&h| h < 0.0))
    };
    assert_eq!(rim.iter().filter(|h| back(h)).count(), 1, "the premise");

    let mut both = brick((-3.0, 4.0), (-3.0, 3.0), (0.0, 1.0), tol);
    topo::graft_disjoint_all_keyed(&mut both, &post).unwrap();
    let mut records = ContactRecords::default();
    let mut asked = vec![];
    let left: Vec<ValidationError> = loop {
        let Err(left) = topo::validate_pseudomanifold(&both, &records, tol) else {
            panic!("sound, with {asked:?} on record")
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
