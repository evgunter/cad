//! REVIEW PROBE (PR 9767, delta 1), head only: every point `face_inside` mints is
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

/// Returns the count of minted points the oracle rejects; prints a refusal of the inside region.
fn check(name: &str, body: &Body<f64>, face: FaceKey, oracle: impl Fn(Point3<f64>) -> bool) -> usize {
    let region = crate::face_reach::face_region(body, face, band()).unwrap();
    let base = region.known().len();
    let inside = match crate::face_reach::face_region_inside(body, face, &region, band()) {
        Ok(i) => i,
        Err(e) => { let s = format!("{e:?}"); eprintln!("PROBE inside {name} face={face:?} REFUSED {}", &s[..s.len().min(200)]); return 0; }
    };
    let mut bad = 0;
    let mut pts = String::new();
    let all = inside.region.known();
    for p in &all[base.min(all.len())..] {
        let q = p.point();
        let ok = oracle(q);
        if !ok { bad += 1; }
        pts.push_str(&format!(" {}({:.4},{:.4},{:.4})", if ok { "" } else { "BAD" }, q.x, q.y, q.z));
    }
    eprintln!("PROBE inside {name} face={face:?} known={} minted={} bad={bad}:{pts}", inside.known, all.len() - base.min(all.len()));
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
        { let mut raw = Body::<f64>::new(); let g = cyl_wall_sheet(&mut raw, CylFrame::canonical(1.0), (u0, u1), (-0.5, 0.5), tol); check(&format!("UNSIDED cyl_sheet u={u0}..{u1}"), &raw, g, |_| true); }
        crate::test_support_fixtures::set_sheet_sense(&mut body, f, geom_brep::FaceSense::ALONG, tol);
        let fr = CylFrame::canonical(1.0);
        // the sheet's own chart: a point is inside where some (u, v) of the open rectangle evaluates to it.
        bad += check(&format!("cyl_sheet u={u0}..{u1}"), &body, f, |q| {
            let n = 20000;
            (1..n).any(|i| { let u = u0 + (u1 - u0) * (i as f64) / (n as f64); let p: Point3<f64> = fr.at(u, 0.0); let r: Point3<f64> = fr.at(u, 1.0); let ax = r - p; let v = (q - p).dot(ax) / ax.dot(ax); let foot = p + ax * v; (q - foot).norm() < (u1 - u0) / (n as f64) * 1.01 && v > -0.5 + 1e-9 && v < 0.5 - 1e-9 })
        });
    }
    assert_eq!(bad, 0, "a point minted inside a face lies outside it");
}


fn verdict<T: geom_brep::ScalarLanes>(r: &Result<Result<crate::boolean::PairVerdict<T>, geom_brep::CarrierEqError>, crate::boolean::PairUnread>) -> String {
    match r {
        Ok(Ok(crate::boolean::PairVerdict::Two(two))) => { let q = two.point().point(); format!("Two@({:?},{:?},{:?})", q.x, q.y, q.z).chars().take(60).collect() }
        Ok(Ok(crate::boolean::PairVerdict::One(_))) => "One".into(),
        Ok(Ok(crate::boolean::PairVerdict::TwoKinds)) => "TwoKinds".into(),
        Ok(Err(e)) => { let s = format!("{e:?}"); let m = if s.contains("Unread(") { "Unread" } else if s.contains("Undecided(") { "InBand" } else { "Other" }; format!("{}:{m}", s.split(|c| c == ' ' || c == '{' || c == '(').next().unwrap_or("")) }
        Err(u) => { let s = format!("{u:?}"); format!("unread:{}", &s[..s.len().min(40)]) }
    }
}
fn short(s: &str) -> String { s.split('@').next().unwrap_or("").to_string() }
fn caught<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|p| p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(260).collect())
}
fn ulps(x: f64, n: i32) -> f64 { let mut y = x; for _ in 0..n.unsigned_abs() { y = if n > 0 { y.next_up() } else { y.next_down() }; } y }
fn knife(band: Band) -> Vec<f64> {
    let (e, k) = (band.zero(), band.escalate());
    let mut v = vec![0.0];
    for base in [e, k, 0.5 * e, 2.0 * e, 0.5 * k, 2.0 * k] { for n in [0, 1, -1, 3, -3] { v.push(ulps(base, n)); v.push(-ulps(base, n)); } }
    v
}

/// The mis-sided cylinder of the first review, and the sided one: what the door now says.
#[test]
#[ignore = "review probe"]
fn rpd_cylinders_missided() {
    let tol = Tol::witness();
    let band = band();
    let half = core::f64::consts::FRAC_PI_2;
    for k in [0.5, 1.0, 2.0, 5.0, 9.0, 10.0, 14.0, 19.0, 20.0, 30.0] {
        let theta = k * band.zero();
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
        let mut b = Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let mis = caught(|| verdict(&crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band)));
        crate::test_support_fixtures::set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
        let mut b2 = Body::<f64>::new();
        let fb2 = cyl_wall_sheet(&mut b2, CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
        crate::test_support_fixtures::set_sheet_sense(&mut b2, fb2, !geom_brep::FaceSense::ALONG, tol);
        let sided = caught(|| verdict(&crate::boolean::carrier_pair_decided(&a, fa, &b2, fb2, band)));
        eprintln!("PROBE d1cyl eps={:e} k={k} missided={mis:?} sided={sided:?}", band.zero());
    }
}

/// Knife edges on cylinder pairs: radius, offset and tilt each at the band's edges, a few ulps either side.
#[test]
#[ignore = "review probe"]
fn rpd_knife_cylinders() {
    let tol = Tol::witness();
    let band = band();
    let (e, k) = (band.zero(), band.escalate());
    let mut ks = vec![0.0];
    for base in [e, k] { for n in [0, 1, -1] { ks.push(ulps(base, n)); ks.push(-ulps(base, n)); } }
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut panics = 0;
    for (h, len) in [(core::f64::consts::FRAC_PI_2, 0.5), (1.0, 5.0)] {
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-h, h), (-len, len), tol);
        crate::test_support_fixtures::set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
        for (i, &dr) in ks.iter().enumerate() { for (j, &dx) in ks.iter().enumerate() { for (l, &th) in ks.iter().enumerate() {
            let _ = (i, j, l);
            let mut fr = CylFrame::tilted(1.0 + dr, th);
            fr.origin = Point3::new(dx, 0.0, 0.0);
            let built = caught(|| { let mut b = Body::<f64>::new(); let fb = cyl_wall_sheet(&mut b, fr, (-h, h), (-len, len), tol); crate::test_support_fixtures::set_sheet_sense(&mut b, fb, !geom_brep::FaceSense::ALONG, tol); (b, fb) });
            let Ok((b, fb)) = built else { *tally.entry("unbuilt".into()).or_default() += 1; continue };
            for order in 0..2 {
                let r = caught(|| if order == 0 { verdict(&crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band)) } else { verdict(&crate::boolean::carrier_pair_decided(&b, fb, &a, fa, band)) });
                match r { Ok(v) => *tally.entry(short(&v)).or_default() += 1, Err(p) => { panics += 1; if panics <= 12 { eprintln!("PROBE knifecyl PANIC eps={:e} h={h} len={len} dr={dr:e} dx={dx:e} th={th:e} order={order}: {p}", band.zero()); } } }
            }
        } } }
    }
    eprintln!("PROBE knifecyl eps={:e} panics={panics} tally={tally:?}", band.zero());
}

/// Knife edges on cone pairs: apex shift and slope difference at the band's edges.
#[test]
#[ignore = "review probe"]
fn rpd_knife_cones() {
    let tol = Tol::witness();
    let band = band();
    let ks = knife(band);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut panics = 0;
    for (z0, z1) in [(0.5, 1.5), (0.1, 3.0)] {
        let (a, fa) = seamless_cone_band_on((0.0, 1.0), z0, z1, tol);
        for &da in &ks { for &dk in &ks {
            let built = caught(|| seamless_cone_band_on((da, 1.0 + dk), z0, z1, tol));
            let Ok((b, fb)) = built else { *tally.entry("unbuilt".into()).or_default() += 1; continue };
            for order in 0..2 {
                let r = caught(|| if order == 0 { verdict(&crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band)) } else { verdict(&crate::boolean::carrier_pair_decided(&b, fb, &a, fa, band)) });
                match r { Ok(v) => *tally.entry(short(&v)).or_default() += 1, Err(p) => { panics += 1; if panics <= 12 { eprintln!("PROBE knifecone PANIC eps={:e} z={z0}..{z1} da={da:e} dk={dk:e} order={order}: {p}", band.zero()); } } }
            }
        } }
    }
    eprintln!("PROBE knifecone eps={:e} panics={panics} tally={tally:?}", band.zero());
}

/// Knife edges on plane pairs at both scalars: a cube over a cube, lifted and turned by amounts at the band's edges.
#[test]
#[ignore = "review probe"]
fn rpd_knife_planes() {
    fn at<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(gap: f64, theta: f64, wide: f64, order: usize) -> Result<String, String> {
        let tol = Tol::witness();
        let f = geom_core::test_support::fixture::<T>;
        let (s, c) = theta.sin_cos();
        let map_up = move |x: f64, y: f64, z: f64| { let (dy, dz) = (y - 0.5, z); (x * wide, 0.5 + c * dy - s * dz, 1.0 + gap + s * dy + c * dz) };
        let lower = mapped_cube::<T>(|x, y, z| Point3::new(f(x), f(y), f(z)), tol);
        let upper = mapped_cube::<T>(move |x, y, z| { let (a, b, d) = map_up(x, y, z); Point3::new(f(a), f(b), f(d)) }, tol);
        let l64 = mapped_cube::<f64>(|x, y, z| Point3::new(x, y, z), tol);
        let u64 = mapped_cube::<f64>(move |x, y, z| { let (a, b, d) = map_up(x, y, z); Point3::new(a, b, d) }, tol);
        let (top, bottom) = (face_facing(&l64, 1.0), face_facing(&u64, -1.0));
        caught(|| if order == 0 { verdict(&crate::boolean::carrier_pair_decided(&lower, top, &upper, bottom, band())) } else { verdict(&crate::boolean::carrier_pair_decided(&upper, bottom, &lower, top, band())) })
    }
    let band = band();
    let (e, k) = (band.zero(), band.escalate());
    let mut ks = vec![0.0];
    for base in [e, k] { for n in [0, 1, -1, 4, -4] { ks.push(ulps(base, n)); ks.push(-ulps(base, n)); } }
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut panics = 0;
    for wide in [1.0, 40.0] { for &gap in &ks { for &th in &ks {
        for order in 0..2 {
            for (lane, r) in [("f64", caught(|| at::<f64>(gap, th, wide, order)).and_then(|r| r)), ("ivl", caught(|| at::<geom_core::interval::Interval>(gap, th, wide, order)).and_then(|r| r))] {
                match r { Ok(v) => *tally.entry(format!("{lane}:{}", short(&v))).or_default() += 1, Err(p) => { panics += 1; if panics <= 12 { eprintln!("PROBE knifeplane PANIC {lane} eps={:e} wide={wide} gap={gap:e} th={th:e} order={order}: {p}", band.zero()); } } }
            }
        }
    } } }
    eprintln!("PROBE knifeplane eps={:e} panics={panics} tally={tally:?}", band.zero());
}

/// Knife edges far from the origin: the first sheet's frame origin 900 down its axis, both sheets
/// 900 out in x and y, so the readings carry the session box's float noise.
#[test]
#[ignore = "review probe"]
fn rpd_far_cylinders() {
    let tol = Tol::witness();
    let band = band();
    let (e, k) = (band.zero(), band.escalate());
    let mut ks = vec![0.0];
    for base in [e, k] { for n in [0, 1, -1, 64, -64] { ks.push(ulps(base, n)); ks.push(-ulps(base, n)); } }
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut panics = 0;
    for (ox, oz) in [(0.0, 900.0), (900.0, 0.0), (640.0, 640.0), (0.0, 0.0)] {
        let h = core::f64::consts::FRAC_PI_2;
        let len = 0.5;
        let mut fa_frame = CylFrame::canonical(1.0);
        fa_frame.origin = Point3::new(ox, ox, -oz);
        let built = caught(|| { let mut a = Body::<f64>::new(); let fa = cyl_wall_sheet(&mut a, fa_frame, (-h, h), (oz - len, oz + len), tol); crate::test_support_fixtures::set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol); (a, fa) });
        let Ok((a, fa)) = built else { eprintln!("PROBE farcyl first sheet unbuilt ox={ox} oz={oz}"); continue };
        for &dr in &ks { for &dx in &ks { for &th in &ks {
            let mut fr = CylFrame::tilted(1.0 + dr, th);
            fr.origin = Point3::new(ox + dx, ox, 0.0);
            let built = caught(|| { let mut b = Body::<f64>::new(); let fb = cyl_wall_sheet(&mut b, fr, (-h, h), (-len, len), tol); crate::test_support_fixtures::set_sheet_sense(&mut b, fb, !geom_brep::FaceSense::ALONG, tol); (b, fb) });
            let Ok((b, fb)) = built else { *tally.entry("unbuilt".into()).or_default() += 1; continue };
            for order in 0..2 {
                let r = caught(|| if order == 0 { verdict(&crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band)) } else { verdict(&crate::boolean::carrier_pair_decided(&b, fb, &a, fa, band)) });
                match r { Ok(v) => *tally.entry(short(&v)).or_default() += 1, Err(p) => { panics += 1; if panics <= 12 { eprintln!("PROBE farcyl PANIC eps={:e} ox={ox} oz={oz} dr={dr:e} dx={dx:e} th={th:e} order={order}: {}", band.zero(), p.chars().take(300).collect::<String>()); } } }
            }
        } } }
    }
    eprintln!("PROBE farcyl eps={:e} panics={panics} tally={tally:?}", band.zero());
}
