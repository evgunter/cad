//! **An iso image on a spline wall is metered by the wall's sup stretch**: a
//! box answers as its members do, and stays open where they part, and an
//! envelope holds the dense miss of its image.
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{ChartLine, Pcurve, PcurveCache, PcurveCertifyError};
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, UnitVec3, Vec3};
use std::sync::Arc;

/// Bilinear: the column `u = 0` is one metre along `z` at every `w`, the
/// column `u = 1` runs `w` metres, so `sup |S_v| = max(1, w)`.
fn patch<T: geom_core::Decide>(w: T) -> Surface<T> {
    let k = || {
        Knots::from(KnotVector::unit_segment(core::num::NonZeroUsize::MIN)).fixture_at(T::from_f64)
    };
    let (z, o) = (T::zero(), T::one());
    let control = vec![
        Point3::new(z, z, z),
        Point3::new(z, z, o),
        Point3::new(o, z, z),
        Point3::new(o, z, w),
    ];
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(k(), k(), control, vec![o; 4]).unwrap(),
    ))
}

/// The column `u = 0` under its own line, run `over` past the chart's end.
fn overrun<T: geom_core::Decide>(w: T, over: f64) -> Result<PcurveCache<T>, PcurveCertifyError> {
    let (z, o) = (T::zero(), T::one());
    PcurveCache::certify(
        Pcurve::IsoLine {
            line: ChartLine::column(z),
            at0: z,
            rate: o,
        },
        z,
        o + T::from_f64(over),
        &Curve3::line(Point3::new(z, z, z), UnitVec3::squared(Vec3::new(z, z, o))),
        &patch(w),
        band(),
    )
}

/// **A box does not refuse for good what a member of it certifies.** The
/// overrun is half the band's zero at `w = 1` and far past the band at
/// `w = 100`: over `[1, 100]` the answer is undecided, and a split decides.
#[test]
fn a_box_whose_members_part_is_undecided_and_not_refused() {
    let over = 0.5 * band().zero();
    assert!(overrun(1.0, over).is_ok(), "the member w = 1 certifies");
    assert!(matches!(
        overrun(100.0, over),
        Err(PcurveCertifyError::IsoUnsupported { .. })
    ));
    let boxed = overrun(Interval::from_bounds(1.0, 100.0), over);
    assert!(
        matches!(&boxed, Err(PcurveCertifyError::Escalated { cause, .. }) if !cause.terminal_sliver),
        "over the box: {:?}",
        boxed.err()
    );
}

/// **An envelope holds the dense miss of its image**, for random walls,
/// images off their column by random shares of the band in every parameter,
/// run either way, and carriers off it too.
#[test]
fn an_iso_envelope_holds_a_dense_miss() {
    let mut rng = test_utils::fuzz::start("iso-image-envelope");
    let z = band().zero();
    let (mut forward, mut backward) = (0, 0);
    for _ in 0..test_utils::fuzz::scaled(400) {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        // Uneven stretch: some walls are nearly still along `v` at `u = 0`.
        let slow = 10f64.powf(-6.0 * rng.unit());
        let mut control = Vec::new();
        for i in 0..4 {
            for j in 0..4 {
                let (x, y) = (f64::from(i) / 3.0, f64::from(j) / 3.0);
                let s = if i == 0 { slow } else { 1.0 };
                control.push(Point3::new(
                    2.0 * x + 0.1 * rng.unit(),
                    0.3 * s * rng.unit(),
                    s * (y + 0.1 * rng.unit()),
                ));
            }
        }
        let wall = NurbsSurface::new(ku, kv, control, vec![1.0; 16]).unwrap();
        let surface = Surface::Nurbs(Arc::new(wall.clone()));
        let (su, sv) = geom_brep::chart_stretch_sup(&surface).unwrap();
        let mut off = |s: f64| 0.6 * z * (2.0 * rng.unit() - 1.0) / s;
        let (du, d0, d1, dc) = (off(su.get()), off(sv.get()), off(sv.get()), off(1.0));
        let side = f64::from(u8::from(rng.unit() < 0.3));
        let back = rng.unit() < 0.5;
        let u = side + du;
        let row = geom_brep::interior_iso_u(&wall, side).unwrap();
        let mut pts: Vec<_> = row
            .control()
            .iter()
            .map(|p| Point3::new(p.x + dc, p.y, p.z))
            .collect();
        if back {
            pts.reverse();
        }
        let carrier =
            NurbsCurve3::new(row.knot_values().clone(), pts, row.weights().to_vec()).unwrap();
        let (at0, rate) = if back {
            (1.0 + d0, -1.0 + d1)
        } else {
            (d0, 1.0 + d1)
        };
        let got = PcurveCache::certify(
            Pcurve::IsoLine {
                line: ChartLine::column(u),
                at0,
                rate,
            },
            0.0,
            1.0,
            &Curve3::Nurbs(Arc::new(carrier.clone())),
            &surface,
            band(),
        );
        let Ok(cache) = got else { continue };
        *(if back { &mut backward } else { &mut forward }) += 1;
        let bound = cache.certificate().envelope.hi();
        let miss = (0..=200)
            .map(|k| f64::from(k) / 200.0)
            .map(|t| wall.eval(u, at0 + rate * t).distance(carrier.eval(t)))
            .fold(0.0, f64::max);
        assert!(
            miss <= bound * (1.0 + 1e-12) + 1e-14,
            "{miss:e} past {bound:e}: u {u:e}, back {back}, slow {slow:e}"
        );
        assert!(bound <= z);
    }
    assert!(
        forward > 0 && backward > 0,
        "{forward} forward, {backward} back"
    );
}
