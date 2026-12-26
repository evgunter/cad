//! **A flat ring stands from its bore's axis by the bore's radius, whatever
//! box the radius moves in.** The caps of a ring extruded from two circles
//! are flat faces that the axis pierces outside, so the least distance of
//! each from the axis is its boundary's, which is the bore's radius
//! ([`topo::face_nearest`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::cover::Site;
use geom_core::sym::with_session;
use geom_core::{
    Band, Decide as _, Interval, ParamSymbol, Point2, Point3, Sign, Sym, SymBudget, Tol, UnitVec3,
};
use profile::{ConstructedProfile, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};

/// Each cap's least distance from the axis of the bore, less the bore's
/// `radius`: a ring of outer radius 0.75 about the world's `z`.
fn past_the_bore<T: profile::ArcCarrierScalar + topo::AtRestPolicy>(radius: T) -> [T; 2] {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    // Each circle as a document authors it: one step, its radius stored.
    let circle = |radius: T| {
        let centre = Point2::new(T::zero(), T::zero());
        profile::replay(&[profile::Step::Circle { centre, radius }], tol).expect("a circle")
    };
    let loops = vec![circle(T::from_f64(0.75)), circle(radius)];
    let profile = ConstructedProfile::new(SketchPlane::xy(), loops)
        .validate(tol)
        .expect("a ring");
    let depth = Extrusion::straight(T::from_f64(0.2), ExtrudeSide::Along);
    let ring = extrude(&profile, depth, tol).expect("the ring builds").body;
    let axis = Site::Line(geom::Line {
        origin: Point3::origin(),
        dir: UnitVec3::exact_z(),
    });
    let caps: Vec<T> = ring
        .faces()
        .map(|(key, _)| key)
        .filter(|&key| matches!(ring.face_surface(key), Ok(geom::Surface::Plane { .. })))
        .map(|key| {
            let cover = topo::face_cover(&ring, key, band).expect("a cap has a cover");
            topo::face_nearest(&ring, key, &cover, &axis, band) - radius
        })
        .collect();
    caps.try_into()
        .unwrap_or_else(|caps: Vec<T>| panic!("two caps: {caps:?}"))
}

/// Over a radius boxed a thousandth of itself either way, each cap's least
/// distance from the axis is the radius **by identity**: their difference is
/// a proved `Zero`. At `f64` it is zero to rounding. Red where the least is
/// the greater of the boundary's and the whole cover's, which leaves the
/// cover's bound in the difference: it is then undecided over the box.
#[test]
fn a_flat_rings_least_from_its_axis_is_its_bores_radius_over_a_box() {
    for past in past_the_bore(0.25_f64) {
        assert!(past.abs() < 1e-15, "f64: {past:e}");
    }
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session(budget, || {
        let (lo, hi) = (0.24975, 0.25025);
        let radius: Sym<Interval> = Sym::param_over(
            ParamSymbol::new(0xb0e),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let band = Band::linear(Tol::witness()).unwrap();
        for past in past_the_bore(radius) {
            let read = past.sign_within(band);
            assert!(
                read.as_ref()
                    .is_ok_and(|read| read.sign == Sign::Zero && read.margin.proven()),
                "boxed: {read:?}"
            );
        }
    });
}
