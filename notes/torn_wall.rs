#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom::NurbsSurface;
use geom_brep::ChartAxis;
use geom_core::Tol;
use std::panic::{AssertUnwindSafe, catch_unwind};
use topo::test_support::*;
fn torn(w: f64) -> NurbsSurface<f64> {
    let b = barrel(1.0, 0.0);
    let mut ws = vec![1.0; 54];
    ws[52] = w;
    NurbsSurface::new(
        b.knot_values_u().clone(),
        b.knot_values_v().clone(),
        b.control().to_vec(),
        ws,
    )
    .unwrap()
}
/// One wall face over the whole ring, its seam one edge that it uses twice.
fn one_face(wall: &NurbsSurface<f64>, side: f64, tol: Tol) -> topo::Body<f64> {
    use geom::{Curve3, Surface};
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve, StatedCurve};
    use geom_core::{Point3, Vec3};
    use std::sync::Arc;
    use topo::construction::*;
    let nurbs = |c| StatedCurve::new(Curve3::Nurbs(Arc::new(c)));
    let mut body = topo::Body::<f64>::new();
    let seed = body.mvfs(wall.eval(0.0, 0.0), FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(seed.face, FaceSurface::New { surface: Surface::Nurbs(Arc::new(wall.clone())), sense: FaceSense::ALONG })
        .unwrap();
    let strut = body
        .mev(
            MevSite::Lone { r#loop: seed.r#loop },
            wall.eval(0.0, 1.0),
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::wrap_iso(key, side, 0.0, 1.0, 0.0, 1.0),
                carrier: nurbs(geom_brep::boundary_iso_u(wall, side == 1.0).unwrap()),
                param_start: 0.0,
                param_end: 1.0,
            },
            tol,
        )
        .unwrap_or_else(|e| panic!("STRUT {e:?}"));
    let floor = body
        .mef(
            MefSite::Chords { he1: strut.he_plus, he2: strut.he_plus },
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart_image(key, Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0))),
                carrier: nurbs(geom_brep::boundary_iso_v(wall, false).unwrap()),
                param_start: 0.0,
                param_end: 1.0,
            },
            FaceSurface::Inherit,
            tol,
        )
        .unwrap_or_else(|e| panic!("FLOOR RIM {e:?}"));
    let top = body
        .mef(
            MefSite::Chords { he1: strut.he_minus, he2: strut.he_minus },
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart_image(key, Pcurve::iso_row(1.0, (1.0, 0.0), (-1.0, 0.0))),
                carrier: nurbs(geom_brep::boundary_iso_v(wall, true).unwrap().reversed()),
                param_start: -1.0,
                param_end: 0.0,
            },
            FaceSurface::Inherit,
            tol,
        )
        .unwrap_or_else(|e| panic!("TOP RIM {e:?}"));
    let plane = |z: f64, n: Vec3<f64>| Surface::Plane { frame: geom::Frame::new(Point3::new(0.0, 0.0, z), n, Vec3::unit_x()) };
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane(0.0, -Vec3::unit_z()), floor.face, FaceSense::ALONG),
            Rechart::new(plane(1.0, Vec3::unit_z()), top.face, FaceSense::ALONG),
        ],
        &[],
        tol,
    )
    .unwrap_or_else(|e| panic!("CAPS {e:?}"));
    topo::mint_pcurves(&mut body, tol).unwrap_or_else(|e| panic!("MINT {e:?} | {e}"));
    body
}
fn said(e: Box<dyn std::any::Any + Send>) -> String {
    let s = e
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default();
    s.chars().take(700).collect()
}
fn main() {
    let tol = Tol::witness();
    std::panic::set_hook(Box::new(|i| {
        eprintln!(
            "   at {:?}",
            i.location().map(|l| (l.file().to_owned(), l.line()))
        )
    }));
    for w in [1.0, 3.0, 1.0 + 1e-4, 1.0 + 1e-7] {
        let wall = torn(w);
        let gap = wall.eval(0.0, 0.5).distance(wall.eval(1.0, 0.5));
        println!(
            "\n#### weight {w}: rows part {gap:e} m at v = 0.5, {:e} at v = 0",
            wall.eval(0.0, 0.0).distance(wall.eval(1.0, 0.0))
        );
        let read = |name: &str, build: &dyn Fn() -> topo::Body<f64>| {
            let body = match catch_unwind(AssertUnwindSafe(build)) {
                Ok(b) => b,
                Err(e) => return println!("{name}: BUILD refused: {}", said(e)),
            };
            println!("{name}: BUILT and minted");
            println!(
                "   validate: {:?}",
                topo::validate(&body)
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}").chars().take(600).collect::<String>())
            );
            println!(
                "   validate_geometric: {:?}",
                topo::validate_geometric(&body, tol)
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}").chars().take(900).collect::<String>())
            );
            match catch_unwind(AssertUnwindSafe(|| finished(name, body.clone(), tol))) {
                Ok(b) => {
                    println!("   FINISHED");
                    match catch_unwind(AssertUnwindSafe(|| pinned_volume(name, &b, tol))) {
                        Ok(v) => println!(
                            "   VOLUME {} pad {:e}; the closed barrel's {}",
                            v.volume,
                            v.volume_pad,
                            barrel_volume()
                        ),
                        Err(e) => println!("   volume refused: {}", said(e)),
                    }
                }
                Err(e) => println!("   finish refused: {}", said(e)),
            }
        };
        for side in [0.0, 1.0] {
            read(&format!("one face, its seam stated at u = {side}"), &|| one_face(&wall, side, tol));
        }
    }
}
