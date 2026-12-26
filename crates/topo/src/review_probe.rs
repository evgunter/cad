//! Review probe, not for merge: hand-built balls.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]
use geom::{Curve3, Frame, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::{Band, Point3, Sign, Size, Tol, Vec3};
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::spline_trim::chart_side;
use crate::validate::NoSide;
use crate::{Body, FaceKey, ValidationError};
use geom_brep::FaceSense;
enum On { Sphere }
impl On { fn surface(self) -> Surface<f64> {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    Surface::Sphere { frame, radius: geom::Radius::fixture(1.0, Tol::witness()) }
} }
fn faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces().map(|(face, _)| face).collect()
}
fn arc(circle: Curve3<f64>, span: (f64, f64), key: crate::SurfaceKey) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(circle), span.0, span.1)
        .unwrap()
        .at_rest_in_chart(key, false)
}
fn meridian(
    on: &Surface<f64>,
    key: crate::SurfaceKey,
    u: f64,
    v: (f64, f64),
) -> EdgeCurveSpec<f64> {
    let major = match on {
        Surface::Spindle { sheet, .. } => sheet.radii().0,
        _ => 0.0,
    };
    let out = Vec3::new(u.cos(), u.sin(), 0.0);
    let up = if v.1 > v.0 { 1.0 } else { -1.0 };
    let normal = out.cross(Vec3::unit_z() * up);
    let centre = Point3::origin() + out * major;
    let circle = Curve3::circle(centre, normal, Size::fixture(1.0), out);
    arc(circle, (up * v.0, up * v.1), key)
}
fn parallel(
    on: &Surface<f64>,
    key: crate::SurfaceKey,
    v: f64,
    u: (f64, f64),
) -> EdgeCurveSpec<f64> {
    let at = on.eval(0.0, v);
    let way = if u.1 > u.0 { 1.0 } else { -1.0 };
    let centre = Point3::new(0.0, 0.0, at.z);
    let normal = Vec3::unit_z() * way;
    let circle = Curve3::circle(centre, normal, Size::fixture(at.x), Vec3::unit_x());
    arc(circle, (way * u.0, way * u.1), key)
}
fn encodes_none(body: &Body<f64>, face: FaceKey) -> Option<NoSide> {
    let view = body.face(face).unwrap();
    let images: Vec<_> = view
        .cycles()
        .map(|(_, cycle)| crate::props::image_with_tips(body, &cycle).unwrap().0.0)
        .collect();
    let loops: Vec<_> = images.iter().map(Vec::as_slice).collect();
    let band = Band::linear(Tol::witness()).unwrap();
    NoSide::of(body, face, view.surface().unwrap(), &loops, band)
}
// ---- Review probe, not for merge ----

/// The arc of the unit ball from `a` to `b` whose middle stands `wide` metres
/// to the side of growing azimuth of the great circle's.
fn beside_great(a: Point3<f64>, b: Point3<f64>, wide: f64, key: crate::SurfaceKey) -> EdgeCurveSpec<f64> {
    let o = Point3::origin();
    let (p, q) = (a - o, b - o);
    let n0 = p.cross(q).normalize();
    let d = (b - a).normalize();
    let half = 0.5 * p.cross(q).norm().atan2(p.dot(q));
    let build = |theta: f64| {
        let n = n0 * theta.cos() + d.cross(n0) * theta.sin();
        let c = o + n * n.dot(p);
        let r = (a - c).norm();
        let x = (a - c) / r;
        let angle = (a - c).cross(b - c).dot(n).atan2((a - c).dot(b - c));
        (Curve3::circle(c, n, Size::fixture(r), x), angle)
    };
    let theta = wide / (1.0 - half.cos());
    let mid = (p + q) * 0.5;
    let east = Vec3::unit_z().cross(mid);
    let shows = |t: f64| {
        let (c, angle) = build(t);
        (c.eval(0.5 * angle) - o).dot(east) > 0.0
    };
    let theta = if shows(0.3) { theta } else { -theta };
    let (c, angle) = build(theta);
    arc(c, (0.0, angle), key)
}

/// The ball less a sliver lune and a digon at each pole, each `w` wide; or, with
/// `ties`, less one digon that the seam ties to both poles; the big face.
fn ball_less_slivers(w: f64, ties: Option<bool>) -> (Body<f64>, FaceKey) {
    let (tol, on, pole) = (Tol::witness(), &On::Sphere.surface(), core::f64::consts::FRAC_PI_2);
    let sense = FaceSense::ALONG;
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(on.eval(0.0, pole), sense).unwrap();
    let surface = FaceSurface::New { surface: on.clone(), sense };
    let key = body.set_face_surface(seed.face, surface).unwrap();
    let on_it = || FaceSurface::Shared { key, sense };
    let lone = MevSite::Lone { r#loop: seed.r#loop };
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let want = match ties {
        Some(tied) => {
            let (p, q) = (on.eval(0.0, 0.3), on.eval(0.0, -0.3));
            if tied {
                let a = body.mev(lone, p, meridian(on, key, 0.0, (pole, 0.3)), tol).unwrap();
                let b = body.mev(fan(a.he_minus), q, meridian(on, key, 0.0, (0.3, -0.3)), tol).unwrap();
                body.mev(fan(b.he_minus), on.eval(0.0, -pole), meridian(on, key, 0.0, (-0.3, -pole)), tol).unwrap();
                let ends = MefSite::Chords { he1: b.he_plus, he2: b.he_minus };
                body.mef(ends, beside_great(p, q, w, key), on_it(), tol).unwrap();
            } else {
                let a = body.mev(lone, on.eval(0.0, -pole), meridian(on, key, 0.0, (pole, -pole)), tol).unwrap();
                let (p, q) = (on.eval(1.0, 0.3), on.eval(1.0, -0.3));
                let bridge = body.mev(fan(a.he_plus), p, meridian(on, key, 1.0, (pole, 0.3)), tol).unwrap();
                let ring = body.kemr(bridge.he_plus, bridge.he_minus).unwrap().ring;
                let b = body.mev(MevSite::Lone { r#loop: ring }, q, meridian(on, key, 1.0, (0.3, -0.3)), tol).unwrap();
                let ends = MefSite::Chords { he1: b.he_plus, he2: b.he_minus };
                body.mef(ends, beside_great(p, q, w, key), on_it(), tol).unwrap();
            }
            4
        }
        None => {
            let down = body.mev(lone, on.eval(0.0, -pole), meridian(on, key, 0.0, (pole, -pole)), tol).unwrap();
            let ends = MefSite::Chords { he1: down.he_minus, he2: down.he_plus };
            body.mef(ends, meridian(on, key, core::f64::consts::TAU - w, (-pole, pole)), on_it(), tol).unwrap();
            for (end, u) in [(pole, 2.0), (-pole, 3.0)] {
                let out = if end > 0.0 { down.he_plus } else { body.get_half_edge(down.he_plus).unwrap().next };
                let foot = 0.4 * end;
                let (p, q) = (on.eval(u, end), on.eval(u, foot));
                let side = body.mev(fan(out), q, meridian(on, key, u, (end, foot)), tol).unwrap();
                let ends = MefSite::Chords { he1: side.he_minus, he2: side.he_plus };
                body.mef(ends, beside_great(q, p, w, key), on_it(), tol).unwrap();
            }
            6
        }
    };
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    let count = |face: &FaceKey| body.half_edges().filter(|(_, he)| body.get_loop(he.parent_loop).unwrap().face == *face).count();
    let sizes: Vec<_> = faces(&body).iter().map(count).collect();
    let big = faces(&body).into_iter().find(|f| count(f) >= want).unwrap_or_else(|| panic!("{sizes:?}"));
    (body, big)
}

pub fn review_how_thin_a_remainder_is_missed() {
    use core::sync::atomic::Ordering::Relaxed;
    let eps = Tol::witness().get().eps;
    let band = Band::linear(Tol::witness()).unwrap();
    for ties in [None, Some(true), Some(false)] {
        for k in [1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 11.0, 15.0, 25.0, 100.0, 1000.0] {
            let made = std::panic::catch_unwind(|| ball_less_slivers(k * eps, ties));
            let Ok((body, big)) = made else {
                println!("{ties:?} k={k}: not built");
                continue;
            };
            let turned = body.flipped_face_sense_for_tests(big, Tol::witness()).unwrap();
            for (what, b) in [("built", &body), ("turned", &turned)] {
                for mode in [0, 1] {
                    crate::REVIEW_MODE.store(mode, Relaxed);
                    let side = format!("{:?}", chart_side(b, big, band)).chars().take(70).collect::<String>();
                    let mut mine = vec![];
                    let mut rest = vec![];
                    for e in crate::validate_geometric(b, Tol::witness()).err().unwrap_or_default() {
                        let short: String = format!("{e:?}").chars().take(60).collect();
                        match e {
                            ValidationError::CurvedSenseInverted { face } | ValidationError::CurvedSideUnread { face, .. } if face == big => mine.push(short),
                            _ => rest.push(short.split([' ', '{', '(']).next().unwrap().to_string()),
                        }
                    }
                    rest.sort();
                    rest.dedup();
                    println!("{ties:?} k={k} {what} mode {mode}: chart_side {side} | check 6 on it {mine:?} | rest {rest:?}");
                }
            }
            crate::REVIEW_MODE.store(0, Relaxed);
        }
    }
}

/// The ball cut from a point `off` radians short of its upper pole to the
/// lower one, along the azimuth 0 and through the equator at the azimuth 2.
fn lune_from_near_a_pole(off: f64) -> Body<f64> {
    let (tol, on, pole) = (Tol::witness(), &On::Sphere.surface(), core::f64::consts::FRAC_PI_2);
    let sense = FaceSense::ALONG;
    let mut body = Body::<f64>::new();
    let a = on.eval(0.0, pole - off);
    let seed = body.mvfs(a, sense).unwrap();
    let surface = FaceSurface::New { surface: on.clone(), sense };
    let key = body.set_face_surface(seed.face, surface).unwrap();
    let s = on.eval(0.0, -pole);
    let down = body.mev(MevSite::Lone { r#loop: seed.r#loop }, s, meridian(on, key, 0.0, (pole - off, -pole)), tol).unwrap();
    let m = on.eval(2.0, 0.0);
    let n = (m - s).cross(a - s).normalize();
    let c = Point3::origin() + n * n.dot(s - Point3::origin());
    let r = (s - c).norm();
    let x = (s - c) / r;
    let at = |p: Point3<f64>| (p - c).dot(n.cross(x)).atan2((p - c).dot(x)).rem_euclid(core::f64::consts::TAU);
    assert!(at(m) < at(a), "{} {}", at(m), at(a));
    let up = arc(Curve3::circle(c, n, Size::fixture(r), x), (0.0, at(a)), key);
    let ends = MefSite::Chords { he1: down.he_minus, he2: down.he_plus };
    body.mef(ends, up, FaceSurface::Shared { key, sense }, tol).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

pub fn review_a_lune_from_near_a_pole() {
    use core::sync::atomic::Ordering::Relaxed;
    let eps = Tol::witness().get().eps;
    let band = Band::linear(Tol::witness()).unwrap();
    for k in [0.0, 0.5, 0.9, 1.5, 3.0, 6.0, 9.0, 12.0, 100.0, 1e4, 1e6] {
        let Ok(body) = std::panic::catch_unwind(|| lune_from_near_a_pole(k * eps)) else {
            println!("near k={k}: not built");
            continue;
        };
        for i in [0, 1, 2] {
            // One face turned, or both.
            let mut b = body.clone();
            for f in faces(&body).into_iter().enumerate().filter(|&(j, _)| i == 2 || i == j).map(|(_, f)| f) {
                b = b.flipped_face_sense_for_tests(f, Tol::witness()).unwrap();
            }
            for (what, b) in [("built", &body), ("turned", &b)] {
                for mode in [0, 1, 5] {
                    crate::REVIEW_MODE.store(mode, Relaxed);
                    let sides: Vec<_> = faces(b).into_iter().map(|f| format!("{:?}/{:?}", chart_side(b, f, band), encodes_none(b, f)).chars().take(60).collect::<String>()).collect();
                    let all: Vec<_> = crate::validate_geometric(b, Tol::witness()).err().unwrap_or_default().iter().map(|e| format!("{e:?}").chars().take(75).collect::<String>()).collect();
                    println!("near k={k} {what} {i} mode {mode}: {sides:?} | all {all:?}");
                }
            }
            crate::REVIEW_MODE.store(0, Relaxed);
        }
    }
}

/// What the chart reader says of `face` read at the tolerance `eps`.
pub fn side_at(body: &Body<f64>, face: FaceKey, eps: f64) -> String {
    format!("{:?}", chart_side(body, face, Band::new(eps, 10.0 * eps).unwrap())).chars().take(60).collect()
}
