//! What only the changed tree has: the charged radius and the height off a
//! spheroid, against distances solved here.
use crate::Rng;
use geom::{Frame, SpheroidRadii, Surface};
use geom_brep::BesideSpheroid;
use geom_core::{Point3, Tol, Vec3};

/// The distance of `(x, y)` from the ellipse of semi-axes `(a, b)`, and
/// whether it is outside: bisection on the multiplier (Eberly).
fn off((a, b): (f64, f64), (x, y): (f64, f64)) -> f64 {
    let (mut x, mut y, mut a, mut b) = (x.abs(), y.abs(), a, b);
    if a < b { (x, y, a, b) = (y, x, b, a); }
    let out = (x / a).powi(2) + (y / b).powi(2) > 1.0;
    let d = if y > 0.0 {
        if x > 0.0 {
            // s in units of b^2.
            let (z0, z1, r0) = (x / a, y / b, (a / b).powi(2));
            let (n0, mut lo) = (r0 * z0, z1 - 1.0);
            let mut hi = if out { n0.hypot(z1) - 1.0 } else { 0.0 };
            for _ in 0..1100 {
                let s = 0.5 * (lo + hi);
                if s == lo || s == hi { break; }
                let g = (n0 / (s + r0)).powi(2) + (z1 / (s + 1.0)).powi(2) - 1.0;
                if g > 0.0 { lo = s } else { hi = s }
            }
            let s = 0.5 * (lo + hi);
            // The offset from the foot, without the difference of near ones.
            (s * x / (s + r0)).hypot(s * y / (s + 1.0))
        } else { (y - b).abs() }
    } else {
        let (n, d) = (a * x, a * a - b * b);
        if n < d { let q = n / d; (a * q - x).hypot(b * (1.0 - q * q).sqrt()) } else { (x - a).abs() }
    };
    if out { d } else { -d }
}

fn egg(r: &mut Rng) -> (Surface<f64>, (f64, f64)) {
    let big = r.lg(1e-2, 100.0);
    let small = big / r.lg(1.0001, 100.0);
    let (a, c) = if r.u() < 0.5 { (big, small) } else { (small, big) };
    let radii = SpheroidRadii::fixture(a, c, Tol::witness());
    let frame = Frame::new(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    (Surface::Spheroid { frame, radii }, (a, c))
}

pub fn charge(seed: u64, count: u64) {
    let mut r = Rng(seed);
    let (mut thin, mut over, mut tight) = (0, 0, f64::INFINITY);
    let mut worst = f64::INFINITY;
    for i in 0..count {
        let (s, (a, c)) = egg(&mut r);
        let v = match r.u() { x if x < 0.15 => core::f64::consts::FRAC_PI_2, x if x < 0.3 => 0.0, x if x < 0.6 => core::f64::consts::FRAC_PI_2 - r.lg(1e-6, 1.0), _ => r.r(-1.57, 1.57) };
        let p = s.eval(0.0, v);
        let slope = match r.u() { x if x < 0.2 => 1.0, x if x < 0.5 => r.u(), _ => r.lg(1e-7, 1.0) };
        let reach = a.max(c) * r.lg(1e-6, 3.0);
        let big = BesideSpheroid::at(&s, p).unwrap().charged_radius(slope, reach);
        let l = (slope * big / 2.0).min(reach);
        // Every principal radius within 1.118 l of the point.
        let at = |v: f64| { let (x, h) = (v.cos(), v.sin()); let w2 = (a * h).powi(2) + (c * x).powi(2); (w2.powf(1.5) / (a * c)).min(a * w2.sqrt() / c) };
        let mut least = f64::INFINITY;
        for k in 0..=4000 {
            let w = -1.5707963267948966 + 3.141592653589793 * f64::from(k) / 4000.0;
            let d = ((a * (w.cos() - v.cos())).powi(2) + (c * (w.sin() - v.sin())).powi(2)).sqrt();
            if d <= 1.118 * l { least = least.min(at(w)); }
        }
        for k in -200..=200 {
            let w = v + f64::from(k) / 200.0 * 2.0 * l / (a * v.sin()).hypot(c * v.cos()).max(1e-12);
            let d = ((a * (w.cos() - v.cos())).powi(2) + (c * (w.sin() - v.sin())).powi(2)).sqrt();
            if d <= 1.118 * l { least = least.min(at(w)); }
        }
        if least < big * (1.0 - 1e-9) { over += 1; if over < 6 { println!("OVER {i}: a {a:e} c {c:e} v {v} slope {slope:e} reach {reach:e}: charged {big:e}, a radius {least:e} in reach"); } }
        // The ray itself, both ways off the face, along eight azimuths.
        let nrm = Vec3::new(v.cos() / a, 0.0, v.sin() / c).normalize();
        let along = Vec3::new(-nrm.z, 0.0, nrm.x);
        let across = Vec3::new(0.0, 1.0, 0.0);
        for k in 0..8 {
            let t = f64::from(k) * core::f64::consts::FRAC_PI_4;
            let tang = along * t.cos() + across * t.sin();
            for side in [1.0, -1.0] {
                let q = p - Point3::origin() + (tang * (1.0 - slope * slope).sqrt() + nrm * (slope * side)) * l;
                let d = off((a, c), (q.x.hypot(q.y), q.z)) * side;
                let g = slope * l - l * l / big;
                let m = (d - g) / g;
                worst = worst.min(m);
                // Coordinates round at 1e-16 of the body.
                if d < g - 1e-9 * g - 1e-14 * a.max(c) { thin += 1; if thin < 6 { println!("THIN {i}: a {a:e} c {c:e} v {v} slope {slope:e} reach {reach:e} side {side}: {d:e} under {g:e}"); } }
                if g > 1e-10 * a.max(c) { tight = tight.min(d / g); }
            }
        }
    }
    println!("# charge {count}: a radius in reach under the charged {over}, a ray nearer than its charge {thin}, least share (past rounding) {tight}, worst {worst:e}");
}

pub fn side(seed: u64, count: u64) {
    use geom_brep::curve_face::carrier_distance::side_at;
    let eps = Tol::witness().eps();
    let mut r = Rng(seed);
    let (mut sign, mut under, mut far, mut near) = (0, 0, 0, 0.0f64);
    let mut shallow = 0.0f64;
    for i in 0..count {
        let (s, (a, c)) = egg(&mut r);
        let least = (a * a / c).min(c * c / a);
        let v = match r.u() { x if x < 0.5 => core::f64::consts::FRAC_PI_2 - r.lg(1e-7, 1.0), _ => r.r(-1.57, 1.57) };
        let nrm = Vec3::new(v.cos() / a, 0.0, v.sin() / c).normalize();
        let h = match r.u() { x if x < 0.5 => eps * r.lg(0.01, 1000.0), _ => a.max(c) * r.lg(1e-8, 2.0) } * if r.u() < 0.5 { 1.0 } else { -1.0 };
        let p = s.eval(0.0, v) + nrm * h;
        let q = p - Point3::origin();
        let d = off((a, c), (q.x.hypot(q.y), q.z));
        let round = 1e-14 * a.max(c);
        let at = side_at(&s, p).unwrap().least;
        if d.abs() > 10.0 * round {
            if at.signum() != d.signum() { sign += 1; if sign < 5 { println!("SIGN {i}: a {a:e} c {c:e} v {v} h {h:e}: {at:e} of {d:e}"); } }
            if at.abs() < d.abs() - round { under += 1; if under < 5 { println!("UNDER {i}: a {a:e} c {c:e} v {v} h {h:e}: {at:e} of {d:e}"); } }
            if d.abs() < least * 0.1 { near = near.max(at.abs() / d.abs() * f64::from(u8::from(d.abs() > 1e4 * round))); }
        }
        if d.abs() <= eps { shallow = shallow.max(at.abs() / eps); if at.abs() > 10.0 * eps { far += 1; if far < 5 { println!("OFF {i}: a {a:e} c {c:e} v {v}: read {at:e}, stands {d:e}"); } } }
    }
    println!("# side {count}: sign {sign}, under {under}, within the zero read off {far} (worst {shallow} eps), worst over-reading beside {near}");
}
