//! REVIEW PROBES of a spline face's stop errors (a reviewer's, not the unit's;
//! PR 10153 at 488790f406). `probe_a_strut_whose_two_rows_differ` is RED on
//! that head: a cell of the face between a strut's two certified rows reads
//! `Outside`. `probe_the_doors_old_and_new_against_the_edges` takes about an
//! hour whole; `PROBE_CASES=<substring>` picks its cases.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code)]

use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3, Tol, Vec3};

use super::{band, cube, flat, moved};
use crate::cell_region::{
    BoundaryStop, CellRegion, StopError, cell_region, cell_region_lifted, lift_boundary,
};
use crate::entity::{EntityId, VertexKey};
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::live::{BoundaryMember, proven};
use crate::pcurves::Lift;
use crate::{Body, FaceKey};

type Case = (String, Body<f64>, FaceKey);

fn rnd(seed: u64, k: usize, c: usize) -> f64 {
    let mut x = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((k as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add((c as u64).wrapping_mul(0x94D0_49BB_1331_11EB));
    x ^= x >> 31;
    x = x.wrapping_mul(0xD6E8_FEB8_6659_FD93);
    x ^= x >> 29;
    (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// A sheet on `flat()` bounded by the chart polygon `uv`.
fn flat_sheet(uv: &[(f64, f64)]) -> (Body<f64>, FaceKey) {
    crate::spline_region::rows::sheet(&flat(), uv)
}

const POLY_A: [(f64, f64); 4] = [(0.2, 0.2), (0.8, 0.3), (0.7, 0.8), (0.3, 0.7)];
const POLY_B: [(f64, f64); 5] = [(0.2, 0.2), (0.8, 0.2), (0.8, 0.5), (0.6, 0.8), (0.2, 0.6)];

fn movers(eps: f64) -> Vec<(String, Box<dyn Fn(usize) -> [f64; 3]>)> {
    let mut out: Vec<(String, Box<dyn Fn(usize) -> [f64; 3]>)> = Vec::new();
    for s in [0.0, 0.5, 2.0, 15.0] {
        out.push((format!("over {s}"), Box::new(move |_| [0.0, 0.0, s * eps])));
        out.push((format!("alongv {s}"), Box::new(move |_| [0.0, s * eps, 0.0])));
        out.push((format!("alongu {s}"), Box::new(move |_| [s * eps, 0.0, 0.0])));
    }
    for seed in 1..=6u64 {
        for mag in [0.9, 6.0] {
            out.push((
                format!("random seed {seed} mag {mag}"),
                Box::new(move |k| [0, 1, 2].map(|c| rnd(seed, k, c) * mag * eps)),
            ));
        }
    }
    // A shear: the v = 0 image runs from 15 eps below its edge to 15 above.
    out.push((
        "shear".into(),
        Box::new(move |k| [0.0, ((k / 3) as f64 / 2.0 - 0.5) * 30.0 * eps, 0.0]),
    ));
    out.push((
        "twist".into(),
        Box::new(move |k| [((k % 3) as f64 / 2.0 - 0.5) * 8.0 * eps, 0.0, 0.0]),
    ));
    // Only the middle control point of the row v = 0.
    out.push((
        "bulge".into(),
        Box::new(move |k| [0.0, if k == 3 { 12.0 * eps } else { 0.0 }, 0.0]),
    ));
    out.push((
        "bulge-in".into(),
        Box::new(move |k| [0.0, if k == 3 { -12.0 * eps } else { 0.0 }, 0.0]),
    ));
    out
}

fn cases() -> Vec<Case> {
    let eps = band().zero();
    let mut out = Vec::new();
    for (name, by) in movers(eps) {
        out.push((format!("cube {name}"), moved(cube(false), &by)));
        out.push((format!("polyA {name}"), moved(flat_sheet(&POLY_A), &by)));
        out.push((format!("polyB {name}"), moved(flat_sheet(&POLY_B), &by)));
    }
    for (name, by) in movers(eps).into_iter().take(6) {
        out.push((format!("turned cube {name}"), moved(cube(true), &by)));
    }
    let dome = crate::test_support_fixtures::domed_cube();
    out.push(("dome".into(), dome));
    for (name, by) in movers(eps).into_iter().skip(12).take(6) {
        out.push((
            format!("dome {name}"),
            moved(crate::test_support_fixtures::domed_cube(), &by),
        ));
    }
    let outer = [
        (0.9, 0.2),
        (1.0, 0.2),
        (1.1, 0.2),
        (1.1, 0.8),
        (1.0, 0.8),
        (0.9, 0.8),
    ];
    out.push((
        "tube".into(),
        crate::spline_region::rows::sheet(&crate::spline_region::rows::square_tube(), &outer),
    ));
    if std::env::var("PROBE_NO_ISO_CORNER").is_err() {
        for d in [0.3, 0.8] {
            let (mut body, face) = flat_sheet(&POLY_B);
            let (mut a, mut b) = (false, false);
            for side in 0..5 {
                a |= restate_iso(&mut body, face, side, (0.0, -d * eps), (None, Some(0.2)));
                b |= restate_iso(&mut body, face, side, (d * eps, 0.0), (Some(0.8), None));
            }
            println!("PROBE iso corner {d}: restated {a} {b}");
            out.push((format!("polyB iso corner {d}"), (body, face)));
        }
    }
    for (poly, which) in [("polyA", &POLY_A[..]), ("polyB", &POLY_B[..])] {
        for (k, (dx, dy)) in [(0.5, 0.0), (0.0, -0.7), (0.4, 0.4), (-0.3, 0.6)].into_iter().enumerate() {
            for side in 0..which.len() {
                let (mut body, face) = flat_sheet(which);
                if restate_row(&mut body, face, side, (dx * eps, dy * eps)) {
                    out.push((format!("{poly} joint side {side} shift {k}"), (body, face)));
                }
            }
        }
    }
    out.into_iter().map(|(n, (b, f))| (n, b, f)).collect()
}

/// The `side`th edge's row on `face` restated as a degree-1 net `by` beside
/// where the row's own ends are: a joint whose images' ends are not its meet.
fn restate_row(body: &mut Body<f64>, face: FaceKey, side: usize, by: (f64, f64)) -> bool {
    let (he, carrier, params, a, b) = {
        let f = body.face(face).unwrap();
        let mut found = None;
        for (i, member) in f.boundary().enumerate() {
            if let BoundaryMember::Edge { edge: e, he, .. } = member {
                if i == side {
                    let c = e.certified().unwrap();
                    let row = body.pcurve(he).unwrap();
                    let (t0, t1) = c.params();
                    found = Some((
                        he,
                        c.stored_carrier().clone(),
                        (t0, t1),
                        row.pcurve().eval(t0),
                        row.pcurve().eval(t1),
                    ));
                }
            }
        }
        match found {
            Some(f) => f,
            None => return false,
        }
    };
    let image = Pcurve::General(Arc::new(
        geom::NurbsCurve2::new(
            KnotVector::clamped(vec![params.0, params.0, params.1, params.1], 1).unwrap(),
            vec![
                Point2::new(a.x + by.0, a.y + by.1),
                Point2::new(b.x + by.0, b.y + by.1),
            ],
            vec![1.0; 2],
        )
        .unwrap(),
    ));
    let surface = body.face(face).unwrap().surface().unwrap().clone();
    match geom_brep::PcurveCache::certify_stated_image(
        &image,
        params,
        &carrier,
        &surface,
        band(),
        Some(geom_brep::FittedLane::certified()),
    ) {
        Ok(row) => {
            body.pcurves.insert(he, row);
            true
        }
        Err(_) => false,
    }
}

fn err(e: StopError, band: geom_core::Band) -> f64 {
    match e {
        StopError::Certified(m) => m,
        StopError::Band => band.escalate(),
    }
}

fn dist_to_arc(c: &geom::Curve3<f64>, (t0, t1): (f64, f64), p: Point3<f64>) -> f64 {
    let d = |t: f64| (c.eval(t) - p).norm();
    let n = 256;
    let mut best = (f64::INFINITY, t0);
    for k in 0..=n {
        let t = t0 + (t1 - t0) * k as f64 / n as f64;
        if d(t) < best.0 {
            best = (d(t), t);
        }
    }
    let w = (t1 - t0) / n as f64;
    let (mut a, mut b) = ((best.1 - w).max(t0), (best.1 + w).min(t1));
    for _ in 0..80 {
        let (m1, m2) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
        if d(m1) < d(m2) {
            b = m2;
        } else {
            a = m1;
        }
    }
    d(0.5 * (a + b)).min(best.0)
}

/// Every reading of one face: its edges (half, curve), their errors, its
/// vertices' errors.
struct Read<'a> {
    edges: Vec<(crate::entity::HalfEdgeKey, &'a geom_brep::EdgeCurve<f64>, StopError, bool)>,
    vertices: std::collections::BTreeMap<VertexKey, StopError>,
    surface: &'a Surface<f64>,
}

fn read<'a>(body: &'a Body<f64>, face: FaceKey) -> Read<'a> {
    let f = body.face(face).unwrap();
    let surface = f.surface().unwrap();
    let on_face = |he| body.face_of_linked(he) == face;
    let mut edges = Vec::new();
    for member in f.boundary() {
        let BoundaryMember::Edge { edge: e, he, .. } = member else {
            continue;
        };
        let Some(curve) = e.certified() else { continue };
        let twice = on_face(e.record().he_plus) && on_face(e.record().he_minus);
        let error = crate::spline_stops::edge_error(body, he, curve, surface, band());
        edges.push((he, curve, error, twice));
    }
    Read {
        edges,
        vertices: crate::spline_stops::vertex_errors(body, face, surface, band()),
        surface,
    }
}

fn on_chart(surface: &Surface<f64>, p: Point2<f64>) -> Option<Point3<f64>> {
    let chart = surface.spline_chart()?;
    let (u0, u1) = chart.knot_values_u().domain();
    let (v0, v1) = chart.knot_values_v().domain();
    let periods = crate::pcurves::ChartPeriods::of(surface, band());
    let wrap = |x: f64, (a, b): (f64, f64), closed: bool| {
        if (a..=b).contains(&x) {
            Some(x)
        } else if closed {
            Some(a + (x - a).rem_euclid(b - a))
        } else if x < a - 1e-15 || x > b + 1e-15 {
            None
        } else {
            Some(x.clamp(a, b))
        }
    };
    let u = wrap(p.x, (u0, u1), periods.u().is_some())?;
    let v = wrap(p.y, (v0, v1), periods.v().is_some())?;
    Some(surface.eval(u, v))
}

/// **Claims 1 to 3 and 5, sampled**: the image of each row is within its
/// edge's error of the edge at the same parameter; every point of the
/// chain the door reads (an iso row's segment between its joints, a net's
/// image, a joint's closing segment) has a stop within its error.
#[test]
fn probe_every_point_of_the_trim_as_read_has_a_stop_within_its_error() {
    let slack = 2e-15;
    let mut worst_pointwise = (f64::NEG_INFINITY, String::new());
    let mut worst_cover = (f64::NEG_INFINITY, String::new());
    let mut worst_band = (f64::NEG_INFINITY, String::new());
    let mut tight: f64 = f64::INFINITY;
    let (mut certified, mut banded) = (0usize, 0usize);
    for (name, body, face) in cases() {
        let r = read(&body, face);
        // (1) pointwise.
        for (he, curve, e, twice) in &r.edges {
            match e {
                StopError::Certified(_) => certified += 1,
                StopError::Band => banded += 1,
            }
            let row = body.pcurve(*he).unwrap();
            let (t0, t1) = curve.params();
            let mut sup = 0.0_f64;
            for k in 0..=2000 {
                let t = t0 + (t1 - t0) * k as f64 / 2000.0;
                let p = row.pcurve().eval(t);
                let Some(s) = on_chart(r.surface, p) else { continue };
                sup = sup.max((s - curve.stored_carrier().eval(t)).norm());
            }
            if let StopError::Certified(m) = e {
                let excess = sup - m;
                if excess > worst_pointwise.0 {
                    worst_pointwise = (excess, format!("{name} twice={twice} sup {sup:e} m {m:e}"));
                }
                if sup > 1e-12 {
                    tight = tight.min(m / sup);
                }
            }
        }
        // (2) the chain as the door reads it.
        for (key, _, _) in body.proven_face(face).loops() {
            let Ok(lift) = Lift::read_past_placeholders(&body, key) else {
                continue;
            };
            let n = lift.iter().count();
            let rows: Vec<_> = lift.iter().collect();
            let mut samples: Vec<Point2<f64>> = Vec::new();
            for (i, row) in rows.iter().enumerate() {
                let (a, b) = (lift.joint_point(i), lift.exit_point(i));
                if row.coordinate_line().is_some() {
                    for k in 0..=400 {
                        let s = k as f64 / 400.0;
                        samples.push(Point2::new(a.x + (b.x - a.x) * s, a.y + (b.y - a.y) * s));
                    }
                } else {
                    let (t0, t1) = row.params();
                    for k in 0..=400 {
                        samples.push(row.image.eval(t0 + (t1 - t0) * k as f64 / 400.0));
                    }
                }
                // The closing segment into row i.
                let prev = (i + n - 1) % n;
                let from = if rows[prev].coordinate_line().is_some() {
                    lift.exit_point(prev)
                } else {
                    rows[prev].entry_exit_points().1
                };
                let to = if row.coordinate_line().is_some() {
                    a
                } else {
                    row.entry_exit_points().0
                };
                for k in 0..=20 {
                    let s = k as f64 / 20.0;
                    samples.push(Point2::new(
                        from.x + (to.x - from.x) * s,
                        from.y + (to.y - from.y) * s,
                    ));
                }
            }
            for x in samples {
                let Some(s) = on_chart(r.surface, x) else { continue };
                let mut least = f64::INFINITY;
                for (_, curve, e, twice) in &r.edges {
                    if *twice {
                        continue;
                    }
                    let d = dist_to_arc(curve.stored_carrier(), curve.params(), s);
                    least = least.min(d - err(*e, band()));
                }
                for (v, e) in &r.vertices {
                    let at = crate::readback::vertex_point(&body, *v).unwrap();
                    least = least.min((s - at).norm() - err(*e, band()));
                }
                let all = r.edges.iter().all(|e| e.3 || matches!(e.2, StopError::Certified(_)))
                    && r.vertices.values().all(|e| matches!(e, StopError::Certified(_)));
                if all && least > worst_cover.0 {
                    worst_cover = (least, format!("{name} at {x:?}"));
                }
                if !all && least > worst_band.0 {
                    worst_band = (least, format!("{name} at {x:?}"));
                }
            }
        }
    }
    println!("PROBE edges certified {certified}, at the band {banded}");
    println!("PROBE pointwise worst excess {worst_pointwise:?}");
    println!("PROBE cover worst excess {worst_cover:?}");
    println!("PROBE cover worst excess on a face with a stop at the band {worst_band:?}");
    println!("PROBE least ratio error/sup where sup > 1e-12: {tight}");
    assert!(worst_pointwise.0 <= slack, "{worst_pointwise:?}");
    assert!(worst_cover.0 <= slack, "{worst_cover:?}");
}

fn inside_polygon(poly: &[(f64, f64)], (x, y): (f64, f64)) -> (bool, f64) {
    let n = poly.len();
    let (mut inside, mut least) = (false, f64::INFINITY);
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            inside = !inside;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let s = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        least = least.min(((x - a.0 - s * dx).powi(2) + (y - a.1 - s * dy).powi(2)).sqrt());
    }
    (inside, least)
}

fn old_region(body: &Body<f64>, face: FaceKey, u: (f64, f64), v: (f64, f64)) -> CellRegion {
    let stored = body.face(face).unwrap().surface().unwrap();
    let lifted = geom_core::scalar_map::Reads::read_brackets(stored);
    let stops: Vec<BoundaryStop> = lift_boundary(body, face, band())
        .into_iter()
        .map(|s| match s {
            BoundaryStop::Vertex(p, _) => BoundaryStop::Vertex(p, StopError::Band),
            BoundaryStop::Arc(a, _) => BoundaryStop::Arc(a, StopError::Band),
            BoundaryStop::Unreadable => BoundaryStop::Unreadable,
        })
        .collect();
    cell_region_lifted(body, face, (stored, &lifted, &stops), u, v, band())
}

/// **Claim 9 and the stake**: the parent's door (every stop at the band,
/// from this binary) against the head's over cells beside the trim; and
/// each decided cell against the polygon of the face's EDGES in space.
#[test]
fn probe_the_doors_old_and_new_against_the_edges() {
    let eps = band().zero();
    let offsets = [0.05, 0.25, 0.9, 1.5, 3.0, 6.0, 9.5, 10.5, 14.0, 16.0, 20.0, 31.0, 100.0];
    let sizes = [5e-14, 2.5e-9];
    let only = std::env::var("PROBE_CASES").unwrap_or_default();
    let mut moved_to = std::collections::BTreeMap::<String, usize>::new();
    let mut wrong: Vec<String> = Vec::new();
    let mut regress: Vec<String> = Vec::new();
    for (name, body, face) in cases() {
        if !name.contains(&only) {
            continue;
        }
        println!("PROBE case {name}");
        let poly: Option<Vec<(f64, f64)>> = if name.starts_with("cube") {
            Some(vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
        } else if name.starts_with("polyA") {
            Some(POLY_A.to_vec())
        } else if name.starts_with("polyB") {
            Some(POLY_B.to_vec())
        } else {
            None
        };
        let chart_poly: Vec<(f64, f64)> = if name.starts_with("polyA") {
            POLY_A.to_vec()
        } else if name.starts_with("polyB") {
            POLY_B.to_vec()
        } else if name == "tube" {
            vec![(0.9, 0.2), (1.1, 0.2), (1.1, 0.8), (0.9, 0.8)]
        } else {
            vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        };
        let surface = body.face(face).unwrap().surface().unwrap();
        let mut stations: Vec<(f64, f64)> = Vec::new();
        let n = chart_poly.len();
        for i in 0..n {
            let (a, b) = (chart_poly[i], chart_poly[(i + 1) % n]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = (dx * dx + dy * dy).sqrt();
            let (nx, ny) = (-dy / len, dx / len);
            for f in [3e-9, 0.37, 0.91] {
                for d in offsets {
                    for sign in [1.0, -1.0] {
                        let d = sign * d * eps;
                        stations.push((a.0 + f * dx + nx * d, a.1 + f * dy + ny * d));
                    }
                }
            }
        }
        for (cu, cv) in stations {
            let wrap = |x: f64| if name == "tube" { x.rem_euclid(1.0) } else { x };
            let cu = wrap(cu);
            if !(0.0..=1.0).contains(&cu) || !(0.0..=1.0).contains(&cv) {
                continue;
            }
            for h in sizes {
                let u = ((cu - h).max(0.0), (cu + h).min(1.0));
                let v = ((cv - h).max(0.0), (cv + h).min(1.0));
                let new = cell_region(&body, face, u, v, band());
                let old = old_region(&body, face, u, v);
                *moved_to.entry(format!("{old:?} -> {new:?}")).or_default() += 1;
                if old != CellRegion::Undecided && new != old {
                    regress.push(format!("{name} ({cu}, {cv}) h {h:e}: {old:?} -> {new:?}"));
                }
                let Some(poly) = &poly else { continue };
                if new == CellRegion::Undecided {
                    continue;
                }
                // Every corner and the centre of the patch, in space.
                for (pu, pv) in [
                    (u.0, v.0),
                    (u.1, v.0),
                    (u.0, v.1),
                    (u.1, v.1),
                    (0.5 * (u.0 + u.1), 0.5 * (v.0 + v.1)),
                ] {
                    let s = surface.eval(pu, pv);
                    let (inside, least) = inside_polygon(poly, (s.x, s.y));
                    if least < 1e-13 {
                        continue;
                    }
                    let says = new == CellRegion::Inside;
                    if says != inside {
                        wrong.push(format!(
                            "{name} cell ({cu}, {cv}) h {h:e}: {new:?} (old {old:?}), its point \
                             ({pu}, {pv}) is {least:e} m {} the edges",
                            if inside { "inside" } else { "outside" }
                        ));
                    }
                }
            }
        }
    }
    println!("PROBE transitions {moved_to:#?}");
    println!("PROBE regressions {}: {:#?}", regress.len(), &regress[..regress.len().min(20)]);
    println!("PROBE wrong {}: {:#?}", wrong.len(), &wrong[..wrong.len().min(40)]);
    assert!(regress.is_empty() && wrong.is_empty());
}

/// A sheet on `chart` over the polygon `uv` with a strut from `uv[2]` to
/// the chart point `tip`: an edge the face uses twice.
fn spurred(
    chart: &NurbsSurface<f64>,
    uv: &[(f64, f64)],
    tip: (f64, f64),
) -> (Body<f64>, FaceKey, crate::euler::MevCreated) {
    let tol = Tol::witness();
    let at = |(u, v): (f64, f64)| chart.eval(u, v);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(uv[0]), geom_brep::FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(chart.clone())),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let side = |a: (f64, f64), b: (f64, f64)| {
        let line = EdgeCurveSpec::line_between(at(a), at(b));
        let len = line.param_end;
        let iso = a.0 == b.0 || a.1 == b.1;
        let image = if iso {
            Pcurve::iso_line_for_tests([a.0, a.1], [(b.0 - a.0) / len, (b.1 - a.1) / len]).unwrap()
        } else {
            Pcurve::General(Arc::new(
                geom::NurbsCurve2::new(
                    KnotVector::clamped(vec![0.0, 0.0, len, len], 1).unwrap(),
                    vec![Point2::new(a.0, a.1), Point2::new(b.0, b.1)],
                    vec![1.0; 2],
                )
                .unwrap(),
            ))
        };
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, image),
            ..line
        }
    };
    let first = body
        .mev(MevSite::Lone { r#loop: seed.r#loop }, at(uv[1]), side(uv[0], uv[1]), tol)
        .unwrap();
    let mut made = vec![first];
    for k in 2..uv.len() {
        let last = made[made.len() - 1];
        made.push(
            body.mev(
                MevSite::Fan {
                    he1: last.he_minus,
                    he2: last.he_minus,
                },
                at(uv[k]),
                side(uv[k - 1], uv[k]),
                tol,
            )
            .unwrap(),
        );
    }
    let (last, before) = (made[made.len() - 1], made[made.len() - 2]);
    let owner = body.get_loop(seed.r#loop).unwrap().face;
    let he = body.find_half_edge(owner, last.vertex, before.vertex).unwrap();
    let face = body
        .mef(
            MefSite::Chords {
                he1: he,
                he2: first.he_plus,
            },
            side(uv[uv.len() - 1], uv[0]),
            FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap()
        .face;
    let corners: Vec<_> = made.iter().map(|m| m.vertex).collect();
    let from = corners[1];
    let he = [corners[2], corners[0]]
        .into_iter()
        .find_map(|to| body.find_half_edge(face, from, to))
        .unwrap();
    let strut = body
        .mev(MevSite::Fan { he1: he, he2: he }, at(tip), side(uv[2], tip), tol)
        .unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    (body, face, strut)
}

/// **Claim 4, an edge the face uses twice**: a strut whose two rows are
/// each certified images of it, `delta` apart in the chart. The face lies
/// on both sides of the strut, so a cell between the two images is a cell
/// of the face.
#[test]
fn probe_a_strut_whose_two_rows_differ() {
    let eps = band().zero();
    let uv = [(0.2, 0.2), (0.8, 0.2), (0.8, 0.8), (0.2, 0.8)];
    let tip = (0.5, 0.5);
    let mut said = Vec::new();
    for (lens, s) in [(false, 0.0), (false, 0.6), (true, 0.3), (true, 0.6), (true, 0.9)] {
        let delta = s * eps;
        let (mut body, face, strut) = spurred(&flat(), &uv, tip);
        let r = 0.5_f64.sqrt();
        let (nx, ny) = (r * delta, -r * delta);
        if s > 0.0 {
            let (carrier, params) = {
                let f = body.face(face).unwrap();
                let mut found = None;
                for member in f.boundary() {
                    if let BoundaryMember::Edge { edge: e, he, .. } = member {
                        if he == strut.he_minus {
                            let c = e.certified().unwrap();
                            found = Some((c.stored_carrier().clone(), c.params()));
                        }
                    }
                }
                found.unwrap()
            };
            let len = params.1;
            let net = if lens {
                // The same ends; the middle of the image stands `delta` off.
                geom::NurbsCurve2::new(
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, len, len, len], 2).unwrap(),
                    vec![
                        Point2::new(0.8, 0.8),
                        Point2::new(
                            0.5 * (0.8 + tip.0) + 2.0 * nx,
                            0.5 * (0.8 + tip.1) + 2.0 * ny,
                        ),
                        Point2::new(tip.0, tip.1),
                    ],
                    vec![1.0; 3],
                )
            } else {
                geom::NurbsCurve2::new(
                    KnotVector::clamped(vec![0.0, 0.0, len, len], 1).unwrap(),
                    vec![
                        Point2::new(0.8 + nx, 0.8 + ny),
                        Point2::new(tip.0 + nx, tip.1 + ny),
                    ],
                    vec![1.0; 2],
                )
            };
            let image = Pcurve::General(Arc::new(net.unwrap()));
            let surface = body.face(face).unwrap().surface().unwrap().clone();
            let row = geom_brep::PcurveCache::certify_stated_image(
                &image,
                params,
                &carrier,
                &surface,
                band(),
                Some(geom_brep::FittedLane::certified()),
            );
            let row = match row {
                Ok(row) => row,
                Err(e) => {
                    said.push(format!("{s} eps: the moved row does not certify: {e:?}"));
                    continue;
                }
            };
            body.pcurves.insert(strut.he_minus, row);
        }
        let s = format!("lens {lens} {s}");
        said.push(format!(
            "{s} eps: validate {:?}, validate_pcurves {:?}",
            crate::validate::validate(&body).map_err(|e| e.len()),
            crate::pcurves::validate_pcurves(&body, band()).len()
        ));
        let stops = lift_boundary(&body, face, band());
        let errors: Vec<String> = stops
            .iter()
            .map(|st| match st {
                BoundaryStop::Arc(_, e) => format!("arc {e:?}"),
                BoundaryStop::Vertex(_, e) => format!("vertex {e:?}"),
                BoundaryStop::Unreadable => "unreadable".into(),
            })
            .collect();
        said.push(format!("{s} eps: stops {errors:?}"));
        for along in [0.5] {
            for across in [-2.0, -0.5, 0.1, 0.25, 0.5, 0.75, 0.9, 1.5, 3.0] {
                let base = (0.8 + (tip.0 - 0.8) * along, 0.8 + (tip.1 - 0.8) * along);
                let (cu, cv) = (base.0 + nx * across, base.1 + ny * across);
                let h = 5e-14;
                let (u, v) = ((cu - h, cu + h), (cv - h, cv + h));
                let new = cell_region(&body, face, u, v, band());
                let old = old_region(&body, face, u, v);
                said.push(format!(
                    "{s} eps, {along} along, {across} of the gap across: new {new:?}, old {old:?}"
                ));
            }
        }
    }
    println!("PROBE strut {said:#?}");
    assert!(
        !said.iter().any(|l| l.contains("new Outside")),
        "a cell of the face between a strut's two images reads Outside"
    );
}

/// **Claim 10**: the reading's cost on a face of many net-image edges.
#[test]
fn probe_cost_of_a_face_of_many_edges() {
    for n in [8usize, 32, 96] {
        let uv: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                let a = std::f64::consts::TAU * k as f64 / n as f64;
                (0.5 + 0.3 * a.cos(), 0.5 + 0.3 * a.sin())
            })
            .collect();
        let (body, face) = flat_sheet(&uv);
        let t = std::time::Instant::now();
        let stops = lift_boundary(&body, face, band());
        let took = t.elapsed();
        let certified = stops
            .iter()
            .filter(|s| {
                matches!(
                    s,
                    BoundaryStop::Arc(_, StopError::Certified(_))
                        | BoundaryStop::Vertex(_, StopError::Certified(_))
                )
            })
            .count();
        let t = std::time::Instant::now();
        let surface = body.face(face).unwrap().surface().unwrap();
        let _ = crate::spline_stops::vertex_errors(&body, face, surface, band());
        let vertices = t.elapsed();
        println!(
            "PROBE cost: {n} edges: lift_boundary {took:?} ({certified} of {} certified), \
             vertex_errors alone {vertices:?}",
            stops.len()
        );
    }
}

/// The `side`th edge's iso row on `face` restated on the line `by` beside it.
fn restate_iso(
    body: &mut Body<f64>,
    face: FaceKey,
    side: usize,
    by: (f64, f64),
    on: (Option<f64>, Option<f64>),
) -> bool {
    let (he, carrier, params, a, b) = {
        let f = body.face(face).unwrap();
        let mut found = None;
        for (i, member) in f.boundary().enumerate() {
            if let BoundaryMember::Edge { edge: e, he, .. } = member {
                if i == side {
                    let c = e.certified().unwrap();
                    let row = body.pcurve(he).unwrap();
                    let (t0, t1) = c.params();
                    found = Some((
                        he,
                        c.stored_carrier().clone(),
                        (t0, t1),
                        row.pcurve().eval(t0),
                        row.pcurve().eval(t1),
                    ));
                }
            }
        }
        found.unwrap()
    };
    let held = |x: Option<f64>, p: f64, q: f64| x.is_none_or(|x| p == x && q == x);
    if !(held(on.0, a.x, b.x) && held(on.1, a.y, b.y)) {
        return false;
    }
    let len = params.1 - params.0;
    let dir = [(b.x - a.x) / len, (b.y - a.y) / len];
    let p0 = [a.x + by.0 - dir[0] * params.0, a.y + by.1 - dir[1] * params.0];
    let Some(image) = Pcurve::iso_line_for_tests(p0, dir) else {
        return false;
    };
    let surface = body.face(face).unwrap().surface().unwrap().clone();
    match geom_brep::PcurveCache::certify_stated_image(
        &image,
        params,
        &carrier,
        &surface,
        band(),
        Some(geom_brep::FittedLane::certified()),
    ) {
        Ok(row) => {
            body.pcurves.insert(he, row);
            true
        }
        Err(e) => {
            println!("PROBE restate_iso refused: {e:?}");
            false
        }
    }
}
