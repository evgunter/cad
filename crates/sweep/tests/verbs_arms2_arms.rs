//! **VERBS-ARMS-2 arm rows: the curved-support constant-radius arms,
//! at their own closed form, in BOTH material configurations.**
//!
//! The rolling ball of radius `r` tangent to two supports is defined by
//! two equations and nothing else: its centre is at distance exactly `r`
//! from each support, on the side its material is. These rows check that
//! specification directly — for every arm the table carries, with the
//! stored sense bit set both ways — rather than re-deriving each arm's
//! algebra a second time and comparing two spellings of one mistake.
//!
//! What makes each row go red:
//!
//! - **The defining equations** — the signed distance from the ball
//!   centre to each support, measured in that support's own closed form,
//!   must be `−r·side`. Red if a trace's normal, its material fold, or
//!   the crossing itself is wrong by any amount.
//! - **Both configurations, per arm** — the same pair with the sense bit
//!   flipped must move the centre to the OTHER side and satisfy the
//!   flipped equations. Red if an arm silently assumes one configuration
//!   (the ARMS-1 lesson: `plane_sphere_blend` assumed the pocket and only
//!   the dome exposed it).
//! - **The trimlines are the contact circles** — each lies ON its
//!   support (signed distance zero) at distance exactly `r` from the
//!   centre, and the setback is its Euclidean displacement from the rim.
//! - **The branch** — as `r → 0` the centre returns the RIM POINT, which
//!   is the structural answer to "which of the two circles the offset
//!   surfaces meet in is my edge". Red if a `√` picks the far crossing.
//! - **The spine** — a coaxial arm's torus is centred on the axis at the
//!   ball centre's own level with major radius the centre's own radial
//!   coordinate; a ruled arm's cylinder is centred ON the ball centre.
//! - **The plane–sphere cross-check** — the shared reduction, run on the
//!   pair that already had its own arm, agrees with `plane_sphere_blend`
//!   to the last bit of the tolerance. One derivation, two doors.
//! - **The refusal roster** — every `BlendArm::name` appears in the
//!   `SpineUnsupported` payload the front door hands back.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::oracles::sigma;
use geom::{Curve3, Surface};
use geom_brep::SurfaceSide::{self, Inner, Outer};
use geom_core::{Point3, UnitVec3, Vec3};
use sweep::blend::arms::{BlendArm, Branch, Meridian, Ruling, plane_sphere_blend};
use sweep::blend::{Convexity, FILLET3_SPINE_KIND_RECOURSE, ball_side};
use sweep::test_support::Minted;
use sweep::test_support::minted_arm;

const EPS: f64 = 1e-12;

/// The signed distance from `p` to `s`, POSITIVE on the chart normal's
/// side — each surface's own closed form, written independently of the
/// arms so the check is a specification and not a restatement.
fn signed_dist(s: &Surface<f64>, p: Point3<f64>) -> f64 {
    match *s {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            (p - origin).dot(normal)
        }
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            let d = p - origin;
            (d - axis * d.dot(axis)).norm() - radius.get()
        }
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            (p - center).norm() - radius.get()
        }
        Surface::Cone {
            frame, half_angle, ..
        } => {
            let (apex, axis) = (frame.origin(), frame.axis());
            let d = p - apex;
            let v = d.dot(axis);
            let rho = (d - axis * v).norm();
            rho * half_angle.cos() - v.abs() * half_angle.sin()
        }
        Surface::Torus { frame, ring } => {
            let (center, axis) = (frame.origin(), frame.axis());
            let d = p - center;
            let v = d.dot(axis);
            let rho = (d - axis * v).norm();
            (rho - ring.major_radius()).hypot(v) - ring.minor_radius()
        }
        _ => panic!("no closed form for this support kind"),
    }
}

/// One arm fixture: the two supports, the rim point they share, and the
/// sheet the pair's symmetry gives.
struct Row {
    what: &'static str,
    a: Surface<f64>,
    b: Surface<f64>,
    rim: Point3<f64>,
    /// The coaxial sheet, when the pair is one; `None` for a ruled pair.
    axis: Option<(Point3<f64>, Vec3<f64>)>,
    /// The ruling, when the pair is one.
    tau: Option<Vec3<f64>>,
}

fn cone(apex_y: f64, half_angle: f64) -> Surface<f64> {
    Surface::Cone {
        frame: geom::Frame::new(
            Point3::new(0.0, apex_y, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        half_angle: geom::HalfAngle::fixture(half_angle),
    }
}

fn cyl(origin: Point3<f64>, axis: Vec3<f64>, radius: f64, u_ref: Vec3<f64>) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(origin, axis, u_ref),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

fn sphere(center: Point3<f64>, radius: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(center, Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

/// A torus about `y`: its tube's circle in the meridian of `+x` is
/// centred at `(major, level)`.
fn torus(level: f64, major: f64, minor: f64) -> Surface<f64> {
    let y = Vec3::new(0.0, 1.0, 0.0);
    Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.0, level, 0.0), y, Vec3::new(1.0, 0.0, 0.0)),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    }
}

fn plane(origin: Point3<f64>, normal: Vec3<f64>, u_ref: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(origin, normal, u_ref),
    }
}

/// Every curved row, each on the SAME rim point `(0.8, 0.6, 0)` so the
/// fixtures differ only in what meets there.
///
/// The coaxial rows sit on the y-axis; the ruled two on the ruling `+z`
/// through the same point (two unit cylinders 1.6 apart, and one of them
/// cut by a plane through the rim containing the ruling).
fn rows() -> Vec<Row> {
    let up = Vec3::new(0.0, 1.0, 0.0);
    let rim = Point3::new(0.8, 0.6, 0.0);
    // The cone through the rim whose generator falls three units of
    // radius per unit of axis: apex at 0.6 + 0.8/3.
    let steep = cone(0.6 + 0.8 / 3.0, 3.0f64.atan());
    // A second cone through the same rim, opening the other way at 45°.
    let shallow = cone(0.6 - 0.8, core::f64::consts::FRAC_PI_4);
    let unit_sphere = sphere(Point3::new(0.0, 0.0, 0.0), 1.0);
    // The second sphere of the sphere–sphere pair: the unit sphere
    // through the same rim from the other side, centred at `(0, 1.2)`.
    let mate_sphere = sphere(Point3::new(0.0, 1.2, 0.0), 1.0);
    let coaxial_cyl = cyl(
        Point3::new(0.0, 0.0, 0.0),
        up,
        0.8,
        Vec3::new(1.0, 0.0, 0.0),
    );
    let flat = plane(Point3::new(0.0, 0.6, 0.0), up, Vec3::new(1.0, 0.0, 0.0));
    let sheet = Some((Point3::new(0.0, 0.6, 0.0), up));
    let tau = Vec3::new(0.0, 0.0, 1.0);
    let ruled_a = cyl(
        Point3::new(0.0, 0.0, 0.0),
        tau,
        1.0,
        Vec3::new(1.0, 0.0, 0.0),
    );
    let ruled_b = cyl(
        Point3::new(1.6, 0.0, 0.0),
        tau,
        1.0,
        Vec3::new(1.0, 0.0, 0.0),
    );
    let ruled_plane = plane(Point3::new(0.0, 0.6, 0.0), up, tau);
    // Two tori through the rim, on either side of it.
    let outer_torus = torus(0.3, 1.2, 0.5);
    let inner_torus = torus(0.45, 0.6, 0.25);
    let mut rows = vec![
        Row {
            what: "a sphere and a cone",
            a: unit_sphere.clone(),
            b: steep.clone(),
            rim,
            axis: sheet,
            tau: None,
        },
        Row {
            what: "a cone and a plane",
            a: steep.clone(),
            b: flat.clone(),
            rim,
            axis: sheet,
            tau: None,
        },
        Row {
            what: "two cones",
            a: steep.clone(),
            b: shallow,
            rim,
            axis: sheet,
            tau: None,
        },
        Row {
            what: "a cylinder and a cone",
            a: coaxial_cyl.clone(),
            b: steep.clone(),
            rim,
            axis: sheet,
            tau: None,
        },
        Row {
            what: "a cylinder and a sphere",
            a: coaxial_cyl.clone(),
            b: unit_sphere.clone(),
            rim,
            axis: sheet,
            tau: None,
        },
        Row {
            what: "two spheres",
            a: unit_sphere.clone(),
            b: mate_sphere,
            rim,
            axis: sheet,
            tau: None,
        },
        Row {
            what: "a cylinder and a plane",
            a: coaxial_cyl.clone(),
            b: flat.clone(),
            rim,
            axis: sheet,
            tau: None,
        },
        Row {
            what: "two parallel cylinders",
            a: ruled_a.clone(),
            b: ruled_b,
            rim,
            axis: None,
            tau: Some(tau),
        },
        Row {
            what: "a cylinder and a plane along a ruling",
            a: ruled_a,
            b: ruled_plane,
            rim,
            axis: None,
            tau: Some(tau),
        },
    ];
    rows.extend(
        [
            ("a torus and a plane", flat.clone()),
            ("a torus and a cylinder", coaxial_cyl.clone()),
            ("a torus and a cone", steep.clone()),
            ("a torus and a sphere", unit_sphere.clone()),
            ("two tori", inner_torus),
        ]
        .map(|(what, b)| Row {
            what,
            a: outer_torus.clone(),
            b,
            rim,
            axis: sheet,
            tau: None,
        }),
    );
    rows
}

impl Row {
    /// Build this row's blend at `radius` with the two stored sense bits.
    fn blend(
        &self,
        radius: f64,
        senses: (SurfaceSide, SurfaceSide),
    ) -> (
        Result<sweep::blend::arms::ArmRecord<f64>, geom_core::OrthonormalizeError>,
        Point3<f64>,
    ) {
        if let Some((origin, axis)) = self.axis {
            let sheet = Meridian::new(
                geom::Line {
                    origin,
                    dir: geom::stated_direction(axis),
                },
                self.rim,
                geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
            )
            .expect("the sheet's frame mints");
            let (ta, da) = sheet.trace(&self.a, senses.0).expect("a coaxial trace");
            let (tb, db) = sheet.trace(&self.b, senses.1).expect("a coaxial trace");
            assert!(
                da.abs() < EPS && db.abs() < EPS,
                "{}: the fixture is coaxial, departures {da}/{db}",
                self.what
            );
            let b = Ok(sheet.blend(ta, tb, geom_core::Size::fixture(radius), Branch::Rim));
            let center = sweep::blend::arms::sheet_center(
                self.rim,
                sheet.sheet_normal(),
                ta,
                tb,
                radius,
                Branch::Rim,
            );
            (b, center)
        } else {
            let sheet = Ruling {
                tau: geom_core::UnitVec3::checked(
                    self.tau.expect("a ruled row carries its ruling"),
                ),
                rim: self.rim,
                lever: 1.0,
            };
            let (ta, da) = sheet.trace(&self.a, senses.0).expect("a ruled trace");
            let (tb, db) = sheet.trace(&self.b, senses.1).expect("a ruled trace");
            assert!(
                da.abs() < EPS && db.abs() < EPS,
                "{}: the fixture shares its ruling, departures {da}/{db}",
                self.what
            );
            let b = sheet.blend(
                ta,
                tb,
                geom_core::Size::fixture(radius),
                Branch::Rim,
                geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
            );
            let center = sweep::blend::arms::sheet_center(
                self.rim,
                sheet.tau.get(),
                ta,
                tb,
                radius,
                Branch::Rim,
            );
            (b, center)
        }
    }
}

/// **The defining equations, both configurations, every arm.** The ball
/// centre is at distance exactly `r` from each support on its material
/// side, and each trimline is the contact circle there.
#[test]
fn every_curved_arm_solves_the_rolling_ball_equations_in_both_configurations() {
    let radius = 0.05;
    for row in rows() {
        let mut centers = Vec::new();
        for senses in [
            (Inner, Inner),
            (Outer, Outer),
            (Inner, Outer),
            (Outer, Inner),
        ] {
            let (blend, center) = row.blend(radius, senses);
            let blend = minted_arm(
                blend,
                sweep::blend::BlendKind::Fillet,
                geom_core::Tol::witness(),
            );
            for (s, sense, which) in [(&row.a, senses.0, "first"), (&row.b, senses.1, "second")] {
                let d = signed_dist(s, center);
                assert!(
                    (d + radius * sigma(sense)).abs() < EPS,
                    "{} {senses:?}: the ball centre is {d} from its {which} support, \
                     wanted {}",
                    row.what,
                    -radius * sigma(sense)
                );
            }
            // The trimlines are the contact loci: on the support, at
            // distance `r` from the centre, and the setback is the
            // Euclidean displacement from the rim.
            let radial = match row.axis {
                Some((o, k)) => {
                    let d = row.rim - o;
                    (d - k * d.dot(k)).normalize()
                }
                None => Vec3::new(0.0, 0.0, 0.0),
            };
            for (s, trim, which) in [
                (&row.a, &blend.trim_a, "first"),
                (&row.b, &blend.trim_b, "second"),
            ] {
                let q = match trim.0 {
                    Curve3::Circle(circle) => {
                        let center = circle.frame().origin();
                        let radius = circle.radius();
                        center + radial * radius
                    }
                    Curve3::Line(geom::Line { origin, .. }) => origin,
                    _ => panic!("a blend trimline is a circle or a line"),
                };
                assert!(
                    signed_dist(s, q).abs() < EPS,
                    "{} {senses:?}: the {which} trimline is {} off its support",
                    row.what,
                    signed_dist(s, q)
                );
                assert!(
                    ((q - center).norm() - radius).abs() < EPS,
                    "{} {senses:?}: the {which} contact is {} from the centre, wanted {radius}",
                    row.what,
                    (q - center).norm()
                );
                assert!(
                    ((q - row.rim).norm() - trim.1).abs() < EPS,
                    "{} {senses:?}: the {which} setback {} is not the displacement {}",
                    row.what,
                    trim.1,
                    (q - row.rim).norm()
                );
            }
            centers.push(center);
        }
        // The fold is LIVE: no two configurations of one arm put the
        // ball in the same place.
        for i in 0..centers.len() {
            for j in (i + 1)..centers.len() {
                assert!(
                    (centers[i] - centers[j]).norm() > 1e-6,
                    "{}: configurations {i} and {j} put the ball centre in one place — \
                     the material-side fold is not being read",
                    row.what
                );
            }
        }
    }
}

/// **The spine each arm mints.** A coaxial arm's torus sits on the axis
/// at the ball centre's own level, major radius the centre's own radial
/// coordinate and minor the requested one; a ruled arm's cylinder is
/// centred on the ball centre itself and its spine never folds.
#[test]
fn every_curved_arm_mints_its_spine_from_the_ball_centre() {
    let radius = 0.05;
    for row in rows() {
        let (blend, center) = row.blend(radius, (Inner, Inner));
        let blend = minted_arm(
            blend,
            sweep::blend::BlendKind::Fillet,
            geom_core::Tol::witness(),
        );
        match (row.axis, blend.surface.clone()) {
            (
                Some((o, k)),
                Surface::Torus {
                    frame: torus_frame,
                    ring,
                    ..
                },
            ) => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (tc, axis) = (torus_frame.origin(), torus_frame.axis());
                let d = center - o;
                let along = k * d.dot(k);
                assert!((tc - (o + along)).norm() < EPS, "{}", row.what);
                assert!((axis - k).norm() < EPS, "{}", row.what);
                assert!(
                    (major_radius - (d - along).norm()).abs() < EPS,
                    "{}: major {major_radius} is not the centre's radial coordinate",
                    row.what
                );
                assert!((minor_radius - radius).abs() < EPS, "{}", row.what);
                assert!(
                    (blend.record.band.spine().curvature() - 1.0 / major_radius).abs() < EPS,
                    "{}: the spine curvature is 1/s",
                    row.what
                );
                assert!(
                    major_radius > minor_radius,
                    "{}: the fixture's spine clears its tube",
                    row.what
                );
            }
            (
                None,
                Surface::Cylinder {
                    frame: cylinder_frame,
                    radius: cr,
                    ..
                },
            ) => {
                let (origin, axis) = (cylinder_frame.origin(), cylinder_frame.axis());
                assert!((origin - center).norm() < EPS, "{}", row.what);
                assert!((axis - row.tau.unwrap()).norm() < EPS, "{}", row.what);
                assert!((cr.get() - radius).abs() < EPS, "{}", row.what);
                assert!(
                    blend.record.band.spine().curvature() == 0.0,
                    "{}: a straight spine has no curvature",
                    row.what
                );
            }
            (_, other) => panic!("{}: unexpected blend surface {other:?}", row.what),
        }
    }
}

/// **The branch is the rim's own.** Two offset surfaces of a coaxial
/// pair meet in TWO circles and the blend belongs to exactly one of
/// them — the one that collapses onto the requested edge as the ball
/// shrinks. Red if any closed form picks the far crossing.
#[test]
fn the_ball_centre_returns_the_rim_as_the_radius_vanishes() {
    for row in rows() {
        let mut previous = f64::INFINITY;
        for radius in [1e-2, 1e-4, 1e-6, 1e-8] {
            let (_, center) = row.blend(radius, (Inner, Inner));
            let gap = (center - row.rim).norm();
            assert!(
                gap < 100.0 * radius,
                "{}: at r = {radius} the ball centre is {gap} from the rim — the far \
                 crossing, not this edge",
                row.what
            );
            assert!(gap < previous, "{}: the gap must shrink", row.what);
            previous = gap;
        }
    }
}

/// **One derivation, two doors.** The shared sheet reduction, run on the
/// plane–sphere pair that already had its own closed form, agrees with
/// [`plane_sphere_blend`] — spine, tube, and both trim circles. Red if
/// either spelling drifts from the other.
#[test]
fn the_shared_reduction_agrees_with_the_plane_sphere_arm() {
    let radius = 0.05;
    // The dome's own configuration: the unit sphere's equator on a flat
    // base, material inside both.
    let sphere_c = Point3::new(0.0, 0.0, 0.0);
    let rim = Point3::new(1.0, 0.0, 0.0);
    let n = Vec3::new(0.0, -1.0, 0.0);
    for sphere_sense in [true, false] {
        let old = plane_sphere_blend(
            Point3::new(0.0, 0.0, 0.0),
            -UnitVec3::exact_y(),
            Vec3::new(1.0, 0.0, 0.0),
            sphere_c,
            1.0,
            geom_core::Size::fixture(radius),
            geom_brep::FaceSense::of_same_sense(sphere_sense),
            // A CONVEX chain: the ball rests on the material side of both.
            Convexity::Convex,
            geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
        )
        .minted(sweep::blend::BlendKind::Fillet, geom_core::Tol::witness());
        let sheet = Meridian::new(
            geom::Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: geom_core::UnitVec3::exact_y(),
            },
            rim,
            geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
        )
        .expect("the sheet's frame mints");
        // The plane's stored normal IS `n` and its material side is the
        // one the outward normal already names, so its sense is `true`.
        let (tp, _) = sheet
            .trace(
                &plane(Point3::new(0.0, 0.0, 0.0), n, Vec3::new(1.0, 0.0, 0.0)),
                ball_side(Convexity::Convex, geom_brep::FaceSense::ALONG),
            )
            .unwrap();
        let (ts, _) = sheet
            .trace(
                &sphere(sphere_c, 1.0),
                ball_side(
                    Convexity::Convex,
                    geom_brep::FaceSense::of_same_sense(sphere_sense),
                ),
            )
            .unwrap();
        let new = minted_arm(
            Ok::<_, ()>(sheet.blend(tp, ts, geom_core::Size::fixture(radius), Branch::Rim)),
            sweep::blend::BlendKind::Fillet,
            geom_core::Tol::witness(),
        );
        let (
            Surface::Torus {
                frame: torus_frame_2,
                ring: ring_0,
            },
            Surface::Torus {
                frame: torus_frame,
                ring,
            },
        ) = (old.surface.clone(), new.surface.clone())
        else {
            panic!("both doors mint a torus");
        };
        let c0 = torus_frame_2.origin();
        let c1 = torus_frame.origin();
        assert!((c0 - c1).norm() < 1e-12, "sphere_sense = {sphere_sense}");
        let (m0, n0) = (ring_0.major_radius(), ring_0.minor_radius());
        let (m1, n1) = (ring.major_radius(), ring.minor_radius());
        assert!((m0 - m1).abs() < 1e-12, "sphere_sense = {sphere_sense}");
        assert!((n0 - n1).abs() < 1e-12, "sphere_sense = {sphere_sense}");
        for (o, w) in [(&old.trim_a, &new.trim_a), (&old.trim_b, &new.trim_b)] {
            let (Curve3::Circle(k1), Curve3::Circle(k2)) = (o.0.clone(), w.0.clone()) else {
                panic!("both doors mint circles");
            };
            let frame = k2.frame();
            let a = k1.frame().origin();
            let b = frame.origin();
            let ra = k1.radius();
            let rb = k2.radius();
            assert!((a - b).norm() < 1e-12, "sphere_sense = {sphere_sense}");
            assert!((ra - rb).abs() < 1e-12, "sphere_sense = {sphere_sense}");
            // The setbacks agree in MAGNITUDE: the plane–sphere arm keeps
            // a signed one on the plane (a pocket's widening reads
            // positive), the shared reduction the unsigned Euclidean
            // displacement, which is the conservative reading for
            // predicate 2's `gap − setback − setback`.
            assert!(
                (o.1.abs() - w.1).abs() < 1e-12,
                "sphere_sense = {sphere_sense}: setbacks {} vs {}",
                o.1,
                w.1
            );
        }
    }
}

/// **The refusal advertises every arm.** `SpineUnsupported`'s payload is
/// a `&'static str`, so the roster is hand-written; this row is what
/// makes it a checked claim rather than a stale one.
#[test]
fn the_refusal_roster_names_every_arm_and_nothing_else() {
    let roster = sweep::blend::arm_roster();
    // The roster lists PAIRS, so the pair half of each arm's name is
    // what must appear; the chamfer's strip shares the plane–plane row.
    let mut want: Vec<&str> = BlendArm::ALL
        .iter()
        .map(|a| a.name().split(" →").next().unwrap())
        .collect();
    want.sort_unstable();
    want.dedup();
    // The roster's own rows, read back out of the payload text: the
    // parenthesised list, split on the separator it is written with.
    let inner = roster
        .split_once('(')
        .and_then(|(_, rest)| rest.rsplit_once(')'))
        .map(|(inner, _)| inner)
        .expect("the roster payload is a parenthesised list");
    let mut have: Vec<&str> = inner.split('/').map(str::trim).collect();
    have.sort_unstable();
    have.dedup();
    // BOTH directions: a new arm that is not advertised reds, and a
    // roster row whose arm has been retired reds too.
    assert_eq!(
        have, want,
        "the SpineUnsupported roster and the arm table disagree: roster {have:?}, arms \
         {want:?}"
    );
}

/// **An arm's [`BlendArm::kinds`] are the ones its [`BlendArm::name`]
/// says.** A name that spells its pair spells every kind the arm takes and
/// no other; the coaxial arms' name a family, whose kinds are the ones
/// the meridian sheet traces.
#[test]
fn an_arms_kinds_are_the_ones_its_name_says() {
    use geom::SurfaceKind::{Cone, Cylinder, Nurbs, Plane, Sphere, Spindle, Torus};
    let named = |k: &geom::SurfaceKind| k.name();
    let sorted = |mut v: Vec<&'static str>| {
        v.sort_unstable();
        v.dedup();
        v
    };
    let traced = sorted(
        rows()
            .iter()
            .filter(|r| r.tau.is_none())
            .flat_map(|r| [named(&r.a.kind()), named(&r.b.kind())])
            .collect(),
    );
    for arm in BlendArm::ALL {
        let pair = arm.name().split(" \u{2192}").next().unwrap();
        let said = if pair == "coaxial surfaces of revolution" {
            traced.clone()
        } else {
            sorted(
                [Cone, Cylinder, Nurbs, Plane, Sphere, Spindle, Torus]
                    .iter()
                    .map(named)
                    .filter(|k| pair.contains(k))
                    .collect(),
            )
        };
        let kinds = sorted(arm.kinds().iter().map(named).collect());
        assert_eq!(kinds, said, "{arm:?}, named {pair}");
    }
}

/// **The spine-kind recourse names a kind and a family for every arm.**
/// [`FILLET3_SPINE_KIND_RECOURSE`] states the door's extent in the
/// order the door itself tests it: the support KINDS the arm table
/// traces, and then the two FAMILIES those kinds may meet in. For every
/// fillet arm, each of its [`BlendArm::kinds`] must appear in the
/// sentence's KIND CLAUSE, its first `;`-delimited segment, and the
/// family it belongs to (read off the arm's own
/// [`BlendArm::is_coaxial_torus`] / [`BlendArm::is_ruled`] predicates)
/// must be named after it.
///
/// Red on an arm whose support kind the sentence does not name, and on
/// an arm in neither family, which owes the sentence a third clause.
#[test]
fn the_spine_kind_recourse_names_a_family_for_every_arm() {
    // The sentence's KIND CLAUSE: everything before its first
    // semicolon. The families and the leftovers come after it, so a
    // kind word found here is one the sentence admits as a SUPPORT.
    let kind_clause = FILLET3_SPINE_KIND_RECOURSE
        .split(';')
        .next()
        .expect("the sentence's kind clause is its first ;-delimited segment");

    // The phrase the sentence must carry for each family, keyed by the
    // arm's own predicates rather than by anything parsed out of a
    // name.
    let family = |arm: BlendArm| -> Option<&'static str> {
        if arm.is_coaxial_torus() {
            Some("coaxial surfaces of revolution sharing a rim")
        } else if arm.is_ruled() || arm.is_plane_plane() {
            // Both mint a cylinder band about a straight spine; the
            // plane–plane pair reaches its closed form before the
            // shared-sheet reduction, but a caller reading the sentence
            // is told about the request, not the branch.
            Some("planes or cylinders sharing a ruling")
        } else {
            None
        }
    };

    // Collect every failure and report the SET, so one run names all of
    // them rather than the first.
    let mut missing_kind: Vec<(BlendArm, geom::SurfaceKind)> = Vec::new();
    let mut no_family: Vec<BlendArm> = Vec::new();
    let mut missing_family: Vec<(BlendArm, &'static str)> = Vec::new();

    for arm in BlendArm::ALL {
        // The strip and the coaxial chamfer are the CHAMFER's arms, refused by
        // its own early return ([`BlendError::ChamferArmUnsupported`])
        // before any analytic-arm classification, so no caller reads
        // THIS sentence about them.
        if arm.is_chamfer() {
            continue;
        }

        for kind in arm.kinds() {
            if !kind_clause.contains(kind.name()) {
                missing_kind.push((arm, *kind));
            }
        }
        match family(arm) {
            None => no_family.push(arm),
            Some(phrase) => {
                if !FILLET3_SPINE_KIND_RECOURSE.contains(phrase) {
                    missing_family.push((arm, phrase));
                }
            }
        }
    }

    assert!(
        missing_kind.is_empty(),
        "the spine-kind recourse's kind clause does not name a support kind these arms \
         blend: {missing_kind:?}\n  clause: {kind_clause}"
    );
    assert!(
        no_family.is_empty(),
        "these arms are in neither family the sentence names, which is a third family \
         owing it a clause: {no_family:?}"
    );
    assert!(
        missing_family.is_empty(),
        "the spine-kind recourse does not name the family these arms belong to: \
         {missing_family:?}\n  {FILLET3_SPINE_KIND_RECOURSE}"
    );
}
