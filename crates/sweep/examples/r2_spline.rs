//! Review probe: an L whose top wears a spline chart, opened at an inner side.
//! The hollow's top edge is then on a spline, which `RingEdge::of` leaves out.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
#[path = "../tests/common/approx.rs"]
mod approx;
use geom_core::{Point2, Tol};
use std::sync::Arc;
fn main() {
    let tol = Tol::witness();
    for (name, o) in [
        ("L", vec![(0., 0.), (2., 0.), (2., 0.75), (0.75, 0.75), (0.75, 2.), (0., 2.)]),
        ("channel", vec![(0., 0.), (2., 0.), (2., 2.), (1.5, 2.), (1.5, 0.75), (0.5, 0.75), (0.5, 2.), (0., 2.)]),
        ("box", vec![(0., 0.), (2., 0.), (2., 2.), (0., 2.)]),
    ] {
        let v: Vec<_> = o.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
        for spline in [false, true] {
            let mut body = sweep::test_support::prism(v.clone(), 1.0, tol);
            if spline {
                let top = approx::top_face(&body);
                body = approx::with_spline_cap(body, top, approx::plain(geom::Surface::Nurbs(Arc::new(approx::planar_patch(1.0)))));
            }
            let body = sweep::test_support::finished(name, body, tol);
            // the face on y = 0.75 (or x = 2 of the box)
            let side = body.faces().map(|(f, _)| f).find(|&f| match body.face_surface(f) {
                Ok(geom::Surface::Plane { frame }) => if name == "box" { frame.axis().x.abs() > 0.9 && frame.origin().x > 1. } else { frame.axis().y.abs() > 0.9 && (frame.origin().y - 0.75).abs() < 1e-9 },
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
                        println!("opened, tier3 {:?} vol {vol:?} f{} e{} (not lines {sp}) v{} mesh {}", topo::validate_geometric(k, tol).is_ok(), k.faces().count(), k.edges().count(), k.vertices().count(),
                            match mesh::tessellate(k, 1e-3, tol) { Ok(m) => format!("{:?}", mesh::validate::check_mesh(&m)), Err(e) => format!("ERR {e:?}").chars().take(300).collect() });
                    }
                }
            }
        }
    }
}
