//! **The shell's slot join and refusal fold.**
//!
//! `Node::Shell` has one input and one slot: a `target` whose evaluated
//! body AND name table the lowering reads, and a `thickness`. Its
//! payload is what it opens (`crate::ShellOpen`): nothing, or a frozen,
//! ORDERED list of face names — the faces opened into rims — with the mode
//! its walls end in beside them. The names are resolved through the target's
//! table exactly as a blend's selection is, with the kind check demanding a
//! FACE, once the mode is found built. The lowering
//! (`crate::eval`'s `wire_shell`) builds the [`verbs::Shell`] and calls
//! its door and the shell's emitter directly. The order of the
//! designation crosses to the kernel untouched: the record says the
//! first designated face of a chart carries the rim, so the order is
//! authored data the kernel reads and nothing here sorts it.
//!
//! What lives here is what another reader needs: which slot is the
//! verb's scalar parameter ([`SHELL_SLOTS`], read by the content key as
//! well as the lowering), and the fold of the door's refusal.
//!
//! # The door value
//!
//! The kernel door validates what it built with a CERTIFIED claim
//! (`topo::shell_open`'s last act is the certified at-rest validator),
//! so it is formed only at a scalar with certification rights — and
//! not every evaluation scalar has them: a dual does not certify (the
//! DL3 ruling), so no `Body<Dual<_>>` can be handed to the door at all.
//! That fact is a VALUE and not a trait here: [`topo::ShellDoor`] is
//! the door, its one constructor is bounded on the right, and
//! [`topo::AtRestPolicy::shell_door`] is the one seam each scalar
//! writes its answer at. The lowering reads that seam, hands the door
//! to the seat, and refuses TYPED on [`None`] rather than building an
//! unvalidated hollow.
//!
//! # The refusal fold
//!
//! `ShellError<T>` is the first kernel refusal reaching the document
//! layer that carries lane scalars, and `NodeErrorKind` is scalar-free
//! by construction. [`fold_shell_error_at`] is the TOTAL fold to `f64`,
//! arm by arm through every nested generic payload — no wildcard
//! anywhere, so a new arm in any of the four kernel enums is a compile
//! error here and never a silently dropped number. Each numeric field
//! declares WHICH END of a bracket is its honest witness
//! ([`BracketEnd`], the argument at the field), and the scalar's own
//! bracket answers it ([`geom_core::Bounds`]): at a point scalar both
//! ends are the value, at the interval scalar the declared end, at a
//! wrapped scalar the base's. Nothing here decides on the number — it
//! is displayed and tagged, the reporting side of the `Bounds` scope
//! rule.

use geom_core::Real;
use topo::{ReplaceFaceError, ShellError};
use verbs::ScalarParam;

use super::SlotJoin;
use super::draft::InNames;
use crate::eval::Site;
use crate::node::SlotId;
use crate::spoken::{Sentence, Speaker};

/// The shell's join: the thickness slot and the kernel parameter it is.
pub(crate) const SHELL_SLOTS: SlotJoin = SlotJoin {
    size_slot: SlotId::ShellThickness,
    size_param: ScalarParam::ShellThickness,
};

/// Which end of a bracket a folded refusal number reports, declared
/// per field by the fold below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BracketEnd {
    /// The bracket's infimum: the number at its smallest.
    Infimum,
    /// The bracket's supremum: the number at its largest.
    Supremum,
}

/// **The `f64` witness of a shell refusal at any scalar**: the total
/// fold below, every field read at the end it declares off the
/// scalar's own bracket.
///
/// A free function and not a per-scalar method, because there is
/// nothing per-scalar left to say: the arms are the kernel's and the
/// same at every scalar, and the end reading is [`geom_core::Bounds`].
/// A scalar that never forms the shell call still folds — it simply
/// never holds a `ShellError` of its own to fold.
// sole-bounds: payload — the shell refusal's total fold to f64: each numeric field is read at the
// bracket end it declares and becomes an error field, displayed and tagged, never compared
pub(crate) fn fold_shell_error_at<T: geom_core::Bounds>(error: ShellError<T>) -> ShellError<f64> {
    fold_shell_error(error, |x, end| match end {
        BracketEnd::Infimum => geom_core::interval::certified_lo(x),
        BracketEnd::Supremum => geom_core::interval::certified_hi(x),
    })
}

/// **The total fold of a shell refusal to `f64`** (module docs), with
/// the bracket end each numeric field reports declared at the field.
/// Every arm of every nested enum is written out, so the fold can
/// neither drop an arm nor a number without failing to compile.
pub(crate) fn fold_shell_error<T: Real>(
    error: ShellError<T>,
    end: fn(T, BracketEnd) -> f64,
) -> ShellError<f64> {
    use BracketEnd::{Infimum, Supremum};
    use ShellError as E;
    match error {
        E::ModeNotBuilt { mode } => E::ModeNotBuilt { mode },
        E::Band { error } => E::Band { error },
        // The wall at its thinnest is what failed to clear zero.
        E::Thickness { thickness, refusal } => E::Thickness {
            thickness: end(thickness, Infimum),
            refusal,
        },
        E::NoSolid => E::NoSolid,
        E::Roles { error } => E::Roles { error },
        E::Partition { shell, error } => E::Partition { shell, error },
        // The pessimistic pair, which is the reading under which the two
        // offsets cross: the material as thin as the bracket admits,
        // the wall the offsets need as thick as it admits.
        E::WallClearance {
            face,
            other,
            gap,
            needed,
        } => E::WallClearance {
            face,
            other,
            gap: end(gap, Infimum),
            needed: end(needed, Supremum),
        },
        // The same pessimistic reading: the overlap as long as the
        // bracket admits, the wall as thick.
        E::OffsetsCross {
            face,
            other,
            overlap,
            thickness,
        } => E::OffsetsCross {
            face,
            other,
            overlap: end(overlap, Supremum),
            thickness: end(thickness, Supremum),
        },
        E::CavityCrosses {
            face,
            other,
            crossing,
        } => E::CavityCrosses {
            face,
            other,
            crossing,
        },
        E::CavityUncertified { refusal } => E::CavityUncertified { refusal },
        E::ChartSenseMixed { face, other } => E::ChartSenseMixed { face, other },
        E::Face { face, error } => E::Face {
            face,
            error: Box::new(fold_replace_face_error(*error, end)),
        },
        E::NoFlatEnd {
            face,
            wall,
            why,
            instead,
            error,
        } => E::NoFlatEnd {
            face,
            wall,
            why,
            instead,
            error: Box::new(fold_replace_face_error(*error, end)),
        },
        E::OpenFaceStale { face } => E::OpenFaceStale { face },
        E::OpenFaceRepeated { face } => E::OpenFaceRepeated { face },
        E::OpenFacesExhaustShell { shell } => E::OpenFacesExhaustShell { shell },
        E::OpenFacesDisconnect { shell, components } => {
            E::OpenFacesDisconnect { shell, components }
        }
        E::OpenFaceChartPartial { face, other } => E::OpenFaceChartPartial { face, other },
        E::Insert { error } => E::Insert { error },
        E::OpenFaceRimNotExpressible { face, what } => E::OpenFaceRimNotExpressible { face, what },
        E::NoSquareEnd {
            face,
            wall,
            why,
            instead,
        } => E::NoSquareEnd {
            face,
            wall,
            why,
            instead,
        },
        E::SquareEndUndecided {
            face,
            wall,
            of,
            source,
            instead,
        } => E::SquareEndUndecided {
            face,
            wall,
            of,
            source,
            instead,
        },
        E::EndCrosses {
            face,
            wall,
            other,
            instead,
        } => E::EndCrosses {
            face,
            wall,
            other,
            instead,
        },
        // As [`E::WallClearance`] is read.
        E::OpeningShallow {
            face,
            across,
            gap,
            needed,
            instead,
        } => E::OpeningShallow {
            face,
            across,
            gap: end(gap, Infimum),
            needed: end(needed, Supremum),
            instead,
        },
        E::OpeningTouched { face, thicker } => E::OpeningTouched { face, thicker },
        E::OpeningFilled { face } => E::OpeningFilled { face },
        E::Rim { face, error } => E::Rim { face, error },
        E::Escalated { source } => E::Escalated { source },
        E::RimSeamMixed { edge, stations } => E::RimSeamMixed { edge, stations },
        E::Join { refusal } => E::Join { refusal },
        E::Carry { refusal } => E::Carry { refusal },
        E::NotValid { findings: errors } => E::NotValid { findings: errors },
    }
}

/// **The refusal's sentence, each face it names said by its document
/// name** ([`ShellError::say`]), with `site` read from
/// [`ShellError::site`] in the operand's table.
pub(crate) fn say_refusal(
    f: &mut Sentence,
    by: Speaker<'_>,
    error: &ShellError<f64>,
    site: &Site,
) -> core::fmt::Result {
    let mut said = InNames::new(by, error.site(), &site.entries);
    // reads-at: build — a node's refusal is read at the build that ran it
    error.say(&mut said, Some(geom_brep::recourse::Reading::Build.into()))?;
    crate::say!(f, "the shell op refused: ", &said.out)
}

/// The face-replacement door's refusal, folded arm by arm.
pub(super) fn fold_replace_face_error<T: Real>(
    error: ReplaceFaceError<T>,
    end: fn(T, BracketEnd) -> f64,
) -> ReplaceFaceError<f64> {
    use BracketEnd::{Infimum, Supremum};
    use ReplaceFaceError as R;
    match error {
        R::Band { error } => R::Band { error },
        R::StaleFace { face } => R::StaleFace { face },
        R::BlendSupport { face, band } => R::BlendSupport { face, band },
        R::Offset { face, error } => R::Offset {
            face,
            error: fold_offset_error(error, end),
        },
        R::Fit { face, error } => R::Fit { face, error },
        R::ApproxLaneUnsupported { face, scalar } => R::ApproxLaneUnsupported { face, scalar },
        R::SharedSurfaceKey { face, other } => R::SharedSurfaceKey { face, other },
        R::EmptyGroup => R::EmptyGroup,
        R::GroupChartsDiffer { face, other } => R::GroupChartsDiffer { face, other },
        R::PendingSurface { face } => R::PendingSurface { face },
        // The window as wide as the bracket admits, and the slide as far
        // as it admits: the reading under which the window reaches the
        // apex.
        R::ApexWindow {
            face,
            v_min,
            v_max,
            slide,
        } => R::ApexWindow {
            face,
            v_min: end(v_min, Infimum),
            v_max: end(v_max, Supremum),
            slide: end(slide, Supremum),
        },
        // The face's own station span, widened to the bracket that
        // makes the refusal most true: the least corner read at its
        // infimum and the greatest at its supremum is the widest span
        // the operand admits, and a span that reaches across the apex
        // is what this refuses.
        R::NappeStraddles {
            face,
            station_min,
            station_max,
            what,
        } => R::NappeStraddles {
            face,
            station_min: end(station_min, Infimum),
            station_max: end(station_max, Supremum),
            what,
        },
        R::ApexWindowUnknown { face } => R::ApexWindowUnknown { face },
        R::ApexInsideFace { face } => R::ApexInsideFace { face },
        // The moved radius was decided not positive over the whole
        // bracket, so the circle collapses at either end: the supremum,
        // as the apex window's shift reads.
        R::MovedCircleCollapses { edge, distance } => R::MovedCircleCollapses {
            edge,
            distance: end(distance, Supremum),
        },
        // Past the range at the bracket's supremum, as the collapse reads.
        R::MovedCircleBeyondRange {
            edge,
            distance,
            refusal,
        } => R::MovedCircleBeyondRange {
            edge,
            distance: end(distance, Supremum),
            refusal,
        },
        R::NeighborPairUnroutable {
            edge,
            kind,
            other_kind,
        } => R::NeighborPairUnroutable {
            edge,
            kind,
            other_kind,
        },
        R::NeighborPoseUnroutable {
            edge,
            kind,
            other_kind,
            why,
        } => R::NeighborPoseUnroutable {
            edge,
            kind,
            other_kind,
            why,
        },
        R::MovedEdgesMeet { face, edge, other } => R::MovedEdgesMeet { face, edge, other },
        R::MovedEdgesUnread {
            face,
            edge,
            other,
            why,
        } => R::MovedEdgesUnread {
            face,
            edge,
            other,
            why,
        },
        R::CutNotLaid { face, why } => R::CutNotLaid { face, why },
        R::MovedEdgeMeetsItself { wall, face, edge } => {
            R::MovedEdgeMeetsItself { wall, face, edge }
        }
        R::MovedEdgeItselfUnread {
            wall,
            face,
            edge,
            why,
        } => R::MovedEdgeItselfUnread {
            wall,
            face,
            edge,
            why,
        },
        R::MovedCornersPass { edge, cause } => R::MovedCornersPass {
            edge,
            cause: match cause {
                topo::PassCause::UsedUp(topo::UsedUp {
                    face,
                    kind,
                    width,
                    at_a_seam,
                }) => topo::PassCause::UsedUp(topo::UsedUp {
                    face,
                    kind,
                    width: end(width, Supremum),
                    at_a_seam,
                }),
                topo::PassCause::Seam => topo::PassCause::Seam,
                topo::PassCause::Unnamed => topo::PassCause::Unnamed,
            },
        },
        R::MovedEdgeOffRegion { edge, cause } => R::MovedEdgeOffRegion { edge, cause },
        R::EdgeUncovered { edge, source } => R::EdgeUncovered { edge, source },
        R::FittedBoundaryUnsupported { edge, what } => R::FittedBoundaryUnsupported { edge, what },
        R::CarrierLaneUnsupported { edge, what } => R::CarrierLaneUnsupported { edge, what },
        R::IsoRow { edge, error } => R::IsoRow {
            edge,
            error: fold_iso_row_error(error, end),
        },
        R::VertexBeyondRange { vertex } => R::VertexBeyondRange { vertex },
        // A disagreement as large as the bracket admits.
        R::VertexDisagreement { vertex, gap } => R::VertexDisagreement {
            vertex,
            gap: end(gap, Supremum),
        },
        R::EdgeSection {
            edge,
            kind,
            other_kind,
            verdict,
        } => R::EdgeSection {
            edge,
            kind,
            other_kind,
            verdict,
        },
        R::CornerSection {
            vertex,
            edge,
            verdict,
        } => R::CornerSection {
            vertex,
            edge,
            verdict: fold_corner_verdict(verdict, end),
        },
        R::DeclaredEdgeTilted { edge } => R::DeclaredEdgeTilted { edge },
        R::MixedEdge { edge, stations } => R::MixedEdge { edge, stations },
        R::ReanchorPastCarrierEnd { edge, gap } => R::ReanchorPastCarrierEnd {
            edge,
            gap: end(gap, Supremum),
        },
        // The move at its longest, either sign: the reading under which
        // it reaches the edge's far end.
        R::ReanchorCollapse { edge, offset } => R::ReanchorCollapse {
            edge,
            offset: longest(offset, end),
        },
        R::DeclaredLineCollapses { edge } => R::DeclaredLineCollapses { edge },
        R::DeclaredLineBeyondRange { edge } => R::DeclaredLineBeyondRange { edge },
        R::ReanchorInconclusive { edge, error } => R::ReanchorInconclusive { edge, error },
        R::NurbsLaneUnsupported { edge, scalar } => R::NurbsLaneUnsupported { edge, scalar },
        R::TogetherNonPlanar { face, kind } => R::TogetherNonPlanar { face, kind },
        R::TogetherPartialSet { face } => R::TogetherPartialSet { face },
        R::TogetherCorner {
            vertex,
            planes,
            what,
        } => R::TogetherCorner {
            vertex,
            planes,
            what,
        },
        R::TogetherChartMixed { face, other } => R::TogetherChartMixed { face, other },
        R::TogetherFaceRepeated { face } => R::TogetherFaceRepeated { face },
        R::TogetherEdgeDisagreement { edge, gap } => R::TogetherEdgeDisagreement {
            edge,
            gap: end(gap, Supremum),
        },
        R::TogetherAxialUnsupported { face, kind } => R::TogetherAxialUnsupported { face, kind },
        R::TogetherNotAxial { face, what } => R::TogetherNotAxial { face, what },
        R::TogetherAxialCorner {
            vertex,
            surfaces,
            what,
        } => R::TogetherAxialCorner {
            vertex,
            surfaces,
            what,
        },
        R::TogetherAxialEdge { edge, what } => R::TogetherAxialEdge { edge, what },
        R::TogetherConicArc { edge, conic } => R::TogetherConicArc { edge, conic },
        // The clearance at the bracket's lower end.
        R::TogetherAxialMeetingLine {
            caps,
            wall,
            clearance,
        } => R::TogetherAxialMeetingLine {
            caps,
            wall,
            clearance: end(clearance, Infimum),
        },
        R::Escalated { source } => R::Escalated { source },
        R::Op { edge, error } => R::Op { edge, error },
        R::Join { refusal } => R::Join { refusal },
        R::ResultNotClosed { errors } => R::ResultNotClosed { errors },
    }
}

/// The analytic offset mint's refusal, folded arm by arm.
fn fold_offset_error<T: Real>(
    error: geom_brep::OffsetError<T>,
    end: fn(T, BracketEnd) -> f64,
) -> geom_brep::OffsetError<f64> {
    use BracketEnd::{Infimum, Supremum};
    use geom_brep::OffsetError as O;
    match error {
        // The realized radius at its smallest is the end that met the
        // floor.
        O::RadiusFloor { kind, realized } => O::RadiusFloor {
            kind,
            realized: end(realized, Infimum),
        },
        // The realized minor at its largest is the end that reaches the
        // major.
        O::RadiusBeyondRange { kind, refusal } => O::RadiusBeyondRange { kind, refusal },
        O::TorusRing { realized_minor } => O::TorusRing {
            realized_minor: end(realized_minor, Supremum),
        },
        O::NotClosedUnderOffset => O::NotClosedUnderOffset,
        O::ApproxNesting => O::ApproxNesting,
        O::EllipticCylinder => O::EllipticCylinder,
        O::ScrewWall => O::ScrewWall,
        O::Spheroid => O::Spheroid,
        O::SpindleSheet => O::SpindleSheet,
        O::Escalated { source } => O::Escalated { source },
    }
}

/// A move at its longest, either sign.
fn longest<T: Real>(offset: T, end: fn(T, BracketEnd) -> f64) -> f64 {
    let (lo, hi) = (
        end(offset, BracketEnd::Infimum),
        end(offset, BracketEnd::Supremum),
    );
    if hi.abs() > lo.abs() { hi } else { lo }
}

/// A corner root's verdict, folded arm by arm.
fn fold_corner_verdict<T: Real>(
    verdict: topo::CornerVerdict<T>,
    end: fn(T, BracketEnd) -> f64,
) -> topo::CornerVerdict<f64> {
    use topo::CornerVerdict as C;
    match verdict {
        // The sine as near zero as the bracket admits: the reading
        // under which the surface grazes.
        C::Graze { sine } => {
            let (lo, hi) = (
                end(sine, BracketEnd::Infimum),
                end(sine, BracketEnd::Supremum),
            );
            C::Graze {
                sine: if lo.abs() < hi.abs() { lo } else { hi },
            }
        }
        C::NoRoot => C::NoRoot,
        C::ComesBack { offset } => C::ComesBack {
            offset: longest(offset, end),
        },
        C::Unread { why } => C::Unread { why },
        C::Unstored { why } => C::Unstored { why },
        C::Undecided { source } => C::Undecided { source },
        C::PathUnread { why } => C::PathUnread { why },
        C::ReturnUnread { spent } => C::ReturnUnread { spent },
        C::Fault { what } => C::Fault { what },
        C::Unsupported { what } => C::Unsupported { what },
    }
}

/// The boundary-row extraction's refusal, folded arm by arm.
fn fold_iso_row_error<T: Real>(
    error: geom_brep::IsoRowError<T>,
    end: fn(T, BracketEnd) -> f64,
) -> geom_brep::IsoRowError<f64> {
    use BracketEnd::Infimum;
    use geom_brep::IsoRowError as I;
    match error {
        // Either end is interior to the domain; the infimum is the one
        // reported.
        I::Interior { axis, at, domain } => I::Interior {
            axis,
            at: end(at, Infimum),
            domain,
        },
        I::Structure { source } => I::Structure { source },
        I::Escalated { source } => I::Escalated { source },
        I::WeightsNotSeparable { control_counts } => I::WeightsNotSeparable { control_counts },
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use verbs::VerbKind;

    /// The shell's join names the shell's own scalar parameter.
    #[test]
    fn the_slot_join_names_the_shells_parameter() {
        assert_eq!(
            SHELL_SLOTS.size_param.verb(),
            VerbKind::Shell,
            "the shell's join names another verb's scalar parameter"
        );
        assert_eq!(SHELL_SLOTS.size_slot, SlotId::ShellThickness);
    }

    /// The fold keeps every number: at `f64` the witness IS the value,
    /// so the folded kernel error displays exactly as the unfolded one
    /// (the document's `NodeErrorKind::Shell` wraps it under a prefix;
    /// the claim is about the inner error).
    #[test]
    fn the_fold_at_f64_is_the_identity_on_display() {
        let e: ShellError<f64> = ShellError::Thickness {
            thickness: 1e-12,
            refusal: topo::ThicknessRefusal::Band(topo::ThicknessVerdict::Zero),
        };
        let text = e.render(geom_brep::recourse::Reading::Build);
        assert_eq!(
            fold_shell_error_at(e).render(geom_brep::recourse::Reading::Build),
            text
        );
    }

    /// **Which end each field reports**, pinned on brackets whose two
    /// ends differ: the refused thickness and a clearance gap at their
    /// infimum, the needed wall at its supremum. A fold that read one
    /// end everywhere would red here on the field it got wrong.
    #[test]
    fn the_interval_witness_reports_the_end_each_field_declares() {
        use geom_core::{Interval, Point2, Tol};
        use profile::RawLoop;
        // The keys are carried verbatim by the fold; any two faces of
        // any body serve, so a unit cube's first two are read.
        let plane = profile::SketchPlane::from_frame(geom_core::RigidMotion::axes_xy(
            geom_core::Point3::new(0.0, 0.0, 0.0),
        ));
        let square = profile::ProfileLoop::polygon(
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .into_iter()
                .map(|(x, y)| Point2::new(x, y)),
        );
        let prof = profile::Profile::new(plane, vec![square])
            .validate(Tol::witness())
            .expect("a unit square validates");
        let cube = sweep::extrude(
            &prof,
            sweep::Extrusion::straight(1.0_f64, sweep::ExtrudeSide::Along),
            Tol::witness(),
        )
        .expect("a unit cube extrudes");
        let mut faces = cube.body.faces().map(|(k, _)| k);
        let (face, other) = (
            faces.next().expect("a face"),
            faces.next().expect("another"),
        );
        let e: ShellError<Interval> = ShellError::WallClearance {
            face,
            other,
            gap: Interval::from_bounds(0.9, 1.1),
            needed: Interval::from_bounds(1.2, 1.3),
        };
        match fold_shell_error_at(e) {
            ShellError::WallClearance { gap, needed, .. } => {
                assert_eq!(gap, 0.9, "the gap reports its infimum");
                assert_eq!(needed, 1.3, "the needed wall reports its supremum");
            }
            other => panic!("the arm moved: {other:?}"),
        }
        let e: ShellError<Interval> = ShellError::Thickness {
            thickness: Interval::from_bounds(-0.2, 0.1),
            refusal: topo::ThicknessRefusal::Band(topo::ThicknessVerdict::Zero),
        };
        match fold_shell_error_at(e) {
            ShellError::Thickness { thickness, .. } => {
                assert_eq!(thickness, -0.2, "the thickness reports its infimum");
            }
            other => panic!("the arm moved: {other:?}"),
        }
    }
}
