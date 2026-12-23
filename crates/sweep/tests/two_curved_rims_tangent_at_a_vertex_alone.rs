//! **Two walls whose curved rims are tangent at a vertex the walls share
//! alone are read apart** (`topo::clearance::embedded`): a boss over a
//! hole beside it, both leaning `0.3` rad about `x` and cut by `z = 0`, so
//! both rims are ellipses in that plane, tangent outside one another at
//! `(0.3, 0, 0)`. The boss's wall stands above the plane and the hole's
//! hangs below it, so the walls meet at the touch alone. Each rim runs on
//! through the touch, so each wall is presented by its rim read past the
//! vertex, and tier 3's tie between the two rims is what parts them
//! (`injective::tied_apart`).
//!
//! Two bosses, or two holes, tangent at a vertex put both walls on one side
//! of the plate, where the arm asks more: that the walls lean apart, and not
//! along the rims' tangent.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, Frame, Surface};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec};
use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use std::cell::RefCell;

use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded};
use topo::construction::Construct as _;
use topo::test_support::{Stored, restate_geometry, restate_surface};
use topo::{AtRestBody, FaceKey, SurfaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The circle of radius `r` about `(cx, 0)` as one segment, its vertex at
/// azimuth `az`.
fn rim(cx: f64, r: f64, az: f64) -> ProfileLoop<f64> {
    RawLoop::new([(
        Point2::new(cx + r * az.cos(), r * az.sin()),
        Segment::Arc(Arc2 {
            centre: Point2::new(cx, 0.0),
            radius: r,
            sweep: TAU,
        }),
    )])
}

/// The rod on `rim`, `z ∈ [−3, 3]`, leant `0.3` rad about `x`.
fn leaning(what: &str, rim: ProfileLoop<f64>) -> AtRestBody<f64> {
    turned(what, rim, &[(Vec3::unit_x(), 0.3)])
}

/// The rod on `rim`, `z ∈ [−3, 3]`, turned about each axis through the
/// origin in order.
fn turned(what: &str, rim: ProfileLoop<f64>, turns: &[(Vec3<f64>, f64)]) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![rim])
        .validate(tol())
        .unwrap();
    let extent = Extrusion::Distance {
        depth: 6.0,
        side: ExtrudeSide::Along,
    };
    let mut rod = extrude(&profile, extent, tol()).unwrap().body.into_body();
    let turns = turns
        .iter()
        .map(|&(axis, by)| Affine3::rotation_about_axis(Point3::origin(), axis, by));
    let down = Affine3::translation(Vec3::new(0.0, 0.0, -3.0));
    for by in core::iter::once(down).chain(turns) {
        let by = geom_core::test_support::rigid(&by, tol());
        rod = topo::transform_rigid(&rod, &by).unwrap();
    }
    finished(what, rod, tol())
}

type Built = Result<topo::boolean::BooleanResult<f64>, topo::boolean::BooleanError>;

fn body(r: Built) -> AtRestBody<f64> {
    r.unwrap().body().unwrap().body.clone()
}

/// The square slab `|x|, |y| ≤ x` over `z`.
fn slab(what: &str, x: f64, z: (f64, f64)) -> AtRestBody<f64> {
    finished(what, brick::<f64>((-x, x), (-x, x), z, tol()), tol())
}

/// The plate with the leaning hole, united with the leaning boss.
fn boss_beside_a_hole(hole_az: f64, boss_az: f64) -> AtRestBody<f64> {
    let boss = body(topo::intersect(
        &leaning("the tall boss", rim(0.0, 0.3, boss_az)),
        &slab("the slab", 2.0, (0.0, 1.0)),
        tol(),
    ));
    let holed = body(topo::subtract(
        &slab("the plate", 1.0, (-0.5, 0.0)),
        &leaning("the bore", rim(0.4, 0.1, hole_az)),
        tol(),
    ));
    body(topo::union(&boss, &holed, tol()))
}

/// **Each pose of the two rims' vertices is `Embedded`**, as built and
/// turned about a generic axis: a vertex of each rim at the touch, or of one
/// alone, each rim one segment. Red if a pair of walls each read past the
/// vertex is refused before its tie is asked.
///
/// Each rim as two arcs with a vertex at the touch is still refused there:
/// its walls are read by a corner whose straight sides are not the rims
/// (`work/embedgate/fourteen-bodies-refused-where-two-faces-meet-at-one-vertex.md`
/// on `embedgate/tangent-at-a-vertex`, cause 7).
#[test]
fn a_boss_beside_a_hole_with_ellipse_rims_tangent_at_a_vertex_is_embedded() {
    let mut refused = Vec::new();
    let turn =
        Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.7), Vec3::new(1.0, 2.0, 3.0), 0.7);
    let turn = geom_core::test_support::rigid(&turn, tol());
    for (pose, hole_az, boss_az, turned) in [
        ("a vertex of each there", PI, 0.0, false),
        ("the boss's alone", 0.0, 0.0, false),
        ("the hole's alone", PI, PI, false),
        ("a vertex of each there, turned", PI, 0.0, true),
    ] {
        let built = boss_beside_a_hole(hole_az, boss_az);
        let body = if turned {
            finished(pose, topo::transform_rigid(&built, &turn).unwrap(), tol())
        } else {
            built
        };
        let verdict = asked(&body, 1 << 16);
        if !matches!(verdict, Embedding::Embedded) {
            refused.push(format!("{pose}: {verdict:?}"));
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}

/// The embedding question's verdict on `body`'s one solid, within `pairs`
/// cell pairs.
fn asked(body: &AtRestBody<f64>, pairs: usize) -> Embedding {
    let of = body.geometric();
    let solids: Vec<_> = of.body().solids().map(|(k, _)| k).collect();
    let &[solid] = solids.as_slice() else {
        panic!("one solid, not {}", solids.len());
    };
    let faces = of.body().faces_of_solid(solid).unwrap_or_default();
    asked_of(body, faces, pairs)
}

/// The verdict on `body`'s two walls alone.
fn walls_alone(body: &AtRestBody<f64>) -> Embedding {
    let of = body.geometric();
    let round = |s| matches!(of.body().get_surface(s), Ok(Surface::Cylinder { .. }));
    let walls: Vec<_> = of
        .body()
        .faces()
        .filter_map(|(f, face)| round(face.surface).then_some(f))
        .collect();
    assert_eq!(walls.len(), 2, "two walls");
    asked_of(body, walls, 1 << 12)
}

fn asked_of(body: &AtRestBody<f64>, faces: Vec<FaceKey>, pairs: usize) -> Embedding {
    let band = geom_core::Band::linear(tol()).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: pairs,
    };
    embedded(&body.geometric(), faces, band, budgets).verdict
}

/// How far a rod's axis leans along `x` and along `y`, per unit of height.
type Lean = (f64, f64);

/// The rod of radius `0.3` leaning by `(lx, ly)`, its rim in `z = 0` tangent
/// to the `y` axis at the origin, where its one vertex is, and standing on
/// the `side` of it (`−1` or `1`) along `x`.
fn rod(side: f64, (lx, ly): Lean) -> AtRestBody<f64> {
    let about_y = lx.atan();
    let across = Vec3::new(about_y.cos(), 0.0, -about_y.sin());
    let back = -(ly / (1.0 + lx * lx + ly * ly).sqrt()).asin();
    let az = if side < 0.0 { 0.0 } else { PI };
    turned(
        "a rod",
        rim(side * 0.3, 0.3, az),
        &[(Vec3::unit_y(), about_y), (across, back)],
    )
}

/// Two rods whose rims are tangent at the origin, as bosses on a plate or as
/// holes through it.
#[derive(Clone, Copy, Debug)]
enum Rods {
    Bosses,
    Holes,
}

/// The plate `z ∈ [−0.5, 0]` with a rod for each `(side, lean)`.
fn on_a_plate(rods: Rods, stand: &[(f64, Lean)]) -> AtRestBody<f64> {
    let mut plate = slab("the plate", 1.0, (-0.5, 0.0));
    for &(side, lean) in stand {
        let rod = rod(side, lean);
        plate = match rods {
            Rods::Bosses => {
                let boss = topo::intersect(&rod, &slab("the slab", 2.0, (0.0, 1.0)), tol());
                body(topo::union(&plate, &body(boss), tol()))
            }
            Rods::Holes => body(topo::subtract(&plate, &rod, tol())),
        };
    }
    plate
}

/// The plate with two rods: at `x < 0` leaning by `left`, at `x > 0` by
/// `right`.
fn two_on_a_plate(rods: Rods, left: Lean, right: Lean) -> AtRestBody<f64> {
    on_a_plate(rods, &[(-1.0, left), (1.0, right)])
}

/// **Two bosses, or two holes, leaning straight apart on one side of the
/// plate are `Embedded`**: the arm's one-sided case, the walls hinged on the
/// rims' common tangent. Red if only walls on opposite sides of the rims'
/// plane are asked of the tied-vertex arm.
#[test]
fn two_rods_leaning_straight_apart_from_a_common_vertex_are_embedded() {
    for (rods, lean) in [(Rods::Bosses, -0.05), (Rods::Holes, 0.05)] {
        let built = two_on_a_plate(rods, (lean, 0.0), (-lean, 0.0));
        let verdict = asked(&built, 1 << 16);
        assert!(
            matches!(verdict, Embedding::Embedded),
            "{rods:?}: {verdict:?}"
        );
    }
}

/// **Two rods that also lean along the rims' common tangent are refused
/// without a split.** The bodies are valid. The arm reads a pair on one side
/// of the plate only where neither wall leans along the tangent over the
/// cell's reach, which no cell above the walk's floor meets here, so asking
/// it would spend thousands of splits on the same refusal. Red (the pair
/// budget runs out) if the pair is admitted for its tie alone.
#[test]
fn two_rods_leaning_along_the_rims_tangent_are_refused_at_once() {
    for (rods, lean) in [(Rods::Bosses, -0.05), (Rods::Holes, 0.05)] {
        let built = two_on_a_plate(rods, (lean, 0.2), (-lean, 0.2));
        let verdict = asked(&built, 256);
        assert!(
            matches!(
                verdict,
                Embedding::Refused(EngineRefusal::Uncertified { .. })
            ),
            "{rods:?}: {verdict:?}"
        );
    }
}

/// A carrier's scalars, in the order [`restate_geometry`] visits them.
fn carrier_scalars(carrier: &Curve3<f64>) -> Vec<f64> {
    let seen = RefCell::new(Vec::new());
    let _ = carrier.fixture_at(&geom_core::lift::Stated(|x: f64| {
        seen.borrow_mut().push(x);
        x
    }));
    seen.into_inner()
}

/// The plate with a boss each side leaning **toward** the other by `lean`:
/// walls that cross from the common vertex, which no boolean builds. It is the
/// two leaning apart by as much, each boss slid over along `x` in proportion
/// to its height: its foot stays, its cap's rim and top vertex move by
/// `2·lean`, and its wall is the cylinder of the lean turned about. Every edge
/// keeps its parameters.
fn bosses_leaning_together(lean: f64) -> AtRestBody<f64> {
    let mut body = two_on_a_plate(Rods::Bosses, (-lean, 0.0), (lean, 0.0)).into_body();
    let slid = |p: Point3<f64>| p - Vec3::new(2.0 * lean * p.x.signum() * p.z, 0.0, 0.0);
    // The new carriers, and each scalar run they restate, old and new.
    let mut runs: Vec<(Stored, Vec<f64>, Vec<f64>)> = Vec::new();
    let mut edges = Vec::new();
    for (e, edge) in body.edges() {
        let curve = body.get_curve_geom(edge.curve).unwrap();
        let curve = curve.certified().unwrap();
        let (a, b) = curve.params();
        let (from, mid) = (curve.carrier().eval(a), curve.carrier().mid_point(a, b));
        if mid.z < 1e-9 {
            continue;
        }
        let mut spec = curve.restated_spec();
        spec.carrier = if matches!(spec.carrier, Curve3::Line(_)) {
            // The ruling, `a` still its parameter at its start.
            let (p, q) = (slid(from), slid(curve.carrier().eval(b)));
            let line = EdgeCurveSpec::line_between(p, q).carrier;
            line.translated((p - q) * (a / (q - p).norm())).unwrap()
        } else {
            // The cap's rim, a whole turn from its vertex.
            let top = slid(from);
            runs.push((
                Stored::Point,
                vec![from.x, from.y, from.z],
                vec![top.x, top.y, top.z],
            ));
            spec.carrier.translated(top - from).unwrap()
        };
        runs.push((
            Stored::Curve,
            carrier_scalars(curve.carrier()),
            carrier_scalars(&spec.carrier),
        ));
        if let EdgeDescriptionSpec::Intersection { selector, .. } = &mut spec.description {
            *selector = CurveSelector::Witness(spec.carrier.mid_point(a, b));
        }
        edges.push((e, spec));
    }
    assert_eq!(edges.len(), 4, "each boss's ruling and its cap's rim");

    let scalars = RefCell::new(Vec::new());
    restate_geometry(&mut body.clone(), |at, x| {
        scalars.borrow_mut().push((at, x));
        x
    });
    let was = scalars.into_inner();
    let mut scalars = was.clone();
    for (kind, old, new) in runs {
        let here = |w: &[(Stored, f64)]| {
            w.iter()
                .zip(&old)
                .all(|(&(at, x), y)| at == kind && (x - y).abs() < 1e-9)
        };
        let found: Vec<usize> = was
            .windows(old.len())
            .enumerate()
            .filter_map(|(i, w)| here(w).then_some(i))
            .collect();
        let &[i] = found.as_slice() else {
            panic!("{kind:?} {old:?} is stored once, not {}", found.len());
        };
        for (slot, x) in scalars[i..].iter_mut().zip(new) {
            slot.1 = x;
        }
    }
    let next = RefCell::new(scalars.into_iter());
    restate_geometry(&mut body, |_, _| next.borrow_mut().next().unwrap().1);

    let walls: Vec<SurfaceKey> = body.faces().map(|(_, f)| f.surface).collect();
    for key in walls {
        let Ok(Surface::Cylinder { frame, radius }) = body.get_surface(key).cloned() else {
            continue;
        };
        let side = frame.origin().x.signum();
        let unit = 1.0 / lean.hypot(1.0);
        let axis = Vec3::new(-side * lean, 0.0, 1.0) * unit;
        let across = Vec3::new(1.0, 0.0, side * lean) * unit;
        // The rod's own chart: from its foot, and from its vertex's ruling.
        let foot = Point3::origin() + across * (side * 0.3) - axis * 3.0;
        let frame = Frame::new(foot, axis, across * -side);
        assert!(restate_surface(
            &mut body,
            key,
            Surface::Cylinder { frame, radius }
        ));
    }
    for (e, spec) in edges {
        body.set_edge_curve(e, spec, tol()).unwrap();
    }
    topo::mint_pcurves(&mut body, tol()).unwrap();
    finished("the laid bosses", body, tol())
}

/// **Two bosses whose walls pass through each other from the common vertex**:
/// the body `Crosses`, and its two walls asked alone are not `Embedded`.
/// Tier 3 passes the body, since it checks no two faces against each other.
/// The walls alone are what the tied-vertex arm decides: with the caps in,
/// the crossing is found on a wall and the other boss's cap. Red if the arm's
/// one-sided case does not decide the order of the leans
/// (`injective::opening`).
#[test]
fn two_bosses_crossing_from_a_common_vertex_are_not_embedded() {
    let body = bosses_leaning_together(0.05);
    let whole = asked(&body, 1 << 12);
    assert!(matches!(whole, Embedding::Crosses(_)), "{whole:?}");
    let walls = walls_alone(&body);
    assert!(!matches!(walls, Embedding::Embedded), "{walls:?}");
    // The control: the same walls leaning apart, asked alone.
    let apart = two_on_a_plate(Rods::Bosses, (-0.05, 0.0), (0.05, 0.0));
    let walls = walls_alone(&apart);
    assert!(matches!(walls, Embedding::Embedded), "{walls:?}");
}
