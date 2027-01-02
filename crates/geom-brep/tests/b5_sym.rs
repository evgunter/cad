//! Review probe: which scalars read a cylinder's and a spheroid's face, and as what.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]
#[path = "b5_probe.rs"]
mod p;
use geom::{Curve3, Frame, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{LoopEdge, curved_face_loops, state_vertex_points};
use geom_core::interval::Interval;
use geom_core::{Band, Decide, Dual64, DualInterval, ParamSymbol, Point3, Real, Size, Sym, Tol, Vec3};
fn cyl<T: Decide>(r: T, h: T) -> String {
    let z = T::zero();
    let (o, k, x) = (Point3::new(z, z, z), Vec3::new(z, z, T::one()), Vec3::new(T::one(), z, z));
    let s = Surface::Cylinder { frame: Frame::new(o, k, x), radius: geom::Radius::fixture(r, Tol::witness()) };
    let w = T::from_f64(1.3);
    let rim = |c: Point3<T>| Curve3::circle(c, k, Size::fixture(r), x);
    let top = Point3::new(z, z, h);
    let (sn, cs) = w.sin_cos();
    let line = |p: Point3<T>| Curve3::line(p, Frame::new(o, k, x).axis_unit());
    let a = Point3::new(r, z, z); let b = Point3::new(r * cs, r * sn, z);
    let e = vec![
        LoopEdge::hand_built(rim(o), z, w, true, 0, 1),
        LoopEdge::hand_built(line(b), z, h, true, 1, 2),
        LoopEdge::hand_built(rim(top), z, w, false, 2, 3),
        LoopEdge::hand_built(line(a), z, h, false, 3, 0),
    ];
    let pts = e.iter().map(LoopEdge::traversal_start).collect();
    let e = state_vertex_points(e, pts).unwrap();
    format!("{:?}", curved_face_loops(&s, &[&e], FaceSense::ALONG, Band::linear_at(Tol::witness(), 1e-9).unwrap()).map(|r| (r.area, r.flux)))
}
#[test]
fn sym() {
    let budget = geom_core::sym::SymBudget { max_terms: 64, max_degree: 8 };
    println!("cyl f64 {}", cyl(2.0_f64, 3.0));
    println!("cyl D {}", cyl(Dual64::variable(2.0), Dual64::constant(3.0)));
    let (s, _) = geom_core::sym::with_session(budget, || {
        let r = Sym::param(ParamSymbol::new(test_utils::symbol_id("r")), Dual64::variable(2.0));
        cyl(r, Sym::from_f64(3.0))
    });
    println!("cyl Sym<Dual64> {s}");
    for line in std::fs::read_to_string(std::env::var("B5_IN").unwrap()).unwrap().lines() {
        let c = p::parse(line);
        let d = p::read::<Dual64>(&c, &|i, x| Dual64::new(x, if i == 1 { 1.0 } else { 0.0 }));
        let (sd, _) = geom_core::sym::with_session(budget, || {
            p::read::<Sym<Dual64>>(&c, &|i, x| if i == 1 { Sym::param(ParamSymbol::new(test_utils::symbol_id("k")), Dual64::variable(x)) } else { Sym::from_f64(x) })
                .map(|r| (r.area.value(), r.flux.value()))
        });
        let (sb, _) = geom_core::sym::with_session(budget, || {
            p::read::<Sym<DualInterval>>(&c, &|i, x| if i == 1 { Sym::param(ParamSymbol::new(test_utils::symbol_id("k")), DualInterval::variable(Interval::from_f64(x))) } else { Sym::from_f64(x) })
                .map(|r| (r.area.value().deriv, r.flux.value().deriv))
        });
        let (sf, _) = geom_core::sym::with_session(budget, || p::read::<Sym<f64>>(&c, &|_, x| Sym::from_f64(x)).map(|r| r.area.value()));
        let f = p::read::<f64>(&c, &|_, x| x).map(|r| r.area);
        println!("{}\n  D      {:?}\n  Sym<D> {:?}\n  Sym<DI> {:?}\n  Sym<f> {:?} f {:?}", c.id, d.map(|r| (r.area, r.flux)), sd, sb, sf, f);
    }
}
