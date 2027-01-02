//! What `crossing_along` and `root_along` answer where a carrier crosses a surface at the vertex and touches it elsewhere.
use geom::{Curve3, Surface};
use geom_core::{Band, KnotVector, Point3, Tol, Vec3};
fn main() {
    let band = Band::linear(Tol::witness()).unwrap();
    let about = |at, axis| geom::Frame::new(at, axis, Vec3::unit_y());
    let round = Surface::Cylinder { frame: about(Point3::origin(), Vec3::unit_z()), radius: geom::Radius::fixture(1.0, Tol::witness()) };
    let plane = Surface::Plane { frame: about(Point3::origin(), Vec3::unit_z()) };
    // in by the side, out by it again, then over the top, `near` it at x = 0
    let over = |near: f64| {
        let top = 1.0 + near;
        let net = [(-1.5, 0.2), (-0.5, 0.2), (-0.5, top), (0.25, top), (1.0, top)].map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
        let knots = KnotVector::clamped([vec![0.0; 3], vec![0.5; 2], vec![1.0; 3]].concat(), 2).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(knots, net, vec![1.0; 5]).unwrap()))
    };
    // z = (x - 1)^2 (x + 1) as a cubic: crosses z = 0 at -1 and touches it at 1
    let cubic = |near: f64| {
        let knots = KnotVector::clamped([vec![0.0; 4], vec![1.0; 4]].concat(), 3).unwrap();
        // blossom of (x-1)(x-1)(x+1) over [-1.5, 2]
        let b = |p: f64, q: f64, r: f64| ((p-1.)*(q-1.)*(r+1.) + (p-1.)*(r-1.)*(q+1.) + (q-1.)*(r-1.)*(p+1.)) / 3.0 + near;
        let (l, h) = (-1.5, 2.0);
        let zs = [b(l,l,l), b(l,l,h), b(l,h,h), b(h,h,h)];
        let net = (0..4).map(|k| Point3::new(l + (h-l)*k as f64/3.0, 0.0, zs[k])).collect();
        Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(knots, net, vec![1.0; 4]).unwrap()))
    };
    for near in [0.0, 1e-12, 3e-9, 1e-6] {
        let c = over(near);
        let p = (c.eval(0.2), 0.2, band.zero());
        println!("near {near:e}: round {:?}", topo::crossing_along(&round, &c, p, (0.0, 1.0), band));
        let c = cubic(near);
        let t = 0.5 / 3.5;
        println!("   plane {:?}", topo::root_along(&plane, &c, t, (&c, (0.0, 1.0)), band));
    }
}
