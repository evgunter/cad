//! **A part at rest on another is quiet wherever their rims share an arc or
//! cross**: the at-rest check records the seat, and says nothing of the walls
//! that come to the seat's plane from either side. The same parts a little
//! into each other, or with a wall beside a riser, are never quiet.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;
use crate::fixture::{self, ang, in_world, insert, len, len2, scl};

use editor_core::{
    Formula, Frame, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, ProgramArcData,
    ProgramStep, ProgramTarget, RecipeNodeId, RoleSeg,
};
use geom_core::Tol;
use topo::Relation;

/// The bulge of a quarter turn to the left.
const QUARTER: f64 = core::f64::consts::SQRT_2 - 1.0;

/// One loop of an outline: corners, each with the bulge of the side that
/// leaves it, or a whole circle about a centre.
#[derive(Clone, Copy)]
enum Loop {
    Sides(&'static [(f64, f64, f64)]),
    Circle((f64, f64), f64),
    /// A circle in two halves, the first from this angle.
    Halves((f64, f64), f64, f64),
}
use Loop::{Circle, Halves, Sides};

fn program(loops: &[Loop]) -> ProfileProgram<Formula> {
    let of = |l: &Loop| match *l {
        Circle((x, y), r) => LoopProgram::Circle {
            centre: len2([x, y]),
            radius: len(r),
        },
        Halves((x, y), r, from) => LoopProgram::CircleSplit {
            centre: len2([x, y]),
            radius: len(r),
            n: 2,
            phase: ang(from),
        },
        Sides(corners) => {
            let ends = corners.iter().skip(1).map(|&(x, y, _)| Some((x, y)));
            let legs = corners.iter().zip(ends.chain([None]));
            let start = ProgramStep::At(len2([corners[0].0, corners[0].1]));
            let legs = legs.map(|(&(.., bulge), to)| {
                let to = to.map_or(ProgramTarget::Start, |(x, y)| {
                    ProgramTarget::Point(len2([x, y]))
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
        loops: loops.iter().map(of).collect(),
        ids: Vec::new(),
        on: None,
    }
}

/// A part drawn flat, and how far its corner at `(4, 3)` is rounded.
#[derive(Clone, Copy)]
struct Part(&'static [Loop], f64);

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
fn world(turned: bool) -> Frame {
    if !turned {
        return Frame::IDENTITY;
    }
    Frame::rotate_then_translate([0.6, -0.3, 0.7], 0.8, [0.1, 0.2, 0.3], fixture::band())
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
    let (doc, _) = in_world(doc, b, &world(turned).compose(&Frame::translation(at)));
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
/// *Breaks if* the census no longer reads the seat's plane between two walls
/// (each is loud), or reads a wall past it as one that stops at it (a hair
/// into each other is quiet).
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
/// *Breaks if* a seat between two parts clears two walls on one side of its
/// plane.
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
    let upright = Frame {
        columns: [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
        translation: [0.0; 3],
    };
    for (into, quiet) in [(-0.01, true), (0.0, false), (hair(), false), (0.01, false)] {
        for turned in [false, true] {
            let doc = ProfileDoc::empty_derived("a-post-by-a-riser", Tol::witness());
            let (doc, step) = plate(doc, Part(&[STEP], 0.0), 3.0);
            let (doc, post) = plate(doc, Part(&[Circle((-0.5, -1.5), 0.5)], 0.0), 0.5);
            let (doc, _) = in_world(doc, step, &world(turned).compose(&upright));
            let at = Frame::translation([into, 0.0, 0.0]);
            let (doc, _) = in_world(doc, post, &world(turned).compose(&at));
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
    let level = Frame {
        columns: [
            [turn.cos(), 0.0, turn.sin()],
            [0.0, 1.0, 0.0],
            [-turn.sin(), 0.0, turn.cos()],
        ],
        translation: [2.2 + 1.5 * turn.sin(), 1.5, 1.0 - 1.5 * turn.cos()],
    };
    let (doc, _) = in_world(doc, holed, &Frame::IDENTITY);
    let (doc, _) = in_world(doc, rod, &level);
    let (_, findings) = read(&doc);
    let touch = findings.iter().any(|f| f.contains("two edges crossing"));
    assert!(touch, "{findings:?}");
}
