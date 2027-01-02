//! The extrude operation: a validated profile swept into a closed solid
//! along an extrusion vector `w`: the sketch plane's normal exactly on
//! a depth that does not slide, and otherwise any vector out of the plane
//! ([`Extrusion::Vector`]).
//!
//! Algorithm (Mäntylä §12.3's translational sweep, re-derived under our
//! counterclockwise convention — see the crate docs for the direction
//! conventions this crate owns):
//!
//! 0. **Runs.** Each loop's segments on one carrier are collapsed to
//!    one segment per run (crate README, "Walls: one per run";
//!    `swept::collapse_runs`), so a station inside a run has no entity
//!    in the body: the run's wall is one face and each cap carries it
//!    as one rim edge. Everything below sweeps the collapsed loops.
//!
//!    Steps 1 to 6 build each region of the profile
//!    ([`ValidatedProfile::regions`]) as a solid of its own, with its
//!    own two caps, in one body.
//! 1. **Base lamina.** The outer loop's chain is laid down on the
//!    sketch plane (`mvfs` + a `mev` chain + one closing `mef`), giving
//!    two faces: the seed face (which will be swept and survive as the
//!    **top cap**) keeps the swept-traversal winding; the `mef`-minted
//!    face is the **bottom cap** (reversed winding, outward normal
//!    opposite the extrusion), and receives its cap plane at the
//!    `mef` itself.
//! 2. **Holes.** Each hole is planted in the seed face as a ring
//!    (bridge `mev` + `kemr` — the empty-ring hole-planting state),
//!    grown by a `mev` chain, closed by a `mef` whose transient disc
//!    face is immediately consumed by a same-shell `kfmrh` demoting the
//!    disc loop into the bottom cap. Genus rises by one per hole.
//! 3. **Sweep.** Per loop of the seed face (outer, then rings in
//!    canonical hole order): one strut `mev` per vertex (the
//!    `he1 == he2` case — swept vertex, `ExtrudedPoint` description),
//!    then per segment one side `mef` (the new edge is its **top
//!    rim**, `PlacedSegment` at the translated placement; the new face
//!    is the side wall: a plane, or an arc's cylinder, circular or
//!    elliptic, ruled along `w` — a CONCAVE arc's wall is
//!    minted `sense: false`: its material lies outside the carrier,
//!    against the chart normal), the last `mef` closing against the
//!    first top rim. The original loop survives translated by `w` —
//!    the swept face becomes the top cap.
//! 4. **Joins.** The rule a profile-corner join (a strut) is described
//!    by, stated once here. A strut is minted as scaffolding, since
//!    neither wall exists yet (mint-time `Intersection` is impossible);
//!    once both do it is re-described where it rests, its certified
//!    carrier and interval kept. Walls on one surface key (a circle's
//!    canonical cut, `swept::Join::Cut`) under-determine it, and it
//!    rests as an image in that one chart
//!    ([`topo::Body::describe_at_rest`]). Across two surfaces a strut
//!    that is a row of both walls' charts is stated as that row
//!    (`swept::rest_shared_row`). Where the walls run on to opposite sides
//!    of it ([`topo::edge_faces_run_on`]) they may meet at any angle, and
//!    whether it is a corner is asked by whoever needs it. Of any other
//!    strut the whole wedge decides ([`topo::edge_wedge_description`], the
//!    fold tier 3 reads at every station, levered at the walls' extent;
//!    the code is `swept::rest_by_wedge`, which the cap rims and the
//!    loft's hinges share): a crease is the pair's `Intersection`, restated
//!    through [`topo::Body::restate_stored_edge`]; a smooth join stores
//!    what the must-carry rule demands (jet-determinate ⇒
//!    `TangentIntersection`, under-determined ⇒ the pair's conventional
//!    description at rest); in band ⇒ the typed
//!    [`ExtrudeError::SliverJoin`]; stations that disagree ⇒ the typed
//!    [`ExtrudeError::SmoothJoinRefuted`]. Resting an under-determined
//!    join re-asks the rule over the pair (`describe_at_rest`), which
//!    can still refuse as [`ExtrudeError::Op`] carrying
//!    `RestJoinUndecided` or `RestJoinMixed`.
//! 5. **Top cap.** The seed face's surface (pending since
//!    `mvfs`) is replaced by the translated loop's
//!    cap plane.
//! 6. **Rim upgrades.** With both cap planes in place, every cap–wall
//!    rim edge (bottom and top, outer and ring loops) upgrades to
//!    `Intersection { cap plane, side surface, witness }` through the
//!    same whole-wedge reading as the corner joins (the ratified rim
//!    decision — M2-LOG, 2026-07-19). The witness is the **carrier's
//!    mid-parameter point** (the S2 witness contract: for arc rims the
//!    chord midpoint lies off the carrier by the sagitta, so
//!    `carrier(mid)` is the only honest mint); the certified carrier and
//!    interval are kept verbatim. A smooth rim stores what the
//!    must-carry rule demands, as at step 4's joins; in band ⇒ the typed
//!    [`ExtrudeError::SliverRim`]. Which pairs reach the smooth arm, and
//!    at which K, is stated at `rim_refused`.
//! 7. **One-segment loops.** A loop of one segment is D1's full turn:
//!    one vertex, one self-loop edge. It has no chain to lay down and
//!    no run to close, so it is swept whole where its chain would be
//!    laid — the outer in step 1, a hole in step 2 — FAR rim first
//!    (`swept::build_full_turn`): the seed (an `mvfs` at the far vertex,
//!    or a ring planted there) keeps the top rim, a `mef(Lone)` mints
//!    the wall, the strut runs down to the near vertex, and a self-loop
//!    `mef` there mints the bottom cap (a hole's disc, demoted by
//!    `kfmrh` as in step 2). Both strut halves bound the one wall, so
//!    the strut is the wall's seam and is described as one: on a circular
//!    wall it is where `u_ref` aims, and on an elliptic one, whose `u_ref`
//!    is along the lean, wherever the vertex is. Rims upgrade in step 6
//!    like any other.
//!
//! Everything runs in a fixed, documented order (D9): loops in
//! canonical order, region by region; per loop, struts in traversal
//! order, then side faces, then join classification — except a
//! one-segment loop, swept whole where its chain is laid, which mints
//! its wall before its strut (step 7); finally rim upgrades per loop,
//! per segment, bottom before top. Two calls with identical inputs
//! replay byte-identically.
//!
//! **Cusps.** A cusp joint — the profile's `.cusp()` door's, or a
//! raw-authored joint of the same shape — is swept and described as
//! any other strut (step 4): its walls meet at material wedge 0 (2π on
//! a hole loop). Nothing here reads the profile's record of it
//! ([`profile::ValidatedLoop::cusp_joints`]): the strut is legal
//! because its tangency is jet-determinate, as a π seam's is, and that
//! is read off the body — by step 4's wedge, and by tier 3, which holds
//! a jet-determinate wedge 0 legal.

use geom_core::decision::Escalation;
use topo::construction::Construct;

use geom::Curve3;
use geom::Surface;
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, MappedCurve, MappedSource, WedgeRefusal};
use geom_core::{
    ArcSweep, Band, BandError, Decide, Expression, Indeterminate, Margin, Point2, Point3, Real,
    RigidMotion, Sign, Tol, Vec2, Vec3,
};
use profile::{RegionLoops, SegmentKind, ValidatedLoop, ValidatedProfile};
use topo::construction::{FaceSurface, MevCreated, MevSite};
use topo::{Body, EdgeKey, EulerOpError, FaceKey, ShellKey, SolidKey};

use crate::swept;
use crate::swept::{
    CapEnd, Collapsed, CosurfaceRows, Placing, SweptChord, SweptKind, Unit3, cap_plane, decide,
    face_surface_key, placed_segment_spec, sketch_direction,
};

/// The predicate names this verb's cosurface decision reports under
/// (the side walls of an extrusion: planes from lines, cylinders from
/// arcs).
const SIDE_COSURFACE: CosurfaceRows = crate::swept::SIDE_COSURFACE;

/// How far (and which way) to extrude — the operation's second input.
#[derive(Clone, Copy, Debug)]
pub enum Extrusion<T: Real> {
    /// An explicit extrusion vector in world meters, out of the sketch
    /// plane.
    ///
    /// Every wall is ruled along the vector, however far it leans, and
    /// each cap stays parallel to the sketch plane, so the volume is the
    /// region's area times the vector's normal component. A line sweeps the
    /// plane holding it and the vector. An arc sweeps the cylinder over an
    /// ellipse whose semi-axes are its radius and that radius by the sine of
    /// the vector's angle to the plane; which kind stores it, circular or
    /// elliptic, is a choice of form
    /// ([`Surface::swept_from_circle`]), so no lean refuses for being
    /// slight.
    ///
    /// The normal component must be definitely nonzero (at least `K·ε`): a
    /// vector in the sketch plane is
    /// [`ExtrudeError::DegenerateExtrusion`], one in the band
    /// [`ExtrudeError::ExtrusionEscalated`].
    ///
    /// The shallower a vector is against the plane, the closer its walls
    /// stand. A corner whose walls close refuses at its join
    /// ([`ExtrudeError::SliverJoin`]), an arc whose wall flattens at the
    /// wall ([`ExtrudeError::WallFlattened`]) or at its rim
    /// ([`ExtrudeError::SliverRim`]); walls that share no corner are the
    /// finish's to read ([`ExtrudeError::NotFinished`]).
    Vector(Vec3<T>),
    /// A depth along one side of the sketch plane, and how far the far end
    /// stands sideways of the profile along each of the plane's own axes
    /// (meters): the extrusion vector is `±n · depth + u · slide.x +
    /// v · slide.y`, `n = u × v`, along `+n` for [`ExtrudeSide::Along`].
    /// [`Extrusion::straight`] is the one that does not lean.
    ///
    /// The depth is the distance between the end planes at any slide. A
    /// size is positive and its direction has one home, `side`: a depth
    /// that is not definitely positive refuses —
    /// [`ExtrudeError::DegenerateExtrusion`] near zero,
    /// [`ExtrudeError::NegativeDepth`] below it. The slide leans the walls
    /// as [`Extrusion::Vector`]'s in-plane part does.
    Distance {
        /// The distance between the end planes.
        depth: T,
        /// Which side of the sketch plane it is swept toward.
        side: ExtrudeSide,
        /// The far end's offset along the sketch plane's `u` and `v`.
        ///
        /// `None` where no slide is stated: the walls then stand along the
        /// normal by construction, and nothing asks whether a slide of zero
        /// leans them.
        slide: Option<Vec2<T>>,
    },
}

impl<T: Real> Extrusion<T> {
    /// **An extrusion straight along the sketch plane's normal**, or
    /// against it: a depth whose far end does not slide.
    pub fn straight(depth: T, side: ExtrudeSide) -> Self {
        Self::Distance {
            depth,
            side,
            slide: None,
        }
    }
}

/// **Which side of its sketch plane an extrude goes toward**, against
/// the plane's normal `n = u × v`. A structural choice: no value of the
/// depth selects it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExtrudeSide {
    /// Along `+n`.
    Along,
    /// Along `−n`.
    Against,
}

impl ExtrudeSide {
    /// Both sides.
    pub const ALL: [Self; 2] = [Self::Along, Self::Against];

    /// The other side.
    #[must_use]
    pub fn flipped(self) -> Self {
        match self {
            Self::Along => Self::Against,
            Self::Against => Self::Along,
        }
    }

    /// How a refusal names this side.
    #[must_use]
    pub fn noun(self) -> &'static str {
        match self {
            Self::Along => "along the sketch normal",
            Self::Against => "against the sketch normal",
        }
    }
}

/// Everything [`extrude`] built, keyed: the body plus the handles tests
/// and downstream passes (tessellation, mass properties) address it by.
/// Loops are the profile's canonical ones
/// ([`ValidatedProfile::loops`]).
#[derive(Debug)]
pub struct Extruded<T: topo::AtRestPolicy, B = <T as topo::AtRestPolicy>::Finished> {
    /// The built body, finished ([`topo::AtRestPolicy::finish`]);
    /// construction state (`Body<T>`) inside the builder. A body the finish
    /// turns down refuses the door ([`ExtrudeError::NotFinished`]).
    pub body: B,
    /// Per region of the profile ([`ValidatedProfile::regions`]), the
    /// solid it swept.
    pub regions: Vec<ExtrudedRegion>,
    /// Side walls, per loop, one per run of segments on one carrier
    /// (crate README, "Walls: one per run"), in swept-traversal order
    /// of their first segment. The per-segment and per-vertex views are
    /// [`Extruded::side_faces`] and [`Extruded::strut_edges`].
    pub walls: Vec<Vec<SideWall>>,
    /// Whether the swept traversal runs opposite the canonical one
    /// (`w · n < 0`). The map between the two orders has one home,
    /// [`Extruded::start_vertex`] and the per-segment views; nothing
    /// outside this type spells it.
    pub reversed: bool,
    /// The scalar the body is at.
    pub(crate) scalar: core::marker::PhantomData<fn() -> T>,
}

/// The solid one region of the profile swept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtrudedRegion {
    /// The canonical loops that bound the region, so which of
    /// [`Extruded::walls`] are this solid's.
    pub loops: RegionLoops,
    /// The solid.
    pub solid: SolidKey,
    /// Its single shell.
    pub shell: ShellKey,
    /// The cap at the **far end of the sweep**: the swept face, on
    /// the sketch plane translated by the extrusion vector `w`, its
    /// outward normal along `w`. The name is an end of the sweep, not
    /// a height — `w` is signed against the sketch normal (`−n · depth`
    /// for [`ExtrudeSide::Against`]), so under `w · n < 0` this cap lies on
    /// the `−n` side of the sketch plane. Which cap carries the
    /// profile's canonical winding is a direction convention, stated
    /// once in the [crate docs](crate).
    pub top: FaceKey,
    /// The cap at the **near end of the sweep**: the face on the
    /// sketch plane itself, its outward normal opposite `w`. The name
    /// is an end of the sweep, not a height. Winding, as above: the
    /// [crate docs](crate).
    pub bottom: FaceKey,
}

/// One side wall of an extrusion: the run of profile segments it
/// sweeps, and the strut it begins at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideWall {
    /// The wall face.
    pub face: FaceKey,
    /// The strut (join) edge at the run's leading vertex — the start
    /// vertex of `segments[0]` — joining this wall to the previous
    /// run's, described as the [module docs](mod@crate::extrude)' step 4 says. A
    /// station inside the run (every later segment's start vertex) has
    /// no entity.
    pub strut: EdgeKey,
    /// The CANONICAL segments the wall sweeps (the vocabulary
    /// [`crate::BandWall::segments`] uses), listed in the order the
    /// sweep traverses them — which runs backwards through the
    /// canonical order on a reversed extrusion — wrapping through the
    /// loop's start where the run does. The run's lead (the strut's
    /// vertex) is where the sweep starts `segments[0]`
    /// ([`Extruded::start_vertex`]).
    pub segments: Vec<usize>,
    /// The wall's rim on its region's [`ExtrudedRegion::bottom`] cap: one edge over
    /// the whole run, as the wall is one face.
    pub bottom_rim: EdgeKey,
    /// The wall's rim on its region's [`ExtrudedRegion::top`] cap, one
    /// edge over the run.
    pub top_rim: EdgeKey,
}

/// The swept position of canonical segment `c` of an `n`-segment loop,
/// or the canonical segment at swept position `c` — the map is its own
/// inverse: on a reversed extrusion swept segment `j` retraces
/// canonical segment `n − 1 − j`; otherwise the two coincide. **The one
/// home of the reversal** ([`Extruded::reversed`]).
fn sweep_order(reversed: bool, n: usize, c: usize) -> usize {
    if reversed { n - 1 - c } else { c }
}

impl<T: topo::AtRestPolicy> Extruded<T, Body<T>> {
    /// The built body finished ([`topo::AtRestPolicy::finish`]), every
    /// key kept.
    pub(crate) fn finish(self, tol: Tol) -> Result<Extruded<T>, topo::NotFinished> {
        let Self {
            body,
            regions,
            walls,
            reversed,
            scalar,
        } = self;
        Ok(Extruded {
            body: T::finish(topo::Built::of(body), tol)?,
            regions,
            walls,
            reversed,
            scalar,
        })
    }
}

impl<T: topo::AtRestPolicy, B> Extruded<T, B> {
    /// The CANONICAL vertex where the sweep starts canonical segment
    /// `segment` of an `n`-segment loop: the segment's own start vertex,
    /// or on a reversed extrusion (which traverses each segment from its
    /// end) its end vertex. A wall's strut and a segment's cap vertex
    /// stand there.
    #[must_use]
    pub fn start_vertex(&self, n: usize, segment: usize) -> usize {
        if self.reversed {
            (segment + 1) % n
        } else {
            segment
        }
    }

    /// The side-wall face of every segment, per loop, per CANONICAL
    /// segment: a run's segments read its one wall.
    #[must_use]
    pub fn canonical_side_faces(&self) -> Vec<Vec<FaceKey>> {
        self.walls
            .iter()
            .map(|walls| {
                let n = walls.iter().map(|w| w.segments.len()).sum();
                let mut out = vec![None; n];
                for wall in walls {
                    for &c in &wall.segments {
                        out[c] = Some(wall.face);
                    }
                }
                out.into_iter()
                    .map(|f| f.unwrap_or_else(|| unreachable!("the walls cover every segment")))
                    .collect()
            })
            .collect()
    }

    /// The side-wall face of every segment, per loop, per segment in
    /// swept-traversal order: a run's segments read its one wall.
    #[must_use]
    pub fn side_faces(&self) -> Vec<Vec<FaceKey>> {
        self.canonical_side_faces()
            .into_iter()
            .map(|canonical| {
                let n = canonical.len();
                (0..n)
                    .map(|j| canonical[sweep_order(self.reversed, n, j)])
                    .collect()
            })
            .collect()
    }

    /// The strut (join) edge at every vertex, per loop, per vertex in
    /// swept-traversal order: strut `j` joins the walls of swept
    /// segments `j − 1` and `j`, and a station inside a run has none.
    #[must_use]
    pub fn strut_edges(&self) -> Vec<Vec<Option<EdgeKey>>> {
        self.walls
            .iter()
            .map(|walls| {
                let n = walls.iter().map(|w| w.segments.len()).sum();
                let mut out = vec![None; n];
                for wall in walls {
                    if let Some(&c) = wall.segments.first() {
                        out[sweep_order(self.reversed, n, c)] = Some(wall.strut);
                    }
                }
                out
            })
            .collect()
    }
}

/// Typed failure of [`extrude`] (closed enum, D4 ¶3). Loop indices
/// reference the **canonical** (validated) profile
/// ([`ValidatedProfile::loops`]); vertex/segment indices reference the
/// canonical chain of that loop.
#[derive(Clone, Debug, PartialEq)]
pub enum ExtrudeError {
    /// The run's tolerance could not form a classification band (see
    /// [`BandError`]).
    Band(BandError),
    /// The extruded body is not a finished body
    /// ([`topo::AtRestPolicy::finish`] at the door's end): every finding,
    /// each read through its family.
    NotFinished {
        /// The finish's findings.
        findings: topo::NotFinished,
    },
    /// The profile has no loops: the empty region sweeps nothing.
    EmptyProfile,
    /// A segment is an ellipse arc, whose elliptic cylinder wall is not
    /// built yet
    /// (`work/splinewall/extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment.md`):
    /// the profile may be valid.
    EllipseUnbuilt {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the segment.
        segment_index: usize,
    },
    /// The extrusion is definitely degenerate: the vector's normal
    /// component (or the depth) is coincident with zero at tolerance —
    /// an in-plane vector or a sliver-thin extrusion.
    DegenerateExtrusion,
    /// The depth of an [`Extrusion::Distance`] is definitely negative.
    /// A depth is a size; which way it goes is `side`, so the recourse
    /// is a depth that evaluates positive and the other side. The door
    /// sees the VALUE, not what drove it — a literal, a parameter, an
    /// expression — so the sentence names neither a sign to delete nor
    /// a body the recourse promises.
    NegativeDepth {
        /// The side the refused extrude was written with.
        side: ExtrudeSide,
        /// The depth as the classifier saw it, in metres (an enclosure
        /// at the interval lane), for the sentence only.
        depth: geom_core::MarginDiag,
    },
    /// **The vector flattens an arc's wall**: the wall's section square
    /// to the vector has the arc's radius by the sine of the vector's
    /// angle to the sketch plane as its shorter semi-axis, and the band
    /// does not decide that positive. An arc's counterpart of a corner
    /// that closes ([`ExtrudeError::SliverJoin`]).
    WallFlattened {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the wall's segment.
        segment_index: usize,
        /// What leans the extrusion, which the sentence says how to lessen.
        leans: Leaning,
        /// The mint's refusal ([`Surface::swept_from_circle`]).
        refusal: geom::RadiusRefusal,
    },
    /// The extrusion-vector classification escalated: the normal
    /// component landed in the sliver band or was poisoned (named
    /// predicate on the diagnostic).
    ExtrusionEscalated {
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// A cosurface-sharing predicate escalated at a join: the geometry
    /// is neither definitely one carrier nor definitely two.
    ///
    /// Defense-in-depth: unreachable from
    /// validated profiles, because profile simplicity classifies the
    /// same displacements first — an in-band carrier near-identity
    /// already escalated at the profile gate. Surfaced rather than
    /// trusted.
    CosurfaceEscalated {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the join vertex.
        vertex_index: usize,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// The wedge of a profile-corner join whose walls are not read to run
    /// on to opposite sides of it ([`topo::edge_faces_run_on`]) escalated at
    /// a station of its whole-edge fold ([`topo::edge_wedge`]): a sliver
    /// dihedral,
    /// certifiable as neither a corner nor a smooth join (D2's ratified
    /// text — a conventional description is not an escape hatch from
    /// ill-conditioned geometry), or, past the class, a corner's sign or
    /// a smooth join's pairing, bend or end (its `escalation`'s rung). A
    /// corner definite in the sketch reads so under a vector shallow
    /// enough against its plane.
    SliverJoin {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the join vertex.
        vertex_index: usize,
        /// What leans the extrusion, where it leans
        /// ([`ExtrusionRead::Lean`]): a steeper one then opens the join, and
        /// the sentence says how.
        leans: Option<Leaning>,
        /// The join's wedge's escalation, whole.
        escalation: geom_brep::WedgeEscalation,
    },
    /// The dihedral classification at a cap–wall rim edge escalated
    /// during the rim upgrade pass (module docs, step 6), or, on a rim
    /// whose witness read smooth, a must-carry station's first-order arm
    /// or wedge or its second-order bend did — the rim's counterpart of
    /// [`ExtrudeError::SliverJoin`].
    ///
    /// An arc's rim meets it first of a shallow vector's refusals, at the
    /// whole-edge reading ([`geom_brep::WedgeRung::Span`]): the wall bends
    /// away from the cap within its section's sharpest radius, the arc's by
    /// the square of the sine of the vector's angle to the plane, and that
    /// is short of `K·ε`. No line's rim is known to (`rim_refused`).
    SliverRim {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the rim's segment.
        segment_index: usize,
        /// What leans the extrusion, where it leans
        /// ([`ExtrusionRead::Lean`]): a steeper one then opens the rim, and
        /// the sentence says how.
        leans: Option<Leaning>,
        /// The rim's wedge's escalation, whole.
        escalation: geom_brep::WedgeEscalation,
    },
    /// **A wall's premise did not hold**: a step read something of the
    /// validated profile that its validation had decided otherwise. An
    /// arc's wall is a cylinder whose radius witness
    /// ([`geom::Radius::new`]) is minted on the run's band, the band the
    /// profile's own gate decided that radius positive on
    /// (`profile::Gate::ArcRadius`), so the mint refusing is a kernel defect and not a
    /// limit of the input. Carries no recourse: there is nothing the
    /// caller can change.
    WallInvariant {
        /// Canonical index of the loop.
        loop_index: usize,
        /// Canonical index of the wall's segment.
        segment_index: usize,
        /// The premise that did not hold.
        detail: &'static str,
    },
    /// Two neighbouring stations of a strut's or a cap rim's whole wedge
    /// disagree ([`geom_brep::WedgeVerdict::Mixed`]): a corner beside a
    /// smooth join or two corners of opposite turn bracket a point in the
    /// band no station read; two smooth stations whose material pairings
    /// or ends differ name a material verdict no station established.
    ///
    /// Defense-in-depth: both walls are ruled along a strut, so both
    /// normals are constant along it and every station reads alike; and no
    /// station of a cap rim reads smooth (`rim_refused`), nor does its
    /// corner change turn, the wall leaving the cap to one side. Reaching
    /// this means the inputs carried something a validated profile cannot,
    /// and it is surfaced rather than stored under a description no reading
    /// chose.
    SmoothJoinRefuted {
        /// The strut or rim edge whose stations disagree.
        edge: EdgeKey,
        /// The readings that disagree ([`geom_brep::MixedStations`]).
        mixed: geom_brep::MixedStations,
    },
    /// An Euler operator or attachment gate refused — including every
    /// D4 ¶2 certification failure, which arrives as
    /// [`EulerOpError::DescriptionUncertified`] carrying the certification
    /// report.
    Op {
        /// The operator-layer failure.
        source: EulerOpError,
    },
}

/// **What an extrusion states its lean by**, which is what its refusal can
/// say to change.
///
/// **Not carried to the façade's curated list, by decision**
/// (`scripts/payload-rung-sweep.py`'s disposition row names this paragraph):
/// it picks the words that the refusal ends in, and the caller wrote the
/// extrusion, so it knows which. A carry owes a matchability row and a Python
/// word. The falsifier is a caller that has the refusal and not the extrusion
/// and must branch on this; when the façade carries it, delete this paragraph
/// and the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaning {
    /// The slide of its far end beside a depth ([`Extrusion::Distance`]).
    Slide,
    /// Its vector's part in the sketch plane ([`Extrusion::Vector`]).
    Vector,
}

impl Leaning {
    /// What keeps an arc's wall, or its rim, off its cap.
    const fn steeper_or_larger(self) -> &'static str {
        match self {
            Self::Slide => {
                "slide the far end less or extrude deeper, or make the arc's radius larger"
            }
            Self::Vector => {
                "extrude more steeply out of the sketch plane, or make the arc's radius larger"
            }
        }
    }

    /// What opens a join that a shallow extrusion closes.
    const fn steeper_or_opened(self) -> &'static str {
        match self {
            Self::Slide => {
                "slide the far end less or extrude deeper, open the profile's corner there, or \
                 enlarge an arc that ends at it"
            }
            Self::Vector => {
                "extrude more steeply out of the sketch plane, open the profile's corner there, \
                 or enlarge an arc that ends at it"
            }
        }
    }
}

impl ExtrudeError {
    /// **The same refusal, each loop it names at `at` of its canonical
    /// index**: for a reader who counts the loops in another order, as a
    /// document counts the ones it writes.
    #[must_use]
    pub fn renumbered(mut self, at: &dyn Fn(usize) -> usize) -> Self {
        match &mut self {
            Self::EllipseUnbuilt { loop_index, .. }
            | Self::CosurfaceEscalated { loop_index, .. }
            | Self::SliverJoin { loop_index, .. }
            | Self::WallFlattened { loop_index, .. }
            | Self::SliverRim { loop_index, .. }
            | Self::WallInvariant { loop_index, .. } => *loop_index = at(*loop_index),
            Self::Band(_)
            | Self::NotFinished { .. }
            | Self::EmptyProfile
            | Self::DegenerateExtrusion
            | Self::NegativeDepth { .. }
            | Self::ExtrusionEscalated { .. }
            | Self::SmoothJoinRefuted { .. }
            | Self::Op { .. } => {}
        }
        self
    }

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
                    "the extruded body is not a finished body: {}",
                    geom_brep::recourse::read_at(findings, at)
                )
            }
            Self::EmptyProfile => f.write_str(crate::EMPTY_PROFILE),
            Self::EllipseUnbuilt {
                loop_index,
                segment_index,
            } => write!(
                f,
                "profile loop {loop_index} segment {segment_index} {}",
                swept::ELLIPSE_UNBUILT
            ),
            Self::DegenerateExtrusion => write!(
                f,
                "the extrusion has no definite depth: how far it goes along the sketch plane's \
                 normal is zero or sliver-thin, and a slide along the plane adds nothing to it. \
                 {}",
                geom_core::MOVE_RECOURSE
            ),
            Self::NegativeDepth { side, depth } => write!(
                f,
                "the extrusion depth evaluated to {depth} m, below zero, and a depth is a size: \
                 which side of the sketch plane the extrude goes toward is its side, not a sign. \
                 Recourse: make the depth evaluate positive (its sign comes from whatever drives \
                 it, a literal, a parameter or an expression) and set the side to {}",
                side.flipped().noun()
            ),
            Self::WallFlattened {
                loop_index,
                segment_index,
                leans,
                refusal,
            } => {
                let far = match leans {
                    Leaning::Slide => "under so long a slide for its depth",
                    Leaning::Vector => "along so shallow a vector",
                };
                let wall = format!(
                    "the wall that loop {loop_index} segment {segment_index}'s arc sweeps {far}"
                );
                match refusal.escalation() {
                    Some(source) => write!(
                        f,
                        "{}",
                        source.undecided(
                            format_args!("whether {wall} keeps a positive thickness"),
                            source.ending(leans.steeper_or_larger()),
                        )
                    ),
                    None => f.write_str(&refusal.told(wall)),
                }
            }
            Self::ExtrusionEscalated { source } => write!(
                f,
                "{}",
                source.undecided(
                    "whether the extrusion leaves the sketch plane",
                    source.ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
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
                leans,
                escalation,
            } => {
                let join = format!("the wall join at loop {loop_index} vertex {vertex_index}");
                swept::sliver_text(
                    f,
                    &join,
                    *escalation,
                    leans.map(Leaning::steeper_or_opened),
                    at,
                )
            }
            Self::SliverRim {
                loop_index,
                segment_index,
                leans,
                escalation,
            } => {
                let rim = format!(
                    "the rim where loop {loop_index} segment {segment_index}'s wall meets a cap"
                );
                swept::sliver_text(
                    f,
                    &rim,
                    *escalation,
                    leans.map(Leaning::steeper_or_larger),
                    at,
                )
            }
            Self::WallInvariant {
                loop_index,
                segment_index,
                detail,
            } => write!(
                f,
                "{detail} (profile loop {loop_index}, segment {segment_index}): the extrude \
                 contradicted the profile's validation (a kernel bug); nothing about the \
                 profile needs changing"
            ),
            Self::SmoothJoinRefuted { edge, mixed } => write!(
                f,
                "along the join {edge}, {mixed}. {}",
                mixed.ending(geom_core::MOVE_RECOURSE, geom_core::KERNEL_DEFECT_ENDING)
            ),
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

geom_brep::ended_by_write!(ExtrudeError);

impl std::error::Error for ExtrudeError {}

impl From<EulerOpError> for ExtrudeError {
    fn from(source: EulerOpError) -> Self {
        Self::Op {
            source: source.from_driver(),
        }
    }
}

/// A swept segment plus the wall face it sweeps.
///
/// The traversal itself is [`crate::swept::SweptSeg`], built by
/// [`crate::swept::swept_segments`] like every other verb's; this
/// record wraps it to carry the one thing extrude decides that a
/// traversal does not. Shared bodies see only the chord, through
/// [`SweptChord`] below — which is why the bit can live here without
/// reaching any of them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WallSeg<T: Real> {
    /// The swept traversal record: endpoints, carrier class and
    /// canonical indices, all in swept traversal order.
    pub(crate) chord: swept::SweptSeg<T>,
    /// The wall face's orientation sense (M5 S11): `false` iff the
    /// segment's wall has its material AGAINST the cylinder's chart
    /// normal — exactly the concave arcs. Exact stored structure, not
    /// a numeric decision: the profile's canonical winding is
    /// material-left (outers counterclockwise, holes clockwise), and
    /// an arc's center lies left of its chord traversal iff it turns
    /// counterclockwise — so material sits inside the carrier (chart
    /// normal outward = away from material, sense `true`) iff the
    /// **canonical** turn is `Ccw`, and outside it (concave — chart
    /// normal into material, sense `false`) iff it is `Cw`.
    /// Concavity is a property of the 2-D region against the carrier
    /// circle alone, so the extrusion direction (the swept reversal)
    /// never enters. Line walls face outward by construction:
    /// always `true`.
    pub(crate) wall_sense: geom_brep::FaceSense,
}

/// Builds the swept traversal of one canonical loop and attaches each
/// segment's wall sense.
///
/// The traversal is [`crate::swept::swept_segments`], shared with every
/// verb that sweeps a validated loop. All this adds is
/// [`wall_sense_of`], read off the CANONICAL segment the traversal
/// records, so the bit is the same whichever direction the loop is
/// swept.
///
/// # Errors
///
/// [`swept::EllipseUnbuilt`], of an ellipse arc of the loop.
pub(crate) fn wall_segments<T: Real>(
    lp: &ValidatedLoop<T>,
    reverse: bool,
) -> Result<Vec<WallSeg<T>>, swept::EllipseUnbuilt> {
    let canonical = lp.segments();
    Ok(swept::swept_segments(lp, reverse)?
        .into_iter()
        .map(|chord| WallSeg {
            wall_sense: wall_sense_of(&canonical[chord.canonical_segment]),
            chord,
        })
        .collect())
}

/// The wall sense of one CANONICAL segment ([`WallSeg::wall_sense`]):
/// `false` iff it is a concave arc. An extrude wall's chart normal is
/// the outward radial of its carrier cylinder, so the face's sense is
/// `true` exactly when the material is on the far side of the carrier
/// from the chord — which is [`swept::centre_on_material_side`], the
/// same rule and the same body revolve's arc walls use. Line walls are
/// outward by construction. The rule asks only which side of the chord
/// the centre is on, so it is an ellipse arc's too.
fn wall_sense_of<T: Real>(s: &profile::ValidatedSegment<T>) -> geom_brep::FaceSense {
    match s.kind {
        SegmentKind::Line { .. } => geom_brep::FaceSense::ALONG,
        SegmentKind::Arc { turn, .. } | SegmentKind::Ellipse { turn, .. } => {
            geom_brep::FaceSense::of_same_sense(swept::centre_on_material_side(turn))
        }
    }
}

impl<T: Real> SweptChord<T> for WallSeg<T> {
    /// An ellipse arc is refused at the traversal.
    type Ellipse = core::convert::Infallible;
    fn a(&self) -> Point2<T> {
        self.chord.a
    }
    fn b(&self) -> Point2<T> {
        self.chord.b
    }
    fn kind(&self) -> swept::Traversed<T> {
        self.chord.kind
    }
    fn with_seg(self, f: impl FnOnce(swept::SweptSeg<T>) -> swept::SweptSeg<T>) -> Self {
        Self {
            chord: f(self.chord),
            ..self
        }
    }
    fn seg(&self) -> &swept::SweptSeg<T> {
        &self.chord
    }
}

/// **Which way an extrusion runs, decided once** from what the user
/// wrote: along the sketch normal, or against it, leaned by its part in
/// the sketch plane. Every direction the door stores that the sweep sets
/// (a strut's, a line wall's normal) is read from here, never from points
/// the sweep placed.
#[derive(Clone, Copy, Debug)]
struct Course<T: Real> {
    /// The sweep's unit direction.
    dir: Unit3<T>,
    /// The sweep's in-plane part per unit of its travel along the signed
    /// normal, unbounded, and what states it. `None` where nothing states
    /// one: the direction and the walls are then the sketch frame's. It is
    /// read off how the extrusion is written and never off a number, so a
    /// slide that comes to zero is a lean of nothing.
    lean: Option<(Leaning, Vec3<T>)>,
    /// `dir` points against the sketch normal, which reverses the swept
    /// traversal ([`Extruded::reversed`]).
    reversed: bool,
}

/// The extrusion: its vector, the vector's length, and its course. A
/// depth extrusion's length is its depth, decided positive and swept
/// along a unit normal, so a strut's far end is `q + w` as the sketch
/// wrote it rather than a length read back off `w`.
#[derive(Clone, Copy, Debug)]
struct Sweep<T: Real> {
    w: Vec3<T>,
    length: T,
    course: Course<T>,
}

/// What every loop's sweep reads and none changes: the extrusion, the
/// two stations it runs between, and the run's tolerance.
#[derive(Clone, Copy, Debug)]
struct SweepContext<T: Real> {
    sweep: Sweep<T>,
    /// The sketch plane's rigid frame: the bottom station.
    place: RigidMotion<T>,
    /// The far station: the sketch frame carried by the sweep, its axes
    /// kept and its origin moved by `w`.
    top_place: RigidMotion<T>,
    band: Band,
    tol: Tol,
}

impl<T: Real> Course<T> {
    /// The lean, zero where none is stated.
    fn leaning(self) -> Vec3<T> {
        self.lean.map_or_else(Vec3::zero, |(_, lean)| lean)
    }
}

impl<T: Real> SweepContext<T> {
    fn new(place: RigidMotion<T>, sweep: Sweep<T>, band: Band, tol: Tol) -> Self {
        Self {
            sweep,
            place,
            top_place: place.with_origin(place.origin() + sweep.w),
            band,
            tol,
        }
    }
}

impl<T: Decide> SweepContext<T> {
    /// What leans the extrusion off the sketch normal, where it leans, in
    /// band and undecided included: what a sliver's sentence asks
    /// ([`ExtrusionRead::Lean`]).
    fn leans(self) -> Option<Leaning> {
        let (by, _) = self.sweep.course.lean?;
        let (w, place) = (self.sweep.w, self.place);
        let across = Vec2::new(w.dot(place.u().get()), w.dot(place.v().get()));
        const WHY: &str = "it chooses a sentence's lever alone, and an undecided lean is one";
        geom_core::k_stats::one_sided(ExtrusionRead::Lean, Margin::norm2(across), self.band, WHY)
            .prunes(geom_core::SizedPass::Zero)
            .is_none()
            .then_some(by)
    }
}

/// A strut-edge spec: `ExtrudedPoint` description, straight-line
/// carrier from the bottom point along the sweep's direction,
/// parameterized by arc length over `0..length`.
///
/// Not `revolve::surfaces`'s `revolved_strut_spec`, which mints the
/// same topological edge out of the rotation family: different
/// description, different carrier class, different parameter interval.
/// The two share the role and nothing else, which is why they do not
/// share a name.
fn extruded_strut_spec<T: Real>(
    ctx: SweepContext<T>,
    point: Point2<T>,
    q_bottom: Point3<T>,
) -> EdgeCurveSpec<T> {
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Scaffold(MappedCurve::whole(
            MappedSource::ExtrudedPoint {
                point,
                place: ctx.place.to_affine(),
                vec: ctx.sweep.w,
            },
        )),
        carrier: geom_brep::StatedCurve::new(Curve3::line(q_bottom, ctx.sweep.course.dir.unit())),
        param_start: T::zero(),
        param_end: ctx.sweep.length,
    }
}

geom_core::decisions! {
    /// What an extrude decides of its sweep vector.
    pub enum ExtrusionRead {
        /// The travel along the sketch normal, whose sign orients the
        /// sweep.
        NormalComponent,
        /// The part in the sketch plane, past zero where the extrusion
        /// leans. It decides no geometry: a sliver's refusal asks it, for
        /// its sentence.
        Lean,
    }
}

/// An [`ExtrusionRead`] in band, as the extrude's refusal.
fn extrusion_escalated(escalation: Escalation<ExtrusionRead>) -> ExtrudeError {
    ExtrudeError::ExtrusionEscalated {
        source: escalation.erased(),
    }
}

/// **A depth is a size**: `depth`, decided positive.
///
/// # Errors
///
/// [`ExtrudeError::DegenerateExtrusion`] near zero,
/// [`ExtrudeError::NegativeDepth`] below it, and
/// [`ExtrudeError::ExtrusionEscalated`] in band.
fn depth_is_a_size<T: Decide>(depth: T, side: ExtrudeSide, band: Band) -> Result<(), ExtrudeError> {
    let decided = swept::decide_reported(ExtrusionRead::NormalComponent, Margin::of(depth), band)
        .map_err(extrusion_escalated)?;
    match decided.sign {
        Sign::Positive => Ok(()),
        Sign::Zero => Err(ExtrudeError::DegenerateExtrusion),
        Sign::Negative => Err(ExtrudeError::NegativeDepth {
            side,
            depth: decided.margin,
        }),
    }
}

/// **A sweep that rises `rise` along the signed normal of `place` and
/// moves `across` along its `u` and `v`**, where it states a part across:
/// its length and its course. The rise is decided positive, and is the one
/// length divided by, only to lean the direction.
fn leaned<T: Real>(
    place: RigidMotion<T>,
    rise: T,
    across: Option<(Leaning, Vec2<T>)>,
    reversed: bool,
) -> (T, Course<T>) {
    let along = Unit3::from_frame(place.w());
    let axis = if reversed { along.reversed() } else { along };
    let Some((by, across)) = across else {
        let course = Course {
            dir: axis,
            lean: None,
            reversed,
        };
        return (rise, course);
    };
    let (u, v) = (place.linear().c0, place.linear().c1);
    let lean = u * (across.x / rise) + v * (across.y / rise);
    let length = rise * (T::one() + lean.dot(lean)).sqrt();
    let course = Course {
        dir: Unit3::normalized(axis.get() + lean),
        lean: Some((by, lean)),
        reversed,
    };
    (length, course)
}

/// Loop `loop_index`'s ellipse arc, as an extrude refuses it.
pub(crate) fn ellipse_unbuilt(loop_index: usize) -> impl Fn(swept::EllipseUnbuilt) -> ExtrudeError {
    move |swept::EllipseUnbuilt { segment_index }| ExtrudeError::EllipseUnbuilt {
        loop_index,
        segment_index,
    }
}

/// **Each loop's swept traversal with its wall runs collapsed** to one
/// segment per run (`swept::collapse_runs`: a station inside a run has
/// no entity), decided up front from the segments alone, before
/// anything is minted. A one-segment loop has no run to collapse.
///
/// # Errors
///
/// [`ExtrudeError::EllipseUnbuilt`] of a loop with an ellipse arc, and
/// [`ExtrudeError::CosurfaceEscalated`] at a joint whose cosurface
/// verdict lands in band.
pub(crate) fn loop_runs<T: Decide>(
    profile: &ValidatedProfile<T>,
    reverse: bool,
    band: Band,
) -> Result<Vec<Collapsed<WallSeg<T>>>, ExtrudeError> {
    let mut runs = Vec::new();
    for (li, lp) in profile.loops().enumerate() {
        let segs = wall_segments(lp, reverse).map_err(ellipse_unbuilt(li))?;
        if profile::validate::is_full_turn(&segs) {
            runs.push(Collapsed::whole(segs[0]));
            continue;
        }
        let pair = swept::cosurface_pairs(
            &segs,
            |_| true,
            SIDE_COSURFACE,
            band,
            |j, source| ExtrudeError::CosurfaceEscalated {
                loop_index: li,
                vertex_index: segs[j].chord.canonical_vertex,
                source,
            },
        )?;
        runs.push(swept::collapse_runs(&segs, &pair));
    }
    Ok(runs)
}

/// **A path sweep's line leg** (`crate::path_sweep`): an extrusion along
/// its station's normal by a length decided positive, from the station
/// `place` stands at to the one the translation carries it to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LineLeg<T: Real>(SweepContext<T>);

impl<T: Decide> LineLeg<T> {
    /// The leg from `place` along its normal by `length`.
    ///
    /// # Errors
    ///
    /// [`depth_is_a_size`]'s, for a length that is not definitely positive.
    pub(crate) fn new(
        place: RigidMotion<T>,
        length: T,
        band: Band,
        tol: Tol,
    ) -> Result<Self, ExtrudeError> {
        depth_is_a_size(length, ExtrudeSide::Along, band)?;
        let dir = Unit3::from_frame(place.w());
        let w = dir.get() * length;
        let course = Course {
            dir,
            lean: None,
            reversed: false,
        };
        Ok(Self(SweepContext::new(
            place,
            Sweep { w, length, course },
            band,
            tol,
        )))
    }

    /// The station the leg ends at: its own carried by the translation.
    pub(crate) fn far(self) -> RigidMotion<T> {
        self.0.top_place
    }

    /// The translation the leg carries its station by.
    pub(crate) fn offset(self) -> Vec3<T> {
        self.0.sweep.w
    }
}

impl<T: Decide + topo::AtRestPolicy> LineLeg<T> {
    /// The leg's struts, and its walls where `walled` ([`mint_loop`]).
    ///
    /// # Errors
    ///
    /// [`mint_loop`]'s.
    pub(crate) fn mint(
        self,
        body: &mut Body<T>,
        loop_index: usize,
        lp: &Collapsed<WallSeg<T>>,
        hes: &[topo::HalfEdgeKey],
        qs: &[Point3<T>],
        walled: impl Fn(usize) -> bool,
    ) -> Result<Minted, ExtrudeError> {
        mint_loop(body, self.0, loop_index, lp, hes, qs, walled)
    }
}

/// What sweeping one loop's struts and walls minted, per collapsed
/// segment in swept order ([`mint_loop`]).
pub(crate) struct Minted {
    /// The strut at each segment's start vertex.
    pub(crate) struts: Vec<MevCreated>,
    /// The walls and their top rims, `None` where a wall was not split
    /// off.
    pub(crate) walls: swept::Walls,
}

/// Sweeps one loop of its region's seed face from its ring `hes` (module docs,
/// step 3): one strut per vertex, then one wall per segment for which
/// `walled(j)` holds (`swept::build_walls`), its top rim the far-side
/// edge. A segment that is not walled leaves its strut-to-strut stretch
/// in the seed face, for a later sweep from it to close.
///
/// # Errors
///
/// An operator's refusal, or [`side_surface`]'s.
fn mint_loop<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    ctx: SweepContext<T>,
    loop_index: usize,
    lp: &Collapsed<WallSeg<T>>,
    hes: &[topo::HalfEdgeKey],
    qs: &[Point3<T>],
    walled: impl Fn(usize) -> bool,
) -> Result<Minted, ExtrudeError> {
    let (segs, joins) = (&lp.segs, &lp.joins);
    let n = segs.len();
    let w = ctx.sweep.w;
    let mut struts: Vec<MevCreated> = Vec::with_capacity(n);
    for j in 0..n {
        struts.push(body.mev(
            MevSite::Fan {
                he1: hes[j],
                he2: hes[j],
            },
            qs[j] + w,
            extruded_strut_spec(ctx, segs[j].chord.a, qs[j]),
            ctx.tol,
        )?);
    }
    let walls = swept::build_walls(
        body,
        n,
        |j| struts[j].he_minus,
        |body, j, faces| {
            if !walled(j) {
                return Ok(None);
            }
            let surface = side_surface(body, ctx, segs, joins, faces, (loop_index, j), qs)?;
            let top = placed_segment_spec(&segs[j], ctx.top_place, qs[j] + w, ctx.tol);
            Ok::<_, ExtrudeError>(Some((top, surface)))
        },
        ctx.tol,
    )?;
    Ok(Minted { struts, walls })
}

/// A cap rim's refusal ([`swept::rest_cap_rims`]; module docs, step 6):
/// in band is the typed [`ExtrudeError::SliverRim`].
//
// The must-carry arm: no admitted input is known to reach a smooth rim
// (kept or retired by
// `work/hone/the-arms-the-faces-lever-left-without-a-row.md`). At a rim
// point the wall leans off the cap by an angle whose sine is the
// extrusion's height over at most `|w|`, levered at the faces' extent. A
// LINE's far rim is at least that far, so the product is at least the
// height, past `K·ε`: a corner. An ARC's rim or its image has an end at
// least `|w|/2` from its middle, so it is at least half the height, and
// never Zero; between its stations the `Span` reading refuses a rim whose
// wall bends too sharply ([`ExtrudeError::SliverRim`]). So the pairs that
// would arrive are plane pairs over a line rim, whose `κ_rel` is zero:
// under-determined, and the rim rests as the pair's conventional locus.
fn rim_refused(
    edge: EdgeKey,
    (loop_index, segment_index): (usize, usize),
    leans: Option<Leaning>,
    refusal: WedgeRefusal,
) -> ExtrudeError {
    match refusal {
        WedgeRefusal::InBand(escalation) => ExtrudeError::SliverRim {
            loop_index,
            segment_index,
            leans,
            escalation,
        },
        WedgeRefusal::Mixed(mixed) => ExtrudeError::SmoothJoinRefuted { edge, mixed },
    }
}

/// Extrudes a validated profile into one body, a closed solid per
/// region.
///
/// The sketch placement is the profile's own
/// ([`profile::SketchPlane`]); the extrusion vector or depth
/// is classified against the plane normal per the crate docs' direction
/// conventions. The door runs its operators under one surgery scope
/// (`topo::surgery`), so tier 1 is not re-derived per operator, and ends
/// in its scalar's finish ([`topo::AtRestPolicy::finish`]): a body it
/// refuses (a measured case at `f64`: a near-flat arc side on a tilted plane, where check 7 cannot
/// integrate the cap) is [`ExtrudeError::NotFinished`].
///
/// # Errors
///
/// [`ExtrudeError`] — closed and typed: degenerate or sliver extrusion
/// vectors, an arc's wall that a shallow vector flattens, sliver
/// dihedrals at joins, escalated cosurface
/// decisions, and every operator/certification
/// refusal (D4 ¶2 reports surface inside
/// [`EulerOpError::DescriptionUncertified`]).
///
/// # Panics
///
/// On a kernel bug: an edge the operation stored whose own span or
/// winding reads certainly refused at the run's band where it is
/// re-described ([`topo::Body::restate_stored_edge`],
/// [`topo::Body::describe_at_rest`]).
pub fn extrude<T: Decide + topo::AtRestPolicy>(
    profile: &ValidatedProfile<T>,
    extrusion: Extrusion<T>,
    tol: Tol,
) -> Result<Extruded<T>, ExtrudeError> {
    extrude_construction(profile, extrusion, tol)?
        .finish(tol)
        .map_err(|findings| ExtrudeError::NotFinished { findings })
}

/// **[`extrude`] before its finish**: the built body in construction
/// state, every key kept — what the door's construction decides,
/// without the decisions its finish makes.
pub(crate) fn extrude_construction<T: Decide + topo::AtRestPolicy>(
    profile: &ValidatedProfile<T>,
    extrusion: Extrusion<T>,
    tol: Tol,
) -> Result<Extruded<T, Body<T>>, ExtrudeError> {
    let band = Band::linear(tol).map_err(ExtrudeError::Band)?;
    if profile.regions().is_empty() {
        return Err(ExtrudeError::EmptyProfile);
    }
    // The sketch plane's rigid frame: every station and wall below is
    // this frame placed, carried or turned.
    let place = profile.plane().frame();
    let normal = profile.plane().normal().get();

    // ---- Direction classification (crate docs; named predicates). ----
    let (w, length, course) = match extrusion {
        Extrusion::Distance { depth, side, slide } => {
            depth_is_a_size(depth, side, band)?;
            let reversed = side == ExtrudeSide::Against;
            let stated = slide.map(|slide| (Leaning::Slide, slide));
            let (length, course) = leaned(place, depth, stated, reversed);
            let rise = normal * if reversed { -depth } else { depth };
            let (u, v) = (place.linear().c0, place.linear().c1);
            let across = slide.map_or_else(Vec3::zero, |slide| u * slide.x + v * slide.y);
            (rise + across, length, course)
        }
        Extrusion::Vector(v) => {
            let nc = v.dot(normal);
            let sign = decide(ExtrusionRead::NormalComponent, Margin::of(nc), band)
                .map_err(extrusion_escalated)?;
            let reverse = match sign {
                Sign::Zero => return Err(ExtrudeError::DegenerateExtrusion),
                Sign::Positive => false,
                Sign::Negative => true,
            };
            // In-plane component: read as the vector's sketch
            // coordinates, so no part of `v` along the normal is
            // subtracted back out of it, and a coordinate its expression
            // proves zero is spelled zero: over a box the products of a
            // boxed rise with the frame's components cancel in the
            // expression and not in the value. The Zeros such a
            // coordinate rested on are the vector's and the frame's, and
            // `lean` still reads both.
            let (su, sv) = (place.linear().c0, place.linear().c1);
            let spelled = |c: T| match c.expression().and_then(Expression::proves_zero) {
                Some(_) => T::zero(),
                None => c,
            };
            let (a, b) = (spelled(v.dot(su)), spelled(v.dot(sv)));
            // The travel along the signed normal, decided positive above.
            let rise = if reverse { -nc } else { nc };
            let (length, course) = leaned(
                place,
                rise,
                Some((Leaning::Vector, Vec2::new(a, b))),
                reverse,
            );
            (v, length, course)
        }
    };
    let reverse = course.reversed;
    let sweep = Sweep { w, length, course };
    let ctx = SweepContext::new(place, sweep, band, tol);

    // ---- Swept traversals, each wall run collapsed to one segment
    // (`swept::collapse_runs`: a station inside a run has no entity),
    // and world points, per loop. The runs are decided up front from
    // the segments alone, before anything is minted. ----
    let runs = loop_runs(profile, reverse, ctx.band)?;
    let world = |p: Point2<T>| ctx.place.transform_point(Point3::new(p.x, p.y, T::zero()));
    let points: Vec<Vec<Point3<T>>> = runs
        .iter()
        .map(|lp| lp.segs.iter().map(|s| world(s.chord.a)).collect())
        .collect();

    // ---- Phases 1–2: the start lamina, each region's outer chain and
    // hole rings
    // (`swept::lay_lamina`), one-segment loops swept whole there. ----
    // Under one surgery scope for the whole build: D1's tier-1
    // postcondition is this door's, paid once over the finished body,
    // not once per operator inside it (`topo::surgery`). The tier-2
    // check below is what the door pays, and it subsumes tier 1.
    let mut built = Body::<T>::new();
    let mut body = built.begin_surgery();
    let loops: Vec<&[WallSeg<T>]> = runs.iter().map(|lp| &lp.segs[..]).collect();
    let regions = profile.region_loops();
    let lamina = swept::lay_lamina(
        &mut body,
        ctx.place,
        &regions,
        &loops,
        &points,
        |li| points[li][0] + ctx.sweep.w,
        || FaceSurface::New {
            surface: cap_plane(ctx.place, reverse, CapEnd::Start),
            sense: geom_brep::FaceSense::ALONG,
        },
        |b, li, ring, near_cap| {
            let turn = sweep_full_turn(
                b,
                ctx,
                (li, &runs[li].segs[0]),
                ring,
                points[li][0],
                near_cap,
            )?;
            let swept = LoopSwept::from(&turn);
            Ok::<_, ExtrudeError>((turn, swept))
        },
        ctx.tol,
    )?;
    let swept::Lamina {
        sheets,
        hes: bases,
        mut early,
        ..
    } = lamina;

    // ---- Phase 3 + 4: sweep each loop of the seed faces; classify
    // joins. ----
    let mut walls = Vec::with_capacity(runs.len());
    for (li, (lp, base)) in runs.iter().zip(&bases).enumerate() {
        let swept = match early[li].take() {
            Some(swept) => swept,
            None => sweep_loop(&mut body, ctx, li, lp, base, &points[li])?,
        };
        walls.push(swept.walls);
    }

    // ---- Phase 5: each region's swept face survives as its top cap,
    // on the sketch frame carried by the sweep. ----
    for sheet in &sheets {
        body.set_face_surface(
            sheet.seed.face,
            FaceSurface::New {
                surface: cap_plane(ctx.top_place, reverse, CapEnd::End),
                sense: geom_brep::FaceSense::ALONG,
            },
        )?;
    }

    // ---- Phase 6: rim upgrades (`swept::rest_cap_rims`, module docs —
    // the ratified rim decision): loops in canonical order, segments in
    // swept order, the bottom rim before the top (D9 — fixed order). ----
    let rims: Vec<Vec<Option<swept::CapRims>>> = walls
        .iter()
        .map(|walls| {
            walls
                .iter()
                .map(|w| {
                    Some(swept::CapRims {
                        near: w.bottom_rim,
                        far: Some(w.top_rim),
                    })
                })
                .collect()
        })
        .collect();
    swept::rest_cap_rims(
        &mut body,
        &rims,
        ctx.band,
        ctx.tol,
        |li, j, edge, refusal| {
            let segment = runs[li].segs[j].chord.canonical_segment;
            rim_refused(edge, (li, segment), ctx.leans(), refusal)
        },
        |_, _, _| unreachable!("every extruded segment sweeps a wall"),
    )?;

    body.close_already_checked();
    Ok(Extruded {
        body: built,
        regions: regions
            .into_iter()
            .zip(&sheets)
            .map(|(loops, sheet)| ExtrudedRegion {
                loops,
                solid: sheet.seed.solid,
                shell: sheet.seed.shell,
                top: sheet.seed.face,
                bottom: sheet.start_face,
            })
            .collect(),
        walls,
        reversed: reverse,
        scalar: core::marker::PhantomData,
    })
}

/// Sweeps one loop of its region's seed face: struts, one wall per run
/// ([`mint_loop`]), join classification (module docs, steps 3–4).
/// Returns the walls, in swept order.
fn sweep_loop<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    ctx: SweepContext<T>,
    loop_index: usize,
    lp: &Collapsed<WallSeg<T>>,
    hes: &[topo::HalfEdgeKey],
    qs: &[Point3<T>],
) -> Result<LoopSwept, ExtrudeError> {
    let segs = &lp.segs;
    let n = segs.len();
    let Minted { struts, walls } = mint_loop(body, ctx, loop_index, lp, hes, qs, |_| true)?;
    // Every segment sweeps a wall, so every one has its face and top rim.
    let Some(faces) = walls.faces.into_iter().collect::<Option<Vec<FaceKey>>>() else {
        unreachable!("every extruded segment sweeps a wall")
    };
    let Some(top_rims) = walls.tops.into_iter().collect::<Option<Vec<EdgeKey>>>() else {
        unreachable!("every extruded segment lays its top rim")
    };

    // Join classification (module docs, step 4): strut j joins the
    // side walls of segments j − 1 and j.
    for (j, strut) in struts.iter().enumerate() {
        let edge = strut.edge;
        swept::rest_join(
            body,
            edge,
            [faces[(j + n - 1) % n], faces[j]],
            ctx.band,
            ctx.tol,
            |refusal| {
                let vertex = segs[j].chord.canonical_vertex;
                join_refused(edge, (loop_index, vertex), ctx.leans(), refusal)
            },
        )?;
    }

    let walls = (0..n)
        .map(|j| SideWall {
            face: faces[j],
            strut: struts[j].edge,
            segments: lp.canonical[j].clone(),
            bottom_rim: body
                .get_half_edge(hes[j])
                .unwrap_or_else(|| {
                    unreachable!(
                        "base half-edge {:?} was minted by this driver and nothing kills it",
                        hes[j]
                    )
                })
                .edge,
            top_rim: top_rims[j],
        })
        .collect();
    Ok(LoopSwept { walls })
}

/// A strut's refusal ([`swept::rest_join`]; module docs, step 4): in
/// band is the typed [`ExtrudeError::SliverJoin`], stations that
/// disagree [`ExtrudeError::SmoothJoinRefuted`].
pub(crate) fn join_refused(
    edge: EdgeKey,
    (loop_index, vertex_index): (usize, usize),
    leans: Option<Leaning>,
    refusal: WedgeRefusal,
) -> ExtrudeError {
    match refusal {
        WedgeRefusal::InBand(escalation) => ExtrudeError::SliverJoin {
            loop_index,
            vertex_index,
            leans,
            escalation,
        },
        WedgeRefusal::Mixed(mixed) => ExtrudeError::SmoothJoinRefuted { edge, mixed },
    }
}

/// Sweeps a one-segment loop (D1's full turn) whose far vertex is the
/// lone vertex of the empty loop `r#loop`, near vertex `q`
/// ([`swept::build_full_turn`], which says why far first): the far rim
/// at the far station, the wall, a strut from the far vertex down to
/// `q`, and the near rim at the sketch frame on `near_cap`. The
/// strut's two halves both bound the wall, a ruling of it through the
/// vertex, so it is the wall's seam and is described as one. Its
/// description and carrier read the translation from the far end back
/// (`vec = −w`), the direction its plus half runs.
fn sweep_full_turn<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    ctx: SweepContext<T>,
    (loop_index, seg): (usize, &WallSeg<T>),
    r#loop: topo::LoopKey,
    q: Point3<T>,
    near_cap: FaceSurface<T>,
) -> Result<swept::FullTurn, ExtrudeError> {
    let wall = side_surface(
        body,
        ctx,
        core::slice::from_ref(seg),
        &[swept::Join::Corner],
        &[None],
        (loop_index, 0),
        &[q],
    )?;
    let far = q + ctx.sweep.w;
    let strut = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Scaffold(MappedCurve::whole(
            MappedSource::ExtrudedPoint {
                point: seg.chord.a,
                place: ctx.top_place.to_affine(),
                vec: Vec3::zero() - ctx.sweep.w,
            },
        )),
        carrier: geom_brep::StatedCurve::new(Curve3::line(
            far,
            ctx.sweep.course.dir.reversed().unit(),
        )),
        param_start: T::zero(),
        param_end: ctx.sweep.length,
    };
    let turn = swept::build_full_turn(
        body,
        r#loop,
        (q, swept::Far::Placed),
        placed_segment_spec(seg, ctx.top_place, far, ctx.tol),
        wall,
        strut,
        placed_segment_spec(seg, ctx.place, q, ctx.tol),
        near_cap,
        ctx.tol,
    )?;
    let wall_key = face_surface_key(body, turn.wall);
    swept::describe_wrap_edge(body, turn.strut, wall_key, ctx.tol)?;
    Ok(turn)
}

impl From<&swept::FullTurn> for LoopSwept {
    /// A one-segment loop's sweep products: one wall, led by the strut,
    /// over the loop's one segment.
    fn from(turn: &swept::FullTurn) -> Self {
        Self {
            walls: vec![SideWall {
                face: turn.wall,
                strut: turn.strut,
                segments: vec![0],
                bottom_rim: turn.near,
                top_rim: turn.far,
            }],
        }
    }
}

/// One loop's sweep products, per segment of the collapsed loop, in
/// swept order (see [`sweep_loop`]).
struct LoopSwept {
    /// The walls.
    walls: Vec<SideWall>,
}

/// **A frame's axes re-chosen among its own**
/// ([`RigidMotion::with_signed_axes`], the one permutation door). Its
/// `None` is two indices naming one axis or an index past the third,
/// which the constant pairs this file passes never are.
fn permuted<T: Real>(frame: RigidMotion<T>, u: (usize, bool), v: (usize, bool)) -> RigidMotion<T> {
    let Some(frame) = frame.with_signed_axes(u, v) else {
        unreachable!("two distinct axes, each one of three")
    };
    frame
}

/// The surface spec of the wall over collapsed segment `j`, from the
/// loop's [`swept::Join`]s and the walls minted so far (`faces`, in
/// segment order). A line is one wall on a fresh plane through its
/// middle: the sketch frame turned onto the segment, its normal the
/// segment's right normal for a material-left loop, tilted about the
/// segment by a vector's lean so it holds the vector, its chart along the
/// swept segment's direction. An arc is one wall on a fresh cylinder
/// (turn-signed axis, crate docs), its frame the sketch frame turned onto
/// the arc's radial at its start vertex and, under a vector, leaned onto it
/// ([`Surface::swept_from_circle`]) — except across a circle's
/// canonical cut ([`swept::Join::Cut`]), where each wall after the
/// first shares its key ([`swept::shared_wall`]). Every arm states the
/// segment's [`WallSeg::wall_sense`]: a concave arc's wall has its
/// material outside the carrier cylinder, against the outward-radial
/// chart normal.
///
/// # Errors
///
/// [`ExtrudeError::WallInvariant`] for an arc whose radius the band no
/// longer reads positive, and [`ExtrudeError::WallFlattened`] for one whose
/// wall a vector flattens to the tolerance.
fn side_surface<T: Decide>(
    body: &Body<T>,
    ctx: SweepContext<T>,
    segs: &[WallSeg<T>],
    joins: &[swept::Join],
    faces: &[Option<FaceKey>],
    (loop_index, j): (usize, usize),
    qs: &[Point3<T>],
) -> Result<FaceSurface<T>, ExtrudeError> {
    let place: Placing<T> = ctx.place.into();
    let sweep = ctx.sweep;
    let course = sweep.course;
    let sense = segs[j].wall_sense;
    if let Some(f) = swept::shared_wall(joins, faces, j) {
        let key = face_surface_key(body, f);
        return Ok(FaceSurface::Shared { key, sense });
    }
    let surface = match segs[j].chord.kind.get() {
        // A line wall's origin is the middle of the wall, from the
        // construction alone: the placed start, half the side's recorded
        // length along its frame-turned director, and half the sweep.
        // It is where the four corners' centroid stood when the wall was
        // fitted to them, to rounding, and where a reader of a face's
        // point expects it; nothing is fitted or read back.
        //
        // The wall's frame is the sketch frame turned onto the segment's
        // director ([`Placing::frame_onto`]), its axes re-chosen among
        // their own so the normal is the right normal the course signs:
        // rigid by construction, so nothing is re-squared. A vector's
        // lean then tilts it about the segment's direction.
        SweptKind::Line { stride } => {
            let length = stride.length();
            let along = place.direction(stride.director());
            let half = T::from_f64(0.5);
            let origin = qs[j] + along.get() * (length * half) + sweep.w * half;
            // Along the normal the frame is turned onto the segment's
            // right normal ([`swept::sketch_right_normal`]): its `u` is
            // that normal placed and its `v` the direction, so the wall
            // is its axes cycled (`u = v`, `v = w`, `w = u`), no axis
            // negated. Against the normal it is turned onto the direction
            // itself: `u` the direction, `w` its left normal placed (the
            // course's), `v` the station's normal reversed. Either way
            // `u` is the direction and `v` the signed sketch normal.
            let wall = if course.reversed {
                permuted(place.frame_onto(stride.director()), (0, false), (2, true))
            } else {
                let turned = place.frame_onto(swept::sketch_right_normal(stride));
                permuted(turned, (1, false), (2, false))
            };
            // Writing the wall frame's axes `(d, m, r)`: `d` the segment's
            // direction, `m` the signed sketch normal, `r` the wall's
            // normal. The extrusion runs along `m + lean`, which the wall
            // holds once `m` turns about `d` toward `m + (lean · r)·r`: so
            // the frame cycled onto `(m, r, d)` is spun toward
            // `(1, lean · r)` and cycled back. A zero lean spins by
            // nothing.
            let about_d = permuted(wall, (1, false), (2, false));
            let tilt = course.leaning().dot(about_d.linear().c1);
            let spun = about_d.spun_toward(Vec2::new(T::one(), tilt));
            let wall = permuted(spun, (2, false), (0, false));
            let frame = geom::Frame::of_motion(&wall.with_origin(origin));
            Surface::Plane { frame }
        }
        SweptKind::Arc { arc, turn, .. } => {
            // The carrier axis line is the arc's centre extruded:
            // `place · (centre, 0)` — the same computation the rim
            // carrier makes, so cylinder and BOTTOM rim circle agree
            // bit-identically. TOP rim centers are computed through
            // `top_place`, the frame with its origin moved by `w`, which
            // places a centre as `R·c + (o + w)` rather than
            // `c_world + w = (R·c + o) + w` — the agreement there is
            // ulp-level, not bitwise (M2 PR 4 review, A7). Certified
            // and deterministic either way: the residual gates bound
            // the drift and identical inputs replay identical bits.
            let c_world = place.point(arc.centre);
            // The sketch frame turned onto the arc's start radial, its
            // normal the turn-signed plane normal (a clockwise turn's frame
            // run back): rigid by construction.
            let turned = place.frame_onto(sketch_direction(&segs[j]));
            let turned = match turn {
                ArcSweep::Cw => turned.reversed_as_difference(),
                ArcSweep::Ccw => turned,
            };
            let turned = turned.with_origin(c_world);
            // The wall comes to exist here, its radius the arc's, which
            // the profile's gate decided positive on this band.
            //
            let segment_index = segs[j].chord.canonical_segment;
            match course.lean {
                // The arc's own circular cylinder.
                None => {
                    let radius = geom::Radius::new(arc.radius, ctx.band).map_err(|_| {
                        ExtrudeError::WallInvariant {
                            loop_index,
                            segment_index,
                            detail: crate::swept::ARC_RADIUS_PAST_THE_BAND,
                        }
                    })?;
                    let frame = geom::Frame::of_motion(&turned);
                    Surface::Cylinder { frame, radius }
                }
                // Ruled along the course, which in the turned frame's axes is
                // `w + lean`, or its reverse where the turn runs the frame
                // against the course.
                Some((leans, lean)) => {
                    let lean = if course.reversed == matches!(turn, ArcSweep::Cw) {
                        lean
                    } else {
                        -lean
                    };
                    let lean = Vec2::new(lean.dot(turned.u().get()), lean.dot(turned.v().get()));
                    let role = geom_core::SizeRole::Computed;
                    Surface::swept_from_circle(turned, arc.radius, lean, role, ctx.band).map_err(
                        |not| ExtrudeError::WallFlattened {
                            loop_index,
                            segment_index,
                            leans,
                            refusal: not.refusal(ctx.band),
                        },
                    )?
                }
            }
        }
    };
    Ok(FaceSurface::New { surface, sense })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// **An extrude escalation ends by its decision's kind.** The
    /// extrusion's components are lengths, and offer the tolerance a
    /// value gives; the cosurface distance selects whether two walls
    /// merge, and ends in the lever alone.
    #[test]
    fn an_extrude_escalation_ends_by_its_decisions_kind() {
        use crate::swept::undecided_fixtures::{LEVER, SIZED, expected, readings};
        for (name, question) in [(
            ExtrusionRead::NormalComponent.erased(),
            "whether the extrusion leaves the sketch plane",
        )] {
            for (source, text) in readings(name).into_iter().zip(expected(question, SIZED)) {
                assert_eq!(
                    ExtrudeError::ExtrusionEscalated { source }
                        .render(geom_brep::recourse::Reading::Build),
                    text
                );
            }
        }
        for (source, text) in readings(crate::swept::CosurfaceRead::SidePlanes.erased())
            .into_iter()
            .zip(expected(
                "whether the walls meeting at loop 0 vertex 4 share one surface",
                LEVER,
            ))
        {
            let err = ExtrudeError::CosurfaceEscalated {
                loop_index: 0,
                vertex_index: 4,
                source,
            };
            assert_eq!(err.render(geom_brep::recourse::Reading::Build), text);
        }
    }

    /// **A strut or cap rim's wedge escalation says which question
    /// escalated**: the class is the sliver, neither corner nor smooth; the
    /// bend is a smooth join whose faces' curvature is too close to call.
    #[test]
    fn a_must_carry_escalation_ends_by_the_reading_that_raised_it() {
        use crate::swept::must_carry_fixtures::{arm, second_order, wedge};
        for (escalation, bend) in [(arm(), false), (wedge(), false), (second_order(), true)] {
            let escalation = escalation.escalation();
            for text in [
                ExtrudeError::SliverJoin {
                    loop_index: 0,
                    vertex_index: 1,
                    leans: None,
                    escalation,
                }
                .render(geom_brep::recourse::Reading::Build),
                ExtrudeError::SliverRim {
                    loop_index: 0,
                    segment_index: 1,
                    leans: None,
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

    /// S6 (two-tolerance, D4 ¶1 addendum): the extrusion pair —
    /// definitely-degenerate (`DegenerateExtrusion`) and in-band
    /// (`ExtrusionEscalated`) — is one user situation; both arms carry
    /// the shared recourse fragment.
    #[test]
    fn extrusion_pair_carries_the_shared_recourse() {
        let msg = ExtrudeError::DegenerateExtrusion.render(geom_brep::recourse::Reading::Build);
        assert_eq!(
            msg.matches(geom_core::COINCIDENCE_RECOURSE).count(),
            1,
            "{msg}"
        );

        let msg = ExtrudeError::ExtrusionEscalated {
            source: Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: ExtrusionRead::NormalComponent.erased(),
                terminal_sliver: false,
            },
        }
        .render(geom_brep::recourse::Reading::Build);
        assert_eq!(
            msg.matches(geom_core::COINCIDENCE_RECOURSE).count(),
            1,
            "{msg}"
        );
    }
}
