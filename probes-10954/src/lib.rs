#![allow(clippy::all, clippy::pedantic)]
//! Reviewer's probes: a zoo of bodies, a reader of sketch records of its own.
#[cfg(test)]
#[path = "../../crates/sweep/tests/shell_pipe_tee.rs"]
mod shell_pipe_tee;

use geom_brep::{MappedCurve, MappedSource, SketchSegment};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, prism_at, try_revolved_about_y_at};
pub use topo::{AtRestBody, Body, BooleanResult, FaceKey};

pub fn tol() -> Tol { Tol::witness() }
pub fn kind(m: &MappedCurve<f64>) -> &'static str {
    match m.source {
        MappedSource::PlacedSegment { segment: SketchSegment::Line(_), .. } => "seg",
        MappedSource::PlacedSegment { segment: SketchSegment::Arc { .. }, .. } => "arc",
        MappedSource::PlacedSegment { .. } => "ell",
        MappedSource::ExtrudedPoint { .. } => "strut",
        MappedSource::RevolvedPoint { .. } => "turned",
    }
}

/// One line per declared record: kind, faces' kinds, worst gap on the edge, worst off the edge
/// (stations −0.3..1.3), swept angle against the carrier's, sketch plane's distance to axis.
pub fn records(body: &Body<f64>) -> Vec<String> {
    let mut out = vec![];
    for (e, rec) in body.edges() {
        let Some(c) = body.get_curve_geom(rec.curve).and_then(topo::CurveGeom::certified) else { continue };
        let Some(m) = c.authority().declared() else { continue };
        let (t0, t1) = c.params();
        let gap = |lo: f64, hi: f64| {
            (0..=64).map(|i| lo + (hi - lo) * f64::from(i) / 64.0)
                .map(|s| m.eval(s).distance(c.carrier().eval(t0 + (t1 - t0) * s)))
                .fold(0.0, f64::max)
        };
        let (fa, fb) = topo::readback::edge_sides(body, e).unwrap().faces();
        let ks = [fa, fb].map(|f| body.face_surface(f).map(|s| s.kind()).ok());
        let same = body.get_face(fa).map(|f| f.surface).ok() == body.get_face(fb).map(|f| f.surface).ok();
        let mut extra = String::new();
        if let MappedSource::RevolvedPoint { point, place, axis, angle } = m.source {
            let span = m.range.span().unwrap_or(1.0) * angle;
            let n = place.linear.c2;
            let q = place.transform_point(Point3::new(point.x, point.y, 0.0));
            extra = format!(" angle {angle:.6} swept {:.9} carrier {:.9} start {:?} axis-in-plane {:.2e}/{:.2e} det {:.0}",
                span.abs(), t1 - t0, m.range.start(), n.dot(axis.dir.get()), n.dot(q - axis.origin),
                place.linear.c0.cross(place.linear.c1).dot(n));
        }
        out.push(format!("{} on {:?}{} on-edge {:.1e} past {:.1e}{extra}", kind(&m), ks,
            if same { " SAME" } else { "" }, gap(0.0, 1.0),
            if matches!(c.carrier(), geom::Curve3::Circle(_) | geom::Curve3::Line(_)) { gap(-0.3, 1.3) } else { 0.0 }));
    }
    out.sort();
    out
}
pub fn volume(body: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.volume
}
pub fn p(x: f64, y: f64, b: f64) -> (Point2<f64>, f64) { (Point2::new(x, y), b) }
/// The arcs of a circle about (cx, cy) of radius r cut at `at` (radians, ascending).
pub fn circle_cut(cx: f64, cy: f64, r: f64, at: &[f64]) -> Vec<(Point2<f64>, f64)> {
    (0..at.len()).map(|i| {
        let a = at[i];
        let mut b = at[(i + 1) % at.len()];
        if b <= a { b += std::f64::consts::TAU }
        p(cx + r * a.cos(), cy + r * a.sin(), ((b - a) / 4.0).tan())
    }).collect()
}
pub fn rev(v: Vec<(Point2<f64>, f64)>, r: Revolution<f64>) -> Result<Body<f64>, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| try_revolved_about_y_at(v, r, tol()).map_err(|e| format!("{e}"))))
        .unwrap_or_else(|_| Err("panicked".into()))
}
pub fn placed(body: &Body<f64>, axis: Vec3<f64>, by: f64, shift: Vec3<f64>) -> AtRestBody<f64> {
    let m = Affine3::translation(shift) * Affine3::rotation_about_axis(Point3::origin(), axis, by);
    let m = geom_core::test_support::rigid(&m, tol());
    finished("placed", topo::transform_rigid(body, &m).unwrap(), tol())
}
pub fn rod_x(r: f64, (x0, x1): (f64, f64), spin: f64, shift: Vec3<f64>) -> AtRestBody<f64> {
    let still = Vec3::new(0.0, 0.0, 0.0);
    let rod = prism_at(vec![p(-r, 0.0, 1.0), p(r, 0.0, 1.0)], x0, x1 - x0, tol());
    placed(&placed(&rod, Vec3::unit_z(), spin, still), Vec3::unit_y(), std::f64::consts::FRAC_PI_2, shift)
}
pub fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(u)) => Ok(u.body),
        Ok(_) => Err("no body".into()),
        Err(e) => Err(format!("{e}")),
    }
}
/// Out through STEP and back.
pub fn stepped(b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    let text = step_export::step_string(b, &step_export::StepOptions::default(), tol()).map_err(|e| format!("export: {e}"))?;
    let got = step_import::import_step(&text, &step_import::ImportOptions::default(), tol()).map_err(|e| format!("import: {e}"))?;
    let mut bodies: Vec<_> = got.bodies.into_iter().collect();
    if bodies.len() != 1 { return Err(format!("{} bodies", bodies.len())) }
    Ok(bodies.remove(0))
}
/// The zoo.
pub fn zoo() -> Vec<(String, Body<f64>)> {
    use std::f64::consts::{FRAC_PI_2, PI, TAU};
    let full = || Revolution::Full;
    let turns: Vec<(&str, Revolution<f64>)> = vec![("full", full()), ("q", Revolution::Partial(FRAC_PI_2)), ("-1.1", Revolution::Partial(-1.1)), ("4.5", Revolution::Partial(4.5))];
    let mut shapes: Vec<(&str, Vec<(Point2<f64>, f64)>)> = vec![
        ("ring2", circle_cut(20.0, 0.0, 5.0, &[0.0, PI])),
        ("ring2-tilt", circle_cut(20.0, 1.0, 5.0, &[0.5, 0.5 + PI])),
        ("ring3", circle_cut(20.0, 0.0, 5.0, &[0.3, 1.9, 4.0])),
        ("ring4", circle_cut(20.0, 0.0, 5.0, &[0.0, FRAC_PI_2, PI, 3.0 * FRAC_PI_2])),
        ("washer-split-top", vec![p(5.0, 0.0, 0.0), p(20.0, 0.0, 0.0), p(20.0, 6.0, 0.0), p(12.0, 6.0, 0.0), p(5.0, 6.0, 0.0)]),
        ("tube-split-wall", vec![p(5.0, 0.0, 0.0), p(20.0, 0.0, 0.0), p(20.0, 3.0, 0.0), p(20.0, 6.0, 0.0), p(5.0, 6.0, 0.0)]),
        ("cone-split-wall", vec![p(5.0, 0.0, 0.0), p(20.0, 0.0, 0.0), p(18.0, 4.0, 0.0), p(16.0, 8.0, 0.0), p(5.0, 8.0, 0.0)]),
        ("stadium-ring", vec![p(10.0, 0.0, 0.0), p(20.0, 0.0, 1.0), p(20.0, 6.0, 0.0), p(10.0, 6.0, 1.0)]),
        ("rounded-washer", vec![p(5.0, 0.0, 0.0), p(20.0, 0.0, 1.0), p(20.0, 6.0, 0.0), p(5.0, 6.0, 0.0)]),
    ];
    // A ball cut along a latitude, a hemisphere-capped bored rod.
    let q = |a: f64| (a / 4.0f64).tan();
    let r = 10.0f64;
    shapes.push(("ball-split", vec![p(0.0, -r, q(FRAC_PI_2)), p(r, 0.0, q(FRAC_PI_2)), p(0.0, r, 0.0)]));
    shapes.push(("ball-split-off", vec![p(0.0, -r, q(FRAC_PI_2 + 0.4)), p(r * 0.4f64.cos(), r * 0.4f64.sin(), q(FRAC_PI_2 - 0.4)), p(0.0, r, 0.0)]));
    shapes.push(("capsule", vec![p(0.0, -r, q(FRAC_PI_2)), p(r, 0.0, 0.0), p(r, 9.0, q(FRAC_PI_2)), p(0.0, 9.0 + r, 0.0)]));
    let mut out = vec![];
    let _ = TAU;
    for (s, v) in &shapes {
        for (t, r) in &turns {
            match rev(v.clone(), *r) {
                Ok(b) => out.push((format!("{s}/{t}"), b)),
                Err(e) => println!("BUILD {s}/{t}: {e}"),
            }
        }
    }
    let pr: Vec<(&str, Vec<(Point2<f64>, f64)>)> = vec![
        ("rod3", circle_cut(0.0, 0.0, 6.0, &[0.2, 2.0, 4.0])),
        ("bar-split-side", vec![p(0.0, 0.0, 0.0), p(5.0, 0.0, 0.0), p(12.0, 0.0, 0.0), p(12.0, 8.0, 0.0), p(0.0, 8.0, 0.0)]),
        ("stadium-bar", vec![p(0.0, 0.0, 0.0), p(12.0, 0.0, 1.0), p(12.0, 8.0, 0.0), p(0.0, 8.0, 1.0)]),
        ("s-bar", vec![p(0.0, 0.0, 1.0), p(10.0, 0.0, 0.0), p(10.0, -4.0, 0.0), p(-3.0, -4.0, 0.0), p(-3.0, 0.0, 0.0)]),
    ];
    for (s, v) in pr {
        match std::panic::catch_unwind(|| prism_at(v, 0.0, 15.0, tol())) {
            Ok(b) => out.push((format!("{s}/prism"), b)),
            Err(_) => println!("BUILD {s}: panicked"),
        }
    }
    out
}
