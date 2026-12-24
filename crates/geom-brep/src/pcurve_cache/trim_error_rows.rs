//! **A row's trim error holds the image's distance from the edge**
//! ([`PcurveCache::trim_error`]), and within a stated factor of it: rows
//! certified on a chart that is exactly a plane or a cylinder, then read
//! against that chart moved a known distance.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3, Vec3};

use super::harmonic_sup_rows::{band, zero};
use super::{Pcurve, PcurveCache};

fn linear(end: f64) -> KnotVector {
    KnotVector::clamped(vec![0.0, 0.0, end, end], 1).unwrap()
}

/// The unit square `S(u, v) = (u, v, 0)`, its control points moved by `by`,
/// one per point, `(0,0)`, `(0,1)`, `(1,0)`, `(1,1)`.
fn square(by: [Vec3<f64>; 4]) -> Surface<f64> {
    let at = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
    let control = at
        .iter()
        .zip(by)
        .map(|(&(x, y), by)| Point3::new(x, y, 0.0) + by)
        .collect();
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(linear(1.0), linear(1.0), control, vec![1.0; 4]).unwrap(),
    ))
}

/// The edge along the square's side `v = 0`, over `[0, 1]`.
fn side() -> Curve3<f64> {
    Curve3::line(
        Point3::origin(),
        geom_core::UnitVec3::squared(Vec3::unit_x()),
    )
}

/// The side's row on the unmoved square: held on its line, and stated as a
/// net.
fn rows() -> [(&'static str, PcurveCache<f64>); 2] {
    let net = NurbsCurve2::new(
        linear(1.0),
        vec![Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)],
        vec![1.0; 2],
    )
    .unwrap();
    let iso = Pcurve::iso_line_for_tests([0.0, 0.0], [1.0, 0.0]).unwrap();
    [("iso", iso), ("net", Pcurve::General(Arc::new(net)))].map(|(what, image)| {
        let row = PcurveCache::certify_stated_image(
            &image,
            (0.0, 1.0),
            &side(),
            &square([Vec3::zero(); 4]),
            band(),
            Some(crate::FittedLane::certified()),
        );
        (what, row.unwrap())
    })
}

/// **The error of a side whose chart moved `δ` is `δ`**: off its own
/// plane, along it square to the side (where the side still lies on the
/// plane, and only its image has left it), and at one end alone. Each is
/// held from below, and from above to a millionth. Past the band's zero
/// the iso row still says how far, and the net's, whose bound is the
/// fitted door's, says nothing. Red where the distance from the plane is
/// read for the trim's, or where one end of the span is left out.
#[test]
fn a_moved_charts_side_reads_how_far_it_moved() {
    let (x, z) = (Vec3::unit_y(), Vec3::unit_z());
    let none = Vec3::zero();
    for (what, row) in rows() {
        for (how, by) in [
            ("off its plane", [z; 4]),
            ("along its plane", [x; 4]),
            ("at its start", [z, none, none, none]),
            ("at its end", [none, none, z, none]),
        ] {
            for s in [0.0, 0.5, 0.9, 2.0, 15.0] {
                let off = s * zero();
                let read = row.trim_error(&side(), &square(by.map(|by| by * off)), band());
                if what == "net" && s > 1.0 {
                    assert_eq!(read, None, "{what}, {how}, {s}ε");
                    continue;
                }
                let error = read.unwrap_or_else(|| panic!("{what}, {how}, {s}ε: no error"));
                assert!(
                    off <= error && error <= off * (1.0 + 1e-6) + 1e-15,
                    "{what}, {how}, {s}ε: {error:e} for {off:e}"
                );
            }
        }
    }
}

/// **A span whose end stands for no value gives no error.** An end that
/// was computed off its domain still carries finite bounds, inside the
/// image's: a reader of the bounds alone would take them. Red, for the
/// net, where the ends are not asked.
#[test]
fn a_span_that_does_not_certify_gives_no_error() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{CertifiedEnclosure as _, Interval, scalar_map::Included as _};
    let (chart, side) = (square([Vec3::zero(); 4]).included(), side().included());
    let net = NurbsCurve2::new(
        linear(1.0),
        vec![Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)],
        vec![1.0; 2],
    )
    .unwrap();
    let at = |x: f64| Interval::from_bounds(x, x);
    let mut row = PcurveCache::certify_stated_image(
        &Pcurve::General(Arc::new(net.included())),
        (at(0.0), at(1.0)),
        &side,
        &chart,
        band(),
        Some(crate::FittedLane::certified()),
    )
    .unwrap();
    assert!(row.trim_error(&side, &chart, band()).is_some());
    let end = geom_core::Real::sqrt(Interval::from_bounds(-1.0, 1.0));
    assert_eq!(end.certified_bracket(), None);
    assert_eq!(end.hi(), 1.0);
    row.param_end = end;
    assert_eq!(row.trim_error(&side, &chart, band()), None);
}

/// **The error is never rounded under the distance**, of either row. The
/// square's side moved by `(0, a, b)` units, a power of two, lies `√(a² + b²)` of
/// them off, compared by the exact sign of the error's square less
/// `a² + b²`. Red where the envelope is read at `f64`, whose root rounds
/// under some of these.
#[test]
fn the_error_is_rounded_over_the_distance() {
    // Thirty-two of them within the band's zero, past which a net gives none.
    let unit = 2.0_f64.powi(zero().log2().floor() as i32 - 5);
    for (what, row) in rows() {
        for a in 1..12_u32 {
            for b in a..12 {
                let (a, b) = (f64::from(a), f64::from(b));
                let by = Vec3::new(0.0, a * unit, b * unit);
                let error = row.trim_error(&side(), &square([by; 4]), band());
                let units = error.unwrap() / unit;
                let over = units.mul_add(units, -(a * a + b * b));
                assert!(over >= 0.0, "{what}, ({a}, {b}): {units:e}");
            }
        }
    }
}

/// **A spline seam's error is over its whole span.** The square's side
/// `u = 0` as a spline edge over `[0, 1]`, its image run at a rate `δ` short
/// of the edge's own: the two start together and end `δ` apart. Red where
/// half the span is read.
#[test]
fn a_spline_seams_error_is_over_its_whole_span() {
    let off = 0.5 * zero();
    let ends = vec![Point3::origin(), Point3::new(0.0, 1.0, 0.0)];
    let edge = geom::NurbsCurve3::new(linear(1.0), ends, vec![1.0; 2]).unwrap();
    let edge = Curve3::Nurbs(Arc::new(edge));
    let chart = square([Vec3::zero(); 4]);
    let image = Pcurve::iso_line_for_tests([0.0, 0.0], [0.0, 1.0 - off]).unwrap();
    let lane = Some(crate::FittedLane::certified());
    let row =
        PcurveCache::certify_stated_image(&image, (0.0, 1.0), &edge, &chart, band(), lane).unwrap();
    let error = row.trim_error(&edge, &chart, band()).unwrap();
    assert!(
        off * (1.0 - 1e-6) <= error && error <= off * (1.0 + 1e-6) + 1e-15,
        "{error:e} for {off:e}"
    );
}

/// **An arc rim's error, its wall a cylinder grown by `δ`**: the image
/// lies `δ` outside the circle at every point, and the control-difference
/// hull reads the middle control point's, `√2·δ` on a quarter turn. An
/// edge that runs past the arc within the band is off its image by what it
/// runs past: red where half the span is read. A carrier the class does not
/// take, and a chart that is no spline, give none.
#[test]
fn an_arc_rims_error_is_its_walls_growth() {
    let wall = |radius: f64| {
        super::iso_arc_weight_rows::ArcRow::quarter(
            radius,
            [1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
        )
        .wall::<f64>()
    };
    let circle = |radius: f64| {
        Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(radius),
            Vec3::unit_x(),
        )
    };
    let end = core::f64::consts::FRAC_PI_2;
    let image = crate::pick_arc_rim(&circle(1.0), (0.0, end), &wall(1.0), band())
        .unwrap()
        .unwrap();
    let row = PcurveCache::certify(image, 0.0, end, &circle(1.0), &wall(1.0), band()).unwrap();
    for s in [0.0, 0.5, 2.0] {
        let off = s * zero();
        let error = row
            .trim_error(&circle(1.0), &wall(1.0 + off), band())
            .unwrap();
        assert!(
            off * (1.0 - 1e-6) - 1e-15 <= error && error <= off * 1.415 + 1e-14,
            "{s}ε: {error:e} for {off:e}"
        );
    }
    // An edge that runs half a tolerance past its image's arc, where the
    // image stands still at the arc's end: the miss is at the span's end.
    let off = 0.5 * zero();
    let image = crate::pick_arc_rim(&circle(1.0), (0.0, end), &wall(1.0), band())
        .unwrap()
        .unwrap();
    let past = PcurveCache::certify(image, 0.0, end + off, &circle(1.0), &wall(1.0), band());
    let error = past.unwrap().trim_error(&circle(1.0), &wall(1.0), band());
    assert!(
        error.is_some_and(|e| off * (1.0 - 1e-3) <= e && e <= off * (1.0 + 1e-3) + 1e-14),
        "past the arc's end: {error:?} for {off:e}"
    );
    assert_eq!(row.trim_error(&side(), &wall(1.0), band()), None, "a line");
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    assert_eq!(
        row.trim_error(&circle(1.0), &plane, band()),
        None,
        "a plane"
    );
}
