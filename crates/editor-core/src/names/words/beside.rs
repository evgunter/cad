//! **Entities said beside one another**: the words a check's headline and
//! its buttons say its faces and edges by.
//!
//! Each is said by its own words ([`super::own`]): its role, and the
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
//! - An entity that came in through an instance is said as that instance's
//!   copy of it ([`super::LeafRole`]), so copies of one part read apart by
//!   their instances: "pin 1's copy of the end cap of Extrude 1".
//! - Two entities of one body still alike are one and "another such face".

use crate::spoken::{SiteSpeaker, Speaker};
use crate::var::VarId;
use crate::{RecipeNodeId, Sentence, StableName, sentence};

/// An entity to be said beside others: its name, and the body it is read
/// off, as the read and which member of it.
#[derive(Clone, Copy)]
pub(crate) struct Entity<'n> {
    /// The read, a variable of the document the name is spelled in.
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
/// own: their names and reads are then the part's document's, whatever
/// this one holds under the same ids.
pub(crate) fn told_apart(
    entities: &[Entity<'_>],
    part: Option<RecipeNodeId>,
    by: Speaker<'_>,
) -> Vec<Sentence> {
    // Each is said where it is read; a part's own, at its instance.
    let said_by: Vec<SiteSpeaker<'_>> = entities
        .iter()
        .map(|e| part.map_or_else(|| by.through(e.read), |instance| by.at(instance)))
        .collect();
    let held: Vec<Held> = entities
        .iter()
        .map(|e| Held {
            feature: crate::names::role_leaf(e.name).node,
            read: e.read,
            member: e.member,
            carried: super::carried(e.name),
        })
        .collect();
    // The node that made each, and what tells it from another's as shown.
    let features: Vec<(Sentence, String)> = entities
        .iter()
        .zip(&said_by)
        .map(|(entity, &by)| super::made_by(entity.name, by))
        .collect();
    let mut said: Vec<Sentence> = entities
        .iter()
        .enumerate()
        .map(|(i, entity)| {
            let (feature, shown) = &features[i];
            // The bodies whose feature is shown as this one's is, each once.
            let mut alike: Vec<&Held> = Vec::new();
            for (other, (_, theirs)) in held.iter().zip(&features) {
                if theirs == shown && !alike.contains(&other) {
                    alike.push(other);
                }
            }
            let which = alike.iter().position(|&h| *h == held[i]).unwrap_or(0);
            let copies = alike.iter().all(|h| h.feature == held[i].feature);
            let of = match alike.len() {
                1 => feature.clone(),
                _ if copies && part.is_none() && named_apart(&alike, by) => {
                    let own = super::own(entity.name, said_by[i], feature.clone());
                    return sentence!(own, " in ", by.read(entity.read));
                }
                _ if copies => sentence!(ordinal(which), " copy of ", feature),
                _ => sentence!(ordinal(which), " ", feature),
            };
            super::own(entity.name, said_by[i], of)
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
