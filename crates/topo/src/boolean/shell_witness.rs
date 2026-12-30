//! **What an uncut cell complex is to the other operand** — a set of
//! faces of one operand that the other operand's boundary does not
//! cut. Two answers come from these sources, and they are asked in order:
//!
//! 1. **a side**, In or Out, from the complex's own points
//!    (the cell-dimension witness ladder, [`complex_side`]);
//! 2. for a whole shell of which no corner, edge middle or point inside a
//!    flat face finds one, **a side** from the lines along which it can
//!    leave the other boundary ([`beside_edges`]), and where no line does,
//!    from a point inside a spline face;
//! 3. for one of which none does either ([`Against::NoSide`]),
//!    **`On`** — the shell lies on a shell of
//!    the other operand — from the coincidences the reduction settled
//!    ([`on_verdict`], [`check_mutual`]).
//!
//! Two questions read it:
//!
//! - **the uncut-shell verdict** ([`shell_verdict`]): the containment
//!   fallback's per-shell verdict and the uncut-component probe of
//!   `setopfinish`. Both answers apply. The containment fallback runs
//!   only when the operands have no crossings, and for a curved
//!   boundary the extent certificates that run before it
//!   (`ops::sphere_extent_scan`, `ops::section_extent_pass`) certify
//!   that none was missed. The one pair they leave is a face pair the
//!   reduction settled one carrier, whose section is no curve: the
//!   section pass defers it to the shells' verdicts
//!   (`ops::OnDeferred::answered` states when they answer it).
//!   `setopfinish` classifies a component that carries no section face,
//!   on the crossings path below.
//! - **section-loop role resolution** (`join::resolve_roles_geometric`):
//!   the region faces flanking each loop of a completed section
//!   polygon, read once every polygon is cut, on the crossings path.
//!   Only the side applies: a region is not a shell.
//!
//! **On the crossings path the complex may be crossed when it is read.**
//! The join cuts every crossing the reduction found, and a section loop
//! that lies inside a face of each operand is not one of those: the
//! interior-loop guard finds or excludes it, before the join, and its
//! refusal is raised only once the body is built and gated
//! (`ops::Joined::Connected`'s `interior_loops`). So a side read here of a
//! complex that such a loop crosses may be wrong, and the operation then
//! refuses: no result rests on it. A wrong side would first stop the zip or
//! the gate as a kernel fault, so where the guard refused, no point inside a
//! spline face is asked, for a role or for a shell (`join::UncutLoops`).
//!
//! # The side: the witness ladder
//!
//! An uncut complex meets the other operand's boundary only where it
//! lies ON it (a seam, a declared flush face, a vertex at rest on a
//! face), so the crate's witness ladder ([`crate::stands`]) reads its
//! side, each witness probed with [`crate::point_in_solid`] against the other
//! operand.
//!
//! The ladder consults no record of contacts, at any dimension. A
//! vertex the reduction recorded ON a solid of the other operand is there
//! by geometry, within the band's zero, and that solid reads it
//! `OnBoundary`; a declared pair whose carriers sit in the band's sliver
//! is refused by the reduction before any witness runs. So a recorded
//! contact never reads `Out`, and reads `In` only inside another solid of
//! the operand, one overlapping the first, which
//! [`debug_assert_contacts_undecisive`] checks on every boolean that
//! reaches the ladder.
//!
//! **A witness of each cell on the boundary is no proof that the cell
//! is.** Two unit squares side by side, one half a side up, share half a
//! side, and the middle of either's is a corner of their union. So a shell
//! none of whose witnesses finds a side is asked beside lines: the edges of
//! the other solid's faces that rest on the shell's, and the shell's own.
//! From such a line the face runs into the other solid's material or out of
//! it, and no point is chosen inside a face, so a box reads what its members
//! do. That is why the lines go ahead of the ladder's fourth rung, a point
//! chosen inside a spline face. **Two lines that read two sides refuse**, both named
//! ([`ShellOpen::Parted`]): with no crossing found between them, what tells
//! them apart is below what a crossing is read at. No drawn body reaches it.
//!
//! No line reads a face that leaves the other boundary tangent to it, nor a
//! spline face of the shell's own, whose normal no point of its edge gives.
//! What sides those is a point of the inside: a flat face's, ahead of the
//! lines, or a spline one's, after them. *Not yet*: a face of another curved kind that leaves
//! the boundary tangent to it
//! (`work/nearcopy/a-shell-that-leaves-the-other-boundary-tangent-to-it-refuses-coincident-shell.md`).
//!
//! When no witness decides, the first face a witness could not be read
//! against is the refusal, as a ray walk ranks the limit that blocked a
//! ray ([`crate::ray_walk::walk`]). An in-band reading is about one
//! point, possibly near a face far from the complex, and rides along as
//! evidence only: a shell with one and no limit refuses
//! [`BooleanError::ShellWitnessExhausted`].
//!
//! # `On`: the settled coincidences
//!
//! A shell every witness of which reads `OnBoundary` may lie wholly ON
//! the other operand's boundary: one body twice, or one operand's shell
//! carried unchanged into the other. No point of such a shell is off
//! that boundary, so the ladder cannot name it; the coincidence ladder
//! can. This answer reads reduction records — the face pairs the
//! reduction SETTLED one carrier (`BooleanReduction`'s `coincident`:
//! the verified declarations) — and never values,
//! nor how many witnesses read `OnBoundary`. The shell is `On` a shell
//! of the other operand when every face of each is in a settled pair
//! with a face of the other, the pairs agree on orientation
//! ([`on_verdict`]), and the partner reads `On` back ([`check_mutual`]).
//! The two then hold one surface, and [`on_kept`] keeps or drops each
//! copy by Eq. 15.3, the rule for a coincident face pair. Where the
//! pairs certify less — a face with no settled pair, mixed
//! orientations, no partner covered back — the boolean refuses
//! [`BooleanError::CoincidentShell`].
//!
//! **A pair covers where its two faces share area** ([`covers`]). Two faces of
//! one plane that meet along a line, or at a corner, are settled one carrier
//! too, and neither lies on the other there. So each pair of the shell is
//! asked how the two meet, of the reader that asks it wherever a verdict put
//! two faces on one carrier ([`super::region_meeting`]), and one that only
//! touches is no pair of the shell's.
//!
//! *Not yet*: a pair that reader cannot read, a spline wall's first, is
//! taken for one that covers
//! (`work/nearcopy/a-pair-of-spline-faces-that-only-touch-is-taken-for-one-that-covers.md`).
//!
//! A shell may reach the `On` question with a face off the other
//! boundary: one that offers no point of its inside, or whose one could
//! not be read ([`crate::stands`], rungs 3 and 4). Such a shell reads `On`
//! where each of its faces is settled one carrier with a face of the other
//! (by the glue door's margin, a declaration or the recipe). Two faces on
//! one carrier whose patches differ read `On` only where their edges
//! coincide as well; where an edge of one leaves the other solid's
//! boundary, its midpoint sides the shell. Any other such shell refuses
//! typed.

use geom_core::k_stats;
use geom_core::{Band, Decide, Tol};
use std::collections::BTreeSet;

use super::CarrierUse;
use super::join::{Across, BesideLine, Line, UncutLoops};
use super::overlap::{
    CarrierRegion, OverlapRefusal, OverlapUnread, RegionCell, RegionMeets, region_meeting,
};
use super::{
    BooleanError, BooleanOp, Operand, ReductionContacts, RidingEdge, SettledPair, SideCode,
};
use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, ShellKey, VertexKey};
use crate::face_boxes::Indexed;
use crate::solid_contain::{
    PointInSolidError, SolidContainment, SolidFaces, point_in_solid_faces, point_in_solid_of,
};
use crate::stands::{LadderRefusal, Reading, Route, Rungs, Strict, Witness, ladder};
use geom_core::ladder::{Climb, Ranked, Refusal, climb_agreeing};

geom_core::decisions! {
    /// Where a cell complex of one operand stands against the other.
    pub enum ShellWitnessRead {
        /// Which side of the other operand's boundary the complex lies on,
        /// or that no witness read one ([`Against::NoSide`]).
        Side,
        /// Which side of a face of one operand another face leaves an edge
        /// of it to, where the edge lies in that other face
        /// ([`super::join::beside_line`]).
        BesideLine,
        /// Whether the shell lies on a shell of the other operand, and which
        /// way the two face ([`on_verdict`]).
        On,
    }
}

/// **What a complex is to the other operand's boundary**
/// ([`complex_side`]).
#[derive(Debug)]
pub(super) enum Against {
    /// Off it, on this side: a point of the complex, or a line that it leaves
    /// the boundary by, reads it.
    Off(Strict),
    /// No witness found a side, and none was refused. Each point the
    /// complex offers lies on the boundary; a face of it may offer none of
    /// its inside, where no point tried is certified in it
    /// ([`crate::stands`]). A point tried and left undecided, or a spline
    /// face's that was refused, is said beside the answer
    /// ([`complex_side`]). So it
    /// is no claim that the complex lies on the boundary: a caller that needs
    /// that asks it ([`on_verdict`]).
    NoSide,
    /// No witness found a side, and one was refused.
    Undecided(Box<crate::stands::Tally>),
}

/// [`Against`] as the record holds it, where it is an answer: the side, or
/// none found.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Said(Option<Strict>);

impl k_stats::Answer for Said {
    fn says(self) -> k_stats::Says {
        self.0.map_or(geom_core::Sign::Zero, Strict::sign).says()
    }
}

impl From<LadderRefusal> for BooleanError {
    fn from(refusal: LadderRefusal) -> Self {
        match refusal {
            LadderRefusal::Desync { what, .. } => Self::JoinDesync { what },
            LadderRefusal::Containment(e) => Self::Containment(e),
        }
    }
}

/// What the cell complex `faces` of `body` is to `other`'s boundary, read
/// off its first decisive witness ([`crate::stands::ladder`]). Where none
/// decides, a whole shell is asked beside the lines it can leave that
/// boundary by ([`beside_edges`]), and then for a point inside a spline face
/// ([`Asked`]).
///
/// **The premise is the caller's**: the complex crosses no part of the
/// boundary. Each caller says at its call what proves it, or what refuses
/// the operation where it does not hold; nothing here checks it, and what
/// the witnesses read is not on the record to show it broken.
///
/// **It is one question** ([`k_stats::asked`]), and the record holds its
/// answer and none of the witnesses read on the way. By the premise every
/// point of the complex off the boundary is on the one side, so a member of
/// a box that reads its side off another witness reads the same side. That
/// no witness found a side rests on every one of them: with one refused,
/// which a member may decide, the question stands unanswered with its
/// escalation; and where the search for a face's point left something
/// undecided, the answer is given with that beside it, an escalation or a
/// candidate left unread ([`crate::stands::ladder`], which says what a
/// drive makes of the second).
///
/// `other` is the operand `other_operand` as its caller handed it in,
/// read as given, its solids selected once an operation
/// ([`Indexed::material`]), whose every witness reads the faces near it.
///
/// # Errors
///
/// [`BooleanError::InsideOutOperand`] when a witness reads `other`'s
/// side at infinity inside its material ([`inside_out_operand`]);
/// [`BooleanError::Containment`] when a probe refuses otherwise about
/// the other operand; [`BooleanError::JoinDesync`] when the complex
/// does not walk.
pub(super) fn complex_side<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &[FaceKey],
    asked: Asked<'_, T>,
    (other, other_operand): (&Indexed<'_, T>, Operand),
    band: Band,
    tol: Tol,
) -> Result<Against, BooleanError> {
    enum Unsided {
        Undecided(Box<crate::stands::Tally>),
        Refused(BooleanError),
    }
    let probe = |q| {
        let read = other
            .material()
            .and_then(|material| material.place(q, band, tol));
        Witness::of(read).map_err(|e| match e {
            PointInSolidError::InsideOut => inside_out_operand(other, other_operand, q, band, tol),
            e => BooleanError::Containment(e),
        })
    };
    let read = k_stats::asked_bare(ShellWitnessRead::Side, || {
        let climb = |rungs| {
            ladder(body, faces, (rungs, Route::Dropped), band, probe).map_err(Unsided::Refused)
        };
        let rungs = match asked {
            Asked::Region(rungs) => rungs,
            Asked::Shell(..) => Rungs::BelowSpline,
        };
        let t = match climb(rungs)? {
            Reading::Side(side) => return Ok(Said(Some(side))),
            Reading::Undecided(t) => t,
        };
        let along = |t: Box<crate::stands::Tally>| {
            if t.kept.is_empty() {
                Ok(Said(None))
            } else {
                Err(Unsided::Undecided(t))
            }
        };
        let Asked::Shell(shell, settled) = asked else {
            return along(t);
        };
        let beside = beside_edges(body, faces, (other, other_operand), settled, band);
        match beside.map_err(Unsided::Refused)? {
            Beside::Side(side) => Ok(Said(Some(side))),
            nothing @ (Beside::Along | Beside::Undecided) => {
                if settled.uncut == UncutLoops::Excluded
                    && let Reading::Side(side) = climb(Rungs::SplineAlone)?
                {
                    return Ok(Said(Some(side)));
                }
                match nothing {
                    Beside::Along => along(t),
                    _ => Err(Unsided::Undecided(t)),
                }
            }
            Beside::Parted(edges) => Err(Unsided::Refused(BooleanError::ShellWitnessExhausted {
                operand: other_operand.other(),
                shell,
                on_boundary: t.on_boundary,
                in_band: t.in_band,
                open: ShellOpen::Parted(edges),
            })),
        }
    });
    match read {
        Ok(Said(Some(side))) => Ok(Against::Off(side)),
        Ok(Said(None)) => Ok(Against::NoSide),
        Err(Unsided::Undecided(t)) => Ok(Against::Undecided(t)),
        Err(Unsided::Refused(e)) => Err(e),
    }
}

/// Which complex [`complex_side`] is asked of, and so what it reads.
#[derive(Clone, Copy)]
pub(super) enum Asked<'a, T: geom_core::Real> {
    /// A region of a face, on these rungs of the ladder alone: the caller
    /// has readings of its own between them.
    Region(Rungs),
    /// A whole shell, by its key: the ladder's rungs below the spline one,
    /// then the lines it can leave the boundary by, then the spline one.
    Shell(ShellKey, Settled<'a, T>),
}

/// What the reduction settled between a shell's faces and the other
/// operand's, which the question of a shell on the other boundary reads.
#[derive(Clone, Copy)]
pub(super) struct Settled<'a, T: geom_core::Real> {
    /// The face pairs settled one carrier.
    pub pairs: &'a [SettledPair],
    /// The other operand's edges that ride a face of such a pair, and the
    /// face ([`super::BooleanReduction::riding`]).
    pub riding: &'a [RidingEdge],
    /// The other operand's working copy, whose edges they name.
    pub working: &'a Body<T>,
    /// Whether a section loop may cross the shell uncut: then no point inside
    /// a spline face of it is asked. None can where the boundaries have no
    /// crossing.
    pub uncut: UncutLoops,
}

/// What [`beside_edges`] read.
enum Beside {
    /// Every edge that reads a side reads this one.
    Side(Strict),
    /// Every edge reads along the boundary, or there is none.
    Along,
    /// No edge reads a side, and one was left undecided.
    Undecided,
    /// These two read two sides, each an edge of its operand's working copy.
    Parted([(Operand, EdgeKey); 2]),
}

/// **The side of `other` that the complex `faces` of `body` leaves a line on
/// its boundary to** (module docs), each line read by
/// [`super::join::beside_line`]:
///
/// - every edge of a face of `other` settled one carrier with a face of the
///   complex, to both sides of it in that face, where the face holds it: a
///   face that lies on the boundary in part leaves it along one;
/// - every edge of the complex's faces, into its face: a face that lies on
///   none of the boundary, on one carrier with a face of `other` or not, is
///   on it along its edges.
///
/// Where every one reads along a face of `other`, what of the complex these
/// lines bound lies on the boundary.
///
/// # Errors
///
/// [`super::join::beside_line`]'s own.
fn beside_edges<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &[FaceKey],
    (other, other_operand): (&Indexed<'_, T>, Operand),
    settled: Settled<'_, T>,
    band: Band,
) -> Result<Beside, BooleanError> {
    let Settled {
        riding, working, ..
    } = settled;
    let of_shell: BTreeSet<FaceKey> = faces.iter().copied().collect();
    let ridden = (riding.iter())
        .filter(|line| line.of == other_operand && of_shell.contains(&line.face))
        .flat_map(|&RidingEdge { edge, face, .. }| {
            [Across::Left, Across::Right].map(|way| (Line::Riding(working, edge), face, way))
        });
    let own = faces.iter().flat_map(|&face| {
        let members = body.proven_face(face).boundary();
        members.filter_map(move |member| match member {
            crate::live::BoundaryMember::Edge { he, half, edge } => {
                let way = if edge.record().he_plus == he {
                    Across::Left
                } else {
                    Across::Right
                };
                Some((Line::Own(half.edge), face, way))
            }
            crate::live::BoundaryMember::Isolated { .. } => None,
        })
    });
    let read = |(line, face, way)| {
        super::join::beside_line((other, other_operand), line, (body, face), way, band)
    };
    let sides = ridden.chain(own);
    let same = |a: &Result<BesideLine, _>, b: &Result<_, _>| matches!((a, b), (Ok((x, _)), Ok((y, _))) if x == y);
    // any-climb: pin — two_squares_half_a_side_apart_meet_their_operand_again
    Ok(match climb_agreeing::<T, _, _, _>(sides, read, same) {
        Ok(Climb::Answered { answer, .. }) => Beside::Side(answer?.0),
        Ok(Climb::Passed) => Beside::Along,
        Ok(Climb::Undecided(())) => Beside::Undecided,
        Err(two) => Beside::Parted([two.first?.1, two.other?.1]),
    })
}

/// **The refusal for an operand read inside-out at `q`**:
/// [`BooleanError::InsideOutOperand`], naming each solid of `operand`
/// whose own selection, read as given, holds `q`'s side at infinity
/// ([`crate::ValidationError::SliverInsideOut`]: the at-rest gate refuses
/// such a solid itself, so an operand it passed holds none).
///
/// # Panics
///
/// Where a solid's faces do not select: they are a part of the whole
/// operand's, which selected before the witness read it inside-out.
pub(super) fn inside_out_operand<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    operand: Operand,
    q: geom_core::Point3<T>,
    band: Band,
    tol: Tol,
) -> BooleanError {
    let mut errors = Vec::new();
    for (solid, _) in body.solids() {
        let sel = match SolidFaces::of(body, solid) {
            Ok(sel) => sel.read_as_given(),
            Err(e) => unreachable!(
                "{operand:?} operand's solid {solid:?}, a key of its own, does not select ({e:?}), \
                 where the whole operand's faces selected"
            ),
        };
        if matches!(
            point_in_solid_faces(&sel, q, band, tol),
            Err(PointInSolidError::InsideOut)
        ) {
            errors.push(crate::ValidationError::SliverInsideOut { solid });
        }
    }
    BooleanError::InsideOutOperand { operand, errors }
}

/// What an uncut shell of one operand is to the other operand: on one
/// side of its boundary, or `On` it (module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShellVerdict {
    /// The side a point of the shell or a line of it reads: `In` or `Out`.
    Side(SideCode),
    /// The shell lies on `partner`, a shell of the other operand, and
    /// `partner` lies on it.
    On {
        /// The other operand's shell, in the other body's keys.
        partner: ShellKey,
        /// A use of the one-carrier verdict of the first settled pair
        /// between the two shells, whose orientation every one shares:
        /// every one aligned, or every one opposed.
        verdict: CarrierUse,
    },
}

/// What left a shell's side open
/// ([`BooleanError::ShellWitnessExhausted`]).
///
/// The façade does not carry this rung (`scripts/payload-rung-sweep.py` cites
/// this paragraph): each case ends in one recourse, and the sentence says
/// which case it is. The falsifier is a caller that acts on the case.
#[derive(Clone, Debug)]
pub enum ShellOpen {
    /// No point of the shell reads a side: the first reading in band,
    /// evidence about one witness and not the cause, which is that none
    /// decided. `None` where every point lies on the other's boundary and what
    /// was left open is beside a line, an edge of either operand.
    Witnesses(Option<PointInSolidError>),
    /// Two lines that read it on two sides ([`beside_edges`]). Nothing was
    /// found to cross the shell, so the two differ by less than a crossing
    /// is read at, and neither side is taken. Each is an edge of its
    /// operand's working copy.
    Parted([(Operand, EdgeKey); 2]),
    /// No point or line of the shell reads a side, and whether these two faces
    /// share area or only touch is in band ([`covers`]): the shell's own, and
    /// one of the other operand's that a verdict put on its carrier.
    Pair {
        /// The shell's face.
        face: FaceKey,
        /// The other operand's.
        other: FaceKey,
        /// What was left undecided.
        why: Box<OverlapRefusal>,
    },
}

/// What a shell's settled coincidence pairs say about its orientation
/// against the other operand, where they do not certify it `On`
/// ([`BooleanError::CoincidentShell`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellOrientation {
    /// Every pair is aligned, but the faces paired are not one shell
    /// of the other operand lying back on this one.
    Same,
    /// Every pair is opposed, with the same shortfall.
    Opposite,
    /// Some pairs are aligned and some opposed.
    Mixed,
    /// `face` has no settled pair, so no orientation is read.
    Unpaired {
        /// The shell's first face, in arena order of the shell's face
        /// list, that no settled pair names.
        face: FaceKey,
    },
}

/// The verdict on the uncut `shell` of `body` against `other`: the
/// ladder (module docs) over the shell's faces, then, where every
/// witness read `OnBoundary`, the `On` question ([`on_verdict`]).
///
/// # Errors
///
/// [`BooleanError::Containment`] when a probe refuses about the other
/// operand, or when no witness decides and one reached a cap, met a face
/// the door cannot read or a volume that could not side its rays;
/// [`BooleanError::ShellWitnessExhausted`] when no witness decides and
/// one read in-band; [`BooleanError::CoincidentShell`]
/// when every witness lies on the other boundary and the settled pairs
/// do not certify `On`; [`BooleanError::JoinDesync`] when the shell
/// does not walk.
pub(super) fn shell_verdict<T: Decide + crate::props::AtRestPolicy>(
    (body, shell, operand): (&Body<T>, ShellKey, Operand),
    other: &Indexed<'_, T>,
    settled: Settled<'_, T>,
    band: Band,
    tol: Tol,
) -> Result<ShellVerdict, BooleanError> {
    let faces = &body
        .get_shell(shell)
        .ok_or(BooleanError::JoinDesync {
            what: "uncut shell no longer resolves",
        })?
        .faces;
    // The premise: the containment fallback runs only where the operands'
    // boundaries were found to have no crossing. `setopfinish` asks of a
    // component that met none of those the join cut, and a loop that crosses
    // it inside a face refuses the operation after (module docs): `settled`
    // says whether one may.
    let t = match complex_side(
        body,
        faces,
        Asked::Shell(shell, settled),
        (other, operand.other()),
        band,
        tol,
    )? {
        Against::Off(Strict::In) => return Ok(ShellVerdict::Side(SideCode::In)),
        Against::Off(Strict::Out) => return Ok(ShellVerdict::Side(SideCode::Out)),
        Against::NoSide => {
            return on_verdict((body, shell, operand), faces, other, settled.pairs, band);
        }
        Against::Undecided(t) => t,
    };
    let exhausted = |first| {
        Err(BooleanError::ShellWitnessExhausted {
            operand,
            shell,
            on_boundary: t.on_boundary,
            in_band: t.in_band,
            open: ShellOpen::Witnesses(first),
        })
    };
    match t.kept.ranked() {
        Ranked::Capped(e) | Ranked::Blocked(e) => Err(BooleanError::Containment(e)),
        Ranked::InBand(e) | Ranked::Unsettled(e) => exhausted(Some(e)),
        // No witness was refused, so what was left open is beside an edge.
        Ranked::Neither => exhausted(None),
    }
}

/// What [`on_verdict`]'s question answers: the partner and how the two face, or
/// why there is none.
#[derive(Clone, Copy, PartialEq, Eq)]
struct LiesOn(Result<(ShellKey, CarrierUse), ShellOrientation>);

impl k_stats::Answer for LiesOn {
    fn says(self) -> k_stats::Says {
        match self.0 {
            Ok((_, verdict)) if verdict.aligned() => geom_core::Sign::Positive,
            Ok(_) => geom_core::Sign::Negative,
            Err(_) => geom_core::Sign::Zero,
        }
        .says()
    }
}

/// **The `On` question, this shell's half** (module docs): is every
/// face of `shell` covered ([`covers`]) by a face of exactly
/// one shell of `other`, at one orientation? The other half — that
/// shell answering the same of this one — is [`check_mutual`]'s.
///
/// Coverage, not counts: a face may pair with several faces of the
/// partner, and the partner's faces with several of this shell's.
///
/// It is one question, and the record holds its answer.
fn on_verdict<T: Decide + crate::props::AtRestPolicy>(
    (body, shell, operand): (&Body<T>, ShellKey, Operand),
    faces: &[FaceKey],
    other: &Body<T>,
    coincident: &[SettledPair],
    band: Band,
) -> Result<ShellVerdict, BooleanError> {
    let mine: BTreeSet<FaceKey> = faces.iter().copied().collect();
    let read: Result<_, BooleanError> = k_stats::asked_bare(ShellWitnessRead::On, || {
        // (this shell's face, the paired face's shell, the relation)
        let mut pairs: Vec<(FaceKey, ShellKey, CarrierUse)> = Vec::new();
        for p in coincident {
            let (f, g) = match operand {
                Operand::A => (p.a, p.b),
                Operand::B => (p.b, p.a),
            };
            if !mine.contains(&f) {
                continue;
            }
            let theirs = other
                .get_face(g)
                .map(|f| f.shell)
                .ok_or(BooleanError::JoinDesync {
                    what: "a settled pair names a face the other operand lacks",
                })?;
            let covered = covers((body, f), (other, g), p.verdict, band).map_err(|why| match why {
                Uncovered::Open(why) => BooleanError::ShellWitnessExhausted {
                    operand,
                    shell,
                    on_boundary: 0,
                    in_band: 0,
                    open: ShellOpen::Pair {
                        face: f,
                        other: g,
                        why,
                    },
                },
                Uncovered::Contradicts(what) => BooleanError::JoinDesync { what },
            });
            if covered? {
                pairs.push((f, theirs, p.verdict));
            }
        }
        Ok(LiesOn(lies_on(faces, &pairs)))
    });
    match read?.0 {
        Ok((partner, verdict)) => Ok(ShellVerdict::On { partner, verdict }),
        Err(orientation) => Err(BooleanError::CoincidentShell {
            operand,
            shell,
            orientation,
        }),
    }
}

/// The one shell that covers each of `faces`, and how it faces them, by the
/// covering `pairs`: a face, the shell of the one that covers it, the relation.
fn lies_on(
    faces: &[FaceKey],
    pairs: &[(FaceKey, ShellKey, CarrierUse)],
) -> Result<(ShellKey, CarrierUse), ShellOrientation> {
    if let Some(&face) = faces.iter().find(|&&f| !pairs.iter().any(|q| q.0 == f)) {
        return Err(ShellOrientation::Unpaired { face });
    }
    let orientation = |within: Option<ShellKey>| {
        let mut read = pairs
            .iter()
            .filter(|q| within.is_none_or(|s| q.1 == s))
            .map(|q| q.2);
        match read.next() {
            Some(first) if read.all(|x| x.aligned() == first.aligned()) => Ok(first),
            _ => Err(ShellOrientation::Mixed),
        }
    };
    let mut partners: Vec<ShellKey> = pairs.iter().map(|q| q.1).collect();
    partners.sort();
    partners.dedup();
    partners.retain(|&s| {
        faces
            .iter()
            .all(|&f| pairs.iter().any(|q| q.0 == f && q.1 == s))
    });
    let [partner] = partners[..] else {
        return Err(orientation(None).map_or_else(|mixed| mixed, facing));
    };
    orientation(Some(partner)).map(|verdict| (partner, verdict))
}

/// Why [`covers`] did not answer.
enum Uncovered {
    /// The reading is in band, or stopped at a cap.
    Open(Box<OverlapRefusal>),
    /// It contradicts the verdict that put the two on one carrier, or a key
    /// does not resolve: a kernel fault.
    Contradicts(&'static str),
}

/// **Whether two faces a verdict put on one carrier share area**, by
/// [`super::region_meeting`], the other's sense turned where the two are
/// opposed.
///
/// *Not yet*: a pair that reader has no reading of is taken to (module docs): a
/// spline wall's, one with no boundary edge, and one whose reading ends at a
/// limit that no tolerance moves ([`Refusal::Limit`]). One that ends at a cap
/// stays open.
fn covers<T: crate::props::AtRestPolicy>(
    (body, face): (&Body<T>, FaceKey),
    (other, its): (&Body<T>, FaceKey),
    verdict: CarrierUse,
    band: Band,
) -> Result<bool, Uncovered> {
    use OverlapUnread as U;
    let its = CarrierRegion::new(other, RegionCell::Face(its), !verdict.aligned());
    let met = region_meeting(CarrierRegion::face(body, face), its, band)
        .and_then(|met| met.at_least(RegionMeets::Area));
    met.or_else(|why| match why {
        OverlapRefusal::StaleFace { .. }
        | OverlapRefusal::OppositeSenses
        | OverlapRefusal::Unread(U::SquareNormals | U::OffCarrier | U::TornBoundary) => {
            Err(Uncovered::Contradicts(
                "two faces settled one carrier read as on two, or no longer resolve",
            ))
        }
        OverlapRefusal::SplineCarrier { .. } | OverlapRefusal::Unread(U::NoBoundaryEdge) => {
            Ok(true)
        }
        why => match why.refusal() {
            Ok(Refusal::Limit) => Ok(true),
            Err(_) if !matches!(why, OverlapRefusal::Senses(_)) => Err(Uncovered::Contradicts(
                "a face settled one carrier with another could not be walked",
            )),
            _ => Err(Uncovered::Open(Box::new(why))),
        },
    })
}

/// How a shell whose settled pairs share `verdict` faces its partner.
const fn facing(verdict: CarrierUse) -> ShellOrientation {
    if verdict.aligned() {
        ShellOrientation::Same
    } else {
        ShellOrientation::Opposite
    }
}

/// **The keep rule for an `On` shell**, per operand: Eq. 15.3's lump
/// for a coincident face pair keeps `operand`'s copy where it keeps the
/// first-written side's ([`super::tables::surviving_copy`]). It keeps or
/// drops a whole shell, on the verdict its faces were glued one carrier
/// by.
pub(super) fn on_kept(op: BooleanOp, operand: Operand, verdict: CarrierUse) -> bool {
    super::tables::surviving_copy(op, verdict) == Some(operand)
}

/// The shells of `verdicts` that `op` keeps for `operand`, in order.
pub(super) fn kept_shells(op: BooleanOp, operand: Operand, verdicts: &[Verdict]) -> Vec<ShellKey> {
    verdicts
        .iter()
        .filter(|(_, v)| match *v {
            ShellVerdict::Side(s) => s == super::finish::kept_side(op, operand),
            ShellVerdict::On { verdict, .. } => on_kept(op, operand, verdict),
        })
        .map(|(k, _)| *k)
        .collect()
}

/// One shell with its verdict.
pub(super) type Verdict = (ShellKey, ShellVerdict);

/// **`On` is mutual**: each `On` shell's partner reads `On` back, naming
/// it, at the same orientation. `verdicts` holds each operand's working
/// body and its shells' verdicts, A then B; `pristine` the operands at
/// rest, whose keys a partner is named in. A working shell's faces are
/// its pristine faces (it is uncut), so a face crosses between the two.
///
/// # Errors
///
/// [`BooleanError::CoincidentShell`] for the first `On` shell whose
/// partner does not read it back; [`BooleanError::JoinDesync`] for a
/// face that resolves in one key space and not the other.
pub(super) fn check_mutual<T: Decide>(
    verdicts: [(&Body<T>, &[Verdict]); 2],
    pristine: [&Body<T>; 2],
) -> Result<(), BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let first_face = |body: &Body<T>, s: ShellKey| {
        body.get_shell(s)
            .and_then(|sh| sh.faces.first().copied())
            .ok_or(desync("an On shell has no face"))
    };
    for (i, operand) in [(0, Operand::A), (1, Operand::B)] {
        let j = 1 - i;
        let (working, mine) = verdicts[i];
        let (their_working, theirs) = verdicts[j];
        for &(shell, read) in mine {
            let ShellVerdict::On { partner, verdict } = read else {
                continue;
            };
            let at_rest = pristine[i]
                .get_face(first_face(working, shell)?)
                .map(|f| f.shell)
                .ok_or(desync("an On shell's face is not its operand's at rest"))?;
            let t = their_working
                .get_face(first_face(pristine[j], partner)?)
                .map(|f| f.shell)
                .ok_or(desync("an On partner's face left its working copy"))?;
            let back = theirs.iter().find(|(s, _)| *s == t).map(|(_, v)| *v);
            let reads_back = matches!(
                back,
                Some(ShellVerdict::On { partner, verdict: theirs })
                    if partner == at_rest && theirs.aligned() == verdict.aligned()
            );
            if !reads_back {
                return Err(BooleanError::CoincidentShell {
                    operand,
                    shell,
                    orientation: facing(verdict),
                });
            }
        }
    }
    Ok(())
}

/// Every vertex the reduction recorded ON the other operand
/// (`ReductionContacts::vv`, `ReductionContacts::on`) reads `OnBoundary` or
/// in-band against some solid of it, never `In` or `Out` against every one
/// (module docs: the reason the ladder reads no contact record). Debug
/// builds only; a refusal of the probe is not this check's question and is
/// passed over.
pub(super) fn debug_assert_contacts_undecisive<T: Decide + crate::props::AtRestPolicy>(
    contacts: &ReductionContacts,
    a: (&Body<T>, &Body<T>),
    b: (&Body<T>, &Body<T>),
    band: Band,
    tol: Tol,
) {
    if !cfg!(debug_assertions) {
        return;
    }
    let check = |(body, other): (&Body<T>, &Body<T>), v: VertexKey, operand: Operand| {
        let Some(p) = body
            .get_vertex(v)
            .and_then(|vd| body.get_point(vd.point).copied())
        else {
            return;
        };
        let mut reads = other
            .solids()
            .map(|(solid, _)| point_in_solid_of(other, solid, p, band, tol));
        debug_assert!(
            reads.any(|read| !matches!(read, Ok(SolidContainment::In | SolidContainment::Out))),
            "a contact vertex of operand {operand:?} recorded ON the other operand reads \
             decisively against each solid of it"
        );
    };
    for c in contacts.vv() {
        check(a, c.a, Operand::A);
        check(b, c.b, Operand::B);
    }
    for c in contacts.on(Operand::A) {
        check(a, c.vertex, Operand::A);
    }
    for c in contacts.on(Operand::B) {
        check(b, c.vertex, Operand::B);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{CarrierUse, ShellOrientation, lies_on};
    use crate::boolean::BooleanResult;
    use crate::entity::{FaceKey, ShellKey};
    use crate::test_support::finished;
    use crate::test_support_fixtures::brick;
    use crate::{Body, union};
    use geom_core::Tol;

    /// **A partner covers the whole shell, not part of it.** A unit
    /// block S against a body of two disjoint blocks P1 and P2, by a list
    /// of covering pairs handed in: five of S's faces into P1, the
    /// sixth only into P2, and every face of P1 back into S. P1
    /// would read `On` back, so only the coverage filter in
    /// [`lies_on`] keeps S from being called `On` P1 with a face
    /// lying on P2. The reduction is not known to produce such a list,
    /// so it is built here rather than reached.
    #[test]
    fn a_shell_split_across_two_partners_is_not_on_either() {
        let tol = Tol::witness();
        let unit = (0.0, 1.0);
        let s: Body<f64> = brick(unit, unit, unit, tol);
        let p1 = finished("P1", brick::<f64>(unit, unit, unit, tol), tol);
        let p2 = finished("P2", brick::<f64>((3.0, 4.0), unit, unit, tol), tol);
        let BooleanResult::Body(other) = union(&p1, &p2, tol).unwrap() else {
            panic!("two blocks are not empty");
        };
        let shells: Vec<ShellKey> = other.body.shells().map(|(k, _)| k).collect();
        let [one, two] = shells[..] else {
            panic!("the other body holds P1 and P2");
        };
        let faces: Vec<FaceKey> = s.faces().map(|(f, _)| f).collect();
        let same = CarrierUse::fixture(geom_brep::CarrierRelation::SameOriented);
        let mut pairs: Vec<_> = faces[..5].iter().map(|&f| (f, one, same)).collect();
        pairs.extend([(faces[5], two, same), (faces[0], one, same)]);
        assert_eq!(lies_on(&faces, &pairs), Err(ShellOrientation::Same));
        pairs[5].1 = one;
        assert_eq!(lies_on(&faces, &pairs), Ok((one, same)));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tally_rows {
    use crate::boolean::{PointInSolidError, SolidContainment};
    use crate::entity::FaceKey;
    use crate::stands::{Strict, Tally, Witness};
    use geom_core::ladder::Ranked;

    /// **A refusal about one witness lets the next decide**: a face the
    /// door cannot read near it, a volume that could not side its rays,
    /// and an in-band reading are each kept and passed over, ranked limit
    /// first; a refusal about the body ends the ladder.
    #[test]
    fn a_refusal_about_one_witness_lets_the_next_decide() {
        let face = FaceKey::default();
        let mut t = Tally::default();
        for e in [
            PointInSolidError::Escalated {
                face,
                diag: geom_core::Indeterminate {
                    margin: geom_core::MarginDiag::INVALID,
                    band: geom_core::Band::new(1e-9, 1e-8).unwrap(),
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                    terminal_sliver: false,
                },
            },
            PointInSolidError::WallOutlineUnsupported { face },
            PointInSolidError::PartialConeFace { face },
            PointInSolidError::VolumeUncertified,
            PointInSolidError::ZeroVolumeBody,
            PointInSolidError::RayExhausted,
        ] {
            match Witness::of(Err(e)) {
                Ok(Witness::Blocked(e)) => t.kept.blocked(e),
                Ok(Witness::InBand(e)) => {
                    t.in_band += 1;
                    t.kept.in_band(e);
                }
                other => panic!("a refusal about one witness is passed over: {other:?}"),
            }
        }
        assert!(matches!(
            Witness::of(Ok(SolidContainment::Out)),
            Ok(Witness::Side(Strict::Out))
        ));
        assert_eq!(t.in_band, 2);
        assert!(matches!(
            t.kept.ranked(),
            Ranked::Blocked(PointInSolidError::WallOutlineUnsupported { .. })
        ));
        assert!(matches!(
            Witness::of(Err(PointInSolidError::CorruptFace { face })),
            Err(PointInSolidError::CorruptFace { .. })
        ));
    }
}

#[cfg(test)]
mod beside_edges_rows;
#[cfg(test)]
mod complex_side_rows;
#[cfg(test)]
mod covers_rows;
