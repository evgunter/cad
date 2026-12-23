//! PROBE (second review): not for merge.
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec};
use geom_core::scalar_map::Reads as _;
use geom_core::spline::KnotVector;
use geom_core::{Interval, Point2, Point3, Tol, Vec3};

use super::rows::*;
use crate::spline_region::rows::{round, seeded};
use crate::cell_region::{BoundaryStop, CellRegion, StopError, cell_region_lifted, lift_boundary};
use crate::euler::MevSite;
use crate::pcurves::Lift;
use crate::{Body, FaceKey};

fn shard() -> (usize, usize) {
    std::env::var("SHARD").ok().and_then(|v| {
        let (a, b) = v.split_once('/')?;
        Some((a.parse().ok()?, b.parse().ok()?))
    }).unwrap_or((0, 1))
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

/// The reading now, and main's: every stop at the band, no `Twice`.
struct Doors {
    stored: Surface<f64>,
    lifted: Surface<Interval>,
    now: Vec<BoundaryStop>,
    old: Vec<BoundaryStop>,
}
impl Doors {
    fn of(body: &Body<f64>, face: FaceKey) -> Self {
        let stored = body.face(face).unwrap().surface().unwrap().clone();
        let now = lift_boundary(body, face, band());
        let old = now
            .iter()
            .filter_map(|s| match s {
                BoundaryStop::Vertex(p, _) => Some(BoundaryStop::Vertex(*p, StopError::Band)),
                BoundaryStop::Arc(a, _) => Some(BoundaryStop::Arc(a.clone(), StopError::Band)),
                BoundaryStop::Unreadable => Some(BoundaryStop::Unreadable),
            })
            .collect();
        let lifted = stored.read_brackets();
        Self { stored, lifted, now, old }
    }
    fn at(&self, body: &Body<f64>, face: FaceKey, u: (f64, f64), v: (f64, f64)) -> [CellRegion; 2] {
        [&self.old, &self.now].map(|b| {
            cell_region_lifted(body, face, (&self.stored, &self.lifted, b), u, v, band())
        })
    }
}

/// Two flat sheets creased along `u = 1/2`, each at `alpha` from the
/// plane `z = 0`, both running to `+x`: a metre a unit of `u` and of `v`.
fn crease(alpha: f64) -> NurbsSurface<f64> {
    let (c, s) = (0.5 * alpha.cos(), 0.5 * alpha.sin());
    let control = [(c, s), (0.0, 0.0), (c, -s)]
        .into_iter()
        .flat_map(|(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
        .collect();
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 6],
    )
    .unwrap()
}

/// The sheet across the crease with a strut that leaves the crease by
/// `s` metres at its middle and comes back to it, its two rows one on
/// each sheet. `mid` puts the edge midway between the sheets.
fn creased(alpha: f64, s: f64, mid: bool) -> (Body<f64>, FaceKey, [crate::entity::HalfEdgeKey; 2]) {
    let uv = [(0.2, 0.8), (0.2, 0.2), (0.5, 0.2), (0.8, 0.2), (0.8, 0.8), (0.5, 0.8)];
    let tip = (0.5, 0.5);
    let chart = crease(alpha);
    let to = chart.eval(tip.0, tip.1);
    let (mut body, face, lone) = seeded(chart.clone(), uv[0]);
    let (_, along) = round(&mut body, face, &[&uv[..], &uv[..1]].concat(), MevSite::Lone { r#loop: lone }, side);
    let on = |side: f64| [(0.5, 0.2), (0.5 - side * 2.0 * s, 0.35), tip];
    let image = net::<f64>(&on(1.0), 1.0);
    let bow = if mid {
        Point3::new(2.0 * s * alpha.cos(), 0.35, 0.0)
    } else {
        chart.eval(0.5 - 2.0 * s, 0.35)
    };
    let carrier = NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        vec![chart.eval(0.5, 0.2), bow, to],
        vec![1.0; 3],
    )
    .unwrap();
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(
            body.get_face(face).unwrap().surface,
            image,
        ),
        carrier: Curve3::Nurbs(Arc::new(carrier)),
        param_start: 0.0,
        param_end: 1.0,
    };
    let from = MevSite::Fan { he1: along[2].he_plus, he2: along[2].he_plus };
    let made = body.mev(from, to, spec, Tol::witness()).unwrap();
    crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
    let strut = [made.he_plus, made.he_minus];
    restate(&mut body, face, strut[0], &net::<f64>(&on(1.0), 1.0), None);
    restate(&mut body, face, strut[1], &net::<f64>(&on(-1.0), 1.0), None);
    (body, face, strut)
}

#[test]
fn creased_strut() {
    let eps = band().zero();
    for mid in [false, true] {
        for deg in [2.0_f64, 3.0, 5.0, 8.0, 12.0, 14.0, 16.0, 20.0, 30.0, 45.0] {
            let alpha = deg.to_radians();
            let k = if mid { alpha.sin() } else { 2.0 * alpha.sin() };
            for m in [0.3, 0.6, 0.9] {
                let s = m * eps / k;
                let (body, face, _) = creased(alpha, s, mid);
                crate::validate::validate(&body).unwrap();
                let bad = crate::pcurves::validate_pcurves(&body, band()).len();
                let twice = 0;
                let doors = Doors::of(&body, face);
                let h = 5e-14;
                let mut got = Vec::new();
                for x in [-0.5, -0.25, 0.0, 0.25, 0.5] {
                    let u = 0.5 + x * s;
                    got.push(doors.at(&body, face, (u - h, u + h), (0.35 - h, 0.35 + h)));
                }
                // well off the strut, on either sheet: in the face
                let far = doors.at(&body, face, (0.6, 0.6 + h), (0.35 - h, 0.35 + h));
                let n = |k: usize, r| got.iter().filter(|g| g[k] == r).count();
                println!(
                    "half angle {deg:>4}, mid {mid}, m {m}e: s {:.2}e, bad rows {bad}, Out main {} now {} In main {} now {} far {far:?} twice {twice:?}",
                    s / eps,
                    n(0, CellRegion::Outside),
                    n(1, CellRegion::Outside),
                    n(0, CellRegion::Inside),
                    n(1, CellRegion::Inside),
                );
            }
        }
    }
}

/// A closed chart whose two ends part away from the face.
#[test]
fn a_seam_parted_beyond_the_face() {
    let eps = band().zero();
    let across = [(0.9, 0.2), (1.0, 0.2), (1.1, 0.2), (1.1, 0.8), (1.0, 0.8), (0.9, 0.8)];
    for (what, which) in [("all along", 2usize), ("one end", 1)] {
        for s in [0.0, 1e-3, 0.01, 0.1, 0.3, 0.5, 0.9, 0.99] {
            let tube = crate::spline_region::rows::square_tube();
            let made = crate::spline_region::rows::sheet(&tube, &across);
            let (body, face) = moved(made, |k| {
                [0.0, if k < 2 && (which == 2 || k == 1) { s * eps } else { 0.0 }, 0.0]
            });
            let bad = crate::pcurves::validate_pcurves(&body, band()).len();
            let doors = Doors::of(&body, face);
            let at = |u: f64| doors.at(&body, face, (u - 1e-3, u + 1e-3), (0.49, 0.51));
            println!(
                "{what} {s}e bad {bad}: u .95 {:?} u .05 {:?} u .5 {:?} errors {:?}",
                at(0.95), at(0.05), at(0.5), errors(&body, face)[1]
            );
        }
    }
}

/// Every vertex's error over its joint's segments and meet, by samples.
fn joints_hold(what: &str, body: &Body<f64>, face: FaceKey) -> usize {
    let surface = body.face(face).unwrap().surface().unwrap();
    let held = super::vertex_errors(body, face, surface, band());
    let chart = surface.spline_chart().unwrap();
    let ((u0, u1), (v0, v1)) = (chart.knot_values_u().domain(), chart.knot_values_v().domain());
    let mut read = 0;
    for (key, _, _) in body.proven_face(face).loops() {
        let Ok(lift) = Lift::read_past_placeholders(body, key) else { continue };
        for (i, row) in lift.iter().enumerate() {
            let v = body.get_half_edge(row.half_edge).unwrap().start;
            let at = crate::readback::vertex_point(body, v).unwrap();
            let Some(StopError::Certified(m)) = held.get(&v) else { continue };
            let j = lift.joint_reading(i, false);
            for (a, b) in [(1, 0), (0, 2), (1, 2)] {
                for k in 0..=8 {
                    let p = j[a] + (j[b] - j[a]) * (f64::from(k) / 8.0);
                    let wrap = |x: f64, lo: f64, hi: f64| {
                        if x > hi { x - (hi - lo) } else if x < lo { x + (hi - lo) } else { x }
                    };
                    let q = surface.eval(wrap(p.x, u0, u1), wrap(p.y, v0, v1));
                    let d = (q - at).norm();
                    assert!(d <= m + 2e-15, "{what}: joint {i}: {d:e} over {m:e}");
                    read += 1;
                }
            }
        }
    }
    read
}

/// Main's reading against this one over bodies and random cells, and each
/// verdict against the chart truth where the case has one.
#[test]
fn doors_compared() {
    let eps = band().zero();
    let mut r = Rng(0x9e3779b97f4a7c15);
    let across = [(0.9, 0.2), (1.0, 0.2), (1.1, 0.2), (1.1, 0.8), (1.0, 0.8), (0.9, 0.8)];
    let bent = |a: f64| {
        let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let g = [0.0, 0.5, 1.0];
        let c = (0..9)
            .map(|k| Point3::new(g[k / 3], g[k % 3], 1.0 + if k == 4 { a } else { 0.0 }))
            .collect();
        let w = (0..9).map(|k| if k == 4 { 2.0 } else { 1.0 }).collect();
        NurbsSurface::new(k(), k(), c, w).unwrap()
    };
    let cube_of = |n| crate::test_support_fixtures::cube_topped_by(n);
    type Case = (String, Body<f64>, FaceKey, (f64, f64, f64, f64), Vec<f64>);
    let mut cases: Vec<Case> = Vec::new();
    let unit = (0.0, 1.0, 0.0, 1.0);
    let sq = (0.2, 0.8, 0.2, 0.8);
    for (name, (b, f), rect) in [
        ("cube", cube(false), unit),
        ("cube turned", cube(true), unit),
        ("dome", crate::test_support_fixtures::domed_cube(), unit),
        ("rational bump", cube_of(bent(0.7)), unit),
        ("square", crate::spline_region::rows::sheet(&flat(), &SQUARE), sq),
        ("across", crate::spline_region::rows::sheet(&crate::spline_region::rows::square_tube(), &across), (0.9, 1.1, 0.2, 0.8)),
        ("seamed", seamed_tube(), (-9.0, 9.0, 0.2, 0.8)),
        ("strut", { let (b, f, _) = strutted(&SQUARE, TIP); (b, f) }, sq),
    ] {
        for (how, dir) in [("", 3usize), ("+u", 0), ("+v", 1), ("+n", 2)] {
            for s in [0.05, 0.5, 0.9, 3.0, 15.0] {
                if dir == 3 && s != 0.05 { continue }
                let mut by = [0.0; 3];
                if dir < 3 { by[dir] = s * eps }
                let (b2, f2) = if dir == 3 { (b.clone(), f) } else { moved((b.clone(), f), |_| by) };
                cases.push((format!("{name}{how} {}", if dir == 3 { 0.0 } else { s }), b2, f2, rect, vec![]));
            }
        }
    }
    let (mine, of) = shard();
    for (_, (what, body, face, (a0, a1, b0, b1), _)) in cases.iter().enumerate().filter(|(i, _)| i % of == mine) {
        if !what.starts_with(&std::env::var("ONLY").unwrap_or_default()) { continue }
        let doors = Doors::of(body, *face);
        let joints = joints_hold(what, body, *face);
        let mut moves = std::collections::BTreeMap::new();
        let mut wrong = 0;
        for _ in 0..100 {
            let off = 10f64.powf(r.within(-12.0, -6.5)) * if r.next() < 0.5 { 1.0 } else { -1.0 };
            let size = 10f64.powf(r.within(-13.5, -7.5));
            let along = r.next();
            let side = (r.next() * 4.0) as usize;
            let (pa, pb) = (a0.max(0.0), a1.min(2.0));
            let (u, v) = match side {
                0 => (a0 + off, b0 + along * (b1 - b0)),
                1 => (a1 + off, b0 + along * (b1 - b0)),
                2 => (pa + along * (pb - pa), b0 + off),
                _ => (pa + along * (pb - pa), b1 + off),
            };
            let period = if *a1 != 1.0 && *a1 != 0.8 { 1.0 } else { 0.0 };
            let (uu, vv) = (if period > 0.0 { u - u.floor() } else { u }, v);
            let (cu, cv) = ((uu - size, uu + size), (vv - size, vv + size));
            if cu.0 < 0.0 || cu.1 > 1.0 || cv.0 < 0.0 || cv.1 > 1.0 { continue }
            let [old, now] = doors.at(body, *face, cu, cv);
            *moves.entry(format!("{old:?}->{now:?}")).or_insert(0usize) += 1;
            // The trim as read is the chart rectangle.
            let turn = *a0 < 0.0;
            let inside = (turn || u - size > *a0 && u + size < *a1) && v - size > *b0 && v + size < *b1;
            let outside = (!turn && (u + size < *a0 || u - size > *a1)) || v + size < *b0 || v - size > *b1;
            if (now == CellRegion::Inside && !inside) || (now == CellRegion::Outside && !outside) {
                wrong += 1;
            }
        }
        println!("{what}: wrong {wrong} joints {joints} {moves:?}");
        assert_eq!(wrong, 0, "{what}");
    }
}

/// Corners restated at random beside their edges: the joints hold.
#[test]
fn random_joints_hold() {
    let eps = band().zero();
    let mut r = Rng(77 + 1000 * shard().0 as u64);
    let (mut read, mut wrong, mut decided) = (0, 0, 0);
    for _ in 0..10 {
        let (mut body, face) = crate::spline_region::rows::sheet(&flat(), &SQUARE);
        let halves = halves(&body, face);
        // each side's own offset in the chart, at its two ends
        let mut offs = Vec::new();
        for (he, [a, b]) in &halves {
            let (a, b) = (*a, *b);
            let flat_v = (a.y - b.y).abs() < 1e-9;
            let (p, q) = (r.within(-0.6, 0.6) * eps, r.within(-0.6, 0.6) * eps);
            if r.next() < 0.5 {
                let by = if flat_v { (0.0, p) } else { (p, 0.0) };
                restate(&mut body, face, *he, &iso_beside([a, b], by), None);
                offs.push(p.abs());
            } else {
                let to = |x: Point2<f64>, by: f64| if flat_v { (x.x, x.y + by) } else { (x.x + by, x.y) };
                restate(&mut body, face, *he, &net::<f64>(&[to(a, p), to(b, q)], (b - a).norm()), None);
                offs.push(p.abs().max(q.abs()));
            }
        }
        read += joints_hold("random", &body, face);
        let doors = Doors::of(&body, face);
        for _ in 0..60 {
            let c = SQUARE[(r.next() * 4.0) as usize];
            let (u, v) = (c.0 + r.within(-6.0, 6.0) * eps, c.1 + r.within(-6.0, 6.0) * eps);
            let h = 1e-13;
            let now = doors.at(&body, face, (u - h, u + h), (v - h, v + h))[1];
            // The square itself, less a collar as wide as the rows' offsets.
            let d = 0.61 * eps;
            let inside = u > 0.2 - d && u < 0.8 + d && v > 0.2 - d && v < 0.8 + d;
            let surely = u > 0.2 + d && u < 0.8 - d && v > 0.2 + d && v < 0.8 - d;
            if now != CellRegion::Undecided { decided += 1 }
            if (now == CellRegion::Inside && !inside) || (now == CellRegion::Outside && surely) {
                wrong += 1;
            }
        }
    }
    println!("joint samples {read}, decided {decided}, wrong {wrong}");
    assert_eq!(wrong, 0);
}

/// Placed past the band, the door's zero is past it too: a station of a
/// sheet the face does not use, beside the sheet it does.
#[test]
fn past_the_band_a_foot_on_another_sheet() {
    let eps = band().zero();
    let chart = crease(2.0_f64.to_radians());
    let u0 = 0.5 + 50.0 * eps;
    let uv = [(u0, 0.8), (u0, 0.2), (0.7, 0.2), (0.9, 0.2), (0.9, 0.8)];
    let tip = (0.7, 0.5);
    for s in [0.0, 12.0, 15.0, 20.0] {
        let (mut body, face, strut) = strutted_on(chart.clone(), &uv, tip);
        let ends = [uv[2], tip].map(|(u, v)| Point2::new(u, v));
        for he in strut {
            restate(&mut body, face, he, &iso_beside(ends, (0.0, 0.0)), None);
        }
        let (body, face) = moved((body, face), |_| [0.0, s * eps, 0.0]);
        let doors = Doors::of(&body, face);
        let h = 5e-14;
        for w in [100.0, 150.0, 180.0, 200.0, 260.0] {
            let u = 0.5 - w * eps;
            let apart = 2.0 * w * 2.0_f64.to_radians().sin();
            println!(
                "moved {s}e, {w}e from the crease on the unused sheet, sheets {apart:.1}e apart: {:?}",
                doors.at(&body, face, (u - h, u + h), (0.5 - h, 0.5 + h))
            );
        }
    }
}

/// Even-odd and the distance to a polygon in a plane chart.
fn truth(poly: &[[f64; 2]], q: [f64; 2]) -> (bool, f64) {
    let (mut inside, mut d) = (false, f64::INFINITY);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] >= q[1]) != (b[1] >= q[1]) {
            let x = a[0] + (b[0] - a[0]) * (q[1] - a[1]) / (b[1] - a[1]);
            if x > q[0] { inside = !inside }
        }
        let (e, w) = ([b[0] - a[0], b[1] - a[1]], [q[0] - a[0], q[1] - a[1]]);
        let l = e[0] * e[0] + e[1] * e[1];
        let t = if l > 0.0 { ((w[0] * e[0] + w[1] * e[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
        d = d.min((w[0] - t * e[0]).hypot(w[1] - t * e[1]));
    }
    (inside, d)
}

/// The flat net as `size` metres a side from `at` in x, y and z.
fn plate(size: f64, at: f64) -> NurbsSurface<f64> {
    let n = flat();
    let c = n.control().iter().map(|p| Point3::new(at + size * p.x, at + size * p.y, at)).collect();
    NurbsSurface::new(n.knot_values_u().clone(), n.knot_values_v().clone(), c, vec![1.0; 9]).unwrap()
}

/// Sides restated beside their edges as rows, nets and admitted fits, on a
/// small plate, a large one and one far out: every verdict near a corner
/// or a side against the exact polygon of the trim as read.
#[test]
fn verdicts_against_the_trim_as_read() {
    let eps = band().zero();
    let mut r = Rng(4242 + 7919 * shard().0 as u64);
    for (what, size, at) in [("unit", 1.0, 0.0), ("large", 900.0, 0.0), ("far", 10.0, 980.0), ("large far", 900.0, 90.0)] {
        let (mut wrong, mut decided, mut near, mut undecided, mut none) = (0, 0, 0, 0, 0);
        let mut least = f64::INFINITY;
        let mut kinds = [0usize; 4];
        for _ in 0..12 {
            let (mut body, face) = crate::spline_region::rows::sheet(&plate(size, at), &SQUARE);
            for (he, [a, b]) in halves(&body, face) {
                let level = (a.y - b.y).abs() < 1e-9;
                let e = eps / size;
                let (p, q) = (r.within(-0.6, 0.6) * e, r.within(-0.6, 0.6) * e);
                let to = |x: Point2<f64>, by: f64| if level { (x.x, x.y + by) } else { (x.x + by, x.y) };
                let along = (b - a).norm() * size;
                let pick = (r.next() * 4.0) as usize;
                let edge = body.get_half_edge(he).unwrap().edge;
                let curve = body.edge(edge).unwrap().certified().unwrap();
                let end = curve.params().1;
                kinds[pick] += 1;
                match pick {
                    0 => {
                        let l = b - a;
                        let by = to(Point2::new(0.0, 0.0), p);
                        let i = geom_brep::Pcurve::iso_line_for_tests([a.x + by.0, a.y + by.1], [l.x / along, l.y / along]);
                        restate(&mut body, face, he, &i.unwrap(), None);
                    }
                    1 | 2 => {
                        let geom_brep::Pcurve::General(n) = net::<f64>(&[to(a, p), to(b, q)], end) else { unreachable!() };
                        if pick == 1 {
                            restate(&mut body, face, he, &geom_brep::Pcurve::General(n), None);
                        } else {
                            let row = geom_brep::PcurveCache::admit_fit(
                                (*n).clone(), 0.0, end, curve.stored_carrier(),
                                body.face(face).unwrap().surface().unwrap(), band(),
                                <f64 as crate::props::AtRestPolicy>::fitted_lane().unwrap(),
                            ).unwrap();
                            body.pcurves.insert(he, row);
                        }
                    }
                    _ => {}
                }
            }
            let outer = body.get_face(face).unwrap().outer;
            let lift = Lift::read_past_placeholders(&body, outer).unwrap();
            let mut poly = Vec::new();
            for i in 0..lift.iter().count() {
                let row = lift.iter().nth(i).unwrap();
                let iso = matches!(row.image.stored_form(), geom_brep::Pcurve::IsoLine { .. });
                let (own, exit) = row.entry_exit_points();
                let (s, t) = if iso { (lift.joint_point(i), lift.exit_point(i)) } else { (own, exit) };
                poly.push([s.x, s.y]);
                poly.push([t.x, t.y]);
            }
            let doors = Doors::of(&body, face);
            if doors.now.iter().any(|s| matches!(s, BoundaryStop::Arc(_, StopError::Band) | BoundaryStop::Vertex(_, StopError::Band))) { none += 1 }
            for _ in 0..60 {
                let c = SQUARE[(r.next() * 4.0) as usize];
                let reach = 10f64.powf(r.within(-3.0, 1.0)) * eps / size;
                let (mut u, mut v) = (c.0 + r.within(-1.0, 1.0) * reach, c.1 + r.within(-1.0, 1.0) * reach);
                if r.next() < 0.5 { if r.next() < 0.5 { u = r.within(0.25, 0.75) } else { v = r.within(0.25, 0.75) } }
                let h = 10f64.powf(r.within(-3.5, 0.0)) * reach;
                let now = doors.at(&body, face, (u - h, u + h), (v - h, v + h))[1];
                let (inside, d) = truth(&poly, [u, v]);
                match now {
                    CellRegion::Undecided => undecided += 1,
                    _ => {
                        decided += 1;
                        if d * size < eps { near += 1 }
                        least = least.min(d * size);
                        // The whole cell has the station's side.
                        if (now == CellRegion::Inside) != inside || d < h * (1.0 - 1e-9) { wrong += 1 }
                    }
                }
            }
        }
        println!("{what}: decided {decided} (within e of the trim {near}, nearest {least:.2e} m), undecided {undecided}, bodies with a banded stop {none}, rows iso/net/fit/minted {kinds:?}, wrong {wrong}");
        assert_eq!(wrong, 0, "{what}");
    }
}
