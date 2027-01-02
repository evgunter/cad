// what image_is_on proves: (a) of data that is no real number; (b) of a row that meets the surface at the asked parameter alone
use rv11992lab::*; use geom::{Frame, Surface};
fn rim<T: Decide>(z: T) -> (Surface<T>, geom_brep::Pcurve<T>) { let (x, up) = (Vec3::unit_x(), Vec3::unit_z()); let b = Band::linear(tol()).unwrap();
    let wall = Surface::Cylinder { frame: Frame::new(Point3::origin(), up, x), radius: geom::Radius::fixture_at(0.5, tol()) };
    let _ = b; let o = T::zero(); let r = geom_brep::Pcurve::Harmonic { u: geom_brep::Channel::Angle { phase: o, winding: 1 }, v: geom_brep::Channel::Free { c: z, a: o, b: o, l: o } }; (wall, r) }
fn plane<T: Decide>(o: Point3<T>, n: Vec3<T>, u: Vec3<T>) -> Surface<T> { Surface::Plane { frame: Frame::new(o, n, u) } }
fn main() { let b = Band::linear(tol()).unwrap();
  over(1.0, |p| { let z = Real::sqrt(p); println!("sqrt(p), p over [-1,1]: value {:?}", z); let (w, r) = rim(z); println!("(a) image on the plane at the same unreal height proved: {}", geom_brep::image_is_on(&r, &w, &plane(Point3::new(Boxed::from_f64(0.0), Boxed::from_f64(0.0), z), Vec3::unit_z(), Vec3::unit_x()), Boxed::from_f64(0.25), b));
    let q = Boxed::from_f64(1.0) / p; let (w, r) = rim(q); println!("(a') the same at height 1/p, p over a box that holds zero: {}", geom_brep::image_is_on(&r, &w, &plane(Point3::new(Boxed::from_f64(0.0), Boxed::from_f64(0.0), q), Vec3::unit_z(), Vec3::unit_x()), Boxed::from_f64(0.25), b)); });
  over(1e-3, |s| { let z = Boxed::from_f64(0.75) + s; let (w, r) = rim(z); let o = Boxed::from_f64(0.0); let at = plane(Point3::new(Boxed::from_f64(0.5), o, z), Vec3::unit_x(), Vec3::unit_y());
    for t in [0.0, 0.25] { println!("(b) plane x = 1/2 touched at t = 0 alone, asked at t = {t}: {}", geom_brep::image_is_on(&r, &w, &at, Boxed::from_f64(t), b)); }
    for off in [0.0, 0.5e-9, 3e-9, 3e-8, 2f64.powi(-60)] { println!("(row) plane {off:e} off: {}", geom_brep::image_is_on(&r, &w, &plane(Point3::new(o, o, z + Boxed::from_f64(off)), Vec3::unit_z(), Vec3::unit_x()), Boxed::from_f64(0.25), b)); }
    println!("(row) plane stays: {}", geom_brep::image_is_on(&r, &w, &plane(Point3::new(o, o, Boxed::from_f64(0.75)), Vec3::unit_z(), Vec3::unit_x()), Boxed::from_f64(0.25), b)); }); }
