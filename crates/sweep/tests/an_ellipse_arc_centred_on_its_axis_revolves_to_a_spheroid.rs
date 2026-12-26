//! **A body that a revolve sweeps with a spheroid's wall is at rest**, at
//! each scalar a sphere's is, at the origin and far from it, as built and
//! turned: the revolve mints the wall (`sweep::revolve`'s own rows hold
//! which), and every reading that tier 3 takes of a face takes it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::SurfaceKind;
use geom_core::{
    Arc2, Dual64, Ellipse2, Interval, Point2, Point3, Real, RigidMotion, Sym, Tol, UnitVec2,
    UnitVec3, Vec2, Vec3,
};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{Revolution, RevolveAxis};
use topo::{Body, LeafBody as _};

/// What tier 3 finds, at a scalar.
type Found = Result<(), Vec<topo::ValidationError>>;

/// A scalar a body is built and read at, and the tier-3 door that takes it:
/// a dual certifies no volume, so its door is the one that asks none.
trait Lane: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy {
    fn tier_3(body: &Body<Self>) -> Found;
}

macro_rules! lane {
    ($scalar:ty, $door:path) => {
        impl Lane for $scalar {
            fn tier_3(body: &Body<Self>) -> Found {
                $door(body, tol())
            }
        }
    };
}
lane!(f64, topo::validate_geometric);
lane!(Interval, topo::validate_geometric);
lane!(Dual64, topo::validate_geometric_structural);
lane!(Sym<f64>, topo::validate_geometric);
lane!(Sym<Interval>, topo::validate_geometric);

fn tol() -> Tol {
    Tol::witness()
}

/// The arc about `(x, 0)` of the ellipse of radii `a` across y and `c`
/// along it, by `sweep`: a circle's where the two are equal.
fn arc<T: Real>(x: f64, (a, c): (f64, f64), sweep: f64) -> Segment<T> {
    let at = T::from_f64;
    let centre = Point2::new(at(x), T::zero());
    if a == c {
        return Segment::Arc(Arc2 {
            centre,
            radius: at(a),
            sweep: at(sweep),
        });
    }
    Segment::Ellipse(Ellipse2 {
        centre,
        principal: UnitVec2::exact_x(),
        semi_u: at(a),
        semi_v: at(c),
        sweep: at(sweep),
    })
}

/// The half ellipse, closed along the axis: a whole spheroid's meridian.
fn half<T: geom_core::Decide>(x: f64, radii: (f64, f64)) -> ProfileLoop<T> {
    let p = |y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    RawLoop::new([
        (p(-radii.1), arc(x, radii, PI)),
        (p(radii.1), Segment::Line),
    ])
}

/// The upper half of a whole spheroid, on a disc.
fn dome<T: geom_core::Decide>(x: f64, (a, c): (f64, f64)) -> ProfileLoop<T> {
    let p = |r: f64, y: f64| Point2::new(T::from_f64(x + r), T::from_f64(y));
    RawLoop::new([
        (p(0.0, 0.0), Segment::Line),
        (p(a, 0.0), arc(x, (a, c), PI / 2.0)),
        (p(0.0, c), Segment::Line),
    ])
}

/// A solid of a spheroid's band between two planes, or between two cones
/// `cone` high: the lily's bud.
fn zone<T: geom_core::Decide>(x: f64, (a, c): (f64, f64), cone: f64) -> ProfileLoop<T> {
    let at = 0.6_f64;
    let (r, h) = (a * at.cos(), c * at.sin());
    let p = |r: f64, y: f64| Point2::new(T::from_f64(x + r), T::from_f64(y));
    RawLoop::new([
        (p(0.0, -h - cone), Segment::Line),
        (p(r, -h), arc(x, (a, c), 2.0 * at)),
        (p(r, h), Segment::Line),
        (p(0.0, h + cone), Segment::Line),
    ])
}

/// Each body the revolve owes, by the radii of its wall.
fn profiles<T: geom_core::Decide>(x: f64) -> Vec<(&'static str, ProfileLoop<T>)> {
    vec![
        ("prolate", half(x, (1.0, 1.5))),
        ("oblate", half(x, (1.5, 1.0))),
        ("ten times as long", half(x, (1.0, 10.0))),
        ("ten times as wide", half(x, (10.0, 1.0))),
        ("prolate dome", dome(x, (1.0, 1.5))),
        ("oblate dome", dome(x, (1.5, 1.0))),
        ("prolate zone", zone(x, (1.0, 1.5), 0.0)),
        ("oblate zone", zone(x, (1.5, 1.0), 0.0)),
        ("prolate bud", zone(x, (1.0, 1.5), 0.8)),
        ("oblate bud", zone(x, (1.5, 1.0), 0.8)),
    ]
}

const TURNS: [Revolution<f64>; 3] = [
    Revolution::Full,
    Revolution::Partial(1.0),
    Revolution::Partial(4.0),
];

/// `lp` revolved about the vertical line through `(x, 0)`.
fn revolved<T: Lane>(what: &str, lp: ProfileLoop<T>, x: f64, turn: Revolution<f64>) -> Body<T> {
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(T::from_f64(x), T::zero()),
        dir: Vec2::new(T::zero(), T::one()),
    };
    let turn = match turn {
        Revolution::Full => Revolution::Full,
        Revolution::Partial(by) => Revolution::Partial(T::from_f64(by)),
    };
    sweep::revolve(&vp, axis, turn, tol())
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .body
        .into_body()
}

/// Asks tier 3 of `body` itself: at a box scalar the build's own leaf is
/// held to tier 2 alone.
fn at_rest<T: Lane>(what: &str, body: &Body<T>) {
    assert!(
        body.faces()
            .any(|(f, _)| body.face_surface(f).unwrap().kind() == SurfaceKind::Spheroid),
        "{what}: a spheroid's wall"
    );
    T::tier_3(body).unwrap_or_else(|e| panic!("{what}: {e:?}"));
}

fn at_rest_at<T: Lane>(scalar: &str) {
    // The far one as far off as the session box holds the widest body, or
    // as a coordinate's rounding stays under a fine ε.
    let far = if tol().eps() < 1e-10 { 60.0 } else { 985.0 };
    for x in [0.0, far] {
        for (name, lp) in profiles::<T>(x) {
            for turn in TURNS {
                let what = format!("{name} at {x}, {turn:?}, {scalar}");
                at_rest(&what, &revolved(&what, lp.clone(), x, turn));
            }
        }
    }
}

/// **A spheroid's revolve is at rest**, full and as two wedges: prolate and
/// oblate, ten to one either way, a zone between two planes, and the lily's
/// bud between two cones, at the origin and near the session box's edge.
#[test]
fn a_spheroids_revolve_is_at_rest() {
    at_rest_at::<f64>("f64");
}

/// [`a_spheroids_revolve_is_at_rest`] over a box of members.
#[test]
fn a_spheroids_revolve_is_at_rest_at_an_interval() {
    at_rest_at::<Interval>("Interval");
}

/// [`a_spheroids_revolve_is_at_rest`] with a derivative carried.
#[test]
fn a_spheroids_revolve_is_at_rest_at_a_dual() {
    at_rest_at::<Dual64>("Dual64");
}

/// [`a_spheroids_revolve_is_at_rest`] over symbols.
#[test]
fn a_spheroids_revolve_is_at_rest_at_a_symbol() {
    at_rest_at::<Sym<f64>>("Sym<f64>");
}

/// [`a_spheroids_revolve_is_at_rest`] over symbols of boxes.
#[test]
fn a_spheroids_revolve_is_at_rest_at_a_symbol_of_a_box() {
    at_rest_at::<Sym<Interval>>("Sym<Interval>");
}

/// A whole spheroid of [`a_spheroids_revolve_is_at_rest`], its poles on the
/// ends of one meridian.
#[test]
fn a_whole_spheroid_is_at_rest() {
    let lp = half::<f64>(0.0, (1.0, 1.5));
    at_rest("whole", &revolved("whole", lp, 0.0, Revolution::Full));
}

/// **A spheroid's body turned and moved is at rest**, so no reading leans on
/// an axis of the world's: about a slanted line, by an angle no axis is
/// taken to another by.
#[test]
fn a_spheroids_body_is_at_rest_in_any_pose() {
    let to = RigidMotion::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.5),
        UnitVec3::squared(Vec3::new(1.0, 2.0, -0.7)),
        1.1,
    )
    .unwrap();
    for (name, lp) in profiles::<f64>(0.0) {
        for turn in TURNS {
            let built = revolved(name, lp.clone(), 0.0, turn);
            at_rest(name, &topo::transform_rigid(&built, &to).unwrap());
        }
    }
}

/// **A wedge's caps stand on its section's centre**: the ellipse arc gives
/// its point at half its sweep, as a circle's arc gives its apex. The end
/// cap's is the start's, turned.
///
/// Mutant: `section_centre` leaving the ellipse arc's point out.
#[test]
fn a_wedges_caps_read_their_sections_centre_on_the_ellipse() {
    let (a, c) = (1.5, 1.0);
    let vp = Profile::new(SketchPlane::xy(), vec![dome::<f64>(0.0, (a, c))])
        .validate(tol())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let wedge = sweep::revolve(&vp, axis, Revolution::Partial(1.0), tol()).unwrap();
    let caps = sweep::revolved_caps(&wedge).unwrap();
    let half = core::f64::consts::FRAC_1_SQRT_2;
    let (r, y) = ((a + a * half) / 4.0, (c + c * half) / 4.0);
    let start = caps.start.origin;
    assert!(start.distance(Point3::new(r, y, 0.0)) < 1e-14, "{start:?}");
    let end = caps.end.origin;
    let turned = Point3::new(r * 1.0f64.cos(), y, end.z);
    assert!(end.distance(turned) < 1e-14 && (end.z.abs() - r * 1.0f64.sin()).abs() < 1e-14);
}

/// **A lily's bud measures as its meridian turned** (Pappus): its volume
/// `π∫r² dy` and the area of its walls `2π∫r ds`, a wedge its angle's share
/// with its two flat faces more, prolate and oblate, against Simpson's rule
/// over the spheroid's arc and the cones' closed forms.
///
/// Mutant: the area's mean stretch read over the whole meridian.
#[test]
fn a_buds_volume_and_area_are_its_meridians_turned() {
    let (at, cone) = (0.6_f64, 0.8);
    for (a, c) in [(1.0, 1.5), (1.5, 1.0)] {
        let r = a * at.cos();
        let steps = 2000;
        let simpson = |f: &dyn Fn(f64) -> f64| -> f64 {
            let width = 2.0 * at / f64::from(steps);
            let weigh = |i: i32| match i {
                i if i == 0 || i == steps => 1.0,
                i if i % 2 == 1 => 4.0,
                _ => 2.0,
            };
            let sum: f64 = (0..=steps)
                .map(|i| weigh(i) * f(-at + width * f64::from(i)))
                .sum();
            sum * width / 3.0
        };
        let square = simpson(&|v| (a * v.cos()).powi(2) * c * v.cos());
        let volume = PI * (square + 2.0 * r * r * cone / 3.0);
        let speed = |v: f64| (a * v.sin()).hypot(c * v.cos());
        let walls = 2.0 * PI * (simpson(&|v| a * v.cos() * speed(v)) + r * r.hypot(cone));
        let flat = simpson(&|v| a * v.cos() * c * v.cos()) + r * cone;
        for (turn, share, ends) in [
            (Revolution::Full, 1.0, 0.0),
            (Revolution::Partial(4.0), 2.0 / PI, 2.0),
        ] {
            let what = format!("({a}, {c}), {turn:?}");
            let body = revolved(&what, zone::<f64>(0.0, (a, c), cone), 0.0, turn);
            let settle = topo::Settle::Resolution(geom_core::quantity::Length::from_meters(
                tol().eps().max(1e-9),
            ));
            let (_, held) = topo::test_support::measure_to(&body, settle, tol()).unwrap();
            let (lo, hi) = held.volume.unwrap().pair();
            for (got, want) in [
                (0.5 * (lo + hi), share * volume),
                (held.surface_area, share * walls + ends * flat),
            ] {
                assert!(
                    (got - want).abs() < 1e-11 * want,
                    "{what}: {got} for {want}"
                );
            }
        }
    }
}

/// Whether every two faces of `body` meet only where they are joined.
fn embedding(body: &Body<f64>) -> topo::clearance::Embedding {
    let of = topo::geometric(body, tol()).unwrap();
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let faces = body.faces().map(|(face, _)| face).collect();
    topo::clearance::embedded(&of, faces, geom_core::Band::linear(tol()).unwrap(), budgets).verdict
}

/// **A spheroid's body is embedded**, each face against itself and against
/// each other, with a pole on the wall and with none, wherever the body of
/// a sphere's arc in the same profile is.
#[test]
fn a_spheroids_revolve_is_embedded() {
    let shapes = [
        ("whole", half as fn(f64, (f64, f64)) -> ProfileLoop<f64>),
        ("dome", dome),
        ("zone", |x, radii| zone(x, radii, 0.0)),
        ("bud", |x, radii| zone(x, radii, 0.8)),
    ];
    for (name, profile) in shapes {
        for turn in TURNS {
            let read = |radii: (f64, f64)| {
                let what = format!("{name}, {radii:?}, {turn:?}");
                (
                    embedding(&revolved(&what, profile(0.0, radii), 0.0, turn)),
                    what,
                )
            };
            let (sphere, what) = read((1.0, 1.0));
            assert_eq!(sphere, topo::clearance::Embedding::Embedded, "{what}");
            for radii in [(1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0)] {
                let (got, what) = read(radii);
                assert_eq!(got, sphere, "{what}");
            }
        }
    }
}
