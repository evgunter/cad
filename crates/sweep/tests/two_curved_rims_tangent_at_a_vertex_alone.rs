//! **Two walls whose curved rims are tangent at a vertex the walls share
//! alone are read apart** (`topo::clearance::embedded`): a boss over a
//! hole beside it, both leaning `0.3` rad about `x` and cut by `z = 0`, so
//! both rims are ellipses in that plane, tangent outside one another at
//! `(0.3, 0, 0)`. The boss's wall stands above the plane and the hole's
//! hangs below it, so the walls meet at the touch alone. Each rim runs on
//! through the touch, so each wall is presented by its rim read past the
//! vertex, whether the rim is one segment there or two arcs, and tier 3's
//! tie between the two rims is what parts them (`injective::tied_apart`, and
//! `injective::tied_rims` where a wall has a corner at the touch).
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
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::construction::Construct as _;
use topo::test_support::{Stored, restate_geometry, restate_surface};
use topo::{AtRestBody, SurfaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The circle of radius `r` about `(cx, 0)` as one segment, its vertex at
/// azimuth `az`.
fn rim(cx: f64, r: f64, az: f64) -> ProfileLoop<f64> {
    rim_in(1, cx, r, az)
}

/// [`rim`] as `arcs` equal arcs, the first from azimuth `az`.
fn rim_in(arcs: u32, cx: f64, r: f64, az: f64) -> ProfileLoop<f64> {
    let sweep = TAU / f64::from(arcs);
    RawLoop::new((0..arcs).map(|k| {
        let az = az + sweep * f64::from(k);
        (
            Point2::new(cx + r * az.cos(), r * az.sin()),
            Segment::Arc(Arc2 {
                centre: Point2::new(cx, 0.0),
                radius: r,
                sweep,
            }),
        )
    }))
}

/// The rod on `rim`, `z ∈ [−3, 3]`, leant `0.3` rad about `x`.
fn leaning(what: &str, rim: ProfileLoop<f64>) -> AtRestBody<f64> {
    turned(what, rim, &[(Vec3::unit_x(), 0.3)])
}

/// The rod on `rim`, `z ∈ [−3, 3]`, turned about each axis through the
/// origin in order.
fn turned(what: &str, rim: ProfileLoop<f64>, turns: &[(Vec3<f64>, f64)]) -> AtRestBody<f64> {
    turned_from(what, rim, turns, 3.0)
}

/// [`turned`], the rod over `z ∈ [−below, 3]` before it is turned.
fn turned_from(
    what: &str,
    rim: ProfileLoop<f64>,
    turns: &[(Vec3<f64>, f64)],
    below: f64,
) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![rim])
        .validate(tol())
        .unwrap();
    let extent = Extrusion::straight(3.0 + below, ExtrudeSide::Along);
    let mut rod = extrude(&profile, extent, tol()).unwrap().body.into_body();
    let turns = turns
        .iter()
        .map(|&(axis, by)| Affine3::rotation_about_axis(Point3::origin(), axis, by));
    let down = Affine3::translation(Vec3::new(0.0, 0.0, -below));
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

/// The plate with the leaning hole, united with the leaning boss, each rim
/// in so many arcs from its azimuth.
fn boss_beside_a_hole(hole: (u32, f64), boss: (u32, f64)) -> AtRestBody<f64> {
    let boss = body(topo::intersect(
        &leaning("the tall boss", rim_in(boss.0, 0.0, 0.3, boss.1)),
        &slab("the slab", 2.0, (0.0, 1.0)),
        tol(),
    ));
    let holed = body(topo::subtract(
        &slab("the plate", 1.0, (-0.5, 0.0)),
        &leaning("the bore", rim_in(hole.0, 0.4, 0.1, hole.1)),
        tol(),
    ));
    body(topo::union(&boss, &holed, tol()))
}

/// **The boss's wall and the hole's meet at the touch alone**, by the body's
/// own carriers and corners and none of the kernel's readings of a pair: the
/// two cylinders lean one way with their axes the sum of their radii apart, so
/// they touch along one ruling, which crosses `z = 0` at the touch and nowhere
/// else; and every edge of the one's walls ends on or over that plane, every
/// edge of the other's on or under it. The edges there are rulings and plane
/// sections of constant `z`, so an edge's ends hold its heights.
fn assert_walls_meet_at_the_touch_alone(pose: &str, body: &AtRestBody<f64>) {
    let mut walls = [(0.3, 1.0, Vec::new()), (0.1, -1.0, Vec::new())];
    for (key, f) in body.faces() {
        let Ok(Surface::Cylinder { frame, radius }) = body.get_surface(f.surface) else {
            continue;
        };
        let (_, side, frames) = walls
            .iter_mut()
            .find(|(r, ..)| (radius.get() - r).abs() < 1e-12)
            .unwrap();
        frames.push(*frame);
        for (_, e) in body.edges() {
            let faces = [e.he_plus, e.he_minus].map(|h| body.face_of_half_edge(h));
            if !faces.contains(&Some(key)) {
                continue;
            }
            let c = body
                .get_curve_geom(e.curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            let (a, b) = c.params();
            for z in [a, b].map(|t| c.carrier().eval(t).z) {
                assert!(z * *side >= -1e-12, "{pose}: a wall's edge ends at {z}");
            }
        }
    }
    let [(_, _, over), (_, _, under)] = &walls;
    assert!(!over.is_empty() && !under.is_empty(), "{pose}: both walls");
    for a in over {
        for b in under {
            assert!(a.axis().cross(b.axis()).norm() < 1e-12, "{pose}: parallel");
            let apart = (b.origin() - a.origin()).cross(a.axis()).norm();
            assert!((apart - 0.4).abs() < 1e-12, "{pose}: axes {apart} apart");
        }
    }
}

/// **Each pose of the two rims' vertices is `Embedded`**, as built and
/// turned about a generic axis: a vertex of each rim at the touch, or of one
/// alone, each rim one segment. Red if a pair of walls each read past the
/// vertex is refused before its tie is asked.
///
/// A rim in two or three arcs with a vertex at the touch, beside one that is
/// too or one of a single segment there, is the same: each wall is then a
/// corner of its arc and a ruling. Red if such a corner is read by its ruling
/// alone (`injective::tied_rims`).
#[test]
fn a_boss_beside_a_hole_with_ellipse_rims_tangent_at_a_vertex_is_embedded() {
    let mut refused = Vec::new();
    let turn =
        Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.7), Vec3::new(1.0, 2.0, 3.0), 0.7);
    let turn = geom_core::test_support::rigid(&turn, tol());
    for (pose, hole, boss, turned) in [
        ("a vertex of each there", (1, PI), (1, 0.0), false),
        ("the boss's alone", (1, 0.0), (1, 0.0), false),
        ("the hole's alone", (1, PI), (1, PI), false),
        ("a vertex of each there, turned", (1, PI), (1, 0.0), true),
        ("two arcs of each", (2, PI), (2, 0.0), false),
        ("two arcs of each, turned", (2, PI), (2, 0.0), true),
        ("two arcs of the boss's", (1, PI), (2, 0.0), false),
        ("three arcs of the hole's", (3, PI), (1, 0.0), false),
        ("three arcs of each", (3, PI), (3, 0.0), false),
    ] {
        let built = boss_beside_a_hole(hole, boss);
        assert_walls_meet_at_the_touch_alone(pose, &built);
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
    };
    embedded(&of, faces, band, budgets).verdict
}

/// How far a rod's axis leans along `x` and along `y`, per unit of height.
type Lean = (f64, f64);

/// The rod of radius `0.3` leaning by `(lx, ly)`, its rim in `z = 0` tangent
/// to the `y` axis at the origin, where its one vertex is, and standing on
/// the `side` of it (`−1` or `1`) along `x`.
fn rod(side: f64, lean: Lean) -> AtRestBody<f64> {
    rod_from(side, lean, 3.0)
}

/// [`rod`], from `below` under the rim's plane, as [`turned_from`] has it.
fn rod_from(side: f64, (lx, ly): Lean, below: f64) -> AtRestBody<f64> {
    let about_y = lx.atan();
    let across = Vec3::new(about_y.cos(), 0.0, -about_y.sin());
    let back = -(ly / (1.0 + lx * lx + ly * ly).sqrt()).asin();
    let az = if side < 0.0 { 0.0 } else { PI };
    turned_from(
        "a rod",
        rim(side * 0.3, 0.3, az),
        &[(Vec3::unit_y(), about_y), (across, back)],
        below,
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

/// **Two rods that also lean along the rims' common tangent are `Embedded`**,
/// at a lean along it of a ten-thousandth, a twentieth and a fifth, within
/// 256 pairs of cells: the walls open by the excess of one over the other
/// across the tangent, and no length is asked of what they lean along it
/// (`injective::opening`).
/// [`two_bosses_crossing_from_a_common_vertex_are_not_embedded`] is the
/// neighbour whose walls lean into each other.
#[test]
fn two_rods_leaning_along_the_rims_tangent_are_embedded() {
    for (rods, lean) in [(Rods::Bosses, -0.05), (Rods::Holes, 0.05)] {
        for along in [1e-4, 0.05, 0.2] {
            let built = two_on_a_plate(rods, (lean, along), (-lean, along));
            let verdict = asked(&built, 256);
            assert!(
                matches!(verdict, Embedding::Embedded),
                "{rods:?}, {along} along: {verdict:?}"
            );
        }
    }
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
fn bosses_leaning_across((lx, ly): Lean) -> AtRestBody<f64> {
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
        spec.carrier = if matches!(*spec.carrier, Curve3::Line(_)) {
            // The ruling, `a` still its parameter at its start.
            let (p, q) = (slid(from), slid(curve.carrier().eval(b)));
            let line = EdgeCurveSpec::line_between(p, q).carrier;
            geom_brep::StatedCurve::new(line.translated((p - q) * (a / (q - p).norm())).unwrap())
        } else {
            // The cap's rim, a whole turn from its vertex.
            let top = slid(from);
            runs.push((
                Stored::Point,
                vec![from.x, from.y, from.z],
                vec![top.x, top.y, top.z],
            ));
            geom_brep::StatedCurve::new(spec.carrier.translated(top - from).unwrap())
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
    finished("the crossing bosses", body, tol())
}

/// **Two bosses whose walls pass through each other from the common vertex
/// are not `Embedded`.** Tier 3 passes the body, since it checks no two faces
/// against each other. Red if the arm's one-sided case reads the walls
/// without asking how they lean (`injective::opening`): it reads `Embedded`.
#[test]
fn two_bosses_crossing_from_a_common_vertex_are_not_embedded() {
    let body = bosses_leaning_across((0.05, -0.25));
    let verdict = asked(&body, 1 << 12);
    assert!(!matches!(verdict, Embedding::Embedded), "{verdict:?}");
}

/// **Two bosses tangent at a common vertex are built on the plate wherever
/// their foot rims start**: the plate of [`two_bosses_crossing_from_a_common_vertex_are_not_embedded`]
/// with its two leaning bosses, each cut by the slab `|x|, |y| ≤ w`, `w` `0.7`
/// or `3`, from a rod reaching `0.5`, `1` or `3` under the plate's top,
/// united with the plate in both orders, as built and turned `0.7` about
/// `(1, 2, 3)`. Each boss's foot rim is a closed ellipse with its one vertex
/// at the touch, where the other boss's wall is tangent to it, so the second
/// union reads a whole turn whose seam touches a face. How far the rod
/// reaches, and the slab's width, move the region the slab's bottom face and
/// the rod's wall can share (C3), and with it where the rim's parameter
/// starts (asserted: the unturned rims start at two parameters or more; measured,
/// `−9.0867` and `−3.5487`, the second the start whose seam the face reading
/// once refused). Red if the
/// seam's touch is read on one side alone, the side its parameter's copy lands
/// on (`topo` face reading), or if the end the boundary pass does not name has
/// no piece of its own on a whole turn (`stretch_reading::at_both_ends`).
#[test]
fn bosses_tangent_at_a_vertex_build_wherever_their_rims_start() {
    let turn =
        Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.7), Vec3::new(1.0, 2.0, 3.0), 0.7);
    let turn = geom_core::test_support::rigid(&turn, tol());
    let mut starts: Vec<f64> = Vec::new();
    let mut refused = Vec::new();
    for (w, below) in [0.7, 3.0]
        .into_iter()
        .flat_map(|w| [0.5, 1.0, 3.0].map(|b| (w, b)))
    {
        for turned in [false, true] {
            let placed = |what: &str, b: AtRestBody<f64>| {
                if turned {
                    finished(what, topo::transform_rigid(&b, &turn).unwrap(), tol())
                } else {
                    b
                }
            };
            for boss_first in [false, true] {
                let pose =
                    format!("w {w}, below {below}, turned {turned}, boss first {boss_first}");
                let mut plate = placed("the plate", slab("the plate", 1.0, (-0.5, 0.0)));
                for (side, lean) in [(-1.0, (-0.05, 0.25)), (1.0, (0.05, -0.25))] {
                    let rod = placed("a rod", rod_from(side, lean, below));
                    let cut = placed("the slab", slab("the slab", w, (0.0, 1.0)));
                    let boss = match topo::intersect(&rod, &cut, tol()) {
                        Ok(r) => r.body().unwrap().body.clone(),
                        Err(e) => {
                            refused.push(format!("{pose}, boss at {side}: {e:?}"));
                            break;
                        }
                    };
                    if !turned {
                        for (_, e) in boss.edges() {
                            let c = boss
                                .get_curve_geom(e.curve)
                                .and_then(topo::CurveGeom::certified)
                                .unwrap();
                            let (t0, _) = c.params();
                            if matches!(c.carrier(), Curve3::Ellipse(_))
                                && c.carrier().eval(t0).z.abs() < 1e-9
                            {
                                starts.push(t0);
                            }
                        }
                    }
                    let united = if boss_first {
                        topo::union(&boss, &plate, tol())
                    } else {
                        topo::union(&plate, &boss, tol())
                    };
                    match united {
                        Ok(r) => plate = r.body().unwrap().body.clone(),
                        Err(e) => {
                            refused.push(format!("{pose}, boss at {side}: {e:?}"));
                            break;
                        }
                    }
                }
            }
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
    starts.sort_by(f64::total_cmp);
    starts.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    assert!(
        starts.len() > 1,
        "the foot rims start at more than one parameter: {starts:?}"
    );
}

// ===== Review probes for PR 12113 (probe branch only, never merged) =====

fn r_short(s: &str) -> String {
    s.chars().take(110).collect()
}

fn r_catch(f: impl FnOnce() -> String) -> String {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(s) => s,
        Err(p) => {
            let m = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_default();
            format!("PANIC {}", r_short(&m.replace('\n', " / ")))
        }
    }
}

fn r_body_sig(b: &AtRestBody<f64>) -> String {
    let (f, e) = (b.faces().count(), b.edges().count());
    let closed = topo::validate_closed(b).is_ok();
    match topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())) {
        Ok(p) => format!(
            "OK f{f} e{e} closed={closed} v={:.8e} pad={:.0e}",
            p.enclosure.volume, p.enclosure.volume_pad
        ),
        Err(err) => format!(
            "OK f{f} e{e} closed={closed} mass:{}",
            r_short(&format!("{err:?}"))
        ),
    }
}

fn r_op(what: &str, r: Built) -> Result<AtRestBody<f64>, String> {
    match r {
        Ok(r) => match r.body() {
            Some(b) => Ok(b.body.clone()),
            None => Err(format!("{what}: EMPTY")),
        },
        Err(e) => Err(format!("{what}: ERR {}", r_short(&format!("{e:?}")))),
    }
}

fn r_rod_az(side: f64, (lx, ly): Lean, below: f64, daz: f64) -> AtRestBody<f64> {
    let about_y = lx.atan();
    let across = Vec3::new(about_y.cos(), 0.0, -about_y.sin());
    let back = -(ly / (1.0 + lx * lx + ly * ly).sqrt()).asin();
    let az = if side < 0.0 { 0.0 } else { PI };
    turned_from(
        "a rod",
        rim(side * 0.3, 0.3, az + daz),
        &[(Vec3::unit_y(), about_y), (across, back)],
        below,
    )
}

fn r_bosses(below: f64, d: (f64, f64), boss_first: bool) -> String {
    let mut plate = slab("the plate", 1.0, (-0.5, 0.0));
    for (i, (side, lean)) in [(-1.0, (-0.05, 0.25)), (1.0, (0.05, -0.25))]
        .into_iter()
        .enumerate()
    {
        let daz = if i == 0 { d.0 } else { d.1 };
        let rod = r_rod_az(side, lean, below, daz);
        let cut = slab("the slab", 0.7, (0.0, 1.0));
        let boss = match r_op("boss", topo::intersect(&rod, &cut, tol())) {
            Ok(b) => b,
            Err(e) => return format!("{i} {e}"),
        };
        let united = if boss_first {
            topo::union(&boss, &plate, tol())
        } else {
            topo::union(&plate, &boss, tol())
        };
        match r_op("union", united) {
            Ok(b) => plate = b,
            Err(e) => return format!("{i} {e}"),
        }
    }
    r_body_sig(&plate)
}

fn r_child_bosses() {
    let ds = [0.0, 1e-9, 1e-7, 1e-5, 1e-3, 1e-2, 0.3];
    for below in [0.5, 3.0] {
        for d in ds {
            for sgn in [1.0, -1.0] {
                for which in ["second", "first"] {
                    if d == 0.0 && (sgn < 0.0 || which == "first") {
                        continue;
                    }
                    for boss_first in [false, true] {
                        let dd = if which == "second" {
                            (0.0, sgn * d)
                        } else {
                            (sgn * d, 0.0)
                        };
                        let sig = r_catch(|| r_bosses(below, dd, boss_first));
                        println!(
                            "R12113|below {below} d {:+e} {which} bf {boss_first}|{sig}",
                            sgn * d
                        );
                    }
                }
            }
        }
    }
}

fn r_rod(elliptic: bool, az: f64) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![rim(0.0, 0.3, az)])
        .validate(tol())
        .unwrap();
    let extent = if elliptic {
        Extrusion::Vector(Vec3::new(0.5, 0.2, 2.0))
    } else {
        Extrusion::straight(2.0, ExtrudeSide::Along)
    };
    let rod = extrude(&profile, extent, tol()).unwrap().body.into_body();
    let down = if elliptic {
        Vec3::new(-0.25, -0.1, -1.0)
    } else {
        Vec3::new(0.0, 0.0, -1.0)
    };
    let by = geom_core::test_support::rigid(&Affine3::translation(down), tol());
    finished("rod", topo::transform_rigid(&rod, &by).unwrap(), tol())
}

type RDims = ((f64, f64), (f64, f64), (f64, f64));

fn r_cutter(dims: RDims, rot: Option<(Vec3<f64>, f64)>) -> AtRestBody<f64> {
    let b = finished("cutter", brick::<f64>(dims.0, dims.1, dims.2, tol()), tol());
    match rot {
        None => b,
        Some((axis, by)) => {
            let m = Affine3::rotation_about_axis(Point3::origin(), axis, by);
            let m = geom_core::test_support::rigid(&m, tol());
            finished("cutter", topo::transform_rigid(&b, &m).unwrap(), tol())
        }
    }
}

fn r_child_planes() {
    let turn =
        Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.7), Vec3::new(1.0, 2.0, 3.0), 0.7);
    let az0 = (-0.1_f64 / 0.3).acos();
    let phi = (-0.5_f64).atan2(0.2);
    let wide: RDims = ((-2.0, 2.0), (-2.0, 2.0), (-0.4, 0.4));
    let half: RDims = ((-0.1, 2.0), (-2.0, 2.0), (-0.4, 0.4));
    let y = Vec3::new(0.0, 1.0, 0.0);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let cutters: [(&str, RDims, Option<(Vec3<f64>, f64)>); 7] = [
        ("square", wide, None),
        ("tilt", wide, Some((y, 0.35))),
        ("par", half, None),
        ("par_e", half, Some((z, phi))),
        ("tiltpar", half, Some((y, 0.35))),
        ("near1e-6", half, Some((y, 1e-6))),
        ("near1e-9", half, Some((y, 1e-9))),
    ];
    for elliptic in [false, true] {
        for (ai, az) in [0.0, 1e-6, 1.0, az0].into_iter().enumerate() {
            for (name, dims, rot) in cutters {
                for turned in [false, true] {
                    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let (rod, cut) = (r_rod(elliptic, az), r_cutter(dims, rot));
                        if turned {
                            let t = geom_core::test_support::rigid(&turn, tol());
                            (
                                finished("rod", topo::transform_rigid(&rod, &t).unwrap(), tol()),
                                finished("cut", topo::transform_rigid(&cut, &t).unwrap(), tol()),
                            )
                        } else {
                            (rod, cut)
                        }
                    }));
                    let Ok((rod, cut)) = made else {
                        println!("R12113|e{elliptic} az{ai} {name} t{turned} build|PANIC");
                        continue;
                    };
                    for op in ["i_rc", "i_cr", "s_cr", "u_rc"] {
                        let sig = r_catch(|| {
                            let r = match op {
                                "i_rc" => topo::intersect(&rod, &cut, tol()),
                                "i_cr" => topo::intersect(&cut, &rod, tol()),
                                "s_cr" => topo::subtract(&cut, &rod, tol()),
                                _ => topo::union(&rod, &cut, tol()),
                            };
                            match r_op(op, r) {
                                Ok(b) => r_body_sig(&b),
                                Err(e) => e,
                            }
                        });
                        println!("R12113|e{elliptic} az{ai} {name} t{turned} {op}|{sig}");
                    }
                }
            }
        }
    }
}

fn r_child_tilts() {
    let band = geom_core::Band::linear(tol()).unwrap();
    println!(
        "R12113|__band|zero {:e} escalate {:e}",
        band.zero(),
        band.escalate()
    );
    let eps = tol().eps();
    let turn =
        Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.7), Vec3::new(1.0, 2.0, 3.0), 0.7);
    let phi = (-0.5_f64).atan2(0.2);
    let half: RDims = ((-0.1, 2.0), (-2.0, 2.0), (-0.4, 0.4));
    let y = Vec3::new(0.0, 1.0, 0.0);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let d = Vec3::new(0.5, 0.2, 0.0);
    for elliptic in [false, true] {
        for mult in [
            0.0, 0.125, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 16.0, 32.0, 64.0, 256.0,
        ] {
            for sgn in [1.0, -1.0] {
                if mult == 0.0 && sgn < 0.0 {
                    continue;
                }
                let t = sgn * mult * eps;
                for turned in [false, true] {
                    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let rod = r_rod(elliptic, 1.0);
                        let mut cut = r_cutter(half, elliptic.then_some((z, phi)));
                        if mult != 0.0 {
                            let about = if elliptic { d } else { y };
                            let m = Affine3::rotation_about_axis(Point3::origin(), about, t);
                            let m = geom_core::test_support::rigid(&m, tol());
                            cut = finished("cut", topo::transform_rigid(&cut, &m).unwrap(), tol());
                        }
                        if turned {
                            let t = geom_core::test_support::rigid(&turn, tol());
                            (
                                finished("rod", topo::transform_rigid(&rod, &t).unwrap(), tol()),
                                finished("cut", topo::transform_rigid(&cut, &t).unwrap(), tol()),
                            )
                        } else {
                            (rod, cut)
                        }
                    }));
                    let Ok((rod, cut)) = made else {
                        println!(
                            "R12113|e{elliptic} t {mult}eps s{sgn} turned{turned} build|PANIC"
                        );
                        continue;
                    };
                    for op in ["i_rc", "u_cr"] {
                        let sig = r_catch(|| {
                            let r = if op == "i_rc" {
                                topo::intersect(&rod, &cut, tol())
                            } else {
                                topo::union(&cut, &rod, tol())
                            };
                            match r {
                                Ok(r) => match r.body() {
                                    Some(b) => r_body_sig(&b.body.clone()),
                                    None => "EMPTY".to_string(),
                                },
                                Err(e) => format!(
                                    "ERR {}",
                                    format!("{e:?}").chars().take(600).collect::<String>()
                                ),
                            }
                        });
                        println!("R12113|e{elliptic} t {mult}eps s{sgn} turned{turned} {op}|{sig}");
                    }
                }
            }
        }
    }
}

fn r_child_rows() {
    let rows: [(&str, fn()); 2] = [
        (
            "crossing",
            two_bosses_crossing_from_a_common_vertex_are_not_embedded as fn(),
        ),
        (
            "wherever",
            bosses_tangent_at_a_vertex_build_wherever_their_rims_start as fn(),
        ),
    ];
    for (name, f) in rows {
        let sig = r_catch(|| {
            f();
            "PASS".to_string()
        });
        println!("R12113|row {name}|{sig}");
    }
}

#[test]
fn r12113_child() {
    let Ok(scen) = std::env::var("R12113_SCEN") else {
        return;
    };
    let mask: u8 = std::env::var("R12113_MASK").unwrap().parse().unwrap();
    geom_brep::REVIEW_12113_MUTANT.store(mask, core::sync::atomic::Ordering::Relaxed);
    println!("R12113|__eps|{:e}", tol().eps());
    match scen.as_str() {
        "bosses" => r_child_bosses(),
        "planes" => r_child_planes(),
        "tilts" => r_child_tilts(),
        _ => r_child_rows(),
    }
    println!("R12113|__done|done");
}

fn r_drive(scen: &str, runs: &[(&str, u8)]) {
    use std::collections::BTreeMap;
    let exe = std::env::current_exe().unwrap();
    let outs: Vec<(Vec<(String, String)>, String)> = std::thread::scope(|s| {
        let handles: Vec<_> = runs
            .iter()
            .map(|&(eps, mask)| {
                let exe = &exe;
                s.spawn(move || {
                    let mut c = std::process::Command::new(exe);
                    c.args([
                        "two_curved_rims_tangent_at_a_vertex_alone::r12113_child",
                        "--exact",
                        "--nocapture",
                        "--test-threads=1",
                    ])
                    .env("R12113_SCEN", scen)
                    .env("R12113_MASK", mask.to_string());
                    if eps == "default" {
                        c.env_remove("CAD_TOLERANCE_EPS");
                    } else {
                        c.env("CAD_TOLERANCE_EPS", eps);
                    }
                    let out = c.output().unwrap();
                    let text = String::from_utf8_lossy(&out.stdout).into_owned();
                    let lines: Vec<(String, String)> = text
                        .lines()
                        .filter_map(|l| {
                            let at = l.find("R12113|")?;
                            let mut parts = l[at..].splitn(3, '|');
                            let _ = parts.next()?;
                            Some((parts.next()?.to_string(), parts.next()?.to_string()))
                        })
                        .collect();
                    let err = String::from_utf8_lossy(&out.stderr);
                    let tail: String = err.lines().rev().take(6).collect::<Vec<_>>().join(" // ");
                    (
                        lines,
                        format!("status {:?} stderr tail: {tail}", out.status),
                    )
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (k, &(eps, mask)) in runs.iter().enumerate() {
        let (lines, status) = &outs[k];
        let done = lines.iter().any(|(key, _)| key == "__done");
        println!(
            "RUN {scen} eps {eps} mask {mask}: {} lines, done {done}",
            lines.len()
        );
        if !done {
            println!("  {status}");
        }
        if mask == 0 {
            for (key, sig) in lines {
                println!("FULL {scen} eps {eps} | {key} | {sig}");
            }
        } else if let Some(base) = runs.iter().position(|&(e, m)| e == eps && m == 0) {
            let base: BTreeMap<&String, &String> =
                outs[base].0.iter().map(|(a, b)| (a, b)).collect();
            let mut same = 0;
            for (key, sig) in lines {
                match base.get(key) {
                    Some(b) if *b == sig => same += 1,
                    b => println!(
                        "DIFF {scen} eps {eps} mask {mask} | {key} | head: {} | mask: {sig}",
                        b.map_or("(none)", |s| s.as_str())
                    ),
                }
            }
            println!(
                "SAME {scen} eps {eps} mask {mask}: {same} of {}",
                lines.len()
            );
        }
    }
    panic!("R12113 report printed for {scen}");
}

const R_EPS: [&str; 4] = ["default", "1e-6", "1e-9", "1.37e-12"];

#[test]
fn r12113_drive_bosses() {
    let runs: Vec<(&str, u8)> = R_EPS
        .into_iter()
        .flat_map(|e| [0, 7, 4, 2].map(|m| (e, m)))
        .collect();
    r_drive("bosses", &runs);
}

#[test]
fn r12113_drive_planes() {
    let mut runs: Vec<(&str, u8)> = R_EPS
        .into_iter()
        .flat_map(|e| [0, 7].map(|m| (e, m)))
        .collect();
    runs.push(("default", 1));
    r_drive("planes", &runs);
}

fn r_run_rows(filters: &[&str], kmask: u8, limit_s: u64) -> String {
    let exe = std::env::current_exe().unwrap();
    let path = std::env::temp_dir().join(format!("r12113_rows_{}_{kmask}.txt", std::process::id()));
    let file = std::fs::File::create(&path).unwrap();
    let mut c = std::process::Command::new(exe);
    c.args(filters)
        .args(["--skip", "r12113_", "--test-threads", "3"])
        .env("R12113_KMASK", kmask.to_string())
        .stdout(std::process::Stdio::from(file))
        .stderr(std::process::Stdio::null());
    let mut child = c.spawn().unwrap();
    let start = std::time::Instant::now();
    let finished = loop {
        if child.try_wait().unwrap().is_some() {
            break true;
        }
        if start.elapsed().as_secs() > limit_s {
            let _ = child.kill();
            let _ = child.wait();
            break false;
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    };
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut ok = 0;
    let mut failed = Vec::new();
    for l in text.lines() {
        if let Some(rest) = l.strip_prefix("test ") {
            if rest.ends_with("... ok") {
                ok += 1;
            } else if rest.ends_with("... FAILED") {
                failed.push(rest.trim_end_matches(" ... FAILED").to_string());
            }
        }
    }
    format!(
        "kmask {kmask}: finished {finished} in {} s, ok {ok}, failed {}: {failed:?}",
        start.elapsed().as_secs(),
        failed.len()
    )
}

fn r_drive_existing(filters: &[&str]) {
    let out: Vec<String> = std::thread::scope(|s| {
        let handles: Vec<_> = [0_u8, 8, 1, 2, 4]
            .into_iter()
            .map(|m| s.spawn(move || r_run_rows(filters, m, 1500)))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    panic!("R12113 existing rows\n{}", out.join("\n"));
}

#[test]
fn r12113_drive_existing() {
    r_drive_existing(&[
        "two_curved_rims_tangent_at_a_vertex_alone::",
        "section_end_poses::",
        "a_plane_along_an_elliptic_cut::",
        "an_arc_extrudes_along_any_lean::",
        "section_ellipse_seam_poses::",
        "a_keel_ring_in_an_elliptic_section::",
        "band_apart_partners_on_a_steep_ellipse::",
    ]);
}

#[test]
fn r12113_drive_tilts() {
    let mut runs: Vec<(&str, u8)> = ["default", "1e-6", "1.37e-12"]
        .into_iter()
        .flat_map(|e| [0, 7].map(|m| (e, m)))
        .collect();
    runs.push(("default", 1));
    r_drive("tilts", &runs);
}
