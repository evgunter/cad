//! Review probes of the fix pass (not for merge): what a spheroid face that never had a sphere's rows answers.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use crate::{Body, FaceKey};
use geom::{Surface, SpheroidRadii};
use geom_core::{Band, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn tol() -> Tol { Tol::witness() }
fn band() -> Band { Band::linear(tol()).unwrap() }
fn say<R: core::fmt::Debug>(what: &str, f: impl FnOnce() -> R) {
    let got = catch_unwind(AssertUnwindSafe(f));
    let text = match got {
        Ok(r) => format!("{r:?}"),
        Err(p) => format!("PANIC {}", p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default()),
    };
    println!("U3 {what}: {}", text.chars().take(900).collect::<String>());
}
/// `body` with no pcurve row on `face`: what a mint of a spheroid would leave, since no lane images one.
fn rowless(body: &Body<f64>, face: FaceKey) -> Body<f64> {
    let mut b = body.clone();
    let hes: Vec<_> = b.half_edges.iter().filter(|(_, h)| b.loops.get(h.parent_loop).is_some_and(|l| l.face == face)).map(|(k, _)| k).collect();
    assert!(!hes.is_empty());
    b.drop_rows(hes);
    b
}

#[test]
fn u3_a_spheroid_face_with_no_rows() {
    for c in [0.5, 1.0, 3.0] {
        let (body, cap) = crate::review_p5_drive::half(c);
        for (what, b) in [("rows", body.clone()), ("no rows", rowless(&body, cap))] {
            say(&format!("c={c} {what}: chart_region_overlap"), || crate::chart_region_overlap(&b, cap, &b, cap, band()).map_err(|e| e.to_string()));
            say(&format!("c={c} {what}: glued_pair_overlap"), || crate::glued_pair_overlap(&b, cap, &b, cap, crate::CarrierPremise::Decided, band()).map_err(|e| e.to_string()));
            say(&format!("c={c} {what}: overlap"), || crate::boolean::overlap((&b, cap), (&b, cap), band()).map_err(|e| e.to_string()));
            say(&format!("c={c} {what}: tier 3"), || crate::validate_geometric(&b, tol()).map_err(|e| e.iter().map(|x| x.to_string()).collect::<Vec<_>>()));
            say(&format!("c={c} {what}: finish"), || crate::finish(crate::Built::of(b.clone()), tol()).map(|_| "OK").map_err(|e| e.to_string()));
            say(&format!("c={c} {what}: mass"), || crate::props::raw_door::measure_body(&b, tol(), crate::test_support::pinned_resolution::<f64>(tol())).map(|m| m.enclosure.volume).map_err(|e| e.to_string()));
            say(&format!("c={c} {what}: classify"), || crate::props::raw_door::classify_body(&b, tol()).map(|_| ()).map_err(|e| e.to_string()));
            for q in [Point3::new(0.05, 0.02, -0.2), Point3::new(5.0, 0.1, 0.2)] {
                say(&format!("c={c} {what}: in {q:?}"), || crate::point_in_solid(&b, q, band(), tol()).map_err(|e| e.to_string()));
            }
            say(&format!("c={c} {what}: loop windings"), || crate::loop_windings(&b, cap, b.get_surface(b.get_face(cap).unwrap().surface).unwrap(), band()).map_err(|e| e.to_string()));
        }
    }
}

/// A band and a dome never validated, and a lone vertex on a whole spheroid: the smallest closed bodies.
#[test]
fn u3_a_whole_spheroid_on_one_vertex() {
    for (what, sphere) in [("sphere", true), ("spheroid", false)] {
        for (at, p) in [("equator", Point3::new(1.0, 0.0, 0.0)), ("pole", Point3::new(0.0, 0.0, 1.0))] {
            let mut body = Body::<f64>::new();
            let seed = body.mvfs(p, geom_brep::FaceSense::ALONG).unwrap();
            let up = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
            let s = if sphere { Surface::Sphere { frame: up, radius: geom::Radius::fixture(1.0, tol()) } }
                else { Surface::Spheroid { frame: up, radii: SpheroidRadii::fixture(1.0, 1.0, tol()) } };
            let key = body.add_surface(s);
            body.faces.get_mut(seed.face).unwrap().surface = key;
            say(&format!("{what} on a vertex at the {at}: validate"), || crate::validate(&body).map_err(|e| e.len()));
            say(&format!("{what} on a vertex at the {at}: closed"), || crate::validate_closed(&body).map_err(|e| e.iter().map(|x| x.to_string()).collect::<Vec<_>>()));
            say(&format!("{what} on a vertex at the {at}: tier 3"), || crate::validate_geometric(&body, tol()).map_err(|e| e.iter().map(|x| x.to_string()).collect::<Vec<_>>()));
            say(&format!("{what} on a vertex at the {at}: finish"), || crate::finish(crate::Built::of(body.clone()), tol()).map(|_| "OK").map_err(|e| e.to_string()));
        }
    }
}

/// The shared-rim reading beside a spheroid, and a spline's own spelling of a limit.
#[test]
fn u3_a_shared_rim_beside_a_spheroid() {
    let up = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let circle = geom::Circle::new(up, geom_core::Size::fixture(1.0));
    let sph = Surface::Spheroid { frame: up, radii: SpheroidRadii::fixture(1.0, 0.5, tol()) };
    let ball = Surface::Sphere { frame: up, radius: geom::Radius::fixture(1.0, tol()) };
    let plane = Surface::Plane { frame: up };
    let _ = (&circle, &ball, &plane);
    for (what, s) in [("sphere", &ball), ("spheroid", &sph)] {
        let read = crate::rim_wedge::review_shared_rim(s, &plane, circle, band());
        println!("U3 shared rim {what}: {read}");
    }
}

/// A spheroid beside a spline, and one named alone, stated to the certificate.
#[test]
fn u3_every_description_on_a_spheroid() {
    use crate::construction::{Construct as _, MevSite};
    use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    let up = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let kinds: Vec<(&str, Surface<f64>)> = vec![
        ("plane", Surface::Plane { frame: up }),
        ("cone", Surface::Cone { frame: geom::Frame::new(Point3::new(0.0, 0.0, -1.0), Vec3::unit_z(), Vec3::unit_x()), half_angle: geom::HalfAngle::fixture(core::f64::consts::FRAC_PI_4) }),
        ("spline", geom::test_support::unit_patch()),
        ("spheroid", Surface::Spheroid { frame: up, radii: SpheroidRadii::fixture(1.0, 2.0, tol()) }),
    ];
    for (what, other) in &kinds {
        for order in [false, true] {
            for tangent in [false, true] {
                let mut body = Body::<f64>::new();
                let seed = body.mvfs(Point3::new(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG).unwrap();
                let k = body.add_surface(Surface::Spheroid { frame: up, radii: SpheroidRadii::fixture(1.0, 0.5, tol()) });
                let o = body.add_surface(other.clone());
                let w = Point3::new(1.0f64.cos(), 1.0f64.sin(), 0.0);
                let pair = if order { SurfacePair::new(o, k) } else { SurfacePair::new(k, o) };
                let description = if tangent { EdgeDescriptionSpec::TangentIntersection { pair, witness: w } } else { EdgeDescriptionSpec::Intersection { pair, selector: CurveSelector::Witness(w) } };
                let spec = EdgeCurveSpec { description, carrier: geom::Curve3::circle(Point3::origin(), Vec3::unit_z(), geom_core::Size::fixture(1.0), Vec3::unit_x()), param_start: 0.0, param_end: 2.0 };
                say(&format!("mev spheroid x {what} order={order} tangent={tangent}"), || body.mev(MevSite::Lone { r#loop: seed.r#loop }, Point3::new(2.0f64.cos(), 2.0f64.sin(), 0.0), spec, tol()).map(|_| "OK").map_err(|e| e.to_string()));
            }
        }
    }
}

/// A rim in two arcs of one circle, which a finish joins: what each door says of the vertex between them.
#[test]
fn u3_a_vertex_between_two_arcs_of_a_spheroids_rim() {
    for c in [1.0, 0.5, 3.0] {
        let (body, _) = crate::review_p5_drive::half(c);
        for e in crate::validate_geometric(&body, tol()).unwrap_err() {
            if matches!(e, crate::ValidationError::JoinUndecidedAtRest { .. } | crate::ValidationError::JoinableVertexAtRest { .. }) {
                println!("U3 join c={c}: tier 3: {e} | stands {:?}", e.refusal());
            }
        }
        if let Err(e) = crate::finish(crate::Built::of(body.clone()), tol()) { println!("U3 join c={c}: finish: {e}"); }
        println!("U3 join c={c}: count {}", crate::validate_geometric(&body, tol()).unwrap_err().len());
    }
}
