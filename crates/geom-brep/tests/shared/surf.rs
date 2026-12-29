//! The elementary surfaces the suites of this crate build in ONE
//! frame — centred at the origin, about `+z`, with `u_ref = +x` — and
//! the slotmap arena that hands them to a door as keys.
//!
//! The frame is the whole content of these three constructors: every
//! copy they replace passed the same centre, the same axis and the same
//! `u_ref`, and differed only in the radii, which stay the caller's
//! (they are each suite's own fixture scale).
//!
//! **What this module does NOT absorb.** A surface in a DIFFERENT frame
//! stays where it is used and reads as its own fixture:
//! `review_m6_3_chart_probes.rs`'s sphere at `(0.3, -0.2, 1.1)`,
//! `pcurve_conic.rs`'s cylinder at `(1, 2, 3)` and
//! `offset_mint.rs`'s `cyl`/`torus`, which are placed on that suite's
//! own tilted `t_center()`/`t_axis()`/`t_uref()` frame. Nor does it
//! hold the NURBS carriers — those are `shared::fixture`.

use geom::Surface;
use geom_brep::SurfaceKey;
use geom_core::Real;

use crate::shared::point::{p3, v3};

/// **The verdict the radius witness's mint refuses `radius` on**, a
/// radius no cylinder or sphere can hold, decided on the run's band
/// under the convention's row.
///
/// # Panics
///
/// Where the mint takes `radius`, or refuses it another way.
#[allow(clippy::panic)]
pub(crate) fn unminted(radius: f64) -> Result<geom_core::Sign, geom_core::Indeterminate> {
    match geom::Radius::given(radius, crate::shared::tol::band()) {
        Err(geom::NotARadius::NotPositive(geom::RadiusNotPositive { site, verdict })) => {
            assert_eq!(site, geom::RadiusMint::Convention, "radius {radius:e}");
            verdict.map(|d| d.sign)
        }
        got => panic!("radius {radius:e} is refused as not positive: {got:?}"),
    }
}

/// The sphere of radius `radius` centred at the origin, polar axis
/// `+z`, `u_ref = +x`.
pub(crate) fn sphere<T: Real>(radius: f64) -> Surface<T> {
    Surface::Sphere {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture_at(radius, geom_core::Tol::witness()),
    }
}

/// The cylinder of radius `radius` about `+z` through the origin,
/// `u_ref = +x`.
pub(crate) fn cylinder<T: Real>(radius: f64) -> Surface<T> {
    Surface::Cylinder {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture_at(radius, geom_core::Tol::witness()),
    }
}

/// The torus with the given major and minor radii, centred at the
/// origin about `+z`, `u_ref = +x`.
pub(crate) fn torus<T: Real>(major: f64, minor: f64) -> Surface<T> {
    Surface::Torus {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        ring: geom::RingTorus::fixture_at(major, minor, geom_core::Tol::witness()),
    }
}

/// The sphere of radius `radius` centred at `c`, polar axis `+z`,
/// `u_ref = +x`.
pub(crate) fn sphere_at<T: Real>(c: [f64; 3], radius: f64) -> Surface<T> {
    Surface::Sphere {
        frame: geom::Frame::new(p3(c[0], c[1], c[2]), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture_at(radius, geom_core::Tol::witness()),
    }
}

/// [`torus`] centred at `c`.
pub(crate) fn torus_at<T: Real>(c: [f64; 3], major: f64, minor: f64) -> Surface<T> {
    Surface::Torus {
        frame: geom::Frame::new(p3(c[0], c[1], c[2]), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        ring: geom::RingTorus::fixture_at(major, minor, geom_core::Tol::witness()),
    }
}

/// A surface table and its resolver: the keys, in the order the
/// surfaces were given, and the injected lookup the `geom-brep` doors
/// take (keys never resolve inside `geom-brep`).
pub(crate) fn table<T: Real>(
    surfs: Vec<Surface<T>>,
) -> (
    Vec<SurfaceKey>,
    impl Fn(SurfaceKey) -> Result<Surface<T>, geom_brep::SurfaceMiss>,
) {
    let mut map: slotmap::SlotMap<SurfaceKey, Surface<T>> = slotmap::SlotMap::with_key();
    let keys: Vec<SurfaceKey> = surfs.into_iter().map(|s| map.insert(s)).collect();
    (keys, move |k| {
        map.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale)
    })
}

/// A two-surface arena: the two keys and the map ITSELF, for the doors
/// that take a `&SlotMap` rather than a resolver closure.
///
/// Distinct from [`table`] in what it hands back, not in what it does —
/// a door that wants the map cannot be given a closure over it.
pub(crate) fn arena2<T: Real>(
    s1: Surface<T>,
    s2: Surface<T>,
) -> (
    SurfaceKey,
    SurfaceKey,
    slotmap::SlotMap<SurfaceKey, Surface<T>>,
) {
    let mut map: slotmap::SlotMap<SurfaceKey, Surface<T>> = slotmap::SlotMap::with_key();
    let k1 = map.insert(s1);
    let k2 = map.insert(s2);
    (k1, k2, map)
}

/// The reach the plane×cone arm reads a whole `cone` over: `lever`
/// either way along its axis from its apex, levered at `lever`. Its
/// window holds the apex, so the arm bounds an apex outcome there.
pub(crate) fn at_apex<T: Real>(cone: &Surface<T>, lever: T) -> geom_brep::Reach<T> {
    let Surface::Cone(cone) = *cone else {
        unreachable!("the plane×cone arm's reach is read at a cone's apex")
    };
    let apex = cone.apex();
    geom_brep::Reach::fixture(apex, lever)
}

/// The worst distance of `carrier`'s points from the double cone
/// `cone` (both nappes), `|ρ·cos α − |h|·sin α|` over 4096 samples of a
/// whole turn, `ρ` and `h` the point's radius and height about the
/// apex.
pub(crate) fn off_cone(carrier: &geom::Curve3<f64>, cone: &Surface<f64>) -> f64 {
    let &Surface::Cone(cone) = cone else {
        unreachable!("off_cone measures against a cone chart")
    };
    let slope = cone.slope();
    let (apex, axis) = (cone.apex(), cone.axis());
    (0..4096)
        .map(|i| {
            let w = carrier.eval(core::f64::consts::TAU * f64::from(i) / 4096.0) - apex;
            let h = w.dot(axis);
            let rho = (w - axis * h).norm();
            (rho * slope.cos() - h.abs() * slope.sin()).abs()
        })
        .fold(0.0, f64::max)
}

/// **How far `p` stands off `s` as the section doors read it**: a door
/// serves the circles and loops on both halves of a cone, so on a cone
/// this is the double cone's elevation, and on every other kind the
/// surface's own residual.
pub(crate) fn section_residual<T: Real>(s: &Surface<T>, p: geom_core::Point3<T>) -> T {
    match *s {
        Surface::Cone(cone) => geom_brep::double_cone_elevation(
            geom::Line {
                origin: cone.apex(),
                dir: cone.axis_unit(),
            },
            cone.slope(),
            p,
        ),
        _ => geom_brep::implicit_residual(s, p),
    }
}
