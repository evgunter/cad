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
use topo::clearance::{
    Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, SharedCell, embedded,
};
use topo::construction::Construct as _;
use topo::test_support::{Stored, restate_geometry, restate_surface};
use topo::{AtRestBody, Body, SurfaceKey, ValidationError};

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
    let band = geom_core::Band::linear(tol()).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: pairs,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    embedded(&of, faces, band, budgets).verdict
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

/// **Two rods that also lean along the rims' common tangent are `Embedded`,
/// without a long walk.** The tied-vertex arm reads a pair on one side of the
/// plate only where neither wall leans along the tangent over the cell's
/// reach, which no cell the walk reaches meets here, and the two walls
/// are stuck together at the vertex. A cell the band's width there parts them,
/// so the pair is split and not refused (`parted_in_a_smaller`), and smaller
/// cells of it certify. Red if that is withdrawn, or if the pair is
/// admitted to the arm for its tie alone and spends the pair budget there.
#[test]
fn two_rods_leaning_along_the_rims_tangent_are_embedded() {
    let mut refused = Vec::new();
    for (rods, lean) in [(Rods::Bosses, -0.05), (Rods::Holes, 0.05)] {
        let built = two_on_a_plate(rods, (lean, 0.2), (-lean, 0.2));
        let verdict = asked(&built, 256);
        if !matches!(verdict, Embedding::Embedded) {
            refused.push(format!("{rods:?}: {verdict:?}"));
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}

/// **Two rods leaning along the tangent and opening at half a degree are
/// `Embedded` too**, bosses and holes: 124 and 199 splits at ε 1e-9 and 1e-6.
/// Red if the walls are refused as stuck together at the vertex.
#[test]
fn two_rods_opening_at_half_a_degree_are_embedded() {
    let half = 0.25_f64.to_radians().tan();
    for (rods, lean) in [(Rods::Bosses, -half), (Rods::Holes, half)] {
        let built = two_on_a_plate(rods, (lean, 0.2), (-lean, 0.2));
        let verdict = asked(&built, 256);
        assert!(
            matches!(verdict, Embedding::Embedded),
            "{rods:?}: {verdict:?}"
        );
    }
}

/// The unit rod about `z` less the unit rod about `y`, that one first cut off by
/// the plane through the ruling at `(1, 0, 0)` that opens at `omega` from the
/// wall there.
fn less_a_rod_cut_off_at(omega: f64) -> Built {
    let wall = turned("the wall", rim(0.0, 1.0, 0.0), &[]);
    let pin = turned(
        "the pin",
        rim(0.0, 1.0, 0.0),
        &[(Vec3::unit_x(), -core::f64::consts::FRAC_PI_2)],
    );
    let mut block = brick::<f64>((0.0, 8.0), (-8.0, 8.0), (-8.0, 8.0), tol());
    for by in [
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), omega),
        Affine3::translation(Vec3::unit_x()),
    ] {
        let by = geom_core::test_support::rigid(&by, tol());
        block = topo::transform_rigid(&block, &by).unwrap();
    }
    let cut = topo::intersect(&pin, &finished("the block", block, tol()), tol());
    topo::subtract(&wall, &body(cut), tol())
}

/// **A wall and a flat face opening at 5° from a vertex they share alone are
/// parted**: the rod's wall and the oblique floor another leaves in it. The body
/// is refused still, for two walls across the ellipse they share
/// (`work/embedgate/two-walls-across-the-ellipse-an-oblique-cut-leaves-are-parted-by-nothing.md`),
/// so what holds here is that the floor is not what it is refused for. Not asked
/// above ε 1e-9, where those walls spend the pair budget, minutes. Red if the
/// wall and the floor are refused as stuck together at the vertex.
#[test]
fn a_floor_opening_at_five_degrees_from_a_wall_is_not_what_is_refused() {
    if geom_core::Band::linear(tol()).unwrap().zero() > 1e-9 {
        return;
    }
    let refused = less_a_rod_cut_off_at(5f64.to_radians());
    let said = format!("{refused:?}");
    assert!(
        refused.is_err() && said.contains("shared: Edge") && !said.contains("shared: Vertex"),
        "{said}"
    );
}

/// A carrier's scalars, in the order [`restate_geometry`] visits them.
fn carrier_scalars(carrier: &Curve3<f64>) -> Vec<f64> {
    let seen = RefCell::new(Vec::new());
    let _ = carrier.fixture_at(geom_core::lift::Stated(|x: f64| {
        seen.borrow_mut().push(x);
        x
    }));
    seen.into_inner()
}

/// The plate with two bosses whose walls cross from the common vertex, the
/// one at `x > 0` leaning by `(−lx, −ly)` and the other by `(lx, ly)`, which
/// no boolean builds. It is the two with their leans exchanged, which stand
/// apart, each boss slid over in proportion to its height. A lean reversed
/// keeps its foot's ellipse, so each foot stays, each cap's rim and top vertex
/// move by twice the lean, and each wall is the cylinder of the lean
/// reversed. Every edge keeps its parameters.
fn bosses_leaning_across((lx, ly): Lean) -> Body<f64> {
    let mut body = two_on_a_plate(Rods::Bosses, (-lx, -ly), (lx, ly)).into_body();
    let slid = |p: Point3<f64>| p - Vec3::new(lx, ly, 0.0) * (2.0 * p.x.signum() * p.z);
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
        let along = Vec3::new(-side * lx, -side * ly, 1.0);
        let axis = along * (1.0 / along.norm());
        let across = Vec3::new(1.0, 0.0, side * lx) * (1.0 / lx.hypot(1.0));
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
    body
}

/// **Two bosses whose walls pass through each other from the common vertex
/// are no finished body.** Tier 3 passes the body, since it checks no two
/// faces against each other. The finish asks the embedding question, and it
/// refuses, once, at the two walls' one shared vertex, which no separator
/// parts them at. Red if the arm's one-sided case reads the walls without
/// asking how they lean (`injective::opening`): the body then finishes.
#[test]
fn two_bosses_crossing_from_a_common_vertex_are_not_embedded() {
    let body = bosses_leaning_across((0.05, -0.25));
    assert_eq!(topo::validate_geometric(&body, tol()), Ok(()), "tier 3");
    let refused = topo::finish(topo::Built::of(body.clone()), tol())
        .map(|_| ())
        .expect_err("the walls cross");
    let [
        ValidationError::EmbeddingUncertified {
            refusal:
                EngineRefusal::Uncertified {
                    a,
                    b,
                    shared: SharedCell::Vertex(at),
                    arm: CertificateArm::Departure,
                },
            ..
        },
    ] = refused.as_slice()
    else {
        panic!("the embedding question, at a vertex: {refused:?}");
    };
    for wall in [a, b] {
        assert!(
            matches!(body.face_surface(*wall), Ok(Surface::Cylinder { .. })),
            "a boss's wall: {wall:?}"
        );
    }
    let (_, at) = body
        .vertex_points()
        .find(|(v, _)| v == at)
        .expect("a vertex of the body");
    assert!(
        (at - Point3::origin()).norm() < 1e-12,
        "the common vertex: {at:?}"
    );
}
