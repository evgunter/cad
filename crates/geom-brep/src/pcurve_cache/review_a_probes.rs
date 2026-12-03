//! Review A probes (EMBEDCHART chart-image): dense chord sampling of
//! `Pcurve::rate_box` on cases `rate_rows` does not reach.

use core::f64::consts::{PI, TAU};
use std::sync::Arc;

use geom::Quarter;
use geom_core::interval::Interval;
use geom_core::spline::KnotVector;
use geom_core::{Bounds, Point2, Point3, Vec3};

use super::projected::{FramedCarrier, ProjectedChart, ProjectedImage};
use super::*;
use crate::offset::Nappe;

fn slope(d: f64, h: f64, angle: bool) -> f64 {
    let d = if angle { (d + PI).rem_euclid(TAU) - PI } else { d };
    d / h
}

/// Every chord of a fine schedule in each piece lies in the piece's box.
/// Returns the number of violations (and prints the first few).
fn violations(
    what: &str,
    image: &Pcurve<f64>,
    rate: &dyn Fn(f64, f64) -> Result<[(f64, f64); 2], NoSpeedBound>,
    (t0, t1): (f64, f64),
    pieces: u32,
    angles: (bool, bool),
    chords: u32,
) -> usize {
    let mut bad = 0;
    for k in 0..pieces {
        let a = t0 + (t1 - t0) * f64::from(k) / f64::from(pieces);
        let b = t0 + (t1 - t0) * f64::from(k + 1) / f64::from(pieces);
        let Ok(boxes) = rate(a, b) else { continue };
        for j in 0..chords {
            let x = a + (b - a) * f64::from(j) / f64::from(chords);
            let y = a + (b - a) * f64::from(j + 1) / f64::from(chords);
            let (p, q) = (image.eval(x), image.eval(y));
            for (i, (d, angle)) in [(q.x - p.x, angles.0), (q.y - p.y, angles.1)]
                .into_iter()
                .enumerate()
            {
                let s = slope(d, y - x, angle);
                let (lo, hi) = boxes[i];
                let tol = 1e-6 * (1.0 + lo.abs().max(hi.abs()));
                if !(s >= lo - tol && s <= hi + tol) {
                    if bad < 4 {
                        eprintln!(
                            "{what}: piece {k} [{a}, {b}] axis {i}: chord [{x},{y}] slope {s:.6e} \
                             outside [{lo:.6e}, {hi:.6e}]"
                        );
                    }
                    bad += 1;
                }
            }
        }
    }
    bad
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

fn to_iv(p: &Pcurve<f64>) -> Pcurve<Interval> {
    match p {
        Pcurve::Projected(img) => Pcurve::Projected(Box::new(img.map_scalar(&Interval::from_f64))),
        Pcurve::General(n) => Pcurve::General(Arc::new(n.map_scalar(Interval::from_f64))),
        _ => panic!("to_iv"),
    }
}

fn charts() -> Vec<(&'static str, ProjectedChart<f64>, (bool, bool))> {
    let (sin, cos) = 0.4f64.sin_cos();
    vec![
        ("plane", ProjectedChart::Plane, (false, false)),
        ("cylinder", ProjectedChart::Cylinder, (true, false)),
        ("cone", ProjectedChart::Cone { sin, cos, nappe: Nappe::Opening }, (true, false)),
        ("mirror cone", ProjectedChart::Cone { sin, cos, nappe: Nappe::Mirror }, (true, false)),
        ("sphere", ProjectedChart::Sphere, (true, false)),
        ("torus", ProjectedChart::Torus { major: 2.0 }, (true, true)),
    ]
}

fn multi(
    chart: ProjectedChart<f64>,
    carrier: FramedCarrier<f64>,
    breaks: Vec<f64>,
    az: Vec<i32>,
    tube: Vec<i32>,
    v_sign: f64,
) -> Pcurve<f64> {
    let mut kv = vec![breaks[0]];
    kv.extend(breaks.iter().copied());
    kv.push(*breaks.last().unwrap());
    Pcurve::Projected(Box::new(ProjectedImage {
        chart,
        carrier,
        breaks: KnotVector::clamped(kv, 1).unwrap(),
        azimuth: az.into_iter().map(Quarter).collect(),
        tube: tube.into_iter().map(Quarter).collect(),
        u_off: 1.25,
        v_off: -0.5,
        v_sign,
        pole: None,
    }))
}

fn conic(centre: [f64; 3], a: [f64; 3], b: [f64; 3], (t0, t1): (f64, f64)) -> FramedCarrier<f64> {
    let v = |p: [f64; 3]| Vec3::new(p[0], p[1], p[2]);
    FramedCarrier::Conic { centre: v(centre), a: v(a), b: v(b), origin: t0, span: t1 - t0 }
}

fn hyperbola(w1: f64) -> Arc<geom::NurbsCurve3<f64>> {
    let h = 1.0f64;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let at = |x: f64, y: f64| Point3::new(1.2 + 0.5 * x, y, 0.6 * y + 0.3 * x);
    let pts = vec![at(h.cosh(), -h.sinh()), at(1.0 / h.cosh(), 0.0), at(h.cosh(), h.sinh())];
    Arc::new(geom::NurbsCurve3::new(kv, pts, vec![1.0, w1, 1.0]).unwrap())
}

fn cubic2() -> Arc<geom::NurbsCurve3<f64>> {
    // a two-span rational cubic, an interior knot, unequal weights
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.37, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let pts = vec![
        Point3::new(1.5, 0.2, 0.1),
        Point3::new(0.4, 1.8, 0.9),
        Point3::new(-1.2, 1.1, -0.4),
        Point3::new(-1.0, -1.5, 0.6),
        Point3::new(1.3, -1.0, 0.2),
    ];
    Arc::new(geom::NurbsCurve3::new(kv, pts, vec![1.0, 2.5, 0.3, 1.7, 1.0]).unwrap())
}

/// Multi-piece projected images with rotated branches, both v-signs, at
/// f64 and Interval, conic and nets. Sampled at many cuts.
#[test]
fn probe_projected_multi_piece_rotated() {
    let mut total = 0;
    for (name, chart, angles) in charts() {
        for v_sign in [1.0, -1.0] {
            let carriers: Vec<(&str, FramedCarrier<f64>, (f64, f64))> = vec![
                ("conic", conic([0.3, 0.2, 0.4], [2.5, 0.3, 0.8], [0.5, 2.6, -0.2], (0.0, TAU)), (0.0, TAU)),
                ("hyperbola", FramedCarrier::Net(hyperbola(1.0f64.cosh())), (0.0, 1.0)),
                ("rational cubic", FramedCarrier::Net(cubic2()), (0.0, 1.0)),
            ];
            for (cname, carrier, span) in carriers {
                let (lo, hi) = span;
                let br = vec![lo, lo + 0.27 * (hi - lo), lo + 0.61 * (hi - lo), hi];
                let image = multi(chart.clone(), carrier, br, vec![0, 1, 2], vec![0, 3, 1], v_sign);
                let wide = to_iv(&image);
                for pieces in [5, 33, 200] {
                    let what = format!("{name} {cname} v_sign {v_sign} /{pieces}");
                    total += violations(&what, &image, &f64_rate(&image), span, pieces, angles, 40);
                    total += violations(&what, &image, &iv_rate(&wide), span, pieces, angles, 40);
                }
            }
        }
    }
    assert_eq!(total, 0, "chords outside their rate box");
}

/// Near the singular set: a circle passing close to a sphere's pole and a
/// cone's apex (rho small but positive), a rational net with a weight near
/// zero, and a torus image near the tube's core circle.
#[test]
fn probe_projected_near_singular() {
    let mut total = 0;
    let mut refused = 0;
    let mut read = 0;
    let (sin, cos) = 0.4f64.sin_cos();
    for eps in [1e-1, 1e-3, 1e-6] {
        // a circle of radius 1 in a vertical-ish plane passing eps from the axis
        let c = conic([1.0 + eps, 0.0, 0.5], [1.0, 0.0, 0.0], [0.0, 0.3, 0.95], (0.0, TAU));
        for (name, chart, angles) in [
            ("sphere", ProjectedChart::Sphere, (true, false)),
            ("cone", ProjectedChart::Cone { sin, cos, nappe: Nappe::Opening }, (true, false)),
            ("cylinder", ProjectedChart::Cylinder, (true, false)),
        ] {
            let image = multi(chart, c.clone(), vec![0.0, 0.5, 1.0], vec![0, 2], vec![0, 0], 1.0);
            let wide = to_iv(&image);
            for pieces in [16, 256, 4096] {
                let what = format!("{name} eps {eps} /{pieces}");
                total += violations(&what, &image, &f64_rate(&image), (0.0, TAU), pieces, angles, 20);
                total += violations(&what, &image, &iv_rate(&wide), (0.0, TAU), pieces, angles, 20);
                for k in 0..pieces {
                    let a = TAU * f64::from(k) / f64::from(pieces);
                    let b = TAU * f64::from(k + 1) / f64::from(pieces);
                    match image.rate_box(a, b) {
                        Ok(_) => read += 1,
                        Err(_) => refused += 1,
                    }
                }
            }
        }
        // torus: a circle crossing near the core circle (rho = 2, z = 0)
        let c = conic([2.0 + eps, 0.0, 0.0], [0.0, 0.0, 0.5], [0.4, 0.0, 0.0], (0.0, TAU));
        let image = multi(ProjectedChart::Torus { major: 2.0 }, c, vec![0.0, 1.0], vec![0], vec![0], 1.0);
        let wide = to_iv(&image);
        for pieces in [16, 256] {
            let what = format!("torus core eps {eps} /{pieces}");
            total += violations(&what, &image, &f64_rate(&image), (0.0, TAU), pieces, (true, true), 20);
            total += violations(&what, &image, &iv_rate(&wide), (0.0, TAU), pieces, (true, true), 20);
        }
    }
    for w in [1e-2, 1e-4, 1e-6] {
        for (name, chart, angles) in charts() {
            let image = multi(chart, FramedCarrier::Net(hyperbola(w)), vec![0.0, 1.0], vec![0], vec![0], 1.0);
            let wide = to_iv(&image);
            for pieces in [8, 64, 512] {
                let what = format!("{name} hyperbola w1 {w} /{pieces}");
                total += violations(&what, &image, &f64_rate(&image), (0.0, 1.0), pieces, angles, 30);
                total += violations(&what, &image, &iv_rate(&wide), (0.0, 1.0), pieces, angles, 30);
            }
        }
    }
    eprintln!("near-singular: read {read}, refused {refused}");
    assert_eq!(total, 0, "chords outside their rate box");
}

/// General images: weights near zero and a two-stretch rational cubic.
#[test]
fn probe_general_weights_near_zero() {
    let mut total = 0;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.8, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let pts = vec![
        Point2::new(0.0, 0.0),
        Point2::new(0.5, 1.0),
        Point2::new(1.2, -0.4),
        Point2::new(2.0, 0.3),
        Point2::new(1.0, 2.0),
        Point2::new(-1.0, 1.0),
    ];
    for weights in [
        vec![1.0, 1e-3, 1.0, 1.0, 1e-5, 1.0],
        vec![1.0, 50.0, 1e-4, 3.0, 1.0, 1.0],
        vec![1e-6, 1.0, 1.0, 1.0, 1.0, 1e-6],
    ] {
        let net = Arc::new(geom::NurbsCurve2::new(kv.clone(), pts.clone(), weights.clone()).unwrap());
        let image = Pcurve::General(Arc::clone(&net));
        let wide = to_iv(&image);
        for pieces in [3, 17, 128, 1024] {
            let what = format!("general {weights:?} /{pieces}");
            total += violations(&what, &image, &f64_rate(&image), (0.0, 1.0), pieces, (false, false), 30);
            total += violations(&what, &image, &iv_rate(&wide), (0.0, 1.0), pieces, (false, false), 30);
        }
    }
    assert_eq!(total, 0);
}

/// Closed forms at their regime edges.
#[test]
fn probe_closed_forms_at_regime_edges() {
    let mut total = 0;
    let mut refused = 0;
    for gap in [1e-2, 1e-5, 1e-9] {
        for (r, m) in [(3.0, 1.0), (1.0, 0.9)] {
            for sgn in [1.0, -1.0] {
                let d = sgn * (r - m - gap);
                for image in [
                    SpiricImage::Cap {
                        p0: Point2::new(0.3, -0.2),
                        pm: Vec2::new(0.8, 0.6),
                        pa: Vec2::new(-0.6, 0.8),
                    },
                    SpiricImage::Wall { u0: 0.4, v0: -1.0, sense: -1.0, torus: WallTorus::Mirror },
                    SpiricImage::Wall { u0: 0.4, v0: -1.0, sense: 1.0, torus: WallTorus::Own },
                ] {
                    let p = Pcurve::Spiric { major: r, minor: m, offset: d, image };
                    let pi = Pcurve::Spiric {
                        major: Interval::from_f64(r),
                        minor: Interval::from_f64(m),
                        offset: Interval::from_f64(d),
                        image: match image {
                            SpiricImage::Cap { p0, pm, pa } => SpiricImage::Cap {
                                p0: p0.map(Interval::from_f64),
                                pm: Vec2::new(Interval::from_f64(pm.x), Interval::from_f64(pm.y)),
                                pa: Vec2::new(Interval::from_f64(pa.x), Interval::from_f64(pa.y)),
                            },
                            SpiricImage::Wall { u0, v0, sense, torus } => SpiricImage::Wall {
                                u0: Interval::from_f64(u0),
                                v0: Interval::from_f64(v0),
                                sense: Interval::from_f64(sense),
                                torus,
                            },
                        },
                    };
                    for pieces in [7, 64, 1024] {
                        let what = format!("spiric R {r} r {m} d {d} {image:?} /{pieces}");
                        // near t = pi the radial half-width is smallest
                        total += violations(&what, &p, &f64_rate(&p), (-PI, PI), pieces, (false, false), 20);
                        total += violations(&what, &p, &iv_rate(&pi), (-PI, PI), pieces, (false, false), 20);
                        if p.rate_box(-PI, PI).is_err() {
                            refused += 1;
                        }
                    }
                }
            }
        }
    }
    for beta in [0.99, 0.9999, -0.999_999, 0.999_999_9] {
        for t0 in [0.0, 1.3] {
            let p = Pcurve::FocalSection(FocalImage {
                u0: 0.3, t0, v0: 1.0, va: 0.4, vb: -0.3, vl: 0.2, beta, sense: -1.0,
            });
            let pi = Pcurve::FocalSection(FocalImage {
                u0: Interval::from_f64(0.3),
                t0: Interval::from_f64(t0),
                v0: Interval::from_f64(1.0),
                va: Interval::from_f64(0.4),
                vb: Interval::from_f64(-0.3),
                vl: Interval::from_f64(0.2),
                beta: Interval::from_f64(beta),
                sense: Interval::from_f64(-1.0),
            });
            for pieces in [7, 64, 4096] {
                let what = format!("focal beta {beta} t0 {t0} /{pieces}");
                total += violations(&what, &p, &f64_rate(&p), (-1.0, 7.0), pieces, (false, false), 20);
                total += violations(&what, &p, &iv_rate(&pi), (-1.0, 7.0), pieces, (false, false), 20);
            }
        }
    }
    eprintln!("regime-edge refusals: {refused}");
    assert_eq!(total, 0);
}

/// An arc rim with four sub-arcs and skewed end weights.
#[test]
fn probe_arc_rim_four_spans() {
    let mut total = 0;
    let angle = 2.5;
    let breaks = KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1).unwrap();
    for ends in [vec![], vec![1.0, 3.0, 0.2, 1.0, 5.0]] {
        let image = Pcurve::IsoArc {
            line: crate::ChartLine::column(0.4),
            g0: 0.1,
            gd: 0.7,
            t0: -0.3,
            angle,
            breaks: breaks.clone(),
            ends: ends.clone().into(),
        };
        for pieces in [4, 13, 200] {
            let what = format!("arc rim ends {ends:?} /{pieces}");
            total += violations(&what, &image, &f64_rate(&image), (-0.3, -0.3 + angle), pieces, (false, false), 30);
        }
    }
    assert_eq!(total, 0);
}
