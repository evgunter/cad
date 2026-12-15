//! Base-against-head battery for the conic distance walk (not committed).
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use geom_core::{Band, Point3, Vec3};
use std::time::Instant;

fn circle(c: [f64; 3], n: [f64; 3], r: f64) -> geom::Curve3<f64> {
    let n = Vec3::from_array(n).normalize();
    let frame = geom::Frame::new(Point3::from_array(c), n, n.orthonormal_basis().0);
    geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(r)))
}
fn ellipse(c: [f64; 3], n: [f64; 3], u: [f64; 3], a: f64, b: f64) -> geom::Curve3<f64> {
    let n = Vec3::from_array(n).normalize();
    let u = Vec3::from_array(u);
    let u = (u - n * u.dot(n)).normalize();
    let frame = geom::Frame::new(Point3::from_array(c), n, u);
    geom::Curve3::Ellipse(geom::Ellipse::new(frame, geom_core::Size::fixture(a), geom_core::Size::fixture(b)))
}
fn torus(o: [f64; 3], big: f64, r: f64) -> geom::Surface<f64> {
    geom::Surface::Torus {
        frame: geom::Frame::new(Point3::from_array(o), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
    }
}
fn sphere(o: [f64; 3], r: f64) -> geom::Surface<f64> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(Point3::from_array(o), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}
fn wall(o: [f64; 3], r: f64) -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::from_array(o), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }

fn verdict(c: &geom::Curve3<f64>, s: &geom::Surface<f64>, band: Band) -> String {
    let span = geom_brep::curve_pair::Span::new(c, (-3.0, 3.0));
    match geom_brep::curve_face::cross(&span, s, band) {
        Ok(x) => {
            let p = format!("{:?}", x.pose);
            let k: String = p.chars().take_while(|c| c.is_alphanumeric()).collect();
            let ts: Vec<String> = x.meetings.iter().map(|m| match m.place {
                geom_brep::curve_face::cross::Place::Solved { t, .. } => format!("{t:e}"),
                geom_brep::curve_face::cross::Place::Proposed(ref p) => format!("{:e}", p.candidate()),
            }).collect();
            format!("ok:{k}:{}:{}", x.meetings.len(), ts.join(","))
        }
        Err(r) => {
            let w = r.windows.first().map(|w| format!("{:?}", w.why)).unwrap_or_default();
            let w: String = w.chars().filter(|c| c.is_alphabetic() || *c == '_' || *c == '{').collect();
            format!("refused:{}:{}", r.found.len(), &w[..w.len().min(90)])
        }
    }
}

fn main() {
    let mut rows: Vec<(String, geom::Curve3<f64>, geom::Surface<f64>)> = Vec::new();
    let offs = [-1e-5, -1e-6, -1e-7, 1e-7, 1e-6, 1e-5];
    // Tori: (label, R, r); tubes 0.25 .. 300, thin, fat, nearly closed.
    let tori = [("t1", 1.0, 0.25), ("t4", 4.0, 1.0), ("thin", 100.0, 0.01), ("t20", 80.0, 20.0),
        ("t300", 600.0, 300.0), ("fat", 1.0, 0.9), ("closed100", 100.0, 99.9), ("closed300", 300.0, 299.99),
        ("thin300", 400.0, 0.5)];
    for &(far, o) in &[("near", [0.0f64, 0.0, 0.0]), ("far", [-150.0f64, 80.0, 40.0])] {
        for &(tl, big, r) in &tori {
            if big + r + o[0].abs() > 990.0 { continue; }
            let s = torus(o, big, r);
            for &sd in &offs {
                for (k, tilt) in [0.0, 1e-3, 0.2].into_iter().enumerate() {
                    // Winding round the tube, centred off the core.
                    rows.push((format!("{far} {tl} wind{k} {sd:e}"), circle(add(o, [big + 1e-3 * r, 0.0, 0.0]), [tilt, 1.0, 0.0], r + 1e-3 * r + sd), s.clone()));
                    // Along the tube, above it.
                    rows.push((format!("{far} {tl} along{k} {sd:e}"), circle(add(o, [0.0, 0.0, r + sd]), [tilt * 1e-3, 0.0, 1.0], big), s.clone()));
                }
                // An ellipse winding the tube.
                rows.push((format!("{far} {tl} wind-ellipse {sd:e}"), ellipse(add(o, [big, 0.0, 0.0]), [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], r + sd, 0.8 * r), s.clone()));
                // Villarceau-like.
                let th = (r / big).asin();
                rows.push((format!("{far} {tl} villarceau {sd:e}"), circle(add(o, [0.0, r, 0.0]), [th.sin(), 0.0, th.cos()], big + sd), s.clone()));
            }
        }
        // A Villarceau circle of (R, r) against the torus (R, r + d): a constant stand-off.
        for &(tl, big, r) in &tori {
            if big + r + o[0].abs() > 990.0 { continue; }
            for &d in &[1e-6, 1e-3] {
                if r + d >= big { continue; }
                let th = (r / big).asin();
                rows.push((format!("{far} {tl} vconst {d:e}"), circle(add(o, [0.0, r, 0.0]), [th.sin(), 0.0, th.cos()], big), torus(o, big, r + d)));
            }
        }
        // Spheres and walls beside the anchor and far from it.
        for &r in &[0.5, 5.0, 100.0] {
            let sp = sphere(o, r);
            let wl = wall(o, r);
            for &sd in &offs {
                let h = 0.6 * r;
                let rc = (r * r - h * h).sqrt();
                rows.push((format!("{far} sphere{r} small-circle {sd:e}"), circle(add(o, [0.0, 0.0, h]), [0.05, 0.0, 1.0], rc + sd), sp.clone()));
                rows.push((format!("{far} sphere{r} ellipse {sd:e}"), ellipse(add(o, [0.0, 0.0, h]), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], rc + sd, 0.7 * rc), sp.clone()));
                rows.push((format!("{far} wall{r} circle {sd:e}"), circle(add(o, [1e-3, 0.0, 0.0]), [0.02, 0.0, 1.0], r + sd), wl.clone()));
                rows.push((format!("{far} wall{r} ellipse {sd:e}"), ellipse(add(o, [0.0, 0.0, 0.0]), [0.3, 0.0, 1.0], [1.0, 0.0, 0.0], r / 0.3f64.cos().recip() + sd, r + sd), wl.clone()));
            }
        }
    }
    for eps in [1e-8, 1e-9, 1e-12] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for (label, c, s) in &rows {
            let p: Vec<&str> = label.split(' ').collect();
            if p[0] != "near" || !(p[1] == "closed100" || p[1] == "closed300" || p[1] == "t1" || p[1] == "thin") || !p[2].starts_with("villarceau") { continue; }
            let t = geom_brep::curve_face::conic_oracle::exact::truth(c, s);
            let speed = c.conic().unwrap().speed_hi();
            for &root in &t.roots {
                for &dm in &[1e-5, 1e-6, 10.0 * eps] {
                    for &sg in &[-1.0f64, 1.0] {
                        let t0 = root + sg * dm / speed;
                        let span = geom_brep::curve_pair::Span::new(c, (t0, t0 + 2.0));
                        let on = t.roots.iter().filter(|&&r| { let x = (r - t0).rem_euclid(core::f64::consts::TAU); x > 0.0 && x < 2.0 }).count();
                        let roots: Vec<String> = t.roots.iter().filter_map(|&r| { let x = (r - t0).rem_euclid(core::f64::consts::TAU); (x > 0.0 && x < 2.0).then(|| format!("{:.15e}", t0 + x)) }).collect();
                        let p = c.conic().unwrap().point_at(t0);
                        let (bigr, rr) = match s { geom::Surface::Torus { ring, .. } => (ring.major_radius(), ring.minor_radius()), _ => (0.0, 0.0) };
                        let d0 = ((p.x * p.x + p.y * p.y).sqrt() - bigr).hypot(p.z) - rr;
                        let fmt = |res: Result<geom_brep::curve_face::cross::Crossings<f64>, geom_brep::curve_face::cross::CrossRefusal<f64>>| match res {
                            Ok(x) => {
                                let ts: Vec<String> = x.meetings.iter().map(|m| match m.place {
                                    geom_brep::curve_face::cross::Place::Solved { t, .. } => format!("{t:.15e}"),
                                    geom_brep::curve_face::cross::Place::Proposed(ref p) => format!("P{:.15e}", p.candidate()),
                                }).collect();
                                format!("ok:{}:{}", x.meetings.len(), ts.join(","))
                            }
                            Err(r) => {
                                let ws: Vec<String> = r.windows.iter().map(|w| { let why = format!("{:?}", w.why); format!("[{:.15e},{:.15e}]{}", w.window.0, w.window.1, &why[..why.len().min(60)]) }).collect();
                                format!("refused:{}:{}", r.found.len(), ws.join(";"))
                            }
                        };
                        let v = fmt(geom_brep::curve_face::cross(&span, s, band));
                        let rr = t0 - sg * dm / speed;
                        let centred = geom_brep::curve_pair::Span::new(c, (rr - 0.5, rr + 0.5));
                        let vc = fmt(geom_brep::curve_face::cross(&centred, s, band));
                        let on = geom_brep::curve_face::carrier_distance::run_on(s, c, (rr, t0), band);
                        let v = format!("{v}\t{vc}\t{on}");
                        let v = format!("{v}\t{t0:.15e}\t{speed:e}\t{d0:e}\t{}", roots.join(","));
                        println!("{eps:e}\t{label}\t{root:.12}\t{dm:e}\t{sg}\ttruth_on_arc {on}\t{v}");
                    }
                }
            }
        }
    }
}
