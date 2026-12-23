//! Review probe: the two doors over the cone and sphere faces of cut
//! bodies. Prints one line a station: body, face, what, answer.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used)]
use geom_core::{Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use std::fmt::Write;
use sweep::{Revolution, RevolveAxis, revolve};
use topo::splitting::split;
use topo::{Body, FaceContainment};

fn turned(pts: &[(f64, f64, f64)], rev: Revolution<f64>, tol: Tol) -> topo::AtRestBody<f64> {
    let lp = bulge_loop(pts.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect());
    let vp = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol).unwrap();
    let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    sweep::test_support::finished("review", revolve(&vp, axis, rev, tol).unwrap().body, tol)
}

#[derive(Default)]
struct Sum { right: usize, wrong: usize, on: usize, unread: usize }

fn ask(name: &str, body: &Body<f64>, tol: Tol, out: &mut String, sum: &mut Sum) {
    let eps = tol.eps();
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    let run = Band::linear(tol).unwrap();
    for (fi, face) in faces.into_iter().enumerate() {
        let Ok(surface) = body.face_surface(face) else { continue };
        if !matches!(surface, geom::Surface::Cone { .. } | geom::Surface::Sphere { .. }) { continue }
        let sense = body.get_face(face).unwrap().sense;
        let trim = topo::test_support::trim_band(body, face, run).unwrap_or(run);
        for (ei, (ek, edge)) in body.edges().enumerate() {
            let hes = [edge.he_plus, edge.he_minus];
            let on: Vec<_> = hes.iter().enumerate().filter(|(_, h)| {
                body.get_half_edge(**h).is_some_and(|h| body.get_loop(h.parent_loop).is_some_and(|l| l.face == face))
            }).map(|(i, _)| i == 0).collect();
            // An edge the face lies on both sides of says no side.
            if on.is_empty() { continue }
            let Some(curve) = body.edge(ek).and_then(|e| e.certified()) else { continue };
            let (t0, t1) = curve.params();
            for s in [1e-6, 1e-3, 0.03, 0.21, 0.5, 0.77, 0.999] {
                let t = t0 + (t1 - t0) * s;
                let (y, d) = (curve.carrier().eval(t), curve.carrier().deriv(t));
                if !(d.norm() > 0.0) { continue }
                let n = geom_brep::implicit_outward_normal(surface, sense, y).vec();
                let side = n.cross(d.normalize() * if on[0] { 1.0 } else { -1.0 });
                for (bn, band) in [("run", run), ("trim", trim)] {
                    for k in [1.3, 7.0, 90.0, 4e4, 1e7] {
                        for inward in [true, false] {
                            let off = k * band.escalate() * if inward { 1.0 } else { -1.0 };
                            let Some(p) = surface.foot(y + side * off) else { continue };
                            let got = topo::test_support::face_holds(body, face, p, band);
                            let word = match &got {
                                Ok(Some(FaceContainment::In)) => "in",
                                Ok(Some(FaceContainment::Out)) => "out",
                                Ok(Some(_)) => "on",
                                Ok(None) => "none",
                                Err(_) => "refused",
                            };
                            // The near side is the edge's own only well inside the
                            // edge and near it.
                            let sure = on.len() == 1 && s > 0.02 && s < 0.98 && k < 100.0;
                            match (word, sure) {
                                ("in" | "out", true) if (word == "in") == inward => sum.right += 1,
                                ("in" | "out", true) => { sum.wrong += 1; println!("BODYWRONG {name} f{fi} e{ei} s{s} {bn} k{k} {inward}"); }
                                ("in" | "out", _) => {}
                                ("on", _) => sum.on += 1,
                                _ => sum.unread += 1,
                            }
                            writeln!(out, "{name} f{fi} e{ei} s{s} {bn} k{k} {inward} {word}").unwrap();
                        }
                    }
                }
            }
        }
    }
    let _ = eps;
}

#[test]
fn the_doors_over_cut_cones_and_spheres() {
    let tol = Tol::witness();
    let mut out = String::new();
    let mut sum = Sum::default();
    let mut names = Vec::new();
    let mut bodies = Vec::new();
    for deg in [2.0_f64, 7.0, 7.3, 30.0, 45.0, 70.0, 85.0, 89.0] {
        let t = deg.to_radians().tan();
        // A whole cone, a frustum, and a part turn, about y, one across.
        let h = (1.0 / t).min(4.0);
        bodies.push((format!("cone{deg}"), turned(&[(0.0, 0.0, 0.0), (h * t, 0.0, 0.0), (0.0, h, 0.0)], Revolution::Full, tol)));
        bodies.push((format!("frustum{deg}"), turned(&[(0.0, 0.0, 0.0), (h * t, 0.0, 0.0), (h * t / 3.0, h * 2.0 / 3.0, 0.0), (0.0, h * 2.0 / 3.0, 0.0)], Revolution::Full, tol)));
        bodies.push((format!("part{deg}"), turned(&[(0.0, 0.0, 0.0), (h * t, 0.0, 0.0), (0.0, h, 0.0)], Revolution::Partial(2.0), tol)));
    }
    bodies.push(("ball".into(), turned(&[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)], Revolution::Full, tol)));
    bodies.push(("ballpart".into(), turned(&[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)], Revolution::Partial(2.5), tol)));
    for (name, body) in &bodies {
        ask(name, body, tol, &mut out, &mut sum);
        names.push(name.clone());
        let ball = name.starts_with("ball");
        let mid = if ball { 0.1 } else { 0.2 };
        for (i, (n, at)) in [
            (Vec3::new(0.1, 1.0, 0.05), mid),
            (Vec3::new(0.5, 1.0, 0.3), mid),
            (Vec3::new(1.0, 0.8, -0.4), mid),
            (Vec3::new(1.0, 0.01, 0.2), mid),
            (Vec3::new(1e-4, 1.0, 0.0), mid),
        ].into_iter().enumerate() {
            let plane = topo::test_support::split_plane(Point3::new(0.003, at, 0.002), n.normalize(), tol);
            match split(body, &plane, tol) {
                Ok(r) => for (what, part) in [("above", &r.above), ("below", &r.below)] {
                    let Some(b) = part.body() else { continue };
                    let name = format!("{name}-{i}{what}");
                    ask(&name, b, tol, &mut out, &mut sum);
                    names.push(name);
                },
                Err(_) => println!("NOSPLIT {name} {i}"),
            }
        }
    }
    println!("BODIES {} right {} wrong {} on {} unread {}", names.len(), sum.right, sum.wrong, sum.on, sum.unread);
    std::fs::write(std::env::var("RV_OUT").unwrap(), out).unwrap();
}

