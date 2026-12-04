//! The boolean classifier's on-component lump (Eq. 15.3) and the copy of
//! a coincident region it keeps, TYPED and unit-tested per row; and how
//! the classifier reads TOG's Tables II and III.
//!
//! # Eq. 15.3 — on-component lumping (the BOOK's table, adjudicated)
//!
//! The two witnesses disagree on the ∖ row's A side: the TOG 1986 paper
//! (Table I, p. 13) prints `∖: AonB⁺→AoutB, AonB⁻→AinB` — which
//! duplicates its own ∪ row and contradicts the paper's own eq. (5)
//! (`A∖B` keeps `AonB⁻` and discards `AonB⁺`, so `AonB⁻` must lump to
//! the *kept* AoutB). The book (Eq. 15.3, p. 270; Program 15.10's code
//! agrees) prints `∖` sharing the ∩ row: `AonB⁺→AinB, AonB⁻→AoutB` —
//! consistent with eq. (5) and with `A∖B ≡ A∩revert(B)` (Problem 15.9,
//! the reason ∩ and ∖ share a row). **Adjudication: the book's table is
//! adopted; the paper's ∖-row A side is its own misprint.** (Citations:
//! Mäntylä 1988 §15.3 Eq. 15.3; Mäntylä TOG 5(1) 1986 Table I + eq. 5;
//! synthesis §C.)
//!
//! # Edge-sector coincidence (TOG Tables II and III)
//!
//! TOG decides an on-edge of one solid lying in a face of the other by
//! Table II on the side codes of the edge's two flanking sectors
//! against the face, deferring a flanker on the face to Table III. The
//! kernel reads the table for what it decides: a crossing where exactly
//! one flanker lies in the other solid's material, a flanker on the face
//! lying there as it lumps by Eq. 15.3 (`recl::resolve_edge_sector`).
//! TOG's printed Table III carries the ∖-row misprint above in its
//! A-versus-B rows (`∖` Yes where the lump derives No, and No where it
//! derives Yes); its worked example (Fig. 18, ∪) exercises only the ∪
//! column, and the fold reproduces it (`recl`'s
//! `tog_fig18_worked_example`).

use super::{BooleanOp, CarrierUse, Operand, SideCode};

/// **How two faces that share a tangent plane at a site are turned
/// there**: their outward normals agree or oppose. It is a reading of
/// the site alone, which [`posture_lump`] takes; that two faces are one
/// carrier over the whole of both is a [`super::SameCarrier`], whose use
/// on them ([`CarrierUse`]) says its posture ([`LumpPosture::of`]) and
/// which a posture does not make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LumpPosture {
    /// The outward normals agree.
    Aligned,
    /// The outward normals oppose.
    Opposed,
}

impl LumpPosture {
    /// The posture of two faces decided one carrier.
    #[must_use]
    pub const fn of(verdict: CarrierUse) -> Self {
        if verdict.aligned() {
            Self::Aligned
        } else {
            Self::Opposed
        }
    }
}

/// Whether the op's Eq. 15.3 table keeps one copy of a region two faces
/// share under `posture`: where the two faces' materials lie on the side
/// the op keeps one of, ∪ and ∩ on aligned faces and ∖ on opposed ones
/// (B is reverted).
const fn keeps_one(op: BooleanOp, posture: LumpPosture) -> bool {
    let aligned = matches!(posture, LumpPosture::Aligned);
    match op {
        BooleanOp::Union | BooleanOp::Intersect => aligned,
        BooleanOp::Subtract => !aligned,
    }
}

/// Which 4-way component an on-sector is lumped into, expressed as the
/// side code the sector's bounds are rewritten to, for two faces turned
/// as `posture` says where the sector lies. It rewrites the codes of one
/// sector's bounds and keeps or drops no face: a sector of a tangency's
/// osculating pair is lumped by it on the posture read at its vertex.
///
/// Reading: for an A-sector on B, `Out` means "treated as AoutB";
/// for a B-sector on A, `Out` means "treated as BoutA".
///
/// Stated for the first-written side ([`super::glue::FIRST_WRITTEN`]):
/// where the table keeps one copy of the region, that side's sector
/// lumps to the side `op` keeps for its operand and the other's to the
/// side `op` drops; elsewhere both lump to the side dropped. With A kept
/// this is the book's table, cell for cell:
/// ∪: AonB⁺→AoutB, AonB⁻→AinB; BonA±→BinA. ∩ and ∖ share a row
/// (A∖B ≡ A∩revert(B)): AonB⁺→AinB, AonB⁻→AoutB; BonA±→BoutA.
pub fn posture_lump(op: BooleanOp, on_side: Operand, posture: LumpPosture) -> SideCode {
    let kept = super::finish::kept_side(op, on_side);
    if keeps_one(op, posture) && on_side == super::glue::FIRST_WRITTEN {
        kept
    } else {
        kept.opposite()
    }
}

/// [`posture_lump`] for a sector of two faces decided one carrier.
///
/// A corner's posture is not that verdict, so this does not compile:
///
/// ```compile_fail,E0308
/// use topo::boolean::tables::{LumpPosture, eq15_3_lump};
/// use topo::{BooleanOp, Operand};
/// let _ = eq15_3_lump(BooleanOp::Union, Operand::A, LumpPosture::Aligned);
/// ```
pub fn eq15_3_lump(op: BooleanOp, on_side: Operand, verdict: CarrierUse) -> SideCode {
    posture_lump(op, on_side, LumpPosture::of(verdict))
}

/// Whether the Eq. 15.3 lump of a coincident sector pair keeps exactly
/// one operand's copy of the shared region, so that the result holds
/// one face's region through the other face
/// (`BooleanNaming::substituted`): where the two faces' materials lie
/// on the side the op keeps one of, ∪ and ∩ on same-oriented faces and
/// ∖ on opposed ones (B is reverted). The other arms keep neither copy.
///
/// It speaks for the two faces' whole regions, so it takes a use of the
/// verdict that they are one carrier, and neither a carrier relation
/// written by hand nor a corner's posture:
///
/// ```compile_fail,E0308
/// use topo::BooleanOp;
/// use topo::boolean::tables::lump_keeps_one;
/// let _ = lump_keeps_one(BooleanOp::Union, geom_brep::CarrierRelation::SameOriented);
/// ```
///
/// ```compile_fail,E0308
/// use topo::BooleanOp;
/// use topo::boolean::tables::{LumpPosture, lump_keeps_one};
/// let _ = lump_keeps_one(BooleanOp::Union, LumpPosture::Aligned);
/// ```
pub fn lump_keeps_one(op: BooleanOp, verdict: CarrierUse) -> bool {
    keeps_one(op, LumpPosture::of(verdict))
}

/// Which operand's copy of a coincident sector pair's region the Eq.
/// 15.3 lump keeps, when it keeps exactly one ([`lump_keeps_one`]): the
/// first-written side's ([`super::glue::FIRST_WRITTEN`]). The face it
/// keeps ends on the record the glue's census keeps
/// ([`super::glue::GlueCensus`]), moved there by the one-record act
/// where that is the other side's.
///
/// It keeps one of two faces, so it takes a use of the verdict that they
/// are one carrier, checked against them:
///
/// ```compile_fail,E0308
/// use topo::BooleanOp;
/// use topo::boolean::tables::surviving_copy;
/// let _ = surviving_copy(BooleanOp::Union, geom_brep::CarrierRelation::SameOriented);
/// ```
///
/// ```compile_fail,E0308
/// use topo::BooleanOp;
/// use topo::boolean::tables::{LumpPosture, surviving_copy};
/// let _ = surviving_copy(BooleanOp::Union, LumpPosture::Aligned);
/// ```
pub fn surviving_copy(op: BooleanOp, verdict: CarrierUse) -> Option<Operand> {
    lump_keeps_one(op, verdict).then_some(super::glue::FIRST_WRITTEN)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use BooleanOp::{Intersect, Subtract, Union};
    use Operand::{A, B};
    use SideCode::{In, Out};
    use geom_brep::CarrierRelation;

    /// The two one-carrier verdicts, aligned and opposed, as a row states
    /// them.
    fn verdicts() -> (CarrierUse, CarrierUse) {
        (
            CarrierUse::fixture(CarrierRelation::SameOriented),
            CarrierUse::fixture(CarrierRelation::SameOpposite),
        )
    }

    /// The lump keeps one copy of a coincident region exactly where the
    /// two faces' materials lie on the side the op keeps one of: ∪ and
    /// ∩ on same-oriented faces, ∖ on opposed ones (B is reverted).
    #[test]
    fn a_lump_keeps_one_copy_on_the_kept_arms_only() {
        #[allow(non_snake_case)]
        let (Plus, Minus) = verdicts();
        let cells = [
            (Union, Plus, true),
            (Union, Minus, false),
            (Intersect, Plus, true),
            (Intersect, Minus, false),
            (Subtract, Plus, false),
            (Subtract, Minus, true),
        ];
        for (op, rel, keeps_one) in cells {
            assert_eq!(lump_keeps_one(op, rel), keeps_one, "{op:?} {rel:?}");
        }
    }

    /// Eq. 15.3, every cell of the BOOK's table (the adjudicated one;
    /// module docs for the ∖-row misprint record): the lump with A's
    /// copy kept, the glue's kept side.
    #[test]
    fn eq15_3_all_rows() {
        #[allow(non_snake_case)]
        let (Plus, Minus) = verdicts();
        // ∪ row.
        assert_eq!(eq15_3_lump(Union, A, Plus), Out); // AonB⁺ → AoutB
        assert_eq!(eq15_3_lump(Union, A, Minus), In); // AonB⁻ → AinB
        assert_eq!(eq15_3_lump(Union, B, Plus), In); // BonA⁺ → BinA
        assert_eq!(eq15_3_lump(Union, B, Minus), In); // BonA⁻ → BinA
        // ∩ and ∖ share a row — asserted cell by cell for BOTH ops.
        for op in [Intersect, Subtract] {
            assert_eq!(eq15_3_lump(op, A, Plus), In); // AonB⁺ → AinB
            assert_eq!(eq15_3_lump(op, A, Minus), Out); // AonB⁻ → AoutB
            assert_eq!(eq15_3_lump(op, B, Plus), Out); // BonA⁺ → BoutA
            assert_eq!(eq15_3_lump(op, B, Minus), Out); // BonA⁻ → BoutA
        }
    }
}
