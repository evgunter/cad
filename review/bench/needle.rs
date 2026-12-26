use geom::Curve3;
use geom_brep::curve_pair::{MeetingKind, Hit, Span, meet};
use geom_core::{Band, Point3, Size, Vec3};
use core::f64::consts::PI;
fn main() {
    let eps = 1e-9;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    // needle a x b touched at `s` from outside by a circle of radius r, at the origin, the needle's normal up
    let mut n = [0usize; 3];
    for i in 0..4000u32 {
        let f = |k: u32, lo: f64, hi: f64| { let u = f64::from(i.wrapping_mul(2654435761u32.wrapping_add(k * 97)) >> 8) / f64::from(1u32 << 24); lo * (hi / lo).powf(u) };
        let (a, b, r) = (f(1, 1e6, 3e9) * eps, f(2, 3.0, 80.0) * eps, f(3, 50.0, 1e5) * eps);
        let s = f(4, 1e-3, 0.3) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let (sn, cs) = s.sin_cos();
        let nn = Vec3::new(cs / a, sn / b, 0.0).normalize();
        // frame turned so that nn is up
        let x = Vec3::new(nn.y, nn.x, 0.0);
        let y = Vec3::new(-x.y, x.x, 0.0);
        let c = -(x * (a * cs) + y * (b * sn));
        let z = Vec3::new(0.0, 0.0, 1.0);
        let needle = Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(Point3::new(c.x, c.y, 0.0), z, x), Size::fixture(a), Size::fixture(b)));
        let circle = Curve3::circle(Point3::new(0.0, r, 0.0), z, Size::fixture(r), Vec3::new(1.0, 0.0, 0.0));
        let at = -0.5 * PI;
        let Ok(m) = meet(&Span::new(&circle, (at - PI, at + PI)), &Span::new(&needle, (s - PI, s + PI)), band) else { n[0] += 1; continue };
        for p in &m.points {
            let (MeetingKind::Touch { parting }, Hit::On { t, .. }) = (p.kind, p.on_a) else { continue };
            n[1] += 1;
            let (lo, hi) = (parting.ends[0].0 - t, parting.ends[1].0 - t);
            // a place of the circle `x` along it stands about x*x/2r off
            let thick = 2.0 * b * s.abs() / eps; if std::env::args().nth(1).is_some_and(|v| { let v: f64 = v.parse().unwrap(); !(thick > v && thick < 2.0 * v) }) { continue }
            let off = |x: f64| (x * r).powi(2) / (2.0 * r) / eps;
            if off(lo.abs().min(hi.abs())) < 0.9 { n[2] += 1; if n[2] <= 1 { println!("needle {:.4e} x {:.2} circle {:.1} (eps), s {s:.5}, meetings {}: the circle's arc {lo:e} {hi:e}, its short end {:.2e} eps off", a / eps, b / eps, r / eps, m.points.len(), off(lo.abs().min(hi.abs()))); } }
        }
    }
    println!("refused {}, touches {}, a short end within the zero {}", n[0], n[1], n[2]);
}
