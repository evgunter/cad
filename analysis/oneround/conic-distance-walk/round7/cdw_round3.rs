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
        ("thin300", 400.0, 0.5), ("closed495", 495.0, 494.99), ("closed10", 10.0, 9.9999)];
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
    use geom_brep::curve_face::conic_oracle::exact::Dd;
    // cos and sin of jπ/8 in double-double.
    let half = Dd::of(0.5);
    let r2 = Dd::of(2.0).sqrt();
    let c1 = Dd::of(2.0).add(r2).sqrt().mul(half); // cos π/8
    let s1 = Dd::of(2.0).sub(r2).sqrt().mul(half); // sin π/8
    let c2 = r2.mul(half);
    let table = |j: usize| -> (Dd, Dd) {
        let j = j % 16;
        let (q, k) = (j / 4, j % 4);
        let (c, s) = match k { 0 => (Dd::of(1.0), Dd::of(0.0)), 1 => (c1, s1), 2 => (c2, c2), _ => (s1, c1) };
        match q { 0 => (c, s), 1 => (Dd::of(0.0).sub(s), c), 2 => (Dd::of(0.0).sub(c), Dd::of(0.0).sub(s)), _ => (s, Dd::of(0.0).sub(c)) }
    };
    for (label, c, s) in &rows {
        let p: Vec<&str> = label.split(' ').collect();
        if !(p[1].starts_with("closed")) || p[0] != "near" { continue; }
        if !(p[2].starts_with("wind") || p[2].starts_with("villarceau") || p[2].starts_with("vconst")) { continue; }
        let geom::Surface::Torus { frame, ring } = *s else { continue };
        let (big, r) = (ring.major_radius(), ring.minor_radius());
        let line = geom::Line { origin: frame.origin(), dir: frame.axis_unit() };
        let conic = c.conic().unwrap();
        let degree = if matches!(c, geom::Curve3::Circle(..)) { 2u8 } else { 4u8 };
        let d = geom_brep::conic_distance::ConicDistance::new(&conic, geom_brep::conic_distance::Surface::Torus(line, big, r));
        let m4 = d.poly_fourth(degree);
        let m4dd = d.poly_fourth_dd(degree);
        // Exact: F at the 16 points in double-double.
        let (a, b) = conic.semi_axis_vectors();
        let o = frame.origin();
        let e = conic.point_at(0.0) - o - a;
        let ax = frame.axis_unit().get();
        let dd = |v: f64| Dd::of(v);
        let f: Vec<Dd> = (0..16).map(|j| {
            let (cj, sj) = table(j);
            let q: [Dd; 3] = core::array::from_fn(|i| dd(e.to_array()[i]).add(cj.mul(dd(a.to_array()[i]))).add(sj.mul(dd(b.to_array()[i]))));
            let z = q[0].mul(dd(ax.x)).add(q[1].mul(dd(ax.y))).add(q[2].mul(dd(ax.z)));
            let x: [Dd; 3] = core::array::from_fn(|i| q[i].sub(z.mul(dd(ax.to_array()[i]))));
            let rho = x[0].mul(x[0]).add(x[1].mul(x[1])).add(x[2].mul(x[2])).sqrt();
            let y = rho.sub(dd(big));
            let gsq = y.mul(y).add(z.mul(z));
            let gg = gsq.sub(dd(r).mul(dd(r)));
            gg.mul(gg.add(dd(4.0 * big).mul(rho)))
        }).collect();
        let mut exact = 0.0f64;
        for k in 1..=usize::from(degree) {
            let (mut cc, mut ss) = (Dd::of(0.0), Dd::of(0.0));
            for j in 0..16 { let (cj, sj) = table(j * k); cc = cc.add(f[j].mul(cj)); ss = ss.add(f[j].mul(sj)); }
            let amp = (cc.to_f64().powi(2) + ss.to_f64().powi(2)).sqrt() / 8.0;
            exact += (k as f64).powi(4) * amp;
        }
        // The cofactor's floor round the turn, sampled.
        let kfloor = (0..2000).map(|i| { let th = i as f64 * core::f64::consts::TAU / 2000.0; let dl = d.value(th); if dl.abs() < 1e-30 { f64::INFINITY } else { d.poly_value(th) / dl } }).fold(f64::INFINITY, f64::min);
        let w4 = (core::f64::consts::PI / 16.0).powi(4) / 24.0;
        let u = f64::EPSILON / 2.0;
        let metres = (m4 - exact).abs() * w4 / kfloor;
        let mdd = (m4dd - exact).abs() * w4 / kfloor;
        println!("{label}\tdeg {degree}\tbuilt u*box {:.3e}\t(i) dd u*box {:.3e}\t(ii) 32 pieces u*box {:.3e}", metres / (u * 1000.0), mdd / (u * 1000.0), metres / 16.0 / (u * 1000.0));
    }
}
