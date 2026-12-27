//! **An M6 rod and a tapped plate, every node written out**: what one
//! call that takes "M6" would write, with the thread's numbers as plain
//! variables of the document (`crates/sweep/README.md` `[sweep.screw]`).
//! Making M6 into M8 is an edit of two variables, and everything follows.
//!
//! It prints how long a build and an edit take, and each volume beside the
//! exact one: a threaded body's cut square to its axis has one area at
//! every height.
//!
//! Run: `cargo run --release -p pncad --example thread_by_hand -- 15`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;
use std::time::Instant;

use pncad::document::pose::{PoseDef, RoleRead};
use pncad::document::{
    AssertionRelation, AuthoredNode, BodyRead, CancelToken, Claim, Coord, Dimension, DocEdit,
    EvalOptions, Evaluation, Formula, FreeValue, FreeVar, LoopProgram, Mate, MateSense,
    MeasurePrimitive, Node, Operand, Placed, Pose2Def, ProfileDoc, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, ScrewExtent, ScrewStance, Sensed, SketchAxis, SweepMotion,
    TargetAxis, ValuePayload, VarDecl, VarName, evaluate, parse_formula,
};
use pncad::geom_core::Tol;
use pncad::prelude::StableName;
use pncad::select::{
    CapEnd, EntityKind, PieceRole, ProfileEdgeRef, ProfileVertexRef, RoleSeg, band_rim,
};

const MM: f64 = 1.0e-3;

/// How deep the thread is, in pitches: 5/8 of the height of the triangle
/// that the ISO profile is cut from.
const DEPTH: f64 = 0.541_265_877_365_274;

/// A document under way, and the numbers of its thread: the major
/// diameter, the pitch, the length and how much slimmer than its size a
/// shank's thread is.
struct Hand {
    doc: ProfileDoc,
    tol: Tol,
}

type Pose = PoseDef<Operand, Formula>;

impl Hand {
    fn new(major: f64, pitch: f64, length: f64) -> Self {
        let tol = Tol::witness();
        let doc = ProfileDoc::empty_derived("thread-by-hand", tol);
        let mut hand = Self { doc, tol };
        for (name, value) in [("D", major), ("P", pitch), ("L", length), ("play", 0.05)] {
            let def = VarDecl::Free(FreeVar::continuous(Dimension::Length, value * MM));
            let name = VarName::from_static(name);
            hand.edit(&DocEdit::DeclareVar { name, def });
        }
        hand
    }

    fn edit(&mut self, edit: &DocEdit<ProfileProgram>) -> Option<RecipeNodeId> {
        let applied = self.doc.apply(edit, self.tol);
        let applied = applied.unwrap_or_else(|e| panic!("the edit applies: {e}"));
        self.doc = applied.doc;
        applied.record.minted
    }

    fn insert(&mut self, node: AuthoredNode) -> RecipeNodeId {
        let node = Box::new(node);
        let fresh = Vec::new();
        self.edit(&DocEdit::InsertNode { node, fresh })
            .expect("minted")
    }

    /// The formula `text` over the thread's numbers.
    fn f(&self, text: &str) -> Formula {
        let lengths = ["D", "P", "L", "play"];
        let known = lengths.map(|n| (VarName::from_static(n), Dimension::Length));
        parse_formula(text, &known.into()).unwrap_or_else(|e| panic!("{text}: {e}"))
    }

    /// A chain through `points`, closed or left open.
    fn chain(&self, points: &[(&str, &str)], closed: bool) -> ProfileProgram<Formula> {
        let at = |&(x, y): &(&str, &str)| [self.f(x), self.f(y)];
        let mut steps = vec![ProgramStep::Start(at(&points[0]))];
        steps.extend(
            points[1..]
                .iter()
                .map(|p| ProgramStep::LineTo(ProgramTarget::Point(at(p)))),
        );
        if closed {
            steps.push(ProgramStep::LineTo(ProgramTarget::Start));
        }
        program(vec![LoopProgram::Chain(steps)])
    }

    /// A thread's own solid, about the y axis from its origin up: `crest`
    /// and `root` are its radii.
    fn screw(&mut self, crest: &str, root: &str, length: &str) -> RecipeNodeId {
        let outline = self.chain(
            &[
                (crest, "0 mm"),
                (crest, "P/8"),
                (root, "7*P/16"),
                (root, "11*P/16"),
                (crest, "P"),
            ],
            false,
        );
        let section = self.insert(Node::Path(outline)).into();
        self.insert(Node::Sweep {
            section,
            motion: SweepMotion::Screw {
                stance: ScrewStance::Around {
                    axis: upright().into(),
                },
                climb: self.f("P"),
                extent: ScrewExtent::Length(self.f(length)),
            },
        })
    }

    fn space(&self, body: impl Into<Operand>) -> Operand {
        Operand::Var(
            self.doc
                .operand_space(&body.into())
                .expect("a body's space"),
        )
    }

    fn subtract(&mut self, from: impl Into<Operand>, tool: impl Into<Operand>) -> RecipeNodeId {
        let (from, tool) = (from.into().into(), tool.into().into());
        self.insert(Node::Subtract { from, tool })
    }

    /// The diameter of the round edge `rim`, held to `relation` with each
    /// `bound`.
    fn holds(&mut self, rim: &Operand, bounds: &[(AssertionRelation, &str)]) -> Vec<RecipeNodeId> {
        let primitive = MeasurePrimitive::Diameter { of: rim.clone() };
        let measured =
            pncad::document::measure(&self.doc, &[primitive], self.tol).expect("measured");
        self.doc = measured.doc;
        let value = measured.measured.outputs[0];
        let bounds: Vec<_> = bounds.iter().map(|&(r, b)| (r, self.f(b))).collect();
        bounds
            .into_iter()
            .map(|(relation, bound)| {
                let value = Formula::var(value, Dimension::Length);
                self.insert(Node::Assertion(Claim::Value {
                    value,
                    relation,
                    bound,
                }))
            })
            .collect()
    }

    /// The first step of the first loop that `profile` draws, and on.
    fn step(&self, profile: RecipeNodeId, at: usize) -> pncad::document::StepId {
        let Some(Node::Profile(drawn)) = self.doc.node(profile) else {
            panic!("a profile")
        };
        drawn.ids.last().expect("a loop")[at]
    }
}

fn program(loops: Vec<LoopProgram<Formula>>) -> ProfileProgram<Formula> {
    ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on: None,
    }
}

fn upright() -> Pose2Def<Formula> {
    let still = Formula::zero(Dimension::Angle);
    Pose2Def::moved(
        SketchAxis::Y,
        [Dimension::Length; 2].map(Formula::zero),
        still,
    )
}

fn same(on: impl Into<RoleRead<Operand>>, to: impl Into<RoleRead<Operand>>) -> Mate<Formula> {
    let sensed = Some(Sensed::new(MateSense::Same));
    Mate {
        on: on.into(),
        to: to.into(),
        sensed,
    }
}

fn pose(def: Pose) -> Operand {
    Operand::Pose(Box::new(def))
}

/// The two halves of a circle's rim at `end` of the extrude `solid`.
fn circle_rim(h: &Hand, solid: RecipeNodeId, profile: RecipeNodeId, end: CapEnd) -> Operand {
    let edge = ProfileEdgeRef::Piece {
        step: h.step(profile, 0),
        role: PieceRole::Piece(0),
        member: Vec::new(),
    };
    let name = StableName {
        kind: EntityKind::Edge,
        node: solid,
        path: vec![RoleSeg::RimEdge(end, edge.into())],
    };
    Operand::select(solid, vec![name])
}

/// A shank twice as long as its thread, and the thread cut onto its upper
/// end by a die.
fn rod(h: &mut Hand) -> (RecipeNodeId, Vec<RecipeNodeId>) {
    let still = || Formula::zero(Dimension::Length);
    let circle = LoopProgram::Circle {
        centre: [still(), still()],
        radius: h.f("D/2"),
    };
    let round = h.insert(Node::Profile(program(vec![circle])));
    let shank = h.insert(Node::Extrude {
        profile: round.into(),
        distance: h.f("2*L"),
        slide: pncad::document::straight(),
    });
    let rim = circle_rim(h, shank, round, CapEnd::End);

    // From here down is what one call would write, given `rim` and "M6".
    // The die is a ring, whose zero is the rim, less the thread. The ring
    // stands past the open end, and the thread past the ring at both ends.
    let corners = [
        ("0 mm", "-L"),
        ("0.6*D", "-L"),
        ("0.6*D", "0.6*P"),
        ("0 mm", "0.6*P"),
    ];
    let drawn = h.insert(Node::Profile(h.chain(&corners, true)));
    let ring = h.insert(Node::Revolve {
        profile: drawn.into(),
        axis: upright().into(),
        angle: Formula::turn_over(1).expect("a turn"),
    });
    let root = format!("(D - play)/2 - {DEPTH}*P");
    let screw = h.screw("(D - play)/2", &root, "L + 1.6*P");
    let inside = Placed {
        mates: vec![same(Operand::output(screw, 1), Operand::output(ring, 1))],
        values: vec![
            (Coord::SLIDE, h.f("-L - P/2")),
            (Coord::SPIN, Formula::zero(Dimension::Angle)),
        ],
    };
    let into = h.space(Operand::output(ring, 0));
    let copy = BodyRead::plain(Operand::output(screw, 0));
    let inside = h.insert(Node::place(copy, into, inside.bundle()));
    let die = h.subtract(Operand::output(ring, 0), inside);

    // The ring's top rim, brought down to the shank's.
    let top = band_rim(
        ring,
        ProfileVertexRef::Piece {
            step: h.step(drawn, 2),
            role: PieceRole::Leg,
            member: Vec::new(),
        },
    );
    let top = || Operand::select(die, vec![top.clone()]);
    let zero = pose(PoseDef::Slide {
        pose: pose(PoseDef::Pivot { of: top() }).into(),
        along: pose(PoseDef::Axis { of: top() }).into(),
        by: h.f("-0.6*P"),
    });
    let onto = Placed {
        mates: vec![same(zero, pose(PoseDef::Pivot { of: rim.clone() }))],
        values: vec![(Coord::SPIN, Formula::zero(Dimension::Angle))],
    };
    let on = h.insert(Node::place(
        BodyRead::plain(die),
        h.space(shank),
        onto.bundle(),
    ));
    let cut = h.subtract(shank, on);
    use AssertionRelation::{AtLeast, AtMost};
    let checks = h.holds(&rim, &[(AtMost, "D"), (AtLeast, "D - play")]);
    (cut, checks)
}

/// A plate as thick as the thread is long, threaded through. `hole` is the
/// diameter it is drilled to first, if it is.
fn plate(h: &mut Hand, hole: Option<&str>) -> (RecipeNodeId, Vec<RecipeNodeId>) {
    let still = || Formula::zero(Dimension::Length);
    let mut drawn = h.chain(&[("-D", "-D"), ("D", "-D"), ("D", "D"), ("-D", "D")], true);
    if let Some(hole) = hole {
        let radius = h.f(&format!("({hole})/2"));
        drawn.loops.push(
            LoopProgram::Circle {
                centre: [still(), still()],
                radius,
            }
            .into(),
        );
    }
    let profile = h.insert(Node::Profile(drawn));
    let solid = h.insert(Node::Extrude {
        profile: profile.into(),
        distance: h.f("L"),
        slide: pncad::document::straight(),
    });

    let root = format!("D/2 - {DEPTH}*P");
    let tap = h.screw("D/2", &root, "L + 1.2*P");
    let into = h.space(solid);
    let (onto, rim) = if hole.is_some() {
        let rim = circle_rim(h, solid, profile, CapEnd::End);
        let axis = pose(PoseDef::Axis { of: rim.clone() });
        let onto = Placed {
            mates: vec![same(Operand::output(tap, 1), axis)],
            values: vec![
                (Coord::SLIDE, h.f("-0.6*P")),
                (Coord::SPIN, Formula::zero(Dimension::Angle)),
            ],
        };
        (onto, Some(rim))
    } else {
        let quarter = Formula::turn_over(4).expect("a quarter");
        let moves = vec![
            (Coord::Spin(Some(TargetAxis::X)), quarter),
            (Coord::Slide(Some(TargetAxis::Z)), h.f("-0.6*P")),
        ];
        (Placed::unmated(moves), None)
    };
    let copy = BodyRead::plain(Operand::output(tap, 0));
    let inside = h.insert(Node::place(copy, into, onto.bundle()));
    let cut = h.subtract(solid, inside);
    let least = format!("D - 2*{DEPTH}*P");
    let checks = rim.map_or(Vec::new(), |rim| {
        h.holds(&rim, &[(AssertionRelation::AtLeast, &least)])
    });
    (cut, checks)
}

/// The area of a thread cut square to its axis, `crest` its outer radius.
fn area(crest: f64, pitch: f64) -> f64 {
    let root = crest - DEPTH * pitch;
    let flanks = (crest * crest + crest * root + root * root) / 3.0 * 0.625;
    PI * (crest * crest / 8.0 + root * root / 4.0 + flanks)
}

/// Builds `doc`, over `prior`'s results where there are any, and says what
/// came of it; `want` in cubic millimetres.
fn report(
    what: &str,
    h: &Hand,
    (cut, checks): (RecipeNodeId, &[RecipeNodeId]),
    prior: Option<&Evaluation<f64>>,
    want: f64,
) -> Evaluation<f64> {
    let prior = prior.map(|ev| ev as &dyn pncad::document::PriorRun<f64>);
    let from = Instant::now();
    let ev = evaluate(
        &h.doc,
        prior,
        &CancelToken::new(),
        &EvalOptions::default(),
        h.tol,
    );
    let ev = ev.unwrap_or_else(|_| panic!("nothing stops it"));
    let took = from.elapsed().as_secs_f64();
    let Some(value) = ev.value(cut) else {
        println!("{what}: refused after {took:.2} s");
        for failed in h.doc.ids().iter().filter_map(|&id| ev.node_error(id)) {
            println!("    {failed}");
        }
        return ev;
    };
    let ValuePayload::Body(body) = &value.payload else {
        panic!("a body")
    };
    let fine = pncad::topo::Settle::Resolution(pncad::quantity::Length::from_meters(1.0e-6))
        .within(pncad::topo::Budget::readings(65_536.0));
    let props = pncad::topo::mass_properties(
        &*body.holding().finished(h.tol).expect("finished"),
        h.tol,
        fine,
    )
    .expect("props");
    let volume = props.met().expect("met").volume * 1.0e9;
    println!("{what}: {took:.2} s, {volume:.6} mm3 for {want:.6}");
    for &check in checks {
        println!("    {:?}", ev.value(check).map(|v| &v.payload));
    }
    ev
}

fn main() {
    let length: f64 = std::env::args()
        .nth(1)
        .map_or(3.0, |a| a.parse().expect("a length in mm"));
    let shank = |d: f64, p: f64| (PI * d * d / 4.0 + area((d - 0.05) / 2.0, p)) * length;
    let tapped = |d: f64, p: f64| (4.0 * d * d - area(d / 2.0, p)) * length;

    let size = |h: &mut Hand, major: f64, pitch: f64| {
        for (name, value) in [("D", major), ("P", pitch)] {
            let var = VarName::from_static(name).into();
            let value = FreeValue::Continuous(value * MM);
            h.edit(&DocEdit::SetVarValue { var, value });
        }
    };

    let mut h = Hand::new(6.0, 1.0, length);
    let (cut, checks) = rod(&mut h);
    let at = (cut, checks.as_slice());
    let ev = report("M6 rod", &h, at, None, shank(6.0, 1.0));
    size(&mut h, 8.0, 1.25);
    report("the rod made M8", &h, at, Some(&ev), shank(8.0, 1.25));

    let mut h = Hand::new(6.0, 1.0, length);
    let (cut, _) = plate(&mut h, None);
    let ev = report(
        "M6 plate, not drilled",
        &h,
        (cut, &[]),
        None,
        tapped(6.0, 1.0),
    );
    size(&mut h, 8.0, 1.25);
    report(
        "the plate made M8",
        &h,
        (cut, &[]),
        Some(&ev),
        tapped(8.0, 1.25),
    );

    for hole in ["4.8 mm", "5 mm"] {
        let mut h = Hand::new(6.0, 1.0, length);
        let (cut, checks) = plate(&mut h, Some(hole));
        report(
            &format!("M6 plate drilled {hole}"),
            &h,
            (cut, &checks),
            None,
            tapped(6.0, 1.0),
        );
    }
}
