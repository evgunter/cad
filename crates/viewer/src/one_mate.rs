//! **One mate that says what a refused pair says** (DESIGN
//! `[placement.mates]`): two mates that fix an equation twice are
//! refused together, and often one mate says the whole of both. This
//! module finds that mate for the placement editor's held draft, which
//! offers it as one button (`crates/viewer/README.md`, *The placement
//! editor commits a placement's whole bundle*).
//!
//! # What is offered
//!
//! - a pair whose one mate holds what the other asks wherever it leaves
//!   the copy ([`mate_implies`]): that mate alone, the first where each
//!   holds the other;
//! - an axis mate and a plane mate on faces square to that axis: a
//!   frame mate, each side the frame through its axis and a corner
//!   ([`corners`]);
//! - an axis mate and a point mate off that axis: the frame mate through
//!   the two picks of each side.
//!
//! What a mate means is the kernel's ([`mate_holds`], [`mate_implies`]);
//! this module holds no account of its own.
//!
//! # Two that ask opposite ways
//!
//! Two mates may each fix the direction the other does, the other way
//! round: no pose holds both, and one of them read in its other sense
//! agrees. [`Opposite`] says so in place of the kernel's refusal, whose
//! words are for mates that ask the same twice, and the one mate offered
//! is the one that says both with the later row so read ([`WayOut`]).
//!
//! # Only where one press lands and the copy holds both
//!
//! An offer is judged before it is made ([`WayOut::find`]): the draft
//! with the mate in place is solved as its commit would be, and is
//! offered only where the door takes it and the copy so solved holds
//! both mates asked for. An axis and a plane leave the copy its spin
//! about the axis, which a frame mate fixes, so the frame is written at
//! the turn the copy stands at, and a spin the person drives is never
//! replaced.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use editor_core::mate::seat::{self, Seat, written_constant};
use editor_core::mate::{mate_holds, mate_implies};
use editor_core::pose::PoseValue;
use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
use pncad::document::{
    BodyRead, Dimension, Doc, EditError, Evaluation, Formula, FreeVar, Mate, MateFault, MateSense,
    Operand, ProfileProgram, RecipeNodeId, VarKind,
};
use pncad::geom_core::linalg::{Affine3, Point3, UnitVec3, Vec3};
use pncad::geom_core::{Band, Real, Tol};

use crate::placement::{
    PlacementEditor, PlacementProposal, ProposedMate, ValueFrom, offset_side, read_offset,
    written_side,
};
use crate::session::{PlaceTarget, Refusal, SessionOp};

/// **The one mate offered for a refused pair**, and the rows it stands
/// for.
#[derive(Debug, Clone, PartialEq)]
pub struct OneMate {
    /// The two rows refused together, in the editor's order.
    pub pair: [usize; 2],
    /// The mate that says both.
    pub says: Says,
    /// The row of the pair read in its other sense first, where the two
    /// ask the copy to face opposite ways ([`Opposite`]) and the mate
    /// kept is read off it.
    pub turned: Option<Turned>,
}

/// **Two mates that ask the copy to face opposite ways**: each fixes a
/// direction the other fixes the other way round, so nowhere the copy
/// stands holds both. Told apart from two that ask the same twice, which
/// the kernel's refusal says.
#[derive(Debug, Clone, PartialEq)]
pub struct Opposite {
    /// The two rows, in the editor's order.
    pub pair: [usize; 2],
    /// The one of the two that, read in its other sense, asks the copy to
    /// face the way the other does: the later where either would. `None`
    /// where neither does.
    pub turned: Option<Turned>,
    /// Whether a button beside it lands the way out ([`WayOut::one`]).
    offered: bool,
}

/// **A row read in its other sense.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turned {
    /// The row.
    pub row: usize,
    /// Whether it then turns its `to` round.
    pub flip: bool,
    /// That sense, as the row's control words it
    /// ([`crate::placement::senses`]).
    pub sense: &'static str,
}

impl Turned {
    /// `tool`'s row `row` in its other sense; `None` for a kind with none.
    fn of(tool: &PlacementEditor, row: usize) -> Option<Self> {
        let mate = tool.rows().get(row)?;
        let (sense, flip) = crate::placement::senses(mate.kind())?
            .into_iter()
            .find(|&(_, flip)| flip != mate.flip())?;
        Some(Self { row, flip, sense })
    }
}

impl core::fmt::Display for Opposite {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let [a, b] = self.pair.map(|row| row + 1);
        write!(
            f,
            "mates {a} and {b} ask the copy to face opposite ways, so nowhere it stands holds \
             both"
        )?;
        if !self.offered {
            f.write_str(". Remove one of them")?;
        }
        if let Some(Turned { row, sense, .. }) = self.turned {
            let row = row + 1;
            let other = if row == a { b } else { a };
            write!(
                f,
                ". As {sense}, mate {row} asks it to face the way mate {other} does"
            )?;
        }
        Ok(())
    }
}

/// **What the editor says and offers for a draft refused as fixing an
/// equation twice.**
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WayOut {
    /// Two of its mates that contradict each other, where a sense is what
    /// sets them apart.
    pub opposite: Option<Opposite>,
    /// The one mate that says what its two say.
    pub one: Option<OneMate>,
}

/// **Which mate says both.**
#[derive(Debug, Clone, PartialEq)]
pub enum Says {
    /// A frame mate written in place of the two rows.
    Frame {
        /// The mate.
        mate: Box<Mate<Formula>>,
        /// The turn of the copy the pair leaves free and the frame
        /// fixes; `None` where the pair fixes it already.
        fixes: Option<Turn>,
    },
    /// This row of the pair, the other struck out.
    Row(usize),
}

impl OneMate {
    /// **The offer's button**: the rows by the numbers the panel labels
    /// them with.
    #[must_use]
    pub fn label(&self) -> String {
        let [a, b] = self.pair.map(|row| row + 1);
        let said = match self.says {
            Says::Frame { .. } => format!("replace mates {a} and {b} with one frame mate"),
            Says::Row(kept) => format!("keep only mate {}", kept + 1),
        };
        match self.turns() {
            None => said,
            Some(Turned { row, sense, .. }) => format!("{said}, mate {} {sense}", row + 1),
        }
    }

    /// The row read in its other sense, where the mate kept is read off
    /// it.
    fn turns(&self) -> Option<Turned> {
        self.turned.filter(|turned| match self.says {
            Says::Frame { .. } => true,
            Says::Row(kept) => kept == turned.row,
        })
    }

    /// What the button does, said on hover.
    #[must_use]
    pub fn hover(&self) -> String {
        let [a, b] = self.pair.map(|row| row + 1);
        let said = match self.says {
            Says::Frame { fixes, .. } => {
                let holds = format!(
                    "one frame mate holds the copy where mates {a} and {b} together ask it to be"
                );
                match fixes {
                    None => holds,
                    Some(turn) => format!("{holds}, and {}", turn.said()),
                }
            }
            Says::Row(kept) => {
                let kept = kept + 1;
                let struck = if kept == a { b } else { a };
                let holds = format!("mate {kept} already holds what mate {struck} asks");
                let holds = match (self.turned, self.turns()) {
                    (Some(_), None) => format!("mate {struck} asks the copy to face the other way"),
                    _ => holds,
                };
                format!("{holds}: removes mate {struck}")
            }
        };
        match self.turns() {
            None => said,
            Some(Turned { row, sense, .. }) => {
                format!("with mate {} read as {sense}, {said}", row + 1)
            }
        }
    }

    /// **The offer taken**: the row it turns turned, the rows it stands
    /// for struck out and its mate put in, one draft state, so the editor's next offer commits
    /// it as one step.
    pub fn put(&self, doc: &Doc<ProfileProgram>, tool: &mut PlacementEditor) {
        if let Some(Turned { row, flip, .. }) = self.turns() {
            tool.set_sense(row, flip);
        }
        // Last first: striking a row that never landed removes it, and the
        // rows after it move up.
        for row in self.pair.into_iter().rev() {
            if self.says != Says::Row(row) {
                tool.strike(row, true);
            }
        }
        if let Says::Frame { mate, .. } = &self.says {
            tool.add_written(doc, mate);
        }
    }

    /// **The one mate for `tool`'s draft**, whose two live rows are
    /// `pair`, against the landed pair `doc`, `ev`: `None` where no one
    /// mate says both, or where the copy solved on it does not stand as
    /// the two ask ([`WayOut::find`]).
    fn find(
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        tol: Tol,
        tool: &PlacementEditor,
        pair: [usize; 2],
        solve: impl FnOnce(&SessionOp) -> Option<Affine3<f64>>,
    ) -> Option<Self> {
        let band = Band::linear(tol).ok()?;
        let proposal = tool.proposal(doc, ev, tol).ok()?;
        let [first, second] = &proposal.mates[..] else {
            return None;
        };
        let seated = [first, second].map(|proposed| Asked::of(doc, ev, tol, &proposal, proposed));
        let [Some(a), Some(b)] = &seated else {
            return None;
        };
        let implies = |kept: &Asked, other: &Asked| {
            Some(mate_implies(kept.poses()?, other.poses()?, band) == Some(true))
        };
        let (says, stands) = if implies(a, b)? {
            (Says::Row(pair[0]), None)
        } else if implies(b, a)? {
            (Says::Row(pair[1]), None)
        } else {
            let turn = |plane| spin_now(doc, ev, tol, tool, plane);
            let framed = match pair.map(|row| tool.rows()[row].kind()) {
                [VarKind::Axis, VarKind::Plane] => {
                    through_corners(doc, ev, &proposal, [a, b], turn(pair[1]), band)?
                }
                [VarKind::Plane, VarKind::Axis] => {
                    through_corners(doc, ev, &proposal, [b, a], turn(pair[0]), band)?
                }
                [VarKind::Axis, VarKind::Point] => through_points(doc, [a, b]),
                [VarKind::Point, VarKind::Axis] => through_points(doc, [b, a]),
                _ => return None,
            };
            let (mate, fixes) = (Box::new(framed.mate), framed.fixes);
            (Says::Frame { mate, fixes }, framed.stands)
        };
        let offer = Self {
            pair,
            says,
            turned: None,
        };
        let mut taken = tool.clone();
        offer.put(doc, &mut taken);
        let op = taken.proposal(doc, ev, tol).ok()?.op();
        let at = solve(&op)?;
        for asked in [a, b] {
            if mate_holds(asked.poses()?, &at, band) != Some(true) {
                return None;
            }
        }
        let unturned = stands.is_none_or(|wanted: Affine3<f64>| {
            let (l, r) = (at.linear, wanted.linear);
            [l.c0 - r.c0, l.c1 - r.c1, l.c2 - r.c2]
                .into_iter()
                .all(|off| seat::same_number(0.0, off.norm(), Dimension::Angle, band))
        });
        unturned.then_some(offer)
    }
}

impl WayOut {
    /// **The way out of `tool`'s held draft**, against the landed pair
    /// `doc`, `ev`: empty where the draft is not held as overconstrained.
    /// One mate is offered for a draft of exactly two; where the two ask
    /// the copy to face opposite ways it is the one that says both with
    /// one of them read in its other sense ([`Opposite::turned`]). `solve` is the door's judgement
    /// of a change: where the copy stands once it lands (where it stands
    /// now, for one that writes what the document holds), `None` for a
    /// change the door refuses.
    #[must_use]
    pub fn find(
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        tol: Tol,
        tool: &PlacementEditor,
        solve: impl FnOnce(&SessionOp) -> Option<Affine3<f64>>,
    ) -> Self {
        if !tool.pending().is_some_and(overconstrained) {
            return Self::default();
        }
        let live: Vec<usize> = (0..tool.rows().len())
            .filter(|&row| !tool.rows()[row].struck() && !tool.incomplete(row))
            .collect();
        let against = opposite(doc, ev, tol, tool, &live);
        let one = <[usize; 2]>::try_from(live).ok().and_then(|pair| {
            let Some((_, Some(turned))) = against else {
                return OneMate::find(doc, ev, tol, tool, pair, solve);
            };
            let mut agreeing = tool.clone();
            agreeing.set_sense(turned.row, turned.flip);
            let one = OneMate::find(doc, ev, tol, &agreeing, pair, solve)?;
            Some(OneMate {
                turned: Some(turned),
                ..one
            })
        });
        Self {
            opposite: against.map(|(pair, turned)| Opposite {
                pair,
                turned,
                offered: one.is_some(),
            }),
            one,
        }
    }
}

/// The first two of `tool`'s `live` rows that ask the copy to face
/// opposite ways, and the one of them that agrees with the other once it
/// is read in its other sense ([`Opposite::turned`]).
fn opposite(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    tol: Tol,
    tool: &PlacementEditor,
    live: &[usize],
) -> Option<([usize; 2], Option<Turned>)> {
    let proposal = tool.proposal(doc, ev, tol).ok()?;
    let asked: Vec<(usize, Asked)> = live
        .iter()
        .zip(&proposal.mates)
        .filter_map(|(&row, mate)| Some((row, Asked::of(doc, ev, tol, &proposal, mate)?)))
        .collect();
    let against = |a: &Asked, b: &Asked| a.facing(b, tol) == Some(Facing::Opposite);
    asked.iter().enumerate().find_map(|(nth, (later, b))| {
        let (earlier, a) = asked[..nth].iter().find(|(_, a)| against(a, b))?;
        // Asked again as it would be read, so no sense is named that does
        // not agree.
        let agrees = |row: usize, other: &Asked| {
            let turned = Turned::of(tool, row)?;
            let mut read = tool.clone();
            read.set_sense(row, turned.flip);
            let proposal = read.proposal(doc, ev, tol).ok()?;
            let at = live.iter().position(|&live| live == row)?;
            let mate = Asked::of(doc, ev, tol, &proposal, proposal.mates.get(at)?)?;
            (other.facing(&mate, tol) == Some(Facing::Same)).then_some(turned)
        };
        let turned = agrees(*later, a).or_else(|| agrees(*earlier, b));
        Some(([*earlier, *later], turned))
    })
}

/// **A turn a frame mate fixes**, in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn {
    /// The copy's spin as its row reads it on the axis mate alone, signed;
    /// `None` where the row holds more than one number.
    pub now: Option<f64>,
    /// The angle the frame writes, between the corners it runs through.
    pub written: f64,
}

impl Turn {
    /// The spin as the hover says it, to a tenth of a degree.
    fn said(self) -> String {
        let now = self.now.map_or(String::new(), |now| {
            // Adding zero drops the sign of a rounded-away negative.
            let tenths = (now.to_degrees() * 10.0).round() / 10.0 + 0.0;
            format!(", {tenths}°, as a number")
        });
        format!("keeps the turn it has now{now}")
    }
}

/// The spin row of `tool`'s draft with the pair's plane mate, at `plane`,
/// struck out: what the copy's spin reads on the axis mate alone.
fn spin_now(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    tol: Tol,
    tool: &PlacementEditor,
    plane: usize,
) -> Option<f64> {
    let mut alone = tool.clone();
    alone.strike(plane, true);
    let rows = alone.proposal(doc, ev, tol).ok()?.values;
    let spin = rows
        .iter()
        .find(|row| row.coord.dimension() == Dimension::Angle)?;
    spin.by.literal_or_zero().or_else(|| {
        // A number the bundle holds is a variable of its own.
        match doc.var(spin.by.as_var()?)?.def().free()? {
            FreeVar::Continuous { value, .. } => Some(*value),
            _ => None,
        }
    })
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

/// How the ways two mates ask the copy to face compare
/// ([`Asked::facing`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Facing {
    /// They agree.
    Same,
    /// Nowhere the copy stands holds both.
    Opposite,
}

/// **One mate of the pair, read**: the mate, where the copy stands
/// seated on it alone, and its poses there ([`Seat::mates`]).
pub(crate) struct Asked {
    mate: Mate<Formula>,
    seat: Seat,
}

impl Asked {
    /// `mate` read on `placement` into `target`, seated on it alone.
    pub(crate) fn read(
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        tol: Tol,
        (placement, target): (RecipeNodeId, &PlaceTarget),
        mate: Mate<Formula>,
    ) -> Option<Self> {
        let seat = seat::seat_after(
            doc,
            ev,
            placement,
            core::slice::from_ref(&mate),
            tol,
            |run| crate::session::retarget(run, placement, target),
        )?;
        Some(Self { mate, seat })
    }

    /// `proposed`, a mate of `proposal`, read.
    fn of(
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        tol: Tol,
        proposal: &PlacementProposal,
        proposed: &ProposedMate,
    ) -> Option<Self> {
        let onto = (proposal.door.placement, &proposal.target);
        Self::read(doc, ev, tol, onto, proposed.mate.clone())
    }

    /// The mate's `on` in the copy's coordinates and its `to` as the
    /// mate equates it.
    fn poses(&self) -> Option<(&PoseValue<f64>, &PoseValue<f64>)> {
        self.seat.mates().first().map(|(on, to)| (on, to))
    }

    /// **Which way round `other` agrees with this mate**: whether its
    /// `to` is turned from how `other` reads it for every pose this mate
    /// allows to hold the direction `other` asks for. `None` where this
    /// mate fixes no direction of `other`'s, where no one sense answers
    /// every direction it fixes, or where either does not read.
    pub(crate) fn agreeing(&self, other: &Self, tol: Tol) -> Option<bool> {
        let band = Band::linear(tol).ok()?;
        let (on, to) = other.poses()?;
        let own = self.poses()?;
        let mut turned = turned_directions(on)
            .into_iter()
            .zip(turned_directions(to))
            .filter_map(|(on, to)| {
                let on = PoseValue::Direction { dir: on };
                let held = |dir| {
                    mate_implies(own, (&on, &PoseValue::Direction { dir }), band) == Some(true)
                };
                if held(to) {
                    Some(false)
                } else {
                    held(-to).then_some(true)
                }
            });
        let first = turned.next()?;
        turned.all(|next| next == first).then_some(first)
    }

    /// **How the ways this mate and `other` ask the copy to face
    /// compare**, on the directions either fixes of the other's. `None`
    /// where neither fixes one.
    fn facing(&self, other: &Self, tol: Tol) -> Option<Facing> {
        match [self.agreeing(other, tol), other.agreeing(self, tol)] {
            [Some(true), _] | [_, Some(true)] => Some(Facing::Opposite),
            [Some(false), _] | [_, Some(false)] => Some(Facing::Same),
            [None, None] => None,
        }
    }

    /// Whether the mate turns its `to` round.
    fn opposed(&self) -> bool {
        self.mate.sense() == Some(MateSense::Opposed)
    }
}

/// **The directions a mate's sense turns round**, of one of its poses: a
/// plane's normal, an axis's, a pivot's or a direction's own, a flag's
/// normal and line, which its half turn runs the other way, and a frame's
/// normal and `y`, which its half turn about `x` does. None of a point.
fn turned_directions(pose: &PoseValue<f64>) -> Vec<UnitVec3<f64>> {
    match pose {
        PoseValue::Point { .. } => Vec::new(),
        PoseValue::Direction { dir } => vec![*dir],
        PoseValue::Axis(line) => vec![line.dir()],
        PoseValue::Plane { normal, .. } => vec![*normal],
        PoseValue::Pivot { dir, .. } => vec![*dir],
        PoseValue::Flag(flag) => vec![flag.normal(), flag.line().dir()],
        PoseValue::Frame(at) => vec![at.w(), at.v()],
    }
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

/// A frame mate for the pair, before it is judged.
struct Framed {
    mate: Mate<Formula>,
    /// [`Says::Frame`]'s own.
    fixes: Option<Turn>,
    /// Where the copy stands seated on the axis alone, whose turn the
    /// frame keeps; `None` where the pair leaves no turn.
    stands: Option<Affine3<f64>>,
}

/// **The frame mate through an axis mate's axes and a point mate's
/// points.**
fn through_points(doc: &Doc<ProfileProgram>, [axis, point]: [&Asked; 2]) -> Framed {
    let side = |axis: &RoleRead<Operand>, point: &RoleRead<Operand>| {
        through(as_written(doc, axis), as_written(doc, point))
    };
    let mate = frame_mate(
        side(&axis.mate.on, &point.mate.on),
        side(&axis.mate.to, &point.mate.to),
        axis.opposed(),
    );
    Framed {
        mate,
        fixes: None,
        stands: None,
    }
}

/// **The frame mate through an axis mate's axes and a corner beside
/// each** ([`corners`]), the turn it fixes (`now` as the copy's spin row
/// reads it), and where the copy stands
/// seated on the axis alone, whose turn the frame keeps. Of the pairs of
/// corners, one of the copy's and one of the target's, the first within
/// the band of the least turn apart about the axis is taken; that turn
/// is written into the frame, and so is the plane mate's offset. `None`
/// where the faces are not square to the axis or face the wrong way for
/// it, a side has no such corner, or the person drives the copy's spin.
fn through_corners(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    proposal: &PlacementProposal,
    [axis, plane]: [&Asked; 2],
    now: Option<f64>,
    band: Band,
) -> Option<Framed> {
    if drives_a_turn(doc, proposal) {
        return None;
    }
    let (
        (line, PoseValue::Axis(target)),
        (PoseValue::Plane { normal, .. }, PoseValue::Plane { normal: facing, .. }),
    ) = (axis.poses()?, plane.poses()?)
    else {
        return None;
    };
    // Square, the way round the plane mate asks: every pose the axis mate
    // allows turns the copy's normal onto the target's.
    let normals = [*normal, *facing].map(|dir| PoseValue::Direction { dir });
    let along = (line, &PoseValue::Axis(*target));
    if mate_implies(along, (&normals[0], &normals[1]), band) != Some(true) {
        return None;
    }
    let (d, n) = (target.dir().get(), facing.get());
    let (target_face, stood_off) = read_offset(&as_written(doc, &plane.mate.to), PoseRole::Normal);
    // The target's axis and normal as read, before the mates' senses.
    let z = if axis.opposed() { -d } else { d };
    let outward = if plane.opposed() { -n } else { n };
    let off = |p: Point3<f64>| p - target.foot_of(p);
    let copies = corners(doc, ev, [&axis.mate.on, &plane.mate.on], band, |p| {
        off(axis.seat.near_point(p))
    })?;
    let targets = corners(doc, ev, [&axis.mate.to, &target_face], band, off)?;
    let turns: Vec<_> = copies
        .iter()
        .flat_map(|(on, x)| {
            targets.iter().map(move |(to, from)| {
                // atan2: turn — the angle about the axis between two corners
                let by = Real::atan2(z.dot(from.cross(*x)), from.dot(*x));
                (on, to, by)
            })
        })
        .collect();
    let least = turns
        .iter()
        .map(|turn| turn.2.abs())
        .min_by(f64::total_cmp)?;
    let (copy_corner, target_corner, by) = turns
        .into_iter()
        .find(|turn| seat::same_number(least, turn.2.abs(), Dimension::Angle, band))?;

    let about = as_written(doc, &axis.mate.to);
    let mut to = through(about.clone(), RoleRead::plain(target_corner.clone()));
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
    let on = through(
        as_written(doc, &axis.mate.on),
        RoleRead::plain(copy_corner.clone()),
    );
    Some(Framed {
        mate: frame_mate(on, to, axis.opposed()),
        fixes: Some(Turn { now, written: by }),
        stands: Some(axis.seat.stands()),
    })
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

/// **The corners of the face `face` is the plane of that a frame about
/// an axis mate's `axis` may run through**, each beside its offset `off`
/// the axis, in the order they are preferred. The frame's origin is the
/// foot of its corner on the axis, so a corner of the face puts it in
/// the plane mated. No later change of a size may turn the copy, so the
/// corner is one whose direction off the axis a size does not move:
///
/// - one in line along the axis with a corner of what the axis was
///   picked on: a hole's or a tube's own seam, at this face;
/// - with none of those, one on a circle about the axis, in the same
///   direction off it: the seam at a radius a chamfer or a step changed;
/// - where all of those are on the axis, which then runs along a
///   straight edge: the corners the face's boundary reaches in one edge
///   from the corner the axis runs through, never one across the face.
///
/// `None` where there is neither, or a side is not one entity picked.
fn corners(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    [axis, face]: [&RoleRead<Operand>; 2],
    band: Band,
    off: impl Fn(Point3<f64>) -> Vec3<f64>,
) -> Option<Vec<Off>> {
    let clear = |x: &Vec3<f64>| x.norm() > band.escalate();
    let on_axis = |x: &Vec3<f64>| x.norm() <= band.zero();
    let picked: Vec<Vec3<f64>> = boundary(doc, ev, &as_written(doc, axis), &off)?
        .into_iter()
        .flat_map(|edge| edge.ends)
        .map(|(_, x)| x)
        .collect();
    let along_an_edge = picked.iter().all(on_axis);
    let round = boundary(doc, ev, &as_written(doc, face), &off)?;
    let found: Vec<Off> = if along_an_edge {
        round
            .into_iter()
            .filter_map(|edge| {
                let [a, b] = edge.ends;
                match (on_axis(&a.1), on_axis(&b.1)) {
                    (true, false) => Some(b),
                    (false, true) => Some(a),
                    _ => None,
                }
            })
            .filter(|(_, x)| clear(x))
            .collect()
    } else {
        let along = |x: &Vec3<f64>, own: &Vec3<f64>| {
            clear(own) && on_axis(&(*own * (x.norm() / own.norm()) - *x))
        };
        let mut own = Vec::new();
        let mut turned = Vec::new();
        for (about, end) in round
            .into_iter()
            .flat_map(|edge| {
                let about = edge.centre.is_some_and(|x| on_axis(&x));
                edge.ends.map(|end| (about, end))
            })
            .filter(|(_, (_, x))| clear(x))
        {
            if picked.iter().any(|at| on_axis(&(*at - end.1))) {
                own.push(end);
            } else if about && picked.iter().any(|at| along(&end.1, at)) {
                turned.push(end);
            }
        }
        if own.is_empty() { turned } else { own }
    };
    (!found.is_empty()).then_some(found)
}

/// A corner as a frame's point, beside its offset from an axis.
type Off = (Operand, Vec3<f64>);

/// An edge of a side's boundary: its two ends, and the offset of its
/// centre where it is an arc of a circle.
struct Side {
    ends: [Off; 2],
    centre: Option<Vec3<f64>>,
}

/// **The two ends of each edge round the face, or of the edge, `side`
/// reads its plane or its axis off** ([`pncad::select::boundary_corners`]).
/// `None` where `side` is not read off one picked entity, or that is read
/// in a body no evaluation answers.
fn boundary(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    side: &RoleRead<Operand>,
    off: impl Fn(Point3<f64>) -> Vec3<f64>,
) -> Option<Vec<Side>> {
    let Operand::Pose(def) = &side.read else {
        return None;
    };
    let (None, PoseDef::Plane { face: of } | PoseDef::Axis { of }) = (side.role, &**def) else {
        return None;
    };
    let Operand::Select { body, names } = of else {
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
    // A pick whose corners do not read offers no frame mate: the refused
    // draft states its own refusal beside where the offer would stand.
    let found = pncad::select::boundary_corners(ev, var, &member, name).ok()?;
    let corner = |(name, at)| {
        let of = Operand::select((**body).clone(), vec![name]);
        (Operand::Pose(Box::new(PoseDef::Point { of })), off(at))
    };
    Some(
        found
            .into_iter()
            .map(|edge| Side {
                ends: edge.ends.map(corner),
                centre: edge.centre.map(&off),
            })
            .collect(),
    )
}
