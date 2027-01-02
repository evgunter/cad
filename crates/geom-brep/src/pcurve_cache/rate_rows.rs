//! **Each image form's rate box against its image** ([`Pcurve::rate_box`],
//! `rate`'s module docs).
//!
//! By the mean value theorem every chord slope `(P(b) − P(a))/(b − a)`
//! with `a < b` in a piece is the derivative at some parameter of the
//! piece, so it lies in the piece's box on each axis. A row cuts a span
//! into pieces, reads each piece's box, and asserts every chord of a fine
//! schedule inside the piece lands in it: a dropped term, a flipped sign
//! or a branch read wrong puts some chord outside. Where a box is read at
//! `Interval`, its outer bounds are asserted to hold the `f64` image's
//! chords. A row on tightness pins that a 64th of a span decides the sign
//! of a channel that keeps one, which is what reads an image as monotone.

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::scalar_map::Included as _;
use std::sync::Arc;

use geom::Quarter;
use geom_core::interval::Interval;
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Point2, Point3, Vec2, Vec3};

use super::projected::{FramedCarrier, ProjectedChart, ProjectedImage};
use super::*;
use crate::offset::Nappe;

/// A chord slope wrapped into `(−π, π]` on an angle channel (a projected
/// azimuth is named on one branch per piece).
fn slope(d: f64, h: f64, angle: bool) -> f64 {
    let d = if angle {
        (d + PI).rem_euclid(TAU) - PI
    } else {
        d
    };
    d / h
}

/// How many pieces of `[t0, t1]` the box reads, every chord of `CHORDS`
/// equal steps inside each piece in its box, `rate` the box at whatever
/// scalar, read here as `f64` outer bounds. Answers the number of pieces
/// read, and the widest box's width over the largest chord slope's
/// magnitude per axis (how tight the box is at this cut).
fn holds(
    what: &str,
    image: &Pcurve<f64>,
    rate: impl Fn(f64, f64) -> Result<[(f64, f64); 2], NoSpeedBound>,
    (t0, t1): (f64, f64),
    pieces: u32,
    angles: (bool, bool),
) -> [f64; 2] {
    const CHORDS: u32 = 24;
    let mut widest = [0.0f64; 2];
    let mut fastest = [0.0f64; 2];
    for k in 0..pieces {
        let a = t0 + (t1 - t0) * f64::from(k) / f64::from(pieces);
        let b = t0 + (t1 - t0) * f64::from(k + 1) / f64::from(pieces);
        let boxes = rate(a, b).unwrap_or_else(|e| panic!("{what}: piece {k} refused {e:?}"));
        for (i, &(lo, hi)) in boxes.iter().enumerate() {
            widest[i] = widest[i].max(hi - lo);
        }
        for j in 0..CHORDS {
            let x = a + (b - a) * f64::from(j) / f64::from(CHORDS);
            let y = a + (b - a) * f64::from(j + 1) / f64::from(CHORDS);
            let (p, q) = (image.eval(x), image.eval(y));
            for (i, (d, angle)) in [(q.x - p.x, angles.0), (q.y - p.y, angles.1)]
                .into_iter()
                .enumerate()
            {
                let s = slope(d, y - x, angle);
                fastest[i] = fastest[i].max(s.abs());
                let (lo, hi) = boxes[i];
                let tol = 1e-7 * (1.0 + lo.abs().max(hi.abs()));
                assert!(
                    s >= lo - tol && s <= hi + tol,
                    "{what}: piece {k} [{a}, {b}] axis {i}: a chord at [{x}, {y}] moves at \
                     {s:.17e}, outside its rate box [{lo:.17e}, {hi:.17e}]"
                );
            }
        }
    }
    let ratio = |w: f64, s: f64| if s > 0.0 { w / s } else { w };
    [ratio(widest[0], fastest[0]), ratio(widest[1], fastest[1])]
}

/// The `f64` box of `image` as two ranges.
fn at_f64(image: &Pcurve<f64>) -> impl Fn(f64, f64) -> Result<[(f64, f64); 2], NoSpeedBound> + '_ {
    |a, b| {
        image
            .rate_box(a, b)
            .map(|w| [(w.u_min, w.u_max), (w.v_min, w.v_max)])
    }
}

/// The `Interval` box of `image`, its outer bounds.
fn at_interval(
    image: &Pcurve<Interval>,
) -> impl Fn(f64, f64) -> Result<[(f64, f64); 2], NoSpeedBound> + '_ {
    |a, b| {
        image
            .rate_box(Interval::from_f64(a), Interval::from_f64(b))
            .map(|w| [(w.u_min.lo(), w.u_max.hi()), (w.v_min.lo(), w.v_max.hi())])
    }
}

/// The closed forms the rows sweep, at any scalar: a harmonic image with
/// every term, a rim, an iso line, two spiric caps and walls (both tori,
/// both senses, a near-tangent cut), and two focal sections (a cone's,
/// a Villarceau circle's), each with the span it is read over and which
/// channels are angles.
#[allow(clippy::type_complexity)]
fn closed_forms<T: Real>() -> Vec<(&'static str, Pcurve<T>, (f64, f64), (bool, bool))> {
    let x = T::from_f64;
    let harmonic = |p0: [f64; 2], pa: [f64; 2], pb: [f64; 2], pl: [f64; 2]| Pcurve::Harmonic {
        u: Channel::Free {
            c: x(p0[0]),
            a: x(pa[0]),
            b: x(pb[0]),
            l: x(pl[0]),
        },
        v: Channel::Free {
            c: x(p0[1]),
            a: x(pa[1]),
            b: x(pb[1]),
            l: x(pl[1]),
        },
    };
    let spiric = |(r, m, d): (f64, f64, f64), image| Pcurve::Spiric {
        major: x(r),
        minor: x(m),
        offset: x(d),
        image,
    };
    let cap = SpiricImage::Cap {
        p0: Point2::new(x(0.3), x(-0.2)),
        pm: Vec2::new(x(0.8), x(0.6)),
        pa: Vec2::new(x(-0.6), x(0.8)),
    };
    let wall = |sense: f64, torus| SpiricImage::Wall {
        u0: x(0.4),
        v0: x(-1.0),
        sense: x(sense),
        torus,
    };
    let focal = |beta: f64, va: f64, vb: f64, vl: f64, sense: f64| {
        Pcurve::FocalSection(FocalImage {
            u0: x(0.3),
            t0: x(0.2),
            second: crate::Channel::Free {
                c: x(1.0),
                a: x(va),
                b: x(vb),
                l: x(vl),
            },
            beta: x(beta),
            sense: x(sense),
        })
    };
    vec![
        (
            "harmonic",
            harmonic([0.5, -1.0], [1.2, 0.3], [-0.4, 0.9], [0.25, -0.1]),
            (-1.0, TAU),
            (false, false),
        ),
        (
            "rim",
            Pcurve::Harmonic {
                u: Channel::Angle {
                    phase: x(0.7),
                    winding: -1,
                },
                v: Channel::constant(x(2.0)),
            },
            (0.0, TAU),
            (false, false),
        ),
        (
            "iso line",
            Pcurve::IsoLine {
                line: crate::ChartLine::column(x(1.5)),
                at0: x(0.25),
                rate: x(-0.75),
            },
            (0.0, 3.0),
            (false, false),
        ),
        (
            "cap",
            spiric((3.0, 1.0, 0.9), cap),
            (0.0, TAU),
            (false, false),
        ),
        (
            "cap, a fat tube cut near its hole",
            spiric((1.0, 0.9, -0.099), cap),
            (-PI, PI),
            (false, false),
        ),
        (
            "wall, own torus",
            spiric((3.0, 1.0, 0.9), wall(1.0, WallTorus::Own)),
            (0.0, TAU),
            (false, false),
        ),
        (
            "wall, mirror torus against the axis",
            spiric((2.0, 1.5, -0.4), wall(-1.0, WallTorus::Mirror)),
            (-PI, PI),
            (false, false),
        ),
        (
            "cone section",
            focal(0.6, 0.4, -0.3, 0.0, -1.0),
            (-1.0, 5.5),
            (false, false),
        ),
        (
            "near-parabolic cone section",
            focal(-0.95, 0.4, -0.3, 0.0, 1.0),
            (0.0, TAU),
            (false, false),
        ),
        (
            "Villarceau circle",
            focal(-0.2, 0.0, 0.0, -1.0, 1.0),
            (0.0, TAU),
            (false, false),
        ),
    ]
}

/// **Every closed form's rate box holds its image's chords, at `f64` and
/// at `Interval`**, over 64 pieces and 7 of its span, and at 64 pieces
/// it is tight: no box is wider than the image's largest rate, so a
/// channel that keeps a sign away from zero is decided by it.
#[test]
fn a_closed_forms_rate_box_holds_its_chords_at_both_scalars() {
    let f = closed_forms::<f64>();
    let i = closed_forms::<Interval>();
    for ((what, image, span, angles), (_, wide, ..)) in f.iter().zip(&i) {
        for pieces in [7, 64] {
            holds(what, image, at_f64(image), *span, pieces, *angles);
            let tight = holds(what, image, at_interval(wide), *span, pieces, *angles);
            if pieces == 64 {
                for (axis, r) in tight.into_iter().enumerate() {
                    assert!(
                        r <= 1.0,
                        "{what}: at a 64th of the span the box on axis {axis} is {r} times the \
                         image's largest rate"
                    );
                }
            }
        }
    }
}

/// **An arc rim's rate box holds its chords** at one end weight and at
/// unequal ones, and over a span reaching past the arc reads down to
/// zero, where the chart parameter is clamped.
#[test]
fn an_arc_rims_rate_box_holds_its_chords_and_reaches_zero_past_the_arc() {
    let angle = FRAC_PI_2;
    let breaks = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    for ends in [vec![], vec![1.0, 2.0, 0.7]] {
        let image = Pcurve::IsoArc {
            line: crate::ChartLine::row(0.0),
            g0: 0.2,
            gd: -0.8,
            t0: 0.1,
            angle,
            breaks: breaks.clone(),
            ends: ends.clone().into(),
        };
        let what = format!("arc rim, ends {ends:?}");
        holds(
            &what,
            &image,
            at_f64(&image),
            (0.1, 0.1 + angle),
            16,
            (false, false),
        );
        let inside = image.rate_box(0.2, 0.3).unwrap();
        assert!(
            inside.u_max < 0.0,
            "{what}: inside the arc `g` moves, and `gd < 0` reads it decidedly negative: {inside:?}"
        );
        let past = image
            .rate_box(0.1 + angle - 0.05, 0.1 + angle + 0.05)
            .unwrap();
        assert!(
            past.u_max == 0.0 && past.v_min == 0.0 && past.v_max == 0.0,
            "{what}: past the arc the clamped map stands still, so the box reaches 0: {past:?}"
        );
    }
}

/// A one-piece projected image of `carrier` on `chart`, as `speed_rows`
/// builds one.
fn projected<T: Real>(
    chart: ProjectedChart<T>,
    carrier: FramedCarrier<T>,
    lo: f64,
    hi: f64,
) -> Pcurve<T> {
    Pcurve::Projected(Box::new(ProjectedImage {
        chart,
        carrier,
        breaks: KnotVector::clamped(vec![lo, lo, hi, hi], 1).unwrap(),
        azimuth: vec![Quarter(0)],
        tube: vec![Quarter(0)],
        u_off: T::from_f64(0.25),
        v_off: T::from_f64(-0.5),
        v_sign: T::from_f64(-1.0),
        pole: None,
        ends: Default::default(),
    }))
}

/// A projected image of `carrier` on `chart` cut at `breaks` (the
/// pieces' ends, in piece parameters), piece `k` on azimuth branch
/// `azimuth[k]`.
fn projected_on<T: Real>(
    chart: ProjectedChart<T>,
    carrier: FramedCarrier<T>,
    breaks: &[f64],
    azimuth: &[i32],
) -> Pcurve<T> {
    let (first, last) = (breaks[0], breaks[breaks.len() - 1]);
    let knots: Vec<f64> = [first]
        .into_iter()
        .chain(breaks.iter().copied())
        .chain([last])
        .collect();
    Pcurve::Projected(Box::new(ProjectedImage {
        chart,
        carrier,
        breaks: KnotVector::clamped(knots, 1).unwrap(),
        azimuth: azimuth.iter().map(|&q| Quarter(q)).collect(),
        tube: vec![Quarter(0); azimuth.len()],
        u_off: T::from_f64(0.25),
        v_off: T::from_f64(-0.5),
        v_sign: T::from_f64(-1.0),
        pole: None,
        ends: Default::default(),
    }))
}

/// The charts the projected rows sweep, with which channels are angles,
/// the plane first.
#[allow(clippy::type_complexity)]
fn charts<T: Real>() -> Vec<(&'static str, ProjectedChart<T>, (bool, bool))> {
    charts_about(2.0)
}

/// [`charts`], the torus's major radius `major` The one spelling of the
/// eight charts a projected image is read on, each with which of its
/// channels are angles; `speed_rows` and `speed_net_search` read it.
#[allow(clippy::type_complexity)]
pub(super) fn charts_about<T: Real>(
    major: f64,
) -> Vec<(&'static str, ProjectedChart<T>, (bool, bool))> {
    let (sin, cos) = 0.4f64.sin_cos();
    let cone = |nappe| ProjectedChart::Cone {
        sin: T::from_f64(sin),
        cos: T::from_f64(cos),
        radius: T::zero(),
        nappe,
    };
    let spheroid = |a_over_c| ProjectedChart::Spheroid {
        unstretch: T::from_f64(a_over_c),
    };
    vec![
        ("plane", ProjectedChart::Plane, (false, false)),
        ("cylinder", ProjectedChart::Cylinder, (true, false)),
        ("cone", cone(Nappe::Opening), (true, false)),
        ("mirror cone", cone(Nappe::Mirror), (true, false)),
        ("sphere", ProjectedChart::Sphere, (true, false)),
        ("oblate", spheroid(40.0), (true, false)),
        ("prolate", spheroid(0.02), (true, false)),
        (
            "torus",
            ProjectedChart::Torus {
                major: T::from_f64(major),
            },
            (true, true),
        ),
    ]
}

/// A conic clear of every chart's singular set: tilted, off the axis,
/// its height swinging.
fn conic<T: Real>((t0, t1): (f64, f64)) -> FramedCarrier<T> {
    let v = |x: f64, y: f64, z: f64| Vec3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z));
    FramedCarrier::Conic {
        centre: v(3.0, 0.5, 0.4),
        a: v(0.0, 0.3, 0.8),
        b: v(0.5, 0.5, -0.2),
        origin: T::from_f64(t0),
        span: T::from_f64(t1 - t0),
    }
}

/// A line clear of every chart's singular set.
fn line<T: Real>() -> FramedCarrier<T> {
    let v = |x: f64, y: f64, z: f64| Vec3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z));
    FramedCarrier::Line {
        point: v(1.0, -2.0, 0.3),
        dir: v(0.1, 1.0, 0.2),
        origin: T::from_f64(0.0),
        span: T::from_f64(4.0),
    }
}

/// **A hyperbola as a rational quadratic**, the cone cavities' cut: the
/// arc `(cosh s, sinh s)` for `s ∈ [−1, 1]`, set beside the axis and
/// tilted, weights `(1, cosh 1, 1)`.
fn hyperbola() -> Arc<geom::NurbsCurve3<f64>> {
    let h = 1.0f64;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let at = |x: f64, y: f64| Point3::new(1.2 + 0.5 * x, y, 0.6 * y + 0.3 * x);
    let pts = vec![
        at(h.cosh(), -h.sinh()),
        at(1.0 / h.cosh(), 0.0),
        at(h.cosh(), h.sinh()),
    ];
    Arc::new(geom::NurbsCurve3::new(kv, pts, vec![1.0, h.cosh(), 1.0]).unwrap())
}

/// A polynomial cubic net clear of every chart's singular set.
fn cubic() -> Arc<geom::NurbsCurve3<f64>> {
    let pts: Vec<Point3<f64>> = (0..7)
        .map(|i| {
            let t = f64::from(i) / 6.0;
            Point3::new(1.5 + 0.4 * (3.0 * t).cos(), 1.0 + t, 0.3 + 0.5 * t * t)
        })
        .collect();
    Arc::new(geom::NurbsCurve3::interpolate(&pts, 3).unwrap())
}

/// **A flat coordinate of a polynomial net has no rate**, at `f64` and at
/// `Interval`, on a whole span and on a part of one: its one weight's
/// derivative is exactly zero (`net_rate`). A weight a rounding off it would
/// give the coordinate a rate of itself times that rounding over the span.
#[test]
fn a_flat_coordinate_of_a_polynomial_net_has_no_rate() {
    fn flat<T: geom_core::spline::SpanLocate>(at: impl Fn(f64) -> T, zero: impl Fn(T) -> bool) {
        let run = |x: f64, m: usize| (at(x), core::num::NonZeroUsize::new(m).unwrap());
        let runs = vec![
            run(0.0, 4),
            run(0.3, 1),
            run(0.35, 1),
            run(0.8, 1),
            run(1.0, 4),
        ];
        let knots = geom_core::spline::Knots::new(runs, 3).unwrap();
        let w = 0.3;
        let net = |i: usize| [1e6 * w, f64::from(u32::try_from(i * i).unwrap()) * w, w].map(&at);
        for (a, b) in [(0.0, 1.0), (0.05, 0.25), (0.31, 0.34), (0.5, 0.7)] {
            let range = geom_core::spline::ParamRange::new(a, b).unwrap();
            for piece in super::projected::net_pieces(&knots, range).unwrap() {
                let rate = super::rate::net_rate(&piece, net).unwrap();
                let (lo, hi) = rate[0];
                assert!(zero(lo) && zero(hi), "{:?}: {lo:?}, {hi:?}", piece.ends());
            }
        }
    }
    flat(|x| x, |r| r == 0.0);
    flat(
        |x| Interval::from_bounds(x, x),
        |r| (r.lo(), r.hi()) == (0.0, 0.0),
    );
}

/// **A projected image's rate box holds its chords on every chart**, for
/// a conic and a line at both scalars and for a polynomial cubic and a
/// rational quadratic (a hyperbola) at `f64`.
#[test]
fn a_projected_images_rate_box_holds_its_chords_on_every_chart() {
    let span = (0.3, 4.9);
    for ((name, chart, angles), (_, wide_chart, _)) in charts::<f64>().into_iter().zip(charts()) {
        let image = projected(chart, conic(span), 0.0, 1.0);
        let wide = projected(wide_chart, conic::<Interval>(span), 0.0, 1.0);
        let what = format!("{name} conic");
        holds(&what, &image, at_f64(&image), span, 64, angles);
        holds(&what, &image, at_interval(&wide), span, 64, angles);
        let image = projected(chart, line(), 0.0, 1.0);
        let wide = projected(wide_chart, line::<Interval>(), 0.0, 1.0);
        let what = format!("{name} line");
        holds(&what, &image, at_f64(&image), (0.0, 4.0), 16, angles);
        holds(&what, &image, at_interval(&wide), (0.0, 4.0), 16, angles);
        for (net_name, net) in [("cubic", cubic()), ("hyperbola", hyperbola())] {
            let (d0, d1) = net.domain();
            let image = projected(chart, FramedCarrier::Net(net), d0, d1);
            let what = format!("{name} {net_name}");
            holds(&what, &image, at_f64(&image), (d0, d1), 64, angles);
        }
    }
}

/// **A projected net's rate box refuses a span past the net's domain**,
/// on every chart, at both scalars and at either end: past the domain
/// the image is the end span's polynomial extended, which no piece's box
/// reads (each clips the span to its own knots), so an answer there
/// would enclose only the part of the span on the domain. A span on the
/// domain is read, and the whole domain is never refused as past it.
#[test]
fn a_projected_nets_rate_box_refuses_a_span_past_its_domain() {
    for ((name, chart, _), (_, wide_chart, _)) in charts::<f64>().into_iter().zip(charts()) {
        for (net_name, net) in [("cubic", cubic()), ("hyperbola", hyperbola())] {
            let (d0, d1) = net.domain();
            let wide_net = Arc::new(net.included::<geom_core::Interval>());
            let image = projected(chart, FramedCarrier::Net(net), d0, d1);
            let wide = projected(wide_chart, FramedCarrier::Net(wide_net), d0, d1);
            let mid = 0.5 * (d0 + d1);
            for (a, b) in [(d0 - 0.1, mid), (mid, d1 + 0.1), (d0 - 0.1, d1 + 0.1)] {
                let what = format!("{name} {net_name} over ({a}, {b})");
                assert_eq!(
                    at_f64(&image)(a, b).unwrap_err(),
                    NoSpeedBound::OutsideDomain,
                    "{what}: f64"
                );
                assert_eq!(
                    at_interval(&wide)(a, b).unwrap_err(),
                    NoSpeedBound::OutsideDomain,
                    "{what}: Interval"
                );
            }
            // A divisor may not decide over the whole span (the torus
            // hyperbola's tube reads none), but the domain is never the
            // refusal there; a 64th of it at its start is read.
            let piece = d0 + (d1 - d0) / 64.0;
            assert!(
                at_f64(&image)(d0, piece).is_ok() && at_interval(&wide)(d0, piece).is_ok(),
                "{name} {net_name}: a span on the domain is read"
            );
            for whole in [at_f64(&image)(d0, d1), at_interval(&wide)(d0, d1)] {
                assert_ne!(
                    whole.err(),
                    Some(NoSpeedBound::OutsideDomain),
                    "{name} {net_name}: the whole domain is inside it"
                );
            }
        }
    }
}

/// **A 64th of the span decides the hyperbola's azimuth monotone on a
/// cone, with room**: the cavities' section is a rational quadratic
/// whose azimuth on the cone turns one way all along it. Every 64th of
/// its span reads a box of that sign whose width is at most a sixth of
/// its least value (measured: 0.165 at the span's ends, where the
/// carrier is fastest; 0.002 at its vertex), so the quotient's
/// dependency costs the sign nothing at that cut.
#[test]
fn a_64th_of_a_hyperbolas_span_decides_its_azimuth_on_a_cone() {
    let (sin, cos) = 0.4f64.sin_cos();
    let chart = ProjectedChart::Cone {
        sin,
        cos,
        radius: 0.0,
        nappe: Nappe::Opening,
    };
    let net = hyperbola();
    let (d0, d1) = net.domain();
    let image = projected(chart, FramedCarrier::Net(net), d0, d1);
    for k in 0..64 {
        let a = d0 + (d1 - d0) * f64::from(k) / 64.0;
        let b = d0 + (d1 - d0) * f64::from(k + 1) / 64.0;
        let w = image.rate_box(a, b).unwrap();
        assert!(
            w.u_min > 0.0 && w.u_max - w.u_min <= w.u_min / 6.0,
            "piece {k}: the azimuth's rate box [{}, {}] decides its sign with room",
            w.u_min,
            w.u_max
        );
    }
}

/// **A general image's rate box holds its chords**, polynomial and
/// rational, and a stated net read again reads the same box.
#[test]
fn a_general_images_rate_box_holds_its_chords_and_a_stated_one_reads_it_again() {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
    let pts = vec![
        Point2::new(0.0, 0.0),
        Point2::new(0.5, 1.0),
        Point2::new(1.2, -0.4),
        Point2::new(2.0, 0.3),
    ];
    for weights in [vec![1.0; 4], vec![1.0, 3.0, 0.5, 1.0]] {
        let net =
            Arc::new(geom::NurbsCurve2::new(kv.clone(), pts.clone(), weights.clone()).unwrap());
        let image = Pcurve::General(Arc::clone(&net));
        let what = format!("general, weights {weights:?}");
        holds(
            &what,
            &image,
            at_f64(&image),
            (0.0, 1.0),
            32,
            (false, false),
        );
        assert_eq!(
            image.rate_box(-0.1, 0.5).unwrap_err(),
            NoSpeedBound::OutsideDomain,
            "{what}: a span past the domain refuses"
        );
        for (lo, hi) in [(0.0, 1.0), (0.1, 0.45)] {
            let read = |p: &Pcurve<f64>| {
                p.rate_box(lo, hi)
                    .map(|w| [w.u_min, w.u_max, w.v_min, w.v_max])
            };
            assert_eq!(
                // A stated net: a fit is made only by the fitted lane's door.
                read(&Pcurve::General(Arc::clone(&net))),
                read(&image),
                "{what}: a stated net's rate box over ({lo}, {hi}) is its net's"
            );
        }
    }
}

/// **A piece cut a rounding short of a break reads the rate that one cut
/// on it does.** The two stretches it holds are its own and one an ulp long,
/// whose controls differ by rounding alone: a rate read off their difference
/// over an ulp has no bound, and no smaller cell of a reader's narrows it.
/// Such cuts are met where a reader's pieces and a fit's spans halve one
/// length. The image is `C¹` at the break, so the two rates are one to
/// rounding, at either end of the piece and at both scalars.
#[test]
fn a_piece_an_ulp_past_a_break_reads_its_rate_as_one_that_ends_on_it() {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
    let pts = vec![
        Point2::new(0.1, 0.3),
        Point2::new(0.4, 0.7),
        Point2::new(0.7, 0.2),
        Point2::new(1.1, 0.9),
    ];
    let net = geom::NurbsCurve2::<f64>::new(kv, pts, vec![1.0; 4]).unwrap();
    let image = Pcurve::General(Arc::new(net));
    let wide = image.fixture_at(geom_core::lift::Stated(Interval::from_f64));
    let ends =
        |w: ChartWindow<Interval>| [(w.u_min.lo(), w.u_max.hi()), (w.v_min.lo(), w.v_max.hi())];
    let at_f64 = |a: f64, b: f64| {
        let w = image.rate_box(a, b).unwrap();
        [(w.u_min, w.u_max), (w.v_min, w.v_max)]
    };
    let at_interval = |a: f64, b: f64| {
        let [a, b] = [a, b].map(|t| Interval::from_bounds(t, t));
        ends(wide.rate_box(a, b).unwrap())
    };
    for (on, past) in [
        ((0.4, 0.5), (0.4_f64.next_down(), 0.5)),
        ((0.3, 0.4), (0.3, 0.4_f64.next_up())),
    ] {
        for (at, read) in [
            ("f64", &at_f64 as &dyn Fn(f64, f64) -> [(f64, f64); 2]),
            ("Interval", &at_interval),
        ] {
            let (on, past) = (read(on.0, on.1), read(past.0, past.1));
            for (a, b) in on.iter().zip(&past) {
                assert!(
                    (a.0 - b.0).abs() < 1e-12 && (a.1 - b.1).abs() < 1e-12,
                    "{at}: {past:?} against {on:?}"
                );
            }
        }
    }
}

/// **A net image read at a point holds its derivative there**: a
/// general image with a crease (a double knot at degree 2) at `0.4`,
/// read at an interior point, at the crease and at the domain's end, at
/// both scalars, and a projected net on a plane's chart read at a break
/// and at its knot, and over a span ending exactly on the break. At a
/// point away from a crease the box is the one derivative, within a
/// one-sided chord's slope of it; at the crease it holds the slope of a
/// chord on either side, which differ, and is no wider than their
/// spread, and read from one side ([`Pcurve::rate_from`]) it is that
/// side's alone. The span ending on the break reads the piece past it at
/// the break and holds the chords on both sides. Red if a point is read
/// as a stretch of no width (`NetUnbounded`), by one side alone, as a
/// box degraded past the two sides, or from the side not asked.
#[test]
fn a_net_image_read_at_a_point_holds_its_derivative_there() {
    const H: f64 = 1e-7;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
    let pts = vec![
        Point2::new(0.0, 0.0),
        Point2::new(0.5, 1.0),
        Point2::new(1.0, 0.8),
        Point2::new(1.6, 0.1),
        Point2::new(2.0, 0.6),
    ];
    let net = Arc::new(geom::NurbsCurve2::new(kv, pts, vec![1.0, 2.0, 1.0, 0.5, 1.0]).unwrap());
    let image = Pcurve::General(Arc::clone(&net));
    let wide = Pcurve::General(Arc::new(net.included::<geom_core::Interval>()));
    let slope = |a: f64, b: f64| {
        let (p, q) = (net.eval_at(a), net.eval_at(b));
        [(q.x - p.x) / (b - a), (q.y - p.y) / (b - a)]
    };
    let holds = |what: &str, w: [(f64, f64); 2], s: [f64; 2], slack: f64| {
        for (axis, (r, x)) in w.iter().zip(s).enumerate() {
            assert!(
                r.0 - slack <= x && x <= r.1 + slack,
                "{what}: axis {axis}'s slope {x} in {r:?}"
            );
        }
    };
    for (t, crease) in [(0.2, false), (0.4, true), (1.0, false)] {
        let below = slope(t - H, t);
        let above = (t < 1.0).then(|| slope(t, t + H));
        for (scalar, read) in [
            ("f64", at_f64(&image)(t, t)),
            ("Interval", at_interval(&wide)(t, t)),
        ] {
            let what = format!("{scalar} at {t}");
            let w = read.unwrap_or_else(|e| panic!("{what}: a point is read: {e:?}"));
            holds(&what, w, below, 1e-5);
            if let Some(above) = above {
                holds(&what, w, above, 1e-5);
            }
            if !crease {
                for (axis, r) in w.iter().enumerate() {
                    assert!(
                        r.1 - r.0 <= 1e-12,
                        "{what}: axis {axis} is one value: {r:?}"
                    );
                }
            }
        }
        if let (true, Some(above)) = (crease, above) {
            assert!(
                (below[0] - above[0]).abs() > 0.1,
                "the two sides' slopes differ at the crease: {below:?} {above:?}"
            );
            let w = at_f64(&image)(t, t).unwrap_or_else(|e| panic!("the crease is read: {e:?}"));
            for (axis, r) in w.iter().enumerate() {
                let spread = (below[axis] - above[axis]).abs();
                assert!(
                    r.1 - r.0 <= spread + 1e-4,
                    "the crease's axis {axis} box {r:?} is no wider than the sides' spread {spread}"
                );
            }
            for (side, chord) in [
                (geom::ParamSide::Below, below),
                (geom::ParamSide::Above, above),
            ] {
                let w = image
                    .rate_from(t, side)
                    .unwrap_or_else(|e| panic!("the crease from {side:?} is read: {e:?}"));
                let w = [(w.u_min, w.u_max), (w.v_min, w.v_max)];
                holds(&format!("from {side:?} at the crease"), w, chord, 1e-5);
                for (axis, r) in w.iter().enumerate() {
                    assert!(
                        r.1 - r.0 <= 1e-12,
                        "from {side:?}, axis {axis} is that side's one value: {r:?}"
                    );
                }
            }
        }
    }
    let turning = turning_net(&[1.0, 1.0, 20.0, 1.0]);
    let plane = projected_on(
        ProjectedChart::Plane,
        FramedCarrier::Net(Arc::clone(&turning)),
        &[0.0, 0.3, 1.0],
        &[0, 0],
    );
    for t in [0.3, 0.5] {
        let w = at_f64(&plane)(t, t)
            .unwrap_or_else(|e| panic!("a projected net at {t} is read: {e:?}"));
        let chord = |a: f64, b: f64| {
            let p = plane.eval(a);
            let q = plane.eval(b);
            [(q.x - p.x) / (b - a), (q.y - p.y) / (b - a)]
        };
        holds(&format!("projected at {t}"), w, chord(t - H, t), 1e-4);
        holds(&format!("projected at {t}"), w, chord(t, t + H), 1e-4);
        if t == 0.3 {
            let w = at_f64(&plane)(0.1, t)
                .unwrap_or_else(|e| panic!("a span ending on the break is read: {e:?}"));
            holds("a span ending on the break", w, chord(t - H, t), 1e-4);
            holds("a span ending on the break", w, chord(t, t + H), 1e-4);
        }
    }
}

/// An ellipse about every chart's axis, `centre + a·cos t + b·sin t`,
/// `t ∈ [−π/4, 7π/4]`: a whole turn of azimuth, clear of the axis and of
/// a torus's core circle of radius `0.3`.
fn about_the_axis<T: Real>(grow: f64, lift: f64) -> FramedCarrier<T> {
    let v = |x: f64, y: f64, z: f64| Vec3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z));
    let (a, b) = ([1.5, 0.0, 0.3], [0.0, 1.1, -0.2]);
    FramedCarrier::Conic {
        centre: v(0.0, lift, 0.7 + lift),
        a: v(a[0] * grow, a[1] * grow, a[2] * grow),
        b: v(b[0] * grow, b[1] * grow, b[2] * grow),
        origin: T::from_f64(-PI / 4.0),
        span: T::from_f64(TAU),
    }
}

/// A rational quadratic net sweeping the azimuth from about −33° to
/// about 105°, with one weight far from the others.
fn turning_net(weights: &[f64]) -> Arc<geom::NurbsCurve3<f64>> {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let pts = vec![
        Point3::new(1.5, -1.0, 0.2),
        Point3::new(2.0, 0.0, 0.9),
        Point3::new(1.0, 1.5, -0.3),
        Point3::new(-0.5, 1.8, 0.4),
    ];
    Arc::new(geom::NurbsCurve3::new(kv, pts, weights.to_vec()).unwrap())
}

/// **Each piece's rate is read on its own branch**: a whole turn of
/// azimuth cut into four pieces, each named on the quarter branch about
/// its middle (`θ_k = 0, π/2, π, 3π/2`), and a rational net cut into
/// three on branches `0, π/2, π/2`, on every chart, at both scalars and
/// at several cuts. A piece's frame box is turned by `−θ_k`; a rate read
/// in the unturned frame mixes the radial and tangential parts, so on a
/// branch off `0` the azimuth's rate is the radius's, and its chords
/// leave the box. A plane's image is one piece on branch `0`
/// (`projected`'s derivation), so the plane is not swept here.
#[test]
fn a_projected_rate_box_turns_with_each_pieces_branch() {
    let quarters = [0.0, 0.25, 0.5, 0.75, 1.0];
    let span = (-PI / 4.0, 7.0 * PI / 4.0);
    for ((name, chart, angles), (_, wide_chart, _)) in charts_about::<f64>(0.3)
        .into_iter()
        .zip(charts_about(0.3))
        .skip(1)
    {
        let image = projected_on(chart, about_the_axis(1.0, 0.0), &quarters, &[0, 1, 2, 3]);
        let wide = projected_on(
            wide_chart,
            about_the_axis::<Interval>(1.0, 0.0),
            &quarters,
            &[0, 1, 2, 3],
        );
        for pieces in [3, 5, 64] {
            let what = format!("{name}: four branches, {pieces} pieces");
            holds(&what, &image, at_f64(&image), span, pieces, angles);
            holds(&what, &image, at_interval(&wide), span, pieces, angles);
        }
    }
    for weights in [[1.0, 0.05, 1.0, 1.0], [1.0, 1.0, 20.0, 1.0]] {
        let net = turning_net(&weights);
        let wide_net = Arc::new(net.included::<geom_core::Interval>());
        for ((name, chart, angles), (_, wide_chart, _)) in charts_about::<f64>(0.5)
            .into_iter()
            .zip(charts_about(0.5))
            .skip(1)
        {
            let breaks = [0.0, 0.3, 0.6, 1.0];
            let image = projected_on(
                chart,
                FramedCarrier::Net(Arc::clone(&net)),
                &breaks,
                &[0, 1, 1],
            );
            let wide = projected_on(
                wide_chart,
                FramedCarrier::Net(Arc::clone(&wide_net)),
                &breaks,
                &[0, 1, 1],
            );
            for pieces in [1, 7, 128] {
                let what = format!("{name}: net {weights:?}, {pieces} pieces");
                holds(&what, &image, at_f64(&image), (0.0, 1.0), pieces, angles);
                holds(
                    &what,
                    &image,
                    at_interval(&wide),
                    (0.0, 1.0),
                    pieces,
                    angles,
                );
            }
        }
    }
}

/// **A box read at `Interval` holds every member**: the four-branch
/// ellipse with its centre, `a` and `b` each enclosed `1e-4` wide, read
/// once; the `f64` images of the eight corner members (each axis scaled
/// by `1 ± 1e-4`, the centre moved by `±1e-4`) each hold their chords in
/// that one box, on every chart with an azimuth.
#[test]
fn a_projected_rate_box_with_wide_members_holds_each_member() {
    const W: f64 = 1e-4;
    let quarters = [0.0, 0.25, 0.5, 0.75, 1.0];
    let span = (-PI / 4.0, 7.0 * PI / 4.0);
    let wide_carrier = || {
        let FramedCarrier::Conic {
            centre,
            a,
            b,
            origin,
            span,
        } = about_the_axis::<Interval>(1.0, 0.0)
        else {
            unreachable!("a conic")
        };
        let widen = |x: Interval| {
            let m = x.lo();
            Interval::from_bounds(m - W * (1.0 + m.abs()), m + W * (1.0 + m.abs()))
        };
        let v = |p: Vec3<Interval>| Vec3::new(widen(p.x), widen(p.y), widen(p.z));
        FramedCarrier::Conic {
            centre: v(centre),
            a: v(a),
            b: v(b),
            origin,
            span,
        }
    };
    for ((name, chart, angles), (_, wide_chart, _)) in charts_about::<f64>(0.3)
        .into_iter()
        .zip(charts_about(0.3))
        .skip(1)
    {
        let wide = projected_on(wide_chart, wide_carrier(), &quarters, &[0, 1, 2, 3]);
        for grow in [1.0 - W, 1.0 + W] {
            for lift in [-W, W] {
                let member =
                    projected_on(chart, about_the_axis(grow, lift), &quarters, &[0, 1, 2, 3]);
                let what = format!("{name}: member scaled {grow}, moved {lift}");
                holds(&what, &member, at_interval(&wide), span, 16, angles);
            }
        }
    }
}

/// **A square of a range that crosses zero reaches zero**: a line at
/// height `z = ½` running radially across a torus's core radius `R = 2`,
/// `m = ρ − R` from `−0.4` to `0.4`. Its tube angle `atan2(z, m)` turns
/// at `−z/(m² + z²)`, fastest (`−2`) at `m = 0`, where the divisor
/// `m² + z²` is least. Read over one piece, `m²`'s range is `[0, 0.16]`;
/// a square read off the range's ends alone, `[0.16, 0.16]`, puts the
/// divisor at `0.41` and the box's fastest rate at `−1.22`, which the
/// chords through `m = 0` leave.
#[test]
fn a_tube_angles_rate_box_reads_its_divisor_least_where_the_core_is_crossed() {
    let line = |x: f64| FramedCarrier::Line {
        point: Vec3::new(x, 0.0, 0.5),
        dir: Vec3::new(1.0, 0.0, 0.0),
        origin: 0.0,
        span: 0.8,
    };
    let at = Interval::from_f64;
    let torus = ProjectedChart::Torus { major: 2.0 };
    let image = projected(torus, line(1.6), 0.0, 1.0);
    let wide = projected(
        ProjectedChart::Torus {
            major: Interval::from_f64(2.0),
        },
        FramedCarrier::Line {
            point: Vec3::new(at(1.6), at(0.0), at(0.5)),
            dir: Vec3::new(at(1.0), at(0.0), at(0.0)),
            origin: at(0.0),
            span: at(0.8),
        },
        0.0,
        1.0,
    );
    for pieces in [1, 3] {
        let what = format!("the core crossed, {pieces} pieces");
        holds(
            &what,
            &image,
            at_f64(&image),
            (0.0, 0.8),
            pieces,
            (true, true),
        );
        holds(
            &what,
            &image,
            at_interval(&wide),
            (0.0, 0.8),
            pieces,
            (true, true),
        );
    }
}

/// **The typed refusals**: a spiric off the two-oval regime, a focal
/// section at `|β| = 1`, a projected piece through the singular set and
/// one with a pole end, a backward span.
#[test]
fn the_rate_box_refuses_by_name() {
    let off = Pcurve::Spiric {
        major: 1.0,
        minor: 0.5,
        offset: 0.6,
        image: SpiricImage::Wall {
            u0: 0.0,
            v0: 0.0,
            sense: 1.0,
            torus: WallTorus::Own,
        },
    };
    assert_eq!(off.rate_box(0.0, 1.0).unwrap_err(), NoSpeedBound::OffRegime);
    let parabolic = Pcurve::FocalSection(FocalImage {
        u0: 0.0,
        t0: 0.0,
        second: crate::Channel::Free {
            c: 0.0,
            a: 1.0,
            b: 0.0,
            l: 0.0,
        },
        beta: 1.0,
        sense: 1.0,
    });
    assert_eq!(
        parabolic.rate_box(0.0, 1.0).unwrap_err(),
        NoSpeedBound::OffRegime
    );
    let through = projected(
        ProjectedChart::Cylinder,
        FramedCarrier::Line {
            point: Vec3::new(-1.0, 0.0, 0.0),
            dir: Vec3::new(1.0, 0.0, 0.5),
            origin: 0.0,
            span: 2.0,
        },
        0.0,
        1.0,
    );
    assert_eq!(
        through.rate_box(0.0, 2.0).unwrap_err(),
        NoSpeedBound::ThroughSingularSet,
        "a line through the axis has no azimuth rate there"
    );
    assert!(
        through.rate_box(0.0, 0.5).is_ok(),
        "a piece of it clear of the axis reads one"
    );
    let Pcurve::Projected(mut poled) = through else {
        unreachable!()
    };
    poled.pole = Some(PoleEnd {
        at: 0.0,
        leaves: true,
    });
    assert_eq!(
        Pcurve::Projected(poled).rate_box(0.0, 0.5).unwrap_err(),
        NoSpeedBound::ThroughSingularSet
    );
    let harmonic = Pcurve::iso_row(0.5, (0.0, 1.0), (0.0, 1.0));
    assert_eq!(
        harmonic.rate_box(1.0, 0.0).unwrap_err(),
        NoSpeedBound::NotASpan
    );
}

/// **Whether a form runs on past its span**, by variant.
#[test]
fn the_closed_forms_and_no_others_extend_past_their_span() {
    for (what, image, ..) in closed_forms::<f64>() {
        assert!(image.extends_past_span(), "{what} is a closed form");
    }
    let net = cubic();
    let (d0, d1) = net.domain();
    assert!(
        !projected(ProjectedChart::Cylinder, FramedCarrier::Net(net), d0, d1).extends_past_span()
    );
}

/// The second-derivative forms the rows sweep, at any scalar: the
/// harmonic and iso-line forms of [`closed_forms`] (the rim is a harmonic
/// row, its angle channel's), each with its span.
fn second_forms<T: Real>() -> Vec<(String, Pcurve<T>, (f64, f64))> {
    closed_forms::<T>()
        .into_iter()
        .filter(|(_, image, ..)| matches!(image, Pcurve::Harmonic { .. } | Pcurve::IsoLine { .. }))
        .map(|(what, image, span, _)| (what.to_owned(), image, span))
        .collect()
}

/// Two arc rims of two sub-arcs, at one end weight and at unequal ones,
/// each with its span, at any scalar.
fn arc_rims<T: Real>() -> Vec<(String, Pcurve<T>, (f64, f64))> {
    let breaks = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    [vec![], vec![1.0, 2.0, 0.7]]
        .into_iter()
        .map(|ends: Vec<f64>| {
            (
                format!("arc rim, ends {ends:?}"),
                Pcurve::IsoArc {
                    line: crate::ChartLine::row(T::from_f64(0.0)),
                    g0: T::from_f64(0.2),
                    gd: T::from_f64(-0.8),
                    t0: T::from_f64(0.1),
                    angle: T::from_f64(PI),
                    breaks: breaks.clone(),
                    ends: ends.iter().map(|&e| T::from_f64(e)).collect(),
                },
                // Short of the arc's end by a hair: at `Interval` a piece
                // ending on it holds members past it, where the map is
                // clamped.
                (0.1, 0.1 + PI - 1e-9),
            )
        })
        .collect()
}

/// The image's second derivative at `t` by its central second difference.
fn second_difference(image: &Pcurve<f64>, t: f64) -> [f64; 2] {
    const H: f64 = 1e-4;
    let (a, b, c) = (image.eval(t - H), image.eval(t), image.eval(t + H));
    [
        (a.x - 2.0 * b.x + c.x) / (H * H),
        (a.y - 2.0 * b.y + c.y) / (H * H),
    ]
}

/// A harmonic image's second derivative at `t` in closed form,
/// `−pa·cos t − pb·sin t`.
fn harmonic_second(image: &Pcurve<f64>, t: f64) -> Option<[f64; 2]> {
    let Pcurve::Harmonic { u, v } = image else {
        return None;
    };
    let (_, pa, pb, _) = harmonic_form_of(*u, *v);
    let (s, c) = t.sin_cos();
    Some([-pa.x * c - pb.x * s, -pa.y * c - pb.y * s])
}

/// **The second-derivative box holds its image at both scalars, and is
/// tight**: over 64 pieces of each form's span, at `f64` and at
/// `Interval`, the box holds the image's central second difference at
/// seven points of each piece (and a harmonic image's closed form), and
/// a point read holds the second difference there. At 64 pieces no box
/// is wider than `TIGHT` times the piece's width times the steepest third
/// derivative over that piece (closed form, read at 33 points of it); on
/// an axis whose third derivative is zero everywhere (an iso line's, a
/// rim's) the box is exactly `[0, 0]`. A box that degrades past the factor
/// is red, not only one that misses.
#[test]
fn a_second_rate_box_holds_its_image_at_both_scalars_and_is_tight() {
    const PIECES: u32 = 64;
    const TIGHT: f64 = 1.5;
    let f = second_forms::<f64>();
    let i = second_forms::<Interval>();
    for ((what, image, (t0, t1)), (_, wide, _)) in f.iter().zip(&i) {
        let w = (t1 - t0) / f64::from(PIECES);
        let mut worst = [0.0f64; 2];
        for k in 0..PIECES {
            let (a, b) = (t0 + w * f64::from(k), t0 + w * f64::from(k + 1));
            let f_box = image.second_rate_box(a, b).unwrap();
            let i_box = wide
                .second_rate_box(Interval::from_f64(a), Interval::from_f64(b))
                .unwrap();
            let boxes = [
                (
                    "f64",
                    [(f_box.u_min, f_box.u_max), (f_box.v_min, f_box.v_max)],
                ),
                (
                    "Interval",
                    [
                        (i_box.u_min.lo(), i_box.u_max.hi()),
                        (i_box.v_min.lo(), i_box.v_max.hi()),
                    ],
                ),
            ];
            for j in 1..8 {
                let x = a + (b - a) * f64::from(j) / 8.0;
                let d2 = second_difference(image, x);
                let exact = harmonic_second(image, x);
                for (scalar, bx) in &boxes {
                    for axis in 0..2 {
                        let (lo, hi) = bx[axis];
                        let tol = 1e-6 * (1.0 + lo.abs().max(hi.abs()));
                        assert!(
                            d2[axis] >= lo - tol && d2[axis] <= hi + tol,
                            "{what}: piece {k} at {x}, {scalar}, axis {axis}: second difference \
                             {:.17e} outside [{lo:.17e}, {hi:.17e}]",
                            d2[axis]
                        );
                        if let Some(e) = exact {
                            // At `Interval` the closed form lies inside outright; at
                            // `f64` each end is a round-to-nearest bound.
                            let slack = if *scalar == "f64" { 1e-12 } else { 0.0 };
                            assert!(
                                e[axis] >= lo - slack && e[axis] <= hi + slack,
                                "{what}: piece {k} at {x}, {scalar}, axis {axis}: the closed \
                                 form {:.17e} outside [{lo:.17e}, {hi:.17e}]",
                                e[axis]
                            );
                        }
                    }
                }
                let at = wide
                    .second_rate_box(Interval::from_f64(x), Interval::from_f64(x))
                    .unwrap();
                for (axis, (lo, hi)) in [
                    (at.u_min.lo(), at.u_max.hi()),
                    (at.v_min.lo(), at.v_max.hi()),
                ]
                .into_iter()
                .enumerate()
                {
                    let tol = 1e-6 * (1.0 + lo.abs().max(hi.abs()));
                    assert!(
                        d2[axis] >= lo - tol && d2[axis] <= hi + tol,
                        "{what}: the point read at {x}, axis {axis}: {:.17e} outside \
                         [{lo:.17e}, {hi:.17e}]",
                        d2[axis]
                    );
                }
            }
            let steepest = third_steepest(image, (a, b));
            for axis in 0..2 {
                if steepest[axis] == 0.0 {
                    for (scalar, bx) in &boxes {
                        assert_eq!(
                            bx[axis],
                            (0.0, 0.0),
                            "{what}: piece {k}, {scalar}, axis {axis}: a second derivative zero \
                             everywhere reads exactly zero"
                        );
                    }
                    continue;
                }
                let (lo, hi) = boxes[1].1[axis];
                let r = (hi - lo) / (w * steepest[axis]);
                worst[axis] = worst[axis].max(r);
                assert!(
                    r <= TIGHT,
                    "{what}: piece {k} axis {axis}: the box is {r} times the piece's width times \
                     its steepest third derivative, past {TIGHT}"
                );
            }
        }
        eprintln!(
            "{what}: widest box over (piece width × its steepest third derivative): {worst:?}"
        );
    }
}

/// The steepest third derivative of a harmonic image (`pa·sin t − pb·cos t`)
/// or an iso line (zero) on each axis over `[a, b]`, read at 33 points; zero
/// exactly on an axis whose coefficients are.
fn third_steepest(image: &Pcurve<f64>, (a, b): (f64, f64)) -> [f64; 2] {
    let Pcurve::Harmonic { u, v } = image else {
        return [0.0; 2];
    };
    let (_, pa, pb, _) = harmonic_form_of(*u, *v);
    let at = |t: f64| {
        let (s, c) = t.sin_cos();
        [(pa.x * s - pb.x * c).abs(), (pa.y * s - pb.y * c).abs()]
    };
    (0..=32).fold([0.0f64; 2], |m, j| {
        let d = at(a + (b - a) * f64::from(j) / 32.0);
        [m[0].max(d[0]), m[1].max(d[1])]
    })
}

/// **Every other form answers "no bound"**: an arc rim, a spiric, a focal
/// section, a projected, general or fitted image; and a backward span
/// is no span.
#[test]
fn a_second_rate_box_is_read_for_the_closed_forms_alone() {
    for (what, image, (t0, t1), _) in closed_forms::<f64>() {
        let answer = image.second_rate_box(t0, t0 + (t1 - t0) / 8.0);
        match image {
            Pcurve::Harmonic { .. } | Pcurve::IsoLine { .. } => {
                assert!(answer.is_ok(), "{what} has a closed second derivative");
            }
            _ => assert_eq!(answer.unwrap_err(), NoSecondRate::NoClosedForm, "{what}"),
        }
    }
    let net = cubic();
    let (d0, d1) = net.domain();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let flat = Arc::new(
        geom::NurbsCurve2::new(
            kv,
            vec![
                Point2::new(0.0, 0.0),
                Point2::new(0.5, 1.0),
                Point2::new(1.0, 0.0),
            ],
            vec![1.0; 3],
        )
        .unwrap(),
    );
    for (what, image) in [
        (
            "projected",
            projected(ProjectedChart::Plane, FramedCarrier::Net(net), d0, d1),
        ),
        // A fit reads the same arm; it is made only by its lane's door
        // (`fitted_arm_rows`).
        ("general", Pcurve::General(flat)),
    ] {
        assert_eq!(
            image.second_rate_box(0.2, 0.4).unwrap_err(),
            NoSecondRate::NoClosedForm,
            "{what}"
        );
    }
    for (what, image, (t0, _)) in arc_rims::<f64>() {
        assert_eq!(
            image.second_rate_box(t0, t0 + 0.1).unwrap_err(),
            NoSecondRate::NoClosedForm,
            "{what}"
        );
    }
    assert_eq!(
        second_forms::<f64>()[0]
            .1
            .second_rate_box(1.0, 0.5)
            .unwrap_err(),
        NoSecondRate::NotASpan
    );
}

/// **Whether the rate box is isotone**: whether a piece's box holds the
/// box read at a point of the piece (`rate_box(t, t)`), so a reading at a
/// vertex's own parameter is never wider than one over a piece holding
/// it. Read at `Interval` outer bounds over 16 pieces and five points of
/// each (both ends among them) for every closed form and arc rim, a conic
/// and a line projected on every chart, and a general image. A projected
/// net is not, by rounding: its box at a piece's end reaches past the
/// piece's (measured `7e−14` on a polynomial cubic); pinned below `1e−12`
/// of the box's magnitude, so it is red if that grows.
#[test]
fn the_rate_box_at_a_point_lies_in_the_box_of_every_piece_holding_it() {
    let mut forms: Vec<(String, Pcurve<Interval>, (f64, f64))> = closed_forms::<Interval>()
        .into_iter()
        .map(|(w, i, s, _)| (w.to_owned(), i, s))
        .collect();
    forms.extend(arc_rims::<Interval>());
    let span = (0.3, 4.9);
    for (name, chart, _) in charts::<Interval>() {
        forms.push((
            format!("{name} conic"),
            projected(chart, conic(span), 0.0, 1.0),
            span,
        ));
        forms.push((
            format!("{name} line"),
            projected(chart, line(), 0.0, 1.0),
            (0.0, 4.0),
        ));
    }
    let net = cubic();
    let (d0, d1) = net.domain();
    forms.push((
        "projected net".to_owned(),
        projected(
            ProjectedChart::Plane,
            FramedCarrier::Net(Arc::new(net.included::<geom_core::Interval>())),
            d0,
            d1,
        ),
        (d0, d1),
    ));
    forms.push((
        "general".to_owned(),
        Pcurve::General(Arc::new(
            geom::NurbsCurve2::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(0.5, 1.0),
                    Point2::new(1.0, 0.0),
                ],
                vec![1.0; 3],
            )
            .unwrap()
            .included::<geom_core::Interval>(),
        )),
        (0.0, 1.0),
    ));
    let i = Interval::from_f64;
    for (what, image, (t0, t1)) in &forms {
        for k in 0..16 {
            let a = t0 + (t1 - t0) * f64::from(k) / 16.0;
            let b = t0 + (t1 - t0) * f64::from(k + 1) / 16.0;
            let piece = image.rate_box(i(a), i(b)).unwrap();
            for j in 0..5 {
                let x = a + (b - a) * f64::from(j) / 4.0;
                let at = image.rate_box(i(x), i(x)).unwrap();
                for (axis, (p, q)) in [
                    ((piece.u_min, piece.u_max), (at.u_min, at.u_max)),
                    ((piece.v_min, piece.v_max), (at.v_min, at.v_max)),
                ]
                .into_iter()
                .enumerate()
                {
                    let slack = if what == "projected net" {
                        1e-12 * (1.0 + p.0.lo().abs().max(p.1.hi().abs()))
                    } else {
                        0.0
                    };
                    assert!(
                        p.0.lo() - slack <= q.0.lo() && q.1.hi() <= p.1.hi() + slack,
                        "{what}: piece [{a}, {b}] axis {axis} reads [{}, {}], the point {x} \
                         [{}, {}]: not isotone",
                        p.0.lo(),
                        p.1.hi(),
                        q.0.lo(),
                        q.1.hi()
                    );
                }
            }
        }
    }
}

/// **A row that holds its readings answers every range as the row does, bit
/// for bit, and restricts a net once a range** ([`HeldRow`]):
/// a cubic's and a hyperbola's image on every chart, a general net's, and
/// a harmonic row's, over a span of seven pieces (its bounds are no
/// dyadic). Asked twice each: every piece, its middle point, the piece a
/// ulp short at either end, halves of a piece, two pieces run together,
/// and the whole span. Red where a neighbour or a near miss is served
/// another range's reading, and, by the count, where a range is restricted
/// again.
#[test]
#[allow(clippy::type_complexity)] // a fixture list, each entry named as it is pushed
fn a_held_row_reads_as_its_row_does_and_takes_each_range_once() {
    use geom_core::spline::restrictions;
    const PIECES: usize = 7;
    let bits = |w: ChartWindow<Interval>| {
        [w.u_min, w.u_max, w.v_min, w.v_max]
            .map(|x| (x.lo().to_bits(), x.hi().to_bits(), x.is_certified()))
    };
    let mut rows: Vec<(String, Pcurve<Interval>, (f64, f64), bool)> = Vec::new();
    for (name, chart, _) in charts::<Interval>() {
        for (net_name, net) in [("cubic", cubic()), ("hyperbola", hyperbola())] {
            let (d0, d1) = net.domain();
            let net = Arc::new(net.included::<Interval>());
            let row = projected(chart, FramedCarrier::Net(net), d0, d1);
            rows.push((format!("{name} {net_name}"), row, (d0, d1), true));
        }
    }
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
    let pts = [(0.0, 0.0), (0.5, 1.0), (1.2, -0.4), (2.0, 0.3)].map(|(u, v)| Point2::new(u, v));
    let net = geom::NurbsCurve2::new(kv, pts.to_vec(), vec![1.0, 3.0, 0.5, 1.0]).unwrap();
    let general = Pcurve::General(Arc::new(net.included::<Interval>()));
    rows.push(("general".to_owned(), general, (0.0, 1.0), true));
    let harmonic = projected(ProjectedChart::Plane, line::<Interval>(), 0.0, 1.0);
    rows.push((
        "a line on the plane".to_owned(),
        harmonic,
        (0.0, 4.0),
        false,
    ));
    for (what, row, span, net) in rows {
        let held = HeldRow::new(row.clone(), span);
        #[allow(clippy::cast_precision_loss)] // seven pieces
        let cut = |i: usize| match i {
            PIECES => span.1,
            _ => span.0 + (span.1 - span.0) * (i as f64) / (PIECES as f64),
        };
        let pieces: Vec<(f64, f64)> = (0..PIECES).map(|i| (cut(i), cut(i + 1))).collect();
        let mut asked = Vec::new();
        for (i, &(a, b)) in pieces.iter().enumerate() {
            let m = geom::mid_param(a, b);
            asked.extend([(a, b), (m, m), (a, m), (m, b)]);
            asked.extend([(a, b.next_down()), (a.next_up(), b)]);
            if let Some(&(_, next)) = pieces.get(i + 1) {
                asked.push((a, next));
            }
        }
        asked.push(span);
        let point = |t: f64| Interval::from_bounds(t, t);
        for pass in ["first", "second"] {
            for &(a, b) in &asked {
                let (t0, t1) = (point(a), point(b));
                assert_eq!(
                    bits(held.box_over((a, b))),
                    bits(row.chart_box(t0, t1)),
                    "{what}, {pass} read: the box over {a}..{b}"
                );
                assert_eq!(
                    held.rate_over((a, b)).map(bits),
                    row.rate_box(t0, t1).ok().map(bits),
                    "{what}, {pass} read: the rate over {a}..{b}"
                );
            }
        }
        let fresh = HeldRow::new(row, span);
        let read = || {
            for &t in &asked {
                let _ = (fresh.box_over(t), fresh.rate_over(t));
            }
        };
        let (first, ()) = restrictions::taken_by(read);
        let (second, ()) = restrictions::taken_by(read);
        assert_eq!(first > 0, net, "{what}: what restricts a net");
        assert_eq!(second, 0, "{what}: a range read again restricts nothing");
    }
}

/// **A row asked more ranges than it has room for answers each as the row
/// does, and holds the ones asked last** ([`HeldRow`]): one range more than
/// the room, each read against the row's own answer; the last then restricts
/// nothing and the first is taken again. A range from `-0.0` is not the one
/// from `0.0`: each is taken, and the two read alike. Red where a full table
/// drops the answer it could not hold, where it never makes room, and where
/// it grows past its room.
#[test]
fn a_held_row_with_no_room_left_reads_afresh() {
    use super::held_row::ROOM;
    use geom_core::spline::restrictions;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let pts = [(0.0, 0.0), (2.0, 0.3)].map(|(u, v)| Point2::new(u, v));
    let net = geom::NurbsCurve2::new(kv, pts.to_vec(), vec![1.0; 2]).unwrap();
    let row = Pcurve::General(Arc::new(net.included::<Interval>()));
    let bits = |w: ChartWindow<Interval>| {
        [w.u_min, w.u_max, w.v_min, w.v_max].map(|x| (x.lo().to_bits(), x.hi().to_bits()))
    };
    let own = |(a, b): (f64, f64)| {
        bits(row.chart_box(Interval::from_bounds(a, a), Interval::from_bounds(b, b)))
    };
    let held = HeldRow::new(row.clone(), (0.0, 1.0));
    let taken = |t| restrictions::taken_by(|| bits(held.box_over(t)));

    let (positive, negative) = (taken((0.0, 0.5)), taken((-0.0, 0.5)));
    assert!(
        positive.0 > 0 && negative.0 > 0,
        "each zero is its own range"
    );
    assert_eq!(positive.1, negative.1, "and reads alike");

    // The two above are held already: the last of these is one past the room.
    #[allow(clippy::cast_precision_loss)] // a count far below 2^53
    let range = |i: usize| (0.25, 0.5 + i as f64 / (1 << 20) as f64);
    let last = ROOM - 2;
    for i in 0..=last {
        assert_eq!(taken(range(i)).1, own(range(i)), "range {i}");
    }
    let again = taken(range(last));
    assert_eq!(
        (again.0, again.1),
        (0, own(range(last))),
        "the last is held"
    );
    let first = taken(range(0));
    assert!(first.0 > 0, "the first gave up its room");
    assert_eq!(first.1, own(range(0)), "and is read to the same bits");
}

/// **A straight channel's box reads each parameter's own tangent.** The
/// channel `0.3 + 2·t` over `[0.1, 0.9]`: a parameter that moves its
/// constant, its rate or an end moves the box's ends as the linear part
/// moves, whatever another parameter does to its swing.
#[test]
fn a_straight_channels_box_reads_each_slot_as_its_linear_part() {
    use geom_core::{Dual, Dual64x4, TangentSlot};
    let seeded = |x: f64, slot: usize| -> Dual64x4 { Dual::seeded(x, TangentSlot(slot)).unwrap() };
    let still = Dual64x4::still(0.0);
    let (c, l) = (seeded(0.3, 0), seeded(2.0, 1));
    let (t0, t1) = (Dual64x4::still(0.1), seeded(0.9, 2));
    for (a, swung) in [(still, 0.0), (seeded(0.0, 3), 1.0)] {
        let (lo, hi) = coefficient_span([c, a, still, l], t0, t1);
        let base = coefficient_span([0.3, 0.0, 0.0, 2.0], 0.1, 0.9);
        assert_eq!((lo.value, hi.value), base, "the value is the base's");
        // Slot 3 swings the channel by `cos t`: each end's is the image's
        // own there.
        let swings = (3, swung * 0.1_f64.cos(), swung * 0.9_f64.cos());
        for (slot, dlo, dhi) in [(0, 1.0, 1.0), (1, 0.1, 0.9), (2, 0.0, 2.0), swings] {
            let at = |x: Dual64x4| x.slot(TangentSlot(slot)).unwrap();
            assert_eq!((at(lo), at(hi)), (dlo, dhi), "slot {slot}");
        }
    }
}

/// **A harmonic channel's box is never empty, and holds a sub-span's**: at a
/// crest and at a trough, where the end's own value reads a rounding past the
/// amplitude, over a point, over a stretch and over a part of it. Red where an
/// end is held to the amplitude on its own side alone.
#[test]
fn a_harmonic_channels_box_at_a_crest_is_not_empty() {
    let mut rng = test_utils::fuzz::start("a harmonic channel's box at a crest");
    let mut past = [0, 0];
    for _ in 0..test_utils::fuzz::scaled(4000) {
        let (r, at) = (rng.range(0.1, 3.0), rng.range(-3.0, 3.0));
        let (a, b) = (r * at.cos(), r * at.sin());
        for (k, crest) in [at, at + core::f64::consts::PI].into_iter().enumerate() {
            let value = a * crest.cos() + b * crest.sin();
            past[k] += usize::from(value.abs() > a.hypot(b));
            let of = [0.0, a, b, 0.0];
            let ulps = 4.0 * f64::EPSILON * r;
            let (lo, hi) = coefficient_span(of, crest, crest);
            assert!(lo <= hi, "{of:?} at {crest}: {lo} to {hi}");
            // The stretch runs past the crest or ends at it.
            let (from, to) = (crest - rng.range(0.0, 0.5), crest + rng.range(0.0, 0.5));
            for (t0, t1) in [(from, to), (from, crest), (to, crest)] {
                let whole = coefficient_span(of, t0, t1);
                assert!(
                    whole.0 <= lo + ulps && hi <= whole.1 + ulps,
                    "{of:?}: {whole:?} over {t0} to {t1} does not hold {lo} to {hi}"
                );
            }
        }
    }
    assert!(past.iter().all(|&n| n > 0), "past the amplitude: {past:?}");
}

/// **A spline carrier's own interval is its held knots' domain**, so at a
/// dual its ends move as the end knots do. Red where the ends are read off
/// the bare `f64` vector.
#[test]
fn a_spline_carriers_own_interval_moves_with_its_end_knots() {
    use geom_core::Dual64;
    let knots = geom_core::spline::Knots::from(
        KnotVector::clamped(vec![1.0, 1.0, 2.5, 4.0, 4.0], 1).unwrap(),
    )
    .fixture_at(|k| Dual64::new(k, 3.0 * k));
    let point = |x: f64| Point3::new(x, 0.0, 0.0).map(Dual64::constant);
    let net = geom::NurbsCurve3::new(
        knots,
        vec![point(0.0), point(1.0), point(3.0)],
        vec![Dual64::constant(1.0); 3],
    )
    .unwrap();
    let (lo, hi) = own_interval(&geom::Curve3::Nurbs(Arc::new(net)));
    assert_eq!((lo.value, hi.value), (1.0, 4.0));
    assert_eq!((lo.deriv, hi.deriv), (3.0, 12.0));
}

/// **A parameter that swings a straight channel reads a slope the box
/// has.** The channel `0.3 + a·cos t + b·sin t + l·t` at `a = b = 0`
/// turns a corner as a parameter moves `a` and `b`: each end's tangent
/// lies between the box's two one-sided slopes there, whatever the rate
/// and whether or not the span holds a crest. Red where an end passes a
/// chain of ties, each keeping one operand: it can keep a slope neither
/// side has.
#[test]
fn a_swung_straight_channels_box_reads_a_slope_between_its_sides() {
    use geom_core::Dual64;
    let still = Dual64::constant;
    let h = 1e-6;
    let mut corners = 0;
    for l in [2.0, -2.0, 0.0, 0.05] {
        for (t0, t1) in [(0.1, 0.9), (-0.7, 0.4), (0.2, 6.4), (1.0, 2.5)] {
            for (da, db) in [(1.0, 0.0), (0.0, 1.0), (0.6, -0.8), (-1.0, 0.3)] {
                let at = |s: f64| coefficient_span([0.3, s * da, s * db, l], t0, t1);
                let (behind, here, ahead) = (at(-h), at(0.0), at(h));
                let (lo, hi) = coefficient_span(
                    [
                        still(0.3),
                        Dual64::new(0.0, da),
                        Dual64::new(0.0, db),
                        still(l),
                    ],
                    still(t0),
                    still(t1),
                );
                for (what, got, [b, x, a]) in [
                    ("lo", lo, [behind.0, here.0, ahead.0]),
                    ("hi", hi, [behind.1, here.1, ahead.1]),
                ] {
                    assert_eq!(got.value, x, "{what}: the value is the base's");
                    let (p, q) = ((x - b) / h, (a - x) / h);
                    corners += usize::from((p - q).abs() > 1e-3);
                    assert!(
                        p.min(q) - 1e-6 <= got.deriv && got.deriv <= p.max(q) + 1e-6,
                        "{what}, l = {l}, [{t0}, {t1}], ({da}, {db}): tangent {}, one-sided \
                         slopes {p} and {q}",
                        got.deriv
                    );
                }
            }
        }
    }
    assert!(corners > 32, "{corners} ends turn a corner");
}
