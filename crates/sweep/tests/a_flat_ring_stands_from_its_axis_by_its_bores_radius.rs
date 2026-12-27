//! **A flat ring stands from its bore's axis by the bore's radius, whatever
//! box the radius moves in**, and however the ring is built. Its caps are
//! flat faces that the axis pierces outside, so the least distance of each
//! from the axis is its boundary's, which is the bore's radius
//! ([`topo::face_nearest`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::cover::Site;
use geom_core::sym::with_session;
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point2, Point3, Sign, Sym, SymBudget, Tol, UnitVec3, Vec2,
};
use profile::{Profile, ProfileLoop, RawLoop as _, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};

/// Each cap's least distance from the axis of the bore, less the
/// magnitude of the bore's `radius`, which is what a circle's readings
/// hold: a ring of outer radius 0.75 about the world's `y`.
fn past_the_bore<T: Decide + topo::AtRestPolicy>(radius: T) -> [T; 2] {
    let tol = Tol::witness();
    let at = |rho: T, y: f64| Point2::new(rho, T::from_f64(y));
    let outer = T::from_f64(0.75);
    let meridian = [
        at(radius, 0.0),
        at(outer, 0.0),
        at(outer, 0.2),
        at(radius, 0.2),
    ];
    let profile = Profile::new(SketchPlane::xy(), vec![ProfileLoop::polygon(meridian)])
        .validate(tol)
        .expect("a meridian");
    let about_y = RevolveAxis {
        origin: Point2::new(T::zero(), T::zero()),
        dir: Vec2::new(T::zero(), T::one()),
    };
    let ring = revolve(&profile, about_y, Revolution::Full, tol)
        .expect("the ring builds")
        .body;
    past_the_radius(&ring, UnitVec3::exact_y(), radius)
}

/// The same of a ring extruded along `z` from its two circles, each rim two
/// half circles.
fn past_the_extruded_bore<T>(radius: T) -> [T; 2]
where
    T: Decide + topo::AtRestPolicy + profile::path::ArcCarrierScalar,
{
    let tol = Tol::witness();
    let centre = Point2::new(T::zero(), T::zero());
    let circle = |radius: T| {
        profile::replay(&[profile::Step::Circle { centre, radius }], tol).expect("a circle")
    };
    let loops = vec![circle(T::from_f64(0.75)), circle(radius)];
    let profile = profile::ConstructedProfile::new(SketchPlane::xy(), loops)
        .validate(tol)
        .expect("two circles");
    let height = Extrusion::straight(T::from_f64(0.2), ExtrudeSide::Along);
    let ring = extrude(&profile, height, tol)
        .expect("the ring builds")
        .body;
    past_the_radius(&ring, UnitVec3::exact_z(), radius)
}

/// Each cap of `ring`, its least distance from the line through the origin
/// along `dir`, less the magnitude of `radius`.
fn past_the_radius<T: Decide + topo::AtRestPolicy>(
    ring: &topo::Body<T>,
    dir: UnitVec3<T>,
    radius: T,
) -> [T; 2] {
    let band = Band::linear(Tol::witness()).unwrap();
    let axis = Site::Line(geom::Line {
        origin: Point3::origin(),
        dir,
    });
    let caps: Vec<T> = ring
        .faces()
        .map(|(key, _)| key)
        .filter(|&key| matches!(ring.face_surface(key), Ok(geom::Surface::Plane { .. })))
        .map(|key| {
            let cover = topo::face_cover(ring, key, band).expect("a cap has a cover");
            topo::face_nearest(ring, key, &cover, &axis, band) - radius.abs()
        })
        .collect();
    caps.try_into()
        .unwrap_or_else(|caps: Vec<T>| panic!("two caps: {caps:?}"))
}

/// Over a radius boxed by `half` either way, each cap's least distance
/// from the axis is the radius **by identity**: their difference is a proved
/// `Zero`. At `f64` it is zero to rounding.
#[track_caller]
fn stands_at_its_radius(
    at_a_point: [f64; 2],
    half: f64,
    boxed: impl FnOnce(Sym<Interval>) -> [Sym<Interval>; 2],
) {
    for past in at_a_point {
        assert!(past.abs() < 1e-15, "f64: {past:e}");
    }
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session(budget, || {
        let (lo, hi) = (0.25 - half, 0.25 + half);
        let radius: Sym<Interval> = Sym::param_over(
            ParamSymbol::new(0xb0e),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let band = Band::linear(Tol::witness()).unwrap();
        for past in boxed(radius) {
            let read = past.sign_within(band);
            assert!(
                read.as_ref()
                    .is_ok_and(|read| read.sign == Sign::Zero && read.margin.marked_proven()),
                "boxed by {half:e}: {read:?}"
            );
        }
    });
}

/// Red where the least is the greater of the boundary's and the whole cover's,
/// which leaves the cover's bound in the difference: it is then undecided over
/// the box.
#[test]
fn a_flat_rings_least_from_its_axis_is_its_bores_radius_over_a_box() {
    stands_at_its_radius(past_the_bore(0.25), 2.5e-4, past_the_bore);
}

/// The rim's two half circles each ask whether they hold the crest nearest the
/// axis, which has no azimuth, so the question is a tie. Their half angle is
/// `2·atan 1`, and it is less than `π` by a constant. Red where no function of a
/// constant is enclosed, which leaves the tie's two equal arms unread.
#[test]
fn an_extruded_rings_least_from_its_axis_is_its_bores_radius_over_a_box() {
    for half in [2.5e-4, 1e-6] {
        stands_at_its_radius(past_the_extruded_bore(0.25), half, past_the_extruded_bore);
    }
}
