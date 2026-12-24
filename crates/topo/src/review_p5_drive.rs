//! Review probe: a hemisphere's body whose curved face is re-charted, slot
//! and all, onto a spheroid of the same equator (the rim, its edges and its
//! rows all lie on both), driven to the public and crate doors.
use crate::{Body, FaceKey, SurfaceSlot};
use geom::{Surface, SpheroidRadii};
use geom_core::{Band, Point3, RigidMotion, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn tol() -> Tol { Tol::witness() }
fn band() -> Band { Band::linear(tol()).unwrap() }

pub(crate) fn half(c: f64) -> (Body<f64>, FaceKey) {
    let (mut body, cap) = crate::test_support_fixtures::sphere_cap(0.0, tol());
    let key = body.get_face(cap).unwrap().surface;
    let frame = match body.get_surface(key).unwrap() {
        Surface::Sphere { frame, .. } => *frame,
        other => panic!("{other:?}"),
    };
    *body.surfaces.get_mut(key).unwrap() = SurfaceSlot::plain(Surface::Spheroid {
        frame,
        radii: SpheroidRadii::fixture(1.0, c, tol()),
    })
    .unwrap();
    (body, cap)
}

fn say<R: core::fmt::Debug>(what: &str, f: impl FnOnce() -> R) {
    let got = catch_unwind(AssertUnwindSafe(f));
    let text = match got {
        Ok(r) => format!("{r:?}"),
        Err(p) => {
            let m = p.downcast_ref::<String>().cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_default();
            format!("PANIC {m}")
        }
    };
    let short: String = text.chars().take(700).collect();
    println!("@@ {what}: {short}");
}
fn txt<R, E: core::fmt::Display>(r: Result<R, E>) -> Result<&'static str, String> {
    r.map(|_| "OK").map_err(|e| e.to_string())
}

#[test]
fn drive_every_door() {
    for (label, c) in [("sphere", None), ("oblate", Some(0.5)), ("prolate", Some(3.0))] {
        let (body, cap) = match c {
            None => crate::test_support_fixtures::sphere_cap(0.0, tol()),
            Some(c) => half(c),
        };
        let c = c.unwrap_or(1.0);
        println!("@@ ==== {label} c={c} true volume {}", 2.0 / 3.0 * core::f64::consts::PI * c);
        let b = band();
        say("validate", || crate::validate(&body));
        say("validate_closed", || crate::validate_closed(&body));
        say("validate_geometric", || crate::validate_geometric(&body, tol()).map_err(|e| e.iter().map(|x| x.to_string()).collect::<Vec<_>>()));
        say("mass quad", || crate::props::raw_door::measure_body(&body, tol(), crate::test_support::pinned_resolution::<f64>(tol())).map(|m| format!("{m:?}")).map_err(|e| e.to_string()));
        say("mass structural", || crate::props::raw_door::measure_body_structural(&body, tol()).map(|m| m.volume).map_err(|e| e.to_string()));
        say("classify", || crate::props::raw_door::classify_body(&body, tol()).map_err(|e| e.to_string()));
        say("classify structural", || crate::props::raw_door::classify_body_structural(&body, tol()).map_err(|e| e.to_string()));
        for z in [-0.2, -0.75, -2.0, -3.5, 0.5, -30.0] {
            say(&format!("point_in_solid z={z}"), || crate::point_in_solid(&body, Point3::new(0.05, 0.02, z), b, tol()).map_err(|e| e.to_string()));
            say(&format!("curved_containment z={z}"), || crate::curved_face_containment(&body, cap, Point3::new(0.05, 0.02, z), b).map_err(|e| e.to_string()));
        }
        say("curved_containment on face", || {
            let p = body.get_surface(body.get_face(cap).unwrap().surface).unwrap().eval(0.4, -0.7);
            crate::curved_face_containment(&body, cap, p, b).map_err(|e| e.to_string())
        });
        say("cover box", || crate::boxes::face_box(&body, cap, 0.0, b));
        say("face_reach", || {
            let cover = crate::face_cover(&body, cap, b).map_err(|e| e.to_string())?;
            Ok::<_, String>([Vec3::unit_z(), -Vec3::unit_z(), Vec3::unit_x()].map(|e| crate::cover::face_reach_along(&body, cap, &cover, e, b)))
        });
        say("carrier_desc", || crate::face_normal::face_carrier_desc(&body, cap).is_some());
        for (u, v, off) in [(0.4, -0.7, 0.0), (0.4, -0.7, 0.2), (0.4, -1.4, -0.1)] {
            say(&format!("outward_normal off {off} at {v}"), || {
                let s = body.get_surface(body.get_face(cap).unwrap().surface).unwrap().clone();
                let (p, n) = (s.eval(u, v), s.normal(u, v));
                let got = crate::face_normal::face_outward_normal_at(&body, cap, p + n * off, b);
                (format!("{got:?}"), n)
            });
        }
        say("validate_pcurves", || crate::pcurves::validate_pcurves(&body, b).iter().map(|e| e.to_string()).collect::<Vec<_>>());
        say("mint_pcurves again", || { let mut x = body.clone(); txt(crate::mint_pcurves(&mut x, tol())) });
        say("loop windings", || crate::loop_windings(&body, cap, body.get_surface(body.get_face(cap).unwrap().surface).unwrap(), b).map_err(|e| e.to_string()));
        say("loop joints", || crate::face_loop_joints(&body, cap, b).map_err(|e| format!("{e:?}")));
        for (e, _) in body.edges() {
            say("edge wedge", || crate::edge_wedge(&body, e, b));
        }
        say("cell_region", || crate::cell_region::cell_region(&body, cap, (0.1, 0.2), (-0.5, -0.4), b));
        say("cell_region out", || crate::cell_region::cell_region(&body, cap, (0.1, 0.2), (0.4, 0.5), b));
        say("station", || crate::cell_region::station_region(&body, cap, (0.1, -0.5), b));
        say("chart_region_overlap", || crate::chart_region_overlap(&body, cap, &body, cap, b).map_err(|e| e.to_string()));
        say("min_separation", || {
            let brick = crate::test_support_fixtures::brick::<f64>((3.0, 4.0), (-1.0, 1.0), (-1.0, 0.0), tol());
            let faces = brick.faces().map(|(k, _)| k).collect();
            let side = |body, faces| crate::clearance::Side { body, faces };
            let r = crate::clearance::min_separation(&side(&body, vec![cap]), &side(&brick, faces), false, b, crate::clearance::Budgets { max_cell_depth: 12, max_cell_pairs: 20000 });
            format!("{r:?}")
        });
        say("is_axial", || crate::offset_axial::is_axial(&body, b).map_err(|e| e.to_string()));
        for (what, f) in body.faces() {
            let _ = f;
            say("face_nappe", || crate::offset_nappe::face_nappe(&body, what, b).map_err(|e| e.to_string()));
            say("replace_face_offset", || { let mut x = body.clone(); txt(crate::replace_face::replace_face_offset(&mut x, what, 0.05, tol(), geom_core::WorkAllowance::ONE)) });
            let mv = || vec![crate::ChartMove { faces: vec![what], distance: 0.05 }];
            say("offset_charts_together", || { let mut x = body.clone(); txt(crate::offset_charts_together(&mut x, &mv(), b, tol())) });
            say("offset_surfaces_together", || { let mut x = body.clone(); txt(crate::offset_surfaces_together(&mut x, &mv(), b, tol(), geom_core::WorkAllowance::ONE)) });
            say("offset_planes_together", || { let mut x = body.clone(); txt(crate::offset_planes_together(&mut x, &mv(), b, tol())) });
        }
        say("finish", || crate::finish(crate::Built::of(body.clone()), tol()).map(|_| "OK").map_err(|e| e.to_string()));
        say("transform", || {
            let m = RigidMotion::translation(Vec3::new(1.0, 2.0, 3.0)).unwrap();
            crate::transform_rigid(&body, &m).map(|x| format!("{:?}", x.get_surface(x.get_face(cap).unwrap().surface).unwrap())).map_err(|e| e.to_string())
        });
        say("mirror", || {
            let r = crate::mirror::Reflection::across(Point3::origin(), Vec3::new(1.0, 2.0, 3.0), tol()).unwrap();
            crate::mirror::mirror_body(&body, &r, tol()).map(|x| format!("{:?} sense {:?}", x.get_surface(x.get_face(cap).unwrap().surface).unwrap(), x.get_face(cap).unwrap().sense)).map_err(|e| e.to_string())
        });
        say("revert", || body.revert().map(|x| format!("{:?}", x.get_surface(x.get_face(cap).unwrap().surface).unwrap())).map_err(|e| format!("{e:?}")));
        say("face_pose", || crate::readback::face_pose(&body, cap).map_err(|e| e.to_string()));
        say("face_kind", || crate::readback::face_carrier_kind(&body, cap).map_err(|e| e.to_string()));
        say("unmerged_pairs", || format!("{:?}", crate::merge_faces::unmerged_pairs(&body, b, tol())));
        say("props at-face", || crate::props::face_reading_structural(&body, cap, tol(), 1e-3).map(|x| format!("{x:?}")).map_err(|e| e.to_string()));
        say("uncrossable", || crate::solid_contain::uncrossable(&body, cap).map(|e| e.to_string()));
    }
}

/// Edges stated on a spheroid: its section by a plane, and its touch with a
/// cylinder along the equator, each handed to `mev`; beside the sphere's.
#[test]
fn state_edges_on_a_spheroid() {
    use crate::construction::{Construct as _, FaceSurface, MevSite};
    use geom::Curve3;
    use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    let up = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for (label, ball) in [
        ("sphere", Surface::Sphere { frame: up, radius: geom::Radius::fixture(1.0, tol()) }),
        ("spheroid", Surface::Spheroid { frame: up, radii: SpheroidRadii::fixture(1.0, 0.5, tol()) }),
    ] {
        for (what, other) in [
            ("plane", Surface::Plane { frame: up }),
            ("cylinder", Surface::Cylinder { frame: up, radius: geom::Radius::fixture(1.0, tol()) }),
        ] {
            for tangent in [false, true] {
                let mut body = Body::<f64>::new();
                let seed = body.mvfs(Point3::new(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG).unwrap();
                let k = body.add_surface(ball.clone());
                let o = body.add_surface(other.clone());
                let w = Point3::new(1.0f64.cos(), 1.0f64.sin(), 0.0);
                let pair = SurfacePair::new(k, o);
                let description = if tangent {
                    EdgeDescriptionSpec::TangentIntersection { pair, witness: w }
                } else {
                    EdgeDescriptionSpec::Intersection { pair, selector: CurveSelector::Witness(w) }
                };
                let spec = EdgeCurveSpec {
                    description,
                    carrier: Curve3::circle(Point3::origin(), Vec3::unit_z(), geom_core::Size::fixture(1.0), Vec3::unit_x()),
                    param_start: 0.0,
                    param_end: 2.0,
                };
                say(&format!("mev {label} x {what} tangent={tangent}"), || {
                    let r = body.mev(MevSite::Lone { r#loop: seed.r#loop }, Point3::new(2.0f64.cos(), 2.0f64.sin(), 0.0), spec, tol());
                    r.map(|_| "OK").map_err(|e| format!("{e} ||| {e:?}"))
                });
            }
        }
    }
}

/// A band between two rims, re-charted onto a spheroid through both.
fn zone(s: f64) -> (Body<f64>, FaceKey) {
    let (z0, z1) = (1.0, 2.0);
    let (mut body, wall) = crate::test_support_fixtures::seamless_cone_band(z0, z1, tol());
    let key = body.get_face(wall).unwrap().surface;
    let Surface::Cone { frame, half_angle, .. } = *body.get_surface(key).unwrap() else { panic!() };
    let t = half_angle.get().tan();
    let (r0, r1) = (z0 * t, z1 * t);
    let d = ((r1 * r1 - r0 * r0) / (s * s) + z1 * z1 - z0 * z0) / (2.0 * (z1 - z0));
    let a = (r0 * r0 + s * s * (z0 - d) * (z0 - d)).sqrt();
    let frame = geom::Frame::new(frame.origin() + frame.axis() * d, frame.axis(), frame.u_ref());
    let surface = if s == 1.0 {
        Surface::Sphere { frame, radius: geom::Radius::fixture(a, tol()) }
    } else {
        Surface::Spheroid { frame, radii: SpheroidRadii::fixture(a, a / s, tol()) }
    };
    *body.surfaces.get_mut(key).unwrap() = SurfaceSlot::plain(surface).unwrap();
    (body, wall)
}

/// Check 6's region arm on a face of two loops, and its door on a pole.
#[test]
fn a_face_of_two_loops() {
    for s in [1.0, 2.0, 0.5] {
        let (body, wall) = zone(s);
        say(&format!("two loops, a/c {s}: validate"), || crate::validate(&body).map_err(|e| format!("{e:?}")));
        say(&format!("two loops, a/c {s}: region_errors"), || crate::one_region::region_errors(&body, band(), &[]));
        say(&format!("two loops, a/c {s}: validate_geometric"), || {
            crate::validate_geometric(&body, tol()).map(|_| ()).map_err(|e| e.iter().map(|x| x.to_string()).collect::<Vec<_>>())
        });
        let _ = wall;
    }
    for c in [0.5, 3.0] {
        let (body, cap) = half(c);
        say("door_side at the pole", || crate::one_region::door_side(&body, cap, &[0], Point3::new(0.0, 0.0, -c), band()));
    }
}
