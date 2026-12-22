//! **One mate that says what a refused pair says** (DESIGN
//! `[placement.mates]`): two mates that fix an equation twice are
//! refused together, and often one mate says the whole of both. This
//! module finds that mate for the placement editor's held draft, which
//! offers it as one button (`crates/viewer/README.md`, *The placement
//! editor commits a placement's whole bundle*).
//!
//! # What is offered
//!
//! - an axis mate and a plane mate on faces square to that axis: a
//!   frame mate, each side the frame through its axis and a corner of
//!   its face;
//! - an axis mate and a point mate off that axis: the frame mate through
//!   the two picks of each side;
//! - a pair whose one mate holds what the other asks wherever it leaves
//!   the copy: that mate alone. It is a direction mate beside a mate
//!   along the same direction, or any mate beside a frame mate.
//!
//! # Only where it holds the copy where the two would
//!
//! An offer is judged before it is made ([`OneMate::find`]): the draft
//! with the mate in place is solved as its commit would be, and is
//! offered only where the copy so solved holds both mates asked for.
//! An axis and a plane leave the copy its spin about the axis, which a
//! frame mate fixes, so the frame is written at the turn the copy stands
//! at, and a spin the person drives is never replaced.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use editor_core::mate::seat::{self, Seat, written_constant};
use editor_core::pose::PoseValue;
use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
use pncad::document::{
    BodyRead, Dimension, Doc, EditError, Evaluation, Formula, Mate, MateFault, MateSense, Node,
    Operand, ProfileProgram, SolvedPoses, VarKind,
};
use pncad::geom_core::linalg::{Affine3, Point3, Vec3};
use pncad::geom_core::{Band, Real, Tol};
use pncad::tolerance::SESSION_BOX_EXTENT;

use crate::placement::{
    PlacementEditor, PlacementProposal, ValueFrom, offset_side, read_offset, written_side,
};
use crate::session::{Refusal, SessionOp};

/// **The one mate offered for a refused pair**, and the rows it stands
/// for.
#[derive(Debug, Clone, PartialEq)]
pub struct OneMate {
    /// The two rows refused together, in the editor's order.
    pub pair: [usize; 2],
    /// The mate that says both.
    pub says: Says,
}

/// **Which mate says both.**
#[derive(Debug, Clone, PartialEq)]
pub enum Says {
    /// A frame mate written in place of the two rows.
    Frame(Box<Mate<Formula>>),
    /// This row of the pair, the other struck out.
    Row(usize),
}

impl OneMate {
    /// **The offer's button**: the rows by the numbers the panel labels
    /// them with.
    #[must_use]
    pub fn label(&self) -> String {
        let [a, b] = self.pair.map(|row| row + 1);
        match self.says {
            Says::Frame(_) => format!("replace mates {a} and {b} with one frame mate"),
            Says::Row(kept) => format!("keep only mate {}", kept + 1),
        }
    }

    /// What the button does, said on hover.
    #[must_use]
    pub fn hover(&self) -> String {
        let [a, b] = self.pair.map(|row| row + 1);
        match self.says {
            Says::Frame(_) => format!(
                "one frame mate holds the copy where mates {a} and {b} together ask it to be, \
                 and fixes its turn as well"
            ),
            Says::Row(kept) => {
                let kept = kept + 1;
                let struck = if kept == a { b } else { a };
                format!(
                    "mate {kept} already holds what mate {struck} asks: strikes out mate {struck}"
                )
            }
        }
    }

    /// **The offer taken**: the rows it stands for struck out and its
    /// mate put in, one draft state, so the editor's next offer commits
    /// it as one step.
    pub fn put(&self, doc: &Doc<ProfileProgram>, tool: &mut PlacementEditor) {
        for row in self.pair {
            if self.says != Says::Row(row) {
                tool.strike(row, true);
            }
        }
        if let Says::Frame(mate) = &self.says {
            tool.add_written(doc, mate);
        }
    }

    /// **The one mate for `tool`'s held draft**, against the landed pair
    /// `doc`, `ev`: `None` where the draft is not held as overconstrained
    /// over exactly two mates, where no one mate says both, or where the
    /// copy solved on it does not stand as the two ask. `solve` is the
    /// door's judgement of a change: where its scratch solve stands the
    /// placement's copy, `None` for a change it refuses or that writes
    /// nothing.
    #[must_use]
    pub fn find(
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        tol: Tol,
        tool: &PlacementEditor,
        solve: impl FnOnce(&SessionOp) -> Option<Affine3<f64>>,
    ) -> Option<Self> {
        if !overconstrained(tool.pending()?) {
            return None;
        }
        let live: Vec<usize> = (0..tool.rows().len())
            .filter(|&row| !tool.rows()[row].struck() && !tool.incomplete(row))
            .collect();
        let pair: [usize; 2] = live.try_into().ok()?;
        let band = Band::linear(tol).ok()?;
        let proposal = tool.proposal(doc, ev, tol).ok()?;
        let [first, second] = &proposal.mates[..] else {
            return None;
        };
        let asked = [first, second].map(|proposed| &proposed.mate);
        let seated = asked.map(|mate| Asked::read(doc, ev, tol, &proposal, mate));
        let [Some(a), Some(b)] = &seated else {
            return None;
        };
        let kinds = pair.map(|row| tool.rows()[row].kind());
        let (says, stands) = match kinds {
            [VarKind::Axis, VarKind::Plane] => {
                let (mate, stands) = through_corners(doc, ev, &proposal, [a, b], band)?;
                (Says::Frame(Box::new(mate)), Some(stands))
            }
            [VarKind::Plane, VarKind::Axis] => {
                let (mate, stands) = through_corners(doc, ev, &proposal, [b, a], band)?;
                (Says::Frame(Box::new(mate)), Some(stands))
            }
            [VarKind::Axis, VarKind::Point] => {
                (Says::Frame(Box::new(through_points(doc, [a, b])?)), None)
            }
            [VarKind::Point, VarKind::Axis] => {
                (Says::Frame(Box::new(through_points(doc, [b, a])?)), None)
            }
            _ if says_direction(kinds[0], a, b, band) => (Says::Row(pair[0]), None),
            _ if says_direction(kinds[1], b, a, band) => (Says::Row(pair[1]), None),
            _ => return None,
        };
        let offer = Self { pair, says };
        let mut taken = tool.clone();
        offer.put(doc, &mut taken);
        let op = taken.proposal(doc, ev, tol).ok()?.op();
        let at = solve(&op)?;
        let held = [(kinds[0], a), (kinds[1], b)]
            .into_iter()
            .all(|(kind, asked)| kind == VarKind::Frame || asked.holds(&at, band));
        let unturned = stands.is_none_or(|wanted| {
            let (l, r) = (at.linear, wanted.linear);
            [l.c0 - r.c0, l.c1 - r.c1, l.c2 - r.c2]
                .into_iter()
                .all(|off| level(off.norm(), band))
        });
        (held && unturned).then_some(offer)
    }
}

/// Whether `refusal` is two or more mates fixing an equation twice.
fn overconstrained(refusal: &Refusal) -> bool {
    matches!(
        refusal,
        Refusal::Edit(error) if matches!(
            &**error,
            EditError::MateRefused { fault, .. }
                if matches!(**fault, MateFault::Overconstrained { .. })
        )
    )
}

/// Whether the sine `tilt` is no tilt: within the band across the
/// session box, the extent the seat's own turn is levered over.
fn level(tilt: f64, band: Band) -> bool {
    tilt * SESSION_BOX_EXTENT <= band.zero()
}

/// Whether two unit directions are one, the same way round.
fn same_way(a: Vec3<f64>, b: Vec3<f64>, band: Band) -> bool {
    a.dot(b) > 0.0 && level(a.cross(b).norm(), band)
}

/// Whether two unit directions lie along one line, either way round.
fn along(a: Vec3<f64>, b: Vec3<f64>, band: Band) -> bool {
    level(a.cross(b).norm(), band)
}

/// **One mate of the pair, read**: the mate, where the copy stands
/// seated on it alone, and its poses there ([`Seat::mates`]; `None` for
/// a frame mate the seat reads none of).
struct Asked<'m> {
    mate: &'m Mate<Formula>,
    seat: Seat,
}

impl<'m> Asked<'m> {
    fn read(
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        tol: Tol,
        proposal: &PlacementProposal,
        mate: &'m Mate<Formula>,
    ) -> Option<Self> {
        let placement = proposal.door.placement;
        let seat = seat::seat_after(
            doc,
            ev,
            placement,
            core::slice::from_ref(mate),
            tol,
            |run| crate::session::retarget(run, placement, &proposal.target),
        )?;
        Some(Self { mate, seat })
    }

    /// The mate's `on` in the copy's coordinates and its `to` as the
    /// mate equates it.
    fn poses(&self) -> Option<&(PoseValue<f64>, PoseValue<f64>)> {
        self.seat.mates().first()
    }

    /// The directions of the mate's two poses, `on`'s in the copy's
    /// coordinates; `None` for a point or a frame.
    fn directions(&self) -> Option<[Vec3<f64>; 2]> {
        let of = |pose: &PoseValue<f64>| match pose {
            PoseValue::Plane { normal, .. } => Some(normal.get()),
            PoseValue::Axis(line) => Some(line.dir().get()),
            PoseValue::Direction { dir } => Some(dir.get()),
            PoseValue::Point { .. } | PoseValue::Frame(_) => None,
        };
        let (on, to) = self.poses()?;
        Some([of(on)?, of(to)?])
    }

    /// **Whether the mate holds with the copy standing at `at`.**
    fn holds(&self, at: &Affine3<f64>, band: Band) -> bool {
        let near = |off: f64| off.abs() <= band.zero();
        match self.poses() {
            Some((PoseValue::Point { position: on }, PoseValue::Point { position: to })) => {
                near((at.transform_point(*on) - *to).norm())
            }
            Some((PoseValue::Direction { dir: on }, PoseValue::Direction { dir: to })) => {
                same_way(at.linear * on.get(), to.get(), band)
            }
            Some((PoseValue::Axis(on), PoseValue::Axis(to))) => {
                let foot = at.transform_point(on.foot());
                same_way(at.linear * on.dir().get(), to.dir().get(), band)
                    && near((foot - to.foot_of(foot)).norm())
            }
            Some((
                PoseValue::Plane { normal: on, offset },
                PoseValue::Plane {
                    normal: to,
                    offset: height,
                },
            )) => {
                let point = at.transform_point(Point3::origin() + on.get() * *offset);
                same_way(at.linear * on.get(), to.get(), band)
                    && near(to.get().dot(point - Point3::origin()) - height)
            }
            _ => false,
        }
    }

    /// Whether the mate turns its `to` round.
    fn opposed(&self) -> bool {
        self.mate.sense() == Some(MateSense::Opposed)
    }
}

/// **Whether `kept`, a mate of `kind`, may say what `other` asks**: a
/// frame fixes every freedom, and a mate along `other`'s own direction,
/// where `other` asks a direction and nothing more, holds it however the
/// copy moves on it. Whether it does is the solved copy's to say.
fn says_direction(kind: VarKind, kept: &Asked<'_>, other: &Asked<'_>, band: Band) -> bool {
    kind == VarKind::Frame
        || (matches!(other.poses(), Some((PoseValue::Direction { .. }, _)))
            && matches!(
                (kept.directions(), other.directions()),
                (Some([a, _]), Some([b, _])) if along(a, b, band)
            ))
}

/// The frame through `axis` and `point`, a mate's side.
fn through(axis: RoleRead<Operand>, point: RoleRead<Operand>) -> Operand {
    Operand::Pose(Box::new(PoseDef::Through { axis, point }))
}

/// A side as written ([`written_side`]), its role kept.
fn as_written(doc: &Doc<ProfileProgram>, side: &RoleRead<Operand>) -> RoleRead<Operand> {
    RoleRead {
        read: written_side(doc, &side.read),
        role: side.role,
    }
}

/// The frame mate of `on` and `to`, `to` turned over where the axis it
/// is read off is mated opposed: a frame's flip is a half turn about its
/// `x`, which runs its `z`, the axis, the other way.
fn frame_mate(on: Operand, to: Operand, opposed: bool) -> Mate<Formula> {
    let to = if opposed {
        Operand::Pose(Box::new(PoseDef::Flip {
            pose: RoleRead::plain(to),
        }))
    } else {
        to
    };
    Mate {
        on: RoleRead::plain(on),
        to: RoleRead::plain(to),
        sensed: None,
    }
}

/// **The frame mate through an axis mate's axes and a point mate's
/// points.**
fn through_points(
    doc: &Doc<ProfileProgram>,
    [axis, point]: [&Asked<'_>; 2],
) -> Option<Mate<Formula>> {
    let side = |axis: &RoleRead<Operand>, point: &RoleRead<Operand>| {
        through(as_written(doc, axis), as_written(doc, point))
    };
    Some(frame_mate(
        side(&axis.mate.on, &point.mate.on),
        side(&axis.mate.to, &point.mate.to),
        axis.opposed(),
    ))
}

/// **The frame mate through an axis mate's axes and a corner of each
/// face a plane mate is read off, and where it is to stand the copy**:
/// seated on the axis, slid along it until the planes meet, its turn as
/// it is. The corners are the two nearest one turn about the axis; what
/// turn is left between them is written into the frame, and so is the
/// plane mate's offset. `None` where the faces are not square to the
/// axis, a side is not one face's plane, a face has no corner off the
/// axis, or the person drives the copy's spin.
fn through_corners(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    proposal: &PlacementProposal,
    [axis, plane]: [&Asked<'_>; 2],
    band: Band,
) -> Option<(Mate<Formula>, Affine3<f64>)> {
    if drives_a_turn(doc, proposal) {
        return None;
    }
    let (PoseValue::Axis(line), PoseValue::Axis(target)) = axis.poses()? else {
        return None;
    };
    let (
        PoseValue::Plane { normal, offset },
        PoseValue::Plane {
            normal: facing,
            offset: height,
        },
    ) = plane.poses()?
    else {
        return None;
    };
    let (d, n) = (target.dir().get(), facing.get());
    if !along(line.dir().get(), normal.get(), band) || !along(d, n, band) {
        return None;
    }
    let seated = axis.seat.stands();
    let resting = seated.transform_point(Point3::origin() + normal.get() * *offset);
    let slide = (height - n.dot(resting - Point3::origin())) / n.dot(d);
    let stands = Affine3::from_parts(seated.linear, seated.translation + d * slide);

    let copy_face = as_written(doc, &plane.mate.on);
    let (target_face, stood_off) = read_offset(&as_written(doc, &plane.mate.to), PoseRole::Normal);
    // The target's axis and normal as read, before the mates' senses.
    let z = if axis.opposed() { -d } else { d };
    let outward = if plane.opposed() { -n } else { n };
    let off = |p: Point3<f64>| p - target.foot_of(p);
    // An instance's or a datum's side reads its own output, which stands
    // where the copy now stands; a placement's reads its shape.
    let placement = proposal.door.placement;
    let carried = match doc.node(placement)? {
        Node::InstantiatePart { .. } | Node::Datum { .. } => {
            let now = SolvedPoses::of(doc, ev).relative_map(placement)?;
            let back = now.linear.transpose();
            stands * Affine3::from_parts(back, -(back * now.translation))
        }
        _ => stands,
    };
    let copies = corners(doc, ev, &copy_face, band, |p| {
        off(carried.transform_point(p))
    })?;
    let targets = corners(doc, ev, &target_face, band, off)?;
    let turn = |from: Vec3<f64>, onto: Vec3<f64>| {
        // atan2: turn — the angle about the axis between two corners
        Real::atan2(z.dot(from.cross(onto)), from.dot(onto))
    };
    let (copy_corner, target_corner, by) = copies
        .iter()
        .flat_map(|(on, x)| {
            targets
                .iter()
                .map(move |(to, from)| (on, to, turn(*from, *x), (x.norm() - from.norm()).abs()))
        })
        .min_by(|a, b| {
            let close = |angle: f64| seat::same_number(0.0, angle, Dimension::Angle, band);
            match (close(a.2), close(b.2)) {
                (true, true) => a.3.total_cmp(&b.3),
                _ => a.2.abs().total_cmp(&b.2.abs()).then(a.3.total_cmp(&b.3)),
            }
        })
        .map(|(on, to, by, _)| (on.clone(), to.clone(), by))?;

    let about = as_written(doc, &axis.mate.to);
    let mut to = through(about.clone(), RoleRead::plain(target_corner));
    if !seat::same_number(0.0, by, Dimension::Angle, band) {
        to = Operand::Pose(Box::new(PoseDef::Spin {
            pose: RoleRead::plain(to),
            about,
            by: seat::number(by, Dimension::Angle)?,
        }));
    }
    if let Some(by) = stood_off {
        let by = if z.dot(outward) > 0.0 {
            by
        } else {
            Formula::neg(by).ok()?
        };
        to = offset_side(to, PoseRole::Z, by);
    }
    let on = through(as_written(doc, &axis.mate.on), RoleRead::plain(copy_corner));
    Some((frame_mate(on, to, axis.opposed()), stands))
}

/// **Whether the person drives a turn of the copy**: a turn typed in the
/// draft, or a loaded one that reads a variable or an expression. A
/// frame mate would freeze it.
fn drives_a_turn(doc: &Doc<ProfileProgram>, proposal: &PlacementProposal) -> bool {
    proposal
        .values
        .iter()
        .chain(&proposal.dropped)
        .filter(|row| row.coord.dimension() == Dimension::Angle)
        .any(|row| match row.from {
            ValueFrom::Typed => true,
            ValueFrom::Loaded(id) => !written_constant(doc, proposal.door.placement, id),
            ValueFrom::Measured | ValueFrom::Unmeasured => false,
        })
}

/// **The corners of the face `side` is the plane of, as frames' points**,
/// each beside its offset `off` the axis; one on the axis is left out,
/// since no frame runs through it. `None` where `side` is not one face's
/// plane, or that face is read in a body no evaluation answers.
fn corners(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    side: &RoleRead<Operand>,
    band: Band,
    off: impl Fn(Point3<f64>) -> Vec3<f64>,
) -> Option<Vec<(Operand, Vec3<f64>)>> {
    let Operand::Pose(def) = &side.read else {
        return None;
    };
    let (None, PoseDef::Plane { face }) = (side.role, &**def) else {
        return None;
    };
    let Operand::Select { body, names } = face else {
        return None;
    };
    let [name] = &names[..] else {
        return None;
    };
    let var = crate::world::read_var(doc, &body.read)?;
    let (var, member) = if body.is_indexed() {
        (var, body.written_member(doc)?)
    } else {
        // A side selecting a source reads the body the source reads.
        let read = doc.through_sources(var);
        let at = read
            .at
            .iter()
            .map(|&index| {
                Formula::from(doc.written(&pncad::document::Expr::var(index, Dimension::Count)))
            })
            .collect();
        let read = BodyRead::<Formula>::indexed(Operand::Var(read.read), at);
        (doc.through_sources(var).read, read.written_member(doc)?)
    };
    // standing-read: admitted — a face whose corners do not read offers no frame mate; the
    // refused draft states its own refusal beside where the offer would stand
    let found = pncad::select::face_corners(ev, var, &member, name).ok()?;
    Some(
        found
            .into_iter()
            .map(|(corner, at)| (corner, off(at)))
            .filter(|(_, x)| x.norm() > band.escalate())
            .map(|(corner, x)| {
                let of = Operand::select((**body).clone(), vec![corner]);
                (Operand::Pose(Box::new(PoseDef::Point { of })), x)
            })
            .collect(),
    )
}
