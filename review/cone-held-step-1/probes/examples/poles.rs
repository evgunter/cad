#![allow(clippy::all, clippy::pedantic, clippy::restriction, unreachable_pub, missing_docs)]
use geom::{Cone, ConeSlope, Frame, Radius, Surface, SurfacePairing};
use geom_core::{Point3, Tol, Vec3};
fn main() {
    let f = Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
    let s = ConeSlope::fixture(1.0f64);
    let circle = Surface::Cone(Cone::at_circle(f, Radius::fixture(1.0, Tol::witness()), s));
    let apex = Surface::Cone(Cone::at_apex(f, s));
    let (p, v) = topo::chart::Chart::of(&circle).unwrap().poles()[0];
    println!("poles: apex {p:?} at v = {v}; the chart's own point there {:?}; apex_v {}", circle.eval(0.0, v), circle.cone().unwrap().apex_v());
    // topo::chart_region::surface_bits_equal's fold, word for word.
    for (a, b) in [(&apex, &circle), (&circle, &apex)] {
        let SurfacePairing::Analytic(d) = a.paired_with(b) else { panic!() };
        for (n, x, y) in d.pairs() { println!("  {n:?}: {x:?} against {y:?}"); }
        let same = d.pairs().all(|(_, x, y)| x.scalars().zip(y.scalars()).all(|(p, q)| p == q));
        println!("bit-identical: {same}; points at (0, 0.5): {:?} and {:?}", a.eval(0.0, 0.5), b.eval(0.0, 0.5));
    }
    let g = geom::pole_form::cone_generator(f.motion(), s);
    let p = g.eval(0.5);
    println!("mint_band's seam at t = 0.5: {p:?}, off the wall by {:e}", geom_brep::implicit::cone_elevation(circle.cone().unwrap(), None, p));
}
