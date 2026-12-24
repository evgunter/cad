//! **The contact path decides a boxed touch by its identity**
//! (`contact_verify::span_witness`, `topo::ContactVerifyRead::Touch`, on the
//! touch's `Scalar` arm at `Sym<Interval>`). A rod of radius `r` lying on
//! the plane `y = 0`, its axis along `z` through `(0, r)`, `r = 1 ± h`:
//! the seam is the `z` axis at every member, and the touch's enclosure
//! reads `r` twice through its bracket, so it is about `2h` wide and
//! decides nothing by its number. Its identity (the seam on both
//! surfaces for every member) decides it, and the pair touches. Red
//! where the touch's margin carries no identity: it reads in band.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{
    Band, Interval, ParamSymbol, Point3, Real, Sym, SymBudget, SymRules, Tol, UnitVec3, Vec3,
};
use topo::boolean::contact_verify::tangent_locus_relation;
use topo::contact::TangentVerdict;

type S = Sym<Interval>;

#[test]
fn a_boxed_rod_on_a_plane_touches_by_its_identity() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for h in [1e-3, 1e-2] {
        let (got, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
            let k = S::from_f64;
            let r = Sym::param_over(
                ParamSymbol::new(0xe7),
                Interval::from_bounds(1.0 - h, 1.0 + h),
                1.0 - h,
                1.0 + h,
            );
            let (z, x) = (
                Vec3::new(k(0.0), k(0.0), k(1.0)),
                Vec3::new(k(1.0), k(0.0), k(0.0)),
            );
            let floor = Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(k(0.0), k(0.0), k(0.0)),
                    Vec3::new(k(0.0), k(1.0), k(0.0)),
                    x,
                ),
            };
            let rod = Surface::Cylinder {
                frame: geom::Frame::new(Point3::new(k(0.0), r, k(0.0)), z, x),
                radius: geom::Radius::fixture(r, tol),
            };
            let seam = Curve3::Line(geom::Line {
                origin: Point3::new(k(0.0), k(0.0), k(0.0)),
                dir: UnitVec3::exact_z(),
            });
            // The floor's material is below it and the rod's inside it:
            // their outward normals are opposed along the seam.
            tangent_locus_relation(&floor, true, &rod, true, &seam, k(0.0), k(1.0), band)
        });
        assert!(
            matches!(got, TangentVerdict::Touch(_)),
            "r = 1 ± {h:e}: the rod touches the floor along its seam: {got:?}"
        );
    }
}
