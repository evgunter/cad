//! REVIEW PROBE (embedchart/chart-image-review-B): hard cases for
//! `Pcurve::rate_box`. Not for merging.

use core::f64::consts::{PI, TAU};
use std::sync::Arc;

use geom::Quarter;
use geom_core::interval::Interval;
use geom_core::spline::KnotVector;
use geom_core::{Bounds, Point2, Point3, Vec2, Vec3};

use super::projected::{FramedCarrier, ProjectedChart, ProjectedImage};
use super::*;
use crate::offset::Nappe;

fn wrap(d: f64, angle: bool) -> f64 {
    if angle { (d + PI).rem_euclid(TAU) - PI } else { d }
}

/// Every chord of `chords` steps in each of `pieces` pieces lands in
/// that piece's box (outer bounds), at relative tol `tol`. Answers the
/// number of refused pieces.
#[allow(clippy::too_many_arguments)]
fn sweep(
    what: &str,
    images: &[&Pcurve<f64>],
    rate: &dyn Fn(f64, f64) -> Result<[(f64, f64); 2], NoSpeedBound>,
    (t0, t1): (f64, f64),
    pieces: u32,
    chords: u32,
    angles: (bool, bool),
    tol: f64,
) -> (u32, f64) {
    let mut refused = 0;
    let mut worst = 0.0f64;
    for k in 0..pieces {
        let a = t0 + (t1 - t0) * f64::from(k) / f64::from(pieces);
        let b = t0 + (t1 - t0) * f64::from(k + 1) / f64::from(pieces);
        let Ok(boxes) = rate(a, b) else {
            refused += 1;
            continue;
        };
        for image in images {
            for j in 0..chords {
                let x = a + (b - a) * f64::from(j) / f64::from(chords);
                let y = a + (b - a) * f64::from(j + 1) / f64::from(chords);
                let (p, q) = (image.eval(x), image.eval(y));
                for (i, (d, ang)) in [(q.x - p.x, angles.0), (q.y - p.y, angles.1)]
                    .into_iter()
                    .enumerate()
                {
                    let s = wrap(d, ang) / (y - x);
                    let (lo, hi) = boxes[i];
                    let scale = 1.0 + lo.abs().max(hi.abs());
                    let miss = (lo - s).max(s - hi) / scale;
                    worst = worst.max(miss);
                    assert!(
                        miss <= tol,
                        "{what}: piece {k} [{a}, {b}] axis {i}: chord [{x}, {y}] moves at \
                         {s:.17e}, outside [{lo:.17e}, {hi:.17e}] (rel miss {miss:e})"
                    );
                }
            }
        }
    }
    (refused, worst)
}

fn f64_rate(image: &Pcurve<f64>) -> impl Fn(f64, f64) -> Result<[(f64, f64); 2], NoSpeedBound> + '_ {
    |a, b| image.rate_box(a, b).map(|w| [(w.u_min, w.u_max), (w.v_min, w.v_max)])
}

fn iv_rate(image: &Pcurve<Interval>) -> impl Fn(f64, f64) -> Result<[(f64, f64); 2], NoSpeedBound> + '_ {
    |a, b| {
        image
            .rate_box(Interval::from_f64(a), Interval::from_f64(b))
            .map(|w| [(w.u_min.lo(), w.u_max.hi()), (w.v_min.lo(), w.v_max.hi())])
    }
}

fn spiric<T: Real>(r: f64, m: f64, d: f64, image: SpiricImage<T>) -> Pcurve<T> {
    Pcurve::Spiric {
        major: T::from_f64(r),
        minor: T::from_f64(m),
        offset: T::from_f64(d),
        image,
    }
}

fn cap<T: Real>() -> SpiricImage<T> {
    let x = T::from_f64;
    SpiricImage::Cap {
        p0: Point2::new(x(0.3), x(-0.2)),
        pm: Vec2::new(x(0.8), x(0.6)),
        pa: Vec2::new(x(-0.6), x(0.8)),
    }
}

fn wall<T: Real>(sense: f64, torus: WallTorus) -> SpiricImage<T> {
    SpiricImage::Wall {
        u0: T::from_f64(0.4),
        v0: T::from_f64(-1.0),
        sense: T::from_f64(sense),
        torus,
    }
}

/// **Spiric at its regime edge**: `R − r − |d|` down to 1e-6, where
/// `f` dips to ~1e-3 at `t = π` and `f′` is steep.
#[test]
fn probe_spiric_near_regime_edge() {
    for gap in [1e-2, 1e-4, 1e-6] {
        let (r, m) = (1.0, 0.5);
        for d in [r - m - gap, -(r - m - gap)] {
            for (name, fi, ii) in [
                ("cap", spiric::<f64>(r, m, d, cap()), spiric::<Interval>(r, m, d, cap())),
                (
                    "wall own",
                    spiric::<f64>(r, m, d, wall(1.0, WallTorus::Own)),
                    spiric::<Interval>(r, m, d, wall(1.0, WallTorus::Own)),
                ),
                (
                    "wall mirror -",
                    spiric::<f64>(r, m, d, wall(-1.0, WallTorus::Mirror)),
                    spiric::<Interval>(r, m, d, wall(-1.0, WallTorus::Mirror)),
                ),
            ] {
                let what = format!("{name} gap {gap} d {d}");
                // pieces straddling π and ending at π.
                for (span, pieces) in [((PI - 0.3, PI + 0.3), 7), ((PI - 0.3, PI), 64), ((0.0, TAU), 256)] {
                    let (rf, wf) = sweep(&what, &[&fi], &f64_rate(&fi), span, pieces, 64, (false, false), 1e-9);
                    let (ri, wi) = sweep(&what, &[&fi], &iv_rate(&ii), span, pieces, 64, (false, false), 1e-9);
                    eprintln!("{what} {span:?}/{pieces}: refused f64 {rf} iv {ri}, worst {wf:e} {wi:e}");
                }
            }
        }
    }
}

/// **Spiric with wide members**: each number an interval of half-width
/// 1e-4; the f64 images at the corners of the box of members must fall
/// in the interval box.
#[test]
fn probe_spiric_wide_members() {
    let w = 1e-4;
    let wide = |x: f64| Interval::from_bounds(x - w, x + w);
    let (r, m, d) = (1.0, 0.5, 0.45);
    let ii = Pcurve::Spiric {
        major: wide(r),
        minor: wide(m),
        offset: wide(d),
        image: SpiricImage::Wall {
            u0: wide(0.4),
            v0: wide(-1.0),
            sense: Interval::from_f64(1.0),
            torus: WallTorus::Own,
        },
    };
    let ci = Pcurve::Spiric {
        major: wide(r),
        minor: wide(m),
        offset: wide(d),
        image: SpiricImage::Cap {
            p0: Point2::new(wide(0.3), wide(-0.2)),
            pm: Vec2::new(wide(0.8), wide(0.6)),
            pa: Vec2::new(wide(-0.6), wide(0.8)),
        },
    };
    let mut members = Vec::new();
    let mut caps = Vec::new();
    for sr in [-1.0, 1.0] {
        for sm in [-1.0, 1.0] {
            for sd in [-1.0, 1.0] {
                members.push(spiric::<f64>(r + sr * w, m + sm * w, d + sd * w, wall(1.0, WallTorus::Own)));
                caps.push(Pcurve::Spiric {
                    major: r + sr * w,
                    minor: m + sm * w,
                    offset: d + sd * w,
                    image: SpiricImage::Cap {
                        p0: Point2::new(0.3, -0.2),
                        pm: Vec2::new(0.8 + sd * w, 0.6 - sm * w),
                        pa: Vec2::new(-0.6 + sr * w, 0.8 - sd * w),
                    },
                });
            }
        }
    }
    let refs: Vec<&Pcurve<f64>> = members.iter().collect();
    let crefs: Vec<&Pcurve<f64>> = caps.iter().collect();
    let (ri, wi) = sweep("wide wall", &refs, &iv_rate(&ii), (0.0, TAU), 128, 32, (false, false), 1e-9);
    let (rc, wc) = sweep("wide cap", &crefs, &iv_rate(&ci), (0.0, TAU), 128, 32, (false, false), 1e-9);
    eprintln!("wide: refused {ri} {rc}, worst {wi:e} {wc:e}");
}

/// **Focal near `e → 1`**: β = ±0.999, ±0.99999.
#[test]
fn probe_focal_near_parabolic() {
    for beta in [0.999, -0.999, 0.99999, -0.99999, 0.999_999_9] {
        for sense in [1.0, -1.0] {
            let mk = |b: f64| FocalImage {
                u0: 0.3,
                t0: 0.2,
                v0: 1.0,
                va: 0.4,
                vb: -0.3,
                vl: 0.1,
                beta: b,
                sense,
            };
            let fi = Pcurve::FocalSection(mk(beta));
            let i = mk(beta);
            let x = Interval::from_f64;
            let ii = Pcurve::FocalSection(FocalImage {
                u0: x(i.u0),
                t0: x(i.t0),
                v0: x(i.v0),
                va: x(i.va),
                vb: x(i.vb),
                vl: x(i.vl),
                beta: x(i.beta),
                sense: x(i.sense),
            });
            let what = format!("focal beta {beta} sense {sense}");
            // the steep part is at E = 0 for β>0 (t = 0.2).
            for (span, pieces) in [((0.2 - 0.01, 0.2 + 0.01), 64), ((0.0, TAU), 1024), ((0.2, 0.2 + 1e-3), 8)] {
                let (rf, wf) = sweep(&what, &[&fi], &f64_rate(&fi), span, pieces, 64, (false, false), 1e-9);
                let (ri, wi) = sweep(&what, &[&fi], &iv_rate(&ii), span, pieces, 64, (false, false), 1e-9);
                eprintln!("{what} {span:?}: refused {rf} {ri} worst {wf:e} {wi:e}");
            }
        }
    }
}

/// **A rational net with a weight near zero**, and one with wildly
/// unequal weights, at f64 and Interval.
#[test]
fn probe_general_small_weight() {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
    let pts = vec![
        Point2::new(0.0, 0.0),
        Point2::new(0.5, 1.0),
        Point2::new(1.2, -0.4),
        Point2::new(2.0, 0.3),
    ];
    for weights in [vec![1.0, 0.01, 1.0, 1.0], vec![1.0, 1e-3, 100.0, 1.0], vec![0.02, 1.0, 1.0, 0.02]] {
        let net = Arc::new(geom::NurbsCurve2::new(kv.clone(), pts.clone(), weights.clone()).unwrap());
        let fi = Pcurve::General(Arc::clone(&net));
        let ii = Pcurve::General(Arc::new(net.map_scalar(Interval::from_f64)));
        let what = format!("general {weights:?}");
        for pieces in [1, 3, 64, 512] {
            let (rf, wf) = sweep(&what, &[&fi], &f64_rate(&fi), (0.0, 1.0), pieces, 64, (false, false), 1e-9);
            let (ri, wi) = sweep(&what, &[&fi], &iv_rate(&ii), (0.0, 1.0), pieces, 64, (false, false), 1e-9);
            eprintln!("{what} /{pieces}: refused {rf} {ri} worst {wf:e} {wi:e}");
        }
    }
}

fn projected<T: Real>(
    chart: ProjectedChart<T>,
    carrier: FramedCarrier<T>,
    breaks: Vec<f64>,
    azimuth: Vec<Quarter>,
    v_sign: f64,
) -> Pcurve<T> {
    let n = azimuth.len();
    let mut kv = vec![breaks[0]];
    kv.extend(breaks.iter().copied());
    kv.push(*breaks.last().unwrap());
    Pcurve::Projected(Box::new(ProjectedImage {
        chart,
        carrier,
        breaks: KnotVector::clamped(kv, 1).unwrap(),
        azimuth,
        tube: vec![Quarter(0); n],
        u_off: T::from_f64(0.25),
        v_off: T::from_f64(-0.5),
        v_sign: T::from_f64(v_sign),
        pole: None,
    }))
}

fn conic<T: Real>(c: [f64; 3], a: [f64; 3], b: [f64; 3], (t0, t1): (f64, f64)) -> FramedCarrier<T> {
    let v = |x: [f64; 3]| Vec3::new(T::from_f64(x[0]), T::from_f64(x[1]), T::from_f64(x[2]));
    FramedCarrier::Conic {
        centre: v(c),
        a: v(a),
        b: v(b),
        origin: T::from_f64(t0),
        span: T::from_f64(t1 - t0),
    }
}

/// **Projected near the cone apex and the sphere pole**: a small
/// circle passing within `eps` of the axis; and a full turn about the
/// axis cut into four pieces on four quarter branches.
#[test]
fn probe_projected_near_singular_and_multipiece() {
    let (sin, cos) = 0.4f64.sin_cos();
    let charts = |s: f64, c: f64| -> Vec<(&'static str, ProjectedChart<f64>, ProjectedChart<Interval>, (bool, bool))> {
        vec![
            ("cylinder", ProjectedChart::Cylinder, ProjectedChart::Cylinder, (true, false)),
            (
                "cone",
                ProjectedChart::Cone { sin: s, cos: c, nappe: Nappe::Opening },
                ProjectedChart::Cone {
                    sin: Interval::from_f64(s),
                    cos: Interval::from_f64(c),
                    nappe: Nappe::Opening,
                },
                (true, false),
            ),
            (
                "mirror cone",
                ProjectedChart::Cone { sin: s, cos: c, nappe: Nappe::Mirror },
                ProjectedChart::Cone {
                    sin: Interval::from_f64(s),
                    cos: Interval::from_f64(c),
                    nappe: Nappe::Mirror,
                },
                (true, false),
            ),
            ("sphere", ProjectedChart::Sphere, ProjectedChart::Sphere, (true, false)),
            (
                "torus",
                ProjectedChart::Torus { major: 0.3 },
                ProjectedChart::Torus { major: Interval::from_f64(0.3) },
                (true, true),
            ),
        ]
    };
    for eps in [1e-2, 1e-4] {
        // A circle of radius 0.2 centred 0.2 + eps off the axis, near the
        // apex/pole (z small for the cone, z = 1 for the sphere top).
        for z in [0.05, 1.0] {
            let c = [0.2 + eps, 0.0, z];
            let a = [0.2, 0.0, 0.0];
            let b = [0.0, 0.2, 0.01];
            for (name, cf, ci, angles) in charts(sin, cos) {
                for v_sign in [1.0, -1.0] {
                    // the near pass is at t = π; one piece on the branch
                    // about π (Quarter(2)).
                    let span = (PI - 1.0, PI + 1.0);
                    let fi = projected(cf, conic(c, a, b, span), vec![0.0, 1.0], vec![Quarter(2)], v_sign);
                    let ii = projected(ci, conic(c, a, b, span), vec![0.0, 1.0], vec![Quarter(2)], v_sign);
                    let what = format!("{name} eps {eps} z {z} v_sign {v_sign}");
                    let (rf, wf) = sweep(&what, &[&fi], &f64_rate(&fi), span, 256, 32, angles, 1e-9);
                    let (ri, wi) = sweep(&what, &[&fi], &iv_rate(&ii), span, 256, 32, angles, 1e-9);
                    let whole = fi.rate_box(span.0, span.1).map(|_| ()).map_err(|e| format!("{e:?}"));
                    eprintln!("{what}: refused {rf} {ri} of 256, worst {wf:e} {wi:e}, whole {whole:?}");
                }
            }
        }
    }
    // Multi-piece: an ellipse about the axis, a whole turn, four pieces on
    // branches θ = 0, π/2, π, 3π/2 (shifted by a quarter so each piece is
    // centred on its branch).
    for (name, cf, ci, angles) in charts(sin, cos) {
        let span = (-PI / 4.0, 7.0 * PI / 4.0);
        let c = [0.0, 0.0, 0.7];
        let a = [1.5, 0.0, 0.3];
        let b = [0.0, 1.1, -0.2];
        let br = vec![0.0, 0.25, 0.5, 0.75, 1.0];
        let az = vec![Quarter(0), Quarter(1), Quarter(2), Quarter(3)];
        let fi = projected(cf, conic(c, a, b, span), br.clone(), az.clone(), -1.0);
        let ii = projected(ci, conic(c, a, b, span), br, az, -1.0);
        let what = format!("{name} four pieces");
        for pieces in [3, 5, 64] {
            let (rf, wf) = sweep(&what, &[&fi], &f64_rate(&fi), span, pieces, 64, angles, 1e-9);
            let (ri, wi) = sweep(&what, &[&fi], &iv_rate(&ii), span, pieces, 64, angles, 1e-9);
            eprintln!("{what}/{pieces}: refused {rf} {ri} worst {wf:e} {wi:e}");
        }
    }
}

/// **A projected net (rational) with a small weight**, multi-piece, on
/// each chart, at f64 and Interval.
#[test]
fn probe_projected_rational_net() {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let pts = vec![
        Point3::new(1.5, -1.0, 0.2),
        Point3::new(2.0, 0.0, 0.9),
        Point3::new(1.0, 1.5, -0.3),
        Point3::new(-0.5, 1.8, 0.4),
    ];
    for weights in [vec![1.0, 0.05, 1.0, 1.0], vec![1.0, 1.0, 20.0, 1.0]] {
        let net = Arc::new(geom::NurbsCurve3::new(kv.clone(), pts.clone(), weights.clone()).unwrap());
        let inet = Arc::new(net.map_scalar(Interval::from_f64));
        let (sin, cos) = 0.4f64.sin_cos();
        let charts: Vec<(&str, ProjectedChart<f64>, ProjectedChart<Interval>, (bool, bool))> = vec![
            ("plane", ProjectedChart::Plane, ProjectedChart::Plane, (false, false)),
            ("cylinder", ProjectedChart::Cylinder, ProjectedChart::Cylinder, (true, false)),
            (
                "cone",
                ProjectedChart::Cone { sin, cos, nappe: Nappe::Opening },
                ProjectedChart::Cone {
                    sin: Interval::from_f64(sin),
                    cos: Interval::from_f64(cos),
                    nappe: Nappe::Opening,
                },
                (true, false),
            ),
            ("sphere", ProjectedChart::Sphere, ProjectedChart::Sphere, (true, false)),
            (
                "torus",
                ProjectedChart::Torus { major: 0.5 },
                ProjectedChart::Torus { major: Interval::from_f64(0.5) },
                (true, true),
            ),
        ];
        for (name, cf, ci, angles) in charts {
            let br = vec![0.0, 0.3, 0.6, 1.0];
            let az = vec![Quarter(0), Quarter(1), Quarter(1)];
            let fi = projected(cf, FramedCarrier::Net(Arc::clone(&net)), br.clone(), az.clone(), -1.0);
            let ii = projected(ci, FramedCarrier::Net(Arc::clone(&inet)), br, az, -1.0);
            let what = format!("{name} net {weights:?}");
            for pieces in [1, 7, 128] {
                let (rf, wf) = sweep(&what, &[&fi], &f64_rate(&fi), (0.0, 1.0), pieces, 64, angles, 1e-9);
                let (ri, wi) = sweep(&what, &[&fi], &iv_rate(&ii), (0.0, 1.0), pieces, 64, angles, 1e-9);
                eprintln!("{what}/{pieces}: refused {rf} {ri} worst {wf:e} {wi:e}");
            }
        }
    }
}

/// **The arc rim at both scalars, spans straddling the arc's ends.**
#[test]
fn probe_arc_rim_straddles() {
    let angle = 2.0;
    let breaks = KnotVector::clamped(vec![0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0], 1).unwrap();
    for ends in [vec![], vec![1.0, 3.0, 0.5, 1.0]] {
        let fi = Pcurve::IsoArc {
            line: crate::ChartLine::row(0.0),
            g0: 0.2,
            gd: 1.3,
            t0: 0.1,
            angle,
            breaks: breaks.clone(),
            ends: ends.clone().into(),
        };
        let what = format!("arc rim {ends:?}");
        for (span, pieces) in [((0.0, 2.2), 64), ((0.05, 0.15), 3), ((2.05, 2.15), 3), ((0.1, 2.1), 1)] {
            let (rf, wf) = sweep(&what, &[&fi], &f64_rate(&fi), span, pieces, 64, (false, false), 1e-9);
            eprintln!("{what} {span:?}/{pieces}: refused {rf} worst {wf:e}");
        }
    }
}
