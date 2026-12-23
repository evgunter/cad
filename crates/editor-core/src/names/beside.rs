//! **Entities said beside one another**: the words a check's headline and
//! its buttons say its faces and edges by.
//!
//! Each is said by its own words ([`words::own`]): its role, and the
//! feature that made it, without the joins its name carries or what its
//! role cites. A name so shortened can read as another's, and a reader who
//! keeps ids out of plain view is shown fewer differences still
//! ([`Sentence::shown`]), so one rule holds over what is shown: **where two
//! different things would read alike, their words say they are two**.
//!
//! - Two bodies that hold one feature are two copies of it, whether or not
//!   the entities said of them differ: "the end cap of one copy of Extrude
//!   1", "the end cap of another copy of Extrude 1"; each by the body it is
//!   read in where a reader can tell every one by it ("the end cap of
//!   Extrude 1 in left", "… in Split 1's above").
//! - Two features shown alike are one and another: "the end cap of one
//!   Extrude", "the end cap of another Extrude".
//! - Two entities of one body still alike are one and "another such face".

use super::words;
use crate::spoken::Speaker;
use crate::var::VarId;
use crate::{RecipeNodeId, Sentence, StableName, sentence};

/// An entity to be said beside others: its name, and the body it is read
/// off, as the read and which member of it.
#[derive(Clone, Copy)]
pub(crate) struct Entity<'n> {
    /// The read.
    pub(crate) read: VarId,
    /// Which member of what the read holds.
    pub(crate) member: u32,
    /// The entity's name there.
    pub(crate) name: &'n StableName,
}

/// The body an entity is of: its feature as one body holds it. Two bodies
/// holding one feature are told apart by the read, and within one read by
/// the reads its name was carried through on the way there.
#[derive(PartialEq, Eq)]
struct Held {
    feature: RecipeNodeId,
    read: VarId,
    member: u32,
    carried: Vec<(RecipeNodeId, VarId)>,
}

/// **`entities` in words, told apart** (module docs), in their order.
///
/// `part` is the instance they entered through where they are a part's
/// own: their names are then spelled in the part's document, which holds
/// features this speaker does not, so each is said as a piece of the
/// instance.
pub(crate) fn told_apart(
    entities: &[Entity<'_>],
    part: Option<RecipeNodeId>,
    by: Speaker<'_>,
) -> Vec<Sentence> {
    let held: Vec<Held> = entities
        .iter()
        .map(|e| Held {
            feature: super::role_leaf(e.name).node,
            read: e.read,
            member: e.member,
            carried: words::carried(e.name),
        })
        .collect();
    let feature = |of: &Held| match part {
        Some(instance) if by.spoken(of.feature).kind().is_none() => {
            (sentence!(by.node(instance)), true)
        }
        _ => (sentence!(by.node(of.feature)), false),
    };
    let features: Vec<(Sentence, bool)> = held.iter().map(feature).collect();
    let mut said: Vec<Sentence> = entities
        .iter()
        .enumerate()
        .map(|(i, entity)| {
            let (feature, piece) = &features[i];
            let shown = feature.shown();
            // The bodies whose feature is shown as this one's is, each once.
            let mut alike: Vec<&Held> = Vec::new();
            for (other, (theirs, _)) in held.iter().zip(&features) {
                if theirs.shown() == shown && !alike.contains(&other) {
                    alike.push(other);
                }
            }
            let which = alike.iter().position(|&h| *h == held[i]).unwrap_or(0);
            let copies = alike.iter().all(|h| h.feature == held[i].feature);
            let of = match (alike.len(), piece) {
                (1, false) => feature.clone(),
                (1, true) => sentence!("a piece of ", feature),
                (_, true) => sentence!(ordinal(which), " piece of ", feature),
                (_, false) if copies && named_apart(&alike, by) => {
                    let own = words::own(entity.name, by, feature.clone());
                    return sentence!(own, " in ", by.read(entity.read));
                }
                (_, false) if copies => sentence!(ordinal(which), " copy of ", feature),
                (_, false) => sentence!(ordinal(which), " ", feature),
            };
            words::own(entity.name, by, of)
        })
        .collect();
    let same = |i: usize, j: usize| held[i] == held[j] && entities[i].name == entities[j].name;
    such(&mut said, same, |i| entities[i].name.kind.noun());
    said
}

/// Whether a reader can tell every one of `bodies` by what it is read as.
fn named_apart(bodies: &[&Held], by: Speaker<'_>) -> bool {
    let mut shown: Vec<String> = Vec::new();
    for body in bodies {
        let read = by.read(body.read);
        if !by.tells(body.read) || shown.contains(&read.shown()) {
            return false;
        }
        shown.push(read.shown());
    }
    true
}

/// **Each of `said` that is still shown as an earlier, different one is,
/// said as another such thing**: the whole says which.
pub(crate) fn such(
    said: &mut [Sentence],
    same: impl Fn(usize, usize) -> bool,
    noun: impl Fn(usize) -> &'static str,
) {
    let shown: Vec<String> = said.iter().map(Sentence::shown).collect();
    for i in 1..said.len() {
        let mut earlier: Vec<usize> = Vec::new();
        for j in 0..=i {
            if shown[j] == shown[i] && !earlier.iter().any(|&k| same(k, j)) {
                earlier.push(j);
            }
        }
        let which = earlier.iter().position(|&k| same(k, i)).unwrap_or(0);
        if which > 0 {
            said[i] = Sentence::from(format!("{} such {}", ordinal(which), noun(i)));
        }
    }
}

/// Which of several things said alike, counted from zero, as the words
/// before what they are said by.
pub(crate) fn ordinal(which: usize) -> String {
    match which {
        0 => "one".to_owned(),
        1 => "another".to_owned(),
        2 => "a third".to_owned(),
        3 => "a fourth".to_owned(),
        more => format!("yet another ({})", more + 1),
    }
}
