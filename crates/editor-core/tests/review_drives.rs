//! **Drives of a turned part whose side is a spindle sheet**: a barrel's arc
//! short of the axis, whose circle runs on past it, so each apex stands off the
//! face and is read through the sheet's chart.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code,
    unused
)]

mod blocks;
mod corpus;
mod fixture;
mod wire;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, Coord, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopEntry,
    LoopProgram, Node, Operand, Placed, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep,
    ProgramTarget, Stop, TargetAxis, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

use crate::corpus::{PlacePart, placed_in, revolved};
use crate::fixture::{Recorder, len, len2, scl};

fn free(r: &mut Recorder, name: &'static str, value: f64, within: f64) -> Formula {
    let name = VarName::from_static(name);
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -within,
                hi: within,
            }),
        }),
    });
    Formula::named(name, Dimension::Length)
}

fn run(name: &str, doc: &ProfileDoc) {
    let config = DriveConfig {
        max_leaves: std::env::var("CAD_REVIEW_LEAVES").map_or(6, |n| n.parse().unwrap()),
        max_depth: 4,
        ..DriveConfig::default()
    };
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let start = std::time::Instant::now();
    match drive(doc, &analyzed, &config, &Stop::default(), Tol::witness()) {
        Ok(v) => {
            eprintln!("DRIVE {name}: {:?} in {:?}", v.receipt(), start.elapsed());
            for leaf in v.refused().iter().take(2) {
                let said = format!("{leaf:?}");
                eprintln!("  refused {}", said.chars().take(700).collect::<String>());
            }
        }
        Err(e) => eprintln!(
            "DRIVE {name}: refused {}",
            format!("{e:?}").chars().take(900).collect::<String>()
        ),
    }
}




fn extruded(r: &mut Recorder, l: LoopProgram<Formula>, height: Formula) -> editor_core::RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopEntry::Drawn(l)],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude { profile: profile.into(), distance: height, slide: editor_core::straight() })
}

/// A block with one round end tangent to its two flats.
fn slot(end: Formula) -> LoopProgram<Formula> {
    let to = |x: Formula, y: f64| ProgramTarget::Point([x, len(y)]);
    LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0])),
        ProgramStep::LineTo(to(end.clone(), 0.0)),
        ProgramStep::Tangent,
        ProgramStep::ArcTo(ProgramArcData::Bulge { target: to(end, 1.0), b: scl(1.0) }),
        ProgramStep::Tangent,
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 1.0]))),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

/// A half disc.
fn half_disc() -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::Start(len2([-0.5, 0.0])),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.5, 0.0]))),
        ProgramStep::ArcTo(ProgramArcData::Bulge { target: ProgramTarget::Start, b: scl(1.0) }),
    ])
}

#[derive(Clone, Copy, Debug)]
enum What {
    Slot,
    HalfDisc,
    /// A drum opened through its wall, its top, or not at all.
    Drum(u8),
    Cone,
}

/// `what` shelled to a wall over a box, or over its length.
fn shelled(what: What, thick: bool, within: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let p = free(&mut r, "p", if thick { 0.1 } else { 1.0 }, within);
    let (wall, height) = if thick { (p, len(1.0)) } else { (len(0.1), p) };
    let (body, open): (Operand, Vec<editor_core::StableName>) = match what {
        What::Slot => {
            let b = extruded(&mut r, slot(len(1.0)), height);
            (b.into(), vec![])
        }
        What::HalfDisc => {
            let b = extruded(&mut r, half_disc(), height);
            (b.into(), vec![])
        }
        What::Cone => {
            let steps = vec![
                ProgramStep::Start(len2([0.0, 0.0])),
                ProgramStep::LineTo(ProgramTarget::Point(len2([0.5, 0.0]))),
                ProgramStep::LineTo(ProgramTarget::Point([len(0.0), height])),
                ProgramStep::LineTo(ProgramTarget::Start),
            ];
            (revolved(&mut r, steps).body(), vec![])
        }
        What::Drum(open) => {
            let steps = vec![
                ProgramStep::Start(len2([0.0, 0.0])),
                ProgramStep::LineTo(ProgramTarget::Point(len2([0.5, 0.0]))),
                ProgramStep::LineTo(ProgramTarget::Point([len(0.5), height.clone()])),
                ProgramStep::LineTo(ProgramTarget::Point([len(0.0), height])),
                ProgramStep::LineTo(ProgramTarget::Start),
            ];
            let b = revolved(&mut r, steps);
            let open = match open {
                0 => vec![],
                1 => vec![b.wall(&r, 2)],
                _ => vec![b.wall(&r, 3)],
            };
            (b.body(), open)
        }
    };
    let s = r.insert(Node::shell(body, wall, open));
    r.place_part(s);
    r.doc
}

/// A block and another set beside it whose corner stands `tie` off its own
/// along each axis, moved along `x` or turned, with the block's height over a
/// box.
fn tied(op: usize, tie: [f64; 3], other: [f64; 3], within: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let height = free(&mut r, "p", 1.0, within);
    let one = extruded(&mut r, LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).unwrap(), height);
    let block: Operand = one.into();
    let two = extruded(&mut r, LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).unwrap(), len(2.0));
    let zero = || Formula::zero(Dimension::Angle);
    let at = Placed {
        mates: Vec::new(),
        values: [
            (Coord::slide(TargetAxis::X), len(other[0] + tie[0])),
            (Coord::slide(TargetAxis::Y), len(other[1] + tie[1])),
            (Coord::slide(TargetAxis::Z), len(other[2] + tie[2])),
            (Coord::Spin(Some(TargetAxis::X)), zero()),
            (Coord::Spin(Some(TargetAxis::Y)), zero()),
            (Coord::Spin(Some(TargetAxis::Z)), zero()),
        ]
        .into_iter()
        .collect(),
    };
    let part = placed_in(&mut r, &block, two.into(), at);
    let both = || Bodies::spelled(vec![BodyRead::plain(block.clone()), part.into()]);
    let whole = match op {
        0 => r.insert(Node::Subtract { from: BodyRead::plain(block.clone()), tool: part.into() }),
        1 => r.insert(Node::Intersect { members: both() }),
        _ => r.insert(Node::Union { members: both() }),
    };
    r.place_part(whole);
    r.doc
}

fn shells(name: &str, what: What) {
    let widths: Vec<(bool, f64)> = std::env::var("CAD_REVIEW_WIDTHS").map_or_else(
        |_| vec![(true, 1e-9), (true, 1e-6), (true, 1e-3), (false, 1e-9), (false, 1e-3)],
        |w| w.split(',').map(|w| (true, w.parse().unwrap())).collect(),
    );
    for (thick, within) in widths {
        run(&format!("{name} thick {thick} ±{within:e}"), &shelled(what, thick, within));
    }
}

#[test]
fn review_shelled_slot() {
    shells("slot", What::Slot);
}
#[test]
fn review_shelled_half_disc() {
    shells("half disc", What::HalfDisc);
}
#[test]
fn review_shelled_drum() {
    shells("drum closed", What::Drum(0));
}
#[test]
fn review_shelled_drum_open_wall() {
    shells("drum opened at its wall", What::Drum(1));
}
#[test]
fn review_shelled_drum_open_top() {
    shells("drum opened at its top", What::Drum(2));
}

#[test]
fn review_shelled_cone() {
    shells("cone", What::Cone);
}

#[test]
fn review_tied_blocks() {
    let e = Tol::witness().eps();
    for tie in [[0.0; 3], [0.4 * e, 0.0, 0.0], [0.0, 0.5 * e, 0.0], [0.4 * e, 0.3 * e, 0.5 * e]] {
        for other in [[1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.5, 0.0], [0.5, 0.5, 0.0], [1.0, 1.0, -1.0]] {
            for op in [0, 2] {
                run(&format!("tied op {op} at {other:?} by {tie:?}"), &tied(op, tie, other, 1e-9));
            }
        }
    }
}

/// Two ridges crossing at right angles at the middle of each, `h` apart: a
/// block's upright edge and a prism's apex edge, the block's far side over a
/// box, their gap measured in one seat or the other.
fn ridges(h: f64, seat: bool, held: bool, within: f64) -> ProfileDoc {
    use crate::fixture::{ename, in_world, insert, measure_node, place, value_of, vpiece};
    use editor_core::{MeasurePrimitive, RoleSeg, SitedRef};
    let mut r = Recorder::new();
    let far = free(&mut r, "p", 1.0, within);
    let block = LoopProgram::polygon_expr([
        [far.clone(), len(1.0)],
        [len(3.0), len(1.0)],
        [len(3.0), len(3.0)],
        [far, len(3.0)],
    ]);
    let a = extruded(&mut r, block, len(1.0));
    let prism = LoopProgram::polygon([(0.0, 0.0), (1.0, -0.3), (1.0, 0.3)]).unwrap();
    let w = extruded(&mut r, prism, len(2.0));
    let (doc, pa) = place(r.doc, a);
    let frame = editor_core::rotate_by_turns_then_translate(
        [1.0, 0.0, 0.0],
        geom_core::Turns::new(1, 4).unwrap(),
        [3.0 + h, 4.0, 0.5],
        crate::fixture::band(),
    )
    .unwrap();
    let (doc, pw) = in_world(doc, w, &frame);
    let (ca, apex) = (vpiece(&doc, a, 0, 2), vpiece(&doc, w, 0, 0));
    let strut = SitedRef::new(pa, ename(a, RoleSeg::LateralEdge(ca)));
    let ridge = SitedRef::new(pw, ename(w, RoleSeg::LateralEdge(apex)));
    let pair = if seat { vec![strut, ridge] } else { vec![ridge, strut] };
    let (doc, m) = measure_node(&doc, MeasurePrimitive::Gap { outer: 0, inner: 1 }, pair);
    if !held {
        return doc;
    }
    let value = value_of(&doc, m);
    insert(
        doc,
        Node::Assertion(editor_core::Claim::Value {
            value,
            bound: len(0.0),
            relation: editor_core::AssertionRelation::Equal,
        }),
    )
    .0
}

#[test]
fn review_ridges() {
    for h in [0.0, 0.01, -0.01] {
        for seat in [true, false] {
            for within in [1e-12, 1e-9, 1e-3] {
                let held = h == 0.0;
                run(&format!("ridges {h} apart, seat {seat}, held {held} ±{within:e}"), &ridges(h, seat, held, within));
            }
        }
    }
}

/// Two blocks corner on corner, or a corner on the middle of an upright edge,
/// the first block's far side over a box, and `Gap = 0` held over the two cells.
fn corners(on_corner: bool, seat: bool, within: f64) -> ProfileDoc {
    use crate::fixture::{ename, in_world, insert, measure_node, place, value_of, vname, vpiece};
    use editor_core::{CapEnd, MeasurePrimitive, RoleSeg, SitedRef};
    let mut r = Recorder::new();
    let far = free(&mut r, "p", 1.0, within);
    let block = LoopProgram::polygon_expr([
        [far.clone(), len(1.0)],
        [len(3.0), len(1.0)],
        [len(3.0), len(3.0)],
        [far, len(3.0)],
    ]);
    let a = extruded(&mut r, block, len(1.0));
    let cube = LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).unwrap();
    let b = extruded(&mut r, cube, len(1.0));
    let (doc, pa) = place(r.doc, a);
    let up = if on_corner { 1.0 } else { 0.5 };
    let (doc, pb) = in_world(doc, b, &editor_core::test_support::shift([3.0, 3.0, up]));
    let (ca, cb) = (vpiece(&doc, a, 0, 2), vpiece(&doc, b, 0, 0));
    let one = SitedRef::new(pa, if on_corner {
        vname(a, RoleSeg::CapVertex(CapEnd::End, ca))
    } else {
        ename(a, RoleSeg::LateralEdge(ca))
    });
    let two = SitedRef::new(pb, vname(b, RoleSeg::CapVertex(CapEnd::Start, cb)));
    let pair = if seat { vec![one, two] } else { vec![two, one] };
    let (doc, m) = measure_node(&doc, MeasurePrimitive::Gap { outer: 0, inner: 1 }, pair);
    let value = value_of(&doc, m);
    insert(
        doc,
        Node::Assertion(editor_core::Claim::Value {
            value,
            bound: len(0.0),
            relation: editor_core::AssertionRelation::Equal,
        }),
    )
    .0
}

#[test]
fn review_corners() {
    for on_corner in [true, false] {
        for seat in [true, false] {
            for within in [1e-12, 1e-3] {
                run(&format!("corner on corner {on_corner}, seat {seat} ±{within:e}"), &corners(on_corner, seat, within));
            }
        }
    }
}
