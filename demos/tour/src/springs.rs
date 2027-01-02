//! **Two square-wire springs**, of one wire, one coil and one climb, side
//! by side: the two ways that a section is carried
//! (`crates/sweep/README.md` `[sweep.frame]` and `[sweep.screw]`).
//!
//! - **Along a path** ([`on_a_path`]): a loft through copies of the wire
//!   that are set along a helix and turn about no tangent, as a bar does
//!   that is bent into a coil and not twisted. It follows the helix only at
//!   its copies. The kernel has no sweep along a free curve
//!   (`work/lathe/a-sweep-along-a-free-curve-has-no-certified-wall.md`),
//!   which would follow it between them too. Against the coil's axis it rolls by `2π·sin α` a turn, `α`
//!   the helix's angle. The sizes make that an eighth of a turn, so the
//!   wire lies flat, stands on its corner a turn up, lies flat again, and
//!   ends with the face that looked at the axis looking away from it.
//! - **Along a screw** ([`document`]): a sweep. The wire turns about the axis as it
//!   climbs, so the face that looks at the axis does so all the way up.
//!   That is an ordinary spring. Its ends are cut square to the axis, as
//!   a spring's are ground, so it stands on them.
//!
//! [`stop`] holds each to a volume that nothing of the body's is read
//! for, and reads the difference off the walls that were built: how far
//! each stands from the axis ([`reaches`]), and the roll of the first
//! wire's end ([`roll_at_the_top`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use pncad::authoring::{p2, polygon};
use pncad::document::{
    Coord, Dimension, Doc, Formula, LoopProgram, Node, Operand, Pose2Def, ProfileDoc,
    ProfileProgram, RecipeNodeId, Recording, ScrewExtent, ScrewStance, SketchAxis, SweepMotion,
    TargetAxis,
};
use pncad::geom::{NurbsCurve3, NurbsSurface, Surface};
use pncad::geom_core::{Point3, Tol, Vec3};
use pncad::prelude::{ConstructedLoop, circle_split};
use pncad::profile::SketchPlane;
use pncad::quantity::Length;
use pncad::sweep::{LoftError, LoftMatch, loft_body, sweep_places};
use pncad::topo::{Body, Settle, Stop, mass_properties};

use crate::scalar::frame_across;
use crate::world::{body_of, evaluated, in_world_by, set_product, slides, turn};
use crate::{SceneBody, TourStop, View};

/// The coil's mean radius (m).
const COIL_R: f64 = 0.05;
/// The wire's half-side (m): a square section.
pub const WIRE_H: f64 = 0.01;
/// The climb of a turn (m). The helix's angle has a sine of 0.126, so the
/// wire that follows it rolls 45.5° a turn.
const PITCH: f64 = 0.04;
/// The coils' turns.
const TURNS: u32 = 4;
/// How high the coils' middle climbs.
const HEIGHT: f64 = PITCH * TURNS as f64;

/// Where each spring's axis stands, `(x, y)`: beside each other across
/// the camera, the one that rolls on the left.
pub const PATH_AXIS: (f64, f64) = (0.0, -0.075);
const SCREW_AXIS: (f64, f64) = (0.0, 0.075);

/// The first spring's copies of its wire a turn, and its helix's exact
/// points a turn.
pub const PER_TURN: u32 = 32;

/// The sine and the cosine of the helix's angle.
fn climb_angle() -> (f64, f64) {
    let (rise, run) = (PITCH, TAU * COIL_R);
    let way = rise.hypot(run);
    (rise / way, run / way)
}

/// The path: a degree-3 interpolant through [`PER_TURN`] exact points a
/// turn of the helix about [`PATH_AXIS`], from angle 0 at height `z0`.
fn helix(z0: f64) -> NurbsCurve3<f64> {
    let n = TURNS * PER_TURN;
    let points: Vec<Point3<f64>> = (0..=n)
        .map(|k| {
            let s = f64::from(k) / f64::from(n);
            let a = TAU * f64::from(TURNS) * s;
            Point3::new(
                COIL_R.mul_add(a.cos(), PATH_AXIS.0),
                COIL_R.mul_add(a.sin(), PATH_AXIS.1),
                HEIGHT.mul_add(s, z0),
            )
        })
        .collect();
    NurbsCurve3::interpolate(&points, 3).expect("the helix interpolates")
}

/// The square wire, centred on the path.
pub fn square_wire(tol: Tol) -> ConstructedLoop<f64> {
    let h = WIRE_H;
    polygon(&[(-h, -h), (h, -h), (h, h), (-h, h)], tol).expect("the wire is a square")
}

/// A round wire as wide as the square one, centred on the path.
pub fn round_wire(tol: Tol) -> ConstructedLoop<f64> {
    circle_split(p2(0.0, 0.0), WIRE_H, 4, 0.0, tol)
        .expect("the wire is a circle")
        .into()
}

/// The frame that the wire starts in at height `z0`: the world's own,
/// turned onto the path's start tangent ([`frame_across`]). Its `x` stays
/// the world's, away from the axis, so two of the square's sides start
/// square to the way to the axis.
fn start(path: &NurbsCurve3<f64>, tol: Tol) -> pncad::geom_core::RigidMotion<f64> {
    let (p, d) = path.ders1(path.domain().0);
    frame_across(p, d, tol)
}

/// How far a wire of `corners` reaches below the middle of its start:
/// where the path starts for the spring to stand on `z = 0`.
///
/// A corner of the start cap is the spring's lowest point, because every
/// corner climbs along the coil. With `φ` the wire's roll from the Frenet
/// frame, whose binormal rises at `cos α`, a corner sits
/// `h·cos α·(±sin φ ± cos φ)` above the path, `h` the half-side. The roll
/// goes at `sin α·cos α / R` for each unit of arc, so that height changes
/// by at most `√2·h·cos² α·sin α / R` while the path climbs `sin α`, and
/// `√2·h / R` is 0.28. [`stands_on_the_ground`] reads the walls for it.
fn depth(tol: Tol) -> f64 {
    let at_zero = start(&helix(0.0), tol);
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .into_iter()
        .map(|(u, v)| {
            -at_zero
                .transform_point(Point3::new(u * WIRE_H, v * WIRE_H, 0.0))
                .z
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

/// **The spring along a path**: a loft through copies of `wire`, `per_turn`
/// a turn, set along the [`helix`] and turned about no tangent.
// GAP (work/pydoor/the-klein-loop-sweep-has-no-document-spelling.md): a
// document's path stays in one plane, so this spring is the kernel's own
// call and no document's.
pub fn on_a_path(
    wire: ConstructedLoop<f64>,
    per_turn: u32,
    tol: Tol,
) -> Result<Body<f64>, LoftError> {
    let path = helix(depth(tol));
    let copies = usize::try_from(TURNS * per_turn + 1).expect("a count of copies");
    let place = SketchPlane::from_frame(start(&path, tol));
    let places = sweep_places(place, &path, copies, tol).map_err(LoftError::Skin)?;
    let sections = vec![vec![wire]; copies];
    loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, 3, tol).map(|l| l.body.into_body())
}

fn zero(dimension: Dimension) -> Formula {
    Formula::zero(dimension)
}

/// **The spring along a screw**, as a document the viewer can open, and
/// the placement that is its product: the square drawn beside the
/// sketch's own `y`, which is the axis, and the coil stood up on the
/// world's `z`.
// GAP (work/pydoor/rust-document-authoring-has-no-profile-frame-or-insert-sugar.md):
// the profile, the axis and the motion are structs and variants written
// out, where Python has `Node.sweep(wire, SweepMotion.screw(...))`.
pub fn document(tol: Tol) -> (ProfileDoc, RecipeNodeId) {
    let blank = Doc::empty_derived("spring", tol);
    let mut doc = Recording::start(&blank, tol);
    let side = 2.0 * WIRE_H;
    let wire = LoopProgram::rectangle(COIL_R, 0.0, side, side).expect("a finite square");
    let wire = doc
        .insert(Node::Profile(ProfileProgram {
            loops: vec![wire.into()],
            ids: Vec::new(),
            on: None,
        }))
        .expect("the wire");
    let still = [zero(Dimension::Length), zero(Dimension::Length)];
    let axis = Pose2Def::moved(SketchAxis::Y, still, zero(Dimension::Angle));
    let climb = Formula::literal(PITCH, Dimension::Length).expect("a length");
    let turns = Formula::scalar(f64::from(TURNS)).expect("a number");
    let coil = doc
        .insert(Node::Sweep {
            section: wire.into(),
            motion: SweepMotion::Screw {
                stance: ScrewStance::Beside { axis: axis.into() },
                climb,
                extent: ScrewExtent::Turns(turns),
            },
        })
        .expect("the coil");
    let doc = doc.finish().expect("every edit applied").doc;
    let mut stood = slides([SCREW_AXIS.0, SCREW_AXIS.1, 0.0]);
    stood.push((Coord::spin(TargetAxis::X), turn(4, false)));
    let placed = in_world_by(&doc, Operand::output(coil, 0), stood, tol);
    let doc = set_product(&placed.doc, &[Operand::Node(placed.placement)], tol);
    (doc, placed.placement)
}

/// The volume of a wire of cross-section `area` carried square to the
/// helix: `area · L`, `L` the helix's length (Pappus–Guldin). The section's
/// centroid is on the path, so the path's curvature drops out, and a roll
/// about the tangent changes nothing.
pub fn along_the_helix(area: f64) -> f64 {
    area * f64::from(TURNS) * (TAU * COIL_R).hypot(PITCH)
}

/// The volume of a wire whose section by a plane through the axis is
/// `area`: that area times the way its centroid goes round (Pappus). The
/// climb slides each such section along itself and changes nothing. It is
/// [`along_the_helix`] times the cosine of the helix's angle, 0.8% less.
fn about_the_axis(area: f64) -> f64 {
    area * f64::from(TURNS) * TAU * COIL_R
}

/// How far the first spring falls short of [`along_the_helix`], relative:
/// it is a loft, and cuts the corner a little between its copies.
pub const COIL_GAP: f64 = 6e-6;

/// How far the first spring's roll may be from the helix's (rad). The path
/// is an interpolant, and its tangent at each end is about 1.3e-3 off the
/// helix's; carrying the frame from copy to copy adds 1e-7.
const ROLL_GAP: f64 = 1.5e-3;

/// The volume (m³) and the area (m²) of the round-wire spring's own walls,
/// by a quadrature that shares nothing with the kernel's
/// (`tests/springs.rs`,
/// `the_round_springs_own_quadrature_is_the_pinned_oracle`).
pub const ROUND_V: f64 = 3.979_696_836_411_393e-4;
pub const ROUND_A: f64 = 0.080_222_350_022_218_77;

/// A volume and an area as the kernel certifies them, each with its
/// half-width.
struct Measured {
    volume: f64,
    volume_pad: f64,
    area: f64,
    area_pad: f64,
}

/// `body` read to a mean displacement of a millionth of the wire's
/// half-side, or of ε where that is coarser: the volume then to about
/// `2e-6` of itself.
fn measured(what: &str, body: &Body<f64>, tol: Tol) -> Measured {
    let width = Length::from_meters((1e-6 * WIRE_H).max(tol.eps()));
    let body = crate::booleans::at_rest(body, tol);
    let read = mass_properties(&body, tol, Settle::Resolution(width).within(crate::BUDGET))
        .unwrap_or_else(|e| panic!("{what} does not measure: {e:?}"));
    assert_eq!(read.stop, Stop::Met, "{what} is not read to {width:?}");
    let m = read.enclosure;
    Measured {
        volume: m.volume,
        volume_pad: m.volume_pad,
        area: m.surface_area,
        area_pad: m.area_pad,
    }
}

/// The relative gap of a spring along the path to [`along_the_helix`] of
/// `area`, asserted a shortfall within [`COIL_GAP`].
fn falls_short(what: &str, m: &Measured, area: f64) -> f64 {
    let want = along_the_helix(area);
    let (gap, pad) = ((m.volume - want) / want, m.volume_pad / want);
    assert!(
        -COIL_GAP - pad < gap && gap < pad,
        "{what}: V = {} ± {:.1e} for A·L = {want}, a gap of {gap:.3e}",
        m.volume,
        m.volume_pad
    );
    gap
}

/// The net of each wall of `body`: every face that is no plane.
fn walls(body: &Body<f64>) -> Vec<&NurbsSurface<f64>> {
    body.described_surfaces()
        .filter_map(|(_, surface)| match surface {
            Surface::Nurbs(net) => Some(&**net),
            Surface::Approx(fitted) => Some(fitted.fit()),
            Surface::Plane { .. } => None,
            other => panic!("a spring has planes and splines, not {other:?}"),
        })
        .collect()
}

/// `net`'s point at `(s, t)` of its domain, each from 0 to 1.
fn at(net: &NurbsSurface<f64>, s: f64, t: f64) -> Point3<f64> {
    let place = |knots: &[f64], s: f64| {
        let (a, b) = (knots[0], knots[knots.len() - 1]);
        if s >= 1.0 { b } else { (b - a).mul_add(s, a) }
    };
    net.eval(
        place(net.knot_values_u().values(), s),
        place(net.knot_values_v().values(), t),
    )
}

fn from_the_axis(p: Point3<f64>, axis: (f64, f64)) -> f64 {
    (p.x - axis.0).hypot(p.y - axis.1)
}

/// **How near to `axis` and how far from it each wall comes**, over the
/// whole of it: nine places across, and sixteen for each turn along.
///
/// A wall that keeps a face to the axis has one distance and not two.
fn reaches(body: &Body<f64>, axis: (f64, f64)) -> Vec<(f64, f64)> {
    let along = 16 * TURNS;
    walls(body)
        .into_iter()
        .map(|net| {
            (0..=8)
                .flat_map(|i| (0..=along).map(move |j| (i, j)))
                .map(|(i, j)| {
                    let p = at(net, f64::from(i) / 8.0, f64::from(j) / f64::from(along));
                    from_the_axis(p, axis)
                })
                .fold((f64::INFINITY, 0.0), |(lo, hi), r| (r.min(lo), r.max(hi)))
        })
        .collect()
}

/// **The roll of the first spring's wire at its top**, from where it
/// started: the angle, in the plane square to the path, from the way to
/// the axis to the side that faced the axis at the bottom.
fn roll_at_the_top(body: &Body<f64>, tol: Tol) -> f64 {
    let faced = walls(body)
        .into_iter()
        .min_by(|a, b| {
            let near = |net| from_the_axis(at(net, 0.5, 0.0), PATH_AXIS);
            near(a).total_cmp(&near(b))
        })
        .expect("a spring has walls");
    // The coil makes whole turns, so it ends over its start.
    let top = Point3::new(PATH_AXIS.0 + COIL_R, PATH_AXIS.1, depth(tol) + HEIGHT);
    let (sin, cos) = climb_angle();
    let (inward, binormal) = (Vec3::new(-1.0, 0.0, 0.0), Vec3::new(0.0, -sin, cos));
    let side = at(faced, 0.5, 1.0) - top;
    side.dot(binormal).atan2(side.dot(inward))
}

/// `body`'s lowest point is a vertex on `z = 0`, and no wall dips below:
/// a wall lies in the hull of its control points, its weights positive.
fn stands_on_the_ground(what: &str, body: &Body<f64>, tol: Tol) {
    let low = body
        .vertex_points()
        .map(|(_, p)| p.z)
        .fold(f64::INFINITY, f64::min);
    assert!(low.abs() <= tol.eps(), "{what}'s lowest corner is at {low}");
    for net in walls(body) {
        let lowest = net
            .control()
            .iter()
            .map(|p| p.z)
            .fold(f64::INFINITY, f64::min);
        assert!(
            net.weights().iter().all(|&w| w > 0.0) && lowest >= -tol.eps(),
            "a wall of {what} may reach z = {lowest}"
        );
    }
}

/// **Wall 1, RETIRED and kept live**: a round wire along the same path,
/// whose volume the kernel once could not read to the tour's precision.
/// Its bracket holds the body's own [`ROUND_V`] and [`ROUND_A`].
fn round_wire_wall(tol: Tol) {
    let round = on_a_path(round_wire(tol), PER_TURN, tol).expect("the round-wire spring builds");
    let m = measured("the round-wire spring", &round, tol);
    assert!(
        (m.volume - ROUND_V).abs() <= m.volume_pad && (m.area - ROUND_A).abs() <= m.area_pad,
        "the round-wire spring's V = {} ± {:.1e} and A = {} ± {:.1e} against its own {ROUND_V} \
         and {ROUND_A}",
        m.volume,
        m.volume_pad,
        m.area,
        m.area_pad
    );
    let gap = falls_short("the round-wire spring", &m, PI * WIRE_H * WIRE_H);
    println!(
        "   wall 1 RETIRED — the round-wire spring's volume {:e} ± {:.1e} (gap to A·L {gap:.3e})",
        m.volume, m.volume_pad
    );
}

/// The springs' stop.
///
/// # Panics
///
/// Where either spring is not the one that its motion makes.
pub fn stop(tol: Tol) -> TourStop {
    round_wire_wall(tol);
    let area = 4.0 * WIRE_H * WIRE_H;
    let (near, far) = (COIL_R - WIRE_H, COIL_R + WIRE_H);

    let rolled = on_a_path(square_wire(tol), PER_TURN, tol).expect("the spring builds");
    let gap = falls_short(
        "the spring along the path",
        &measured("the spring along the path", &rolled, tol),
        area,
    );
    stands_on_the_ground("the spring along the path", &rolled, tol);
    // No wall keeps its distance: each comes round to stand on its corner.
    let strays = reaches(&rolled, PATH_AXIS);
    assert!(
        strays.len() == 4 && strays.iter().all(|(lo, hi)| hi - lo > WIRE_H),
        "every wall of the spring along the path rolls against the axis: {strays:?}"
    );
    // It rolls back against the climb, as a frame carried along a helix
    // without a turn about its tangent does.
    let want = -TAU * f64::from(TURNS) * climb_angle().0;
    let roll = roll_at_the_top(&rolled, tol);
    let off = (roll - want + PI).rem_euclid(TAU) - PI;
    assert!(
        off.abs() <= ROLL_GAP,
        "the wire's end stands rolled by {roll} rad, {off:.1e} from the {want} of a frame that \
         turns about no tangent"
    );

    let (doc, coil) = document(tol);
    let ev = evaluated(&doc, tol);
    let screwed = body_of(&ev, coil, tol);
    let m = measured("the spring along the screw", &screwed, tol);
    let held = about_the_axis(area);
    assert!(
        (m.volume - held).abs() <= m.volume_pad + tol.eps() * m.area,
        "the spring along the screw: V = {} ± {:.1e} for {held}",
        m.volume,
        m.volume_pad
    );
    // One wall is at one distance from the axis from end to end, the one
    // that faces it, and so is the one behind it. The other two run from
    // the one to the other.
    let mut kept = reaches(&screwed, SCREW_AXIS);
    kept.sort_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
    let apart = kept
        .iter()
        .zip([(near, near), (near, far), (near, far), (far, far)])
        .map(|(got, want)| (got.0 - want.0).abs().max((got.1 - want.1).abs()))
        .fold(0.0, f64::max);
    assert!(
        kept.len() == 4 && apart <= tol.eps() + 1e-12,
        "the wire of the spring along the screw keeps a face to the axis at {near} and one away \
         from it at {far}: its walls run {kept:?}"
    );
    stands_on_the_ground("the spring along the screw", &screwed, tol);
    let ends = [0.0, HEIGHT].map(|z| {
        let on = |p: Point3<f64>| (p.z - z).abs() <= tol.eps();
        screwed.vertex_points().filter(|(_, p)| on(*p)).count()
    });
    assert_eq!(ends, [4, 4], "it is cut square at each end");

    TourStop {
        name: "springs",
        caption: "one wire: along a helix, along a screw".to_string(),
        montage: true,
        story: "two springs of one square wire. The left one is a loft through 129 copies of the \
                wire, set along a helix and turned about no tangent, as a bar bent into a coil: \
                it follows the helix only at its copies, since the kernel has no sweep along a \
                free curve. Against the axis the wire rolls an \
                eighth of a turn each turn, flat, then on its corner, then flat, and ends with \
                its inner face outward. The right one is swept along a screw, and is an \
                ordinary spring: the wire keeps a face to the axis all the way up, and its ends \
                are square to the axis, so it stands on them",
        ops: "sweep::sweep_places(a 4-turn helix) -> sweep::loft_body(square, 129 times) -> the \
              left one; a document: \
              Node::Profile (square beside the sketch's y) -> Node::Sweep(SweepMotion::Screw, \
              ScrewStance::Beside) -> Node::place, stood on z -> the right one",
        delta: 1e-3,
        note: Some(format!(
            "coil radius {COIL_R}, wire {side}, climb {PITCH} a turn, {TURNS} turns. LEFT: V \
             within {gap:.2e} (relative) of A x L, the length of the helix (gap cap \
             {COIL_GAP:.0e}: it is a loft, on the helix only at its copies); no wall keeps its distance from the \
             axis; its wire ends rolled {deg:.1} deg, as 2 pi sin(alpha) a turn makes it. RIGHT: \
             V = {held:.6e} m^3, A x 2 pi R x turns, 0.8% less, since A is its section through \
             the axis; its inner wall stands {near:.2} from the axis from end to end and its \
             outer {far:.2}, to {apart:.0e}",
            side = 2.0 * WIRE_H,
            deg = want.abs().to_degrees(),
        )),
        view: View {
            elev: 14.0,
            azim: 0.0,
            up: 'z',
        },
        bodies: vec![
            SceneBody::plain("spring_on_a_path", [0.80, 0.55, 0.30], rolled),
            SceneBody::plain("spring_on_a_screw", [0.50, 0.62, 0.75], screwed)
                .named(&ev, coil)
                .of_node(&ev, coil, tol),
        ],
    }
}
