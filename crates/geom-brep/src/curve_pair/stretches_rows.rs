//! Rows of [`super::shares_a_run`]: which pairs share a run, by their stops.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::f64::consts::TAU;

use geom::Curve3;
use geom_core::{Band, Point3, Size, Vec3};

use super::one_spline_rows::spline;
use super::{Span, Stretches, shares_a_run};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// How many runs `a` and `b` share, asked either way round; `None` where a
/// stretch is not read.
fn runs(a: &Span<'_, f64>, b: &Span<'_, f64>) -> Option<usize> {
    let count = |a: &Span<'_, f64>, b: &Span<'_, f64>| match shares_a_run(a, b, band()) {
        Stretches::Stopless | Stretches::Clear(_) => Some(0),
        Stretches::Shared(runs) => {
            for run in &runs {
                for (span, t) in [(a, run.params.0), (b, run.params.1)] {
                    let off = (span.carrier().eval(t) - run.point).norm();
                    assert!(off < 1e-8, "the point is {off} off");
                }
            }
            Some(runs.len())
        }
        Stretches::Open(_) => None,
    };
    let one = count(a, b);
    assert_eq!(one, count(b, a), "asked the other way round");
    one
}

/// A cubic over two uniform spans, its last two control points by `up`.
fn cubic(up: f64) -> Curve3<f64> {
    let at = |x: f64, y: f64| Point3::new(x, y, 0.1 * x * y);
    let control = vec![
        at(0.0, 0.0),
        at(1.0, 1.0),
        at(2.0, 0.5),
        at(3.0, 1.0 + up),
        at(4.0, up),
    ];
    spline(3, control, &[1.0; 5])
}

/// **One spline on two nets**, a knot put in, is one curve. So it is with one of
/// them run over a part.
#[test]
fn a_spline_and_its_copy_on_a_finer_net_share_a_run() {
    let plain = cubic(0.0);
    let Curve3::Nurbs(net) = &plain else {
        panic!("a spline")
    };
    let finer = Curve3::Nurbs(std::sync::Arc::new(net.insert_knot(0.3, 2).unwrap()));
    let a = Span::new(&plain, (0.0, 1.0));
    assert!(runs(&a, &Span::new(&finer, (0.0, 1.0))).unwrap() > 0);
    assert!(runs(&a, &Span::new(&finer, (0.35, 0.45))).unwrap() > 0);
}

/// **Two splines that agree up to a knot and part there** share the run up to
/// it, which ends at an end of neither: the knot is what stops it.
#[test]
fn two_splines_that_part_at_a_knot_share_the_run_before_it() {
    // Of degree one: the control points are the corners.
    let at = |x: f64, y: f64| Point3::new(x, y, 0.0);
    let line = |last| spline(1, vec![at(0.0, 0.0), at(1.0, 0.0), last], &[1.0; 3]);
    let (one, other) = (line(at(2.0, 0.4)), line(at(2.0, -0.4)));
    let whole = |c| Span::new(c, (0.0, 1.0));
    assert_eq!(runs(&whole(&one), &whole(&other)), Some(1));
    assert_eq!(runs(&Span::new(&one, (0.5, 1.0)), &whole(&other)), Some(0));
}

/// **Two that are not one**: apart past the band all along but for the end they
/// leave from, and between the two ends that they share. Where they part so
/// slowly that no point of a stretch reads clear and one reads in the band, the
/// stretch is not read.
#[test]
fn two_curves_beside_each_other_share_no_run() {
    let (base, beside, near) = (cubic(0.0), cubic(3e-7), cubic(3e-8));
    let whole = |c| Span::new(c, (0.0, 1.0));
    assert_eq!(runs(&whole(&base), &whole(&beside)), Some(0));
    assert_eq!(runs(&whole(&base), &whole(&near)), None);
    let at = |x: f64, y: f64| Point3::new(x, y, 0.0);
    let arch = |h: f64| spline(2, vec![at(0.0, 0.0), at(1.0, h), at(2.0, 0.0)], &[1.0; 3]);
    let (low, high) = (arch(1.0), arch(1.0 + 1e-6));
    assert_eq!(runs(&whole(&low), &whole(&high)), Some(0));
}

/// **A ring in two copies**: with their vertices apart, on one, with one of them
/// on no vertex and with neither on any. And a ring beside it shares none.
#[test]
fn a_ring_in_two_copies_shares_its_whole_turn() {
    let ring = |r: f64| {
        let (axis, u) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        Curve3::circle(Point3::new(0.0, 0.0, 0.0), axis, Size::fixture(r), u)
    };
    let (one, two, wide) = (ring(1.0), ring(1.0), ring(1.0 + 1e-6));
    let from = |c, t: f64| Span::new(c, (t, t + TAU));
    for (what, a, b, want) in [
        ("apart", from(&one, 0.0), from(&two, 1.0), 2),
        ("on one", from(&one, 0.0), from(&two, 0.0), 1),
        ("one free", from(&one, 0.0), from(&two, 1.0).endless(), 1),
        (
            "both free",
            from(&one, 0.0).endless(),
            from(&two, 1.0).endless(),
            1,
        ),
        (
            "beside",
            from(&one, 0.0).endless(),
            from(&wide, 1.0).endless(),
            0,
        ),
        ("beside, held", from(&one, 0.0), from(&wide, 1.0), 0),
    ] {
        assert_eq!(runs(&a, &b), Some(want), "{what}");
    }
    // An arc of it, over either's vertex.
    let arc = Span::new(&two, (-0.5, 0.5));
    assert_eq!(runs(&from(&one, 0.0), &arc), Some(2));
    assert_eq!(runs(&from(&one, 0.0).endless(), &arc), Some(1));
}
