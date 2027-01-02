//! Scratch probe: what check 4 says of a folded face, by shape.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, clippy::print_stdout, missing_docs, unreachable_pub, dead_code)]
use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol, Vec3};

use crate::construction::FaceSurface;
use crate::euler::MefSite;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use crate::{Body, EdgeKey, validate_geometric};
use std::sync::Arc;

fn choose(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |c, i| c * (n as f64 - i as f64) / (i + 1) as f64)
}

/// `side = 1 - fall`, least `-dip` at `least`.
fn dipping_at(dip: f64, least: f64) -> [f64; 4] {
    let half = least * (1.0 - least);
    let q = -(1.0 + dip) / half / (half / (1.0 - 2.0 * least));
    let p = (1.0 + dip) / half - q * least;
    [0.0, p, q - p, -q]
}

/// side quadratic for least at 1/2: 1 - 4(1+dip) x(1-x)
fn dipping2(dip: f64) -> [f64; 4] {
    [0.0, 4.0 * (1.0 + dip), -4.0 * (1.0 + dip), 0.0]
}

fn net(u: KnotVector, xs: &[f64], bulge: &[f64], sides: &[f64], m: usize) -> NurbsSurface<f64> {
    let mut control = Vec::new();
    for i in 0..xs.len() {
        for j in 0..=m {
            let s = j as f64 / m as f64;
            let sm = if j == m { 1.0 } else { 0.0 };
            let s2 = (j * j.saturating_sub(1)) as f64 / (m * (m - 1)) as f64;
            control.push(Point3::new(
                xs[i] + bulge[i] * (s - s2),
                s * sides[i] + sm * (1.0 - sides[i]),
                1.0,
            ));
        }
    }
    let n = control.len();
    NurbsSurface::new(u, clamped(m), control, vec![1.0; n]).unwrap()
}

fn clamped(n: usize) -> KnotVector {
    KnotVector::clamped([vec![0.0; n + 1], vec![1.0; n + 1]].concat(), n).unwrap()
}

/// One span, degree `p` along, `m` across.
fn square(fall: [f64; 4], p: usize, m: usize) -> NurbsSurface<f64> {
    let along = |i: usize, a: usize| choose(i, a) / choose(p, a);
    let xs: Vec<_> = (0..=p).map(|i| along(i, 1)).collect();
    let bulge: Vec<_> = (0..=p).map(|i| 0.5 * (along(i, 1) - if p > 1 { along(i, 2) } else { 0.0 })).collect();
    let sides: Vec<_> = (0..=p)
        .map(|i| 1.0 - (0..4).map(|a| if fall[a] == 0.0 { 0.0 } else { fall[a] * along(i, a) }).sum::<f64>())
        .collect();
    net(clamped(p), &xs, &bulge, &sides, m)
}

/// Quadratic along, `n` spans, each (c0) or every other (c1) with a fold `-dip` deep.
fn folds(n: usize, dip: f64, c0: bool) -> NurbsSurface<f64> {
    let (mut knots, mut sides) = (vec![0.0; 3], vec![1.0]);
    let (mut xs, nf) = (vec![0.0], n as f64);
    {
        // n + 2 coefficients, 1, then alternately low and high.
        for i in 1..n { knots.push(i as f64 / nf); }
        knots.extend([1.0; 3]);
        for i in 1..=n {
            sides.push(if i % 2 == 1 { if c0 { (-1.0 - 4.0 * dip) / 3.0 } else { -1.0 - 2.0 * dip } } else { 1.0 });
            xs.push((i as f64 - 0.5) / nf);
        }
        sides.push(1.0);
        xs.push(1.0);
        // the first and last spans' ends are at 1, so their low is as the rest's
    }
    let bulge = vec![0.0; xs.len()];
    net(KnotVector::clamped(knots, 2).unwrap(), &xs, &bulge, &sides, 2)
}

/// A straight carrier from `a` to `b`, a line or a spline of `degree`.
fn straight(a: Point3<f64>, b: Point3<f64>, degree: Option<usize>) -> EdgeCurveSpec<f64> {
    let mut spec = EdgeCurveSpec::line_between(a, b);
    if let Some(d) = degree {
        let pts = (0..=d).map(|i| a.lerp(b, i as f64 / d as f64)).collect();
        spec.carrier = geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(clamped(d), pts, vec![1.0; d + 1]).unwrap(),
        )));
        spec.param_start = 0.0;
        spec.param_end = 1.0;
    }
    spec
}

/// Restates the edges of the chart face `upper`; the others intersections.
fn seat(body: &mut Body<f64>, upper: crate::FaceKey, flush: EdgeKey, chart: NurbsSurface<f64>, carrier: Option<usize>) {
    let tol = Tol::witness();
    let surface = body
        .set_face_surface_unvouched_for_tests(
            upper,
            FaceSurface::New { surface: Surface::Nurbs(Arc::new(chart)), sense: FaceSense::ALONG },
        )
        .unwrap();
    let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    for edge in edges {
        let (s1, s2) = crate::readback::edge_sides(body, edge).unwrap().surfaces();
        if edge == flush || (s1 != surface && s2 != surface) { continue; }
        let (a, b) = ends(body, edge);
        intersect(body, edge, straight(a, b, None), a.lerp(b, 0.5));
    }
    let (a, b) = ends(body, flush);
    let mut spec = straight(a, b, carrier);
    spec.description = EdgeDescriptionSpec::Chart {
        surface,
        image: Some(Box::new(geom_brep::Pcurve::iso_row(0.0, (a.x, b.x), (spec.param_start, spec.param_end)))),
        wrap: false,
        declared: None,
    };
    body.set_edge_curve(flush, spec, tol).unwrap();
    crate::pcurves::mint_pcurves(body, tol).unwrap();
}

fn ends(body: &Body<f64>, edge: EdgeKey) -> (Point3<f64>, Point3<f64>) {
    let (a, b) = crate::query::edge_ends(body, edge);
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    (at(a), at(b))
}

fn intersect(body: &mut Body<f64>, edge: EdgeKey, mut spec: EdgeCurveSpec<f64>, witness: Point3<f64>) {
    let (s1, s2) = crate::readback::edge_sides(body, edge).unwrap().surfaces();
    spec.description = EdgeDescriptionSpec::Intersection {
        pair: geom_brep::SurfacePair::new(s1, s2),
        selector: geom_brep::CurveSelector::Witness(witness),
    };
    body.set_edge_curve(edge, spec, Tol::witness()).unwrap();
}

fn slab(chart: NurbsSurface<f64>, carrier: Option<usize>) -> (Body<f64>, EdgeKey) {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let outline = [(0.1, -1.0), (0.9, -1.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    let ops = prism_ops(&mut body, &outline, (0.0, 1.0), Point3::new, FaceGeometry::Certified, tol);
    let top = ops.seed.face;
    let corner = |k: usize| ops.struts[k].vertex;
    let he1 = body.find_half_edge(top, corner(2), corner(3)).unwrap();
    let he2 = body.find_half_edge(top, corner(5), corner(0)).unwrap();
    let p = |x: f64, y: f64| Point3::new(x, y, 1.0);
    let cut = body
        .mef(MefSite::Chords { he1, he2 }, EdgeCurveSpec::line_between(p(1.0, 0.0), p(0.0, 0.0)), FaceSurface::Inherit, tol)
        .unwrap();
    describe_as_intersections(&mut body, tol);
    let upper = [top, cut.face].into_iter().find(|&f| body.find_half_edge(f, corner(3), corner(4)).is_some()).unwrap();
    seat(&mut body, upper, cut.edge, chart, carrier);
    (body, cut.edge)
}

/// The chart's square running on from a quarter cylinder about the x axis.
fn round(chart: NurbsSurface<f64>) -> (Body<f64>, EdgeKey) {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    // (y, z), extruded along x.
    let outline = [(-0.5, -1.0), (1.0, -1.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 0.0)];
    let ops = prism_ops(&mut body, &outline, (0.0, 1.0), |y, z, x| Point3::new(x, y, z), FaceGeometry::Certified, tol);
    describe_as_intersections(&mut body, tol);
    let wall = |k: usize| ops.sides[k].face;
    let (o, x, z) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    body.set_face_surface_unvouched_for_tests(
        wall(3),
        FaceSurface::New {
            surface: Surface::Cylinder { frame: geom::Frame::new(o, x, -z), radius: geom::Radius::fixture(1.0, tol) },
            sense: FaceSense::ALONG,
        },
    )
    .unwrap();
    let round_key = body.get_face(wall(3)).unwrap().surface;
    let flush = ops.struts[3].edge;
    let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    for edge in edges {
        let (s1, s2) = crate::readback::edge_sides(&body, edge).unwrap().surfaces();
        if edge == flush || (s1 != round_key && s2 != round_key) { continue; }
        let (a, b) = ends(&body, edge);
        if edge == ops.struts[4].edge {
            intersect(&mut body, edge, straight(a, b, None), a.lerp(b, 0.5));
            continue;
        }
        let h = core::f64::consts::FRAC_PI_2;
        let (axis, from) = if a.z < b.z { (-x, h) } else { (x, 2.0 * h) };
        let mut spec = straight(a, b, None);
        spec.carrier = geom_brep::StatedCurve::new(Curve3::circle(
            Point3::new(a.x, 0.0, 0.0), axis, geom_core::Size::fixture(1.0), -z,
        ));
        spec.param_start = from;
        spec.param_end = from + h;
        let w = core::f64::consts::FRAC_1_SQRT_2;
        intersect(&mut body, edge, spec, Point3::new(a.x, -w, w));
    }
    seat(&mut body, wall(2), flush, chart, None);
    (body, flush)
}

fn said((body, edge): &(Body<f64>, EdgeKey)) -> String {
    let t = std::time::Instant::now();
    let got = validate_geometric(body, Tol::witness());
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let what = match &got {
        Ok(()) => {
            let marks = crate::contact_marks(body, Tol::witness()).unwrap();
            format!("Ok, edge {:?}", marks[*edge])
        }
        Err(e) => e
            .iter()
            .map(|e| {
                let s = format!("{e:?}");
                let head: String = s.chars().take(110).collect();
                head
            })
            .collect::<Vec<_>>()
            .join(" ; "),
    };
    format!("{what}  [{ms:.0} ms]")
}

fn eps() -> f64 { Tol::witness().eps() }

pub fn probe_degrees_on_a_line() {
    for p in [3, 8, 14, 15, 16, 18, 20, 25, 30] {
        for dip in [0.02, 0.3, -0.5] {
            println!("PROBE line eps {:e} degree {p} dip {dip}: {}", eps(), said(&slab(square(dipping_at(dip, 0.44), p, 2), None)));
        }
    }
}

pub fn probe_degrees_on_a_spline() {
    for p in [3, 7, 8, 9, 12, 15, 20] {
        for dip in [0.02, 0.3, -0.5] {
            println!("PROBE spline eps {:e} degree {p} dip {dip}: {}", eps(), said(&slab(square(dipping_at(dip, 0.44), p, 2), Some(p))));
        }
    }
}

pub fn probe_mixed() {
    for (d, p) in [(1, 13), (1, 14), (2, 12), (2, 13), (3, 11), (3, 12), (3, 15), (3, 20), (5, 9), (5, 10), (5, 15), (5, 20)] {
        for dip in [0.02, 0.3, -0.5] {
            println!("PROBE mixed eps {:e} carrier {d} degree {p} dip {dip}: {}", eps(), said(&slab(square(dipping_at(dip, 0.44), p, 2), Some(d))));
        }
    }
}

pub fn probe_cylinder() {
    for p in [3, 15] {
        for dip in [0.004, 0.02, 0.3, -0.1, -0.5] {
            println!("PROBE round eps {:e} degree {p} dip {dip}: {}", eps(), said(&round(square(dipping_at(dip, 0.44), p, 2))));
        }
    }
}

pub fn probe_folds() {
    for c0 in [false, true] {
        for n in [10, 20, 40, 50, 64, 80, 100, 200] {
            for dip in [0.001, 0.005, 0.02, 0.1, 0.3, -0.5] {
                println!("PROBE folds shallow {c0} eps {:e} spans {n} dip {dip}: {}", eps(), said(&slab(folds(n, dip, c0), None)));
            }
        }
    }
}

pub fn probe_narrow() {
    println!("PROBE narrow eps {:e} quadratic across 2: {}", eps(), said(&slab(square(dipping2(4e-6), 2, 2), None)));
    for m in [2, 6, 12] {
        for dip in [4e-6, 4e-5, 4e-4] {
            println!("PROBE narrow eps {:e} cubic across {m} dip {dip}: {}", eps(), said(&slab(square(dipping_at(dip, 451.0 / 1024.0), 3, m), None)));
        }
    }
}
