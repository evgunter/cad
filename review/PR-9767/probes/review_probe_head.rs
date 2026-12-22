//! REVIEW PROBE (PR 9767), head only: every point `face_inside` mints is
//! checked against an oracle written apart from the placement door.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr, unused)]

use crate::test_support_fixtures::*;
use crate::{Body, FaceKey};
use geom_core::{Band, Point3, Tol};

fn band() -> Band { Band::linear(Tol::witness()).unwrap() }

fn in_poly(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
    // strictly inside, by crossing number; a point within 1e-9 of an edge is not inside.
    let n = poly.len();
    let mut inside = false;
    for i in 0..n {
        let (x0, y0) = poly[i];
        let (x1, y1) = poly[(i + 1) % n];
        let (dx, dy) = (x1 - x0, y1 - y0);
        let t = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        let d = ((x - x0 - t * dx).powi(2) + (y - y0 - t * dy).powi(2)).sqrt();
        if d < 1e-9 { return false; }
        if (y0 > y) != (y1 > y) && x < x0 + (y - y0) * dx / dy { inside = !inside; }
    }
    inside
}

/// Returns the count of minted points the oracle rejects.
fn check(name: &str, body: &Body<f64>, face: FaceKey, oracle: impl Fn(Point3<f64>) -> bool) -> usize {
    let inside = crate::face_reach::face_inside(body, face, band());
    let mut bad = 0;
    let mut pts = String::new();
    for p in &inside {
        let q = p.point();
        let ok = oracle(q);
        if !ok { bad += 1; }
        pts.push_str(&format!(" {}({:.4},{:.4},{:.4}){:?}/{}", if ok { "" } else { "BAD" }, q.x, q.y, q.z, p.how(), if p.margin().is_some() { "m" } else { "-" }));
    }
    eprintln!("PROBE inside {name} face={face:?} minted={} bad={bad}:{pts}", inside.len());
    bad
}

const PROFILES: [(&str, &[(f64, f64)]); 7] = [
    ("square", &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]),
    ("L", &[(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (1.0, 1.0), (1.0, 3.0), (0.0, 3.0)]),
    ("thinL", &[(0.0, 0.0), (3.0, 0.0), (3.0, 0.1), (0.1, 0.1), (0.1, 3.0), (0.0, 3.0)]),
    ("U", &[(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (2.0, 2.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)]),
    ("deepU", &[(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (2.9, 3.0), (2.9, 0.1), (0.1, 0.1), (0.1, 3.0), (0.0, 3.0)]),
    ("plus", &[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (3.0, 1.0), (3.0, 2.0), (2.0, 2.0), (2.0, 3.0), (1.0, 3.0), (1.0, 2.0), (0.0, 2.0), (0.0, 1.0), (1.0, 1.0)]),
    ("star", &[(0.0, 0.0), (1.5, 0.4), (3.0, 0.0), (2.6, 1.5), (3.0, 3.0), (1.5, 2.6), (0.0, 3.0), (0.4, 1.5)]),
];

#[test]
#[ignore = "review probe"]
fn rph_inside_prisms() {
    let tol = Tol::witness();
    let mut bad = 0;
    for (name, profile) in PROFILES {
        let body = prism_z::<f64>(profile, 0.0, 1.0, tol).body;
        for (f, _) in body.faces() {
            let Ok(geom::Surface::Plane { frame }) = body.proven_face(f).surface().cloned() else { continue };
            let n = frame.axis();
            let o = frame.origin();
            if n.z.abs() > 0.5 {
                let z = o.z;
                bad += check(&format!("{name}/cap z={z}"), &body, f, |q| (q.z - z).abs() < 1e-9 && in_poly(profile, q.x, q.y));
            } else {
                // a side wall over one profile segment: on its plane, 0<z<1, and its foot strictly inside the segment.
                let verts = crate::face_reach::face_witnesses(&body, f).unwrap();
                let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                let dir = geom_core::Vec3::new(-n.y, n.x, 0.0);
                for v in &verts { let s = (*v - o).dot(dir); lo = lo.min(s); hi = hi.max(s); }
                bad += check(&format!("{name}/wall"), &body, f, |q| ((q - o).dot(n)).abs() < 1e-9 && q.z > 1e-9 && q.z < 1.0 - 1e-9 && (q - o).dot(dir) > lo + 1e-9 && (q - o).dot(dir) < hi - 1e-9);
            }
        }
    }
    assert_eq!(bad, 0, "a point minted inside a face lies outside it");
}

#[test]
#[ignore = "review probe"]
fn rph_inside_holed() {
    let tol = Tol::witness();
    let mut bad = 0;
    for (w, holes) in [(4.0, vec![2.0]), (6.0, vec![3.0]), (6.0, vec![1.5, 4.5]), (3.0, vec![1.5])] {
        let body = holed_block::<f64>(w, &holes, tol);
        for (f, _) in body.faces() {
            let Ok(geom::Surface::Plane { frame }) = body.proven_face(f).surface().cloned() else { continue };
            let n = frame.axis();
            let o = frame.origin();
            let in_hole = |x: f64, y: f64| holes.iter().any(|c| (x - c).abs() <= 0.5 + 1e-9 && (y - 1.0).abs() <= 0.5 + 1e-9);
            if n.z.abs() > 0.5 {
                bad += check(&format!("holed{w}/{holes:?}/cap z={}", o.z), &body, f, |q| (q.z - o.z).abs() < 1e-9 && q.x > 0.0 && q.x < w && q.y > 0.0 && q.y < 2.0 && !in_hole(q.x, q.y));
            } else {
                // outer walls and hole walls: on the plane, 0<z<2, inside the block's box, and on a wall of the hole or the box.
                let verts = crate::face_reach::face_witnesses(&body, f).unwrap();
                let dir = geom_core::Vec3::new(-n.y, n.x, 0.0);
                let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                for v in &verts { let s = (*v - o).dot(dir); lo = lo.min(s); hi = hi.max(s); }
                bad += check(&format!("holed{w}/{holes:?}/wall"), &body, f, |q| ((q - o).dot(n)).abs() < 1e-9 && q.z > 1e-9 && q.z < 2.0 - 1e-9 && (q - o).dot(dir) > lo + 1e-9 && (q - o).dot(dir) < hi - 1e-9);
            }
        }
    }
    let (body, top, _) = box_with_a_lone_ring(tol);
    bad += check("lone-ring top", &body, top, |q| (q.z - 1.0).abs() < 1e-9 && q.x > 0.0 && q.x < 1.0 && q.y > 0.0 && q.y < 1.0 && ((q.x - 0.5).abs() > 1e-9 || (q.y - 0.5).abs() > 1e-9));
    assert_eq!(bad, 0, "a point minted inside a face lies outside it");
}

#[test]
#[ignore = "review probe"]
fn rph_inside_curved() {
    let tol = Tol::witness();
    let mut bad = 0;
    for z in [0.5, -0.5, 0.0, 0.95, -0.95, 0.999] {
        let (body, cap) = sphere_cap(z, tol);
        bad += check(&format!("sphere_cap z={z}"), &body, cap, |q| ((q.x * q.x + q.y * q.y + q.z * q.z).sqrt() - 1.0).abs() < 1e-9 && q.z < z - 1e-9);
        for (f, _) in body.faces() { if f != cap { bad += check(&format!("sphere_cap z={z} disc"), &body, f, |q| (q.z - z).abs() < 1e-9 && q.x * q.x + q.y * q.y < 1.0 - z * z - 1e-9); } }
    }
    for (alpha, z) in [(0.3_f64, 1.0), (core::f64::consts::FRAC_PI_4, 1.0), (1.2, 1.0), (0.05, 2.0)] {
        let (body, cap) = cone_cap(alpha, z, tol);
        bad += check(&format!("cone_cap a={alpha} z={z}"), &body, cap, |q| { let rho = (q.x * q.x + q.y * q.y).sqrt(); (rho - q.z * alpha.tan()).abs() < 1e-9 && q.z >= -1e-12 && q.z < z - 1e-9 });
    }
    for (z0, z1) in [(0.5, 1.5), (0.1, 3.0), (1.0, 1.001)] {
        let (body, f) = seamless_cone_band(z0, z1, tol);
        bad += check(&format!("cone_band {z0}..{z1}"), &body, f, |q| { let rho = (q.x * q.x + q.y * q.y).sqrt(); (rho - q.z).abs() < 1e-9 && q.z > z0 + 1e-9 && q.z < z1 - 1e-9 });
    }
    for (name, body) in [("seamless_drum", seamless_drum::<f64>(1.0, 2.0, tol)), ("seamed_drum", seamed_drum::<f64>(1.0, 2.0, tol)), ("flat_drum", seamless_drum::<f64>(3.0, 0.1, tol)), ("tall_drum", seamed_drum::<f64>(0.1, 5.0, tol))] {
        let (r, h) = match name { "flat_drum" => (3.0, 0.1), "tall_drum" => (0.1, 5.0), _ => (1.0, 2.0) };
        for (f, _) in body.faces() {
            match body.proven_face(f).surface().cloned() {
                Ok(geom::Surface::Plane { frame }) => { let z = frame.origin().z; bad += check(&format!("{name} cap z={z}"), &body, f, |q| (q.z - z).abs() < 1e-9 && q.x * q.x + q.y * q.y < r * r - 1e-9); }
                Ok(geom::Surface::Cylinder { .. }) => { bad += check(&format!("{name} wall"), &body, f, |q| ((q.x * q.x + q.y * q.y).sqrt() - r).abs() < 1e-9 && q.z > 1e-9 && q.z < h - 1e-9); }
                _ => {}
            }
        }
    }
    let (body, cap, _) = half_disc_cap(0.0, tol);
    bad += check("half_disc", &body, cap, |q| q.z.abs() < 1e-9 && q.y > 1e-9 && q.x * q.x + q.y * q.y < 1.0 - 1e-9);
    for (u0, u1) in [(-1.5707963267948966, 1.5707963267948966), (-2.5, 2.5), (2.0, 4.5), (0.1, 0.2), (-3.0, 3.0), (5.0, 7.5)] {
        let mut body = Body::<f64>::new();
        let f = cyl_wall_sheet(&mut body, CylFrame::canonical(1.0), (u0, u1), (-0.5, 0.5), tol);
        let fr = CylFrame::canonical(1.0);
        // the sheet's own chart: a point is inside where some (u, v) of the open rectangle evaluates to it.
        bad += check(&format!("cyl_sheet u={u0}..{u1}"), &body, f, |q| {
            let n = 20000;
            (1..n).any(|i| { let u = u0 + (u1 - u0) * (i as f64) / (n as f64); let p: Point3<f64> = fr.at(u, 0.0); let r: Point3<f64> = fr.at(u, 1.0); let ax = r - p; let v = (q - p).dot(ax) / ax.dot(ax); let foot = p + ax * v; (q - foot).norm() < (u1 - u0) / (n as f64) * 1.01 && v > -0.5 + 1e-9 && v < 0.5 - 1e-9 })
        });
    }
    assert_eq!(bad, 0, "a point minted inside a face lies outside it");
}

/// The row's cylinders: which point decides `Two`, and where it stands.
#[test]
#[ignore = "review probe"]
fn rph_cylinders_two_point() {
    let tol = Tol::witness();
    let band = band();
    let half = core::f64::consts::FRAC_PI_2;
    for k in [5.0, 9.0, 10.0, 14.0, 19.0, 20.0, 30.0] {
        let theta = k * band.zero();
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
        let mut b = Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let read = crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band);
        let what = match &read {
            Ok(Ok(crate::boolean::PairVerdict::Two(two))) => { let q = two.point().point(); format!("Two at ({:.6},{:.6},{:.6}) floor={:.3}eps margin={:?}", q.x, q.y, q.z, two.floor() / band.zero(), two.margin()) }
            other => { let s = format!("{other:?}"); s.chars().take(60).collect() }
        };
        eprintln!("PROBE cyl2 k={k} {what}");
        for (n, body, f) in [("a", &a, fa), ("b", &b, fb)] {
            let ins = crate::face_reach::face_inside(body, f, band);
            let pts: Vec<String> = ins.iter().map(|p| { let q = p.point(); format!("({:.4},{:.4},{:.4})", q.x, q.y, q.z) }).collect();
            let known: Vec<String> = crate::face_reach::face_region(body, f, band).unwrap().known().iter().map(|p| { let q = p.point(); format!("({:.3},{:.3},{:.3})", q.x, q.y, q.z) }).collect();
            eprintln!("PROBE cyl2 k={k} face {n}: inside={pts:?} known={known:?} faces_in_body={}", body.faces().count());
        }
    }
}
