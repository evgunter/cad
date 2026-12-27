//! Review rows for PR 11325: a donut less a coin, the two circles that its two
//! torus faces share moved on the torus so that neither the pinch check nor
//! `TorusFaceOutsideItsLoops` speaks of the faces with their bits turned.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::f64::consts::PI;

use geom::Surface;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::construction::Construct;
use topo::{Body, FaceKey, ValidationError};

const MAJOR: f64 = 1.5;
const MINOR: f64 = 0.5;

fn less(a: &Body<f64>, b: Body<f64>, tol: Tol) -> Result<Body<f64>, String> {
    let f = |b: Body<f64>| topo::finish(topo::Built::of(b), tol).map_err(|e| format!("{e:?}"));
    let cut = topo::subtract(&f(a.clone())?, &f(b)?, tol).map_err(|e| format!("{e:?}"))?;
    Ok(cut.body().ok_or("empty")?.body.clone().into_body())
}

fn torus_faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| matches!(body.face_surface(f), Ok(Surface::Torus { .. })))
        .collect()
}

/// `body` with the material on its other side everywhere but at its torus
/// faces.
fn turned(body: &Body<f64>, tol: Tol) -> Body<f64> {
    torus_faces(body)
        .into_iter()
        .fold(body.revert().unwrap(), |b, f| {
            b.flipped_face_sense_for_tests(f, tol).unwrap()
        })
}

fn az(p: Point3<f64>) -> f64 {
    (-p.z).atan2(p.x)
}

fn point_of(b: &Body<f64>, v: topo::VertexKey) -> Point3<f64> {
    *b.get_point(b.get_vertex(v).unwrap().point).unwrap()
}

/// The edge of the circle at the top of the tube that holds the azimuth `u`,
/// split there: the vertex.
fn split_at(b: &mut Body<f64>, u: f64, high: f64, tol: Tol) -> Result<topo::VertexKey, String> {
    let edges: Vec<_> = b.edges().map(|(e, _)| e).collect();
    for e in edges {
        let Some(c) = b
            .get_curve_geom(b.get_edge(e).unwrap().curve)
            .and_then(topo::null::CurveGeom::certified)
        else {
            continue;
        };
        let (t0, t1) = c.params();
        let at = |t: f64| c.carrier().eval(t);
        let mid = at(0.5 * (t0 + t1));
        if (at(t0).y - high).abs() > 1e-9 || (mid.y - high).abs() > 1e-9 {
            continue;
        }
        let off = |t: f64| (az(at(t)) - u).sin().atan2((az(at(t)) - u).cos());
        let n = 720;
        for i in 0..n {
            let (mut a, mut z) = (
                t0 + (t1 - t0) * f64::from(i) / f64::from(n),
                t0 + (t1 - t0) * f64::from(i + 1) / f64::from(n),
            );
            if off(a) * off(z) > 0.0 || off(a).abs() > 1.0 {
                continue;
            }
            for _ in 0..60 {
                let m = 0.5 * (a + z);
                if off(a) * off(m) <= 0.0 { z = m } else { a = m }
            }
            return Ok(b
                .split_edge(e, 0.5 * (a + z), tol)
                .map_err(|e| format!("split {e:?}"))?
                .vertex);
        }
    }
    Err(format!("no top at {u}"))
}

fn leaving(b: &Body<f64>, v: topo::VertexKey, f: FaceKey) -> Result<topo::HalfEdgeKey, String> {
    let out: Vec<_> = b
        .half_edges()
        .filter(|&(he, r)| r.start == v && b.face_of_half_edge(he) == Some(f))
        .map(|(he, _)| he)
        .collect();
    if out.len() == 1 {
        Ok(out[0])
    } else {
        Err(format!("{} leave", out.len()))
    }
}

/// `b`, a donut less a coin at the azimuth `u0`, with the circle at the top of
/// its tube ended on the coin's rim at the tube angle `v` on one side alone: it
/// leaves the old circle at the azimuth `u1` along the meridian, and runs the
/// parallel at `v` back to the rim. The body is the same solid.
fn stagger(
    mut b: Body<f64>,
    (u0, u1, v): (f64, f64, f64),
    pick: usize,
    tol: Tol,
) -> Result<Body<f64>, String> {
    use topo::construction::{FaceSurface, MefSite, MevSite};
    let up = Vec3::new(0.0, 1.0, 0.0);
    let sgn = v.signum();
    let radial = |u: f64| Vec3::new(u.cos(), 0.0, -u.sin());
    let turn = |centre: Vec3<f64>, axis: Vec3<f64>, r: f64, from: Vec3<f64>, by: f64| {
        let c = geom::Curve3::circle(
            Point3::origin() + centre,
            axis * by.signum(),
            geom_core::Size::fixture(r),
            from,
        );
        geom_brep::EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(c), 0.0, by.abs())
            .unwrap()
    };
    let at = |u: f64, v: f64| {
        Point3::origin() + radial(u) * (MAJOR + MINOR * v.cos()) + up * (MINOR * v.sin())
    };
    let v2 = split_at(&mut b, u1, sgn * MINOR, tol)?;
    let on = torus_faces(&b);
    let beside = |b: &Body<f64>, he| b.face_of_half_edge(he).filter(|f| on.contains(f));
    // The top edge between the rim and there.
    let arc = b
        .edges()
        .filter(|(_, e)| beside(&b, e.he_plus).is_some() && beside(&b, e.he_minus).is_some())
        .find(|(_, e)| {
            let c = b
                .get_curve_geom(e.curve)
                .and_then(topo::null::CurveGeom::certified)
                .unwrap();
            let (t0, t1) = c.params();
            let mid = c.carrier().eval(0.5 * (t0 + t1));
            (az(mid) - 0.5 * (u0 + u1)).abs() < 1e-6 && (mid.y - sgn * MINOR).abs() < 1e-6
        })
        .map(|(_, e)| (e.he_plus, e.he_minus))
        .ok_or("no arc")?;
    // The rim's edges through the point at `v`: one on each side.
    let w = at(u0, v);
    let mut rims = Vec::new();
    for (k, e) in b.edges() {
        if beside(&b, e.he_plus).is_some() == beside(&b, e.he_minus).is_some() {
            continue;
        }
        let c = b
            .get_curve_geom(e.curve)
            .and_then(topo::null::CurveGeom::certified)
            .unwrap();
        let (t0, t1) = c.params();
        let near = (1..4000)
            .map(|i| t0 + (t1 - t0) * f64::from(i) / 4000.0)
            .min_by(|a, b| {
                (c.carrier().eval(*a) - w)
                    .norm()
                    .total_cmp(&(c.carrier().eval(*b) - w).norm())
            })
            .unwrap();
        let mut h = (t1 - t0) / 4000.0;
        let mut t = near;
        for _ in 0..200 {
            let d = |t: f64| (c.carrier().eval(t) - w).norm();
            if d(t + h) < d(t) {
                t += h
            } else if d(t - h) < d(t) {
                t -= h
            } else {
                h *= 0.5
            }
        }
        // The side of the rim that the new edge is on.
        let (he, ahead) = if beside(&b, e.he_plus).is_some() {
            (e.he_plus, 1.0)
        } else {
            (e.he_minus, -1.0)
        };
        let face = beside(&b, he).unwrap();
        let normal = radial(u0) * v.cos() + up * v.sin();
        let normal = if b.get_face(face).unwrap().sense.same_sense() {
            normal
        } else {
            -normal
        };
        let left = normal.cross(c.carrier().deriv(t) * ahead);
        let along = up.cross(radial(u0)) * (u1 - u0).signum();
        if left.dot(along) < 0.0 {
            continue;
        }
        if (c.carrier().eval(t) - w).norm() < 1e-7 {
            rims.push((k, t));
        }
    }
    let &(k, t) = rims.get(pick).ok_or("no rim edge")?;
    let vw = b
        .split_edge(k, t, tol)
        .map_err(|e| format!("split {e:?}"))?
        .vertex;
    let into = on
        .iter()
        .copied()
        .find(|&f| leaving(&b, vw, f).is_ok())
        .ok_or("no face at it")?;
    let side = [arc.0, arc.1]
        .into_iter()
        .find(|&he| beside(&b, he) == Some(into))
        .ok_or("other side")?;
    let off = if side == arc.0 { arc.1 } else { arc.0 };
    let s1 = turn(
        up * (MINOR * v.sin()),
        up,
        MAJOR + MINOR * v.cos(),
        radial(u0),
        u1 - u0,
    );
    let s3 = turn(
        radial(u1) * MAJOR,
        radial(u1).cross(up),
        MINOR,
        up * sgn,
        v - sgn * 0.5 * PI,
    );
    let he = leaving(&b, vw, into)?;
    let e1 = b
        .mev(MevSite::Fan { he1: he, he2: he }, at(u1, v), s1, tol)
        .map_err(|e| format!("mev {e:?}"))?;
    let to = leaving(&b, v2, into)?;
    let e3 = b
        .mef(
            MefSite::Chords {
                he1: to,
                he2: e1.he_minus,
            },
            s3,
            FaceSurface::Inherit,
            tol,
        )
        .map_err(|e| format!("mef {e:?}"))?;
    b.kef_minting(side, tol)
        .map(drop)
        .or_else(|_| b.kef_minting(off, tol).map(drop))
        .map_err(|e| format!("kef {e:?}"))?;
    for e in [e1.edge, e3.edge] {
        b.describe_at_rest(e, tol)
            .map_err(|e| format!("describe {e:?}"))?;
    }
    let joins = b.join_edges(geom_core::Band::linear(tol).unwrap(), tol);
    topo::mint_pcurves(&mut b, tol).map_err(|e| format!("mint {e:?}"))?;
    Ok(b)
}

/// `b`, a donut less a coin at the azimuth `u0`, with the circle at the top of
/// its tube moved to where an upright rod of radius `r` about a point `d` from
/// the axis, towards `u0`, passes through the tube's top: one edge from the
/// coin's rim round to it. The body is the same solid.
fn round(mut b: Body<f64>, (u0, r, d): (f64, f64, f64), tol: Tol) -> Result<Body<f64>, String> {
    use topo::construction::{FaceSurface, MefSite};
    let up = Vec3::new(0.0, 1.0, 0.0);
    let radial = |u: f64| Vec3::new(u.cos(), 0.0, -u.sin());
    let end = |y| (Point2::new(MAJOR, y), 1.0);
    let donut = revolved_about_y(vec![end(-MINOR), end(MINOR)], Revolution::Full, tol);
    let p = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let rod = revolved_about_y(
        vec![p(0.0, -2.0), p(r, -2.0), p(r, 2.0), p(0.0, 2.0)],
        Revolution::Full,
        tol,
    );
    let to = Affine3::translation(radial(u0) * d)
        * Affine3::rotation_about_axis(Point3::origin(), up, u0);
    let rod = topo::transform_rigid(&rod, &geom_core::test_support::rigid(&to, tol)).unwrap();
    let spin = Affine3::rotation_about_axis(Point3::origin(), up, u0);
    let donut = topo::transform_rigid(&donut, &geom_core::test_support::rigid(&spin, tol)).unwrap();
    let holed = less(&donut, rod, tol)?;
    let on = torus_faces(&holed);
    let chart = b.get_face(torus_faces(&b)[0]).unwrap().surface;
    let mut rim = Vec::new();
    for (_, e) in holed.edges() {
        let f = |he| holed.face_of_half_edge(he).is_some_and(|f| on.contains(&f));
        if f(e.he_plus) == f(e.he_minus) {
            continue;
        }
        let c = holed
            .get_curve_geom(e.curve)
            .and_then(topo::null::CurveGeom::certified)
            .unwrap();
        let (t0, t1) = c.params();
        let at = |t: f64| c.carrier().eval(t);
        if at(0.5 * (t0 + t1)).y > 0.0 {
            let ahead = up.cross(radial(u0)).dot(c.carrier().deriv(t0)) > 0.0;
            rim.push((c.restated_in_chart(chart), at(t0), ahead));
        }
    }
    let [(spec, w, ahead)] = <[_; 1]>::try_from(rim).map_err(|r| format!("rim of {}", r.len()))?;
    let on = torus_faces(&b);
    let beside = |b: &Body<f64>, he| b.face_of_half_edge(he).filter(|f| on.contains(f));
    // The two sides of the coin's rim there.
    let mut ends = [None, None];
    let edges: Vec<_> = b
        .edges()
        .map(|(k, e)| (k, e.he_plus, e.he_minus, e.curve))
        .collect();
    for (k, p, m, curve) in edges {
        if beside(&b, p).is_some() == beside(&b, m).is_some() {
            continue;
        }
        let c = b
            .get_curve_geom(curve)
            .and_then(topo::null::CurveGeom::certified)
            .unwrap();
        let (t0, t1) = c.params();
        let gap = |t: f64| (c.carrier().eval(t) - w).norm();
        let mut t = (1..4000)
            .map(|i| t0 + (t1 - t0) * f64::from(i) / 4000.0)
            .min_by(|a, b| gap(*a).total_cmp(&gap(*b)))
            .unwrap();
        let mut h = (t1 - t0) / 4000.0;
        for _ in 0..200 {
            if gap(t + h) < gap(t) {
                t += h
            } else if gap(t - h) < gap(t) {
                t -= h
            } else {
                h *= 0.5
            }
        }
        if gap(t) > 1e-6 {
            continue;
        }
        let (he, run) = if beside(&b, p).is_some() {
            (p, 1.0)
        } else {
            (m, -1.0)
        };
        let face = beside(&b, he).unwrap();
        let rho = w.x.hypot(w.z) - MAJOR;
        let normal = (radial(u0) * rho + up * w.y).normalize();
        let normal = if b.get_face(face).unwrap().sense.same_sense() {
            normal
        } else {
            -normal
        };
        let after = normal
            .cross(c.carrier().deriv(t) * run)
            .dot(up.cross(radial(u0)))
            > 0.0;
        let v = b
            .split_edge(k, t, tol)
            .map_err(|e| format!("split {e:?}"))?
            .vertex;
        ends[usize::from(!after)] = Some((v, face));
    }
    let [Some((after, into)), Some((before, _))] = ends else {
        return Err("not two sides".into());
    };
    let (from, to) = if ahead {
        (after, before)
    } else {
        (before, after)
    };
    let old: Vec<_> = b
        .edges()
        .filter(|(_, e)| beside(&b, e.he_plus).is_some() && beside(&b, e.he_minus).is_some())
        .filter(|(_, e)| {
            (point_of(&b, b.get_half_edge(e.he_plus).unwrap().start).y - MINOR).abs() < 1e-7
                && (point_of(&b, b.get_half_edge(e.he_minus).unwrap().start).y - MINOR).abs() < 1e-7
        })
        .map(|(_, e)| (e.he_plus, e.he_minus))
        .collect();
    let sites = MefSite::Chords {
        he1: leaving(&b, from, into)?,
        he2: leaving(&b, to, into)?,
    };
    let e = b
        .mef(sites, spec, FaceSurface::Inherit, tol)
        .map_err(|e| format!("mef {e:?}"))?;
    let _ = e;
    let [(p, _)] = old.as_slice() else {
        return Err("old edges".into());
    };
    b.kef_minting(*p, tol).map_err(|e| format!("kef {e:?}"))?;
    topo::mint_pcurves(&mut b, tol).map_err(|e| format!("mint {e:?}"))?;
    let joins = b.join_edges(geom_core::Band::linear(tol).unwrap(), tol);
    Ok(b)
}

/// The donut less the coin of `a_torus_is_claimed_once`, at the azimuth 1.
fn coined(tol: Tol) -> Body<f64> {
    let end = |y| (Point2::new(MAJOR, y), 1.0);
    let donut = revolved_about_y(vec![end(-MINOR), end(MINOR)], Revolution::Full, tol);
    let coin = [(0.0, -0.1), (MINOR, 0.0), (0.0, 0.1)].map(|(x, y)| (Point2::new(x, y), 0.0));
    let coin = revolved_about_y(coin.to_vec(), Revolution::Full, tol);
    let upright =
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), 0.5 * PI);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), 1.0);
    let to = turn * Affine3::translation(Vec3::new(MAJOR, 0.0, 0.0)) * upright;
    let coin = topo::transform_rigid(&coin, &geom_core::test_support::rigid(&to, tol)).unwrap();
    less(&donut, coin, tol).unwrap()
}

/// The coin's body with its lower circle ended at another tube angle on each
/// side of the coin's rim.
fn staggered_below(body: Body<f64>, tol: Tol) -> Body<f64> {
    let one = stagger(body, (1.0, 1.8, -1.2), 0, tol).unwrap();
    stagger(one, (1.0, 0.2, -1.9), 0, tol).unwrap()
}

/// **A coin's two torus faces, turned, are refused wherever the circles that
/// they share end on its rim, and whatever curves those are**: the upper one
/// edge of a rod's section, the lower ended apart on the rim's two sides. The
/// body with its bits right is sound. RED at `c094458ded0`, at `ε` 1e-9 and
/// 1e-6: tier 3 answers `Ok(())` and the measure 7.454563 for 7.349843. Main
/// refuses it, right and turned, as `SeamRegionCoverUnresolved`.
#[test]
fn a_turned_coin_with_a_section_between_its_faces_is_refused() {
    let tol = Tol::witness();
    let body = round(coined(tol), (1.0, 1.65, 0.05), tol).unwrap();
    let body = staggered_below(body, tol);
    assert_eq!(torus_faces(&body).len(), 2);
    let found = topo::validate_geometric(&turned(&body, tol), tol);
    assert!(found.is_err(), "a turned body passes: {found:?}");
}

/// **With every shared edge a circle, one check alone refuses the turned
/// faces**, and it is the one that
/// `work/scalar/a-torus-face-outside-its-loops-is-refused-until-the-at-rest-gate.md`
/// takes out: the pinch check reads a corner at a vertex that the loop passes
/// twice, and none is.
#[test]
fn a_turned_coin_with_staggered_circles_is_refused_by_one_check_alone() {
    let tol = Tol::witness();
    let above = stagger(coined(tol), (1.0, 1.8, 1.2), 0, tol).unwrap();
    let above = stagger(above, (1.0, 0.2, 1.9), 0, tol).unwrap();
    let body = staggered_below(above, tol);
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()));
    let found = topo::validate_geometric(&turned(&body, tol), tol).unwrap_err();
    assert!(
        matches!(
            found.as_slice(),
            [
                ValidationError::TorusFaceOutsideItsLoops { .. },
                ValidationError::TorusFaceOutsideItsLoops { .. }
            ]
        ),
        "{found:?}"
    );
}
