//! **The loft/sweep BODY assembly** (M6-3, executing the design
//! banked as M5 PR 9c item 6).
//!
//! The topology is EXTRUDE'S with different geometry (item 6(i)):
//! bottom cap from section 0, top cap from section k−1, and one
//! wall from each strut to the next ([`crate::skin::body_walls`]), the
//! struts being the ones the loft's match gives ([`crate::strut`]). A
//! wall is cut at every C⁰ knot its `u` carries, which are the sections'
//! sub-arc joints ([`fn@sub_arc_walls`], [`fn@segment_pieces`]). An edge
//! is swept from each strut and each joint, and the wall–wall seams are
//! the walls' `u ∈ {0, 1}` boundary iso-curves. At v-degree 1 through `k ≥ 3` sections that wall is one
//! per slab, built from its two sections' rows: the body is `k − 1` such laminae swept
//! one on the next, each interior section a ring of rims between two
//! slabs' walls, each in the row `v = 1` of the wall below it and
//! `v = 0` of the wall above.
//!
//! A wall is stored as the kind it is: a plane where its sections decide
//! one ([`mod@wall_kind`]), and its skinned net otherwise. The three edge
//! classes below are a net's. An edge between two planes (a seam, a rim
//! between slabs or a cap rim) keeps its line and rests as its wedge
//! demands, as extrude's do (`swept::rest_by_wedge`), and one in the band
//! refuses ([`LoftError::SliverSeam`], [`LoftError::SliverRim`]). That
//! reading of a wedge is interim: two plane walls here are the two plane
//! walls of an extrusion, so they share its door and are replaced with it,
//! and a second reading would part them. A seam
//! or interior rim between a plane and a net is the net's column or row
//! ([`OneWall::BesidePlane`]). A loft with a plane wall ends with the
//! merge ([`fn@closing_merge`]). The classes:
//!
//! - **Cap–wall rims** need no new GEOMETRY (item 6(ii)): the wall's
//!   `v = 0` / `v = 1` iso IS the placed sketch segment (degree
//!   elevation and knot refinement are exact), so the carrier stays
//!   the `Curve3::Line`/`Circle` it was minted as, verbatim, and
//!   certifies today. Its DESCRIPTION still moves: minted through the
//!   scaffolding door as `MappedSource::PlacedSegment` (the cap plane
//!   is fitted through the rim, so it does not exist yet), it is
//!   re-stated as an image in the cap's own chart once the plane does
//!   ([`crate::swept::describe_face_rim_at_rest`] — D3's transience
//!   fence). Unlike extrude, loft does not upgrade these rims to
//!   `Intersection`, because the plane × NURBS certificate refuses many of
//!   their at-rest rows
//!   (`work/ssi/plane-nurbs-certificate-refuses-at-rest-rows-of-lofts-and-sweeps.md`).
//!   The cap–wall dihedral is read only for where it turns, below.
//! - **Wall–wall seams** are the genuinely new class (item 6(iii)): a
//!   row of BOTH walls' charts, stated as one (D2's structural
//!   selector, [`geom_brep::SharedRow`]), since the skin lays it as a
//!   side of each. A strut is the column the skin shares
//!   between the walls it parts (`skin::pin_strips`), carried as that
//!   column (`geom_brep::boundary_iso_u` — a control-net copy, no
//!   arithmetic); an interior section's line rim is the section's
//!   segment, the last row of the slab wall below and the first of the
//!   wall above. The certificate certifies each wall's image and reads
//!   the walls' contact over the whole row: a smooth junction touches, a
//!   crease crosses. A junction keeps one wall's image, recorded in
//!   [`Lofted::one_wall_junctions`] with its [`OneWall`], where a wall
//!   collapses a side it ends on, where it is an interior section's arc
//!   rim, where its contact turns along it or is no crossing the reader
//!   reads, where the reader decides no contact class along it, and where
//!   the certificate has no comparison of a wall's copy with the edge
//!   (`clear_across`, `describe_section_rim`, `state_junction`). An
//!   interior line rim stated as a shared row is a locus of both walls
//!   and no longer carries the sketch segment's declared authority (a
//!   rim held on one wall keeps it).
//! - **Struts** are minted as scaffolding lines and UPGRADED to the
//!   seam class once their walls' surface keys exist — the extrude
//!   Phase-6 rim-upgrade idiom, one class over.
//!
//! Every edge is stated whole first. Then each that is not a row of both
//! its walls, which has been read as one crease or one tangency already,
//! is ended where its two faces turn from convex to concave
//! ([`Assembled::parted`], `turning`).
//!
//! The final pass re-mints the whole body's pcurves
//! ([`topo::mint_pcurves`]): every wall boundary stores the exact
//! line-in-UV image ([`geom_brep::Pcurve`]'s iso lane) — tier-3 green
//! at rest is the BUILDER's acceptance, not a follow-up.
//!
//! # Orientation (the canonical stacking arm)
//!
//! Before the skin, the stacking door ([`stacking::stacking_door`])
//! reads each slab's two sections, slab by slab: the corners they pin
//! (a profile vertex at one world point in both), whether they touch
//! beyond those corners, and each slab's displacement, which must point
//! ALONG the plane normals of both sections it spans. That is a
//! PER-SLAB statement, and a refusal names the earliest pair it stopped
//! at. The clearance refuses only contact it verified: an arc pair the
//! curve-pair reader cannot settle decides nothing there, and is the
//! embedding certificate's. The
//! displacement check is a conservative orientation check, not an
//! embedding one: it refuses some embedded lofts whose far section
//! leans back across the stack, and nothing at this door yet certifies
//! that the walls do not cross each other or the caps away from the
//! sections.
//!
//! The caps then orient exactly as extrude's (bottom reversed, top
//! forward) and every wall's chart normal `S_u × S_v` points out of
//! the material — the u direction follows the material-left profile
//! traversal and v the stacking, so `t̂ × v̂` is material-right —
//! giving `sense = true` on every wall, holes and concave arcs
//! included (unlike a cylinder chart, the skinned chart's normal
//! FOLLOWS the traversal; there is no unconditionally-radial frame to
//! fight). Every rim reads the normal of the section it lies in: the
//! bottom cap and its rims read section 0's, the top cap and its rims
//! section `k − 1`'s, and an interior section's ring its own. The door has decided each of those normals
//! against the displacement of the slab or slabs it bounds, and its
//! margins are not read again.
//!
//! # Scalar posture (C6)
//!
//! The sections and placements arrive in the body's scalar `T`. A
//! section or placement holding a value that is not finite refuses
//! first, at every scalar. Structure — each section's canonical form,
//! the skin's degrees, multiplicities and parameter order — is what
//! every value the inputs stand for shares, or a typed refusal. Where
//! it is decided, and so what is built, depends on which side of the
//! projective partition `T` is on ([`fn@build`]):
//!
//! - at `f64`, `Probe`, and `Dual` and `Sym` over them, every value is
//!   a point: each section's structure is selected once at `f64` on its
//!   value channel, the sections are validated at `T` along that record
//!   and the walls are skinned in `T` ([`fn@crate::skin`]), so a wall, a cap and the
//!   stacking door's margins are the functions of the sections'
//!   variables the sections are;
//! - at `Interval`, and the wrappers over it, the body encloses the
//!   family its sections stand for: the sections are validated and
//!   skinned in `T`, with each decision certified there and no `f64`
//!   record read, and the walls enclose the family. A decision the
//!   `f64` arithmetic takes and the lane cannot certify refuses, so the
//!   two sides need not build the same body. Sections and
//!   placements that are points are a family of one, built the same
//!   way, so its walls enclose the `f64` loft by the rounding of their
//!   own arithmetic. The skin's structure is what every value of the
//!   family shares, and a carrier's knots are points, so an interior
//!   knot wider than a point refuses typed
//!   (`work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`).
//!   A loft's interior v knots are averages of chord-length parameters
//!   read from its sections, so they are such knots; a path sweep's are
//!   averages of its station shares, a count's fractions, and are
//!   constants at every scalar ([`mod@crate::skin`]'s `stated_knots`).
//!
//! A wall–wall junction's description follows the same line. That it is a
//! row of both walls is the construction's and is asked at no scalar. Its
//! contact's class is decided on the value channel, so at every point
//! scalar a junction is a shared row, or held on one wall for the same
//! [`OneWall`], as at `f64`, and a dual build's copied-out base states its
//! junctions as the base build does. At `Interval` the class is certified,
//! and a junction whose contact escalates there is held on one wall where
//! the `f64` loft states it as a shared row
//! (`work/embedsmooth/a-lofts-junction-is-described-by-what-its-certificate-answers.md`).

mod stacking;
mod turning;
mod wall_kind;

use core::fmt;
use std::sync::Arc;
use topo::construction::Construct;

use geom::Curve3;
use geom::{NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec};
use geom_core::spline::{ProjectiveScalar, ProjectiveSplit, SplineError};
use geom_core::{Affine3, Band, BandError, Decide, Indeterminate, Point2, Point3, Real, Tol};
use profile::{SketchPlane, ValidatedProfile};
use topo::construction::{FaceSurface, MefSite, MevSite};
use topo::{Body, EdgeKey, EdgeRun, EulerOpError, FaceKey, ShellKey, SolidKey, VertexKey};

use crate::skin::{
    PathCarry, ProfileRefusal, Section, SectionCurves, SectionLoop, SkinError, WallGrid,
    body_walls, check_counts, check_degree, check_planes, compatible_strips, grid_rows,
    loft_curves, on_stations, section_sides, station_sides, swept_curves, validate_at_t,
    validate_guided, validate_loft,
};
use crate::strut::{LoftMatch, RimPiece, Struts, WallsMeet, cut_sections, resolve};
use crate::swept::{
    CapEnd, Placing, SweptKind, SweptSeg, cap_plane, describe_face_rim_at_rest, face_surface_key,
    placed_segment_spec, rest_by_wedge, sliver_text,
};

/// **What a strut or a sub-arc joint is across one slab**
/// ([`Lofted::seam_edges`], [`Lofted::joint_edges`]): walking up it, the
/// vertex moves on along an edge, its own or another strut's, or stays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seam {
    /// An edge of its own, between two walls, in the pieces it is parted
    /// into where they turn.
    Edge(EdgeRun),
    /// The edge of this strut of the loop, which passes through the same
    /// two points across the slab.
    Shared(usize),
    /// No edge: both sections hold one vertex there.
    Pinned,
    /// No edge: the walls beside it are one plane, and the closing merge
    /// took it into their one face ([`Lofted::closing_merge`]).
    Merged,
}

impl Seam {
    /// The edge that is its own.
    #[must_use]
    pub const fn own(&self) -> Option<&EdgeRun> {
        match self {
            Self::Edge(run) => Some(run),
            Self::Shared(_) | Self::Pinned | Self::Merged => None,
        }
    }
}

/// Everything [`loft_body`]/[`sweep_body`] built, keyed — the
/// [`crate::Extruded`] bundle one operation over.
#[derive(Debug)]
pub struct Lofted<T: topo::AtRestPolicy, B = <T as topo::AtRestPolicy>::Leaf> {
    /// The closed body, the door's leaf ([`topo::AtRestPolicy::leaf`]:
    /// finished, tiers 1–3, at `f64` and `Probe`; tier 2 alone at the box
    /// scalars, where the consumer finishes it); construction state (`Body<T>`) inside the builder. Tier 3
    /// does not test embedding, and neither does this door, so a body
    /// whose walls cross each other or a cap is not refused here.
    pub body: B,
    /// The solid.
    pub solid: SolidKey,
    /// Its one shell.
    pub shell: ShellKey,
    /// The top cap (section k−1's plane, outward along the stacking).
    pub top: FaceKey,
    /// The bottom cap (section 0's plane, outward against it).
    pub bottom: FaceKey,
    /// Wall faces `[loop][segment][sub-arc][slab]`, loops in canonical
    /// order (outer first), segment `j` the stretch of every section
    /// between struts `j` and `j + 1` ([`Self::struts`]), sub-arcs along
    /// the segment, slabs in stacking order. A segment's wall is cut at
    /// every C⁰ knot its skinned surface carries in `u`, the sub-arc
    /// joints of an arc wider than the sub-arc ceiling in any section
    /// (`crate::skin::segment_curve`), so a lofted circle is four walls
    /// and a segment with no such joint is one. At v-degree ≥ 2, and
    /// through two sections, each sub-arc has one wall,
    /// `side_faces[l][j][q][0]`, on the stretch of
    /// `LoftGeometry.walls[l][j]` between its joints; at v-degree 1
    /// through `k ≥ 3` sections it has one per slab,
    /// `side_faces[l][j][q][s]`, the stretch of the ruled wall whose rows
    /// are sections `s` and `s + 1`.
    /// `None` where the segment is pinned at both ends and is the same
    /// curve in both sections of the slab: it has no wall there, and the
    /// walls beside it share its edge. `None` too where both sections of
    /// the slab give it one point.
    pub side_faces: Vec<Vec<Vec<Vec<Option<FaceKey>>>>>,
    /// Wall–wall seam edges at the struts, `[loop][strut][slab]`:
    /// `seams[l][j][s]` is strut `j` ([`Self::struts`]) across slab `s` — the `u = 0` boundary iso of segment `j`'s
    /// first sub-arc wall in slab `s` and the `u = 1` of segment
    /// `j − 1 mod n`'s last. Struts of adjacent slabs meet at an
    /// interior section's vertex, and the edges of that section's ring
    /// are the rims between adjacent slabs' walls. Where struts pass through
    /// the same two points across a slab, the last of them has the edge
    /// there and the others share it. A strut whose walls turn from convex
    /// to concave across the slab is parted there ([`EdgeRun`], its pieces
    /// from the slab's first section up).
    pub seam_edges: Vec<Vec<Vec<Seam>>>,
    /// The seams inside a segment, `[loop][segment][joint][slab]`:
    /// `joints[l][j][q][s]` is the seam between segment `j`'s
    /// sub-arc walls `q` and `q + 1` across slab `s`, wall `q`'s `u = 1`
    /// boundary iso and wall `q + 1`'s `u = 0`. It is a crease in general: smooth
    /// where every section's joint there is one of arcs of one sweep
    /// (one weight), as a sweep's are, or at v-degree 1
    /// (`crates/sweep/README.md`, the sub-arc walls). Empty for a
    /// segment of one wall. Pinned where the segment is held flat in the
    /// slab, its joints one point in both sections, and shared with a strut
    /// where the segment has no wall there, both sections giving it a point.
    pub joint_edges: Vec<Vec<Vec<Vec<Seam>>>>,
    /// Each wall's rims, `[loop][segment][sub-arc][section]`, over the
    /// sections slabs meet at: the start cap's first, then each interior
    /// one a ring lies in, then the end cap's (so two where every wall
    /// spans every section). `None` where the section gives the wall a
    /// corner, and where the closing merge took the rim into a face
    /// ([`Self::closing_merge`]). A slab that holds a segment flat has one
    /// edge for its rim on both its sections. A rim whose faces turn from
    /// convex to concave along it is parted there ([`EdgeRun`], its pieces
    /// the way the loop is walked).
    pub rim_edges: Vec<Vec<Vec<Vec<Option<EdgeRun>>>>>,
    /// **The vertices the pieces start at**, `[loop][segment][sub-arc][section]`,
    /// the sections as in [`Self::rim_edges`]: a segment's first piece starts
    /// at its profile vertex, and each later one at the sub-arc joint before
    /// it. Each is recorded at the first section that holds it, and where
    /// several struts share it, by the piece whose rim leaves it. `None`
    /// elsewhere, where the slab below pins it, and where the closing merge
    /// took it into a face or an edge.
    pub section_vertices: Vec<Vec<Vec<Vec<Option<VertexKey>>>>>,
    /// **The wall–wall junctions stated on one wall**, each with why it
    /// is not the row of both walls' charts ([`OneWall`]), in the order
    /// the loft describes them: struts, then interior section rims. Every
    /// other strut and interior rim is a shared row (module docs). The
    /// pieces of one parted where its walls turn stand in its place. Empty
    /// where every junction is. A junction between two planes rests as its
    /// wedge demands and is never listed.
    pub one_wall_junctions: Vec<(EdgeKey, OneWall)>,
    /// **The merge the loft ends with** (`docs/DESIGN.md`, maximal faces),
    /// where it glued or joined anything: coplanar walls that meet are one
    /// face, whatever slab, segment or sub-arc each came from, and every
    /// key of this bundle is read through the merge onto the cell that
    /// holds it now. So two entries of [`Self::side_faces`] can hold one
    /// face and two seams one edge, a seam inside a merged face is
    /// [`Seam::Merged`], and a rim inside one is `None`.
    pub closing_merge: Option<Box<topo::MergeCoplanarOutcome>>,
    /// **The v-parameter each input section sits at** —
    /// [`LoftGeometry::section_params`](crate::skin::LoftGeometry::section_params) carried out to the caller
    /// (`[0] = 0`, `[k − 1] = 1`) instead of dropped with the
    /// geometry, so "what spacing did the skin choose for my
    /// sections?" is answered by the result rather than re-derived by
    /// hand. It is the SKIN's parameter: every skinned wall
    /// (`LoftGeometry.walls`) agrees on it, and section `i` is that
    /// wall's iso row `v = section_params[i]`. The body's walls carry
    /// it only where each wall spans every section (v-degree ≥ 2, or
    /// two sections). At v-degree 1 through `k ≥ 3` sections each body
    /// wall is one slab on its own `v ∈ [0, 1]` (`side_faces`), built
    /// from its two sections' rows, so no body wall holds these values
    /// as knots and none is built that does. They still say where
    /// along the stack the skin puts each section.
    ///
    /// This is a re-read of what the kernel chose, not a measurement
    /// — the produced surface IS the definition (DESIGN Q8), so no
    /// residual pad accompanies it. A [`loft_body`]'s is
    /// [`crate::loft_parameters`]' answer for its sections, askable
    /// BEFORE the body is built; a [`sweep_body`]'s is each station's
    /// normalised path parameter, `i / (stations − 1)`. Each is held in
    /// `T`, so at an enclosure scalar an interior parameter over a box
    /// reads as its bracket.
    pub section_params: Vec<T>,
    /// The struts the match gave ([`LoftMatch`]), which say what each
    /// wall has on each section and where each seam meets it. Where a
    /// section gives a wall one point ([`crate::strut::Rim::Point`]), both
    /// struts beside it end at that vertex, and the wall has no rim there:
    /// from a line it is a triangle, from an arc a piece of a cone.
    pub struts: Struts<T>,
}

impl<T: topo::AtRestPolicy> Lofted<T, Body<T>> {
    /// The built body as its scalar's leaf ([`topo::AtRestPolicy::leaf`]),
    /// every key kept: the one end every loft door ends in.
    ///
    /// # Errors
    ///
    /// [`LoftError::NotFinished`], every finding whole.
    pub(crate) fn leaf(self, tol: Tol) -> Result<Lofted<T>, LoftError> {
        let Self {
            body,
            solid,
            shell,
            top,
            bottom,
            side_faces,
            seam_edges,
            joint_edges,
            rim_edges,
            section_vertices,
            one_wall_junctions,
            closing_merge,
            section_params,
            struts,
        } = self;
        Ok(Lofted {
            body: T::leaf(topo::Built::of(body), tol)
                .map_err(|findings| LoftError::NotFinished { findings })?,
            solid,
            shell,
            top,
            bottom,
            side_faces,
            seam_edges,
            joint_edges,
            rim_edges,
            section_vertices,
            one_wall_junctions,
            closing_merge,
            section_params,
            struts,
        })
    }
}

/// **Why a wall–wall junction is stated as its image on one wall**
/// rather than as the row of both walls' charts ([`Lofted::one_wall_junctions`]).
/// Each is decided on the value channel, so a dual or symbolic build holds
/// the same junctions on one wall as its base (module docs, "Scalar
/// posture").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OneWall {
    /// A wall collapses a side the junction ends on: a pinned corner's
    /// column, or the row of a section that gives the wall a corner.
    CollapsedSide,
    /// An interior section's arc rim, which the loft does not state as a
    /// row of both walls, though the contact reader reads one
    /// (`work/embedsmooth/a-shared-row-on-iso-arc-images-is-not-read-by-the-net-identity.md`).
    ArcRim,
    /// The walls cross along one stretch of the row and touch, or cross
    /// the other way, along the next
    /// ([`geom_brep::CertifyError::ContactTurns`]).
    ContactTurns,
    /// The walls' contact along the row is no crossing the reader
    /// reads ([`geom_brep::CertifyError::NotTransverse`]).
    NotTransverse,
    /// The reader decides no contact class over a stretch of the row
    /// (an escalation at [`geom_brep::CertCheck::Transversality`]).
    ContactUndecided,
    /// One of the two walls is stored as a plane, whose chart has no row
    /// that a net's points can be held against value for value, so the
    /// junction is a row or column of the wall that is still a net.
    BesidePlane,
    /// The certificate has no comparison of a wall's own copy of the
    /// junction with the edge ([`geom_brep::RowRefusal::Image`] of no
    /// check): they are in other knots, or in weights a rounding apart, which
    /// is not bit for bit the one spline that it compares in
    /// (`work/embedsmooth/a-spline-edges-copy-in-other-knots-or-weights-is-refused-by-its-image-certificate.md`).
    /// The skin shares a junction's points (`skin::pin_strips`) and not its
    /// weights, so a strip refined at another section's joint can end on a
    /// weight that is not its neighbour's.
    ///
    /// Where those weights differ by more, the copy runs along the junction
    /// at another rate, and is off the edge at the edge's own parameter. The
    /// certificate reads it so, as it reads a copy that leaves the junction
    /// altogether, and the loft refuses at either. No loft known reaches
    /// one or the other.
    RowNotHeld,
}

geom_core::decisions! {
    /// What a loft decides of the slab between two adjacent sections.
    pub enum LoftRead {
        /// A corner is one world point in both sections.
        CornerPinned,
        /// A segment is one curve in both sections: every control row is
        /// one point.
        RimPinned,
        /// That, asked of every row together.
        RimHeld,
        /// The step from a section to the next runs forward along a
        /// section's normal.
        Stacking,
        /// A wall is stored as a kind of its own and not as its net
        /// (`loft/wall_kind.rs`).
        WallKind,
        /// A wall of line pieces has an area vector, so a plane through
        /// it has a normal (`loft/wall_kind.rs`).
        WallNormal,
        /// No point of a wall stands off the plane through it.
        WallFlat,
        /// A flat wall's skin runs forward over its plane.
        WallUnfolded,
        /// A flat wall's first piece gives its plane's chart a direction.
        WallFrame,
        /// A flat wall lies in the plane of a broader one that it runs on
        /// from (`loft/wall_kind.rs`).
        WallRunsOn,
    }
}

/// **What a loft's decision decides, in the words a flip report states** in
/// place of the predicate's name, as `topo::decision_words` does for its
/// own. `None` for a predicate that is no loft's.
#[must_use]
pub fn decision_words(predicate: geom_core::Predicate) -> Option<&'static str> {
    geom_core::decision::Decision::of(predicate).map(|read| match read {
        LoftRead::CornerPinned => "whether a corner of a loft is one point in two of its sections",
        LoftRead::RimPinned | LoftRead::RimHeld => {
            "whether a segment of a loft is one curve in two of its sections"
        }
        LoftRead::Stacking => "whether a loft's sections run forward from one to the next",
        LoftRead::WallKind
        | LoftRead::WallNormal
        | LoftRead::WallFlat
        | LoftRead::WallUnfolded
        | LoftRead::WallFrame => "whether a loft's wall is flat",
        LoftRead::WallRunsOn => "whether two flat walls of a loft are one plane",
    })
}

/// Typed refusal of the loft/sweep body assembly (closed enum, D4 ¶3).
#[derive(Debug, Clone)]
pub enum LoftError {
    /// The run's tolerance could not form a classification band.
    Band(BandError),
    /// The lofted body is not a finished body
    /// ([`topo::AtRestPolicy::finish`] at the door's end): every finding,
    /// each read through its family.
    NotFinished {
        /// The finish's findings.
        findings: topo::NotFinished,
    },
    /// The §10.3/§10.4 geometry construction refused (compatibility,
    /// degree, interpolation — every [`SkinError`] reason).
    Skin(SkinError),
    /// An Euler operator or certified attach refused mid-assembly
    /// (D4 ¶2 reports surface inside
    /// [`EulerOpError::DescriptionUncertified`]).
    Euler(EulerOpError),
    /// Section `section` holds a value that is not finite for every
    /// value it stands for: poison, an infinity, or an enclosure
    /// reaching one.
    SectionNotFinite {
        /// The section.
        section: usize,
    },
    /// An interior section's rim found no image on the row `v = 1` of the
    /// slab wall below it (degree 1 through `k ≥ 3` sections only): the
    /// arc-rim pick reads no row holding it, decided off or in band. The
    /// rim's description is a lane choice (D3), so both readings end in
    /// the same lever, never a tolerance offer.
    ///
    /// No input is known to reach this: the loft cuts every wall at each
    /// sub-arc joint any section puts in it, so a rim is one
    /// rational-quadratic span, at end weights the arc rim's image
    /// states, and the case that did reach it (sections whose arcs split
    /// into different numbers of sub-arcs) builds
    /// (`work/curve/a-loft-whose-arc-bulge-varies-per-section-refuses-its-arc-rim.md`).
    /// It stays typed rather than assumed away.
    SectionRim {
        /// The section.
        section: usize,
    },
    /// Along an edge two walls share, or a wall and a cap, the corner
    /// between them turns from convex to concave, and whether they lie
    /// flat there is in the band.
    TurnUndecided {
        /// The pair of sections it is between ([`SlabPair`]).
        slab: usize,
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// Which edge.
        at: WallsMeet,
        /// The reading.
        source: Indeterminate,
    },
    /// Whether a wall of straight sides is flat, and so stored as a plane,
    /// is left open over the values the loft is read at: some may store a
    /// plane and others a net (`loft/wall_kind.rs`). One loft never answers
    /// it.
    WallKindUndecided {
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// The segment.
        segment: usize,
        /// The body slab, counting from the first section.
        slab: usize,
        /// The reading, `None` where it has no margin.
        source: Option<Indeterminate>,
    },
    /// One SLAB definitely stacks AGAINST its own base section's plane
    /// normal. The canonical assembly orients caps and walls by the
    /// forward stacking (module docs) and does not guess: the named
    /// pair is where the stack turns back on itself.
    ReversedStacking {
        /// The slab — the pair [`SlabPair`] names — and the first one
        /// in section order that is not definitely forward.
        slab: usize,
    },
    /// One SLAB does not step along its base section's normal at
    /// tolerance, so the loft has no direction there. Two cases land
    /// here: coincidence, where every corner of every loop is pinned
    /// ([`Self::PinnedCorner`]'s predicate) and every segment is the same
    /// curve in both sections, at every scale down to bit-equal
    /// sections; and sections apart whose moving corners (the outer
    /// loop's not pinned in the slab, or every loop's where the outer
    /// loop is all pinned) have no mean displacement along the base
    /// normal — an in-plane pair. Sections that touch are
    /// [`Self::SectionsTouch`], read before this.
    DegenerateStacking {
        /// The slab — the pair [`SlabPair`] names.
        slab: usize,
    },
    /// A wall runs from a side of one section to a corner of the other,
    /// and that corner is an end of the side: the wall lies flat in the
    /// side's section, along the cap.
    CornerRimFlat {
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// The wall: from strut `wall` to the next.
        wall: usize,
        /// The slab — the pair [`SlabPair`] names.
        slab: usize,
    },
    /// A corner is pinned in one slab and moves in another, under a
    /// wall that spans both (v-degree 2 or more through three sections
    /// or more): the wall's boundary over that corner passes through
    /// one point twice, so it retraces itself and is not embedded.
    /// A corner is pinned where it is one world point in the slab's two
    /// sections (`LoftRead::CornerPinned`); two adjacent pinned corners are
    /// a hinge, named as their segment.
    PinnedCorner {
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// The corner, or the segment hinged on two pinned corners.
        at: PinnedSite,
        /// The first slab that pins it — the pair [`SlabPair`] names.
        slab: usize,
        /// The first slab it moves in.
        moving: usize,
    },
    /// Whether a corner is the same world point in a slab's two
    /// sections escalated (`LoftRead::CornerPinned`).
    CornerEscalated {
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// The corner: the start of segment `corner`.
        corner: usize,
        /// The slab — the pair [`SlabPair`] names.
        slab: usize,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// Whether a sub-arc joint of a segment (a C⁰ knot its compatible
    /// strip carries, where the loft cuts the wall) is the same world
    /// point in a slab's two sections escalated (`LoftRead::CornerPinned`,
    /// the corner's one predicate).
    JointEscalated {
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// The segment whose wall the joint cuts.
        segment: usize,
        /// The joint, counting from zero along the segment.
        joint: usize,
        /// The slab — the pair [`SlabPair`] names.
        slab: usize,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// Two segments of a slab's two sections meet, a meeting the door
    /// verified: off every pinned corner they share, or anywhere where
    /// they share none. A hinge slid along its own edge, sections that
    /// cross, or two lines leaving a shared pinned corner along one ray. Both sections' loops lie on the
    /// body's boundary, so the boundary would meet itself there off its
    /// own edges.
    SectionsTouch {
        /// The slab — the pair [`SlabPair`] names.
        slab: usize,
        /// The segment of section `slab`, then the segment of section
        /// `slab + 1`.
        segments: [LoopSegment; 2],
        /// How many pinned corners the two share: none, one, or both
        /// ends (a lune on a pinned chord).
        shared: usize,
    },
    /// Whether two segments of a slab's two sections are apart, off any
    /// pinned corner they share, escalated: a pair of lines, whose
    /// readings converge, or a segment's two section curves read in band
    /// of one curve. A pair with an arc in it that the curve-pair reader
    /// cannot settle decides nothing here: the door refuses only contact
    /// it verified, and an unsettled arc pair is the embedding
    /// certificate's
    /// (`work/lathe/self-overlapping-spines-build-and-validate.md`).
    ClearanceUndecided {
        /// The slab — the pair [`SlabPair`] names.
        slab: usize,
        /// The segment of section `slab`, then the segment of section
        /// `slab + 1`.
        segments: [LoopSegment; 2],
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// The curve-pair reader's readings of two segments of a slab's two
    /// sections contradicted each other, or it misread a carrier's kind
    /// (`geom_brep::curve_pair::MeetFault`'s `Contradiction` and
    /// `Desync`): a kernel fault, which their definitions rule out but
    /// for rounding, and never a pose of the sections.
    ClearanceFault {
        /// The slab — the pair [`SlabPair`] names.
        slab: usize,
        /// The segment of section `slab`, then the segment of section
        /// `slab + 1`.
        segments: [LoopSegment; 2],
        /// The readings that disagreed.
        readings: &'static str,
    },
    /// One SLAB stacks along its base section's plane normal but not
    /// along its FAR section's: section `slab + 1`'s normal is
    /// definitely against the slab's displacement, or edge-on to it
    /// (Zero lands here, not in [`Self::DegenerateStacking`]: the base
    /// decide was already `Positive`, so the sections are apart).
    ///
    /// The check is conservative. It refuses every two-section loft
    /// whose rings fold between sections facing opposite ways along
    /// the stack, and it also refuses some embedded, correctly
    /// oriented lofts: a 10×10 square base under a 4×4 top turned 100°
    /// about `y` (its normal leaning back across the stack) is one. It
    /// retires when the loft door certifies embedding
    /// (`work/lathe/self-overlapping-spines-build-and-validate.md`).
    FarSectionNotForward {
        /// The slab — the pair [`SlabPair`] names; the far section is
        /// its second.
        slab: usize,
    },
    /// The far half of a SLAB's stacking decide escalated: section
    /// `slab + 1`'s plane normal against the slab's displacement is
    /// too close to call (named predicate on the diagnostic). The
    /// base half was already `Positive`.
    FarStackingEscalated {
        /// The slab — the pair [`SlabPair`] names; the far section is
        /// its second.
        slab: usize,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// One SLAB's stacking classification against its base section's
    /// normal escalated (named predicate on the diagnostic).
    StackingEscalated {
        /// The slab — the pair [`SlabPair`] names.
        slab: usize,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// Whether two plane walls of one loop that meet along a seam make a
    /// corner there or are one plane is too close to call, and they are not
    /// read to run on to opposite sides of it ([`topo::edge_faces_run_on`]).
    /// Where they are, the closing merge asks ([`Self::MergeUndecided`]).
    SliverSeam {
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// The segment that starts at the seam.
        segment: usize,
        /// The sub-arc of it that does: `0` at the profile's vertex, and
        /// `i + 1` at sub-arc joint `i`.
        sub_arc: usize,
        /// The body slab, counting from the first section.
        slab: usize,
        /// The seam's wedge's escalation, whole.
        escalation: geom_brep::WedgeEscalation,
    },
    /// Whether a plane wall and the face it meets along a section's
    /// segment (a cap, or the plane wall of the next slab) make a corner
    /// there or are one plane is too close to call, on
    /// [`Self::SliverSeam`]'s terms.
    SliverRim {
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// The segment.
        segment: usize,
        /// The section whose segment the rim is.
        section: usize,
        /// The rim's wedge's escalation, whole.
        escalation: geom_brep::WedgeEscalation,
    },
    /// The merge the loft ends with ([`Lofted::closing_merge`]) cannot read
    /// the loft's faces at this tolerance: two of them, a vertex between
    /// two edges, or an edge of the glued face, in the band; or a run of
    /// faces on one plane that no record of the run holds every cell of.
    MergeUndecided {
        /// The loft's own name for the face that the refusal is about,
        /// where it is about one.
        site: Option<MergeSite>,
        /// The merge's refusal.
        refusal: Box<topo::MergeCoplanarError>,
    },
}

/// **The face of a loft that its closing merge refused at**
/// ([`LoftError::MergeUndecided`]).
///
/// **Not carried to the façade's curated list, by decision**
/// (`scripts/payload-rung-sweep.py` names this rung, and its disposition
/// table cites this paragraph), for [`PinnedSite`]'s reasons. The falsifier
/// is a Python caller that must branch on which wall refused rather than
/// read it off the sentence; when the façade carries it, delete this
/// paragraph and the disposition row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeSite {
    /// The cap on a section, the first or the last.
    Cap {
        /// The section.
        section: usize,
    },
    /// A wall.
    Wall {
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// The segment.
        segment: usize,
        /// The slab.
        slab: usize,
    },
}

impl core::fmt::Display for MergeSite {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Cap { section } => {
                write!(
                    f,
                    "the loft's cap on section {}",
                    geom_core::ordinal(*section)
                )
            }
            Self::Wall {
                loop_index,
                segment,
                slab,
            } => write!(
                f,
                "the loft's wall at slab {}, segment {segment} of loop {loop_index},",
                geom_core::ordinal(*slab)
            ),
        }
    }
}

/// **Where a pinned corner is**, within its loop: a corner alone, or the
/// segment between two adjacent pinned corners (a hinge).
///
/// A corner is where a strut meets the sections and a segment what one
/// wall has on them ([`Struts`]), both counted from the first section's
/// vertex `0`. Matched in order they are the sections' own vertices and
/// segments. The text says walls, since a [`LoopSegment`]'s says segments
/// and means one section's own.
///
/// **Not carried to the façade's curated list, by decision**
/// (`scripts/payload-rung-sweep.py` names this rung, and its disposition
/// table cites this paragraph). A Rust caller names and matches it
/// through `pncad::sweep`; what the prelude would add is the CUR3
/// matchability row over a new payload and a Python word for which
/// site refused, both the façade crate's to write. The falsifier is a
/// Python caller that must branch on a corner against a hinge rather
/// than read it off the sentence; when the façade carries it, delete
/// this paragraph and the disposition row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinnedSite {
    /// The corner that starts segment `j`.
    Corner(usize),
    /// Segment `j`, both of whose corners are pinned.
    Segment(usize),
    /// Sub-arc joint `joint` of segment `segment`: a C⁰ knot of the
    /// segment's compatible strip, where the loft cuts its wall.
    Joint {
        /// The segment.
        segment: usize,
        /// The joint, counting from zero along the segment.
        joint: usize,
    },
}

impl fmt::Display for PinnedSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Corner(j) => write!(f, "the strut that starts wall {j}"),
            Self::Segment(j) => write!(f, "both struts of wall {j}"),
            Self::Joint { segment, joint } => {
                write!(f, "sub-arc joint {joint} of wall {segment}")
            }
        }
    }
}

/// **A segment of a section**, by loop (canonical order, the outer
/// first) and the section's own canonical segment within it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopSegment {
    /// The loop.
    pub loop_index: usize,
    /// The segment.
    pub segment: usize,
}

impl fmt::Display for LoopSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "segment {} of loop {}", self.segment, self.loop_index)
    }
}

/// **The two sections a slab spans**, and the one place this crate
/// spells that arithmetic: slab `k` is the pair `(k, k + 1)`, and
/// every stacking refusal names its pair through this.
pub(crate) struct SlabPair(pub(crate) usize);

impl SlabPair {
    /// The slab's near section, as a sentence numbers it
    /// ([`geom_core::ordinal`]).
    fn near(&self) -> u128 {
        geom_core::ordinal(self.0)
    }

    /// The slab's far section, as a sentence numbers it.
    fn far(&self) -> u128 {
        self.near() + 1
    }
}

impl fmt::Display for SlabPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "sections {} and {}", self.near(), self.far())
    }
}

impl LoftError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Band(e) => write!(f, "{e}"),
            Self::NotFinished { findings } => {
                write!(
                    f,
                    "the lofted body is not a finished body: {}",
                    geom_brep::recourse::read_at(findings, at)
                )
            }
            Self::Skin(e) => write!(f, "{e}"),
            Self::Euler(e) => write!(
                f,
                "an Euler operation of the assembly refused: {}",
                geom_brep::recourse::read_at(e, at)
            ),
            Self::SectionRim { section } => write!(
                f,
                "loft section {}'s arc rim was not shown to have an image on the \
                 degree-1 wall below it, though the wall is one rational-quadratic span along \
                 it. Recourse: loft at \
                 v-degree 2 or more, whose walls span every section, so the section is no rim",
                geom_core::ordinal(*section)
            ),
            Self::SectionNotFinite { section } => write!(
                f,
                "section {} holds a value that is not finite, so it has no locus to \
                 loft. Recourse: give the section finite values",
                geom_core::ordinal(*section)
            ),
            Self::TurnUndecided { slab, source, .. } => write!(
                f,
                "{}",
                source.undecided(
                    format_args!(
                        "whether two walls between loft {} lie flat where the corner between \
                         them turns from convex to concave",
                        SlabPair(*slab)
                    ),
                    source.ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::WallKindUndecided {
                loop_index,
                segment,
                slab,
                source,
            } => {
                let wall = format!(
                    "whether the loft's wall at slab {slab}, segment {segment} of loop \
                     {loop_index}, is flat"
                );
                match source {
                    Some(source) => {
                        let ending = source.ending(geom_core::COINCIDENCE_RECOURSE);
                        write!(f, "{}", source.undecided(wall, ending))
                    }
                    None => write!(
                        f,
                        "{wall}, cannot be read over ranges this wide. Recourse: narrow the ranges."
                    ),
                }
            }
            Self::ReversedStacking { slab } => write!(
                f,
                "loft {} stack AGAINST section {slab}'s plane normal, and a loft does not \
                 guess its direction. Recourse: reorder the sections so they stack \
                 forward; this is the first reversed pair, and a wholly reversed list \
                 lofts the same solid once reversed",
                SlabPair(*slab),
                slab = SlabPair(*slab).near()
            ),
            Self::DegenerateStacking { slab } => write!(
                f,
                "loft {} do not step along section {slab}'s normal at tolerance (they \
                 coincide, or the corners that move between them have no mean step along \
                 it), \
                 so the loft has no direction. Recourse: move section {far} along section \
                 {slab}'s normal",
                SlabPair(*slab),
                slab = SlabPair(*slab).near(),
                far = SlabPair(*slab).far()
            ),
            Self::CornerRimFlat {
                loop_index,
                wall,
                slab,
            } => write!(
                f,
                "wall {wall} of loop {loop_index} between {} runs from a side to a point that is one end of that side, so the wall \
                 lies flat in the section. Recourse: move one of the two sections so that they \
                 do not meet at that point, or join the side to another point",
                SlabPair(*slab)
            ),
            Self::PinnedCorner {
                loop_index,
                at,
                slab,
                moving,
            } => write!(
                f,
                "loft {} hold {at} of loop {loop_index} at one point, and {} do not, so a \
                 wall through every section passes that point twice and retraces itself. \
                 Recourse: move it apart between sections {slab} and {far}, or loft at \
                 v-degree 1",
                SlabPair(*slab),
                SlabPair(*moving),
                slab = SlabPair(*slab).near(),
                far = SlabPair(*slab).far()
            ),
            Self::CornerEscalated {
                loop_index,
                corner,
                slab,
                source,
            } => write!(
                f,
                "{}",
                source.undecided(
                    format_args!(
                        "whether loft {} hold the strut that starts wall {corner} of loop \
                         {loop_index} at one point",
                        SlabPair(*slab)
                    ),
                    source.ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::JointEscalated {
                loop_index,
                segment,
                joint,
                slab,
                source,
            } => write!(
                f,
                "{}",
                source.undecided(
                    format_args!(
                        "whether loft {} hold sub-arc joint {joint} of wall {segment} of loop \
                         {loop_index} at one point",
                        SlabPair(*slab)
                    ),
                    source.ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::SectionsTouch {
                slab,
                segments,
                shared,
            } => write!(
                f,
                "loft section {slab}'s {} meets section {far}'s {}{}, so the body's \
                 boundary would meet itself there. Recourse: move section {far} clear of \
                 section {slab}",
                segments[0],
                segments[1],
                match shared {
                    0 => "",
                    1 => " off the pinned corner they share",
                    _ => " off the pinned corners they share",
                },
                slab = SlabPair(*slab).near(),
                far = SlabPair(*slab).far()
            ),
            Self::ClearanceUndecided {
                slab,
                segments,
                source,
            } => write!(
                f,
                "{}",
                source.undecided(
                    format_args!(
                        "whether loft section {slab}'s {} and section {far}'s {} are apart",
                        segments[0],
                        segments[1],
                        slab = SlabPair(*slab).near(),
                        far = SlabPair(*slab).far()
                    ),
                    source.ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::ClearanceFault {
                slab,
                segments,
                readings,
            } => write!(
                f,
                "the kernel's readings of where loft section {slab}'s {} and section {far}'s \
                 {} meet contradict each other ({readings}), which their definitions rule \
                 out: a kernel fault, not a fault in the sections. Recourse: report it with \
                 the sections; moving section {far} slightly may avoid it",
                segments[0],
                segments[1],
                slab = SlabPair(*slab).near(),
                far = SlabPair(*slab).far()
            ),
            Self::FarSectionNotForward { slab } => write!(
                f,
                "loft section {far}'s plane does not face along the stack from section \
                 {slab}. Recourse: author section {far} on a plane facing along the stack \
                 with the others",
                slab = SlabPair(*slab).near(),
                far = SlabPair(*slab).far()
            ),
            Self::FarStackingEscalated { slab, source } => write!(
                f,
                "{}",
                source.undecided(
                    format_args!(
                        "whether loft section {far}'s plane faces along the stack from \
                         section {slab}",
                        slab = SlabPair(*slab).near(),
                        far = SlabPair(*slab).far()
                    ),
                    source.ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::StackingEscalated { slab, source } => write!(
                f,
                "{}",
                source.undecided(
                    format_args!("whether loft {} stack forward", SlabPair(*slab)),
                    source.ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::SliverSeam {
                loop_index,
                segment,
                sub_arc,
                slab,
                escalation,
            } => {
                let start = match sub_arc {
                    0 => PinnedSite::Corner(*segment),
                    q => PinnedSite::Joint {
                        segment: *segment,
                        joint: q - 1,
                    },
                };
                let seam = format!(
                    "the seam between the loft's wall that starts at {start} of loop {loop_index} \
                     and the wall that ends there, slab {}",
                    geom_core::ordinal(*slab)
                );
                sliver_text(f, &seam, *escalation, None, at)
            }
            Self::SliverRim {
                loop_index,
                segment,
                section,
                escalation,
            } => {
                let rim = format!(
                    "the rim of the loft's wall at section {}'s segment {segment} of loop \
                     {loop_index}",
                    geom_core::ordinal(*section)
                );
                sliver_text(f, &rim, *escalation, None, at)
            }
            // The merge's own sentence has the reading and its recourse, and
            // names cells by keys of a body that the caller never gets.
            Self::MergeUndecided { site, refusal } => {
                if let Some(site) = site {
                    write!(f, "{site} does not join the flat faces beside it: ")?;
                }
                write!(f, "{}", geom_brep::recourse::read_at(&**refusal, at))
            }
        }
    }
}

geom_brep::ended_by_write!(LoftError);

impl std::error::Error for LoftError {}

impl From<EulerOpError> for LoftError {
    fn from(e: EulerOpError) -> Self {
        Self::Euler(e.from_driver())
    }
}

/// One loop's compatible strips as the stacking door reads them
/// ([`stacking::Strips`]): each section curve's control points.
fn strip_points<T: Real>(strips: &[Vec<geom::NurbsCurve3<T>>]) -> Vec<Vec<Vec<Point3<T>>>> {
    strips
        .iter()
        .map(|strip| strip.iter().map(|c| c.control().to_vec()).collect())
        .collect()
}

/// Each compatible strip's sub-arc joints as the stacking door reads
/// them ([`stacking::Joints`]): the control index of every C⁰ knot of
/// the strip's knot vector, which its curves share
/// ([`crate::skin::crease_columns`]).
fn strip_joints<S: geom_core::spline::SpanLocate>(
    strips: &[Vec<Vec<geom::NurbsCurve3<S>>>],
) -> stacking::Joints {
    strips
        .iter()
        .map(|lp| {
            lp.iter()
                .map(|strip| {
                    let joints = crate::skin::crease_columns(strip[0].knot_values());
                    joints.into_iter().map(|(_, c)| c).collect()
                })
                .collect()
        })
        .collect()
}

/// The world point of a sketch-plane point under a lifted placement.
fn world<T: Real>(place: &Affine3<T>, p: geom_core::Point2<T>) -> Point3<T> {
    place.transform_point(Point3::new(p.x, p.y, T::zero()))
}

/// The shared engine of [`loft_body`], [`sweep_body`] and
/// [`loft_profiles`]: refuse the counts, then a section or placement
/// with no finite value, then run the half of the projective partition `T` is on
/// ([`SpanLocate::split_projective`](geom_core::spline::SpanLocate::split_projective)),
/// which [`LoftBuild`]'s two halves state.
///
/// Each half runs the stacking door ([`stacking::stacking_door`])
/// BEFORE the skin, because it decides, under the run's tolerance,
/// whether two adjacent sections are apart and which corners they pin;
/// a pair it refuses (down to exact coincidence) never reaches the
/// skin's parameterization.
fn build<T: Decide + topo::AtRestPolicy, L: SectionLoop<T>>(
    sections: SectionsAtT<'_, T, L>,
    places: &[SketchPlane<T>],
    matching: &LoftMatch<T>,
    params: Option<crate::skin::StationShares>,
    v_degree: usize,
    form: WallForm,
    tol: Tol,
) -> Result<Assembled<T>, LoftError> {
    match sections.len() {
        Some(k) => check_counts(k, places.len(), v_degree),
        None => check_degree(v_degree, places.len()),
    }
    .map_err(LoftError::Skin)?;
    check_planes(places).map_err(LoftError::Skin)?;
    if let Some(section) = sections.first_not_finite() {
        return Err(LoftError::SectionNotFinite { section });
    }
    T::split_projective(LoftBuild {
        sections,
        places,
        matching,
        params,
        v_degree,
        form,
        tol,
    })
}

/// The form a loft stores its walls in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WallForm {
    /// Each wall as the kind it is ([`mod@wall_kind`]).
    Kind,
    /// Every wall as its net, a flat one too: what a wall is where its
    /// kind is read in the band, for the suites whose subject is the
    /// nets ([`loft_body_on_nets`]).
    #[cfg(any(test, feature = "test-support"))]
    Net,
}

/// Where a loft's sections at `T` come from.
enum SectionsAtT<'a, T: Real, L> {
    /// Loops: [`loft_body`]'s.
    Loops(&'a [Section<L>]),
    /// Canonical forms the caller validated at `T`
    /// ([`loft_profiles`]).
    Validated(&'a [ValidatedProfile<T>]),
    /// A path sweep's one profile, at every station the placements
    /// name ([`sweep_body`]'s): validated once and converted once, its
    /// refusals the profile's ([`SkinError::Profile`]).
    Swept(&'a [L]),
}

impl<T: Decide, L: SectionLoop<T>> SectionsAtT<'_, T, L> {
    /// How many sections there are, where they are counted apart from
    /// the placements; a path sweep has one per placement (`None`).
    fn len(&self) -> Option<usize> {
        match self {
            Self::Loops(s) => Some(s.len()),
            Self::Validated(s) => Some(s.len()),
            Self::Swept(_) => None,
        }
    }

    /// The first section holding a value that is not finite for every
    /// value it stands for ([`Real::is_bounded`]): poison, an
    /// infinity, or an enclosure reaching one. A value wider than a
    /// point is finite.
    fn first_not_finite(&self) -> Option<usize> {
        match self {
            Self::Loops(sections) => sections
                .iter()
                .position(|loops| !loops.iter().all(|lp| loop_all(lp, T::is_bounded))),
            Self::Validated(sections) => {
                sections.iter().position(|p| !profile_all(p, T::is_bounded))
            }
            Self::Swept(profile) => {
                (!profile.iter().all(|lp| loop_all(lp, T::is_bounded))).then_some(0)
            }
        }
    }
}

/// **A loft whose every edge is stated whole** ([`assemble`]): what is
/// left is to end each where its faces turn ([`Assembled::parted`]).
struct Assembled<T: topo::AtRestPolicy> {
    lofted: Lofted<T, Body<T>>,
    /// The edges the turns are read along.
    stated: Vec<turning::Stated<T>>,
    /// What each wall has on each section, `[section][loop][wall]`.
    stretches: Vec<Vec<Vec<RimPiece<T>>>>,
    /// How many slabs the body has.
    slabs: usize,
    /// Whether any wall is stored as its plane, so that the loft ends with
    /// the merge ([`closing_merge`]).
    planar: bool,
}

/// The two halves of [`fn@build`], after the counts and the finite
/// check.
struct LoftBuild<'a, T: Real, L> {
    sections: SectionsAtT<'a, T, L>,
    places: &'a [SketchPlane<T>],
    matching: &'a LoftMatch<T>,
    /// The v each section sits at where the caller states it (a path
    /// sweep's path parameters); otherwise the loft's chord-length rule.
    params: Option<crate::skin::StationShares>,
    v_degree: usize,
    form: WallForm,
    tol: Tol,
}

impl<T: Decide + topo::AtRestPolicy, L: SectionLoop<T>> LoftBuild<'_, T, L> {
    /// **The loft in `T`**, over `canonical`, the sections validated at
    /// `T`: the stacking door, the walls ([`body_walls`]: the section
    /// curves, their compatibility, the parameters and the solve) and the caps
    /// all read those, so a section or placement value that is a
    /// function of the variables gives walls and caps that are
    /// functions of them, and one wider than a point gives walls and
    /// caps that enclose its family.
    fn in_t(&self, canonical: Vec<ValidatedProfile<T>>) -> Result<Assembled<T>, LoftError> {
        let sides = match self.sections {
            SectionsAtT::Swept(_) => station_sides(&canonical[0], canonical.len()),
            SectionsAtT::Loops(_) | SectionsAtT::Validated(_) => section_sides(&canonical),
        }
        .map_err(LoftError::Skin)?;
        let struts = resolve(&sides, self.places, self.matching, self.v_degree, self.tol)
            .map_err(LoftError::Skin)?;
        let stretches = cut_sections(&sides, &struts);
        let curves = match self.sections {
            SectionsAtT::Swept(_) => swept_curves(&stretches[0], self.places),
            SectionsAtT::Loops(_) | SectionsAtT::Validated(_) => {
                loft_curves(&stretches, self.places)
            }
        }
        .map_err(LoftError::Skin)?;
        let (walls, section_params, pinned) = loft_walls(
            self.places,
            &stretches,
            &struts,
            &curves,
            self.v_degree,
            self.params,
            self.tol,
        )?;
        assemble(
            self.places,
            walls,
            MatchedSections { stretches, struts },
            section_params,
            &pinned,
            self.form,
            self.tol,
        )
    }
}

/// A loft's walls `[loop][segment][slab]`, the v each section sits at
/// and the stacking door's verdict, over sections validated at `T` and
/// their curves: the
/// compatible strips and their sub-arc joints ([`strip_joints`]), the
/// door over them, then the walls ([`body_walls`]) with the corners and
/// joints the door pinned.
fn loft_walls<T: Decide + topo::AtRestPolicy>(
    places: &[SketchPlane<T>],
    stretches: &[Vec<Vec<RimPiece<T>>>],
    struts: &Struts<T>,
    curves: &SectionCurves<T>,
    v_degree: usize,
    shares: Option<crate::skin::StationShares>,
    tol: Tol,
) -> Result<(WallGrid<T>, Vec<T>, stacking::Pinned), LoftError> {
    let compat = compatible_strips(curves).map_err(LoftError::Skin)?;
    let rows = grid_rows(&compat).map_err(LoftError::Skin)?;
    let joints = strip_joints(&rows);
    let strips = rows.iter().map(|lp| strip_points(lp)).collect();
    let pinned =
        stacking::stacking_door(places, stretches, struts, &strips, &joints, v_degree, tol)?;
    let (walls, section_params) = body_walls(
        (compat, curves.weights),
        v_degree,
        shares,
        &|l, j, s| pinned.at(l, j, s),
        &|l, j, i, s| pinned.joint_at(l, j, i, s),
        &joints,
    )
    .map_err(LoftError::Skin)?;
    Ok((walls, section_params, pinned))
}

impl<T: Decide + topo::AtRestPolicy, L: SectionLoop<T>> ProjectiveSplit<T> for LoftBuild<'_, T, L> {
    type Out = Result<Assembled<T>, LoftError>;

    /// **At a projective scalar** every finite value is a point, so the
    /// structure is selected on the sections' value channel at `f64`
    /// ([`validate_loft`]), each section of loops is validated at `T`
    /// along its `f64` record ([`validate_guided`]) or arrives
    /// validated ([`loft_profiles`]), and the loft is built in `T`
    /// ([`Self::in_t`]).
    fn projective(self) -> Self::Out
    where
        T: ProjectiveScalar,
    {
        let canonical = match self.sections {
            SectionsAtT::Loops(sections) => {
                // Every finite value at a projective scalar is a point,
                // and `build` refused the placements that are not finite.
                let channel_places: Vec<SketchPlane<f64>> = self
                    .places
                    .iter()
                    .map(|p| p.point_value())
                    .collect::<Option<_>>()
                    .unwrap_or_else(|| {
                        unreachable!("a finite placement at a projective scalar has a point value")
                    });
                let channel: Vec<Section<L::Channel>> = sections
                    .iter()
                    .map(|s| s.iter().map(SectionLoop::channel).collect())
                    .collect();
                let (_, structures) =
                    validate_loft(&channel, &channel_places, self.v_degree, self.tol)
                        .map_err(LoftError::Skin)?;
                validate_guided(sections, self.places, &structures, self.tol)
                    .map_err(LoftError::Skin)?
            }
            SectionsAtT::Validated(sections) => sections.to_vec(),
            SectionsAtT::Swept(profile) => {
                let start = self.places[0];
                let channel_start = start.point_value().unwrap_or_else(|| {
                    unreachable!("a finite placement at a projective scalar has a point value")
                });
                let channel = profile.iter().map(SectionLoop::channel).collect();
                let (_, structure) = <L::Channel as SectionLoop>::validate_recording(
                    channel_start,
                    channel,
                    self.tol,
                )
                .map_err(profile_refusal)?;
                let validated = L::validate_guided(start, profile.to_vec(), self.tol, &structure)
                    .map_err(profile_refusal)?;
                on_stations(&validated, self.places)
            }
        };
        self.in_t(canonical)
    }

    /// **At an enclosure scalar** the body encloses the family its
    /// sections stand for: the loft is built in `T` ([`Self::in_t`]),
    /// each section of loops validated at `T` with its decisions
    /// certified there, a family of one included. The skin's structure
    /// is what every value of the family shares, and where it is not (an
    /// interior knot wider than a point) the skin refuses typed
    /// ([`SkinError`]).
    fn enclosure(self) -> Self::Out {
        let canonical = match self.sections {
            SectionsAtT::Loops(sections) => {
                validate_at_t(sections, self.places, self.tol).map_err(LoftError::Skin)?
            }
            SectionsAtT::Validated(sections) => sections.to_vec(),
            SectionsAtT::Swept(profile) => {
                let (validated, _) =
                    L::validate_recording(self.places[0], profile.to_vec(), self.tol)
                        .map_err(profile_refusal)?;
                return self.in_t(on_stations(&validated, self.places));
            }
        };
        self.in_t(canonical)
    }
}

/// A path sweep's refusal of its one profile's validation.
fn profile_refusal(e: profile::ProfileError) -> LoftError {
    LoftError::Skin(SkinError::Profile(ProfileRefusal::Invalid(e)))
}

/// **A wall cut at its creases in `u`**: one wall per stretch between
/// consecutive C⁰ knots of `wall`'s `u` ([`geom_core::spline::Knots::crease_values`]),
/// each on its own `u ∈ [0, 1]`, with the crease values the cuts fall
/// at (ascending, the domain's ends left out). The skin writes an arc
/// wider than the sub-arc ceiling as sub-arcs joined at a double knot
/// ([`crate::skin::segment_curve`]), and the compatible net carries
/// every section's joints in every row, so a segment's wall is C⁰ at
/// the union of its sections' joints; a face chart is C¹ by its knot
/// structure strictly inside its cell (DESIGN `[topology]`), so the loft
/// cuts there. A wall with no crease is itself, uncut.
#[allow(clippy::type_complexity)]
fn sub_arc_walls<T: geom_core::spline::SpanLocate>(
    wall: &Arc<NurbsSurface<T>>,
) -> (Vec<Arc<NurbsSurface<T>>>, Vec<f64>) {
    let knots = wall.knot_values_u();
    let creases: Vec<usize> = knots.structure().crease_runs().collect();
    if creases.is_empty() {
        return (vec![Arc::clone(wall)], Vec::new());
    }
    let joints = crate::skin::crease_columns(knots);
    let p = knots.degree();
    let runs: Vec<(T, usize)> = knots.runs().collect();
    let last = runs.len() - 1;
    let nu = wall.control_counts().0;
    // The control column the net interpolates at run `r`.
    let column = |r: usize| match r {
        0 => 0,
        r if r == last => nu - 1,
        r => {
            joints[creases.iter().position(|&c| c == r).unwrap_or_else(|| {
                unreachable!("run {r} bounds a piece only where it is a crease")
            })]
            .1
        }
    };
    let clamp = core::num::NonZeroUsize::MIN.saturating_add(p);
    let bounds: Vec<usize> = core::iter::once(0)
        .chain(creases.iter().copied())
        .chain(core::iter::once(last))
        .collect();
    let walls = bounds
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (ua, ub) = (runs[a].0, runs[b].0);
            let mut piece = vec![(T::zero(), clamp)];
            for &(v, m) in &runs[a + 1..b] {
                piece.push((
                    (v - ua) / (ub - ua),
                    core::num::NonZeroUsize::MIN.saturating_add(m - 1),
                ));
            }
            piece.push((T::one(), clamp));
            let knots_u = geom_core::spline::Knots::new(piece, p).unwrap_or_else(piece_refused);
            let piece = wall.over_rows(knots_u, column(a)..=column(b));
            Arc::new(piece.unwrap_or_else(piece_refused))
        })
        .collect();
    (walls, joints.iter().map(|&(u, _)| u).collect())
}

/// A piece of a wall ([`sub_arc_walls`]) that a spline door refused. Its
/// weights are the wall's own, and its breakpoints are parts `k/m` of an
/// arc's few sub-arcs, far enough apart to ascend on the piece's domain.
fn piece_refused<P>(e: SplineError) -> P {
    unreachable!("a piece of a validated wall is a wall: {e}")
}

/// **A section's segment cut where its wall is** ([`sub_arc_walls`]):
/// one traversal per sub-arc wall, the first from the segment's start
/// and the last to its end, each cut at the point the section's own
/// curve ([`crate::skin::segment_curve`]) reaches at that crease. A
/// line's curve is affine in `u`, so its cut is `a + u·(b − a)`. An
/// arc's own sub-arc joint `k/m` is `Arc2::point_from` at `k/m`, the
/// on-arc control point itself; a crease another section put inside
/// one of its sub-arcs falls at that sub-arc's rational-quadratic
/// parameter `s`, located on the arc rim's own sub-arc breaks
/// ([`geom_brep::sub_arc_at`]), whose angle from the sub-arc's middle is
/// the rational-quadratic identity the arc rim's map inverts
/// ([`geom_brep::sub_arc_angle_at_fraction`]).
fn segment_pieces<T: geom_core::spline::SpanLocate>(
    seg: SweptSeg<T>,
    cuts: &[f64],
) -> Vec<SweptSeg<T>> {
    let parts: Vec<T> = match seg.kind.get() {
        // A crease value is structure: the strip's `u` knots are the
        // sections' sub-arc breaks `k/m`, unioned, so a constant.
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
        //   place: a crease value of the compatible strip's u knots (the sections' sub-arc
        //   breaks k/m and a line's 0 and 1, unioned), where a line section is cut
        SweptKind::Line { .. } => cuts.iter().map(|&u| T::from_f64(u)).collect(),
        SweptKind::Arc { .. } if cuts.is_empty() => Vec::new(),
        SweptKind::Arc { arc, turn, .. } => {
            // The skin decided the sub-arc count over the sweep's bracket
            // (`segment_curve`) before this arc reached a wall.
            let Some((lo, _)) = arc
                .angle_swept(turn)
                .structure_ends()
                .map(geom_core::Ends::pair)
            else {
                unreachable!("an arc with a section curve sweeps a number: {arc:?}")
            };
            let m = crate::skin::sub_arc_count(lo);
            let steps = T::integer(m);
            let delta = arc.sweep / steps;
            let tan_q = geom_brep::sub_arc_tan_quarter(delta);
            let part = |u: f64| -> T {
                let Some((k, s)) = geom_brep::sub_arc_at(u, m) else {
                    unreachable!(
                        "a crease lies inside the unit domain, and {u} does not ({m} sub-arcs)"
                    )
                };
                // The arc's own joint is the on-arc control point itself,
                // at the part `k/m` of the sweep the skin laid it at.
                if s == 0.0 {
                    return geom_brep::sub_arc_joint_part::<T>(k, m);
                }
                // `s` is `u·m − k` on structure (`u` a break of the strip's
                // knots), a constant.
                // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
                //   place: a crease's place on its sub-arc, u·m − k, arithmetic at f64 on the
                //   strip's u knots
                let from_middle = geom_brep::sub_arc_angle_at_fraction(T::from_f64(s), tan_q);
                let into = T::integer(k) + T::lit(geom_core::lit!(0.5)) + from_middle / delta;
                into / steps
            };
            cuts.iter().map(|&u| part(u)).collect()
        }
    };
    crate::swept::cut_at(seg, &parts)
}

/// **The rim `edge` an interior section `section` laid**: the row
/// `v = 1` of the slab wall below it and `v = 0` of the wall above, each
/// `walls` entry a wall's surface key and net, below then above. Both
/// rows are the section's own curve.
///
/// A line rim beside which neither wall collapses ([`clear_across`]) is
/// stated as that row of both (D2's structural selector) where its
/// certificate reads the walls' contact along it ([`state_junction`]), each image a
/// line along the row's own parameter, which is linear in a placed
/// line's. An `Intersection` carries no authority, so that rim is a
/// derived locus of both walls, no longer the sketch segment's declared
/// record.
/// Any other rim is stated as its image on the wall below: a line so, or
/// a circle through the row's rational-quadratic parameter
/// (`geom_brep::pick_arc_rim`, the mint's own pick), with the sketch
/// segment that declared it as its authority. An arc rim stays there
/// because the shared row's contact reader reads iso lines only. The
/// carrier is the placed sketch segment, kept verbatim. Returns why the
/// rim is held on one wall, `None` where it is a shared row, with that
/// row.
///
/// # Errors
///
/// [`LoftError::SectionRim`] where the pick reads no row holding the
/// circle, decided off or in band; the certified setter's refusals, the
/// shared row's certificate's among them.
fn describe_section_rim<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    walls: [(topo::SurfaceKey, &Arc<NurbsSurface<T>>); 2],
    section: usize,
    band: Band,
    tol: Tol,
) -> Result<Junction<T>, LoftError> {
    let (declared, carrier, (t0, t1)) = scaffolded_rim(body, edge);
    let [(kb, below), (ka, above)] = walls;
    let line = |v: T| geom_brep::Pcurve::iso_row(v, (T::zero(), T::one()), (t0, t1));
    let alone = |image| EdgeDescriptionSpec::chart_image(kb, image).declared_by(declared);
    let (shared, alone) = match carrier {
        Curve3::Circle(..) => match geom_brep::pick_arc_rim(
            &carrier,
            (t0, t1 - t0),
            &Surface::Nurbs(Arc::clone(below)),
            band,
        ) {
            Ok(Some(image)) => (Err(OneWall::ArcRim), alone(image)),
            Ok(None) | Err(_) => return Err(LoftError::SectionRim { section }),
        },
        _ => {
            let shared = clear_across([below, above], geom_brep::ChartAxis::U)
                .map(|()| shared_row((kb, line(T::one())), (ka, line(T::zero()))));
            (shared, alone(line(T::one())))
        }
    };
    let held = state_junction(shared.clone(), alone, |description| {
        body.restate_stored_edge(edge, description, tol).map(drop)
    })?;
    Ok((held, shared))
}

/// What [`describe_section_rim`] did: why the rim is held on one wall, if
/// it is, and the row of both walls it is, or why it is none.
type Junction<T> = (Option<OneWall>, Result<EdgeDescriptionSpec<T>, OneWall>);

/// **A junction stated as the row of both walls it is, where its
/// certificate reads the walls' contact along it**, else as `alone`, its
/// image on one wall, with why ([`OneWall`]): `write` stores a
/// description on the edge. `shared` is the row of both, or why it is not
/// stated as one.
///
/// The shared row's certificate reads one contact class over the whole
/// row. A junction whose contact turns along it (a crease at one
/// section, smooth at the next), or whose class the reader does not
/// decide, has none, which is no defect of the junction, so it keeps
/// its one wall's image, which the fold reads through the faces' own
/// images. So does one whose copy on a wall the certificate has no
/// comparison for ([`OneWall::RowNotHeld`]). That is read off the knots and
/// weights and is no decision of a value. A copy decided off the edge, or
/// undecided on it, is the setter's finding. The class is decided on the value channel, so a dual or
/// symbolic build takes the same branch as its base. Any other refusal is
/// the setter's finding.
pub(crate) fn state_junction<T: Real>(
    shared: Result<EdgeDescriptionSpec<T>, OneWall>,
    alone: EdgeDescriptionSpec<T>,
    mut write: impl FnMut(EdgeDescriptionSpec<T>) -> Result<(), EulerOpError>,
) -> Result<Option<OneWall>, EulerOpError> {
    use geom_brep::CertifyError;
    let shared = match shared {
        Ok(shared) => shared,
        Err(why) => return write(alone).map(|()| Some(why)),
    };
    let error = match write(shared) {
        Ok(()) => return Ok(None),
        Err(error) => error,
    };
    let why = match &error {
        EulerOpError::DescriptionUncertified { error: cert, .. } => match cert {
            CertifyError::ContactTurns { .. } => OneWall::ContactTurns,
            CertifyError::NotTransverse { .. } => OneWall::NotTransverse,
            CertifyError::Row {
                refusal: geom_brep::RowRefusal::Image(None),
                ..
            } => OneWall::RowNotHeld,
            CertifyError::Escalated {
                check: geom_brep::CertCheck::Transversality,
                ..
            } => OneWall::ContactUndecided,
            _ => return Err(error),
        },
        _ => return Err(error),
    };
    write(alone).map(|()| Some(why))
}

/// **A junction stated as one row of both walls' charts** (D2's
/// structural selector): `image_a` on the wall `ka`, `image_b` on `kb`.
fn shared_row<T: Real>(
    (ka, image_a): (topo::SurfaceKey, geom_brep::Pcurve<T>),
    (kb, image_b): (topo::SurfaceKey, geom_brep::Pcurve<T>),
) -> EdgeDescriptionSpec<T> {
    let pair = geom_brep::SurfacePair::new(ka, kb);
    let Some(row) = geom_brep::SharedRow::new(pair, (ka, image_a), (kb, image_b)) else {
        unreachable!("a junction's images are rows of two walls' charts")
    };
    EdgeDescriptionSpec::Intersection {
        pair,
        selector: geom_brep::CurveSelector::Structural(geom_brep::Structural::SharedRow(row)),
    }
}

/// **A strut, stated as the column it is of both walls it parts**: the
/// column `u = 0` of the wall on `ka` that starts at its corner and the
/// last column of the wall `before`, on `kb`, that ends there, the
/// strut's carrier (`geom_brep::boundary_iso_u`) on `v ∈ [0, top]`, the
/// walls' whole chart ([`shared_row`]).
pub(crate) fn strut_row<T: Real>(
    ka: topo::SurfaceKey,
    (kb, before): (topo::SurfaceKey, &NurbsSurface<T>),
    top: T,
) -> EdgeDescriptionSpec<T> {
    let zero = T::zero();
    let column = |u: T| geom_brep::Pcurve::iso_column(u, (zero, top), (zero, top));
    shared_row(
        (ka, column(zero)),
        (kb, column(before.knot_values_u().domain().1)),
    )
}

/// **Whether neither of the two walls collapses a side their junction ends
/// on** (`across`, the sides it runs between), else why the junction is
/// held on one: a wall has no normal there for the contact reader to read.
///
/// That the junction is a row of both walls is by construction and is not
/// asked: the skin lays it as a side of each. What each wall's copy of it
/// comes to is the shared row's certificate's to compare, with the edge and
/// never with the other wall's.
pub(crate) fn clear_across<T: Real>(
    walls: [&NurbsSurface<T>; 2],
    across: geom_brep::ChartAxis,
) -> Result<(), OneWall> {
    let clear = |wall: &NurbsSurface<T>| {
        geom_brep::chart_singularity::collapsed_sides(wall)
            .iter()
            .all(|(side, _)| side.fixed != across)
    };
    if walls.into_iter().all(clear) {
        Ok(())
    } else {
        Err(OneWall::CollapsedSide)
    }
}

/// **A hinge's edge at rest**, between the two caps that hold it: the
/// description its wedge demands, as extrude's cap rims rest
/// (`swept::rest_by_wedge`). The wedge is the caps' dihedral about the
/// hinge, the angle the stack turns about it, so one in band is the
/// stack's step escalating ([`LoftError::StackingEscalated`]); the door
/// has read that step for every slab already, so no hinge built at rest
/// reaches it.
fn hinge_at_rest<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    band: Band,
    tol: Tol,
) -> Result<(), LoftError> {
    crate::swept::rest_by_wedge(body, edge, band, tol, |refusal| match refusal {
        geom_brep::WedgeRefusal::InBand(escalation) => LoftError::StackingEscalated {
            slab: 0,
            source: escalation.diag(),
        },
        geom_brep::WedgeRefusal::Mixed(mixed) => unreachable!(
            "a hinge is a line between two planes, whose dihedral is one at every station: {mixed}"
        ),
    })
}

/// An interior section's rim `edge` as the loft minted it, through the
/// scaffolding door: the sketch segment that declares it, its carrier and
/// its interval. Only the pass that describes the rim reads it.
fn scaffolded_rim<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
) -> (geom_brep::MappedCurve<T>, Curve3<T>, (T, T)) {
    let Some(curve) = body.edge(edge).and_then(topo::EdgeView::certified) else {
        unreachable!(
            "an interior section's rim {edge:?} is a certified edge the loft minted and still holds"
        )
    };
    let spec = curve.restated_spec();
    let EdgeDescriptionSpec::Scaffold(declared) = spec.description else {
        unreachable!(
            "an interior section's rim is minted through the scaffolding door, and only this \
             pass describes it"
        )
    };
    (
        declared,
        spec.carrier.curve().clone(),
        (spec.param_start, spec.param_end),
    )
}

/// The escalation of a wedge between two planes, whose dihedral is one at
/// every station, so its class is decided or in band.
fn in_band(refusal: geom_brep::WedgeRefusal) -> geom_brep::WedgeEscalation {
    match refusal {
        geom_brep::WedgeRefusal::InBand(escalation) => escalation,
        geom_brep::WedgeRefusal::Mixed(mixed) => unreachable!(
            "two planes meet along a line, and their dihedral is one at every station: {mixed}"
        ),
    }
}

/// **A rim between two planes at rest** (a plane wall and a cap, or two
/// slabs' plane walls), as its wedge demands
/// (`swept::rest_by_wedge`). `site` is the rim's loop, segment and section.
fn rim_at_rest<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    rim: EdgeKey,
    (loop_index, segment, section): (usize, usize, usize),
    band: Band,
    tol: Tol,
) -> Result<(), LoftError> {
    rest_by_wedge(body, rim, band, tol, |refusal| LoftError::SliverRim {
        loop_index,
        segment,
        section,
        escalation: in_band(refusal),
    })
}

/// **An interior section's line rim between a plane wall and a net**: the
/// row `v` of the net's chart, on the surface `key`, with the sketch
/// segment that declared it as its authority and its carrier kept
/// verbatim ([`describe_section_rim`], which says why the row is linear
/// in the line's parameter).
fn describe_line_rim_on<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    rim: EdgeKey,
    (key, v): (topo::SurfaceKey, T),
    tol: Tol,
) -> Result<(), LoftError> {
    let (declared, _, (t0, t1)) = scaffolded_rim(body, rim);
    let image = geom_brep::Pcurve::iso_row(v, (T::zero(), T::one()), (t0, t1));
    let description = EdgeDescriptionSpec::chart_image(key, image).declared_by(declared);
    body.restate_stored_edge(rim, description, tol)?;
    Ok(())
}

/// **A seam between a plane wall and a net**: the column the net ends on
/// (`end`, its last column, else its first), on the surface `key`. A
/// column that is one line, linear in `v`, keeps the line the strut was
/// minted as; any other is carried by itself.
fn describe_seam_on<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    strut: EdgeKey,
    (key, net, end): (topo::SurfaceKey, &NurbsSurface<T>, bool),
    tol: Tol,
) -> Result<(), LoftError> {
    let column = geom_brep::boundary_iso_u(net, end)
        .unwrap_or_else(|e| unreachable!("a column of a validated wall is a curve: {e}"));
    let domain = net.knot_values_u().domain();
    let u = if end { domain.1 } else { domain.0 };
    let (zero, one) = (T::zero(), T::one());
    let on = |t0: T, t1: T| EdgeDescriptionSpec::iso(key, u, zero, one, t0, t1);
    let line = matches!(column.point_weights(), Some([a, b]) if a == b);
    if line {
        let Some(curve) = body.edge(strut).and_then(topo::EdgeView::certified) else {
            unreachable!("the strut {strut:?} is a certified edge the loft minted and still holds")
        };
        let spec = curve.restated_spec();
        let description = on(spec.param_start, spec.param_end);
        body.restate_stored_edge(strut, description, tol)?;
    } else {
        body.set_edge_curve(
            strut,
            EdgeCurveSpec {
                description: on(zero, one),
                carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(column))),
                param_start: zero,
                param_end: one,
            },
            tol,
        )?;
    }
    Ok(())
}

/// The sections as the loft's match cuts them.
struct MatchedSections<T: Decide> {
    /// `[section][loop][segment]`, each stretch running from one strut to
    /// the next.
    stretches: Vec<Vec<Vec<RimPiece<T>>>>,
    struts: Struts<T>,
}

/// Assembles the loft BODY from its skinned geometry (module docs),
/// over sections the stacking door has already accepted.
///
/// # Errors
///
/// [`LoftError`] — every door named on the enum.
fn assemble<T: Decide + topo::AtRestPolicy>(
    places: &[SketchPlane<T>],
    walls: Vec<Vec<Vec<Arc<NurbsSurface<T>>>>>,
    MatchedSections { stretches, struts }: MatchedSections<T>,
    section_params: Vec<T>,
    door: &stacking::Pinned,
    form: WallForm,
    tol: Tol,
) -> Result<Assembled<T>, LoftError> {
    let band = Band::linear(tol).map_err(LoftError::Band)?;
    let (Some(place_bottom), Some(place_top)) = (places.first(), places.last()) else {
        unreachable!("`build` refuses fewer than two placements")
    };

    // ---- The walls: one per segment (the stretch between two of the
    // match's struts) per slab ([`body_walls`]), each
    // cut at its creases into one per sub-arc ([`sub_arc_walls`]). A
    // segment's slabs share its compatible strip's `u` knots, so they cut
    // alike. Pieces are numbered along each loop, every segment's
    // sub-arcs in turn; `owner[l][q]` is piece `q`'s (segment, sub-arc).
    // Slab boundary `b ∈ 0 ..= slabs` sits at section `at(b)`. ----
    let k = stretches.len();
    let segment_walls = walls;
    let mut walls: Vec<Vec<Vec<Arc<NurbsSurface<T>>>>> = Vec::with_capacity(segment_walls.len());
    let mut owner: Vec<Vec<(usize, usize)>> = Vec::with_capacity(segment_walls.len());
    let mut cuts: Vec<Vec<Vec<f64>>> = Vec::with_capacity(segment_walls.len());
    for lp in &segment_walls {
        let (mut w_l, mut o_l, mut c_l) = (Vec::new(), Vec::new(), Vec::new());
        for (j, slabs_of) in lp.iter().enumerate() {
            let cut: Vec<_> = slabs_of.iter().map(sub_arc_walls).collect();
            let (first, c) = &cut[0];
            if let Some((_, other)) = cut.iter().find(|(_, cs)| cs != c) {
                unreachable!(
                    "the slabs of loop {}'s wall {j} share its strip's `u` knots, and cut at \
                     {c:?} and {other:?}",
                    walls.len()
                )
            }
            for q in 0..first.len() {
                w_l.push(cut.iter().map(|(subs, _)| Arc::clone(&subs[q])).collect());
                o_l.push((j, q));
            }
            c_l.push(c.clone());
        }
        walls.push(w_l);
        owner.push(o_l);
        cuts.push(c_l);
    }
    let slabs = walls.first().and_then(|lp| lp.first()).map_or(1, Vec::len);
    let at = |b: usize| if slabs == 1 { b * (k - 1) } else { b };
    // The door's classes over each body slab's sections: a wall through
    // every section is one slab over all of them, where the door has
    // refused a corner or segment pinned in some and not others.
    let over = |s: usize| if slabs == 1 { 0..k - 1 } else { s..s + 1 };
    // The door classes the profile's corners, segments and sub-arc
    // joints. A piece is its segment's: held flat where its segment is,
    // and its start pinned where that is its segment's corner or a joint
    // the door pinned, a corner of the two walls the joint parts.
    let flat = |li: usize, q: usize, s: usize| {
        let (j, _) = owner[li][q];
        door.flat_through(li, j, over(s))
    };
    let pinned_at = |li: usize, q: usize, s: usize| match owner[li][q] {
        (j, 0) => door.at_through(li, j, over(s)),
        (j, sub) => door.joint_through(li, j, sub - 1, over(s)),
    };

    // A piece has a corner for its rim where its wall has. The piece that
    // starts the side leaving a vertex names it: piece `q` its own start,
    // and where its wall comes to a corner, the first piece of the wall
    // that leaves there.
    let is_corner =
        |li: usize, section: usize, q: usize| struts.round(li, section).is_corner(owner[li][q].0);
    let names_vertex = |li: usize, section: usize, q: usize| {
        if !is_corner(li, section, q) {
            return q;
        }
        let leaving = struts.round(li, section).leaving(owner[li][q].0);
        owner[li]
            .iter()
            .position(|&(wall, _)| wall == leaving)
            .unwrap_or_else(|| unreachable!("every wall has a first piece"))
    };

    // A wall that both of a slab's sections give a corner is nothing
    // there: its two struts are one edge, the later one's.
    let void =
        |li: usize, q: usize, s: usize| is_corner(li, at(s), q) && is_corner(li, at(s + 1), q);

    // ---- Traversals and world points, per section, per loop, per
    // piece ([`segment_pieces`]). ----
    if places.len() < 2
        || places.len() != k
        || stretches.iter().any(|ls| {
            ls.len() != cuts.len() || ls.iter().zip(&cuts).any(|(lp, c)| lp.len() != c.len())
        })
        || walls.iter().flatten().any(|w| w.len() != slabs)
    {
        unreachable!(
            "the walls are skinned from these {k} sections' own stretches, one placement each, \
             and disagree with them over {} placements and {slabs} slabs",
            places.len()
        )
    }
    let rims_at: Vec<Vec<Vec<RimPiece<T>>>> = stretches
        .iter()
        .map(|ls| {
            ls.iter()
                .zip(&cuts)
                .map(|(lp, cuts)| {
                    lp.iter()
                        .zip(cuts)
                        .map(|(rim, c)| match rim {
                            RimPiece::Side(seg) => segment_pieces(*seg, c)
                                .into_iter()
                                .map(RimPiece::Side)
                                .collect(),
                            RimPiece::Corner(_) => vec![*rim; c.len() + 1],
                        })
                        .collect::<Vec<Vec<_>>>()
                        .concat()
                })
                .collect()
        })
        .collect();
    let q_at: Vec<Vec<Vec<Point3<T>>>> = rims_at
        .iter()
        .zip(places)
        .map(|(ls, p)| {
            let place = p.placement();
            ls.iter()
                .map(|rims| rims.iter().map(|r| world(&place, r.start())).collect())
                .collect()
        })
        .collect();
    // The bottom section's own outline: its sides, and the point each
    // starts at.
    let bloops: Vec<Vec<SweptSeg<T>>> = rims_at[0]
        .iter()
        .map(|rims| rims.iter().filter_map(RimPiece::side).copied().collect())
        .collect();
    let bq: Vec<Vec<Point3<T>>> = rims_at[0]
        .iter()
        .zip(&q_at[0])
        .map(|(rims, qs)| {
            rims.iter()
                .zip(qs)
                .filter_map(|(r, q)| r.side().map(|_| *q))
                .collect()
        })
        .collect();
    // Each wall's kind, off the pieces it joins ([`wall_kind`]): the plane
    // it is, or `None` where it stays its net. A slab that holds the
    // segment flat has no wall.
    let mut kinds = walls
        .iter()
        .enumerate()
        .map(|(li, lp)| {
            let kind = |q: usize, s: usize| {
                if form != WallForm::Kind || flat(li, q, s) {
                    return Ok(None);
                }
                let pieces: Vec<_> = (at(s)..=at(s + 1))
                    .map(|i| {
                        let rim = &rims_at[i][li][q];
                        wall_kind::SectionPiece {
                            rim,
                            ends: [q_at[i][li][q], q_at[i][li][(q + 1) % lp.len()]],
                            run: match rim.side().map(|seg| seg.kind.get()) {
                                Some(SweptKind::Line { stride }) => Some(
                                    Placing::from(places[i].frame()).direction(stride.director()),
                                ),
                                Some(SweptKind::Arc { .. }) | None => None,
                            },
                        }
                    })
                    .collect();
                wall_kind::wall_kind(&pieces, &lp[q][s], band).map_err(
                    |wall_kind::KindOpen(source)| LoftError::WallKindUndecided {
                        loop_index: li,
                        segment: q,
                        slab: s,
                        source,
                    },
                )
            };
            (0..lp.len())
                .map(|q| (0..slabs).map(|s| kind(q, s)).collect())
                .collect()
        })
        .collect::<Result<Vec<Vec<Vec<Option<Surface<T>>>>>, LoftError>>()?;
    for (li, (kinds, nets)) in kinds.iter_mut().zip(&walls).enumerate() {
        wall_kind::share_planes(kinds, nets, band).map_err(
            |((segment, slab), wall_kind::KindOpen(source))| LoftError::WallKindUndecided {
                loop_index: li,
                segment,
                slab,
                source,
            },
        )?;
    }
    let planar = |li: usize, q: usize, s: usize| kinds[li][q][s].is_some();
    let wall_surface = |li: usize, j: usize, s: usize| FaceSurface::New {
        surface: kinds[li][j][s]
            .clone()
            .unwrap_or_else(|| Surface::Nurbs(Arc::clone(&walls[li][j][s]))),
        // The skinned chart's normal points out of the material
        // (module docs), and a wall's plane takes the same normal.
        sense: geom_brep::FaceSense::ALONG,
    };

    // ---- Phases 1–2: the bottom lamina and its hole rings, extrude's
    // (`swept::lay_lamina`): the seed face's chain is minted at the
    // BOTTOM vertices and survives as the TOP cap after the sweep; the
    // mef'd close face is the bottom cap, its loop reversed so the
    // outward normal opposes stacking. Every loop is cut into two
    // segments or more (module docs), so none is swept whole. ----
    // One surgery scope for the whole assembly: the tier-1
    // postcondition is this door's, paid once over the finished body
    // (`topo::surgery`), and the tier-2 check below subsumes it.
    let mut built = Body::<T>::new();
    let mut body = built.begin_surgery();
    let bottom_cap = FaceSurface::New {
        surface: cap_plane(place_bottom.frame(), false, CapEnd::Start),
        sense: geom_brep::FaceSense::ALONG,
    };
    let lamina_loops: Vec<&[SweptSeg<T>]> = bloops.iter().map(|segs| &segs[..]).collect();
    let lamina = crate::swept::lay_lamina(
        &mut body,
        places[0].frame(),
        &lamina_loops,
        &bq,
        |li| unreachable!("loop {li} is cut at its sub-arc joints, so it has two segments"),
        bottom_cap,
        |_, li, _, _| -> Result<(crate::swept::FullTurn, ()), LoftError> {
            unreachable!("loop {li} is cut at its sub-arc joints, so it has two segments")
        },
        tol,
    )?;
    let (seed, bottom_face, bases) = (lamina.seed, lamina.start_face, lamina.hes);
    let top_face = seed.face;

    // ---- Phases 3–4: per loop, slab after slab, sweep struts and
    // close the walls. A slab's far rims stay in the seed face as
    // the next slab's base; the last slab's are the top cap's. Struts
    // are SCAFFOLDING lines here (mev_line) and upgrade to the seam
    // class in phase 6, once their walls' keys exist. ----
    let mut side_faces: Vec<Vec<Vec<Option<FaceKey>>>> = Vec::with_capacity(bloops.len());
    let mut seam_edges: Vec<Vec<Vec<Seam>>> = Vec::with_capacity(bloops.len());
    // Each interior section's rims, with the loop, segment and slab of
    // the wall below them.
    let mut interior_rims: Vec<(EdgeKey, usize, usize, usize)> = Vec::new();
    // Each piece's start vertex on each section slabs meet at,
    // `[loop][piece]` ([`Lofted::section_vertices`]).
    let mut starts: Vec<Vec<Vec<Option<VertexKey>>>> = Vec::with_capacity(bloops.len());
    let mut one_wall_junctions: Vec<(EdgeKey, OneWall)> = Vec::new();
    // Each piece's rim on each section slabs meet at, `[loop][piece]`.
    let mut rims: Vec<Vec<Vec<Option<EdgeKey>>>> = Vec::with_capacity(bases.len());
    for (li, base) in bases.iter().enumerate() {
        let n = walls[li].len();
        // The seed face's half along each piece's rim; `None` where the
        // section gives it a corner, which has none.
        let mut sides = base.iter().copied();
        let mut base: Vec<Option<topo::HalfEdgeKey>> = (0..n)
            .map(|q| (!is_corner(li, 0, q)).then(|| sides.next()).flatten())
            .collect();
        let edges_of = |body: &Body<T>, halves: &[Option<topo::HalfEdgeKey>]| -> Vec<_> {
            let edge = |he| body.get_half_edge(he).map(|h| h.edge);
            halves.iter().map(|he| he.and_then(edge)).collect()
        };
        let mut at_section = vec![edges_of(&body, &base)];
        let mut faces: Vec<Vec<Option<FaceKey>>> = vec![Vec::with_capacity(slabs); n];
        let mut seams: Vec<Vec<Seam>> = vec![Vec::with_capacity(slabs); n];
        let mut at_start: Vec<Vec<Option<VertexKey>>> = vec![vec![None; slabs + 1]; n];
        let mut vertices = lamina.verts[li].iter().copied();
        for j in 0..n {
            if base[j].is_some() {
                at_start[j][0] = vertices.next();
            }
        }
        for s in 0..slabs {
            let far = &rims_at[at(s + 1)][li];
            let vertex_of = |b| (0..n).map(|q| names_vertex(li, at(b), q)).collect();
            let (near_vertex, far_vertex): (Vec<usize>, Vec<usize>) =
                (vertex_of(s), vertex_of(s + 1));
            let far_q = &q_at[at(s + 1)][li];
            // By far vertex (named by its last strut), the seed face's
            // half that leaves it, moved on as each wall's far rim takes
            // its place. A corner the door pinned in this slab is one
            // vertex in both sections and gets no strut, so the half is
            // its rim's.
            let mut top: Vec<Option<topo::HalfEdgeKey>> = (0..n)
                .map(|j| base[j].filter(|_| pinned_at(li, j, s)))
                .collect();
            // Each strut's half that leaves its near vertex.
            let mut leaving: Vec<Option<topo::HalfEdgeKey>> = vec![None; n];
            let live = |half: Option<topo::HalfEdgeKey>, what: &str| {
                half.unwrap_or_else(|| {
                    unreachable!("{what}: a section's vertex is named by the side that leaves it")
                })
            };
            let mut slab_faces: Vec<Option<FaceKey>> = vec![None; n];
            // A wall that is nothing here ends where it starts, and so do the
            // seams at its start and at its joints: on the edge of the next
            // strut that starts a wall.
            let mut slab_seams: Vec<Seam> = (0..n)
                .map(|j| {
                    if !void(li, j, s) {
                        return Seam::Pinned;
                    }
                    let next = (1..n)
                        .map(|step| (j + step) % n)
                        .find(|&q| !void(li, q, s))
                        .unwrap_or_else(|| unreachable!("a loop has a wall in every slab"));
                    Seam::Shared(owner[li][next].0)
                })
                .collect();
            // Vertex by vertex of the far section, each vertex's struts
            // from its last: the last lays the vertex, and each earlier
            // one runs to it and closes the wall between the two, whose
            // rim there is the corner. A strut goes into the fan at its
            // near vertex before whatever leaves there next: the vertex's
            // next strut laid, else the side.
            let order = (0..n).filter(|&j| far_vertex[j] == j).flat_map(|last| {
                let far_vertex = &far_vertex;
                (0..n)
                    .map(move |step| (last + n - step) % n)
                    .take_while(move |&j| far_vertex[j] == last)
            });
            for j in order {
                if pinned_at(li, j, s) || void(li, j, s) {
                    continue;
                }
                let ahead =
                    (1..=(near_vertex[j] + n - j) % n).find_map(|step| leaving[(j + step) % n]);
                let from = live(ahead.or(base[near_vertex[j]]), "a strut's near end");
                let strut = if far_vertex[j] == j {
                    let m = body.mev_line(
                        MevSite::Fan {
                            he1: from,
                            he2: from,
                        },
                        far_q[j],
                        tol,
                    )?;
                    at_start[j][s + 1] = Some(m.vertex);
                    top[j] = Some(m.he_minus);
                    (m.edge, m.he_plus)
                } else {
                    let mef = body.mef(
                        MefSite::Chords {
                            he1: from,
                            he2: live(top[far_vertex[j]], "a strut's shared far end"),
                        },
                        EdgeCurveSpec::line_between(q_at[at(s)][li][j], far_q[j]),
                        wall_surface(li, j, s),
                        tol,
                    )?;
                    slab_faces[j] = Some(mef.face);
                    (mef.edge, mef.he_plus)
                };
                slab_seams[j] = Seam::Edge(EdgeRun::whole(strut.0));
                leaving[j] = Some(strut.1);
            }
            for j in 0..n {
                // A segment pinned at both ends and the same curve in
                // both sections is the edge both hold: no wall, and its
                // rim stays the next slab's base.
                if flat(li, j, s) {
                    continue;
                }
                let RimPiece::Side(far_side) = &far[j] else {
                    base[j] = None;
                    continue;
                };
                let mef = body.mef(
                    MefSite::Chords {
                        he1: live(top[j], "a far rim's start"),
                        he2: live(top[far_vertex[(j + 1) % n]], "a far rim's end"),
                    },
                    placed_segment_spec(far_side, places[at(s + 1)].frame(), far_q[j], tol),
                    wall_surface(li, j, s),
                    tol,
                )?;
                slab_faces[j] = Some(mef.face);
                // The far rim's plus half stays in the seed face, from
                // the top of corner `j`: the next slab's base.
                base[j] = Some(mef.he_plus);
                top[j] = Some(mef.he_plus);
                // A rim every slab above holds flat is the top cap's,
                // which states it at rest; any other far rim below the top
                // is an interior section's.
                if !(s + 1..slabs).all(|t| flat(li, j, t)) {
                    interior_rims.push((mef.edge, li, j, s));
                }
            }
            for (j, (face, seam)) in slab_faces.into_iter().zip(slab_seams).enumerate() {
                faces[j].push(face);
                seams[j].push(seam);
            }
            at_section.push(edges_of(&body, &base));
        }
        side_faces.push(faces);
        seam_edges.push(seams);
        rims.push(
            (0..n)
                .map(|q| at_section.iter().map(|edges| edges[q]).collect())
                .collect(),
        );
        starts.push(at_start);
    }

    // ---- Phase 5: the swept seed face survives as the top cap. ----
    body.set_face_surface(
        top_face,
        FaceSurface::New {
            surface: cap_plane(place_top.frame(), false, CapEnd::End),
            sense: geom_brep::FaceSense::ALONG,
        },
    )?;

    // Both cap planes exist now, so both rims come to rest and stop leaning
    // on the scaffolding door they were minted through (D3's transience
    // fence): each edge once, those between two planes as their wedge
    // demands and the rest in the cap's chart.
    // A segment held flat through every slab is a hinge: the edge both
    // caps hold, between two planes, so it rests as their wedge demands.
    for (li, base) in bases.iter().enumerate() {
        let pieces = (0..owner[li].len()).filter(|&q| !is_corner(li, 0, q));
        for (j, &he) in pieces.zip(base) {
            if (0..slabs).all(|s| flat(li, j, s)) {
                let Some(edge) = body.get_half_edge(he).map(|h| h.edge) else {
                    unreachable!("a cap rim's half-edge is live until the assembly ends")
                };
                hinge_at_rest(&mut body, edge, band, tol)?;
            }
        }
    }
    // ---- Every edge a wall shares, stated at rest, with what the
    // walls' turns are read off afterwards ([`turning::Stated`]). A cap's
    // rim with a plane wall lies between two planes, whose dihedral is one
    // all along it, so it rests as extrude's cap rims do and cannot turn. ----
    let mut stated: Vec<turning::Stated<T>> = Vec::new();
    for (li, pieces) in rims.iter().enumerate() {
        for (q, at_section) in pieces.iter().enumerate() {
            let walled = |s: &usize| side_faces[li][q][*s].is_some();
            let ends = [
                (0, 0, (0..slabs).find(walled)),
                (slabs, k - 1, (0..slabs).rev().find(walled)),
            ];
            for (b, section, wall) in ends {
                // A hinge is the two caps' edge, which no wall shares.
                let (Some(edge), Some(s)) = (at_section[b], wall) else {
                    continue;
                };
                if planar(li, q, s) {
                    rim_at_rest(&mut body, edge, (li, owner[li][q].0, section), band, tol)?;
                    continue;
                }
                stated.push(turning::Stated {
                    edge,
                    place: turning::Place {
                        slab: b.saturating_sub(1),
                        loop_index: li,
                        at: WallsMeet::Cap {
                            section,
                            wall: owner[li][q].0,
                        },
                    },
                    row: None,
                });
            }
        }
    }

    // What still leans on the door lies beside a net, on its cap's chart.
    describe_face_rim_at_rest(&mut body, bottom_face, tol)?;
    describe_face_rim_at_rest(&mut body, top_face, tol)?;

    // ---- Phase 6: strut upgrades to the seam class — the wall keys
    // now exist, so each strut re-describes as the column its two walls
    // share through the certified setter (D9 — loops in canonical
    // order, vertices in swept order, slabs in stacking order) — and
    // each interior section's rims as the row of the walls below and
    // above them. ----
    for (li, seams) in seam_edges.iter().enumerate() {
        let n = seams.len();
        for j in 0..n {
            for s in 0..slabs {
                let Some(strut) = seams[j][s].own().map(EdgeRun::first) else {
                    continue;
                };
                let Some(wall) = side_faces[li][j][s] else {
                    unreachable!(
                        "a corner with a strut is not pinned, so the segment it starts has a wall"
                    )
                };
                let prev = (1..n)
                    .map(|back| (j + n - back) % n)
                    .find(|&q| !void(li, q, s))
                    .unwrap_or_else(|| unreachable!("a loop has two walls or more in a slab"));
                let Some(before) = side_faces[li][prev][s] else {
                    unreachable!(
                        "a corner with a strut is not pinned, so the segment that ends there has \
                         a wall"
                    )
                };
                let beside = match (planar(li, prev, s), planar(li, j, s)) {
                    (true, true) => {
                        // Two planes: the seam is the line they cross
                        // along, or lies in the one plane they are.
                        let (segment, sub_arc) = owner[li][j];
                        rest_by_wedge(&mut body, strut, band, tol, |refusal| {
                            LoftError::SliverSeam {
                                loop_index: li,
                                segment,
                                sub_arc,
                                slab: s,
                                escalation: in_band(refusal),
                            }
                        })?;
                        continue;
                    }
                    (true, false) => Some((wall, j, false)),
                    (false, true) => Some((before, prev, true)),
                    (false, false) => None,
                };
                let place = turning::Place {
                    slab: s,
                    loop_index: li,
                    at: match owner[li][j] {
                        (strut, 0) => WallsMeet::Strut { strut },
                        (wall, sub) => WallsMeet::Joint {
                            wall,
                            joint: sub - 1,
                        },
                    },
                };
                if let Some((net_face, q, end)) = beside {
                    let net_key = face_surface_key(&body, net_face);
                    describe_seam_on(&mut body, strut, (net_key, &walls[li][q][s], end), tol)?;
                    one_wall_junctions.push((strut, OneWall::BesidePlane));
                    stated.push(turning::Stated {
                        edge: strut,
                        place,
                        row: None,
                    });
                    continue;
                }
                let carrier = geom_brep::boundary_iso_u(walls[li][j][s].as_ref(), false)
                    .unwrap_or_else(|e| {
                        unreachable!("the first column of a validated wall is a curve: {e}")
                    });
                let wall_key = face_surface_key(&body, wall);
                let shared = clear_across(
                    [&walls[li][j][s], &walls[li][prev][s]],
                    geom_brep::ChartAxis::V,
                )
                .map(|()| {
                    strut_row(
                        wall_key,
                        (face_surface_key(&body, before), &walls[li][prev][s]),
                        T::one(),
                    )
                });
                let alone = EdgeDescriptionSpec::iso(
                    wall_key,
                    T::zero(),
                    T::zero(),
                    T::one(),
                    T::zero(),
                    T::one(),
                );
                let carrier = Curve3::Nurbs(Arc::new(carrier));
                let held = state_junction(shared.clone(), alone, |description| {
                    body.set_edge_curve(
                        strut,
                        EdgeCurveSpec {
                            description,
                            carrier: geom_brep::StatedCurve::new(carrier.clone()),
                            param_start: T::zero(),
                            param_end: T::one(),
                        },
                        tol,
                    )
                    .map(drop)
                })?;
                one_wall_junctions.extend(held.map(|why| (strut, why)));
                if turning::one_class::<T>(held) {
                    continue;
                }
                stated.push(turning::Stated {
                    edge: strut,
                    place,
                    row: shared.ok(),
                });
            }
        }
    }
    for &(rim, li, j, s) in &interior_rims {
        let Some(below) = side_faces[li][j][s] else {
            unreachable!("an interior section's rim is laid by the mef of the wall below it")
        };
        // The slabs between hold the segment flat, so the rim stays their
        // base: the wall across it is the first one above.
        let Some((above, t)) = (s + 1..slabs).find_map(|t| side_faces[li][j][t].map(|f| (f, t)))
        else {
            unreachable!("an interior section's rim has a wall above it, else it is a cap's")
        };
        if !topo::edge_faces(&body, rim).contains(&above) {
            unreachable!(
                "an interior section's rim {rim:?} is the base the first wall above it was \
                 closed on"
            )
        }
        let (kb, ka) = (
            face_surface_key(&body, below),
            face_surface_key(&body, above),
        );
        let beside = match (planar(li, j, s), planar(li, j, t)) {
            (true, true) => {
                let site = (li, owner[li][j].0, at(s + 1));
                rim_at_rest(&mut body, rim, site, band, tol)?;
                continue;
            }
            (true, false) => Some((ka, T::zero())),
            (false, true) => Some((kb, T::one())),
            (false, false) => None,
        };
        let (held, shared) = if let Some(row) = beside {
            describe_line_rim_on(&mut body, rim, row, tol)?;
            (Some(OneWall::BesidePlane), Err(OneWall::BesidePlane))
        } else {
            describe_section_rim(
                &mut body,
                rim,
                [(kb, &walls[li][j][s]), (ka, &walls[li][j][t])],
                at(s + 1),
                band,
                tol,
            )?
        };
        let place = turning::Place {
            slab: s,
            loop_index: li,
            at: WallsMeet::Section {
                section: at(s + 1),
                wall: owner[li][j].0,
            },
        };
        one_wall_junctions.extend(held.map(|why| (rim, why)));
        if turning::one_class::<T>(held) {
            continue;
        }
        stated.push(turning::Stated {
            edge: rim,
            place,
            row: shared.ok(),
        });
    }
    body.close_already_checked();

    // ---- The keys by segment: pieces regrouped under the canonical
    // segment they cut. A segment's first piece starts at its profile
    // vertex, whose strut is a seam; the struts at its later pieces are
    // its sub-arc joints. ----
    let mut by_segment: Vec<Vec<Vec<Vec<Option<FaceKey>>>>> = Vec::with_capacity(owner.len());
    let mut vertex_seams: Vec<Vec<Vec<Seam>>> = Vec::with_capacity(owner.len());
    let mut joint_edges: Vec<Vec<Vec<Vec<Seam>>>> = Vec::with_capacity(owner.len());
    let mut rim_edges: Vec<Vec<Vec<Vec<Option<EdgeRun>>>>> = Vec::with_capacity(owner.len());
    let mut section_vertices: Vec<Vec<Vec<Vec<Option<VertexKey>>>>> =
        Vec::with_capacity(owner.len());
    for (li, pieces) in owner.iter().enumerate() {
        let segments = cuts[li].len();
        let (mut faces, mut seams, mut joints, mut sides) = (
            vec![Vec::new(); segments],
            Vec::with_capacity(segments),
            vec![Vec::new(); segments],
            vec![Vec::new(); segments],
        );
        let mut starts_l = vec![Vec::new(); segments];
        let whole = |edges: &[Option<EdgeKey>]| -> Vec<Option<EdgeRun>> {
            edges.iter().map(|e| e.map(EdgeRun::whole)).collect()
        };
        for (q, &(j, sub)) in pieces.iter().enumerate() {
            faces[j].push(side_faces[li][q].clone());
            sides[j].push(whole(&rims[li][q]));
            starts_l[j].push(starts[li][q].clone());
            if sub == 0 {
                seams.push(seam_edges[li][q].clone());
            } else {
                joints[j].push(seam_edges[li][q].clone());
            }
        }
        by_segment.push(faces);
        vertex_seams.push(seams);
        joint_edges.push(joints);
        rim_edges.push(sides);
        section_vertices.push(starts_l);
    }

    let lofted = Lofted {
        body: built,
        solid: seed.solid,
        shell: seed.shell,
        top: top_face,
        bottom: bottom_face,
        side_faces: by_segment,
        seam_edges: vertex_seams,
        joint_edges,
        rim_edges,
        section_vertices,
        one_wall_junctions,
        closing_merge: None,
        section_params,
        struts,
    };
    Ok(Assembled {
        lofted,
        stated,
        stretches,
        slabs,
        planar: kinds.iter().flatten().flatten().any(Option::is_some),
    })
}

/// **A loft with a plane wall ends with the merge** (`docs/DESIGN.md`,
/// maximal faces: every door that can leave a pair the merge would glue
/// ends with it, reported). Walls of one plane that meet, slab on slab or
/// side by side, are one face, and the seams of slabs on one line one
/// edge. The loft decides neither: it is the merge's one reading of a
/// pair. Where the merge acted it is reported
/// ([`Lofted::closing_merge`]), and every key is read through its lineage
/// onto the cell that holds it now.
///
/// # Errors
///
/// [`LoftError::MergeUndecided`], where the merge's refusal reads the
/// loft's geometry ([`crate::swept::merge_reads`]).
///
/// # Panics
///
/// On a refusal of the merge that reads no geometry, a kernel defect: the
/// loft's body is tier-2 valid, and its plane walls are simple regions.
fn closing_merge<T: Decide + topo::AtRestPolicy>(
    lofted: Lofted<T, Body<T>>,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    use topo::Cell;
    let Lofted {
        mut body,
        solid,
        shell,
        top,
        bottom,
        side_faces,
        seam_edges,
        joint_edges,
        rim_edges,
        section_vertices,
        one_wall_junctions,
        closing_merge: _,
        section_params,
        struts,
    } = lofted;
    let site = |face: FaceKey| {
        let caps = [(bottom, 0), (top, section_params.len() - 1)];
        let cap = caps.into_iter().find(|&(cap, _)| cap == face);
        cap.map(|(_, section)| MergeSite::Cap { section })
            .or_else(|| {
                side_faces.iter().enumerate().find_map(|(loop_index, lp)| {
                    lp.iter().enumerate().find_map(|(segment, pieces)| {
                        let mut slabs = pieces.iter().flat_map(|slabs| slabs.iter().enumerate());
                        let (slab, _) = slabs.find(|&(_, &wall)| wall == Some(face))?;
                        Some(MergeSite::Wall {
                            loop_index,
                            segment,
                            slab,
                        })
                    })
                })
            })
    };
    let outcome = body
        .merge_coplanar_faces(tol)
        .map_err(|refusal| match refusal {
            refusal if crate::swept::merge_reads(&refusal) => LoftError::MergeUndecided {
                site: refusal.face().and_then(site),
                refusal: Box::new(refusal),
            },
            refusal => unreachable!(
                "a loft's closing merge refuses a tier-2-valid loft whose plane walls are simple \
                 regions: {refusal:?}"
            ),
        })?;
    let lineage = outcome.lineage();
    let one = |cell: Cell| match lineage.images(cell)[..] {
        [image] => image,
        ref images => unreachable!("the merge holds {cell:?} in one cell, not {images:?}"),
    };
    let face = |f: FaceKey| match one(Cell::Face(f)) {
        Cell::Face(kept) => kept,
        image => unreachable!("the merge holds face {f:?} in a face, not {image:?}"),
    };
    let edge = |e: EdgeKey| match one(Cell::Edge(e)) {
        Cell::Edge(kept) => Some(kept),
        Cell::Face(_) => None,
        Cell::Vertex(_) => unreachable!("the merge holds edge {e:?} in an edge or a face"),
    };
    let vertex = |v: VertexKey| match one(Cell::Vertex(v)) {
        Cell::Vertex(kept) => Some(kept),
        Cell::Edge(_) | Cell::Face(_) => None,
    };
    // An edge parted where its walls turn lies beside a net and ends at the
    // turn, where its two faces lie flat, so no face takes it in and no join
    // runs on through the turn: it stands as it is.
    let run = |run: EdgeRun| {
        if run.is_parted() {
            if run.pieces().any(|piece| edge(piece) != Some(piece)) {
                unreachable!("the merge holds every piece of an edge its walls' turns part")
            }
            return Some(run);
        }
        edge(run.first()).map(EdgeRun::whole)
    };
    let seam = |seam: Seam| match seam {
        Seam::Edge(own) => run(own).map_or(Seam::Merged, Seam::Edge),
        Seam::Shared(_) | Seam::Pinned | Seam::Merged => seam,
    };
    Ok(Lofted {
        body,
        solid,
        shell,
        top: face(top),
        bottom: face(bottom),
        side_faces: each_slab(side_faces, |f| f.map(face)),
        seam_edges: seam_edges
            .into_iter()
            .map(|lp| {
                lp.into_iter()
                    .map(|slabs| slabs.into_iter().map(seam).collect())
                    .collect()
            })
            .collect(),
        joint_edges: each_slab(joint_edges, seam),
        rim_edges: each_slab(rim_edges, |rim| rim.and_then(run)),
        section_vertices: each_slab(section_vertices, |v| v.and_then(vertex)),
        // A junction beside a net stands: the merge glues planes, so no
        // face takes it in. Nor does a join run two into one, since where
        // two meet, the nets beside them meet in a rim that ends there.
        one_wall_junctions: one_wall_junctions.into_iter().fold(
            Vec::new(),
            |mut held, (e, why)| {
                if let Some(e) = edge(e) {
                    if held.iter().any(|&(had, _)| had == e) {
                        unreachable!("two junctions beside a net are one edge, {e:?}")
                    }
                    held.push((e, why));
                }
                held
            },
        ),
        closing_merge: (!outcome.groups.is_empty() || !outcome.joins.is_empty())
            .then(|| Box::new(outcome)),
        section_params,
        struts,
    })
}

/// Every entry of a `[loop][segment][piece][slab or section]` map, read
/// through `onto`.
#[allow(clippy::type_complexity)]
fn each_slab<K>(map: Vec<Vec<Vec<Vec<K>>>>, onto: impl Fn(K) -> K + Copy) -> Vec<Vec<Vec<Vec<K>>>> {
    let pieces = |of: Vec<Vec<K>>| {
        of.into_iter()
            .map(|by| by.into_iter().map(onto).collect())
            .collect()
    };
    map.into_iter()
        .map(|lp| lp.into_iter().map(pieces).collect())
        .collect()
}

/// **The loft body** (M6-PLAN unit 3, spec §1): skins
/// [`loft_geometry`](crate::loft_geometry) and assembles the closed solid around it.
///
/// `sections[i][l][j]` is section `i`, loop `l`, segment `j` in sketch
/// coordinates; `places[i]` its placement, rigid and right-handed by
/// its type ([`SketchPlane`] is a [`geom_core::RigidMotion`], so a
/// mirrored frame refuses where it is minted); `v_degree` the
/// skinning degree in the section direction, all in `T`. The body is
/// computed in `T`; where its structure is decided depends on the
/// scalar (module docs, "Scalar posture").
///
/// # Correspondence
///
/// `matching` says which point of one section joins which point of the
/// next ([`LoftMatch`]); no section holds that, so none is assumed. Each
/// strut it gives is a seam, and one wall runs from each strut to the
/// next. Its indices are the canonical loops'
/// ([`profile::ValidatedLoop`]), which keep each loop's AUTHORED start
/// ([`profile::Profile::validate`] normalizes only the traversal sense).
///
/// So matched in order, **a section rotated relative to its neighbour
/// rolls the body by the angle you authored**: the turning-orientation
/// suite's authored-roll row lofts a square onto the same square rotated
/// by `theta` about its own centre, each written from the image of the
/// other's start, and the body rolls by `theta`.
///
/// The sections sit at [`crate::loft_parameters`]' v-parameters, a
/// function of the section set: a section spelled from a different
/// starting vertex, or rolled about its own normal by one of its own
/// symmetries, builds the same body.
///
/// `places[i]` is the caller's. For the planes normal to a path at
/// uniform shares of its parameter, [`crate::sweep_places`] carries a
/// start frame along it, and a different roll is a rotation composed
/// about the tangent onto each.
///
/// # Errors
///
/// [`LoftError`] — every door named on the enum.
///
/// # Panics
///
/// On a kernel bug: an edge the operation stored whose own span or
/// winding reads certainly refused at the run's band where it is
/// re-described ([`topo::Body::restate_stored_edge`]).
pub fn loft_body<T: Decide + topo::AtRestPolicy>(
    sections: &[Section<impl SectionLoop<T>>],
    places: &[SketchPlane<T>],
    matching: &LoftMatch<T>,
    v_degree: usize,
    tol: Tol,
) -> Result<Lofted<T>, LoftError> {
    loft_body_construction(sections, places, matching, v_degree, tol)?.leaf(tol)
}

/// **[`loft_body`] before its finish**: the built body in construction
/// state, every key kept. The one door this crate's suites reach the
/// walls through where the body is not finished at its scalar (an
/// enclosure scalar whose certificate does not run on these walls).
pub(crate) fn loft_body_construction<T: Decide + topo::AtRestPolicy>(
    sections: &[Section<impl SectionLoop<T>>],
    places: &[SketchPlane<T>],
    matching: &LoftMatch<T>,
    v_degree: usize,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    loft_in_form(sections, places, matching, v_degree, WallForm::Kind, tol)
}

/// **[`loft_body_construction`] with every wall stored as its net**, a
/// flat one too ([`WallForm::Net`]).
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn loft_body_on_nets<T: Decide + topo::AtRestPolicy>(
    sections: &[Section<impl SectionLoop<T>>],
    places: &[SketchPlane<T>],
    matching: &LoftMatch<T>,
    v_degree: usize,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    loft_in_form(sections, places, matching, v_degree, WallForm::Net, tol)
}

/// The loft in construction state, its walls stored in `form`.
fn loft_in_form<T: Decide + topo::AtRestPolicy>(
    sections: &[Section<impl SectionLoop<T>>],
    places: &[SketchPlane<T>],
    matching: &LoftMatch<T>,
    v_degree: usize,
    form: WallForm,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    let build = |matching: &LoftMatch<T>| {
        let sections = SectionsAtT::Loops(sections);
        build(sections, places, matching, None, v_degree, form, tol)
    };
    turning::parted_or_offer(build, places, matching, true, tol)
}

/// **The loft body over sections already validated at `T`** — each a
/// [`ValidatedProfile`] carrying its own sketch plane, which is its
/// placement. The door for a caller that holds its sections as
/// canonical forms in the lane scalar: a document's profile values,
/// which its own (guided) validation produced.
///
/// No section is validated again: the walls, caps and stacking door
/// read the given forms themselves. Everything else is [`loft_body`]'s.
///
/// # Errors
///
/// [`loft_body`]'s.
///
/// # Panics
///
/// On a kernel bug: an edge the operation stored whose own span or
/// winding reads certainly refused at the run's band where it is
/// re-described ([`topo::Body::restate_stored_edge`]).
pub fn loft_profiles<T: Decide + topo::AtRestPolicy>(
    sections: &[ValidatedProfile<T>],
    matching: &LoftMatch<T>,
    v_degree: usize,
    tol: Tol,
) -> Result<Lofted<T>, LoftError> {
    loft_profiles_construction(sections, matching, v_degree, tol)?.leaf(tol)
}

/// **[`loft_body`] matched in order, before its walls' turns are read**,
/// its walls stored in `form`, every edge whole and no face merged, a loft that folds through itself among them. For the
/// suites that ask a certificate about such a body.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn loft_body_unparted<T: Decide + topo::AtRestPolicy>(
    sections: &[Section<impl SectionLoop<T>>],
    places: &[SketchPlane<T>],
    v_degree: usize,
    form: WallForm,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    let matching = LoftMatch::InOrder;
    let sections = SectionsAtT::Loops(sections);
    build(sections, places, &matching, None, v_degree, form, tol).map(|built| built.lofted)
}

/// **[`loft_profiles`] before its finish**: the built body in construction
/// state, every key kept. The one door this crate's suites reach the
/// walls through where the body is not finished at its scalar (an
/// enclosure scalar whose certificate does not run on these walls).
pub(crate) fn loft_profiles_construction<T: Decide + topo::AtRestPolicy>(
    sections: &[ValidatedProfile<T>],
    matching: &LoftMatch<T>,
    v_degree: usize,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    let places: Vec<SketchPlane<T>> = sections.iter().map(|s| *s.plane()).collect();
    let build = |matching: &LoftMatch<T>| {
        let sections = SectionsAtT::<T, profile::ProfileLoop<T>>::Validated(sections);
        build(
            sections,
            &places,
            matching,
            None,
            v_degree,
            WallForm::Kind,
            tol,
        )
    };
    turning::parted_or_offer(build, &places, matching, true, tol)
}

/// Whether `holds` of every value of `lp`.
fn loop_all<T: Decide, L: SectionLoop<T>>(lp: &L, holds: impl Fn(T) -> bool + Copy) -> bool {
    lp.vertices().iter().all(|p| point_all(p, holds))
        && lp.stored_segments().all(|s| match s {
            profile::Segment::Line => true,
            profile::Segment::Arc(arc) => arc_all(&arc, holds),
            profile::Segment::Ellipse(ellipse) => ellipse_all(&ellipse, holds),
        })
}

/// [`loop_all`] for a canonical form.
fn profile_all<T: Real>(profile: &ValidatedProfile<T>, holds: impl Fn(T) -> bool + Copy) -> bool {
    profile.loops().iter().all(|lp| {
        lp.vertices().iter().all(|p| point_all(p, holds))
            && lp.segments().iter().all(|s| {
                point_all(&s.start, holds)
                    && point_all(&s.end, holds)
                    && match &s.kind {
                        profile::SegmentKind::Line { .. } => true,
                        profile::SegmentKind::Arc { arc, .. } => arc_all(arc, holds),
                        profile::SegmentKind::Ellipse { ellipse, .. } => {
                            ellipse_all(ellipse, holds)
                        }
                    }
            })
    })
}

fn point_all<T: Real>(p: &Point2<T>, holds: impl Fn(T) -> bool) -> bool {
    holds(p.x) && holds(p.y)
}

fn arc_all<T: Real>(arc: &geom_core::Arc2<T>, holds: impl Fn(T) -> bool + Copy) -> bool {
    point_all(&arc.centre, holds) && holds(arc.radius) && holds(arc.sweep)
}

fn ellipse_all<T: Real>(e: &geom_core::Ellipse2<T>, holds: impl Fn(T) -> bool + Copy) -> bool {
    let u = e.principal.get();
    point_all(&e.centre, holds)
        && [u.x, u.y, e.semi_u, e.semi_v, e.sweep]
            .into_iter()
            .all(holds)
}

/// **The path-swept body** (§10.4 as a solid): places rigid copies of
/// `profile` along `path` ([`crate::sweep_geometry`]'s frame — same
/// machinery, no fork) and assembles the loft of those sections.
///
/// # Correspondence
///
/// A path sweep takes no match, since every section is the SAME profile,
/// validated once and converted once: each point of it joins itself at
/// every station. What the
/// authored start still decides is which wall of the
/// built body is which — the segment order the returned
/// [`Lofted::side_faces`] is keyed in. The body's roll comes from the
/// path's carry of the start frame ([`crate::sweep_places`];
/// `crates/sweep/README.md` `[sweep.frame]`), not from the sections.
/// Station `i` sits at `v = i / (stations − 1)`, its share of the
/// path's parameter, which neither the spelling nor the roll of the
/// start frame moves.
///
/// # The starting frame
///
/// `place` — the frame every station is carried from — is the
/// caller's. With no roll in mind, a caller writes the world frame at
/// the path's start and turns it onto the start tangent,
/// `RigidMotion::axes_xy(start).turned_onto(tangent, …)`: its local +Z
/// is the start tangent and its roll the written frame's, carried by
/// the least turn, refused typed across the band around that frame's
/// −z, where the least turn is not decided (`−z` itself included). A
/// caller wanting a different roll composes a rotation about the
/// tangent onto that frame; there is no second door.
///
/// # Errors
///
/// [`LoftError`] — every door named on the enum, with every refusal
/// [`crate::sweep_places`] makes arriving through [`LoftError::Skin`],
/// and every refusal of the one profile's own data as
/// [`SkinError::Profile`].
///
/// # Panics
///
/// On a kernel bug: an edge the operation stored whose own span or
/// winding reads certainly refused at the run's band where it is
/// re-described ([`topo::Body::restate_stored_edge`]).
pub fn sweep_body<T: Decide + topo::AtRestPolicy>(
    profile: &[impl SectionLoop<T>],
    plane: SketchPlane<T>,
    path: &geom::NurbsCurve3<f64>,
    stations: usize,
    v_degree: usize,
    tol: Tol,
) -> Result<Lofted<T>, LoftError> {
    sweep_body_construction(profile, plane, path, stations, v_degree, tol)?.leaf(tol)
}

/// **[`sweep_body`] before its finish**: the built body in construction
/// state, every key kept. The one door this crate's suites reach the
/// walls through where the body is not finished at its scalar (an
/// enclosure scalar whose certificate does not run on these walls).
pub(crate) fn sweep_body_construction<T: Decide + topo::AtRestPolicy>(
    profile: &[impl SectionLoop<T>],
    plane: SketchPlane<T>,
    path: &geom::NurbsCurve3<f64>,
    stations: usize,
    v_degree: usize,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    sweep_in_form(
        profile,
        plane,
        path,
        (stations, v_degree),
        WallForm::Kind,
        tol,
    )
}

/// [`sweep_body_construction`] with every wall stored as its net, a flat
/// one too ([`WallForm::Net`]).
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn sweep_body_on_nets<T: Decide + topo::AtRestPolicy>(
    profile: &[impl SectionLoop<T>],
    plane: SketchPlane<T>,
    path: &geom::NurbsCurve3<f64>,
    stations: usize,
    v_degree: usize,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    sweep_in_form(
        profile,
        plane,
        path,
        (stations, v_degree),
        WallForm::Net,
        tol,
    )
}

/// The path sweep's body in construction state, its walls stored in
/// `form`.
fn sweep_in_form<T: Decide + topo::AtRestPolicy>(
    profile: &[impl SectionLoop<T>],
    plane: SketchPlane<T>,
    path: &geom::NurbsCurve3<f64>,
    (stations, v_degree): (usize, usize),
    form: WallForm,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    if profile.is_empty() {
        return Err(LoftError::Skin(SkinError::Profile(ProfileRefusal::Empty)));
    }
    let carry = PathCarry::of(path, stations, tol).map_err(LoftError::Skin)?;
    let places = carry.place(plane).map_err(LoftError::Skin)?;
    let build = |matching: &LoftMatch<T>| {
        let sections = SectionsAtT::Swept(profile);
        let params = Some(carry.params());
        build(sections, &places, matching, params, v_degree, form, tol)
    };
    turning::parted_or_offer(build, &places, &LoftMatch::InOrder, false, tol)
}

/// **A body at `T` whose carriers hold `f64` values as points**: the
/// `f64` body [`loft_body`] builds over `sections` and `places` matched
/// in order, every wall held as its net, a flat one too
/// ([`WallForm::Net`]), each
/// wall's poles, weights and knots, each cap profile's stored scalars
/// and each placement entered at `T` as the point it is, and assembled
/// there. A family of one whose member has `f64` values. It is not the
/// loft of these sections at `T`, which is built in `T` and holds what
/// that arithmetic gives.
///
/// The `f64` half is the
/// loft's own pipeline ([`validate_loft`], [`loft_walls`]) and the `T`
/// half its assembly; what differs is that the walls, cap profiles and
/// placements are entered at `T` between the two.
///
/// # Errors
///
/// [`loft_body`]'s at `f64` short of its finish, and the assembly's at
/// `T`.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn f64_body_held_as_points<
    T: Decide + topo::AtRestPolicy + geom_core::PlaneUnitTarget,
>(
    sections: &[Section<profile::ProfileLoop<f64>>],
    places: &[SketchPlane<f64>],
    v_degree: usize,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    let matching = LoftMatch::InOrder;
    let (canonical, _) = validate_loft(sections, places, v_degree, tol).map_err(LoftError::Skin)?;
    let sides = section_sides(&canonical).map_err(LoftError::Skin)?;
    let struts = resolve(&sides, places, &matching, v_degree, tol).map_err(LoftError::Skin)?;
    let stretches = cut_sections(&sides, &struts);
    let curves = loft_curves(&stretches, places).map_err(LoftError::Skin)?;
    let (walls, params, pinned) =
        loft_walls(places, &stretches, &struts, &curves, v_degree, None, tol)?;
    let held_places = crate::test_support::lift_places::<T>(places, tol);
    let held: Vec<ValidatedProfile<T>> = canonical
        .into_iter()
        .zip(&held_places)
        .map(|(c, place)| {
            c.lift_onto(*place)
                .unwrap_or_else(|e| unreachable!("{e}: a placement admitted at `T` is finite"))
        })
        .collect();
    let walls: Vec<Vec<Vec<Arc<NurbsSurface<T>>>>> = walls
        .iter()
        .map(|lp| {
            lp.iter()
                .map(|slabs| {
                    slabs
                        .iter()
                        .map(|w| Arc::new(w.fixture_at(geom_core::test_support::fixture::<T>)))
                        .collect()
                })
                .collect()
        })
        .collect();
    let params: Vec<T> = params
        .into_iter()
        .map(geom_core::test_support::fixture::<T>)
        .collect();
    let sides = section_sides(&held).map_err(LoftError::Skin)?;
    let struts = resolve(&sides, &held_places, &LoftMatch::InOrder, v_degree, tol)
        .map_err(LoftError::Skin)?;
    let stretches = cut_sections(&sides, &struts);
    let build = |_: &LoftMatch<T>| {
        let (walls, params) = (walls.clone(), params.clone());
        let matched = MatchedSections {
            stretches: stretches.clone(),
            struts: struts.clone(),
        };
        let form = WallForm::Net;
        assemble(&held_places, walls, matched, params, &pinned, form, tol)
    };
    turning::parted_or_offer(build, &held_places, &LoftMatch::InOrder, false, tol)
}

#[cfg(test)]
mod undecided_tests {
    use super::*;

    /// **A loft's stacking escalation offers the tolerance a value in the
    /// band gives**: the decision is the sections' mean spacing along a
    /// normal, a length.
    #[test]
    fn a_stacking_escalation_ends_in_its_lengths_tolerance() {
        use crate::swept::undecided_fixtures::{SIZED, expected, readings};
        let near = expected("whether loft sections 2 and 3 stack forward", SIZED);
        let far = expected(
            "whether loft section 3's plane faces along the stack from section 2",
            SIZED,
        );
        for ((source, near), far) in readings(LoftRead::Stacking.erased())
            .into_iter()
            .zip(near)
            .zip(far)
        {
            assert_eq!(
                LoftError::StackingEscalated { slab: 1, source }
                    .render(geom_brep::recourse::Reading::Build),
                near
            );
            assert_eq!(
                LoftError::FarStackingEscalated { slab: 1, source }
                    .render(geom_brep::recourse::Reading::Build),
                far
            );
        }
    }

    /// **A pinned-corner or clearance escalation offers the tolerance a
    /// value in the band gives**: each decides a distance between two
    /// placed points or cells, a length.
    #[test]
    fn a_corner_or_clearance_escalation_ends_in_its_lengths_tolerance() {
        use crate::swept::undecided_fixtures::{SIZED, expected, readings};
        let corner = expected(
            "whether loft sections 2 and 3 hold the strut that starts wall 3 of loop 0 at one point",
            SIZED,
        );
        let apart = expected(
            "whether loft section 2's segment 2 of loop 0 and section 3's segment 0 of loop 1 \
             are apart",
            SIZED,
        );
        let at = |loop_index, segment| LoopSegment {
            loop_index,
            segment,
        };
        for ((source, corner), apart) in readings(LoftRead::CornerPinned.erased())
            .into_iter()
            .zip(corner)
            .zip(apart)
        {
            assert_eq!(
                LoftError::CornerEscalated {
                    loop_index: 0,
                    corner: 3,
                    slab: 1,
                    source
                }
                .render(geom_brep::recourse::Reading::Build),
                corner
            );
            assert_eq!(
                LoftError::ClearanceUndecided {
                    slab: 1,
                    segments: [at(0, 2), at(1, 0)],
                    source
                }
                .render(geom_brep::recourse::Reading::Build),
                apart
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod junction_tests {
    use super::*;
    use geom_brep::{CertifyError, PcurveCheck, RowRefusal};

    /// **A junction is held on one wall where the certificate has no
    /// comparison of the other wall's copy, and there alone.** A copy it
    /// reads off the edge means that the walls do not meet along it, and one
    /// it can't decide on is no answer: each leaves as the setter's finding,
    /// and nothing is written in its place.
    #[test]
    fn a_copy_off_the_edge_is_no_junction_on_one_wall() {
        let key = topo::SurfaceKey::default();
        let line = || {
            let ends = (0.0, 1.0);
            EdgeDescriptionSpec::<f64>::chart_image(
                key,
                geom_brep::Pcurve::iso_row(0.0, ends, ends),
            )
        };
        let stated = |refusal: RowRefusal| {
            let mut written = 0;
            let got = state_junction(Ok(line()), line(), |_| {
                written += 1;
                match written {
                    1 => Err(EulerOpError::DescriptionUncertified {
                        edge: topo::EdgeSubject::Minted,
                        error: CertifyError::Row {
                            surface: key,
                            refusal,
                        },
                    }),
                    _ => Ok(()),
                }
            });
            (got, written)
        };
        // A column straight up, beside an edge whose weights are all 1, in
        // the weight `w` at its middle.
        let column = |w: f64| {
            let at = |z: f64| geom_core::Point3::new(0.0, 0.0, z);
            (vec![at(0.0), at(0.5), at(1.0)], vec![1.0, w, 1.0])
        };
        let knots = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
        };
        let edge = {
            let (points, weights) = column(1.0);
            geom::NurbsCurve3::new(knots(), points, weights).unwrap()
        };
        let edge = geom::Curve3::Nurbs(std::sync::Arc::new(edge));
        let wall = |w: f64| {
            let (points, weights) = column(w);
            let away = geom_core::Vec3::new(1.0, 0.0, 0.0);
            let across = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1);
            let far = points.iter().map(|&p| p + away);
            let net = points.iter().copied().chain(far).collect();
            let weights = [&weights[..], &[1.0; 3]].concat();
            geom::NurbsSurface::new(across.unwrap(), knots(), net, weights).unwrap()
        };
        let ends = (0.0, 1.0);
        let refused = |w: f64| {
            let refused = geom_brep::PcurveCache::certify(
                geom_brep::Pcurve::iso_column(0.0, ends, ends),
                0.0,
                1.0,
                &edge,
                &geom::Surface::Nurbs(std::sync::Arc::new(wall(w))),
                geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
            );
            RowRefusal::Image(refused.unwrap_err().refused_check())
        };
        // A rounding apart: no comparison.
        let (held, written) = stated(refused(1.0 + f64::EPSILON));
        assert_eq!((held.unwrap(), written), (Some(OneWall::RowNotHeld), 2));
        // The same line at another rate: off the edge at its own parameter.
        let off = refused(2.0);
        assert_eq!(off, RowRefusal::Image(Some(PcurveCheck::MapResidual)));
        let (off, written) = stated(off);
        assert!(off.is_err());
        assert_eq!(written, 1);
    }
}
