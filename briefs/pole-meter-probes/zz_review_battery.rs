//! Review battery driver: reads body specs, prints props' readings.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use geom::{Curve3, Surface};
use geom_brep::props::{LoopEdge, boundary_material_sign_loops, curved_face_loops, curved_face, boundary_material_sign};
use geom_core::Band;

fn nums(s: &str) -> Vec<f64> {
    s.split_whitespace().map(|x| x.parse::<f64>().unwrap()).collect()
}

/// Line format: `id | eps k | cx cy cz R | loop ; loop` where a loop is
/// `edge , edge` and an edge is `Cx Cy Cz ax ay az rho ux uy uz a b`.
#[test]
fn zz_review_battery() {
    let Ok(path) = std::env::var("REVIEW_BODIES") else { return };
    let out_path = std::env::var("REVIEW_OUT").unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    let mut out = String::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        let id = parts[0].trim();
        let band: Band = crate::shared::tol::band();
        let s = nums(parts[2]);
        let sphere: Surface<f64> = Surface::Sphere {
            frame: geom::Frame::new(p3(s[0], s[1], s[2]), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture_at(s[3], geom_core::Tol::witness()),
        };
        let loops: Vec<Vec<LoopEdge<f64>>> = parts[3]
            .split(';')
            .map(|lp| {
                let es: Vec<&str> = lp.split(',').collect();
                let n = es.len() as u32;
                es.iter()
                    .enumerate()
                    .map(|(i, e)| {
                        let v = nums(e);
                        let c = Curve3::circle(
                            p3(v[0], v[1], v[2]),
                            v3(v[3], v[4], v[5]),
                            geom_core::Size::fixture(v[6]),
                            v3(v[7], v[8], v[9]),
                        );
                        edge(c, v[10], v[11], i as u32, (i as u32 + 1) % n)
                    })
                    .collect()
            })
            .collect();
        let refs: Vec<&[LoopEdge<f64>]> = loops.iter().map(|l| l.as_slice()).collect();
        let res = std::panic::catch_unwind(|| {
            let sign = if refs.len() == 1 {
                boundary_material_sign(&sphere, refs[0], band)
            } else {
                boundary_material_sign_loops(&sphere, &refs, band)
            };
            let faces: Vec<String> = [true, false]
                .iter()
                .map(|&sense| {
                    let r = if refs.len() == 1 {
                        curved_face(&sphere, refs[0], sense, band).map(|c| c.area)
                    } else {
                        curved_face_loops(&sphere, &refs, sense, band).map(|c| c.area)
                    };
                    format!("{r:?}")
                })
                .collect();
            format!("{sign:?} # {} # {}", faces[0], faces[1])
        });
        let res = res.unwrap_or_else(|_| "PANIC # PANIC # PANIC".to_string());
        out.push_str(&format!("{id} # {res}\n"));
    }
    std::fs::write(out_path, out).unwrap();
}

// ---------------------------------------------------------------------------------------------
// A liftable row: a valid face, both poles off it, whose loop holds a small arc the north pole
// is inside and in band of, the pole further than the band from the loop itself.

use crate::shared::surf;
use crate::shared::tol::{band, eps};
use geom_brep::props::{MaterialSign, PropsError};
use geom_core::{Point3, Sign, Vec3};

fn on_unit(axis: Vec3<f64>, beta: f64, u_ref: Vec3<f64>) -> (Curve3<f64>, impl Fn(f64) -> Point3<f64>) {
    let centre = p3(axis.x * beta.cos(), axis.y * beta.cos(), axis.z * beta.cos());
    let v = axis.cross(u_ref);
    let rho = beta.sin();
    (
        Curve3::circle(centre, axis, geom_core::Size::fixture(rho), u_ref),
        move |t: f64| centre + (u_ref * t.cos() + v * t.sin()) * rho,
    )
}

fn angle(a: Vec3<f64>, b: Vec3<f64>) -> f64 {
    a.cross(b).norm().atan2(a.dot(b))
}

/// The great-circle arc from `from` to `to`, the shorter way, or the longer.
fn great(from: Point3<f64>, to: Point3<f64>, long: bool, a: u32, b: u32) -> LoopEdge<f64> {
    let o = p3(0.0, 0.0, 0.0);
    let (f, t): (Vec3<f64>, Vec3<f64>) = (from - o, to - o);
    let axis = f.cross(t).normalize();
    let c = Curve3::circle(o, axis, geom_core::Size::fixture(1.0), f);
    if long {
        edge(c, 0.0, angle(f, t) - core::f64::consts::TAU, a, b)
    } else {
        edge(c, 0.0, angle(f, t), a, b)
    }
}

/// A bulb about the north pole of the unit sphere, in units of `u` radians: an arc of the circle of
/// angular radius `9u` about the point `u` off the pole toward `−x`, all of it but `77°` either side
/// of `+x`; from its ends, arcs of a circle about the point `2u` toward `+x` out to `±35°`; from
/// there two meridians to colatitude 1, joined the long way round, past the south pole. The pole is
/// `8u` inside the first circle, `8.83u` from the first arc's ends, and the face is the side of the
/// loop that holds neither pole.
fn bulb(u: f64) -> Vec<LoopEdge<f64>> {
    let o = p3(0.0, 0.0, 0.0);
    let g = 77.0_f64.to_radians();
    let w = 35.0_f64.to_radians();
    let (c1, at1) = on_unit(v3(-u.sin(), 0.0, u.cos()), 9.0 * u, v3(u.cos(), 0.0, u.sin()));
    let (vp, vm) = (at1(g), at1(-g));
    let a2: Vec3<f64> = v3((2.0 * u).sin(), 0.0, (2.0 * u).cos());
    let u2: Vec3<f64> = v3((2.0 * u).cos(), 0.0, -(2.0 * u).sin());
    let b2 = angle(a2, vp - o);
    let (c2, at2) = on_unit(a2, b2, u2);
    let tp = (vp - o).dot(a2.cross(u2)).atan2((vp - o).dot(u2));
    let (wp, wm) = (at2(w), at2(-w));
    let far = |x: Point3<f64>| {
        let d: Vec3<f64> = v3(x.x, x.y, 0.0).normalize();
        p3(d.x * 1.0_f64.sin(), d.y * 1.0_f64.sin(), 1.0_f64.cos())
    };
    let _ = vm;
    vec![
        edge(c1, core::f64::consts::TAU - g, g, 0, 1),
        edge(c2.clone(), tp, w, 1, 2),
        great(wp, far(wp), false, 2, 3),
        great(far(wp), far(wm), true, 3, 4),
        great(far(wm), wm, false, 4, 5),
        edge(c2, -w, -tp, 5, 0),
    ]
}

/// **A pole inside a small arc's circle, in band of the circle and clear of the loop, reads its
/// side.** Red on the frozen head: `Err(SphereLoop { what: "props_sphere_pole_arc_leads" })` from
/// every reader; the merge base reads `Encoded(Positive)` and measures the face.
#[test]
fn zz_a_pole_inside_a_small_arcs_circle_and_in_its_band_reads_its_side() {
    let edges = bulb(1.2 * eps());
    let sphere = surf::sphere(1.0);
    let got = (
        geom_brep::props::boundary_material_sign(&sphere, &edges, band()),
        geom_brep::props::curved_face(&sphere, &edges, true, band()).map(|c| c.area),
        geom_brep::props::curved_face(&sphere, &edges, false, band()).map(|c| c.area),
    );
    eprintln!("REVIEW-ROW {got:?}");
    assert_eq!(got.0, Ok(MaterialSign::Encoded(Sign::Positive)), "the face holds neither pole");
    assert!(got.1.is_ok(), "the face measures under its bit: {:?}", got.1);
    assert_eq!(got.2, Err(PropsError::SenseContradicted));
}
