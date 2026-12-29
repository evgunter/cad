//! **How the path's bend changes along the stations and the sizes**: its
//! first order over a cell, in certification arithmetic that carries a
//! derivative.
//!
//! The derivative is of closed forms of a centre and a size, and is used up
//! here: no surface, curve or body is read or built at a scalar that carries
//! one.

use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Dual, DualInterval, Interval, Vec3};

use super::V3;
use super::support::{Jet, Support};
use super::tube::{Cell, Pair};
use crate::distance_form::{DistanceForm, DistanceJet, whole_bend};

/// The same distance at a scalar that carries a derivative, its own
/// numbers held still.
fn still(form: DistanceForm<Interval>) -> DistanceForm<DualInterval> {
    let one = DualInterval::constant;
    let all = |v: Vec3<Interval>| Vec3::new(one(v.x), one(v.y), one(v.z));
    match form {
        DistanceForm::Plane { origin, normal } => DistanceForm::Plane {
            origin: all(origin),
            normal: all(normal),
        },
        DistanceForm::Sphere { center, radius } => DistanceForm::Sphere {
            center: all(center),
            radius: one(radius),
        },
        DistanceForm::Cylinder {
            origin,
            axis,
            radius,
        } => DistanceForm::Cylinder {
            origin: all(origin),
            axis: all(axis),
            radius: one(radius),
        },
        DistanceForm::Cone {
            origin,
            rise,
            axis,
            sin,
            cos,
        } => DistanceForm::Cone {
            origin: all(origin),
            rise: one(rise),
            axis: all(axis),
            sin: one(sin),
            cos: one(cos),
        },
        DistanceForm::Torus {
            center,
            axis,
            major,
            minor,
        } => DistanceForm::Torus {
            center: all(center),
            axis: all(axis),
            major: one(major),
            minor: one(minor),
        },
    }
}

/// [`Support::jet`] of a centre that moves, and how it moves with it.
fn jet_moved(support: &Support, x: Vec3<DualInterval>) -> DistanceJet<DualInterval> {
    let sign = DualInterval::constant(support.sign);
    still(support.form).jet(x).times(sign)
}

/// **The square of the size times the whole of the path's bend**, by its
/// first order over the ranges: its value at their middle, and its
/// derivatives over them times how far they reach from there. Its error goes
/// with the square of the ranges' width, where that of its formula goes with
/// the width. Beside it, whether the stations' range leaves more of it
/// unknown than the sizes'.
pub(super) fn first_order(
    pair: &Pair,
    (cell, stations): (&Cell, Interval),
    size: Interval,
    (x, jets): (V3, &[Jet; 2]),
) -> Option<(Interval, bool)> {
    let mid = |x: Interval| x.is_certified().then(|| Interval::point(middle_of(x)));
    let (s0, size0) = (mid(stations)?, mid(size)?);
    let one = DualInterval::constant;
    let at = cell.over(pair, s0, cell.offsets(size0));
    let bent = |x: Vec3<DualInterval>, size: DualInterval| {
        whole_bend([0, 1].map(|i: usize| jet_moved(&pair[i], x)), size)
    };
    let value = bent(at.map(one), one(size0)).value;
    let [by_s, by_size] = cell.ways(jets);
    let slope = |way: V3, grows: Interval| {
        let x = Vec3::new(
            Dual::new(x.x, way.x),
            Dual::new(x.y, way.y),
            Dual::new(x.z, way.z),
        );
        bent(x, Dual::new(size, grows)).deriv
    };
    let off = [
        slope(by_s, Interval::zero()) * (stations - s0),
        slope(by_size, Interval::one()) * (size - size0),
    ];
    let whole = value + off[0] + off[1];
    whole
        .is_certified()
        .then(|| (whole, off[0].width() >= off[1].width()))
}
