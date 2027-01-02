//! A walk asked for one face of its chart ([`super::isolate_on`]): the face
//! is the half `x <= 1/2` of the flat unit patch, read exactly, so what a
//! walk may leave out is what lies past the band beyond that line.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

use super::{ASK_PAST, ClosedIn, SpanCarrier, SplineFaceRefusal, isolate_asking};
use crate::roots::Unsettled;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The flat unit patch `z = 0` over `[0, 1]²`, its chart point its
/// `(x, y)`, so a chart length is a length in metres.
fn flat() -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
        .map(|(x, y)| Point3::new(x, y, 0.0))
        .to_vec();
    NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap()
}

/// The meetings' `u`, asked for the face past `past` boxes; the whole
/// chart's where `past` is `None`.
fn met(
    carrier: &Curve3<f64>,
    params: (f64, f64),
    past: Option<usize>,
) -> Result<Vec<f64>, SplineFaceRefusal> {
    let off = |[(u, _), _]: [(f64, f64); 2]| u > 0.5 + band().escalate();
    let walked = isolate_asking(
        &SpanCarrier::of(carrier),
        params,
        &flat(),
        ClosedIn::of(&flat(), band()),
        band(),
        past.map(|past| (&off as super::OffTheFace<'_>, past)),
    )?;
    let mid = |r: &[(f64, f64); 3]| 0.5 * (r[1].0 + r[1].1);
    Ok(walked.roots.iter().map(mid).collect())
}

/// **The count a walk asks past decides no answer about the face.** The
/// circle of radius `3/10` about `(11/20, 1/2, 0)` crosses the patch at
/// `x = 1/4`, on the face, and at `x = 17/20`, off it. Asked at once, past
/// the shipped count and not at all, the walk lists the meeting on the face
/// once and at one place. The one off it is listed where nothing is asked
/// and left out where all is, so the counts do walk apart.
#[test]
fn a_meeting_of_the_face_is_read_whenever_the_walk_asks() {
    let ring = Curve3::circle(
        Point3::new(0.55, 0.5, 0.0),
        Vec3::unit_y(),
        geom_core::Size::fixture(0.3),
        Vec3::unit_z(),
    );
    let span = (0.6, 0.6 + 1.9 * core::f64::consts::PI);
    let read = |past| met(&ring, span, past).unwrap();
    let on = |all: &[f64]| all.iter().copied().filter(|u| *u < 0.5).collect::<Vec<_>>();
    let (never, shipped, once) = (read(None), read(Some(ASK_PAST)), read(Some(0)));
    assert_eq!((never.len(), once.len()), (2, 1), "{never:?} {once:?}");
    for all in [&never, &shipped, &once] {
        let on = on(all);
        assert_eq!(on.len(), 1, "one on the face: {all:?}");
        assert!((on[0] - 0.25).abs() < 1e-9, "at x = 1/4: {all:?}");
    }
}

/// **A span the walk cannot isolate off the face is no refusal of the
/// face's.** Two spans off it: one through the patch's edge `x = 1`, where
/// no box proves a meeting, and one lying in the patch along `x = 3/4`,
/// which no box is clear of. Each refuses where nothing is asked, and has
/// no meeting of the face where the walk asks, at either count.
///
/// *Breaks if* a box off the face is not settled, or only at the floor: the
/// lying span then spends the walk's budget on floor boxes.
#[test]
fn an_unprovable_meeting_off_the_face_is_none_of_its() {
    let through = Curve3::line(
        Point3::new(1.0, 0.3, -0.4),
        UnitVec3::along(Vec3::new(0.0, 0.6, 0.8)),
    );
    let lying = Curve3::line(Point3::new(0.75, 0.1, 0.0), UnitVec3::exact_y());
    for (name, carrier, params) in [("edge", through, (0.0, 0.9)), ("lying", lying, (0.0, 0.8))] {
        let whole = met(&carrier, params, None);
        assert!(
            matches!(whole, Err(SplineFaceRefusal::Unsettled(_))),
            "{name}: the whole chart's walk refuses: {whole:?}"
        );
        for past in [0, ASK_PAST] {
            let got = met(&carrier, params, Some(past));
            assert!(
                matches!(&got, Ok(m) if m.is_empty()),
                "{name}, {past}: {got:?}"
            );
        }
        if name == "lying" {
            let floor = met(&carrier, params, Some(usize::MAX));
            assert!(
                matches!(
                    floor,
                    Err(SplineFaceRefusal::Unsettled(Unsettled::Spent(_)))
                ),
                "{name}: asked at the floor alone: {floor:?}"
            );
        }
    }
}

/// **What lies on the face, or within the band of its rim, still refuses.**
/// The lying span again, along `x = 1/4`, on the face's rim, and 0.5, 3 and
/// 30 zeros past it: a walk's floor box is wider than 30 zeros, so none of
/// these boxes is off the face.
#[test]
fn a_lying_span_on_the_face_or_beside_its_rim_refuses() {
    let eps = band().zero();
    for x in [
        0.25,
        0.5,
        0.5 + 0.5 * eps,
        0.5 + 3.0 * eps,
        0.5 + 30.0 * eps,
    ] {
        let lying = Curve3::line(Point3::new(x, 0.1, 0.0), UnitVec3::exact_y());
        for past in [0, ASK_PAST] {
            let got = met(&lying, (0.0, 0.8), Some(past));
            assert!(
                matches!(got, Err(SplineFaceRefusal::Unsettled(_))),
                "x = {x:e}, asked past {past}: {got:?}"
            );
        }
    }
}
