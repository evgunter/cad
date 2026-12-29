//! **Which operand faces a face of a boolean result holds area of**, of
//! those it is made of ([`FaceDescent::held`]).
//!
//! The naming's rows state the history of a KEY: which operand face a key
//! was cut or grafted from, which key a merge kept, which key a parting
//! minted. For most faces that is the history of the region too, since a
//! fragment lies inside its operand face and a merge keeps every face it
//! glues. It is not where a merged face is parted afterwards
//! (`super::slit`): the piece takes its key from the one that the merge
//! kept, and may lie in any other face of the group, in several, or in one
//! that reaches over the line. No row says which, as the merge does not know
//! the line and the parting does not know the faces that the merge glued.
//!
//! So where a merged face was parted, the finished pieces are read against
//! the group's operand faces, by area ([`PartedRegions::read`]). A line that
//! the face was parted along holds no area, and belongs to the operand faces
//! that it runs in or along. A face that it meets at a point alone lost
//! nothing of it. All of it is read once, where the naming and the body are
//! final, and every reader takes the answer from here.
//!
//! **A cut by several solids that touch** leaves the same question open with
//! no parting. The solids are united first, and a face of the united tool may
//! be the merge of flush faces of two of them. A region of the cut that holds
//! that face lies in one of the two, or in both. What it holds is read against
//! the tool's own faces, and the answer is stored here with the partings'
//! ([`PartedRegions::stated`]).

use std::collections::{BTreeMap, BTreeSet};

use geom_core::Band;

use super::holdings::HeldRefusal;
use super::overlap::{CarrierRegion, OverlapRefusal, RegionCell, RegionMeets, region_meeting};
use super::{BooleanNaming, BooleanOp, LostRegions, Operand};
use crate::body::Body;
use crate::entity::FaceKey;

/// **An operand's face**, in the op's input keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FaceSource {
    /// The operand.
    pub operand: Operand,
    /// Its face.
    pub root: FaceKey,
}

/// What one region holds of the operand faces it may hold.
#[derive(Clone, Debug)]
struct RegionRead {
    /// Every operand face that it may hold: those that the merged face it
    /// lies in was made of.
    group: BTreeSet<FaceSource>,
    /// Those the region holds, or why one could not be read.
    held: Result<BTreeSet<FaceSource>, HeldRefusal>,
}

/// **What each region holds that a key's history leaves open** (module docs):
/// a piece of a merged face that was parted, a line it was parted along, and a
/// region of a cut under a face that several solids of the tool made. Its
/// default is of a body with no such region.
#[derive(Clone, Debug)]
pub struct PartedRegions(Regions);

#[derive(Clone, Debug)]
enum Regions {
    /// The partings that a boolean made, before it leaves the door: each
    /// `(piece, face a parting divided it off)`, result keys. What a face
    /// holds has no answer yet.
    Unread(Vec<(FaceKey, FaceKey)>),
    /// What was read.
    Read {
        /// Finished face → what it holds.
        faces: BTreeMap<FaceKey, RegionRead>,
        /// A discard row, by its place in [`BooleanNaming::discards`] → what
        /// holds its region: a line's, and a face's where the operand face
        /// that it was cut from is one of several ([`PartedRegions::stated`]).
        lost: BTreeMap<usize, RegionRead>,
    },
}

/// **Which of the faces `among` a region meets**, by area or, for a line, along
/// a length (`how`): the one reading behind what a face or a lost region holds,
/// wherever a key's history leaves several faces open. A pair's operand
/// faces ([`PartedRegions::read`]), a fold's member faces and the faces of a
/// cut's tool are each asked here.
///
/// `standing` gives a face of `among` in the body that it is read on, in the
/// sense that the result holds it. That body is an INPUT of the operation, and
/// the region is read where the operation left it: nothing between the two may
/// move the region or merge it with another, and each caller says why nothing
/// did.
///
/// # Errors
///
/// The first face that could not be read against the region, with why. No answer
/// stands in for it: a face that may be held is neither held nor left out.
pub(super) fn met_by<'b, K: Copy + Ord, T: geom_brep::ScalarLanes>(
    region: CarrierRegion<'_, T>,
    how: RegionMeets,
    among: impl IntoIterator<Item = K>,
    standing: impl Fn(K) -> CarrierRegion<'b, T>,
    band: Band,
) -> Result<BTreeSet<K>, (K, OverlapRefusal)> {
    let mut met = BTreeSet::new();
    for face in among {
        let read = region_meeting(region, standing(face), band);
        if read
            .and_then(|m| m.at_least(how))
            .map_err(|why| (face, why))?
        {
            met.insert(face);
        }
    }
    Ok(met)
}

impl Default for PartedRegions {
    fn default() -> Self {
        Self(Regions::Read {
            faces: BTreeMap::new(),
            lost: BTreeMap::new(),
        })
    }
}

impl PartedRegions {
    /// The partings' divisions, not read yet.
    pub(super) fn of_divisions(divided: Vec<(FaceKey, FaceKey)>) -> Self {
        Self(Regions::Unread(divided))
    }

    /// **Reads the pieces and lines of every merged face that was parted**
    /// against the operand faces it was merged from. Which faces those are is
    /// read through every merge and parting, in whatever order they came, so
    /// that a piece merged again is read as the face it ended in. A piece is
    /// read on the operands as the op was given them: an op divides, merges and
    /// parts faces, and moves none.
    ///
    /// A group of one operand face is not asked: each piece lies inside it.
    pub(super) fn read<T: geom_brep::ScalarLanes>(
        op: BooleanOp,
        naming: &BooleanNaming,
        body: &Body<T>,
        operands: [&Body<T>; 2],
        lost: &LostRegions<T>,
        band: Band,
    ) -> Self {
        let Regions::Unread(divided) = &naming.parted.0 else {
            return naming.parted.clone();
        };
        let descent = FaceDescent::of(naming);
        let member = |s: FaceSource| {
            CarrierRegion::new(
                operands[s.operand.index()],
                RegionCell::Face(s.root),
                op.holds_turned(s.operand),
            )
        };
        let read = |group: &BTreeSet<FaceSource>, region: CarrierRegion<'_, T>, how| {
            let held = met_by(region, how, group.iter().copied(), member, band).map_err(
                |(source, refusal)| HeldRefusal::Overlap {
                    member_face: source.member_face(),
                    refusal,
                },
            )?;
            match group.first() {
                // Each region is part of the group's, so one of them holds it.
                Some(first) if held.is_empty() => Err(HeldRefusal::NotUnder {
                    member_face: first.member_face(),
                }),
                _ => Ok(held),
            }
        };
        let (mut faces, mut lines) = (BTreeMap::new(), BTreeMap::new());
        for joined in descent.parted_groups(divided) {
            let group: BTreeSet<FaceSource> = joined.iter().map(|&f| descent.source(f)).collect();
            if group.len() < 2 {
                continue;
            }
            for &f in joined.iter().filter(|&&f| body.get_face(f).is_some()) {
                let held = read(&group, CarrierRegion::face(body, f), RegionMeets::Area);
                let group = group.clone();
                faces.insert(f, RegionRead { group, held });
            }
            for (place, row) in naming.discards.iter().enumerate() {
                if !matches!(row.region, RegionCell::Line(_))
                    || !joined
                        .iter()
                        .any(|&f| descent.clone_key(f) == (row.operand, row.face))
                {
                    continue;
                }
                let held = read(&group, lost.of(row).region(), RegionMeets::Edges);
                let group = group.clone();
                lines.insert(place, RegionRead { group, held });
            }
        }
        Self(Regions::Read { faces, lost: lines })
    }

    /// What piece `f` holds, refused: a test's fixture for a reading that
    /// gave no verdict.
    #[cfg(test)]
    pub(super) fn refuse(&mut self, f: FaceKey, refusal: HeldRefusal) {
        match &mut self.0 {
            Regions::Unread(_) => unread(),
            Regions::Read { faces, .. } => {
                let read = faces.get_mut(&f).unwrap_or_else(|| {
                    unreachable!("{f:?} is no piece of a merged face that was parted")
                });
                read.held = Err(refusal);
            }
        }
    }

    /// **What was read, stated in other faces**: a cut's by its material, in the
    /// faces of its tool. Of each finished face, and of each discard row by its
    /// place, what it may hold and what it holds; one left out holds the face
    /// that its key's history says.
    pub(super) fn stated(
        faces: impl IntoIterator<Item = (FaceKey, StatedRead)>,
        lost: impl IntoIterator<Item = (usize, StatedRead)>,
    ) -> Self {
        let read = |(group, held)| RegionRead { group, held };
        Self(Regions::Read {
            faces: faces.into_iter().map(|(f, r)| (f, read(r))).collect(),
            lost: lost.into_iter().map(|(row, r)| (row, read(r))).collect(),
        })
    }
}

/// What a region may hold, and what it holds ([`PartedRegions::stated`]).
pub(super) type StatedRead = (
    BTreeSet<FaceSource>,
    Result<BTreeSet<FaceSource>, HeldRefusal>,
);

/// What asks of a parting what nothing has read.
#[track_caller]
fn unread() -> ! {
    unreachable!(
        "what a boolean's faces hold is asked before its partings are read, which the door does \
         once the naming and the body are final"
    )
}

impl FaceSource {
    /// It as a pair's member face: operand A at place 0, B at place 1.
    #[must_use]
    pub fn member_face(self) -> super::MemberFace {
        (self.operand.index(), self.root)
    }
}

/// **Which operand faces each face of a boolean result holds**, of those
/// it is made of (module docs). A dropped face that a kept one holds as well
/// is in [`super::Holdings`], which reads this.
pub struct FaceDescent<'n> {
    naming: &'n BooleanNaming,
    inv_faces: BTreeMap<FaceKey, FaceKey>,
    merged: BTreeMap<FaceKey, &'n [FaceKey]>,
}

impl<'n> FaceDescent<'n> {
    /// The descent `naming` records.
    pub fn of(naming: &'n BooleanNaming) -> Self {
        Self {
            naming,
            inv_faces: naming.graft_faces.iter().map(|&(s, d)| (d, s)).collect(),
            merged: naming
                .merge_groups
                .iter()
                .map(|(kept, absorbed)| (*kept, absorbed.as_slice()))
                .collect(),
        }
    }

    /// **The operand faces that finished face `f` is made of and holds area
    /// of**, at least one.
    ///
    /// # Errors
    ///
    /// Where `f`'s region was read, and whether it holds one of the faces it
    /// may hold could not be: a piece of a merged face that was parted, or a
    /// face of a cut under several faces of its tool.
    ///
    /// # Panics
    ///
    /// As [`BooleanNaming::operand_of`], and for the naming of a boolean
    /// that has not left the door, whose partings are not read.
    #[track_caller]
    pub fn held(&self, f: FaceKey) -> Result<BTreeSet<FaceSource>, HeldRefusal> {
        match self.regions().0.get(&f) {
            Some(read) => read.held.clone(),
            None => Ok(self.whole(f)),
        }
    }

    /// Every operand face that finished face `f` may hold: what it holds
    /// ([`Self::held`]), and where its region was read, all that it was read
    /// against, each on `f`'s carrier.
    #[track_caller]
    pub(super) fn among(&self, f: FaceKey) -> BTreeSet<FaceSource> {
        match self.regions().0.get(&f) {
            Some(read) => read.group.clone(),
            None => self.whole(f),
        }
    }

    /// The operand faces that the region of discard row `row` held; of a
    /// line, those that it runs in or along.
    ///
    /// # Errors
    ///
    /// Where the region was read, and whether it holds one of the faces it may
    /// have held could not be: a line in a merged face, or a region of a cut
    /// under several faces of its tool.
    #[track_caller]
    pub(super) fn lost(&self, row: usize) -> Result<BTreeSet<FaceSource>, HeldRefusal> {
        match self.regions().1.get(&row) {
            Some(read) => read.held.clone(),
            None => {
                let d = &self.naming.discards[row];
                Ok(BTreeSet::from([self.clone_source(d.operand, d.face)]))
            }
        }
    }

    /// Every operand face that the region of discard row `row` may have held.
    #[track_caller]
    pub(super) fn lost_among(&self, row: usize) -> BTreeSet<FaceSource> {
        match self.regions().1.get(&row) {
            Some(read) => read.group.clone(),
            None => {
                let d = &self.naming.discards[row];
                BTreeSet::from([self.clone_source(d.operand, d.face)])
            }
        }
    }

    /// What was read of the partings, by finished face and by discard row.
    #[track_caller]
    fn regions(&self) -> (&BTreeMap<FaceKey, RegionRead>, &BTreeMap<usize, RegionRead>) {
        match &self.naming.parted.0 {
            Regions::Unread(_) => unread(),
            Regions::Read { faces, lost } => (faces, lost),
        }
    }

    /// The operand faces of `f` and of every face it absorbed.
    #[track_caller]
    fn whole(&self, f: FaceKey) -> BTreeSet<FaceSource> {
        let absorbed = self.merged.get(&f).copied().unwrap_or_default();
        core::iter::once(&f)
            .chain(absorbed)
            .map(|&g| self.source(g))
            .collect()
    }

    /// The faces that merges and partings join to one another, in result
    /// keys, of each set that a parting divided or drew a line in: `divided`
    /// is each `(piece, face it was divided off)`.
    fn parted_groups(&self, divided: &[(FaceKey, FaceKey)]) -> Vec<BTreeSet<FaceKey>> {
        let mut beside: BTreeMap<FaceKey, Vec<FaceKey>> = BTreeMap::new();
        let merged = self
            .merged
            .iter()
            .flat_map(|(&kept, absorbed)| absorbed.iter().map(move |&f| (f, kept)));
        for (f, g) in merged.chain(divided.iter().copied()) {
            beside.entry(f).or_default().push(g);
            beside.entry(g).or_default().push(f);
        }
        let mut groups: Vec<BTreeSet<FaceKey>> = Vec::new();
        // A face parted along a line that leaves it whole is a group too: the
        // line is read in it.
        let slit = self
            .naming
            .discards
            .iter()
            .filter(|d| matches!(d.region, RegionCell::Line(_)))
            .flat_map(|d| self.result_keys(d.operand, d.face));
        for first in divided.iter().map(|&(piece, _)| piece).chain(slit) {
            if groups.iter().any(|g| g.contains(&first)) {
                continue;
            }
            let (mut group, mut next) = (BTreeSet::from([first]), vec![first]);
            while let Some(f) = next.pop() {
                next.extend(
                    beside
                        .get(&f)
                        .into_iter()
                        .flatten()
                        .filter(|&&g| group.insert(g)),
                );
            }
            groups.push(group);
        }
        groups
    }

    /// The result keys of `f`, a face in `operand`'s clone keys.
    fn result_keys(&self, operand: Operand, f: FaceKey) -> Vec<FaceKey> {
        let grafted = self.naming.b_keys == super::OperandKeys::Grafted;
        if operand == Operand::B && grafted {
            let rows = self.naming.graft_faces.iter();
            return rows.filter(|&&(s, _)| s == f).map(|&(_, d)| d).collect();
        }
        vec![f]
    }

    /// Face `f` of the result before the merge, in its operand's clone keys.
    #[track_caller]
    fn clone_key(&self, f: FaceKey) -> (Operand, FaceKey) {
        let (operand, k, _) = self.naming.operand_of(&self.inv_faces, f);
        (operand, k)
    }

    /// The operand face whose key `f`, a face of the result before the merge,
    /// was cut or grafted from: the history of a key, and no holding (module
    /// docs).
    #[track_caller]
    fn source(&self, f: FaceKey) -> FaceSource {
        let (operand, k) = self.clone_key(f);
        self.clone_source(operand, k)
    }

    /// The operand face that a face in `operand`'s CLONE keys is a fragment
    /// of (a discarded face's key is one). A source's own `root` reads back to
    /// itself.
    pub(super) fn clone_source(&self, operand: Operand, f: FaceKey) -> FaceSource {
        let root = match operand {
            Operand::A => self.naming.face_fragments_a.root(f),
            Operand::B => self.naming.face_fragments_b.root(f),
        };
        FaceSource { operand, root }
    }
}
