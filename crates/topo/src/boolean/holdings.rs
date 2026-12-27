//! **Which member faces each finished face holds area of** ([`Holdings`]).
//!
//! A boolean publishes, for each face of the finished body, exactly the
//! set of member faces whose area it holds, or a typed reason it cannot
//! say ([`Held`]); the same for the region each discarded face lost
//! ([`BooleanNaming::discards`](super::BooleanNaming::discards)), and for
//! the region of each dropped face a containment fallback could not
//! divide ([`BooleanNaming::uncut`](super::BooleanNaming::uncut)). A line
//! that a face was parted along holds no area: it is held by the member
//! faces that it runs in or along, and not by one that it only meets at an
//! end. A member face is the member's place and the face in that member's
//! keys ([`MemberFace`]); the pair boolean's two members are its operands,
//! A at place 0 and B at place 1.
//!
//! **The pair door** reads them from its records once its naming is
//! final ([`Holdings::of_records`]), at the one place a boolean result
//! leaves the door: a face holds the operand faces that it is made of and
//! meets in area ([`FaceDescent::held`]); and a kept face holds the face
//! of each dropped fragment a [`SubstitutedFace`](super::SubstitutedFace)
//! row, or the dropped face an [`UncutFace`](super::UncutFace) row, says
//! it holds. That last read is checked against the geometry: the dropped
//! face must lie on the kept face's carrier, and meet its region in area
//! ([`super::region_meeting`]). Where the kept face is the only face the
//! result holds of its operand face, a row whose dropped face fails either
//! check contradicts the geometry it records, and the face refuses
//! ([`HeldRefusal::NotUnder`]) rather than name a face lying elsewhere;
//! where the result holds that operand face as several faces (cut
//! before the substitution, or parted along a line after it), each of
//! them holds the dropped face where its region meets it.
//!
//! **The n-ary door** reads them per fold step (`nary`'s `lift`): a
//! fragment of the joining member's face holds that face; a fragment of
//! an accumulation face holds all the accumulation face holds where that
//! is one member face, and otherwise exactly those of them it meets in
//! area. A piece lies inside the face it was cut from and can hold only
//! what that face holds, and each reading is the geometric truth, so the
//! holdings do not depend on member order. The lift reads no carrier:
//! each step's pair door has checked its own rows, so a member face an
//! accumulation face holds lies under it, and under every piece of it.
//! Which pieces a fold makes does, and so where an in-band reading can
//! refuse.
//!
//! **A cut by a tool whose solids were united** states the pair door's reading
//! in the tool's own faces (`Through::read_regions`, `super::material`). Where a
//! face of the united tool holds one of them, a region holds that one; where it
//! holds several, the region is read against each, as the n-ary door reads a
//! fragment of an accumulation face.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::Band;

use super::descent::{FaceDescent, FaceSource};
use super::nary::MemberFace;
use super::overlap::{CarrierRegion, OverlapRefusal, RegionCell, RegionMeets, region_meeting};
use super::{BooleanNaming, BooleanOp, Operand};
use crate::body::Body;
use crate::entity::FaceKey;

/// **What one face holds**: exactly the member faces whose area it
/// holds, or why that could not be read.
#[derive(Clone, Debug, PartialEq)]
pub enum Held {
    /// The member faces, each one whose area the face holds.
    Faces(BTreeSet<MemberFace>),
    /// What the face holds could not be read.
    Refused(HeldRefusal),
}

/// **Why a face's holdings could not be read.**
///
/// Two refusals are equal where they refuse at one face for one kind of
/// reason; the reason's diagnostics are not compared.
#[derive(Clone, Debug)]
pub enum HeldRefusal {
    /// A member face the face might hold could not be read against it:
    /// the member face, and the overlap door's refusal.
    Overlap {
        /// The member face.
        member_face: MemberFace,
        /// The refusal.
        refusal: OverlapRefusal,
    },
    /// A fold step's pair boolean could not read whether the face holds
    /// area of an accumulation face: that face, in the accumulation's
    /// keys, and the overlap door's refusal.
    Accumulation {
        /// The accumulation face.
        face: FaceKey,
        /// The refusal.
        refusal: OverlapRefusal,
    },
    /// A row says the face holds a member face that lies on another
    /// carrier, or whose region it does not meet: the records contradict
    /// the geometry they describe. The member face.
    NotUnder {
        /// The member face.
        member_face: MemberFace,
    },
    /// Whether a member face a row says the face holds lies on its
    /// carrier could not be read: the carriers' coincidence is in band,
    /// or a carrier is one the ladder has no description for. The
    /// member face.
    CarrierUnread {
        /// The member face.
        member_face: MemberFace,
    },
    /// The region an [`UncutFace`](super::UncutFace) row's dropped face
    /// lost is no face the step cut, so where the dropped face held
    /// several member faces, which of them that region held is not read:
    /// the dropped face, in the accumulation's keys. A cut by a tool whose
    /// solids were united has the like, the dropped face in the tool's keys,
    /// the first of those that it held.
    UncutRemainder {
        /// The dropped face.
        face: FaceKey,
    },
}

impl PartialEq for HeldRefusal {
    fn eq(&self, other: &Self) -> bool {
        let kind = core::mem::discriminant::<OverlapRefusal>;
        match (self, other) {
            (
                Self::Overlap {
                    member_face: m,
                    refusal: r,
                },
                Self::Overlap {
                    member_face: n,
                    refusal: s,
                },
            ) => m == n && kind(r) == kind(s),
            (
                Self::Accumulation {
                    face: f,
                    refusal: r,
                },
                Self::Accumulation {
                    face: g,
                    refusal: s,
                },
            ) => f == g && kind(r) == kind(s),
            (Self::UncutRemainder { face: f }, Self::UncutRemainder { face: g }) => f == g,
            (Self::NotUnder { member_face: f }, Self::NotUnder { member_face: g })
            | (Self::CarrierUnread { member_face: f }, Self::CarrierUnread { member_face: g }) => {
                f == g
            }
            _ => false,
        }
    }
}

/// **Whether member face `m`, a face of `member`, lies on finished face
/// `f`'s carrier**, in either sense (a subtract's result holds the
/// tool's faces turned): a row saying `f` holds `m` is read against the
/// geometry, so a row naming a face that lies elsewhere refuses rather
/// than names.
fn on_carrier<T: geom_brep::ScalarLanes>(
    (body, f): (&Body<T>, FaceKey),
    (member, m): (&Body<T>, MemberFace),
    band: Band,
) -> Result<(), HeldRefusal> {
    use super::PairVerdict;
    match super::carrier_pair::carrier_pair_decided(body, f, member, m.1, band) {
        Ok(Ok(PairVerdict::One(_))) => Ok(()),
        // No one record holds both faces, so `f`'s does not hold `m`, which
        // is all that is asked here. That two patches of one surface may
        // still overlap matters to a contact, and not to a holding.
        Ok(Ok(PairVerdict::Apart(_) | PairVerdict::TwoKinds | PairVerdict::NoOneRecord(_))) => {
            Err(HeldRefusal::NotUnder { member_face: m })
        }
        Ok(Ok(PairVerdict::NetsUndecided(_)) | Err(_)) | Err(_) => {
            Err(HeldRefusal::CarrierUnread { member_face: m })
        }
    }
}

fn member_faces(held: BTreeSet<FaceSource>) -> BTreeSet<MemberFace> {
    held.into_iter().map(FaceSource::member_face).collect()
}

impl HeldRefusal {
    /// **The reading in band that left this unread**, where one did: a margin
    /// that the tolerance cannot decide, whose text ends in its own way out.
    /// `None` for every other reason.
    #[must_use]
    pub fn in_band(&self) -> Option<&OverlapRefusal> {
        let (Self::Overlap { refusal, .. } | Self::Accumulation { refusal, .. }) = self else {
            return None;
        };
        let margin = matches!(refusal.refusal(), Ok(geom_core::ladder::Refusal::Margin(_)));
        margin.then_some(refusal)
    }

    /// It with the member face it names, if any, read by `read`.
    pub(super) fn with_member_face(&self, read: impl FnOnce(MemberFace) -> MemberFace) -> Self {
        let mut out = self.clone();
        match &mut out {
            Self::Overlap { member_face, .. }
            | Self::NotUnder { member_face }
            | Self::CarrierUnread { member_face } => *member_face = read(*member_face),
            Self::Accumulation { .. } | Self::UncutRemainder { .. } => {}
        }
        out
    }
}

impl Held {
    /// The member faces, where read.
    #[must_use]
    pub fn faces(&self) -> Option<&BTreeSet<MemberFace>> {
        match self {
            Self::Faces(faces) => Some(faces),
            Self::Refused(_) => None,
        }
    }
}

/// **Per finished face, per discarded face and per uncut face, what it
/// holds** (module docs).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Holdings {
    /// Finished face → what it holds.
    faces: BTreeMap<FaceKey, Held>,
    /// What the region each discard row lost held, by the row's place in
    /// [`BooleanNaming::discards`].
    lost: Vec<Held>,
    /// What the dropped face of each uncut row held, by the row's place
    /// in [`BooleanNaming::uncut`].
    uncut: Vec<Held>,
}

impl Holdings {
    /// What finished face `f` holds; `None` for a face the body does not
    /// hold.
    #[must_use]
    pub fn of(&self, f: FaceKey) -> Option<&Held> {
        self.faces.get(&f)
    }

    /// Every finished face, ascending, with what it holds.
    pub fn faces(&self) -> impl Iterator<Item = (FaceKey, &Held)> {
        self.faces.iter().map(|(&f, h)| (f, h))
    }

    /// What the region discard row `row` lost held (module docs).
    #[must_use]
    pub fn lost(&self, row: usize) -> Option<&Held> {
        self.lost.get(row)
    }

    /// The region each discard row lost, in row order.
    #[must_use]
    pub fn lost_rows(&self) -> &[Held] {
        &self.lost
    }

    /// What the dropped face of each uncut row held, in row order: the
    /// face whose region outside its kept faces the result lost, in no
    /// discard row.
    #[must_use]
    pub fn uncut_rows(&self) -> &[Held] {
        &self.uncut
    }

    /// The holdings of member `member`'s own body: each face its own.
    pub(crate) fn of_member<T: geom_core::Real>(member: usize, body: &Body<T>) -> Self {
        Self {
            faces: body
                .faces()
                .map(|(f, _)| (f, Held::Faces(BTreeSet::from([(member, f)]))))
                .collect(),
            lost: Vec::new(),
            uncut: Vec::new(),
        }
    }

    /// A body's holdings before the door reads them: what a result
    /// carries until it leaves the door ([`Self::of_records`]).
    pub(crate) fn unread() -> Self {
        Self::default()
    }

    /// Holdings stated outright: a test's fixture for a record it built
    /// by hand, which no door read.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture(faces: BTreeMap<FaceKey, Held>, lost: Vec<Held>, uncut: Vec<Held>) -> Self {
        Self::from_parts(faces, lost, uncut)
    }

    /// The pair door's reading ([`Self::of_records`]) of records a test
    /// built by hand over `body` and `operands`, A's then B's.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn read_records<T: geom_brep::ScalarLanes>(
        op: BooleanOp,
        naming: &BooleanNaming,
        body: &Body<T>,
        operands: [&Body<T>; 2],
        band: Band,
    ) -> Self {
        Self::of_records(op, naming, body, operands, band)
    }

    pub(crate) fn from_parts(
        faces: BTreeMap<FaceKey, Held>,
        lost: Vec<Held>,
        uncut: Vec<Held>,
    ) -> Self {
        Self { faces, lost, uncut }
    }

    /// These, with `lost` after what each discard row lost held: of rows
    /// that a cut adds for what its tool's unions lost.
    pub(super) fn with_lost(mut self, lost: Vec<Held>) -> Self {
        self.lost.extend(lost);
        self
    }

    /// Every member face these holdings name, each once.
    pub(crate) fn named(&self) -> BTreeSet<MemberFace> {
        let mut out = BTreeSet::new();
        for held in self.faces.values().chain(&self.lost).chain(&self.uncut) {
            if let Held::Faces(f) = held {
                out.extend(f.iter().copied());
            }
        }
        out
    }

    /// **The pair boolean's holdings, read from its final records**
    /// (module docs): `naming`'s rows over `body`, its result, and
    /// `operands`, A's then B's, whose faces the rows root in.
    ///
    /// # Panics
    ///
    /// Where a [`SubstitutedFace`](super::SubstitutedFace) or
    /// [`UncutFace`](super::UncutFace) row's kept face reads into no face
    /// the result holds, or a finished face holds no operand face: the
    /// boolean keeps every kept face, and every finished face is a piece
    /// of one.
    pub(crate) fn of_records<T: geom_brep::ScalarLanes>(
        op: BooleanOp,
        naming: &BooleanNaming,
        body: &Body<T>,
        operands: [&Body<T>; 2],
        band: Band,
    ) -> Self {
        // A face of an operand the result holds turned is read the other
        // way round ([`BooleanOp::holds_turned`]).
        let turned = |place: usize| op.holds_turned(Operand::BOTH[place]);
        let descent = FaceDescent::of(naming);
        let root =
            |operand: Operand, f: FaceKey| (operand.index(), descent.clone_source(operand, f).root);
        // The operand faces each finished face is made of, by area.
        let made_of: BTreeMap<FaceKey, Result<BTreeSet<MemberFace>, HeldRefusal>> = body
            .faces()
            .map(|(f, _)| (f, descent.held(f).map(member_faces)))
            .collect();
        let mut pieces: BTreeMap<MemberFace, usize> = BTreeMap::new();
        for &m in made_of.values().flatten().flatten() {
            *pieces.entry(m).or_default() += 1;
        }
        // A face whose own reading refused may be another piece of any.
        let all_read = made_of.values().all(Result::is_ok);
        // Kept operand face → the dropped operand faces some piece of it
        // holds.
        let mut held_through: BTreeMap<MemberFace, BTreeSet<MemberFace>> = BTreeMap::new();
        let rows = naming
            .substituted
            .iter()
            .map(|s| (s.operand, s.face, s.by))
            .chain(naming.uncut.iter().map(|u| (u.operand, u.face, u.by)));
        for (dropped, face, by) in rows {
            let kept = root(dropped.other(), by);
            if all_read && !pieces.contains_key(&kept) {
                unreachable!(
                    "a dropped {dropped:?} face {face:?} is held by kept face {by:?}, whose \
                     operand face {kept:?} the result holds no piece of, though the boolean \
                     keeps every kept face"
                );
            }
            held_through
                .entry(kept)
                .or_default()
                .insert(root(dropped, face));
        }
        let faces = made_of
            .into_iter()
            .map(|(f, made_of)| {
                let mut set = match made_of {
                    Ok(set) => set,
                    Err(refusal) => return (f, Held::Refused(refusal)),
                };
                // The member faces a substitution or uncut row says `f`
                // holds: `true` where the row is the whole reading, so
                // the face must meet `f`'s region.
                let mut through: BTreeMap<MemberFace, bool> = BTreeMap::new();
                for kept in &set {
                    for &m in held_through.get(kept).into_iter().flatten() {
                        *through.entry(m).or_default() |= all_read && pieces[kept] == 1;
                    }
                }
                let mut held = Held::Faces(BTreeSet::new());
                for (m, &must) in &through {
                    if set.contains(m) {
                        continue;
                    }
                    if let Err(refusal) = on_carrier((body, f), (operands[m.0], *m), band) {
                        held = Held::Refused(refusal);
                        break;
                    }
                    let member_face =
                        CarrierRegion::new(operands[m.0], RegionCell::Face(m.1), turned(m.0));
                    match region_meeting(CarrierRegion::face(body, f), member_face, band)
                        .and_then(|met| met.at_least(RegionMeets::Area))
                    {
                        Ok(true) => {
                            set.insert(*m);
                        }
                        Ok(false) if must => {
                            held = Held::Refused(HeldRefusal::NotUnder { member_face: *m });
                            break;
                        }
                        Ok(false) => {}
                        Err(refusal) => {
                            held = Held::Refused(HeldRefusal::Overlap {
                                member_face: *m,
                                refusal,
                            });
                            break;
                        }
                    }
                }
                if let Held::Faces(_) = held {
                    held = Held::Faces(set);
                }
                (f, held)
            })
            .collect();
        // What the region `face` of `operand`'s clone lost held: its
        // operand face.
        let lost_region =
            |operand: Operand, face: FaceKey| Held::Faces(BTreeSet::from([root(operand, face)]));
        let lost = (0..naming.discards.len())
            .map(|row| match descent.lost(row) {
                Ok(held) => Held::Faces(member_faces(held)),
                Err(refusal) => Held::Refused(refusal),
            })
            .collect();
        let uncut = naming
            .uncut
            .iter()
            .map(|u| lost_region(u.operand, u.face))
            .collect();
        Self { faces, lost, uncut }
    }
}
