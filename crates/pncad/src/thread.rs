//! **A thread in one call** (`crates/sweep/README.md` `[sweep.screw]`):
//! the tap or the die that a size asks for, placed on the end of a shank
//! or of a hole and subtracted, with two assertions that the diameter
//! suits the size.
//!
//! [`thread`] writes ordinary nodes and nothing else. Every length in them
//! is a formula over the size, the length and the fit, so an edit of any
//! of the three moves the whole thread, and the nodes are edited, renamed
//! and deleted like any others.
//!
//! The outline is the basic ISO metric profile, whose flanks stand at 60
//! degrees to each other: a crest an eighth of a pitch wide, a root a
//! quarter wide, and [`DEPTH`] pitches between them.

use editor_core::pose::{PoseDef, RoleRead};
use editor_core::{
    AssertionRelation, BodyRead, CapEnd, Claim, Coord, Dimension, DimensionError, EditError,
    EntityKind, Formula, FreeVar, LoopProgram, Mate, MateSense, MeasurePrimitive, Node, Operand,
    Placed, Pose2Def, ProfileDoc, ProfileEdgeRef, ProfileProgram, ProfileVertexRef, ProgramStep,
    ProgramTarget, RecipeNodeId, Recorded, Recording, RegionRef, RoleSeg, ScrewExtent, ScrewStance,
    Sensed, SketchAxis, StableName, StepId, SweepMotion, ThreadLength, UnitSym, VarDecl, VarName,
    VarRef, band, band_rim,
};
use geom_core::Tol;

/// How deep the thread is, in pitches: five eighths of the height of the
/// equilateral triangle on one pitch, `5/8 · √3/2`.
pub const DEPTH: f64 = 0.541_265_877_365_274;

/// How far past the face that it starts at the thread's own solid stands,
/// in pitches, so that no face of it lies in that face.
const PAST: f64 = 0.6;

/// How far from its axis a die reaches, in diameters of the size: past the
/// widest shank that the size can be cut on.
const RING: f64 = 0.6;

/// **What a thread is cut in.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Threading {
    /// A shank, threaded on its outside by a die.
    Shank,
    /// A hole, threaded on its inside by a tap.
    Hole,
}

/// **A thread to cut**: where it starts, its size, how long it is and how
/// loose.
#[derive(Debug, Clone, PartialEq)]
pub struct Thread {
    /// The body cut.
    pub body: Operand,
    /// Whether its shank or its hole.
    pub of: Threading,
    /// The flat face that the thread starts at, a face of `body`: the
    /// shank's end, or the face that the hole opens in. The thread runs
    /// against its outward normal.
    pub end: StableName,
    /// The round edge of that face that the thread is cut about: the
    /// shank's, or the hole's mouth.
    pub rim: StableName,
    /// The size, a variable ([`editor_core::VarKind::ThreadSize`]).
    pub size: VarRef,
    /// How long the thread is from `end`, a `Length`. One through a hole
    /// or along a whole shank is written longer than it, so that no end of
    /// the thread lies in a face of the body.
    pub length: Formula,
    /// **The clearance on the diameter**, a `Length`: a shank's thread is
    /// cut this much slimmer than the size, and a hole's this much wider.
    pub fit: Formula,
}

/// **A thread, cut** ([`thread`]).
#[derive(Debug)]
pub struct Threaded {
    /// The action: the document with the thread in it, and the edits that
    /// wrote it.
    pub recorded: Recorded<ProfileProgram>,
    /// The body with the thread cut in it.
    pub body: RecipeNodeId,
    /// The placement of the tap or the die, whose spin says where the
    /// thread starts about its axis.
    pub placed: RecipeNodeId,
    /// The two assertions on the diameter of the rim, the least it may be
    /// and the most.
    pub checks: [RecipeNodeId; 2],
}

/// The lengths that the thread's formulas are written over.
struct Lengths {
    diameter: Formula,
    pitch: Formula,
    length: Formula,
    fit: Formula,
}

/// A length as a sum: how many diameters, pitches, lengths and fits.
#[derive(Clone, Copy)]
struct Sum {
    diameters: f64,
    pitches: f64,
    lengths: f64,
    fits: f64,
}

const NONE: Sum = Sum {
    diameters: 0.0,
    pitches: 0.0,
    lengths: 0.0,
    fits: 0.0,
};

/// `n` pitches.
const fn pitches(n: f64) -> Sum {
    Sum { pitches: n, ..NONE }
}

impl Lengths {
    /// The formula of `sum`.
    fn formula(&self, sum: Sum) -> Result<Formula, DimensionError> {
        let Sum {
            diameters,
            pitches,
            lengths,
            fits,
        } = sum;
        let terms = [
            (diameters, &self.diameter),
            (pitches, &self.pitch),
            (lengths, &self.length),
            (fits, &self.fit),
        ];
        let mut whole: Option<Formula> = None;
        for (times, of) in terms {
            if times == 0.0 {
                continue;
            }
            let term = if times == 1.0 {
                of.clone()
            } else {
                Formula::mul(Formula::scalar(times)?, of.clone())?
            };
            whole = Some(match whole {
                Some(before) => Formula::add(before, term)?,
                None => term,
            });
        }
        Ok(whole.unwrap_or_else(|| Formula::zero(Dimension::Length)))
    }
}

/// The action under way.
struct Cutting<'a> {
    action: Recording<'a, ProfileProgram>,
    lengths: Lengths,
}

impl Cutting<'_> {
    fn formula(&self, sum: Sum) -> Result<Formula, EditError> {
        self.lengths.formula(sum).map_err(EditError::Dimension)
    }

    /// A chain through `points` of the plane, closed or left open.
    fn chain(
        &self,
        points: &[(Sum, Sum)],
        closed: bool,
    ) -> Result<ProfileProgram<Formula>, EditError> {
        let mut steps = Vec::with_capacity(points.len() + 1);
        for &(x, y) in points {
            let at = [self.formula(x)?, self.formula(y)?];
            steps.push(if steps.is_empty() {
                ProgramStep::Start(at)
            } else {
                ProgramStep::LineTo(ProgramTarget::Point(at))
            });
        }
        if closed {
            steps.push(ProgramStep::LineTo(ProgramTarget::Start));
        }
        Ok(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: None,
        })
    }

    /// **The thread's own solid**, about the y axis from the origin up,
    /// its crest `crest` from the axis and `height` tall. It climbs to the
    /// right. Answers the solid and the outline it is swept from.
    fn screw(
        &mut self,
        crest: Sum,
        height: Sum,
    ) -> Result<(RecipeNodeId, RecipeNodeId), EditError> {
        let root = Sum {
            pitches: crest.pitches - DEPTH,
            ..crest
        };
        let outline = self.chain(
            &[
                (crest, NONE),
                (crest, pitches(1.0 / 8.0)),
                (root, pitches(7.0 / 16.0)),
                (root, pitches(11.0 / 16.0)),
                (crest, pitches(1.0)),
            ],
            false,
        )?;
        let (climb, tall) = (self.formula(pitches(1.0))?, self.formula(height)?);
        let outline = self.action.insert(Node::Path(outline))?;
        let solid = self.action.insert(Node::Sweep {
            section: outline.into(),
            motion: SweepMotion::Screw {
                stance: ScrewStance::Around {
                    axis: upright().into(),
                },
                climb,
                extent: ScrewExtent::Length(tall),
            },
        })?;
        Ok((solid, outline))
    }

    /// **The die**: a ring as far out as a shank of the size wants, less
    /// the thread, which stands past both ends of it. Answers the die and
    /// its zero, the point of its axis that meets the shank's end.
    fn die(&mut self) -> Result<(RecipeNodeId, Operand), EditError> {
        let wide = Sum {
            diameters: RING,
            ..NONE
        };
        let (foot, top) = (
            Sum {
                lengths: -1.0,
                ..NONE
            },
            pitches(PAST),
        );
        let corners = [(NONE, foot), (wide, foot), (wide, top), (NONE, top)];
        let drawn = self.chain(&corners, true)?;
        let drawn = self.action.insert(Node::Profile(drawn))?;
        let ring = self.action.insert(Node::Revolve {
            profile: drawn.into(),
            axis: upright().into(),
            angle: Formula::turn_over(1).map_err(EditError::Dimension)?,
        })?;
        let crest = Sum {
            diameters: 0.5,
            fits: -0.5,
            ..NONE
        };
        let height = Sum {
            lengths: 1.0,
            ..pitches(PAST + 1.0)
        };
        let (screw, _) = self.screw(crest, height)?;
        let below = Sum {
            lengths: -1.0,
            ..pitches(-0.5)
        };
        let inside = self.place(
            screw,
            &Operand::output(ring, 0),
            Placed {
                mates: vec![same(Operand::output(screw, 1), Operand::output(ring, 1))],
                values: vec![(Coord::SLIDE, self.formula(below)?), still()],
            },
        )?;
        let die = self.subtract(Operand::output(ring, 0), inside)?;
        // The leg into the last corner draws the ring's top, and starts at
        // its outer rim.
        let (step, role, member) = (self.step(drawn, 3), editor_core::PieceRole::Leg, Vec::new());
        let rim = ProfileVertexRef::Piece {
            step,
            role: role.clone(),
            member: member.clone(),
        };
        let top = ProfileEdgeRef::Piece { step, role, member };
        let of = |name| Operand::select(die, vec![name]);
        let axis = pose(PoseDef::Axis {
            of: of(band_rim(ring, rim)),
        });
        let zero = self.slid(centre(of(band(ring, top)), axis), -PAST)?;
        Ok((die, zero))
    }

    /// **The tap**: the thread itself, its first end past the face that
    /// the hole opens in. Answers it and its zero, the point of its axis
    /// that meets that face.
    fn tap(&mut self) -> Result<(RecipeNodeId, Operand), EditError> {
        let crest = Sum {
            diameters: 0.5,
            fits: 0.5,
            ..NONE
        };
        let height = Sum {
            lengths: 1.0,
            ..pitches(PAST)
        };
        let (tap, outline) = self.screw(crest, height)?;
        // The tap climbs into the hole, so its first end faces out of it.
        let first = StableName {
            kind: EntityKind::Face,
            node: tap,
            path: vec![RoleSeg::Cap(
                CapEnd::Start,
                RegionRef::Drawn {
                    step: self.step(outline, 0),
                    member: Vec::new(),
                },
            )],
        };
        let first = Operand::select(Operand::output(tap, 0), vec![first]);
        let end = centre(first, Operand::output(tap, 1));
        let zero = self.slid(end, -PAST)?;
        Ok((tap, zero))
    }

    /// The pivot `of` moved `by` pitches along its own axis.
    fn slid(&self, of: Operand, by: f64) -> Result<Operand, EditError> {
        Ok(pose(PoseDef::Slide {
            along: RoleRead {
                read: of.clone(),
                role: Some(editor_core::pose::PoseRole::Axis),
            },
            pose: of.into(),
            by: self.formula(pitches(by))?,
        }))
    }

    /// The step `at` of the one loop or chain that the node `drawn` draws.
    fn step(&self, drawn: RecipeNodeId, at: usize) -> StepId {
        let Some(Node::Profile(program) | Node::Path(program)) = self.action.doc().node(drawn)
        else {
            unreachable!("the outline drawn above")
        };
        program.ids[0][at]
    }

    /// A copy of the first output of `of` in the space of `beside`.
    fn place(
        &mut self,
        of: RecipeNodeId,
        beside: &Operand,
        onto: Placed,
    ) -> Result<RecipeNodeId, EditError> {
        let doc = self.action.doc();
        let several = doc.outputs(of).len() > 2;
        let copied = if several {
            Operand::output(of, 0)
        } else {
            of.into()
        };
        // A body that the document does not hold has no space; the insert
        // names it.
        let space = doc.operand_space(beside);
        let space = space.map_or_else(|| beside.clone(), Operand::Var);
        let copy = Node::place(BodyRead::plain(copied), space, onto.bundle());
        self.action.insert(copy)
    }

    fn subtract(
        &mut self,
        from: impl Into<Operand>,
        tool: RecipeNodeId,
    ) -> Result<RecipeNodeId, EditError> {
        let (from, tool) = (from.into().into(), tool.into());
        self.action.insert(Node::Subtract { from, tool })
    }
}

/// The y axis of a sketch's plane.
fn upright() -> Pose2Def<Formula> {
    let origin = [Dimension::Length; 2].map(Formula::zero);
    Pose2Def::moved(SketchAxis::Y, origin, Formula::zero(Dimension::Angle))
}

/// No spin.
fn still() -> (Coord<Operand>, Formula) {
    (Coord::SPIN, Formula::zero(Dimension::Angle))
}

fn pose(def: PoseDef<Operand, Formula>) -> Operand {
    Operand::Pose(Box::new(def))
}

fn same(on: impl Into<RoleRead<Operand>>, to: impl Into<RoleRead<Operand>>) -> Mate<Formula> {
    Mate {
        on: on.into(),
        to: to.into(),
        sensed: Some(Sensed::new(MateSense::Same)),
    }
}

/// The pivot where `axis` crosses the flat face `face`, along the face's
/// outward normal.
fn centre(face: Operand, axis: Operand) -> Operand {
    pose(PoseDef::Cut {
        pose: pose(PoseDef::Plane { face }).into(),
        by: axis.into(),
    })
}

/// **Cuts a thread**, as one action: the tap or the die over `cut`'s size,
/// its placement on the face that the thread starts at, the subtraction,
/// and two assertions on the rim's diameter. A shank is at most the size's
/// diameter and no slimmer than its thread; a hole is at least the
/// thread's minor diameter, and no wider than the size's.
///
/// The length and the fit are each read in several places, so each is a
/// variable: one that is a variable's own read is read as it is, and any
/// other is declared, named after the size (`screw_length`, `screw_fit`).
///
/// # Errors
///
/// [`EditError`]: an edit's refusal, such as a size that is no thread's
/// size or a face that is no face of the body. Nothing is written then.
pub fn thread(doc: &ProfileDoc, cut: &Thread, tol: Tol) -> Result<Threaded, EditError> {
    let mut action = Recording::start(doc, tol);
    let length = held(&mut action, &cut.size, "length", &cut.length)?;
    let fit = held(&mut action, &cut.size, "fit", &cut.fit)?;
    let of_size = |which| match &cut.size {
        VarRef::Id(size) => Formula::size_length(*size, which),
        VarRef::Name(size) => Formula::named_size_length(size.clone(), which),
    };
    let mut cutting = Cutting {
        action,
        lengths: Lengths {
            diameter: of_size(ThreadLength::Diameter),
            pitch: of_size(ThreadLength::Pitch),
            length,
            fit,
        },
    };
    let (tool, zero) = match cut.of {
        Threading::Shank => cutting.die()?,
        Threading::Hole => cutting.tap()?,
    };
    let of = |name: &StableName| Operand::select(cut.body.clone(), vec![name.clone()]);
    let start = centre(of(&cut.end), pose(PoseDef::Axis { of: of(&cut.rim) }));
    let placed = cutting.place(
        tool,
        &cut.body,
        Placed {
            mates: vec![same(zero, start)],
            values: vec![still()],
        },
    )?;
    let body = cutting.subtract(cut.body.clone(), placed)?;

    let major = Sum {
        diameters: 1.0,
        ..NONE
    };
    let least = match cut.of {
        Threading::Shank => Sum {
            fits: -1.0,
            ..major
        },
        Threading::Hole => Sum {
            pitches: -2.0 * DEPTH,
            fits: 1.0,
            ..major
        },
    };
    let across = MeasurePrimitive::Diameter { of: of(&cut.rim) };
    let across = cutting.action.measure(&[across])?.outputs[0];
    let mut check = |relation, bound| {
        let bound = cutting.formula(bound)?;
        cutting.action.insert(Node::Assertion(Claim::Value {
            value: Formula::var(across, Dimension::Length),
            relation,
            bound,
        }))
    };
    let checks = [
        check(AssertionRelation::AtLeast, least)?,
        check(AssertionRelation::AtMost, major)?,
    ];
    Ok(Threaded {
        recorded: cutting.action.finish()?,
        body,
        placed,
        checks,
    })
}

/// **`formula` as one variable's read**: itself where it is a named
/// variable's read, else that of a variable declared here, named after
/// `size` and `what`.
fn held(
    action: &mut Recording<'_, ProfileProgram>,
    size: &VarRef,
    what: &str,
    formula: &Formula,
) -> Result<Formula, EditError> {
    let doc = action.doc();
    let (mut ids, mut names) = (Vec::new(), Vec::new());
    formula.var_reads(&mut ids);
    formula.named_reads(&mut names);
    let itself = |read: &Formula| read.bit_eq(formula);
    let by_id = (ids.iter())
        .any(|read| itself(&Formula::var(read.var, read.dim)) && doc.var_name(read.var).is_some());
    let by_name =
        (names.iter()).any(|(name, _)| itself(&Formula::named(name.clone(), formula.dim())));
    if by_id || by_name {
        return Ok(formula.clone());
    }
    let stem = match size {
        VarRef::Id(size) => doc.var_name(*size),
        VarRef::Name(size) => Some(size),
    };
    let stem = stem.map_or("thread", VarName::as_str);
    let taken = |name: &str| doc.var_named(name).is_some();
    let first = format!("{stem}_{what}");
    let name = core::iter::once(first.clone())
        .chain((2_u32..).map(|n| format!("{first}_{n}")))
        .find(|name| !taken(name))
        .and_then(|name| VarName::new(name).ok())
        .unwrap_or_else(|| unreachable!("a name with a word after it is a name"));
    let def = match formula.as_quantity() {
        // A number somebody may want to change is a free variable.
        Some(written) => VarDecl::Free(FreeVar::Continuous {
            dim: formula.dim(),
            value: written.value(),
            display_unit: UnitSym::from_def(&written.unit()),
            distribution: None,
        }),
        None => VarDecl::Defined(formula.clone()),
    };
    let var = action.declare(name, def)?;
    Ok(Formula::var(var, formula.dim()))
}
