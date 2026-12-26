//! Rows on a volume that is a closed sum beside a quadrature's enclosure:
//! the order of the reported sum, what a refused enclosure and one with an
//! open side answer, and what each end of the enclosure is.
#![allow(clippy::expect_used, clippy::panic)]

use super::*;

fn at<T: Real>(contribution: FaceFlux<T>) -> FaceRun<T> {
    FaceRun {
        face: FaceKey::null(),
        contribution,
        state: FaceState::Closed,
        about: ReadAbout::Shell(Point3::origin()),
        refined: 0,
    }
}

fn closed<T: Real>(flux: f64) -> FaceRun<T> {
    at(FaceFlux::Closed(FaceContribution {
        flux: T::from_f64(flux),
        area: T::from_f64(1.0),
    }))
}

fn quadrature<T: Real>(flux: Interval) -> FaceRun<T> {
    at(FaceFlux::Quadrature {
        flux,
        area: Interval::from_bounds(1.0, 1.0),
    })
}

/// **The reported number is summed face by face in the walk's order**,
/// closed forms and midpoints interleaved. The fluxes are such that either
/// kind summed first ends elsewhere.
#[test]
fn the_reported_volume_is_summed_in_the_walks_order() {
    let runs = [
        closed::<f64>(1.0),
        quadrature(Interval::from_bounds(1e16, 1e16)),
        closed(1.0),
        quadrature(Interval::from_bounds(-1e16, -1e16)),
        closed(3.0),
    ];
    let walked = (((1.0 + 1e16) + 1.0) + -1e16) + 3.0;
    let split = (1.0 + 1.0 + 3.0) + (1e16 + -1e16);
    assert!(walked != split, "the row's fluxes tell the orders apart");
    let props = fold_runs(&runs);
    assert_eq!(props.volume.to_bits(), (walked / 3.0_f64).to_bits());
    assert_eq!(props.volume_pad.to_bits(), 0.0_f64.to_bits());
}

/// **A refused quadrature stays refused** through the fold, the report and
/// the sign: no ends, a `NaN` number, and a poisoned read.
#[test]
fn a_refused_quadrature_has_no_ends_no_number_and_no_sign() {
    let refused = Interval::from_bounds(-1.0, 4.0).sqrt();
    assert!(refused.ends().is_none(), "the row's enclosure is refused");
    let props = fold_runs(&[closed::<f64>(6.0), quadrature(refused)]);
    assert!(props.enclosure().volume.is_none());
    assert!(props.volume.is_nan() && props.volume_pad.is_nan());
    let name = geom_core::test_support::StandIn::Reading.erased();
    let RoleRead::Unread(read) = read_sign(props.reading(), name) else {
        panic!("a refused enclosure decides nothing")
    };
    assert!(read.poisoned() && !read.reads_zero());
}

/// **The report's ends hold the closed sum and the quadrature**: each end
/// is the sum with that end of the enclosure.
#[test]
fn the_reported_ends_are_the_sum_with_each_end_of_the_enclosure() {
    let props = fold_runs(&[
        closed::<f64>(6.0),
        quadrature(Interval::from_bounds(3.0, 9.0)),
    ]);
    let ends = props.enclosure().volume.expect("a certified volume");
    assert_eq!(ends.pair(), (3.0, 5.0));
}
