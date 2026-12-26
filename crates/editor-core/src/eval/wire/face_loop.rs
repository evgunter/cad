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
//! what the loop is made of.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::{Band, Decide, Margin, Point2, Point3, Sign, Vec2, Vec3};
use profile::{ArcData, ArcSweep, Step, Target};
use topo::{EdgeKey, FaceKey, LoopJointKind, LoopKey, LoopRole};

use super::{Seats, ladder, read_body, select_one};
use crate::eval::{Frame, NodeErrorKind};
use crate::expr::VarEnv;
use crate::face_loop::{
    FaceLoopFault, FaceLoopRead, FaceLoopRefusal, FaceLoopSteps, FaceSide, LoopAtEdge,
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
    let refuse = |li: usize, of: &FaceLoop, fault| {
        NodeErrorKind::FaceLoop(FaceLoopRefusal {
            loop_: program_index(li),
            of: of.kind(),
            fault,
        })
    };
    let held = |li: usize| program.loops.get(li).and_then(|lp| lp.of_face());
    let Some(VarDef::Pose(PoseDef::FaceChart { face, .. })) = doc.var(on).map(crate::Var::def)
    else {
        let first = (0..program.loops.len()).find_map(|li| Some((li, held(li)?)));
        let Some((li, of)) = first else {
            unreachable!("the program holds a loop of a face")
        };
        return Err(refuse(li, of, FaceLoopFault::NotOnAFace));
    };
    let on = TheFace::read(doc, seats, *face, env)?;
    let map = sketch
        .relative(on.framed.frame())
        .map_err(NodeErrorKind::Motion)?
        .unwrap_or_else(geom_core::RigidMotion::identity);
    let face = Read {
        on: &on,
        body: on.framed.body(),
        band,
        map,
        cited: Cited::read(on.framed.body(), on.key, on.body, &on.table)?,
    };
    (0..program.loops.len())
        .map(|li| {
            let Some(of) = held(li) else {
                return Ok(None);
            };
            let refuse = |fault| refuse(li, of, fault);
            let at = on.loop_of(doc, env, (li, of))?.map_err(refuse)?;
            let step = (program.ids.get(li).and_then(|ids| ids.first()))
                .copied()
                .unwrap_or_else(|| {
                    unreachable!("a profile that evaluates is in a document, which minted its ids")
                });
            face.steps(at, step).map(Some).map_err(refuse)
        })
        .collect()
}

/// **Which loop of the face `program` is drawn on the edge `edge` selects
/// lies on**, by the rule that a hole held by that edge is read by
/// ([`TheFace::hole_of`]), and whether an entry of `program` holds it.
///
/// # Errors
///
/// [`NodeErrorKind::FaceLoop`], as the loop after `program`'s last, where
/// the edge is on the face and picks out no one loop of it; and what the
/// read of the face or of the edge refuses. A held entry whose own read
/// refuses holds no loop.
pub(in crate::eval) fn loop_at_edge<T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    seats: &Seats<'_, T>,
    program: &ProfileProgram,
    edge: VarId,
    env: &VarEnv<T>,
) -> Result<LoopAtEdge<VarId>, NodeErrorKind> {
    let frame = program.on.as_ref().and_then(|on| doc.var(on.frame));
    let Some(VarDef::Pose(PoseDef::FaceChart { face, .. })) = frame.map(crate::Var::def) else {
        return Ok(LoopAtEdge::NotOnTheFace);
    };
    let on = TheFace::read(doc, seats, *face, env)?;
    let next = program.loops.len();
    let hole = FaceLoop::Hole { edge };
    let (of, at) = match on.loop_of(doc, env, (next, &hole))? {
        Ok(at) => (hole, at),
        Err(FaceLoopFault::OnTheOutline) => (FaceLoop::Outline, on.outline()),
        Err(FaceLoopFault::NotOnTheFace | FaceLoopFault::OtherBody) => {
            return Ok(LoopAtEdge::NotOnTheFace);
        }
        Err(fault) => {
            return Err(NodeErrorKind::FaceLoop(FaceLoopRefusal {
                loop_: program_index(next),
                of: hole.kind(),
                fault,
            }));
        }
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

/// **The face a profile is drawn on**, read off its body.
struct TheFace<T: topo::AtRestPolicy + Decide> {
    /// The face's selection, which the chart is read off.
    chart: VarId,
    /// The body variable that selection reads.
    read: VarId,
    framed: crate::eval::Framed<T>,
    /// Which of its operation's bodies it is.
    body: u32,
    key: FaceKey,
    table: Arc<NameTable>,
}

impl<T: topo::AtRestPolicy + Decide> TheFace<T> {
    /// The face `chart` selects.
    ///
    /// # Errors
    ///
    /// What the selection's read refuses.
    fn read(
        doc: &crate::doc::Doc<ProfileProgram>,
        seats: &Seats<'_, T>,
        chart: VarId,
        env: &VarEnv<T>,
    ) -> Result<Self, NodeErrorKind> {
        let slot = OperandSlot::Frame;
        let view = seats.view(slot);
        let projected = super::project_selection(doc, slot, chart, &view, env)?;
        let results = projected.as_ref().unwrap_or(&view);
        let (node, ent) = select_one(doc, results, slot, chart, env)?;
        let framed = read_body(results, node)?;
        let Some(key) = names::EntityKey::face(ent.key) else {
            unreachable!("a face's chart is read off a face alone")
        };
        let Some(select) = doc.selection(chart) else {
            unreachable!("a face read as one entity is a selection")
        };
        let member = super::selection_member(doc, slot, select, env)?;
        let port = super::port_of(doc, select.body.read, node);
        Ok(Self {
            chart,
            read: doc.selected_body(select).read,
            framed,
            body: ent.body,
            key,
            table: super::selection_table(member.as_ref(), results, (node, port))?,
        })
    }

    /// The loop of the face that `of`, held as written loop `li`, is.
    ///
    /// # Errors
    ///
    /// What the read of a hole's edge refuses. The inner refusal is why the
    /// edge picks out no one hole.
    fn loop_of(
        &self,
        doc: &crate::doc::Doc<ProfileProgram>,
        env: &VarEnv<T>,
        (li, of): (usize, &FaceLoop),
    ) -> Result<Result<LoopKey, FaceLoopFault>, NodeErrorKind> {
        let edge = match of {
            FaceLoop::Outline => return Ok(Ok(self.outline())),
            FaceLoop::Hole { edge } => *edge,
        };
        let seat = OperandSlot::HoleEdge(li);
        if !super::pose::one_body(doc, env, seat, self.chart, edge)? {
            return Ok(Err(FaceLoopFault::OtherBody));
        }
        let left = left_of(doc, (seat, edge), self.read, &self.table)?;
        Ok(left.and_then(|left| {
            let edges = (left.into_iter())
                .filter(|e| e.body == self.body)
                .filter_map(|e| names::EntityKey::edge(e.key))
                .collect::<BTreeSet<_>>();
            self.hole_of(&edges)
        }))
    }

    fn loops(&self) -> impl Iterator<Item = (topo::CycleLoop<'_, T>, LoopRole)> {
        (self.framed.body().face(self.key).into_iter()).flat_map(|view| view.cycle_loops())
    }

    fn outline(&self) -> LoopKey {
        self.loops()
            .find(|(_, role)| *role == LoopRole::Outer)
            .map_or_else(
                || unreachable!("a face of a body at rest has an outline"),
                |(l, _)| l.key(),
            )
    }

    /// **The hole that `edges`, all that is left of one edge, lie in**
    /// (N5).
    fn hole_of(&self, edges: &BTreeSet<EdgeKey>) -> Result<LoopKey, FaceLoopFault> {
        let mut found: BTreeSet<LoopKey> = BTreeSet::new();
        let mut on = BTreeSet::new();
        for (cycle, role) in self.loops() {
            let held: Vec<EdgeKey> = (cycle.sides().into_iter().map(|(_, e)| e))
                .filter(|e| edges.contains(e))
                .collect();
            if held.is_empty() {
                continue;
            }
            if role == LoopRole::Outer && edges.iter().all(|e| held.contains(e)) {
                return Err(FaceLoopFault::OnTheOutline);
            }
            found.insert(cycle.key());
            on.extend(held);
        }
        let mut loops = found.iter();
        match (loops.next(), loops.next()) {
            (None, _) => Err(FaceLoopFault::NotOnTheFace),
            (Some(_), Some(_)) => Err(FaceLoopFault::SeveralLoops { loops: found.len() }),
            (Some(_), None) if on != *edges => Err(FaceLoopFault::PartlyOff),
            (Some(&one), None) => Ok(one),
        }
    }
}

/// **What is left of the edge `edge` selects**, by `table`, that of the
/// body `read` (N5): every edge that holds a stretch of it.
///
/// # Errors
///
/// The ladder's for a name that is a tie, or of which nothing is left. The
/// inner refusal is [`FaceLoopFault::Unfollowed`].
fn left_of(
    doc: &crate::doc::Doc<ProfileProgram>,
    (slot, edge): (OperandSlot, VarId),
    read: VarId,
    table: &NameTable,
) -> Result<Result<Vec<names::EntityRef>, FaceLoopFault>, NodeErrorKind> {
    let Some(select) = doc.selection(edge) else {
        return Err(NodeErrorKind::UnresolvedRead { slot, var: edge });
    };
    let [name] = select.names.as_slice() else {
        unreachable!("a singleton selection holds one name (`Select::fault`)")
    };
    if let Some(left) = table.all_left_of(name) {
        return Ok(if left.unfollowed {
            Err(FaceLoopFault::Unfollowed)
        } else {
            Ok(left.edges)
        });
    }
    let refuse = |error| NodeErrorKind::SelectResolve {
        slot,
        var: edge,
        reference: 0,
        error,
    };
    ladder::resolve_key::<EdgeKey, _>(name, doc, read, table, refuse).map(|(body, key)| {
        Ok(vec![names::EntityRef {
            body,
            key: names::EntityKey::Edge(key),
        }])
    })
}

/// The face, read at the lane.
struct Read<'a, T: topo::AtRestPolicy + Decide> {
    on: &'a TheFace<T>,
    body: &'a topo::Body<T>,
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
            steps: vec![Step::At(sides[0].start)],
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
        let Some((cycle, _)) = self.on.loops().find(|(l, _)| l.key() == at) else {
            unreachable!("the loop was read off the face")
        };
        // One closed edge meets itself, at no joint that a profile has.
        let whole = cycle.sides();
        let walk: Vec<(EdgeKey, topo::VertexKey, Option<LoopJointKind>)> = match whole.as_slice() {
            &[(start, edge)] => vec![(edge, start, None)],
            _ => topo::one_loop_joints(self.body, self.on.key, at, self.band)
                .map_err(FaceLoopFault::Joint)?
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
}

impl Cited {
    /// The edges of `face`, read off `table` with the mark of the placed
    /// part on each name of one (N1), as an operation that continues the
    /// body spells it.
    fn read<T: topo::AtRestPolicy + Decide>(
        body: &topo::Body<T>,
        face: FaceKey,
        at: u32,
        table: &Arc<NameTable>,
    ) -> Result<Self, NodeErrorKind> {
        let table = names::continued_table(table).map_err(NodeErrorKind::Naming)?;
        let edges: BTreeSet<EdgeKey> = (body.face(face).into_iter())
            .flat_map(|view| view.cycle_loops())
            .flat_map(|(l, _)| l.sides())
            .map(|(_, edge)| edge)
            .collect();
        let read: Vec<(EdgeKey, NameRef, NameRef, Vec<NameRef>)> = edges
            .into_iter()
            .map(|edge| {
                let ent = names::EntityRef {
                    body: at,
                    key: names::EntityKey::Edge(edge),
                };
                let Some(name) = table.name_ref_of(&ent) else {
                    unreachable!("a finished table names every edge of its body (N4)")
                };
                let line = names::side_line(name);
                let of = names::joined_lines(&line).unwrap_or_else(|| vec![line.clone()]);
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
        Ok(Self(
            (read.into_iter())
                .map(|(edge, name, line, of)| {
                    let more = of.iter().chain([&line]).any(|l| held[l] > 1);
                    let cited = if more {
                        CitedEdge {
                            edge: name.clone(),
                            of: vec![name],
                            line,
                        }
                    } else {
                        CitedEdge {
                            edge: line.clone(),
                            of,
                            line,
                        }
                    };
                    (edge, cited)
                })
                .collect(),
        ))
    }

    fn of(&self, edge: EdgeKey) -> &CitedEdge {
        &self.0[&edge]
    }
}
