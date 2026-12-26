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
//! the group's operand faces, by area, and so is each line against them, by
//! touch ([`PartedRegions::read`]). It is read once, where the naming and the
//! body are final, and every reader takes the answer from here.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::Band;

use super::holdings::HeldRefusal;
use super::overlap::{CarrierRegion, RegionCell, RegionMeets, region_meeting};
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
    /// Every operand face of the group.
    among: BTreeSet<FaceSource>,
    /// Those the region meets, or why one could not be read.
    held: Result<BTreeSet<FaceSource>, HeldRefusal>,
}

/// **What the pieces of each merged face that was parted hold**, and what
/// each line it was parted along touches (module docs).
#[derive(Clone, Debug, Default)]
pub struct PartedRegions {
    /// Each `(piece, face a parting divided it off)`, result keys.
    divided: Vec<(FaceKey, FaceKey)>,
    /// Finished face → what it holds.
    faces: BTreeMap<FaceKey, RegionRead>,
    /// A line's discard row, by its place in [`BooleanNaming::discards`]
    /// → what it touches.
    lines: BTreeMap<usize, RegionRead>,
}

impl PartedRegions {
    /// The partings' divisions, nothing read yet.
    pub(super) fn of_divisions(divided: Vec<(FaceKey, FaceKey)>) -> Self {
        Self {
            divided,
            ..Self::default()
        }
    }

    /// **Reads the pieces and lines of every merged face that was parted**
    /// against the operand faces it was merged from. Which faces those are is
    /// read through every merge and parting, in whatever order they came, so
    /// that a piece merged again is read as the face it ended in.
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
        let divided = naming.parted.divided.clone();
        let descent = FaceDescent::of(naming);
        let member = |s: FaceSource| {
            CarrierRegion::new(
                operands[s.operand.index()],
                RegionCell::Face(s.root),
                op.holds_turned(s.operand),
            )
        };
        let read = |among: &BTreeSet<FaceSource>, region: CarrierRegion<'_, T>, how| {
            let mut held = BTreeSet::new();
            for &source in among {
                match region_meeting(region, member(source), band).and_then(|met| met.at_least(how))
                {
                    Ok(true) => {
                        held.insert(source);
                    }
                    Ok(false) => {}
                    Err(refusal) => {
                        return Err(HeldRefusal::Overlap {
                            member_face: source.member_face(),
                            refusal,
                        });
                    }
                }
            }
            match among.first() {
                // Each region is part of the group's, so it meets one of them.
                Some(first) if held.is_empty() => Err(HeldRefusal::NotUnder {
                    member_face: first.member_face(),
                }),
                _ => Ok(held),
            }
        };
        let (mut faces, mut lines) = (BTreeMap::new(), BTreeMap::new());
        for group in descent.parted_groups() {
            let among: BTreeSet<FaceSource> = group.iter().map(|&f| descent.source(f)).collect();
            if among.len() < 2 {
                continue;
            }
            for &f in group.iter().filter(|&&f| body.get_face(f).is_some()) {
                let held = read(&among, CarrierRegion::face(body, f), RegionMeets::Area);
                let among = among.clone();
                faces.insert(f, RegionRead { among, held });
            }
            for (place, row) in naming.discards.iter().enumerate() {
                if !matches!(row.region, RegionCell::Line(_))
                    || !group
                        .iter()
                        .any(|&f| descent.clone_key(f) == (row.operand, row.face))
                {
                    continue;
                }
                let held = read(&among, lost.of(row).region(), RegionMeets::Points);
                let among = among.clone();
                lines.insert(place, RegionRead { among, held });
            }
        }
        Self {
            divided,
            faces,
            lines,
        }
    }

    /// Each operand-B face it names as `face` reads it.
    pub(super) fn rekey_b(&mut self, face: impl Fn(FaceKey) -> FaceKey) {
        let source = |s: FaceSource| FaceSource {
            root: match s.operand {
                Operand::A => s.root,
                Operand::B => face(s.root),
            },
            ..s
        };
        let all = |set: &BTreeSet<FaceSource>| set.iter().map(|&s| source(s)).collect();
        for read in self.faces.values_mut().chain(self.lines.values_mut()) {
            read.among = all(&read.among);
            read.held = match &read.held {
                Ok(held) => Ok(all(held)),
                Err(refusal) => Err(refusal.with_member_face(|(place, f)| match place {
                    1 => (place, face(f)),
                    _ => (place, f),
                })),
            };
        }
    }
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
    /// Where `f` is a piece of a merged face that was parted, and whether it
    /// holds one of the group's faces could not be read.
    ///
    /// # Panics
    ///
    /// As [`BooleanNaming::operand_of`].
    #[track_caller]
    pub fn held(&self, f: FaceKey) -> Result<BTreeSet<FaceSource>, HeldRefusal> {
        match self.naming.parted.faces.get(&f) {
            Some(read) => read.held.clone(),
            None => Ok(self.whole(f)),
        }
    }

    /// Every operand face that finished face `f` may hold: what it holds
    /// ([`Self::held`]), and for a piece of a merged face that was parted
    /// all of the group's, each on `f`'s carrier.
    #[track_caller]
    pub(super) fn among(&self, f: FaceKey) -> BTreeSet<FaceSource> {
        match self.naming.parted.faces.get(&f) {
            Some(read) => read.among.clone(),
            None => self.whole(f),
        }
    }

    /// The operand faces that the region of discard row `row` held.
    ///
    /// # Errors
    ///
    /// Where the region is a line in a merged face, and whether it touches
    /// one of the group's faces could not be read.
    pub(super) fn lost(&self, row: usize) -> Result<BTreeSet<FaceSource>, HeldRefusal> {
        match self.naming.parted.lines.get(&row) {
            Some(read) => read.held.clone(),
            None => {
                let d = &self.naming.discards[row];
                Ok(BTreeSet::from([self.clone_source(d.operand, d.face)]))
            }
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
    /// keys, of each set that a parting divided.
    fn parted_groups(&self) -> Vec<BTreeSet<FaceKey>> {
        let divided = &self.naming.parted.divided;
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
