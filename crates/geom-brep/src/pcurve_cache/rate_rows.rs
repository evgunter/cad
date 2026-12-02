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
use std::sync::Arc;

use geom::Quarter;
use geom_core::interval::Interval;
use geom_core::spline::KnotVector;
use geom_core::{Bounds, Point2, Point3, Vec2, Vec3};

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
            v0: x(1.0),
            va: x(va),
            vb: x(vb),
            vl: x(vl),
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
    }))
}

/// The charts the projected rows sweep, with which channels are angles.
#[allow(clippy::type_complexity)]
fn charts<T: Real>() -> Vec<(&'static str, ProjectedChart<T>, (bool, bool))> {
    let (sin, cos) = 0.4f64.sin_cos();
    let cone = |nappe| ProjectedChart::Cone {
        sin: T::from_f64(sin),
        cos: T::from_f64(cos),
        nappe,
    };
    vec![
        ("plane", ProjectedChart::Plane, (false, false)),
        ("cylinder", ProjectedChart::Cylinder, (true, false)),
        ("cone", cone(Nappe::Opening), (true, false)),
        ("mirror cone", cone(Nappe::Mirror), (true, false)),
        ("sphere", ProjectedChart::Sphere, (true, false)),
        (
            "torus",
            ProjectedChart::Torus {
                major: T::from_f64(2.0),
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
/// rational, and a fitted image refuses.
#[test]
fn a_general_images_rate_box_holds_its_chords_and_a_fitted_one_refuses() {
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
        assert_eq!(
            Pcurve::Fitted(net).rate_box(0.0, 1.0).unwrap_err(),
            NoSpeedBound::Fitted,
            "no derivative bound is wired for a fitted image"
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
        v0: 0.0,
        va: 1.0,
        vb: 0.0,
        vl: 0.0,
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
