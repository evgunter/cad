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
//! - the one mate that says what the two say together, the first held
//!   whole where either could be ([`finer_mate`]): a flag mate for two
//!   planes that cross, a pivot mate for an axis and a plane that cross, a
//!   frame mate for a flag and a plane or for an axis and a point off it.
//!
//! What a mate means, and which pose two make, is the kernel's
//! ([`mate_holds`], [`mate_implies`], [`finer_mate`]); this module holds
//! no account of its own.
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
//! both mates asked for. A freedom the one mate leaves stays a value: the
//! turn beside a pivot, and the slide beside a flag.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use editor_core::mate::seat::{self, Seat};
use editor_core::mate::{finer_mate, mate_holds, mate_implies};
use editor_core::pose::PoseValue;
use pncad::document::pose::{PoseRole, RoleRead};
use pncad::document::{
    Doc, EditError, Evaluation, Formula, Mate, MateFault, MateSense, Mating, Operand,
    ProfileProgram, RecipeNodeId, VarKind,
};
use pncad::geom_core::RigidMotion;
use pncad::geom_core::linalg::UnitVec3;
use pncad::geom_core::{Band, Tol};

use crate::placement::{
    PlacementEditor, PlacementProposal, ProposedMate, offset_role, offset_side, read_offset,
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
    /// This mate, written in place of the two rows.
    One(Box<Written>),
    /// This row of the pair, the other struck out.
    Row(usize),
}

/// A mate written in place of two, and its kind.
#[derive(Debug, Clone, PartialEq)]
pub struct Written {
    /// The kind.
    pub kind: VarKind,
    /// The mate.
    pub mate: Mate<Formula>,
    /// Whether an offset one of the two stood off by stays inside its
    /// poses, where its row shows no number to edit.
    pub hides_offset: bool,
}

impl OneMate {
    /// **The offer's button**: the rows by the numbers the panel labels
    /// them with.
    #[must_use]
    pub fn label(&self) -> String {
        let [a, b] = self.pair.map(|row| row + 1);
        let said = match &self.says {
            Says::One(one) => {
                format!("replace mates {a} and {b} with one {} mate", one.kind)
            }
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
        self.turned.filter(|turned| match &self.says {
            Says::One(_) => true,
            Says::Row(kept) => *kept == turned.row,
        })
    }

    /// What the button does, said on hover.
    #[must_use]
    pub fn hover(&self) -> String {
        let [a, b] = self.pair.map(|row| row + 1);
        let said = match &self.says {
            Says::One(one) => {
                let leaves = match one.kind {
                    VarKind::Pivot => ", and leaves its turn",
                    VarKind::Flag => ", and leaves its slide along the line the faces cross in",
                    _ => "",
                };
                let hides = if one.hides_offset {
                    ". The offset you set stays in it, but its row does not show it, so set it \
                     before you replace them"
                } else {
                    ""
                };
                format!(
                    "one {} mate holds the copy where mates {a} and {b} together ask it to \
                     be{leaves}{hides}",
                    one.kind
                )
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
        if let Says::One(one) = &self.says {
            tool.add_written(doc, &one.mate);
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
        solve: impl FnOnce(&SessionOp) -> Option<RigidMotion<f64>>,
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
        let says = if implies(a, b)? {
            Says::Row(pair[0])
        } else if implies(b, a)? {
            Says::Row(pair[1])
        } else {
            let read = (doc, ev, tol);
            let one = together(read, [a, b]).or_else(|| together(read, [b, a]))?;
            Says::One(Box::new(one))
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
            if mate_holds(asked.poses()?, at, band) != Some(true) {
                return None;
            }
        }
        Some(offer)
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
        solve: impl FnOnce(&SessionOp) -> Option<RigidMotion<f64>>,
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

    /// The mate's kind, and the way its `to` faces as read, before the
    /// mate's sense, where it is a plane's or an axis's.
    fn facing_read(&self) -> Option<(VarKind, Option<UnitVec3<f64>>)> {
        let (_, to) = self.poses()?;
        let facing = match to {
            PoseValue::Plane { normal, .. } => Some(*normal),
            PoseValue::Axis(line) => Some(line.dir()),
            _ => None,
        };
        let opposed = self.mate.sense() == Some(MateSense::Opposed);
        let as_read = facing.map(|dir| if opposed { -dir } else { dir });
        Some((to.kind(), as_read))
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

/// A side as written ([`written_side`]), its role kept.
fn as_written(doc: &Doc<ProfileProgram>, side: &RoleRead<Operand>) -> RoleRead<Operand> {
    RoleRead {
        read: written_side(doc, &side.read),
        role: side.role,
    }
}

/// **The one mate that says `held` and `by`**, `held` whole
/// ([`finer_mate`]), each side as written. The offset the editor stood a
/// plane mate off by is the pivot's own, along its axis, so the row it
/// leaves still holds the number.
fn together(
    (doc, ev, tol): (&Doc<ProfileProgram>, &Evaluation<f64>, Tol),
    [held, by]: [&Asked; 2],
) -> Option<Written> {
    let mating = |asked: &Asked| {
        Mating::from(Mate {
            on: as_written(doc, &asked.mate.on),
            to: as_written(doc, &asked.mate.to),
            sensed: asked.mate.sensed,
        })
    };
    let (mut whole, mut across) = (mating(held), mating(by));
    let stood_off = match (held.facing_read()?, by.facing_read()?) {
        ((VarKind::Plane, normal), (VarKind::Axis, _)) => {
            unslid(&mut whole).map(|by| (normal, normal, by))
        }
        ((VarKind::Axis, along), (VarKind::Plane, normal)) => {
            unslid(&mut across).map(|by| (along, normal, by))
        }
        _ => None,
    };
    let mut mate = finer_mate(doc, ev, (&whole, &across), tol)
        .ok()??
        .oriented(held.mate.orient());
    let kind = editor_core::mate::pin::side_kind(doc, &mate.on)?;
    if let Some((along, normal, by)) = stood_off {
        let by = match (along?, normal?) {
            (along, normal) if along.get().dot(normal.get()) > 0.0 => by,
            _ => Formula::neg(by).ok()?,
        };
        mate.to = RoleRead::plain(offset_side(mate.to.read, offset_role(kind)?, by));
    }
    let hides_offset = [&whole, &across]
        .into_iter()
        .filter_map(|mate| read_offset(&mate.to, PoseRole::Normal).1)
        .any(|by| !by.is_zero());
    Some(Written {
        kind,
        mate,
        hides_offset,
    })
}

/// The editor's offset taken off a plane mate's `to`.
fn unslid(plane: &mut Mating) -> Option<Formula> {
    let (to, by) = read_offset(&plane.to, PoseRole::Normal);
    plane.to = to;
    by
}
