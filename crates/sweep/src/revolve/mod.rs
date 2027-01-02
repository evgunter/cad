//! The revolve operation: a validated profile swept about an
//! in-sketch-plane axis into a closed solid (M2 PR 5).
//!
//! # Conventions this module owns (normative, stated once)
//!
//! - **Axis.** [`RevolveAxis`] is a line **in sketch coordinates**:
//!   `origin + dir·t`. With `d̂ = dir/|dir|` and `ê_r = (d̂.y, −d̂.x)`,
//!   every sketch point gets a signed **radial coordinate**
//!   `r(p) = (p − origin)·ê_r = (p − origin).perp_dot(d̂)` and an axial
//!   coordinate `z(p) = (p − origin)·d̂`. The profile may lie on either
//!   side of the axis line. One wholly at `r ≤ 0` is the same turn about
//!   the reversed axis (`−d̂`, `−θ`), where it lies at `r ≥ 0`, and the
//!   builders read it there (`AxisFrame::reflected`); so the half-plane
//!   check reads every profile in the closed half-plane `r ≥ 0` of the
//!   frame it builds in (a definite `r < 0` anywhere is then a profile
//!   across the axis, a typed error; the sliver band is a typed error
//!   too — micro-radius revolve is a genuine sliver). What the body
//!   hands out follows the AUTHORED axis whichever frame built it: the
//!   wall charts' axis, the gaps' rank, the caps where the authored
//!   turn puts them. A full revolve's wall anchors, rims and bands do
//!   not yet: work/lathe/
//!   `a-left-profiles-full-revolve-keeps-the-reversed-builds-anchors-and-rims.md`.
//! - **Angle.** [`Revolution::Partial`] carries a **signed** angle θ in
//!   radians, right-hand rule about the world axis direction
//!   `a₃ = place·d̂`; `|θ|` must classify definitely inside `(0, 2π)`
//!   (zero/sliver ⇒ typed error; `|θ| ≥ 2π` at tolerance ⇒ typed error —
//!   an exactly-full revolve must say [`Revolution::Full`]). Angular
//!   margins are metered in meters through the profile's maximum radial
//!   extent (D4 ¶1 — the lever arm is named).
//! - **Winding.** In the frame it builds in, for θ > 0 the rotation
//!   carries the profile toward the `−n` side of the sketch plane
//!   (velocity `a₃ × radial` at angle 0), so the **start cap** (on the
//!   sketch plane) is outward-`+n` and carries the profile's canonical
//!   winding; the sweep therefore traverses the chains **reversed** for
//!   θ > 0, forward for θ < 0. A profile to the authored axis's left
//!   turns toward `+n` for an authored θ > 0: it builds at `−θ`, so its
//!   start cap is outward-`−n` and its chains run forward. `θ > 0` is
//!   this verb's answer to the question extrude answers with `w·n < 0`;
//!   both feed the one `swept::swept_segments`, which is where the
//!   involution itself lives. [`Revolution::Full`] sweeps +2π about the
//!   axis it builds about and reverses likewise.
//! - **The shared azimuthal frame.** Every revolution surface minted by
//!   one revolve call uses `axis` the AUTHORED `a₃` and `u_ref = u₃`, the
//!   placed radial towards the profile (`AxisFrame::chart`), anchored on
//!   the placed axis line — so the `u = 0` iso-curve of
//!   every wall is the **angle-0 meridian half-plane**, which is where
//!   the profile sits. A full revolve's surviving meridian edges are
//!   therefore exactly the `u = 0` iso-curves: they re-describe as
//!   their walls' wrap edges (D1) — except meridians
//!   of **plane** walls (a segment ⊥ axis sweeps a plane annulus; a
//!   plane chart closes in no direction, so the edge is described
//!   where it rests, as an ordinary image in that wall's chart). What exempts it from an intrinsic description is
//!   UNDER-DETERMINATION, not prefer-intrinsic: one surface on both
//!   sides determines no locus, which is D2's conventional split, and
//!   prefer-intrinsic has nothing to demand where there is no
//!   intrinsic description to be had.
//!   Latitude rim **carriers** take the θ-signed axis (forward
//!   intervals) with `u_ref` from the rim's own start point.
//! - **Full period is definitionally the identity.** For
//!   [`Revolution::Full`], rotated-copy coordinates are the original
//!   coordinates **bitwise** and the copied chain's placement is the
//!   sketch placement itself (a 2π rotation is the identity by
//!   definition, not by trigonometry) — seam coincidences are exact,
//!   and the seam zip pairs entities by construction-record keys, never
//!   by geometric matching.
//! - **Axis contact (the ratified case split).** Radial classification
//!   is a named trilean per vertex: definitely zero ⇒ *on-axis*
//!   (special class), definitely negative ⇒ typed error, sliver band ⇒
//!   typed error. Partial revolves treat on-axis vertices/edges as
//!   ordinary boundary entities shared by the wedge caps (no strut, no
//!   wall). Full revolves OMIT on-axis edges (they sweep to nothing):
//!   a profile whose axis contact is contiguous runs of on-axis
//!   line segments opens into **wires** whose tips become poles/
//!   apexes (a tip where a plane wall meets the axis is a disc's
//!   centre, built whole, and no vertex); contact at an isolated
//!   vertex revolves to a non-manifold pinch and is refused (D1).
//!   Holes are supported for partial revolves (extrude-shaped). A
//!   full revolve of a profile is DEFINED as
//!   `revolve(filled) − Σ revolve(pocket)` (crate topo's README,
//!   structural conventions): its pockets are its hole loops and the
//!   region each gap between two consecutive axis runs closes, and
//!   `filled` is the profile with its pockets added, touching the axis
//!   in one run from the lowest run's lower end to the highest run's
//!   upper end. A loop meeting the axis in k runs is therefore a
//!   manifold solid with k − 1 axis cavities. It is executed as the
//!   degenerate no-crossing arm: `filled` builds as the wire of the
//!   stretch joining the axially extreme run ends, each pocket
//!   revolves as its own solid of revolution in hole-as-outer
//!   orientation (a hole as a lamina, a gap's pocket as the wire of
//!   the stretch joining the gap's two ends), and its reversed
//!   boundary is inserted as a cavity through the shared
//!   void-insertion door ([`topo::insert_void`], DESIGN's M2 cavity
//!   invariant), with strict containment certified FROM the profile's
//!   own validation: a hole is strictly inside the outer loop with
//!   decided clearance and containment margins, a pocket's stretch and
//!   the outer stretch are non-adjacent segments of one loop that the
//!   simplicity pass decided apart, and revolution about the shared
//!   axis cannot bring two points closer than their meridian distance,
//!   so strict 2-D separation is strict 3-D containment verbatim. No
//!   SSI, no crossing census, no 3-D box test runs on that path (a
//!   torus-walled cavity could not even enter the crossing pipeline —
//!   its operand gate refuses tori).
//! - **Cone charts.** A cone wall is minted with `axis = +a₃`
//!   regardless of which nappe the face occupies: the implicit
//!   residual/gradient machinery is nappe-symmetric, so the axis sign
//!   is pure chart convention.
//!
//! # What a revolve stores (the D2 story, applied)
//!
//! Meridian chain edges are `MappedSource::PlacedSegment` (start chain at
//! the sketch placement, end chain at the rotated placement); latitude
//! edges are `MappedSource::RevolvedPoint`. After all surfaces exist:
//! wedge-cap meridians upgrade to `Intersection { cap, wall, witness }`,
//! a latitude rim that is a row of both its walls' charts is stated as that
//! row, whether or not the walls cross definitely there, and any other
//! definitely-transverse one upgrades to
//! `Intersection { wall₁, wall₂, witness }` (witness = carrier
//! mid-parameter point — the S2 witness contract; for a full-period rim
//! that is the start point's antipode), a partial revolve's on-axis
//! edges upgrade to `Intersection { start cap, end cap }` when the caps
//! are definitely transverse (θ ≠ π) — where they join smoothly (θ = π)
//! the caps are one plane facing one way, and the build ends with the
//! merge that makes them one cap (`partial::closing_merge`) — and a full revolve's meridians
//! become wrap edges on periodic walls and images at rest in the wall's
//! chart on a lamina's plane annulus (a wire's plane walls carry no
//! meridian at all). No edge KEEPS its `MappedCurve` past this
//! pass: the mint's scaffolding is for edges whose surfaces do not
//! exist yet (D3's transience fence), and by here they all do — a
//! conventional description at rest is a chart image, which owes the
//! one meter `|C(t) − S(P(t))| ≤ ε`. Cosurface verdicts are decided for
//! the whole loop — including the wrap pair — before any wall is minted
//! (the PR 4 SHOULD-1 lesson): a run of segments on one carrier is ONE
//! wall (crate README, "Walls: one per run"): both cases collapse the
//! run to one segment before they build (`runs::Collapsed`), so a
//! station inside a run has no entity — a wedge cap carries the run as
//! one meridian edge, and a run of on-axis segments is one axis edge.
//!
//! **A one-segment loop** (D1's full turn) is swept whole, far end
//! first (`turn::sweep_turn`): one torus wall whose strut, the latitude
//! circle through the loop's one vertex, is its wrap edge in `v`. A full
//! revolve then closes the wall on itself in `u` as well — one face,
//! its meridian and its latitude circle each a wrap edge at one vertex
//! (`full::build_turn_lamina`).
//!
//! # K-telemetry
//!
//! Every topology-determining comparison goes through the named
//! [`decide`](crate::swept::decide) funnel, which delegates to the
//! unified recorder funnel `geom_core::k_stats::decide`.

pub(crate) mod axis;
mod full;
pub(crate) mod leg;
mod partial;
mod runs;
mod surfaces;
pub mod tube;
mod turn;
#[cfg(test)]
mod turn_rows;
mod upgrade;

use core::fmt;

pub use leg::PathTurnRead;

use geom_core::NonzeroSign;
use geom_core::period::{Exact, Extent, Period, TurnRows};
use geom_core::{
    Band, BandError, Decide, Indeterminate, InfSpeed, Point2, Point3, Real, Sign, Tol, Vec2,
};
use profile::{RegionLoops, ValidatedProfile};
use topo::readback::{Pose, ReadbackError, face_pose};
use topo::{Body, EdgeKey, EulerOpError, FaceKey, ShellKey, SolidKey, VertexKey};

/// The predicate names a revolve's cosurface decision reports under
/// (the revolution walls: planes, cylinders and cones from lines,
/// spheres, spheroids and tori from arcs).
pub(super) const WALL_COSURFACE: crate::swept::CosurfaceRows = crate::swept::WALL_COSURFACE;

/// The revolve axis: a line in **sketch coordinates** (module docs).
/// The profile lies wholly on one side of it, either side. `dir` and the
/// sign of a partial angle together say which way it turns; a full
/// revolve's body is the same for either `dir`.
#[derive(Clone, Copy, Debug)]
pub struct RevolveAxis<T: Real> {
    /// A point on the axis, sketch-plane meters.
    pub origin: Point2<T>,
    /// The axis direction (any definitely nonzero vector; normalized
    /// internally — a zero/sliver direction is a typed error).
    pub dir: Vec2<T>,
}

/// How far to revolve — the operation's third input (module docs:
/// angle conventions, including why exactly-full must say `Full`).
#[derive(Clone, Copy, Debug)]
pub enum Revolution<T: Real> {
    /// The full revolution: sweeps exactly +2π (no wedge caps). A
    /// closed off-axis profile closes its seam through same-shell
    /// `kfmrh` plus the loopglue zip; an axis-touching profile sweeps
    /// as a wire in the same one band. Either way its plane walls are made whole
    /// (see [`RevolvedKind::Full`]).
    Full,
    /// A partial revolution by the **signed** angle θ (radians,
    /// right-hand rule about the placed axis direction);
    /// `|θ|` must classify definitely inside `(0, 2π)`.
    Partial(T),
}

/// Everything [`revolve`] built, keyed (the `Extruded` key-bundle
/// shape): the body plus the handles downstream passes address it by.
///
/// Indexing convention: outer Vecs are per **canonical** loop
/// ([`ValidatedProfile::loops`]); inner Vecs are per wall run (`bands`),
/// canonical segment ([`Revolved::walls`]) or canonical vertex
/// (`rims`). `None` marks the axis-contact special classes: an on-axis
/// segment has no wall (partial: the edge is shared by the wedge caps;
/// full: omitted entirely), an on-axis vertex has no latitude edge
/// (partial: fixed point; full: pole/apex) — and a station inside a
/// run has none either.
#[derive(Debug)]
pub struct Revolved<T: topo::AtRestPolicy, B = <T as topo::AtRestPolicy>::Leaf> {
    /// The built body, the door's leaf ([`topo::AtRestPolicy::leaf`]:
    /// finished at `f64` and `Probe`, tier 2 alone at the box scalars);
    /// construction state (`Body<T>`)
    /// inside the builders. A cusp joint — the `.cusp()` door's, or a
    /// raw-authored joint of the same shape — sweeps a latitude rim at
    /// material wedge 0 (2π on a hole loop), which tier 3 holds legal
    /// because its tangency is jet-determinate, read off the body: the
    /// revolve reads no record of it.
    pub body: B,
    /// Per region of the profile ([`ValidatedProfile::regions`]), the
    /// solid it swept.
    pub regions: Vec<RevolvedRegion>,
    /// A full revolve only: the cavity shells, each keyed by the pocket
    /// it is the revolved boundary of ([`CavityOrigin`]) — region by
    /// region, its hole loops in canonical order, then the gaps between
    /// its outer loop's axis runs in ascending axial order. Empty for partial revolves (holes
    /// there are extrude-shaped tunnels in the region's one shell) and
    /// for a profile with no hole and at most one axis run per region. A
    /// gap's cavity walls, rims, meridians and poles are its outer
    /// loop's own entries in the per-loop maps below: they are swept by
    /// that loop's segments.
    pub cavities: Vec<Cavity>,
    /// Wall faces, per loop, one per run of segments on one carrier
    /// (crate README, "Walls: one per run"), in swept order of their
    /// first segment. The per-segment view is [`Revolved::walls`].
    pub bands: Vec<Vec<BandWall>>,
    /// Latitude edges (partial: wedge arcs; full: full-period rims,
    /// self-loops at the surviving meridian vertices), per loop, per
    /// canonical vertex (`None`: on-axis vertex, a station inside a
    /// run, which has no entity, or a partial turn's rim between two
    /// walls its closing merge glued into one).
    pub rims: Vec<Vec<Option<EdgeKey>>>,
    /// Pole vertices, per loop, per canonical vertex: the ONE body
    /// vertex an on-axis profile vertex revolves to (the rotation
    /// fixes it, so every meridian chain meets there). `None` at
    /// off-axis vertices — those have one copy per chain, addressed
    /// through `rims` and the meridian chains — at vertices strictly
    /// INTERIOR to an axis run, which a full revolve deletes outright
    /// and a partial revolve collapses into the run's one axis edge
    /// (either way no body entity exists to name), and at a full
    /// revolve's tip where a plane wall meets the axis (the disc is
    /// built whole, its centre no vertex).
    /// A multi-segment axis run authors through the recipe layer as
    /// well as through this API — its continuation verbs declare the
    /// collinear join as a tangent joint — so that last case is
    /// reachable from either seat; what the naming lane emits at such
    /// a vertex is `crates/editor-core/src/names/README.md`'s.
    pub poles: Vec<Vec<Option<VertexKey>>>,
    /// The wedge caps and meridian edges — shaped by the case split.
    pub kind: RevolvedKind<T>,
    /// The scalar the body is at.
    pub(crate) scalar: core::marker::PhantomData<fn() -> T>,
}

/// The solid one region of the profile revolved to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevolvedRegion {
    /// The canonical loops that bound the region.
    pub loops: RegionLoops,
    /// The solid.
    pub solid: SolidKey,
    /// Its primary (outer-boundary) shell.
    pub shell: ShellKey,
}

impl<T: topo::AtRestPolicy> Revolved<T, Body<T>> {
    /// The built body as its scalar's leaf ([`topo::AtRestPolicy::leaf`]),
    /// every key kept.
    pub(crate) fn leaf(self, tol: Tol) -> Result<Revolved<T>, topo::NotFinished> {
        let Self {
            body,
            regions,
            cavities,
            bands,
            rims,
            poles,
            kind,
            scalar,
        } = self;
        Ok(Revolved {
            body: T::leaf(topo::Built::of(body), tol)?,
            regions,
            cavities,
            bands,
            rims,
            poles,
            kind,
            scalar,
        })
    }
}

/// One cavity shell of a full revolve, keyed by its origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cavity {
    /// The pocket whose revolved boundary this shell is.
    pub origin: CavityOrigin,
    /// The cavity shell in the result body.
    pub shell: ShellKey,
}

/// Which pocket of a full revolve's profile a cavity is the revolution
/// of (module docs: `revolve(filled) − Σ revolve(pocket)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CavityOrigin {
    /// A hole loop, by canonical loop index.
    Hole {
        /// Canonical index of the hole loop.
        loop_index: usize,
    },
    /// The area a gap between two consecutive axis runs of a region's
    /// outer loop closes: gap 0 lies between the two runs lowest along the
    /// authored axis direction, gap 1 above it, and so on, whichever
    /// side of the axis the profile lies on.
    Pocket {
        /// Canonical index of the outer loop.
        loop_index: usize,
        /// The gap's rank along the authored axis direction.
        gap: usize,
    },
}

impl fmt::Display for CavityOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hole { loop_index } => write!(f, "hole loop {loop_index}"),
            Self::Pocket { loop_index, gap } => {
                write!(f, "the pocket of loop {loop_index}'s axis gap {gap}")
            }
        }
    }
}

/// One wall of a revolve: the run of profile segments it sweeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BandWall {
    /// The wall face.
    pub face: FaceKey,
    /// The canonical segments the wall sweeps, in swept-traversal order
    /// (wrapping through the loop's start where the run does).
    pub segments: Vec<usize>,
}

impl<T: topo::AtRestPolicy, B> Revolved<T, B> {
    /// The cavity shell `origin` revolved to, if the revolve built one.
    #[must_use]
    pub fn cavity(&self, origin: CavityOrigin) -> Option<ShellKey> {
        self.cavities
            .iter()
            .find(|c| c.origin == origin)
            .map(|c| c.shell)
    }

    /// The wall face of every segment, per loop, per canonical segment
    /// (`None`: on-axis): a run's segments read its one wall.
    #[must_use]
    pub fn walls(&self) -> Vec<Vec<Option<FaceKey>>> {
        self.bands
            .iter()
            .zip(&self.rims)
            .map(|(bands, rims)| {
                let mut out = vec![None; rims.len()];
                for band in bands {
                    for &s in &band.segments {
                        out[s] = Some(band.face);
                    }
                }
                out
            })
            .collect()
    }
}

/// The bands of one loop, from its canonical per-segment walls and its
/// runs (canonical segments in swept order; a run of an on-axis
/// segment has no wall and no band).
pub(super) fn bands_of(walls: &[Option<FaceKey>], runs: &[Vec<usize>]) -> Vec<BandWall> {
    runs.iter()
        .filter_map(|run| {
            let Some(&first) = run.first() else {
                unreachable!("a run holds at least one segment")
            };
            let face = walls[first]?;
            Some(BandWall {
                face,
                segments: run.clone(),
            })
        })
        .collect()
}

/// The per-case keys of a [`Revolved`] (see the ratified case split in
/// the module docs).
#[derive(Debug)]
pub enum RevolvedKind<T: Real> {
    /// θ < 2π: wedge caps plus both meridian chains.
    Partial {
        /// Per region, its wedge caps.
        caps: Vec<WedgeCaps<T>>,
        /// Start-chain meridian edges, per loop, per canonical segment:
        /// a run's segments read its one meridian. For an on-axis
        /// segment this is the shared axis edge of its run (the same
        /// key appears in `end_meridians`). `Some` throughout where the
        /// caps are two; where a half turn merged them (`closing_merge`), an
        /// axis edge is inside the one cap, `None`, and a meridian joined
        /// across a pole to its twin is the joined edge in both chains.
        start_meridians: Vec<Vec<Option<EdgeKey>>>,
        /// End-chain meridian edges, per loop, per canonical segment.
        end_meridians: Vec<Vec<Option<EdgeKey>>>,
        /// The merge the turn ended with, where it glued a run or joined
        /// an edge ([`ClosingMerge`]), every key of this bundle read
        /// through it; `None` where the turn left nothing to merge.
        closing_merge: Option<ClosingMerge>,
    },
    /// θ = 2π: no caps. Every case sweeps one full-period band:
    /// `walls`/`rims` carry the complete revolution patches and
    /// full-period rim self-loops, `meridians` the seam chain. In the
    /// **wire** case (on-axis runs, omitted — an OUTER loop only; holes
    /// are strictly off-axis by validated containment) a curved wall
    /// that reaches the axis ends its meridian there, at a pole or apex
    /// that is the wrap edge's tip. A PLANE wall is one face with no
    /// meridian — an annulus whose inner circle is a ring, or (wire case
    /// only) a disc whose centre is no vertex — so its `meridians` entry
    /// is `None`. Hole loops are always lamina-shaped: their `meridians`
    /// entries are their cavity seam chains.
    Full {
        /// Per region, whether its outer loop touches the axis (in one
        /// run or more): the wire case.
        wire: Vec<bool>,
        /// Meridian edges (the `u = 0` seam chain, each its wall's wrap
        /// edge), per canonical loop, per canonical segment (`None`:
        /// omitted on-axis segment of an outer loop, or a plane wall;
        /// a run's segments read its one meridian).
        meridians: Vec<Vec<Option<EdgeKey>>>,
    },
}

/// The wedge caps of one region of a partial revolve.
#[derive(Clone, Copy, Debug)]
pub struct WedgeCaps<T: Real> {
    /// The start cap — on the sketch plane; carries the profile's
    /// canonical winding where the turn carries the profile toward the
    /// plane's `−n` side: θ > 0 for a profile right of the authored
    /// axis, θ < 0 for one to its left (module docs).
    pub start: FaceKey,
    /// The end cap — on the sketch plane rotated by θ. The start cap's
    /// own key where a half turn merged the two ([`ClosingMerge`]).
    pub end: FaceKey,
    /// The joint centres, start then end: the region's outer section's
    /// centre ([`partial::section_centre`]) carried to each station,
    /// which [`revolved_caps`] reports as each cap's frame origin.
    pub joints: [Point3<T>; 2],
}

/// **The merge a partial turn ends with** (`docs/DESIGN.md`, maximal
/// faces; Ev's PR 7891 ruling): every partial turn ends with
/// `topo::Body::merge_coplanar_faces`, and where it acted the bundle
/// reports it here ([`RevolvedKind::Partial`]'s `closing_merge`). A half
/// turn's two caps, where an axis edge joins them, are one plane facing
/// one way on one record, and the merge makes them one cap; walls the
/// turn builds on one record from arcs of one circle are glued as the
/// merge glues any run.
#[derive(Clone, Debug, PartialEq)]
pub struct ClosingMerge {
    /// Per region whose caps an axis edge joined smoothly (a half turn),
    /// their coincidence row, both cells naming the one cap. A region
    /// whose caps stay two has none.
    pub caps: Vec<topo::OwnRow>,
    /// The merge's report.
    pub merge: Box<topo::MergeCoplanarOutcome>,
}

/// The two wedge-cap frames of one region of a PARTIAL revolve, in the
/// operation's own vocabulary.
#[derive(Clone, Copy, Debug)]
pub struct WedgeFrames<T: Real> {
    /// The start joint: the section's centre on the sketch plane, the
    /// start cap's normal.
    pub start: Pose<T>,
    /// The end joint: the section's centre turned by θ, the end cap's
    /// normal.
    pub end: Pose<T>,
}

/// Typed refusal of [`revolved_caps`] (closed enum, D4 ¶3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WedgeCapsError {
    /// The revolve has no caps to read: [`RevolvedKind::Full`] closes
    /// on itself, so there is no start or end plane. A fact about the
    /// operation, not an empty answer.
    NoCaps,
    /// A cap face's frame could not be read.
    Read(ReadbackError),
}

impl From<ReadbackError> for WedgeCapsError {
    fn from(e: ReadbackError) -> Self {
        Self::Read(e)
    }
}

/// **Where did the partial revolve's wedge caps land?** — the joint
/// frames of a tube, per region: at each end, the outer section's centre carried
/// to that station (a circle's centre; else the mean of its vertices
/// and arc apexes), stated from the construction, with the cap's normal,
/// which is exactly the tube's end tangent there when the profile is a
/// cross-section, and its reference direction and sense. The centre is
/// not the cap plane's chart origin, which is its station frame's
/// origin and need not lie in the face.
///
/// The op-specific half of the read: the cap faces live inside
/// [`RevolvedKind::Partial`], so the case analysis is the door's
/// content and [`topo::readback::face_pose`] does the reading.
///
/// # Errors
///
/// [`WedgeCapsError::NoCaps`] for a full revolve; every
/// [`topo::readback::face_pose`] refusal.
///
/// ```
/// use geom_core::{Point2, Tol, Vec2};
/// use profile::{ConstructedProfile, SketchPlane};
/// use sweep::{Revolution, RevolveAxis, revolve, revolved_caps};
///
/// let tol = Tol::witness();
/// // A quarter tube: a small circle a distance 5 from the axis,
/// // revolved a quarter turn about the sketch frame's +v.
/// let circle = profile::circle(Point2::new(5.0, 0.0), 0.5, tol).expect("a positive radius");
/// // The complete-loop primitives answer with a `ClosedLoop` (the
/// // lowered loop plus its program); the profile takes the loop as its
/// // verb built it.
/// let sketch = ConstructedProfile::new(SketchPlane::xy(), vec![circle.into()])
///     .validate(tol)
///     .expect("the circle validates");
/// let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
/// let quarter = revolve::<f64>(
///     &sketch,
///     axis,
///     Revolution::Partial(std::f64::consts::FRAC_PI_2),
///     tol,
/// )
/// .expect("the tube revolves");
///
/// let caps = revolved_caps(&quarter).expect("a partial revolve has caps");
/// // The start cap IS the sketch plane, so its normal is the sketch
/// // normal (+z) — and that is the tube's end tangent there.
/// assert!(caps[0].start.axis.z.abs() > 0.99);
/// // A quarter turn about +y later, the end cap's normal has turned
/// // with it, onto x.
/// assert!(caps[0].end.axis.x.abs() > 0.99);
/// ```
pub fn revolved_caps<T: topo::AtRestPolicy, B: core::ops::Deref<Target = Body<T>>>(
    r: &Revolved<T, B>,
) -> Result<Vec<WedgeFrames<T>>, WedgeCapsError> {
    let RevolvedKind::Partial { caps, .. } = &r.kind else {
        return Err(WedgeCapsError::NoCaps);
    };
    let at = |face, origin| -> Result<Pose<T>, WedgeCapsError> {
        Ok(Pose {
            origin,
            ..face_pose(&r.body, face)?
        })
    };
    caps.iter()
        .map(|cap| {
            let [start, end] = cap.joints;
            Ok(WedgeFrames {
                start: at(cap.start, start)?,
                end: at(cap.end, end)?,
            })
        })
        .collect()
}

/// Typed failure of [`revolve`] (closed enum, D4 ¶3). Loop indices
/// reference the **canonical** (validated) profile
/// ([`ValidatedProfile::loops`]); vertex/segment indices reference the canonical chain.
#[derive(Clone, Debug, PartialEq)]
pub enum RevolveError {
    /// The run's tolerance could not form a classification band.
    Band(BandError),
    /// The revolved body is not a finished body
    /// ([`topo::AtRestPolicy::finish`] at the door's end): every finding,
    /// each read through its family.
    NotFinished {
        /// The finish's findings.
        findings: topo::NotFinished,
    },
    /// The profile has no loops: the empty region sweeps nothing.
    EmptyProfile,
    /// An ellipse arc sweeps no spheroid, since its centre is off the axis
    /// or neither principal direction lies along it, and the NURBS wall it
    /// sweeps instead is not built yet
    /// (`work/splinewall/the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits.md`).
    /// An arc that certainly crosses the axis is
    /// [`RevolveError::ArcCrossesAxis`] instead.
    EllipseUnbuilt {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the segment.
        segment_index: usize,
        /// What puts it off the axis.
        off: EllipseOffAxis,
    },
    /// The axis direction's length is **not a finite number**: its
    /// components overflow the norm (past ~1e154), or one of them is
    /// not a number. Distinct from [`RevolveError::DegenerateAxis`]
    /// on purpose — the direction is not zero, and no tolerance lever
    /// reaches it.
    NonFiniteAxis,
    /// The axis direction's length **underflowed out of the format**:
    /// its components are small enough (below ~1e-162 at `f64`) that
    /// `norm_squared` flushed to zero, so the norm is exactly zero for
    /// an axis that names a direction perfectly well.
    ///
    /// Distinct from [`RevolveError::DegenerateAxis`] for the reason
    /// its overflow sibling is: this axis is not a sliver and it is not
    /// zero, so no tolerance lever reaches it — the squared norm is
    /// zero at every eps. The recourse is the overflow end's, scale.
    UnderflowedAxis,
    /// The axis direction has no definite length (zero or sliver).
    DegenerateAxis,
    /// The axis-direction classification escalated or was poisoned.
    AxisEscalated {
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// The turn about the placed axis was not minted as a rigid
    /// motion: its angle or axis point is not a finite number.
    Turn(geom_core::RigidMotionError),
    /// The revolve angle is definitely degenerate: zero (or sliver) at
    /// tolerance, metered at the profile's maximum radial extent.
    DegenerateAngle,
    /// A partial angle reached (or exceeded) the full period at
    /// tolerance: an exactly-full revolve must say [`Revolution::Full`].
    FullRangeAngle,
    /// The angle classification escalated or was poisoned.
    AngleEscalated {
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// A profile vertex lies definitely on the other side of the axis
    /// from the profile's widest reach: the profile crosses the axis
    /// (the half-plane check).
    VertexCrossesAxis {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the vertex.
        vertex_index: usize,
    },
    /// A profile vertex's radial distance landed in the sliver band —
    /// a micro-radius revolve is a genuine sliver (ratified case
    /// split), surfaced as this typed error rather than escalated.
    SliverRadius {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the vertex.
        vertex_index: usize,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// **A wall's premise did not hold**: a step read something of the
    /// validated profile that its validation had decided otherwise. A
    /// sphere's wall holds its arc's radius, whose witness
    /// ([`geom::Radius::new`]) is minted on the run's band, the band the
    /// profile's own gate decided that radius positive on
    /// (`profile::Gate::ArcRadius`), so the mint refusing is a kernel defect and not a
    /// limit of the input; likewise a vertex's distance from the axis
    /// that is no finite length, and a spheroid's radii, which are its
    /// arc's semi-axes. Carries no recourse.
    WallInvariant {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the wall's segment.
        segment_index: usize,
        /// The premise that did not hold.
        detail: &'static str,
    },
    /// **A cylinder wall has no radius its surface can hold**: the
    /// radius is its start vertex's distance from the axis, which the
    /// vertex's classification read zero (a line the band reads parallel
    /// to the axis through a vertex it reads on it: a band whose
    /// escalation edge lies within twice its zero, which no run admits).
    WallRadius {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the wall's segment.
        segment_index: usize,
        /// The mint's refusal.
        refusal: geom::RadiusRefusal,
    },
    /// **A cone wall has no slope its surface can hold**
    /// ([`geom::ConeSlope::new`]): the wall's radial run over its rise,
    /// `|Δr|/|Δz|`, is as wide as a plane's ([`FLAT`]).
    ///
    /// The band reads `Δz` clear of its zero, so a wall gets here by a run
    /// of `4.5·10¹⁵` times its rise or more, as `Flat`. No profile that
    /// validates reaches the mint's other refusals: both deltas are
    /// finite, and the band read both clear of its zero
    /// (`work/germ/the-aperture-guards-decided-negative-arms-are-vacuous-on-a-typed-cone.md`).
    ///
    /// [`FLAT`]: geom::surfaces::cone_slope::FLAT
    WallSlope {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the wall's segment.
        segment_index: usize,
        /// The mint's refusal.
        refusal: geom::ConeSlopeRefusal,
    },
    /// An arc segment's interior definitely dips into `r < 0`: it reaches
    /// its carrier's point of least radius, which lies beyond the axis (a
    /// circle's is `c − r·ê_r`), on a circle centred on the axis or
    /// reaching it, or on any ellipse (`ClearanceDecision::ArcInterior`,
    /// the half-plane check for arc interiors).
    ArcCrossesAxis {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the segment.
        segment_index: usize,
    },
    /// A segment's axis-clearance classification escalated: its margin
    /// landed in the sliver band or was poisoned. The revolve builds it
    /// only from the escalation of `decision`'s own decide, so `source`
    /// carries `decision.erased()`.
    SliverAxisClearance {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the segment.
        segment_index: usize,
        /// The classification that escalated.
        decision: ClearanceDecision,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// An arc whose circle reaches the axis within the band of
    /// tangency ends on the axis at neither the apexes of the sheet its
    /// circle sweeps nor the horn's one cusp: on the stretch where the
    /// circle runs within the band of the axis, where no sheet's apex is.
    ApexEndOffSheet {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the segment.
        segment_index: usize,
    },
    /// Full revolve of a profile whose axis contact is not made of
    /// contiguous runs of on-axis segments: an isolated on-axis vertex
    /// (or a run-detached one) revolves to a non-manifold solid (D1).
    NonManifoldAxisContact {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the offending vertex.
        vertex_index: usize,
    },
    /// Whether two consecutive axis runs of a full revolve's outer loop
    /// lie apart along the axis escalated: the end of one run, at
    /// `vertex_index`, and the start of the run after it in swept order
    /// sit a sliver apart axially. Which of the two is lower is what
    /// escalated, so the run may be the top one, the filled shell's
    /// stretch then being the one in question.
    /// Unreachable for a profile validated at this run's tolerance (two
    /// runs are non-adjacent segments the simplicity pass decided
    /// apart), so it exists for a profile validated at another ε.
    AxisGapEscalated {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the vertex where the run ends, in swept
        /// order.
        vertex_index: usize,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// Full revolve of a holed profile met a HOLE loop with axis
    /// contact (an on-axis vertex or segment). Unreachable for a
    /// profile validated at this run's tolerance — a hole is strictly
    /// interior to the outer region, interior points are strictly
    /// off-axis under the half-plane gate, and near-axis holes refuse
    /// as [`RevolveError::SliverRadius`] first — so this arm exists
    /// for the tolerance-disagreement case (profile validated at a
    /// different ε than the revolve runs at), surfaced typed rather
    /// than trusted.
    HoleTouchesAxis {
        /// Canonical index of the hole loop.
        loop_index: usize,
    },
    /// The void-insertion door refused a cavity's insertion
    /// ([`topo::insert_void`]). The evidence and destination arms are
    /// unreachable from this construction (every cavity shell is
    /// certified from the profile's own validation before the call, into
    /// the solid the build minted); the revert arm refuses a cavity two
    /// of whose edges lie on one line ([`topo::RevertError`]).
    VoidInsertion {
        /// The pocket whose cavity's insertion refused.
        cavity: CavityOrigin,
        /// The door's refusal.
        source: topo::VoidInsertError,
    },
    /// A cosurface-sharing predicate escalated at a join (the extrude
    /// `CosurfaceEscalated` posture: defense-in-depth, believed
    /// unreachable from validated profiles).
    CosurfaceEscalated {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the join vertex.
        vertex_index: usize,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// The wedge of a latitude (wall–wall) join whose walls are not read to
    /// run on to opposite sides of it ([`topo::edge_faces_run_on`])
    /// escalated at a station of its whole-edge fold
    /// ([`topo::edge_wedge`]): a sliver dihedral,
    /// certifiable as neither a corner nor a smooth join (D2's ratified
    /// text), or, past the class, a corner's sign or a smooth join's
    /// pairing, bend or end (its `escalation`'s rung).
    SliverJoin {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the join vertex.
        vertex_index: usize,
        /// The join's wedge's escalation, whole.
        escalation: geom_brep::WedgeEscalation,
    },
    /// The wedge of a cap–wall meridian rim (or a partial revolve's
    /// cap–cap axis edge) escalated during the upgrade pass, at the rung
    /// its `escalation` names.
    SliverRim {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the rim's segment.
        segment_index: usize,
        /// The rim's wedge's escalation, whole.
        escalation: geom_brep::WedgeEscalation,
    },
    /// Two neighbouring stations of a latitude join's or a cap rim's
    /// whole wedge disagree ([`geom_brep::WedgeVerdict::Mixed`]): a
    /// corner beside a smooth join or two corners of opposite turn
    /// bracket a point in the band no station read; two smooth stations
    /// whose material pairings or ends differ name a material verdict no
    /// station established.
    ///
    /// Defense-in-depth (a typed error for a state no validated profile
    /// reaches, rather than a panic): the join's circle is
    /// carried by a symmetry flow of both surfaces, so every station
    /// reads alike. Reaching this means the inputs carried something a
    /// validated profile cannot, and it is surfaced rather than stored
    /// under a description no reading chose.
    SmoothJoinRefuted {
        /// The edge whose stations disagree.
        edge: EdgeKey,
        /// The readings that disagree ([`geom_brep::MixedStations`]).
        mixed: geom_brep::MixedStations,
    },
    /// A station INSIDE a run of walls (two segments one carrier
    /// holds) sits pinned on the axis (defense-in-depth, a typed error
    /// for a state no validated profile reaches: a wall through an
    /// on-axis station carries on past the
    /// axis, which the half-plane checks refuse first for every
    /// validated profile).
    PinnedRunStation {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the station vertex.
        vertex_index: usize,
    },
    /// The merge a partial turn ends with ([`topo::Body::merge_coplanar_faces`])
    /// cannot read the body the turn built ([failure.taxonomy] row 1,
    /// the input's): a pair of its faces whose margin lies in the band,
    /// a vertex the closing join reads in it, or a run of faces each pair
    /// of which reads one plane but no record of which holds every cell
    /// the merge moves (`topo::MergeCoplanarError::ClassUnheld`). The
    /// size is finer than the run, and the refusal carries the merge's
    /// own recourse. Every
    /// other refusal of that merge is a kernel defect, and the build
    /// panics on it.
    MergeUndecided {
        /// The merge's refusal.
        refusal: Box<topo::MergeCoplanarError>,
    },
    /// An Euler operator or attachment gate refused — including every
    /// D4 ¶2 certification failure
    /// ([`EulerOpError::DescriptionUncertified`]).
    Op {
        /// The operator-layer failure.
        source: EulerOpError,
    },
}

geom_core::decisions! {
    /// What a revolve decides of its angle and its axis.
    pub enum RevolveRead {
        /// The angle's sign, at the profile's widest radius: which way
        /// the sweep runs, a zero refused.
        Angle,
        /// The angle stays short of a full turn.
        AngleHeadroom,
        /// The sketch axis's direction has a length in the sketch plane.
        AxisDirection,
        /// Whether the next axis run of a loop starts past the last's end.
        AxisGap,
        /// Which side of the axis the profile lies on.
        ProfileSide,
    }
}

geom_core::decisions! {
    /// The classifications that place a profile segment against the revolve
    /// axis, each a [`RevolveError::SliverAxisClearance`] when it escalates.
    pub enum ClearanceDecision {
        /// A line's radial run: zero makes its wall a cylinder.
        LineRadial,
        /// A line's axial run: zero makes its wall a plane annulus.
        LineAxial,
        /// An arc centre's distance from the axis: zero makes a sphere, or
        /// an ellipse arc's spheroid.
        ArcCenter,
        /// How far an ellipse arc stands off the spheroid centred on the
        /// axis with one of the arc's principal directions along it, zero
        /// where that is its wall: the centre's distance from the axis,
        /// plus the sine between the nearer direction and the axis at the
        /// semi-axes' difference.
        EllipsePrincipal,
        /// Which of an ellipse arc's principal directions is nearer the
        /// axis, and so has the spheroid's polar radius: the sine from the
        /// axis to the second less the sine to the first, at the greater
        /// semi-axis. Zero: either.
        NearerPrincipal,
        /// Whether an arc whose circle reaches the axis stops short of the
        /// circle's point of least radius: the turn from its start to that
        /// point less its span, at its radius. An ellipse arc's turn is
        /// its eccentric anomaly's, at the lesser semi-axis.
        ArcInterior,
        /// An off-axis arc's circle's reach of the axis: its centre's
        /// distance less its radius, positive a ring torus and otherwise a
        /// spindle sheet. An ellipse's is its centre's distance less its
        /// own reach toward the axis, asked only of an arc whose wall is
        /// not built, and never an escalation.
        ArcReach,
        /// An arc's end on the axis against the apexes of the sheet its
        /// circle sweeps: its distance along the axis from the nearest,
        /// zero where the reading holds it.
        ApexEnd,
    }
}

/// **What keeps an ellipse arc's wall from being a spheroid**
/// ([`RevolveError::EllipseUnbuilt`]), decided past the band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EllipseOffAxis {
    /// The centre is off the axis ([`ClearanceDecision::ArcCenter`]).
    Centre,
    /// The centre is on it, and neither principal direction lies along it
    /// ([`ClearanceDecision::EllipsePrincipal`]).
    Principal,
}

impl ClearanceDecision {
    /// Whether the margin is a size the user chose. The interior's is a
    /// turn. The line runs select the wall's form (zero a cylinder or a
    /// plane annulus, either sign a cone), the centre's distance selects a
    /// sphere (zero) or not, and an ellipse arc's distance from its
    /// spheroid that spheroid or no wall, and the nearer direction one of
    /// the ellipse's two, each passing on any definite sign. The reach is
    /// the distance the circle keeps from the axis, whose sign picks ring
    /// or sheet.
    #[must_use]
    pub const fn sized(self) -> bool {
        matches!(self, Self::ArcReach | Self::ApexEnd)
    }

    /// What the decision asks of the segment, as the noun it is about
    /// and the clause after "at loop {i} segment {j}".
    const fn question(self) -> (&'static str, &'static str) {
        match self {
            Self::LineRadial => ("the line", "runs parallel to the revolve axis"),
            Self::LineAxial => ("the line", "runs square to the revolve axis"),
            Self::ArcCenter => ("the centre of the arc", "lies on the revolve axis"),
            Self::EllipsePrincipal => (
                "the ellipse arc",
                "lies on the spheroid centred on the revolve axis with an axis of the ellipse \
                 along it",
            ),
            Self::NearerPrincipal => (
                "the first axis of the ellipse arc",
                "is nearer the revolve axis's direction than the second",
            ),
            Self::ArcInterior => ("the arc", "keeps its interior off the revolve axis"),
            Self::ArcReach => ("the circle of the arc", "stays clear of the revolve axis"),
            Self::ApexEnd => (
                "the end of the arc on the revolve axis",
                "lies at an apex of the sheet the arc sweeps",
            ),
        }
    }

    /// The ending of this decision's escalation: a size's tolerance
    /// where [`Self::sized`], the lever alone otherwise (D4 ¶1 (i)).
    #[must_use]
    pub fn ending(self, diag: &Indeterminate) -> String {
        let kind = if self.sized() {
            geom_core::EndingKind::Sized(geom_core::COINCIDENCE_RECOURSE)
        } else {
            geom_core::EndingKind::Lever(geom_core::COINCIDENCE_RECOURSE)
        };
        kind.end(diag)
    }
}

impl RevolveError {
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
                    "the revolved body is not a finished body: {}",
                    geom_brep::recourse::read_at(findings, at)
                )
            }
            Self::EmptyProfile => f.write_str(crate::EMPTY_PROFILE),
            Self::EllipseUnbuilt {
                loop_index,
                segment_index,
                off,
            } => write!(
                f,
                "profile loop {loop_index} segment {segment_index} is an ellipse arc {}, whose \
                 wall the kernel does not build yet. Recourse: draw the segment with lines and \
                 circular arcs, or, where it is half the ellipse or less, centre the ellipse on \
                 the revolve axis with one of its axes along it",
                match off {
                    EllipseOffAxis::Centre => "centred off the revolve axis",
                    EllipseOffAxis::Principal => "with neither of its axes along the revolve axis",
                }
            ),
            Self::NonFiniteAxis => write!(
                f,
                "the revolve axis direction has no finite length (a component overflows \
                 the norm or is not a number). {}",
                geom_core::RANGE_ENDING
            ),
            Self::UnderflowedAxis => write!(
                f,
                "the revolve axis direction's length underflowed out of the format: it \
                 measures zero while still naming a direction. {}",
                geom_core::RANGE_ENDING
            ),
            Self::DegenerateAxis => write!(
                f,
                "the revolve axis direction has no definite length (zero or a sliver). \
                 {}",
                geom_core::MOVE_RECOURSE
            ),
            Self::AxisEscalated { source } => write!(
                f,
                "{}",
                source.undecided(
                    "whether the revolve axis has a length",
                    source.lever_ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::Turn(e) => write!(f, "the revolve's turn: {e}"),
            Self::DegenerateAngle => write!(
                f,
                "the revolve angle is zero at tolerance (measured at the profile's widest \
                 radius). {}",
                geom_core::MOVE_RECOURSE
            ),
            Self::FullRangeAngle => f.write_str(
                "the partial revolve angle reaches a full turn at tolerance; an exactly \
                 full revolve uses Revolution::Full",
            ),
            Self::AngleEscalated { source } => write!(
                f,
                "{}",
                source.undecided(
                    "the revolve angle",
                    source.lever_ending(geom_core::COINCIDENCE_RECOURSE)
                )
            ),
            // Definite at ANY magnitude, so the coincidence levers are
            // offered conditionally — the unconditional fix is to move
            // the profile to one side.
            Self::VertexCrossesAxis {
                loop_index,
                vertex_index,
            } => write!(
                f,
                "profile loop {loop_index} vertex {vertex_index} lies definitely on the other \
                 side of the revolve axis from the profile's widest reach, so the profile \
                 crosses the axis, and a revolve takes one that stands on one side of it. \
                 Recourse: move the profile to one side of the axis; if the vertex should \
                 sit exactly on the axis, {}",
                geom_core::COINCIDENCE_RECOURSE
            ),
            Self::SliverRadius {
                loop_index,
                vertex_index,
                source,
            } => write!(
                f,
                "profile loop {loop_index} vertex {vertex_index} sits a sliver away from the \
                 revolve axis: {source}"
            ),
            Self::WallRadius {
                loop_index,
                segment_index,
                refusal,
            } => f.write_str(&refusal.told(format_args!(
                "the wall swept by profile loop {loop_index} segment {segment_index}"
            ))),
            Self::WallSlope {
                loop_index,
                segment_index,
                refusal,
            } => write!(
                f,
                "the cone swept by profile loop {loop_index} segment {segment_index} has no \
                 slope a surface can hold: {refusal}. Recourse: make the segment parallel to the axis, \
                 perpendicular to it, or clearly oblique"
            ),
            Self::WallInvariant {
                loop_index,
                segment_index,
                detail,
            } => write!(
                f,
                "{detail} (profile loop {loop_index}, segment {segment_index}): the revolve \
                 contradicted the profile's validation (a kernel bug); nothing about the \
                 profile needs changing"
            ),
            Self::ArcCrossesAxis {
                loop_index,
                segment_index,
            } => write!(
                f,
                "the arc at profile loop {loop_index} segment {segment_index} dips across \
                 the revolve axis. Recourse: move the profile clear of the axis"
            ),
            Self::SliverAxisClearance {
                loop_index,
                segment_index,
                decision,
                source,
            } => {
                let (noun, clause) = decision.question();
                write!(
                    f,
                    "{}",
                    source.undecided(
                        format_args!(
                            "whether {noun} at loop {loop_index} segment {segment_index} {clause}"
                        ),
                        decision.ending(source),
                    )
                )
            }
            Self::ApexEndOffSheet {
                loop_index,
                segment_index,
            } => write!(
                f,
                "the arc at profile loop {loop_index} segment {segment_index} ends on the \
                 revolve axis where its circle runs along it a hair off tangency, at no apex of \
                 the sheet the circle sweeps. Recourse: end the arc where its circle crosses \
                 the axis, or draw the circle tangent to the axis and end the arc at the \
                 tangent point"
            ),
            Self::NonManifoldAxisContact {
                loop_index,
                vertex_index,
            } => write!(
                f,
                "a full revolve of loop {loop_index} would pinch at vertex {vertex_index}, \
                 where the loop touches the axis outside an on-axis segment. \
                 Recourse: lay that stretch of the loop along the axis, or use a partial \
                 revolve"
            ),
            Self::AxisGapEscalated {
                loop_index,
                vertex_index,
                source,
            } => write!(
                f,
                "{}",
                source.undecided(
                    format_args!(
                        "whether the axis run of loop {loop_index} ending at vertex \
                         {vertex_index} is apart from the next one"
                    ),
                    source.ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::HoleTouchesAxis { loop_index } => write!(
                f,
                "hole loop {loop_index} touches the revolve axis, though the profile was \
                 validated with it strictly inside its outer loop at another tolerance. \
                 Recourse: re-validate the profile at the revolve's tolerance"
            ),
            Self::VoidInsertion { cavity, source } => {
                write!(f, "inserting the cavity of {cavity} refused: {source}")
            }
            Self::CosurfaceEscalated {
                loop_index,
                vertex_index,
                source,
            } => write!(
                f,
                "{}",
                source.undecided(
                    format_args!(
                        "whether the walls meeting at loop {loop_index} vertex {vertex_index} \
                         share one surface"
                    ),
                    source.lever_ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::SliverJoin {
                loop_index,
                vertex_index,
                escalation,
            } => {
                let join = format!("the join at loop {loop_index} vertex {vertex_index}");
                crate::swept::sliver_text(f, &join, *escalation, None, at)
            }
            Self::SliverRim {
                loop_index,
                segment_index,
                escalation,
            } => {
                let rim = format!("the cap rim at loop {loop_index} segment {segment_index}");
                crate::swept::sliver_text(f, &rim, *escalation, None, at)
            }
            Self::SmoothJoinRefuted { edge, mixed } => write!(
                f,
                "along the join {edge}, {mixed}. {}",
                mixed.ending(geom_core::MOVE_RECOURSE, geom_core::KERNEL_DEFECT_ENDING)
            ),
            Self::PinnedRunStation {
                loop_index,
                vertex_index,
            } => write!(
                f,
                "loop {loop_index} vertex {vertex_index} joins two walls of one run but lies \
                 on the axis, so the run's wall has no strut there"
            ),
            // The merge's own sentence names the undecided pair or vertex
            // and its recourse.
            Self::MergeUndecided { refusal } => {
                write!(f, "{}", geom_brep::recourse::read_at(&**refusal, at))
            }
            Self::Op { source } => {
                write!(
                    f,
                    "an Euler operation refused: {}",
                    geom_brep::recourse::read_at(source, at)
                )
            }
        }
    }
}

geom_brep::ended_by_write!(RevolveError);

impl RevolveError {
    /// **The same refusal, each loop it names at `at` of its canonical
    /// index**: for a reader who counts the loops in another order, as a
    /// document counts the ones it writes.
    #[must_use]
    pub fn renumbered(mut self, at: &dyn Fn(usize) -> usize) -> Self {
        match &mut self {
            Self::EllipseUnbuilt { loop_index, .. }
            | Self::VertexCrossesAxis { loop_index, .. }
            | Self::SliverRadius { loop_index, .. }
            | Self::WallInvariant { loop_index, .. }
            | Self::WallRadius { loop_index, .. }
            | Self::WallSlope { loop_index, .. }
            | Self::ArcCrossesAxis { loop_index, .. }
            | Self::SliverAxisClearance { loop_index, .. }
            | Self::ApexEndOffSheet { loop_index, .. }
            | Self::NonManifoldAxisContact { loop_index, .. }
            | Self::AxisGapEscalated { loop_index, .. }
            | Self::HoleTouchesAxis { loop_index }
            | Self::VoidInsertion {
                cavity: CavityOrigin::Hole { loop_index } | CavityOrigin::Pocket { loop_index, .. },
                ..
            }
            | Self::CosurfaceEscalated { loop_index, .. }
            | Self::SliverJoin { loop_index, .. }
            | Self::SliverRim { loop_index, .. }
            | Self::PinnedRunStation { loop_index, .. } => *loop_index = at(*loop_index),
            Self::Band(_)
            | Self::NotFinished { .. }
            | Self::EmptyProfile
            | Self::NonFiniteAxis
            | Self::UnderflowedAxis
            | Self::DegenerateAxis
            | Self::AxisEscalated { .. }
            | Self::Turn(_)
            | Self::DegenerateAngle
            | Self::FullRangeAngle
            | Self::AngleEscalated { .. }
            | Self::SmoothJoinRefuted { .. }
            | Self::MergeUndecided { .. }
            | Self::Op { .. } => {}
        }
        self
    }
}

impl std::error::Error for RevolveError {}

impl From<EulerOpError> for RevolveError {
    fn from(source: EulerOpError) -> Self {
        Self::Op {
            source: source.from_driver(),
        }
    }
}

/// The swept traversal a revolve sweeps: the shared record and the
/// shared builder, re-exported under this module's names.
///
/// Reversed for θ > 0 (module docs). A revolve's wall orientation is
/// decided per wall class (`axis::WallKind`, `axis::classify_segment`)
/// and not per segment, so this verb needs nothing beyond the shared
/// record — unlike `extrude`, which wraps it to add an orientation bit.
///
/// An ellipse arc is one of its kinds: whether the revolve builds its wall
/// is the axis's to say ([`axis::classify_segment`]). A path sweep's turn
/// ([`leg`]) refuses one, and holds the traversal that has none.
pub(super) type SweptSeg<T, E = crate::swept::SweptEllipse<T>> = crate::swept::SweptSeg<T, E>;

/// [`crate::swept::swept_segments`], every kind taken.
pub(super) fn swept_segments<T: Real>(
    lp: &profile::ValidatedLoop<T>,
    reverse: bool,
) -> Vec<SweptSeg<T>> {
    let Ok(segs) = crate::swept::swept_segments(lp, reverse);
    segs
}

/// **A partial revolve's angle `t`, classified** (module docs) at the
/// profile's widest radius `r_max`: definitely nonzero
/// (`RevolveRead::Angle`; its sign is the sweep's sense, and whether the
/// traversals reverse) and definitely short of a full turn
/// (`RevolveRead::AngleHeadroom`, the turn rule).
fn partial_angle_reverses<T: Decide>(t: T, r_max: T, band: Band) -> Result<bool, RevolveError> {
    let (sign, angle) = Extent::decide_signed(RevolveRead::Angle, t, InfSpeed::new(r_max), band)
        .map_err(|e| match e.source().margin.rejected_sign() {
            Some(Sign::Zero) => RevolveError::DegenerateAngle,
            _ => RevolveError::AngleEscalated { source: e.erased() },
        })?;
    let rows = TurnRows::exact(RevolveRead::AngleHeadroom);
    match Period::angle().strictly_partial(rows, angle, Exact::new(r_max), band) {
        Ok(true) => Ok(sign == NonzeroSign::Positive),
        Ok(false) => Err(RevolveError::FullRangeAngle),
        Err(undecided) => Err(RevolveError::AngleEscalated {
            source: undecided.diag.erased(),
        }),
    }
}

/// Revolves a validated profile about an in-sketch-plane axis into one
/// body, a closed solid per region.
///
/// The sketch placement is the profile's own; the axis and angle
/// classify per the module docs' conventions (named trilean predicates
/// throughout). The door ends in its scalar's leaf
/// ([`topo::AtRestPolicy::leaf`]): on success the body is the scalar's
/// leaf, finished at `f64` and `Probe` and tier 2 alone at the box
/// scalars, and a body the leaf refuses is [`RevolveError::NotFinished`].
///
/// # Errors
///
/// [`RevolveError`] — closed and typed: degenerate/sliver axis and
/// angle, half-plane violations, sliver radii, an arc end on the axis
/// at no apex of its sheet, non-manifold axis contact, sliver
/// dihedrals, and every operator/certification
/// refusal.
///
/// # Panics
///
/// On a kernel bug: an edge the operation stored whose own span or
/// winding reads certainly refused at the run's band where it is
/// re-described ([`topo::Body::restate_stored_edge`],
/// [`topo::Body::describe_at_rest`]).
pub fn revolve<T: Decide + topo::AtRestPolicy>(
    profile: &ValidatedProfile<T>,
    axis: RevolveAxis<T>,
    revolution: Revolution<T>,
    tol: Tol,
) -> Result<Revolved<T>, RevolveError> {
    revolve_construction(profile, axis, revolution, tol)?
        .leaf(tol)
        .map_err(|findings| RevolveError::NotFinished { findings })
}

/// **[`revolve`] before its finish**: the built body in construction
/// state, every key kept — what the door's construction decides,
/// without the decisions its finish makes.
pub(crate) fn revolve_construction<T: Decide + topo::AtRestPolicy>(
    profile: &ValidatedProfile<T>,
    axis: RevolveAxis<T>,
    revolution: Revolution<T>,
    tol: Tol,
) -> Result<Revolved<T, Body<T>>, RevolveError> {
    let Classified {
        frame,
        loops,
        classes,
        theta,
        reverse,
        full,
        band,
    } = Classified::of(profile, axis, revolution, tol)?;
    let regions = profile.region_loops();
    if full {
        full::build_full(&frame, regions, &loops, &classes, theta, band, tol)
    } else {
        partial::build_partial(&frame, regions, &loops, &classes, theta, reverse, band, tol)
    }
}

/// **Whether a profile can turn about a line at all**: what [`revolve`]
/// decides of `axis` before it builds anything, and nothing built. A
/// caller offering lines to turn about asks this of each, at the cost of
/// classifying the profile's segments once.
///
/// [`revolve`] builds from these same answers, so a refusal here is its
/// refusal. An `Ok` is not a promise that the turn builds: a wall whose
/// surface cannot be made, a dihedral too shallow to classify, and every
/// operator's own refusal are found by building.
///
/// ```
/// use geom_core::{Point2, Tol, Vec2};
/// use profile::{ConstructedProfile, SketchPlane};
/// use sweep::{Revolution, RevolveAxis, RevolveError, revolve_admits};
///
/// let tol = Tol::witness();
/// let circle = profile::circle(Point2::new(5.0, 0.0), 0.5, tol).expect("a positive radius");
/// let disc = ConstructedProfile::new(SketchPlane::xy(), vec![circle.into()])
///     .validate(tol)
///     .expect("the circle validates");
/// let line = |origin, dir| RevolveAxis { origin, dir };
/// // Clear of the disc, and along its diameter.
/// let y = line(Point2::new(0.0, 0.0), Vec2::new(0.0, 1.0));
/// let x = line(Point2::new(0.0, 0.0), Vec2::new(1.0, 0.0));
/// assert!(revolve_admits(&disc, y, Revolution::Full, tol).is_ok());
/// assert!(matches!(
///     revolve_admits(&disc, x, Revolution::Full, tol),
///     Err(RevolveError::ArcCrossesAxis { .. })
/// ));
/// ```
///
/// # Errors
///
/// [`RevolveError`]: a degenerate axis or angle, a profile on both sides
/// of the axis or too near it to say, and, for a full turn, one that
/// touches it at a point where the solid would pinch.
pub fn revolve_admits<T: Decide>(
    profile: &ValidatedProfile<T>,
    axis: RevolveAxis<T>,
    revolution: Revolution<T>,
    tol: Tol,
) -> Result<(), RevolveError> {
    let Classified {
        frame,
        loops,
        classes,
        full,
        band,
        ..
    } = Classified::of(profile, axis, revolution, tol)?;
    if full {
        full::axis_contact(&frame, &profile.region_loops(), &loops, &classes, band)?;
    }
    Ok(())
}

/// **A profile classified against the axis it turns about**: everything
/// [`revolve_construction`] decides before it builds.
struct Classified<T: Decide> {
    /// The axis's frame, reflected for a profile on the axis's left.
    frame: axis::AxisFrame<T>,
    /// Each loop's swept traversal.
    loops: Vec<Vec<SweptSeg<T>>>,
    /// Each loop's axis-contact classes.
    classes: Vec<axis::LoopClasses<T>>,
    /// The angle swept.
    theta: T,
    /// Whether each outer loop's traversal is reversed.
    reverse: bool,
    /// Whether it is a full turn.
    full: bool,
    /// The run's classification band.
    band: Band,
}

impl<T: Decide> Classified<T> {
    fn of(
        profile: &ValidatedProfile<T>,
        axis: RevolveAxis<T>,
        revolution: Revolution<T>,
        tol: Tol,
    ) -> Result<Self, RevolveError> {
        let band = Band::linear(tol).map_err(RevolveError::Band)?;
        if profile.regions().is_empty() {
            return Err(RevolveError::EmptyProfile);
        }
        let authored = axis::AxisFrame::build(*profile.plane(), &axis, band)?;
        // ---- The side (module docs: axis): a profile to the axis's left
        // builds as the same turn about the reversed axis. ----
        let reach = axis::RadialReach::of(profile, &authored);
        let (frame, revolution) = if reach.lies_left(band) {
            let revolution = match revolution {
                Revolution::Full => Revolution::Full,
                Revolution::Partial(t) => Revolution::Partial(T::zero() - t),
            };
            (authored.reflected(), revolution)
        } else {
            (authored, revolution)
        };

        // ---- Angle classification (module docs), metered at the
        // profile's maximum radial extent (the named lever arm). ----
        let r_max = reach.extent();
        let (theta, reverse, full) = match revolution {
            Revolution::Full => (T::tau(), true, true),
            Revolution::Partial(t) => (t, partial_angle_reverses(t, r_max, band)?, false),
        };

        // ---- Swept traversals + axis-contact classification (canonical
        // error indices carried through the reversal). A FULL revolve's
        // hole loops traverse FORWARD: the stored hole chain is the
        // canonical clockwise traversal, i.e. exactly the reversed chain
        // of the counterclockwise hole-as-outer loop — which is what the
        // +2π sweep expects (module docs: winding). `classify_loop` still
        // receives `reverse = true` for them: its sign un-flip then lands
        // on the hole-as-outer (counterclockwise) direction, whose
        // material-left side is the hole's interior — the cavity solid's
        // own material, which is what each hole builds as before the door
        // reverses it.
        let mut loops: Vec<Vec<SweptSeg<T>>> = Vec::new();
        for region in profile.regions() {
            loops.push(swept_segments(region.outer(), reverse));
            let holes = region.holes().iter();
            loops.extend(holes.map(|hole| swept_segments(hole, reverse && !full)));
        }
        let mut classes = Vec::with_capacity(loops.len());
        for (li, segs) in loops.iter().enumerate() {
            classes.push(axis::classify_loop(segs, &frame, li, reverse, band)?);
        }
        Ok(Self {
            frame,
            loops,
            classes,
            theta,
            reverse,
            full,
            band,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp, clippy::panic)]
mod spheroid_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// **A revolve escalation ends by its decision's kind.** The angle
    /// and the arc's interior (the turn to its circle's point of least
    /// radius) are angles, the axis direction's length is a gauge, and
    /// the line runs, the arc centre, the nearer axis of an ellipse and the
    /// cosurface distance select a form: each ends in the lever alone on
    /// every reading. The arc
    /// circle's reach is a distance it keeps from the axis, an arc end's
    /// distance from its sheet's apex one the profile draws, and the gap
    /// between two axis runs a distance the profile keeps between them:
    /// each offers the tolerance a value gives.
    #[test]
    fn a_revolve_escalation_ends_by_its_decisions_kind() {
        use crate::swept::undecided_fixtures::{LEVER, SIZED, expected, readings};
        let clearances = [
            (
                ClearanceDecision::LineRadial,
                "whether the line at loop 0 segment 2 runs parallel to the revolve axis",
                LEVER,
            ),
            (
                ClearanceDecision::LineAxial,
                "whether the line at loop 0 segment 2 runs square to the revolve axis",
                LEVER,
            ),
            (
                ClearanceDecision::ArcCenter,
                "whether the centre of the arc at loop 0 segment 2 lies on the revolve axis",
                LEVER,
            ),
            (
                ClearanceDecision::EllipsePrincipal,
                "whether the ellipse arc at loop 0 segment 2 lies on the spheroid centred on the \
                 revolve axis with an axis of the ellipse along it",
                LEVER,
            ),
            (
                ClearanceDecision::NearerPrincipal,
                "whether the first axis of the ellipse arc at loop 0 segment 2 is nearer the \
                 revolve axis's direction than the second",
                LEVER,
            ),
            (
                ClearanceDecision::ArcInterior,
                "whether the arc at loop 0 segment 2 keeps its interior off the revolve axis",
                LEVER,
            ),
            (
                ClearanceDecision::ArcReach,
                "whether the circle of the arc at loop 0 segment 2 stays clear of the revolve axis",
                SIZED,
            ),
            (
                ClearanceDecision::ApexEnd,
                "whether the end of the arc on the revolve axis at loop 0 segment 2 lies at an \
                 apex of the sheet the arc sweeps",
                SIZED,
            ),
        ];
        assert_eq!(clearances.map(|(d, ..)| d), ClearanceDecision::ALL);
        type Build = fn(Indeterminate) -> RevolveError;
        let cases: [(geom_core::Predicate, &str, [&str; 3], Build); 5] = [
            (
                RevolveRead::Angle.erased(),
                "the revolve angle",
                LEVER,
                |source| RevolveError::AngleEscalated { source },
            ),
            (
                RevolveRead::AngleHeadroom.erased(),
                "the revolve angle",
                LEVER,
                |source| RevolveError::AngleEscalated { source },
            ),
            (
                RevolveRead::AxisDirection.erased(),
                "whether the revolve axis has a length",
                LEVER,
                |source| RevolveError::AxisEscalated { source },
            ),
            (
                RevolveRead::AxisGap.erased(),
                "whether the axis run of loop 0 ending at vertex 3 is apart from the next one",
                SIZED,
                |source| RevolveError::AxisGapEscalated {
                    loop_index: 0,
                    vertex_index: 3,
                    source,
                },
            ),
            (
                crate::swept::CosurfaceRead::WallLines.erased(),
                "whether the walls meeting at loop 1 vertex 3 share one surface",
                LEVER,
                |source| RevolveError::CosurfaceEscalated {
                    loop_index: 1,
                    vertex_index: 3,
                    source,
                },
            ),
        ];
        let mut built: Vec<(String, RevolveError)> = Vec::new();
        for (name, subject, endings, build) in cases {
            for (source, text) in readings(name).into_iter().zip(expected(subject, endings)) {
                built.push((text, build(source)));
            }
        }
        for (decision, subject, endings) in clearances {
            for (source, text) in readings(decision.erased())
                .into_iter()
                .zip(expected(subject, endings))
            {
                built.push((
                    text,
                    RevolveError::SliverAxisClearance {
                        loop_index: 0,
                        segment_index: 2,
                        decision,
                        source,
                    },
                ));
            }
        }
        for (text, err) in built {
            assert_eq!(
                err.render(geom_brep::recourse::Reading::Build),
                text,
                "{err:?}"
            );
        }
    }

    /// **A latitude join or cap rim's wedge escalation says which
    /// question escalated**: the class is the sliver, neither corner nor
    /// smooth; the bend is a smooth join whose faces' curvature is too
    /// close to call.
    #[test]
    fn a_must_carry_escalation_ends_by_the_reading_that_raised_it() {
        use crate::swept::must_carry_fixtures::{arm, second_order, wedge};
        for (escalation, bend) in [(arm(), false), (wedge(), false), (second_order(), true)] {
            let escalation = escalation.escalation();
            for text in [
                RevolveError::SliverJoin {
                    loop_index: 0,
                    vertex_index: 1,
                    escalation,
                }
                .render(geom_brep::recourse::Reading::Build),
                RevolveError::SliverRim {
                    loop_index: 0,
                    segment_index: 1,
                    escalation,
                }
                .render(geom_brep::recourse::Reading::Build),
            ] {
                assert_eq!(
                    text.contains("curve apart there or share their curvature is undecided: "),
                    bend,
                    "{escalation:?}: {text}"
                );
                assert_eq!(
                    text.contains("is neither a definite corner nor definitely smooth"),
                    !bend,
                    "{escalation:?}: {text}"
                );
            }
        }
    }

    /// **A join or rim whose wedge walk spent its cap is told as the
    /// kernel's limit**, with no lever on the geometry. Mutant: the spent
    /// arm taken out of `sliver_text`.
    #[test]
    fn a_sliver_whose_walk_spent_its_cap_is_the_kernels_limit() {
        let text = RevolveError::SliverRim {
            loop_index: 0,
            segment_index: 1,
            escalation: crate::swept::must_carry_fixtures::spent_span(),
        }
        .render(geom_brep::recourse::Reading::Build);
        assert!(text.ends_with(geom_core::KERNEL_LIMIT_RECOURSE), "{text}");
        assert!(!text.contains(geom_core::COINCIDENCE_RECOURSE), "{text}");
    }

    /// **A join or rim the kernel cannot read is told as the kernel's
    /// limit**, at every rung no lever of the wedge reaches: nothing in it
    /// sends the user to their inputs. Mutant: the ending taken from the
    /// margin at any of them.
    #[test]
    fn a_sliver_at_a_limit_of_the_reading_blames_no_input() {
        use geom_brep::{WedgeEscalation, WedgeRung};
        let diag = Indeterminate {
            margin: geom_core::MarginDiag::INVALID,
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        for rung in [WedgeRung::Normal, WedgeRung::Image, WedgeRung::Span] {
            assert!(rung.is_chart_limit());
            let text = RevolveError::SliverJoin {
                loop_index: 0,
                vertex_index: 1,
                escalation: WedgeEscalation::at(rung, diag),
            }
            .render(geom_brep::recourse::Reading::Build);
            assert!(text.contains(geom_core::NOT_YET_ENDING), "{rung:?}: {text}");
            assert!(!text.contains("Recourse:"), "{rung:?}: {text}");
        }
    }

    /// S6 (two-tolerance, D4 ¶1 addendum): the three revolve pairs —
    /// axis length, angle, and vertex radius — each describe one user
    /// situation across their definite and in-band arms; every arm
    /// carries the shared recourse fragment.
    #[test]
    fn revolve_pairs_carry_the_shared_recourse() {
        let diag = |name| Indeterminate {
            margin: geom_core::MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: name,
            terminal_sliver: false,
        };
        let errors = [
            RevolveError::DegenerateAxis,
            RevolveError::AxisEscalated {
                source: diag(RevolveRead::AxisDirection.erased()),
            },
            RevolveError::DegenerateAngle,
            RevolveError::AngleEscalated {
                source: diag(RevolveRead::Angle.erased()),
            },
            RevolveError::VertexCrossesAxis {
                loop_index: 0,
                vertex_index: 1,
            },
            RevolveError::SliverRadius {
                loop_index: 0,
                vertex_index: 1,
                source: diag(geom::RadiusMint::RevolveVertex.erased()),
            },
        ];
        for e in errors {
            let msg = e.render(geom_brep::recourse::Reading::Build);
            assert_eq!(
                msg.matches(geom_core::COINCIDENCE_RECOURSE).count(),
                1,
                "{msg}"
            );
        }
        // The axis pair has a THIRD arm, and it is deliberately not in
        // the list above: a direction with no finite length is not a
        // coincidence at any tolerance, so the shared recourse is the
        // wrong one to offer and the arm carries its own.
        let msg = RevolveError::NonFiniteAxis.render(geom_brep::recourse::Reading::Build);
        assert_eq!(
            msg.matches(geom_core::COINCIDENCE_RECOURSE).count(),
            0,
            "{msg}"
        );
        assert!(msg.contains("no finite length"), "{msg}");
        assert!(msg.contains(geom_core::RANGE_RECOURSE), "{msg}");
    }
}
