//! **A loop's lift reads one held line, breaks its runs where a side
//! ends, and gives each joint whole** (`topo::pcurves::Lift`), on built
//! bodies: a stored row on a cylinder, torus or sphere face is a harmonic
//! image, and one whose channel is constant is a coordinate line
//! (`geom_brep::Pcurve::coordinate_line`), so a row meeting a column there has
//! the meet of their held values as its joint point; the octant's two
//! meridians meet at its pole and are two runs; the three-arc disc's foot
//! parallel, three arcs on one line, is one run in four poses; and the
//! whole joint (`Lift::joint`) is the point and the two images' own values
//! a reader would assemble by hand.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Band, Bounds, CertifiedBounds, Decide, Point2, Point3, Tol};
use topo::pcurves::{JointKind, Lift};
use topo::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The scalars a row builds its body at.
trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
    + topo::validate::ConstructionFacts
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>
        + topo::validate::ConstructionFacts,
> Scalar for T
{
}

/// A point's brackets, for comparing two readings bit for bit.
fn bits<T: Bounds>(p: Point2<T>) -> [u64; 4] {
    [p.x.lo(), p.x.hi(), p.y.lo(), p.y.hi()].map(f64::to_bits)
}

/// The middle of `x`'s bracket.
fn mid<T: Bounds>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

/// The three-arc disc of radius `0.5` and height `1`, its top rim
/// filleted at `0.1`: a torus band whose foot parallel is three arcs.
/// `Err` where the fillet refuses it.
fn filleted_arc_disc<T: Scalar>() -> Result<topo::AtRestBody<T>, String> {
    use sweep::blend::fillet_edges;
    use sweep::test_support::{arc_polygon, finished, prism_at};
    let at = T::from_f64;
    let verts = arc_polygon(3, 0.5, Point2::new(0.0, 0.0))
        .into_iter()
        .map(|(p, bulge)| (p.map(at), at(bulge)))
        .collect();
    let disc = finished(
        "the disc",
        prism_at(verts, T::zero(), T::one(), tol()),
        tol(),
    );
    let rim: Vec<topo::EdgeKey> = disc
        .edges()
        .filter(|(_, e)| {
            matches!(
                disc.get_curve_geom(e.curve).unwrap().certified().map(|g| g.carrier().clone()),
                Some(geom::Curve3::Circle(c)) if (mid(c.frame().origin().z) - 1.0).abs() < 1e-9
            )
        })
        .map(|(k, _)| k)
        .collect();
    assert_eq!(rim.len(), 3, "the rim is three arcs");
    fillet_edges(&disc, &rim, at(0.1), tol())
        .map(|blended| blended.body)
        .map_err(|e| format!("{:?}", e.error))
}

/// The disc as built, turned one radian about a generic axis, a hundred
/// units from the origin, and mirrored across a generic plane.
fn posed_discs<T: Scalar>() -> Vec<(&'static str, Result<Body<T>, String>)> {
    use geom_core::{Affine3, Vec3};
    let at = T::from_f64;
    let moved = |m: Affine3<f64>| -> Result<Body<T>, String> {
        let home = filleted_arc_disc::<T>()?;
        let rigid = geom_core::test_support::rigid(&m.map(at), tol());
        T::finish(
            topo::Built::of(topo::transform_rigid(&home, &rigid).unwrap()),
            tol(),
        )
        .map(topo::AtRestBody::into_body)
        .map_err(|e| format!("{e:?}"))
    };
    let mirrored = || -> Result<Body<T>, String> {
        let home = filleted_arc_disc::<T>()?;
        let across = topo::Reflection::across(
            Point3::new(at(0.3), at(-0.2), at(0.1)),
            Vec3::new(at(0.48), at(-0.6), at(0.64)),
            tol(),
        )
        .map_err(|e| format!("{e:?}"))?;
        let image = topo::mirror_body(&home.into_body(), &across).map_err(|e| format!("{e:?}"))?;
        topo::test_support::completed(image, tol()).map_err(|e| format!("{e:?}"))
    };
    vec![
        (
            "as built",
            filleted_arc_disc::<T>().map(topo::AtRestBody::into_body),
        ),
        (
            "turned about a generic axis",
            moved(Affine3::rotation_about_axis(
                Point3::new(0.3, -0.2, 0.1),
                Vec3::new(0.48, -0.6, 0.64),
                1.0,
            )),
        ),
        (
            "a hundred units from the origin",
            moved(Affine3::translation(Vec3::new(60.0, -80.0, 0.0))),
        ),
        ("mirrored across a generic plane", mirrored()),
    ]
}

/// The octant of the unit ball: a quarter of a quarter disc revolved
/// about `y` by a right angle. Its sphere face is two meridians meeting
/// at the pole and an arc of the equator.
fn octant<T: Scalar>() -> Body<T> {
    use core::f64::consts::FRAC_PI_2;
    let at = T::from_f64;
    sweep::test_support::revolved_about_y_at(
        vec![
            (Point2::new(at(0.0), at(0.0)), at(0.0)),
            (Point2::new(at(1.0), at(0.0)), at((FRAC_PI_2 / 4.0).tan())),
            (Point2::new(at(0.0), at(1.0)), at(0.0)),
        ],
        sweep::Revolution::Partial(at(FRAC_PI_2)),
        tol(),
    )
}

/// Every curved face's loops with their lifts: `(face, its surface's
/// kind, the lift)`.
fn curved_lifts<T: Scalar>(body: &Body<T>) -> Vec<(FaceKey, &'static str, Lift<T>)> {
    let mut out = Vec::new();
    for (fk, _) in body.faces() {
        let kind = match body.face_surface(fk).unwrap() {
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            Surface::Sphere { .. } => "sphere",
            _ => continue,
        };
        for (lk, _, _) in body.face(fk).expect("a face of the body").loops() {
            let lift = Lift::read(body, lk).expect("a finished body's curved loop has its lift");
            out.push((fk, kind, lift));
        }
    }
    out
}

/// **A harmonic row meeting a harmonic column has the meet as its joint
/// point, and the whole joint is what a reader assembles by hand**, on a
/// cylinder and a torus face (the three-arc disc) and a sphere face (the
/// octant), at `f64` and at `Interval`. At every corner the joint point is
/// the column's held value and the row's, bit for bit, and each image's
/// held coordinate there is its held value bit for bit, so the meet is on
/// both images' lines exactly. At every joint, [`Lift::joint`]'s point is
/// [`Lift::joint_point`], its arriving value the row before's own exit and
/// its entering value the row's own entry, as `props::quad_lane`'s
/// `joint_defect` read them by hand; and the runs break exactly where the
/// kinds say a run does not go on.
///
/// Red under `Pcurve::coordinate_line` reading iso images alone (no corner on a
/// curved face: "no corner on a cylinder") and under a joint whose arriving
/// value is the entering one ("arriving").
#[test]
fn a_harmonic_row_meets_a_harmonic_column_at_the_meet_of_their_lines() {
    fn check<T: Scalar>(scalar: &str, bodies: Vec<(&'static str, Body<T>)>) {
        let mut corners: std::collections::BTreeMap<&str, usize> = Default::default();
        for (what, body) in &bodies {
            for (fk, kind, lift) in curved_lifts(body) {
                let singular = lift
                    .singular_joints(body, band())
                    .expect("incidence decided");
                let n = lift.rows().len();
                for i in 0..n {
                    let joint = lift.joint(i, &singular);
                    let row = &lift.rows()[i];
                    assert_eq!(
                        bits(joint.point),
                        bits(lift.joint_point(i)),
                        "{scalar} {what} {fk:?} joint {i}: the whole joint's point is joint_point"
                    );
                    assert_eq!(
                        bits(joint.entering),
                        bits(row.entry_exit_points().0),
                        "{scalar} {what} {fk:?} joint {i}: entering is the row's own entry"
                    );
                    if let Some(arriving) = joint.arriving {
                        let before = (i + n - 1) % n;
                        assert_eq!(
                            bits(arriving),
                            bits(lift.rows()[before].entry_exit_points().1),
                            "{scalar} {what} {fk:?} joint {i}: arriving is the row before's own exit"
                        );
                    } else {
                        assert_eq!(
                            joint.kind,
                            JointKind::Unjoined,
                            "{scalar} {what} {fk:?} joint {i}: no arriving value only where unjoined"
                        );
                    }
                    if joint.kind == JointKind::Corner {
                        *corners.entry(kind).or_default() += 1;
                        let before = (i + n - 1) % n;
                        let (a, b) = (
                            lift.rows()[before].coordinate_line().unwrap().line,
                            row.coordinate_line().unwrap().line,
                        );
                        let (column, row_line) = match a.axis {
                            geom_brep::ChartAxis::U => (a, b),
                            geom_brep::ChartAxis::V => (b, a),
                        };
                        assert_eq!(
                            bits(joint.point),
                            bits(Point2::new(column.value, row_line.value)),
                            "{scalar} {what} {fk:?} joint {i}: a corner is the meet"
                        );
                        let entry = row.entry_exit_points().0;
                        let held = match row.coordinate_line().unwrap().line.axis {
                            geom_brep::ChartAxis::U => entry.x,
                            geom_brep::ChartAxis::V => entry.y,
                        };
                        let value = row.coordinate_line().unwrap().line.value;
                        assert_eq!(
                            [held.lo(), held.hi()].map(f64::to_bits),
                            [value.lo(), value.hi()].map(f64::to_bits),
                            "{scalar} {what} {fk:?} joint {i}: the image's held coordinate is its line's value"
                        );
                    }
                }
                // The runs break exactly where a joint is not in a run.
                let runs = lift.runs(&singular).expect("every curved row holds a line");
                let mut first_of_run = vec![false; n];
                for run in &runs {
                    first_of_run[run.members[0].0] = true;
                }
                for (i, first) in first_of_run.iter().enumerate() {
                    let in_run = lift.joint(i, &singular).kind == JointKind::InRun;
                    assert_eq!(
                        *first,
                        !in_run || runs.len() == 1 && i == runs[0].members[0].0,
                        "{scalar} {what} {fk:?} joint {i}: a run starts where the joint is not in one"
                    );
                }
            }
        }
        for kind in ["cylinder", "torus", "sphere"] {
            assert!(
                corners.get(kind).copied().unwrap_or(0) > 0,
                "{scalar}: no corner on a {kind} ({corners:?})"
            );
        }
    }
    fn bodies<T: Scalar>() -> Vec<(&'static str, Body<T>)> {
        let mut out: Vec<(&'static str, Body<T>)> = posed_discs::<T>()
            .into_iter()
            .filter_map(|(what, body)| body.ok().map(|b| (what, b)))
            .collect();
        out.push(("the octant", octant::<T>()));
        out
    }
    check::<f64>("f64", bodies());
    check::<geom_core::Interval>("Interval", bodies());
}

/// **The octant's two meridians are two runs**: they meet at the pole,
/// on the sphere chart's singular set, each holding `u` at its own value.
/// The joint there is `Singular`, the other two are corners, and the
/// face's loop is three runs of one row each, at `f64` and at `Interval`.
///
/// Red under `Lift::runs` joining across the singular set (the pole joint
/// reads `Reverses`, not `Singular`).
#[test]
fn the_octants_meridians_are_two_runs_at_its_pole() {
    fn check<T: Scalar>(scalar: &str) {
        let body = octant::<T>();
        let lifts: Vec<_> = curved_lifts(&body)
            .into_iter()
            .filter(|(_, kind, _)| *kind == "sphere")
            .collect();
        assert_eq!(lifts.len(), 1, "{scalar}: the octant has one sphere loop");
        let (_, _, lift) = &lifts[0];
        let singular = lift
            .singular_joints(&body, band())
            .expect("incidence decided");
        let mut kinds: Vec<JointKind> = (0..lift.rows().len())
            .map(|i| lift.joint(i, &singular).kind)
            .collect();
        kinds.sort_by_key(|k| format!("{k:?}"));
        assert_eq!(
            kinds,
            [JointKind::Corner, JointKind::Corner, JointKind::Singular],
            "{scalar}: the pole is singular, the equator's two ends are corners"
        );
        let runs = lift.runs(&singular).expect("every row holds a line");
        assert_eq!(
            runs.iter().map(|r| r.members.len()).collect::<Vec<_>>(),
            [1, 1, 1],
            "{scalar}: two meridians and the equator are three runs"
        );
    }
    check::<f64>("f64");
    check::<geom_core::Interval>("Interval");
}

/// **The three-arc disc's foot parallel is one run in four poses**: its
/// three arcs hold the torus band's `v` at the wall, a rounding apart in
/// the mirrored pose, and the joints between them are in a run, so the
/// band's loop has a run of exactly those three rows. At `f64`, where
/// every pose builds.
///
/// Red under `Pcurve::coordinate_line` reading iso images alone (the band's
/// rows hold no line: `NotHeld`) and under a reversal break that breaks
/// where the way is the same.
#[test]
fn the_three_arc_discs_foot_parallel_is_one_run_in_every_pose() {
    for (what, body) in posed_discs::<f64>() {
        let Ok(body) = body else {
            panic!("{what}: the disc builds at f64");
        };
        let walls: Vec<FaceKey> = body
            .faces()
            .filter(|(fk, _)| matches!(body.face_surface(*fk).unwrap(), Surface::Cylinder { .. }))
            .map(|(fk, _)| fk)
            .collect();
        let on_wall = |he: topo::HalfEdgeKey| {
            let e = body.get_half_edge(he).unwrap().edge;
            let edge = body.get_edge(e).unwrap();
            [edge.he_plus, edge.he_minus].into_iter().any(|h| {
                let lp = body.get_half_edge(h).unwrap().parent_loop;
                walls.contains(&body.get_loop(lp).unwrap().face)
            })
        };
        let mut found = 0;
        for (_, kind, lift) in curved_lifts(&body) {
            if kind != "torus" {
                continue;
            }
            let singular = lift
                .singular_joints(&body, band())
                .expect("incidence decided");
            for run in lift.runs(&singular).expect("every band row holds a line") {
                let feet = run
                    .members
                    .iter()
                    .filter(|(i, _)| on_wall(lift.rows()[*i].half_edge))
                    .count();
                if feet > 0 {
                    assert_eq!(
                        (feet, run.members.len()),
                        (3, 3),
                        "{what}: the foot parallel's three arcs are one run, alone"
                    );
                    found += 1;
                }
            }
        }
        assert_eq!(found, 1, "{what}: one run on the wall");
    }
}

/// REVIEW PROBE: which poses of the disc build at each scalar, and each
/// body's corners by chart kind and joint kinds.
#[test]
fn review_probe_poses_and_kinds() {
    fn at<T: Scalar>(scalar: &str) {
        let mut bodies: Vec<(&'static str, Result<Body<T>, String>)> = posed_discs::<T>();
        bodies.push(("the octant", Ok(octant::<T>())));
        for (what, body) in bodies {
            let body = match body {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("REVIEW {scalar} {what}: DOES NOT BUILD: {}", &e[..e.len().min(160)]);
                    continue;
                }
            };
            let mut count: std::collections::BTreeMap<String, usize> = Default::default();
            for (_, kind, lift) in curved_lifts(&body) {
                let singular = lift.singular_joints(&body, band()).expect("decided");
                for i in 0..lift.rows().len() {
                    *count
                        .entry(format!("{kind}/{:?}", lift.joint(i, &singular).kind))
                        .or_default() += 1;
                }
            }
            eprintln!("REVIEW {scalar} {what}: {count:?}");
        }
    }
    at::<f64>("f64");
    at::<geom_core::Interval>("Interval");
}

/// REVIEW PROBE: the octant's sphere loop asked for its singular joints
/// at a band its equator vertices' distance from the pole (√2) lies in.
#[test]
fn review_probe_a_joint_in_the_band_of_a_pole() {
    let body = octant::<f64>();
    for (_, kind, lift) in curved_lifts(&body) {
        if kind != "sphere" {
            continue;
        }
        let wide = Band::new(0.5, 5.0).unwrap();
        eprintln!(
            "REVIEW octant sphere loop at a band holding sqrt 2: {:?}",
            lift.singular_joints(&body, wide)
        );
        let past = Band::new(2.0, 20.0).unwrap();
        eprintln!(
            "REVIEW octant sphere loop at a band whose zero holds sqrt 2: {:?}",
            lift.singular_joints(&body, past)
        );
    }
}
