//! **A part at rest on another is quiet wherever their rims share an arc or
//! cross**: the at-rest check records the seat, and says nothing of the walls
//! that come to the seat's plane from either side. The same parts a little
//! into each other, or with a wall beside a riser, are never quiet.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::band_closed_mixed_chain_names::rounded;
use crate::corpus;
use std::collections::BTreeSet;

use crate::fixture::{self, ang, in_world, insert, len, len2, scl};

use editor_core::{
    Bodies, BodyRead, EntityKind, Evaluation, Formula, LoopEntry, LoopProgram, Node, Operand,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, RoleSeg,
    names::{EntityKey, Entry},
    rotate_then_translate,
    test_support::shift,
};
use geom_core::{RigidMotion, Tol};
use topo::Relation;

/// One loop of an outline: corners, each with the bulge of the side that
/// leaves it, or a whole circle about a centre.
#[derive(Clone, Copy)]
enum Loop {
    Sides(&'static [(f64, f64, f64)]),
    Circle((f64, f64), f64),
    /// A circle in two halves, the first from this angle.
    Halves((f64, f64), f64, f64),
    /// A plate over `x` from the first to the second, three deep, each corner
    /// rounded by a quarter.
    Rounded(f64, f64),
}
use Loop::{Circle, Halves, Rounded, Sides};

fn program(loops: &[Loop]) -> ProfileProgram<Formula> {
    let of = |l: &Loop| match *l {
        Circle((x, y), r) => LoopProgram::Circle {
            centre: len2([x, y]).into(),
            radius: len(r),
        },
        Halves((x, y), r, from) => LoopProgram::CircleSplit {
            centre: len2([x, y]).into(),
            radius: len(r),
            n: 2,
            phase: ang(from),
        },
        Rounded(from, to) => rounded(from, 0.0, to - from, 3.0, 0.25),
        Sides(corners) => {
            let ends = corners.iter().skip(1).map(|&(x, y, _)| Some((x, y)));
            let legs = corners.iter().zip(ends.chain([None]));
            let start = ProgramStep::Start(len2([corners[0].0, corners[0].1]).into());
            let legs = legs.map(|(&(.., bulge), to)| {
                let to = to.map_or(ProgramTarget::Start, |(x, y)| {
                    ProgramTarget::Point(len2([x, y]).into())
                });
                if bulge == 0.0 {
                    ProgramStep::LineTo(to)
                } else {
                    let b = scl(bulge);
                    ProgramStep::ArcTo(ProgramArcData::Bulge { target: to, b })
                }
            });
            LoopProgram::Chain(core::iter::once(start).chain(legs).collect())
        }
    };
    ProfileProgram {
        loops: loops.iter().map(of).map(LoopEntry::Drawn).collect(),
        ids: Vec::new(),
        on: None,
    }
}

/// A part drawn flat, and how far its corner at `(4, 3)` is rounded.
#[derive(Clone, Copy)]
struct Part<'a>(&'a [Loop], f64);

fn plate(doc: ProfileDoc, Part(loops, round): Part, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(program(loops)));
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    );
    if round == 0.0 {
        return (doc, body);
    }
    let corner = RoleSeg::LateralEdge(fixture::vpiece(&doc, body, 0, 2));
    let corner = fixture::ename(body, corner);
    let round = Node::fillet(Operand::output(body, 0), len(round), vec![corner]);
    insert(doc, round)
}

/// A skew turn of the world, or none.
fn world(turned: bool) -> RigidMotion<f64> {
    if !turned {
        return RigidMotion::identity();
    }
    rotate_then_translate([0.6, -0.3, 0.7], 0.8, [0.1, 0.2, 0.3], fixture::band())
        .expect("an axis with a direction")
}

/// What the check makes of `doc`: the relation of each contact that it
/// records, and its findings.
fn read(doc: &ProfileDoc) -> (Vec<Relation>, Vec<String>) {
    let run = corpus::eval::<f64>(doc);
    assert_eq!(corpus::failures(&run), Vec::<String>::new());
    let findings = fixture::at_rest(doc, &run).unwrap_or_else(|e| panic!("{e}"));
    let product = editor_core::product_recorded(doc, &run, Tol::witness()).expect("it gathers");
    let rows = product.coincidences.iter().map(|r| r.row.relation);
    (
        rows.collect(),
        findings.iter().map(ToString::to_string).collect(),
    )
}

/// `under`, one high from the origin, and `over`, a half high with its foot
/// at `at`, in the world or turned with it.
fn stood(under: Part, over: Part, at: [f64; 3], turned: bool) -> (Vec<Relation>, Vec<String>) {
    let doc = ProfileDoc::empty_derived("parts-whose-rims-meet", Tol::witness());
    let (doc, a) = plate(doc, under, 1.0);
    let (doc, b) = plate(doc, over, 0.5);
    let (doc, _) = in_world(doc, a, &world(turned));
    let (doc, _) = in_world(
        doc,
        b,
        &world(turned).compose(shift(at)).expect("two motions"),
    );
    read(&doc)
}

/// The seat alone faces the other way, and nothing is found.
fn is_quiet(what: &str, (rows, findings): &(Vec<Relation>, Vec<String>)) {
    assert_eq!(*findings, Vec::<String>::new(), "{what}");
    let seats = rows
        .iter()
        .filter(|&&r| r == Relation::SameOpposite)
        .count();
    assert_eq!(seats, 1, "{what}: {rows:?}");
}

/// A depth past the band, and small beside any part.
fn hair() -> f64 {
    30.0 * Tol::witness().eps()
}

const SQUARE: Loop = Sides(&[
    (0.0, 0.0, 0.0),
    (4.0, 0.0, 0.0),
    (4.0, 3.0, 0.0),
    (0.0, 3.0, 0.0),
]);
const IN_THE_CORNER: Loop = Sides(&[
    (2.0, 1.0, 0.0),
    (4.0, 1.0, 0.0),
    (4.0, 3.0, 0.0),
    (2.0, 3.0, 0.0),
]);
const OVER_THE_HOLE: Loop = Sides(&[
    (2.0, 1.2, 0.0),
    (3.5, 1.2, 0.0),
    (3.5, 2.2, 0.0),
    (2.0, 2.2, 0.0),
]);

/// **Two parts whose rims share an arc or cross rest quietly, and the same
/// two a hair into each other are an overlap.** Every wall that comes to the
/// seat's plane from below meets one that comes to it from above, at a corner,
/// along an arc or where two rims cross.
///
/// *Breaks if* the census no longer reads the seat's plane between two walls:
/// each scene is loud. The pairs a hair into each other are held by the faces
/// of the seat, which overlap then, and not by that reading.
#[test]
fn parts_whose_rims_share_an_arc_or_cross_rest_quietly() {
    let square = Part(&[SQUARE], 0.0);
    let scenes = [
        (
            "two plates alike",
            Part(&[SQUARE], 0.25),
            Part(&[SQUARE], 0.25),
        ),
        (
            "a rounded plate on a square one",
            square,
            Part(&[SQUARE], 0.25),
        ),
        (
            "a corner rounded less",
            Part(&[SQUARE], 0.25),
            Part(&[SQUARE], 0.15),
        ),
        (
            "a block in the rounded corner",
            Part(&[SQUARE], 0.25),
            Part(&[IN_THE_CORNER], 0.0),
        ),
        (
            "a block partly over a hole",
            Part(&[SQUARE, Circle((2.0, 1.5), 0.5)], 0.0),
            Part(&[OVER_THE_HOLE], 0.0),
        ),
        (
            "a post half over the edge",
            square,
            Part(&[Circle((4.0, 1.5), 0.5)], 0.0),
        ),
        (
            "a disc on a disc, their rims crossing",
            Part(&[Circle((0.0, 0.0), 1.0)], 0.0),
            Part(&[Circle((0.6, 0.0), 1.0)], 0.0),
        ),
        (
            "a disc on a disc alike",
            Part(&[Circle((0.0, 0.0), 1.0)], 0.0),
            Part(&[Circle((0.0, 0.0), 1.0)], 0.0),
        ),
    ];
    for (what, under, over) in scenes {
        for turned in [false, true] {
            let what = format!("{what}, turned {turned}");
            is_quiet(&what, &stood(under, over, [0.0, 0.0, 1.0], turned));
            let (rows, findings) = stood(under, over, [0.0, 0.0, 1.0 - hair()], turned);
            assert!(rows.is_empty(), "{what}, a hair in: {rows:?}");
            assert!(
                matches!(&findings[..], [one] if one.contains("overlap")),
                "{what}, a hair in: {findings:?}"
            );
        }
    }
}

/// The scene of the table above where a rim crosses an edge away from every
/// corner, in the fast set.
#[test]
fn a_post_half_over_an_edge_rests_quietly() {
    let post = Part(&[Circle((4.0, 1.5), 0.5)], 0.0);
    let read = stood(Part(&[SQUARE], 0.0), post, [0.0, 0.0, 1.0], false);
    is_quiet("a post half over the edge", &read);
}

/// **A wall that goes past the seat's plane is never quiet**: a post that
/// stands on a step's tread beside its riser, tangent to it, a hair into it
/// and well into it. Clear of the riser it rests quietly.
///
/// *Breaks if* a post clear of the riser is undecided. The touches are found by
/// the post's edges against the riser, whatever is read of the two walls: the
/// row that holds that reading is
/// [`a_round_beside_the_seat_that_touches_away_from_it_is_said`].
#[test]
fn a_post_beside_a_riser_is_quiet_only_clear_of_it() {
    const STEP: Loop = Sides(&[
        (-3.0, -1.0, 0.0),
        (1.0, -1.0, 0.0),
        (1.0, 1.0, 0.0),
        (0.0, 1.0, 0.0),
        (0.0, 0.0, 0.0),
        (-3.0, 0.0, 0.0),
    ]);
    // The step's outline stands up: its own `y` is the world's `z`.
    let upright = fixture::axes_at([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    for (into, quiet) in [(-0.01, true), (0.0, false), (hair(), false), (0.01, false)] {
        for turned in [false, true] {
            let doc = ProfileDoc::empty_derived("a-post-by-a-riser", Tol::witness());
            let (doc, step) = plate(doc, Part(&[STEP], 0.0), 3.0);
            let (doc, post) = plate(doc, Part(&[Circle((-0.5, -1.5), 0.5)], 0.0), 0.5);
            let (doc, _) = in_world(
                doc,
                step,
                &world(turned).compose(upright).expect("two motions"),
            );
            let at = shift([into, 0.0, 0.0]);
            let (doc, _) = in_world(doc, post, &world(turned).compose(at).expect("two motions"));
            let read = read(&doc);
            let what = format!("{into} into the riser, turned {turned}");
            if quiet {
                is_quiet(&what, &read);
            } else {
                assert_ne!(read.1, Vec::<String>::new(), "{what}");
            }
        }
    }
}

/// **A touch of the two rims beside the seat is said, never dropped**, one row
/// for each way that two rims touch and the sweep that asks for it: a round
/// rim from outside a straight edge (two edges), a corner against a round rim
/// (a vertex on an edge), and a corner against a corner (two vertices). Each
/// part comes back to the other away from where it rests. The two corners are
/// read as a touch, so that one is on record beside the seat; the other two
/// are findings.
///
/// *Breaks if* a seat between two walls answers for a touch that is not in the
/// closure of what its two faces share.
#[test]
fn a_touch_beside_the_seat_is_said() {
    let square = Part(&[SQUARE], 0.0);
    // A foot on the plate's far corner, and an arm that comes back to the
    // plate's side at `(4, 1)`.
    const BUMP: Loop = Sides(&[
        (4.5, 0.2, 0.0),
        (6.0, 0.2, 0.0),
        (6.0, 2.8, 0.0),
        (3.5, 2.8, 0.0),
        (3.5, 2.0, 0.0),
        (4.5, 2.0, 0.0),
        (4.5, 1.5, 1.0),
        (4.5, 0.5, 0.0),
    ]);
    // The same arm, its tip a corner at `(5, 0)` on the disc's rim, whose
    // foot stands on the disc about `(4, 1)`.
    const TIP: Loop = Sides(&[
        (5.0, 0.0, 0.0),
        (6.0, -0.5, 0.0),
        (6.0, 1.5, 0.0),
        (3.5, 1.5, 0.0),
        (3.5, 0.5, 0.0),
        (4.2, 0.5, 0.0),
        (4.2, 1.0, 0.0),
        (5.5, 1.0, 0.0),
    ]);
    // Its tip a corner at the plate's corner `(4, 0)`, a round side beyond it.
    const CORNER: Loop = Sides(&[
        (4.0, 0.0, 0.0),
        (4.5, -0.5, 0.3),
        (6.0, 0.0, 0.0),
        (6.0, 2.8, 0.0),
        (3.5, 2.8, 0.0),
        (3.5, 2.0, 0.0),
        (4.5, 2.0, 0.0),
        (4.5, 0.4, 0.0),
    ]);
    // Its rim's own two vertices away from the tip.
    let disc = Part(&[Halves((4.0, 0.0), 1.0, 0.5)], 0.0);
    let scenes = [
        (square, Part(&[BUMP], 0.0), Some("two edges crossing at")),
        (
            disc,
            Part(&[TIP], 0.0),
            Some("a vertex lying on an edge at"),
        ),
        (square, Part(&[CORNER], 0.0), None),
    ];
    for (under, over, touch) in scenes {
        for turned in [false, true] {
            let (rows, findings) = stood(under, over, [0.0, 0.0, 1.0], turned);
            let said = match touch {
                Some(touch) => findings.iter().any(|f| f.contains(touch)),
                None => rows.contains(&Relation::OnCarrier) && findings.is_empty(),
            };
            assert!(said, "{touch:?}, turned {turned}: {rows:?} {findings:?}");
        }
    }
}

/// **A corner on a round rim, and two rims on one circle over part of it, in
/// the closure of the seat, are the seat's.**
///
/// *Breaks if* either is asked for beside the seat that holds it.
#[test]
fn touches_that_the_seat_holds_are_quiet() {
    const WEDGE: Loop = Sides(&[(1.0, 0.0, 0.0), (-0.2, 0.4, 0.0), (-0.2, -0.4, 0.0)]);
    const HALF: Loop = Sides(&[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)]);
    let disc = Part(&[Circle((0.0, 0.0), 1.0)], 0.0);
    let scenes = [
        ("a wedge", Part(&[WEDGE], 0.0)),
        ("a half disc", Part(&[HALF], 0.0)),
    ];
    for (what, over) in scenes {
        is_quiet(what, &stood(disc, over, [0.0, 0.0, 1.0], false));
    }
}

/// **A seat is read within the band and no farther**: a post half over the
/// plate's edge stood off its seat by half the tolerance either way rests
/// quietly, one in the band's gap is loud either way, and one past it is an
/// overlap below and clear above.
#[test]
fn a_seat_off_by_the_band_is_quiet_within_it_alone() {
    let eps = Tol::witness().eps();
    let post = Part(&[Circle((4.0, 1.5), 0.5)], 0.0);
    for off in [-30.0, -5.0, -0.5, 0.5, 5.0, 30.0] {
        let at = [0.0, 0.0, 1.0 + off * eps];
        let read = stood(Part(&[SQUARE], 0.0), post, at, false);
        let what = format!("off by {off}");
        match off.abs() {
            0.5 => is_quiet(&what, &read),
            30.0 if off > 0.0 => assert_eq!(read, (vec![], vec![]), "{what}"),
            _ => assert!(!read.1.is_empty(), "{what}: {read:?}"),
        }
    }
}

/// **A post that leans on its seat is quiet within the band alone**, tilted
/// about the plate's edge, so that half of its foot sinks in and half rises.
/// The band is read over the whole of the two faces, so the lean counts by how
/// far the plate's far corner is off the foot's plane.
#[test]
fn a_tilted_seat_is_quiet_within_the_band_alone() {
    let eps = Tol::witness().eps();
    for (lean, quiet) in [(0.05, true), (0.5, false), (100.0, false)] {
        let doc = ProfileDoc::empty_derived("a-leaning-post", Tol::witness());
        let (doc, a) = plate(doc, Part(&[SQUARE], 0.0), 1.0);
        let (doc, b) = plate(doc, Part(&[Circle((0.0, 0.0), 0.5)], 0.0), 0.5);
        // The foot's rim is off the plate's top by `lean` at the most.
        let angle = lean * eps / 0.5;
        let at = [4.0, 1.5, 1.0];
        let at = rotate_then_translate([1.0, 1.0, 0.0], angle, at, fixture::band())
            .expect("an axis with a direction");
        let (doc, _) = in_world(doc, a, &RigidMotion::identity());
        let (doc, _) = in_world(doc, b, &at);
        let read = read(&doc);
        if quiet {
            is_quiet("within the band", &read);
        } else {
            assert_ne!(read.1, Vec::<String>::new(), "past it: {read:?}");
        }
    }
}

/// **A part inside another's material is an overlap though their faces lie on
/// one plane**: a post let into a plate from its top, the two tops flush, and
/// half of it past the plate's side.
#[test]
fn a_post_let_in_flush_is_an_overlap() {
    for x in [2.0, 4.0] {
        let doc = ProfileDoc::empty_derived("a-post-let-in", Tol::witness());
        let (doc, a) = plate(doc, Part(&[SQUARE], 0.0), 1.0);
        let (doc, b) = plate(doc, Part(&[Circle((0.0, 0.0), 0.5)], 0.0), 0.5);
        let (doc, _) = in_world(doc, a, &RigidMotion::identity());
        let (doc, _) = in_world(doc, b, &shift([x, 1.5, 0.5]));
        let (_, findings) = read(&doc);
        assert!(
            findings.iter().any(|f| f.contains("overlap")),
            "{findings:?}"
        );
    }
}

/// **Two walls on one cylinder with the material on opposite sides are never
/// quiet**: a post of a hole's own radius that stands on the hole's rim, and
/// one let into the hole.
#[test]
fn a_post_of_a_holes_own_radius_is_loud() {
    let holed = Part(&[SQUARE, Circle((2.0, 1.5), 0.5)], 0.0);
    let post = Part(&[Circle((2.0, 1.5), 0.5)], 0.0);
    for z in [1.0, 0.7] {
        let (_, findings) = stood(holed, post, [0.0, 0.0, z], false);
        assert_ne!(findings, Vec::<String>::new(), "at {z}");
    }
}

/// **A touch of two rims away from the seat is found**, though the seat holds
/// the places where the same two rims cross: a leaning rod's foot is an
/// ellipse that crosses a hole's rim twice and touches it from inside at one
/// more point, all on one arc of each. The check cannot record that touch.
///
/// *Breaks if* a confirmed pair of faces answers for every meeting of two
/// edges by the first.
#[test]
fn a_touch_away_from_the_seat_is_found_beside_crossings_that_it_holds() {
    let turn = 0.75_f64.acos();
    let doc = ProfileDoc::empty_derived("a-leaning-rod", Tol::witness());
    let (doc, holed) = plate(doc, Part(&[SQUARE, Halves((2.0, 1.5), 1.0, 0.5)], 0.0), 1.0);
    let (doc, rod) = plate(doc, Part(&[Halves((0.0, 0.0), 0.9, 0.5)], 0.0), 4.0);
    let normal = [turn.sin(), 0.0, turn.cos()];
    let tool = fixture::plane_on_frame(&doc, rod, [0.0, 0.0, 1.5], normal);
    let target = Operand::output(rod, 0).into();
    let (doc, split) = insert(doc, Node::Split { target, tool });
    let rod = Operand::output(split, editor_core::SplitHalf::Above.port());
    // The cut level, the foot's centre `0.2` past the hole's: its far end is
    // `0.4` past the rim, and its near one on it.
    let level = fixture::axes_at(
        [2.2 + 1.5 * turn.sin(), 1.5, 1.0 - 1.5 * turn.cos()],
        [turn.cos(), 0.0, turn.sin()],
        [0.0, 1.0, 0.0],
    );
    let (doc, _) = in_world(doc, holed, &RigidMotion::identity());
    let (doc, _) = in_world(doc, rod, &level);
    let (_, findings) = read(&doc);
    let touch = findings.iter().any(|f| f.contains("two edges crossing"));
    assert!(touch, "{findings:?}");
}

/// How a side leaves the flat face that it is beside.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    /// By a quarter round of radius `0.5`, tangent to the flat.
    Round,
    /// At a corner: a puck's by a bevel at 45°, a plate's square.
    Sharp,
}

/// One outline as the steps say.
fn chain(steps: Vec<ProgramStep<Formula>>) -> ProfileProgram<Formula> {
    ProfileProgram {
        loops: vec![LoopEntry::Drawn(LoopProgram::Chain(steps))],
        ids: Vec::new(),
        on: None,
    }
}

fn point(x: f64, y: f64) -> ProgramTarget<Formula> {
    ProgramTarget::Point(len2([x, y]).into())
}

/// A quarter round to `(x, y)`, tangent to what comes before it and after.
fn round_to(x: f64, y: f64) -> [ProgramStep<Formula>; 3] {
    let arc = ProgramArcData::End {
        target: point(x, y),
    };
    [
        ProgramStep::Tangent,
        ProgramStep::ArcTo(arc),
        ProgramStep::Tangent,
    ]
}

/// A puck, its flat face of radius 1 at its own `x = 0` and its axis along
/// `x`.
fn puck(doc: ProfileDoc, side: Side) -> (ProfileDoc, RecipeNodeId) {
    let mut steps = vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::LineTo(point(0.0, 1.0)),
    ];
    match side {
        Side::Round => steps.extend(round_to(0.5, 1.5)),
        Side::Sharp => steps.push(ProgramStep::LineTo(point(0.5, 1.5))),
    }
    steps.extend([
        ProgramStep::LineTo(point(0.8, 1.5)),
        ProgramStep::LineTo(point(0.8, 0.0)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (doc, outline) = insert(doc, Node::Profile(chain(steps)));
    let turn = ang(core::f64::consts::TAU);
    insert(
        doc,
        fixture::revolve_about(outline, (0.0, 0.0), fixture::along_x(), turn),
    )
}

/// A plate one thick with a notch, its top at `z = 0`: an arm at `y < -0.8`,
/// which goes to `x = -2`, and past it only `x > 0`, with this side at the
/// notch.
fn notched(doc: ProfileDoc, side: Side) -> (ProfileDoc, RecipeNodeId) {
    const ARM: Loop = Sides(&[
        (-2.0, -1.0, 0.0),
        (3.0, -1.0, 0.0),
        (3.0, 0.0, 0.0),
        (-2.0, 0.0, 0.0),
    ]);
    // Drawn from the side, so its own `y` is the world's `z`, and its length
    // runs down the world's `y`.
    let mut steps = vec![
        ProgramStep::Start(len2([if side == Side::Round { -0.5 } else { 0.0 }, -1.0]).into()),
        ProgramStep::LineTo(point(3.0, -1.0)),
        ProgramStep::LineTo(point(3.0, 0.0)),
        ProgramStep::LineTo(point(0.0, 0.0)),
    ];
    if side == Side::Round {
        steps.extend(round_to(-0.5, -0.5));
    }
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    let drawn = |doc, outline, length| {
        let (doc, outline) = insert(doc, Node::Profile(outline));
        let extrude = Node::Extrude {
            profile: outline.into(),
            distance: len(length),
            slide: editor_core::straight(),
        };
        insert(doc, extrude)
    };
    let (doc, stem) = drawn(doc, chain(steps), 2.8);
    let (doc, arm) = drawn(doc, program(&[ARM]), 1.2);
    let (doc, arm) = fixture::against(doc, stem, arm, &shift([0.0, 0.0, 2.8]));
    let members = vec![stem.into(), Operand::output(arm, 0).into()];
    let members = editor_core::Bodies::spelled(members);
    insert(doc, Node::Union { members })
}

/// **A touch with the inside of a round is never quiet**: the round of a puck
/// is tangent to its flat face, so an edge of the plate that passes the flat's
/// rim at a small gap lies under the round, within `gap² / 2r` of it, and far
/// from where the puck rests. So does a second round, of the plate's; and the
/// rim of a puck with a bevel lies so over that round. No sweep asks an edge
/// against the inside of a face, or two insides, so a wall that leaves the
/// seat's plane so level is not read, and the pair of walls is said.
/// A bevel leaves it steeply: the same edge is well off it, and the puck rests
/// quietly there and with its rim across the edge.
///
/// *Breaks if* a wall is taken to be near the seat's plane at its rim alone,
/// without its slope there, or if either of the two walls is not read at all:
/// a touch is quiet.
#[test]
fn a_round_beside_the_seat_that_touches_away_from_it_is_said() {
    let eps = Tol::witness().eps();
    let stood = |side, under, gap: f64, sunk: f64, turned, puck_first| {
        let doc = ProfileDoc::empty_derived("a-puck-by-a-notch", Tol::witness());
        // Its axis up, turned about it by an angle of no account.
        let over = fixture::axes_at(
            [-1.0 - gap, 0.0, -sunk],
            [0.0, 0.0, 1.0],
            [0.6_f64.cos(), 0.6_f64.sin(), 0.0],
        );
        let below = fixture::axes_at([0.0, 2.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let [over, below] = [over, below].map(|at| world(turned).compose(at).expect("two motions"));
        let stand = |doc, first: bool| {
            let (doc, body) = if first {
                puck(doc, side)
            } else {
                notched(doc, under)
            };
            let body = Operand::output(body, 0);
            in_world(doc, body, if first { &over } else { &below }).0
        };
        read(&stand(stand(doc, puck_first), !puck_first))
    };
    let gap = 0.5 * eps.sqrt();
    for turned in [false, true] {
        for (over, under) in [
            (Side::Round, Side::Sharp),
            (Side::Round, Side::Round),
            (Side::Sharp, Side::Round),
        ] {
            for sunk in [0.0, 0.5 * eps] {
                let (_, findings) = stood(over, under, gap, sunk, turned, turned);
                let what = format!("{over:?} over {under:?}, sunk {sunk}, turned {turned}");
                assert_ne!(findings, Vec::<String>::new(), "{what}");
            }
        }
        for gap in [gap, 0.1, -0.3] {
            let what = format!("a bevel, {gap} off the edge, turned {turned}");
            let read = stood(Side::Sharp, Side::Sharp, gap, 0.0, turned, turned);
            is_quiet(&what, &read);
        }
    }
}

const BLOCK: Loop = Sides(&[
    (-3.0, -3.0, 0.0),
    (8.0, -3.0, 0.0),
    (8.0, 7.0, 0.0),
    (-3.0, 7.0, 0.0),
]);

/// A cell that a node names: its kind and its vertices in millionths.
type Cell = (&'static str, Vec<[i64; 3]>);

/// Each cell that `node` names, with the names of the parts' own cells that its
/// name cites: those that are no vertex, and the vertices.
fn cited(
    run: &Evaluation<f64>,
    node: RecipeNodeId,
    parts: &[RecipeNodeId],
) -> Vec<(Cell, [BTreeSet<String>; 2])> {
    let of_parts: Vec<(bool, String)> = parts
        .iter()
        .flat_map(|&part| fixture::table(run, part).iter())
        .map(|(name, _)| (name.kind == EntityKind::Vertex, format!("{name:?}")))
        .collect();
    let body = corpus::finished_of(run, node);
    let mut cells = Vec::new();
    for (name, held) in fixture::table(run, node).iter() {
        let Entry::Unique(held) = held else {
            panic!("{name:?} names one cell, not {held:?}");
        };
        let (kind, vertices) = match held.key {
            EntityKey::Body => ("body", Vec::new()),
            EntityKey::Face(f) => (
                "face",
                fixture::face_vertices(&body, f).into_iter().collect(),
            ),
            EntityKey::Edge(e) => ("edge", fixture::ends(&body, e).to_vec()),
            EntityKey::Vertex(v) => ("vertex", vec![v]),
        };
        let mut at: Vec<_> = vertices
            .into_iter()
            .map(|v| fixture::point(&body, v))
            .map(|p| [p.x, p.y, p.z].map(|x| (x * 1e6).round() as i64))
            .collect();
        at.sort_unstable();
        let said = format!("{name:?}");
        let cites = [false, true].map(|vertex| {
            let of_kind = of_parts.iter().filter(|(is, _)| *is == vertex);
            let cited = of_kind.filter(|(_, part)| said.contains(part.as_str()));
            cited.map(|(_, part)| part.clone()).collect()
        });
        cells.push(((kind, at), cites));
    }
    cells.sort();
    cells
}

/// **Three parts at rest on each other cut as one assembly as they do in
/// turn**: two rounded plates side by side on a square one, cut from a block
/// that holds the seat. The cut has the volume of the cut in turn, and each cell
/// of it cites the same faces and edges of the parts.
#[test]
fn three_parts_at_rest_cut_as_one_as_they_do_in_turn() {
    let doc = ProfileDoc::empty_derived("parts-whose-rims-meet", Tol::witness());
    let (mut doc, block) = plate(doc, Part(&[BLOCK], 0.0), 1.2);
    let mut parts = Vec::new();
    for (sides, height, foot) in [
        (SQUARE, 1.0, -0.5),
        (Rounded(0.0, 2.0), 0.5, 0.5),
        (Rounded(2.0, 4.0), 0.5, 0.5),
    ] {
        let part = plate(doc, Part(&[sides], 0.0), height);
        let placed = fixture::against(part.0, block, part.1, &shift([0.0, 0.0, foot]));
        doc = placed.0;
        parts.push(placed.1);
    }
    let read = |n: RecipeNodeId| BodyRead::plain(Operand::output(n, 0));
    let members = Bodies::spelled(parts.iter().map(|&n| read(n)).collect());
    let (doc, all) = insert(
        doc,
        Node::Assemble {
            members: members.clone(),
        },
    );
    let from = BodyRead::plain(Operand::output(block, 0));
    let (doc, at_once) = insert(
        doc,
        Node::Subtract {
            from: from.clone(),
            tool: all.into(),
        },
    );
    let (doc, in_turn) = insert(
        doc,
        Node::Subtract {
            from,
            tool: members,
        },
    );
    let run = corpus::eval::<f64>(&doc);
    assert_eq!(corpus::failures(&run), Vec::<String>::new());
    // The block, less what is in it: 0.5 of the square plate, 0.5 of the others.
    let corners = 8.0 * 0.25 * 0.25 * (1.0 - core::f64::consts::FRAC_PI_4);
    let want = 110.0 * 1.2 - 12.0 * 0.5 - (12.0 - corners) * 0.5;
    for node in [at_once, in_turn] {
        let body = corpus::finished_of(&run, node);
        let volume = topo::test_support::pinned_volume("the cut", &body, Tol::witness()).volume;
        assert!((volume - want).abs() < 1e-9 * want, "{volume} for {want}");
    }
    let [once, turn] = [at_once, in_turn].map(|node| cited(&run, node, &parts));
    assert_eq!(once.len(), turn.len());
    for ((cell, [once, once_vertices]), (like, [turn, turn_vertices])) in once.iter().zip(&turn) {
        assert_eq!(cell, like);
        assert_eq!(once, turn, "{cell:?}");
        // *Not yet*: a corner that two parts share is named for one of them where
        // the cut unites them itself
        // (`work/borders/a-corner-that-two-parts-of-a-cuts-tool-share-is-named-for-one-of-them.md`).
        if cell.0 == "vertex" {
            assert!(once_vertices.is_subset(turn_vertices), "{cell:?}");
            assert_eq!(
                once_vertices.is_empty(),
                turn_vertices.is_empty(),
                "{cell:?}"
            );
        }
    }
    let told = |kind| {
        once.iter()
            .any(|((k, _), [cites, _])| *k == kind && !cites.is_empty())
    };
    assert!(told("face") && told("edge"), "the names cite the parts");
}
