//! **One solid whose walls cross off every edge they share, at every
//! door.** Each body here is wrong by construction (a hole that runs out
//! through the plate's side, or through another hole) and each has an
//! honest twin. Three readings are asked of it: the finish, tier 3′ (the
//! census's whole search), and the embedding question
//! ([`topo::clearance::embedded`]).
//!
//! Only the embedding question names every crossing. The finish asks
//! neither search yet (`docs/DESIGN.md` `[topology.tiers]`, *Not yet*;
//! `work/embedgate/the-at-rest-gate-certifies-embedding.md`), so it
//! passes a crossing that no face's own check sees. [`Finish::Passes`] on
//! a crossed body is that gap: the row goes red when a gate closes it,
//! and the answer to assert then is a refusal.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::{Curve3, Surface};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3, Size, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use sweep::{Extrusion, extrude, loft_body};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};
use topo::construction::{Construct, Rechart};
use topo::{AtRestBody, Body, Built, NotFinished, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

/// The finish's answer.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Finish {
    Passes,
    /// Check 9 finds the ring's edge crossing an outer loop's.
    RingMeetsOuter,
    /// The body's volume reads negative.
    NegativeVolume,
}

/// What the two searches read of a body that finishes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Searches {
    /// Tier 3′ passes: the census finds no meeting.
    census_passes: bool,
    /// The embedding question names a crossing; else it certifies.
    crosses: bool,
}

const APART: Searches = Searches {
    census_passes: true,
    crosses: false,
};
/// A crossing both searches find.
const FOUND: Searches = Searches {
    census_passes: false,
    crosses: true,
};
/// A crossing of two walls on spline carriers, which the census has no
/// lane to read inside one solid (`topo::census`, "Genuinely undetected").
const CENSUS_BLIND: Searches = Searches {
    census_passes: true,
    crosses: true,
};

fn read(name: &str, body: &AtRestBody<f64>, want: Searches) {
    let census = body.validate_pseudomanifold(body.records(), tol());
    let report = topo::clearance::embedded(
        &body.geometric(),
        body.faces().map(|(k, _)| k).collect(),
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    let crosses = match &report.verdict {
        Embedding::Embedded => false,
        Embedding::Crosses(_) => true,
        Embedding::Refused(why) => panic!("{name}: the embedding question refuses: {why:?}"),
    };
    let got = Searches {
        census_passes: census.is_ok(),
        crosses,
    };
    assert_eq!(
        got, want,
        "{name}: census {census:?}, embedding {:?}",
        report.verdict
    );
}

fn check(name: &str, got: &Result<AtRestBody<f64>, NotFinished>, want: Finish) {
    let is = |f: &ValidationError| match want {
        Finish::Passes => false,
        Finish::RingMeetsOuter => matches!(f, ValidationError::RingMeetsOuter { .. }),
        Finish::NegativeVolume => matches!(f, ValidationError::NegativeVolume { .. }),
    };
    match got {
        Ok(_) => assert_eq!(want, Finish::Passes, "{name} finishes"),
        Err(e) => assert!(
            !e.as_slice().is_empty() && e.as_slice().iter().all(is),
            "{name}: expected {want:?}, refused {:?}",
            e.as_slice()
        ),
    }
}

fn poly(corners: &[(f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(
        corners
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    )
}

fn rect((x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> ProfileLoop<f64> {
    poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// The square on its corner at `(x, 0)`, its corners `r` from there.
fn diamond(x: f64, r: f64) -> ProfileLoop<f64> {
    poly(&[(x, -r), (x + r, 0.0), (x, r), (x - r, 0.0)])
}

fn at(z: f64) -> SketchPlane<f64> {
    SketchPlane::xy_at(Point3::new(0.0, 0.0, z))
}

/// The ruled loft of two holed sections, at `z = 0` and `z = 2`.
fn lofted(bottom: Vec<ProfileLoop<f64>>, top: Vec<ProfileLoop<f64>>) -> AtRestBody<f64> {
    loft_body::<f64>(&[bottom, top], &[at(0.0), at(2.0)], 1, tol())
        .expect("the sections loft")
        .body
}

/// The plate both loft sections stand in.
fn plate() -> ProfileLoop<f64> {
    rect((-4.0, 4.0), (-2.0, 2.0))
}

/// Two square holes at the bottom, the left one the larger.
fn holes() -> Vec<ProfileLoop<f64>> {
    vec![
        plate(),
        rect((-3.0, -1.0), (-1.0, 1.0)),
        rect((1.0, 3.0), (-0.8, 0.8)),
    ]
}

/// **Two holes that change sides cross half way up, on verbs alone.**
/// On both caps every ring is nested in the plate and clear of the other,
/// so no face's own check has a crossing to find; at `z = 1` both holes
/// stand on the axis. The walls are planar where the holes only shift,
/// and doubly ruled where the square turns into a diamond.
#[test]
fn lofted_holes_that_swap_sides_finish_and_only_the_embedding_question_names_them() {
    let shifted = |left: (f64, f64), right: (f64, f64)| {
        vec![plate(), rect(left, (-1.0, 1.0)), rect(right, (-0.8, 0.8))]
    };
    let turned = |left: f64, right: f64| vec![plate(), diamond(left, 1.2), diamond(right, 1.1)];
    for (name, top, want) in [
        ("shifted apart", shifted((-2.8, -0.8), (0.8, 2.8)), APART),
        (
            "shifted across",
            shifted((1.0, 3.0), (-3.0, -1.0)),
            CENSUS_BLIND,
        ),
        ("turned apart", turned(-2.0, 2.0), APART),
        ("turned across", turned(2.0, -2.0), CENSUS_BLIND),
    ] {
        read(name, &lofted(holes(), top), want);
    }
}

/// The hole's one curved wall, moved onto another sheet through the same
/// four corners `(±1, 0)`: the unit cylinder about `z`, or the quadratic
/// sheet over the parabola `y = 1 − x²`. Both reach `y = 1` at `x = 0`.
#[derive(Clone, Copy, Debug)]
enum Sheet {
    Cylinder,
    Spline,
}

/// The D-shaped hole: `(−1, 0) → (1, 0)` straight, back by a shallow arc
/// that tops out at `y = 0.3`.
fn d_hole() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), 0.3),
    ])
}

fn extruded(loops: Vec<ProfileLoop<f64>>, half: f64) -> AtRestBody<f64> {
    let profile = Profile::new(at(-half), loops)
        .validate(tol())
        .expect("the profile validates");
    extrude(
        &profile,
        Extrusion::Vector(Vec3::new(0.0, 0.0, 2.0 * half)),
        tol(),
    )
    .expect("the profile extrudes")
    .body
}

/// `body` with its one cylinder wall on `sheet`, the wall's rims on the
/// caps `z = slope·x ± 0.5` moved with it, handed to the finish.
fn bowed(body: &AtRestBody<f64>, sheet: Sheet, slope: f64) -> Result<AtRestBody<f64>, NotFinished> {
    let mut body = Body::clone(body);
    let (wall, sense) = body
        .faces()
        .find(|(k, _)| matches!(body.face_surface(*k), Ok(Surface::Cylinder { .. })))
        .map(|(k, f)| (k, f.sense))
        .expect("one curved wall");
    let knots = |degree| KnotVector::bezier(degree, (0.0, 1.0)).unwrap();
    let parabola =
        |z: f64| [(1.0, 0.0), (0.0, 2.0), (-1.0, 0.0)].map(|(x, y)| Point3::new(x, y, z));
    let surface = match sheet {
        Sheet::Cylinder => Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, tol()),
        },
        Sheet::Spline => {
            let (low, high) = (parabola(-0.5), parabola(0.5));
            let net = (0..3).flat_map(|i| [low[i], high[i]]).collect();
            let sheet = geom::NurbsSurface::new(knots(2), knots(1), net, vec![1.0; 6]).unwrap();
            Surface::Nurbs(std::sync::Arc::new(sheet).into())
        }
    };
    let chart = Rechart::new(surface, wall, sense);
    let mut specs = body
        .carried_redescriptions(std::slice::from_ref(&chart))
        .expect("the wall's edges carry");
    for (edge, spec) in &mut specs {
        if !matches!(spec.carrier, Curve3::Circle(_) | Curve3::Ellipse(_)) {
            continue;
        }
        let (start, _) = body.edge_vertices(*edge).unwrap();
        let (_, start) = body.vertex_points().find(|(k, _)| *k == start).unwrap();
        let along = start.x > 0.0;
        let cap = if start.z - slope * start.x > 0.0 {
            0.5
        } else {
            -0.5
        };
        spec.carrier = match sheet {
            Sheet::Spline => {
                let mut poles = parabola(cap).to_vec();
                if !along {
                    poles.reverse();
                }
                (spec.param_start, spec.param_end) = (0.0, 1.0);
                let rim = geom::NurbsCurve3::new(knots(2), poles, vec![1.0; 3]).unwrap();
                Curve3::Nurbs(std::sync::Arc::new(rim).into())
            }
            Sheet::Cylinder => {
                // The parameter runs from `(1, 0)` over `y = 1` to
                // `(−1, 0)`, or back on the reversed conic.
                let turn = if along { 1.0 } else { -1.0 };
                let from = if along { 0.0 } else { PI };
                (spec.param_start, spec.param_end) = (from, from + PI);
                let centre = Point3::new(0.0, 0.0, cap);
                let long = (1.0 + slope * slope).sqrt();
                let axis = Vec3::new(-slope, 0.0, 1.0) / long * turn;
                if slope == 0.0 {
                    Curve3::circle(centre, axis, Size::fixture(1.0), Vec3::unit_x())
                } else {
                    let major = Vec3::new(1.0, 0.0, slope) / long;
                    Curve3::Ellipse(geom::Ellipse::new(
                        geom::Frame::new(centre, axis, major),
                        Size::fixture(long),
                        Size::fixture(1.0),
                    ))
                }
            }
        };
        let EdgeDescriptionSpec::Intersection { selector, .. } = &mut spec.description else {
            panic!("a rim is its wall's crossing with a cap");
        };
        *selector = CurveSelector::Witness(Point3::new(0.0, 1.0, cap));
    }
    let specs: Vec<(_, EdgeCurveSpec<f64>)> = specs;
    body.set_face_surfaces_describing(vec![chart], &specs, tol())
        .expect("the wall moves");
    topo::finish(Built::of(body), tol())
}

/// The plate `|x| ≤ x`, `y` in `ys`, with the D-shaped hole, between the
/// planes `z = 0.4·x ± 0.5`, so the hole's rims are ellipses once its wall
/// is the unit cylinder.
fn tilted(x: f64, ys: (f64, f64)) -> AtRestBody<f64> {
    let slab = extruded(vec![rect((-x, x), ys), d_hole()], 3.0);
    let cut = |body: &AtRestBody<f64>, z: f64| {
        let plane = topo::test_support::split_plane(
            Point3::new(0.0, 0.0, z),
            Vec3::new(-0.4, 0.0, 1.0),
            tol(),
        );
        topo::split(body, &plane, tol()).expect("the slab splits")
    };
    let upper = cut(&slab, -0.5).above.body().unwrap().clone();
    cut(&upper, 0.5).below.body().unwrap().clone()
}

/// **A hole that runs out through the plate's side finishes where its
/// rims are ellipses**, however deep it runs out and however shallowly.
/// Both searches name it. A plate whose cross-section is under the hole's
/// `π/2` reads a negative volume first: the volume takes the whole hole
/// away, the part outside the plate too.
#[test]
fn a_hole_through_the_side_finishes_where_its_rims_are_ellipses() {
    for (name, x, ys, finish, searches) in [
        ("0.4 out", 5.0, (-5.0, 0.6), Finish::Passes, FOUND),
        ("0.001 out", 1.5, (-0.5, 0.999), Finish::Passes, FOUND),
        ("0.4 in", 5.0, (-5.0, 1.4), Finish::Passes, APART),
        ("0.0001 in", 5.0, (-5.0, 1.0001), Finish::Passes, APART),
        ("area 1.625", 1.25, (-0.05, 0.6), Finish::Passes, FOUND),
        (
            "area 1.56",
            1.2,
            (-0.05, 0.6),
            Finish::NegativeVolume,
            FOUND,
        ),
    ] {
        let got = bowed(&tilted(x, ys), Sheet::Cylinder, 0.4);
        check(name, &got, finish);
        if let Ok(body) = got {
            read(name, &body, searches);
        }
    }
}

/// **On flat caps the same hole refuses on a circle and finishes on a
/// spline**, and an outline bowed through its own far side finishes on
/// both.
#[test]
fn a_wall_bowed_through_the_outline_on_a_flat_cap() {
    let holed = |top: f64| vec![rect((-5.0, 5.0), (-5.0, top)), d_hole()];
    let outline = || {
        vec![bulge_loop(
            [
                (-5.0, 0.0, 0.0),
                (-1.0, 0.0, -0.3),
                (1.0, 0.0, 0.0),
                (5.0, 0.0, 0.0),
                (5.0, 0.6, 0.0),
                (-5.0, 0.6, 0.0),
            ]
            .map(|(x, y, bulge)| (Point2::new(x, y), bulge))
            .to_vec(),
        )]
    };
    for (name, loops, sheet, finish, searches) in [
        (
            "hole in, circle",
            holed(1.4),
            Sheet::Cylinder,
            Finish::Passes,
            APART,
        ),
        (
            "hole in, spline",
            holed(1.4),
            Sheet::Spline,
            Finish::Passes,
            APART,
        ),
        (
            "hole out, circle",
            holed(0.6),
            Sheet::Cylinder,
            Finish::RingMeetsOuter,
            FOUND,
        ),
        (
            "hole out, spline",
            holed(0.6),
            Sheet::Spline,
            Finish::Passes,
            FOUND,
        ),
        (
            "outline, circle",
            outline(),
            Sheet::Cylinder,
            Finish::Passes,
            FOUND,
        ),
        (
            "outline, spline",
            outline(),
            Sheet::Spline,
            Finish::Passes,
            FOUND,
        ),
    ] {
        let got = bowed(&extruded(loops, 0.5), sheet, 0.0);
        check(name, &got, finish);
        if let Ok(body) = got {
            read(name, &body, searches);
        }
    }
}
