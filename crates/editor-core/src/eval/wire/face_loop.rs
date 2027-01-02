//! **The loops a profile holds of the face it is drawn on, read at its
//! lane** ([`crate::FaceLoop`]; `names/README.md`, N1 "a face's own loop"
//! and N5): which loop of the face each is, and its sides as steps, each
//! on its edge's own carrier, with what a sweep names over it by.
//!
//! As a traced face is (`super::trace`), the loops are read off the
//! nominal document's bodies for the profile's first pass and off the
//! run's for its lane's. A step of a side repeats what the body holds: its
//! ends are the body's vertices, its centre the carrier's, and each smooth
//! joint and cusp is declared as the body states it
//! ([`topo::one_loop_joints`]).
//!
//! **Where the steps start is chosen by name.** A face's walk starts at an
//! edge that an edit elsewhere can move, and nothing that is published
//! reads the start, so the steps start at the joint whose sides, read
//! round from it, come first in name order: the choice moves only with
//! what the loop is made of. A cusp is passed over, since a profile's loop
//! declares none where it closes ([`FaceLoopFault::AllCusps`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::{Band, Decide, Margin, Point2, Point3, Sign, Vec2, Vec3};
use profile::{ArcData, ArcSweep, Step, Target};
use topo::{EdgeKey, FaceKey, LoopJointKind, LoopKey, LoopRole};

use super::{Seats, ladder, read_body, select_one};
use crate::eval::{Frame, Framed, NodeErrorKind};
use crate::expr::VarEnv;
use crate::face_loop::{
    FaceLoopFault, FaceLoopRead, FaceLoopRefusal, FaceLoopSteps, FaceSide, LoopAtEdge,
    LoopAtEdgeError,
};
use crate::names::{self, NameRef, NameTable, ProfileEdgeRef, ProfileVertexRef};
use crate::pose::PoseDef;
use crate::program::{ProfileProgram, program_index};
use crate::{FaceLoop, OperandSlot, VarDef, VarId};

/// **The loops `program` holds of the face it is drawn on**, one entry per
/// written loop: the face's loop as steps in the coordinates of `sketch`,
/// the frame the profile is drawn on, or `None` for a loop its author
/// drew. Empty where it holds none of a face.
///
/// # Errors
///
/// [`NodeErrorKind::FaceLoop`], naming the loop, and what a selection's
/// read refuses.
pub(super) fn face_loops<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    seats: &Seats<'_, T>,
    (program, on): (&ProfileProgram, VarId),
    sketch: &Frame<T>,
    env: &VarEnv<T>,
    band: Band,
) -> Result<Vec<Option<FaceLoopSteps<T>>>, NodeErrorKind> {
    if !program.holds_a_face_loop() {
        return Ok(Vec::new());
    }
    let held = |li: usize| program.loops.get(li).and_then(|lp| lp.of_face());
    let refused = |li: usize, of: &FaceLoop| {
        let (loop_, of) = (program_index(li), of.kind());
        move |fault| NodeErrorKind::FaceLoop(FaceLoopRefusal { loop_, of, fault })
    };
    let Some(VarDef::Pose(PoseDef::FaceChart { face, .. })) = doc.var(on).map(crate::Var::def)
    else {
        let first = (0..program.loops.len()).find_map(|li| Some(refused(li, held(li)?)));
        let Some(refuse) = first else {
            unreachable!("the program holds a loop of a face")
        };
        return Err(refuse(FaceLoopFault::NotOnAFace));
    };
    let drawn = DrawnOnFace::read(doc, seats, *face, env)?;
    let read = drawn.lane(sketch, band)?;
    (0..program.loops.len())
        .map(|li| {
            let Some(of) = held(li) else {
                return Ok(None);
            };
            let refuse = refused(li, of);
            let at = match drawn.loop_of(doc, env, (li, of))? {
                Ok(at) => at,
                Err(NoLoop::Fault(fault)) => return Err(refuse(fault)),
                Err(NoLoop::Tied(tied)) => return Err(tied),
            };
            let step = (program.ids.get(li).and_then(|ids| ids.first()))
                .copied()
                .unwrap_or_else(|| {
                    unreachable!("a profile that evaluates is in a document, which minted its ids")
                });
            read.steps(at, step).map(Some).map_err(refuse)
        })
        .collect()
}

/// **Which loop of the face `program` is drawn on the edge `edge` selects
/// lies on**, by the rule that a hole held by that edge is read by
/// ([`hole_of`]), and whether an entry of `program` holds it.
///
/// # Errors
///
/// [`LoopAtEdgeError::NoOneLoop`] and [`LoopAtEdgeError::Tied`] where the
/// edge is on the face and picks out no one loop of it, and
/// [`LoopAtEdgeError::Read`], what the read of the face or of the edge
/// refuses. A held entry whose own read refuses holds no loop.
pub(in crate::eval) fn loop_at_edge<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    seats: &Seats<'_, T>,
    program: &ProfileProgram,
    edge: VarId,
    env: &VarEnv<T>,
) -> Result<LoopAtEdge<VarId>, LoopAtEdgeError> {
    let read = |error| LoopAtEdgeError::Read(Box::new(error));
    let frame = program.on.as_ref().and_then(|on| doc.var(on.frame));
    let Some(VarDef::Pose(PoseDef::FaceChart { face, .. })) = frame.map(crate::Var::def) else {
        return Ok(LoopAtEdge::NotOnTheFace);
    };
    let on = DrawnOnFace::read(doc, seats, *face, env).map_err(read)?;
    let slot = OperandSlot::HoleEdge(program.loops.len());
    let left = match on.left_of(doc, (slot, edge), env).map_err(read)? {
        Ok(left) if on.may_hold(&left) => left,
        Ok(_) | Err(FaceLoopFault::OtherBody) => return Ok(LoopAtEdge::NotOnTheFace),
        Err(fault) => return Err(LoopAtEdgeError::NoOneLoop(Box::new(fault))),
    };
    let (of, at) = match on.hole_by(&left) {
        Ok(at) => (FaceLoop::Hole { edge }, at),
        Err(NoLoop::Fault(FaceLoopFault::OnTheOutline)) => {
            (FaceLoop::Outline, outline_of(on.framed.body(), on.face))
        }
        Err(NoLoop::Fault(fault)) => return Err(LoopAtEdgeError::NoOneLoop(Box::new(fault))),
        Err(NoLoop::Tied(tied)) => return Err(LoopAtEdgeError::Tied(Box::new(tied))),
    };
    let held = (program.loops.iter().enumerate()).find(|(li, lp)| {
        lp.of_face()
            .is_some_and(|held| matches!(on.loop_of(doc, env, (*li, held)), Ok(Ok(l)) if l == at))
    });
    Ok(match held {
        Some((li, _)) => LoopAtEdge::Held {
            loop_: program_index(li),
            of: of.kind(),
        },
        None => LoopAtEdge::Free(of),
    })
}

/// **The face a profile is drawn on**, as the frame's selection denotes it
/// at this evaluation.
struct DrawnOnFace<T: topo::AtRestPolicy> {
    /// Its selection.
    select: VarId,
    /// The read its body is selected off.
    read: VarId,
    framed: Framed<T>,
    /// Which of the read's bodies it is of.
    at: u32,
    face: FaceKey,
    /// Its body's names.
    table: Arc<NameTable>,
}

/// The loops of `face`, and which is its outline.
fn loops_of<T: topo::AtRestPolicy>(
    body: &topo::Body<T>,
    face: FaceKey,
) -> impl Iterator<Item = (topo::CycleLoop<'_, T>, LoopRole)> {
    (body.face(face).into_iter()).flat_map(|view| view.cycle_loops())
}

/// The outline of `face`.
fn outline_of<T: topo::AtRestPolicy>(body: &topo::Body<T>, face: FaceKey) -> LoopKey {
    loops_of(body, face)
        .find(|(_, role)| *role == LoopRole::Outer)
        .map_or_else(
            || unreachable!("a face of a body at rest has an outline"),
            |(l, _)| l.key(),
        )
}

/// **The hole that all that is left of one edge lies in** (N5).
fn hole_of<T: topo::AtRestPolicy>(
    body: &topo::Body<T>,
    face: FaceKey,
    left: &Left,
) -> Result<LoopKey, FaceLoopFault> {
    let edges = &left.here;
    let mut found: BTreeSet<LoopKey> = BTreeSet::new();
    let mut on = BTreeSet::new();
    for (cycle, role) in loops_of(body, face) {
        let held: Vec<EdgeKey> = (cycle.sides().into_iter().map(|(_, e)| e))
            .filter(|e| edges.contains(e))
            .collect();
        if held.is_empty() {
            continue;
        }
        let all = !left.elsewhere && edges.iter().all(|e| held.contains(e));
        if role == LoopRole::Outer && all {
            return Err(FaceLoopFault::OnTheOutline);
        }
        found.insert(cycle.key());
        on.extend(held);
    }
    let mut loops = found.iter();
    match (loops.next(), loops.next()) {
        (None, _) => Err(FaceLoopFault::NotOnTheFace),
        (Some(_), Some(_)) => Err(FaceLoopFault::SeveralLoops { loops: found.len() }),
        (Some(_), None) if left.elsewhere || on != *edges => Err(FaceLoopFault::PartlyOff),
        (Some(&one), None) => Ok(one),
    }
}

/// All that is left of the edge a hole is selected by, on the face's body.
struct Left {
    here: BTreeSet<EdgeKey>,
    /// Whether some of it is on another body that the read holds.
    elsewhere: bool,
}

/// [`Left`], and what the edge's name says by itself.
struct LeftBy {
    left: Left,
    /// The edges of the face's body that have the name; `None` where no
    /// edge has it any more.
    named: Option<BTreeSet<EdgeKey>>,
    /// Whether some of the edge has no record, so that `left` is not all.
    unfollowed: bool,
    /// The refusal of the name as one edge, where it is a tie.
    tied: Option<NodeErrorKind>,
}

/// Why an edge picks out no one hole.
enum NoLoop {
    Fault(FaceLoopFault),
    /// Its name is a tie whose places are not all in one loop: the
    /// selection's own refusal.
    Tied(NodeErrorKind),
}

impl<T: topo::AtRestPolicy + crate::mate::SolveScalar> DrawnOnFace<T> {
    fn read(
        doc: &crate::doc::Doc<ProfileProgram>,
        seats: &Seats<'_, T>,
        select: VarId,
        env: &VarEnv<T>,
    ) -> Result<Self, NodeErrorKind> {
        let slot = OperandSlot::Frame;
        let view = seats.view(slot);
        let projected = super::project_selection(doc, slot, select, &view, env)?;
        let results = projected.as_ref().unwrap_or(&view);
        let (node, ent) = select_one(doc, results, slot, select, env)?;
        let framed = read_body(results, node)?;
        let Some(face) = names::EntityKey::face(ent.key) else {
            unreachable!("a face's chart is read off a face alone")
        };
        let Some(selection) = doc.selection(select) else {
            unreachable!("a face read as one entity is a selection")
        };
        let member = super::selection_member(doc, slot, selection, env)?;
        let read = doc.selected_body(selection).read;
        let at = (node, super::port_of(doc, read, node));
        Ok(Self {
            select,
            read,
            table: super::selection_table(member.as_ref(), results, at)?,
            framed,
            at: ent.body,
            face,
        })
    }

    /// The face as the sketch in the frame `sketch` sees it.
    fn lane(&self, sketch: &Frame<T>, band: Band) -> Result<Read<'_, T>, NodeErrorKind> {
        let body = self.framed.body();
        let map = (sketch.relative(self.framed.frame()))
            .map_err(NodeErrorKind::Motion)?
            .unwrap_or_else(geom_core::RigidMotion::identity);
        Ok(Read {
            body,
            read: self.read,
            face: self.face,
            band,
            map,
            cited: Cited::read(body, self.face, self.at, &self.table),
        })
    }

    /// The loop of the face that `of`, held as written loop `li`, is.
    ///
    /// # Errors
    ///
    /// [`Self::left_of`]'s, of a hole's edge. The inner refusal is why the
    /// edge picks out no one hole.
    fn loop_of(
        &self,
        doc: &crate::doc::Doc<ProfileProgram>,
        env: &VarEnv<T>,
        (li, of): (usize, &FaceLoop),
    ) -> Result<Result<LoopKey, NoLoop>, NodeErrorKind> {
        let edge = match of {
            FaceLoop::Outline => return Ok(Ok(outline_of(self.framed.body(), self.face))),
            FaceLoop::Hole { edge } => *edge,
        };
        let left = self.left_of(doc, (OperandSlot::HoleEdge(li), edge), env)?;
        Ok(left
            .map_err(NoLoop::Fault)
            .and_then(|left| self.hole_by(&left)))
    }

    /// The hole that `by`, all that is left of an edge, lies in. **Each place
    /// of a tie is some of the edge**, so a tie whose places are all in one
    /// hole picks it out: which hole is asked, and not which edge.
    fn hole_by(&self, by: &LeftBy) -> Result<LoopKey, NoLoop> {
        if by.unfollowed {
            return Err(NoLoop::Fault(FaceLoopFault::Unfollowed));
        }
        let found = hole_of(self.framed.body(), self.face, &by.left);
        found.map_err(|fault| match (&fault, &by.tied) {
            (FaceLoopFault::SeveralLoops { .. } | FaceLoopFault::PartlyOff, Some(tied)) => {
                NoLoop::Tied(tied.clone())
            }
            _ => NoLoop::Fault(fault),
        })
    }

    /// Whether the edge that `by` is read of is an edge of the face: one
    /// that has its name is, or, where none has it, some of it may be.
    fn may_hold(&self, by: &LeftBy) -> bool {
        let edges = by.named.as_ref().unwrap_or(&by.left.here);
        (by.named.is_none() && by.unfollowed)
            || loops_of(self.framed.body(), self.face)
                .flat_map(|(cycle, _)| cycle.sides())
                .any(|(_, edge)| edges.contains(&edge))
    }

    /// **What is left of the edge that `edge` selects** (N5): every edge
    /// that holds a stretch of it.
    ///
    /// # Errors
    ///
    /// The ladder's for a name of which nothing is left. The inner refusal
    /// is [`FaceLoopFault::OtherBody`].
    fn left_of(
        &self,
        doc: &crate::doc::Doc<ProfileProgram>,
        (slot, edge): (OperandSlot, VarId),
        env: &VarEnv<T>,
    ) -> Result<Result<LeftBy, FaceLoopFault>, NodeErrorKind> {
        if !super::pose::one_body(doc, env, slot, self.select, edge)? {
            return Ok(Err(FaceLoopFault::OtherBody));
        }
        let Some(select) = doc.selection(edge) else {
            return Err(NodeErrorKind::UnresolvedRead { slot, var: edge });
        };
        let [name] = select.names.as_slice() else {
            unreachable!("a singleton selection holds one name (`Select::fault`)")
        };
        let as_one = || {
            let refuse = |error| NodeErrorKind::SelectResolve {
                slot,
                var: edge,
                reference: 0,
                error,
            };
            ladder::resolve_key::<EdgeKey, _>(name, doc, self.read, &self.table, refuse)
        };
        let Some(left) = self.table.all_left_of(name) else {
            return match as_one() {
                Err(gone) => Err(gone),
                Ok(_) => unreachable!("a name that resolves has a row"),
            };
        };
        let here = |edges: &[names::EntityRef]| -> BTreeSet<EdgeKey> {
            (edges.iter().filter(|e| e.body == self.at))
                .filter_map(|e| names::EntityKey::edge(e.key))
                .collect()
        };
        Ok(Ok(LeftBy {
            named: (!left.named.is_empty()).then(|| here(&left.named)),
            left: Left {
                here: here(&left.edges),
                elsewhere: left.edges.iter().any(|e| e.body != self.at),
            },
            unfollowed: left.unfollowed,
            tied: (left.named.len() > 1).then(as_one).and_then(Result::err),
        }))
    }
}

/// The face, read at the lane.
struct Read<'a, T: geom_core::Real> {
    body: &'a topo::Body<T>,
    /// The read the body is of.
    read: VarId,
    face: FaceKey,
    band: Band,
    /// The body's coordinates into the sketch's.
    map: geom_core::RigidMotion<T>,
    cited: Cited,
}

/// One side of a loop, in its walk's order.
struct Side<T: geom_core::Real> {
    edge: EdgeKey,
    /// Where it starts.
    start: Point2<T>,
    /// The joint it leaves; none where the loop is one closed edge.
    joint: Option<LoopJointKind>,
    curve: Carrier<T>,
}

/// A side's carrier, in the sketch's plane, and the way it is walked.
enum Carrier<T: geom_core::Real> {
    Line,
    Circle {
        c: Point2<T>,
        radius: T,
        winding: ArcSweep,
    },
    Ellipse {
        c: Point2<T>,
        /// Along the major semi-axis.
        along: Vec2<T>,
        major: T,
        minor: T,
        winding: ArcSweep,
    },
}

impl<T: topo::AtRestPolicy + Decide> Read<'_, T> {
    /// The loop `at` as steps, each side said with `step`'s id.
    fn steps(&self, at: LoopKey, step: crate::StepId) -> Result<FaceLoopSteps<T>, FaceLoopFault> {
        let mut sides = self.sides(at)?;
        let lines = |sides: &[Side<T>]| -> Vec<&NameRef> {
            sides.iter().map(|s| &self.cited.of(s.edge).edge).collect()
        };
        let round = lines(&sides);
        let n = sides.len();
        let first = (0..n)
            .filter(|&i| sides[i].joint != Some(LoopJointKind::Cusp))
            .min_by(|&a, &b| {
                let from = |i: usize| (0..n).map(move |k| (i + k) % n);
                (from(a).map(|k| round[k])).cmp(from(b).map(|k| round[k]))
            })
            .ok_or(FaceLoopFault::AllCusps)?;
        sides.rotate_left(first);
        let said = |k: usize| {
            let side = self.cited.of(sides[k].edge);
            let before = self.cited.of(sides[(k + n - 1) % n].edge);
            let edge = |edge: &NameRef| ProfileEdgeRef::Edge {
                step,
                edge: edge.clone(),
            };
            FaceSide {
                edge: edge(&side.edge),
                corner: ProfileVertexRef::Between {
                    step,
                    from: before.line.clone(),
                    to: side.line.clone(),
                },
                of: side.of.iter().map(edge).collect(),
            }
        };
        if let [side] = sides.as_slice()
            && side.joint.is_none()
        {
            let whole = match side.curve {
                Carrier::Circle { c, radius, .. } => Step::Circle { centre: c, radius },
                Carrier::Ellipse {
                    c,
                    along,
                    major,
                    minor,
                    ..
                } => Step::Ellipse {
                    centre: c,
                    along,
                    a: major,
                    b: minor,
                },
                Carrier::Line => unreachable!("a straight edge meets itself nowhere"),
            };
            return Ok(FaceLoopSteps {
                steps: vec![whole],
                sides: vec![Some(said(0))],
            });
        }
        let mut out = FaceLoopSteps {
            steps: vec![Step::Start(sides[0].start)],
            sides: vec![None],
        };
        for (k, side) in sides.iter().enumerate() {
            let declared = match side.joint {
                _ if k == 0 => None,
                Some(LoopJointKind::Tangent) => Some(Step::Tangent),
                Some(LoopJointKind::Cusp) => Some(Step::Cusp),
                Some(LoopJointKind::Corner) | None => None,
            };
            if let Some(declared) = declared {
                out.steps.push(declared);
                out.sides.push(None);
            }
            let target = match sides.get(k + 1) {
                Some(next) => Target::Point(next.start),
                None if sides[0].joint == Some(LoopJointKind::Tangent) => Target::StartArriving,
                None => Target::Start,
            };
            out.steps.push(match side.curve {
                Carrier::Line => Step::LineTo(target),
                Carrier::Circle { c, winding, .. } => {
                    Step::ArcTo(ArcData::Center { c, winding, target })
                }
                Carrier::Ellipse {
                    c,
                    along,
                    major,
                    minor,
                    winding,
                } => Step::EllipseTo {
                    c,
                    along,
                    factor: major / minor,
                    winding,
                    target,
                },
            });
            out.sides.push(Some(said(k)));
        }
        Ok(out)
    }

    /// The sides of the loop `at`, in its walk's order.
    fn sides(&self, at: LoopKey) -> Result<Vec<Side<T>>, FaceLoopFault> {
        let Some((cycle, _)) = loops_of(self.body, self.face).find(|(l, _)| l.key() == at) else {
            unreachable!("the loop was read off the face")
        };
        // One closed edge meets itself, at no joint that a profile has.
        let whole = cycle.sides();
        let walk: Vec<(EdgeKey, topo::VertexKey, Option<LoopJointKind>)> = match whole.as_slice() {
            &[(start, edge)] => vec![(edge, start, None)],
            _ => topo::one_loop_joints(self.body, self.face, at, self.band)
                .map_err(|why| self.no_joint(why))?
                .map_or_else(
                    || unreachable!("the loop was read off the face"),
                    |read| {
                        (read.joints.into_iter())
                            .map(|j| (j.leaving, j.vertex, Some(j.kind)))
                            .collect()
                    },
                ),
        };
        walk.into_iter()
            .map(|(edge, start, joint)| {
                let start = topo::readback::vertex_point(self.body, start)
                    .map_err(FaceLoopFault::Unread)?;
                Ok(Side {
                    edge,
                    start: self.point(start),
                    joint,
                    curve: self.carrier(at, edge)?,
                })
            })
            .collect()
    }

    /// The refusal of a joint, its corner said by its sides' names.
    fn no_joint(&self, why: topo::LoopJointRefusal) -> FaceLoopFault {
        let Some((arriving, leaving)) = why.between() else {
            unreachable!("the loop was read off the face, yet {why}")
        };
        FaceLoopFault::Joint {
            read: self.read,
            between: [arriving, leaving].map(|e| self.cited.of(e).name.clone()),
            why: Box::new(why),
        }
    }

    fn point(&self, p: Point3<T>) -> Point2<T> {
        let p = self.map.transform_point(p);
        Point2::new(p.x, p.y)
    }

    /// The carrier of `edge`, a side of the loop `at`. Its numbers are the
    /// carrier's own, which the body was certified on.
    fn carrier(&self, at: LoopKey, edge: EdgeKey) -> Result<Carrier<T>, FaceLoopFault> {
        use topo::Curve3;
        let kind =
            topo::readback::edge_carrier_kind(self.body, edge).map_err(FaceLoopFault::Unread)?;
        if kind == geom::CurveKind::Line {
            return Ok(Carrier::Line);
        }
        let Some(curve) = self.body.edge(edge).and_then(|e| e.certified()) else {
            return Err(FaceLoopFault::Unread(
                topo::readback::ReadbackError::NoCarrier,
            ));
        };
        let pose = |edge| topo::readback::edge_pose(self.body, edge).map_err(FaceLoopFault::Unread);
        Ok(match curve.carrier() {
            Curve3::Circle(circle) => {
                let pose = pose(edge)?;
                Carrier::Circle {
                    c: self.point(pose.origin),
                    radius: circle.radius(),
                    winding: self.winding(at, edge, pose.axis)?,
                }
            }
            curve @ Curve3::Ellipse(_) => {
                let pose = pose(edge)?;
                let Some(frame) = curve.major_frame() else {
                    unreachable!("an ellipse has a major frame")
                };
                let along = self.map.transform_vec(frame.major_dir);
                Carrier::Ellipse {
                    c: self.point(pose.origin),
                    along: Vec2::new(along.x, along.y),
                    major: frame.major,
                    minor: frame.minor,
                    winding: self.winding(at, edge, pose.axis)?,
                }
            }
            Curve3::Line(_) | Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_) => {
                return Err(FaceLoopFault::Curve { kind });
            }
        })
    }

    /// **The way the loop `at` walks `edge` about its carrier's `axis`**, as
    /// the sketch sees it: with the edge's own direction or against it, and
    /// the axis toward the sketch's normal or away.
    fn winding(
        &self,
        at: LoopKey,
        edge: EdgeKey,
        axis: Vec3<T>,
    ) -> Result<ArcSweep, FaceLoopFault> {
        let plus = self.body.get_edge(edge).map(|e| e.he_plus);
        let with = plus
            .and_then(|he| self.body.get_half_edge(he))
            .is_some_and(|he| he.parent_loop == at);
        // The curve is in the sketch's plane, so its axis is the plane's
        // normal or that reversed: only the sign is read.
        let up = geom_core::k_stats::decide(
            FaceLoopRead::Winding,
            Margin::sign_of(self.map.transform_vec(axis).z),
            Band::enclosure_sign(),
        )
        .map_err(|e| FaceLoopFault::Winding(e.erased()))?
            != Sign::Negative;
        Ok(if up == with {
            ArcSweep::Ccw
        } else {
            ArcSweep::Cw
        })
    }
}

/// **How each edge of the face is cited** (N1, "a face's own loop"; N2).
struct Cited(BTreeMap<EdgeKey, CitedEdge>);

/// One edge of the face, as what is swept from it is named.
struct CitedEdge {
    /// Its line, which a corner cites.
    line: NameRef,
    /// What the side is cited as: its line, or its whole name, ends and
    /// all, where the face holds more of that line.
    edge: NameRef,
    /// What a wall over it is named by ([`FaceSide::of`]).
    of: Vec<NameRef>,
    /// Its name.
    name: NameRef,
}

impl Cited {
    /// The edges of `face`, read off `table`.
    fn read<T: topo::AtRestPolicy + Decide>(
        body: &topo::Body<T>,
        face: FaceKey,
        at: u32,
        table: &NameTable,
    ) -> Self {
        let edges: BTreeSet<EdgeKey> = (body.face(face).into_iter())
            .flat_map(|view| view.cycle_loops())
            .flat_map(|(l, _)| l.sides())
            .map(|(_, edge)| edge)
            .collect();
        let named = |edge: EdgeKey| {
            let ent = names::EntityRef {
                body: at,
                key: names::EntityKey::Edge(edge),
            };
            let Some(name) = table.name_ref_of(&ent) else {
                unreachable!("a finished table names every edge of its body (N4)")
            };
            name.clone()
        };
        let read: Vec<(EdgeKey, NameRef, NameRef, Vec<NameRef>)> = edges
            .into_iter()
            .map(|edge| {
                let name = &named(edge);
                let line = names::side_line(name);
                let of = names::lines_of_side(&line);
                (edge, name.clone(), line, of)
            })
            .collect();
        // How many edges of the face hold some of each line.
        let mut held: BTreeMap<NameRef, usize> = BTreeMap::new();
        for (_, _, line, of) in &read {
            let once: BTreeSet<&NameRef> = of.iter().chain([line]).collect();
            for line in once {
                *held.entry(line.clone()).or_default() += 1;
            }
        }
        Self(
            (read.into_iter())
                .map(|(edge, name, line, of)| {
                    let more = of.iter().chain([&line]).any(|l| held[l] > 1);
                    let (cited, of) = if more {
                        (name.clone(), vec![name.clone()])
                    } else {
                        (line.clone(), of)
                    };
                    let cited = CitedEdge {
                        line,
                        edge: cited,
                        of,
                        name,
                    };
                    (edge, cited)
                })
                .collect(),
        )
    }

    fn of(&self, edge: EdgeKey) -> &CitedEdge {
        &self.0[&edge]
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::collections::BTreeSet;

    use geom_core::Tol;
    use topo::{EdgeKey, LoopRole};

    use super::{Left, hole_of, loops_of};
    use crate::face_loop::FaceLoopFault;

    /// **A hole is what all that is left of one edge lies in** (N5): one
    /// stretch or two of one hole find it, and stretches in two holes, on
    /// the outline as well, off the face or on another body refuse. No
    /// operation is known to part one hole of a face in two, or to put a
    /// stretch of an edge of it on another body of one read, so the
    /// stretches are given here and not made by a document.
    #[test]
    fn a_hole_is_the_one_loop_that_holds_all_that_is_left() {
        let body = topo::test_support::holed_block::<f64>(6.0, &[1.5, 4.5], Tol::witness());
        let face = (body.faces().map(|(key, _)| key))
            .find(|&key| body.face(key).unwrap().cycle_loops().count() == 3)
            .expect("a face with two holes");
        let edges = |role| {
            (loops_of(&body, face).filter(move |(_, r)| *r == role))
                .map(|(l, _)| (l.key(), l.sides().into_iter().map(|(_, e)| e).collect()))
                .collect::<Vec<(_, Vec<EdgeKey>)>>()
        };
        let rim = edges(LoopRole::Outer).remove(0).1;
        let holes = [0, 1].map(|i| edges(LoopRole::Ring(i)).remove(0));
        let [(one, a), (_, b)] = &holes;
        let off = (body.edges().map(|(key, _)| key))
            .find(|e| !rim.contains(e) && !a.contains(e) && !b.contains(e))
            .expect("an edge off the face");
        let of = |here: &[EdgeKey], elsewhere| {
            hole_of(
                &body,
                face,
                &Left {
                    here: here.iter().copied().collect::<BTreeSet<_>>(),
                    elsewhere,
                },
            )
        };
        assert_eq!(of(&[a[0]], false), Ok(*one));
        assert_eq!(of(&[a[0], a[2]], false), Ok(*one));
        let two = Err(FaceLoopFault::SeveralLoops { loops: 2 });
        assert_eq!(of(&[a[0], b[0]], false), two);
        assert_eq!(of(&[a[0], rim[0]], false), two);
        assert_eq!(of(&[a[0], off], false), Err(FaceLoopFault::PartlyOff));
        assert_eq!(of(&[a[0]], true), Err(FaceLoopFault::PartlyOff));
        assert_eq!(of(&[rim[0]], false), Err(FaceLoopFault::OnTheOutline));
        assert_eq!(of(&[off], false), Err(FaceLoopFault::NotOnTheFace));
        assert_eq!(of(&[], true), Err(FaceLoopFault::NotOnTheFace));
    }
}
