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
use topo::construction::Construct as _;
use topo::{Body, FaceContainment, LeafBody as _};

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
        UnitVec3::along(Vec3::new(1.0, 2.0, -0.7)),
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

/// The arc of [`arc`] about a centre at height `y` on the axis `x = 0`.
fn arc_at<T: Real>(y: f64, radii: (f64, f64), sweep: f64) -> Segment<T> {
    let up = |at: Point2<T>| Point2::new(at.x, T::from_f64(y));
    match arc(0.0, radii, sweep) {
        Segment::Arc(a) => Segment::Arc(Arc2 {
            centre: up(a.centre),
            ..a
        }),
        Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 {
            centre: up(e.centre),
            ..e
        }),
        other => other,
    }
}

/// The height a cavity of [`hollow`] is built about, no other number of the
/// body's.
const CAVITY_AT: f64 = 0.013;

/// A spheroid of radii `outer` with a cavity of radii `inner` on its axis.
fn hollow<T: Lane>(outer: (f64, f64), inner: (f64, f64)) -> Body<T> {
    let p = |y: f64| Point2::new(T::zero(), T::from_f64(y));
    let lp = RawLoop::new([
        (p(-outer.1), arc_at(0.0, outer, PI)),
        (p(outer.1), Segment::Line),
        (p(CAVITY_AT + inner.1), arc_at(CAVITY_AT, inner, -PI)),
        (p(CAVITY_AT - inner.1), Segment::Line),
    ]);
    revolved("hollow", lp, 0.0, Revolution::Full)
}

/// [`hollow`]'s body with its cavity, of polar radius `polar`, moved along
/// the axis to stand about height `to`: every stored number that places it.
fn cavity_moved<T: Lane>(body: &Body<T>, polar: f64, to: f64) -> Body<T> {
    let places = [0.0, polar, -polar].map(|d| (CAVITY_AT + d, to + d));
    let mut moved = body.clone();
    topo::test_support::restate_geometry(&mut moved, |_, x: T| {
        let is = |at: f64| {
            let off = (x - T::from_f64(at)).abs().ends();
            off.is_some_and(|off| off.hi() < 1e-12)
        };
        let found = places.iter().find(|&&(from, _)| is(from));
        found.map_or(x, |&(_, to)| T::from_f64(to))
    });
    moved
}

fn cavities_are_read<T: Lane>(shares: &[f64]) {
    for (outer, inner) in [
        ((1.0, 1.5), (0.31, 0.52)),
        ((1.5, 1.0), (0.52, 0.31)),
        ((1.0, 10.0), (0.31, 0.52)),
        ((1.0, 1.5), (0.31, 0.31)),
        ((1.0, 1.0), (0.31, 0.52)),
    ] {
        let what = format!("{outer:?} about {inner:?}");
        let body = hollow::<T>(outer, inner);
        at_rest(&what, &body);
        // Moved and still held: a tenth of the way to the outer pole.
        let held = 0.1 * (outer.1 - inner.1);
        at_rest(&what, &cavity_moved(&body, inner.1, held));
        for share in shares {
            let to = outer.1 + (share - 1.0) * inner.1;
            let found = T::tier_3(&cavity_moved(&body, inner.1, to));
            let found = found.expect_err(&format!("{what}, {share} of it past the pole"));
            // Past the outer pole by more than half, the ray that reads the
            // solid's sign meets the cavity first, as on the spheres.
            use topo::ValidationError::{NegativeVolume, ShellWinding};
            assert!(
                found
                    .iter()
                    .any(|e| matches!(e, ShellWinding { .. } | NegativeVolume { .. })),
                "{what}, {share}: {found:?}"
            );
        }
    }
}

/// **A cavity that breaks out through its solid's outer shell is refused**,
/// by any share of its own height past the outer pole, wholly outside among
/// them, and one that stays inside is at rest: a long, a flat and a very
/// long spheroid about a cavity of its own kind, and either shell a sphere.
///
/// Mutant: a spheroid no ray crosses, where every witness of either shell
/// goes unread and tier 3 passes each.
#[test]
fn a_cavity_out_through_a_spheroid_is_refused() {
    cavities_are_read::<f64>(&[0.001, 0.1, 0.5, 0.9, 1.1, 1.5, 1.9, 2.1]);
}

/// [`a_cavity_out_through_a_spheroid_is_refused`] over a box of members.
#[test]
fn a_cavity_out_through_a_spheroid_is_refused_at_an_interval() {
    cavities_are_read::<Interval>(&[0.1, 1.1]);
}

/// The upper half of a spheroid of `radii` less that of `wall` under each
/// radius: with a pole on each wall, or `bored` out along the axis.
fn bowl((a, c): (f64, f64), wall: f64, bored: bool) -> ProfileLoop<f64> {
    let p = Point2::new;
    let (inner_a, inner_c) = (a - wall, c - wall);
    let top = if bored { 1.0 } else { PI / 2.0 };
    let at = |(a, c): (f64, f64)| {
        if bored {
            p(a * f64::cos(top), c * f64::sin(top))
        } else {
            p(0.0, c)
        }
    };
    RawLoop::new([
        (p(a, 0.0), arc(0.0, (a, c), top)),
        (at((a, c)), Segment::Line),
        (at((inner_a, inner_c)), arc(0.0, (inner_a, inner_c), -top)),
        (p(inner_a, 0.0), Segment::Line),
    ])
}

/// **A thin bowl between two spheroids is embedded, as its sphere's is**:
/// walls of a hundredth of the least radius, and of a tenth at ten to one,
/// over a full turn and a wedge, with a pole on the walls and with none.
///
/// Mutant: an arc read against a spheroid by its box alone, which refuses
/// walls of a hundredth.
#[test]
fn a_thin_bowl_between_two_spheroids_is_embedded() {
    let thin = [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0)].map(|radii| (radii, 0.01));
    // Half the long one's size: [`a_wedge_with_a_thin_rim_is_read_as_its_spheres`]
    // has the flat one at its size.
    let far = [((1.0, 10.0), 0.1), ((5.0, 0.5), 0.05)];
    for (radii, wall) in thin.into_iter().chain(far) {
        for bored in [false, true] {
            for turn in [Revolution::Full, Revolution::Partial(1.0)] {
                let what = format!("{radii:?}, wall {wall}, bored {bored}, {turn:?}");
                let body = revolved(&what, bowl(radii, wall, bored), 0.0, turn);
                let read = embedding(&body);
                assert_eq!(read, topo::clearance::Embedding::Embedded, "{what}");
            }
        }
    }
}

/// **A wedge of a bowl whose rim is thin for its size is embedded, as its
/// sphere's is**, at the least ε too, where its end and its rim, both planes,
/// are read apart across the straight edge as long as the wall is thick.
#[test]
fn a_wedge_with_a_thin_rim_is_read_as_its_spheres() {
    for (radii, wall) in [((10.0, 1.0), 0.1), ((10.0, 10.0), 0.1), ((1.0, 1.0), 0.001)] {
        let what = format!("{radii:?}, wall {wall}");
        let bowl = bowl(radii, wall, false);
        let read = embedding(&revolved(&what, bowl, 0.0, Revolution::Partial(1.0)));
        assert_eq!(read, topo::clearance::Embedding::Embedded, "{what}");
    }
}

/// **A point off a long or a flat spheroid is not on it, and one on it is
/// placed**, from ten bands off either way, at a pole, the equator and
/// between: by the containment of its face and by the whole solid.
///
/// Mutants: the distance asked before containment read as zero; that distance
/// read by the bound from below, which calls a point twenty bands inside a
/// hundred to one spheroid on it, and which this row holds at ε = 1e-6 alone.
#[test]
fn a_point_off_a_spheroid_is_not_on_its_face() {
    let band = geom_core::Band::linear(tol()).unwrap();
    for (a, c) in [
        (1.0, 1.5),
        (1.5, 1.0),
        (1.0, 100.0),
        (1.0, 0.01),
        (0.01, 1.0),
    ] {
        let body = revolved("whole", half::<f64>(0.0, (a, c)), 0.0, Revolution::Full);
        let (face, record) = body.faces().next().unwrap();
        let surface = body.get_surface(record.surface).unwrap();
        for v in [-PI / 2.0, -0.7, 0.0, 0.4, 1.2] {
            let (p, n) = (surface.eval(2.0, v), surface.normal(2.0, v));
            let on = topo::curved_face_containment(&body, face, p, band).ok();
            assert_ne!(on, Some(Some(FaceContainment::Out)), "({a}, {c}) at {v}");
            for off in [20.0, 100.0, 1e4] {
                for off in [off, -off] {
                    let q = p + n * (off * tol().eps());
                    let what = format!("({a}, {c}) at {v}, {off} bands off");
                    assert_eq!(
                        topo::curved_face_containment(&body, face, q, band).ok(),
                        Some(Some(FaceContainment::Out)),
                        "{what}"
                    );
                    let side = topo::point_in_solid(&body, q, band, tol());
                    // Its form's side: the way in runs out again through a
                    // body thinner than it is long.
                    let form = (q.x.powi(2) + q.z.powi(2)) / (a * a) + (q.y / c).powi(2);
                    let want = if form > 1.0 {
                        topo::SolidContainment::Out
                    } else {
                        topo::SolidContainment::In
                    };
                    assert_eq!(side.ok(), Some(want), "{what}");
                }
            }
        }
    }
}

/// The upper cap of a spheroid from latitude `v` up, on a wall that runs
/// down from its rim along its meridian's tangent there: a cylinder at the
/// equator, a cone below it, `long` of the meridian's rate. The wall's foot
/// stands `aside` off that tangent.
fn nosed<T: geom_core::Decide>(
    (a, c): (f64, f64),
    v: f64,
    (long, aside): (f64, f64),
) -> ProfileLoop<T> {
    let p = |r: f64, y: f64| Point2::new(T::from_f64(r), T::from_f64(y));
    let (sin, cos) = v.sin_cos();
    let rim = (a * cos, c * sin);
    let foot = (rim.0 + long * a * sin + aside, rim.1 - long * c * cos);
    RawLoop::new([
        (p(0.0, foot.1), Segment::Line),
        (p(foot.0, foot.1), Segment::Line),
        (p(rim.0, rim.1), arc(0.0, (a, c), PI / 2.0 - v)),
        (p(0.0, c), Segment::Line),
    ])
}

/// Half a spheroid of polar radius `below` under half of one of `above`,
/// one equator between them.
fn egg<T: geom_core::Decide>(a: f64, below: f64, above: f64) -> ProfileLoop<T> {
    let p = |r: f64, y: f64| Point2::new(T::from_f64(r), T::from_f64(y));
    RawLoop::new([
        (p(0.0, -below), arc(0.0, (a, below), PI / 2.0)),
        (p(a, 0.0), arc(0.0, (a, above), PI / 2.0)),
        (p(0.0, above), Segment::Line),
    ])
}

/// How long a wall beside a smooth join is, and how far off tangent its foot
/// stands, in ε. A short wall's foot a quarter of ε aside turns it by an angle
/// that the profile reads as none and that the walls, bending on a longer
/// radius, leave undecided.
const ASIDE: [(f64, f64); 5] = [
    (0.5, 0.0),
    (0.05, 0.25),
    (0.01, 0.25),
    (0.5, 50.0),
    (0.5, 1e3),
];

/// Each body with a spheroid's wall of radii `(a, c)` beside each wall that
/// a revolve puts there, with how many latitude rims it has.
fn rimmed<T: geom_core::Decide>((a, c): (f64, f64)) -> Vec<(String, usize, ProfileLoop<T>)> {
    let mut all = vec![
        ("dome".to_owned(), 1, dome(0.0, (a, c))),
        ("zone".to_owned(), 2, zone(0.0, (a, c), 0.0)),
        ("bud".to_owned(), 2, zone(0.0, (a, c), 0.8)),
        ("egg".to_owned(), 1, egg(a, c, 1.2 * a)),
    ];
    for (long, off) in ASIDE {
        let foot = (long, off * tol().eps());
        for (name, v) in [("capsule", 0.0), ("nose", -0.5)] {
            // Past the band its wall is a cone whose apex is kilometres off,
            // whose rounding refuses its other edges too
            // (`work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md`).
            if v == 0.0 && off > 1.0 {
                continue;
            }
            let name = format!("{name} on {long}, {off} ε");
            all.push((name, 1, nosed((a, c), v, foot)));
        }
    }
    all
}

/// A latitude edge between a spheroid's wall and another surface.
#[derive(Debug)]
struct Rim {
    edge: topo::EdgeKey,
    /// Whether the other surface is a plane, on whose chart a circle is no
    /// straight line and so no row.
    on_a_plane: bool,
    /// Whether it states the row of both walls, its latitude held.
    stated: bool,
    /// Whether how its walls meet is left undecided.
    undecided: bool,
}

impl Rim {
    /// The row is stated wherever there is one.
    fn as_owed(&self) -> bool {
        self.stated != self.on_a_plane
    }
}

fn latitude_rims<T: Lane>(body: &Body<T>) -> Vec<Rim> {
    let band = geom_core::Band::linear(tol()).unwrap();
    let wall = |f| body.get_face(f).unwrap().surface;
    let kind = |f| body.face_surface(f).unwrap().kind();
    let mut rims = vec![];
    for (edge, _) in body.edges() {
        let [f, g] = topo::edge_faces(body, edge);
        let (on, beside) = if kind(f) == SurfaceKind::Spheroid {
            (f, g)
        } else {
            (g, f)
        };
        let curve = body.edge(edge).unwrap().certified().unwrap();
        if kind(on) != SurfaceKind::Spheroid
            || wall(f) == wall(g)
            || curve.carrier().kind() != geom::CurveKind::Circle
        {
            continue;
        }
        let surface = body.face_surface(on).unwrap();
        let stated = curve.description().shared_row().is_some_and(|(pair, row)| {
            row.family_on(pair, (wall(on), surface), curve.params(), band)
                == Ok(Some(geom_brep::IsoFamily::V))
        });
        rims.push(Rim {
            edge,
            on_a_plane: kind(beside) == SurfaceKind::Plane,
            stated,
            undecided: topo::edge_wedge(body, edge, band).unwrap().is_undecided(),
        });
    }
    rims
}

fn rims_are_rows<T: Lane>() {
    let mut wrong = vec![];
    for radii in [(1.0, 0.3), (1.0, 3.0)] {
        let mut undecided = 0;
        for (name, rims, lp) in rimmed::<T>(radii) {
            for turn in [Revolution::Full, Revolution::Partial(1.0)] {
                let what = format!("{name}, {radii:?}, {turn:?}");
                let vp = Profile::new(SketchPlane::xy(), vec![lp.clone()])
                    .validate(tol())
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let axis = RevolveAxis {
                    origin: Point2::new(T::zero(), T::zero()),
                    dir: Vec2::new(T::zero(), T::one()),
                };
                let turn = match turn {
                    Revolution::Full => Revolution::Full,
                    Revolution::Partial(by) => Revolution::Partial(T::from_f64(by)),
                };
                let body = match sweep::revolve(&vp, axis, turn, tol()) {
                    Ok(built) => built.body.into_body(),
                    Err(e) => {
                        let e: String = format!("{e:?}").chars().take(200).collect();
                        wrong.push(format!("{what}: {e}"));
                        continue;
                    }
                };
                if let Err(e) = T::tier_3(&body) {
                    let e: String = format!("{e:?}").chars().take(200).collect();
                    wrong.push(format!("{what}: at rest: {e}"));
                }
                let got = latitude_rims(&body);
                if got.len() != rims || !got.iter().all(Rim::as_owed) {
                    wrong.push(format!("{what}: {got:?}"));
                }
                undecided += got.iter().filter(|rim| rim.undecided).count();
            }
        }
        if undecided == 0 {
            wrong.push(format!("{radii:?}: every rim's class is decided"));
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// **A spheroid's latitude rim is the row that both its walls share**, a
/// flat one's and a long one's, whole and as a wedge: against a cone, another
/// spheroid, and a cylinder or a cone that it runs on into, at any angle off
/// tangent. Against a plane there is none to share. Each body is at rest.
///
/// Mutant: the row's admission without a spheroid, where the join whose class
/// is undecided refuses and every other rim keeps its witness.
#[test]
fn a_spheroids_latitude_rims_are_rows_of_both_walls() {
    rims_are_rows::<f64>();
}

/// [`a_spheroids_latitude_rims_are_rows_of_both_walls`] over a box of
/// members.
#[test]
fn a_spheroids_latitude_rims_are_rows_of_both_walls_at_an_interval() {
    rims_are_rows::<Interval>();
}

/// **The row goes where its body goes**, at a crossing, at a tangency and at
/// a join left undecided: moved, mirrored and cut above the rim, the body is
/// at rest and its rim states the row of the walls it has there. A rim in two
/// pieces is found to be one edge.
#[test]
fn a_spheroids_rim_keeps_its_row_through_each_operation() {
    let to = RigidMotion::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.5),
        UnitVec3::along(Vec3::new(1.0, 2.0, -0.7)),
        1.1,
    )
    .unwrap();
    let across =
        topo::Reflection::across(Point3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 0.5), tol())
            .unwrap();
    for radii in [(1.0, 0.3), (1.0, 3.0)] {
        for (name, lp) in [
            ("bud", zone(0.0, radii, 0.8)),
            ("capsule", nosed(radii, 0.0, (0.5, 0.0))),
            ("a hair off", nosed(radii, 0.0, (0.05, 0.25 * tol().eps()))),
        ] {
            let what = format!("{name}, {radii:?}");
            let body = revolved(&what, lp, 0.0, Revolution::Full);
            let rims = latitude_rims(&body);
            let keeps = |how: &str, count: usize, body: &Body<f64>| {
                at_rest(&format!("{what}, {how}"), body);
                let rims = latitude_rims(body);
                assert_eq!(rims.len(), count, "{what}, {how}");
                assert!(rims.iter().all(Rim::as_owed), "{what}, {how}: {rims:?}");
            };
            let moved = topo::transform_rigid(&body, &to).unwrap();
            keeps("moved", rims.len(), &moved);
            let mirrored = topo::mirror_body(&body, &across, tol()).unwrap();
            let mirrored = topo::finish(topo::Built::of(mirrored), tol()).unwrap();
            keeps("mirrored", rims.len(), &mirrored);

            let kept = topo::finish(topo::Built::of(body.clone()), tol()).unwrap();
            let plane = topo::test_support::split_plane(
                Point3::new(0.0, 0.5 * radii.1, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                tol(),
            );
            let cut = topo::split(&kept, &plane, tol()).unwrap();
            let topo::SplitPart::Body(below) = &cut.below else {
                panic!("{what}: nothing is below")
            };
            // The lower rim, and the cut's own against its plane.
            keeps("below", 2, below);

            let (rim, mut twice) = (rims[0].edge, body.clone());
            let (t0, t1) = body.edge(rim).unwrap().certified().unwrap().params();
            twice.split_edge(rim, 0.5 * (t0 + t1), tol()).unwrap();
            let found = topo::validate_geometric(&twice, tol()).unwrap_err();
            assert!(
                matches!(
                    found[..],
                    [topo::ValidationError::JoinableVertexAtRest { .. }]
                ),
                "{what}: {found:?}"
            );
        }
    }
}
