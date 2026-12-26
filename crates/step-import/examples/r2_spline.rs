//! Review probe: an L whose top wears a spline chart, opened at an inner side.
//! The hollow's top edge is then on a spline, which `RingEdge::of` leaves out.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
#[path = "../../sweep/tests/common/approx.rs"]
mod approx;
use geom_core::{Point2, Tol};
use std::sync::Arc;
fn rim(s: &topo::Shelled<f64>) -> String { let r = &s.naming.rims[0]; format!("ring edges {} holes {}", r.ring_edges.len(), r.holes.len()) }
fn main() {
    let tol = Tol::witness();
    for (name, o) in [
        ("L", vec![(0., 0.), (2., 0.), (2., 0.75), (0.75, 0.75), (0.75, 2.), (0., 2.)]),
        ("channel", vec![(0., 0.), (2., 0.), (2., 2.), (1.5, 2.), (1.5, 0.75), (0.5, 0.75), (0.5, 2.), (0., 2.)]),
        ("box", vec![(0., 0.), (2., 0.), (2., 2.), (0., 2.)]),
    ] {
        let v: Vec<_> = o.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
        for spline in ["none", "top", "both", "top, from STEP", "both, from STEP"] {
            let mut body = sweep::test_support::prism(v.clone(), 1.0, tol);
            let capped = |body: topo::Body<f64>| {
                let top = approx::top_face(&body);
                approx::with_spline_cap(body, top, approx::plain(geom::Surface::Nurbs(Arc::new(approx::planar_patch(1.0)))))
            };
            if spline != "none" { body = capped(body); }
            if spline.starts_with("both") {
                use geom_core::{RigidMotion, Vec3};
                let body2 = topo::transform_rigid(&body, &RigidMotion::half_turn_x()).unwrap();
                let body2 = topo::transform_rigid(&body2, &RigidMotion::translation(Vec3::new(0., 2., 1.)).unwrap()).unwrap();
                body = capped(body2);
            }
            let mut body = sweep::test_support::finished(name, body, tol);
            if spline.ends_with("STEP") {
                let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol).expect("export");
                body = match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
                    Ok(step_import::StepImport::Solid { body, .. }) => body,
                    Ok(_) => panic!("not one solid"),
                    Err(e) => { println!("{name} {spline}: import {}", e.render()); continue }
                };
            }
            let high = if spline.starts_with("both") { 1.25 } else { 0.75 };
            // the face on y = 0.75 (or x = 2 of the box)
            let side = body.faces().map(|(f, _)| f).find(|&f| match body.face_surface(f) {
                Ok(geom::Surface::Plane { frame }) => if name == "box" { frame.axis().x.abs() > 0.9 && frame.origin().x > 1. } else { frame.axis().y.abs() > 0.9 && (frame.origin().y - high).abs() < 1e-9 },
                _ => false,
            }).expect("the side");
            for t in [0.05, 0.1] {
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::shell_open(&body, t, &[side], tol, geom_core::WorkAllowance::ONE)));
                print!("{name} spline {spline} t {t}: ");
                match got {
                    Err(e) => println!("PANIC {:?}", e.downcast_ref::<String>()),
                    Ok(Err(e)) => println!("REFUSED {}", format!("{e}").chars().take(500).collect::<String>()),
                    Ok(Ok(s)) => {
                        let k = &s.body;
                        let kinds: Vec<_> = k.edges().filter_map(|(e, _)| k.edge(e).unwrap().certified().map(|c| format!("{:?}", c.carrier().kind()))).collect();
                        let sp = kinds.iter().filter(|x| x.as_str() != "Line").count();
                        let vol = topo::mass_properties(k, tol, topo::test_support::pinned_resolution(tol)).map(|m| (m.enclosure.volume, m.enclosure.volume_pad));
                        println!("opened, tier3 {:?} vol {vol:?} rim {} f{} e{} (not lines {sp}) v{} mesh {}", topo::validate_geometric(k, tol).is_ok(), rim(&s), k.faces().count(), k.edges().count(), k.vertices().count(),
                            match mesh::tessellate(k, 1e-3, tol) { Ok(m) => format!("{:?}", mesh::validate::check_mesh(&m)), Err(e) => format!("ERR {e:?}").chars().take(300).collect() });
                    }
                }
            }
        }
    }
}
