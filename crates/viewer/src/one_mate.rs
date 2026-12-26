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
//! held whole; the second is where only that order makes one. The editor
//! asks it as it derives a draft's bundle, so the door only sees the one
//! mate, and a row given no sense is read the way round it stands with the
//! first in place ([`opened_beside`]).
//!
//! # Why two do not join
//!
//! A draft still refused as fixing an equation twice is told why
//! ([`Unjoined`]): the second adds nothing, the two bodies' angles differ
//! (by how much is measured here, for the words alone), or the tolerance
//! cannot tell. [`WayOut`] offers what one press mends, only where the
//! draft then lands: the one mate of the two that says both, or the sense
//! that agrees where the two ask the copy to face opposite ways.
//!
//! What a mate means, and which pose two make, is the kernel's
//! ([`mate_holds`], [`mate_implies`], [`finer_mate`]); this module holds
//! no account of its own.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use editor_core::mate::seat::{self, Seat};
use editor_core::mate::{
    NoFinerMate, finer_mate, finer_written, mate_holds, mate_implies, repeat_an_equation,
};
use editor_core::pose::{CutOf, PoseConstruction, PoseReadFault, PoseValue};
use pncad::document::{
    Doc, EditError, Evaluation, Formula, Mate, MateFault, Mating, NodeErrorKind, Orientation,
    ProfileProgram, RecipeNodeId, VarKind,
};
use pncad::geom_core::linalg::{Affine3, UnitVec3, Vec3};
use pncad::geom_core::{Band, Tol};

use crate::placement::{PlacementEditor, PlacementProposal, ProposedMate, RowAt, as_mating};
use crate::session::{PlaceTarget, Refusal, SessionOp};

/// The landed pair a draft is read against, and its tolerance.
type Read<'a> = (&'a Doc<ProfileProgram>, &'a Evaluation<f64>, Tol);

/// **`held` and `by` as the one mate that says both** ([`finer_mate`]),
/// `held` whole, or `by` where only that order makes one; `None` where
/// neither does.
///
/// # Errors
///
/// Why the kernel writes none ([`NoFinerMate`]).
pub(crate) fn joined(
    (doc, ev, tol): Read<'_>,
    held: &ProposedMate,
    by: &ProposedMate,
) -> Result<Option<ProposedMate>, NoFinerMate> {
    for [held, by] in [[held, by], [by, held]] {
        let read = [held, by].map(|mate| as_mating(doc, &mate.mate));
        if let Some(one) = finer_mate(doc, ev, (&read[0], &read[1]), tol)? {
            return Ok(Some(said(one, held, by)));
        }
    }
    Ok(None)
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
        on: both(&held.on, &by.on),
        to: both(&held.to, &by.to),
    }
}

/// **The ways round `next`, a mate read in no sense, may open beside
/// `mate`**, each whether its `to` is turned: the way it stands once the
/// copy is seated on `mate`, the least turn from there, two faces as far
/// from either read level. An axis is read off an edge that runs either way,
/// so its other sense is tried too. Empty where the two make no one mate,
/// or do not read.
pub(crate) fn opened_beside(
    read: Read<'_>,
    onto: (RecipeNodeId, &PlaceTarget),
    mate: &ProposedMate,
    next: &ProposedMate,
) -> Vec<bool> {
    let (doc, ev, tol) = read;
    let makes_one = joined_as_written(doc, mate, next).is_some()
        || joined_as_written(doc, next, mate).is_some();
    if !makes_one {
        return Vec::new();
    }
    let asked = |mate: &ProposedMate| Asked::read(doc, ev, tol, onto, mate.mate.clone());
    let Some((held, (on, to))) = asked(mate).and_then(|held| Some((held, asked(next)?.heads()?)))
    else {
        return Vec::new();
    };
    let turned = (held.seat.stands().linear * on.get()).dot(to.get()) < -LEVEL;
    match editor_core::mate::pin::side_kind(doc, &next.mate.on) {
        Some(VarKind::Axis) => vec![turned, !turned],
        _ => vec![turned],
    }
}

/// How nearly square to each other two directions are read as neither way
/// round: a gesture's choice, which nothing is decided by.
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
    /// An axis and a plane this many radians off square, at one angle on
    /// both parts.
    OffSquare(f64),
    /// They stand at one angle, and at another distance.
    Elsewhere,
    /// An edge that runs along a face and is none of its own.
    RunsAlong,
    /// The tolerance cannot tell whether one mate holds both.
    Undecided,
    /// A pivot, and faces that run along its axis: what is left is the turn,
    /// which no one mate of the two ends. The pivot is this one of the pair.
    TurnLeft(usize),
    /// A datum's, whose near sides are its own frame's roles alone.
    OnADatum,
}

impl core::fmt::Display for Unjoined {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { pair, why } = self;
        let [first, second] = pair;
        let both = Both(*pair);
        match why {
            Why::AddsNothing => write!(
                f,
                "{} adds nothing to where mate {} already puts the copy. Remove it, or, to check \
                 that the two also meet there, add an assertion instead",
                Other(second, first),
                first.mate
            ),
            Why::AnglesDiffer(by) => write!(
                f,
                "{both} can't both hold: with mate {} in place, what {} brings together stands {} \
                 apart, because the two parts' own angles differ. Pick others, or remove one",
                first.mate,
                Other(second, first),
                Degrees(*by)
            ),
            Why::OffSquare(by) => write!(
                f,
                "{both} can't be made one: the edge or axis leans {} off square to the face. Pick \
                 others, or remove one and make the other a frame mate, which reads an edge and a \
                 corner",
                Degrees(*by)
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
            Why::TurnLeft(pivot) => {
                let (pivot, flats) = (pair[*pivot].mate, pair[1 - *pivot].mate);
                write!(
                    f,
                    "{both} can't be made one: mate {pivot} leaves only the copy's turn, and a \
                     pair of faces can't set that. Remove mate {flats}, and set the turn by its \
                     number, `spin`"
                )
            }
            Why::OnADatum => write!(
                f,
                "{both} each fix some of the same, and a datum's mates are not made one. Remove \
                 one, or make the other a frame mate, which sets the whole of the datum"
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

/// **What the panel says of a landed pair that no longer meets where its
/// mate stands the copy** ([`PlacementProposal::apart`]).
pub(crate) fn said_apart_by(by: f64) -> String {
    format!(
        "these two stand {} apart: the pairs before them are held first, and the two parts' own \
         angles differ",
        Degrees(by)
    )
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
        }
    }

    /// The row read in its other sense, where the mate kept is read off
    /// it.
    fn turns(&self) -> Option<Turned> {
        self.turned.filter(|turned| match self.says {
            Says::Both => true,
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
        solve: impl FnOnce(&SessionOp) -> Option<Affine3<f64>>,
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
    solve: impl FnOnce(&SessionOp) -> Option<Affine3<f64>>,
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
        return None;
    };
    let offer = OneMate {
        pair,
        says: Says::One(kept),
        turned,
    };
    let mut taken = tool.clone();
    offer.put(&mut taken);
    let at = solve(&taken.proposal(doc, ev, tol).ok()?.op())?;
    let held = |asked: &Asked| Some(mate_holds(asked.poses()?, &at, band) == Some(true));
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
    let differ = || held.parted_by(by).filter(|by| *by > LEVEL);
    let refused = joined(read, &mates[a], &mates[b]);
    let why = match &refused {
        Ok(Some(_)) => return None,
        Err(NoFinerMate::Undecided { .. }) => Why::Undecided,
        Err(NoFinerMate::NotSquare) => Why::OffSquare(held.off_square(by)?),
        Err(NoFinerMate::Misfit { .. }) => differ().map_or(Why::Elsewhere, Why::AnglesDiffer),
        Err(NoFinerMate::NoFinerPose { error, .. }) => match &**error {
            NodeErrorKind::PoseDegenerate {
                construction: PoseConstruction::Cut { cut },
            } => match (differ(), cut) {
                (Some(by), _) => Why::AnglesDiffer(by),
                (None, CutOf::PlaneByPlane | CutOf::FlagByPlane) => Why::AddsNothing,
                (None, CutOf::PlaneByAxis | CutOf::AxisByPlane) => Why::RunsAlong,
            },
            NodeErrorKind::PoseRead {
                fault: PoseReadFault::NotOfTheFace { .. },
                ..
            } => differ().map_or(Why::RunsAlong, Why::AnglesDiffer),
            _ => return None,
        },
        // No one mate, or one of the two says it: the later adds nothing
        // where the earlier holds what it asks.
        _ if mate_implies(held.poses()?, by.poses()?, band) == Some(true) => Why::AddsNothing,
        _ => {
            let pivot = [a, b]
                .iter()
                .position(|&nth| kind(nth) == Some(VarKind::Pivot))?;
            let runs_along =
                |(own, by): (UnitVec3<f64>, UnitVec3<f64>)| own.get().dot(by.get()).abs() < LEVEL;
            let ((own_on, own_to), (on, to)) = (held.heads()?, by.heads()?);
            let flats = kind([a, b][1 - pivot]) == Some(VarKind::Plane);
            let along = runs_along((own_on, on)) && runs_along((own_to, to));
            let place = |nth: usize| proposal.mates[nth].rows.iter().min().copied();
            // `numbered` is in the panel's order.
            let first = place([a, b][pivot]) < place([a, b][1 - pivot]);
            (flats && along).then_some(Why::TurnLeft(usize::from(!first)))?
        }
    };
    Some(Unjoined {
        pair: numbered,
        why,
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

    /// **The one direction the mate brings together**, the copy's in its own
    /// coordinates and the target's as the mate equates it: a plane's
    /// normal, an axis's, a pivot's or a direction's own. `None` for a mate
    /// that fixes none, or every one.
    pub(crate) fn heads(&self) -> Option<(UnitVec3<f64>, UnitVec3<f64>)> {
        let (on, to) = self.poses()?;
        Some((heading(on)?, heading(to)?))
    }

    /// **The angle the directions `by` brings together stand apart by, with
    /// this mate in place**, in radians. Where this mate leaves a turn about
    /// one direction, it is how far `by`'s stand from that one on the copy,
    /// less how far they do on the target, which no turn changes. Measured
    /// for words alone.
    fn parted_by(&self, by: &Self) -> Option<f64> {
        let (on, to) = by.heads()?;
        let Some((own_on, own_to)) = self.heads() else {
            let seated = self.seat.stands().linear * on.get();
            return Some(angle(seated, to.get()));
        };
        Some((angle(own_on.get(), on.get()) - angle(own_to.get(), to.get())).abs())
    }

    /// How far an axis and a plane stand off square, in radians.
    fn off_square(&self, by: &Self) -> Option<f64> {
        let (own, _) = self.heads()?;
        let (on, _) = by.heads()?;
        let lean = angle(own.get(), on.get());
        Some(lean.min(core::f64::consts::PI - lean))
    }

    /// **The angle a pair of this mate stands apart by where the mate stands
    /// the copy**, in radians; `None` where the copy holds the pair, or the
    /// tolerance cannot tell. Of a pair whose sense the mate does not read,
    /// `either` way round.
    pub(crate) fn leaves_apart(&self, pair: &Self, either: bool, tol: Tol) -> Option<f64> {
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
        // A pivot is cut by a plane or an axis that is meant to be square to
        // what it holds: how far off that it is on either part says it.
        let apart = match self.heads() {
            None => self.parted_by(pair)?,
            Some((own_on, own_to)) => {
                let (on, to) = pair.heads()?;
                let off = |own: UnitVec3<f64>, by: UnitVec3<f64>| {
                    let lean = angle(own.get(), by.get());
                    lean.min(core::f64::consts::PI - lean)
                };
                off(own_on, on).max(off(own_to, to))
            }
        };
        Some(if either {
            apart.min(core::f64::consts::PI - apart)
        } else {
            apart
        })
    }
}

/// The one direction of a pose that has one.
fn heading(pose: &PoseValue<f64>) -> Option<UnitVec3<f64>> {
    match pose {
        PoseValue::Plane { normal, .. } => Some(*normal),
        PoseValue::Axis(line) => Some(line.dir()),
        PoseValue::Direction { dir } | PoseValue::Pivot { dir, .. } => Some(*dir),
        PoseValue::Point { .. } | PoseValue::Flag(_) | PoseValue::Frame(_) => None,
    }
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
