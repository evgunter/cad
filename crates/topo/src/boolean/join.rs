//! Boolean joining (ch. 15 §15.7, Programs 15.13/15.14): the ch. 14
//! join skeleton (PR 3's [`ChordJoiner`]) driven **in lockstep across
//! both solids**, with `scanjoin`'s dual requirement — a candidate
//! joins only where a topological neighbor exists in BOTH solids at
//! the SAME loose end — realized through PR 4's explicit
//! [`NullEdgePairRecord`](super::NullEdgePairRecord) correspondence
//! keys and the **germ facings** ([`HalfGerm`]) recorded at insertion
//! (F9: correspondence as data, never correlated array order — the
//! book's `ssortnulledges` ordering/orientation discipline is
//! enforced as the derived sense data below, not as a sort).
//!
//! A germ's partners are ordered by their feet's parameter along the
//! germ's locus ([`along_sign`]): on the component of the pair's
//! section the operation's table carries ([`along_facing`]; the branch
//! a germ rides is decided where it is minted, [`germ_branch`]), and
//! otherwise on the germ's own straight line ([`straight_facing`]), which the pair's kinds prove
//! straight ([`germ_locus`], [`pair_section_straight_at`]). Two cylinders
//! are read on their section value ([`cylinder_read`]): every pose's
//! carried components, the parallel pose's rulings and the bisector
//! pose's arcs between its nodes among them. A plane×cone pair rides its
//! section value as well: its conic, or the four rays a plane through
//! the cone's apex cuts from it, each leaving the apex node
//! ([`rides_carried`]).
//!
//! A germ along an edge, of either solid or of both, orders nothing: its
//! site is an end of that edge, so its partner is the germ at the other
//! end, whatever the edge's carrier ([`ends_facing`]).
//!
//! # Matching is germ identity, not slots or senses (the below-copy
//! # audit)
//!
//! A section-polygon edge lies in one cell of each operand — inside a
//! face, or along an edge, where it lies in both faces the edge bounds
//! ([`super::Locus`]); its two end sites offer null-edge halves
//! *facing* that germ. The neighbor test is therefore pure data:
//!
//! - the two halves' germ **loci agree** on both operands (this
//!   subsumes the book's same-face test, is immune to mid-join face
//!   divisions, and names a segment along an edge the same at both
//!   ends, whichever flank each end attributed it to);
//! - their record **parities oppose** (the book's "opposite he1/he2
//!   roles" — 15.11's IN-record→OUT-record orientation carried as
//!   data);
//! - the A-side and B-side germs of one match carry the SAME loci (one
//!   spatial polygon edge).
//!
//! A segment whose locus on a solid is an edge is that edge: the
//! solid's adjacency skip reads the locus, not the geometry
//! ([`SegmentEdge::Locus`]).
//!
//! A matched segment's chord curve is computed once per solid, before
//! any chord is minted ([`SegmentCurve`]): the joiner mints both chords
//! on it, and the ring lane winds the run the first chord closes with
//! it ([`ring_run_turn`]). The mekr and outer lanes order the halves
//! first, topologically, and the curve is computed in that order; so
//! does a ring-face match across its segment's own edge, whose one
//! chord the two orders mint alike, and a ring of a wall face, whose
//! island winds on the face's chart closed along its section plane. Any
//! other ring-lane match — a ring of a planar face — computes the curve
//! first and orders the halves by it.
//!
//! Boolean runs mint copies of BOTH parities (In-runs mint
//! `NewVertexSide::Below` copies — the PR 4 interface fact); nothing
//! here assumes above-only: polygon-completion roles are resolved by
//! membership of the IN/OUT end-vertex sets built from the F9
//! attributes (`in_copy` = the loop through IN ends), and the germ
//! facings identify halves regardless of which side was minted.
//!
//! # The seam-orientation discipline (the derived form of the book's
//! # ssortnulledges / he1↔he2 crossover)
//!
//! Derived from the ratified conventions (outward normals, loops
//! CCW-from-outside: a half-edge with tangent `t` on a face with
//! normal `n` has interior to its LEFT, `n×t` pointing in):
//!
//! 1. **Required end state.** On the germ line of face pair (fA, fB),
//!    the boundary of fA's region inside B runs `tA(in) = nA×nB`
//!    (check: `nA×(nA×nB) ∝ proj(−nB)`, the into-B direction);
//!    `tA(out)`, `tB(in)`, `tB(out)` follow by the A↔B and in↔out
//!    mirrors, giving `tA(x) = −tB(x)`. Section loops are mates of
//!    region boundaries, so for every op — ∩ (IN,IN), ∪ (OUT,OUT),
//!    ∖ (A-OUT, revert(B-IN)) — the kept loops are antiparallel at
//!    the zip **iff each solid's section loops attach to its own
//!    regions geometrically-CCW-consistently**. Op-independent.
//!    An edge-edge germ's record may pair two COPLANAR flankers (each
//!    solid's own fold flanker, `recl::place_germ`), where `nA×nB` is
//!    zero and names no line: there the germ line is the common edge
//!    itself (`insert::plan_null_pairs`' `dirs` take the bound
//!    read On of a germ along an edge, the A flanker's where both solids
//!    hold the edge, and `fn germ_dir`'s normal cross everywhere else),
//!    and the loops' direction along it is the region boundaries' as
//!    above, read on that edge.
//! 2. **The sense theorem.** The half FACING germ `g` is UP (starts
//!    at `below_end`) iff `g`'s own-solid forward-wedge code is Out;
//!    geometrically, with the orbit-forward direction `w = σ·n_own×d`
//!    (σ the fixed orbit handedness, shared by both solids), UP ⟺
//!    `σ·det[n_own, d, n_other] > 0`. Mirror checks: a CROSSING-lane
//!    strut's two germs share the line with `d1 = −d0` ⇒ opposite
//!    senses (pierce-lane RING struts carry perpendicular germ dirs
//!    instead — their opposite senses come from the cross-solid
//!    anti-correlation below, not the shared-line mirror); the two
//!    facing germs of one polygon side ⇒ opposite senses within each
//!    solid (the neighbor test); `det[nA,d,nB] = −det[nB,d,nA]` ⇒
//!    **sense_A(g) = ¬sense_B(g) at every germ** — the cross-solid
//!    anti-correlation. Insertion mints attributes to this rule
//!    (struts included — their facing swap swaps the labels with it),
//!    so the attributes ARE the discipline; nothing rebinds later.
//!    A pierce's strut faces as its star site names it (`star::Site::tip`,
//!    read off the orbit); a vertex–vertex strut faces its germs by one
//!    rule (`insert::strut_faces_first`): a germ along the splice corner's
//!    edge names its half; otherwise the corner's walk orders them,
//!    by their sector entries, and two in one entry by their angle
//!    (`insert::strut_order`), read as distances: a germ's half-turn
//!    side at the arrival edge's reach, two germs' order at the sector's
//!    arm;
//!    where nothing orders them it refuses.
//! 3. **What the join controls.** Surgery never reverses existing
//!    halves, and chords close cycles forced by arc endpoints, so the
//!    directed cycles after every join are fixed by the senses alone:
//!    per polygon side the IN copies are chorded `up-site → down-site`
//!    on the region side (that direction CCW-bounds the IN region —
//!    the same determinant as step 2), and the section face receives
//!    the antiparallel copies. Role order moves only FACE identity:
//!    which cycle becomes the mef's new face vs stays with the old.
//!    That is orientation-neutral for outer-loop splits and mekr
//!    merges, and load-bearing exactly for RING splits, where the
//!    remainder becomes the old face's ring (a hole boundary must
//!    anti-enclose): the run must take the CCW-winding cycle —
//!    [`choose_roles`]' derived rule via [`ring_run_turn`], decided
//!    intrinsically so multi-polygon faces cannot cross it. A run that
//!    goes back along its own chord walls off nothing, so it has no
//!    winding. It is known by its edges and by what the operation has
//!    recorded as one place, before any area is asked ([`folds_back`]),
//!    and which face goes on which side is what the operation already
//!    holds: the ring's order of two tied germs, or a glued slit
//!    ([`fold_record`]).
//! 4. **Consistency theorem.** With (2) as data, (3)'s ring rule per
//!    solid, and matching that consumes the SAME germ in both solids
//!    ([`find_match`]'s slot lock), every completed polygon pair has
//!    A's IN loop antiparallel to B's IN loop, and the zip assertion
//!    ([`BooleanError::SeamOrientation`]) is a theorem with a runtime
//!    witness, not a hope.
//!
//! # The fixpoint sweep and lockstep discipline
//!
//! All pair records register up front, and [`matched_records`]
//! matches them: it repeatedly takes one valid match until quiescent
//! (each match consumes its germs, so the next round ranks only the germs
//! still free). Each germ's nearest partner is the decided argmin's
//! ([`own_nearest`]). Where the round is all mutual the matching is the
//! same in every order, so the pair met first goes and no two are
//! compared; elsewhere the nearest pair goes, the argmin's too, and a tie
//! refuses ([`first_pair`]). The criterion
//! reads only record data — loci, senses, site points, the feet of
//! sites on their section's components or their edge's conic — and the
//! segments are decided before any chord is minted.
//! Surgery moves no site, but a chord dividing a face moves the
//! face covers the loci are read against, so every locus and kind arm
//! the join reads is read in that pre-surgery state ([`SegmentPair`]). A
//! record left whole whose two
//! germs are one closed loop through its one site, a wrap edge or a
//! closed edge's vertex, is one more segment
//! ([`one_site_segments`]), read with the matched ones
//! ([`join_segments`]). The sweep then joins them in that order. Joins,
//! retirements, and completions must occur in
//! BOTH solids together; any divergence is the typed
//! [`BooleanError::JoinDesync`] refusal, never a silent mis-join.
//! There is no geometric sort and no section-area certification here:
//! boolean intersection polygons are in general non-planar (§15.7);
//! degenerate results are netted at the component stage instead.

use geom_brep::SectionPick;
use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Margin, Point3, Real, Sign, UnitVec3, Vec3};
use slotmap::SecondaryMap;
use std::collections::BTreeMap;

use super::fan::FanRead;
use super::refusal_routes::AskedReading;
use super::shell_witness::{Against, Asked, ShellWitnessRead, complex_side};
use super::{
    BooleanDecision, BooleanError, BooleanReduction, Coincide, DeclarationRead, HalfGerm, Operand,
    SectionUnbuilt, SideCode,
};
use crate::body::Body;
use crate::chord_join::{
    ChordJoiner, CutOutcome, Datum, JoinError, JoinLane, JoinPlan, Leave, SegmentCurve,
    SegmentEdge, StillToJoin, he_face,
};
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, LoopBoundary, LoopKey, VertexKey};
use crate::face_boxes::Indexed;
use crate::face_normal::{NoNormalAt, NormalAtError, face_outward_normal};
use crate::geometry::PointKey;
use crate::loop_winding::{LoopWinding, RunClosing, RunMissesEnd, Unwound};
use crate::null::NullFacePair;
use crate::stands::{Rungs, Strict};
use crate::validate::decide;
use geom_core::Tol;
use geom_core::k_stats::{Answered, AttemptEnd, Ended, checking, read_in_turn_with};
use geom_core::ladder::{
    Answering, Climb, FreeOf, Rung, Undecided, argmin_decided, climb, climb_agreeing,
};

geom_core::decisions! {
    /// How the germs of a section are paired across a face.
    pub enum GermJoinRead {
        /// A carrier moves at its foot.
        FootSpeed,
        /// Two germs' chord runs along the section.
        Chord,
        /// A foot travels along the section.
        FootTravel,
        /// A germ travels along the line.
        LineTravel,
        /// Which of two partners is the nearer.
        Nearest,
        /// A partner is on the germ's ruling.
        OnRuling,
        /// Two germs' cones share an apex.
        ShareApex,
        /// Two cones whose section a germ rides share an apex.
        ConesShareApex,
        /// An apex is on the other's axis.
        ApexCoaxial,
        /// Which way a foot heads.
        FootHeading,
        /// Which of two feet is ahead.
        FootAhead,
        /// Which way a germ leaves along an edge.
        EdgeHeading,
        /// Two germs face each other.
        Facing,
    }
}

geom_core::decisions! {
    /// The join's readings that no site raises: an undecided one is
    /// taken as nothing read or refused as the kernel's fault, so the
    /// family has no question.
    pub enum GermJoinUnraisedRead {
        /// A plane's normal has a length.
        ///
        /// A germ plane's normal-length decision: the boolean reads
        /// a plane carrier's normal into the section lanes, and
        /// decides its length there because the carrier's unit
        /// length is an at-rest convention no tier certifies. Its
        /// comparand is the vector's norm, a pure number, levered
        /// by a lower bound on the reach the section consumes it
        /// over: the joined germ sites' reach from the plane's
        /// origin ([`UnitVec3::levered`]).
        PlaneNormal,
        /// Two rulings span a plane.
        ConeApexPlane,
        /// Which side of a face a seam's germ is on: undecided, the
        /// chord says no side.
        SeamGermSide,
        /// A face holds the point of a line at which the material beside it is
        /// read, a section chord's or an edge's: undecided, the face's
        /// placement is carried unread.
        HoldsPoint,
        /// A corner of a ring run is on the segment between two others.
        ///
        /// Its distance from it, asked only of a run whose turn is not read
        /// ([`on_one_segment`]): undecided, the refusal is the turn's.
        RunCornerOnChord,
        /// Which ends of a run that lies on one segment are ends of that
        /// segment ([`Extent`]).
        RunExtent,
        /// Which way a ring run on a plane or a wall turns, Zero where it
        /// goes back along its chord ([`flat_run_turn`]).
        RingRunTurn,
    }
}

/// Each reading asks one question, whatever the site.
impl super::refusal_routes::OneQuestion for GermJoinRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::FootSpeed
            | Self::Chord
            | Self::FootTravel
            | Self::LineTravel
            | Self::Nearest
            | Self::OnRuling
            | Self::ShareApex
            | Self::FootHeading
            | Self::FootAhead
            | Self::EdgeHeading
            | Self::Facing => BooleanDecision::Coincidence(Coincide::Join, DeclarationRead::Moot),
            Self::ConesShareApex | Self::ApexCoaxial => {
                BooleanDecision::Coincidence(Coincide::Section, DeclarationRead::Moot)
            }
        }
    }
}

/// One completed section-polygon **pair**: the 2-loop null face in
/// each solid, with the loop roles as F9 data (IN copy = the loop
/// through the IN-side ends).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompletedPolygonPair {
    /// The A-clone null face.
    pub a_face: FaceKey,
    /// A's IN-copy loop.
    pub a_in_loop: LoopKey,
    /// A's OUT-copy loop.
    pub a_out_loop: LoopKey,
    /// The B-clone null face.
    pub b_face: FaceKey,
    /// B's IN-copy loop.
    pub b_in_loop: LoopKey,
    /// B's OUT-copy loop.
    pub b_out_loop: LoopKey,
}

/// The chord lane a matched segment joins by, with the section datum
/// each side's chords lie in: chosen by its germ face pair, or, where
/// no face-pair arm exists, by the conic edge its germ runs along.
#[derive(Clone, Copy)]
enum GermLane<T: geom_core::Real> {
    /// Plane × plane: the chord runs along the two planes' common line.
    Planar,
    /// A pair whose section the operation's section table carries: each
    /// side's chord is an arc of a component of the carried section,
    /// given there: the one the germ's branch names
    /// (`chord_join::JoinLane::Carried`).
    Carried(usize),
    /// A planar, B a wall: B's chords lie in A's plane.
    PlaneWall((Point3<T>, UnitVec3<T>)),
    /// A a wall, B planar: A's chords lie in B's plane.
    WallPlane((Point3<T>, UnitVec3<T>)),
    /// Two cones through one apex: both common rulings lie in the plane
    /// they span ([`cone_apex_plane`]), and each side's chord is its own
    /// wall's ruling in it.
    Rulings((Point3<T>, UnitVec3<T>)),
    /// A segment along a conic edge of the solid `on` only, lying inside
    /// the other's curved face: `on`'s chord copies its edge, and the
    /// other's is its face cut by the edge's plane, which meets that
    /// face's carrier in the edge's conic. `root` is the edge's split
    /// root, which every piece of it shares.
    EdgePlane {
        on: Operand,
        root: EdgeKey,
        plane: (Point3<T>, UnitVec3<T>),
    },
}

impl<T: geom_core::Real> GermLane<T> {
    /// How each side's ring-lane island closes, A's then B's: a planar
    /// germ face on its own plane, a wall along the section its chords
    /// lie in, a carried chord's face by the chord, and the edge's own side of an [`Self::EdgePlane`] as
    /// along its edge, since its chord copies the edge and reads no
    /// section.
    fn ring_closures(self) -> (RingClosure<T>, RingClosure<T>) {
        match self {
            Self::Planar => (RingClosure::Planar, RingClosure::Planar),
            Self::Carried(_) => (RingClosure::Chord, RingClosure::Chord),
            Self::PlaneWall(plane) => (RingClosure::Planar, RingClosure::Wall(plane)),
            Self::WallPlane(plane) => (RingClosure::Wall(plane), RingClosure::Planar),
            Self::Rulings(plane) => (RingClosure::Wall(plane), RingClosure::Wall(plane)),
            Self::EdgePlane {
                on: Operand::A,
                plane,
                ..
            } => (RingClosure::AlongEdge(Operand::A), RingClosure::Wall(plane)),
            Self::EdgePlane {
                on: Operand::B,
                plane,
                ..
            } => (RingClosure::Wall(plane), RingClosure::AlongEdge(Operand::B)),
        }
    }
}

/// The germ face pair's kind arm in [`bool_connect`]'s lane dispatch,
/// the face-pair half of [`GermLane`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KindArm {
    /// [`GermLane::Planar`].
    Planar,
    /// [`GermLane::PlaneWall`].
    PlaneWall,
    /// [`GermLane::WallPlane`].
    WallPlane,
    /// [`GermLane::Rulings`]: a cone pair through one apex, which meet in
    /// rulings through it ([`segment_arm`], [`cone_apex_plane`]).
    Apex,
    /// No face-pair arm: the edge-plane lane, where the germ runs along
    /// a conic edge of one solid in a curved face of the other, takes
    /// it, and only here, or it refuses.
    None,
}

/// The kind arm of a germ face pair by its kinds, A's kind first.
fn kind_arm(a: geom::SurfaceKind, b: geom::SurfaceKind) -> KindArm {
    use crate::meeting::plane_joins;
    use geom::SurfaceKind::Plane;
    match (a, b) {
        (Plane, Plane) => KindArm::Planar,
        (Plane, wall) if plane_joins(wall) => KindArm::PlaneWall,
        (wall, Plane) if plane_joins(wall) => KindArm::WallPlane,
        _ => KindArm::None,
    }
}

/// **A face's surface, with its key in `body`**: the face is one a germ
/// was recorded against or one a segment's halves lie on now, a key the
/// kernel recorded or read out of its own records, so a stale one is a
/// kernel bug and panics naming it ([`Body::proven_face`]), as
/// the section table's reads of the same faces do.
///
/// That no other walk reads a surface in this file is held by
/// `face_surface_tests::the_join_walks_to_a_faces_surface_in_one_place`,
/// which counts the reads in this file's source.
#[track_caller]
fn keyed_surface<T: geom_core::Real>(
    body: &Body<T>,
    face: FaceKey,
) -> (crate::geometry::SurfaceKey, &geom::Surface<T>) {
    let face = body.proven_face(face);
    (face.record().surface, face.expect_described())
}

/// **A segment's germ face pair, as [`bool_connect`] reads it** before
/// any segment's surgery divides a face: each face's surface with its
/// key, A's first, the pair's kind arm ([`segment_arm`]), which a
/// segment along an edge of both solids takes none of, and, for a
/// segment whose two ends are one record, the closed conic of the edge
/// its germ runs along ([`EdgeLoop`]). A segment inside a face of
/// each operand on a pair the operation's section table carries on a
/// fitted component takes no kind arm: `carried` names that component,
/// the one its germ's branch names, which its chords are arcs of.
struct SegmentPair<T: geom_core::Real> {
    a: (crate::geometry::SurfaceKey, geom::Surface<T>),
    b: (crate::geometry::SurfaceKey, geom::Surface<T>),
    arm: Option<KindArm>,
    carried: Option<usize>,
    site_loop: Option<EdgeLoop<T>>,
}

impl<T: crate::props::AtRestPolicy> SegmentPair<T> {
    /// The pair `seg`'s germ was recorded against, read in `red`.
    fn read(
        red: &BooleanReduction<T>,
        seg: &SectionSegment<T>,
        band: Band,
    ) -> Result<Self, BooleanError> {
        let germ = &seg.germ;
        let owned = |(key, surface): (_, &geom::Surface<T>)| (key, surface.clone());
        let (a, b) = (
            owned(keyed_surface(&red.a, germ.a_face)),
            owned(keyed_surface(&red.b, germ.b_face)),
        );
        // A pair the join carries ([`rides_carried`]) rides the carried
        // lane on the component the germ's branch names, a fitted one by
        // its certificate, a closed form (the parallel pair's rulings, a
        // coaxial pair's circles) by being exact
        // (`chord_join::carried_chord_spec`).
        let carried = match seg.lane {
            SegmentLane::AlongEdge => None,
            SegmentLane::Section => match germ_section(red, germ)? {
                Some(section) => Some(branch_component(germ.branch, section)?),
                None => None,
            },
        };
        let arm = match (seg.lane, carried) {
            (SegmentLane::AlongEdge, _) | (SegmentLane::Section, Some(_)) => None,
            (SegmentLane::Section, None) => Some(segment_arm((&a.1, &b.1), band)?),
        };
        let [(entry, _), (cand, _)] = seg.ends;
        let site_loop = if entry == cand && carried.is_none() {
            match germ_locus(&red.sections, (&red.a, &red.b), germ, band)? {
                GermLocus::Edge(Some(conic)) => Some(*conic),
                GermLocus::Straight | GermLocus::Edge(None) => {
                    return Err(BooleanError::JoinDesync {
                        what: "a one-site section loop runs along no conic edge",
                    });
                }
            }
        } else {
            None
        };
        Ok(Self {
            a,
            b,
            arm,
            carried,
            site_loop,
        })
    }
}

/// The index of the component of `section` a germ's `branch` names: its
/// site's foot's, read where the germ was minted ([`germ_branch`]).
fn branch_component<T: Decide>(
    branch: SectionPick,
    section: &geom_brep::CarriedSection<T>,
) -> Result<usize, BooleanError> {
    match branch {
        SectionPick::Component(k) if k < section.components().len() => Ok(k),
        _ => Err(BooleanError::JoinDesync {
            what: "a germ's branch does not name a component of its section",
        }),
    }
}

/// **The kind arm of a segment's germ face pair** ([`kind_arm`]), whose
/// faces' surfaces are `sa` and `sb`; two cones through one apex take
/// their rulings' plane.
fn segment_arm<T: Decide>(
    (sa, sb): (&geom::Surface<T>, &geom::Surface<T>),
    band: Band,
) -> Result<KindArm, BooleanError> {
    // Two cones through one apex meet in rulings through it, the plane
    // they span their straight lane's.
    if let (geom::Surface::Cone(one), geom::Surface::Cone(two)) = (sa, sb)
        && super::fan::cones_share_apex(FanRead::ShareApex, one.apex(), two.apex(), band)?
    {
        return Ok(KindArm::Apex);
    }
    Ok(kind_arm(sa.kind(), sb.kind()))
}

/// How one solid's ring-lane island is closed for its winding, as
/// [`choose_roles`] reads it from the germ pair, typed by the germ
/// face's kind ([`IslandClosing`] is the closing it hands
/// [`ring_run_turn`]).
#[derive(Clone, Copy)]
enum RingClosure<T: geom_core::Real> {
    /// A planar face: the island closes on the face's own plane, by the
    /// segment's curve.
    Planar,
    /// A curved face: a cylinder's island closes along this section
    /// plane, on the face's chart; an elliptic cylinder's, a sphere's, a
    /// cone's or a torus's by the segment's curve.
    Wall((Point3<T>, UnitVec3<T>)),
    /// A carried chord ([`GermLane::Carried`]), the segment's curve: it
    /// closes a planar face's island on the face's own plane, as
    /// [`Self::Planar`] does, and a cylinder's, a sphere's, a torus's or
    /// a spline face's by a path on the face.
    Chord,
    /// A segment along an edge of this solid (the named operand), of
    /// both solids or of this one alone, reads no section on this side:
    /// a planar face's island closes on its own plane, and a curved
    /// face's has nothing to close along. A match across the segment's own
    /// edge needs no closing, on a face of any kind; a curved face's any
    /// other is a join arm not yet built.
    AlongEdge(Operand),
}

/// How [`ring_run_turn`] closes a ring-lane island's open run, by the
/// face it lies on.
#[derive(Clone, Copy)]
enum IslandClosing<'a, T: geom_core::Real> {
    /// A planar face, with its outward normal: closed by the segment's
    /// curve, the chord the join mints.
    Planar(Vec3<T>, &'a SegmentCurve<T>),
    /// A wall face: closed along the section plane its chords lie in,
    /// on the face's chart.
    Wall((Point3<T>, UnitVec3<T>)),
    /// An elliptic cylinder, a sphere, a cone or a torus face: closed by
    /// the segment's curve, an arc of a plane section or a ruling
    /// ([`crate::chord_join::path_island_winding`]).
    Quadric(&'a SegmentCurve<T>),
    /// A cylinder, sphere, cone, torus or spline face closed by a carried chord,
    /// whose run may hold earlier carried chords: closed by the chord's arc with its
    /// evidence of lying on the face
    /// ([`crate::chord_join::path_island_winding_closed_by`]).
    Carried(&'a SegmentCurve<T>),
}

/// Per-solid joining state: the shared chord core plus the F9 side
/// data matching reads.
struct SolidJoin {
    joiner: ChordJoiner,
    sides: Sides,
    /// Aux surfaces minted into THIS body for curved germ pairs (M5
    /// PR 9), keyed by the datum each one IS ([`AuxDatum`]) — one mint
    /// per datum, every chord that rides it shares it (the descriptions
    /// stay key-coherent for D6).
    aux: BTreeMap<AuxDatum, crate::geometry::SurfaceKey>,
    /// `(edge, chord)` for every chord minted on a segment along this
    /// solid's `edge` ([`Self::join`]).
    along: Vec<(EdgeKey, EdgeKey)>,
    /// The two chords each join minted along one segment, each keyed to
    /// the other: what says of two *curved* edges that they are one
    /// segment ([`folds_back`]).
    twins: Twins,
}

/// Chords one join minted along one segment, each to the other.
type Twins = SecondaryMap<EdgeKey, EdgeKey>;

/// What an aux surface in [`SolidJoin::aux`] is a copy of, which is
/// what makes two chords' reads of one entry the same datum.
///
/// The shapes are kept apart because they depend on different things:
/// a partner copy depends on the partner face's surface alone, the
/// apex plane of two cones on BOTH cones, an edge's plane on that
/// edge's curve. Keying the apex plane by the partner face alone hands a
/// second cone of THIS body the first one's plane — a chord described
/// against a plane it does not lie in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum AuxDatum {
    /// A copy of the OTHER body's germ face's surface (a partner plane
    /// for a wall-side chord, a partner wall for a planar-side one).
    Partner(FaceKey),
    /// The plane two cones through one apex cross in: this body's
    /// surface and the other body's.
    ApexPlane {
        own: crate::geometry::SurfaceKey,
        partner: crate::geometry::SurfaceKey,
    },
    /// The plane of a conic edge of the solid `on`, by the edge's split
    /// root: every piece of one split edge lies on the root's conic, so
    /// they share it.
    EdgePlane { on: Operand, root: EdgeKey },
}

impl SolidJoin {
    /// The plan for joining `halves` in that order, its skip the edge
    /// the segment's locus names ([`ChordJoiner::plan`]).
    fn plan<T: Decide>(
        &self,
        body: &Body<T>,
        halves: (HalfEdgeKey, HalfEdgeKey),
        segment: Option<EdgeKey>,
    ) -> Result<JoinPlan, BooleanError> {
        self.joiner
            .plan(body, halves, SegmentEdge::Locus(segment))
            .map_err(BooleanError::from)
    }

    /// The segment's curve in `lane`, from the site of the plan's first
    /// half ([`ChordJoiner::segment_curve`]). A match whose two chords
    /// are both skipped — a loop holding both halves of the segment's
    /// edge — is refused.
    fn curve<T: geom_brep::ScalarLanes>(
        &self,
        body: &mut Body<T>,
        plan: &JoinPlan,
        lane: JoinLane<'_, T>,
        leave: Leave<T>,
    ) -> Result<SegmentCurve<T>, BooleanError> {
        let curve = self.joiner.segment_curve(body, plan, lane, leave)?;
        curve.ok_or(BooleanError::from(JoinError::SectionInvariant {
            face: plan.face(),
            what: "both chords of a matched segment are its own edge (a loop holding both \
                   halves of that edge)",
        }))
    }

    /// The wall-side curve against the germ plane through `origin` with
    /// chart normal `normal`, through
    /// [`JoinLane::Split`], its aux plane read from and minted into
    /// [`Self::aux`] under `datum`.
    fn split_curve<T: geom_brep::ScalarLanes>(
        &mut self,
        body: &mut Body<T>,
        plan: &JoinPlan,
        (origin, normal): (Point3<T>, UnitVec3<T>),
        datum: AuxDatum,
        leave: Leave<T>,
    ) -> Result<SegmentCurve<T>, BooleanError> {
        let mut ctx = crate::chord_join::SectionCtx {
            origin,
            normal,
            plane_key: self.aux.get(&datum).copied(),
        };
        let curve = self.curve(
            body,
            plan,
            JoinLane::Split(&mut ctx, crate::chord_join::SectionSource::OfChord),
            leave,
        )?;
        if let Some(k) = ctx.plane_key {
            self.aux.insert(datum, k);
        }
        Ok(curve)
    }

    /// The planar-side curve against the partner `wall`, through
    /// [`JoinLane::BoolPlanar`], the wall copy
    /// keyed by `partner_face`; `window` is that face's along a cone's
    /// axis.
    fn bool_planar_curve<T: geom_brep::ScalarLanes>(
        &mut self,
        body: &mut Body<T>,
        plan: &JoinPlan,
        (wall, window): (geom::Surface<T>, Option<geom::cover::Cover<T>>),
        partner_face: FaceKey,
        leave: Leave<T>,
    ) -> Result<SegmentCurve<T>, BooleanError> {
        let datum = AuxDatum::Partner(partner_face);
        let mut partner = self.aux.get(&datum).copied();
        let lane = JoinLane::BoolPlanar {
            wall,
            window,
            partner_key: &mut partner,
        };
        let curve = self.curve(body, plan, lane, leave)?;
        if let Some(k) = partner {
            self.aux.insert(datum, k);
        }
        Ok(curve)
    }

    /// The curve of a segment whose chords are arcs of `component`, a
    /// component of the germ pair's carried section, through
    /// [`JoinLane::Carried`]: the partner face's surface `partner` copied
    /// into this body once per `datum` ([`Self::aux`]).
    fn carried_curve<T: geom_brep::ScalarLanes>(
        &mut self,
        body: &mut Body<T>,
        plan: &JoinPlan,
        (seated, partner): (&SeatedCarried<T>, crate::SurfaceSlot<T>),
        datum: AuxDatum,
        leave: Leave<T>,
    ) -> Result<SegmentCurve<T>, BooleanError> {
        let mut ctx = crate::chord_join::CarriedCtx {
            component: seated.component.clone(),
            partner,
            partner_key: self.aux.get(&datum).copied(),
            lever: seated.lever,
            nodes: seated.nodes.clone(),
            joints: seated.joints,
        };
        let curve = self.curve(body, plan, JoinLane::Carried(&mut ctx), leave)?;
        if let Some(k) = ctx.partner_key {
            self.aux.insert(datum, k);
        }
        Ok(curve)
    }

    /// Mints the matched segment's chords between `roles` on `curve`
    /// ([`ChordJoiner::join`]): `plan`'s chords where the roles are its
    /// order, else the plan of the roles' own order — the ring lane of a
    /// planar face orders the halves by the curve, after it is computed.
    ///
    /// A segment whose locus on this solid is an edge is that edge
    /// (module docs), so a chord minted on it runs along the edge from
    /// end to end: each is logged in [`Self::along`] as `(edge, chord)`,
    /// the substitution row the carriage reads where the op drops the
    /// edge and keeps the chord. The pairing is the locus's key, never
    /// a position.
    ///
    /// **It parts no later segment's halves**: those that shared a face
    /// before it share one after it. A chord that divides their face leaves
    /// both on one side of it, and a ring that goes to the new face goes there
    /// with the half that is on the run ([`Capture::RingHeld`]). A ring that
    /// goes with what it is still to be joined to keeps this by that rule
    /// ([`ChordJoiner::rehome_rings`]). What this catches is one that a point
    /// of its own put on the side away from its partner, a loud desync at the
    /// join that did it.
    #[allow(clippy::too_many_arguments)] // the chord join's own inputs
    fn join<T: Decide + crate::props::AtRestPolicy>(
        &mut self,
        body: &mut Body<T>,
        roles: (HalfEdgeKey, HalfEdgeKey),
        plan: &JoinPlan,
        curve: &SegmentCurve<T>,
        segment: Option<EdgeKey>,
        later: &[StillToJoin<T>],
        tol: Tol,
    ) -> Result<Vec<EdgeKey>, BooleanError> {
        let reordered;
        let plan = if roles == plan.halves() {
            plan
        } else {
            reordered = self.plan(body, roles, segment)?;
            &reordered
        };
        let shared = sharing_a_face(&self.joiner, body, later)?;
        let minted = self
            .joiner
            .join(body, plan, curve, later, tol)
            .map_err(of_join)?;
        keeps_together(&shared, &sharing_a_face(&self.joiner, body, later)?)?;
        if let [first, second] = minted[..] {
            self.twins.insert(first, second);
            self.twins.insert(second, first);
        }
        if let Some(edge) = segment {
            self.along.extend(minted.iter().map(|&chord| (edge, chord)));
        }
        Ok(minted)
    }
}

/// **Each of `segments` as ring re-homing reads it** ([`StillToJoin`]), given
/// by its two halves and whether it is a section of two planes.
fn still_to_join<T: Decide>(
    body: &Body<T>,
    segments: impl Iterator<Item = ([HalfEdgeKey; 2], bool)>,
) -> Result<Vec<StillToJoin<T>>, BooleanError> {
    let at = |he| {
        body.half_edge_start_point(he)
            .ok_or(BooleanError::JoinDesync {
                what: "a half still to be joined has no start",
            })
    };
    segments
        .map(|(halves @ [x, y], straight)| {
            let middle = match straight {
                true => Some(at(x)?.mid(at(y)?)),
                false => None,
            };
            Ok(StillToJoin { halves, middle })
        })
        .collect()
}

/// Whether the two halves of each of `later` lie in one face of `body`, as
/// they may where one stands on a ring that waits to be placed
/// ([`ChordJoiner::is_pending`]).
fn sharing_a_face<T: Decide>(
    joiner: &ChordJoiner,
    body: &Body<T>,
    later: &[StillToJoin<T>],
) -> Result<Vec<bool>, BooleanError> {
    later
        .iter()
        .map(|segment| {
            let [x, y] = segment.halves;
            Ok(he_face(body, x)? == he_face(body, y)?
                || joiner.is_pending(body, x)?
                || joiner.is_pending(body, y)?)
        })
        .collect()
}

/// Refuses where two halves that shared a face `before` a join do not `after`
/// it ([`SolidJoin::join`]).
fn keeps_together(before: &[bool], after: &[bool]) -> Result<(), BooleanError> {
    if before
        .iter()
        .zip(after)
        .any(|(&before, &after)| before && !after)
    {
        return Err(BooleanError::JoinDesync {
            what: "a join leaves a later segment's two halves on two faces",
        });
    }
    Ok(())
}

/// The Boolean's refusal for a chord its join refused: a chord's end
/// whose vertex reads at the zero band's edge of the plane is an edge of
/// the result on its faces, the Boolean's own decision; every other
/// refusal is the join's.
fn of_join(refusal: JoinError) -> BooleanError {
    AskedReading::of_section_end(&refusal).map_or_else(|| refusal.into(), AskedReading::raise)
}

impl SolidJoin {
    fn new<T: crate::props::AtRestPolicy>(
        red: &BooleanReduction<T>,
        operand: Operand,
        band: Band,
    ) -> Self {
        Self {
            joiner: ChordJoiner::new(band),
            sides: Sides::new(red, operand),
            aux: BTreeMap::new(),
            along: Vec::new(),
            twins: Twins::new(),
        }
    }
}

/// One solid's F9 side data: the null edges' end vertices by side.
struct Sides {
    /// IN-side end vertices (below ends), from the attributes.
    in_set: SecondaryMap<VertexKey, ()>,
    /// OUT-side end vertices (above ends).
    out_set: SecondaryMap<VertexKey, ()>,
}

impl Sides {
    fn new<T: crate::props::AtRestPolicy>(red: &BooleanReduction<T>, operand: Operand) -> Self {
        let mut in_set = SecondaryMap::new();
        let mut out_set = SecondaryMap::new();
        for r in red.null_edges_of(operand) {
            in_set.insert(r.attr.below_end, ());
            out_set.insert(r.attr.above_end, ());
        }
        Self { in_set, out_set }
    }

    /// The up/down sense of a null-edge half — `start ∈ in_set` ⇒ up
    /// (the below-copy audit: side is attribute data, either parity of
    /// copy resolves here). A vertex in both sets names no sense.
    fn is_up<T: Decide>(&self, body: &Body<T>, he: HalfEdgeKey) -> Result<bool, BooleanError> {
        let desync = |what| BooleanError::JoinDesync { what };
        let start = body
            .get_half_edge(he)
            .ok_or(desync("half no longer resolves"))?
            .start;
        self.starts_up(start)
    }

    /// Whether a null half starting at `start` is up: `start` is a below
    /// end and no above end.
    fn starts_up(&self, start: VertexKey) -> Result<bool, BooleanError> {
        let desync = |what| BooleanError::JoinDesync { what };
        match (
            self.in_set.contains_key(start),
            self.out_set.contains_key(start),
        ) {
            (true, false) => Ok(true),
            (false, true) => Ok(false),
            (true, true) => Err(desync("null half starts at a vertex of both side sets")),
            (false, false) => Err(desync("null half starts at a vertex of neither side set")),
        }
    }
}

/// A completed 2-loop null-face pair before role resolution.
#[derive(Clone, Copy, Debug)]
struct UnresolvedPair {
    a_face: FaceKey,
    a_outer: LoopKey,
    a_ring: LoopKey,
    b_face: FaceKey,
    b_outer: LoopKey,
    b_ring: LoopKey,
}

/// One registered pair record: each solid's two germ facings with
/// used-in-a-join flags. Slot `i` of `a` and slot `i` of `b` are the
/// SAME spatial germ (minted from one crossing-record pair with shared
/// face-pair/direction meta) — the F9 correspondence the match walks.
#[derive(Clone, Copy, Debug)]
struct OpenRecord<T: geom_core::Real> {
    a_edge: EdgeKey,
    b_edge: EdgeKey,
    a: [(HalfGerm<T>, bool); 2],
    b: [(HalfGerm<T>, bool); 2],
}

impl<T: geom_core::Real> OpenRecord<T> {
    fn fully_used(&self) -> bool {
        self.a.iter().all(|(_, u)| *u) && self.b.iter().all(|(_, u)| *u)
    }
}

/// One section segment as the join's matching decides it: "which
/// segments exist and what each one is". The join's surgery
/// ([`bool_connect`]) reads the matched segments ([`matched_records`])
/// and the one-site segments ([`join_segments`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct SectionSegment<T: geom_core::Real> {
    /// The two ends, `(pair record, germ slot)`, entry end first. The
    /// record indexes `red.null_pairs`; the slot is one spatial germ in
    /// both operands' germ arrays, consumed in both (per-solid slot
    /// freedom was the R2 desync soup).
    pub ends: [Slot; 2],
    /// The A germ at the entry end. Both ends carry its loci on both
    /// operands ([`partners`]), so its loci are the segment's.
    pub germ: HalfGerm<T>,
    /// How the segment is built.
    pub lane: SegmentLane,
}

/// One germ slot of one pair record: `(record, slot)`.
pub(super) type Slot = (usize, usize);

/// How a [`SectionSegment`] is built in each solid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SegmentLane {
    /// An edge of both solids: each solid's chord copies its own edge
    /// and no section is read (the germ's two faces may share one
    /// carrier).
    AlongEdge,
    /// A section of the germ's face pair, inside a face of at least one
    /// solid.
    Section,
}

impl SegmentLane {
    /// The lane of a segment whose germ runs along an edge of both
    /// solids, or not.
    fn of<T: geom_core::Real>(germ: &HalfGerm<T>) -> Self {
        match (germ.a_locus, germ.b_locus) {
            (super::Locus::OnEdge(_), super::Locus::OnEdge(_)) => Self::AlongEdge,
            _ => Self::Section,
        }
    }
}

/// Every pair record with its germs, none consumed, in `red.null_pairs`
/// order.
fn open_records<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
) -> Result<Vec<OpenRecord<T>>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    // Per-operand germ maps (edge keys are body-lineage-scoped — one
    // map across both bodies would collide).
    let mut a_by_edge: SecondaryMap<EdgeKey, [HalfGerm<T>; 2]> = SecondaryMap::new();
    let mut b_by_edge: SecondaryMap<EdgeKey, [HalfGerm<T>; 2]> = SecondaryMap::new();
    for r in &red.null_edges {
        match r.operand {
            Operand::A => a_by_edge.insert(r.edge, r.germs),
            Operand::B => b_by_edge.insert(r.edge, r.germs),
        };
    }
    red.null_pairs
        .iter()
        .map(|p| {
            let a = *a_by_edge
                .get(p.a_edge)
                .ok_or(desync("pair A edge without a germ record"))?;
            let b = *b_by_edge
                .get(p.b_edge)
                .ok_or(desync("pair B edge without a germ record"))?;
            Ok(OpenRecord {
                a_edge: p.a_edge,
                b_edge: p.b_edge,
                a: [(a[0], false), (a[1], false)],
                b: [(b[0], false), (b[1], false)],
            })
        })
        .collect()
}

/// **Every segment the join builds**: the matched ones
/// ([`matched_records`]), then each one-site loop
/// ([`one_site_segments`]).
pub(super) fn join_segments<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    band: Band,
) -> Result<Vec<SectionSegment<T>>, BooleanError> {
    let (mut segments, open) = matched_records(red, band)?;
    segments.extend(one_site_segments(red, &open, band)?);
    Ok(segments)
}

/// **The section segments** (module docs): [`find_match`] to
/// quiescence over the pair records, each match consuming its two germ
/// slots in both solids, with the records as the matching left them.
/// Germ slots no match consumed are the join's loose ends, so every
/// germ is consumed exactly when there are as many segments as records.
/// Reads the records and the annotated clones' site points; the surgery
/// changes neither.
#[allow(clippy::type_complexity)] // (segments, records)
fn matched_records<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    band: Band,
) -> Result<(Vec<SectionSegment<T>>, Vec<OpenRecord<T>>), BooleanError> {
    let (sa, sb) = (Sides::new(red, Operand::A), Sides::new(red, Operand::B));
    let mut open = open_records(red)?;
    let mut segments = Vec::new();
    while let Some((entry, cand)) = find_match(&open, red, &sa, &sb, band)? {
        let germ = open[entry.0].a[entry.1].0;
        for (r, slot) in [entry, cand] {
            open[r].a[slot].1 = true;
            open[r].b[slot].1 = true;
        }
        segments.push(SectionSegment {
            ends: [entry, cand],
            germ,
            lane: SegmentLane::of(&germ),
        });
    }
    Ok((segments, open))
}

/// The edges `red`'s germs run along on both solids, A's then B's, each
/// once ([`SegmentLane::AlongEdge`]).
#[cfg(any(test, feature = "test-support"))]
pub(super) fn edges_of_both(
    red: &BooleanReduction<f64>,
) -> Result<[Vec<EdgeKey>; 2], BooleanError> {
    let mut out = [
        std::collections::BTreeSet::new(),
        std::collections::BTreeSet::new(),
    ];
    for (germ, _) in open_records(red)?.iter().flat_map(|rec| rec.a) {
        if let (super::Locus::OnEdge(a), super::Locus::OnEdge(b)) = (germ.a_locus, germ.b_locus) {
            out[0].insert(a);
            out[1].insert(b);
        }
    }
    Ok(out.map(|edges| edges.into_iter().collect()))
}

/// **Whether `rec` is a one-site record**: neither of its germs is
/// used, both name one locus on both operands, and that locus is
/// curved, so the record's germs, at one site of one loop of it, can
/// only match each other. Its A germ and, for germs along a conic edge,
/// the edge's closed conic ([`EdgeLoop`]); `None` for a pair the join
/// reads by its carried components ([`rides_carried`]) and for an edge
/// on any other carrier, which the record closes.
#[allow(clippy::type_complexity)] // (germ, its edge's loop)
fn one_site<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    rec: &OpenRecord<T>,
    band: Band,
) -> Result<Option<(HalfGerm<T>, Option<EdgeLoop<T>>)>, BooleanError> {
    let [(g0, used0), (g1, used1)] = rec.a;
    if used0 || used1 || g0.a_locus != g1.a_locus || g0.b_locus != g1.b_locus {
        return Ok(None);
    }
    if germ_rides_carried(&red.sections, (&red.a, g0.a_face), (&red.b, g0.b_face), &g0)? {
        return Ok(Some((g0, None)));
    }
    Ok(
        match germ_locus(&red.sections, (&red.a, &red.b), &g0, band)? {
            GermLocus::Straight => None,
            // Both germs run along the one edge from the one site, so the
            // edge is closed there ([`site_cell`]).
            GermLocus::Edge(conic) => Some((g0, conic.map(|conic| *conic))),
        },
    )
}

/// The site of an A germ.
fn germ_site<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    germ: &HalfGerm<T>,
) -> Result<Point3<T>, BooleanError> {
    red.a
        .half_edge_start_point(germ.he)
        .ok_or(BooleanError::JoinDesync {
            what: "germ site has no point",
        })
}

/// **The section loops with one site**: a closed section loop whose
/// one site holds both of its germs, one each way round it, on one pair
/// record. The loop is one segment, from that site round the whole loop
/// back to it ([`crate::chord_join`]'s self-loop chord): its two ends are
/// the record's two slots. Which records close at one site, and which
/// are left for the [`JoinError::SingleSiteSectionLoop`] refusal, is
/// [`closes_at_its_site`]'s table, stated there alone; this reads the
/// records [`matched_records`]' quiescence left.
///
/// A record is read on the closed conic of the edge its germs run along
/// ([`EdgeLoop`], [`edge_foot`]), and otherwise on the component of its
/// carried section both germs stand on ([`carried_foot`]), read only
/// once [`closes_at_its_site`] admits it.
///
/// A pierced face holds the loop as a disc of its own: a loop that winds
/// round the face's surface (round its axis, or a torus's meridian round
/// the tube) meets the face's seam, since an at-rest face is one disc of
/// its chart, and reaches no pierce cell. That premise is tier 3's, and a
/// seamless band would break it
/// (`work/pcert/a-seamless-band-mints-and-passes-tier-3-though-loopwraps-says-no-constructor-makes-one.md`).
/// An edge's loop is a closed conic, which winds round every cylinder,
/// cone and torus, so an edge record piercing one is a kernel fault; a
/// carried record's component, or the node-joined set holding it, says
/// whether it winds ([`component_winds`]).
///
/// Where a record is taken, these are kernel bugs, refused as
/// [`BooleanError::JoinDesync`]: another record naming its locus pair
/// on the same loop of its section (each loop is one closed curve, which
/// the record's two germs then cover alone); B germs whose loci are not
/// the A germs'; and two germs that agree in sense or turn one way round
/// the loop, read along the edge's conic or the carried component
/// (insertion mints a null edge's two germs facing apart), or stand on
/// two components; and a loop piercing a face whose surface it winds
/// round.
fn one_site_segments<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    open: &[OpenRecord<T>],
    band: Band,
) -> Result<Vec<SectionSegment<T>>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let (sa, sb) = (Sides::new(red, Operand::A), Sides::new(red, Operand::B));
    let mut out = Vec::new();
    for (r, rec) in open.iter().enumerate() {
        let Some((g0, edge_loop)) = one_site(red, rec, band)? else {
            continue;
        };
        if !closes_at_its_site(red, &g0, rec.b[0].0.he)? {
            continue;
        }
        let g1 = rec.a[1].0;
        let pierced = pierced_face(red, &g0, rec.b[0].0.he)?;
        let winds_round = || BooleanError::JoinDesync {
            what: "a one-site loop pierces a face whose surface it winds round: an at-rest face \
                   is one disc of its chart, so a winding loop meets the face's seam",
        };
        match &edge_loop {
            // An edge's loop is a closed conic, and every closed conic on
            // a cylinder, a cone or a torus winds round it.
            Some(_) => {
                if let Some((x, f)) = pierced {
                    let body = if x == Operand::A { &red.a } else { &red.b };
                    if matches!(
                        keyed_surface(body, f).1.kind(),
                        geom::SurfaceKind::Cylinder
                            | geom::SurfaceKind::EllipticCylinder
                            | geom::SurfaceKind::Cone
                            | geom::SurfaceKind::Torus
                    ) {
                        return Err(winds_round());
                    }
                }
            }
            // A record on a carried section is read on its component:
            // both germs stand on the one component and leave it opposite
            // ways, and the component, or the node-joined set holding it,
            // says whether it winds round each surface.
            None => {
                let section = germ_section(red, &g0)?.ok_or_else(unheld_section)?;
                let p = germ_site(red, &g0)?;
                let foot = |g: &HalfGerm<T>| {
                    carried_foot((&red.sections, &red.a, &red.b), section, (g, p), band)
                };
                let ((f0, up0), (f1, up1)) = (foot(&g0)?, foot(&g1)?);
                if f0.component != f1.component {
                    return Err(desync(
                        "a one-site record's two germs stand on two components of its section",
                    ));
                }
                if up0 == up1 {
                    return Err(desync(
                        "a one-site record's two germs turn one way round its loop",
                    ));
                }
                if let Some((x, _)) = pierced
                    && component_winds(red, &g0, section, f0.component)?[x.index()]
                {
                    return Err(winds_round());
                }
            }
        }
        for (_, other) in open.iter().enumerate().filter(|&(o, _)| o != r) {
            for (g, _) in &other.a {
                if g.a_locus == g0.a_locus && g.b_locus == g0.b_locus && g.branch == g0.branch {
                    return Err(desync(
                        "a one-site record shares its loop with another record",
                    ));
                }
            }
        }
        if rec
            .b
            .iter()
            .any(|(g, _)| g.a_locus != g0.a_locus || g.b_locus != g0.b_locus)
        {
            return Err(desync("B germ loci differ at a one-site record"));
        }
        if sa.is_up(&red.a, g0.he)? == sa.is_up(&red.a, g1.he)?
            || sb.is_up(&red.b, rec.b[0].0.he)? == sb.is_up(&red.b, rec.b[1].0.he)?
        {
            return Err(desync("a one-site record's two germs agree in sense"));
        }
        if let Some(edge) = &edge_loop {
            let p = germ_site(red, &g0)?;
            let reading = (&red.sections, &red.a, &red.b);
            let ((_, up0), (_, up1)) = (
                edge_foot(reading, edge, (&g0, p), band)?,
                edge_foot(reading, edge, (&g1, p), band)?,
            );
            if up0 == up1 {
                return Err(desync(
                    "a one-site record's two germs turn one way round its loop",
                ));
            }
        }
        out.push(SectionSegment {
            ends: [(r, 0), (r, 1)],
            germ: g0,
            lane: SegmentLane::of(&g0),
        });
    }
    Ok(out)
}

/// **Whether a one-site record's loop closes at its site**
/// ([`one_site_segments`]): the one statement of which one-site loops
/// the join builds. Read from what the site is in the germ's cell on
/// each operand ([`site_cell`]); [`SiteCell::Wrap`] is a site every real
/// edge at which has both its halves on the cell's face, a wrap edge (or
/// its tip). The loop closes as one self-loop chord per operand
/// (`crate::chord_join`):
///
/// - **a wrap edge against a pierce** of a face the chord joiner sides a
///   closed loop in ([`crate::chord_join::reads_loop_side`]), or against
///   a vertex of such a face's boundary: a transverse section of a
///   one-face closed wall crossing its wrap edge once, the wall's side
///   running from the site round the wall back to it; the pierce is
///   joined as a ring of its face ([`crate::chord_join::ChordJoiner`]'s
///   lone ring, sided by [`crate::chord_join::loop_holds_outer`]), and at
///   a boundary vertex, where the germ's cell is the face, as one chord
///   from the vertex round to itself dividing the face (its null strut);
/// - **a wrap edge against a wrap edge**: each operand's side runs from
///   the site round its own wall, as above (two coaxial revolved walls
///   carry their wrap edges in one half-plane, so their section circle
///   meets both at one site);
/// - **a closed circle or ellipse** (a one-segment edge, both of whose
///   ends are the site) that the joiner copies whole
///   (`crate::chord_join::copies_closed_edge`), the loop being that
///   edge: against a pierce of a face the joiner sides a loop in; against
///   a vertex on the boundary of a planar face it lies in; against a wrap
///   edge, whose wall's side
///   runs round as above; or against another such closed edge.
///
/// Every other pair is left for the refusal: a pierce or a boundary
/// vertex of a face the joiner sides no loop in, a pierce meeting an
/// edge of another face, a closed edge meeting one in a curved face, and
/// a closed edge on a carrier the joiner does not copy.
///
/// A wall's side running round from its wrap edge rests on the loop
/// winding round the wall, crossing the wrap edge at the site, whatever
/// the wall's kind. A loop that only touches the wrap edge there,
/// winding round nothing, never reaches this table: the crossing layer
/// escalates the tangent touch first.
fn closes_at_its_site<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    g0: &HalfGerm<T>,
    b_he: HalfEdgeKey,
) -> Result<bool, BooleanError> {
    let reads =
        |body: &Body<T>, f: FaceKey| crate::chord_join::reads_loop_side(keyed_surface(body, f).1);
    let planar = |body: &Body<T>, f: FaceKey| {
        matches!(keyed_surface(body, f).1, geom::Surface::Plane { .. })
    };
    let cells = (
        site_cell(&red.a, g0.a_locus, g0.he)?,
        site_cell(&red.b, g0.b_locus, b_he)?,
    );
    Ok(match cells {
        (SiteCell::Wrap | SiteCell::Closed(Some(_)), SiteCell::Pierce(f)) => reads(&red.b, f),
        (SiteCell::Wrap, SiteCell::Other(f)) => reads(&red.b, f),
        (SiteCell::Pierce(f), SiteCell::Wrap | SiteCell::Closed(Some(_))) => reads(&red.a, f),
        (SiteCell::Other(f), SiteCell::Wrap) => reads(&red.a, f),
        (
            SiteCell::Wrap | SiteCell::Closed(Some(_)),
            SiteCell::Wrap | SiteCell::Closed(Some(_)),
        ) => true,
        (SiteCell::Closed(Some(_)), SiteCell::Other(f)) => planar(&red.b, f),
        (SiteCell::Other(f), SiteCell::Closed(Some(_))) => planar(&red.a, f),
        _ => false,
    })
}

/// **The face a one-site record's site pierces**, and its operand:
/// `None` where neither germ's cell is a pierce ([`site_cell`]).
fn pierced_face<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    g0: &HalfGerm<T>,
    b_he: HalfEdgeKey,
) -> Result<Option<(Operand, FaceKey)>, BooleanError> {
    Ok(
        match (
            site_cell(&red.a, g0.a_locus, g0.he)?,
            site_cell(&red.b, g0.b_locus, b_he)?,
        ) {
            (_, SiteCell::Pierce(f)) => Some((Operand::B, f)),
            (SiteCell::Pierce(f), _) => Some((Operand::A, f)),
            _ => None,
        },
    )
}

/// **Whether carried component `k` of `g0`'s section winds round each
/// surface** (A's, then B's): its node-joined set's claim where it is an
/// arc of one ([`geom_brep::PairSection::node_sets`]), its own otherwise
/// ([`geom_brep::CarriedComponent::winds`]).
fn component_winds<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    g0: &HalfGerm<T>,
    section: &geom_brep::CarriedSection<T>,
    k: usize,
) -> Result<[bool; 2], BooleanError> {
    let own = section
        .components()
        .get(k)
        .ok_or(BooleanError::JoinDesync {
            what: "a one-site record's foot names no component of its carried section",
        })?
        .winds;
    let listed = red
        .sections
        .listed((&red.a, g0.a_face), (&red.b, g0.b_face));
    Ok(match listed {
        Some(Ok(listed)) => listed
            .node_sets()
            .iter()
            .find(|set| set.arcs.contains(&k))
            .map_or(own, |set| set.winds),
        _ => own,
    })
}

/// What a null half's site is in its germ's cell on one operand
/// ([`site_cell`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SiteCell {
    /// Inside a face, every real edge there a piece of the face's wrap
    /// edge.
    Wrap,
    /// Inside this face, no real edge reaching it: a pierce of the face's
    /// interior.
    Pierce(FaceKey),
    /// Along an edge: a closed one, both of whose ends are the site
    /// ([`site_cell`]): the edge where the joiner copies its carrier
    /// whole (`crate::chord_join::copies_closed_edge`), `None` for any
    /// other.
    Closed(Option<EdgeKey>),
    /// Inside this face, a real edge there bounding another face: the
    /// site is a vertex of the face's boundary.
    Other(FaceKey),
}

/// [`SiteCell`] of the site of null half `he`, its germ's cell `locus`.
/// A one-site record's two germs both run along an `OnEdge` locus from
/// the one site, one each way, and an edge leaves each of its ends one
/// way only, so that edge's two ends are both the site: it is closed
/// there.
fn site_cell<T: Decide>(
    body: &Body<T>,
    locus: super::Locus,
    he: HalfEdgeKey,
) -> Result<SiteCell, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let face = match locus {
        super::Locus::InFace(face) => face,
        super::Locus::OnEdge(e) => {
            let edge = body
                .edge(e)
                .ok_or(desync("a germ's closed edge no longer resolves"))?;
            let copied = edge
                .certified()
                .is_some_and(|c| crate::chord_join::copies_closed_edge(c.carrier()));
            return Ok(SiteCell::Closed(copied.then_some(e)));
        }
    };
    let start = body
        .get_half_edge(he)
        .ok_or(desync("germ half no longer resolves"))?
        .start;
    let end = body
        .half_edge_end(he)
        .ok_or(desync("germ half no longer resolves"))?;
    let site =
        crate::chord_join::null_site(body, &[start, end]).map_err(super::sectors::stale_site)?;
    let mut cell = SiteCell::Pierce(face);
    for v in site {
        for k in body.edges_of_vertex_linked(v) {
            let e = body
                .edge(k)
                .ok_or(desync("a site edge no longer resolves"))?;
            if e.curve().has_no_carrier() {
                continue;
            }
            for h in [e.record().he_plus, e.record().he_minus] {
                if body.face_of_half_edge(h) != Some(face) {
                    return Ok(SiteCell::Other(face));
                }
            }
            cell = SiteCell::Wrap;
        }
    }
    Ok(cell)
}

/// [`join_segments`] read as sites: the pair-record count and each
/// segment's two germ sites on the A clone (one point twice for a
/// one-site loop).
#[cfg(any(test, feature = "test-support"))]
pub(super) fn segment_sites(
    red: &BooleanReduction<f64>,
    band: Band,
) -> Result<super::SegmentSites, BooleanError> {
    let open = open_records(red)?;
    let site = |(r, slot): Slot| {
        red.a
            .half_edge_start_point(open[r].a[slot].0.he)
            .ok_or(BooleanError::JoinDesync {
                what: "germ site has no point",
            })
    };
    let segments = join_segments(red, band)?
        .iter()
        .map(|s| Ok([site(s.ends[0])?, site(s.ends[1])?]))
        .collect::<Result<_, BooleanError>>()?;
    Ok((open.len(), segments))
}

/// `bool_connect`'s product: the completed pairs plus the per-operand
/// chord-mef fragment logs (naming emission — `(new face,
/// divided-from face)` at call-time CLONE keys, A rows in the A-clone
/// arena, B rows in the B-clone arena pre-graft).
pub(super) struct Connected {
    pub completed: Vec<CompletedPolygonPair>,
    pub a_fragments: crate::lineage::FaceDivisions,
    pub b_fragments: crate::lineage::FaceDivisions,
    /// Each operand's faces the join killed, `(killed face, face holding
    /// its region)` in that operand's clone keys, A's then B's
    /// (`ChordJoiner::take_absorbed`).
    pub absorbed: [crate::lineage::Substitutions<FaceKey>; 2],
    /// Each operand's chords along its own edges, `(edge, chord)` in
    /// that operand's clone keys, A's then B's: every chord a segment
    /// whose locus on that operand is an edge minted runs along that
    /// edge between its two ends, so it holds the edge's interior
    /// where the op drops the edge ([`SolidJoin::join`]).
    pub along: [Vec<(EdgeKey, EdgeKey)>; 2],
    /// The cuts dividing each dropped coincident face where its fate
    /// changes, made after the join ([`super::fate::cut`]).
    pub fates: super::fate::FateCuts,
    /// Whether a section loop may cross either operand uncut: what the
    /// finish's reading of a shell may rest on.
    pub uncut: UncutLoops,
}

#[cfg(feature = "sweep-testing")]
std::thread_local! {
    /// The order the next joins take their segments in
    /// ([`join_segments_in_order`]).
    static SEGMENT_ORDER: core::cell::RefCell<Option<Vec<usize>>> =
        const { core::cell::RefCell::new(None) };
}

/// Makes every boolean on this thread whose join holds `order.len()`
/// segments join them in `order`, indices into its own list
/// ([`join_segments`]), until called with `None`. The list says what is
/// joined, and no reading may rest on its order: a row that arms this asks
/// that. `sweep-testing` only.
#[cfg(feature = "sweep-testing")]
pub fn join_segments_in_order(order: Option<Vec<usize>>) {
    SEGMENT_ORDER.with(|o| *o.borrow_mut() = order);
}

/// `segments` in the order this thread is armed with
/// ([`join_segments_in_order`]).
#[cfg(feature = "sweep-testing")]
fn in_armed_order<S: Copy>(segments: Vec<S>) -> Vec<S> {
    SEGMENT_ORDER.with(|order| match order.borrow().as_ref() {
        Some(order) if order.len() == segments.len() => {
            order.iter().map(|&i| segments[i]).collect()
        }
        _ => segments,
    })
}

/// Whether a section loop inside a face of each operand may be there, which
/// the join leaves uncut: what the interior-loop guard said, before the join
/// (`ops::Joined::Connected`'s `interior_loops`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum UncutLoops {
    /// The guard read every pair but the glued ones, and none holds one.
    Excluded,
    /// The guard refused: it found one, or could not exclude it.
    Possible,
}

/// The lockstep joining sweep (module docs). Mutates both annotated
/// clones in `red` in place; returns the completed polygon pairs in
/// completion order, with [`NullFacePair::Boolean`] records set. `uncut`
/// is what the role reading may rest on ([`resolve_roles_geometric`]).
pub(super) fn bool_connect<T: Decide + crate::props::AtRestPolicy>(
    red: &mut BooleanReduction<T>,
    a_pristine: &Indexed<'_, T>,
    b_pristine: &Indexed<'_, T>,
    uncut: UncutLoops,
    band: Band,
    tol: Tol,
) -> Result<Connected, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let segments = join_segments(red, band)?;
    #[cfg(feature = "sweep-testing")]
    let segments = in_armed_order(segments);
    let pairs = segments
        .iter()
        .map(|seg| SegmentPair::read(red, seg, band))
        .collect::<Result<Vec<_>, BooleanError>>()?;
    let seats = carried_seats(red, &open_records(red)?, &segments, &pairs, band)?;
    // Whether each segment runs straight, a section of two planes.
    let straight: Vec<bool> = pairs
        .iter()
        .map(|pair| matches!(pair.arm, Some(KindArm::Planar)))
        .collect();
    let mut sa = SolidJoin::new(red, Operand::A, band);
    let mut sb = SolidJoin::new(red, Operand::B, band);
    let mut completed: Vec<UnresolvedPair> = Vec::new();
    let mut open = open_records(red)?;
    // A one-site record no segment takes is a closed section loop the
    // join does not build. Its section is read here, in the state the
    // segments were matched in, and refused once the segments are
    // joined, before the loose ends are counted.
    let taken: std::collections::BTreeSet<usize> = segments
        .iter()
        .flat_map(|s| s.ends.map(|(r, _)| r))
        .collect();
    let mut single_site = 0;
    for (r, rec) in open.iter().enumerate() {
        if !taken.contains(&r) && one_site(red, rec, band)?.is_some() {
            single_site += 1;
        }
    }

    for (at, (seg, pair)) in segments.iter().zip(pairs).enumerate() {
        let [(entry, entry_slot), (cand, cand_slot)] = seg.ends;
        let (ea, ra) = (open[entry].a[entry_slot].0.he, open[cand].a[cand_slot].0.he);
        let (eb, rb) = (open[entry].b[entry_slot].0.he, open[cand].b[cand_slot].0.he);
        // Still-loose halves (choose_roles' separation constraint —
        // a role order must not wall a pending half off from its match
        // partner). The chosen halves themselves are being consumed.
        // question-mark: not-a-search — bool_connect's partners, every segment's.
        let (mut a_loose, mut b_loose) =
            loose_partners(&open, &segments, red, &sa.sides, &sb.sides, band)?;
        a_loose.remove(ea);
        a_loose.remove(ra);
        b_loose.remove(eb);
        b_loose.remove(rb);
        // Curved germ pairs: a pair whose section the operation's
        // section table carries cuts both sides' chords from one carried
        // component, whatever the kinds. Every other pair's chord lane
        // comes from the germ FACE PAIR — plane×plane takes the
        // straight-chord lane with the partner's plane as its section; a
        // plane and a wall the table does not carry (a torus, a cone, or
        // a germ along a conic edge of one solid) mint the C5 section
        // conic on both sides (the wall side with the germ plane as
        // context, the planar side against the partner wall), each taking
        // the arc the matched germs' directions name, so both solids take
        // the SAME geometric arc. Any other pair
        // takes the edge-plane lane where its germ runs along a conic
        // edge of one solid in a curved face of the other, and the rest
        // refuse typed citing their C5 routing (per-arm, C12.1).
        let germ = seg.germ;
        let SegmentPair {
            a: (ka, ga),
            b: (kb, gb),
            arm,
            carried,
            site_loop,
        } = pair;
        // The germ faces' SURFACES, deliberately unoriented (S10): what
        // the curved lanes below take from a plane germ is a point and
        // a chart normal — a section datum, an operation input whose
        // normal names a chart, not a material side. The plane as a
        // point set (and hence the section conic and the auxiliary
        // surface minted for it) is identical under
        // a sense flip, so folding the sense in here would rewrite an
        // input that never meant "outward"; the created faces' own
        // orientation comes from the joiner's stored winding.
        // The lanes read the germ normal's components as direction
        // cosines, so its length is decided here, at the read: a plane
        // carrier's normal is unit only by the surfaces' at-rest
        // convention, which no tier certifies. A normal with no decided
        // length is an operand whose plane breaks that convention. The
        // length is a pure number, levered by a LOWER bound on the reach
        // it is consumed over: the ball through the two germ sites this
        // join connects, read from the plane's origin. The lanes consume
        // the normal along the section between those sites, which can
        // reach past the ball, and a shorter arm never decides a length
        // positive that the full reach would not. Read only by the arms
        // that mint a germ normal, before they mutate the body.
        // A one-site loop's two sites are one, and its chord runs round
        // the whole loop: the ball holds, in the other's place, the
        // conic's point half a period on from the site's foot, its
        // antipode through the conic's centre (a circle's or an ellipse's
        // parameter is an angle, and half a turn of it is that point).
        let antipode = if let Some(edge) = &site_loop {
            let p = germ_site(red, &germ)?;
            let reading = (&red.sections, &red.a, &red.b);
            // question-mark: not-a-search — the segment's own germ's foot, read once per operation.
            let (t, _) = edge_foot(reading, edge, (&germ, p), band)?;
            Some(geom_brep::ExtentBall::point(edge.antipode(t)))
        } else {
            None
        };
        let germ_reach = |body: &Body<T>| -> Result<geom_brep::ExtentBall<T>, BooleanError> {
            let site = |he| {
                body.half_edge_start_point(he)
                    .map(geom_brep::ExtentBall::point)
                    .ok_or(desync("germ site has no point"))
            };
            let other = match antipode {
                Some(ball) => ball,
                None => site(ra)?,
            };
            geom_brep::ExtentBall::enclosing(&[site(ea)?, other])
                .ok_or(desync("a join has no germ sites"))
        };
        let germ_normal = |reach: geom_brep::ExtentBall<T>, origin: Point3<T>, n: Vec3<T>| {
            UnitVec3::levered(
                n,
                GermJoinUnraisedRead::PlaneNormal,
                band,
                reach.lever_from(origin),
            )
            .map_err(|_| {
                desync("a germ plane's normal has no decided length (a broken plane carrier)")
            })
        };
        // Each solid's adjacency skip asks whether the edge between its
        // two halves is the one the segment's locus on that solid names.
        let (seg_a, seg_b) = (germ.a_locus.edge(), germ.b_locus.edge());
        use geom::Surface as Sf;
        // No wired join arm for this germ pair (a coaxial cylinder pair,
        // which the section door owns): typed, citing
        // the face that holds the segment's entry half now (an earlier
        // segment's `mef` may have divided the germ's recorded face) and
        // that face's kind.
        let no_arm = || {
            let (operand, body, he) = if matches!(ga, Sf::Plane { .. }) {
                (Operand::B, &red.b, eb)
            } else {
                (Operand::A, &red.a, ea)
            };
            let face = match he_face(body, he) {
                Ok(face) => face,
                Err(e) => return BooleanError::from(e),
            };
            BooleanError::CurvedBooleanUnsupported {
                operand,
                face,
                kind: keyed_surface(body, face).1.kind(),
            }
        };
        // A segment along a conic edge of one solid, inside the other's
        // curved face, has a section whatever the pair's kinds: the
        // edge's plane. It is the lane of a pair no other arm takes. A
        // planar face holding the edge lies in that plane, which cuts
        // it in no curve.
        // A one-sided germ only: a germ along an edge of both solids
        // takes no kind lane (`SegmentLane::AlongEdge`, below). A pair
        // with a kind arm keeps it ([`kind_arm`]).
        let edge_lane = |arm: KindArm| -> Result<GermLane<T>, BooleanError> {
            if arm != KindArm::None {
                return Err(desync(
                    "the edge-plane lane asked of a pair with a kind arm",
                ));
            }
            let Some(along) = along_edge_conic((&red.a, &red.b), &germ)? else {
                return Err(no_arm());
            };
            let holder = match along.on {
                Operand::A => &gb,
                Operand::B => &ga,
            };
            let Some(conic) = along.carrier.conic() else {
                return Err(no_arm());
            };
            if matches!(holder, Sf::Plane { .. }) {
                return Err(no_arm());
            }
            // The edge's plane at the point its conic stores, which lies
            // in it exactly.
            let (origin, normal) = crate::ring_path::conic_plane(conic);
            Ok(GermLane::EdgePlane {
                on: along.on,
                root: along.root,
                plane: (origin, germ_normal(germ_reach(&red.a)?, origin, normal)?),
            })
        };
        let lane = if let Some(k) = carried {
            Some(GermLane::Carried(k))
        } else if let Some(arm) = arm {
            let plane_of = |s: &geom::Surface<T>| match *s {
                Sf::Plane { frame, .. } => {
                    let (origin, normal) = (frame.origin(), frame.axis());
                    Ok((origin, germ_normal(germ_reach(&red.a)?, origin, normal)?))
                }
                _ => Err(desync("a planar kind arm's face is not a plane")),
            };
            Some(match arm {
                KindArm::Planar => GermLane::Planar,
                KindArm::PlaneWall => GermLane::PlaneWall(plane_of(&ga)?),
                KindArm::WallPlane => GermLane::WallPlane(plane_of(&gb)?),
                KindArm::Apex => GermLane::Rulings(cone_apex_plane(
                    (germ.a_face, &ga),
                    (germ.b_face, &gb),
                    germ.dir,
                    germ_reach(&red.a)?,
                    band,
                )?),
                arm @ KindArm::None => edge_lane(arm)?,
            })
        } else {
            None
        };
        // Role order per solid, derived independently (module docs,
        // the seam-orientation discipline): cross-solid seam orientation is
        // carried by the sense attributes alone; role order only
        // decides the face partition of a same-loop split, which each
        // solid resolves against its OWN geometry. A cylinder face's
        // ring lane winds its island on the face's chart, closed along
        // this solid's section plane, before the curve; a planar, sphere
        // or cone face's ring lane waits on the segment's curve, below;
        // an along-edge segment reads no section.
        let (a_closure, b_closure) = lane.map_or(
            (
                RingClosure::AlongEdge(Operand::A),
                RingClosure::AlongEdge(Operand::B),
            ),
            GermLane::ring_closures,
        );
        sa.joiner.place_pending(&mut red.a, (ea, ra), tol)?;
        sb.joiner.place_pending(&mut red.b, (eb, rb), tol)?;
        let a_lane = choose_roles(
            (red, Operand::A),
            ((ea, ra), &sa.twins),
            Loose::of(&a_loose, &sa.joiner),
            seg_a,
            a_closure,
            band,
        )?;
        let b_lane = choose_roles(
            (red, Operand::B),
            ((eb, rb), &sb.twins),
            Loose::of(&b_loose, &sb.joiner),
            seg_b,
            b_closure,
            band,
        )?;
        let (a_halves, b_halves) = (a_lane.curve_order((ea, ra)), b_lane.curve_order((eb, rb)));
        // The section's direction at each site, toward the other: the
        // germ the matched half faces, per operand.
        let germ_at = |on_a: bool| {
            let at = |(r, slot): (usize, usize)| {
                let g = if on_a {
                    open[r].a[slot].0
                } else {
                    open[r].b[slot].0
                };
                (g.he, g.dir)
            };
            Leave {
                at: [at(seg.ends[0]), at(seg.ends[1])],
                datum: Datum::Germ,
            }
        };
        let (leave_a, leave_b) = (germ_at(true), germ_at(false));
        // A chord's datum is looked up by the half it starts at
        // (`Leave::from`), so the two halves each curve is minted
        // between must be the matched germs' own: `choose_roles` orders
        // them and picks no other.
        for (halves, leave) in [(a_halves, &leave_a), (b_halves, &leave_b)] {
            let named = leave.at.map(|(h, _)| h);
            if !(named.contains(&halves.0) && named.contains(&halves.1)) {
                return Err(BooleanError::JoinDesync {
                    what: "a segment's curve halves are not its matched germs' own",
                });
            }
        }
        let (plan_a, plan_b) = (
            sa.plan(&red.a, a_halves, seg_a)?,
            sb.plan(&red.b, b_halves, seg_b)?,
        );
        let line_on = along_edge_conic((&red.a, &red.b), &germ)?
            .and_then(|along| (!along.carrier.is_curved()).then_some(along.on));
        let along_line = |on: Operand| line_on == Some(on);
        let (curve_a, curve_b) = match lane {
            None => (
                sa.curve(&mut red.a, &plan_a, JoinLane::AlongEdge, leave_a)?,
                sb.curve(&mut red.b, &plan_b, JoinLane::AlongEdge, leave_b)?,
            ),
            // The chord runs along the two planes' common line: straight
            // on both sides.
            Some(GermLane::Planar) => (
                sa.curve(&mut red.a, &plan_a, JoinLane::Planar, leave_a)?,
                sb.curve(&mut red.b, &plan_b, JoinLane::Planar, leave_b)?,
            ),
            // Both sides' chords are arcs of one carried component, seated
            // at its seat site ([`carried_seats`]).
            Some(GermLane::Carried(k)) => {
                let at = seats
                    .get(&(ka, kb, k))
                    .copied()
                    .ok_or(desync("a carried segment's component has no seat"))?;
                let seated = carried_component(red, &germ, (k, at))?;
                let component = &seated;
                let slot = |body: &Body<T>, key| {
                    body.surface_slot(key)
                        .cloned()
                        .ok_or(desync("a germ face's surface does not resolve"))
                };
                let (slot_a, slot_b) = (slot(&red.a, ka)?, slot(&red.b, kb)?);
                (
                    sa.carried_curve(
                        &mut red.a,
                        &plan_a,
                        (component, slot_b),
                        AuxDatum::Partner(germ.b_face),
                        leave_a,
                    )?,
                    sb.carried_curve(
                        &mut red.b,
                        &plan_b,
                        (component, slot_a),
                        AuxDatum::Partner(germ.a_face),
                        leave_b,
                    )?,
                )
            }
            // A germ along a line edge of the wall's solid lies on that
            // line, a ruling the plane holds, so the plane's chord is
            // straight: where the plane is tangent to the wall along the
            // ruling, no section of the pair names it.
            Some(GermLane::PlaneWall(plane)) => (
                if along_line(Operand::B) {
                    sa.curve(&mut red.a, &plan_a, JoinLane::Planar, leave_a)?
                } else {
                    sa.bool_planar_curve(
                        &mut red.a,
                        &plan_a,
                        (gb.clone(), cone_window(&red.b, germ.b_face, &gb, band)),
                        germ.b_face,
                        leave_a,
                    )?
                },
                sb.split_curve(
                    &mut red.b,
                    &plan_b,
                    plane,
                    AuxDatum::Partner(germ.a_face),
                    leave_b,
                )?,
            ),
            Some(GermLane::WallPlane(plane)) => {
                let curve_a = sa.split_curve(
                    &mut red.a,
                    &plan_a,
                    plane,
                    AuxDatum::Partner(germ.b_face),
                    leave_a,
                )?;
                let curve_b = if along_line(Operand::A) {
                    sb.curve(&mut red.b, &plan_b, JoinLane::Planar, leave_b)?
                } else {
                    let window = cone_window(&red.a, germ.a_face, &ga, band);
                    sb.bool_planar_curve(
                        &mut red.b,
                        &plan_b,
                        (ga.clone(), window),
                        germ.a_face,
                        leave_b,
                    )?
                };
                (curve_a, curve_b)
            }
            // Two cones through one apex ([`cone_apex_plane`]): each
            // wall's own section table decides its rulings against the
            // plane ([`rulings_are_straight`]). Its refusals
            // come after both split lanes have run, which may have minted
            // an aux plane into either body: a refusal ends the operation
            // and the reduction is dropped, so nothing reads them.
            Some(GermLane::Rulings(radical)) => {
                let datum = |own, partner| AuxDatum::ApexPlane { own, partner };
                let curves = (
                    sa.split_curve(&mut red.a, &plan_a, radical, datum(ka, kb), leave_a)?,
                    sb.split_curve(&mut red.b, &plan_b, radical, datum(kb, ka), leave_b)?,
                );
                rulings_are_straight([
                    (&curves.0, Operand::A, germ.a_face, ga.kind()),
                    (&curves.1, Operand::B, germ.b_face, gb.kind()),
                ])?;
                curves
            }
            Some(GermLane::EdgePlane { on, root, plane }) => {
                let datum = AuxDatum::EdgePlane { on, root };
                match on {
                    Operand::A => (
                        sa.curve(&mut red.a, &plan_a, JoinLane::AlongEdge, leave_a)?,
                        sb.split_curve(&mut red.b, &plan_b, plane, datum, leave_b)?,
                    ),
                    Operand::B => (
                        sa.split_curve(&mut red.a, &plan_a, plane, datum, leave_a)?,
                        sb.curve(&mut red.b, &plan_b, JoinLane::AlongEdge, leave_b)?,
                    ),
                }
            }
        };
        // The ring lane's order, wound with the curve.
        let a_roles = a_lane.resolve(
            (red, Operand::A),
            ((ea, ra), &sa.twins),
            Loose::of(&a_loose, &sa.joiner),
            &curve_a,
            band,
        )?;
        let b_roles = b_lane.resolve(
            (red, Operand::B),
            ((eb, rb), &sb.twins),
            Loose::of(&b_loose, &sb.joiner),
            &curve_b,
            band,
        )?;
        // Each segment still to be joined, on each solid.
        let later = |on: Operand| {
            let open = &open;
            let still = segments.iter().zip(&straight).skip(at + 1);
            still.map(move |(s, &straight)| {
                let halves = s.ends.map(|(r, slot)| match on {
                    Operand::A => open[r].a[slot].0.he,
                    Operand::B => open[r].b[slot].0.he,
                });
                (halves, straight)
            })
        };
        let (later_a, later_b) = (
            still_to_join(&red.a, later(Operand::A))?,
            still_to_join(&red.b, later(Operand::B))?,
        );
        let minted = sa.join(&mut red.a, a_roles, &plan_a, &curve_a, seg_a, &later_a, tol)?;
        // B's chords are copies of A's first on the same section: the
        // edge door reads its certificate's locus where it covers a
        // chord of B's (`Body::certify_edge_spec`).
        let mut curve_b = curve_b;
        if let Some(curve) = minted
            .first()
            .and_then(|&chord| red.a.proven_edge(chord).certified())
        {
            curve_b.keep(geom_brep::Kept::of_edge(curve));
        }
        sb.join(&mut red.b, b_roles, &plan_b, &curve_b, seg_b, &later_b, tol)?;
        for (r, slot) in seg.ends {
            open[r].a[slot].1 = true;
            open[r].b[slot].1 = true;
        }
        // Cut fully-used records, higher index first.
        let mut done: Vec<usize> = [entry, cand]
            .into_iter()
            .filter(|&i| open[i].fully_used())
            .collect();
        done.sort_unstable_by(|x, y| y.cmp(x));
        // A one-site loop's segment ends at one record twice.
        done.dedup();
        for i in done {
            let r = open[i];
            cut_pair(
                red,
                &mut sa,
                &mut sb,
                &mut completed,
                r.a_edge,
                r.b_edge,
                tol,
            )?;
        }
    }

    if single_site != 0 {
        return Err(BooleanError::from(JoinError::SingleSiteSectionLoop {
            count: single_site,
        }));
    }

    // ---- Role resolution, deferred to quiescence: mid-join the
    // region faces are not yet final (an operand face pierced by TWO
    // polygons still spans both seams while the first completes), so
    // probing happens only after every polygon has been cut. ----
    let mut resolved = Vec::with_capacity(completed.len());
    for c in completed {
        let (a_in_loop, a_out_loop) = resolve_roles_geometric(
            (red, uncut),
            Operand::A,
            (a_pristine, b_pristine),
            c.a_face,
            (c.a_outer, c.a_ring),
            band,
            tol,
        )?;
        let (b_in_loop, b_out_loop) = resolve_roles_geometric(
            (red, uncut),
            Operand::B,
            (b_pristine, a_pristine),
            c.b_face,
            (c.b_outer, c.b_ring),
            band,
            tol,
        )?;
        red.a.set_null_face_pair(
            c.a_face,
            NullFacePair::Boolean {
                in_copy: a_in_loop,
                out_copy: a_out_loop,
            },
        )?;
        red.b.set_null_face_pair(
            c.b_face,
            NullFacePair::Boolean {
                in_copy: b_in_loop,
                out_copy: b_out_loop,
            },
        )?;
        resolved.push(CompletedPolygonPair {
            a_face: c.a_face,
            a_in_loop,
            a_out_loop,
            b_face: c.b_face,
            b_in_loop,
            b_out_loop,
        });
    }
    let completed = resolved;

    let leftovers: usize = open
        .iter()
        .map(|r| r.a.iter().filter(|(_, u)| !u).count())
        .sum();
    if leftovers != 0 {
        // A bound held `On` for an abstaining touch can mark a crossing on
        // either of the touch's faces, whose end elsewhere on that face then
        // has no partner, at whichever record it lies. An end on neither face
        // of such a touch is left loose by something else, which keeps its
        // own name.
        let touches: Vec<_> = red.crossed.abstaining(band).collect();
        let named: Option<Vec<_>> = open
            .iter()
            .flat_map(|r| r.a.iter().filter(|(_, used)| !used))
            .map(|(germ, _)| {
                touches
                    .iter()
                    .find(|[a, b]| germ.a_face == *a || germ.b_face == *b)
            })
            .collect();
        if let Some(&&faces) = named.as_ref().and_then(|named| named.first()) {
            return Err(BooleanError::TouchEndsBesideEdge { faces });
        }
        return Err(BooleanError::from(JoinError::UnpairedLooseEnds {
            count: leftovers,
        }));
    }
    sa.joiner.finish(&red.a)?;
    sb.joiner.finish(&red.b)?;
    Ok(Connected {
        completed,
        a_fragments: sa.joiner.take_fragments(),
        b_fragments: sb.joiner.take_fragments(),
        absorbed: [sa.joiner.take_absorbed(), sb.joiner.take_absorbed()],
        along: [sa.along, sb.along],
        fates: super::fate::FateCuts::default(),
        uncut,
    })
}

/// **How far a partner site is along the germ line**, seen from the
/// germ: the chord to it, and how far ahead of the germ it lies along
/// the germ's locus ([`Ahead`]). Ordered by [`along_sign`] among one
/// germ's candidates and by [`nearest_sign`] between germs.
#[derive(Clone, Copy)]
struct PartnerDistance<T: geom_core::Real> {
    chord: T,
    ahead: Ahead<T>,
}

/// **How far ahead of the germ a partner lies along the germ's locus**,
/// read on the locus's own parameter: one germ's candidates all read
/// one way, since they carry the germ's loci and so ride its lane
/// ([`partners`]).
#[derive(Clone, Copy)]
enum Ahead<T: geom_core::Real> {
    /// **Along a straight germ line** (a plane × plane pair, two cones'
    /// rulings through their apex): the partner site's foot
    /// parameter on the germ's own line, from the germ's site, in metres,
    /// the germ's unit direction against the chord to the partner, which
    /// the facing test decided positive (`GermJoinRead::Facing`,
    /// [`straight_facing`]).
    Line(OnLine<T>),
    /// **Along a carrier**: a carried component of the pair's section
    /// ([`along_facing`]).
    Foot(Along<T>),
    /// **At the other end of the edge the germ runs along**
    /// ([`ends_facing`]): the partner's site. An edge has one other end,
    /// so there is no distance to order by.
    End(Point3<T>),
}

/// **How far a partner's foot is along the germ's straight line**
/// ([`Ahead::Line`]): its foot parameter there, in metres from the
/// germ's site, and the partner's site.
#[derive(Clone, Copy)]
struct OnLine<T: geom_core::Real> {
    travel: T::Value,
    site: Point3<T>,
}

/// **How far a partner's foot is along the germ's component**, in the
/// direction the germ leaves ([`along_facing`]): the carrier's parameter
/// travelled; the partner foot's parameter reached that way from the
/// germ's, unwrapped past a closed component's seam; the component's
/// speed; and the partner's site.
#[derive(Clone, Copy)]
struct Along<T: geom_core::Real> {
    travel: T,
    at: T,
    speed: FootSpeed<T>,
    site: Point3<T>,
}

/// **A carried component's speed, as a partner's reading keeps it**: the
/// carrier itself where it is a line, a circle or an ellipse, whose floor
/// reads the window it is asked for, and a floor decided positive
/// ([`Self::of`]). A window's floor is never read below that one, so every
/// floor it hands a metered decision is positive.
#[derive(Clone, Copy)]
pub(super) struct FootSpeed<T: geom_core::Real> {
    carrier: FootCarrier<T>,
    floor: geom_core::InfSpeed<T>,
}

/// The carriers kept to read a window's own floor
/// ([`geom::carrier_speed::speed_inf_between`]). Any other is metered at
/// its floor over the whole carrier, which holds at a foot wherever it
/// lies: a site's foot is not held to the component's span, and a spline's
/// floor over the span says nothing of the speed past it.
#[derive(Clone, Copy)]
enum FootCarrier<T: geom_core::Real> {
    Line(geom::Line<T>),
    Circle(geom::Circle<T>),
    Ellipse(geom::Ellipse<T>),
    Whole,
}

impl<T: Decide> FootSpeed<T> {
    /// **The component's speed**: a conic's floor over the component's span
    /// `(lo, hi)`, which its closed form continues past, and any other's
    /// over the whole carrier, decided positive as the length it subtends
    /// over the span
    /// (`GermJoinRead::FootSpeed`): a spline's control-net floor may be zero,
    /// negative or poison, and a floor that is not positive meters no
    /// travel.
    ///
    /// # Errors
    ///
    /// The floor's escalation, or a decided non-positive floor, as a join
    /// coincidence the band cannot decide.
    pub(super) fn of(
        carrier: &geom::Curve3<T>,
        (lo, hi): (T, T),
        band: Band,
    ) -> Result<Self, BooleanError> {
        let kept = match *carrier {
            geom::Curve3::Line(l) => FootCarrier::Line(l),
            geom::Curve3::Circle(c) => FootCarrier::Circle(c),
            geom::Curve3::Ellipse(e) => FootCarrier::Ellipse(e),
            _ => FootCarrier::Whole,
        };
        let floor = match kept {
            FootCarrier::Whole => geom::carrier_speed::speed_inf(carrier),
            _ => geom::carrier_speed::speed_inf_between(carrier, lo, hi),
        };
        geom_core::k_stats::decide_positive(
            GermJoinRead::FootSpeed,
            Margin::metered(hi - lo, floor),
            band,
        )?;
        let carrier = kept;
        Ok(Self { carrier, floor })
    }

    /// **A floor on the carrier's speed over every parameter between `a`
    /// and `b`** ([`geom::carrier_speed::speed_inf_between`]), never below
    /// the one held.
    pub(super) fn between(self, a: T, b: T) -> geom_core::InfSpeed<T> {
        let window = |carrier: geom::Curve3<T>| {
            let w = geom::carrier_speed::speed_inf_between(&carrier, a, b);
            geom_core::InfSpeed::new(w.get().max(self.floor.get()))
        };
        match self.carrier {
            FootCarrier::Line(l) => window(geom::Curve3::Line(l)),
            FootCarrier::Circle(c) => window(geom::Curve3::Circle(c)),
            FootCarrier::Ellipse(e) => window(geom::Curve3::Ellipse(e)),
            FootCarrier::Whole => self.floor,
        }
    }
}

/// A join coincidence the band cannot decide.
fn join_escalate(margin: geom_brep::SiteMargin) -> BooleanError {
    AskedReading::of_join_site(&margin).raise()
}

/// **Is `cand` nearer than `best` along ONE germ's line?** Both are
/// read from the same germ, so on one parameter: the germ's carrier's
/// or its line's ([`Ahead`]).
///
/// **Along an edge** (both read [`Ahead::End`]) there is no order: both
/// are at the edge's one other end.
///
/// **Along a carrier** (both read [`Ahead::Foot`]: a carried component,
/// [`along_facing`]) the order is the partners' foot parameters' travel
/// from the germ's foot along the carrier, the way the germ leaves:
/// `GermJoinRead::FootTravel` reads the difference of the two travels,
/// metered at a floor on the carrier's speed over the window between
/// the two feet ([`FootSpeed::between`]), so its margin is a lower bound
/// on the arc between them. A foot is orthogonal, so a site moved across
/// the carrier keeps its foot and the order reads no along-carrier
/// slack.
///
/// **Along a straight germ line** (both read [`Ahead::Line`]) the order
/// is the partners' foot parameters on the germ's line, in metres
/// (`GermJoinRead::LineTravel`).
///
/// On either, two sites within the band of each other are one site,
/// read by the chord; two distinct sites the travel ties are decided
/// equally near, never parted by the chord: a nearer candidate closes
/// the tie, and a tie at the nearest is
/// [`BooleanError::JoinPartnersTied`] ([`nearest_of`]). Two candidates
/// read on two parameters are a desync: one germ's candidates carry its
/// loci, so ride its lane.
fn along_sign<T: Decide>(
    cand: PartnerDistance<T>,
    best: PartnerDistance<T>,
    band: Band,
) -> Result<Sign, BooleanError> {
    let one_site = |c: Point3<T>, b: Point3<T>| -> Result<bool, BooleanError> {
        Ok(decide(GermJoinRead::Chord, Margin::norm3(c - b), band)? == Sign::Zero)
    };
    match (cand.ahead, best.ahead) {
        (Ahead::Foot(c), Ahead::Foot(b)) => {
            if !one_site(c.site, b.site)? {
                let floor = c.speed.between(b.at, c.at);
                let ahead = Margin::metered(c.travel - b.travel, floor);
                return decide(GermJoinRead::FootTravel, ahead, band).map_err(BooleanError::from);
            }
        }
        (Ahead::Line(c), Ahead::Line(b)) => {
            if !one_site(c.site, b.site)? {
                let ahead = Margin::of(c.travel - b.travel);
                return decide(GermJoinRead::LineTravel, ahead, band).map_err(BooleanError::from);
            }
        }
        (Ahead::End(c), Ahead::End(b)) => {
            if !one_site(c, b)? {
                return Err(BooleanError::JoinDesync {
                    what: "an edge's one other end holds two distinct sites",
                });
            }
        }
        (Ahead::Foot(_), Ahead::Line(_) | Ahead::End(_))
        | (Ahead::Line(_), Ahead::Foot(_) | Ahead::End(_))
        | (Ahead::End(_), Ahead::Foot(_) | Ahead::Line(_)) => {
            return Err(BooleanError::JoinDesync {
                what: "one germ's partners are read on two kinds of locus",
            });
        }
    }
    nearest_sign(cand, best, band).map_err(BooleanError::from)
}

/// **A join comparison's escalation, as the decided argmin keeps it**
/// ([`argmin_decided`]): in band, which a later candidate may close, or
/// any other undecided reading (a poisoned margin, an enclosure
/// straddling the band's edge), which stops it.
fn kept(e: BooleanError) -> Undecided<Box<BooleanError>> {
    match &e {
        BooleanError::Escalated(asked) => Undecided::of(asked.reading()).map(|_| Box::new(e)),
        _ => Undecided::Aborts(Box::new(e)),
    }
}

/// **The nearest of `cands` by `sign`** ([`argmin_decided`], free of
/// nothing): an in-band pair left in contention refuses on its margin,
/// and candidates decided equally near refuse as
/// [`BooleanError::JoinPartnersTied`].
fn nearest_of<T: Decide, C>(
    cands: Vec<(PartnerDistance<T>, C)>,
    sign: impl Fn(PartnerDistance<T>, PartnerDistance<T>) -> Result<Sign, BooleanError>,
) -> Result<Option<(PartnerDistance<T>, C)>, BooleanError> {
    argmin_decided(cands, |a, b| sign(a.0, b.0).map_err(kept), FreeOf::Nothing).map_err(
        |unpicked| {
            *unpicked.refusal(
                || Box::new(BooleanError::JoinPartnersTied),
                // The travel along one parameter, then the chord for one
                // site: a lexicographic of two orders by one quantity
                // each, which ranks in no cycle.
                || unreachable!("the join's nearest-partner order ranks in no cycle"),
            )
        },
    )
}

/// **The chord**: the order of two germs' nearest partners, which
/// [`first_pair`] commits first in a round that is not all mutual
/// (`GermJoinRead::Nearest`, metres), and
/// [`along_sign`]'s reading of one site. Each was already chosen along
/// its own germ line ([`along_sign`]), so this picks an order among
/// pairs rather than a partner.
fn nearest_sign<T: Decide>(
    cand: PartnerDistance<T>,
    best: PartnerDistance<T>,
    band: Band,
) -> Result<Sign, Escalation<GermJoinRead>> {
    decide(
        GermJoinRead::Nearest,
        Margin::of(cand.chord - best.chord),
        band,
    )
}

/// A germ's nearest partner so far, with the scan position it was met
/// at and the match it names.
type Met<T> = (usize, PartnerDistance<T>, (Slot, Slot));

/// `scanjoin`, germ form (module docs): among all candidate/entry slot
/// combinations whose A-side germs carry the SAME loci and whose
/// two sites mutually FACE each other along the germ line
/// (`GermJoinRead::Facing`, decided — the polygon edge's ends point at one
/// another), with OPPOSED senses in both solids (the sense theorem's
/// neighbor test), take each germ's NEAREST partner along its own line
/// ([`along_sign`]: non-adjacent same-line sites must not be chorded
/// across an intermediate one), then one of those pairs
/// ([`first_pair`]). The B side consumes the SAME slots — slot `i`
/// of the A and B germ arrays is one spatial germ (registration doc);
/// a B-side locus or sense disagreement at matched slots is a
/// loud desync, never an alternative pairing. Zero-distance
/// combinations (distinct pair records at one coincident site) are
/// skipped — that degeneracy gate is `GermJoinRead::Chord` (margin = the
/// chord LENGTH), a separate question from `GermJoinRead::Nearest`'s
/// selection (margin = a DIFFERENCE of chord lengths), so the two
/// populations meter separately. Two partners of one germ decided
/// equally near refuse ([`BooleanError::JoinPartnersTied`],
/// [`own_nearest`]); a tie between two germs' pairs is free only where
/// the round is all mutual, and refuses elsewhere ([`first_pair`]).
fn find_match<T: crate::props::AtRestPolicy>(
    open: &[OpenRecord<T>],
    red: &BooleanReduction<T>,
    sa: &Sides,
    sb: &Sides,
    band: Band,
) -> Result<Option<(Slot, Slot)>, BooleanError> {
    // Unused germ slots of one record side (half tied to germ slot —
    // the mint facing is honest data for every lane, struts included).
    fn slots<T: geom_core::Real>(side: &[(HalfGerm<T>, bool); 2]) -> Vec<usize> {
        (0..2).filter(|&g| !side[g].1).collect()
    }
    // Each germ's partners along its own line, kept with the scan
    // position each was met at; then each germ's nearest, then the pair
    // of those that goes first ([`first_pair`]).
    let mut met: BTreeMap<Slot, Vec<Met<T>>> = BTreeMap::new();
    let mut at = 0;
    for (cand, rec) in open.iter().enumerate() {
        for (entry, e) in open.iter().enumerate() {
            if entry == cand {
                continue;
            }
            for &cs in &slots(&rec.a) {
                for &es in &slots(&e.a) {
                    let Some(reach) = partners(open, red, sa, sb, (cand, cs), (entry, es), band)?
                    else {
                        continue;
                    };
                    at += 1;
                    met.entry((cand, cs))
                        .or_default()
                        .push((at, reach, ((entry, es), (cand, cs))));
                }
            }
        }
    }
    first_pair(own_nearest(met, band)?, band)
}

/// **Each germ's nearest partner along its own line** ([`along_sign`]),
/// of the partners `met` gives it, in scan order.
///
/// Free of nothing: no proof yet says a tie between two partners of one
/// germ leaves the matching unchanged.
fn own_nearest<T: Decide>(
    met: BTreeMap<Slot, Vec<Met<T>>>,
    band: Band,
) -> Result<BTreeMap<Slot, Met<T>>, BooleanError> {
    let mut own = BTreeMap::new();
    for (germ, partners) in met {
        let cands = partners.into_iter().map(|m| (m.1, m)).collect();
        let sign = |c, b| along_sign(c, b, band);
        if let Some((_, m)) = nearest_of(cands, sign)? {
            own.insert(germ, m);
        }
    }
    Ok(own)
}

/// **The pair [`find_match`] commits this round**, from each germ's
/// nearest partner (`own`, keyed by germ, each naming `(partner,
/// germ)`).
///
/// **Where `own` is all mutual, the pair met first in scan order, and no
/// two pairs are compared**: every germ with a nearest is its nearest's
/// nearest. Then every run from this round that completes commits
/// exactly `own`'s pairs, whichever goes first, at any `K` and for any
/// mix of straight, conic and along-edge germs (the theorem on
/// `work/onecopy/an-argmin-by-decided-comparison-is-spelled-three-ways.md`):
///
/// - a germ's nearest stands while its partner does, or the round
///   refuses. A later round's candidates for a germ are a subset of this
///   round's, read pair by pair as they were here, so the one candidate no
///   other was decided nearer than stays so ([`own_nearest`]'s set rule);
/// - committing a pair of an involution takes no other germ's nearest: a
///   germ whose nearest were in the pair would be that germ's nearest.
///
/// So an order of the pairs is a question that the solid does not need,
/// and over a box, where it can turn while the solid does not, it would
/// cost a leaf its certificate. The run is not free of the order (a later
/// round can refuse under one order only), but the matching is.
///
/// **What is free is the solid, and not each of its edges.** The segments
/// are joined in the order committed, and cells are minted in that order. A
/// later step that takes the first of several cells takes another one: a
/// square tube through a ball's seam leaves an annulus on the sphere, which
/// keeps one of the two pieces of the seam as its bridge, and
/// `Body::absorption` keeps the later one in arena order. An order taken
/// from the list turns on no scalar, so two members of a box that agree on
/// the record keep the same one, and so do a box and its witness. Nothing in this
/// reads a chord, a travel or `K`, so the lane asks no more than the
/// involution. **The involution itself turns only on the record**: which
/// partner is a germ's nearest rests on decided comparisons
/// ([`own_nearest`]), and which partners it has on [`partners`]'
/// readings.
///
/// **Elsewhere the nearest of those pairs by the chord**
/// ([`nearest_sign`]), through the decided argmin ([`argmin_decided`]),
/// free of nothing ([`FreeOf::Nothing`]): committing a pair can turn a
/// germ whose nearest was in it to its next partner, and along a conic
/// that partner's chord can be shorter than the pairs the round tied (the counterexample row
/// `a_tie_between_mutual_pairs_beside_a_non_mutual_germ_refuses`). A tie
/// between two pairs refuses ([`BooleanError::JoinPairsTied`]) rather
/// than commit one by scan order, and an in-band reading left in
/// contention refuses on its margin.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: whether the nearest pair is the same: a Zero supersedes the run, an escalation past the band refuses on it"
)]
fn first_pair<T: Decide>(
    own: BTreeMap<Slot, Met<T>>,
    band: Band,
) -> Result<Option<(Slot, Slot)>, BooleanError> {
    let mutual = own.iter().all(|(germ, &(_, _, (partner, _)))| {
        own.get(&partner)
            .is_some_and(|&(_, _, (back, _))| back == *germ)
    });
    // One entry per pair: a mutual pair is held twice, once from each
    // germ, at one distance, and would read tied with itself. Its entry
    // met first in scan order stands for it.
    // The entry dropped stands for the one kept only where the two read
    // one distance, which `partners` builds them to, and it is checked
    // rather than discarded unread. A decided `Zero` is superseded (the
    // pick does not rest on it). A poisoned reading (or an enclosure
    // straddling the band's edge) escalates on its margin, so the poison
    // stays visible. Any other difference, in band or decided, is a pair
    // read two ways: a desync (`JoinDesync`). The refusal's reading is
    // spliced live.
    for (germ, &(at, reach, (partner, _))) in &own {
        let Some(&(back_at, back_reach, (back, _))) = own.get(&partner) else {
            continue;
        };
        if back != *germ || at < back_at {
            continue;
        }
        // One distance is the answer's only record: a splice that dropped it
        // would let two runs answer differently unseen.
        let same = geom_core::k_stats::sealed(|| nearest_sign(reach, back_reach, band))
            .splice_where(|same| !matches!(same, Ok(Sign::Zero)));
        match same {
            Ok(Sign::Zero) => {}
            Err(undecided) if !geom_core::ladder::in_band(&undecided.erased()) => {
                return Err(undecided.into());
            }
            Err(_) | Ok(Sign::Negative | Sign::Positive) => {
                return Err(BooleanError::JoinDesync {
                    what: "a mutual pair's two entries read different distances",
                });
            }
        }
    }
    let mut met: Vec<_> = own
        .iter()
        .filter(|&(germ, &(at, _, (partner, _)))| {
            own.get(&partner)
                .is_none_or(|&(back_at, _, (back, _))| back != *germ || at < back_at)
        })
        .map(|(_, &m)| m)
        .collect();
    met.sort_by_key(|&(at, ..)| at);
    if mutual {
        return Ok(met.first().map(|&(_, _, m)| m));
    }
    let cmp = |a: &Met<T>, b: &Met<T>| {
        nearest_sign(a.1, b.1, band).map_err(|undecided| {
            Undecided::of(undecided.erased()).map(|_| Box::new(BooleanError::from(undecided)))
        })
    };
    argmin_decided(met, cmp, FreeOf::Nothing)
        .map(|best| best.map(|(_, _, m)| m))
        .map_err(|unpicked| {
            *unpicked.refusal(
                || Box::new(BooleanError::JoinPairsTied),
                // One pair's chord against another's (`nearest_sign`):
                // an order by one quantity, which ranks in no cycle.
                || unreachable!("the join's pair order ranks in no cycle"),
            )
        })
}

/// **Whether two unused germ slots are match partners** — the
/// criterion [`find_match`] pairs on, and the one [`loose_partners`]
/// pairs two records' halves by, so the separation constraint sees the
/// partners the matcher will take: the A germs carry the SAME loci,
/// each `OnEdge` locus at its own site ([`locus_end`]); the two
/// halves' senses oppose in A; the sites are distinct
/// (`GermJoinRead::Chord`) and FACE each other along the germ line (the
/// locus-aware facing); and the B germs at the same slots mirror them —
/// same loci, opposed senses — or the join has desynced. `Some(reach)`
/// when they are partners — how far the partner is along the germ's
/// line ([`PartnerDistance`]). Two slots of one record never are.
fn partners<T: crate::props::AtRestPolicy>(
    open: &[OpenRecord<T>],
    red: &BooleanReduction<T>,
    sa: &Sides,
    sb: &Sides,
    (cand, cs): (usize, usize),
    (entry, es): (usize, usize),
    band: Band,
) -> Result<Option<PartnerDistance<T>>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    if cand == entry {
        return Ok(None);
    }
    let point_of = |he: HalfEdgeKey| -> Result<geom_core::Point3<T>, BooleanError> {
        red.a
            .half_edge_start_point(he)
            .ok_or(desync("germ site has no point"))
    };
    let (rec, e) = (&open[cand], &open[entry]);
    let (rga, ega) = (rec.a[cs].0, e.a[es].0);
    if ega.a_locus != rga.a_locus || ega.b_locus != rga.b_locus {
        return Ok(None);
    }
    let ends = |germ: &HalfGerm<T>, b_germ: &HalfGerm<T>| -> Result<_, BooleanError> {
        Ok([
            locus_end(&red.a, germ.a_locus, germ.he)?,
            locus_end(&red.b, germ.b_locus, b_germ.he)?,
        ])
    };
    let (cand_ends, entry_ends) = (ends(&rga, &rec.b[cs].0)?, ends(&ega, &e.b[es].0)?);
    if sa.is_up(&red.a, ega.he)? == sa.is_up(&red.a, rga.he)? {
        return Ok(None);
    }
    // Mutual facing along the germ line (spatially shared between the
    // bodies — decided on the A clone's coincident copies).
    let p_c = point_of(rga.he)?;
    let p_e = point_of(ega.he)?;
    let dist = (p_e - p_c).norm();
    match decide(GermJoinRead::Chord, Margin::of(dist), band)? {
        Sign::Positive => {}
        _ => return Ok(None), // coincident sites: no polygon edge
    }
    // Locus-aware mutual facing: two germs along an edge stand at its
    // two ends, a germ pair the section table holds faces along its
    // component by foot parameter, and otherwise the germ line is
    // straight and takes the chord test.
    let along_edge = cand_ends.iter().any(Option::is_some);
    let faced = match germ_section(red, &rga)? {
        Some(section) if !along_edge => along_facing(
            (&red.sections, &red.a, &red.b),
            section,
            (&rga, p_c),
            (&ega, p_e),
            band,
        )?,
        // The edge lies on the component, so the component's own reading of
        // the pair must say what the edge's ends say.
        Some(section) => {
            ends_facing(cand_ends, entry_ends)?;
            match along_facing(
                (&red.sections, &red.a, &red.b),
                section,
                (&rga, p_c),
                (&ega, p_e),
                band,
            )? {
                Faced::Along(_) => Faced::End(p_e),
                Faced::Apart | Faced::Line(_) | Faced::End(_) => {
                    return Err(desync(
                        "the germs at an edge's two ends do not face along its section",
                    ));
                }
            }
        }
        None => match germ_locus(&red.sections, (&red.a, &red.b), &rga, band)? {
            GermLocus::Edge(_) => {
                ends_facing(cand_ends, entry_ends)?;
                Faced::End(p_e)
            }
            GermLocus::Straight => match straight_facing(&rga, &ega, p_c, p_e, band)? {
                // Two cones through one apex meet along two rulings, not
                // one line: a straight partner must lie on the germ's own
                // ruling, or the chord test pairs the two rulings' rim
                // germs across the apex.
                Faced::Line(line) if two_rulings(red, &rga, band)? => {
                    let off = rga.dir.cross((p_e - p_c).map(Real::without_tangent)).norm();
                    match decide(GermJoinRead::OnRuling, Margin::of(off), band)? {
                        Sign::Zero => Faced::Line(line),
                        Sign::Positive | Sign::Negative => Faced::Apart,
                    }
                }
                faced => faced,
            },
        },
    };
    let ahead = match faced {
        Faced::Apart => return Ok(None),
        Faced::Line(line) => Ahead::Line(line),
        Faced::Along(along) => Ahead::Foot(along),
        Faced::End(site) => Ahead::End(site),
    };
    // The B side at the SAME slots — mirror checks, not freedom:
    // shared-germ loci and the anti-correlation theorem make
    // disagreement a kernel bug, refused loudly.
    let (rgb, egb) = (rec.b[cs].0, e.b[es].0);
    if rgb.a_locus != rga.a_locus
        || rgb.b_locus != rga.b_locus
        || egb.a_locus != ega.a_locus
        || egb.b_locus != ega.b_locus
    {
        return Err(desync("B germ loci differ at matched slots"));
    }
    if sb.is_up(&red.b, egb.he)? == sb.is_up(&red.b, rgb.he)? {
        return Err(desync("B senses agree at a matched pair"));
    }
    Ok(Some(PartnerDistance { chord: dist, ahead }))
}

/// **Whether `germ`'s face pair is two cones through one apex**
/// ([`KindArm::Apex`]): their section is two rulings through it, each a
/// straight line of its own ([`partners`]).
fn two_rulings<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    germ: &HalfGerm<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    let (_, sa) = keyed_surface(&red.a, germ.a_face);
    let (_, sb) = keyed_surface(&red.b, germ.b_face);
    Ok(match (sa, sb) {
        (geom::Surface::Cone(one), geom::Surface::Cone(two)) => {
            super::fan::cones_share_apex(GermJoinRead::ShareApex, one.apex(), two.apex(), band)?
        }
        _ => false,
    })
}

/// The ends of an `OnEdge` germ's edge that its site holds
/// ([`locus_end`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EdgeEnd {
    /// The end its `he_plus` starts at.
    Start,
    /// The other end.
    End,
    /// Both: the edge is closed at the site.
    Both,
}

/// **The end of an `OnEdge` germ's edge that the germ's site is**: one of
/// the edge's ends is a vertex of the site the null half facing the germ
/// belongs to, the copies null edges tie its ends to
/// ([`crate::chord_join::null_site`]); at a site holding several null
/// edges the edge may hang on another copy than this half's. A locus
/// naming an edge anywhere else is a kernel bug, refused before it is
/// matched on. `None` for a germ inside a face.
fn locus_end<T: Decide>(
    body: &Body<T>,
    locus: super::Locus,
    he: HalfEdgeKey,
) -> Result<Option<EdgeEnd>, BooleanError> {
    let super::Locus::OnEdge(edge) = locus else {
        return Ok(None);
    };
    let desync = |what| BooleanError::JoinDesync { what };
    let start = |h: HalfEdgeKey| {
        body.get_half_edge(h)
            .map(|d| d.start)
            .ok_or(desync("germ half no longer resolves"))
    };
    let site = crate::chord_join::null_site(
        body,
        &[
            start(he)?,
            body.half_edge_end(he)
                .ok_or(desync("germ half no longer resolves"))?,
        ],
    )
    .map_err(super::sectors::stale_site)?;
    let (u, v) = body
        .edge_vertices(edge)
        .ok_or(desync("an OnEdge germ's edge no longer resolves"))?;
    match (site.contains(&u), site.contains(&v)) {
        (true, true) => Ok(Some(EdgeEnd::Both)),
        (true, false) => Ok(Some(EdgeEnd::Start)),
        (false, true) => Ok(Some(EdgeEnd::End)),
        (false, false) => Err(desync("an OnEdge germ's edge is not incident to its site")),
    }
}

/// **Two germs along one edge, at sites decided apart, stand at its two
/// ends**, each given by the end its site is on each solid
/// ([`locus_end`], `None` for a solid whose face they run inside), and so
/// face each other along the edge whatever its carrier: nothing here
/// reads a parameter, a foot or a tangent. That each leaves its end into
/// the edge is a premise, the locus's own: a germ is minted on an edge
/// from the bound that leaves the site along it. Where the germs lie on a
/// carried component as well, [`partners`] checks it against their
/// headings there.
///
/// # Errors
///
/// `JoinDesync` where a solid whose edge they run along does not have the
/// two sites at opposite ends, or neither solid has such an edge: one end
/// is one site, and a closed edge has one site, so neither holds two
/// sites apart. No body reaches it while [`locus_end`] reads each site
/// right: an end's vertex is at one site, so two sites apart that each
/// hold an end hold the two. It is a check on that reading, and its row is
/// synthetic (`join_ends_rows`).
fn ends_facing(one: [Option<EdgeEnd>; 2], two: [Option<EdgeEnd>; 2]) -> Result<(), BooleanError> {
    let along = one.iter().any(Option::is_some);
    let opposite = along
        && one.iter().zip(&two).all(|ends| {
            matches!(
                ends,
                (None, None)
                    | (Some(EdgeEnd::Start), Some(EdgeEnd::End))
                    | (Some(EdgeEnd::End), Some(EdgeEnd::Start))
            )
        });
    if opposite {
        Ok(())
    } else {
        Err(BooleanError::JoinDesync {
            what: "two sites apart along one edge are not its two ends",
        })
    }
}

/// The edge a germ runs along, A's first where it runs along an edge
/// of both solids ([`along_edge_conic`]).
struct AlongEdge<T: geom_core::Real> {
    /// The solid the edge is an edge of.
    on: Operand,
    /// The edge's split root ([`Body::split_root`]).
    root: EdgeKey,
    /// The edge's certified carrier.
    carrier: geom::Curve3<T>,
}

/// **The edge a germ runs along**, read once for its locus
/// ([`germ_locus`]) and its segment's lane ([`bool_connect`]): `None` for a
/// germ inside a face on both solids.
///
/// # Errors
///
/// `JoinDesync` where the edge or its curve no longer resolves, and
/// [`BooleanError::SplitLineage`] where its split lineage never reaches
/// a root.
fn along_edge_conic<T: Decide>(
    (a, b): (&Body<T>, &Body<T>),
    germ: &HalfGerm<T>,
) -> Result<Option<AlongEdge<T>>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let (on, body, edge) = match (germ.a_locus, germ.b_locus) {
        (super::Locus::OnEdge(e), _) => (Operand::A, a, e),
        (_, super::Locus::OnEdge(e)) => (Operand::B, b, e),
        _ => return Ok(None),
    };
    let carrier = body
        .edge(edge)
        .and_then(crate::live::EdgeView::certified)
        .ok_or(desync("an OnEdge germ's edge carries no certified curve"))?
        .carrier()
        .clone();
    let root = body
        .split_root(edge, |_| false)
        .map_err(BooleanError::SplitLineage)?;
    Ok(Some(AlongEdge { on, root, carrier }))
}

/// **The locus a germ read by no carried section runs on**
/// ([`germ_locus`]): a straight line, or the edge it runs along.
#[derive(Debug)]
pub(super) enum GermLocus<T: geom_core::Real> {
    /// A straight line inside a face of each solid: a plane × plane pair,
    /// and the straight pairs [`pair_section_straight_at`] proves.
    Straight,
    /// An edge, from one end to the other: its two ends are the only
    /// sites on it ([`ends_facing`]). A circle's or an ellipse's carries
    /// its closed conic ([`EdgeLoop`]), which a record holding both its
    /// ends is read on ([`one_site_segments`]).
    Edge(Option<Box<EdgeLoop<T>>>),
}

/// **The closed conic a germ along a conic edge runs on**: the edge's
/// certified carrier, a circle or an ellipse, whole, read as a closed
/// form's loop ([`geom_brep::CarriedComponent::closed_loop`]) for the
/// feet on it of a one-site record's two germs ([`edge_foot`]): the edge
/// has no face-pair section, and its carrier is the curve the germs lie
/// on. Its winding about the faces' surfaces is never read.
#[derive(Debug)]
pub(super) struct EdgeLoop<T: geom_core::Real> {
    /// The edge's carrier as a closed form's loop.
    pub(super) carrier: geom_brep::CarriedComponent<T>,
}

impl<T: Decide> EdgeLoop<T> {
    /// **The conic's point half a period on from the foot `t`**: its
    /// antipode through the conic's centre, read off the conic's own
    /// position (a circle's or an ellipse's parameter is an angle, and
    /// half a turn of it is that point), so no centre is read.
    pub(super) fn antipode(&self, t: T) -> Point3<T> {
        let (lo, hi) = self.carrier.span();
        self.carrier
            .carrier()
            .eval(t + (hi - lo) / (T::one() + T::one()))
    }
}

/// **The locus a germ runs on, where no carried section holds it**:
/// straight, or the edge it runs along.
///
/// A germ along an edge of either solid lies on that edge, which is its
/// locus ([`GermLocus::Edge`]). A spiric or spline edge of one solid
/// alone is refused [`BooleanError::EdgeCarrierUnsupported`]: the other
/// solid's chord would be a section of the face pair, and no lane cuts
/// one along such a curve (two coplanar faces' would be straight). A germ inside a face on both
/// solids reads its face pair's ([`face_pair_straight`]).
///
/// **`Straight` is a claim, not a default.** The caller reads it as
/// "take the straight-chord facing test", so a pair whose section arm is
/// not wired must refuse ([`BooleanError::GermFrameUnsupported`]) rather
/// than fall through to it: falling through would mint a wrong chord
/// silently for every pair the dispatch later admits. The face-pair
/// match is therefore EXHAUSTIVE over kinds by construction.
///
/// Section escalations propagate; non-escalation classification
/// failures at match time are a desync (the germ was minted FROM this
/// pair's crossing).
pub(super) fn germ_locus<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (a, b): (&Body<T>, &Body<T>),
    germ: &HalfGerm<T>,
    band: Band,
) -> Result<GermLocus<T>, BooleanError> {
    // A germ along an edge lies on that edge, whatever the two faces it
    // was recorded against, which may share one carrier, or meet in no
    // conic. An edge with no locus here refuses: reading the face pair's
    // for it instead would hand a coplanar pair's straight-chord test a
    // curved edge.
    if let Some(along) = along_edge_conic((a, b), germ)? {
        return match along.carrier {
            geom::Curve3::Line(_) => Ok(GermLocus::Edge(None)),
            // A germ along a conic edge rides that edge's conic, never a
            // carried section's component: one minted against a component
            // was minted against another reading of its face pair's
            // section, so the table and the mint disagree.
            geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_)
                if matches!(germ.branch, SectionPick::Component(_)) =>
            {
                Err(BooleanError::JoinDesync {
                    what: "a germ riding a carried section's component was read along a conic \
                           edge's conic",
                })
            }
            ref conic @ (geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_)) => {
                geom_brep::CarriedComponent::closed_loop(conic, [false, false])
                    .map(|carrier| GermLocus::Edge(Some(Box::new(EdgeLoop { carrier }))))
                    .ok_or(BooleanError::JoinDesync {
                        what: "a circle or ellipse edge's carrier does not repeat",
                    })
            }
            geom::Curve3::Spiric { .. } | geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_)
                if SegmentLane::of(germ) == SegmentLane::AlongEdge =>
            {
                Ok(GermLocus::Edge(None))
            }
            // Reading one solid's spline edge lets a union finish past a corner
            // that slow spline edges bound; what its face then holds is
            // `work/sectarms/a-window-on-a-span-with-no-least-speed-is-dropped.md`'s
            // question, pinned by `holdings_rows`.
            geom::Curve3::Spiric { .. } | geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => {
                Err(BooleanError::EdgeCarrierUnsupported {
                    operand: along.on,
                    edge: along.root,
                    face: match along.on {
                        Operand::A => germ.a_face,
                        Operand::B => germ.b_face,
                    },
                    face_of: along.on,
                    site: super::EdgeCarrierSite::GermFrame,
                })
            }
        };
    }
    face_pair_straight(sections, (a, germ.a_face), (b, germ.b_face), band)
        .map(|()| GermLocus::Straight)
}

/// **Whether a face pair's section is straight**: [`germ_locus`] for a
/// germ lying inside a face of each operand on a pair no carried section
/// holds. `Ok` is the proof ([`pair_section_straight_at`]); every other
/// pair refuses.
pub(super) fn face_pair_straight<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (body_a, face_a): (&Body<T>, FaceKey),
    (body_b, face_b): (&Body<T>, FaceKey),
    band: Band,
) -> Result<(), BooleanError> {
    if cylinder_read(sections, (body_a, face_a), (body_b, face_b))? {
        return Err(BooleanError::JoinDesync {
            what: "a cylinder pair read by its carried components was asked for its loops",
        });
    }
    // A plane × cone pair held off the value refuses as its reading did.
    if plane_cone_refused(sections, (body_a, face_a), (body_b, face_b)) {
        return Err(match sections.held((body_a, face_a), (body_b, face_b)) {
            Some(Err(e)) => faces_section_unbuilt(
                super::section_table::Uncarried::Section(e),
                (body_a, face_a),
                (body_b, face_b),
            ),
            Some(Ok(_)) | None => BooleanError::JoinDesync {
                what: "a plane × cone pair held off the value holds no refusal",
            },
        });
    }
    let ((_, sa), (_, sb)) = (keyed_surface(body_a, face_a), keyed_surface(body_b, face_b));
    let refused = |e| straight_refusal(e, (face_a, sa), (face_b, sb));
    pair_section_straight_at(sa, sb, band).map_err(refused)
}

/// The partner face a cone wall's section also lies in, as its cover
/// ([`crate::cover::face_cover`]): the partner's face, which the planar
/// side's section lies in, or the planar face, which the frame's does.
/// `None` off a cone, or for a face with no cover, which narrows
/// nothing: the reader's own face's cover holds the section without it.
fn cone_window<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    wall: &geom::Surface<T>,
    band: Band,
) -> Option<geom::cover::Cover<T>> {
    if !matches!(wall, geom::Surface::Cone(_)) {
        return None;
    }
    // cover-reader: two-sided — a cone face's cover narrows the cone reach's window, and that reach levers the plane-cone pose read on either sign: a wider window lengthens the arm and decides nonzero sooner, a narrower one than the section's reads a decided tilt in band
    crate::cover::face_cover(body, face, band).ok()
}

/// **The rulings lane's chords are rulings**: each wall's split lane,
/// run against the plane two cones through one apex cross in
/// ([`cone_apex_plane`]), minted the straight chord. (A parallel
/// cylinder pair rode this lane on its radical plane until it came to
/// ride its carried rulings.)
///
/// A wall the plane only touches has a tangent chord, a line on the
/// ruling whatever description the must-carry rule gave it: the walls
/// touch along one ruling, undeclared contact that no arm here takes,
/// refused `CurvedBooleanUnsupported` naming that wall. Any other curve
/// is a conic, which a plane through both cones' common rulings cuts in
/// no wall, a desync.
///
/// The rows in `rulings_lane_rows` hand it the curves directly.
fn rulings_are_straight<T: geom_core::Real>(
    sides: [(&SegmentCurve<T>, Operand, FaceKey, geom::SurfaceKind); 2],
) -> Result<(), BooleanError> {
    for (curve, operand, face, kind) in sides {
        match curve.spec().map(|spec| &spec.carrier) {
            None => {}
            Some(carrier) if !carrier.is_curved() => {
                return Err(BooleanError::CurvedBooleanUnsupported {
                    operand,
                    face,
                    kind,
                });
            }
            Some(_) => {
                return Err(BooleanError::JoinDesync {
                    what: "a rulings lane's plane cut a wall in a conic",
                });
            }
        }
    }
    Ok(())
}

/// **The plane two cones through one apex cross in**, as a germ along one
/// of their common rulings rides it ([`KindArm::Apex`]): the plane
/// through the apex spanned by the rulings both cones' nappes hold, each
/// nappe the one the germ's ruling `g` leaves the apex along. With each
/// axis turned onto that nappe, the rulings are `base ± across·t`
/// ([`geom_brep::cone_cone_apex_meeting`]), so the plane's normal is
/// `base × across`, which cuts each cone in exactly those two rulings: each
/// side's chord is the plane × cone apex lane's straight chord on its
/// own wall, as a parallel cylinder pair's is on its radical plane.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] for a pair that is not two cones, or a
/// normal with no decided length, levered at the germ's reach (the
/// germ's ruling then meets the other cone along a touching).
fn cone_apex_plane<T: Decide>(
    (one_face, one): (FaceKey, &geom::Surface<T>),
    (two_face, two): (FaceKey, &geom::Surface<T>),
    g: Vec3<T::Value>,
    reach: geom_brep::ExtentBall<T>,
    band: Band,
) -> Result<(Point3<T>, UnitVec3<T>), BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let (geom::Surface::Cone(c1), geom::Surface::Cone(c2)) = (one, two) else {
        return Err(desync(
            "a cone pair's apex plane asked of a pair that is not two cones",
        ));
    };
    let (apex, a1, a2) = (c1.apex(), c1.axis(), c2.axis());
    // The germ only picks each axis's nappe: the sign of `a·g`, read
    // on the value channel, where the germ is, as an exact `±1`. Where
    // the sign is undecided (a cone near a half-turn, a wide germ) the
    // axis turns by the hull `[−1, 1]`, as `turned_toward` turns an
    // enclosure holding zero, and the conditioning below escalates.
    let onto = |a: Vec3<T>| match geom_core::SpanLocate::point_value(
        // copysign-mint: owed — the cone apex plane's nappe, the sign of a·g on the value channel;
        // the nominal census not re-asked since it arrived;
        // work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md
        a.map(Real::without_tangent).dot(g).unit_sign(),
    ) {
        Some(s) if s < 0.0 => -a,
        Some(_) => a,
        None => a.turned_toward(Vec3::zero()),
    };
    let (b1, b2) = (onto(a1), onto(a2));
    // Coaxial at the band, the rulings have no plane to span: no frame
    // is read.
    let axes = match geom_brep::ApartAxes::posed(
        GermJoinRead::ApexCoaxial,
        (b1, b2),
        reach.lever_from(apex),
        band,
    )? {
        geom_brep::AxesPose::Apart(axes) => axes,
        geom_brep::AxesPose::Coaxial(_) => {
            return Err(straight_refusal(
                StraightError::NoArm,
                (one_face, one),
                (two_face, two),
            ));
        }
    };
    let m = geom_brep::cone_cone_apex_meeting(axes, (c1.slope(), c2.slope()));
    UnitVec3::levered(
        m.base.cross(m.across),
        GermJoinUnraisedRead::ConeApexPlane,
        band,
        reach.lever_from(apex),
    )
    .map(|n| (apex, n))
    .map_err(|_| desync("two cones' common rulings span no plane through their apex"))
}

/// The Boolean's refusal for a germ pair not proven straight, the pair
/// being the A face `a` and the B face `b` with their surfaces: an
/// escalation refuses as the decision its reading carries
/// ([`StraightError::Escalated`]), which no declaration settles.
pub(super) fn straight_refusal<T: geom_core::Real>(
    e: StraightError,
    a: (FaceKey, &geom::Surface<T>),
    b: (FaceKey, &geom::Surface<T>),
) -> BooleanError {
    match e {
        StraightError::Escalated(why) => why.into(),
        StraightError::Desync(what) => BooleanError::JoinDesync { what },
        StraightError::NoArm => BooleanError::GermFrameUnsupported {
            a_face: a.0,
            a_kind: a.1.kind(),
            b_face: b.0,
            b_kind: b.1.kind(),
        },
    }
}

/// Why [`pair_section_straight_at`] could not prove a pair straight. The keys and
/// bodies live at the call site, so this carries none of them: the
/// dispatch is a statement about the two surfaces, never about the
/// arenas.
#[derive(Clone, Debug)]
pub(super) enum StraightError {
    /// Whether two cones share an apex, and so meet straight, landed in the
    /// sliver band.
    Escalated(geom_core::Escalation<GermJoinRead>),
    /// The classification contradicted the germ that was minted from
    /// it — a lockstep failure, not a frontier.
    Desync(&'static str),
    /// Not straight: the kind pair has no section arm, or an armed pair's
    /// pose has none (the cylinder × sphere node, a pose not
    /// definitely off the axis, or a cylinder pair whose locus is a
    /// space quartic: skew axes, or intersecting axes at unequal radii).
    NoArm,
}

/// [`pair_section_straight_at`] for a pair handed without its faces.
#[cfg(test)]
pub(super) fn pair_section_straight<T: Decide>(
    sa: &geom::Surface<T>,
    sb: &geom::Surface<T>,
    band: Band,
) -> Result<(), StraightError> {
    pair_section_straight_at(sa, sb, band)
}

/// **The loop a germ rides** ([`SectionPick`]), decided where the germ
/// is minted, at its site `site` (the A copy's point), leaving it along
/// `dir`, with its face pair
/// `(face_a, face_b)` and its loci: a germ along an edge rides that
/// edge's own curve ([`germ_locus`]). A germ inside a face of
/// each operand on a pair the operation's section table holds rides the
/// component of the pair's carried section its site has its foot on
/// ([`geom_brep::CarriedSection::site`], [`SectionPick::Component`]),
/// the pair carried here if no germ carried it before. Every other pair
/// rides its section's one loop or one straight line, read at the join.
/// At a joint of the section, where two arc ends are one point
/// ([`geom_brep::SectionJoint`]), it is the end `dir` leaves along.
/// A germ leaving a node names no arc here: the node's own reader
/// takes the arc its direction leaves along.
///
/// # Errors
///
/// The table's refusals of the pair, carried ([`section_unbuilt`]), and
/// the site's reading ([`carried_site_refusal`]), with
/// [`BooleanError::NodeUnbuilt`] for a site at a node of the carried
/// section, which names no arc: an operand's edge through the node.
pub(super) fn germ_branch<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (body_a, face_a): (&Body<T>, FaceKey),
    (body_b, face_b): (&Body<T>, FaceKey),
    (locus_a, locus_b): (super::Locus, super::Locus),
    (site, dir): (Point3<T>, Vec3<T::Value>),
    band: Band,
) -> Result<SectionPick, BooleanError> {
    let kind = |body: &Body<T>, f: FaceKey| keyed_surface(body, f).1.kind();
    match (locus_a.edge(), locus_b.edge()) {
        (Some(_), Some(_)) => return Ok(SectionPick::Only),
        // A germ along an edge of one solid inside the other's face lies
        // on both faces' surfaces, so on their section. A conic edge
        // rides its own plane (the edge-plane lane); a straight one has
        // no plane, and on a pair the join carries it rides the component
        // its site's foot lies on (a parallel pair's seam lying on the
        // other wall is one of the pair's rulings). A plane and a spline
        // wall have no plane lane on either side, a plane holding the
        // edge lying in its plane and a spline wall cut by none, so every
        // edge germ of theirs rides its foot's component. Any other rides
        // its edge's own curve, or refuses where the join reads it.
        (Some(edge), None) | (None, Some(edge)) => {
            let body = if locus_a.edge().is_some() {
                body_a
            } else {
                body_b
            };
            let straight = body
                .edge(edge)
                .and_then(crate::live::EdgeView::certified)
                .ok_or(BooleanError::JoinDesync {
                    what: "an OnEdge germ's edge carries no certified curve",
                })?
                .carrier()
                .as_line()
                .is_some();
            if !(straight || plane_spline(kind(body_a, face_a), kind(body_b, face_b)))
                || !rides_carried(sections, (body_a, face_a), (body_b, face_b))?
                || tangent_along_a_ruling(sections, (body_a, face_a), (body_b, face_b))
            {
                return Ok(SectionPick::Only);
            }
        }
        // A plane × cone pair held off the value carries no component
        // ([`plane_cone_refused`]).
        (None, None) if plane_cone_refused(sections, (body_a, face_a), (body_b, face_b)) => {
            return Ok(SectionPick::Only);
        }
        (None, None) => {}
    }
    if let Some(carried) = sections.carried((body_a, face_a), (body_b, face_b)) {
        let section = carried
            .map_err(|why| faces_section_unbuilt(why, (body_a, face_a), (body_b, face_b)))?;
        let refused = carried_site_refusal(
            (sections, section),
            (body_a, face_a),
            (body_b, face_b),
            band,
        );
        return match section.left(site, dir, band).map_err(refused)? {
            geom_brep::LeftAlong::Arc { foot, .. } => Ok(SectionPick::Component(foot.component)),
            // A germ the sweep mints at a node (an operand's edge through
            // it) names no arc there; the node pass mints the node's own.
            geom_brep::LeftAlong::Node(_) => Err(BooleanError::NodeUnbuilt {
                a_face: face_a,
                b_face: face_b,
                why: super::NodeWhy::GermOnNode,
            }),
        };
    }
    Ok(SectionPick::Only)
}

/// **Whether a pair the table carries is tangent along a ruling a plane
/// lane cuts**: a plane and a wall whose classified section is only
/// tangent rulings, which carry nothing. A germ along a straight edge
/// lying on such a ruling copies its edge and the plane's chord lane
/// takes it ([`KindArm::PlaneWall`]).
fn tangent_along_a_ruling<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    a: (&Body<T>, FaceKey),
    b: (&Body<T>, FaceKey),
) -> bool {
    let kind = |(body, f): (&Body<T>, FaceKey)| keyed_surface(body, f).1.kind();
    if kind_arm(kind(a), kind(b)) == KindArm::None {
        return false;
    }
    let Some(Ok(section)) = sections.held(a, b) else {
        return false;
    };
    section.counted().is_some_and(|listed| {
        !listed.is_empty()
            && listed
                .iter()
                .all(|c| c.carrier.unminted() == Some(geom_brep::NoCarrier::Tangent))
    })
}

/// Whether kinds `a` and `b` are a plane and a spline wall, either way
/// round.
fn plane_spline(a: geom::SurfaceKind, b: geom::SurfaceKind) -> bool {
    use geom::SurfaceKind::{Approx, Nurbs, Plane};
    matches!((a, b), (Plane, Nurbs | Approx) | (Nurbs | Approx, Plane))
}

/// Whether kinds `a` and `b` are a plane and a cone, either way round.
pub(super) fn plane_cone(a: geom::SurfaceKind, b: geom::SurfaceKind) -> bool {
    use geom::SurfaceKind::{Cone, Plane};
    matches!((a, b), (Plane, Cone) | (Cone, Plane))
}

/// **The section a germ rides, carried**, where the germ lies inside a
/// face of at least one operand and rides the carried lane
/// ([`germ_rides_carried`]); `None` otherwise, the germ read on its
/// locus ([`germ_locus`]). A germ along an edge of both solids rides the edges' own
/// curve, and one along a straight edge of one solid, or along any edge
/// of one solid where the pair is a plane and a spline wall, the component
/// its site's foot names ([`germ_branch`]).
///
/// # Errors
///
/// [`section_unbuilt`]: the pair's section refused at the glue door, or
/// it did not carry.
fn germ_section<'r, T: crate::props::AtRestPolicy>(
    red: &'r BooleanReduction<T>,
    germ: &HalfGerm<T>,
) -> Result<Option<&'r geom_brep::CarriedSection<T>>, BooleanError> {
    let faces = ((&red.a, germ.a_face), (&red.b, germ.b_face));
    if !germ_rides_carried(&red.sections, faces.0, faces.1, germ)? {
        return Ok(None);
    }
    match red.sections.carried(faces.0, faces.1) {
        None => Ok(None),
        Some(Ok(section)) => Ok(Some(section)),
        Some(Err(why)) => Err(faces_section_unbuilt(why, faces.0, faces.1)),
    }
}

/// **Each carried component's seat**, by the pair's surfaces and the
/// component: the least foot parameter of any site on it, a site at a
/// node standing at the arc's end there, every site being an end of a
/// segment (the matcher consumes every germ). A
/// function of the section and its sites alone, so the component is
/// opened at the same site whatever order the segments are joined in.
///
/// # Errors
///
/// [`section_unbuilt`] and the site's reading ([`site_refusal`]); a
/// desync where a carried segment's germ pair holds no section, or an
/// end of it lies on another component than its germ's branch names.
fn carried_seats<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    open: &[OpenRecord<T>],
    segments: &[SectionSegment<T>],
    pairs: &[SegmentPair<T>],
    band: Band,
) -> Result<
    BTreeMap<
        (
            crate::geometry::SurfaceKey,
            crate::geometry::SurfaceKey,
            usize,
        ),
        T,
    >,
    BooleanError,
> {
    let desync = |what| BooleanError::JoinDesync { what };
    let mut seats = BTreeMap::new();
    for (seg, pair) in segments.iter().zip(pairs) {
        let Some(k) = pair.carried else {
            continue;
        };
        let section = germ_section(red, &seg.germ)?.ok_or_else(unheld_section)?;
        for (r, slot) in seg.ends {
            // The germ at this end: the segment's own germ is its entry
            // end's, and an end at a node is read by the ray its own germ
            // leaves the node along.
            let here = &open[r].a[slot].0;
            let site = red
                .a
                .half_edge_start_point(here.he)
                .ok_or(desync("germ site has no point"))?;
            let left = section.left(site, here.dir, band).map_err(site_refusal)?;
            let t = match left {
                geom_brep::LeftAlong::Arc { foot, .. } if foot.component == k => foot.t,
                geom_brep::LeftAlong::Arc { .. } => {
                    return Err(desync(
                        "a carried segment's site lies on another component than its germ's \
                         branch names",
                    ));
                }
                // A site at a node stands at its arc's end there.
                geom_brep::LeftAlong::Node(n) => {
                    match section.end_at(k, n, section.ray_along(n, here.dir)) {
                        Ok(geom_brep::ArcPlace::AtEnd { t, .. }) => t,
                        Ok(geom_brep::ArcPlace::At(_)) => {
                            return Err(desync("a site at a node read off its arc's end"));
                        }
                        Err(e) => return Err(site_refusal(e)),
                    }
                }
            };
            seats
                .entry((pair.a.0, pair.b.0, k))
                .and_modify(|seat: &mut T| *seat = seat.min(t))
                .or_insert(t);
        }
    }
    Ok(seats)
}

/// A carried segment whose germ pair the section table holds no section
/// for: the dispatch read one ([`SegmentPair::read`]), so a desync.
fn unheld_section() -> BooleanError {
    BooleanError::JoinDesync {
        what: "a carried segment's germ pair holds no section",
    }
}

/// **A carried component as a chord reads it**: seated, with its
/// section's scale and nodes.
struct SeatedCarried<T: geom_core::Real> {
    component: geom_brep::CarriedComponent<T>,
    lever: geom_core::Lever<T>,
    nodes: Vec<geom_brep::SectionNode<T>>,
    /// The joints its start and its end stand at.
    joints: geom_brep::EndJoints<T>,
}

/// **Component `k` of `germ`'s carried section, seated** at its seat
/// parameter `at` ([`carried_seats`],
/// [`super::section_table::SectionTable::seated`]), the section's scale
/// and its nodes.
///
/// # Errors
///
/// [`section_unbuilt`] for a section that did not carry or a component
/// that did not seat; a desync where the germ's pair holds no section.
fn carried_component<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    germ: &HalfGerm<T>,
    (k, at): (usize, T),
) -> Result<SeatedCarried<T>, BooleanError> {
    let section = germ_section(red, germ)?.ok_or_else(unheld_section)?;
    let faces = ((&red.a, germ.a_face), (&red.b, germ.b_face));
    match red.sections.seated(faces.0, faces.1, k, at) {
        None => Err(unheld_section()),
        Some(Ok(component)) => Ok(SeatedCarried {
            component: component.clone(),
            lever: section.lever(),
            nodes: section.nodes().to_vec(),
            joints: section.joints_of(k),
        }),
        Some(Err(why)) => Err(faces_section_unbuilt(why, faces.0, faces.1)),
    }
}

/// The Boolean's refusal of a germ pair's section, the pair being A's
/// face and B's with their kinds: an escalation refuses as the decision
/// it carries, a desync between the march, the classification and a
/// site as the join's desync, an open conic the carry refused as
/// [`BooleanError::GermSectionOpenConic`], and the rest as
/// [`BooleanError::GermSectionUnbuilt`].
pub(super) fn section_unbuilt(
    why: super::section_table::Uncarried<'_>,
    (a_face, a_kind): (FaceKey, geom::SurfaceKind),
    (b_face, b_kind): (FaceKey, geom::SurfaceKind),
) -> BooleanError {
    use super::section_table::Uncarried;
    use geom_brep::{CarryError, SectionError};
    let unbuilt = |why| BooleanError::GermSectionUnbuilt {
        a_face,
        a_kind,
        b_face,
        b_kind,
        why,
    };
    match why {
        // The cylinder pose's parallelism is the axes' own decision, with its
        // lever a turn; no declaration settles either.
        Uncarried::Section(SectionError::Escalated(margin)) => {
            AskedReading::of_section(margin).raise()
        }
        Uncarried::Carry(CarryError::Escalated(margin)) => {
            AskedReading::of_section_carry(margin).raise()
        }
        Uncarried::Section(e) => unbuilt(SectionUnbuilt::Refused(e.clone())),
        Uncarried::Carry(CarryError::Desync(what)) => BooleanError::JoinDesync { what },
        Uncarried::Carry(CarryError::Refused(refusal)) => {
            // A plane×cone section's parabola or hyperbola, listed with no
            // arc or with one that did not mint over the region.
            let open = match refusal {
                geom_brep::CarryRefusal::Unminted(why) => why.open_conic(),
                geom_brep::CarryRefusal::OpenArc { conic, .. } => Some(*conic),
                _ => None,
            };
            if let Some(conic) = open {
                return BooleanError::GermSectionOpenConic {
                    a_face,
                    a_kind,
                    b_face,
                    b_kind,
                    conic,
                };
            }
            unbuilt(SectionUnbuilt::Carry(refusal.clone()))
        }
        Uncarried::Component => BooleanError::JoinDesync {
            what: "a germ's branch names a component its carried section does not have",
        },
    }
}

/// **Whether A's face `a` and B's `b` are a cylinder pair the join reads
/// on its section value**, the table's carried components: two walls,
/// held by the table on the cylinder pose.
///
/// # Errors
///
/// The pair's section refused at the glue door ([`faces_section_unbuilt`]);
/// a desync for a cylinder pair the table does not hold, since the table
/// holds every pair of overlapping faces the join meets.
pub(super) fn cylinder_read<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    a: (&Body<T>, FaceKey),
    b: (&Body<T>, FaceKey),
) -> Result<bool, BooleanError> {
    let wall = |(body, f): (&Body<T>, FaceKey)| {
        matches!(
            keyed_surface(body, f).1,
            geom::Surface::Cylinder { .. } | geom::Surface::EllipticCylinder { .. }
        )
    };
    if !(wall(a) && wall(b)) {
        return Ok(false);
    }
    let section = match sections.held(a, b) {
        Some(Ok(section)) => section,
        Some(Err(e)) => {
            return Err(faces_section_unbuilt(
                super::section_table::Uncarried::Section(e),
                a,
                b,
            ));
        }
        None => {
            return Err(BooleanError::JoinDesync {
                what: "a cylinder face pair the join meets is not held by the section table",
            });
        }
    };
    match section.pose() {
        geom_brep::PairPose::CylinderCylinder(_) => Ok(true),
        _ => Err(BooleanError::JoinDesync {
            what: "two cylinder faces' section holds another pose",
        }),
    }
}

/// **Whether a germ rides the carried lane**: a germ inside a face of
/// each operand where its pair does ([`rides_carried`]); one along an
/// edge of one solid where its mint named a component of the pair's
/// section ([`germ_branch`], which read the pair the same way); one along
/// an edge of both solids never.
pub(super) fn germ_rides_carried<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    a: (&Body<T>, FaceKey),
    b: (&Body<T>, FaceKey),
    germ: &HalfGerm<T>,
) -> Result<bool, BooleanError> {
    match (germ.a_locus.edge(), germ.b_locus.edge()) {
        (None, None) => rides_carried(sections, a, b),
        (Some(_), None) | (None, Some(_)) => Ok(matches!(germ.branch, SectionPick::Component(_))),
        (Some(_), Some(_)) => Ok(false),
    }
}

/// **Whether the join reads the pair from its carried components**, the
/// one home of the fact: a pair the table holds rides the carried lane
/// by its pose, every pose of it, the cylinder pair's read on its value
/// ([`cylinder_read`]). The match names
/// every pose, so a pose added to the value decides here before any of
/// its components rides. A held refusal rides too: the join reads it
/// where it carries the pair ([`faces_section_unbuilt`]).
fn rides_carried<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    a: (&Body<T>, FaceKey),
    b: (&Body<T>, FaceKey),
) -> Result<bool, BooleanError> {
    use geom_brep::PairPose as P;
    if cylinder_read(sections, a, b)? {
        return Ok(true);
    }
    Ok(match sections.held(a, b) {
        None => false,
        // A plane × cone pair whose reading refused rides the plane wall
        // lane, which refuses it naming that reading ([`plane_cone_refused`]).
        Some(Err(_)) => !plane_cone_refused(sections, a, b),
        Some(Ok(section)) => match section.pose() {
            P::CylinderSphere(_)
            | P::SphereTorus(_)
            | P::CylinderTorus(_)
            | P::TorusTorus(_)
            | P::ConeTorus(_)
            | P::ConeCylinder(_)
            | P::ConeCone(_)
            | P::ConeSphere(_)
            | P::PlaneTorus(_)
            | P::SplineImplicit(_)
            | P::SplinePair(_)
            | P::PlaneSphere(_)
            | P::PlaneSpheroid(_)
            | P::SphereSphere(_)
            | P::PlaneCylinder(_)
            | P::PlaneElliptic(_)
            | P::EllipticMarched(_)
            // Held on the value whatever it reads ([`plane_cone_refused`]).
            | P::PlaneCone(_)
            // A cone pair the value reads elsewhere, listed through its
            // door.
            | P::Door(_) => true,
            P::CylinderCylinder(_) => {
                return Err(BooleanError::JoinDesync {
                    what: "a cylinder pair's pose read past its cylinder reading",
                });
            }
        },
    })
}

/// **Whether the table holds the plane × cone pair `a`, `b` as a
/// refusal**: its reading refused, so it is held off the value. No germ of such a pair rides a carried
/// component ([`rides_carried`], [`germ_branch`]); a germ inside both
/// faces is refused as that reading was ([`face_pair_straight`]). Any
/// other reading is held on the value, a parabola's or a hyperbola's arc
/// over the region included. The pair is read over the region its own
/// faces can share (C3, `glue::section_door`), so a frustum's apex, which
/// no face reaches, does not stand in it: the line pair through such an
/// apex is held on the value and rides it, and the pair is read once.
///
/// `false` for a pair the table does not hold, and for any other pair.
fn plane_cone_refused<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    a: (&Body<T>, FaceKey),
    b: (&Body<T>, FaceKey),
) -> bool {
    plane_and_cone(a, b) && matches!(sections.held(a, b), Some(Err(_)))
}

/// **Whether faces `a` and `b` are a plane and a cone** ([`plane_cone`]):
/// asked before their section where only such a pair's is read.
pub(super) fn plane_and_cone<T: geom_core::Real>(
    a: (&Body<T>, FaceKey),
    b: (&Body<T>, FaceKey),
) -> bool {
    let kind = |(body, f): (&Body<T>, FaceKey)| keyed_surface(body, f).1.kind();
    plane_cone(kind(a), kind(b))
}

/// [`section_unbuilt`] on the faces `fa` of `a` and `fb` of `b`.
pub(super) fn faces_section_unbuilt<T: geom_core::Real>(
    why: super::section_table::Uncarried<'_>,
    (a, fa): (&Body<T>, FaceKey),
    (b, fb): (&Body<T>, FaceKey),
) -> BooleanError {
    let kind = |body: &Body<T>, f| keyed_surface(body, f).1.kind();
    section_unbuilt(why, (fa, kind(a, fa)), (fb, kind(b, fb)))
}

/// A site's reading against its section: an escalation as the section
/// undecided, a site on no component a desync, a spline component's walk
/// that could not run as the join's ([`JoinError::SectionUnwalked`]).
/// The Boolean's own sort, not the join's (`From<(FaceKey, SiteRefusal)>`
/// for [`JoinError`]): a site the Boolean reads in band is its section's
/// coincidence decision, with that decision's recourse, where the join's
/// is the division's. A germ's branch reads one escalation as the join's
/// instead, a site in band of a stood-in circle
/// ([`carried_site_refusal`]).
pub(super) fn site_refusal(e: geom_brep::SiteRefusal) -> BooleanError {
    match e {
        geom_brep::SiteRefusal::Escalated(margin) => AskedReading::of_section_site(&margin).raise(),
        geom_brep::SiteRefusal::Desync(what) => BooleanError::JoinDesync { what },
        geom_brep::SiteRefusal::Unwalked(why) => JoinError::SectionUnwalked(why).into(),
    }
}

/// **The plane's face of a pair whose door stood a circle in for its
/// section**: the plane read square to the cylinder's axis, its section
/// the axis-normal circle ([`geom_brep::PlaneCylinderSection::Rim`]), the
/// plane cutting an elliptic cylinder in an ellipse read round
/// ([`geom_brep::PlaneEllipticSection::Circle`]), or the plane
/// square to the torus's, its section the concentric circles
/// ([`geom_brep::PlaneTorusSection::ConcentricCircles`]). `None` for
/// every other pair. The one list of the stood-in circles a
/// site is read against.
fn stood_in_circle_plane<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (body_a, face_a): (&Body<T>, FaceKey),
    (body_b, face_b): (&Body<T>, FaceKey),
) -> Option<FaceKey> {
    let Some(Ok(section)) = sections.held((body_a, face_a), (body_b, face_b)) else {
        return None;
    };
    match section.pose() {
        geom_brep::PairPose::PlaneCylinder(pose)
            if matches!(pose.section(), geom_brep::PlaneCylinderSection::Rim(_)) =>
        {
            Some(
                if keyed_surface(body_a, face_a).1.kind() == geom::SurfaceKind::Plane {
                    face_a
                } else {
                    face_b
                },
            )
        }
        geom_brep::PairPose::PlaneElliptic(pose)
            if matches!(pose.section(), geom_brep::PlaneEllipticSection::Circle(_)) =>
        {
            Some(
                if keyed_surface(body_a, face_a).1.kind() == geom::SurfaceKind::Plane {
                    face_a
                } else {
                    face_b
                },
            )
        }
        geom_brep::PairPose::PlaneTorus(pose)
            if matches!(
                pose.closed_form(),
                Ok(geom_brep::PlaneTorusSection::ConcentricCircles { .. })
            ) =>
        {
            Some(
                if keyed_surface(body_a, face_a).1.kind() == geom::SurfaceKind::Plane {
                    face_a
                } else {
                    face_b
                },
            )
        }
        _ => None,
    }
}

/// **[`site_refusal`] on `section`, the carried section of `a`'s face and
/// `b`'s**, but for a site whose gap off a stood-in circle
/// ([`stood_in_circle_plane`]) reads in band
/// ([`geom_brep::SiteQuestion::CarrierGap`]): the circle
/// misses the section by the plane's tilt off square, which the door read
/// in its zero band, added to the site's own offset from the plane. Where
/// that miss is the input's by the test a section's pin is read by
/// ([`crate::chord_join::input_miss`], at the circle's resolution over
/// its span), it is the join's reading of a section end on a stood-in
/// circle ([`JoinError::SectionEndEscalated`],
/// [`crate::chord_join::SectionEndReading::SquareToAxis`], with its
/// lever), named on the plane's face. The pair's pose is read only on
/// that refusal.
///
/// Only a germ's branch ([`germ_branch`]) reads sites through this: a
/// carried segment's seat and a germ's foot re-read the site its branch
/// read when the germ was minted, at the same band, so a site in band of
/// a stood-in circle has refused there first, and they keep
/// [`site_refusal`].
pub(super) fn carried_site_refusal<'s, T: crate::props::AtRestPolicy>(
    (sections, section): (
        &'s super::section_table::SectionTable<T>,
        &'s geom_brep::CarriedSection<T>,
    ),
    (body_a, face_a): (&'s Body<T>, FaceKey),
    (body_b, face_b): (&'s Body<T>, FaceKey),
    band: Band,
) -> impl Fn(geom_brep::SiteRefusal) -> BooleanError + 's {
    move |e| match e {
        geom_brep::SiteRefusal::Escalated(margin)
            if margin.about() == geom_brep::SiteQuestion::CarrierGap =>
        {
            let resolution = section.components().iter().try_fold(T::zero(), |rho, c| {
                // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
                geom_brep::carrier_resolution::resolution(c.carrier(), c.span().0, c.span().1)
                    .map(|r| rho.max(r))
            });
            match (
                stood_in_circle_plane(sections, (body_a, face_a), (body_b, face_b)),
                resolution.and_then(|rho| crate::chord_join::input_miss(&margin, rho, band)),
            ) {
                (Some(face), Some(Ok(()))) => JoinError::SectionEndEscalated {
                    face,
                    reading: crate::chord_join::SectionEndReading::SquareToAxis,
                    diag: margin.reading(),
                }
                .into(),
                _ => AskedReading::of_section_site(&margin).raise(),
            }
        }
        e => site_refusal(e),
    }
}

/// **The pair-general straightness dispatch**, keyed on the germ
/// pair's two surface KINDS and nothing else — no bodies, no keys, so
/// a lane widening the dispatch adds an arm here and every consumer
/// inherits it.
///
/// `Ok` means the locus is STRAIGHT and is only ever returned by an arm
/// that PROVED it: the plane×plane pair (a line by construction) and two
/// cones through one apex (rulings through it). A kind pair with no arm
/// is [`StraightError::NoArm`] — never `Ok`, because the caller reads `Ok`
/// as "run the straight-chord facing test" and would mint a wrong chord
/// from it. No curved pair is read here: every curved pair the
/// section value builds is read by its section's components, and
/// reaches this dispatch only as a desync ([`conic_section_straight_at`]).
pub(super) fn pair_section_straight_at<T: Decide>(
    sa: &geom::Surface<T>,
    sb: &geom::Surface<T>,
    band: Band,
) -> Result<(), StraightError> {
    use geom::Surface as Sf;
    match (sa, sb) {
        // Two cones through one apex: both forms are homogeneous about it,
        // so they meet in rulings through it, straight
        // (`fan::cones_share_apex`).
        (Sf::Cone(one), Sf::Cone(two))
            if super::fan::cones_share_apex(
                GermJoinRead::ConesShareApex,
                one.apex(),
                two.apex(),
                band,
            )
            .map_err(StraightError::Escalated)? =>
        {
            Ok(())
        }
        _ => conic_section_straight_at(sa, sb),
    }
}

/// [`pair_section_straight_at`]'s other straight pair: plane×plane, a line
/// by construction. The pairs the section value builds (the conic pairs
/// among them) are not read here: the operation's section table holds them,
/// and their germs match by foot parameter on the section's components
/// ([`along_facing`]). So are the cone pairs the value reads elsewhere
/// and lists through their door (a sphere or a torus on a cone's axis, two
/// cones of one aperture on parallel axes,
/// [`geom_brep::ClosedDoor::on_the_value`]): the table holds them, their
/// section or its refusal, so no germ of theirs reaches this dispatch; two
/// cones through one apex take their rulings' plane before it.
fn conic_section_straight_at<T: Decide>(
    sa: &geom::Surface<T>,
    sb: &geom::Surface<T>,
) -> Result<(), StraightError> {
    if geom_brep::pair_section::serves(sa.kind(), sb.kind()) {
        return Err(StraightError::Desync(
            "a pair the section value builds is read by its section's components, not as straight",
        ));
    }
    match (sa, sb) {
        // The ONE structurally straight pair: a plane×plane section is
        // a line, so "straight" is a proof here rather than a default.
        (geom::Surface::Plane { .. }, geom::Surface::Plane { .. }) => Ok(()),
        _ => Err(StraightError::NoArm),
    }
}

#[cfg(test)]
pub(super) fn germs_face_each_other<T: Decide>(
    g1: &HalfGerm<T>,
    g2: &HalfGerm<T>,
    p1: geom_core::Point3<T>,
    p2: geom_core::Point3<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    Ok(!matches!(
        straight_facing(g1, g2, p1, p2, band)?,
        Faced::Apart
    ))
}

/// How two germs face each other ([`straight_facing`], [`along_facing`],
/// [`ends_facing`]).
enum Faced<T: geom_core::Real> {
    /// They do not.
    Apart,
    /// They do, along a straight germ line: how far `g2`'s foot is from
    /// `g1`'s site along it.
    Line(OnLine<T>),
    /// They do, along a component of the section the table holds: how
    /// far `g2`'s foot is from `g1`'s.
    Along(Along<T>),
    /// They do, from the two ends of one edge ([`ends_facing`]): `g2`'s
    /// site.
    End(Point3<T>),
}

/// **Where `germ`, at its site `p`, stands on its carried section and
/// which way it leaves along it** ([`along_facing`]'s reading of one
/// germ): its foot on the component its branch names, and whether it
/// heads along the carrier's tangent there (`GermJoinRead::FootHeading`),
/// read once for the operation
/// ([`super::section_table::SectionTable::germ_foot`]).
///
/// # Errors
///
/// A site's escalation or desync; a germ with no heading along its
/// component, a desync.
pub(super) fn carried_foot<T: crate::props::AtRestPolicy>(
    (table, a, b): (&super::section_table::SectionTable<T>, &Body<T>, &Body<T>),
    section: &geom_brep::CarriedSection<T>,
    (germ, p): (&HalfGerm<T>, Point3<T>),
    band: Band,
) -> Result<(geom_brep::SiteFoot<T>, bool), BooleanError> {
    use super::section_table::{FootLane, FootRefusal, GermFoot};
    let desync = |what| BooleanError::JoinDesync { what };
    let read = |germ: &HalfGerm<T>, p| -> Result<GermFoot<T>, FootRefusal> {
        let left = section.left(p, germ.dir, band).map_err(FootRefusal::Site)?;
        let (foot, up) = match left {
            geom_brep::LeftAlong::Arc { foot, up } => (foot, up),
            // A germ at a node was minted from its arc's end there, which
            // fixes its foot and the way it leaves.
            geom_brep::LeftAlong::Node(n) => {
                let SectionPick::Component(k) = germ.branch else {
                    return Err(FootRefusal::Desync(
                        "a germ at a node names no arc of its section",
                    ));
                };
                return match section
                    .end_at(k, n, section.ray_along(n, germ.dir))
                    .map_err(FootRefusal::Site)?
                {
                    geom_brep::ArcPlace::AtEnd { t, end } => Ok(GermFoot {
                        foot: geom_brep::SiteFoot {
                            component: k,
                            t,
                            tangent: section.components()[k].carrier().ders1(t).1,
                        },
                        up: end == geom_brep::SpanEnd::Start,
                    }),
                    geom_brep::ArcPlace::At(_) => Err(FootRefusal::Desync(
                        "a site at a node read off its arc's end",
                    )),
                };
            }
        };
        if germ.branch != SectionPick::Component(foot.component) {
            return Err(FootRefusal::Desync(
                "a germ's site has its foot on another component than its branch names",
            ));
        }
        if let Some(up) = up {
            return Ok(GermFoot { foot, up });
        }
        match section.heading(GermJoinRead::FootHeading, &foot, germ.dir, band) {
            Ok(Sign::Positive) => Ok(GermFoot { foot, up: true }),
            Ok(Sign::Negative) => Ok(GermFoot { foot, up: false }),
            Ok(Sign::Zero) => Err(FootRefusal::Desync(
                "a germ leaves its site across its section's component, not along it",
            )),
            Err(undecided) => Err(FootRefusal::Heading(undecided)),
        }
    };
    let foot = |germ: &HalfGerm<T>, p: Point3<T>| {
        table
            .germ_foot(
                (Operand::A, germ.he),
                (a, germ.a_face),
                (b, germ.b_face),
                (FootLane::Carried, || read(germ, p)),
            )
            .map(|g| (g.foot, g.up))
            .map_err(|e| match e {
                FootRefusal::Site(e) => site_refusal(e),
                FootRefusal::Heading(undecided) => undecided.into(),
                FootRefusal::Desync(what) => desync(what),
            })
    };
    foot(germ, p)
}

/// **Whether two germs face each other along their section's
/// component** ([`super::section_table`]), each a germ and its site:
/// each site's foot on the component it lies on
/// ([`geom_brep::CarriedSection::site`]; a germ at a node stands at the
/// end of the arc its branch names, leaving along it), read here at the germ's
/// half-edge's start, which must name the component its germ's branch
/// was minted from (at the mint's own reading of the site,
/// [`germ_branch`]); and the direction each germ leaves along
/// its component, decided on the germ's direction against the carrier's
/// tangent there (`GermJoinRead::FootHeading`, the cosine levered by the
/// section's own scale, [`geom_brep::CarriedSection::lever`]). Each
/// germ's foot and heading are its own, read once for the operation
/// ([`super::section_table::SectionTable::germ_foot`]); both germs are
/// A's halves, the B halves at their slots being mirror checks
/// ([`partners`]). Two germs whose branches name different
/// components (each its site's foot's, [`germ_branch`]), or leaving the
/// same way, never face. A closed component is travelled round; on an
/// open one the partner's foot must lie ahead. `Along` carries the
/// carrier's parameter from `g1`'s foot to `g2`'s, the way `g1` leaves.
///
/// # Errors
///
/// A site's escalation or desync; a germ with no heading along its
/// component, a desync.
fn along_facing<T: crate::props::AtRestPolicy>(
    (table, a, b): (&super::section_table::SectionTable<T>, &Body<T>, &Body<T>),
    section: &geom_brep::CarriedSection<T>,
    (g1, p1): (&HalfGerm<T>, Point3<T>),
    (g2, p2): (&HalfGerm<T>, Point3<T>),
    band: Band,
) -> Result<Faced<T>, BooleanError> {
    if g1.branch != g2.branch {
        return Ok(Faced::Apart);
    }
    let foot = |germ: &HalfGerm<T>, p| carried_foot((table, a, b), section, (germ, p), band);
    let ((f1, up1), (f2, up2)) = (foot(g1, p1)?, foot(g2, p2)?);
    if up1 == up2 {
        return Ok(Faced::Apart);
    }
    foot_travel(
        &section.components()[f1.component],
        ((f1.t, up1), (f2.t, p2)),
        band,
    )
}

/// **How far along `component` the foot `t2` of the site `p2` lies from
/// the foot `t1` of a germ leaving it `up`** (toward rising parameter, or
/// not), two germs leaving opposite ways ([`along_facing`]): the
/// carrier's parameter travelled, decided on the travel metered at a floor on the carrier's speed between the feet
/// (`GermJoinRead::FootAhead`). A closed component is travelled round; on
/// an open one the partner's foot must lie ahead, or they are apart.
///
/// # Errors
///
/// The speed's or the travel's escalation; two distinct sites at one
/// foot, a desync.
fn foot_travel<T: Decide>(
    component: &geom_brep::CarriedComponent<T>,
    ((t1, up), (t2, p2)): ((T, bool), (T, Point3<T>)),
    band: Band,
) -> Result<Faced<T>, BooleanError> {
    let (lo, hi) = component.span();
    let speed = FootSpeed::of(component.carrier(), component.span(), band)?;
    let forward = if up { t2 - t1 } else { t1 - t2 };
    let ahead = Margin::metered(forward, speed.between(t1, t2));
    let travel = match decide(GermJoinRead::FootAhead, ahead, band)? {
        Sign::Positive => forward,
        Sign::Negative if component.closed() => forward + (hi - lo),
        Sign::Negative => return Ok(Faced::Apart),
        Sign::Zero => {
            return Err(BooleanError::JoinDesync {
                what: "two distinct sites have one foot on their carrier",
            });
        }
    };
    Ok(Faced::Along(Along {
        travel,
        at: if up { t1 + travel } else { t1 - travel },
        speed,
        site: p2,
    }))
}

/// **Where a germ along a conic edge, at its site `p`, stands on the
/// edge's closed conic and which way it leaves along it**
/// (a one-site record's reading of each of its germs):
/// its site's foot on the conic ([`geom_brep::CarriedComponent::reads`],
/// the closed form's certified orthogonal foot), and whether it heads
/// along the carrier's derivative there, toward rising parameter
/// (`GermJoinRead::EdgeHeading`: the germ's unit direction against the
/// derivative, the cosine metered by the carrier's speed at the foot, in
/// metres per unit of parameter). Read once for the operation on the
/// edge lane ([`super::section_table::SectionTable::germ_foot`],
/// [`super::section_table::FootLane::Edge`]: the edge's carrier is the
/// one curve the germ is read on, and the foot's `component` index is
/// never read).
///
/// # Errors
///
/// The foot's escalation, as a join coincidence; a site off the conic,
/// a germ heading across it, or a foot the carried lane read for the
/// germ, a desync.
fn edge_foot<T: crate::props::AtRestPolicy>(
    (table, a, b): (&super::section_table::SectionTable<T>, &Body<T>, &Body<T>),
    edge: &EdgeLoop<T>,
    (germ, p): (&HalfGerm<T>, Point3<T>),
    band: Band,
) -> Result<(T, bool), BooleanError> {
    use super::section_table::{FootLane, FootRefusal};
    table
        .germ_foot(
            (Operand::A, germ.he),
            (a, germ.a_face),
            (b, germ.b_face),
            (FootLane::Edge, || {
                edge_foot_of(&edge.carrier, (germ.dir, p), band)
            }),
        )
        .map(|g| (g.foot.t, g.up))
        .map_err(|e| match e {
            FootRefusal::Site(geom_brep::SiteRefusal::Desync(what)) | FootRefusal::Desync(what) => {
                BooleanError::JoinDesync { what }
            }
            FootRefusal::Site(geom_brep::SiteRefusal::Unwalked(why)) => {
                JoinError::SectionUnwalked(why).into()
            }
            FootRefusal::Site(geom_brep::SiteRefusal::Escalated(margin)) => join_escalate(margin),
            FootRefusal::Heading(undecided) => undecided.into(),
        })
}

/// [`edge_foot`]'s reading, of a germ leaving `p` along `dir`.
fn edge_foot_of<T: crate::props::AtRestPolicy>(
    carrier: &geom_brep::CarriedComponent<T>,
    (dir, p): (Vec3<T::Value>, Point3<T>),
    band: Band,
) -> Result<super::section_table::GermFoot<T>, super::section_table::FootRefusal> {
    use super::section_table::{FootRefusal, GermFoot};
    let Some(t) = carrier.reads(p, band).map_err(FootRefusal::Site)? else {
        return Err(FootRefusal::Desync(
            "a germ along a conic edge stands off the edge's carrier",
        ));
    };
    let tangent = carrier.carrier().ders1(t).1;
    let heading = Margin::of(dir.dot(tangent.map(Real::without_tangent)));
    let up = match decide(GermJoinRead::EdgeHeading, heading, band) {
        Ok(Sign::Positive) => true,
        Ok(Sign::Negative) => false,
        Ok(Sign::Zero) => {
            return Err(FootRefusal::Desync(
                "a germ leaves its site across its edge's conic, not along it",
            ));
        }
        Err(undecided) => return Err(FootRefusal::Heading(undecided)),
    };
    Ok(GermFoot {
        foot: geom_brep::SiteFoot {
            component: 0,
            t,
            tangent,
        },
        up,
    })
}

/// **Mutual germ facing along a straight germ line**: the chord test,
/// both dirs definitely pointing at each other along the chord (Zero =
/// definite non-facing; in-band escalates in `decide`), on one branch of
/// the section: two germs whose branches differ (decided where each germ
/// was minted, [`germ_branch`]) never face. `Line` carries `g2`'s foot
/// on `g1`'s line, the chord against `g1`'s unit direction, which the
/// test decided positive. A conic locus never reaches it: the chord test
/// is structurally degenerate there (a semicircle arc leaves BOTH sites
/// exactly perpendicular to the chord), and the germs face by foot
/// parameter along the conic instead ([`along_facing`]).
fn straight_facing<T: Decide>(
    g1: &HalfGerm<T>,
    g2: &HalfGerm<T>,
    p1: geom_core::Point3<T>,
    p2: geom_core::Point3<T>,
    band: Band,
) -> Result<Faced<T>, BooleanError> {
    if g1.branch != g2.branch {
        return Ok(Faced::Apart);
    }
    let chord = (p2 - p1).map(Real::without_tangent);
    // Facing margins in METRES: unit germ dir · chord = cos ×
    // separation.
    let f1 = g1.dir.dot(chord);
    let f2 = g2.dir.dot(-chord);
    let faces = decide(GermJoinRead::Facing, Margin::of(f1), band)? == Sign::Positive
        && decide(GermJoinRead::Facing, Margin::of(f2), band)? == Sign::Positive;
    Ok(if faces {
        Faced::Line(OnLine {
            travel: g1.dir.dot((p2 - p1).map(Real::without_tangent)),
            site: p2,
        })
    } else {
        Faced::Apart
    })
}

type LooseMap = SecondaryMap<HalfEdgeKey, Option<HalfEdgeKey>>;

/// Still-unused null-edge halves, each mapped to its geometric MATCH
/// PARTNER's half in the same solid: the nearest loose germ along its
/// line ([`along_sign`]) that is its partner by [`partners`] —
/// [`find_match`]'s own criterion,
/// static in the germ geometry, which [`capture_rank`] reads to rank
/// what a chord arc captures. Germ meta is shared between the solids,
/// so the (record, slot) partner relation is computed once (A-clone
/// points — coincident copies) and translated per solid. A one-site
/// loop's two halves, which [`partners`] never pairs (they are one
/// record's), are each other's: its segment ([`one_site_segments`])
/// runs from one round the loop to the other. A loose half with no
/// partner maps to `None` (conservatively separated wherever captured).
fn loose_partners<T: crate::props::AtRestPolicy>(
    open: &[OpenRecord<T>],
    segments: &[SectionSegment<T>],
    red: &BooleanReduction<T>,
    sa: &Sides,
    sb: &Sides,
    band: Band,
) -> Result<(LooseMap, LooseMap), BooleanError> {
    let loose: Vec<(usize, usize)> = open
        .iter()
        .enumerate()
        .flat_map(|(i, r)| (0..2).filter(move |&s| !r.a[s].1).map(move |s| (i, s)))
        .collect();
    let mut a_map: LooseMap = SecondaryMap::new();
    let mut b_map: LooseMap = SecondaryMap::new();
    for &(i, s) in &loose {
        let mut cands = Vec::new();
        for &(j, t) in &loose {
            // Across records, the matcher's own criterion ([`partners`]):
            // the separation constraint must see the pairs the matcher
            // will take, or roles get walled off wrongly.
            let Some(reach) = partners(open, red, sa, sb, (i, s), (j, t), band)? else {
                continue;
            };
            cands.push((reach, (j, t)));
        }
        // Free of nothing: no proof yet says a tie between two partners
        // leaves the separation unchanged.
        let sign = |c, b| along_sign(c, b, band);
        let best = nearest_of(cands, sign)?;
        let partner = best.map(|(_, jt)| jt);
        a_map.insert(open[i].a[s].0.he, partner.map(|(j, t)| open[j].a[t].0.he));
        b_map.insert(open[i].b[s].0.he, partner.map(|(j, t)| open[j].b[t].0.he));
    }
    for seg in segments {
        let [(r, s), (q, t)] = seg.ends;
        // Defence in depth, unreachable in effect: a one-site record's
        // two slots are consumed together and `bool_connect` cuts it at
        // once, so a consumed pair's halves are keys no live loop holds.
        // The guard keeps the map's domain to unused halves.
        if r != q || open[r].a[s].1 {
            continue;
        }
        for (map, side) in [(&mut a_map, &open[r].a), (&mut b_map, &open[r].b)] {
            map.insert(side[s].0.he, Some(side[t].0.he));
            map.insert(side[t].0.he, Some(side[s].0.he));
        }
    }
    Ok((a_map, b_map))
}

/// Chooses the join role order for one solid (the enforced
/// discipline; module docs for the derivation). The three lanes:
///
/// - **Different loops** (the mekr lane): a pure loop merge — role
///   order is orientation-neutral; keep the given order. Loops of two
///   faces take this lane too, and what runs on the plan's face
///   refuses them ([`JoinPlan::of`]).
/// - **Same loop, the face's OUTER**: the split partitions real
///   boundary between two faces; either partition names the same two
///   directed cycles (role order moves only face identity), so the
///   order is chosen by what the first chord's mef run `[h1 .. h2]`
///   captures of the still-loose halves alone ([`best_arc`]). Both arcs
///   separating a pair is a loud desync.
/// - **Same loop, a RING of its face** (the closed seam-ring lane —
///   pierce-ring scaffolding): the split's remainder stays a ring of
///   the old face and must anti-enclose (a hole boundary), so the mef
///   run — the enclosed patch, the new face's outer, closed by the
///   segment's own curve — must wind CCW around the face's outward
///   normal. Decided intrinsically by [`ring_run_turn`] once the curve is
///   known ([`RoleLane::resolve`]). A run that folds back along its
///   chord walls off nothing, and its order is the record's
///   ([`fold_record`]). A derived order whose run separates a loose half
///   from its partner is a loud desync; a partner on another ring of the
///   face is re-homed with it ([`ring_order`]).
///
/// Cross-solid consistency needs NO coupling of the two solids' role
/// orders: the sense attributes carry the seam orientation (the
/// anti-correlation theorem), and each solid's partition is decided
/// against its own geometry — the zip's antiparallelism assertion is
/// the runtime witness.
fn choose_roles<T: crate::props::AtRestPolicy>(
    (red, operand): (&BooleanReduction<T>, Operand),
    ((ea, ra), twins): ((HalfEdgeKey, HalfEdgeKey), &Twins),
    loose: Loose<'_>,
    segment: Option<EdgeKey>,
    closure: RingClosure<T>,
    band: Band,
) -> Result<RoleLane<T>, BooleanError> {
    let body = clone_of(red, operand);
    let desync = |what| BooleanError::JoinDesync { what };
    let loop_of = |he: HalfEdgeKey| -> Result<LoopKey, BooleanError> {
        Ok(body
            .get_half_edge(he)
            .ok_or(desync("role half no longer resolves"))?
            .parent_loop)
    };
    let l = loop_of(ea)?;
    if l != loop_of(ra)? {
        return Ok(RoleLane::Decided((ea, ra)));
    }
    let face = body
        .get_loop(l)
        .ok_or(desync("role loop no longer resolves"))?
        .face;
    let outer = body
        .get_face(face)
        .ok_or(desync("role face no longer resolves"))?
        .outer;
    if l == outer {
        // Both arcs dirty is refused loudly, never resolved.
        return best_arc(body, ea, ra, loose)?
            .map(RoleLane::Decided)
            .ok_or(desync("every chord arc separates a loose scaffolding pair"));
    }
    // Ring lane: decided by the run's winding. A planar, elliptic
    // cylinder, sphere, cone or torus face's run is closed by the segment's curve, so it waits on
    // that curve ([`RoleLane::resolve`]), and so does a carried chord's
    // face, a plane by its own plane's winding whichever lane minted the
    // chord; a cylinder face's on a planar section
    // closes along that section on the wall unrolled, between the feet
    // that the chord will be trimmed to, decided here, before the curve is
    // computed in the order it decides. An along-edge segment reads no
    // section, and on a curved face no winding orders its run: a match
    // across its own edge is decided below by the joiner's plans alone,
    // on a face of any kind, and any other there refuses typed, before any
    // chord is computed.
    enum RingFace<T: geom_core::Real> {
        Plane(Vec3<T>),
        Wall((Point3<T>, UnitVec3<T>)),
        Quadric,
        Carried,
        Unwound(Operand),
    }
    let surface = || keyed_surface(body, face).1;
    let ring = match closure {
        RingClosure::Wall(section) => match crate::ring_path::Quadric::of(surface()) {
            // An elliptic wall winds by its paths on the round wall it
            // shrinks to: it has no unrolled plane.
            None if matches!(surface(), geom::Surface::EllipticCylinder { .. }) => {
                RingFace::Quadric
            }
            Some(crate::ring_path::Quadric::Cylinder { .. }) | None => RingFace::Wall(section),
            Some(_) => RingFace::Quadric,
        },
        RingClosure::Chord => match (
            face_outward_normal(body, face),
            crate::chord_join::reads_loop_side(surface()),
        ) {
            (Some(normal), _) => RingFace::Plane(normal.vec()),
            (None, true) => RingFace::Carried,
            (None, false) => {
                return Err(BooleanError::CurvedBooleanUnsupported {
                    operand,
                    face,
                    kind: surface().kind(),
                });
            }
        },
        RingClosure::Planar => RingFace::Plane(
            face_outward_normal(body, face)
                .ok_or(desync(
                    "a planar germ face's ring lane found no planar carrier",
                ))?
                .vec(),
        ),
        RingClosure::AlongEdge(on) => match face_outward_normal(body, face) {
            Some(normal) => RingFace::Plane(normal.vec()),
            None => RingFace::Unwound(on),
        },
    };
    // Halves either side of the segment's own edge, `x → edge → y`: the
    // joiner mints one chord in either order — the first in `(x, y)`,
    // the second in `(y, x)`, whose first the adjacency skip drops — so
    // the order moves nothing, and the run, the edge closed by its
    // copy, is a sliver no winding orients. That is read off the
    // joiner's own plans, not assumed: the two orders must mint the one
    // same site, or the match is refused, and the run the minted
    // chord's `mef` walls off must rank [`Capture::Clean`].
    for (x, y) in [(ea, ra), (ra, ea)] {
        let sites = |order| {
            JoinPlan::of(body, order, SegmentEdge::Locus(segment), band)
                .map(|plan| plan.sites())
                .map_err(BooleanError::from)
        };
        let across = match (sites((x, y))?, sites((y, x))?) {
            ((Some(a), None), (None, Some(b))) if a == b => true,
            ((Some(_), None), _) | (_, (None, Some(_))) => {
                return Err(desync(
                    "the two role orders of a match across its segment's edge mint different \
                     chords",
                ));
            }
            _ => false,
        };
        if across {
            // The run is the one edge between the two halves, so none
            // stands inside it to be captured, held or not.
            return match capture_rank(body, (x, y), loose)? {
                Capture::Clean => Ok(RoleLane::Decided((x, y))),
                Capture::RingHeld | Capture::Separates => Err(desync(
                    "a match across its segment's edge separates a loose scaffolding pair",
                )),
            };
        }
    }
    match ring {
        RingFace::Plane(normal) => Ok(RoleLane::Ring { face, normal }),
        RingFace::Quadric => Ok(RoleLane::QuadricRing { face }),
        RingFace::Carried => Ok(RoleLane::CarriedRing { face }),
        RingFace::Unwound(on) => Err(BooleanError::CurvedBooleanUnsupported {
            operand: on,
            face,
            kind: surface().kind(),
        }),
        RingFace::Wall(section) => {
            let turn = ring_run_turn(
                (red, operand),
                face,
                ((ea, ra), twins),
                IslandClosing::Wall(section),
                band,
            )?;
            let ccw = match turn {
                RunTurn::Encloses { ccw } => ccw,
                RunTurn::FoldsBack(extent) => match fold_record(red, operand, (ea, ra), extent)? {
                    FoldRecord::Tie { ccw } => ccw,
                    // A wall's order is taken before its curve, and
                    // nothing here reads the sliver between a slit's two
                    // edges.
                    FoldRecord::Slit { operand, face } => {
                        return Err(BooleanError::SlitFaceGlued {
                            operand,
                            face,
                            gap: super::SlitFaceGap::RingRun,
                        });
                    }
                },
            };
            ring_order(body, (ea, ra), loose, ccw).map(RoleLane::Decided)
        }
    }
}

/// What [`choose_roles`] makes of a match on one solid before the
/// segment's curve is computed: the role order, or the ring lane, whose
/// order the run's winding decides.
#[derive(Clone, Copy)]
enum RoleLane<T: geom_core::Real> {
    /// The mekr lane's given order, the outer lane's clean one, or a
    /// wall ring's, taken before the curve: wound on its chart, or off
    /// the record where its run folds back ([`fold_record`]).
    Decided((HalfEdgeKey, HalfEdgeKey)),
    /// A ring of the planar `face`, with its outward `normal`.
    Ring { face: FaceKey, normal: Vec3<T> },
    /// A ring of the sphere, cone or torus `face`.
    QuadricRing { face: FaceKey },
    /// A ring of the cylinder, sphere, cone, torus or spline `face` a
    /// carried chord closes.
    CarriedRing { face: FaceKey },
}

impl<T: crate::props::AtRestPolicy> RoleLane<T> {
    /// The order the segment's curve is computed in: the decided one, or
    /// the match's own on the ring lane, where either order names the
    /// germs' one arc.
    fn curve_order(&self, given: (HalfEdgeKey, HalfEdgeKey)) -> (HalfEdgeKey, HalfEdgeKey) {
        match *self {
            RoleLane::Decided(order) => order,
            RoleLane::Ring { .. } | RoleLane::QuadricRing { .. } | RoleLane::CarriedRing { .. } => {
                given
            }
        }
    }

    /// The role order. On the ring lane it is fully determined by the
    /// face's own orientation — the mef run (the enclosed patch, the new
    /// face's outer) must wind CCW around the face's outward normal so
    /// the remainder ring anti-encloses, closed by the segment's `curve`
    /// ([`ring_run_turn`]). Exactly one of the two orders satisfies it
    /// (the candidate runs are antiparallel copies). Nothing outside the
    /// run is read: mid-fixpoint, a face hosting several pending polygons
    /// has regions other pending seams still separate from the island's
    /// surround, so an anchor on the face's outer loop could classify the
    /// wrong one.
    fn resolve(
        self,
        (red, side): (&BooleanReduction<T>, Operand),
        (halves, twins): ((HalfEdgeKey, HalfEdgeKey), &Twins),
        loose: Loose<'_>,
        curve: &SegmentCurve<T>,
        band: Band,
    ) -> Result<(HalfEdgeKey, HalfEdgeKey), BooleanError> {
        let (face, closing) = match self {
            RoleLane::Ring { face, normal } => (face, IslandClosing::Planar(normal, curve)),
            RoleLane::QuadricRing { face } => (face, IslandClosing::Quadric(curve)),
            RoleLane::CarriedRing { face } => (face, IslandClosing::Carried(curve)),
            RoleLane::Decided(order) => return Ok(order),
        };
        let body = clone_of(red, side);
        let ccw = match ring_run_turn((red, side), face, (halves, twins), closing, band)? {
            RunTurn::Encloses { ccw } => ccw,
            RunTurn::FoldsBack(extent) => match fold_record(red, side, halves, extent)? {
                FoldRecord::Tie { ccw } => ccw,
                // Either order walls off the one sliver between the
                // slit's two edges, so the order is the outer lane's.
                FoldRecord::Slit { operand, face } => {
                    return best_arc(body, halves.0, halves.1, loose)?.ok_or(
                        BooleanError::SlitFaceGlued {
                            operand,
                            face,
                            gap: super::SlitFaceGap::ArcsSeparate,
                        },
                    );
                }
            },
        };
        ring_order(body, halves, loose, ccw)
    }
}

/// The ring lane's role order from the island's winding: CCW keeps the
/// match's order. The winding has said the order, so what the run captures
/// can only agree with it or not. [`Capture::RingHeld`] agrees: the `mef`
/// re-homes the partner's ring by where it lies, and one that lands away
/// from its partner is refused ([`keeps_together`]). A run that
/// [`Capture::Separates`] a loose pair is a loud desync.
fn ring_order<T: Decide>(
    body: &Body<T>,
    (ea, ra): (HalfEdgeKey, HalfEdgeKey),
    loose: Loose<'_>,
    ccw: bool,
) -> Result<(HalfEdgeKey, HalfEdgeKey), BooleanError> {
    let (h1, h2) = if ccw { (ea, ra) } else { (ra, ea) };
    match capture_rank(body, (h1, h2), loose)? {
        Capture::Clean | Capture::RingHeld => Ok((h1, h2)),
        Capture::Separates => Err(BooleanError::JoinDesync {
            what: "derived ring role order separates a loose scaffolding pair",
        }),
    }
}

/// Which way the prospective mef run `[h1 .. h2]` winds around `face`'s
/// outward normal: the `next`-order arc from `h1` through `h2`, closed by
/// the segment's `curve` from `end(h2)` back to `start(h1)` (exactly the
/// cycle the joiner's first `mef(Chords { he1: h1, he2: next(h2, tol) })`
/// walls off as the new face, on the curve that `mef` mints). CCW is the
/// orientation an island's new outer loop must have (the remainder ring
/// anti-encloses iff the run encloses). A conic chord closes it by its own
/// arc: the straight chord across the arc side of a section 2-gon closes
/// the run along the other side's copy, which encloses nothing in either
/// order.
///
/// A run recorded as going back along its own chord encloses nothing, and
/// is asked for first, off its edges and the operation's records
/// ([`folds_back`]): [`RunTurn::FoldsBack`], with no turn read. A run whose
/// turn is not read and whose corners all lie on one segment goes back
/// along it too ([`on_one_segment`]).
///
/// Any other is read by [`Body::planar_run_winding`], the one home of the
/// reading, its proof and its orientation rule (`crate::loop_winding`),
/// which the merge's role assigner and `validate`'s tier-3 check 6 read
/// for a stored loop. `normal` is the face's OUTWARD normal, read by
/// [`choose_roles`] through [`face_outward_normal`] with the sense folded
/// in; the run's stored traversal carries the other sign. A run whose turn
/// is not read refuses and says why
/// ([`super::loop_turn_refused`]). One that a path reads no side of is a
/// loud desync.
///
/// It reads every carrier a run edge or the closing curve holds
/// (`crate::loop_winding`'s module docs: a spline by its own term, as a
/// line, a conic and a spiric by theirs), so a planar face's run is
/// wound whichever lane minted its chords. One it does not wind
/// refuses typed ([`JoinError::RingIslandUnread`]): an edge read by its
/// enclosure alone (a spiric, a rational spline, a non-rational one past
/// the exact rule's degrees) at a scalar that does not certify
/// ([`crate::loop_winding::Unwound`]).
///
/// A spline run edge refuses first
/// ([`BooleanError::EdgeCarrierUnsupported`], naming `operand`'s edge
/// and `face`) on a wall's or a quadric's closing, whose windings do not
/// read one; a carried chord's path reads one where it is certified on
/// the face ([`crate::ring_path::CertifiedArc`]).
///
/// A wall face ([`IslandClosing::Wall`]) asks the same reader on the wall
/// unrolled, [`crate::chord_join::chart_island_region`], with the run
/// closed by the chord that this solid's join mints, about the wall's
/// normal out of its axis, which the face's sense turns once; an elliptic
/// cylinder, sphere, cone or torus face ([`IslandClosing::Quadric`]) asks it without a chart,
/// [`crate::chord_join::path_island_winding`], closed by the curve, and
/// a carried chord's cylinder, sphere, cone, torus or spline face
/// ([`IslandClosing::Carried`]) the same, closed by the chord's arc.
fn ring_run_turn<T: crate::props::AtRestPolicy>(
    (red, operand): (&BooleanReduction<T>, Operand),
    face: FaceKey,
    ((h1, h2), twins): ((HalfEdgeKey, HalfEdgeKey), &Twins),
    closing: IslandClosing<'_, T>,
    band: Band,
) -> Result<RunTurn, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let body = clone_of(red, operand);
    let corners = match folds_back((red, operand), face, ((h1, h2), twins), &closing)? {
        Retrace::Recorded => return Ok(RunTurn::FoldsBack(Extent::Chord)),
        Retrace::Straight { corners } => Some(corners),
        Retrace::Unknown => None,
    };
    if matches!(closing, IslandClosing::Wall(_) | IslandClosing::Quadric(_))
        && let Some(edge) = run_spline_edge(body, (h1, h2))?
    {
        return Err(BooleanError::EdgeCarrierUnsupported {
            operand,
            edge,
            face,
            face_of: operand,
            site: super::EdgeCarrierSite::RingRun,
        });
    }
    let run = (h1, h2);
    // The ends a tie could order the run at.
    let tied =
        [Extent::Start, Extent::End].map(|extent| ccw_by_tie(red, operand, run, extent).is_some());
    let wound = match closing {
        IslandClosing::Planar(normal, curve) => {
            let closing = curve.run_closing(h1, face)?;
            let turn = || {
                body.planar_run_winding(run, RunClosing::of(closing.as_ref()), normal, band)
                    .map_err(|RunMissesEnd| desync("ring-run arc did not close"))
            };
            return flat_run_turn((body, face), (run, tied), turn, corners.as_deref(), band);
        }
        IslandClosing::Wall(section) => {
            let island = crate::chord_join::chart_island_region(body, face, run, section, band)?;
            let sense = body.proven_face(face).sense();
            let turn = || {
                Ok(LoopWinding::Wound(island.turn(band).map(|about_out| {
                    if sense.same_sense() {
                        about_out
                    } else {
                        about_out.flip()
                    }
                })))
            };
            return flat_run_turn((body, face), (run, tied), turn, corners.as_deref(), band);
        }
        IslandClosing::Quadric(curve) => {
            let closing = curve.run_closing(h1, face)?;
            crate::chord_join::path_island_winding(body, face, run, closing.as_ref(), band)?
        }
        IslandClosing::Carried(curve) => {
            let closing = (curve.run_closing(h1, face)?, curve.carried_arc());
            crate::chord_join::path_island_winding_closed_by(
                body,
                face,
                run,
                (closing.0.as_ref(), closing.1),
                band,
            )?
        }
    };
    match wound.map_err(|margin| AskedReading::of_ring_run(&margin).raise())? {
        Sign::Positive => Ok(RunTurn::Encloses { ccw: true }),
        Sign::Negative => Ok(RunTurn::Encloses { ccw: false }),
        // No path's reading is a zero: one that lands in the zero band
        // says nothing, and where none says anything the winding refuses.
        Sign::Zero => Err(desync(
            "a path to a ring run reads the run as on no side of it",
        )),
    }
}

/// [`ring_run_turn`] on a plane or on a wall unrolled into one: one
/// question with two attempts, the `turn` of the loop about the face's
/// outward normal and then, where that is not read, whether its `corners`
/// stand on its chord. In turn ([`geom_core::k_stats::read_in_turn`]), so
/// that a run read as going back along its chord holds no undecided turn
/// on its record.
fn flat_run_turn<T: crate::props::AtRestPolicy>(
    (body, face): (&Body<T>, FaceKey),
    (run, tied): ((HalfEdgeKey, HalfEdgeKey), [bool; 2]),
    turn: impl Fn() -> Result<LoopWinding, BooleanError>,
    corners: Option<&[VertexKey]>,
    band: Band,
) -> Result<RunTurn, BooleanError> {
    enum Ask {
        Turn,
        Corners,
    }
    let unread = |report| Ended {
        ending: AttemptEnd::Unread,
        report,
    };
    let ends = run_ends(body, run)?;
    let bare = Answered::<_, ()>::bare;
    let read = read_in_turn_with(
        GermJoinUnraisedRead::RingRunTurn,
        [Ask::Turn, Ask::Corners],
        |ask, _| -> Result<Result<_, Ended<Option<crate::LoopTurnUnread>>>, BooleanError> {
            // Each attempt is a check: a run that turns has a corner off
            // its chord, so the two cannot answer differently. On a wall
            // the corners are held to the segment between the run's ends
            // and not to the chord; why that is enough stands where the
            // chord is laid (`loop_winding::wall`, "Where the closing is
            // laid").
            checking(|| match ask {
                Ask::Turn => match turn()? {
                    LoopWinding::Wound(Ok(turn)) => Ok(Ok(bare(RunTurn::Encloses {
                        ccw: turn == geom_core::NonzeroSign::Positive,
                    }))),
                    LoopWinding::Wound(Err(loop_)) => Ok(Err(unread(Some(loop_)))),
                    LoopWinding::EnclosesNothing => Ok(Ok(bare(RunTurn::FoldsBack(Extent::Chord)))),
                    LoopWinding::Unsupported(Unwound::Uncertified | Unwound::Undescribed) => {
                        Err(BooleanError::from(JoinError::RingIslandUnread {
                            face,
                            kind: keyed_surface(body, face).1.kind(),
                        }))
                    }
                },
                Ask::Corners => {
                    let Some(corners) = corners else {
                        return Ok(Err(unread(None)));
                    };
                    Ok(match on_one_segment(body, corners, (ends, tied), band) {
                        Ok(Some(extent)) => Ok(bare(RunTurn::FoldsBack(extent))),
                        Ok(None) => Err(unread(None)),
                        Err(source) => Err(Ended {
                            ending: AttemptEnd::Undecided(source.erased()),
                            report: None,
                        }),
                    })
                }
            })
        },
    )?;
    match read.map(|read| read.answer) {
        Ok(run) => Ok(run),
        // reader_door: door — the refusal of the loop's own reader, where the corners answer nothing
        Err(unanswered) => Err(unanswered
            .into_attempts()
            .into_iter()
            .find_map(|(_, report)| report)
            .map_or_else(
                || unreachable!("the first attempt reports the turn it did not read"),
                super::loop_turn_refused,
            )),
    }
}

/// The split root of the first spline (NURBS) edge on the run `h1 → h2`
/// of a loop: a wall's closing and a quadric's wind none
/// ([`ring_run_turn`]). A spiric run edge is read by the
/// windings themselves, on the carriers that bear one.
fn run_spline_edge<T: Decide>(
    body: &Body<T>,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
) -> Result<Option<EdgeKey>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    for he in ring_run(body, (h1, h2))? {
        let edge = body
            .get_half_edge(he)
            .ok_or(desync("ring-run half no longer resolves"))?
            .edge;
        let view = body
            .edge(edge)
            .ok_or(desync("a ring-run half's edge no longer resolves"))?;
        // A null edge is scaffolding, wound as its chord.
        let spline = view
            .certified()
            .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Nurbs(_)));
        if spline {
            return body
                .split_root(edge, |_| false)
                .map(Some)
                .map_err(BooleanError::SplitLineage);
        }
    }
    Ok(None)
}

/// The halves of the ring run `h1 → h2`, in `next` order
/// ([`Body::cycle_run`]).
fn ring_run<T: Decide>(
    body: &Body<T>,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
) -> Result<Vec<HalfEdgeKey>, BooleanError> {
    body.cycle_run(h1, h2)
        .map_err(|lost| BooleanError::JoinDesync {
            what: if lost == h1 {
                "ring-run half no longer resolves"
            } else {
                "ring-run end is not on its start's loop"
            },
        })
}

/// What a ring run is, as [`ring_run_turn`] reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RunTurn {
    /// It walls off a region, wound counterclockwise about the face's
    /// outward normal or clockwise.
    Encloses { ccw: bool },
    /// It walls off nothing ([`folds_back`]): its order is the record's
    /// ([`fold_record`]), read at the ends the extent names.
    FoldsBack(Extent),
}

/// **What the points of a run that folds back lie between**
/// ([`on_one_segment`]), so at which of its ends it leaves along its own
/// chord. At an end that is not an end of the segment the two leave
/// opposite ways, and what is recorded there says nothing of their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Extent {
    /// Its chord's two ends.
    Chord,
    /// Its start and a corner.
    Start,
    /// Its end and a corner.
    End,
}

impl Extent {
    /// What the record says of it ([`GermJoinUnraisedRead::RunExtent`]).
    const fn sign(self) -> Sign {
        match self {
            Self::Chord => Sign::Zero,
            Self::Start => Sign::Positive,
            Self::End => Sign::Negative,
        }
    }
}

impl geom_core::k_stats::Answer for RunTurn {
    fn says(self) -> geom_core::k_stats::Says {
        let (sign, beside) = match self {
            Self::Encloses { ccw: true } => (Sign::Positive, None),
            Self::Encloses { ccw: false } => (Sign::Negative, None),
            Self::FoldsBack(extent) => (
                Sign::Zero,
                Some((GermJoinUnraisedRead::RunExtent.erased(), extent.sign())),
            ),
        };
        geom_core::k_stats::Says {
            sign,
            beside: [beside, None],
        }
    }
}

/// The clone of operand `side`.
fn clone_of<T: crate::props::AtRestPolicy>(red: &BooleanReduction<T>, side: Operand) -> &Body<T> {
    match side {
        Operand::A => &red.a,
        Operand::B => &red.b,
    }
}

/// A place: one of the point keys the operation holds as one, the same
/// one for every vertex there.
type Place = (Operand, PointKey);

/// **What the operation has recorded as one place**, across both clones:
/// a vertex up to
///
/// - its point key, which a null edge's two ends share;
/// - a vertex contact ([`super::ReductionContacts::vv`]);
/// - a pierce, by the ring vertex that serves it
///   ([`PierceRingRecord`](super::PierceRingRecord)).
///
/// The last two tie a vertex to one of the *other* operand's, so two
/// vertices of one operand are one place where both are tied to one of
/// the other's: an edge of the one ending on a slit of the other divides
/// each of the slit's two edges, at two vertices on two point keys. It
/// reads records alone. Two vertices that no record ties are two places,
/// however near they stand.
struct Places<'a, T: crate::props::AtRestPolicy> {
    red: &'a BooleanReduction<T>,
    /// Each point key a record ties to another, to the next one toward
    /// its place.
    toward: BTreeMap<Place, Place>,
}

impl<'a, T: crate::props::AtRestPolicy> Places<'a, T> {
    fn of(red: &'a BooleanReduction<T>) -> Self {
        let mut places = Self {
            red,
            toward: BTreeMap::new(),
        };
        let contacts = red
            .contacts
            .vv()
            .map(|c| [(Operand::A, c.record.a), (Operand::B, c.record.b)]);
        let pierces = red.pierce_rings.iter().flat_map(|r| {
            r.pierces
                .iter()
                .map(|&w| [(r.operand, r.ring_vertex), (r.operand.other(), w)])
        });
        for [x, y] in contacts.chain(pierces) {
            if let (Some(x), Some(y)) = (places.at(x.0, x.1), places.at(y.0, y.1))
                && x != y
            {
                places.toward.insert(x, y);
            }
        }
        places
    }

    /// The point key of `operand`'s vertex `v`.
    fn point(&self, operand: Operand, v: VertexKey) -> Option<PointKey> {
        clone_of(self.red, operand).get_vertex(v).map(|d| d.point)
    }

    /// The place of `operand`'s vertex `v`; `None` where `v` is gone.
    fn at(&self, operand: Operand, v: VertexKey) -> Option<Place> {
        let mut place = (operand, self.point(operand, v)?);
        while let Some(&next) = self.toward.get(&place) {
            place = next;
        }
        Some(place)
    }
}

/// One edge of a ring run as the run goes along it ([`folds_back`]).
#[derive(Clone, Copy)]
struct Leg {
    edge: EdgeKey,
    from: Place,
    to: Place,
    /// The vertices it runs between.
    ends: [VertexKey; 2],
    /// Whether its carrier is a line.
    straight: bool,
}

impl Leg {
    /// Whether the two go along one segment, opposite ways, and so bound
    /// nothing between them: one edge's two halves, or two edges between
    /// the same two places that are straight both, or one join's chords
    /// along one segment (`twins`). A closed edge's two ends are one place
    /// and say nothing of which way it is run, so only its own other half
    /// undoes it.
    fn undoes(&self, other: &Self, twins: &Twins) -> bool {
        self.edge == other.edge
            || self.from != self.to
                && (self.from, self.to) == (other.to, other.from)
                && (self.straight && other.straight || twins.get(self.edge) == Some(&other.edge))
    }
}

/// What [`folds_back`] makes of a run, off its edges and the records.
enum Retrace {
    /// It goes back along its chord.
    Recorded,
    /// No record shows it, but the chord and every edge left are straight,
    /// so that where the `corners` stand settles it ([`on_one_segment`]):
    /// the vertices left that are not at the chord's own two places.
    Straight { corners: Vec<VertexKey> },
    /// A curved edge or chord is left, of which nothing here speaks.
    Unknown,
}

/// **Whether the operation's records say that the run `h1 → h2` goes back
/// along its closing chord**, so that the two enclose nothing. Nothing is
/// measured: two vertices are one place where a record says so
/// ([`Places`]), and two straight edges between the same two places are
/// one segment.
///
/// What the run goes along both ways bounds nothing ([`Leg::undoes`]),
/// whoever minted it: a strut, two chords of one join, an operand's own
/// slit. That and the null edges, which have no length, are left out, and
/// the run folds back where one straight edge is left and the chord is
/// straight. Its two ends need no asking: each pair left out returns to
/// where it set out, so what is left goes from the run's first place to
/// its last, the chord's two. So the edge left leaves along the chord at
/// both, and a tie at either orders the run ([`Extent::Chord`]), wherever
/// the pairs left out went.
///
/// On a cylinder wall the chord's curve is not yet computed. It is the
/// section plane's arc between the two ends, and the plane may hold those
/// to ε while its arc passes far beside them (near tangent, `√(2rε)`: 45 µm
/// at a metre and 1 nm). Such a run is read here as folded back, and its
/// chord is then refused, so the record orders no sliver that is built:
///
/// - The chord's certificate pins the arc's two ends to the two vertices
///   ([`geom_brep::CertCheck::EndpointStart`] and `EndpointEnd`), so they
///   lie within the band of the ruling. An arc whose ends are farther off
///   does not certify.
/// - Along the arc the azimuth goes one way, so the arc is nowhere farther
///   round the wall than at its ends, and lies along the ruling too.
/// - The arc round the rest of the wall has the same two ends. It climbs
///   `r·l/ε` or more for a ruling `l` long, so it is on a wall `H` high
///   only where `l` is no longer than `ε·H/r`.
///
/// The other two answers say only that no record shows it. Two curved
/// edges between the same two places may be two arcs, so a curved edge
/// left over is not taken for the chord, and the run's turn is asked. It is
/// asked too of two collinear edges closed by one chord: no record puts the
/// vertex between them on the chord, and [`on_one_segment`] reads it
/// there once the turn is not read.
fn folds_back<T: crate::props::AtRestPolicy>(
    (red, side): (&BooleanReduction<T>, Operand),
    face: FaceKey,
    ((h1, h2), twins): ((HalfEdgeKey, HalfEdgeKey), &Twins),
    closing: &IslandClosing<'_, T>,
) -> Result<Retrace, BooleanError> {
    let body = clone_of(red, side);
    let straight = |c: &geom::Curve3<T>| matches!(c, geom::Curve3::Line(_));
    let chord_straight = match closing {
        IslandClosing::Planar(_, curve)
        | IslandClosing::Quadric(curve)
        | IslandClosing::Carried(curve) => curve.spec().is_none_or(|spec| straight(&spec.carrier)),
        IslandClosing::Wall(_) => {
            matches!(keyed_surface(body, face).1, geom::Surface::Cylinder { .. })
        }
    };
    if !chord_straight {
        return Ok(Retrace::Unknown);
    }
    let desync = |what| BooleanError::JoinDesync { what };
    let places = Places::of(red);
    let mut left: Vec<Leg> = Vec::new();
    let mut chord: Option<(Place, Place)> = None;
    for he in ring_run(body, (h1, h2))? {
        let half = body
            .get_half_edge(he)
            .ok_or(desync("ring-run half no longer resolves"))?;
        let view = body
            .edge(half.edge)
            .ok_or(desync("a ring-run half's edge no longer resolves"))?;
        let place = |v| places.at(side, v);
        let end = body
            .half_edge_end(he)
            .ok_or(desync("a ring-run half's ends no longer resolve"))?;
        let (from, to) = place(half.start)
            .zip(place(end))
            .ok_or(desync("a ring-run half's ends no longer resolve"))?;
        chord = Some((chord.map_or(from, |(start, _)| start), to));
        if view.curve().has_no_carrier() {
            continue;
        }
        let leg = Leg {
            edge: half.edge,
            from,
            to,
            ends: [half.start, end],
            straight: view.certified().is_some_and(|c| straight(c.carrier())),
        };
        match left.iter().position(|l| l.undoes(&leg, twins)) {
            Some(i) => {
                left.remove(i);
            }
            None => left.push(leg),
        }
    }
    if !left.iter().all(|l| l.straight) {
        return Ok(Retrace::Unknown);
    }
    if let [_] = left[..] {
        return Ok(Retrace::Recorded);
    }
    let recorded = |p| chord.is_some_and(|(start, end)| p == start || p == end);
    let corners = left
        .iter()
        .flat_map(|l| [(l.from, l.ends[0]), (l.to, l.ends[1])])
        .filter(|&(p, _)| !recorded(p))
        .map(|(_, v)| v)
        .collect();
    Ok(Retrace::Straight { corners })
}

/// What orders a run that folds back ([`fold_record`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FoldRecord {
    /// A ring's order of two tied germs, as the way the run winds.
    Tie { ccw: bool },
    /// The slit of `operand` in `face` that the run goes along: what it
    /// walls off is the sliver between the slit's two edges.
    Slit { operand: Operand, face: FaceKey },
}

/// **The record that orders a run that folds back**
/// ([`RunTurn::FoldsBack`]): it walls off a sliver of no area, nothing
/// winds it, and the operation already holds which side the sliver is on.
///
/// - **A tie**, asked first: an end of the run at which it leaves along its
///   chord (`extent`) faces a tied germ, and the
///   ring's order of its two germs is the run's ([`ccw_by_tie`]). It
///   places the two edges themselves, where a slit says only that some
///   sliver is there. A run through a tied ring's place whose ends read
///   no order is the unbuilt shape, [`BooleanError::PinchRaysInAFace`]
///   naming that ring's face.
/// - **A glued slit**: the run passes the tip of a slit or ring
///   ([`slit_tip_on`]) and runs along the slit's two edges, or their
///   copies on the face the other solid glues to the slit's. Either order
///   walls off the one sliver between them, so a lane that reads the
///   sliver takes the arc of better [`Capture`] ([`best_arc`]); the
///   sliver's side is read with the section's other loops
///   ([`resolve_roles_geometric`]), which says what the result makes of
///   it. Refused [`BooleanError::SlitFaceGlued`] where both arcs separate
///   a pending pair ([`super::SlitFaceGap::ArcsSeparate`]) and on a lane
///   that reads no sliver ([`super::SlitFaceGap::RingRun`]).
///
/// A run with neither has no record to order it, and is a loud desync.
fn fold_record<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    side: Operand,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
    extent: Extent,
) -> Result<FoldRecord, BooleanError> {
    if let Some(ccw) = ccw_by_tie(red, side, (h1, h2), extent) {
        return Ok(FoldRecord::Tie { ccw });
    }
    let body = clone_of(red, side);
    // The run's vertices, `h1` through `h2` in `next` order, and `h2`'s
    // end.
    let vertices: Vec<VertexKey> = ring_run(body, (h1, h2))?
        .into_iter()
        .filter_map(|he| body.get_half_edge(he).map(|h| h.start))
        .chain(body.half_edge_end(h2))
        .collect();
    let places = Places::of(red);
    let at = |v| places.at(side, v);
    let tied = red
        .pierce_rings
        .iter()
        .filter(|r| !r.ties.is_empty() && r.operand == side)
        .find(|r| at(r.ring_vertex).is_some_and(|p| vertices.iter().any(|&v| at(v) == Some(p))));
    if let Some(ring) = tied {
        return Err(BooleanError::PinchRaysInAFace {
            operand: side.other(),
            face: ring.face,
        });
    }
    // Which operand's slit is found first is which one a refusal names, and
    // moves no order.
    [side, side.other()]
        .into_iter()
        .find_map(|operand| {
            let face = slit_tip_on(&places, operand, side, &vertices)?;
            Some(FoldRecord::Slit { operand, face })
        })
        .ok_or(BooleanError::JoinDesync {
            what: "a ring run that folds back on itself passes no tie and no slit to order it",
        })
}

/// The face carrying the slit or ring of `of` whose tip stands at the place
/// of one of `side`'s `vertices` ([`crate::sector_shape::SlitTips`],
/// [`Places`]).
fn slit_tip_on<T: crate::props::AtRestPolicy>(
    places: &Places<'_, T>,
    of: Operand,
    side: Operand,
    vertices: &[VertexKey],
) -> Option<FaceKey> {
    vertices.iter().find_map(|&v| {
        let place = places.at(side, v)?;
        places.red.slit_tips[of.index()]
            .slits()
            .find(|&(w, _)| places.at(of, w) == Some(place))
            .map(|(_, face)| face)
    })
}

/// **Whether a folded run whose chord leaves along a tied germ winds
/// counterclockwise** about the face's outward normal (`side`'s run
/// `h1 → h2`, closed back to `h1` by its chord; asked only of a run that
/// [`folds_back`]). Where two cones touch along a ray in a face, each
/// cone's section runs along that ray, and the ring places their two germs
/// apart in an order ([`super::PierceRingRecord::ties`]), the first
/// clockwise about the outward normal first. What this checks is that an
/// end of the run, `h1` or `h2`, is the strut half facing a tied germ, so
/// the chord leaves the ring along one of the two. A tie is the germs'
/// order at that one vertex and says nothing of where the run goes next;
/// that it comes back along the chord is what makes it the run's. No third
/// germ of the ring lies on the ray (`vtxfac::germ_order` refuses one), so
/// what it comes back along is the other germ's copy, the sliver between
/// the two cones' sections. The chord lies beside that copy on the side
/// the order puts it, so the run winds counterclockwise where the chord
/// leaves `start(h1)` along the first germ, or reaches `end(h2)` along the
/// second. An end that `extent` does not name is not asked: the run leaves
/// it away from the chord, so what comes back along the chord there is not
/// the other germ's copy. `None` where no end asked faces a tied germ, or
/// the two ends read different ties that disagree.
fn ccw_by_tie<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    side: Operand,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
    extent: Extent,
) -> Option<bool> {
    let ties = || {
        red.pierce_rings
            .iter()
            .filter(move |r| r.operand == side)
            .flat_map(|r| &r.ties)
    };
    let at = |h: HalfEdgeKey, first: bool| {
        ties().find_map(|&[a, b]| {
            if h == a {
                Some(first)
            } else if h == b {
                Some(!first)
            } else {
                None
            }
        })
    };
    let (start, end) = match extent {
        Extent::Chord => (at(h1, true), at(h2, false)),
        Extent::Start => (at(h1, true), None),
        Extent::End => (None, at(h2, false)),
    };
    match (start, end) {
        (Some(a), Some(b)) if a != b => None,
        (a, b) => a.or(b),
    }
}

/// **Whether the points of a run lie on one segment**, so that the run
/// goes back along itself and bounds nothing, and which of the run's ends
/// that segment ends at ([`Extent`]). Its `corners` and the two `ends` that
/// its chord joins are each a distance decided Zero from the segment
/// between two of them ([`GermJoinUnraisedRead::RunCornerOnChord`]). Asked
/// only of a run of straight edges whose turn is not read
/// ([`ring_run_turn`]). Distance from a segment is convex, so an edge whose
/// two ends stand within ε of it does all along; two lobes that cancel have
/// a corner off every such segment.
///
/// **Which segment closes the run is no part of the question**: closed by a
/// short one, a corner lies on the chord's line past its end. The chord is
/// asked first, then each end that a tie could order the run at (`tied`,
/// [`ccw_by_tie`]) with each corner. The segment that holds the rest is the
/// run's longest extent, and it ends where the run and its chord leave one
/// way. A run on any other segment has no record to order it, and its
/// refusal is its turn's.
///
/// A segment that some point is off says nothing, and one that some point
/// is in band of is kept: another may hold them all. A chord of no length
/// has a poisoned distance and escalates, with nothing else asked; an end
/// and a corner at one place say nothing.
///
/// On a cylinder's wall the chord is not yet computed, and the segment is
/// the ruling between the two ends, along which the chord runs or refuses
/// ([`folds_back`]).
///
/// This holds a fact that no record does, that a vertex of the operand's
/// stands on a chord of its own line
/// (`work/cleavetail/a-chord-past-a-vertex-of-its-own-line-is-not-divided-there.md`).
fn on_one_segment<T: Decide>(
    body: &Body<T>,
    corners: &[VertexKey],
    (ends, tied): ([VertexKey; 2], [bool; 2]),
    band: Band,
) -> Result<Option<Extent>, Escalation<GermJoinUnraisedRead>> {
    let points: Vec<Point3<T>> = ends
        .iter()
        .chain(corners)
        .map(|&v| body.resolve_vertex_point(v, crate::live::Proven))
        .collect();
    let n = points.len();
    let from = |end: usize, extent: Extent| {
        let corners = if tied[end] { 2..n } else { 2..2 };
        corners.map(move |k| ((end, k), extent))
    };
    let segments = core::iter::once(((0, 1), Extent::Chord))
        .chain(from(0, Extent::Start))
        .chain(from(1, Extent::End));
    // any-climb: pin — a_run_lies_on_one_segment_whichever_of_its_edges_closes_it
    let read = climb(Answering::Any, segments, |((i, j), extent)| {
        let (chord, length) = geom::Line::chord(points[i], points[j]);
        for k in (2..n).chain(0..2).filter(|&k| k != i && k != j) {
            let off = Margin::of(chord.distance_within(points[k], (T::zero(), length)));
            let read = decide(GermJoinUnraisedRead::RunCornerOnChord, off, band);
            match (read, extent) {
                (Ok(Sign::Zero), _) => {}
                (Ok(Sign::Negative | Sign::Positive), _) => return Rung::Passes,
                (Err(e), Extent::Chord) if e.source().margin.is_invalid() => {
                    return Rung::Aborts(Err(e));
                }
                (Err(e), _) if e.source().margin.is_invalid() => return Rung::Passes,
                (Err(e), _) => return Rung::InBand(e),
            }
        }
        Rung::Answers(Ok(extent))
    });
    match read {
        Climb::Answered { answer, .. } => answer.map(Some),
        Climb::Passed => Ok(None),
        Climb::Undecided(e) => Err(e),
    }
}

/// Where the ring run `h1 → h2` starts and where it ends.
fn run_ends<T: Decide>(
    body: &Body<T>,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
) -> Result<[VertexKey; 2], BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    Ok([
        body.get_half_edge(h1)
            .ok_or(desync("ring-run half no longer resolves"))?
            .start,
        body.half_edge_end(h2)
            .ok_or(desync("a ring-run half's ends no longer resolve"))?,
    ])
}

/// The halves of one solid that no join has consumed yet, as
/// [`capture_rank`] reads them.
#[derive(Clone, Copy)]
struct Loose<'a> {
    /// Each loose half with its partner, `None` where it has none.
    partners: &'a SecondaryMap<HalfEdgeKey, Option<HalfEdgeKey>>,
    /// The solid's joiner, which knows the faces a waiting ring may lie in.
    joiner: &'a ChordJoiner,
}

impl<'a> Loose<'a> {
    fn of(
        partners: &'a SecondaryMap<HalfEdgeKey, Option<HalfEdgeKey>>,
        joiner: &'a ChordJoiner,
    ) -> Self {
        Self { partners, joiner }
    }
}

/// What a chord arc's mef run captures of the still-loose halves, worst
/// first: an arc ranks by the worst capture it makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Capture {
    /// Every loose half on the arc has its partner on the arc too: the
    /// pair still shares a face and joins there.
    Clean,
    /// Some loose half's partner lies off the arc, on another ring of the
    /// face, or on one that waits and may lie in the face
    /// ([`ChordJoiner::may_lie_in`]). The mef re-homes that ring by geometry
    /// ([`ChordJoiner`]'s `rehome_rings`) to the side its segment's other end
    /// lies on, which is the arc's side as long as section segments in one
    /// face do not cross.
    RingHeld,
    /// Some loose half has no partner, or its partner lies on the split
    /// loop off the arc or outside the face's rings: the run walls it off
    /// from its partner.
    Separates,
}

/// The rank of the mef run the `next`-order arc `h1 → h2` walls off as
/// the new face ([`Capture`]). Halves on two loops split nothing and rank
/// [`Capture::Clean`].
fn capture_rank<T: Decide>(
    body: &Body<T>,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
    loose: Loose<'_>,
) -> Result<Capture, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let loop_of = |he: HalfEdgeKey| -> Result<crate::entity::LoopKey, BooleanError> {
        Ok(body
            .get_half_edge(he)
            .ok_or(desync("role half no longer resolves"))?
            .parent_loop)
    };
    let split = loop_of(h1)?;
    if split != loop_of(h2)? {
        return Ok(Capture::Clean);
    }
    let face = body
        .get_loop(split)
        .ok_or(desync("role loop no longer resolves"))?
        .face;
    let rings = &body
        .get_face(face)
        .ok_or(desync("role face no longer resolves"))?
        .rings;
    let mut inside: Vec<HalfEdgeKey> = Vec::new();
    let mut he = body
        .get_half_edge(h1)
        .ok_or(desync("role arc start no longer resolves"))?
        .next;
    let bound = body.half_edges().count();
    let mut steps = 0usize;
    while he != h2 {
        if loose.partners.contains_key(he) {
            inside.push(he);
        }
        he = body
            .get_half_edge(he)
            .ok_or(desync("role arc left the loop"))?
            .next;
        steps += 1;
        if steps > bound {
            return Err(desync("role arc did not close"));
        }
    }
    let mut worst = Capture::Clean;
    for &h in &inside {
        let sib = match loose.partners.get(h).copied().flatten() {
            None => return Ok(Capture::Separates),
            Some(sib) if inside.contains(&sib) => continue,
            Some(sib) => sib,
        };
        let held = loop_of(sib)?;
        if held == split || !(rings.contains(&held) || loose.joiner.may_lie_in(held, face)) {
            return Ok(Capture::Separates);
        }
        worst = Capture::RingHeld;
    }
    Ok(worst)
}

/// The outer lane's role order (doc at [`choose_roles`]): the arc of
/// better [`Capture`] rank, `ea → ra` on a tie; `None` when both
/// separate. A [`Capture::Clean`] arc is preferred to a ring-held one,
/// so a ring-held arc is taken only where neither arc is clean: at exact
/// ties the ring-held choice of a split that has a clean one flips
/// tier-3 verdicts, which `the_outer_lane_prefers_a_clean_arc_at_an_exact_tie`
/// (sweep) guards.
fn best_arc<T: Decide>(
    body: &Body<T>,
    ea: HalfEdgeKey,
    ra: HalfEdgeKey,
    loose: Loose<'_>,
) -> Result<Option<(HalfEdgeKey, HalfEdgeKey)>, BooleanError> {
    let (fwd, back) = (
        capture_rank(body, (ea, ra), loose)?,
        capture_rank(body, (ra, ea), loose)?,
    );
    Ok(match fwd.min(back) {
        Capture::Separates => None,
        best if fwd == best => Some((ea, ra)),
        _ => Some((ra, ea)),
    })
}

/// Cut the corresponding null edges in both solids; completions must
/// coincide (lockstep). Roles stay UNRESOLVED here (resolved at
/// quiescence — see `bool_connect`).
fn cut_pair<T: crate::props::AtRestPolicy>(
    red: &mut BooleanReduction<T>,
    sa: &mut SolidJoin,
    sb: &mut SolidJoin,
    completed: &mut Vec<UnresolvedPair>,
    a_edge: EdgeKey,
    b_edge: EdgeKey,
    tol: Tol,
) -> Result<(), BooleanError> {
    let a_out = sa.joiner.cut_core(&mut red.a, a_edge, tol)?;
    let b_out = sb.joiner.cut_core(&mut red.b, b_edge, tol)?;
    match (a_out, b_out) {
        (CutOutcome::Merged, CutOutcome::Merged) => Ok(()),
        (
            CutOutcome::Completed {
                face: a_face,
                ring: a_ring,
            },
            CutOutcome::Completed {
                face: b_face,
                ring: b_ring,
            },
        ) => {
            let desync = |what| BooleanError::JoinDesync { what };
            let a_outer = red
                .a
                .get_face(a_face)
                .ok_or(desync("completed A face no longer resolves"))?
                .outer;
            let b_outer = red
                .b
                .get_face(b_face)
                .ok_or(desync("completed B face no longer resolves"))?
                .outer;
            completed.push(UnresolvedPair {
                a_face,
                a_outer,
                a_ring,
                b_face,
                b_outer,
                b_ring,
            });
            Ok(())
        }
        _ => Err(BooleanError::JoinDesync {
            what: "one solid completed a polygon where the other merged slivers",
        }),
    }
}

/// GEOMETRIC loop-role resolution for a completed section polygon: a
/// loop of the 2-loop null face is the IN copy iff the region faces
/// holding its chords' mates lie inside the OTHER operand, read by the
/// cell-dimension witness ladder ([`complex_side`]) against the
/// pristine other operand. Probing waits for quiescence, so no
/// crossing runs through a region face and the ladder's premise holds.
/// Strut side labels are not consulted. They are derived like every
/// null half's (the module docs' sense theorem; a ring strut is minted
/// by the same rule), and they fix which way each loop's chords run, so
/// reading the roles from geometry alone keeps the zip's
/// [`BooleanError::SeamOrientation`] a check of the labels against an
/// independent reading rather than against themselves.
///
/// What this question adds to the ladder is [`loop_roles`]: the two
/// loops' regions flank the seam, so their sides are opposite.
///
/// **A loop in the gap of the other's slit reads Out**, where neither loop
/// reads a side and no witness met a limit, the one case [`loop_roles`]
/// would refuse [`JoinError::SectionLoopUndecided`]; a limit keeps
/// its refusal. Two poses come to such a loop, and the ladder reads neither
/// loop of either, since the flush regions lie on the other boundary:
/// - the other solid glues away the face a slit or ring of its lies in, and
///   `side`'s face flush with it is cut along the slit's two edges, so one
///   loop's regions are the slivers between them, faces of no area;
/// - `side`'s edge lies along the slit, its two faces flush with the slit's
///   two walls, as a cavity's own tool has them, and one loop runs out and
///   back along the edge with no region beside it.
///
/// A slit is a gap of no width in its face, opening on the region between
/// its two walls, which the other solid's material does not fill (tier
/// 3: the material about the line is the two wedges, face | wall a and
/// wall b | face). So the loop, which holds no area across that gap, lies
/// outside the other solid, and the flush region on the opposite side.
///
/// Two readings tell it, and neither covers the other. A sliver is read by the
/// slit that it lies along, however the walls lean ([`sliver_along_a_slit`]).
/// A loop with no region beside it has no slit to name, and is read by the
/// material about its chords, where the direction out of `side`'s own material
/// lies in the gap ([`lies_in_a_gap`]).
///
/// Where the op keeps the sliver, the output stage pairs the slit's two
/// walls across it into one edge ([`super::slit::merge_slivers`]); where
/// it keeps the flush region instead, the fate stage cuts the dropped
/// one of the two flush faces (`fate::cut`).
///
/// **A loop whose regions no witness reads** reads its regions' germs
/// at its seam instead ([`seam_germ_side`]), where a limit met nothing:
/// a region face narrower than the band holds no point off it.
///
/// **A point inside a spline region face is asked only where no section loop
/// may be left uncut** ([`UncutLoops`]). It speaks for the whole of its region
/// where nothing crosses the region, and may lie past a loop that the join
/// left uncut, on the other side of the boundary.
fn resolve_roles_geometric<T: Decide + crate::props::AtRestPolicy>(
    (red, uncut): (&BooleanReduction<T>, UncutLoops),
    side: Operand,
    (own_pristine, other_pristine): (&Indexed<'_, T>, &Indexed<'_, T>),
    face: FaceKey,
    (outer, ring): (LoopKey, LoopKey),
    band: Band,
    tol: Tol,
) -> Result<(LoopKey, LoopKey), BooleanError> {
    let body = match side {
        Operand::A => &red.a,
        Operand::B => &red.b,
    };
    // The premise: the regions are read once every polygon is cut, so no
    // crossing that the join cut runs through one. A section loop inside a
    // region's face is not among those: where the guard did not exclude one the
    // operation refuses ([`super::shell_witness`], "On the crossings path").
    //
    // No lines are handed in: a cut region leaves the other boundary along
    // the chords it was cut by, and those are read below, where no point of
    // either loop's regions finds a side ([`seam_germ_side`]). Two cases are
    // left and refuse [`JoinError::SectionLoopUndecided`]: regions flush
    // along every chord of both loops that part from the boundary further on,
    // and chords that two sheets of the other hold
    // (`work/boxfinish/a-union-on-a-rim-that-two-sheets-hold-refuses-at-the-role-read.md`).
    let read = |l: LoopKey, rungs: Rungs| -> Result<Against, BooleanError> {
        complex_side(
            body,
            &region_faces(body, face, l)?,
            Asked::Region(rungs),
            (other_pristine, side.other()),
            band,
            tol,
        )
    };
    let below = Rungs::BelowSpline;
    let (mut o, mut r) = (read(outer, below)?, read(ring, below)?);
    // Only where [`loop_roles`] would refuse `SectionLoopUndecided`:
    // a limit or a cap either loop's witnesses met still refuses as its own.
    let undecided = |x: &Against| match x {
        Against::Off(_) => false,
        Against::NoSide => true,
        Against::Undecided(t) => !t.kept.met_a_limit_or_cap(),
    };
    if undecided(&o) && undecided(&r) {
        if sliver_along_a_slit(red, side, face, ring)? {
            r = Against::Off(Strict::Out);
        } else if sliver_along_a_slit(red, side, face, outer)? {
            o = Against::Off(Strict::Out);
        }
    }
    if undecided(&o) && undecided(&r) {
        let both = ((own_pristine, side), (other_pristine, side.other()));
        if lies_in_a_gap(body, face, ring, both, band)? {
            r = Against::Off(Strict::Out);
        } else if lies_in_a_gap(body, face, outer, both, band)? {
            o = Against::Off(Strict::Out);
        }
    }
    if undecided(&o) && undecided(&r) {
        for (l, reading) in [(outer, &mut o), (ring, &mut r)] {
            if let Some(s) = seam_germ_side(body, face, l, (other_pristine, side.other()), band)? {
                *reading = match s {
                    SideCode::In => Against::Off(Strict::In),
                    SideCode::Out => Against::Off(Strict::Out),
                    SideCode::On => continue,
                };
            }
        }
    }
    if uncut == UncutLoops::Excluded && undecided(&o) && undecided(&r) {
        for (l, reading) in [(outer, &mut o), (ring, &mut r)] {
            if let side @ Against::Off(_) = read(l, Rungs::SplineAlone)? {
                *reading = side;
            }
        }
    }
    loop_roles(face, (outer, o), (ring, r))
}

/// Whether every region face flanking section loop `l` of null face
/// `face`, on `side`, is a sliver ([`super::slit::sliver_halves`]) along
/// one slit or ring of the other operand's: both its ends are tips of
/// that operand's slits in one face ([`slit_tip_on`]), so its one
/// segment is the slit's line. A slit of `side`'s own at the same places
/// says nothing against it, and is not asked for.
fn sliver_along_a_slit<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    side: Operand,
    face: FaceKey,
    l: LoopKey,
) -> Result<bool, BooleanError> {
    let body = clone_of(red, side);
    let places = Places::of(red);
    let mut slit = None;
    for f in region_faces(body, face, l)? {
        let Some(halves) = super::slit::sliver_halves(body, f) else {
            return Ok(false);
        };
        let tips = halves.map(|h| {
            body.get_half_edge(h)
                .and_then(|d| slit_tip_on(&places, side.other(), side, &[d.start]))
        });
        match tips {
            [Some(a), Some(b)] if a == b && slit.is_none_or(|s| s == a) => {
                slit = Some(a);
            }
            _ => return Ok(false),
        }
    }
    Ok(slit.is_some())
}

/// **Whether section loop `l` of null face `face`, a loop that holds no
/// area, lies in the gap that a slit of the other operand's opens in its
/// face**: nothing flanks it but slivers ([`super::slit::sliver_halves`]), or
/// nothing at all, where both halves of each of its chords lie on `face`
/// itself, and each of its chords lies in the gap ([`in_a_gap`]). A loop of no
/// chord, a strut's scaffolding alone, is in none.
fn lies_in_a_gap<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    l: LoopKey,
    both: (Of<'_, '_, T>, Of<'_, '_, T>),
    band: Band,
) -> Result<bool, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let regions = region_faces(body, face, l)?;
    if !regions
        .into_iter()
        .all(|f| super::slit::sliver_halves(body, f).is_some())
    {
        return Ok(false);
    }
    let mut chords = false;
    for half in section_halves(body, l)? {
        let record = body
            .get_half_edge(half)
            .ok_or(desync("section half no longer resolves"))?;
        let edge = body.linked_edge(record.edge, crate::entity::EntityId::HalfEdge(half), "edge");
        // A null edge has no carrier, and lies on neither boundary.
        let Some(curve) = edge.certified() else {
            continue;
        };
        // question-mark: not-a-search — every chord is asked, and one read in band is a no.
        if !in_a_gap(curve, both, band)? {
            return Ok(false);
        }
        chords = true;
    }
    Ok(chords)
}

/// An operand's pristine body, and which it is.
type Of<'a, 'b, T> = (&'a Indexed<'b, T>, Operand);

/// The sheets of `of`'s boundary that hold `q` ([`sheets_at`]), where one or
/// two do: none where more do, `q` is at a corner, or one does not read.
fn two_sheets_at<T: crate::props::AtRestPolicy>(
    of: Of<'_, '_, T>,
    q: Point3<T>,
    band: Band,
) -> Result<Vec<Held<T::Value>>, BooleanError> {
    let read = sheets_at((of.0, of.1), of.0.near().holding(q), q, 2, band)?;
    Ok(read.ok().flatten().unwrap_or_default())
}

/// **Whether a chord lies in a gap between two wedges of the other operand's
/// material**, read at the chord's middle ([`sheets_at`]): two edges of the
/// other hold that point, and the direction that leaves this operand's own
/// material there, and its opposite, each leave both wedges. The direction is
/// the outward normal of the one face that holds the point, or the sum of the
/// two faces' of the one edge that does.
///
/// Two wedges leave a gap on either side of them (tier 3). This operand's
/// material fills the one or stands flush with it, and the chord's loop, which
/// holds no area, is in the other. A gap that the direction does not lie in is
/// not read here: a cavity that leans, one the operand's material fills past a
/// wall, or one with a third wedge on the line.
///
/// One point speaks for the chord: its loop crosses no boundary, so it is on
/// one side of the other operand from end to end.
///
/// A reading that refuses, or is in band, claims nothing: the loop then
/// refuses [`JoinError::SectionLoopUndecided`].
fn in_a_gap<T: crate::props::AtRestPolicy>(
    chord: &geom_brep::EdgeCurve<T>,
    (own, other): (Of<'_, '_, T>, Of<'_, '_, T>),
    band: Band,
) -> Result<bool, BooleanError> {
    let (t0, t1) = chord.params();
    let tm = geom::mid_param(t0, t1);
    let (q, along) = (chord.carrier().eval(tm), chord.carrier().deriv(tm));
    let extent = (along.norm() * (t1 - t0).abs()).without_tangent();
    let away = match two_sheets_at(own, q, band)?[..] {
        [Held::Face(n)] => n,
        [
            Held::Edge {
                normals: [a, b], ..
            },
        ] => (a + b).normalize(),
        _ => return Ok(false),
    };
    let wedges = two_sheets_at(other, q, band)?;
    let two = matches!(wedges[..], [Held::Edge { .. }, Held::Edge { .. }]);
    let leaves = |held: &Held<T::Value>| {
        [away, -away]
            .into_iter()
            .all(|into| held_side(other.0, *held, into, extent, band) == Some(SideCode::Out))
    };
    Ok(two && wedges.iter().all(leaves))
}

/// **The side a section loop's regions leave its seam on**, where no
/// witness of theirs decides. A chord lies on the other boundary; where
/// the point of its carrier at its mid-parameter lies strictly inside
/// one face `F` of `other`, the material beside it is the half-space
/// behind `F`, and the region face `R` the chord's mate bounds leaves
/// the chord along its inward direction ([`crate::stands::inward`]):
/// `R`'s outward normal there crossed with the carrier's tangent there,
/// oriented along the mate. A line chord on a planar `R` reads so too,
/// its tangent its direction and `R`'s normal its plane's. `R` crosses
/// no surface of `other` (probing waits for quiescence), so near the
/// chord it lies on the side of `F` that direction points to: Out where
/// its dot with `F`'s outward normal is positive, In where negative,
/// levered by the chord's extent along its carrier (exact for a line
/// and a circle), so a long arc reads at its length and a closed chord,
/// its two ends one point, reads as any other.
///
/// Where that point lies inside an edge of `other` instead (a cap laid on
/// a cap, whose chords run along the other's rim), the material beside it
/// is the edge's wedge, and the direction is read against both of the
/// edge's faces with the edge's convexity ([`wedge_side`],
/// [`crate::edge_wedge()`]).
///
/// What reads nothing:
/// - Zero, a region flush with `F` or tangent to it along the chord (a
///   graze, whose side is the second order's);
/// - a point at a corner of `other`, or that no one face or edge holds,
///   or any margin in band;
/// - a null edge, a strut's scaffolding, which has no carrier and lies
///   on neither boundary;
/// - a region normal the point's reading refuses (in band of its
///   surface, at a cone's apex).
///
/// Every chord that reads is read, so where the chord walk starts
/// cannot matter.
///
/// A planar region face whose rim lies on the other boundary holds no
/// witness off the band where it is narrower than `2Kε`, and its one
/// interior candidate may lie in band where it is wider; its germ is the
/// angle of two carriers that cross. The dihedral's lever door
/// (`geom_brep::classify_dihedral`) does not serve: it reads `|sin θ|`,
/// whether two carriers cross, and not which side of one the other
/// leaves to.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where two chords read the
/// loop's regions on opposite sides: they flank one crossing, so that is
/// a kernel defect; and where a chord's point reads definitely off the
/// surface of the region it bounds. [`BooleanError::JoinDesync`] where
/// the chord's edge, curve or region no longer resolves. And the walk's
/// and [`holding_side`]'s own.
fn seam_germ_side<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    l: LoopKey,
    (other, other_is): (&Body<T>, Operand),
    band: Band,
) -> Result<Option<SideCode>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    // Every chord is read and every decided chord must give one side
    // ([`climb_agreeing`]); a chord that reads nothing (a strut, a region
    // normal or a germ in band, no face of `other` holding its point)
    // passes or is kept, and where none decides the loop is left to the
    // witness ladder.
    let chord =
        |(mate, region): (HalfEdgeKey, FaceKey)| -> Rung<Result<SideCode, BooleanError>, ()> {
            let resolved = (|| {
                let m = body
                    .get_half_edge(mate)
                    .ok_or(desync("section mate no longer resolves"))?;
                let edge =
                    body.linked_edge(m.edge, crate::entity::EntityId::HalfEdge(mate), "edge");
                let curve = edge.certified();
                Ok((edge.record().he_plus, curve))
            })();
            let (he_plus, curve) = match resolved {
                Ok(read) => read,
                Err(e) => return Rung::Aborts(Err(e)),
            };
            // A null edge is a strut's scaffolding: it has no carrier and
            // lies on neither boundary, so it is no chord of the seam.
            let Some(curve) = curve else {
                return Rung::Passes;
            };
            let (t0, t1) = curve.params();
            let tm = geom::mid_param(t0, t1);
            let mid = curve.carrier().eval(tm);
            let d = curve.carrier().deriv(tm);
            let d = if mate == he_plus { d } else { -d };
            // The chord's extent along its carrier, exact for a line and a
            // circle: the lever its germ is read at. A closed chord, its two
            // ends one point, reads by it as any other.
            let extent = d.norm() * (t1 - t0).abs();
            let n_r = match held_normal(body, region, mid, band, REGION_GONE) {
                Ok(Ok(n_r)) => n_r,
                // A region on a spline sheet has no normal arm at a point,
                // and the chord lies on its boundary, where a placement
                // finds no in-trim foot: a limit
                // (`work/cleavetail/a-section-chord-on-a-spline-region-reads-no-region-normal`).
                Ok(Err(why @ HoldingUnread::Spline)) => {
                    return Rung::refused(why, HoldingUnread::refusal, |why| Err(why.aborted()))
                        .map_kept(|_| ());
                }
                Ok(Err(HoldingUnread::Placement { .. } | HoldingUnread::Trim)) => {
                    return Rung::Aborts(Err(BooleanError::ClassificationInvariant {
                        what: "a region's normal reading answered as a placement",
                    }));
                }
                Err(e) => return Rung::Aborts(Err(e)),
                // A normal refused in band or at a limit is kept; an abort
                // is answered by its own row. No row is assumed away:
                // a horn or spindle torus here is the operand's invalid
                // input, not a kernel fault, whichever door it came
                // through (`OverBase`'s "A tier-3 premise at a dual").
                Ok(Err(HoldingUnread::Normal { why, .. })) => {
                    return match why.standing() {
                        Ok(standing) => standing.rung(why),
                        Err(abort) => Rung::Aborts(Err(BooleanError::of_aborted_normal(
                            abort,
                            "a section chord's point reads off the surface of the region it \
                             bounds",
                        ))),
                    }
                    .map_kept(|_| ());
                }
            };
            let into_region = crate::stands::inward(n_r, d.normalize());
            let held = match holding_side((other, other_is), mid, band) {
                Ok(Ok(Some(held))) => held,
                Ok(Ok(None)) => return Rung::Passes,
                Ok(Err(why)) => {
                    return Rung::refused(why, HoldingUnread::refusal, |why| Err(why.aborted()))
                        .map_kept(|_| ());
                }
                Err(e) => return Rung::Aborts(Err(e)),
            };
            held_side(
                other,
                held,
                into_region.map(Real::without_tangent),
                extent.without_tangent(),
                band,
            )
            .map_or(Rung::Passes, |read| Rung::Answers(Ok(read)))
        };
    let pairs = region_halves(body, face, l)?;
    let same = |a: &Result<SideCode, BooleanError>, b: &Result<SideCode, BooleanError>| matches!((a, b), (Ok(x), Ok(y)) if x == y);
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    match climb_agreeing::<T, _, _, _>(pairs, chord, same) {
        Ok(Climb::Answered { answer, .. }) => answer.map(Some),
        // No chord decided: the loop is left to `loop_roles`, whose
        // refusal `SectionLoopUndecided` carries no reading, so the ranked
        // one kept here is dropped (registered on
        // `work/standing/value-discards-read-a-refusal-as-nothing-found.md`).
        Ok(Climb::Passed | Climb::Undecided(_)) => Ok(None),
        Err(_) => Err(BooleanError::ClassificationInvariant {
            what: "a section loop's chords read its regions on both sides of the other operand",
        }),
    }
}

/// The side of a face of outward normal `n_f` a region leaves a chord
/// of extent `len` to, along `into_region` ([`seam_germ_side`]): Out
/// where their dot reads positive levered by that extent, In where
/// negative, and nothing where it reads Zero (a region flush with the
/// face or tangent to it along the chord) or in band.
fn germ_side<T: Decide>(
    into_region: Vec3<T>,
    n_f: Vec3<T>,
    len: T,
    band: Band,
) -> Option<SideCode> {
    germ_read(
        GermJoinUnraisedRead::SeamGermSide,
        into_region,
        n_f,
        len,
        band,
    )
    .ok()
    .flatten()
}

/// The side of a face of outward normal `n_f` a direction `into` leaves
/// it to, levered by `len`, under the caller's `name`: `None` along the
/// face.
///
/// # Errors
///
/// The escalation of a side in band.
fn germ_read<T: Decide, N: geom_core::decision::Names>(
    name: N,
    into: Vec3<T>,
    n_f: Vec3<T>,
    len: T,
    band: Band,
) -> Result<Option<SideCode>, N::Escalation> {
    Ok(match decide(name, Margin::of(into.dot(n_f) * len), band)? {
        Sign::Positive => Some(SideCode::Out),
        Sign::Negative => Some(SideCode::In),
        Sign::Zero => None,
    })
}

/// **The side of a body a direction leaves a point of its edge to**, from
/// the sides it leaves the edge's two faces to (`None`: a graze or a
/// margin in band) and the edge's convexity, asked only where the two do
/// not agree. To first order the material beside a convex edge is where
/// both faces' insides meet, and beside a concave one where either lies.
/// So at a convex edge one face's Out settles the direction and one
/// face's In does not; at a concave edge one In settles it and one Out
/// does not. An edge that is no decided crease (smooth, a cusp, in band)
/// has only the sides both faces agree on.
///
/// The corner readings do not answer this one
/// ([`crate::validate::wedge_holds_named`],
/// [`crate::star::corner::corner_holds`]): they place a side among the
/// edges leaving a vertex, turning in one face's plane about its normal,
/// and here the material lies between two faces at a point with no vertex.
fn wedge_side(
    [a, b]: [Option<SideCode>; 2],
    convexity: impl FnOnce() -> Option<geom_brep::Convexity>,
) -> Option<SideCode> {
    if a == b {
        return a;
    }
    let settles = match convexity()? {
        geom_brep::Convexity::Convex => SideCode::Out,
        geom_brep::Convexity::Concave => SideCode::In,
    };
    [a, b].contains(&Some(settles)).then_some(settles)
}

/// The side of `other` a direction `into`, levered by `len`, leaves a
/// point of its boundary to: against the one face holding the point
/// ([`germ_side`]), or against the wedge of the edge holding it
/// ([`wedge_side`]), whose convexity is the whole edge's
/// ([`crate::edge_wedge()`]).
fn held_side<T: crate::props::AtRestPolicy>(
    other: &Body<T>,
    held: Held<T::Value>,
    into: Vec3<T::Value>,
    len: T::Value,
    band: Band,
) -> Option<SideCode> {
    let of_face = |n_f| germ_side(into, n_f, len, band);
    match held {
        Held::Face(n_f) => of_face(n_f),
        Held::Edge { edge, normals } => {
            wedge_side(normals.map(of_face), || convexity(other, edge, band))
        }
    }
}

/// The side read beside a line, and the line, an edge of its operand's
/// ([`beside_line`]).
pub(super) type BesideLine = (Strict, (Operand, EdgeKey));

/// Which way across a line a face is read ([`beside_line`]): to the left of
/// the line's own carrier about the face's outward normal, or to its right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Across {
    /// To the left, where a half-edge along the carrier has its face.
    Left,
    /// To the right.
    Right,
}

/// A line along which a face can leave the other operand's boundary.
#[derive(Clone, Copy)]
pub(super) enum Line<'a, T: Real> {
    /// One of the edges that bound the face.
    Own(EdgeKey),
    /// An edge of the other operand's working copy that rides the face
    /// ([`super::BooleanReduction::riding`]).
    Riding(&'a Body<T>, EdgeKey),
}

/// **The side of `other` that `face` leaves a line on its boundary to**, as a
/// rung: `way` across `line`, in the face, from `line`'s midpoint, levered by
/// its extent along its carrier. A riding edge is read only where the face
/// holds it.
///
/// It is read against each sheet of `other` that holds the point
/// ([`sheets_at`]): a solid that touches itself along the line holds it by two
/// edges, or by an edge and a face, and its material there is what lies in
/// any of them. So into one of them is in, out of each is out, and along one
/// with none entered is along the boundary, which passes. So does a line that
/// no sheet holds. The answer names `line`, so that two lines that differ are
/// both named.
///
/// **The premise: the sheets' wedges of material are disjoint.** Two of a
/// solid's own along one line are. A void's edge that lies in the outer face
/// from within breaks it, since the face's inside holds the void's wedge. No
/// answer rests on such a body today: no boolean is known to build one (it
/// parts the face at the edge, or refuses [`BooleanError::CoincidentWedges`]),
/// and one that is handed in was seen to refuse before this is asked
/// ([`BooleanError::PartnerAlongFace`], [`BooleanError::VertexReadTwice`]).
///
/// **The midpoint speaks for the line.** The sweep split each edge of either
/// operand wherever it enters or leaves a face of the other, so between its
/// ends it lies in the same sheets throughout. Where a split is missing, the
/// midpoint is still a point of both boundaries, or is read off the face and
/// passes, and what the face does beside it is its side there. Where nothing
/// crosses the shell, which is the caller's premise, that is the shell's side
/// too. So a missing split can leave the shell with none, which refuses, and
/// gives no wrong one.
///
/// **A reading with no bound passes**: a face with no normal at the point (a
/// spline's), or a trim no door reads. Every member of a box meets it alike.
/// Kept is what a member could read and is not read here: a sheet's side in
/// band that the others do not settle, a placement in band, or a corner of
/// `other` at the point.
pub(super) fn beside_line<T: crate::props::AtRestPolicy>(
    (other, other_is): (&Indexed<'_, T>, Operand),
    line: Line<'_, T>,
    (body, face): (&Body<T>, FaceKey),
    way: Across,
    band: Band,
) -> Rung<Result<BesideLine, BooleanError>, ()> {
    const GONE: &str = "a line of a shell's face no longer resolves";
    let refused = |why: HoldingUnread| {
        let rung = Rung::refused(why, HoldingUnread::refusal, |why| Err(why.aborted()));
        match rung.map_kept(|_| ()) {
            Rung::Blocked(()) | Rung::Capped(()) => Rung::Passes,
            rung => rung,
        }
    };
    let (holder, edge, of) = match line {
        Line::Own(edge) => (body, edge, other_is.other()),
        Line::Riding(working, edge) => (working, edge, other_is),
    };
    let Some(curve) = holder.edge(edge).and_then(|e| e.certified()) else {
        return Rung::Aborts(Err(BooleanError::JoinDesync { what: GONE }));
    };
    let (t0, t1) = curve.params();
    let tm = geom::mid_param(t0, t1);
    let (mid, d) = (curve.carrier().eval(tm), curve.carrier().deriv(tm));
    let len = (d.norm() * (t1 - t0).abs()).without_tangent();
    if matches!(line, Line::Riding(..)) {
        match placed_in((body, other_is.other()), face, mid, band) {
            Ok(true) => {}
            Ok(false) => return Rung::Passes,
            Err(why) => return refused(why),
        }
    }
    let normal = match held_normal(body, face, mid, band, GONE) {
        Ok(Ok(n)) => n,
        Ok(Err(why)) => return refused(why),
        Err(e) => return Rung::Aborts(Err(e)),
    };
    let left = crate::stands::inward(normal, d.normalize());
    let into = match way {
        Across::Left => left,
        Across::Right => -left,
    };
    match out_of_boundary((other, other_is), mid, (into, len), band) {
        Ok(Rung::Answers(side)) => Rung::Answers(side.map(|side| (side, (of, edge)))),
        Ok(Rung::Aborts(side)) => Rung::Aborts(side.map(|side| (side, (of, edge)))),
        Ok(Rung::InBand(())) => Rung::InBand(()),
        Ok(Rung::Unsettled(())) => Rung::Unsettled(()),
        Ok(Rung::Passes | Rung::Blocked(()) | Rung::Capped(())) => Rung::Passes,
        Err(why) => refused(why),
    }
}

/// The side of `other` that the direction `into` leaves the point `q` of its
/// boundary to, levered by `len`, over every sheet that holds the point
/// ([`beside_line`]).
///
/// # Errors
///
/// A placement or a normal refused ([`sheets_at`]).
pub(super) fn out_of_boundary<T: crate::props::AtRestPolicy>(
    (other, other_is): (&Indexed<'_, T>, Operand),
    q: Point3<T>,
    (into, len): (Vec3<T>, T::Value),
    band: Band,
) -> Result<Rung<Result<Strict, BooleanError>, ()>, HoldingUnread> {
    let sheets = match sheets_at(
        (other, other_is),
        other.near().holding(q),
        q,
        usize::MAX,
        band,
    ) {
        Ok(read) => read?,
        Err(e) => return Ok(Rung::Aborts(Err(e))),
    };
    let Some(sheets) = sheets else {
        return Ok(Rung::Unsettled(()));
    };
    let into = into.map(Real::without_tangent);
    let read = |held| {
        side_of((other, band), held, |n| {
            germ_read(ShellWitnessRead::BesideLine, into, n, len, band).map_err(|_| ())
        })
    };
    let sides: Vec<_> = sheets.into_iter().map(read).collect();
    Ok(if sides.contains(&Ok(Some(SideCode::In))) {
        Rung::Answers(Ok(Strict::In))
    } else if sides.contains(&Err(())) {
        Rung::InBand(())
    } else if !sides.is_empty() && sides.iter().all(|s| *s == Ok(Some(SideCode::Out))) {
        Rung::Answers(Ok(Strict::Out))
    } else {
        Rung::Passes
    })
}

/// The side of one sheet of `other` a direction leaves it to, `of_face` its
/// side of a face of the sheet by its normal: `None` along the sheet.
///
/// # Errors
///
/// Where a face's side is not read and the other face does not settle it, or
/// the two read apart about an edge whose convexity is not.
fn side_of<T: crate::props::AtRestPolicy>(
    (other, band): (&Body<T>, Band),
    held: Held<T::Value>,
    of_face: impl Fn(Vec3<T::Value>) -> Result<Option<SideCode>, ()>,
) -> Result<Option<SideCode>, ()> {
    match held {
        Held::Face(n) => of_face(n),
        Held::Edge { edge, normals } => {
            let read = normals.map(of_face);
            let mut unread = read.contains(&Err(()));
            let side = wedge_side(read.map(|r| r.ok().flatten()), || {
                let read = convexity(other, edge, band);
                unread |= read.is_none();
                read
            });
            if side.is_none() && unread {
                Err(())
            } else {
                Ok(side)
            }
        }
    }
}

/// Whether the material beside `edge` of `other` is where both its faces'
/// insides meet or where either lies, the whole edge's
/// ([`crate::edge_wedge()`]); `None` where it is no decided crease.
fn convexity<T: crate::props::AtRestPolicy>(
    other: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Option<geom_brep::Convexity> {
    match crate::edge_wedge(other, edge, band) {
        Some(geom_brep::WedgeVerdict::Crease { convexity, .. }) => Some(convexity),
        _ => None,
    }
}

/// Where a point lies on a body's boundary, with the outward normals
/// there at the scalar `V`.
#[derive(Clone, Copy, Debug)]
enum Held<V: geom_core::Real> {
    /// Strictly inside one face.
    Face(Vec3<V>),
    /// Inside one edge, with its two faces' normals. Where one face has the
    /// edge on both its sides (a wrap edge), its one normal is read twice.
    Edge {
        edge: EdgeKey,
        normals: [Vec3<V>; 2],
    },
}

/// What of `other`'s boundary holds `q`, where one sheet of it does
/// ([`sheets_at`]): `Ok(None)` where nothing does, `q` is at a corner, or two
/// sheets hold it, one of which does not say where its material is.
///
/// # Errors
///
/// As [`sheets_at`].
fn holding_side<T: crate::props::AtRestPolicy>(
    other: (&Body<T>, Operand),
    q: Point3<T>,
    band: Band,
) -> Result<HeldRead<Held<T::Value>>, BooleanError> {
    let one = |held: Option<Vec<_>>| held.and_then(|held| held.into_iter().next());
    let faces = other.0.faces().map(|(f, _)| f);
    sheets_at(other, faces, q, 1, band).map(|read| read.map(one))
}

/// Whether `face` of `body` holds `q` strictly inside.
///
/// # Errors
///
/// A placement refused, or a trim no door reads.
fn placed_in<T: geom_brep::ScalarLanes>(
    (body, is): (&Body<T>, Operand),
    face: FaceKey,
    q: Point3<T>,
    band: Band,
) -> Result<bool, HoldingUnread> {
    use crate::contain::{CurvedPlacement, FaceContainment};
    let name = GermJoinUnraisedRead::HoldsPoint;
    match crate::contain::face_placement_charted(body, face, q, band, name) {
        Ok((CurvedPlacement::Trim(Some(at)), _)) => Ok(matches!(at, FaceContainment::In)),
        Ok((CurvedPlacement::OffCarrier, _)) => Ok(false),
        Ok((CurvedPlacement::Trim(None), _)) => Err(HoldingUnread::Trim),
        Err(why) => Err(HoldingUnread::Placement {
            operand: is,
            face,
            why,
        }),
    }
}

/// What was read of a point on the boundary, as [`holding_side`] or
/// [`sheets_at`] says: `None` where a corner stands there or more sheets hold
/// it than were asked for, or the refusal carried.
type HeldRead<R> = Result<Option<R>, HoldingUnread>;

/// **Each sheet of `other`'s boundary that holds `q`**, no more than
/// `most`, by `q`'s placement in each of `faces`, every face of `other` or
/// those near `q` ([`crate::contain::face_placement_charted`]), with the outward normals
/// there on the value channel, since they are read to decide a side
/// ([`held_side`], [`beside_line`]):
/// - each face that holds `q` strictly inside, a spline face's normal
///   read at the in-trim foot the placement found ([`spline_held_normal`]);
/// - each edge whose interior holds `q`, with both its faces' normals
///   there ([`edge_side_normal`]);
/// - `Ok(None)` where `q` is at a corner, or more than `most` hold it;
/// - the refusal, carried ([`HoldingUnread`]), where a placement or a
///   holding face's normal did not read.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] where the holding face, placed, no
/// longer resolves when its normal is read ([`held_normal`],
/// [`spline_held_normal`]).
///
/// # Panics
///
/// Where the placement door answers that a face of `other` it walks is
/// stale, as [`super::ops::place_witness`] does.
fn sheets_at<T: crate::props::AtRestPolicy>(
    (other, other_is): (&Body<T>, Operand),
    near: impl IntoIterator<Item = FaceKey>,
    q: Point3<T>,
    most: usize,
    band: Band,
) -> Result<HeldRead<Vec<Held<T::Value>>>, BooleanError> {
    use crate::contain::{CurvedPlacement, FaceContainment, PlacementError};
    let mut faces = Vec::new();
    let mut edges = Vec::new();
    for f in near {
        match crate::contain::face_placement_charted(
            other,
            f,
            q,
            band,
            GermJoinUnraisedRead::HoldsPoint,
        ) {
            Ok((CurvedPlacement::Trim(Some(FaceContainment::In)), uv)) => faces.push((f, uv)),
            Ok((
                CurvedPlacement::OffCarrier | CurvedPlacement::Trim(Some(FaceContainment::Out)),
                _,
            )) => {}
            // Every face is asked, so two edges that coincide, whose
            // bodies' wedges are two, are both seen.
            Ok((CurvedPlacement::Trim(Some(FaceContainment::OnEdge(edge))), _)) => {
                if !edges.contains(&edge) {
                    edges.push(edge);
                }
            }
            Ok((CurvedPlacement::Trim(Some(FaceContainment::OnVertex(_))), _)) => {
                return Ok(Ok(None));
            }
            Ok((CurvedPlacement::Trim(None), _)) => return Ok(Err(HoldingUnread::Trim)),
            Err(PlacementError::Door(super::ContainError::StaleFace(face))) => {
                crate::contain::driver_face_stale(face)
            }
            Err(why) => {
                return Ok(Err(HoldingUnread::Placement {
                    operand: other_is,
                    face: f,
                    why,
                }));
            }
        }
        if faces.len() + edges.len() > most {
            return Ok(Ok(None));
        }
    }
    let mut held = Vec::with_capacity(faces.len() + edges.len());
    for edge in edges {
        let sides = crate::readback::edge_sides(other, edge)
            .map_err(|_| BooleanError::JoinDesync { what: HOLDER_GONE })?;
        let mut normals = [Vec3::zero(); 2];
        for (n, side) in normals.iter_mut().zip([sides.plus, sides.minus]) {
            // question-mark: not-a-search — an edge's two faces: the wedge needs both normals.
            match edge_side_normal(other, edge, side, q, band)? {
                Ok(read) => *n = read,
                Err(why) => return Ok(Err(why)),
            }
        }
        held.push(Held::Edge { edge, normals });
    }
    for (face, uv) in faces {
        // question-mark: not-a-search — every sheet at the point is part of the answer.
        let normal = match (held_normal(other, face, q, band, HOLDER_GONE)?, uv) {
            (Err(HoldingUnread::Spline), Some(uv)) => {
                // question-mark: not-a-search — every sheet at the point is part of the answer.
                spline_held_normal(other, face, uv, q, band)?
            }
            (n, _) => n.map(|n| n.map(Real::without_tangent)),
        };
        match normal {
            Ok(n) => held.push(Held::Face(n)),
            Err(why) => return Ok(Err(why)),
        }
    }
    Ok(Ok(Some(held)))
}

/// **A spline holding face's outward normal at the in-trim foot `uv`
/// its placement read `q` at**
/// ([`crate::face_normal::spline_outward_normal_at`]). The placement
/// returns the first in-trim cell it decides and certifies nothing
/// about a second in-trim sheet within the band of `q`, so this reads
/// that one sheet's normal as the face's
/// (`work/splice/the-spline-placement-read-certifies-no-second-in-trim-foot`).
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] where `held` no longer resolves to a
/// spline face on a surface: its placement just read a chart point on
/// one.
fn spline_held_normal<T: Decide>(
    other: &Body<T>,
    held: FaceKey,
    uv: (f64, f64),
    q: Point3<T>,
    band: Band,
) -> Result<Result<Vec3<T::Value>, HoldingUnread>, BooleanError> {
    use crate::face_normal::SplineNormalError;
    match crate::face_normal::spline_outward_normal_at(other, held, uv, q, band) {
        Ok(n) => Ok(Ok(n.vec())),
        Err(SplineNormalError::At(why)) => Ok(Err(HoldingUnread::Normal { why })),
        Err(
            SplineNormalError::StaleFace
            | SplineNormalError::NotSpline
            | SplineNormalError::PendingChart,
        ) => Err(BooleanError::JoinDesync { what: HOLDER_GONE }),
    }
}

/// **The outward normal at `q`, inside `edge`, of the face on one side of
/// it**: a spline face's where the edge's image on its chart puts `q`
/// ([`crate::edge_wedge::spline_image`]), any other's at the point
/// ([`held_normal`]). A spline face with no image of the edge has no normal
/// here ([`HoldingUnread::Spline`]). The census reads the same normal for a
/// wedge's sheets (`census.rs`, the `normal` of `wedge`), off the image the
/// face stores alone and at the edge's stored parameter; this one takes a
/// derived image too, since a slit's edge may store none.
///
/// # Errors
///
/// As [`held_normal`].
fn edge_side_normal<T: crate::props::AtRestPolicy>(
    other: &Body<T>,
    edge: EdgeKey,
    side: crate::readback::EdgeSide,
    q: Point3<T>,
    band: Band,
) -> Result<Result<Vec3<T::Value>, HoldingUnread>, BooleanError> {
    use crate::face_normal::SplineNormalError;
    use geom_brep::curve_pair::{Hit, Span};
    let gone = BooleanError::JoinDesync { what: HOLDER_GONE };
    let charted = other
        .face(side.face)
        .and_then(|f| f.surface().ok())
        .is_some_and(|s| s.spline_chart().is_some());
    if !charted {
        let read = held_normal(other, side.face, q, band, HOLDER_GONE)?;
        return Ok(read.map(|n| n.map(Real::without_tangent)));
    }
    let Some(curve) = other.edge(edge).and_then(|e| e.certified()) else {
        return Err(gone);
    };
    let (t0, t1) = curve.params();
    let hit = Span::new(curve.carrier(), (t0, t1)).contact(q, geom::mid_param(t0, t1), band);
    let Ok(Some(Hit::On { t, .. })) = hit else {
        return Ok(Err(HoldingUnread::Spline));
    };
    let Some(image) = crate::edge_wedge::spline_image(other, side.half_edge, band) else {
        return Ok(Err(HoldingUnread::Spline));
    };
    let uv = image.eval(t);
    match crate::face_normal::spline_outward_normal_on_image(
        other,
        side.face,
        (uv.x, uv.y),
        q,
        band,
    ) {
        Ok(n) => Ok(Ok(n.vec().map(Real::without_tangent))),
        Err(SplineNormalError::At(why)) => Ok(Err(HoldingUnread::Normal { why })),
        Err(
            SplineNormalError::StaleFace
            | SplineNormalError::NotSpline
            | SplineNormalError::PendingChart,
        ) => Err(gone),
    }
}

/// [`held_normal`]'s desync where a holding face does not resolve.
const HOLDER_GONE: &str = "the face holding a point of a line no longer resolves";
/// [`held_normal`]'s desync where a chord's region does not resolve.
const REGION_GONE: &str = "a section chord's region no longer resolves";

/// **The outward normal at `q` of `held`**, a face of `other`: the face
/// holding a chord's point, or the region a chord bounds. Where it does
/// not read, it is told apart by why ([`NoNormalAt`]): a face on a
/// spline or spindle sheet has no normal arm at a point
/// ([`crate::face_normal::face_outward_normal_or_why`]), a limit, carried
/// as [`HoldingUnread::Spline`]; a key that no longer resolves, or a
/// face with no surface, is a kernel defect.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`], saying `gone`, where `held` does not
/// resolve to a face on a surface.
fn held_normal<T: Decide>(
    other: &Body<T>,
    held: FaceKey,
    q: Point3<T>,
    band: Band,
    gone: &'static str,
) -> Result<Result<Vec3<T>, HoldingUnread>, BooleanError> {
    let desync = || BooleanError::JoinDesync { what: gone };
    match crate::face_normal::face_outward_normal_or_why(other, held, q, band) {
        Ok(Ok(n)) => Ok(Ok(n.vec())),
        Ok(Err(NoNormalAt::UnreadKind(_))) => Ok(Err(HoldingUnread::Spline)),
        Ok(Err(NoNormalAt::Unresolved)) => Err(desync()),
        Err(why) => Ok(Err(HoldingUnread::Normal { why })),
    }
}

/// [`HoldingUnread::aborted`]'s kernel-defect answer.
const HOLDING_OFF_SURFACE: &str =
    "a face reads a point it holds off the surface the point was placed on";

/// **Why [`holding_side`] read no holding face's normal**: a
/// placement of the point in a face of the other operand, or that
/// face's normal, refused; or a curved face's trim the door does not
/// read.
#[derive(Debug)]
pub(super) enum HoldingUnread {
    /// Placing the point in this face of this operand refused.
    Placement {
        /// The operand the face is of.
        operand: Operand,
        /// The face.
        face: FaceKey,
        /// The placement's refusal.
        why: crate::contain::PlacementError,
    },
    /// A curved face's trim the door does not read. A limit.
    Trim,
    /// A face on a spline or spindle sheet whose normal has no arm at a
    /// point, with no chart point to read it at: a chord's region, or a
    /// holding face whose placement found no in-trim foot (a spindle
    /// sheet's, whose placement returns none). A limit, which
    /// the chord ladder passes, so like [`Self::Trim`] it carries only
    /// its class.
    Spline,
    /// The holding face's normal at the point refused.
    Normal {
        /// The normal's refusal.
        why: NormalAtError,
    },
}

impl HoldingUnread {
    /// What this refusal is to the chord ladder, as each reading states
    /// it: a placement in band of a plane by its margin, the door's as
    /// the door states it ([`super::ContainError::refusal`]), the normal's
    /// as its own ([`NormalAtError::refusal`]).
    fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use crate::contain::PlacementError;
        match self {
            Self::Placement {
                why: PlacementError::OnPlane(diag),
                ..
            } => Ok(geom_core::ladder::Refusal::Margin(*diag)),
            Self::Placement {
                why: PlacementError::Door(e),
                ..
            } => e.refusal(),
            Self::Trim | Self::Spline => Ok(geom_core::ladder::Refusal::Limit),
            Self::Normal { why, .. } => why.refusal(),
        }
    }

    /// The answer the ladder stops with where this refusal aborts
    /// ([`Self::refusal`]): the door's refusal on the operand's face it
    /// was read on, or a holding face that reads the point off the
    /// surface it was placed on.
    fn aborted(self) -> BooleanError {
        use crate::contain::PlacementError;
        match self {
            Self::Placement {
                operand,
                face,
                why: PlacementError::Door(refusal),
            } => BooleanError::PointInFaceRefused {
                operand,
                face,
                refusal,
            },
            Self::Normal { why, .. } => match why.standing() {
                Err(abort) => BooleanError::of_aborted_normal(abort, HOLDING_OFF_SURFACE),
                Ok(_) => BooleanError::ClassificationInvariant {
                    what: HOLDING_OFF_SURFACE,
                },
            },
            Self::Placement {
                why: PlacementError::OnPlane(_),
                ..
            }
            | Self::Trim
            | Self::Spline => BooleanError::ClassificationInvariant {
                what: HOLDING_OFF_SURFACE,
            },
        }
    }
}

/// The (IN, OUT) loop order from each loop's ladder reading. Either
/// loop's verdict fixes both roles; a loop whose regions lie ON the
/// other boundary (a declared flush face) reads no side, and the other
/// loop decides.
///
/// **Agreeing verdicts are a kernel defect**, refused
/// [`JoinError::SectionLoopMixed`]. A section polygon is minted
/// only where the other boundary crosses the face with opposed senses,
/// and each reading comes from a point of an uncut region, so the two
/// sides differ unless the join minted a seam that is not a crossing (a
/// tangential contact), left a crossing uncut, or bound a strut's halves
/// to the wrong germs — each chord then lies on the wrong side of its
/// rim and both loops' regions are pieces of one cap
/// (`join1_delta_probes::overlapping_lens_prisms_declared_union_builds`
/// pins the pose; `insert::strut_faces_first` is the rule it holds).
///
/// **Neither deciding** is the ladder's frontier, refused
/// [`JoinError::SectionLoopUndecided`]: every witness of both
/// loops' regions read the other boundary or too near it, and no chord
/// read a germ ([`seam_germ_side`]). A crossing's two flanks can both do
/// that only where no region face offers an interior witness off it: a
/// planar one, say, whose nearest boundary along the inward line from each
/// edge's midpoint is a spline or a spiric (`crate::stands`, rung 3), or a
/// spline one too narrow for its chart's grid (rung 4).
/// No in-band reading is named as the cause: it is about one point. A
/// witness refused near a face the door cannot read is, as it is for a
/// shell ([`super::shell_witness`]).
fn loop_roles(
    face: FaceKey,
    (outer, o): (LoopKey, Against),
    (ring, r): (LoopKey, Against),
) -> Result<(LoopKey, LoopKey), BooleanError> {
    let in_first = |s: Strict, l: LoopKey, m: LoopKey| match s {
        Strict::In => (l, m),
        Strict::Out => (m, l),
    };
    let kept = match (o, r) {
        (Against::Off(o), Against::Off(r)) if o == r => {
            return Err(BooleanError::from(JoinError::SectionLoopMixed { face }));
        }
        (Against::Off(o), _) => return Ok(in_first(o, outer, ring)),
        (_, Against::Off(r)) => return Ok(in_first(r, ring, outer)),
        // One ranking over both loops' witnesses ([`geom_core::ladder::Evidence`]).
        (Against::Undecided(o), Against::Undecided(r)) => o.kept.then(r.kept),
        (Against::Undecided(t), Against::NoSide) | (Against::NoSide, Against::Undecided(t)) => {
            t.kept
        }
        (Against::NoSide, Against::NoSide) => {
            return Err(BooleanError::from(JoinError::SectionLoopUndecided { face }));
        }
    };
    // A cap reached and a limit are named, an in-band reading is not: it is
    // about one point.
    Err(match kept.ranked() {
        geom_core::ladder::Ranked::Capped(e) | geom_core::ladder::Ranked::Blocked(e) => {
            BooleanError::Containment(e)
        }
        geom_core::ladder::Ranked::InBand(_)
        | geom_core::ladder::Ranked::Unsettled(_)
        | geom_core::ladder::Ranked::Neither => {
            BooleanError::from(JoinError::SectionLoopUndecided { face })
        }
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod holding_rows {
    use geom_core::{Band, Point3, Tol};

    use super::super::Operand as Side;
    use super::{Held, HoldingUnread, held_normal, holding_side};
    use crate::face_normal::NormalAtError;

    /// [`holding_side`] of a point no edge holds: the holding face's normal.
    #[allow(clippy::type_complexity)]
    fn held_face(
        body: (&crate::Body<f64>, Side),
        q: Point3<f64>,
        band: Band,
    ) -> Result<Result<Option<geom_core::Vec3<f64>>, HoldingUnread>, super::BooleanError> {
        Ok(holding_side(body, q, band)?.map(|held| {
            held.map(|held| match held {
                Held::Face(n) => n,
                Held::Edge { .. } => panic!("the point is inside a face: {held:?}"),
            })
        }))
    }

    /// **A face whose normal does not read is told apart by why**
    /// ([`super::held_normal`], over [`crate::face_normal::NoNormalAt`]):
    /// - a face on a spline sheet, read at a point with no chart point
    ///   (the region a chord bounds, under either `gone`): no normal arm,
    ///   a limit ([`HoldingUnread::Spline`]) the chord ladder passes. A
    ///   holding face is read at its placement's foot instead
    ///   ([`super::holding_side`], the rows below);
    /// - a face with no surface yet, and a key that resolves to no face
    ///   of the operand: a kernel defect (`JoinDesync`), saying which.
    ///
    /// Red where a spline face is read as a desync, as it was where both
    /// readings mapped `face_outward_normal_at`'s `None`, or where a
    /// pending or stale face is read as a limit.
    #[test]
    fn a_spline_face_is_a_limit_and_a_pending_face_or_a_stale_key_a_desync() {
        use super::super::BooleanError;
        use super::{HOLDER_GONE, REGION_GONE};
        use crate::test_support_fixtures::half_disc_cap;
        let tol = Tol::witness();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let q = Point3::new(0.0, 0.5, 0.0);
        // The fixture leaves the lamina's back face pending.
        let (pending_body, _, _) = half_disc_cap(0.0, tol);
        let pending = pending_body
            .faces()
            .map(|(f, _)| f)
            .find(|f| pending_body.face(*f).is_some_and(|x| x.surface().is_err()))
            .expect("the lamina's back face is pending");
        for gone in [HOLDER_GONE, REGION_GONE] {
            let held = held_normal(&pending_body, pending, q, band, gone);
            assert!(
                matches!(held, Err(BooleanError::JoinDesync { what }) if what == gone),
                "a face with no surface, a desync saying {gone:?}: {held:?}"
            );
        }
        let mut body = pending_body.clone();
        crate::fixtures::describe_pending_as(
            &mut body,
            &crate::fixtures::patch_spanning(
                Point3::new(-1.0, -1.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
            ),
        );
        for gone in [HOLDER_GONE, REGION_GONE] {
            let held = held_normal(&body, pending, q, band, gone);
            assert!(
                matches!(&held, Ok(Err(why @ HoldingUnread::Spline))
                    if why.refusal() == Ok(geom_core::ladder::Refusal::Limit)),
                "a spline face, a limit: {held:?}"
            );
        }
        let block = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol,
        );
        let stale = block
            .body
            .faces()
            .map(|(f, _)| f)
            .find(|f| body.face(*f).is_none())
            .expect("the block has a face key the cap does not resolve");
        let held = held_normal(&body, stale, Point3::origin(), band, HOLDER_GONE);
        assert!(
            matches!(held, Err(BooleanError::JoinDesync { what }) if what == HOLDER_GONE),
            "a key that resolves to no face, a desync: {held:?}"
        );
    }

    /// **A chord held strictly inside a spline face reads that face's
    /// outward normal at the in-trim foot its placement read**
    /// ([`super::holding_side`], over
    /// [`crate::face_normal::spline_outward_normal_at`]): the dome's chart
    /// normal at `(¼, ½)`, square to both chart tangents there and leaning
    /// `−x`, away from the crown.
    ///
    /// Red where the holding read drops the foot and passes the chord as
    /// a limit ([`HoldingUnread::Spline`]), or reads the normal at
    /// another chart point.
    #[test]
    fn a_chord_held_inside_a_spline_face_reads_its_normal_at_the_foot() {
        use super::super::Operand;
        use crate::test_support_fixtures::{dome, domed_cube};
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, _) = domed_cube();
        let (u, v) = (0.25, 0.5);
        let q = dome().eval(u, v);
        let h = 1e-6;
        let tangent = |a: Point3<f64>, b: Point3<f64>| (b - a) / (2.0 * h);
        let s_u = tangent(dome().eval(u - h, v), dome().eval(u + h, v));
        let s_v = tangent(dome().eval(u, v - h), dome().eval(u, v + h));
        let held = held_face((&body, Operand::A), q, band);
        let Ok(Ok(Some(n))) = held else {
            panic!("a chord inside the dome reads its normal: {held:?}");
        };
        assert!(
            n.dot(s_u).abs() < 1e-6 && n.dot(s_v).abs() < 1e-6,
            "square to the chart at the foot: {n:?}"
        );
        assert!(
            n.z > 0.0 && n.x < 0.0,
            "outward, leaning away from the crown: {n:?}"
        );
    }

    /// **The reverted dome holds each chord with its normal flipped**:
    /// the face's sense is folded into the normal read at the foot, at the
    /// interior, near a chart edge, at the crown and near a corner.
    ///
    /// Red where the spline arm reads the chart normal without the face's
    /// sense.
    #[test]
    fn the_reverted_dome_holds_its_chords_with_the_normal_flipped() {
        use super::super::Operand;
        use crate::test_support_fixtures::{dome, domed_cube};
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, top) = domed_cube();
        let reverted = body.revert().unwrap();
        assert!(
            reverted.get_face(top).unwrap().sense == geom_brep::FaceSense::AGAINST,
            "the dome is reverted"
        );
        for (u, v) in [(0.25, 0.5), (1e-4, 0.5), (0.5, 0.5), (0.999, 0.001)] {
            let q = dome().eval(u, v);
            let fwd = held_face((&body, Operand::A), q, band);
            let rev = held_face((&reverted, Operand::A), q, band);
            let (Ok(Ok(Some(a))), Ok(Ok(Some(b)))) = (&fwd, &rev) else {
                panic!("({u}, {v}): {fwd:?} / {rev:?}");
            };
            assert!(
                (*a + *b).norm() < 1e-9,
                "({u}, {v}): flipped: {a:?} vs {b:?}"
            );
            assert!(a.z > 0.0, "({u}, {v}): outward up: {a:?}");
        }
    }

    /// **A chord point half a band off the dome still reads its normal**:
    /// the placement holds it in the face, and the normal is read at the
    /// foot it found.
    ///
    /// Red where the spline arm demands the point on the chart exactly.
    #[test]
    fn a_point_half_a_band_off_the_dome_reads_its_normal() {
        use super::super::Operand;
        use crate::test_support_fixtures::{dome, domed_cube};
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, _) = domed_cube();
        let q = dome().eval(0.3, 0.7) + geom_core::Vec3::new(0.0, 0.0, band.zero() * 0.5);
        let held = held_face((&body, Operand::A), q, band);
        assert!(matches!(held, Ok(Ok(Some(n))) if n.z > 0.0), "{held:?}");
    }

    /// **A spline holding face's normal is told apart by why**
    /// ([`super::spline_held_normal`]):
    /// - a point the chart reads off at the foot: the normal's own
    ///   refusal, carried ([`HoldingUnread::Normal`], `OffSurface`);
    /// - a key that is not a spline face, or resolves to none: a kernel
    ///   defect (`JoinDesync`), since its placement just read a chart
    ///   point on one.
    ///
    /// Red where either is read as the other, or as a limit.
    #[test]
    fn a_spline_holders_normal_refusal_is_its_own_and_a_lost_face_a_desync() {
        use super::super::BooleanError;
        use super::{HOLDER_GONE, spline_held_normal};
        use crate::test_support_fixtures::{dome, domed_cube};
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, top) = domed_cube();
        let uv = (0.25, 0.5);
        let off = dome().eval(uv.0, uv.1) + geom_core::Vec3::new(0.0, 0.0, 1e-3);
        let held = spline_held_normal(&body, top, uv, off, band);
        assert!(
            matches!(
                &held,
                Ok(Err(HoldingUnread::Normal {
                    why: NormalAtError::OffSurface
                }))
            ),
            "a point off the chart at its foot, the normal's refusal: {held:?}"
        );
        let plane = body
            .faces()
            .map(|(f, _)| f)
            .find(|f| *f != top)
            .expect("the cube has a planar side");
        let q = dome().eval(uv.0, uv.1);
        // Ten faces against the cube's six, so one key resolves to none.
        let octagon: Vec<(f64, f64)> = (0..8)
            .map(|k| {
                let t = f64::from(k) * core::f64::consts::FRAC_PI_4;
                (t.cos(), t.sin())
            })
            .collect();
        let block =
            crate::test_support_fixtures::prism_z::<f64>(&octagon, 0.0, 1.0, Tol::witness());
        let stale = block
            .body
            .faces()
            .map(|(f, _)| f)
            .find(|f| body.face(*f).is_none())
            .expect("the prism has a face key the cube does not resolve");
        for (what, face) in [("a planar face", plane), ("a stale key", stale)] {
            let held = spline_held_normal(&body, face, uv, q, band);
            assert!(
                matches!(held, Err(BooleanError::JoinDesync { what }) if what == HOLDER_GONE),
                "{what}, a desync: {held:?}"
            );
        }
    }

    /// **A chord held at a cone's apex is a refusal, not a face that does
    /// not hold it**: a cone cap holds its apex inside, and the cone's
    /// normal there reads `AtConeApex`. The holding face's reading
    /// refuses, carried, and stands in band, so the chord ladder keeps
    /// it rather than passing the chord on. Red where a normal's refusal
    /// is read as no holding face.
    #[test]
    fn a_chord_held_at_a_cones_apex_refuses() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (body, _) = crate::test_support_fixtures::cone_cap(0.5, 1.0, Tol::witness());
        let held = held_face((&body, super::Operand::A), Point3::origin(), band);
        assert!(
            matches!(
                held,
                Ok(Err(HoldingUnread::Normal {
                    why: NormalAtError::AtConeApex { .. },
                    ..
                }))
            ),
            "the apex's holding face: {held:?}"
        );
        if let Ok(Err(why)) = held {
            assert_eq!(
                why.refusal(),
                Ok(geom_core::ladder::Refusal::InBand),
                "an apex stands in band"
            );
        }
    }

    /// **A placement in a holding face that refuses is that refusal,
    /// standing as the door states it**, read through the reader on the
    /// public operators' bodies:
    /// - a point at a half-disc cap's arc end, off both its corners at a
    ///   band finer than the run's (`contain`'s
    ///   `a_point_at_an_arc_end_clear_of_its_corners_is_a_finding`): the
    ///   door's `ArcEndClearOfCorners`, an abort, answered as the door's
    ///   refusal on the operand the face was read on;
    /// - a point half the band off the cap: the cap's wall, a face whose
    ///   trim the door does not read (`Trim(None)`), a limit;
    /// - a point half the band off a block's top face: the placement in
    ///   band of the plane, ranked by its margin.
    ///
    /// Red where a placement's refusal is read as no holding face, or the
    /// abort is answered on another operand.
    #[test]
    fn a_holding_faces_placement_refusal_stands_as_the_door_states_it() {
        use super::super::{BooleanError, ContainError, Operand};
        use crate::contain::PlacementError;
        use crate::test_support_fixtures::half_disc_cap;
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let off = zero / 2.0;
        let fine = Band::new(off / 50.0, off / 5.0).unwrap();
        let (body, _, end) = half_disc_cap(off, tol);
        let held = held_face((&body, Operand::B), end, fine);
        let Ok(Err(why)) = held else {
            panic!("the arc end's placement refuses: {held:?}");
        };
        assert!(
            matches!(
                why,
                HoldingUnread::Placement {
                    why: PlacementError::Door(ContainError::ArcEndClearOfCorners(_)),
                    ..
                }
            ),
            "the door's finding: {why:?}"
        );
        assert_eq!(why.refusal(), Err(geom_core::ladder::Aborts));
        let aborted = why.aborted();
        assert!(
            matches!(
                aborted,
                BooleanError::PointInFaceRefused {
                    operand: Operand::B,
                    refusal: ContainError::ArcEndClearOfCorners(_),
                    ..
                }
            ),
            "the abort refuses on the operand the face was read on: {aborted:?}"
        );
        let band = Band::new(1e-9, 1e-8).unwrap();
        let half = 0.5 * (band.zero() + band.escalate());
        // The lamina's back face, left pending by the fixture, described
        // as a spline patch through the cap's plane: a face whose trim
        // the door does not read.
        let (mut body, _, _) = half_disc_cap(0.0, tol);
        crate::fixtures::describe_pending_as(
            &mut body,
            &crate::fixtures::patch_spanning(
                Point3::new(-1.0, -1.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
            ),
        );
        let held = held_face((&body, Operand::A), Point3::new(0.0, 0.5, half), band);
        assert!(
            matches!(&held, Ok(Err(why @ HoldingUnread::Trim))
                if why.refusal() == Ok(geom_core::ladder::Refusal::Limit)),
            "a face whose trim the door does not read, a limit: {held:?}"
        );
        let block = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol,
        );
        let held = held_face(
            (&block.body, Operand::A),
            Point3::new(0.5, 0.5, 1.0 + half),
            band,
        );
        assert!(
            matches!(
                &held,
                Ok(Err(why @ HoldingUnread::Placement {
                    why: PlacementError::OnPlane(_),
                    ..
                })) if matches!(why.refusal(), Ok(geom_core::ladder::Refusal::Margin(_)))
            ),
            "a point in band of a face's plane, by its margin: {held:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod gap_rows {
    //! **A chord lies in a gap of the other operand by the material about
    //! it** ([`super::in_a_gap`]): plans in `x` and `y` about the line at the
    //! origin, which the prisms over them run along in `z`.

    use super::super::Operand;
    use super::in_a_gap;
    use crate::Body;
    use crate::face_boxes::Indexed;
    use crate::test_support_fixtures::prism_z;
    use geom_core::{Band, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn over(plan: &[(f64, f64)]) -> Body<f64> {
        prism_z::<f64>(plan, 0.0, 1.0, Tol::witness()).body
    }

    /// Prisms over these plans, in one body.
    fn wedges(plans: &[[(f64, f64); 3]]) -> Body<f64> {
        let mut plans = plans.iter().map(|plan| over(plan));
        let mut body = plans.next().unwrap();
        for more in plans {
            crate::instance::graft_disjoint(&mut body, &more).unwrap();
        }
        body
    }

    /// A slab with a face through the line, whose outward normal is `(x, y)`.
    fn slab((x, y): (f64, f64)) -> Body<f64> {
        let n = Vec3::new(x, y, 0.0).normalize();
        let at = |along: f64, out: f64| (out * n.x + along * n.y, out * n.y - along * n.x);
        over(&[at(-2.0, -2.0), at(2.0, -2.0), at(2.0, 0.0), at(-2.0, 0.0)])
    }

    /// Whether the line lies in a gap of `other`, for `own`.
    fn gap(own: &Body<f64>, other: &Body<f64>) -> bool {
        let on = |p: Point3<f64>| p.x.abs().max(p.y.abs()) < 1e-12;
        let line = other.edges().find_map(|(e, _)| {
            let curve = other.edge(e)?.certified()?;
            let (t0, t1) = curve.params();
            let runs = on(curve.carrier().eval(t0)) && on(curve.carrier().eval(t1));
            runs.then_some(curve)
        });
        let (own, other) = (Indexed::fresh(own, band()), Indexed::fresh(other, band()));
        let both = ((&own, Operand::A), (&other, Operand::B));
        in_a_gap(line.unwrap(), both, band()).unwrap()
    }

    const LEFT: [(f64, f64); 3] = [(0.0, 0.0), (-2.0, 0.0), (-2.0, -2.0)];
    const RIGHT: [(f64, f64); 3] = [(0.0, 0.0), (2.0, -2.0), (2.0, 0.0)];
    const OVER: [(f64, f64); 3] = [(0.0, 0.0), (1.0, 2.0), (-1.0, 2.0)];
    const UNDER: [(f64, f64); 3] = [(0.0, 0.0), (-1.0, -2.0), (1.0, -2.0)];

    /// A slit opens on a cavity below it: its own tool below, and a slab laid
    /// on the face above it.
    #[test]
    fn a_slit_is_a_gap_to_its_tool_and_to_a_slab_on_it() {
        let slit = wedges(&[LEFT, RIGHT]);
        assert!(gap(&over(&[(0.0, 0.0), (-1.0, -1.0), (1.0, -1.0)]), &slit));
        assert!(gap(&slab((0.0, -1.0)), &slit));
    }

    /// Material over and under the line, and none to the left and right of
    /// it: a face that leaves it to either side is in a gap, and one that
    /// faces the material is in none. Red where one direction alone is asked, or
    /// one wedge alone.
    #[test]
    fn material_before_a_face_is_no_gap() {
        let parted = wedges(&[OVER, UNDER]);
        for x in [1.0, -1.0] {
            assert!(gap(&slab((x, 0.0)), &parted), "x {x}");
            assert!(!gap(&slab((0.0, x)), &parted), "y {x}");
        }
        // The one way is free of both, and the other goes into one of them.
        assert!(!gap(&slab((0.0, -1.0)), &wedges(&[OVER, RIGHT])));
        // One wedge alone, before the face or behind it.
        for one in [OVER, UNDER] {
            assert!(!gap(&slab((0.0, 1.0)), &wedges(&[one])));
        }
    }

    /// A direction along a wall, or in band of it to either side, claims
    /// none; a tenth past it is in the gap, and a tenth short of it in the
    /// material.
    #[test]
    fn a_direction_in_band_of_a_wall_claims_no_gap() {
        let parted = wedges(&[OVER, UNDER]);
        let off = 0.5 * (band().zero() + band().escalate());
        let along = |turn: f64| slab((1.0 + turn * 2.0, 2.0 - turn));
        for (turn, want) in [
            (0.1, true),
            (off, false),
            (0.0, false),
            (-off, false),
            (-0.1, false),
        ] {
            assert_eq!(gap(&along(turn), &parted), want, "turned by {turn}");
        }
    }

    /// One wedge has no second to leave a gap to.
    #[test]
    fn one_wedge_leaves_no_gap() {
        assert!(!gap(&slab((0.0, -1.0)), &wedges(&[RIGHT])));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod wedge_side_rows {
    //! **A point on the other body's edge reads a direction against the
    //! edge's wedge** ([`super::wedge_side`], [`super::holding_side`],
    //! [`super::held_side`]), on an L-shaped prism: its corner `(2, 0)` is
    //! convex and its corner `(1, 1)` concave, and both edges run along `z`.

    use super::super::{Operand, SideCode};
    use super::{Held, held_side, holding_side, wedge_side};
    use crate::Body;
    use geom_brep::Convexity;
    use geom_core::{Band, Point3, Tol, Vec3};

    const L: [(f64, f64); 6] = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn ell() -> Body<f64> {
        crate::test_support_fixtures::prism_z::<f64>(&L, 0.0, 1.0, Tol::witness()).body
    }

    /// What holds `q`, `None` too where the reading refuses.
    fn held(body: &Body<f64>, q: Point3<f64>) -> Option<Held<f64>> {
        holding_side((body, Operand::A), q, band()).unwrap().ok()?
    }

    fn side_at(body: &Body<f64>, q: Point3<f64>, into: (f64, f64)) -> Option<SideCode> {
        let into = Vec3::new(into.0, into.1, 0.0).normalize();
        held_side(body, held(body, q)?, into, 1.0, band())
    }

    /// At a convex edge one Out settles and one In does not; at a concave
    /// one, the other way round. Two faces that agree need no convexity,
    /// and an edge with none has only that.
    #[test]
    fn one_face_settles_a_side_only_as_the_edge_turns() {
        use SideCode::{In, Out};
        let (convex, concave) = (Some(Convexity::Convex), Some(Convexity::Concave));
        for (sides, at_convex, at_concave, at_none) in [
            ([Some(Out), Some(Out)], Some(Out), Some(Out), Some(Out)),
            ([Some(In), Some(In)], Some(In), Some(In), Some(In)),
            ([Some(Out), Some(In)], Some(Out), Some(In), None),
            ([Some(Out), None], Some(Out), None, None),
            ([Some(In), None], None, Some(In), None),
            ([None, None], None, None, None),
        ] {
            let [a, b] = sides;
            for order in [[a, b], [b, a]] {
                assert_eq!(wedge_side(order, || convex), at_convex, "{order:?} convex");
                assert_eq!(
                    wedge_side(order, || concave),
                    at_concave,
                    "{order:?} concave"
                );
                assert_eq!(wedge_side(order, || None), at_none, "{order:?} no crease");
            }
        }
    }

    /// Directions all round each edge read the prism's own material: a
    /// point a little along the direction is inside it or outside it. The
    /// directions that graze one face read a side exactly where the other
    /// face settles it, and nothing where they run along the prism's skin.
    #[test]
    fn a_direction_round_an_edge_reads_the_wedges_material() {
        use SideCode::{In, Out};
        let body = ell();
        // The material of the L about a point, by its plan.
        let inside =
            |x: f64, y: f64| x > 0.0 && y > 0.0 && ((x < 2.0 && y < 1.0) || (x < 1.0 && y < 2.0));
        for (x, y) in [(2.0, 0.0), (1.0, 1.0)] {
            let q = Point3::new(x, y, 0.5);
            assert!(matches!(held(&body, q), Some(Held::Edge { .. })));
            for k in 0..24 {
                let t = (f64::from(k) + 0.5) * core::f64::consts::PI / 12.0;
                let want = if inside(x + 0.01 * t.cos(), y + 0.01 * t.sin()) {
                    In
                } else {
                    Out
                };
                assert_eq!(
                    side_at(&body, q, (t.cos(), t.sin())),
                    Some(want),
                    "({x}, {y}) at {t}"
                );
            }
        }
        let convex = Point3::new(2.0, 0.0, 0.5);
        let concave = Point3::new(1.0, 1.0, 0.5);
        for (q, into, want) in [
            // Along one face's plane, past the edge.
            (convex, (1.0, 0.0), Some(Out)),
            (convex, (0.0, -1.0), Some(Out)),
            (concave, (-1.0, 0.0), Some(In)),
            (concave, (0.0, -1.0), Some(In)),
            // Along a face itself.
            (convex, (-1.0, 0.0), None),
            (convex, (0.0, 1.0), None),
            (concave, (1.0, 0.0), None),
            (concave, (0.0, 1.0), None),
        ] {
            assert_eq!(side_at(&body, q, into), want, "{q:?} along {into:?}");
        }
    }

    /// A point within ε of the edge is on it; past ε it is on the edge no
    /// more, reads nothing while the edge is in band, and past the band is
    /// inside the one face. A corner reads nothing.
    #[test]
    fn a_point_beside_an_edge_is_on_it_only_within_the_zero_band() {
        let body = ell();
        let zero = band().zero();
        for (x, y, d) in [(2.0, 0.0, -1.0), (1.0, 1.0, 1.0)] {
            for k in [0.0, 0.3, 0.9] {
                let q = Point3::new(x + d * k * zero, y, 0.5);
                assert!(
                    matches!(held(&body, q), Some(Held::Edge { .. })),
                    "{k} ε along a face from ({x}, {y})"
                );
            }
            for k in [1.1, 3.0] {
                let q = Point3::new(x + d * k * zero, y, 0.5);
                assert!(held(&body, q).is_none(), "{k} ε from ({x}, {y})");
            }
            let q = Point3::new(x + d * 30.0 * zero, y, 0.5);
            assert!(
                matches!(held(&body, q), Some(Held::Face(_))),
                "30 ε from ({x}, {y})"
            );
            assert!(held(&body, Point3::new(x, y, 1.0)).is_none(), "a corner");
        }
    }

    /// Two blocks of one body that touch along an edge: the point is on
    /// two edges, and one of them alone would call the other's material
    /// outside.
    #[test]
    fn a_point_on_two_coincident_edges_reads_nothing() {
        let tol = Tol::witness();
        let block = |body: &mut Body<f64>, x: f64, y: f64| {
            crate::test_support_fixtures::prism_ops(
                body,
                &[(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)],
                (0.0, 1.0),
                Point3::new,
                crate::test_support_fixtures::FaceGeometry::Certified,
                tol,
            );
        };
        let q = Point3::new(1.0, 1.0, 0.5);
        let mut body = Body::new();
        block(&mut body, 0.0, 0.0);
        assert!(
            matches!(held(&body, q), Some(Held::Edge { .. })),
            "the first block alone holds the point on its edge"
        );
        block(&mut body, 1.0, 1.0);
        assert!(held(&body, q).is_none(), "two edges hold the point");
    }

    /// A block and a second one of the same body whose corner, in plan,
    /// touches it at `at`, the second standing on `z.0`.
    fn touched_at(at: (f64, f64), z: (f64, f64)) -> Body<f64> {
        let (x, y) = at;
        let mut body = Body::new();
        for (profile, z) in [
            ([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], (0.0, 1.0)),
            (
                [(x, y), (x + 1.0, y - 1.0), (x + 2.0, y), (x + 1.0, y + 1.0)],
                z,
            ),
        ] {
            crate::test_support_fixtures::prism_ops(
                &mut body,
                &profile,
                z,
                Point3::new,
                crate::test_support_fixtures::FaceGeometry::Certified,
                Tol::witness(),
            );
        }
        body
    }

    /// Where one block's edge touches the other's face, the face alone
    /// would call the material past it outside and the edge alone the
    /// material behind it. Either block on its own is read.
    #[test]
    fn a_point_on_a_face_and_an_edge_reads_nothing() {
        let body = touched_at((1.0, 0.5), (0.0, 1.0));
        assert!(held(&body, Point3::new(1.0, 0.5, 0.5)).is_none());
        let apart = touched_at((1.5, 0.5), (0.0, 1.0));
        assert!(matches!(
            held(&apart, Point3::new(1.0, 0.5, 0.5)),
            Some(Held::Face(_))
        ));
        assert!(matches!(
            held(&apart, Point3::new(1.5, 0.5, 0.5)),
            Some(Held::Edge { .. })
        ));
    }

    /// Where one block's corner touches the other's face or its edge, the
    /// face or edge that holds the point does not say where the corner's
    /// material is.
    #[test]
    fn a_point_on_a_vertex_reads_nothing_though_a_face_or_an_edge_holds_it() {
        for y in [0.5, 1.0] {
            let body = touched_at((1.0, y), (0.5, 1.5));
            assert!(
                held(&body, Point3::new(1.0, y, 0.5)).is_none(),
                "a corner at (1, {y})"
            );
        }
    }

    /// An edge that turns by less than its faces' own extent decides is no
    /// crease, so one face's Out does not settle the side: only a longer
    /// lever reads it, and past the block's own faces that says nothing.
    #[test]
    fn an_edge_that_is_no_decided_crease_settles_nothing() {
        let (small, turn) = (0.01, 30.0 * band().zero());
        let body = crate::test_support_fixtures::prism_z::<f64>(
            &[
                (0.0, 0.0),
                (small, 0.0),
                (2.0 * small, small * turn),
                (2.0 * small, 2.0 * small),
                (0.0, 2.0 * small),
            ],
            0.0,
            small,
            Tol::witness(),
        )
        .body;
        let q = Point3::new(small, 0.0, small / 2.0);
        let Some(at @ Held::Edge { edge, normals }) = held(&body, q) else {
            panic!("the edge holds the point");
        };
        assert!(!matches!(
            crate::edge_wedge(&body, edge, band()),
            Some(geom_brep::WedgeVerdict::Crease { .. })
        ));
        let into = Vec3::new(1.0, 0.0, 0.0);
        let sides = normals.map(|n| super::germ_side(into, n, 1.0, band()));
        assert!(
            sides.contains(&None) && sides.contains(&Some(SideCode::Out)),
            "{sides:?}"
        );
        assert_eq!(held_side(&body, at, into, 1.0, band()), None);
    }
}

/// The region faces flanking section loop `l` of null face `face`: the
/// faces holding its half-edges' mates, each once, in loop order.
fn region_faces<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    l: LoopKey,
) -> Result<Vec<FaceKey>, BooleanError> {
    let mut out: Vec<FaceKey> = Vec::new();
    for (_, region) in region_halves(body, face, l)? {
        if !out.contains(&region) {
            out.push(region);
        }
    }
    Ok(out)
}

/// The half-edges of section loop `l`, in loop order.
fn section_halves<T: Decide>(body: &Body<T>, l: LoopKey) -> Result<Vec<HalfEdgeKey>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    // loop-discard: unaudited — no arm that asks the same question of the same pair is named
    let LoopBoundary::Cycle { first } = body
        .get_loop(l)
        .ok_or(desync("completed section loop no longer resolves"))?
        .boundary
    else {
        return Err(desync("completed section loop is empty"));
    };
    body.loop_cycle(first)
        .ok_or(desync("completed section loop not walkable"))
}

/// Each half-edge of section loop `l` of null face `face` as its mate
/// and the region face that mate bounds, in loop order; a mate on `face`
/// itself is left out.
fn region_halves<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    l: LoopKey,
) -> Result<Vec<(HalfEdgeKey, FaceKey)>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let mut out = Vec::new();
    for ch in section_halves(body, l)? {
        let mate = body.mate(ch).ok_or(desync("section half has no mate"))?;
        let region_loop = body
            .get_half_edge(mate)
            .ok_or(desync("section mate no longer resolves"))?
            .parent_loop;
        let region = body
            .get_loop(region_loop)
            .ok_or(desync("region loop no longer resolves"))?
            .face;
        if region != face {
            out.push((mate, region));
        }
    }
    Ok(out)
}

/// **A region's germ at a seam chord, against the face holding the
/// chord** ([`germ_side`]): a hemisphere leaving its equator into the
/// face's side or out of it reads In or Out, and a region tangent to the
/// face along the chord (a sphere resting on its tangent plane, its
/// inward direction in that plane) reads nothing, as does a region flush
/// with the face. The loop it bounds then stays undecided, which
/// `loop_roles` refuses by name rather than guesses.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod germ_side_rows {
    use super::super::SideCode;
    use super::germ_side;
    use geom_core::{Band, Tol, Vec3};

    #[test]
    fn a_transversal_germ_reads_its_side_and_a_graze_reads_nothing() {
        let band = Band::linear(Tol::witness()).unwrap();
        let up = Vec3::new(0.0, 0.0, 1.0);
        // The unit sphere's equator chord through (1, 0, 0) along +y,
        // read on each hemisphere: its outward normal there is +x, and
        // the lower hemisphere walks the chord the other way.
        let (n_r, t) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let upper = crate::stands::inward(n_r, t);
        let lower = crate::stands::inward(n_r, -t);
        assert_eq!(
            germ_side(upper, up, 2.0, band),
            Some(SideCode::Out),
            "into +z, the face's outside"
        );
        assert_eq!(
            germ_side(lower, up, 2.0, band),
            Some(SideCode::In),
            "into −z, the face's inside"
        );
        // A sphere resting on the face's plane: at the touch its normal
        // is the face's, so a chord there has its inward direction in
        // the plane.
        let (n_r, t) = (Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 0.0, 0.0));
        let graze = crate::stands::inward(n_r, t);
        assert_eq!(
            germ_side(graze, up, 2.0, band),
            None,
            "a graze reads nothing"
        );
        // Tilted off the graze, the germ reads its side where the tilt,
        // levered by the chord's extent, clears the band, and nothing
        // where it does not: the same tilt reads on a long chord and
        // not on a short one.
        let tilted = |tilt: f64| (graze + up * tilt).normalize();
        assert_eq!(
            germ_side(tilted(1e-3), up, 2.0, band),
            Some(SideCode::Out),
            "a germ tilted up clears the band"
        );
        assert_eq!(
            germ_side(tilted(-1e-3), up, 2.0, band),
            Some(SideCode::In),
            "a germ tilted down clears the band"
        );
        let (zero, escalate) = (band.zero(), band.escalate());
        assert_eq!(
            germ_side(tilted(zero * 1e-2), up, 2.0, band),
            None,
            "a tilt below the band at the chord's extent reads nothing"
        );
        assert_eq!(
            germ_side(tilted(escalate), up, 1e3, band),
            Some(SideCode::Out),
            "a tilt of the band levered by a long extent reads"
        );
        assert_eq!(
            germ_side(tilted(escalate), up, 1e-3, band),
            None,
            "and levered by a short one does not"
        );
        assert_eq!(
            germ_side(Vec3::new(0.0, 0.0, 0.0), up, 2.0, band),
            None,
            "no germ reads nothing"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod loop_roles_rows {
    use super::super::BooleanError;
    use super::super::shell_witness::Against;
    use super::loop_roles;
    use crate::chord_join::JoinError;
    use crate::entity::{FaceKey, LoopKey};
    use crate::stands::Strict;
    use slotmap::SlotMap;

    fn keys() -> (FaceKey, LoopKey, LoopKey) {
        let mut loops: SlotMap<LoopKey, ()> = SlotMap::with_key();
        (FaceKey::default(), loops.insert(()), loops.insert(()))
    }

    fn side(s: Strict) -> Against {
        Against::Off(s)
    }

    fn undecided() -> Against {
        Against::NoSide
    }

    /// Each loop's reading, alone or with its opposite, fixes the same
    /// order; agreeing readings refuse as the kernel's defect; two
    /// undecided loops refuse without naming a witness's cause.
    #[test]
    fn the_two_loops_readings_fix_the_roles_or_refuse() {
        use Strict::{In, Out};
        let (face, o, r) = keys();
        for (label, a, b, want) in [
            ("outer In", side(In), undecided(), (o, r)),
            ("outer Out", side(Out), undecided(), (r, o)),
            ("ring In", undecided(), side(In), (r, o)),
            ("ring Out", undecided(), side(Out), (o, r)),
            ("opposite", side(In), side(Out), (o, r)),
        ] {
            assert_eq!(loop_roles(face, (o, a), (r, b)).unwrap(), want, "{label}");
        }
        for s in [In, Out] {
            let err = loop_roles(face, (o, side(s)), (r, side(s))).unwrap_err();
            assert!(
                matches!(
                    err,
                    BooleanError::Join(ref j) if matches!(j.error(), JoinError::SectionLoopMixed { face: f } if *f == face)
                ),
                "both {s:?}: {err:?}"
            );
        }
        let err = loop_roles(face, (o, undecided()), (r, undecided())).unwrap_err();
        assert!(
            matches!(
                err,
                BooleanError::Join(ref j) if matches!(j.error(), JoinError::SectionLoopUndecided { face: f } if *f == face)
            ),
            "neither decides: {err:?}"
        );
        // The curved-face frontier reads as what the Boolean cannot yet
        // do, not as a kernel defect.
        let text = err.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.ends_with(geom_core::NOT_YET_ENDING) && !text.contains("kernel"),
            "{text}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod edge_foot_rows {
    //! **Germs along a closed conic, ordered by their feet on it**
    //! ([`super::foot_travel`]). The conic is the
    //! ellipse `(k cos t, sin t)` about `+z`; a germ leaves `(0, 1)`
    //! clockwise (toward `+x`), and its partners face back along the
    //! conic. On the lower flank the chord from the germ shrinks along
    //! the walk, so the chord picks the far partner, and a site's
    //! distance across the conic, which the retired turn read as
    //! `2ε cot ψ` of slack, moves no foot. `Δ` is in bands of the run's
    //! ε. Each row reads the ellipse as written and again placed on an
    //! oblique axis with its centre moved ([`Placed::oblique`]).

    use super::super::section_table::FootRefusal;
    use super::{
        Ahead, BooleanError, EdgeLoop, Faced, PartnerDistance, along_sign, edge_foot_of,
        foot_travel,
    };
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
    use geom_core::test_support::Placed;
    use geom_core::{Band, Point3, Sign, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The placements every row reads.
    fn placements() -> [Placed; 2] {
        [Placed::identity(), Placed::oblique()]
    }

    /// The edge loop on the ellipse of aspect `k`, placed by `pl`, at `T`.
    fn ellipse<T: crate::props::AtRestPolicy + geom_core::Decide<Value = T>>(
        k: f64,
        pl: Placed,
    ) -> EdgeLoop<T> {
        sized::<T>((k, 1.0), pl)
    }

    /// The edge loop on the ellipse `(a cos t, b sin t)`, placed by `pl`,
    /// at `T`.
    fn sized<T: crate::props::AtRestPolicy + geom_core::Decide<Value = T>>(
        (a, b): (f64, f64),
        pl: Placed,
    ) -> EdgeLoop<T> {
        let v = |w: Vec3<f64>| pl.vec(w).map(T::from_f64);
        let size = |a: f64| geom_core::Size::fixture(T::from_f64(a));
        let curve = geom::Curve3::ellipse(
            pl.point(Point3::origin()).map(T::from_f64),
            v(Vec3::unit_z()),
            size(a),
            size(b),
            v(Vec3::unit_x()),
        )
        .unwrap();
        EdgeLoop {
            carrier: geom_brep::CarriedComponent::closed_loop(&curve, [false, false]).unwrap(),
        }
    }

    /// The point at `t`, moved `off` along the conic's outward normal
    /// there, and the unit tangent counter-clockwise there, placed by
    /// `pl`.
    fn at(k: f64, t: f64, off: f64, pl: Placed) -> (Point3<f64>, Vec3<f64>) {
        let tangent = Vec3::new(-k * t.sin(), t.cos(), 0.0);
        let tangent = tangent * (1.0 / tangent.norm());
        let normal = Vec3::new(tangent.y, -tangent.x, 0.0);
        let p = Point3::new(k * t.cos(), t.sin(), 0.0) + normal * off;
        (pl.point(p), pl.vec(tangent))
    }

    /// A site and the direction a germ leaves it, at `T`.
    type Germ<T> = (Point3<T>, Vec3<T>);

    fn lift<T: geom_core::Decide<Value = T>>((p, d): (Point3<f64>, Vec3<f64>)) -> Germ<T> {
        (p.map(T::from_f64), d.map(T::from_f64))
    }

    /// The germ's partner at `site`, its foot's travel from the germ's
    /// round the conic ([`foot_travel`]), the two leaving opposite ways.
    fn partner<T: crate::props::AtRestPolicy + geom_core::Decide<Value = T>>(
        edge: &EdgeLoop<T>,
        (gp, gd): Germ<T>,
        (sp, sd): Germ<T>,
        band: Band,
    ) -> Result<PartnerDistance<T>, BooleanError> {
        let read = |p, d| {
            edge_foot_of(&edge.carrier, (d, p), band).map_err(|e| match e {
                FootRefusal::Heading(undecided) => undecided.into(),
                FootRefusal::Site(geom_brep::SiteRefusal::Escalated(margin)) => {
                    super::join_escalate(margin)
                }
                other => panic!("{other:?}"),
            })
        };
        let (g, s) = (read(gp, gd)?, read(sp, sd)?);
        assert_ne!(g.up, s.up, "the germ and its partner leave opposite ways");
        let Faced::Along(along) =
            foot_travel(&edge.carrier, ((g.foot.t, g.up), (s.foot.t, sp)), band)?
        else {
            panic!("a closed conic is travelled round");
        };
        Ok(PartnerDistance {
            chord: (sp - gp).norm(),
            ahead: Ahead::Foot(along),
        })
    }

    /// The germ `germ` on the ellipse of aspect `k` placed by `pl`, and
    /// its partners at `ts` (each `off` across the conic), facing back
    /// counter-clockwise.
    fn partners_of<const N: usize>(
        k: f64,
        germ: Germ<f64>,
        ts: [(f64, f64); N],
        pl: Placed,
    ) -> [PartnerDistance<f64>; N] {
        let edge = ellipse::<f64>(k, pl);
        ts.map(|(t, off)| partner(&edge, germ, at(k, t, off, pl), band()).unwrap())
    }

    /// [`partners_of`] the germ at `(0, 1)` leaving clockwise.
    fn partners<const N: usize>(
        k: f64,
        ts: [(f64, f64); N],
        pl: Placed,
    ) -> [PartnerDistance<f64>; N] {
        let (gp, gd) = at(k, FRAC_PI_2, 0.0, pl);
        partners_of(k, (gp, -gd), ts, pl)
    }

    /// `bands` bands of arc along the ellipse of aspect `k` from `t`, in
    /// parameter, read at the arc's speed at `t`.
    fn arc(k: f64, t: f64, bands: f64) -> f64 {
        bands * band().zero() / (k * k * t.sin().powi(2) + t.cos().powi(2)).sqrt()
    }

    fn ordered(near: PartnerDistance<f64>, far: PartnerDistance<f64>, what: &str) {
        assert!(
            matches!(along_sign(near, far, band()), Ok(Sign::Negative)),
            "{what}: near against far: {:?}",
            along_sign(near, far, band())
        );
        assert!(
            matches!(along_sign(far, near, band()), Ok(Sign::Positive)),
            "{what}: far against near: {:?}",
            along_sign(far, near, band())
        );
    }

    /// **The partner nearer along the conic is taken where the chord says
    /// the other**, read from either side: at `k = 10` two dozen bands
    /// apart and at `k = 60` a hundred, on the lower flank, where the
    /// chord shrinks along the walk; and on a circle.
    #[test]
    fn the_partner_nearer_along_the_conic_is_taken_where_the_chord_says_the_other() {
        for pl in placements() {
            for (k, bands) in [(10.0, 24.0), (60.0, 100.0), (1.0, 24.0)] {
                let near = -FRAC_PI_4;
                let ts = [(near, 0.0), (near - arc(k, near, bands), 0.0)];
                let [near, far] = partners(k, ts, pl);
                if k > 1.0 {
                    assert!(far.chord < near.chord, "k = {k}: the chord must disagree");
                }
                ordered(near, far, &format!("k = {k}, {pl:?}"));
            }
        }
    }

    /// **A site moved across the conic keeps its place along it**: a
    /// foot is orthogonal, so two partners two dozen bands apart on the
    /// flank of aspect 60, where the retired turn's slack (`cot ψ` 30, 60
    /// bands) escalated them, are ordered with each site moved up to
    /// `0.9ε` either way across the conic.
    #[test]
    fn a_site_moved_across_the_conic_keeps_its_order() {
        let (k, t) = (60.0, -FRAC_PI_4);
        let off = 0.9 * band().zero();
        for pl in placements() {
            for (a, b) in [(off, -off), (-off, off), (off, off), (0.0, -off)] {
                let [near, far] = partners(k, [(t, a), (t - arc(k, t, 24.0), b)], pl);
                ordered(near, far, &format!("offsets {a:e}, {b:e}, {pl:?}"));
            }
        }
    }

    /// **A partner past the germ's half-turn is ordered by its travel
    /// like any other**: no half-turn is read, so at aspect 10, where the
    /// retired arm escalated a partner at the antipode
    /// (`bool_join_arc_ahead`), partners two dozen bands either side of
    /// the antipode read in travel order, at `f64` and at `Interval`.
    #[test]
    fn a_partner_past_the_half_turn_is_ordered_by_its_travel() {
        let k = 10.0;
        let germ_t = -FRAC_PI_4;
        let anti = germ_t + PI;
        let (before, after) = (anti + arc(k, anti, 24.0), anti - arc(k, anti, 24.0));
        for pl in placements() {
            let (gp, gd) = at(k, germ_t, 0.0, pl);
            let germ = (gp, -gd);
            let [b, a] = partners_of(k, germ, [(before, 0.0), (after, 0.0)], pl);
            ordered(b, a, &format!("f64, {pl:?}"));
            let edge = ellipse::<geom_core::Interval>(k, pl);
            let read = |t| partner(&edge, lift(germ), lift(at(k, t, 0.0, pl)), band()).unwrap();
            let (b, a) = (read(before), read(after));
            assert!(
                matches!(along_sign(b, a, band()), Ok(Sign::Negative)),
                "Interval, {pl:?}: {:?}",
                along_sign(b, a, band())
            );
        }
    }

    /// **A germ's heading along its edge's conic is decided, never
    /// assumed**: a direction within the band of square to the conic
    /// escalates (`GermJoinRead::EdgeHeading`), one exactly across it is a
    /// desync, and a site off the conic is a desync; counter-clockwise is
    /// rising parameter.
    #[test]
    fn a_heading_across_the_conic_refuses_and_a_site_off_it_desyncs() {
        let b = band();
        let lean = 0.5 * b.zero() + 0.5 * b.escalate();
        for pl in placements() {
            let edge = ellipse::<f64>(1.0, pl);
            let p = pl.point(Point3::new(1.0, 0.0, 0.0));
            let heading =
                |d: Vec3<f64>, at: Point3<f64>| edge_foot_of(&edge.carrier, (pl.vec(d), at), b);
            assert!(
                matches!(
                    heading(Vec3::new(1.0, lean, 0.0), p),
                    Err(FootRefusal::Heading(undecided))
                        if undecided.decision() == crate::boolean::join::GermJoinRead::EdgeHeading
                ),
                "{pl:?}: an in-band heading escalates"
            );
            assert!(
                matches!(heading(Vec3::unit_x(), p), Err(FootRefusal::Desync(_))),
                "{pl:?}: a germ square to the conic desyncs"
            );
            assert!(
                matches!(
                    heading(Vec3::unit_y(), pl.point(Point3::new(1.1, 0.0, 0.0))),
                    Err(FootRefusal::Desync(_))
                ),
                "{pl:?}: a site off the conic desyncs"
            );
            let up = heading(Vec3::unit_y(), p).unwrap();
            let down = heading(-Vec3::unit_y(), p).unwrap();
            assert!(
                up.up && !down.up,
                "{pl:?}: counter-clockwise is rising parameter"
            );
        }
    }

    /// **A one-site loop's antipode is half a period on from the site's
    /// foot** ([`EdgeLoop::antipode`]): at every eighth of a turn round
    /// the ellipse of aspect 10, as written and placed, the point through
    /// the placed centre from the site (the fixture's own centre, not the
    /// conic's), to `1e-12` of the semi-major. Red where it is read a
    /// quarter period on, or at the site.
    #[test]
    fn the_antipode_is_half_a_period_on_from_the_sites_foot() {
        let k = 10.0;
        for pl in placements() {
            let edge = ellipse::<f64>(k, pl);
            let centre = pl.point(Point3::origin());
            for i in 0..8 {
                let t = f64::from(i) * FRAC_PI_4 - PI + 0.1;
                let (site, _) = at(k, t, 0.0, pl);
                let tf = edge.carrier.reads(site, band()).unwrap().unwrap();
                let want = centre + (centre - site);
                let got = edge.antipode(tf);
                assert!(
                    (got - want).norm() < 1e-12 * k,
                    "{pl:?}, t = {t}: {got:?} against {want:?}"
                );
            }
        }
    }

    /// **A germ's heading is metered by the carrier's speed at its foot,
    /// not read as a bare cosine** (`GermJoinRead::EdgeHeading`): the
    /// germ's unit direction against the carrier's derivative there,
    /// metres per unit of parameter. A germ leaning off the normal by a
    /// cosine of half the escalation decides its heading where the speed
    /// is 10 (the end of the minor axis of `(10 cos t, sin t)`), where a
    /// bare cosine would escalate; one leaning by twice the escalation
    /// escalates where the speed is ¼ (the end of the major axis of
    /// `(1 cos t, ¼ sin t)`), where a bare cosine would decide. Only the
    /// sign is read: the scale sets where the heading refuses. Red where
    /// the heading is divided by the derivative's norm.
    #[test]
    fn the_heading_is_metered_by_the_carriers_speed_at_the_foot() {
        let b = band();
        // A unit direction leaning off `normal` toward `along` by the
        // cosine `c`.
        let lean =
            |along: Vec3<f64>, normal: Vec3<f64>, c: f64| along * c + normal * (1.0 - c * c).sqrt();
        for pl in placements() {
            // Speed 10 at (0, 1): the derivative is (−10, 0).
            let fast = sized::<f64>((10.0, 1.0), pl);
            let dir = lean(-Vec3::unit_x(), Vec3::unit_y(), 0.5 * b.escalate());
            let got = edge_foot_of(
                &fast.carrier,
                (pl.vec(dir), pl.point(Point3::new(0.0, 1.0, 0.0))),
                b,
            );
            assert!(
                matches!(&got, Ok(g) if g.up),
                "{pl:?}: decided at speed 10, rising: {got:?}"
            );
            // Speed ¼ at (1, 0): the derivative is (0, ¼).
            let slow = sized::<f64>((1.0, 0.25), pl);
            let dir = lean(Vec3::unit_y(), Vec3::unit_x(), 2.0 * b.escalate());
            let got = edge_foot_of(
                &slow.carrier,
                (pl.vec(dir), pl.point(Point3::new(1.0, 0.0, 0.0))),
                b,
            );
            assert!(
                matches!(
                    &got,
                    Err(FootRefusal::Heading(undecided))
                        if undecided.decision() == crate::boolean::join::GermJoinRead::EdgeHeading
                ),
                "{pl:?}: in band at speed ¼: {got:?}"
            );
        }
    }
}

/// **What a ring run whose turn is not read refuses as**: its two edges,
/// or, where it crosses itself, the kernel's own defect.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod self_check_rows {
    use super::super::{BooleanDecision, BooleanError};
    use geom_core::{Band, Decide as _, KERNEL_DEFECT_ENDING, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A loop that crosses itself ends as the kernel's own defect.
    #[test]
    fn a_ring_run_that_crosses_itself_is_the_kernels_own() {
        let gap = 3e-9_f64.sign_within(Band::new(1e-9, 1e-8).unwrap());
        let unread = crate::LoopTurnUnread {
            why: crate::LoopTurnWhy::Crosses,
            gap: gap.unwrap_err().named(crate::LoopTurnRead::Turn.erased()),
        };
        let err = super::super::loop_turn_refused(unread);
        let text = err.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains("crosses itself") && text.ends_with(KERNEL_DEFECT_ENDING),
            "{text}"
        );
    }

    /// A ring run that a movement could turn over: `(0,0) → (1,−h) →
    /// (2,0)` closed by its chord, `h` 1.5 ε. The model is legal, so the
    /// refusal names its two edges, not a kernel's defect. (The run is
    /// hand-picked on the face; whether a join reaches one is not asked
    /// here.)
    #[test]
    fn a_ring_run_that_could_be_turned_over_refuses_naming_its_edges() {
        let tol = Tol::witness();
        let b = band();
        let t = crate::merge_faces::winding_arm_tests::tri(
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, -1.5 * b.zero(), 0.0),
            Point3::new(2.0, 0.0, 0.0),
            tol,
        );
        let l = t.body.get_loop(t.r#loop).unwrap();
        let crate::LoopBoundary::Cycle { first } = l.boundary else {
            panic!("the triangle's loop is a cycle");
        };
        let cycle = t.body.loop_cycle(first).unwrap();
        let start = |he| {
            let v = t.body.get_half_edge(he).unwrap().start;
            t.body
                .get_point(t.body.get_vertex(v).unwrap().point)
                .unwrap()
                .x
        };
        let h1 = *cycle.iter().find(|&&he| start(he) == 0.0).unwrap();
        let h2 = t.body.get_half_edge(h1).unwrap().next;
        let chord = crate::chord_join::SegmentCurve::of((h1, h2), None);
        let err = super::ring_run_turn(
            (&super::over(&t.body), super::super::Operand::A),
            l.face,
            ((h1, h2), &super::Twins::new()),
            super::IslandClosing::Planar(Vec3::new(0.0, 0.0, 1.0), &chord),
            b,
        )
        .expect_err("the run could be turned over");
        assert!(
            matches!(
                err,
                BooleanError::Escalated(asked) if matches!(asked.decision(), BooleanDecision::LoopTurn(crate::LoopTurnWhy::Together(
                        [crate::LoopTurnEdge::Edge(_), crate::LoopTurnEdge::Closing]
                            | [crate::LoopTurnEdge::Closing, crate::LoopTurnEdge::Edge(_)]
                    )))
            ),
            "{err:?}"
        );
        let text = err.render(geom_brep::recourse::Reading::Build);
        assert!(!text.contains(KERNEL_DEFECT_ENDING), "{text}");
    }

    /// **A planar ring run closed by a spline winds by the spline's own
    /// area.** On a prism's top face the run `(0,0) → (1,½) → (2,0)` is
    /// closed from `(2,0)` back to `(0,0)` by a parabola. One whose apex
    /// stands at `y = 1`, past the run's corner, walls off a region to
    /// the run's left, counter-clockwise about the outward normal; one
    /// whose apex stands at `y = ¼`, short of the corner, a region to
    /// its right. The straight chord between the same ends answers
    /// clockwise for both, so the bulge is what is read.
    #[test]
    fn a_planar_ring_run_closed_by_a_spline_winds_by_the_splines_area() {
        let tol = Tol::witness();
        let b = band();
        let prism = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.5), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol,
        );
        let body = &prism.body;
        let start = |he| body.get_half_edge(he).unwrap().start;
        let face = body.get_face(prism.top_face).unwrap();
        let crate::LoopBoundary::Cycle { first } = body.get_loop(face.outer).unwrap().boundary
        else {
            panic!("the top face's outer loop is a cycle");
        };
        let h1 = *body
            .loop_cycle(first)
            .unwrap()
            .iter()
            .find(|&&he| {
                start(he) == prism.top[0]
                    && start(body.get_half_edge(he).unwrap().next) == prism.top[1]
            })
            .expect("the top loop runs (0,0) → (1,½)");
        let h2 = body.get_half_edge(h1).unwrap().next;
        let closing = |apex: f64| {
            let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(
                    geom_core::spline::Knots::from(
                        geom_core::spline::KnotVector::clamped(
                            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                            2,
                        )
                        .unwrap(),
                    ),
                    vec![
                        Point3::new(2.0, 0.0, 1.0),
                        Point3::new(1.0, 2.0 * apex, 1.0),
                        Point3::new(0.0, 0.0, 1.0),
                    ],
                    vec![1.0; 3],
                )
                .unwrap(),
            ));
            crate::chord_join::SegmentCurve::of(
                (h2, h1),
                Some(geom_brep::EdgeCurveSpec {
                    description: geom_brep::EdgeDescriptionSpec::chart(face.surface),
                    carrier: geom_brep::StatedCurve::new(carrier),
                    param_start: 0.0,
                    param_end: 1.0,
                }),
            )
        };
        let read = |curve: &crate::chord_join::SegmentCurve<f64>| {
            super::ring_run_turn(
                (&super::over(body), super::super::Operand::A),
                prism.top_face,
                ((h1, h2), &super::Twins::new()),
                super::IslandClosing::Planar(Vec3::new(0.0, 0.0, 1.0), curve),
                b,
            )
            .map_err(|e| format!("{e:?}"))
        };
        let turn = |ccw| Ok(super::RunTurn::Encloses { ccw });
        assert_eq!(read(&closing(1.0)), turn(true), "the apex past the corner");
        assert_eq!(read(&closing(0.25)), turn(false), "the apex short of it");
        assert_eq!(
            read(&crate::chord_join::SegmentCurve::of((h2, h1), None)),
            turn(false),
            "the straight chord"
        );
    }

    /// **A carried chord across a ring of a planar face takes the planar
    /// ring lane.** A square planted as a ring in a brick's top face,
    /// matched between two of its halves with no outer loop between
    /// them: the face's surface picks the lane, so the carried closing
    /// is handed the planar ring lane with the face's outward normal,
    /// where a face read by its path carrier alone refused a plane.
    #[test]
    fn a_carried_chord_across_a_planar_faces_ring_takes_the_planar_ring_lane() {
        let tol = Tol::witness();
        let mut prism = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
            0.0,
            1.0,
            tol,
        );
        let top = prism.top_face;
        let first_of = |body: &crate::Body<f64>, l| match body.get_loop(l).unwrap().boundary {
            crate::LoopBoundary::Cycle { first } => first,
            crate::LoopBoundary::Empty { .. } => panic!("the loop is a cycle"),
        };
        let at = first_of(&prism.body, prism.body.get_face(top).unwrap().outer);
        let rim =
            [(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)].map(|(x, y)| Point3::new(x, y, 1.0));
        crate::test_support_fixtures::plant_ring_face(&mut prism.body, at, &rim, tol);
        let body = &prism.body;
        let [ring] = body.get_face(top).unwrap().rings[..] else {
            panic!("the top face holds the planted ring alone");
        };
        let cycle = body.loop_cycle(first_of(body, ring)).unwrap();
        let lane = super::choose_roles(
            (&super::over(body), super::super::Operand::A),
            ((cycle[0], cycle[2]), &super::Twins::new()),
            super::Loose::of(
                &slotmap::SecondaryMap::new(),
                &super::ChordJoiner::new(band()),
            ),
            None,
            super::RingClosure::Chord,
            band(),
        );
        assert!(
            matches!(
                lane,
                Ok(super::RoleLane::Ring { face, normal })
                    if face == top && [normal.x, normal.y, normal.z] == [0.0, 0.0, 1.0]
            ),
            "the lane's refusal, if it refused: {:?}",
            lane.err()
        );
    }

    /// **A waiting ring counts as held by every face it may lie in**
    /// ([`super::Loose`]): of a brick's top face, one arc of the outer loop
    /// holds a loose half whose partner is on a ring of the face, and the
    /// other one whose partner is on a ring that was left on the bottom face.
    /// The arcs tie, and the given order stands, once that ring waits between
    /// the two faces. *Breaks if* a waiting ring is looked for only where it
    /// was left: the other arc is taken.
    #[test]
    fn a_waiting_ring_is_held_by_each_face_it_may_lie_in() {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
        let mut prism = crate::test_support_fixtures::prism_z::<f64>(&square, 0.0, 1.0, tol);
        let (top, bottom) = (prism.top_face, prism.bottom_face);
        let first_of = |body: &crate::Body<f64>, l| match body.get_loop(l).unwrap().boundary {
            crate::LoopBoundary::Cycle { first } => first,
            crate::LoopBoundary::Empty { .. } => panic!("the loop is a cycle"),
        };
        let mut ring_in = |face, z| {
            let at = first_of(&prism.body, prism.body.get_face(face).unwrap().outer);
            let rim = [(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)];
            let rim = rim.map(|(x, y)| Point3::new(x, y, z));
            crate::test_support_fixtures::plant_ring_face(&mut prism.body, at, &rim, tol);
            prism.body.get_face(face).unwrap().rings[0]
        };
        let (held, left) = (ring_in(top, 1.0), ring_in(bottom, 0.0));
        let body = &prism.body;
        let outer = first_of(body, body.get_face(top).unwrap().outer);
        let cycle = body.loop_cycle(outer).unwrap();
        let mut partners = slotmap::SecondaryMap::new();
        partners.insert(cycle[1], Some(first_of(body, left)));
        partners.insert(cycle[3], Some(first_of(body, held)));
        let mut joiner = super::ChordJoiner::new(band());
        let order = |joiner: &super::ChordJoiner| {
            let loose = super::Loose::of(&partners, joiner);
            super::best_arc(body, cycle[0], cycle[2], loose).unwrap()
        };
        assert_eq!(order(&joiner), Some((cycle[2], cycle[0])), "left elsewhere");
        joiner.tie(left, vec![top, bottom]);
        assert_eq!(order(&joiner), Some((cycle[0], cycle[2])), "it waits");
    }
}

/// A reduction whose two clones are `body`, with nothing recorded: what a
/// row plants its records on.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
fn over(body: &Body<f64>) -> BooleanReduction<f64> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let brick =
        |z| crate::test_support_fixtures::brick::<f64>((0.0, 4.0), (0.0, 4.0), (z, z + 1.0), tol);
    let mut red = super::boolean_reduce_declared_strategy(
        super::BooleanOp::Union,
        &Indexed::fresh(&brick(0.0), band),
        &Indexed::fresh(&brick(5.0), band),
        &super::Glue::none(),
        super::SweepStrategy::Realized,
        tol,
    )
    .unwrap();
    red.a = body.clone();
    red.b = body.clone();
    red
}

/// **A run that folds back is known by its edges and the operation's
/// records, and ordered by a record** ([`folds_back`], [`fold_record`]):
/// the ring lane's order on runs of a ring planted in a brick's top face,
/// or in a cylinder's wall.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod folded_run_rows {
    use super::super::{
        BooleanDecision, BooleanError, BooleanReduction, Operand, PierceRingRecord, SlitFaceGap,
    };
    use super::{
        Extent, Loose, RingClosure, RoleLane, Twins, choose_roles, keeps_together, on_one_segment,
        over, ring_order, sharing_a_face, still_to_join,
    };
    use crate::chord_join::{ChordJoiner, SegmentCurve};
    use crate::euler::{FaceSurface, MefSite, MevSite};
    use crate::null::NewVertexSide;
    use crate::sector_shape::SlitTips;
    use crate::{Body, EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
    use geom_brep::EdgeCurveSpec;
    use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
    use slotmap::SecondaryMap;

    type Halves = (HalfEdgeKey, HalfEdgeKey);

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn at(x: f64, y: f64) -> Point3<f64> {
        Point3::new(x, y, 1.0)
    }

    /// A brick and its top face, at `z = 1`.
    fn topped() -> (Body<f64>, FaceKey) {
        let body = crate::test_support_fixtures::brick::<f64>(
            (0.0, 4.0),
            (0.0, 4.0),
            (0.0, 1.0),
            Tol::witness(),
        );
        let face = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| super::face_outward_normal(&body, f).is_some_and(|n| n.vec().z > 0.5))
            .unwrap();
        (body, face)
    }

    /// The half of `edge` that leaves `from`.
    fn out(body: &Body<f64>, edge: EdgeKey, from: VertexKey) -> HalfEdgeKey {
        let e = body.get_edge(edge).unwrap();
        [e.he_plus, e.he_minus]
            .into_iter()
            .find(|&h| body.get_half_edge(h).unwrap().start == from)
            .unwrap()
    }

    /// A reduction with a ring planted in `face` of A.
    struct Ringed {
        red: BooleanReduction<f64>,
        face: FaceKey,
        twins: Twins,
    }

    impl Ringed {
        /// The order the planar ring lane gives `halves`, closed by the
        /// straight chord.
        fn order(&self, halves: Halves, loose: &[HalfEdgeKey]) -> Result<Halves, BooleanError> {
            self.order_closed_by(halves, loose, None)
        }

        /// The order the planar ring lane gives `halves`, closed by
        /// `chord`, or by the straight one.
        fn order_closed_by(
            &self,
            halves: Halves,
            loose: &[HalfEdgeKey],
            chord: Option<EdgeCurveSpec<f64>>,
        ) -> Result<Halves, BooleanError> {
            let loose: SecondaryMap<HalfEdgeKey, Option<HalfEdgeKey>> =
                loose.iter().map(|&h| (h, None)).collect();
            RoleLane::Ring {
                face: self.face,
                normal: Vec3::new(0.0, 0.0, 1.0),
            }
            .resolve(
                (&self.red, Operand::A),
                (halves, &self.twins),
                Loose::of(&loose, &ChordJoiner::new(band())),
                &SegmentCurve::of((halves.1, halves.0), chord),
                band(),
            )
        }

        fn start(&self, he: HalfEdgeKey) -> VertexKey {
            self.red.a.get_half_edge(he).unwrap().start
        }

        /// A pierce ring at A's vertex `v`, serving `pierces`, its germs
        /// at `ties` tied.
        fn ring(&mut self, v: VertexKey, pierces: Vec<VertexKey>, ties: Vec<[HalfEdgeKey; 2]>) {
            self.red.pierce_rings.push(PierceRingRecord {
                operand: Operand::A,
                face: self.face,
                ring_vertex: v,
                pierces,
                ties,
            });
        }

        /// The one record, a tie of the germs at `ties` at the vertex `he`
        /// leaves.
        fn tie(&mut self, he: HalfEdgeKey, ties: [HalfEdgeKey; 2]) {
            self.red.pierce_rings.clear();
            self.ring(self.start(he), Vec::new(), vec![ties]);
        }

        /// Records A's `u` and `v` as one place: a pierce of B's `n`th
        /// vertex at each.
        fn one_place(&mut self, u: VertexKey, v: VertexKey, n: usize) {
            let theirs = self.red.b.vertices().nth(n).unwrap().0;
            self.ring(u, vec![theirs], Vec::new());
            self.ring(v, vec![theirs], Vec::new());
        }
    }

    /// The planted ring. In `next` order it runs `p′ → p` along a null
    /// edge, `p → q`, out to `t` and back along one edge, out to `s` along
    /// one straight edge and back along another, out to `w` along one arc
    /// and back along another that the same join minted, `q → p`, and
    /// `p → p′`.
    struct Planted {
        on: Ringed,
        q: VertexKey,
        /// `p′ → p`, where the runs start.
        start: HalfEdgeKey,
        /// `q → t`.
        to_t: HalfEdgeKey,
        /// The last half before `q → p`, ending at `q`.
        back_at_q: HalfEdgeKey,
        /// `q → p`.
        home: HalfEdgeKey,
    }

    fn planted() -> Planted {
        let tol = Tol::witness();
        let (mut body, face) = topped();
        let anchor = body
            .face(face)
            .unwrap()
            .area_loops()
            .unwrap()
            .outer()
            .cycle_loop()
            .first();
        let (p, ring) = body.ring_vertex(anchor, at(1.0, 1.0), tol).unwrap();
        let null = body
            .mev_null(MevSite::Lone { r#loop: ring }, NewVertexSide::Above)
            .unwrap();
        let fan = |he| MevSite::Fan { he1: he, he2: he };
        let p_out = out(&body, null.edge, p);
        let pq = body.mev_line(fan(p_out), at(3.0, 1.0), tol).unwrap();
        let (q, home) = (pq.vertex, out(&body, pq.edge, pq.vertex));
        let qt = body.mev_line(fan(home), at(3.0, 2.0), tol).unwrap();
        let qs = body.mev_line(fan(home), at(2.0, 3.0), tol).unwrap();
        // Two edges between the same two vertices: the halves out and back
        // of the spur `spur` to `end`, split between them.
        let sides = |body: &Body<f64>, spur: EdgeKey, end| MefSite::Chords {
            he1: out(body, spur, q),
            he2: out(body, spur, end),
        };
        let other = body
            .mef_chord(sides(&body, qs.edge, qs.vertex), tol)
            .unwrap();
        // A quarter of the unit circle through `q`.
        let EdgeCurveSpec {
            carrier, param_end, ..
        } = crate::test_support_fixtures::unit_circle_from(at(3.0, 1.0));
        let quarter =
            || EdgeCurveSpec::arc_of_circle(carrier.clone(), 0.0, 0.25 * param_end).unwrap();
        let qw = body
            .mev(fan(home), carrier.eval(0.25 * param_end), quarter(), tol)
            .unwrap();
        let twin = body
            .mef(
                sides(&body, qw.edge, qw.vertex),
                quarter(),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        let mut twins = Twins::new();
        twins.insert(qw.edge, twin.edge);
        twins.insert(twin.edge, qw.edge);
        let start = out(&body, null.edge, null.vertex);
        let to_t = out(&body, qt.edge, q);
        let back_at_q = body.get_half_edge(home).unwrap().prev;
        // The run holds every kind of pair that is left out.
        let edges: Vec<_> = body
            .cycle_run(start, back_at_q)
            .unwrap()
            .into_iter()
            .map(|h| body.get_half_edge(h).unwrap().edge)
            .collect();
        let count = |e| edges.iter().filter(|&&x| x == e).count();
        assert_eq!(
            [
                null.edge, pq.edge, qt.edge, qs.edge, other.edge, qw.edge, twin.edge
            ]
            .map(count),
            [1, 1, 2, 1, 1, 1, 1],
            "the run's edges"
        );
        Planted {
            on: Ringed {
                red: over(&body),
                face,
                twins,
            },
            q,
            start,
            to_t,
            back_at_q,
            home,
        }
    }

    /// A ring in a brick's top face that runs through `points` along
    /// straight edges, each point a vertex of its own, and back; with the
    /// halves out, in order.
    fn chain(points: &[(f64, f64)]) -> (Ringed, Vec<HalfEdgeKey>) {
        let tol = Tol::witness();
        let (mut body, face) = topped();
        let anchor = body
            .face(face)
            .unwrap()
            .area_loops()
            .unwrap()
            .outer()
            .cycle_loop()
            .first();
        let (mut from, ring) = body
            .ring_vertex(anchor, at(points[0].0, points[0].1), tol)
            .unwrap();
        let mut site = MevSite::Lone { r#loop: ring };
        let mut halves = Vec::new();
        for &(x, y) in &points[1..] {
            let to = body.mev_line(site, at(x, y), tol).unwrap();
            halves.push(out(&body, to.edge, from));
            let back = out(&body, to.edge, to.vertex);
            (from, site) = (
                to.vertex,
                MevSite::Fan {
                    he1: back,
                    he2: back,
                },
            );
        }
        let on = Ringed {
            red: over(&body),
            face,
            twins: Twins::new(),
        };
        (on, halves)
    }

    /// **A run lies on one segment whichever of its edges closes it**, and
    /// the segment names the ends at which the run leaves along its chord
    /// ([`on_one_segment`]): red where a corner past the chord's end is off
    /// it. An end with no tie is not asked, nor a segment between two
    /// corners. A corner in band past the chord's end is on the segment it
    /// makes with the start, so a segment kept in band hands the question
    /// on: red where the first one kept refuses. A corner in band off the
    /// line leaves it open, one off the line is on none, and a chord of no
    /// length escalates.
    #[test]
    fn a_run_lies_on_one_segment_whichever_of_its_edges_closes_it() {
        let read = |points: &[(f64, f64)], tied: [bool; 2]| {
            let (on, halves) = chain(points);
            let corners: Vec<_> = halves[1..].iter().map(|&h| on.start(h)).collect();
            let last = halves[halves.len() - 1];
            let ends = [on.start(halves[0]), on.red.a.half_edge_end(last).unwrap()];
            on_one_segment(&on.red.a, &corners, (ends, tied), band())
        };
        let on = |xs: &[f64], tied| read(&xs.iter().map(|&x| (x, 1.0)).collect::<Vec<_>>(), tied);
        let both = [true, true];
        for (xs, tied, want) in [
            (&[1.0, 1.5, 2.0][..], [false, false], Some(Extent::Chord)),
            (&[1.0, 1.5, 2.0], both, Some(Extent::Chord)),
            (&[1.0, 2.0, 1.5], both, Some(Extent::Start)),
            (&[1.0, 2.0, 1.5], [false, true], None),
            (&[1.5, 1.0, 2.0], both, Some(Extent::End)),
            (&[1.5, 1.0, 2.0], [true, false], None),
            (&[1.5, 1.0, 2.5, 2.0], both, None),
            (
                &[1.0, 2.0 + 5.0 * band().zero(), 1.5, 2.0],
                both,
                Some(Extent::Start),
            ),
        ] {
            assert_eq!(on(xs, tied), Ok(want), "{xs:?} {tied:?}");
        }
        let off = |by: f64| read(&[(1.0, 1.0), (1.5, 1.0 + by), (2.0, 1.0)], both);
        assert!(off(5.0 * band().zero()).is_err(), "in band of the line");
        assert_eq!(off(0.1), Ok(None), "off the line");
        let nowhere = on(&[1.0, 2.0, 1.0], both);
        assert!(
            nowhere
                .as_ref()
                .is_err_and(|e| e.source().margin.is_invalid()),
            "a chord of no length: {nowhere:?}"
        );
    }

    /// **A ring's order stands where its run holds a half whose partner is
    /// on another ring of the face, and refuses where the run separates
    /// one** ([`ring_order`]): the partner on the split loop off the run, or
    /// none. A later segment's halves left on two faces are a desync
    /// ([`keeps_together`]).
    #[test]
    fn a_ring_order_takes_a_held_half_and_refuses_a_separated_one() {
        let (mut on, halves) = chain(&[(1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0)]);
        let tol = Tol::witness();
        let (run, inside) = ((halves[0], halves[2]), halves[1]);
        let anchor = on.red.a.mate(halves[0]).unwrap();
        let (from, ring) = on.red.a.ring_vertex(anchor, at(1.5, 1.5), tol).unwrap();
        let site = MevSite::Lone { r#loop: ring };
        let spur = on.red.a.mev_line(site, at(1.7, 1.5), tol).unwrap();
        let held = out(&on.red.a, spur.edge, from);
        let joiner = ChordJoiner::new(band());
        let order = |sib| {
            let partners = [(inside, sib)].into_iter().collect();
            ring_order(&on.red.a, run, Loose::of(&partners, &joiner), true)
        };
        assert_eq!(order(Some(held)).unwrap(), run, "held on another ring");
        let off_the_run = on.red.a.mate(inside).unwrap();
        for sib in [Some(off_the_run), None] {
            let got = order(sib);
            assert!(
                matches!(got, Err(BooleanError::JoinDesync { what }) if what.contains("separates")),
                "{sib:?}: {got:?}"
            );
        }

        let body = &on.red.a;
        let elsewhere = body
            .half_edges()
            .map(|(he, _)| he)
            .find(|&he| body.face_of_half_edge(he) != Some(on.face))
            .unwrap();
        let still = |halves| crate::chord_join::StillToJoin {
            halves,
            middle: None,
        };
        let later = [[inside, held], [inside, elsewhere]].map(still);
        let shared = sharing_a_face(&joiner, body, &later).unwrap();
        assert_eq!(shared, [true, false]);
        keeps_together(&shared, &shared).unwrap();
        let parted = keeps_together(&[true; 2], &shared);
        assert!(
            matches!(parted, Err(BooleanError::JoinDesync { what }) if what.contains("two faces")),
            "{parted:?}"
        );
    }

    /// **A segment still to be joined states its middle only where it is known
    /// to be straight** ([`still_to_join`]): the middle of the chord between
    /// two sites is no point of an arc, and may be on the other side of a run.
    #[test]
    fn a_segment_still_to_be_joined_states_the_middle_of_a_straight_one_alone() {
        let (on, halves) = chain(&[(1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0)]);
        let ends = [halves[0], halves[2]];
        let segments = [(ends, true), (ends, false)].into_iter();
        let later = still_to_join(&on.red.a, segments).unwrap();
        let middles: Vec<_> = later
            .iter()
            .map(|segment| segment.middle.map(|p| p.to_array()))
            .collect();
        let middle = at(1.0, 1.0).mid(at(2.0, 2.0));
        assert_eq!(middles, [Some(middle.to_array()), None]);
    }

    /// Whether `r` is the refusal of a planar run whose turn is not read
    /// and whose corners do not all lie on one segment, and says why: two
    /// edges near each other, or, where `crosses`, the kernel's own defect.
    fn unread(r: &Result<Halves, BooleanError>, crosses: bool) -> bool {
        match r {
            Err(BooleanError::Escalated(asked))
                if let BooleanDecision::LoopTurn(why) = asked.decision() =>
            {
                crosses == (why == crate::LoopTurnWhy::Crosses)
            }
            _ => false,
        }
    }

    /// **The run `p′ … q`, closed by its chord `q → p`, folds back**: past
    /// the null edge, the edge to `t` run both ways, the two straight edges
    /// to `s`, which no join minted, and the two arcs one join minted to
    /// `w`, what is left is the edge `p → q`. So the tie orders it, either
    /// way round; the slit does, by the arcs' captures; and with neither it
    /// refuses. Red where any one of the four is not left out: the run then
    /// reads as one that encloses a region, and its zero area refuses.
    #[test]
    fn a_run_that_folds_back_takes_the_records_order() {
        let Planted {
            mut on,
            q,
            start,
            to_t,
            back_at_q,
            home,
        } = planted();
        let run = (start, back_at_q);
        let turned = (run.1, run.0);

        let bare = on.order(run, &[]);
        assert!(
            matches!(bare, Err(BooleanError::JoinDesync { what }) if what.contains("no tie and no slit")),
            "no record: {bare:?}"
        );

        on.tie(start, [start, home]);
        assert_eq!(on.order(run, &[]).unwrap(), run, "the first tied germ");
        on.tie(start, [home, start]);
        assert_eq!(on.order(run, &[]).unwrap(), turned, "the second");
        on.tie(start, [home, to_t]);
        assert!(
            matches!(
                on.order(run, &[]),
                Err(BooleanError::PinchRaysInAFace { operand: Operand::B, face }) if face == on.face
            ),
            "a tie neither end faces"
        );

        on.red.pierce_rings.clear();
        on.red.slit_tips[0] = SlitTips::of_pairs([(q, on.face)]);
        assert_eq!(on.order(run, &[]).unwrap(), run, "both arcs clean");
        assert_eq!(
            on.order(run, &[to_t]).unwrap(),
            turned,
            "the run separates a pending half"
        );
        let both = on.order(run, &[to_t, home]);
        assert!(
            matches!(
                both,
                Err(BooleanError::SlitFaceGlued { operand: Operand::A, face, gap: SlitFaceGap::ArcsSeparate })
                    if face == on.face
            ),
            "both arcs separate one: {both:?}"
        );

        // The slit alone gives `run`, above: the tie is asked first.
        on.tie(start, [home, start]);
        assert_eq!(on.order(run, &[]).unwrap(), turned, "a tie and a slit");
    }

    /// **A run that leaves a tied germ and goes on to `t` encloses the
    /// triangle `p q t`**, counterclockwise. The tie places the germ at `p`
    /// alone, and here it would say clockwise: red where it answers for the
    /// run. A slit's tip on the run says nothing of it either.
    #[test]
    fn a_run_from_a_tied_germ_that_encloses_a_region_winds_by_its_area() {
        let Planted {
            mut on,
            q,
            start,
            to_t,
            home,
            ..
        } = planted();
        on.tie(start, [home, start]);
        on.red.slit_tips[0] = SlitTips::of_pairs([(q, on.face)]);
        let run = (start, to_t);
        assert_eq!(on.order(run, &[]).unwrap(), run);
    }

    /// **The run `p′ … q` closed by a half circle `q → p` encloses the half
    /// disc**, counterclockwise, though the edge left on it runs between the
    /// chord's own two points: red where two edges with the same ends are
    /// one place whatever their curves, so that the tie answers, clockwise.
    #[test]
    fn a_run_closed_by_an_arc_between_its_edges_ends_winds_by_its_area() {
        let Planted {
            mut on,
            start,
            back_at_q,
            home,
            ..
        } = planted();
        on.tie(start, [home, start]);
        let run = (start, back_at_q);
        let EdgeCurveSpec {
            carrier, param_end, ..
        } = crate::test_support_fixtures::unit_circle_from(at(1.0, 1.0));
        let arc = EdgeCurveSpec::arc_of_circle(carrier, 0.5 * param_end, param_end).unwrap();
        assert_eq!(on.order_closed_by(run, &[], Some(arc)).unwrap(), run);
    }

    /// **A run past a vertex of its chord's own line goes back along the
    /// chord**: out along two collinear edges, closed by one chord, the
    /// vertex between them off it by nothing or by half of ε. It bounds
    /// nothing, though no record puts the vertex on the chord, so the record
    /// orders it, and with none it refuses. Red where a Zero area asks
    /// nothing of the corners.
    #[test]
    fn a_run_past_a_vertex_of_its_chords_line_folds_back_by_the_record() {
        for off in [0.0, 0.5 * Tol::witness().eps()] {
            let (mut on, halves) = chain(&[(1.0, 1.0), (2.0, 1.0 + off), (3.0, 1.0)]);
            let run = (halves[0], halves[1]);
            assert!(
                matches!(
                    on.order(run, &[]),
                    Err(BooleanError::JoinDesync { what }) if what.contains("no tie and no slit")
                ),
                "{off}: no record"
            );
            let back = on.red.a.mate(halves[0]).unwrap();
            on.tie(run.0, [run.0, back]);
            assert_eq!(on.order(run, &[]).unwrap(), run, "{off}: the tie's");
            on.tie(run.0, [back, run.0]);
            assert_eq!(on.order(run, &[]).unwrap(), (run.1, run.0), "{off}: turned");
        }
    }

    /// **A run whose edges all cancel folds back**: out along an edge from
    /// `p` and back along it to `p`, it encloses nothing and leaves no
    /// corner to read, and the tie at `p` orders it. Red where a run is
    /// taken to fold back only by an edge that is left.
    #[test]
    fn a_run_that_ends_where_it_began_folds_back_by_the_record() {
        let (mut on, halves) = chain(&[(1.0, 2.0), (1.0, 1.0), (3.0, 1.0)]);
        let run = (halves[1], on.red.a.mate(halves[1]).unwrap());
        let other = on.red.a.mate(halves[0]).unwrap();
        assert_eq!(on.start(run.0), on.red.a.half_edge_end(run.1).unwrap());
        on.tie(run.0, [run.0, other]);
        assert_eq!(on.order(run, &[]).unwrap(), run);
        on.tie(run.0, [other, run.0]);
        assert_eq!(on.order(run, &[]).unwrap(), (run.1, run.0));
    }

    /// The run `p → a → b → q` whose corners stand `off` either side of the
    /// chord `q → p`, so that its two lobes cancel; a tie and a slit at `p`.
    fn lobes(off: f64) -> (Ringed, Halves) {
        let (mut on, halves) = chain(&[(1.0, 1.0), (1.5, 1.0 + off), (2.5, 1.0 - off), (3.0, 1.0)]);
        let back = on.red.a.mate(halves[0]).unwrap();
        on.tie(halves[0], [halves[0], back]);
        on.red.slit_tips[0] = SlitTips::of_pairs([(on.start(halves[0]), on.face)]);
        (on, (halves[0], halves[2]))
    }

    /// **Two lobes that cancel refuse, a tie and a slit at their end or
    /// not**: their area is nothing and what they bound is not, and a tie
    /// at one vertex says nothing of it. Red where a zero area alone is
    /// handed to the record.
    #[test]
    fn a_run_of_two_lobes_that_cancel_refuses() {
        for off in [0.5, 20.0 * Tol::witness().eps()] {
            let (mut on, run) = lobes(off);
            let read = on.order(run, &[]);
            assert!(unread(&read, true), "{off}: a tie and a slit: {read:?}");
            on.red.pierce_rings.clear();
            on.red.slit_tips[0] = SlitTips::of_pairs([]);
            assert!(unread(&on.order(run, &[]), true), "{off}: no record");
        }
    }

    /// **A run past the end of its chord is ordered by a tie only at the end
    /// it leaves along the chord**: out to `(3.5, 1)` and back to `(3, 1)`,
    /// closed by the chord between `(3, 1)` and the start. A tie at the start
    /// orders it, either way round. At `(3, 1)` the run and its chord leave
    /// opposite ways, and a tie there says nothing of them. Red where the
    /// corner is off the run's segment, and where the tie at the other end
    /// answers.
    #[test]
    fn a_run_past_the_end_of_its_chord_is_ordered_at_its_other_end() {
        let (mut on, halves) = chain(&[(1.0, 1.0), (3.5, 1.0), (3.0, 1.0)]);
        let run = (halves[0], halves[1]);
        let back = on.red.a.mate(run.0).unwrap();
        on.tie(run.0, [run.0, back]);
        assert_eq!(on.order(run, &[]).unwrap(), run, "the tie's");
        on.tie(run.0, [back, run.0]);
        assert_eq!(on.order(run, &[]).unwrap(), (run.1, run.0), "turned");
        for tie in [[run.1, back], [back, run.1]] {
            on.tie(run.1, tie);
            assert!(unread(&on.order(run, &[]), false), "a tie at the far end");
        }
        on.red.pierce_rings.clear();
        assert!(unread(&on.order(run, &[]), false), "no record");
    }

    /// **Two arcs that bulge either way of the chord refuse**: the corner
    /// between them stands on the chord, their areas cancel, and each
    /// bounds a region. Red where a curved edge left over is read by its
    /// ends.
    #[test]
    fn a_run_of_two_arcs_that_cancel_refuses() {
        let tol = Tol::witness();
        let (mut body, face) = topped();
        let anchor = body
            .face(face)
            .unwrap()
            .area_loops()
            .unwrap()
            .outer()
            .cycle_loop()
            .first();
        let (p, ring) = body.ring_vertex(anchor, at(2.0, 1.0), tol).unwrap();
        let first = body
            .mev(
                MevSite::Lone { r#loop: ring },
                at(3.0, 0.0),
                quarter(false),
                tol,
            )
            .unwrap();
        let back = out(&body, first.edge, first.vertex);
        let fan = MevSite::Fan {
            he1: back,
            he2: back,
        };
        let second = body
            .mev(fan, at(4.0, -1.0), quarter_from((3.0, 0.0), true), tol)
            .unwrap();
        let run = (
            out(&body, first.edge, p),
            out(&body, second.edge, first.vertex),
        );
        let mut on = Ringed {
            red: over(&body),
            face,
            twins: Twins::new(),
        };
        on.tie(run.0, [run.0, back]);
        assert!(unread(&on.order(run, &[]), true));
    }

    /// **A corner in band of the chord does not fold the run back**, a tie
    /// at its end or not. At 5 ε off, one corner bounds a region with a
    /// point ε off, whose turn is read. At 1½ ε it does not, and the run
    /// refuses naming its edges; two lobes there refuse the same way. Red
    /// where an undecided corner is taken for one on the chord.
    #[test]
    fn a_run_with_a_corner_in_band_of_its_chord_is_not_folded_back() {
        let eps = Tol::witness().eps();
        let bent = |off: f64| {
            let (mut on, halves) = chain(&[(1.0, 1.0), (2.0, 1.0 + off), (3.0, 1.0)]);
            let back = on.red.a.mate(halves[0]).unwrap();
            on.tie(halves[0], [halves[0], back]);
            on.order((halves[0], halves[1]), &[])
        };
        let (up, down) = (bent(5.0 * eps).unwrap(), bent(-5.0 * eps).unwrap());
        assert_eq!(
            up,
            (down.1, down.0),
            "the region orders it, and not the tie"
        );
        for off in [1.5 * eps, -1.5 * eps] {
            assert!(unread(&bent(off), false), "{off}: {:?}", bent(off));
        }
        let (on, run) = lobes(1.5 * eps);
        let read = on.order(run, &[]);
        assert!(unread(&read, false), "{read:?}");
    }

    /// **Two vertices on two point keys are one place where a record ties
    /// both to one vertex of the other operand**, and not where they only
    /// stand at one point: `p → q → s → q̂`, closed by `q̂ → p`, goes out to
    /// `s` along one edge and back along another.
    #[test]
    fn a_run_past_one_place_on_two_point_keys_folds_back_by_the_record() {
        let (mut on, halves) = chain(&[(1.0, 1.0), (3.0, 1.0), (3.0, 2.0), (3.0, 1.0)]);
        let run = (halves[0], halves[2]);
        let first = on.red.a.mate(halves[0]).unwrap();
        on.tie(run.0, [first, run.0]);
        assert!(unread(&on.order(run, &[]), false), "no record of the place");
        let (q, back_at_q) = (on.start(halves[1]), on.red.a.half_edge_end(halves[2]));
        on.one_place(q, back_at_q.unwrap(), 0);
        assert_eq!(
            on.order(run, &[]).unwrap(),
            (run.1, run.0),
            "the tie's order"
        );
    }

    /// **A slit's tip is found by its place**: `p → q → s → q̂` folds back,
    /// `q` and `q̂` one place by a vertex of the other operand's, and `p`
    /// and `p̂`, which the run does not reach, by another. A slit orders it
    /// whose tip is the other operand's vertex at `q`, or this operand's own
    /// `p̂`. Red where a tip is looked for on this operand alone, or among
    /// the run's own vertices alone.
    #[test]
    fn a_folded_run_takes_the_order_of_a_slit_whose_tip_is_at_its_place() {
        let chained = || {
            let (mut on, halves) =
                chain(&[(1.0, 1.0), (3.0, 1.0), (3.0, 2.0), (3.0, 1.0), (1.0, 1.0)]);
            let far = on.red.a.half_edge_end(halves[3]).unwrap();
            on.one_place(on.start(halves[1]), on.start(halves[3]), 0);
            on.one_place(on.start(halves[0]), far, 1);
            (on, (halves[0], halves[2]), far)
        };
        let (on, run, far) = chained();
        assert!(matches!(
            on.order(run, &[]),
            Err(BooleanError::JoinDesync { what }) if what.contains("no tie and no slit")
        ));
        let theirs = on.red.b.vertices().next().unwrap().0;
        for (operand, tip) in [(0, far), (1, theirs)] {
            let (mut on, run, _) = chained();
            on.red.slit_tips[operand] = SlitTips::of_pairs([(tip, on.face)]);
            assert_eq!(on.order(run, &[]).unwrap(), run, "operand {operand}'s tip");
        }
    }

    /// **Two edges run the same way between the same two places are not
    /// left out**: `a → b → c → a → b`, going round a triangle past where
    /// it began, closed by `b → a`, bounds the triangle, with one copy of
    /// `a → b` against the chord. Twice round, `… → c`, bounds it twice.
    /// Red where a pair is left out whichever way it runs: the one edge
    /// `c → a` then reads as the chord's own.
    #[test]
    fn a_run_twice_round_a_triangle_winds_by_its_area() {
        let [a, b, c] = [(1.0, 1.0), (3.0, 1.0), (3.0, 2.0)];
        let (mut on, halves) = chain(&[a, b, c, a, b, c]);
        for i in 0..2 {
            on.one_place(on.start(halves[i]), on.start(halves[i + 3]), i);
        }
        on.one_place(
            on.start(halves[2]),
            on.red.a.half_edge_end(halves[4]).unwrap(),
            2,
        );
        let first = on.red.a.mate(halves[0]).unwrap();
        let at_a = on.start(halves[0]);
        on.ring(at_a, Vec::new(), vec![[first, halves[0]]]);
        for run in [(halves[0], halves[3]), (halves[0], halves[4])] {
            assert_eq!(on.order(run, &[]).unwrap(), run);
        }
    }

    /// **Two closed edges at one place are not left out**: `p → q`, then
    /// twice round one circle at `q`, on two edges one join is recorded as
    /// minting, closed by `q → p`. Red where two edges whose ends are one
    /// place are taken to run opposite ways, so that the tie answers,
    /// clockwise.
    #[test]
    fn a_run_twice_round_a_circle_winds_by_its_area() {
        let tol = Tol::witness();
        let (mut on, halves) = chain(&[(1.0, 1.0), (2.0, 1.0)]);
        let body = &mut on.red.a;
        let home = body.mate(halves[0]).unwrap();
        let mut circle = || {
            body.mef(
                MefSite::Chords {
                    he1: home,
                    he2: home,
                },
                crate::test_support_fixtures::unit_circle_from(at(2.0, 1.0)),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap()
            .edge
        };
        let (first, second) = (circle(), circle());
        on.twins.insert(first, second);
        on.twins.insert(second, first);
        on.tie(halves[0], [home, halves[0]]);
        let run = (halves[0], on.red.a.get_half_edge(home).unwrap().prev);
        assert_eq!(on.red.a.cycle_run(run.0, run.1).unwrap().len(), 3);
        assert_eq!(on.order(run, &[]).unwrap(), run);
    }

    /// A quarter of a unit circle from `(2, 1)` to `(3, 0)`: about
    /// `(3, 1)`, or about `(2, 0)` where `far`.
    fn quarter(far: bool) -> EdgeCurveSpec<f64> {
        quarter_from((2.0, 1.0), far)
    }

    /// [`quarter`], moved to begin at `(x, y)`.
    fn quarter_from((x, y): (f64, f64), far: bool) -> EdgeCurveSpec<f64> {
        let from = if far { at(x - 1.0, y - 1.0) } else { at(x, y) };
        let EdgeCurveSpec {
            carrier, param_end, ..
        } = crate::test_support_fixtures::unit_circle_from(from);
        let turns = |t: f64| t * param_end;
        if far {
            let back = carrier.reversed();
            EdgeCurveSpec::arc_of_circle(back, -turns(0.75), -turns(0.5)).unwrap()
        } else {
            EdgeCurveSpec::arc_of_circle(carrier, 0.0, turns(0.25)).unwrap()
        }
    }

    /// `p → q` along a straight edge with a [`quarter`] at `q`, run out and
    /// back; the straight half, and `q → p`.
    fn with_a_quarter_spur() -> (Ringed, HalfEdgeKey, HalfEdgeKey, EdgeKey) {
        let (mut on, halves) = chain(&[(1.0, 1.0), (2.0, 1.0)]);
        let home = on.red.a.mate(halves[0]).unwrap();
        let fan = MevSite::Fan {
            he1: home,
            he2: home,
        };
        let spur = on
            .red
            .a
            .mev(fan, at(3.0, 0.0), quarter(false), Tol::witness())
            .unwrap();
        (on, halves[0], home, spur.edge)
    }

    /// **A curved edge run out and back bounds nothing**, no join having
    /// minted a second: the tie's order. Red where only a pair of edges is
    /// left out; the run then reads no area, and refuses.
    #[test]
    fn a_run_out_and_back_along_one_curved_edge_folds_back_by_the_record() {
        let (mut on, first, home, _) = with_a_quarter_spur();
        let run = (first, on.red.a.get_half_edge(home).unwrap().prev);
        assert_eq!(on.red.a.cycle_run(run.0, run.1).unwrap().len(), 3);
        on.tie(run.0, [home, run.0]);
        assert_eq!(on.order(run, &[]).unwrap(), (run.1, run.0));
    }

    /// **Two arcs between the same two places are not one segment** unless
    /// one join minted both: out along one quarter circle and back along
    /// another, the run bounds the lens between them, clockwise. Red where
    /// two curved edges are left out by their ends alone.
    #[test]
    fn a_run_round_a_lens_winds_by_its_area() {
        let (mut on, first, home, spur) = with_a_quarter_spur();
        let (q, w) = crate::query::edge_ends(&on.red.a, spur);
        let sides = MefSite::Chords {
            he1: out(&on.red.a, spur, q),
            he2: out(&on.red.a, spur, w),
        };
        on.red
            .a
            .mef(sides, quarter(true), FaceSurface::Inherit, Tol::witness())
            .unwrap();
        let run = (first, on.red.a.get_half_edge(home).unwrap().prev);
        assert_eq!(on.red.a.cycle_run(run.0, run.1).unwrap().len(), 3);
        on.tie(run.0, [run.0, home]);
        assert_eq!(on.order(run, &[]).unwrap(), (run.1, run.0));
    }

    /// **A place is held through a chain of records**: `q` is served by one
    /// ring vertex with two of the other operand's vertices, and `q̂` with
    /// the second of them alone, so no one record ties `q` to `q̂`. Red where
    /// a point key is followed one record and no further.
    #[test]
    fn a_run_past_one_place_held_by_two_records_folds_back() {
        let (mut on, halves) = chain(&[(1.0, 1.0), (3.0, 1.0), (3.0, 2.0), (3.0, 1.0)]);
        let run = (halves[0], halves[2]);
        let first = on.red.a.mate(halves[0]).unwrap();
        let (q, back_at_q) = (
            on.start(halves[1]),
            on.red.a.half_edge_end(halves[2]).unwrap(),
        );
        let theirs: Vec<_> = on.red.b.vertices().map(|(v, _)| v).take(2).collect();
        on.tie(run.0, [first, run.0]);
        on.ring(q, theirs.clone(), Vec::new());
        on.ring(back_at_q, vec![theirs[1]], Vec::new());
        assert_eq!(on.order(run, &[]).unwrap(), (run.1, run.0));
    }

    /// **A straight edge and an arc between the same two places are not one
    /// segment**: out along a quarter circle and back along its chord, the
    /// run bounds the circle's segment, counterclockwise. Red where one
    /// straight edge of a pair is enough to leave both out, so that the tie
    /// answers, clockwise.
    #[test]
    fn a_run_out_along_an_arc_and_back_along_an_edge_winds_by_its_area() {
        let tol = Tol::witness();
        let (mut on, halves) = chain(&[(1.0, 1.0), (2.0, 1.0), (3.0, 0.0)]);
        let body = &mut on.red.a;
        let home = body.mate(halves[0]).unwrap();
        let sides = MefSite::Chords {
            he1: halves[1],
            he2: body.mate(halves[1]).unwrap(),
        };
        body.mef(sides, quarter(false), FaceSurface::Inherit, tol)
            .unwrap();
        let run = (halves[0], body.get_half_edge(home).unwrap().prev);
        assert_eq!(body.cycle_run(run.0, run.1).unwrap().len(), 3);
        on.tie(run.0, [home, run.0]);
        assert_eq!(on.order(run, &[]).unwrap(), run);
    }

    /// **An arc left over is not the straight chord between its ends**: the
    /// run `q → t → q → s → q → w` comes down to a quarter circle, and with
    /// `w → q` it bounds the circle's segment, counterclockwise. Red where
    /// any one edge left over is taken for the chord.
    #[test]
    fn a_run_with_an_arc_left_over_winds_by_its_area() {
        let Planted {
            mut on,
            to_t,
            back_at_q,
            home,
            ..
        } = planted();
        let run = (to_t, on.red.a.get_half_edge(back_at_q).unwrap().prev);
        on.tie(run.0, [home, run.0]);
        assert_eq!(on.order(run, &[]).unwrap(), run);
    }

    /// **A section plane's chord is taken for a ruling on a cylinder
    /// alone**: on any other face a run that comes down to one straight
    /// edge, closed along a section plane, is not known to fold back, and
    /// the face's chart is asked. The brick's plane face stands for a
    /// spline wall, and has no chart.
    #[test]
    fn a_section_planes_chord_is_a_ruling_on_a_cylinder_alone() {
        let Planted {
            on,
            start,
            back_at_q,
            ..
        } = planted();
        let section = (
            Point3::new(0.0, 1.0, 0.0),
            UnitVec3::new(
                Vec3::new(0.0, 1.0, 0.0),
                geom_core::test_support::StandIn::Reading,
                band(),
            )
            .unwrap(),
        );
        let turn = super::ring_run_turn(
            (&on.red, Operand::A),
            on.face,
            ((start, back_at_q), &on.twins),
            super::IslandClosing::Wall(section),
            band(),
        );
        assert!(turn.is_err(), "the chart is asked: {turn:?}");
    }

    /// A ring of the unit cylinder's wall that goes out along the ruling at
    /// azimuth 0.9 and back, `p′ → p → q → q′`, a null edge at each end.
    struct Walled {
        on: Ringed,
        /// `p′ → p` and `q → q′`: the run closed by `q′ → p′`.
        run: Halves,
        q: VertexKey,
        /// `p → p′`.
        back: HalfEdgeKey,
    }

    /// [`Walled`] over the heights `(from, to)` of a wall of height 1.
    fn walled((from, to): (f64, f64)) -> Walled {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let (face, _) = crate::test_support_fixtures::unit_cyl_sheet(
            &mut body,
            None,
            (0.2, 1.6),
            (0.0, 1.0),
            geom_brep::FaceSense::ALONG,
            tol,
        );
        let (sin, cos) = 0.9_f64.sin_cos();
        let on_ruling = |z| Point3::new(cos, sin, z);
        let anchor = body
            .face(face)
            .unwrap()
            .area_loops()
            .unwrap()
            .outer()
            .cycle_loop()
            .first();
        let (p, ring) = body.ring_vertex(anchor, on_ruling(from), tol).unwrap();
        let null = body
            .mev_null(MevSite::Lone { r#loop: ring }, NewVertexSide::Above)
            .unwrap();
        let fan = |he| MevSite::Fan { he1: he, he2: he };
        let pq = body
            .mev_line(fan(out(&body, null.edge, p)), on_ruling(to), tol)
            .unwrap();
        let far = body
            .mev_null(fan(out(&body, pq.edge, pq.vertex)), NewVertexSide::Above)
            .unwrap();
        Walled {
            run: (
                out(&body, null.edge, null.vertex),
                out(&body, far.edge, pq.vertex),
            ),
            q: pq.vertex,
            back: out(&body, null.edge, p),
            on: Ringed {
                red: over(&body),
                face,
                twins: Twins::new(),
            },
        }
    }

    impl Walled {
        /// The order [`choose_roles`] gives the run, closed along the plane
        /// through `origin` across `normal`.
        fn order(
            &self,
            (origin, normal): (Point3<f64>, UnitVec3<f64>),
        ) -> Result<Halves, BooleanError> {
            let lane = choose_roles(
                (&self.on.red, Operand::A),
                (self.run, &self.on.twins),
                Loose::of(&SecondaryMap::new(), &ChordJoiner::new(band())),
                None,
                RingClosure::Wall((origin, normal)),
                band(),
            )?;
            let RoleLane::Decided(order) = lane else {
                panic!("a wall's order is taken before its curve");
            };
            Ok(order)
        }
    }

    /// The unit vector along `(x, y, z)`.
    fn unit(x: f64, y: f64, z: f64) -> UnitVec3<f64> {
        UnitVec3::new(
            Vec3::new(x, y, z),
            geom_core::test_support::StandIn::Reading,
            band(),
        )
        .unwrap()
    }

    /// **A ring of an elliptic wall, closed along a section plane, waits for
    /// its curve**, where a cylinder's is ordered ahead of it: the wall has no
    /// unrolled plane, so its run winds by its paths. A plane's chords on the
    /// wall are carried, so this is asked only of a ring whose last segment
    /// runs along an edge that lies in the wall.
    ///
    /// Mutant: the elliptic wall's arm dropped from [`choose_roles`], which
    /// takes the ring for the unrolled wall's.
    #[test]
    fn an_elliptic_walls_ring_closed_along_a_plane_waits_for_its_curve() {
        let mut w = walled((0.3, 0.7));
        let (key, surface) = super::keyed_surface(&w.on.red.a, w.on.face);
        let geom::Surface::Cylinder { frame, .. } = *surface else {
            panic!("a round wall")
        };
        *w.on.red.a.surface_mut(key).unwrap() = geom::Surface::EllipticCylinder {
            frame,
            section: geom::SectionAxes::fixture(1.0, 0.5, Tol::witness()),
        };
        let (sin, cos) = 0.9_f64.sin_cos();
        let section = (Point3::new(0.0, 0.0, 0.0), unit(-sin, cos, 0.0));
        let lane = choose_roles(
            (&w.on.red, Operand::A),
            (w.run, &w.on.twins),
            Loose::of(&SecondaryMap::new(), &ChordJoiner::new(band())),
            None,
            RingClosure::Wall(section),
            band(),
        );
        assert!(
            matches!(lane, Ok(RoleLane::QuadricRing { face }) if face == w.on.face),
            "the lane's refusal, if it refused: {:?}",
            lane.err()
        );
    }

    /// **A ring of a cylinder's wall that goes out along a ruling and back
    /// is ordered by the record, before its curve**: by the tie, either way
    /// round, and with a slit alone it refuses, since that lane reads no
    /// sliver. Red where a wall's run is not known to fold back: the chart
    /// then reads no area, and refuses.
    #[test]
    fn a_walls_run_along_a_ruling_and_back_takes_the_ties_order() {
        let mut w = walled((0.3, 0.7));
        let (run, back) = (w.run, w.back);
        let (sin, cos) = 0.9_f64.sin_cos();
        let section = (Point3::new(0.0, 0.0, 0.0), unit(-sin, cos, 0.0));
        w.on.tie(run.0, [run.0, back]);
        assert_eq!(w.order(section).unwrap(), run, "the first tied germ");
        w.on.tie(run.0, [back, run.0]);
        assert_eq!(w.order(section).unwrap(), (run.1, run.0), "the second");
        w.on.red.pierce_rings.clear();
        w.on.red.slit_tips[0] = SlitTips::of_pairs([(w.q, w.on.face)]);
        let slit = w.order(section);
        assert!(
            matches!(
                slit,
                Err(BooleanError::SlitFaceGlued { operand: Operand::A, face, gap: SlitFaceGap::RingRun })
                    if face == w.on.face
            ),
            "a slit: {slit:?}"
        );
    }

    /// **A wall's run past a vertex of its ruling goes back along the
    /// chord**, which is not yet computed: the segment between the run's two
    /// ends stands for it. Out along two edges of one ruling, past a vertex
    /// between the ends or beyond the far one, the tie at the start orders
    /// the run; past a vertex behind the start, where the run leaves away from
    /// the chord, it refuses. The plane is one through the ruling, or one near
    /// tangent whose arc stands to either side of it, up to `√(2ε)` round
    /// the wall, as far as a plane that holds the ruling to ε can put it:
    /// the chord is refused there and not the order
    /// (`a_walls_chord_off_its_ruling_refuses_at_the_chord`).
    /// Red where a wall's corners are not read, and where a tie answers at an
    /// end the run leaves away from its chord.
    #[test]
    fn a_walls_run_past_a_vertex_of_its_ruling_folds_back_by_the_record() {
        let tol = Tol::witness();
        let (sin, cos) = 0.9_f64.sin_cos();
        let on_ruling = |z| Point3::new(cos, sin, z);
        let reach = (2.0 * tol.eps()).sqrt();
        let tangent = |beside: f64, tilt| {
            let (s, c) = (0.9 + beside * reach).sin_cos();
            (Point3::new(c, s, 0.3), unit(c, s, tilt))
        };
        let sections = [
            (Point3::new(0.0, 0.0, 0.0), unit(-sin, cos, 0.0)),
            tangent(0.0, 0.0),
            tangent(0.5, 0.0),
            tangent(-0.5, 0.0),
            tangent(0.99, 0.0),
            tangent(0.5, 0.5 * tol.eps()),
            tangent(-0.99, 0.5 * tol.eps()),
        ];
        for (origin, normal) in sections {
            for z in [0.3, 0.7] {
                let gap = (on_ruling(z) - origin).dot(normal.get()).abs();
                assert!(gap < tol.eps(), "{origin:?} {normal:?}: {gap} at {z}");
            }
        }
        for (corner, folds) in [(0.5, true), (0.9, true), (0.1, false)] {
            let mut body = Body::<f64>::new();
            let (face, _) = crate::test_support_fixtures::unit_cyl_sheet(
                &mut body,
                None,
                (0.2, 1.6),
                (0.0, 1.0),
                geom_brep::FaceSense::ALONG,
                tol,
            );
            let anchor = body
                .face(face)
                .unwrap()
                .area_loops()
                .unwrap()
                .outer()
                .cycle_loop()
                .first();
            let (p, ring) = body.ring_vertex(anchor, on_ruling(0.3), tol).unwrap();
            let first = body
                .mev_line(MevSite::Lone { r#loop: ring }, on_ruling(corner), tol)
                .unwrap();
            let back = out(&body, first.edge, first.vertex);
            let fan = MevSite::Fan {
                he1: back,
                he2: back,
            };
            let second = body.mev_line(fan, on_ruling(0.7), tol).unwrap();
            let run = (
                out(&body, first.edge, p),
                out(&body, second.edge, first.vertex),
            );
            let mut w = Walled {
                run,
                q: first.vertex,
                back,
                on: Ringed {
                    red: over(&body),
                    face,
                    twins: Twins::new(),
                },
            };
            for (tie, order) in [([run.0, back], run), ([back, run.0], (run.1, run.0))] {
                w.on.tie(run.0, tie);
                for section in sections {
                    let read = w.order(section);
                    if folds {
                        assert_eq!(read.unwrap(), order, "z = {corner}: {section:?}");
                    } else {
                        assert!(unread(&read, false), "z = {corner}: {section:?}: {read:?}");
                    }
                }
            }
        }
    }

    /// **A wall's island turns about the face's outward normal**: one that
    /// goes up a ruling, on round the wall and down again runs clockwise
    /// seen from outside, and so counterclockwise on a wall whose outward
    /// normal points to the axis, and each the other way run back. Red
    /// where the face's sense is not folded in, or is folded in twice.
    #[test]
    fn a_wall_islands_turn_is_about_the_faces_outward_normal() {
        let tol = Tol::witness();
        let at = |u: f64, z| Point3::new(u.cos(), u.sin(), z);
        let section = (Point3::new(0.0, 0.0, 0.3), unit(0.0, 0.0, 1.0));
        for (sense, ccw) in [
            (geom_brep::FaceSense::ALONG, false),
            (geom_brep::FaceSense::AGAINST, true),
        ] {
            let mut body = Body::<f64>::new();
            let (face, _) = crate::test_support_fixtures::unit_cyl_sheet(
                &mut body,
                None,
                (0.2, 1.6),
                (0.0, 1.0),
                sense,
                tol,
            );
            let outer = body.face(face).unwrap().area_loops().unwrap().outer();
            let anchor = outer.cycle_loop().first();
            let (p, ring) = body.ring_vertex(anchor, at(0.9, 0.3), tol).unwrap();
            let up = body
                .mev_line(MevSite::Lone { r#loop: ring }, at(0.9, 0.7), tol)
                .unwrap();
            let fan = |he| MevSite::Fan { he1: he, he2: he };
            let top = crate::test_support_fixtures::cyl_arc_at(0.7, 0.9, 1.3);
            let on = body
                .mev(fan(out(&body, up.edge, up.vertex)), at(1.3, 0.7), top, tol)
                .unwrap();
            let down = body
                .mev_line(fan(out(&body, on.edge, on.vertex)), at(1.3, 0.3), tol)
                .unwrap();
            let there = (out(&body, up.edge, p), out(&body, down.edge, on.vertex));
            let back = (
                out(&body, down.edge, down.vertex),
                out(&body, up.edge, up.vertex),
            );
            let red = over(&body);
            for (run, ccw) in [(there, ccw), (back, !ccw)] {
                let turn = super::ring_run_turn(
                    (&red, Operand::A),
                    face,
                    (run, &Twins::new()),
                    super::IslandClosing::Wall(section),
                    band(),
                );
                assert_eq!(turn.unwrap(), super::RunTurn::Encloses { ccw }, "{sense:?}");
            }
        }
    }

    /// **A wall's island is closed by the chord on its own plane**, the one
    /// that the join mints, wherever the run's ends stand off that plane. A
    /// run goes over the crest of one steep section, and is closed along the
    /// plane of another, which holds the run's ends within ε. The two crests
    /// stand several ε apart, and the island turns by which is the higher.
    /// The join certifies its chord, whose crest is the closing plane's. Red
    /// where the closing is laid through the run's end: the end is a share
    /// of ε off the section, which is many ε of height on a steep flank.
    #[test]
    fn a_walls_island_is_closed_by_the_chord_on_its_own_plane() {
        let eps = Tol::witness().eps();
        // `1 − cos x`, in its own digits.
        let sag = |x: f64| 2.0 * (0.5 * x).sin().powi(2);
        // Half the run's azimuth, and the crest and the semi-amplitude of
        // the run's section and of the closing's: some hundreds of metres, as far
        // as a centre is read at the least ε.
        let mut cases = Vec::new();
        for past in [0.0, 0.5 * eps, 0.9 * eps] {
            for share in [0.5, -0.5] {
                // Both ends `past` beside the closing's section.
                let (half, crest, steep) = (0.04, 0.8, 400.0);
                let wide = half + past;
                let rise = steep * (sag(wide) - sag(half));
                let lift = if past == 0.0 { 50.0 * eps } else { rise };
                let top = crest + share * lift;
                let run = (top - crest + steep * sag(half)) / sag(wide);
                cases.push((wide, (top, run), (crest, steep)));
            }
        }
        for (half, slope) in [(0.06, 20.0), (0.05, 10.0), (0.1, 12.0)] {
            // The closing's section `shift` under both ends, 0.8 ε off them.
            let (rise, shift) = (0.5 * slope * half, 0.8 * eps * f64::hypot(1.0, slope));
            let (top, crest) = (0.2 + rise - 0.5 * shift, 0.2 + rise - shift);
            let run = (rise - 0.5 * shift) / sag(half);
            cases.push((half, (top, run), (crest, rise / sag(half))));
        }
        for (half, over, under) in cases {
            let (turn, minted, joined) = over_a_crest(half, over, under);
            let (top, crest) = (over.0, under.0);
            let label = format!("{half}, crests at {top} and {crest}");
            assert!((minted - crest).abs() < 0.1 * eps, "{label}: {minted}");
            assert!((top - minted).abs() > 1.5 * eps, "{label}: {minted}");
            assert!(joined.is_ok(), "{label}: {joined:?}");
            // Its run passes over the chord where its crest is the higher.
            let clockwise = top > crest;
            assert!(
                !matches!(turn, Ok(super::RunTurn::Encloses { ccw }) if ccw == clockwise),
                "{label}: {:.1} ε apart, read {turn:?} the other way",
                (top - crest) / eps
            );
        }
    }

    /// A run on the unit cylinder along the section `z = top − steep·(1 −
    /// cos u)`, `u` from `−half` to `half` about an azimuth, and closed along
    /// the plane of another such: the turn that is read of it, the height of
    /// the crest of the chord that the join mints, and what the join answers.
    #[allow(clippy::type_complexity)]
    fn over_a_crest(
        half: f64,
        (top, steep): (f64, f64),
        (crest, closing): (f64, f64),
    ) -> (
        Result<super::RunTurn, BooleanError>,
        f64,
        Result<Vec<EdgeKey>, crate::chord_join::JoinError>,
    ) {
        let tol = Tol::witness();
        let foot = 0.9_f64;
        let (s, c) = foot.sin_cos();
        let at = |u: f64, z| Point3::new((foot + u).cos(), (foot + u).sin(), z);
        let low = top - steep * 2.0 * (0.5 * half).sin().powi(2);
        let (p, q) = (at(-half, low), at(half, low));
        let mut body = Body::<f64>::new();
        let (face, _) = crate::test_support_fixtures::unit_cyl_sheet(
            &mut body,
            None,
            (0.2, 1.6),
            (0.0, 1.0),
            geom_brep::FaceSense::ALONG,
            tol,
        );
        let wall = body.get_face(face).unwrap().surface;
        let normal = unit(c, s, -steep.recip());
        let carrier = geom::Curve3::ellipse(
            Point3::new(0.0, 0.0, top - steep),
            normal.get() * -1.0,
            geom_core::Size::fixture(steep.hypot(1.0)),
            geom_core::Size::fixture(1.0),
            Vec3::new(c, s, steep),
        )
        .unwrap();
        for (u, end) in [(-half, p), (half, q)] {
            assert!(carrier.eval(u).distance(end) < 0.1 * tol.eps());
        }
        let outer = body.face(face).unwrap().area_loops().unwrap().outer();
        let anchor = outer.cycle_loop().first();
        let (vp, ring) = body.ring_vertex(anchor, p, tol).unwrap();
        let null = body
            .mev_null(MevSite::Lone { r#loop: ring }, NewVertexSide::Above)
            .unwrap();
        let fan = |he| MevSite::Fan { he1: he, he2: he };
        let plane = body.add_plane(geom::Surface::Plane {
            frame: geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                at(0.0, top),
                normal,
                Vec3::new(-s, c, 0.0),
            )),
        });
        let over_top = EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(wall, plane),
                selector: geom_brep::CurveSelector::Witness(at(0.0, top)),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: -half,
            param_end: half,
        };
        let on = body
            .mev(fan(out(&body, null.edge, vp)), q, over_top, tol)
            .unwrap();
        let far = body
            .mev_null(fan(out(&body, on.edge, on.vertex)), NewVertexSide::Above)
            .unwrap();
        let run = (
            out(&body, null.edge, null.vertex),
            out(&body, far.edge, on.vertex),
        );
        let (origin, normal) = (at(0.0, crest), unit(c, s, -closing.recip()));
        let mut red = over(&body);
        let turn = super::ring_run_turn(
            (&red, Operand::A),
            face,
            (run, &Twins::new()),
            super::IslandClosing::Wall((origin, normal)),
            band(),
        );
        let body = &mut red.a;
        let mut joiner = crate::chord_join::ChordJoiner::new(band());
        let locus = crate::chord_join::SegmentEdge::Locus(None);
        let plan = joiner.plan(body, run, locus).unwrap();
        let mut ctx = crate::chord_join::SectionCtx {
            origin,
            normal,
            plane_key: None,
        };
        // Up the flank at either end.
        let up = |az: f64| Vec3::new(-s * az, c * az, half * closing).normalize();
        let leave = crate::chord_join::Leave {
            at: [(run.0, up(1.0)), (run.1, up(-1.0))],
            datum: crate::chord_join::Datum::Germ,
        };
        let lane =
            crate::chord_join::JoinLane::Split(&mut ctx, crate::chord_join::SectionSource::OfChord);
        let curve = joiner
            .segment_curve(body, &plan, lane, leave)
            .unwrap()
            .unwrap();
        let spec = curve.spec().unwrap();
        let minted = spec.carrier.mid_point(spec.param_start, spec.param_end).z;
        (turn, minted, joiner.join(body, &plan, &curve, &[], tol))
    }

    /// **A wall's folded run builds along its ruling or refuses at its
    /// chord**, whatever the record's order, under each plane that holds
    /// the ruling's ends to ε: one through the ruling, one near tangent
    /// there, one tangent along a ruling `√(1.6ε)` round the wall, and one
    /// tilted, whose arc leaves a short ruling on a tall wall. A plane that
    /// does not hold an end may order the run by the turn of its own arc,
    /// and that chord refuses too. Red if a chord off the ruling certifies. The chord's end gate answers
    /// `SectionUnresolved` where a long ellipse's own rounding is past ε.
    #[test]
    fn a_walls_chord_off_its_ruling_refuses_at_the_chord() {
        const NOT_HELD: &str = "a plane far off the end";
        let eps = Tol::witness().eps();
        let off = |az: f64| (0.9 + az).sin_cos();
        let on = (off(0.0).1, off(0.0).0);
        // The plane's foot azimuth past the ruling's, its depth inside the
        // wall at p, its tilt against the axis, and q's height.
        for (label, az, depth, tilt, to, builds) in [
            ("through", std::f64::consts::FRAC_PI_2, 1.0, 0.0, 0.7, true),
            ("tangent", 0.0, 0.0, 0.0, 0.7, true),
            ("near tangent, inside", 0.0, 0.5 * eps, 0.0, 0.7, true),
            ("near tangent, outside", 0.0, -0.5 * eps, 0.0, 0.7, true),
            (
                "tangent beside it",
                (1.6 * eps).sqrt(),
                0.0,
                0.0,
                0.7,
                false,
            ),
            ("tilted", 0.0, 0.1 * eps, 20.0 * eps, 0.34, false),
            (NOT_HELD, -(8.0 * eps).sqrt(), 0.0, -1e-3, 0.7, false),
        ] {
            let mut w = walled((0.3, to));
            w.on.tie(w.run.0, [w.run.0, w.back]);
            let (s, c) = off(az);
            let origin = Point3::new(c * (1.0 - depth), s * (1.0 - depth), 0.3);
            let normal = unit(c, s, -tilt);
            for z in [0.3, to] {
                let vertex = Point3::new(on.0, on.1, z);
                let gap = (vertex - origin).dot(normal.get()).abs();
                assert!(
                    gap <= eps || label == NOT_HELD,
                    "{label}: the plane holds z = {z}: {gap}"
                );
            }
            let order = w.order((origin, normal)).unwrap();
            if label != NOT_HELD {
                assert_eq!(order, w.run, "{label}: the record's order");
            }
            let mut joiner = crate::chord_join::ChordJoiner::new(band());
            let body = &mut w.on.red.a;
            let plan = joiner
                .plan(body, order, crate::chord_join::SegmentEdge::Locus(None))
                .unwrap();
            let mut ctx = crate::chord_join::SectionCtx {
                origin,
                normal,
                plane_key: None,
            };
            let leave = crate::chord_join::Leave {
                at: [
                    (order.0, Vec3::new(0.0, 0.0, 1.0)),
                    (order.1, Vec3::new(0.0, 0.0, -1.0)),
                ],
                datum: crate::chord_join::Datum::Germ,
            };
            let curve = joiner
                .segment_curve(
                    body,
                    &plan,
                    crate::chord_join::JoinLane::Split(
                        &mut ctx,
                        crate::chord_join::SectionSource::OfChord,
                    ),
                    leave,
                )
                .unwrap()
                .unwrap();
            // A straight chord between the two vertices states no curve.
            let astray = curve.spec().map_or(0.0, |s| {
                let mid = s.carrier.mid_point(s.param_start, s.param_end);
                (mid.x - on.0).hypot(mid.y - on.1)
            });
            let joined = joiner.join(body, &plan, &curve, &[], Tol::witness());
            if builds {
                assert!(joined.is_ok(), "{label}: {joined:?}");
                assert!(astray <= eps, "{label}: the chord is {astray} off");
            } else {
                assert!(
                    matches!(
                        joined,
                        Err(crate::JoinError::Euler(
                            crate::EulerOpError::DescriptionUncertified { .. }
                        ) | crate::JoinError::SectionUnresolved { .. })
                    ),
                    "{label}: {joined:?}"
                );
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod frame_dispatch_tests {
    use geom_core::{Point3, Tol, Vec3};

    use super::{StraightError, pair_section_straight, pair_section_straight_at};

    fn band() -> geom_core::Band {
        geom_core::Band::linear(Tol::witness()).expect("a linear band")
    }

    fn plane() -> geom::Surface<f64> {
        geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
    }

    fn cylinder(axis: Vec3<f64>) -> geom::Surface<f64> {
        geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, Vec3::new(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    fn sphere() -> geom::Surface<f64> {
        geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        }
    }

    /// A sphere touching [`cylinder`]'s unit wall from outside its
    /// axis at one azimuth (`R = r + d`), the transverse frame's node.
    fn node_sphere() -> geom::Surface<f64> {
        geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.5, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.5, geom_core::Tol::witness()),
        }
    }

    /// A cylinder about `axis` through `origin`. The chart's `u_ref` is
    /// any unit vector across the axis: this dispatch never reads it.
    fn cylinder_at(origin: Point3<f64>, axis: Vec3<f64>, radius: f64) -> geom::Surface<f64> {
        geom::Surface::Cylinder {
            frame: geom::Frame::new(origin, axis, axis.orthonormal_basis().0),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        }
    }

    /// The trap, closed: a germ pair with no section arm must refuse,
    /// never answer `None`. `None` is the straight-chord verdict, and
    /// handing it to a curved pair mints a chord along a locus that is
    /// not a line.
    ///
    /// A cylinder pair is read on its section value, never here, so the
    /// dispatch answers it a desync; every other kind pair falls
    /// through to the dispatch's final arm, where `NoArm` is the only
    /// reachable answer.
    #[test]
    fn a_pair_without_an_arm_refuses_and_never_answers_straight() {
        // `cylinder_pair` marks the rows whose kinds can reach the
        // coplanarity split at all.
        let curved_pairs = [
            // Crossing axes: the locus is a space quartic (or, at equal
            // radii, the bisector ellipses) — never a line.
            (
                cylinder(Vec3::new(0.0, 0.0, 1.0)),
                cylinder(Vec3::new(1.0, 0.0, 0.0)),
                true,
            ),
            (
                cylinder(Vec3::new(0.0, 0.0, 1.0)),
                cylinder(Vec3::new(0.0, 1.0, 1.0).normalize()),
                true,
            ),
            // Skew axes, equal and unequal radii. The displacement is
            // along the common perpendicular `a1 x a2`: displacing
            // along either AXIS leaves the two lines meeting.
            (
                cylinder(Vec3::new(0.0, 0.0, 1.0)),
                cylinder_at(Point3::new(0.0, 0.5, 0.0), Vec3::new(1.0, 0.0, 0.0), 1.0),
                true,
            ),
            (
                cylinder(Vec3::new(0.0, 0.0, 1.0)),
                cylinder_at(Point3::new(0.0, 0.5, 0.0), Vec3::new(1.0, 0.0, 0.0), 0.4),
                true,
            ),
        ];
        for (a, b, cylinder_pair) in curved_pairs {
            if cylinder_pair {
                // Two cylinders are read on the section value
                // (`cylinder_read`): the dispatch reaching them is a
                // desync, never the straight chord.
                assert!(
                    matches!(
                        pair_section_straight(&a, &b, band()),
                        Err(StraightError::Desync(_))
                    ),
                    "a cylinder pair has no frame and must refuse rather than default to the \
                     straight chord"
                );
            } else {
                let got = pair_section_straight(&a, &b, band());
                assert!(
                    matches!(got, Err(StraightError::NoArm)),
                    "a non-cylinder pair with no arm must refuse with NoArm exactly — \
                     the nodes variant is not reachable for these kinds"
                );
            }
        }
        // Cylinder × sphere has no frame at all: the operation's section
        // table reads it, so the dispatch reaching it is a desync, in
        // both orders and at the figure-eight's node as anywhere.
        let z = Vec3::new(0.0, 0.0, 1.0);
        for (a, b) in [
            (cylinder(z), node_sphere()),
            (node_sphere(), cylinder(z)),
            (cylinder(z), sphere()),
        ] {
            assert!(
                matches!(
                    pair_section_straight(&a, &b, band()),
                    Err(StraightError::Desync(_))
                ),
                "a cylinder × sphere pair has no frame"
            );
        }
    }

    /// **A served cone pair the value reads elsewhere is held through its
    /// door, so a straight ask of it is a desync**: a sphere on a cone's
    /// axis (the coaxial circles) and two cones of one aperture on parallel
    /// axes (the plane conic, read over the two faces' region) are read
    /// elsewhere by the value, and their door lists their components on it
    /// (`geom_brep::ClosedDoor::on_the_value`), which the section table
    /// holds, so no germ of theirs asks the straight dispatch: it reads
    /// them as it reads every pair the value builds, a desync, the same
    /// sphere off the axis and a tilted cone among them. The dispatch
    /// decides no pose: before the door listed them it re-decided both
    /// poses to answer `NoArm`. Red if any of the four answers other than a
    /// desync, or the door lists nothing for the two poses read elsewhere.
    #[test]
    fn a_cone_pair_read_elsewhere_is_held_through_its_door_so_a_straight_ask_desyncs() {
        let cone = |apex: Point3<f64>| {
            geom::Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(apex, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
                geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_6),
            ))
        };
        let ball = |centre: Point3<f64>, radius: f64| geom::Surface::Sphere {
            frame: geom::Frame::new(centre, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let k = cone(Point3::new(0.0, 0.0, 0.0));
        let ball_region = geom_brep::ExtentBall::of_box(
            Point3::new(-3.0, -3.0, -3.0),
            Point3::new(3.0, 3.0, 3.0),
        );
        let frame =
            |a: &geom::Surface<f64>, b: &geom::Surface<f64>| pair_section_straight_at(a, b, band());
        let parallel = cone(Point3::new(1.0, 0.0, 0.0));
        let on_axis = ball(Point3::new(0.0, 0.0, 2.0), 1.5);
        for (what, other) in [
            ("a sphere on the cone's axis", &on_axis),
            ("a cone of one aperture on a parallel axis", &parallel),
        ] {
            for (a, b) in [(&k, other), (other, &k)] {
                let read = geom_brep::pair_section(
                    a,
                    b,
                    Some(ball_region),
                    None::<geom_core::NoLane>,
                    band(),
                );
                let Ok(geom_brep::SectionRead::Elsewhere(door)) = read else {
                    panic!("{what}: the value reads the pose elsewhere: {read:?}");
                };
                let listed = door.on_the_value(a, b, Some(ball_region), band());
                assert!(
                    matches!(&listed, Some(Ok(section)) if section
                        .counted()
                        .is_some_and(|c| c.len() == 2)),
                    "{what}: the door lists its two components on the value: {listed:?}"
                );
                assert!(
                    matches!(frame(a, b), Err(StraightError::Desync(_))),
                    "{what}: held through its door, so a straight ask is a desync"
                );
            }
        }
        let tilted = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(2.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 1.0).normalize(),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(0.3),
        ));
        for (what, other) in [
            (
                "a sphere off the axis",
                ball(Point3::new(0.8, 0.0, 2.0), 0.5),
            ),
            ("a tilted cone", tilted),
        ] {
            assert!(
                matches!(frame(&k, &other), Err(StraightError::Desync(_))),
                "{what} is held by the table, so a straight ask is a desync"
            );
        }
    }

    /// **The nodes are a property of the whole intersecting
    /// equal-radius family, not of the perpendicular pose.** The two
    /// bisector planes' common line runs through the axes' meeting
    /// point along `â₁ × â₂` and is perpendicular to both axes, so it
    /// meets both walls at `p ± r·n̂`, where `n̂ = unit(â₁ × â₂)` — the
    /// unit matters, since `‖â₁ × â₂‖ = sin θ` puts the raw product
    /// strictly inside the walls at every pose but 90°, which is why
    /// the row below normalizes — and those two points
    /// therefore lie on BOTH section ellipses, at every angle between
    /// the axes. This row reads them straight out of the section
    /// table, which is where the claim in
    /// the section table's `nodes` doc is checkable.
    #[test]
    fn the_equal_radius_section_always_crosses_at_two_nodes() {
        use geom_brep::{EqualCylinderSection, cylinder_cylinder_section};
        let p = Point3::new(0.3, -0.2, 0.7);
        let a1 = Vec3::new(0.0, 0.0, 1.0);
        for deg in [20.0_f64, 45.0, 90.0, 130.0] {
            let t = deg.to_radians();
            let a2 = Vec3::new(t.sin(), 0.0, t.cos());
            let r = 0.9;
            let c1 = geom::Surface::Cylinder {
                frame: geom::Frame::new(p, a1, Vec3::new(1.0, 0.0, 0.0)),
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            };
            let c2 = geom::Surface::Cylinder {
                frame: geom::Frame::new(p, a2, a2.cross(Vec3::new(0.0, 1.0, 0.0)).normalize()),
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            };
            let sec = cylinder_cylinder_section(
                &c1,
                &c2,
                &geom_brep::ExtentBall::fixture(Point3::origin(), 1.0),
                band(),
            )
            .expect("intersecting equal-radius axes have a section");
            let EqualCylinderSection::TwoEllipses { e1, e2, .. } = sec else {
                panic!("{deg}°: the intersecting equal-radius section is the ellipse pair");
            };
            let n = a1.cross(a2).normalize();
            for sign in [1.0_f64, -1.0] {
                let pinch = p + n * (sign * r);
                for (name, e) in [("e1", &e1), ("e2", &e2)] {
                    let geom::Curve3::Ellipse(conic_k) = *e else {
                        panic!("{deg}°, {name}: the section carried a non-ellipse");
                    };
                    let (center, axis, u_ref) = (
                        conic_k.frame().origin(),
                        conic_k.axis(),
                        conic_k.plane_basis().0,
                    );
                    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
                    // The eccentric anomaly of the pinch point, read
                    // off the ellipse's own frame and turned into its
                    // parameter by the anchor's anomaly (zero held at the
                    // centre), then evaluated back: an exact round trip
                    // iff the point is ON the curve, and no projection
                    // lane is involved.
                    let v_ref = axis.cross(u_ref);
                    let w = pinch - center;
                    let (s0, c0) = geom::Conic::principal_anomaly(&conic_k, 0.0);
                    let t = (w.dot(v_ref) / semi_v).atan2(w.dot(u_ref) / semi_u) - s0.atan2(c0);
                    let d = (e.eval(t) - pinch).norm();
                    assert!(
                        d < 1e-12,
                        "{deg}°, {name}, sign {sign}: the node is {d} off the ellipse"
                    );
                }
            }
        }
    }

    /// **The one pair that EARNS the straight answer, and the pairs the
    /// section value builds, which are never read as straight**: their
    /// germs are read by their section's components, so the dispatch
    /// reaching one is a desync, never the straight chord.
    #[test]
    fn the_straight_pair_is_proven_and_the_valued_pairs_desync() {
        assert!(
            matches!(pair_section_straight(&plane(), &plane(), band()), Ok(())),
            "plane×plane is straight by construction"
        );
        let z = Vec3::new(0.0, 0.0, 1.0);
        let x = Vec3::new(1.0, 0.0, 0.0);
        for (label, a, b) in [
            ("plane × rim", plane(), cylinder(z)),
            ("rulings × plane", cylinder(x), plane()),
            ("plane × sphere", plane(), sphere()),
            ("sphere × sphere", sphere(), node_sphere()),
            ("two cylinders", cylinder(z), cylinder(z)),
        ] {
            assert!(
                matches!(
                    pair_section_straight(&a, &b, band()),
                    Err(StraightError::Desync(_))
                ),
                "{label}: a pair the value builds has no frame"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rulings_lane_rows {
    use super::*;

    /// **The rulings lane refuses any chord that is not a ruling, naming
    /// the wall it came from.** A tangent chord on either side is the
    /// walls touching, refused naming that side's wall; a conic is a
    /// desync; two straight chords pass.
    #[test]
    fn a_chord_that_is_not_a_ruling_refuses_naming_its_wall() {
        use crate::chord_join::SegmentCurve;
        use slotmap::KeyData;
        let he = |n: u64| HalfEdgeKey::from(KeyData::from_ffi(n));
        let face = |n: u64| FaceKey::from(KeyData::from_ffi(n));
        let (fa, fb) = (face(3), face(7));
        let line = geom::Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        );
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let (s1, s2) = Default::default();
        let witness = Point3::new(0.0, 0.0, 0.5);
        let spec = |description, carrier: &geom::Curve3<f64>| geom_brep::EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(carrier.clone()),
            param_start: 0.0,
            param_end: 1.0,
        };
        let curve = |spec| SegmentCurve::of((he(1), he(2)), spec);
        let straight = curve(None);
        let ask = |a: &SegmentCurve<f64>, b: &SegmentCurve<f64>| {
            rulings_are_straight([
                (a, Operand::A, fa, geom::SurfaceKind::Cylinder),
                (b, Operand::B, fb, geom::SurfaceKind::Cylinder),
            ])
        };
        assert!(ask(&straight, &straight).is_ok(), "two rulings pass");
        // The tangent chord is the ruling under either description the
        // must-carry rule can give it.
        let intrinsic = curve(Some(spec(
            geom_brep::EdgeDescriptionSpec::TangentIntersection {
                pair: geom_brep::SurfacePair::new(s1, s2),
                witness,
            },
            &line,
        )));
        let conventional = curve(Some(spec(geom_brep::EdgeDescriptionSpec::chart(s2), &line)));
        for (label, got, operand, wall) in [
            ("A touches", ask(&intrinsic, &straight), Operand::A, fa),
            ("B touches", ask(&straight, &intrinsic), Operand::B, fb),
            (
                "A touches, conventional",
                ask(&conventional, &straight),
                Operand::A,
                fa,
            ),
            (
                "B touches, conventional",
                ask(&straight, &conventional),
                Operand::B,
                fb,
            ),
        ] {
            assert!(
                matches!(
                    got,
                    Err(BooleanError::CurvedBooleanUnsupported {
                        operand: o,
                        face: f,
                        kind: geom::SurfaceKind::Cylinder,
                    }) if o == operand && f == wall
                ),
                "{label}: {got:?}"
            );
        }
        let conic = curve(Some(spec(
            geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(witness),
            },
            &circle,
        )));
        assert!(
            matches!(
                ask(&straight, &conic),
                Err(BooleanError::JoinDesync {
                    what: "a rulings lane's plane cut a wall in a conic"
                })
            ),
            "a conic is a desync"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A null half's sense is one side set's.** A start that is only
    /// a below end is up, only an above end down; one in both sets, or
    /// in neither, names no sense and refuses.
    #[test]
    fn a_vertex_in_both_side_sets_names_no_sense() {
        let mut keys = slotmap::SlotMap::<VertexKey, ()>::with_key();
        let [below, above, both, neither] = [(); 4].map(|()| keys.insert(()));
        let mut sides = Sides {
            in_set: SecondaryMap::new(),
            out_set: SecondaryMap::new(),
        };
        for v in [below, both] {
            sides.in_set.insert(v, ());
        }
        for v in [above, both] {
            sides.out_set.insert(v, ());
        }
        assert!(matches!(sides.starts_up(below), Ok(true)), "below end");
        assert!(matches!(sides.starts_up(above), Ok(false)), "above end");
        assert!(
            matches!(sides.starts_up(both), Err(BooleanError::JoinDesync { what }) if what.contains("both")),
            "both ends"
        );
        assert!(
            matches!(sides.starts_up(neither), Err(BooleanError::JoinDesync { what }) if what.contains("neither")),
            "neither end"
        );
    }

    /// **A germ faces only a partner on its own branch**: two germs on
    /// one line pointing at each other's sites face; a site on another
    /// branch (here a second line crossing the first, its chord ahead of
    /// both germs across the crossing) passes the chord test, and the
    /// branches part them. The rule reads the germs' branches alone,
    /// never the face kinds. Red against a `facing` that skips the
    /// branch check.
    #[test]
    #[allow(clippy::expect_used)]
    fn facing_on_crossing_lines_pairs_only_along_the_germs_own_line() {
        use geom_core::{Point3, Tol, Vec3};
        let band = Band::linear(Tol::witness()).expect("a linear band");
        let germ = |dir: Vec3<f64>, branch| HalfGerm {
            he: HalfEdgeKey::default(),
            a_face: FaceKey::default(),
            b_face: FaceKey::default(),
            a_locus: super::super::Locus::InFace(FaceKey::default()),
            b_locus: super::super::Locus::InFace(FaceKey::default()),
            dir,
            branch,
        };
        let crossing = Point3::new(0.0, 0.0, 0.0);
        // Line 0 along `(1, 1, 0)`, line 1 along `(1, −1, 0)`. The germ
        // at `(−1, −1, 0)` runs up line 0 toward the crossing.
        let p1 = crossing + Vec3::new(-1.0, -1.0, 0.0);
        let g1 = germ(
            Vec3::new(1.0, 1.0, 0.0).normalize(),
            SectionPick::Component(0),
        );
        // On line 0, beyond the crossing, facing back down it.
        let along = crossing + Vec3::new(1.0, 1.0, 0.0);
        let g_along = germ(
            Vec3::new(-1.0, -1.0, 0.0).normalize(),
            SectionPick::Component(0),
        );
        // On line 1, beyond the crossing, running up it: the chord
        // `(2, 0, 0)` is ahead of both germs.
        let across = crossing + Vec3::new(1.0, -1.0, 0.0);
        let dir_across = Vec3::new(-1.0, 1.0, 0.0).normalize();
        assert!(
            matches!(
                straight_facing(&g1, &g_along, p1, along, band),
                Ok(Faced::Line(_))
            ),
            "one line: the partner along the germ's line faces it"
        );
        assert!(
            matches!(
                straight_facing(
                    &g1,
                    &germ(dir_across, SectionPick::Component(1)),
                    p1,
                    across,
                    band
                ),
                Ok(Faced::Apart)
            ),
            "the site on the other line is no partner"
        );
        assert!(
            matches!(
                straight_facing(
                    &g1,
                    &germ(dir_across, SectionPick::Component(0)),
                    p1,
                    across,
                    band
                ),
                Ok(Faced::Line(_))
            ),
            "the chord test alone faces it: the branch is what parts them"
        );
    }
}

#[cfg(test)]
mod kind_arm_rows {
    use super::{KindArm, kind_arm};
    use geom::SurfaceKind::{self, Approx, Cone, Cylinder, Nurbs, Plane, Sphere, Torus};

    /// **The edge-plane lane is the fallthrough's alone.** Every face
    /// pair with an arm keeps it, so a germ along an edge in such a pair
    /// rides the pair's own datum; only the pairs with none reach the
    /// edge-plane lane.
    #[test]
    fn the_edge_plane_lane_takes_only_the_pairs_no_arm_takes() {
        let kinds: [SurfaceKind; 7] = [Plane, Cylinder, Cone, Sphere, Torus, Nurbs, Approx];
        let armed = [
            ((Plane, Plane), KindArm::Planar),
            ((Plane, Sphere), KindArm::PlaneWall),
            ((Plane, Cylinder), KindArm::PlaneWall),
            ((Plane, Cone), KindArm::PlaneWall),
            ((Plane, Torus), KindArm::PlaneWall),
            ((Sphere, Plane), KindArm::WallPlane),
            ((Cylinder, Plane), KindArm::WallPlane),
            ((Cone, Plane), KindArm::WallPlane),
            ((Torus, Plane), KindArm::WallPlane),
        ];
        for a in kinds {
            for b in kinds {
                let want = armed
                    .iter()
                    .find(|(pair, _)| *pair == (a, b))
                    .map_or(KindArm::None, |&(_, arm)| arm);
                assert_eq!(kind_arm(a, b), want, "{a:?} × {b:?}");
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod first_pair_rows {
    use super::*;

    /// A straight germ's partner at `chord`, met `at`th.
    fn met<T: Decide<Value = T>>(at: usize, germ: Slot, partner: Slot, chord: T) -> Met<T> {
        let reach = PartnerDistance {
            chord,
            ahead: Ahead::Line(OnLine {
                travel: chord,
                site: Point3::new(chord, T::zero(), T::zero()),
            }),
        };
        (at, reach, (partner, germ))
    }

    /// Two mutual pairs whose chords differ by five zeros, the first met
    /// first.
    fn two_pairs(zero: f64) -> Vec<Met<f64>> {
        let (a, b, c, d) = ((0, 0), (1, 0), (2, 0), (3, 0));
        vec![
            met(1, a, b, 1.0 + 5.0 * zero),
            met(2, b, a, 1.0 + 5.0 * zero),
            met(3, c, d, 1.0),
            met(4, d, c, 1.0),
        ]
    }

    fn by_germ<T: Decide>(mets: Vec<Met<T>>) -> BTreeMap<Slot, Met<T>> {
        mets.into_iter().map(|m| (m.2.1, m)).collect()
    }

    fn escalates_nearest(got: &Result<Option<(Slot, Slot)>, BooleanError>) -> bool {
        matches!(got, Err(BooleanError::Escalated(diag))
            if diag.predicate == GermJoinRead::Nearest.erased())
    }

    /// **A mutual pair's two entries must read one distance**
    /// ([`first_pair`]): the entry dropped stands for the one kept only
    /// where they decide `Zero` apart. Two entries decided apart, or in
    /// band of each other, refuse as a desync, and a poisoned chord on the
    /// entry dropped escalates on its margin, rather than either being
    /// discarded unread. Red where the dropped entry is not read.
    #[test]
    fn a_mutual_pairs_two_entries_read_one_distance_or_desync() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let (a, b, c, d) = ((0, 0), (1, 0), (2, 0), (3, 0));
        let desync = |got: &Result<Option<(Slot, Slot)>, BooleanError>| {
            matches!(got, Err(BooleanError::JoinDesync { .. }))
        };
        let apart = by_germ(vec![
            met(1, a, b, 3.0),
            met(2, b, a, 3.5),
            met(3, c, d, 1.0),
            met(4, d, c, 1.0),
        ]);
        let got = first_pair(apart, band);
        assert!(desync(&got), "two entries decided apart: {got:?}");
        let close = by_germ(vec![
            met(1, a, b, 3.0),
            met(2, b, a, 3.0 + 4e-6),
            met(3, c, d, 1.0),
            met(4, d, c, 1.0),
        ]);
        let got = first_pair(close, band);
        assert!(desync(&got), "two entries in band of each other: {got:?}");
        let poisoned = by_germ(vec![
            met(1, a, b, 3.0),
            met(2, b, a, f64::NAN),
            met(3, c, d, 1.0),
            met(4, d, c, 1.0),
        ]);
        let got = first_pair(poisoned, band);
        assert!(
            matches!(&got, Err(BooleanError::Escalated(diag)) if diag.margin.is_invalid()),
            "a poisoned entry dropped escalates: {got:?}"
        );
    }

    /// **A round that is not all mutual builds where one pair is nearest**
    /// ([`first_pair`], free of nothing): `a↔b` at a chord of 3, `c↔d` at
    /// 1, and `x→d` at 2, `x` not mutual. Each mutual pair is held twice,
    /// once from each germ, and reads as one pair, so `c↔d` is decided
    /// nearer than every other and commits. Red where a mutual pair's two
    /// entries read tied with each other (the round would refuse
    /// [`BooleanError::JoinPairsTied`] on a pair tied with itself).
    #[test]
    fn a_round_not_all_mutual_with_one_nearest_pair_builds() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let (a, b, c, d, x) = ((0, 0), (1, 0), (2, 0), (3, 0), (4, 0));
        let own = by_germ(vec![
            met(1, a, b, 3.0),
            met(2, b, a, 3.0),
            met(3, c, d, 1.0),
            met(4, d, c, 1.0),
            met(5, x, d, 2.0),
        ]);
        let got = first_pair(own, band);
        assert!(
            matches!(got, Ok(Some((partner, germ))) if partner == d && germ == c),
            "the nearest pair commits, met first from c: {got:?}"
        );
    }

    /// **An in-band order between two pairs is free exactly where the
    /// round is all mutual** ([`first_pair`]). Two disjoint mutual straight
    /// pairs whose chords differ by five zeros, at `K = 10`: the pair met
    /// first keeps the round (conic germs:
    /// [`an_all_mutual_round_on_a_conic_is_free_of_its_pairs_in_band_order`];
    /// a narrow `K`:
    /// [`an_all_mutual_rounds_matching_is_free_of_the_commit_order`]). A
    /// fifth germ whose nearest lands in a pair, not mutual, leaves the same
    /// reading in contention, and it escalates on `GermJoinRead::Nearest`. A
    /// poisoned chord escalates even where the order is free.
    #[test]
    fn an_in_band_order_is_free_exactly_where_the_round_is_all_mutual() {
        let zero = 1e-6;
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let got = first_pair(by_germ(two_pairs(zero)), band);
        assert!(
            matches!(got, Ok(Some((partner, germ))) if partner == (1, 0) && germ == (0, 0)),
            "premises hold: the pair met first keeps the round, got {got:?}"
        );

        let contested = two_pairs(zero)
            .into_iter()
            .chain([met(5, (4, 0), (3, 0), 2.0)])
            .collect();
        let got = first_pair(by_germ(contested), band);
        assert!(escalates_nearest(&got), "a non-mutual nearest: {got:?}");

        let mut poisoned = two_pairs(zero);
        poisoned[2].1.chord = f64::NAN;
        let got = first_pair(by_germ(poisoned), band);
        assert!(
            matches!(&got, Err(BooleanError::Escalated(diag)) if diag.margin.is_invalid()),
            "a poisoned chord escalates: {got:?}"
        );
    }

    /// **An all-mutual round never compares two pairs** ([`first_pair`]):
    /// `a↔b` at a chord of `1 + s` and `c↔d` at 1. Shorter, level, in band
    /// and longer, the pair met first goes and the record is the same: each
    /// pair's two entries read as one distance, and nothing more. A germ
    /// whose nearest is not mutual makes the order matter: then it is on the
    /// record, turned between the members and left open over a box that
    /// holds both. Red where a mutual round reads the order, and where a
    /// round that is not reads none. (A mutual round over a box is driven:
    /// an interval does not see that a pair's two entries are one.)
    #[test]
    fn an_all_mutual_round_leaves_no_order_of_its_pairs_on_the_record() {
        use geom_core::Interval;
        use geom_core::k_stats::{Recorded, detached};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (a, b, c, d, x) = ((0, 0), (1, 0), (2, 0), (3, 0), (4, 0));
        fn read<T: Decide>(
            mets: Vec<Met<T>>,
            band: Band,
        ) -> (Result<Option<(Slot, Slot)>, BooleanError>, Recorded) {
            let (got, log) = detached(|| first_pair(by_germ(mets), band));
            (got, log.recorded().clone())
        }
        let boxed = |lo, hi| Interval::from_bounds(lo, hi);
        let one = boxed(1.0, 1.0);
        let wide = boxed(1.0 - 1e-3, 1.0 + 1e-3);
        let (got, over) = read(
            vec![met(1, a, b, wide), met(3, c, d, one), met(4, d, c, one)],
            band,
        );
        assert!(
            matches!(&got, Err(BooleanError::Escalated { .. })) && !over.escalations.is_empty(),
            "not all mutual, the order is left open over the box: {got:?}"
        );
        let mutual = |s: f64| {
            vec![
                met(1, a, b, 1.0 + s),
                met(2, b, a, 1.0 + s),
                met(3, c, d, 1.0),
                met(4, d, c, 1.0),
            ]
        };
        let zero = |n: usize| vec![(GermJoinRead::Nearest.erased(), Sign::Zero); n];
        let signs = |log: &Recorded| -> Vec<_> {
            log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect()
        };
        for s in [-1e-3, 0.0, 5e-9, 1e-3] {
            let (got, log) = read(mutual(s), band);
            assert!(matches!(got, Ok(Some(m)) if m == (b, a)), "{s:e}: {got:?}");
            assert_eq!(signs(&log), zero(2), "{s:e}: each pair's two entries alone");
        }
        // The one order that matters stays: `c↔d` against `a↔b` and `x→d`.
        for (s, want) in [(-1e-3, (b, a)), (1e-3, (d, c))] {
            let mets = mutual(s).into_iter().chain([met(5, x, d, 2.0)]).collect();
            let (got, log) = read(mets, band);
            assert!(matches!(got, Ok(Some(m)) if m == want), "{s:e}: {got:?}");
            let order = if s < 0.0 {
                Sign::Negative
            } else {
                Sign::Positive
            };
            assert!(signs(&log).contains(&(GermJoinRead::Nearest.erased(), order)));
        }
    }

    /// The rounds [`find_match`] runs, over straight germs at `points`
    /// partnered along `edges` (chord: the distance), each round's pair
    /// chosen by `pick` from the germs' nearest partners ([`own_nearest`]);
    /// the matching as sorted pairs.
    fn rounds(
        points: &[(f64, f64)],
        edges: &[(usize, usize)],
        band: Band,
        pick: impl Fn(BTreeMap<Slot, Met<f64>>) -> Result<Option<(Slot, Slot)>, BooleanError>,
    ) -> Result<Vec<(usize, usize)>, BooleanError> {
        let chord = |i: usize, j: usize| {
            let (p, q) = (points[i], points[j]);
            ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt()
        };
        let mut used = vec![false; points.len()];
        let mut matching = Vec::new();
        loop {
            let mut partners: BTreeMap<Slot, Vec<Met<f64>>> = BTreeMap::new();
            let mut at = 0;
            for g in 0..points.len() {
                for &(i, j) in edges {
                    let h = if i == g {
                        j
                    } else if j == g {
                        i
                    } else {
                        continue;
                    };
                    if used[g] || used[h] {
                        continue;
                    }
                    at += 1;
                    partners
                        .entry((g, 0))
                        .or_default()
                        .push(met(at, (g, 0), (h, 0), chord(g, h)));
                }
            }
            let Some(((p, _), (g, _))) = pick(own_nearest(partners, band)?)? else {
                matching.sort_unstable();
                return Ok(matching);
            };
            used[p] = true;
            used[g] = true;
            matching.push((p.min(g), p.max(g)));
        }
    }

    /// **A tie among one germ's partners refuses before [`first_pair`]**
    /// (`own_nearest`, free of nothing): eight straight germs under a
    /// band whose zero is a metre, against chords of one to two, so a
    /// germ's partners read exactly tied. The run refuses
    /// [`BooleanError::JoinPartnersTied`] and no round reaches
    /// [`first_pair`]. Red where a germ's nearest partner keeps the one
    /// met first on a tie.
    #[test]
    fn a_tie_among_a_germs_partners_refuses_before_first_pair() {
        let points = [
            (1.6374561303759052, 0.5775992446059082),
            (0.40233212126666984, 0.3418720853489539),
            (2.572078021535734, 2.269339501751353),
            (2.492829820460523, 0.6725138844041666),
            (1.1969478341656838, 1.0524143195635753),
            (0.6507604875594485, 2.121686389408788),
            (0.6512525825421824, 0.9950480970646106),
            (0.40292815436843227, 2.211559158237296),
        ];
        let edges = [
            (0, 1),
            (0, 2),
            (0, 3),
            (0, 4),
            (0, 7),
            (1, 6),
            (1, 7),
            (2, 3),
            (2, 4),
            (2, 5),
            (2, 6),
            (2, 7),
            (3, 4),
            (3, 5),
            (4, 5),
            (4, 6),
            (4, 7),
            (5, 7),
        ];
        let band = Band::new(1.0, 1.1).unwrap();
        let reached = std::cell::Cell::new(false);
        let got = rounds(&points, &edges, band, |own| {
            reached.set(true);
            first_pair(own, band)
        });
        assert!(
            matches!(&got, Err(BooleanError::JoinPartnersTied)),
            "a germ's partners tied: {got:?}"
        );
        assert!(
            !reached.get(),
            "the tie refuses before any round reaches first_pair"
        );
    }

    /// The rounds [`find_match`] runs over germs along a conic edge on
    /// the ellipse `x = 10 cos t, y = sin t` (about `+z`), each germ a
    /// parameter angle and a sense (`true` counterclockwise), its
    /// direction the tangent in that sense; partners are the pairs that
    /// leave opposite ways ([`edge_foot_of`]), ranked by their feet's
    /// travel round the conic ([`foot_travel`], [`along_sign`]) as
    /// [`super::along_facing`] builds them. Each round's pair is chosen by `pick`
    /// from the germs' nearest partners ([`own_nearest`]); the matching as
    /// sorted pairs.
    fn conic_rounds(
        germs: &[(f64, bool)],
        band: Band,
        pick: impl Fn(BTreeMap<Slot, Met<f64>>) -> Result<Option<(Slot, Slot)>, BooleanError>,
    ) -> Result<Vec<(usize, usize)>, BooleanError> {
        let curve = geom::Curve3::ellipse(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(10.0),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )
        .unwrap();
        let edge = geom_brep::CarriedComponent::closed_loop(&curve, [false, false]).unwrap();
        let site = |t: f64| Point3::new(10.0 * t.cos(), t.sin(), 0.0);
        let dir = |(t, ccw): (f64, bool)| {
            let v = Vec3::new(-10.0 * t.sin(), t.cos(), 0.0);
            let v = v / v.norm();
            if ccw { v } else { -v }
        };
        let foot = |g: (f64, bool)| edge_foot_of(&edge, (dir(g), site(g.0)), band).unwrap();
        let mut used = vec![false; germs.len()];
        let mut matching = Vec::new();
        loop {
            let mut partners: BTreeMap<Slot, Vec<Met<f64>>> = BTreeMap::new();
            let mut at = 0;
            for g in 0..germs.len() {
                for h in 0..germs.len() {
                    if g == h || used[g] || used[h] {
                        continue;
                    }
                    let (fg, fh) = (foot(germs[g]), foot(germs[h]));
                    if fg.up == fh.up {
                        continue;
                    }
                    let (pg, ph) = (site(germs[g].0), site(germs[h].0));
                    let Faced::Along(along) =
                        foot_travel(&edge, ((fg.foot.t, fg.up), (fh.foot.t, ph)), band)?
                    else {
                        continue;
                    };
                    at += 1;
                    let reach = PartnerDistance {
                        chord: (ph - pg).norm(),
                        ahead: Ahead::Foot(along),
                    };
                    partners
                        .entry((g, 0))
                        .or_default()
                        .push((at, reach, ((h, 0), (g, 0))));
                }
            }
            let Some(((p, _), (g, _))) = pick(own_nearest(partners, band)?)? else {
                matching.sort_unstable();
                return Ok(matching);
            };
            used[p] = true;
            used[g] = true;
            matching.push((p.min(g), p.max(g)));
        }
    }

    /// [`first_pair`] with its scan order reversed: the pair met last
    /// stands first.
    fn last_pick(
        own: BTreeMap<Slot, Met<f64>>,
        band: Band,
    ) -> Result<Option<(Slot, Slot)>, BooleanError> {
        let reversed = own
            .into_iter()
            .map(|(germ, (at, reach, m))| (germ, (usize::MAX - at, reach, m)))
            .collect();
        first_pair(reversed, band)
    }

    /// The fold [`first_pair`] replaced: the nearest pair by
    /// [`nearest_sign`] in scan order (reversed where asked), the incumbent
    /// kept on an exact tie.
    fn incumbent_pick(
        own: BTreeMap<Slot, Met<f64>>,
        band: Band,
        reverse: bool,
    ) -> Result<Option<(Slot, Slot)>, BooleanError> {
        let mut met: Vec<_> = own.into_values().collect();
        met.sort_by_key(|&(at, ..)| at);
        if reverse {
            met.reverse();
        }
        let mut best: Option<(PartnerDistance<f64>, (Slot, Slot))> = None;
        for (_, reach, m) in met {
            best = Some(match best {
                Some(b) if nearest_sign(reach, b.0, band)? != Sign::Negative => b,
                _ => (reach, m),
            });
        }
        Ok(best.map(|(_, m)| m))
    }

    /// **An exact tie between two mutual pairs in a round that is not all
    /// mutual refuses** ([`BooleanError::JoinPairsTied`]), since committing
    /// either first can move the matching (the argmin row's
    /// counterexample,
    /// `work/onecopy/an-argmin-by-decided-comparison-is-spelled-three-ways.md`).
    /// Six germs counterclockwise on an ellipse of aspect 10, senses
    /// `+ + − + − −`: z+ at −80°, q+ placed so that `(q, p)` and `(h, g)`
    /// tie exactly, p− at 30°, h+ at 60°, g− at 90°, w− at 150°. The first
    /// round's nearest partners are z→p, q↔p, h↔g and w→h: the tied pairs
    /// are mutual, z and w are not. Under the incumbent fold, committing
    /// `(q, p)` first turns z to its next partner by travel, g, whose chord
    /// (2.64 m) is shorter than the tie's (5.00 m): `(z, g)` then takes g
    /// from h. Committing `(h, g)` first leaves z to pair with w. Both runs
    /// complete, on two matchings. [`first_pair`] refuses in either scan
    /// order. Red where the tie is freed outside an all-mutual round.
    #[test]
    fn a_tie_between_mutual_pairs_beside_a_non_mutual_germ_refuses() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let d = f64::to_radians;
        let site = |t: f64| Point3::new(10.0 * t.cos(), t.sin(), 0.0);
        let (p, h, g) = (d(30.0), d(60.0), d(90.0));
        let tie = (site(g) - site(h)).norm();
        // Bisect q's angle on (−75°, −60°) to the chord of the tie.
        let (mut lo, mut hi) = (d(-75.0), d(-60.0));
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if (site(p) - site(mid)).norm() > tie {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let q = 0.5 * (lo + hi);
        // 0 z+, 1 q+, 2 p−, 3 h+, 4 g−, 5 w−: (q, p) is met first.
        let germs = [
            (d(-80.0), true),
            (q, true),
            (p, false),
            (h, true),
            (g, false),
            (d(150.0), false),
        ];
        assert_eq!(
            conic_rounds(&germs, band, |own| incumbent_pick(own, band, false)).unwrap(),
            vec![(0, 4), (1, 2), (3, 5)],
            "the incumbent fold, (q, p) first: z takes g"
        );
        assert_eq!(
            conic_rounds(&germs, band, |own| incumbent_pick(own, band, true)).unwrap(),
            vec![(0, 5), (1, 2), (3, 4)],
            "the incumbent fold, (h, g) first: z pairs with w"
        );
        for (order, got) in [
            (
                "scan",
                conic_rounds(&germs, band, |own| first_pair(own, band)),
            ),
            (
                "reversed",
                conic_rounds(&germs, band, |own| last_pick(own, band)),
            ),
        ] {
            assert!(
                matches!(got, Err(BooleanError::JoinPairsTied)),
                "{order} order: {got:?}"
            );
        }
    }

    /// **An all-mutual round of germs along a conic edge is free of the
    /// in-band order between its pairs** ([`first_pair`], the involution
    /// theorem, which reads no ranking): four germs on the ellipse of
    /// aspect 10, senses `+ − + −` at 0°, 20°, 180° and a little past
    /// 200°, the last placed so that the pair `(2, 3)`'s chord stands
    /// five zeros past `(0, 1)`'s, in band of it. Each germ's nearest
    /// partner is read by its foot's travel round the conic
    /// ([`edge_foot_of`], [`foot_travel`], [`along_sign`]): `0↔1` and
    /// `2↔3`, all mutual, so the round commits in either scan order with
    /// no escalation, on one matching. Red where an all-mutual round is
    /// free of nothing (it escalates on `GermJoinRead::Nearest`), and where
    /// the feet are read the wrong way round the conic or not wrapped past
    /// its seam (the nearest partners become `0↔3` and `1↔2`, or `3`
    /// loses its partners).
    #[test]
    fn an_all_mutual_round_on_a_conic_is_free_of_its_pairs_in_band_order() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let d = f64::to_radians;
        let site = |t: f64| Point3::new(10.0 * t.cos(), t.sin(), 0.0);
        let near = (site(d(20.0)) - site(0.0)).norm();
        // Bisect the last germ's angle on (200°, 201°) to five zeros past
        // the near pair's chord.
        let (mut lo, mut hi) = (d(200.0), d(201.0));
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if (site(mid) - site(d(180.0))).norm() < near + 5.0 * band.zero() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let last = 0.5 * (lo + hi);
        let apart = (site(last) - site(d(180.0))).norm() - near;
        assert!(
            apart > band.zero() && apart < band.escalate(),
            "fixture: the pairs' chords read in band of each other ({apart:e})"
        );
        let germs = [
            (0.0, true),
            (d(20.0), false),
            (d(180.0), true),
            (last, false),
        ];
        for (order, got) in [
            (
                "scan",
                conic_rounds(&germs, band, |own| first_pair(own, band)),
            ),
            (
                "reversed",
                conic_rounds(&germs, band, |own| last_pick(own, band)),
            ),
        ] {
            assert_eq!(
                got.unwrap(),
                vec![(0, 1), (2, 3)],
                "{order} order: the feet's nearest partners, committed free"
            );
        }
    }

    /// The order among pairs the retired half-turn gave, emulated (not
    /// main's code): a pair whose partner lies past the germ's half-turn
    /// round the conic stands after every pair whose partner does not,
    /// then the chord; the pair met first kept on an exact tie.
    fn half_turn_pick(own: BTreeMap<Slot, Met<f64>>) -> Result<Option<(Slot, Slot)>, BooleanError> {
        let key = |m: &Met<f64>| {
            let past = match m.1.ahead {
                Ahead::Foot(a) => a.travel > core::f64::consts::PI,
                Ahead::Line(_) | Ahead::End(_) => false,
            };
            (past, m.1.chord)
        };
        let mut mets: Vec<Met<f64>> = own.into_values().collect();
        mets.sort_by_key(|&(at, ..)| at);
        let mut best: Option<Met<f64>> = None;
        for m in mets {
            best = Some(match best {
                Some(b) if key(&b) <= key(&m) => b,
                _ => m,
            });
        }
        Ok(best.map(|(_, _, m)| m))
    }

    /// **Two pairs the half-turn parted now tie, and a round not all
    /// mutual refuses on the tie** (open question 3 of PR 9734, a
    /// synthetic round, no production pose found): four germs on the
    /// ellipse of aspect 10, senses `+ + − −` at 10°, −10°, 0° and 5°.
    /// Germ 2's two partners stand mirrored in the major axis, so the
    /// mutual pair `1↔2` and germ 0's nearest, `0→2` (350° round, past
    /// its half-turn), read one chord to the bit; `3→1` is not mutual
    /// either. The round is not all mutual, so [`first_pair`] refuses
    /// [`BooleanError::JoinPairsTied`] in either scan order. The retired
    /// order (emulated, [`half_turn_pick`]) put `(1, 2)` first by the
    /// half-turn and built `(0, 3), (1, 2)`. Red where the tie is freed
    /// outside an all-mutual round, or ranked by anything but the chord.
    #[test]
    fn two_pairs_of_one_chord_the_half_turn_parted_tie_and_refuse() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let d = f64::to_radians;
        let germs = [
            (d(10.0), true),
            (d(-10.0), true),
            (0.0, false),
            (d(5.0), false),
        ];
        for (order, got) in [
            (
                "scan",
                conic_rounds(&germs, band, |own| first_pair(own, band)),
            ),
            (
                "reversed",
                conic_rounds(&germs, band, |own| last_pick(own, band)),
            ),
        ] {
            assert!(
                matches!(got, Err(BooleanError::JoinPairsTied)),
                "{order} order: {got:?}"
            );
        }
        assert_eq!(
            conic_rounds(&germs, band, half_turn_pick).unwrap(),
            vec![(0, 3), (1, 2)],
            "the retired order parted them by the half-turn"
        );
    }

    /// **The commit order among pairs is the chord's now, where it was
    /// the half-turn's** (open question 3 of PR 9734, a synthetic round
    /// outside the geometric premise: the loop does not alternate in
    /// sense): four germs on the ellipse of aspect 10, senses `− + + −` at
    /// 0°, 20°, 250° and 300°. The first round is not all mutual and
    /// holds no tie; [`first_pair`] commits by the chord and builds
    /// `(0, 2), (1, 3)` in either scan order, where the retired order
    /// (emulated, [`half_turn_pick`]) built `(0, 1), (2, 3)`. Neither
    /// refuses, so the matching moved with no refusal.
    #[test]
    fn a_round_not_all_mutual_commits_by_the_chord_where_the_half_turn_chose_otherwise() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let d = f64::to_radians;
        let germs = [
            (0.0, false),
            (d(20.0), true),
            (d(250.0), true),
            (d(300.0), false),
        ];
        for (order, got) in [
            (
                "scan",
                conic_rounds(&germs, band, |own| first_pair(own, band)),
            ),
            (
                "reversed",
                conic_rounds(&germs, band, |own| last_pick(own, band)),
            ),
        ] {
            assert_eq!(got.unwrap(), vec![(0, 2), (1, 3)], "{order} order");
        }
        assert_eq!(
            conic_rounds(&germs, band, half_turn_pick).unwrap(),
            vec![(0, 1), (2, 3)],
            "the retired order"
        );
    }

    /// **An all-mutual round's matching is free of the order its pairs
    /// are committed in, at any `K`** (the row's mutual-round proof,
    /// `work/onecopy/an-argmin-by-decided-comparison-is-spelled-three-ways.md`):
    /// the `K = 1.1` fixture (seed 3118 over 8 straight germs in a 30 m
    /// square: no germ's partners tie or read in band of each other), whose
    /// first round is all mutual and one of whose rounds meets an in-band
    /// reading between two pairs, commits the first round's four pairs under
    /// [`first_pair`] in scan order and in reverse. Each germ's nearest
    /// stands while its partner does ([`own_nearest`]'s set rule), so `K`
    /// has nothing left to bound. Red where an all-mutual round is free of
    /// nothing, or still reads `K > 2` (both escalate here on
    /// `GermJoinRead::Nearest`).
    #[test]
    fn an_all_mutual_rounds_matching_is_free_of_the_commit_order() {
        let points = [
            (29.917238827326724, 27.87786026681649),
            (7.4858152912142355, 4.322009183593643),
            (25.808946745765223, 19.214928804313665),
            (27.701499409469754, 29.44760472044568),
            (28.12692824627822, 16.893643512330684),
            (1.2360764813614777, 13.116606996891312),
            (12.298989298137148, 0.5569020398678726),
            (5.528651116976726, 13.530660114789436),
        ];
        let edges = [
            (0, 3),
            (0, 4),
            (1, 2),
            (1, 6),
            (2, 3),
            (2, 4),
            (2, 7),
            (3, 4),
            (3, 5),
            (4, 5),
            (4, 6),
            (5, 6),
            (5, 7),
        ];
        let band = Band::new(1.0, 1.1).unwrap();
        let first_round = vec![(0, 3), (1, 6), (2, 4), (5, 7)];
        assert_eq!(
            rounds(&points, &edges, band, |own| first_pair(own, band)).unwrap(),
            first_round
        );
        assert_eq!(
            rounds(&points, &edges, band, |own| last_pick(own, band)).unwrap(),
            first_round
        );
    }
}

/// **The Boolean's own decision for a join's reading of a section end**
/// ([`of_join`]): a vertex on the plane at the band's edge is an edge of
/// the result on its faces; the plane read square, and a carrier that
/// cannot resolve its end, stay the join's refusal.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod of_join_rows {
    use super::*;
    use crate::chord_join::SectionEndReading;
    use geom_core::{Indeterminate, MarginDiag};

    fn diag() -> Indeterminate {
        Indeterminate {
            margin: MarginDiag::value(1.2e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: geom_brep::CertifyRead::EndpointEnd.erased(),
            terminal_sliver: false,
        }
    }

    #[test]
    fn only_an_end_on_the_plane_is_the_booleans_edge_on_faces() {
        let face = FaceKey::default();
        let end = |reading| JoinError::SectionEndEscalated {
            face,
            reading,
            diag: diag(),
        };
        assert!(matches!(
            of_join(end(SectionEndReading::OnPlane)),
            BooleanError::Escalated(d) if matches!(d.decision(), BooleanDecision::EdgeOnFaces) && d.reading() == diag()
        ));
        let joins = |refusal: JoinError| {
            let kept = format!("{refusal:?}");
            match of_join(refusal) {
                BooleanError::Join(j) => format!("{:?}", j.error()) == kept,
                _ => false,
            }
        };
        assert!(joins(end(SectionEndReading::SquareToAxis)));
        assert!(joins(JoinError::SectionUnresolved {
            face,
            miss: crate::chord_join::SectionPinMiss::Undecided {
                check: geom_brep::CertCheck::EndpointEnd,
                diag: diag(),
                resolution: MarginDiag::value(2e-9),
            },
        }));
    }

    /// A site whose section's spline walk could not run is the join's
    /// limit, nested whole, at both of the walk's refusals.
    #[test]
    fn an_unwalked_site_is_the_joins_limit() {
        for why in [
            geom::PieceWalkRefusal::Exhausted,
            geom::PieceWalkRefusal::Unbounded,
        ] {
            let got = site_refusal(geom_brep::SiteRefusal::Unwalked(why));
            assert!(
                matches!(
                    &got,
                    BooleanError::Join(j)
                        if matches!(j.error(), JoinError::SectionUnwalked(w) if *w == why)
                ),
                "{why:?}: {got:?}"
            );
        }
    }

    /// A carry whose spline component's walk could not run is the
    /// section unbuilt on that limit, and its sentence ends with the
    /// walk's own recourse, at both of the walk's refusals.
    #[test]
    fn an_unwalked_carry_is_the_section_unbuilt_on_the_walks_recourse() {
        let face = FaceKey::default();
        for why in [
            geom::PieceWalkRefusal::Exhausted,
            geom::PieceWalkRefusal::Unbounded,
        ] {
            let carry = geom_brep::CarryError::Refused(geom_brep::CarryRefusal::Unwalked(why));
            let got = section_unbuilt(
                super::super::section_table::Uncarried::Carry(&carry),
                (face, geom::SurfaceKind::Cylinder),
                (face, geom::SurfaceKind::Nurbs),
            );
            assert!(
                matches!(
                    &got,
                    BooleanError::GermSectionUnbuilt {
                        why: super::super::SectionUnbuilt::Carry(geom_brep::CarryRefusal::Unwalked(w)),
                        ..
                    } if *w == why
                ),
                "{why:?}: {got:?}"
            );
            let text = got.to_string();
            assert!(
                text.contains(&why.to_string()) && text.ends_with(&*why.recourse()),
                "{why:?}: the walk's refusal and its recourse: {text}"
            );
        }
    }

    /// A carry that refuses an open conic names the conic, whether the
    /// component was listed with no arc or its arc did not mint.
    #[test]
    fn an_open_conic_the_carry_refuses_is_named() {
        let face = FaceKey::default();
        let conic = geom_brep::OpenConic::Hyperbola;
        for refusal in [
            geom_brep::CarryRefusal::Unminted(geom_brep::NoCarrier::Hyperbola),
            geom_brep::CarryRefusal::OpenArc {
                conic,
                source: geom_brep::ConicArcError::SpansUnsettled,
            },
        ] {
            let got = section_unbuilt(
                super::super::section_table::Uncarried::Carry(&geom_brep::CarryError::Refused(
                    refusal.clone(),
                )),
                (face, geom::SurfaceKind::Plane),
                (face, geom::SurfaceKind::Cone),
            );
            assert!(
                matches!(&got, BooleanError::GermSectionOpenConic { conic: named, .. } if *named == conic),
                "{refusal:?}: {got:?}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod face_surface_tests {
    /// **The join walks to a face's surface in one place**
    /// ([`super::keyed_surface`]): every read of a surface in this file's
    /// code, a face's or a key's, is that function's one.
    #[test]
    fn the_join_walks_to_a_faces_surface_in_one_place() {
        let code = test_utils::source::code_only(include_str!("join.rs"));
        let reads: Vec<usize> = [
            "get_surface(",
            ".face_surface(",
            ".expect_described()",
            "carrier_surface(",
        ]
        .iter()
        .flat_map(|needle| code.match_indices(needle).map(|(at, _)| at))
        .collect();
        let homes: Vec<usize> = code
            .match_indices("fn keyed_surface<")
            .map(|(at, _)| at)
            .collect();
        assert_eq!(homes.len(), 1, "one home");
        let home = homes[0];
        let open = home + code[home..].find('{').expect("the home's body");
        let body_end = test_utils::source::balanced_end(&code, open).expect("a closed body");
        let elsewhere: Vec<usize> = reads
            .iter()
            .filter(|&&at| !(home..body_end).contains(&at))
            .map(|&at| test_utils::source::line(&code, at))
            .collect();
        assert!(
            reads.len() == 1 && elsewhere.is_empty(),
            "a surface read outside `keyed_surface`, at lines {elsewhere:?} ({} reads in all)",
            reads.len()
        );
    }
}

#[cfg(test)]
#[path = "join_carrier_site_rows.rs"]
mod join_carrier_site_rows;

#[cfg(test)]
#[path = "join_ends_rows.rs"]
mod join_ends_rows;

#[cfg(test)]
#[path = "join_walk_order_rows.rs"]
mod join_walk_order_rows;

#[cfg(test)]
#[path = "join_stood_in_circle_rows.rs"]
mod join_stood_in_circle_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod apex_plane_rows {
    use super::*;

    fn cone(axis: Vec3<f64>) -> geom::Surface<f64> {
        geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), axis, Vec3::new(1.0, 0.0, 0.0)),
            geom::ConeSlope::fixture_half_angle(0.5),
        ))
    }

    /// **The plane two cones through one apex cross in is read wherever
    /// their axes stand apart at the band** ([`cone_apex_plane`],
    /// `GermJoinRead::ApexCoaxial`): the 0.5 rad cone against itself tilted `1e-3`
    /// or `2e-8` (`2e-8` past a fixed `1e-8` escalation at the unit
    /// reach, pinned so the row reads alike at every ε) spans its rulings'
    /// plane, the one square to the axes' difference; tilted `5e-10`, coaxial at the
    /// band, it refuses the frame by name (`GermFrameUnsupported`).
    #[test]
    fn two_cones_rulings_plane_is_read_where_their_axes_stand_apart() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let up = Vec3::new(0.0, 1.0, 0.0);
        let tilted = |t: f64| Vec3::new(t.sin(), t.cos(), 0.0);
        let g = Vec3::new(0.0, -(0.5f64.cos()), 0.5f64.sin());
        let reach = geom_brep::ExtentBall::fixture(Point3::origin(), 1.0);
        let (fa, fb) = (FaceKey::default(), FaceKey::default());
        let one = cone(up);
        for t in [1e-3, 2e-8] {
            let (_, n) = cone_apex_plane((fa, &one), (fb, &cone(tilted(t))), g, reach, band)
                .unwrap_or_else(|e| panic!("tilted {t:e}: {e:?}"));
            let apart = Vec3::new((0.5 * t).cos(), -(0.5 * t).sin(), 0.0);
            let square = n.get().cross(apart).norm();
            assert!(
                square <= 1e-12,
                "tilted {t:e}: {n:?} is not along {apart:?}"
            );
        }
        assert!(matches!(
            cone_apex_plane((fa, &one), (fb, &cone(tilted(5e-10))), g, reach, band),
            Err(BooleanError::GermFrameUnsupported { .. })
        ));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod foot_rows {
    use super::{
        Ahead, Along, BooleanError, FootSpeed, OnLine, PartnerDistance, along_sign, nearest_of,
    };
    use geom_core::Sign;
    use geom_core::{Band, Point3, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A partner `travel` along the line `x` from the germ at the origin,
    /// its site `off` across it.
    fn partner(travel: f64, off: f64) -> PartnerDistance<f64> {
        let line = geom::Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let speed = FootSpeed::of(&line, (-10.0, 10.0), band()).unwrap();
        let site = Point3::new(travel, off, 0.0);
        PartnerDistance {
            chord: (site - Point3::origin()).norm(),
            ahead: Ahead::Foot(Along {
                travel,
                at: travel,
                speed,
                site,
            }),
        }
    }

    /// A straight germ's partner at `site`, the germ at the origin
    /// leaving along `x`: its foot on the germ's line is `site.x`.
    fn on_line(site: Point3<f64>) -> PartnerDistance<f64> {
        PartnerDistance {
            chord: (site - Point3::origin()).norm(),
            ahead: Ahead::Line(OnLine {
                travel: site.x,
                site,
            }),
        }
    }

    /// **The straight facing test hands the partner's foot on the germ's
    /// line, not the chord** ([`super::straight_facing`]): a germ at the
    /// origin leaving along `x`, its partner at `(1, 0.3)` leaving back
    /// toward it, reads `1` along the line where the chord is `1.044`.
    #[test]
    fn the_straight_facing_test_hands_the_partners_foot_on_the_germs_line() {
        let germ = |dir| super::HalfGerm {
            he: crate::entity::HalfEdgeKey::default(),
            a_face: crate::entity::FaceKey::default(),
            b_face: crate::entity::FaceKey::default(),
            a_locus: super::super::Locus::InFace(crate::entity::FaceKey::default()),
            b_locus: super::super::Locus::InFace(crate::entity::FaceKey::default()),
            dir,
            branch: geom_brep::SectionPick::Only,
        };
        let (p1, p2) = (Point3::origin(), Point3::new(1.0, 0.3, 0.0));
        let back = geom_core::Vec3::new(-1.0, -0.3, 0.0).normalize();
        let got = super::straight_facing(
            &germ(geom_core::Vec3::unit_x()),
            &germ(back),
            p1,
            p2,
            band(),
        );
        let Ok(super::Faced::Line(line)) = got else {
            panic!("the two face along the line");
        };
        assert!(
            (line.travel - 1.0).abs() < 1e-12,
            "the foot on the germ's line, got {}",
            line.travel
        );
    }

    /// **A straight germ's partners, on its line within the band, are
    /// ordered by their feet on it through the facing test**
    /// ([`super::straight_facing`] into [`along_sign`]), as production
    /// hands them: a germ at the origin leaving along `x`, its partners
    /// leaving back toward it, the nearer from `0.9ε` off its line at
    /// `11ε` along it (past the facing test's escalation), the farther on
    /// the line `1.002` escalations past it. The feet decide the farther
    /// ahead; the chords differ by `0.037ε` less, in band, so the chord
    /// read as the line's travel escalates `GermJoinRead::LineTravel`. Red
    /// where the facing test hands the chord as the travel.
    #[test]
    fn a_straight_germs_partners_near_its_line_order_by_their_feet_through_the_facing_test() {
        let b = band();
        let germ = |dir| super::HalfGerm {
            he: crate::entity::HalfEdgeKey::default(),
            a_face: crate::entity::FaceKey::default(),
            b_face: crate::entity::FaceKey::default(),
            a_locus: super::super::Locus::InFace(crate::entity::FaceKey::default()),
            b_locus: super::super::Locus::InFace(crate::entity::FaceKey::default()),
            dir,
            branch: geom_brep::SectionPick::Only,
        };
        let origin = Point3::origin();
        let leaving = germ(geom_core::Vec3::unit_x());
        let reach = |site: Point3<f64>| {
            let back = germ((origin - site).normalize());
            let Ok(super::Faced::Line(line)) =
                super::straight_facing(&leaving, &back, origin, site, b)
            else {
                panic!("the two face along the line");
            };
            PartnerDistance {
                chord: (site - origin).norm(),
                ahead: Ahead::Line(line),
            }
        };
        let (near_x, off) = (1.1 * b.escalate(), 0.9 * b.zero());
        let near = reach(Point3::new(near_x, off, 0.0));
        let far = reach(Point3::new(near_x + 1.002 * b.escalate(), 0.0, 0.0));
        let chords = far.chord - near.chord;
        assert!(
            chords > b.zero() && chords < b.escalate(),
            "fixture: the chords read in band of each other ({chords:e})"
        );
        assert!(
            matches!(along_sign(near, far, b), Ok(Sign::Negative)),
            "near against far: {:?}",
            along_sign(near, far, b)
        );
        assert!(
            matches!(along_sign(far, near, b), Ok(Sign::Positive)),
            "far against near: {:?}",
            along_sign(far, near, b)
        );
    }

    /// **A straight germ's partners are ordered by their feet on its
    /// line, not by the chord** (`GermJoinRead::LineTravel`): a partner at
    /// `x = 1` stood `0.3` off the line is nearer along it than one on
    /// the line at `x = 1.02`, whose chord is the shorter. Two sites the
    /// line ties are decided equally near, and a partner read on a
    /// carrier beside one read on the line is a desync.
    #[test]
    fn a_straight_germs_partners_order_by_their_feet_on_its_line() {
        let (off, on) = (
            on_line(Point3::new(1.0, 0.3, 0.0)),
            on_line(Point3::new(1.02, 0.0, 0.0)),
        );
        assert!(on.chord < off.chord, "fixture: the chord says the other");
        assert!(matches!(along_sign(off, on, band()), Ok(Sign::Negative)));
        assert!(matches!(along_sign(on, off, band()), Ok(Sign::Positive)));
        let tied = vec![
            (on_line(Point3::new(1.0, 1e-3, 0.0)), 0),
            (on_line(Point3::new(1.0, -2e-3, 0.0)), 1),
        ];
        assert!(
            matches!(
                nearest_of(tied, |c, b| along_sign(c, b, band())),
                Err(BooleanError::JoinPartnersTied)
            ),
            "a tie at the nearest refuses as tied"
        );
        assert!(
            matches!(
                along_sign(on, partner(1.0, 0.0), band()),
                Err(BooleanError::JoinDesync { .. })
            ),
            "one germ's partners on two parameters"
        );
    }

    /// **Two distinct sites at one foot tie, and a nearer candidate closes
    /// the tie**: the two read `Zero` on the foot travel, never the chord
    /// (which would part them by their sites' offsets); with a third
    /// nearer along, it is taken, and with none the pick refuses as tied.
    #[test]
    fn a_foot_tie_is_closed_by_a_nearer_candidate_and_refuses_at_the_nearest() {
        let tied = || vec![(partner(0.5, 1e-3), 0), (partner(0.5, -2e-3), 1)];
        let sign = |c, b| along_sign(c, b, band());
        let mut three = tied();
        three.push((partner(0.25, 0.0), 2));
        let got = nearest_of(three, sign).unwrap().map(|(_, k)| k);
        assert_eq!(got, Some(2), "the nearer candidate closes the tie");
        assert!(
            matches!(
                nearest_of(tied(), sign),
                Err(BooleanError::JoinPartnersTied)
            ),
            "a tie at the nearest refuses as tied"
        );
    }

    /// **A foot past the component's span is metered at a speed the
    /// carrier has there**: a spline that crawls to `x = 0.01` and then runs
    /// on at speed, a component on its fast stretch, and two feet on the
    /// slow one. Red where the floor is the component's span's: the travel
    /// between the feet is then read longer than the arc.
    #[test]
    fn a_foot_past_its_components_span_is_metered_at_the_speed_there() {
        let knots = vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0];
        let points = [0.0, 0.005, 0.5, 2.0].map(|x| Point3::new(x, 0.0, 0.0));
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(knots, 2).unwrap(),
                points.to_vec(),
                vec![1.0; 4],
            )
            .unwrap(),
        ));
        let speed = FootSpeed::of(&carrier, (1.5, 2.0), band()).unwrap();
        let (a, b) = (0.1, 0.2);
        let read = geom_core::Margin::metered(b - a, speed.between(a, b)).value();
        let arc = (carrier.eval(b) - carrier.eval(a)).norm();
        assert!(read <= arc, "{read:e} m of travel on {arc:e} m of arc");
    }

    /// **A carrier whose speed floor is not positive meters no travel**:
    /// a spline doubling back on itself has a control-net speed floor
    /// below zero, and the foot's speed refuses on it rather than flip
    /// the order it would meter.
    #[test]
    fn a_floor_that_is_not_positive_meters_no_travel() {
        let back = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                    .unwrap(),
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                    Point3::new(0.0, 0.0, 0.0),
                ],
                vec![1.0, 1.0, 1.0],
            )
            .unwrap(),
        ));
        assert!(
            geom::carrier_speed::speed_inf_between(&back, 0.0, 1.0).get() <= 0.0,
            "fixture: the net's floor is not positive"
        );
        assert!(
            FootSpeed::of(&back, (0.0, 1.0), band()).is_err(),
            "a floor that is not positive refuses"
        );
    }
}

/// [`cone_apex_plane`] at `Interval`, where its germ is an enclosure.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod cone_apex_plane_interval_rows {
    use super::*;
    use geom_core::Interval;

    /// What a case reads: a plane; the precision limit of a nappe the
    /// germ does not pick (the conditioning escalates); or a normal the
    /// two cones' rulings give no length (a desync, as on a cone whose
    /// rulings meet along one line).
    #[derive(Debug, PartialEq)]
    enum Read {
        Plane,
        NappeUnread,
        NoPlane,
    }

    fn cone(axis: Vec3<f64>, h: f64) -> geom::Surface<Interval> {
        geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), axis, Vec3::new(0.0, 0.0, 1.0)),
            geom::ConeSlope::fixture_half_angle(h),
        ))
        .fixture_at(geom_core::lift::Stated(|x: f64| {
            Interval::from_bounds(x, x)
        }))
    }

    /// **Two cones through one apex, axes a milliradian apart, their
    /// common ruling held to a width `w`, at half-angles from wide to a
    /// hair under a half-turn.** Where `a·g` holds zero within the germ's
    /// width (`w` past about `cos h`) no nappe is picked: each axis turns
    /// by the hull, and the plane's conditioning escalates as a precision
    /// limit, never a kernel fault. Every other case reads as before: a
    /// plane wherever `cos h` clears the band's arithmetic, and the
    /// levered normal's desync where the cones' rulings span no plane.
    /// Red where a case moves between these.
    #[test]
    fn an_undecided_nappe_escalates_and_every_decided_one_reads() {
        use Read::{NappeUnread, NoPlane, Plane};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let t = 1e-3f64;
        let (a1, a2) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(t.sin(), t.cos(), 0.0));
        let widths = [0.0, 1e-15, 1e-12, 1e-9];
        let table: [(f64, [Read; 4]); 9] = [
            (1.56, [Plane, Plane, Plane, Plane]),
            (1e-2, [Plane, Plane, Plane, Plane]),
            (1e-4, [Plane, Plane, Plane, Plane]),
            (1e-6, [Plane, Plane, Plane, Plane]),
            (1e-8, [Plane, Plane, Plane, Plane]),
            (1e-10, [NoPlane, NoPlane, NoPlane, NappeUnread]),
            (1e-12, [NoPlane, NoPlane, NappeUnread, NappeUnread]),
            (1e-14, [NoPlane, NoPlane, NappeUnread, NappeUnread]),
            (4e-16, [NoPlane, NappeUnread, NappeUnread, NappeUnread]),
        ];
        for (off, want) in table {
            let h = core::f64::consts::FRAC_PI_2 - off;
            // A common unit ruling: along the axes' bisector by `cos h`
            // over the half-gap's cosine, the rest along `z`.
            let b = (a1 + a2).normalize();
            let c = h.cos() / (t / 2.0).cos();
            let r = b * c + Vec3::new(0.0, 0.0, 1.0) * (1.0 - c * c).sqrt();
            for (w, want) in widths.into_iter().zip(want) {
                let g = r.map(|x| Interval::from_bounds(x - w, x + w));
                let reach = geom_brep::ExtentBall::fixture(
                    Point3::origin().map(|x: f64| Interval::from_bounds(x, x)),
                    Interval::from_bounds(1.0, 1.0),
                );
                let keys = (FaceKey::default(), FaceKey::default());
                let got = cone_apex_plane(
                    (keys.0, &cone(a1, h)),
                    (keys.1, &cone(a2, h)),
                    g,
                    reach,
                    band,
                );
                let read = match got {
                    Ok(_) => Plane,
                    Err(BooleanError::Escalated(asked))
                        if matches!(
                            asked.decision(),
                            BooleanDecision::Coincidence(Coincide::Section, DeclarationRead::Moot)
                        ) =>
                    {
                        NappeUnread
                    }
                    Err(BooleanError::JoinDesync { .. }) => NoPlane,
                    Err(e) => panic!("pi/2 - h = {off:e}, w = {w:e}: {e:?}"),
                };
                assert_eq!(read, want, "pi/2 - h = {off:e}, w = {w:e}");
            }
        }
    }
}
