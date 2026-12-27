use geom_core::interval::certification::Certification as _;
use crate::cases::*;
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Frame, SpheroidRadii, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{LoopEdge, curved_face_holding, reads_by_quadrature, spheroid_face_rounds, state_vertex_points};
use geom_core::interval::Interval;
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Dual64, Point3, Real, Size, Tol, Vec3};

fn v(x: f64, y: f64, z: f64) -> Vec3<f64> { Vec3::new(x, y, z) }
fn at(o: Point3<f64>, k: f64) -> Surface<f64> {
    Surface::Spheroid { frame: Frame::new(o, v(0., 0., 1.), v(1., 0., 0.)), radii: SpheroidRadii::fixture(1.0, k, Tol::witness()) }
}
/// w's antiderivative from the equator.
fn rise(k: f64, s: f64) -> f64 {
    let e2 = 1.0 - k * k; let e = e2.abs().sqrt(); let w = (k * k + e2 * s * s).sqrt();
    let t = if e2 > 0.0 { (e * s / k).asinh() / e } else if e2 < 0.0 { (e * s / k).asin() / e } else { s / k };
    0.5 * (s * w + k * k * t)
}
/// Meridian at azimuth u from polar-circle parameter lat v0 to v1; a parallel at sine s.
fn mer(o: Point3<f64>, k: f64, u: f64, v0: f64, v1: f64, t: (u32, u32)) -> LoopEdge<f64> {
    conic(o, v(u.cos(), u.sin(), 0.), v(0., 0., k), v0, v1, t)
}
fn par(o: Point3<f64>, k: f64, s: f64, u0: f64, u1: f64, t: (u32, u32)) -> LoopEdge<f64> {
    let r = (1.0 - s * s).sqrt();
    let c = Curve3::circle(o + v(0., 0., k * s), v(0., 0., 1.), Size::fixture(r), v(1., 0., 0.));
    edge(c, u0, u1, t.0, t.1)
}
fn poly(o: Point3<f64>, k: f64, c: &[(f64, f64)]) -> Vec<LoopEdge<f64>> {
    let n = c.len() as u32;
    stated((0..c.len()).map(|i| {
        let (a, b) = (c[i], c[(i + 1) % c.len()]); let t = (i as u32, (i as u32 + 1) % n);
        if a.1 == b.1 { par(o, k, a.1, a.0, b.0, t) } else { mer(o, k, a.0, a.1.asin(), b.1.asin(), t) }
    }).collect())
}

/// d(area)/dh of a notched band whose notch's floor is at the sine h, at h = 0.
#[test]
fn p1_dual_equator() {
    type D = Dual64;
    let c = |x: f64| D::constant(x);
    for k in [0.1, 1.0, 1.5, 3.0, 10.0] {
        for h in [-1e-9, 0.0, 1e-9, 0.1] {
            let hd = D::variable(h);
            let vd = |x: D, y: D, z: D| Vec3::new(x, y, z);
            let s = Surface::Spheroid { frame: Frame::new(Point3::origin(), vd(c(0.), c(0.), c(1.)), vd(c(1.), c(0.), c(0.))), radii: SpheroidRadii::fixture(c(1.0), c(k), Tol::witness()) };
            // whole zone [-0.5, 0.6] with a notch from the top down to h over (0.5, 1.0)
            let pts = [(0.0, c(-0.5)), (1.5, c(-0.5)), (1.5, c(0.6)), (1.0, c(0.6)), (1.0, hd), (0.5, hd), (0.5, c(0.6)), (0.0, c(0.6))];
            let n = pts.len();
            let edges: Vec<LoopEdge<D>> = (0..n).map(|i| {
                let (a, b) = (pts[i], pts[(i + 1) % n]); let t = (i as u32, (i as u32 + 1) % n as u32);
                if a.0 != b.0 {
                    let r = (c(1.0) - a.1 * a.1).sqrt();
                    let cc = Curve3::circle(Point3::origin() + vd(c(0.), c(0.), c(k) * a.1), vd(c(0.), c(0.), c(1.)), Size::fixture(r), vd(c(1.), c(0.), c(0.)));
                    edge(cc, a.0, b.0, t.0, t.1)
                } else {
                    let (su, cu) = a.0.sin_cos();
                    let e = vd(c(cu), c(su), c(0.)); let kk = vd(c(0.), c(0.), c(1.));
                    let asin = |x: D| x.atan2((c(1.0) - x * x).sqrt());
                    let (carrier, from) = if k > 1.0 {
                        (Curve3::Ellipse(geom::Ellipse::new(Frame::new(Point3::origin(), e.cross(kk), kk), Size::fixture(c(k)), Size::fixture(c(1.0)))), PI / 2.0)
                    } else if k == 1.0 { (Curve3::circle(Point3::origin(), e.cross(kk), Size::fixture(c(1.0)), e), 0.0)
                    } else {
                        (Curve3::Ellipse(geom::Ellipse::new(Frame::new(Point3::origin(), e.cross(kk), e), Size::fixture(c(1.0)), Size::fixture(c(k)))), 0.0)
                    };
                    let (x, y) = (asin(a.1) - c(from), asin(b.1) - c(from));
                    let (t0, t1, f) = if x.value < y.value { (x, y, true) } else { (y, x, false) };
                    LoopEdge::hand_built(carrier, t0, t1, f, t.0, t.1)
                }
            }).collect();
            let points = edges.iter().map(LoopEdge::traversal_start).collect();
            let edges = state_vertex_points(edges, points).unwrap();
            let got = curved_face_holding(&s, &[&edges], &[], FaceSense::ALONG, band());
            let area = 1.5 * (rise(k, 0.6) - rise(k, -0.5)) - 0.5 * (rise(k, 0.6) - rise(k, h));
            let slope = 0.5 * (k * k + (1.0 - k * k) * h * h).sqrt();
            match got {
                Ok(g) => println!("P1 k={k} h={h:e}: area {:.3e} off; d area/dh {} want {} {}; d flux/dh {} want {}", g.area.value - area, g.area.deriv, slope, if (g.area.deriv - slope).abs() > 1e-9 * slope { "WRONG" } else { "ok" }, g.flux.deriv, 0.5 * k),
                Err(e) => println!("P1 k={k} h={h:e}: {e:?}"),
            }
        }
    }
}

/// Half a spheroid cut by a plane through its axis, its edge the whole meridian, one edge or two;
/// and a face with a meridian arc through the pole.
#[test]
fn p2_meridian_through_the_pole() {
    for k in [1.0, 1.5, 0.3, 10.0] {
        let o = Point3::origin();
        let s = at(o, k);
        let area = TAU * rise(k, 1.0); // half: ∫ over s in [-1,1], width π
        let whole = |t0: f64| stated(vec![conic(o, v(1., 0., 0.), v(0., 0., k), t0, t0 + TAU, (0, 0))]);
        let two = stated(vec![conic(o, v(1., 0., 0.), v(0., 0., k), 0.3, 0.3 + PI, (0, 1)), conic(o, v(1., 0., 0.), v(0., 0., k), 0.3 + PI, 0.3 + TAU, (1, 0))]);
        let poles = stated(vec![conic(o, v(1., 0., 0.), v(0., 0., k), -PI / 2., PI / 2., (0, 1)), conic(o, v(1., 0., 0.), v(0., 0., k), PI / 2., 1.5 * PI, (1, 0))]);
        // a cap north of s = 0.4, halved: its arc through the pole and its rim's half
        let th = 0.4f64.asin();
        let half_cap = stated(vec![par(o, k, 0.4, 0.0, PI, (0, 1)), conic(o, v(-1., 0., 0.), v(0., 0., k), th, PI - th, (1, 0))]);
        let ball = |a: f64| a; let _ = ball;
        for (name, lp, want) in [("whole meridian", whole(0.0), area), ("whole meridian from a pole", whole(PI / 2.), area), ("two arcs over poles", two, area), ("two arcs pole to pole", poles, area), ("half cap through pole", half_cap, PI * (rise(k, 1.0) - rise(k, 0.4)))] {
            let q = reads_by_quadrature(&s, lp.iter(), band());
            let c = closed_f64(&s, &[lp.clone()], &[], FaceSense::ALONG);
            let l = lane(&s, &[lp.clone()], &[], FaceSense::ALONG).map(|r| r.bounds.area);
            println!("P2 k={k} {name}: routes to {}; closed {:?}; lane {:?}; want {want}", if q { "lane" } else { "closed" }, c.as_ref().map(|x| x[0]).map_err(|e| e.to_string()), l);
            if k == 1.0 {
                let sp = Surface::Sphere { frame: Frame::new(o, v(0., 0., 1.), v(1., 0., 0.)), radius: geom::Radius::fixture(1.0, Tol::witness()) };
                println!("   the sphere's own door: {:?}", closed_f64(&sp, &[lp], &[], FaceSense::ALONG));
            }
        }
    }
}

/// A loop whose edge stops a part of the band short of the next: which error is stated.
#[test]
fn p3_gap_in_the_loop() {
    let o = Point3::origin();
    for k in [1.0, 1.5, 10.0, 100.0, 0.1, 0.01] {
        let s = at(o, k);
        for gap in [0.0, 5e-10] {
            // zone notch-like step [0.2,0.6] x [0,1] (rectangle) and an L step
            let mut rect = vec![par(o, k, 0.2, 0.0, 1.0 - gap, (0, 1)), mer(o, k, 1.0, 0.2f64.asin(), 0.6f64.asin(), (1, 2)), par(o, k, 0.6, 1.0, 0.0, (2, 3)), mer(o, k, 0.0, 0.6f64.asin(), 0.2f64.asin(), (3, 0))];
            let mut ell = vec![par(o, k, -0.3, 0.0, 1.5 - gap, (0, 1)), mer(o, k, 1.5, (-0.3f64).asin(), 0.7f64.asin(), (1, 2)), par(o, k, 0.7, 1.5, 0.7, (2, 3)), mer(o, k, 0.7, 0.7f64.asin(), 0.2f64.asin(), (3, 4)), par(o, k, 0.2, 0.7, 0.0, (4, 5)), mer(o, k, 0.0, 0.2f64.asin(), (-0.3f64).asin(), (5, 0))];
            rect = stated(rect); ell = stated(ell);
            let wr = rise(k, 0.6) - rise(k, 0.2);
            let we = 1.5 * (rise(k, 0.7) - rise(k, -0.3)) - 0.7 * (rise(k, 0.7) - rise(k, 0.2));
            for (name, lp, want) in [("rect", &rect, wr), ("ell", &ell, we)] {
                for (how, got) in [("closed-iv", closed_iv(&s, &[lp.clone()], &[], FaceSense::ALONG)), ("lane", lane(&s, &[lp.clone()], &[], FaceSense::ALONG).map(|r| r.bounds))] {
                    match got {
                        Ok(g) => { let m = (g.area.lo() - want).max(want - g.area.hi()); println!("P3 k={k} gap={gap:e} {name} {how}: area misses by {:.2e}, width {:.2e}{}", m.max(0.), g.area.width(), if m > 1e-13 * want { "  MISS" } else { "" }) }
                        Err(e) => println!("P3 k={k} gap={gap:e} {name} {how}: {e:?}"),
                    }
                }
            }
        }
    }
}

/// An edge part of the band off, on a spheroid far from the point its flux is read about.
#[test]
fn p4_off_edge_far_origin() {
    for far in [0.0, 1.0, 30.0, 600.0] {
        for k in [0.1, 1.0, 1.5, 10.0] {
            let o = Point3::new(far, -far, far);
            let s = at(o, k);
            for (tilt, d) in [(0.7f64, 0.3f64), (0.0, 0.3)] {
                let r = (1.0 - d * d).sqrt(); let (si, co) = tilt.sin_cos();
                let lp = |by: f64| stated(vec![conic(o + v(d * si, 0., d * co * k), v(r * co, 0., -r * si * k) * by, v(0., r, 0.) * by, 0.0, TAU, (0, 0))]);
                let read = |lp: Vec<LoopEdge<f64>>| if tilt == 0.0 { closed_iv(&s, &[lp], &[], FaceSense::ALONG) } else { lane(&s, &[lp], &[], FaceSense::ALONG).map(|r| r.bounds) };
                let want = read(lp(1.0)).unwrap();
                match read(lp(1.0 + 3e-10)) { Ok(got) => {
                    let miss = |g: Interval, w: Interval| (g.lo() - w.lo()).max(w.hi() - g.hi()).max(0.0);
                    println!("P4 far={far} k={k} tilt={tilt}: flux misses {:.2e} of width {:.2e}{}; area misses {:.2e}", miss(got.flux, want.flux), got.flux.width(), if miss(got.flux, want.flux) > 0.0 { " MISS" } else { "" }, miss(got.area, want.area));
                } Err(e) => println!("P4 far={far} k={k} tilt={tilt}: {e:?}") }
            }
        }
    }
}

/// Extreme ratios and shapes: the cap on panels, the time.
#[test]
fn p6_cost() {
    let o = Point3::origin();
    for k in [100.0, 300.0, 1e3, 1e4, 1e5, 1e6, 0.01, 1e-3, 1e-4, 1e-5, 1e-6] {
        let s = at(o, k);
        for (tilt, d) in [(0.7f64, 0.3f64), (0.7, 0.7f64.cos()), (0.7, 0.7f64.cos() - 1e-6), (1.5, 0.05), (1e-3, 0.0), (1e-3, 0.9999), (1e-5, 0.0)] {
            let r = (1.0 - d * d).sqrt(); let (si, co) = tilt.sin_cos();
            let lp = stated(vec![conic(o + v(d * si, 0., d * co * k), v(r * co, 0., -r * si * k), v(0., r, 0.), 0.0, TAU, (0, 0))]);
            let start = std::time::Instant::now();
            let got = lane(&s, &[lp], &[], FaceSense::ALONG);
            let took = start.elapsed();
            match got { Ok(g) => println!("P6 k={k:e} tilt={tilt} d={d}: {} panels, {took:.0?}, area {:e} width {:.1e}", g.spent / 236, g.bounds.area.lo(), g.bounds.area.width() / g.bounds.area.hi()),
                Err(e) => println!("P6 k={k:e} tilt={tilt} d={d}: {took:.0?} {e}") }
        }
    }
}

/// Boxed radii, centre and spans: the lane's enclosure of the box holds each member's.
#[test]
fn p7_boxes() {
    let b = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
    for k in [0.01, 0.1, 1.0, 1.5, 10.0, 100.0] {
        for w in [1e-12, 1e-10, 1e-8, 1e-6, 1e-4, 1e-3] {
            // radii (1±w)·(1,k): carrier built in intervals from the same boxes
            let read = |a: Interval, c: Interval| {
                let p0 = Interval::from_f64; let (tilt, d) = (0.7f64, 0.3f64);
                let r = Real::sqrt(p0(1.0) - Real::powi(p0(d), 2)); let (si, co) = p0(tilt).sin_cos();
                let z = p0(0.0);
                let ctr = Point3::new(p0(d) * si * a, z, p0(d) * co * c);
                let p = Vec3::new(r * co * a, z, -(r * si * c)); let q = Vec3::new(z, r * a, z);
                let (n, long, short) = (p.cross(q), p.norm(), q.norm());
                let sz = |x| Size::fixture(x);
                let (f, l, sh, from) = if long.lo() > short.lo() { (Frame::new(ctr, n, p), long, short, 0.0) } else { (Frame::new(ctr, n, q), short, long, PI / 2.0) };
                let car = if k == 1.0 { Curve3::circle(ctr, n, sz(long), p) } else { Curve3::Ellipse(geom::Ellipse::new(f, sz(l), sz(sh))) };
                let from = if k == 1.0 { 0.0 } else { from };
                let e = LoopEdge::hand_built(car, p0(0.0 - from), p0(0.0 - from) + Interval::tau(), true, 0, 0);
                let pts = vec![e.traversal_start()];
                let lp = state_vertex_points(vec![e], pts).unwrap();
                let v0 = |x: f64, y: f64, zz: f64| Vec3::new(p0(x), p0(y), p0(zz));
                let s = Surface::Spheroid { frame: Frame::new(Point3::origin(), v0(0., 0., 1.), v0(1., 0., 0.)), radii: SpheroidRadii::fixture(a, c, Tol::witness()) };
                spheroid_face_rounds::<f64>(&s, &[&lp], &[], FaceSense::ALONG, Point3::origin(), band(), geom_brep::props::quad::RoundWindow::at(0), &mut |_, _| Ok(true)).map(|r| (r.bounds, r.spent / 236))
            };
            match read(b(1.0, w), b(k, w * k)) {
                Err(e) => println!("P7 k={k} w={w:e}: {e}"),
                Ok((g, n)) => {
                    let mut bad = 0;
                    for (x, y) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.), (0., 0.)] {
                        let (m, _) = read(Interval::from_f64(1.0 + x * w), Interval::from_f64(k * (1.0 + y * w))).unwrap();
                        if m.area.lo() < g.area.lo() || m.area.hi() > g.area.hi() || m.flux.lo() < g.flux.lo() || m.flux.hi() > g.flux.hi() { bad += 1; }
                    }
                    println!("P7 k={k} w={w:e}: {n} panels, area {:.2e} wide rel {}", g.area.width() / g.area.hi(), if bad > 0 { "MISS" } else { "holds" });
                }
            }
        }
    }
}

/// A section within ε of its spheroid as a set of points: does it refuse?
#[test]
fn p8_on_surface_band() {
    for k in [0.01, 0.1, 1.5, 100.0] {
        let o = Point3::origin(); let s = at(o, k);
        for (tilt, d) in [(0.7f64, 0.3f64), (1.2, 0.2), (0.0, 0.3), (0.0, 0.9)] {
            let mut line = String::new();
            for by in [1e-12, 1e-11, 5e-11, 1e-10, 5e-10, 9e-10] {
                let r = (1.0 - d * d).sqrt(); let (si, co) = tilt.sin_cos();
                // moved bodily along the axis by `by`: every point within `by` of the surface
                let lp = stated(vec![conic(o + v(d * si, 0., d * co * k + by), v(r * co, 0., -r * si * k), v(0., r, 0.), 0.0, TAU, (0, 0))]);
                let q = reads_by_quadrature(&s, lp.iter(), band());
                let g = if q { lane(&s, &[lp], &[], FaceSense::ALONG).map(|_| ()) } else { closed_iv(&s, &[lp], &[], FaceSense::ALONG).map(|_| ()) };
                line += &match g { Ok(()) => format!(" {by:e}:ok"), Err(e) => format!(" {by:e}:{}", format!("{e:?}").split([' ', '{', '(']).next().unwrap()) };
            }
            println!("P8 k={k} tilt={tilt} d={d}:{line}");
        }
    }
}

/// A parallel moved 3e-10 along the axis: the enclosure against the area inside
/// the edge's radial image, which `Stretch::slack` says it holds.
#[test]
fn p10_slack_on_a_cap() {
    let o = Point3::origin();
    for k in [0.5, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 3.0, 100.0] {
        let s = at(o, k);
        for d in [0.3f64, 0.6, 0.72, 0.8, 0.85, 0.88, 0.9, 0.93, 0.95, 0.99] {
            let del = 3e-10; let r = (1.0 - d * d).sqrt();
            let c = Curve3::circle(o + v(0., 0., k * (d + del)), v(0., 0., 1.), Size::fixture(r), v(1., 0., 0.));
            let lp = stated(vec![edge(c, 0.0, TAU, 0, 0)]);
            let base = stated(vec![par(o, k, d, 0.0, TAU, (0, 0))]);
            // s' - d, and the area's change to first order, off the exact cap's enclosure.
            let ds = del * r * r;
            let w = (k * k + (1.0 - k * k) * d * d).sqrt();
            for (how, get) in [("closed-iv", true), ("lane", false)] {
                let read = |lp: &Vec<LoopEdge<f64>>| if get { closed_iv(&s, &[lp.clone()], &[], FaceSense::ALONG).unwrap() } else { lane(&s, &[lp.clone()], &[], FaceSense::ALONG).unwrap().bounds };
                let (g, b) = (read(&lp).area, read(&base).area);
                let want = 0.5 * (b.lo() + b.hi()) - TAU * w * ds;
                let m = (g.lo() - want).max(want - g.hi());
                println!("P10 k={k} d={d} {how}: width {:.2e}, truth is {:.2} half-widths from the middle{}", g.width(), (want - 0.5 * (g.lo() + g.hi())).abs() / (0.5 * g.width()), if m > 1e-14 * k { "  MISS" } else { "" });
            }
        }
    }
}
