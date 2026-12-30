//! **Which one mate says what two picked pairs say** (DESIGN
//! `[placement.placement]`, *Constraints are on equal footing*): a second
//! pair of picks that repeats an equation of the first makes that mate
//! finer, and where none does, the panel says why
//! (`crates/viewer/README.md`, *The placement editor commits a placement's
//! whole bundle*).
//!
//! # Joined as it is picked
//!
//! [`joined`] is the kernel's one mate for two ([`finer_mate`]), the first
//! held whole; the second is where only that order makes one. Beside an axis
//! or a pivot, two faces or two edges that run along it are read for the way
//! they look or run. The editor asks it as it derives a draft's bundle, so
//! the door only sees the one mate, and a row given no sense is read the way
//! round it stands with the first in place ([`Asked::turned_at`]).
//!
//! Where the two parts differ, the one mate holds the first and brings the
//! second as near as that lets it ([`NoFinerMate::one`]). It lands, and the
//! second's row says how far off it is ([`Apart`]).
//!
//! # Why two do not join
//!
//! A draft still refused as fixing an equation twice is told why
//! ([`Unjoined`]): the second adds nothing, runs along what the first
//! already holds, or no one mate has room for both. [`WayOut`] offers what
//! one press mends, only where the draft then lands: the one mate of the two
//! that says both, the sense that agrees where the two ask the copy to face
//! opposite ways, or the second held first, where only that makes one mate
//! and the first would be held no longer whole.
//!
//! What a mate means, which pose two make, whether one holds what another
//! asks and whether two parts' angles agree are the kernel's
//! ([`mate_holds`], [`mate_implies`], [`finer_mate`], [`stand_alike`]). What
//! is said here of a kind is which directions its sense turns round
//! ([`turned_directions`]) and what the words of [`Why`] name.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use editor_core::mate::pin::side_kind;
use editor_core::mate::seat::{self, Seat};
use editor_core::mate::{
    Gap, NoFinerMate, finer_mate, finer_written, leans, mate_holds, mate_implies, one_direction,
    repeat_an_equation, stand_alike, stands_apart,
};
use editor_core::pose::{CutOf, PoseReadFault, PoseRole, PoseValue, RoleRead, cut_of};
use pncad::document::{
    Dimension, Doc, EditError, Evaluation, Formula, Mate, MateFault, MateSide, Mating,
    NodeErrorKind, Operand, Orientation, ProfileProgram, RecipeNodeId, VarKind,
};
use pncad::geom_core::RigidMotion;
use pncad::geom_core::linalg::{Point3, UnitVec3, Vec3};
use pncad::geom_core::{Band, Tol};
use pncad::select::EntityKind;

use crate::placement::{
    PlacementEditor, PlacementProposal, ProposedMate, RowAt, as_mating, face_pose,
};
use crate::props::Notation;
use crate::session::{PlaceTarget, Refusal, SessionOp};

/// The landed pair a draft is read against, and its tolerance.
type Read<'a> = (&'a Doc<ProfileProgram>, &'a Evaluation<f64>, Tol);

/// **Two mates made one** ([`joined`]).
pub(crate) struct Joined {
    pub(crate) one: ProposedMate,
    /// How well it says the second.
    pub(crate) says: SaysSecond,
}

/// How well [`Joined`]'s one mate says the second of its two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SaysSecond {
    /// Whole.
    Whole,
    /// For the way it looks or runs alone, whole or as near as the first
    /// lets it.
    Facing,
    /// As near as the first lets it.
    Near,
}

/// **`held` and `by` as one mate** ([`finer_mate`]), `held` whole: the one
/// that says both, `by` held whole where only that order makes one; beside an
/// axis, the one that reads `by` for the way it looks ([`facing`]); and where
/// the two parts differ, the one that brings `by` near. `None` where their
/// kinds make none.
///
/// A mate that holds less of `held` than it says is never one: that is asked
/// for ([`held_second`]).
///
/// # Errors
///
/// Why the kernel writes none ([`NoFinerMate`]).
pub(crate) fn joined(
    read: Read<'_>,
    held: &ProposedMate,
    by: &ProposedMate,
) -> Result<Option<Joined>, NoFinerMate> {
    let whole = |one| Joined {
        one,
        says: SaysSecond::Whole,
    };
    let first = finer(read, held, by);
    if let Ok(Some(one)) = first {
        return Ok(Some(whole(one)));
    }
    if let Some(turned) = facing(read, held, by) {
        return faced(read, held, by, &turned);
    }
    match first {
        Ok(_) => Ok(finer(read, by, held)?.map(whole)),
        Err(refused) => match refused.one() {
            Some(one) => Ok(Some(Joined {
                one: said(one.clone(), held, by),
                says: SaysSecond::Near,
            })),
            None => Err(refused),
        },
    }
}

/// [`finer_mate`] of `held` and `by` in that order.
fn finer(
    (doc, ev, tol): Read<'_>,
    held: &ProposedMate,
    by: &ProposedMate,
) -> Result<Option<ProposedMate>, NoFinerMate> {
    let [first, second] = [held, by].map(|mate| as_mating(doc, &mate.mate));
    let one = finer_mate(doc, ev, (&first, &second), tol)?;
    Ok(one.map(|one| said(one, held, by)))
}

/// The one mate of `held` and `by`, `by` read as `turned`.
fn faced(
    (doc, ev, tol): Read<'_>,
    held: &ProposedMate,
    by: &ProposedMate,
    turned: &Mating,
) -> Result<Option<Joined>, NoFinerMate> {
    let one = match finer_mate(doc, ev, (&as_mating(doc, &held.mate), turned), tol) {
        Ok(one) => one,
        Err(refused) => Some(refused.one().cloned().ok_or(refused)?),
    };
    Ok(one.map(|one| Joined {
        one: said(one, held, by),
        says: SaysSecond::Facing,
    }))
}

/// **`by` read for the way it looks or runs**, where the kernel ends a turn of
/// `held` by a direction ([`CutOf::is_by_a_direction`]). Where it also cuts
/// `held` by `by` as it is, as an axis by a plane, it is so read where it
/// looks across the axis ([`looks_across`]), and otherwise at any angle.
/// `None` beside anything else, and where a side has no direction that one
/// role reads.
pub(crate) fn facing(read: Read<'_>, held: &ProposedMate, by: &ProposedMate) -> Option<Mating> {
    let doc = read.0;
    let of = |mate: &ProposedMate| side_kind(doc, &mate.mate.on);
    let turned = as_direction(doc, by)?;
    let held_kind = of(held)?;
    if !cut_of(held_kind, VarKind::Direction).is_some_and(CutOf::is_by_a_direction) {
        return None;
    }
    let as_it_is = cut_of(held_kind, of(by)?).is_some();
    (!as_it_is || looks_across(read, held, by)?).then_some(turned)
}

/// `mate` of two faces or two edges as a direction mate, less any offset:
/// each face's normal, or the way each edge runs.
fn as_direction(doc: &Doc<ProfileProgram>, mate: &ProposedMate) -> Option<Mating> {
    let mate = as_mating(doc, &mate.mate);
    let role = match side_kind(doc, &mate.on)? {
        VarKind::Plane => PoseRole::Normal,
        VarKind::Axis => PoseRole::Direction,
        _ => return None,
    };
    let side = |side: &RoleRead<Operand>| {
        let bare = face_pose(&side.read);
        side.role
            .is_none()
            .then(|| RoleRead::through(bare.clone(), role))
    };
    Some(Mating {
        on: side(&mate.on)?,
        to: side(&mate.to)?,
        sensed: mate.sensed,
    })
}

/// Whether what `by` brings together looks at least as near to square to
/// `held`'s axis as along it, by the mean of the two parts' angles, so that
/// which of them is the copy changes nothing. A chamfer's 45° on both is
/// across, however it rounds.
pub(crate) fn looks_across(
    (doc, ev, tol): Read<'_>,
    held: &ProposedMate,
    by: &ProposedMate,
) -> Option<bool> {
    let [held, by] = [held, by].map(|mate| as_mating(doc, &mate.mate));
    let [on, to] = leans(doc, ev, (&held, &by), tol)?;
    Some(on + to > core::f64::consts::FRAC_PI_2 - LEVEL)
}

/// **The one mate that holds `by` whole and of `held` only what that
/// leaves**, where `held` as it is asked would not be held whole by any: what
/// is offered and not done unasked.
fn held_second(read: Read<'_>, held: &ProposedMate, by: &ProposedMate) -> Option<ProposedMate> {
    let less = joined(read, by, held).ok()??;
    (less.says != SaysSecond::Whole).then_some(less.one)
}

/// [`joined`] by the two kinds alone, `held` whole: whether the one mate
/// holds both is not asked.
pub(crate) fn joined_as_written(
    doc: &Doc<ProfileProgram>,
    held: &ProposedMate,
    by: &ProposedMate,
) -> Option<ProposedMate> {
    let read = [held, by].map(|mate| as_mating(doc, &mate.mate));
    finer_written(doc, &read[0], &read[1]).map(|one| said(one, held, by))
}

/// `one`, which says `held` and then `by`.
fn said(one: Mating, held: &ProposedMate, by: &ProposedMate) -> ProposedMate {
    let both = |a: &[_], b: &[_]| a.iter().chain(b).cloned().collect();
    ProposedMate {
        mate: one.oriented(Orientation::IDENTITY),
        rows: held.rows.iter().chain(&by.rows).copied().collect(),
        says: held.says.iter().chain(&by.says).copied().collect(),
        on: both(&held.on, &by.on),
        to: both(&held.to, &by.to),
    }
}

/// How nearly square two directions are taken as square, for how a pair is
/// read and the way it opens, and for the words a refusal takes: no mate is
/// refused by it.
const LEVEL: f64 = 1e-6;

/// **What one press mends of a pair refused.**
#[derive(Debug, Clone, PartialEq)]
pub struct OneMate {
    /// The two mates refused together, by the first row of each, in the
    /// editor's order.
    pub pair: [RowAt; 2],
    /// What is left.
    pub says: Says,
    /// The row read in its other sense first, where the two ask the copy to
    /// face opposite ways ([`Opposite`]).
    pub turned: Option<Turned>,
}

/// **Which mate says both.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Says {
    /// The two made one ([`joined`]), once [`OneMate::turned`] is turned.
    Both,
    /// This one of the pair, the other's rows taken out.
    One(usize),
    /// This one of the pair held whole, and the other read for what it
    /// leaves ([`PlacementEditor::hold_first`]).
    First(usize),
}

/// **Two mates that ask the copy to face opposite ways**: each fixes a
/// direction the other fixes the other way round, so nowhere the copy
/// stands holds both. Told apart from two that ask the same twice.
#[derive(Debug, Clone, PartialEq)]
pub struct Opposite {
    /// The two mates, by the first row of each, in the editor's order.
    pub pair: [RowAt; 2],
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
    pub row: RowAt,
    /// Whether it then turns its `to` round.
    pub flip: bool,
    /// That sense, as the row's control words it
    /// ([`crate::placement::senses`]).
    pub sense: &'static str,
}

impl Turned {
    /// `tool`'s row `row` in its other sense; `None` for one with none to
    /// choose.
    fn of(tool: &PlacementEditor, row: usize) -> Option<Self> {
        let mate = tool.rows().get(row).filter(|_| tool.chooses_sense(row))?;
        let (sense, flip) = crate::placement::senses(mate.kind())?
            .into_iter()
            .find(|&(_, flip)| flip != mate.flip())?;
        Some(Self {
            row: tool.numbered(row),
            flip,
            sense,
        })
    }
}

impl core::fmt::Display for Opposite {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let [a, b] = self.pair;
        write!(
            f,
            "{} ask the copy to face opposite ways, so nowhere it stands holds both",
            Both([a, b])
        )?;
        if !self.offered {
            f.write_str(". Remove one of them")?;
        }
        if let Some(Turned { row, sense, .. }) = self.turned {
            let other = if row.mate == a.mate { b } else { a };
            write!(
                f,
                ". As {sense}, {row} asks it to face the way mate {} does",
                other.mate
            )?;
        }
        Ok(())
    }
}

/// Two mates by their numbers: `mates 1 and 2`.
struct Both([RowAt; 2]);

impl core::fmt::Display for Both {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self([a, b]) = self;
        if a.mate == b.mate {
            write!(f, "{a} and {b}")
        } else {
            write!(f, "mates {} and {}", a.mate, b.mate)
        }
    }
}

/// **Why two mates that fix an equation twice are not made one.**
#[derive(Debug, Clone, PartialEq)]
pub struct Unjoined {
    /// The two, by the first row of each, in the editor's order.
    pub pair: [RowAt; 2],
    /// Why.
    pub why: Why,
}

/// [`Unjoined`]'s reason.
#[derive(Debug, Clone, PartialEq)]
pub enum Why {
    /// The second places nothing that the first has not placed: an
    /// assertion says that the two also meet there.
    AddsNothing,
    /// What the second reads stands at another angle to what the first reads
    /// on the copy than on what it meets, by this many radians.
    AnglesDiffer(f64),
    /// The second reads the same entity of this side as the first, which
    /// already holds it against another.
    HeldAlready(MateSide, EntityKind),
    /// An axis and a plane off square on both parts, by this many radians on
    /// the copy and on what it meets.
    OffSquare([f64; 2]),
    /// They stand at one angle, and at another distance.
    Elsewhere,
    /// An edge that runs along a face and is none of its own.
    RunsAlong,
    /// The tolerance cannot tell whether one mate holds both.
    Undecided,
    /// An axis or a pivot, which is this one of the pair, and what looks or
    /// runs along its axis on a part: it says nothing of the turn that is
    /// left.
    AlongTheAxis(usize),
    /// A datum's, whose near sides are its own frame's roles alone.
    OnADatum,
    /// No one mate says both, for a reason that none of the others is.
    NoOneMate,
}

impl core::fmt::Display for Unjoined {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { pair, why } = self;
        let [first, second] = pair;
        let both = Both(*pair);
        match why {
            Why::AddsNothing => write!(
                f,
                "{} adds nothing to where {} already puts the copy. Remove it, or, to check \
                 that the two also meet there, add an assertion instead",
                Other(second, first),
                Other(first, second)
            ),
            Why::AnglesDiffer(by) => write!(
                f,
                "{both} can't both hold: with {} in place, what {} brings together stands {} \
                 apart, because the two parts' own angles differ. Pick others, or remove one",
                Other(first, second),
                Other(second, first),
                Degrees(*by)
            ),
            Why::HeldAlready(side, entity) => {
                let whose = match side {
                    MateSide::On => "of the copy",
                    MateSide::To => "that the copy meets",
                };
                let what = crate::placement::entity_noun(*entity);
                write!(
                    f,
                    "{both} can't both hold: {} reads the {what} {whose} that {} already holds \
                     against another. Pick another {what}, or remove one",
                    Other(second, first),
                    Other(first, second)
                )
            }
            Why::OffSquare([own, met]) => write!(
                f,
                "{both} can't be made one: the edge or axis is square to the face on neither \
                 part. It leans {} on the copy, and {} on the other. Pick others, or make the \
                 faces a direction mate, which turns the copy to look their way and leaves it \
                 to slide",
                Lean(*own),
                Lean(*met)
            ),
            Why::Elsewhere => write!(
                f,
                "{both} can't both hold: what they read stands at another distance on the copy \
                 than on what it meets. Pick others, or remove one"
            ),
            Why::RunsAlong => write!(
                f,
                "{both} can't be made one: the edge or axis runs along the face, and is no edge of \
                 it. Pick an edge of that face, or one that crosses it"
            ),
            Why::AlongTheAxis(axis) => {
                let (axis, by) = (&pair[*axis], &pair[1 - *axis]);
                write!(
                    f,
                    "{both} can't be made one: what {} reads looks or runs along {}'s axis, so it \
                     says nothing of the turn that is left. Pick a face or an edge beside the \
                     axis on each part, or remove it and set the turn by its number, `spin`",
                    Other(by, axis),
                    Other(axis, by)
                )
            }
            Why::OnADatum => write!(
                f,
                "{both} each fix some of the same, and a datum's mates are not made one. Remove \
                 one, or make the other a frame mate, which sets the whole of the datum"
            ),
            Why::NoOneMate => write!(
                f,
                "{both} can't be made one mate: each fixes some of what the other does. Remove \
                 one, or pick other faces or edges for it"
            ),
            Why::Undecided => write!(
                f,
                "whether {both} can both hold is too close to tell at this document's tolerance. \
                 Pick others, or remove one"
            ),
        }
    }
}

/// The later mate of two, or its pair where the two are one mate's.
struct Other<'a>(&'a RowAt, &'a RowAt);

impl core::fmt::Display for Other<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self(row, beside) = self;
        if row.mate == beside.mate {
            write!(f, "{row}")
        } else {
            write!(f, "mate {}", row.mate)
        }
    }
}

/// **An angle in the panel's words**, of three digits: `3°`, `0.0125°`.
pub(crate) struct Degrees(pub(crate) f64);

impl core::fmt::Display for Degrees {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let degrees = self.0.to_degrees();
        if degrees < 1e-4 {
            return f.write_str("less than 0.0001°");
        }
        let (mut places, mut scaled) = (0, degrees);
        while scaled < 100.0 && places < 6 {
            (places, scaled) = (places + 1, scaled * 10.0);
        }
        let said = format!("{degrees:.places$}");
        let said = if said.contains('.') {
            said.trim_end_matches('0').trim_end_matches('.')
        } else {
            &said
        };
        write!(f, "{said}°")
    }
}

/// How far something leans, one too little to be seen in so many words.
struct Lean(f64);

impl core::fmt::Display for Lean {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.0.to_degrees() < 1e-4 {
            f.write_str("by a hair too small to see")
        } else {
            write!(f, "{}", Degrees(self.0))
        }
    }
}

/// **A pair that does not meet where its mate stands the copy**
/// ([`PlacementProposal::apart`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Apart {
    /// The pair's row.
    pub row: usize,
    /// By how much their directions differ, in radians, where they do.
    pub angle: Option<f64>,
    /// How far apart they stand, in metres, where that is known of them: of
    /// two whose directions differ, from the middle of the copy's.
    pub distance: Option<f64>,
    /// What the two are to their mate.
    pub of: ApartOf,
}

/// What a pair that stands apart ([`Apart`]) is to its mate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApartOf {
    /// One after the first, held as far as those before it leave.
    Pair,
    /// Two faces read for the way they look alone, whose distance their mate
    /// does not say.
    Faces,
    /// Two edges, or two round faces, read for the way they run alone.
    Lines,
    /// The points of two frames through an axis and a point, each read for
    /// the way to it from its axis.
    Points,
}

impl Apart {
    /// What the panel says of it, a length in `notation`.
    #[must_use]
    pub fn said(&self, notation: Notation) -> String {
        let angle = self.angle.map(|by| Degrees(by).to_string());
        let distance =
            (self.distance).map(|by| crate::props::computed_text(Dimension::Length, by, notation));
        let differ = if angle.is_some() {
            "angles"
        } else {
            "distances"
        };
        let both: Vec<String> = angle.into_iter().chain(distance).collect();
        let by = both.join(" and ");
        match self.of {
            ApartOf::Faces => format!(
                "these two faces stand {by} apart: they set which way the copy faces, and not how \
                 far apart they are"
            ),
            ApartOf::Lines => format!(
                "these two stand {by} apart: they set which way the copy faces, and not how far \
                 apart they are"
            ),
            ApartOf::Points => format!(
                "the two points stand {by} apart: the axes are held first, and the points set \
                 which way the copy faces"
            ),
            ApartOf::Pair => format!(
                "these two stand {by} apart: the pairs before them are held first, and the two \
                 parts' own {differ} differ"
            ),
        }
    }
}

/// **What the editor says and offers for a draft refused as fixing an
/// equation twice.**
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WayOut {
    /// Two of its mates that contradict each other, where a sense is what
    /// sets them apart.
    pub opposite: Option<Opposite>,
    /// Else why two of them are not made one, where that is known better
    /// than the door says it.
    pub why: Option<Unjoined>,
    /// What one press mends.
    pub one: Option<OneMate>,
}

impl OneMate {
    /// **The offer's button**: the mates by the numbers the panel labels
    /// them with.
    #[must_use]
    pub fn label(&self) -> String {
        let turned = |Turned { row, sense, .. }: &Turned| format!("make {row} {sense}");
        match (&self.says, &self.turned) {
            (Says::Both, Some(turn)) => turned(turn),
            (Says::Both, None) => format!("make {} one mate", Both(self.pair)),
            (Says::One(kept), _) => {
                let said = format!("keep only mate {}", self.pair[*kept].mate);
                match self.turns() {
                    None => said,
                    Some(turn) => format!("{said}, {}", turn.sense),
                }
            }
            (Says::First(held), _) => format!("hold mate {} first", self.pair[*held].mate),
        }
    }

    /// The row read in its other sense, where the mate kept is read off
    /// it.
    fn turns(&self) -> Option<Turned> {
        self.turned.filter(|turned| match self.says {
            Says::Both | Says::First(_) => true,
            Says::One(kept) => self.pair[kept].mate == turned.row.mate,
        })
    }

    /// What the button does, said on hover.
    #[must_use]
    pub fn hover(&self) -> String {
        match self.says {
            Says::Both => format!("{} then hold together, as one mate", Both(self.pair)),
            Says::One(kept) => {
                let [kept, struck] = [kept, 1 - kept].map(|at| self.pair[at].mate);
                let why = match (self.turned, self.turns()) {
                    (Some(_), None) => {
                        format!("mate {struck} asks the copy to face the other way")
                    }
                    _ => format!("mate {kept} already holds what mate {struck} asks"),
                };
                format!("{why}: removes mate {struck}")
            }
            Says::First(held) => {
                let [held, by] = [held, 1 - held].map(|at| self.pair[at].mate);
                format!(
                    "Mate {held} is then kept in full. Mate {by} only turns the copy, and may \
                     leave a gap, which its row says"
                )
            }
        }
    }

    /// **The offer taken**: the row it turns turned, and the rows of the
    /// mate it does without struck out, one draft state, so the editor's next
    /// offer commits it as one step.
    pub fn put(&self, tool: &mut PlacementEditor) {
        if let Some(Turned { row, flip, .. }) = self.turns() {
            tool.set_sense(row.row, flip);
        }
        if let Says::One(kept) = self.says {
            let goes = self.pair[1 - kept].mate;
            // Last first: striking a row that never landed removes it, and
            // the rows after it move up.
            for row in (0..tool.rows().len()).rev() {
                if tool.numbered(row).mate == goes {
                    tool.strike(row, true);
                }
            }
        }
        if let Says::First(held) = self.says {
            tool.hold_first(self.pair[held].row);
        }
    }
}

/// `tool`'s two mates `proposal` writes at `pair`, by the first row of
/// each.
fn numbered(tool: &PlacementEditor, proposal: &PlacementProposal, pair: [usize; 2]) -> [RowAt; 2] {
    let mut at = pair.map(|nth| {
        let rows = &proposal.mates[nth].rows;
        tool.numbered(rows.iter().copied().min().unwrap_or_default())
    });
    at.sort_by_key(|at| at.row);
    at
}

impl WayOut {
    /// **The way out of `tool`'s held draft**, against the landed pair
    /// `doc`, `ev`: empty where the draft is not held as overconstrained.
    /// `solve` is the door's judgement of a change: where the copy stands
    /// once it lands (where it stands now, for one that writes what the
    /// document holds), `None` for a change the door refuses.
    #[must_use]
    pub fn find(
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        tol: Tol,
        tool: &PlacementEditor,
        solve: impl FnOnce(&SessionOp) -> Option<RigidMotion<f64>>,
    ) -> Self {
        let read = (doc, ev, tol);
        if !tool.pending().is_some_and(overconstrained) {
            return Self::default();
        }
        let Some(proposal) = tool.proposal(doc, ev, tol).ok() else {
            return Self::default();
        };
        let asked: Vec<Option<Asked>> = (proposal.mates.iter())
            .map(|mate| Asked::of(read, &proposal, mate))
            .collect();
        if let Some((pair, turned)) = opposite(read, tool, &proposal, &asked) {
            let one = turned.and_then(|turned| {
                let mut agreeing = tool.clone();
                agreeing.set_sense(turned.row.row, turned.flip);
                mended(read, &agreeing, Some(turned), solve)
            });
            let pair = numbered(tool, &proposal, pair);
            return Self {
                opposite: Some(Opposite {
                    pair,
                    turned,
                    offered: one.is_some(),
                }),
                why: None,
                one,
            };
        }
        Self {
            opposite: None,
            why: unjoined(read, tool, &proposal, &asked),
            one: mended(read, tool, None, solve),
        }
    }
}

/// **What one press leaves of `tool`'s draft**, `turned` already turned in
/// it: its mates made one, or the one of its two that says both; `None`
/// where neither lands with the copy where both ask it.
fn mended(
    read: Read<'_>,
    tool: &PlacementEditor,
    turned: Option<Turned>,
    solve: impl FnOnce(&SessionOp) -> Option<RigidMotion<f64>>,
) -> Option<OneMate> {
    let (doc, ev, tol) = read;
    let band = Band::linear(tol).ok()?;
    let proposal = tool.proposal(doc, ev, tol).ok()?;
    let [first, second] = match &proposal.mates[..] {
        [_] => {
            let turned = turned?;
            solve(&proposal.op())?;
            let beside = (0..tool.rows().len())
                .map(|row| tool.numbered(row))
                .find(|at| at.mate != turned.row.mate)?;
            let mut pair = [beside, turned.row];
            pair.sort_by_key(|at| at.row);
            return Some(OneMate {
                pair,
                says: Says::Both,
                turned: Some(turned),
            });
        }
        [first, second] => [first, second],
        _ => return None,
    };
    let (a, b) = (
        Asked::of(read, &proposal, first)?,
        Asked::of(read, &proposal, second)?,
    );
    let implies = |kept: &Asked, other: &Asked| {
        Some(mate_implies(kept.poses()?, other.poses()?, band) == Some(true))
    };
    let pair = numbered(tool, &proposal, [0, 1]);
    // The one kept, by its place in `pair`.
    let place = |mate: &ProposedMate| usize::from(!mate.rows.contains(&pair[0].row));
    let kept = if implies(&a, &b)? {
        place(first)
    } else if implies(&b, &a)? {
        place(second)
    } else {
        // Neither says both. The later held whole is asked for, since the
        // earlier is then held in part.
        let one = held_second(read, first, second)?;
        let offer = OneMate {
            pair,
            says: Says::First(place(second)),
            turned,
        };
        let mut taken = tool.clone();
        offer.put(&mut taken);
        let proposal = taken.proposal(doc, ev, tol).ok()?;
        let [made] = &proposal.mates[..] else {
            return None;
        };
        solve(&proposal.op())?;
        return (made.rows.len() == one.rows.len()).then_some(offer);
    };
    let offer = OneMate {
        pair,
        says: Says::One(kept),
        turned,
    };
    let mut taken = tool.clone();
    offer.put(&mut taken);
    let at = solve(&taken.proposal(doc, ev, tol).ok()?.op())?;
    let held = |asked: &Asked| Some(mate_holds(asked.poses()?, at, band) == Some(true));
    (held(&a)? && held(&b)?).then_some(offer)
}

/// The first two of `proposal`'s mates that ask the copy to face opposite
/// ways, and the row of them that agrees with the other once it is read in
/// its other sense ([`Opposite::turned`]).
fn opposite(
    read: Read<'_>,
    tool: &PlacementEditor,
    proposal: &PlacementProposal,
    asked: &[Option<Asked>],
) -> Option<([usize; 2], Option<Turned>)> {
    let tol = read.2;
    asked.iter().enumerate().find_map(|(later, b)| {
        let b = b.as_ref()?;
        let (earlier, a) = asked[..later].iter().enumerate().find_map(|(at, a)| {
            let a = a.as_ref()?;
            (a.facing(b, tol) == Some(Facing::Opposite)).then_some((at, a))
        })?;
        // Asked again as it would be read, so no sense is named that does
        // not agree. A mate of several pairs turns by the one it holds
        // whole.
        let agrees = |nth: usize, other: &Asked| {
            let row = *proposal.mates[nth].rows.first()?;
            let turned = Turned::of(tool, row)?;
            let mut mate = tool.clone();
            mate.set_sense(row, turned.flip);
            let (doc, ev, tol) = read;
            let proposal = mate.proposal(doc, ev, tol).ok()?;
            let Some(written) = proposal.mates.iter().find(|mate| mate.rows == [row]) else {
                // Read so, it is made one with the other.
                return Some(turned);
            };
            let mate = Asked::of(read, &proposal, written)?;
            (other.facing(&mate, tol) == Some(Facing::Same)).then_some(turned)
        };
        let turned = agrees(later, a).or_else(|| agrees(earlier, b));
        Some(([earlier, later], turned))
    })
}

/// **Why the first two of `proposal`'s mates that repeat an equation are not
/// made one**; `None` where their kinds make no one mate, which the door
/// says.
fn unjoined(
    read: Read<'_>,
    tool: &PlacementEditor,
    proposal: &PlacementProposal,
    asked: &[Option<Asked>],
) -> Option<Unjoined> {
    let (doc, _, tol) = read;
    let band = Band::linear(tol).ok()?;
    let mates = &proposal.mates;
    let kind = |nth: usize| editor_core::mate::pin::side_kind(doc, &mates[nth].mate.on);
    let pairs = (0..mates.len()).flat_map(|b| (0..b).map(move |a| [a, b]));
    let mut repeating = pairs.filter(|&[a, b]| {
        let kinds: Option<Vec<VarKind>> = [a, b].into_iter().map(kind).collect();
        kinds.is_some_and(|kinds| repeat_an_equation(&kinds))
    });
    let [a, b] = repeating.next()?;
    let numbered = numbered(tool, proposal, [a, b]);
    if (doc.node(proposal.door.placement)).is_some_and(pncad::document::Node::is_datum) {
        return Some(Unjoined {
            pair: numbered,
            why: Why::OnADatum,
        });
    }
    let (held, by) = (asked[a].as_ref()?, asked[b].as_ref()?);
    let refused = joined(read, &mates[a], &mates[b]);
    if let Ok(Some(_)) = refused {
        return None;
    }
    let holds = mate_implies(held.poses()?, by.poses()?, band);
    // Which way the two part: what `level` says where their angles agree, and
    // otherwise an entity held twice, or the angles.
    let parts = |level: Why| {
        let alike = (by.heads()).and_then(|heads| stand_alike(held.poses()?, heads, band));
        match (alike, held.parted_by(by)) {
            (Some(true), _) | (_, None) => level,
            (alike, Some(apart)) => match held_twice(tool, [&mates[a], &mates[b]]) {
                Some((side, entity)) => Why::HeldAlready(side, entity),
                None if alike.is_none() => Why::Undecided,
                None => Why::AnglesDiffer(apart),
            },
        }
    };
    // The mate whose axis what the other reads runs along, by its place in
    // `numbered`, which is in the panel's order: `a`'s, or `b`'s.
    let along = |a_has_it: bool| {
        let place = |nth: usize| proposal.mates[nth].rows.iter().min().copied();
        let a_first = place(a) < place(b);
        Some(Why::AlongTheAxis(usize::from(a_first != a_has_it)))
    };
    // `None` where one of the two has no such reading: a point no direction.
    let read_off = || {
        Some(match &refused {
            _ if holds == Some(true) => Why::AddsNothing,
            Err(NoFinerMate::Undecided { .. }) => Why::Undecided,
            Err(NoFinerMate::NotSquare) => Why::OffSquare(held.off_square(by)?),
            Err(NoFinerMate::Misfit { .. }) => parts(Why::Elsewhere),
            // Beside an axis or a pivot, `by` was read for the way it looks.
            Err(NoFinerMate::OneSays { .. } | NoFinerMate::NoFinerPose { .. })
                if facing(read, &mates[a], &mates[b]).is_some() =>
            {
                along(true)?
            }
            Err(NoFinerMate::NoFinerPose { error, .. }) => match &**error {
                // The two do not cross. Of two that are parallel the first holds
                // the direction, and their distance differs; it does not hold
                // that of an axis along its face.
                NodeErrorKind::PoseDegenerate { .. } => {
                    let (on, to) = by.heads()?;
                    let asks = [on, to].map(|dir| PoseValue::Direction { dir });
                    match mate_implies(held.poses()?, (&asks[0], &asks[1]), band) {
                        Some(true) if holds.is_none() => Why::Undecided,
                        Some(true) => parts(Why::Elsewhere),
                        _ => parts(Why::RunsAlong),
                    }
                }
                NodeErrorKind::PoseRead {
                    fault: PoseReadFault::NotOfTheFace { .. },
                    ..
                } => parts(Why::RunsAlong),
                _ => Why::NoOneMate,
            },
            // Faces that an axis picked after them runs along.
            Ok(None)
                if kind(b) == Some(VarKind::Pivot)
                    && looks_across(read, &mates[b], &mates[a]) == Some(true) =>
            {
                Why::RunsAlong
            }
            Ok(None) if facing(read, &mates[b], &mates[a]).is_some() => along(false)?,
            _ => Why::NoOneMate,
        })
    };
    let why = read_off().unwrap_or(Why::NoOneMate);
    Some(Unjoined {
        pair: numbered,
        why,
    })
}

/// The side on which the two mates read one entity, and on the other two:
/// `None` where they read none on either, or the same on both.
fn held_twice(tool: &PlacementEditor, pair: [&ProposedMate; 2]) -> Option<(MateSide, EntityKind)> {
    let shared = |side| {
        let [a, b] = pair.map(|mate| &mate.rows);
        a.iter()
            .flat_map(|&a| b.iter().map(move |&b| (a, b)))
            .find_map(|(a, b)| tool.rows()[a].reads_the_entity_of(&tool.rows()[b], side))
    };
    match [MateSide::On, MateSide::To].map(shared) {
        [Some(entity), None] => Some((MateSide::On, entity)),
        [None, Some(entity)] => Some((MateSide::To, entity)),
        _ => None,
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
        Some(Self { seat })
    }

    /// `proposed`, a mate of `proposal`, read.
    fn of(
        (doc, ev, tol): Read<'_>,
        proposal: &PlacementProposal,
        proposed: &ProposedMate,
    ) -> Option<Self> {
        let onto = (proposal.door.placement, &proposal.target);
        Self::read(doc, ev, tol, onto, proposed.mate.clone())
    }

    /// The mate's `on` in the copy's coordinates and its `to` as the
    /// mate equates it.
    pub(crate) fn poses(&self) -> Option<(&PoseValue<f64>, &PoseValue<f64>)> {
        self.seat.mates().first().map(|(on, to)| (on, to))
    }

    /// Where the copy stands seated on the mate alone.
    pub(crate) fn stands(&self) -> RigidMotion<f64> {
        self.seat.stands()
    }

    /// **Which way round the mate, read with its `to` not turned, stands
    /// with the copy at `at`**: whether `to` is turned for its direction to
    /// run the way the copy's does there. What every row given no sense
    /// opens by. `None` where the two stand square, or the mate brings no
    /// direction together.
    pub(crate) fn turned_at(&self, at: RigidMotion<f64>) -> Option<bool> {
        let (on, to) = self.poses()?;
        let (on, to) = (turned_directions(on), turned_directions(to));
        let along = at.transform_vec(on.first()?.get()).dot(to.first()?.get());
        (along.abs() > LEVEL).then_some(along < 0.0)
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

    /// **The one direction the mate brings together**, the copy's in its own
    /// coordinates and the target's as the mate equates it: a plane's
    /// normal, an axis's, a pivot's or a direction's own. `None` for a mate
    /// that fixes none, or every one.
    pub(crate) fn heads(&self) -> Option<(UnitVec3<f64>, UnitVec3<f64>)> {
        let (on, to) = self.poses()?;
        Some((one_direction(on)?, one_direction(to)?))
    }

    /// **The angle the directions `by` brings together stand apart by, with
    /// this mate in place**, in radians. Where this mate leaves a turn about
    /// one direction, it is how far `by`'s stand from that one on the copy,
    /// less how far they do on the target, which no turn changes. Measured
    /// for words alone.
    fn parted_by(&self, by: &Self) -> Option<f64> {
        let (on, to) = by.heads()?;
        let Some((own_on, own_to)) = self.heads() else {
            let seated = self.seat.stands().transform_vec(on.get());
            // The way round `by` is read is its row's to turn, and no
            // difference of angle.
            return Some(undirected(angle(seated, to.get())));
        };
        Some((angle(own_on.get(), on.get()) - angle(own_to.get(), to.get())).abs())
    }

    /// How far an axis and a plane stand off square on the copy and on what
    /// it meets, in radians.
    fn off_square(&self, by: &Self) -> Option<[f64; 2]> {
        let (own_on, own_to) = self.heads()?;
        let (on, to) = by.heads()?;
        Some([lean(own_on, on), lean(own_to, to)])
    }

    /// **How far a pair of this mate stands apart where the mate stands the
    /// copy**; `None` where the copy holds the pair, or the tolerance cannot
    /// tell. Of a pair whose sense the mate does not read, `either` way
    /// round. `drawn` is where the copy stands now, for two that the turn left
    /// by the mate moves against each other.
    pub(crate) fn leaves_apart(
        &self,
        pair: &Self,
        either: bool,
        drawn: Option<RigidMotion<f64>>,
        tol: Tol,
    ) -> Option<Gap> {
        let band = Band::linear(tol).ok()?;
        let (on, to) = pair.poses()?;
        let turned = either.then(|| to.clone().sense_reversed().ok()).flatten();
        let holds = |to: &PoseValue<f64>| mate_implies(self.poses()?, (on, to), band);
        let misses = [Some(to), turned.as_ref()]
            .into_iter()
            .flatten()
            .all(|to| holds(to) == Some(false));
        if !misses {
            return None;
        }
        // Two that face alike, one way round or the other, differ in place.
        let mut faced = [Some(to), turned.as_ref()].into_iter().flatten();
        let by = faced.find_map(|to| match stands_apart(self.poses()?, (on, to), band)? {
            Gap::Distance(by) => Some(by),
            Gap::Angle(_) => None,
        });
        if let Some(by) = by {
            return Some(Gap::Distance(by));
        }
        // A pivot is cut by a plane or an axis that is meant to be square to
        // what it holds. Square on one part, it stands as far off at every
        // turn as it leans on the other; leaning on both, as far as the turn
        // now is.
        let apart = match self.heads() {
            None => self.parted_by(pair)?,
            Some((own_on, own_to)) => {
                let (on, to) = pair.heads()?;
                let leans = [lean(own_on, on), lean(own_to, to)];
                if leans[0].min(leans[1]) < LEVEL {
                    leans[0].max(leans[1])
                } else {
                    let now = drawn?.transform_vec(on.get());
                    let by = undirected(angle(now, to.get()));
                    return (by > LEVEL).then_some(Gap::Angle(by));
                }
            }
        };
        Some(Gap::Angle(if either { undirected(apart) } else { apart }))
    }

    /// **How far `own`, a point of the copy, stands from the face or the line
    /// that `pair` reads on the target**, where this mate stands the copy;
    /// `None` where it meets it to the tolerance.
    pub(crate) fn leaves_off(&self, pair: &Self, own: Point3<f64>, tol: Tol) -> Option<f64> {
        let (_, to) = pair.poses()?;
        let own = self.stands().transform_point(own);
        let by = editor_core::pose::pose_distance(to, own)?.abs();
        (by > tol.eps()).then_some(by)
    }
}

/// The angle between the lines two directions run along, in radians.
fn lean(a: UnitVec3<f64>, b: UnitVec3<f64>) -> f64 {
    undirected(angle(a.get(), b.get()))
}

/// The angle between two lines whose directions stand `turned` apart.
fn undirected(turned: f64) -> f64 {
    turned.min(core::f64::consts::PI - turned)
}

/// The angle between two unit vectors, in radians.
fn angle(a: Vec3<f64>, b: Vec3<f64>) -> f64 {
    // atan2: user — an angle the user states or reads
    pncad::geom_core::Real::atan2(a.cross(b).norm(), a.dot(b))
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
