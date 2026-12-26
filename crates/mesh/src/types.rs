//! The [`Mesh`] value and the typed tessellation error.

use geom_core::Point3;
use topo::{EdgeKey, FaceKey, SolidKey, VertexKey};

/// A tessellated body: one shared position buffer, per-face triangle
/// patches, and per-edge boundary polylines.
///
/// Per-face patches stay individually addressable (ratified patch
/// separability — future content-keyed reuse transfers unchanged
/// faces' patches across rebuilds); back-references complete the
/// picking chain triangle→face, segment→edge, endpoint→vertex.
///
/// Contract for a closed input body: the value is **the mesh of a
/// solid** — it carries triangles, every [`FacePatch`] carries some,
/// and every edge of the triangle set is a side of exactly two triangles
/// traversing it in opposite directions: closed and consistently wound
/// at every edge, with no claim about the fan at a vertex.
/// Closure comes by construction: patches of adjacent faces share the
/// same position indices along their common boundary polylines.
/// Emptiness is part of the contract rather than a consequence of it —
/// every closure condition is universal over edges, so a mesh of
/// nothing satisfies all of them by having none.
/// [`crate::validate::check_mesh`] re-derives the whole of it and is
/// what would catch a violation — but **[`fn@crate::tessellate`] does
/// not run it**, so a consumer that needs the contract checked rather
/// than argued has to call it. The fields here are public and hold any
/// triangle set at all, so this is a contract on the value, not a
/// guarantee of the type.
///
/// No `PartialEq`: positions are floats; D9 comparisons are bitwise
/// (compare `f64::to_bits` of positions plus the index/key structure —
/// the determinism suite does exactly that).
#[derive(Clone, Debug)]
pub struct Mesh {
    /// Mesh vertex positions, shared by all patches. Minted in fixed
    /// order: topology vertices (arena order), then per-edge interior
    /// chord points (arena order, `he_plus` direction), then per-face
    /// interior grid points (arena order, row-major).
    pub positions: Vec<Point3<f64>>,
    /// One patch per face, in face-arena iteration order.
    pub patches: Vec<FacePatch>,
    /// One polyline per edge, in edge-arena iteration order.
    pub boundaries: Vec<BoundaryPolyline>,
    /// δ, the chordal tolerance the mesh was tessellated at: what a
    /// refusal of [`crate::read_bounds`] names (`crates/mesh/README.md`
    /// `[mesh.boundary]`).
    pub chordal: f64,
}

/// One face's triangles (indices into [`Mesh::positions`]).
#[derive(Clone, Debug, PartialEq)]
pub struct FacePatch {
    /// The source face (picking back-reference).
    pub face: FaceKey,
    /// The solid the face bounds: [`crate::read_bounds`] reads each
    /// solid's patches apart (`crates/mesh/README.md` `[mesh.boundary]`).
    pub solid: SolidKey,
    /// Triangles with **outward** winding (counterclockwise viewed
    /// from outside the material, per the D1 loop conventions), each
    /// **resolved above the rounding of its own positions**
    /// (`crates/mesh/README.md` `[mesh.winding]`): a normal computed from
    /// a triangle's stored corners points the way its face does, and
    /// would not flip if each coordinate moved by its evaluation
    /// rounding. [`fn@crate::tessellate`] refuses a face with a triangle
    /// that fails this
    /// ([`TessellateError::UnresolvedWinding`]), and
    /// [`crate::validate::check_winding`] re-derives it from a mesh.
    /// Shape is not otherwise promised: a triangle may be thin, and
    /// small beside ε.
    ///
    /// "Outward" means the *material* side, not the chart-normal side.
    /// A face's outward normal is its chart normal with
    /// `topo::Face::sense` folded in, and this contract is
    /// stated in the outward frame: on a face with `sense: false` the
    /// emitted triangles wind CCW about `−chart_normal`. The
    /// tessellator reaches that without consulting the bit on this
    /// path — the winding comes from the loop's stored traversal,
    /// which interior-left already ties to the outward normal (see
    /// `planar`/`trimmed`) — so the guarantee holds for either sense
    /// with no per-consumer correction. Downstream consumers (STL
    /// facet normals, signed volumes) may therefore keep deriving
    /// orientation from this winding alone, and must NOT re-apply the
    /// sense on top of it.
    pub triangles: Vec<[u32; 3]>,
}

/// One edge's chord polyline (indices into [`Mesh::positions`]).
///
/// Runs in the edge's intrinsic (`he_plus`-forward) direction; each
/// consecutive index pair is one mesh boundary segment whose source is
/// [`BoundaryPolyline::edge`]. The first/last indices are the points of
/// [`BoundaryPolyline::start_vertex`] / [`BoundaryPolyline::end_vertex`]
/// bitwise (a full-period self-loop edge repeats its single vertex at
/// both ends).
#[derive(Clone, Debug, PartialEq)]
pub struct BoundaryPolyline {
    /// The source edge (picking back-reference for every segment).
    pub edge: EdgeKey,
    /// Chord point indices, `he_plus`-forward, length ≥ 2.
    pub points: Vec<u32>,
    /// Source vertex of the first point (picking back-reference).
    pub start_vertex: VertexKey,
    /// Source vertex of the last point (picking back-reference).
    pub end_vertex: VertexKey,
}

/// Typed failure of [`fn@crate::tessellate`] (closed enum, D4 ¶3).
#[derive(Clone, Debug, PartialEq)]
pub enum TessellateError {
    /// δ is not a finite, strictly positive number (zero, negative,
    /// NaN, or infinite chordal tolerances are refused, never clamped).
    InvalidChordalTolerance {
        /// The offending value.
        value: f64,
    },
    /// A DESCRIBED NURBS face outside the trimmed-NURBS lane's
    /// certified inventory: an ILLEGAL rational description (a
    /// non-positive/non-finite weight voids the convex-combination
    /// licence — legal rational faces certify through the
    /// quotient-rule arm of `nurbs_cert`), a C⁰-creased direction
    /// (interior knot multiplicity ≥ degree — the interpolation
    /// Taylor bound needs C¹), or a degenerate degree-0 direction.
    /// Partial coverage stated typed beats a dishonest bound (D4).
    UnsupportedNurbsFace {
        /// The offending face.
        face: FaceKey,
        /// WHICH class refused and the real blocker.
        note: &'static str,
    },
    /// A face on a surface kind that no lane meshes: the face is valid, and
    /// its lattice and its certificate are not built. Every kind there is
    /// has a lane, so nothing raises it.
    UnsupportedSurface {
        /// The face.
        face: FaceKey,
        /// Its surface's kind.
        kind: geom::SurfaceKind,
    },
    /// An edge/carrier configuration outside the certified inventory:
    /// an illegal-rational (non-positive weight) or C⁰-kinked
    /// B-spline carrier (legal rational carriers meter through the
    /// quotient-rule sagitta arm of `chords`), a trimmed face missing
    /// its stored pcurve caches, or one whose image is a form its chart
    /// does not mint (a trimmed face whose shape about a singular row
    /// the lane does not mesh refuses [`Self::SphereTrimShape`]
    /// instead). Every chart has a trimmed arm (`trimmed`), and a face
    /// it reaches is constructed there, not refused; the spindle arm is
    /// reached by no door yet
    /// (`work/tesslane/no-door-builds-a-trimmed-spindle-face.md`).
    UnsupportedCurve {
        /// The offending edge.
        edge: EdgeKey,
        /// WHICH tessellation lane the carrier would need and why
        /// this one is not served — human-readable, and
        /// runtime-visible through `Debug`.
        note: &'static str,
    },
    /// A curved face's loops have no reading in one sheet of its chart
    /// (`topo::Body::face_lift`), so the chart lane has no domain to
    /// triangulate: the outer loop or a ring does not close in the chart
    /// (a seamless band, a loop about a pole or apex inside the face), a
    /// ring has no one decided place against the outer loop, or a ringed
    /// spline face's trim is not read in its chart. This is the lane's one
    /// refusal of a loop that does not close: the door's cause, carried
    /// whole.
    DomainUnread {
        /// The offending face.
        face: FaceKey,
        /// Why the door placed no domain. Boxed: the cause is several
        /// times the size of every other arm's payload, and every caller
        /// that holds a `TessellateError` by value pays its largest arm.
        cause: Box<topo::pcurves::RingPlacementError>,
    },
    /// A key referenced by the body's own topology failed to resolve —
    /// corrupt input (unreachable for tier-valid bodies), surfaced
    /// rather than trusted.
    MissingEntity {
        /// A human-readable description of the dangling reference.
        what: &'static str,
    },
    /// A requested resolution overflowed the sanity cap (δ so small
    /// that a single edge or face would need a chord or grid-division
    /// count above ~2²⁴) — refused before allocating.
    ResolutionOverflow {
        /// The computed count that overflowed.
        count: f64,
    },
    /// A chord or grid step reached the count with its sign bit set, or
    /// as NaN: not a length, so no count of it means anything. Every
    /// step the kernel hands the count is derived (`sqrt` of a
    /// non-negative ratio, or an `asin`), so this is a
    /// kernel defect, refused before allocating rather than read as one
    /// chord.
    StepNotPositive {
        /// The span the step was to divide.
        span: f64,
        /// The offending step.
        step: f64,
    },
    /// An emitted triangle's closed-form deviation certificate exceeds
    /// δ (`cert::verdict`) — the
    /// certified-conservative promise could not be established, and an
    /// uncertified mesh is never shipped. A face read over δ is read
    /// again once with one chord more on each of its curved edges, its
    /// run's division one step finer on a rim of a run
    /// (`crate::tessellate`); this is a face still over δ on that second
    /// reading, or one whose bound is a NaN. What else it means is the
    /// lane's:
    ///
    /// - **The chart lane's lattice arms** treat their step as a first
    ///   guess, and a triangle read over δ
    ///   adds a point (`crates/mesh/README.md` `[mesh.sizing]`,
    ///   `crate::correction`). There this is a face whose correction's
    ///   round budget ended (`correction::MAX_CORRECTION_ROUNDS`) with a
    ///   triangle still over δ.
    /// - **The chart lane's walk** (a cylinder or cone face meshed as the
    ///   triangles between its two rows) lays no point and runs no
    ///   correction of its own.
    CertificateExceeded {
        /// The face whose patch failed.
        face: FaceKey,
        /// The closed-form deviation bound of the worst triangle.
        bound: f64,
        /// The requested chordal tolerance δ.
        requested: f64,
    },
    /// A face's constrained triangulation could not be built. Either
    /// the CDT rejected a point (a non-finite or out-of-range chart
    /// coordinate) or a boundary constraint (a side crossing another:
    /// corrupt geometry, or a valid body's chorded loops where δ is
    /// coarse beside a curve), or, on the chart lane, a
    /// point the mesher placed entered at an existing vertex or sat on a
    /// boundary side or a crease link. The lane merges and moves no
    /// point (`crates/mesh/README.md` `[mesh.sizing]`): its lattice
    /// keeps clear of the boundary, and a point that reaches the
    /// triangulation on it all the same refuses the face. So does a face
    /// whose triangles use a side between two shared points more than
    /// twice, which the join cannot make an edge of two triangles
    /// (`join::census`: one id pair laid as two chart edges through a
    /// seam's copies).
    Triangulation {
        /// The face being triangulated.
        face: FaceKey,
    },
    /// A trimmed face's boundary polyline passes EXACTLY through
    /// another boundary chord point of the same loop, inside one of its
    /// segments (a self-touching trim loop): the CDT would realise one
    /// face's constraint through a vertex its neighbour does not share
    /// — a 3-D T-junction no grid-retry can repair. A loop through two
    /// vertices at one point is not this shape ([`Self::PinchWedge`]
    /// is where that one can refuse). The arm is the watertightness
    /// backstop's tripwire, kept typed rather than silent.
    SelfTouchingTrimLoop {
        /// The face whose trim loop touches itself.
        face: FaceKey,
    },
    /// A face's boundary passes several vertices at one point (a
    /// pinch, one vertex per cone of the solid), and a triangle there
    /// lies in a sector of the point that no single pass of the boundary
    /// bounds: in the planar and chart lanes, the sector's two sides
    /// belong to two different passes, as where the boundary crosses
    /// itself at the point or a ring touches its face's outer loop
    /// there.
    PinchWedge {
        /// The face whose boundary meets the point.
        face: FaceKey,
    },
    /// A planar or trimmed face's loops bound no region of its chart:
    /// realised as its triangulation's boundary sides, they traverse no
    /// side an odd number of times, so the even-odd reading marks
    /// nothing inside. The refusal is decided on those parities
    /// (`region::require_a_region`, which says where the sides two
    /// traversals share come from). `tessellate` does not re-validate
    /// tier 3, so a body tier 3 refuses can reach it.
    BoundaryBoundsNoRegion {
        /// The face whose loops bound nothing.
        face: FaceKey,
    },
    /// A planar or trimmed face's loops, chorded at this δ, do not
    /// bound the face: the even-odd fill of their polygons puts the
    /// face on one hand of some sides and on the other hand of the
    /// rest (`region::require_fill_bounds_face`). A ring smaller than
    /// the sag of a chord beside it can land outside its outer loop's
    /// polygon, or inside another ring's, where the fill meshes its
    /// inside as face. A finer δ chords the loops closer to the curves
    /// and is the lever. A ring wound with its outer loop refuses
    /// [`Self::TrimLoopOrientation`] before the fill, on either lane.
    ChordedLoopsDoNotBoundFace {
        /// The face whose chorded loops do not bound it.
        face: FaceKey,
    },
    /// A planar face's outer loop encloses no area the run's band
    /// decides, so it has no Newell normal to chart the face by
    /// (`planar::chart_frame`): its width — twice its area over its
    /// farthest reach from its first point — is not decided positive
    /// ([`geom_core::OrthoAxis::U`]: a sliver narrower than the
    /// tolerance, a lamina whose walk returns along itself, a loop
    /// chorded onto one line, or every point at one place). Under
    /// [`geom_core::OrthoAxis::V`] the farthest point has no decided
    /// reach off that normal. `error` is the direction door's fact,
    /// carried whole. `tessellate` does not re-validate tier 3, so a
    /// body tier 3 refuses can reach it.
    OuterLoopEnclosesNoArea {
        /// The face whose outer loop encloses no area.
        face: FaceKey,
        /// Which axis refused, and the direction door's reason.
        error: geom_core::OrthonormalizeError,
    },
    /// The run's tolerance cannot form props' linear decision band —
    /// K·ε overflows. A configuration failure of the run rather than a
    /// statement about the body (the twin of
    /// `topo::MassPropsError::Band`), surfaced typed because the shape
    /// door decides against that band.
    ///
    /// Reachable only from the environment: ε within a factor K of
    /// `f64::MAX` (`CAD_TOLERANCE_EPS`), and then on EVERY body, the
    /// empty one included, because the band is minted once at
    /// operation entry (its documented calling convention) rather
    /// than at the first face that decides against it. Minting lazily
    /// would let a body with no face (the empty one) mesh under an ε no
    /// predicate could decide with, and make the refusal depend on face
    /// order; a run configured
    /// past `f64` is refused before it meshes anything, uniformly.
    /// Kept as a typed arm because `Band::linear` is fallible by
    /// contract and `Tol` promises only a finite positive ε.
    Band {
        /// The band construction failure.
        error: geom_core::BandError,
    },
    /// A trimmed face's outer polygon on an analytic chart is oriented
    /// against the orientation its face's `sense` promises
    /// (`geom_brep::PolygonOrientation::of_face`), so it bounds the face's
    /// complement; or, on any chart, a ring is wound with its outer
    /// loop, against the rule that a ring bounds its face from inside and
    /// winds the other way, so the face's loops contradict each other (on
    /// a planar face too: both lanes read it before they fill,
    /// `region::require_ring_against_outer`, on loops that have an
    /// orientation); or, on a trimmed face's chart, a loop whose signed
    /// area reads neither way while
    /// the loops bound a region, so it has no orientation to wind the
    /// face by: decided on the polygon's area reading no sign
    /// (`PolygonOrientation::of_polygon`), after the
    /// boundary's parities have found a side of odd count (`trimmed`'s
    /// `attempt`). Meshing it would ship the complement, or the face
    /// wound inward, as a closed manifold mesh, so it refuses. A valid
    /// body does not reach it; a trimmed face on an analytic chart whose
    /// `sense` disagrees with its loops does (a planar face winds by its
    /// loops, and tier 3's planar check is the guard there:
    /// `LoopRoleInverted`, or `LoopTurnUndecided`, `LoopTurnUncertified` or
    /// `LoopEnclosesNothing` where a loop's turn is not read).
    TrimLoopOrientation {
        /// The face whose trim polygon was refused.
        face: FaceKey,
    },
    /// A face holds both edges of a tie (`[mesh.ties]`: a ring or a slit
    /// of the face) whose chord chains lie on each other within ε without
    /// being one chain bitwise, and the join's census finds a side there
    /// that is not two triangles wound oppositely. The face reads which
    /// edge a triangle side lies on from where the chains fall, so a
    /// triangle can take the other edge's ids. Chording a tie's two edges
    /// alike is not yet built; until it is, this is refused rather than
    /// returned as a mesh `check_mesh` refuses.
    TieChainsApart {
        /// The face holding both edges.
        face: FaceKey,
        /// The tie's two edges.
        edges: [EdgeKey; 2],
    },
    /// A trimmed face's triangle is wound against the face in 3-D: its
    /// normal points into the surface it stands for. The CDT runs in
    /// the chart, so a lattice point inside the UV trim polygon but
    /// past the 3-D chord beside it (within the boundary arc's sagitta)
    /// makes a triangle that folds over that chord (and the chord pass
    /// cuts a chord a boundary point stands in the lens of on the faces
    /// `lens::reads` names). The mesh would
    /// still be closed and manifold, so the per-triangle winding census
    /// refuses it, where the chart lane's fold cure spends its rounds or
    /// at once on a walked face.
    FoldedTriangle {
        /// The face whose patch folds.
        face: FaceKey,
    },
    /// The chord pass's lens read (`crates/mesh/README.md`
    /// `[mesh.sizing]`, the rim-chord rule, on the faces `lens::reads`
    /// names) still finds a boundary point in the lens of a chord of its
    /// face, between the chord and its arc, once its cut rounds are spent
    /// (`lens::MAX_LENS_ROUNDS`).
    ChordLensUncut {
        /// The first face, in arena order, holding such a point.
        face: FaceKey,
        /// The edge whose chord the point stands beside.
        edge: EdgeKey,
    },
    /// A face's patch holds a triangle whose winding is inside the
    /// rounding of its own corner positions: its height over its longest
    /// side does not exceed the winding's rounding allowance at its
    /// coordinate scale (`crates/mesh/README.md` `[mesh.winding]`;
    /// `validate::check_winding` states the measure). A normal computed
    /// from its stored corners is rounding noise, so the face is refused,
    /// not returned.
    ///
    /// Raised in two places, by the one definition
    /// (`validate::resolved_normal`): where a face's patch joins the
    /// mesh, for every lane (the planar lane's, the chart lane's, a patch
    /// the memo answers), and by the chart lane itself as soon as
    /// an attempt holds such a triangle, since none of its retries is
    /// built to resolve one.
    ///
    /// It says what the triangle is, not why. Bodies that reach it: the
    /// plane cap of a frustum whose small rim inherits its cone's columns,
    /// on three boundary chord points, at a δ near `10⁻⁸` of the body;
    /// and, as measured before the chart lane walked a cone face through
    /// its apex with a split straight side, such a face's lattice, on the
    /// apex and two lattice nodes of one column
    /// (`work/tesslane/a-cone-face-met-on-its-axis-meshes-a-triangle-wound-against-it.md`).
    UnresolvedWinding {
        /// The face whose patch holds the triangle.
        face: FaceKey,
        /// The triangle's corners, its height and the allowance that
        /// height does not exceed. Boxed: it is nine coordinates wide,
        /// and the refusal rides in every caller's `Result`.
        unresolved: Box<crate::validate::Unresolved>,
    },
    /// A trimmed face on a chart with singular rows — a sphere's poles,
    /// a cone's apex, a spindle sheet's apexes — whose shape about one
    /// the chart lane does not mesh ([`SphereTrimCause`] names which),
    /// at `edge`, the boundary edge
    /// that shows it. Named for the chart it was first raised on.
    SphereTrimShape {
        /// The refused face.
        face: FaceKey,
        /// The boundary edge the cause is read on.
        edge: EdgeKey,
        /// What the arm cannot mesh.
        cause: SphereTrimCause,
    },
}

/// Why the chart lane refuses a face's shape about a singular row of
/// its chart, a pole of a sphere or an apex of a cone or a spindle sheet
/// ([`TessellateError::SphereTrimShape`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// A Rust caller can already name and match it — `pncad` re-exports
/// `mesh` whole — the Python binding projects it as the error's `note`
/// ([`SphereTrimCause::name`]), and the refusal's sentence states the
/// shape. What a person does with any cause is the same: re-pose or
/// re-author the face so its chart poles are away from its circles.
///
/// **The falsifier is a caller that acts on the cause by itself**: a
/// driver that turns the sphere's chart when it reads `ThroughPole` but
/// splits the face when it reads `BothNappes`. Then carry it and delete
/// this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SphereTrimCause {
    /// An edge's image runs past a singular row that ends the chart's
    /// domain (a sphere's `|v| > π/2`) mid-edge: the lane meets a row's
    /// point only at a loop vertex.
    PastPole,
    /// A projected image whose azimuth speed bound `|p′|/ρ` reads no
    /// positive distance from a singular row's axis over the edge
    /// (`geom_brep::NoSpeedBound::ThroughSingularSet`): no chord schedule
    /// is sized, because none is bounded. A conic's or a line's image
    /// reads its closed form, so it passes through the pole or within
    /// rounding of it. A spline's reads each part of the edge between its
    /// knots and the image's own pieces, halved while the part is wide
    /// against its distance from the axis, so the row run on it is a net
    /// through the axis; no net clear of the axis was found to read it.
    ThroughPole,
    /// The loop has points on both sides of a singular point inside the
    /// chart: a cone face on both nappes, through its apex. The lane
    /// triangulates a cone face in its development, which is one nappe's.
    BothNappes,
    /// Points of a cone face's loop at two chart locations develop to one
    /// point, and the lane cannot tell them apart again: the development
    /// it triangulates the face in (`trimmed`, "The development") rounds
    /// them together, and it re-splits only a run (`trimmed::Run`):
    /// consecutive points along one ruling, beside a neighbour further
    /// along it and a triangle with a corner off the ruling. So: a point
    /// so near the apex, points of two sides, a ruling side so short that
    /// all of it is one point, or two runs and their neighbour as the
    /// three corners of one triangle.
    DevelopedMerge,
    /// A vertex of the loop lies within the run's band of a singular
    /// point, undecided: the lane cannot say whether the loop turns the
    /// face there, which the polygon's sides at that point follow.
    SingularUndecided,
}

impl SphereTrimCause {
    /// The cause as a sortable word.
    pub const fn name(self) -> &'static str {
        match self {
            Self::PastPole => "past_pole",
            Self::ThroughPole => "through_pole",
            Self::BothNappes => "both_nappes",
            Self::DevelopedMerge => "developed_merge",
            Self::SingularUndecided => "singular_undecided",
        }
    }
}

// The human-readable rendering (LIB-DOORS F6 shape): each arm states
// the PROBLEM in tessellation's own vocabulary — δ, chart, walk, trim
// loop, at-rest body — plus the recourse where a caller has one. Arena
// keys are topo-private handles that mean nothing to a person, so an
// arm names the entity by KIND ("a face", "an edge") and spends its
// words on the payload a caller can act on: the note naming the
// unbuilt lane, the counts, the distances. The arms whose own doc says
// no at-rest construction mints them state that they are kernel bugs
// rather than offering a recourse that does not exist.
impl TessellateError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        _at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::InvalidChordalTolerance { value } => write!(
                f,
                "tessellate: chordal tolerance δ = {value:e} is not a finite, \
                 strictly positive length — δ is refused rather than clamped; \
                 ask for a real sag budget",
            ),
            Self::UnsupportedNurbsFace { note, .. } => write!(
                f,
                "tessellate: a NURBS face is outside the trimmed-NURBS lane's \
                 certified inventory — {note}",
            ),
            Self::UnsupportedSurface { kind, .. } => write!(
                f,
                "tessellate: a {} face has no mesh yet. {}",
                kind.name(),
                geom_core::NOT_YET_ENDING,
            ),
            Self::UnsupportedCurve { note, .. } => write!(
                f,
                "tessellate: an edge's carrier is outside the certified \
                 inventory — {note}",
            ),
            Self::DomainUnread { cause, .. } => {
                use topo::pcurves::{ChainSideStop, ChainSideUnread, RingPlacementError as R};
                let ran_out;
                let why = match **cause {
                    R::Gap(_) => {
                        "a loop of it has no lift in the face's chart: an edge of it \
                         stores no chart image, or no element on the joint into it, or \
                         an image its lift does not apply to — the finish completes \
                         them, so a finished body (`topo::finish`) stores every one"
                    }
                    R::OuterOpen { .. } => {
                        "its outer loop does not close in the face's chart: it winds the \
                         chart's period, and the chart lane meshes a region the chart \
                         holds whole. A loop winds it where it is the rim of a band no \
                         seam crosses, where it runs round a pole or apex inside the \
                         face, and where it is the one rim of a face with no other \
                         boundary across the chart"
                    }
                    R::RingOpen { .. } => {
                        "a ring of it does not close in the face's chart: it winds the \
                         chart's period"
                    }
                    R::OuterEmpty => {
                        "its outer loop is a single point, so the face has no outline \
                         and bounds no region to mesh"
                    }
                    R::RingEmpty { .. } => {
                        "a ring of it is one vertex with no edge, which bounds no region \
                         and has no place in the chart; remove the lone vertex"
                    }
                    R::NoShift { .. } => {
                        "no whole number of the chart's periods moves a ring of it inside \
                         its outer loop"
                    }
                    R::Shifts { .. } => {
                        "more than one whole number of the chart's periods moves a ring \
                         of it inside its outer loop"
                    }
                    R::Copies { .. } => {
                        "its outer loop spans more of the chart's periods than the ring \
                         placement tries, or a ring of it lies more periods away than a \
                         32-bit count holds"
                    }
                    R::Undecided { cause, .. } => match cause {
                        ChainSideUnread::InBand(_) => {
                            "where a ring of it lies against its outer loop is undecided: \
                             a point of the ring is within the tolerance band of the outer \
                             loop along the chart"
                        }
                        ChainSideUnread::Stopped(ChainSideStop::Within) => {
                            "where a ring of it lies against its outer loop is undecided: \
                             the outer loop reaches a point of the ring, or no reading \
                             parts them"
                        }
                        ChainSideUnread::Stopped(ChainSideStop::Work(spent)) => {
                            ran_out = format!(
                                "where a ring of it lies against its outer loop is \
                                 undecided: the reading of the outer loop stopped short, \
                                 and {spent}"
                            );
                            &ran_out
                        }
                        ChainSideUnread::Stopped(ChainSideStop::NoWindow) => {
                            "where a ring of it lies against its outer loop is undecided: \
                             no window round a point of the ring has lever arms (it lies \
                             too near a pole or an apex of the chart)"
                        }
                        ChainSideUnread::Stopped(ChainSideStop::NoBracket) => {
                            "where a ring of it lies against its outer loop is undecided: \
                             a value the reading takes has no finite bracket"
                        }
                    },
                    R::SplineTrimUnread { .. } => {
                        "it is a spline face with a ring, and its trim is not read in \
                         its chart"
                    }
                };
                write!(
                    f,
                    "tessellate: a curved face's loops have no reading in one sheet of \
                     its chart, so the chart lane has no domain to mesh — {why}",
                )
            }
            Self::MissingEntity { what } => write!(
                f,
                "tessellate: a key the body's own topology references failed to \
                 resolve ({what}) — a tier-valid body cannot reach this, so the \
                 input is corrupt",
            ),
            Self::ResolutionOverflow { count } => write!(
                f,
                "tessellate: δ is so small that one edge or face would need \
                 {count:e} chords or grid divisions, past the ~2²⁴ sanity cap — \
                 refused before allocating; ask for a coarser δ",
            ),
            Self::StepNotPositive { span, step } => write!(
                f,
                "tessellate: a sizing step of {step:e} reached the count for a \
                 span of {span:e}; a step the kernel derives cannot be negative \
                 or NaN, so this is a kernel defect, not an input to fix",
            ),
            Self::CertificateExceeded {
                bound, requested, ..
            } => write!(
                f,
                "tessellate: a face's worst triangle certifies to only {bound:e} \
                 m of deviation against the requested δ = {requested:e} m — the \
                 conservative promise could not be established, and an \
                 uncertified mesh is never shipped; this is a kernel-side defect \
                 or degenerate geometry",
            ),
            Self::Triangulation { .. } => f.write_str(
                "tessellate: a face's constrained triangulation could not be built — \
                 the CDT rejected a point or a boundary constraint (a non-finite or \
                 out-of-range chart coordinate, or a side crossing another, i.e. \
                 corrupt geometry), or a point the mesher placed landed on an \
                 existing vertex, a boundary side or a crease line, which it neither \
                 merges nor moves",
            ),
            Self::SelfTouchingTrimLoop { .. } => f.write_str(
                "tessellate: a trimmed face's boundary passes exactly through \
                 another chord point of its own trim loop, so the neighbouring \
                 faces would disagree about that vertex — a 3-D T-junction no \
                 grid retry repairs",
            ),
            Self::BoundaryBoundsNoRegion { .. } => f.write_str(
                "tessellate: a face's loops bound no region of its chart — no side of \
                 its boundary, as triangulated, is traversed an odd number of times, \
                 so the even-odd reading marks nothing inside to mesh",
            ),
            Self::ChordedLoopsDoNotBoundFace { .. } => f.write_str(
                "tessellate: a face's loops, chorded at this chordal tolerance, do not \
                 bound it — a ring's polygon lies outside its outer loop's polygon, or \
                 inside another ring's, though its curve is nested as the face says, so \
                 the even-odd fill would mesh a hole's inside as face; a finer chordal \
                 tolerance chords the loops closer to their curves",
            ),
            Self::PinchWedge { .. } => f.write_str(
                "tessellate: a face's boundary passes several vertices at one \
                 point, and a triangle there lies in a sector no single pass of \
                 the boundary bounds: the boundary crosses itself at the point, \
                 or a ring touches the face's outer loop there",
            ),
            Self::OuterLoopEnclosesNoArea { error, .. } => write!(
                f,
                "tessellate: a planar face's outer loop encloses no area the run's \
                 tolerance decides, or the whole face lies within the tolerance of its \
                 first point, so there is no frame to chart it by: it is narrower than \
                 the tolerance, returns along itself, has its chord points on one line \
                 or at one place, or is smaller than the tolerance — {error}",
            ),
            Self::Band { error } => write!(
                f,
                "tessellate: the run's tolerance cannot form the decision band \
                 props classifies with ({error}) — a configuration failure of \
                 the run, not a statement about the body",
            ),
            Self::TrimLoopOrientation { .. } => f.write_str(
                "tessellate: a face's loops in its chart contradict the \
                 face — its outer loop winds against the face's orientation, so it \
                 would bound the face's complement, or a ring winds the same way as \
                 its outer loop, where a ring bounds the face from inside and winds \
                 the other way, or a loop's signed area reads neither way, so it has \
                 no orientation at all; a body whose loops agree with their faces \
                 does not reach this, so it is a defect of the body's loops",
            ),
            Self::TieChainsApart { .. } => f.write_str(
                "tessellate: a face holds both edges of a tie whose chord chains lie \
                 on each other without being one chain bitwise, and its triangles \
                 there do not pair up with its neighbours' — the tie's edges are not \
                 yet chorded alike, so the mesh is refused rather than returned open",
            ),
            Self::ChordLensUncut { .. } => f.write_str(
                "tessellate: the chord pass's lens read still finds a boundary point \
                 between a chord of its face and the chord's arc once its cut rounds \
                 are spent",
            ),
            Self::FoldedTriangle { .. } => f.write_str(
                "tessellate: a trimmed face's triangle folds over the chord beside \
                 it and is wound against the face in 3-D — the mesh would be \
                 closed and wrong, so it is refused",
            ),
            Self::UnresolvedWinding { unresolved, .. } => {
                let crate::validate::Unresolved {
                    corners: [a, b, c],
                    height,
                    allowance,
                } = &**unresolved;
                let at = |p: &[f64; 3]| format!("({:e}, {:e}, {:e})", p[0], p[1], p[2]);
                write!(
                    f,
                    "tessellate: a face's patch holds a triangle whose winding is inside \
                     the f64 rounding of its own corner positions, so its normal would be \
                     rounding noise and the face is refused: its height over its longest \
                     side is {height:e} m, and the rounding allowance at its coordinate \
                     scale ({ulps} f64 epsilons of its farthest corner's distance from the \
                     origin) is {allowance:e} m; its corners are {}, {} and {}",
                    at(a),
                    at(b),
                    at(c),
                    ulps = crate::validate::ROUNDING_ULPS,
                )
            }
            Self::SphereTrimShape { cause, .. } => {
                let what = match cause {
                    SphereTrimCause::PastPole => {
                        "an edge's image runs past a chart pole or apex mid-edge, and \
                         the chart lane meets one only at a loop vertex"
                    }
                    SphereTrimCause::ThroughPole => {
                        "an edge of its boundary passes so near a chart pole or apex that \
                         its image's azimuth speed has no bound to size chords by"
                    }
                    SphereTrimCause::BothNappes => {
                        "its loop runs onto both nappes of a cone, through the apex, and \
                         the chart lane meshes a cone face on one nappe"
                    }
                    SphereTrimCause::DevelopedMerge => {
                        "points of its loop lie so near each other, or one so near the \
                         cone's apex, that the cone's development rounds them to one point, \
                         and the chart lane cannot tell them apart again: it re-splits \
                         only consecutive points along one ruling, beside a neighbour \
                         further along it and a triangle with a corner off the ruling"
                    }
                    SphereTrimCause::SingularUndecided => {
                        "a vertex of its loop lies so near a chart pole or apex that this \
                         run's tolerance band cannot say whether it is one; mesh at the \
                         band the body was built at, or move the vertex off the point"
                    }
                };
                write!(
                    f,
                    "tessellate: a trimmed face is outside the shapes the chart lane \
                     meshes about its chart's poles and apexes — {what}",
                )
            }
        }
    }
}

geom_brep::ended_by_write!(TessellateError);

impl core::error::Error for TessellateError {}
