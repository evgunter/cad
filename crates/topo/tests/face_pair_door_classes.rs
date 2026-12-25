//! **The face-pair door on the smallest bodies of its two classes, at
//! each ε**: two unit cubes stacked, the upper turned by `θ = k·ε` about
//! the line through the shared face's centre along `x`; and two half-turn
//! cylinder walls of length 1, the second's axis tilted by `θ` about `y`,
//! each sheet sided by its loop (`set_sheet_sense`), so each face holds
//! its own patch. The door answers one carrier while every point of both
//! faces is decided Zero, refuses in band while none stands past the
//! band, and answers two carriers once a point of a face does. Sided,
//! the cylinders hold each face's inside points on its own cover, so
//! the door reads them where it reads the cubes.

#![allow(clippy::expect_used, clippy::panic)]

use geom_brep::{CarrierEqError, CarrierRelation, FaceSense};
use geom_core::{Band, Point3, Tol};
use topo::boolean::carrier_pair_relation;
use topo::test_support::{CylFrame, cyl_wall_sheet, face_facing, mapped_cube, set_sheet_sense};

/// The door's answer, as a word.
fn word(
    r: &Result<Result<Option<CarrierRelation>, CarrierEqError>, topo::boolean::PairUnread>,
) -> &'static str {
    match r {
        Ok(Ok(Some(CarrierRelation::Distinct))) => "two",
        Ok(Ok(Some(_))) => "one",
        Ok(Ok(None)) => "no one relation",
        Ok(Err(CarrierEqError::Undecided { .. })) => "in band",
        Ok(Err(CarrierEqError::Escalated { .. })) => "escalated",
        Err(_) => "unread",
    }
}

fn cubes(k: f64, band: Band, tol: Tol) -> &'static str {
    let theta = k * band.zero();
    let (s, c) = theta.sin_cos();
    let lower = topo::test_support::finished("lower", mapped_cube(Point3::new, tol), tol);
    let upper = topo::test_support::finished(
        "upper",
        mapped_cube(
            move |x, y, z| {
                let (dy, dz) = (y - 0.5, z);
                Point3::new(x, 0.5 + c * dy - s * dz, 1.0 + s * dy + c * dz)
            },
            tol,
        ),
        tol,
    );
    word(&carrier_pair_relation(
        &lower,
        face_facing(&lower, 1.0),
        &upper,
        face_facing(&upper, -1.0),
        band,
    ))
}

fn cylinders(k: f64, band: Band, tol: Tol) -> &'static str {
    let half = core::f64::consts::FRAC_PI_2;
    let theta = k * band.zero();
    let mut a = topo::Body::<f64>::new();
    let fa = cyl_wall_sheet(
        &mut a,
        CylFrame::canonical(1.0),
        (-half, half),
        (-0.5, 0.5),
        tol,
    );
    set_sheet_sense(&mut a, fa, FaceSense::ALONG, tol);
    let mut b = topo::Body::<f64>::new();
    let fb = cyl_wall_sheet(
        &mut b,
        CylFrame::tilted(1.0, theta),
        (-half, half),
        (-0.5, 0.5),
        tol,
    );
    set_sheet_sense(&mut b, fb, !FaceSense::ALONG, tol);
    word(&carrier_pair_relation(&a, fa, &b, fb, band))
}

/// Pinned at every `ε` the suite runs at (`K = 10`): both classes one
/// carrier to `k = 1.5`, in band from `k = 2` to `19`, two carriers
/// from `k = 21`. The cylinders are two carriers at `k = 20` too; the
/// cubes' far corner there stands `½·sin(20·ε)` off, under the escalate
/// edge by less than the corner's rounding, which reads it either way.
#[test]
fn the_door_on_turned_cubes_and_tilted_cylinders_at_each_eps() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    assert_eq!(band.escalate(), 10.0 * band.zero(), "the rows pin K = 10");
    let want = |k: f64| match k {
        k if k <= 1.5 => "one",
        k if k <= 19.0 => "in band",
        _ => "two",
    };
    for k in [
        0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 9.0, 10.0, 14.0, 15.0, 19.0, 20.0, 21.0, 30.0, 100.0,
    ] {
        let (c, y) = (cubes(k, band, tol), cylinders(k, band, tol));
        assert_eq!(
            y,
            want(k),
            "the cylinders at k = {k}, ε = {:e}",
            band.zero()
        );
        if k == 20.0 {
            assert!(matches!(c, "in band" | "two"), "the cubes at k = 20: {c}");
        } else {
            assert_eq!(c, want(k), "the cubes at k = {k}, ε = {:e}", band.zero());
        }
    }
}

/// **A ridge on a long face is one plane, undecided or two carriers by
/// its far corners' stand-off, `2d`**, at each ε. A prism 100 long whose
/// top rises `d·ε` at its middle, finished: under `0.5ε` high, the two
/// halves of the top are one plane, so they must merge; up to `5ε`,
/// whether they are is undecided; past it they are two carriers and the
/// body finishes.
#[test]
fn a_low_ridge_on_a_long_face_reads_by_its_far_corners() {
    use topo::ValidationError;
    let tol = Tol::witness();
    let e = Band::linear(tol).expect("the witness band").zero();
    let finish = |d: f64| {
        let body = topo::test_support::prism_z::<f64>(
            &[
                (0.0, 0.0),
                (2.0, 0.0),
                (2.0, 1.0),
                (1.0, 1.0 + d * e),
                (0.0, 1.0),
            ],
            0.0,
            100.0,
            tol,
        )
        .body;
        topo::finish(topo::Built::of(body), tol).map(|_| ())
    };
    let has = |d: f64, merge: fn(&ValidationError) -> bool| match finish(d) {
        Err(refused) => refused.as_slice().iter().any(merge),
        Ok(()) => false,
    };
    for d in [0.2, 0.45] {
        assert!(
            has(d, |f| matches!(
                f,
                ValidationError::MergeableFacesAtRest { .. }
            )),
            "a ridge {d}ε high: the halves are one plane: {:?}",
            finish(d)
        );
    }
    for d in [0.6, 1.5, 3.0] {
        assert!(
            has(d, |f| matches!(
                f,
                ValidationError::MergeUndecidedAtRest { .. }
            )),
            "a ridge {d}ε high: undecided: {:?}",
            finish(d)
        );
    }
    for d in [6.0, 30.0] {
        assert_eq!(finish(d), Ok(()), "a ridge {d}ε high: two carriers");
    }
}
