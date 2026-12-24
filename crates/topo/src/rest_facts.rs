//! **What tier 3 decided per entity, kept with its verdict**
//! (`docs/DESIGN.md` `[topology.tiers]`): the embedding question reads
//! these and decides none of them.
//!
//! - **An edge's class** ([`EdgeClass`]): what check 4's whole-edge fold
//!   read there, beside a spline face as beside an analytic one.
//! - **Where a crease closes** ([`geom_brep::contact::CreaseCloses`]): the
//!   ends of its edge its two faces close at, as the same fold decided
//!   them.
//! - **A face's run from each edge and vertex of its boundary**
//!   ([`geom_brep::BoundaryStations`]): how far the face runs from that
//!   cell, measured across it and from below. Two faces that share the
//!   cell part over the lesser of their two runs. An edge's are read by
//!   check 2, which reads every certified edge; a vertex's where more
//!   than three edges meet, the only vertices two faces can share
//!   without an edge on them.
//! - **A face's singular vertices**: each pole or apex of its chart that
//!   check 6 placed on a vertex of its boundary.
//! - **A vertex's ties** ([`TiedVertex`]): each pair of its edges that
//!   leave it along one ray, decided apart one order down
//!   ([`crate::tied_vertex`]).
//! - **A vertex's tied faces** ([`TiedFaces`]): each pair of its corners
//!   tangent there, with the side the second stands on over the sector they
//!   share, or why none is kept ([`crate::tied_faces`]).
//! - **A plane face's line edges on its plane**: each that check 5 read
//!   within ε of the face's plane over its span.
//! - **A plane face's vertices on its plane**: each that check 3 read
//!   within ε of the face's plane.
//! - **An edge's end pins**: the carrier's distance from its vertex at
//!   each end, as its re-certification (check 2) decided it.
//!
//! The last three keep, beside the verdict and where the scalar
//! certifies, the residual the check decided zero and how it was decided
//! ([`HeldResidual`], [`geom_brep::Recorded`]), so a read that needs two of them
//! at one point composes them and decides the sum once at its own level.
//! None is decided again here.
//!
//! Every fact is keyed by entity and is a fact of the shape up to
//! isometry, so a finished body moved by one keeps them, a tie's and a
//! tied pair of faces' directions moved with it and, under a reflection,
//! their sides read off the image's reversed loops ([`Tier3Facts::moved`]).

use std::collections::BTreeMap;
use std::sync::Arc;

use geom_core::Lever;
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};

/// **An edge's wedge as check 4 passed it**: the three verdicts a body
/// at rest can hold. A lamina, a mixed edge and an in-band reading
/// refuse at tier 3, so no kept class names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeClass {
    /// A corner along the whole edge, of this turn.
    Crease(geom_brep::Convexity),
    /// The wedge is π: the faces leave the edge in one tangent plane, to
    /// opposite sides.
    Seam,
    /// The wedge is 0 or 2π: the faces leave the edge in one tangent
    /// plane to one side, separating at second order.
    End(geom_brep::WedgeEnd),
}

impl EdgeClass {
    /// The class of a verdict check 4 passes; `None` for one it refuses.
    pub(crate) fn of(verdict: geom_brep::WedgeVerdict) -> Option<Self> {
        use geom_brep::WedgeVerdict as V;
        match verdict {
            V::Crease { convexity, .. } => Some(Self::Crease(convexity)),
            V::Seam { .. } => Some(Self::Seam),
            V::End { end, .. } => Some(Self::End(end)),
            V::Lamina | V::Mixed(_) | V::InBand(_) => None,
        }
    }
}

/// **Two sides that leave a vertex along one ray, decided apart one
/// order down**: the vertex analogue of [`EdgeClass::End`]. The second
/// side stands past the first toward [`Self::across`] by
/// `κ_rel·s²/2` at a distance `s` along [`Self::ray`], that sagitta
/// decided past the band at [`Self::arm`]. Where the two sides are one face's corner
/// the face is the horn between them or everything but it
/// ([`Self::horn`]).
#[derive(Clone, Copy, Debug)]
pub struct TiedVertex<T: geom_core::Real> {
    pub(crate) sides: [HalfEdgeKey; 2],
    pub(crate) edges: [EdgeKey; 2],
    /// Whether each side leaves the vertex at its edge's start (it is
    /// the edge's positive half), else at its end: which end of a closed
    /// edge the side is.
    pub(crate) from_start: [bool; 2],
    pub(crate) ray: geom_core::Vec3<T>,
    pub(crate) kappa_rel: T,
    pub(crate) parting: geom_core::Vec3<T>,
    pub(crate) parting_dir: geom_core::Vec3<T>,
    pub(crate) arm: Lever<T>,
    pub(crate) horn: Option<Horn<T>>,
}

/// **A tie that is one face's corner**: the face, whether it is the horn
/// between the two sides or everything but it, and the in-plane
/// direction the second side stands past the first toward
/// ([`TiedVertex::across`]), which only a horn reads apart from
/// [`TiedVertex::parting_dir`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct Horn<T: geom_core::Real> {
    pub(crate) face: FaceKey,
    pub(crate) end: geom_brep::WedgeEnd,
    pub(crate) across: geom_core::Vec3<T>,
}

impl<T: geom_core::Real> TiedVertex<T> {
    /// The two half-edges leaving the vertex along one ray; a horn's
    /// leaving side first.
    #[must_use]
    pub fn sides(&self) -> [HalfEdgeKey; 2] {
        self.sides
    }

    /// The edges of [`Self::sides`], in their order.
    #[must_use]
    pub fn edges(&self) -> [EdgeKey; 2] {
        self.edges
    }

    /// Whether each of [`Self::sides`] leaves the vertex at its edge's
    /// start, in their order.
    #[must_use]
    pub fn from_start(&self) -> [bool; 2] {
        self.from_start
    }

    /// The first side's unit direction out of the vertex.
    #[must_use]
    pub fn ray(&self) -> geom_core::Vec3<T> {
        self.ray
    }

    /// The unit direction square to [`Self::ray`] the second side
    /// stands past the first toward: at a horn, its part in the face's
    /// plane; off one, [`Self::parting_dir`] itself.
    #[must_use]
    pub fn across(&self) -> geom_core::Vec3<T> {
        self.horn.map_or(self.parting_dir, |h| h.across)
    }

    /// Their relative curvature along [`Self::across`]: a value at a
    /// point scalar and an enclosure at a box scalar. What was decided is
    /// its sagitta at [`Self::arm`], past the band; a reader that needs
    /// κ_rel bounded from below reads that bound off the enclosure. Its
    /// reciprocal is the tie's lever ([tolerance.epsilon]).
    #[must_use]
    pub fn kappa_rel(&self) -> T {
        self.kappa_rel
    }

    /// The whole parting: the second side's curvature vector less the
    /// first's, square to [`Self::ray`]. At a horn [`Self::across`] and
    /// [`Self::kappa_rel`] are its part in the face's plane; a reader in
    /// another plane (a second face's corner at an angle) reads it here.
    #[must_use]
    pub fn parting(&self) -> geom_core::Vec3<T> {
        self.parting
    }

    /// [`Self::parting`]'s unit direction: the direction the second side
    /// stands past the first, out of the horn's plane too. Read once,
    /// where the parting is.
    #[must_use]
    pub fn parting_dir(&self) -> geom_core::Vec3<T> {
        self.parting_dir
    }

    /// The arm it was decided at: the shorter side's extent from below.
    #[must_use]
    pub fn arm(&self) -> Lever<T> {
        self.arm
    }

    /// The face whose corner the two sides are, and whether it is the
    /// horn between them (`Cusp`, wedge 0) or the whole turn but it
    /// (`Slit`, wedge 2π); `None` where they are no face's corner.
    #[must_use]
    pub fn horn(&self) -> Option<(FaceKey, geom_brep::WedgeEnd)> {
        self.horn.map(|h| (h.face, h.end))
    }
}

/// **Two corners tangent at a vertex, and the side the second stands on of
/// the first there, or why none is kept**: the vertex analogue, between two
/// faces, of the side check 4 reads along an edge ([`crate::tied_faces`]).
///
/// Every pair of corners tier 3 did not decide apart from tangent holds one,
/// but the kinds that module does not read ("What is no pair here"). So no
/// record means that the two meet at an angle, or are of those kinds.
#[derive(Clone, Copy, Debug)]
pub struct TiedFaces<T: geom_core::Real> {
    pub(crate) faces: [FaceKey; 2],
    /// Each face's corner: the edge its loop leaves the vertex by and the one
    /// it arrives by.
    pub(crate) edges: [[EdgeKey; 2]; 2],
    pub(crate) side: Result<KeptSide<T>, NoSide>,
}

/// **The side the second of two tied faces stands on**, over a sector their
/// corners share ([`TiedFaces`]). The second bends off the first toward
/// [`Self::side`] of [`Self::normal`] over the sector, as its relative
/// curvature there was read: along each open rim, and between two of them.
/// Beside a shared crease ([`Self::rims`]) nothing between it and the other
/// rim is read but that no curvature is decided against the crease's side.
///
/// **What it says of a size is each rim's alone** ([`SectorRim`]): that the
/// curvature along it was decided off zero over that edge's length. Beside a
/// crease the side is the crease's class, read to within ε. Nothing here
/// bounds how far off the second stands, nor how far the wrong side of the
/// first it could reach: a reader proves both for itself.
#[derive(Clone, Copy, Debug)]
pub struct KeptSide<T: geom_core::Real> {
    pub(crate) normal: geom_core::Vec3<T>,
    pub(crate) side: geom_core::Sign,
    /// The sector's rims, counterclockwise about [`Self::normal`].
    pub(crate) rims: [SectorRim; 2],
}

/// Why tier 3 keeps no side of two corners ([`TiedFaces`]). What leads to
/// each is [`crate::tied_faces`]' list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoSide {
    /// **There is none to keep**: the two are tangent, each one's extent is
    /// decided, and they share no sector.
    NoSharedSector,
    /// The two share a sector, and a reading over it did not answer.
    SideUndecided,
    /// The two share a sector, and a crease's class there disagrees with
    /// another's, or with a decided curvature.
    CreaseDisagrees,
    /// The two share a sector, and one is on a spline, whose bend is not
    /// read.
    SplineFace,
    /// The two are tangent, and how far one of the corners turns, or where an
    /// edge of one lies against the other, is not decided.
    CornerUndecided,
    /// Whether the two are tangent is not decided.
    TangencyUndecided,
    /// A face's normal or an edge's direction at the vertex does not read.
    CornerUnread,
}

impl NoSide {
    /// Whether the two were read to share a sector, whose side is what is
    /// missing.
    pub(crate) fn over_a_sector(self) -> bool {
        match self {
            Self::SideUndecided | Self::CreaseDisagrees | Self::SplineFace => true,
            Self::NoSharedSector
            | Self::CornerUndecided
            | Self::TangencyUndecided
            | Self::CornerUnread => false,
        }
    }
}

/// What a rim of the sector two tied faces share read as ([`TiedFaces`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectorRim {
    /// A crease both faces share, that closes at the vertex: both hold it.
    Crease(EdgeKey),
    /// An edge of one or both along whose tangent the relative curvature, as
    /// a sagitta over that edge's length, was decided off zero, on the kept
    /// side. It says nothing of where a bent edge goes off its tangent.
    Decided,
}

impl<T: geom_core::Real> TiedFaces<T> {
    /// The two faces.
    #[must_use]
    pub fn faces(&self) -> [FaceKey; 2] {
        self.faces
    }

    /// Each of [`Self::faces`]' corners, in their order: the edge the face's
    /// loop leaves the vertex by and the edge it arrives by.
    #[must_use]
    pub fn edges(&self) -> [[EdgeKey; 2]; 2] {
        self.edges
    }

    /// The side kept, or why none is.
    ///
    /// # Errors
    ///
    /// [`NoSide`].
    pub fn side(&self) -> Result<KeptSide<T>, NoSide> {
        self.side
    }
}

impl<T: geom_core::Real> KeptSide<T> {
    /// The first face's unit outward normal at the vertex.
    #[must_use]
    pub fn normal(&self) -> geom_core::Vec3<T> {
        self.normal
    }

    /// The side of the first the second stands on, toward
    /// [`Self::normal`]: Positive in front of it, Negative behind it.
    #[must_use]
    pub fn side(&self) -> geom_core::Sign {
        self.side
    }

    /// The sector's two rims, counterclockwise about [`Self::normal`].
    #[must_use]
    pub fn rims(&self) -> [SectorRim; 2] {
        self.rims
    }
}

/// Tier 3's kept facts on one body (module docs), at the body's scalar:
/// a run is a length as the body states it, a value at a point scalar
/// and the family's enclosure at a box scalar.
#[derive(Clone, Debug)]
pub struct Tier3Facts<T: geom_core::Real> {
    classes: SecondaryMap<EdgeKey, EdgeClass>,
    edge_runs: SecondaryMap<FaceKey, BTreeMap<EdgeKey, Lever<T>>>,
    vertex_runs: SecondaryMap<FaceKey, BTreeMap<VertexKey, Lever<T>>>,
    singular: SecondaryMap<FaceKey, Vec<VertexKey>>,
    ties: SecondaryMap<VertexKey, Vec<TiedVertex<T>>>,
    /// **Each vertex's tangent corners**, one per sector two of them are kept
    /// tied over, else one a pair.
    tied_faces: SecondaryMap<VertexKey, Vec<TiedFaces<T>>>,
    /// **Each plane face's line edges check 5 read on its plane**
    /// (`crate::validate::edge_on_plane`): each within ε of the plane over
    /// its span, at every member at the body's scalar, with the residual
    /// the check decided where the scalar certifies ([`HeldResidual`]).
    on_plane: SecondaryMap<FaceKey, BTreeMap<EdgeKey, HeldResidual<T>>>,
    /// **Each plane face's vertices check 3 read on its plane**
    /// (`crate::validate::vertex_on_plane`): each within ε of the plane, at
    /// every member at the body's scalar, with the residual the check
    /// decided where the scalar certifies ([`HeldResidual`]).
    vertices_on_plane: SecondaryMap<FaceKey, BTreeMap<VertexKey, HeldResidual<T>>>,
    /// **Each edge's two end pins as its re-certification decided them**
    /// (check 2, the certificate's endpoint pinning,
    /// [`geom_brep::Certificate::ends`]): the carrier's distance from its
    /// vertex at its start and at its end, held where the scalar
    /// certifies.
    end_pins: SecondaryMap<EdgeKey, T::Carries<[geom_brep::Recorded<T>; 2]>>,
    /// **Where each crease's faces close toward its edge's ends**, as
    /// check 4's reading of the whole edge decided it, for each crease
    /// whose ends that reading names.
    closes: SecondaryMap<EdgeKey, geom_brep::contact::CreaseCloses>,
}

/// **A residual a tier-3 check decided zero, as the body's scalar holds
/// it** ([`geom_brep::Recorded`]): the record where the scalar certifies
/// and `None` where the check holds none (a read on a spline chart), and
/// nothing at a dual, which holds no certificate (the `geom-core` README,
/// DL5.3). Kept beside the verdict, never decided again here.
pub type HeldResidual<T> = <T as geom_core::Real>::Carries<Option<geom_brep::Recorded<T>>>;

/// **A place the solid meets itself**, as tier 3 found it, in the
/// census's words: two edges leaving a vertex along one carrier
/// (`crate::tied_vertex::settle`), a coincidence and not a tie, or a
/// face's boundary touching itself (`crate::loop_crossing`). No fact of
/// it is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SelfTouch {
    pub(crate) contact: crate::CensusContact,
    /// A point it was read at, as [`crate::census::witness`] spells it.
    pub(crate) witness: String,
}

/// **The meetings tier 3 found and leaves to the gate**
/// ([`SelfTouch`]), each once, returned beside its facts and never among
/// them. The at-rest gate takes them ([`Self::into_touches`]) and refuses
/// each that no record backs; every other reader of tier 3 says it leaves
/// them ([`Self::left_to_the_gate`]).
#[derive(Debug, Default)]
#[must_use]
pub(crate) struct Coincidences(Vec<SelfTouch>);

impl Coincidences {
    /// Hands on `found`, once per contact.
    pub(crate) fn hand_on(&mut self, found: SelfTouch) {
        if !self.0.iter().any(|t| t.contact == found.contact) {
            self.0.push(found);
        }
    }

    /// The meetings, for the gate that reads them.
    pub(crate) fn into_touches(self) -> Vec<SelfTouch> {
        self.0
    }

    /// **Read by no one here**: a door that runs tier 3 alone, or a
    /// reading whose census reads every meeting itself, leaves them to
    /// the at-rest gate and refuses none of them.
    pub(crate) fn left_to_the_gate(self) {}
}

impl<T: geom_core::Real> Default for Tier3Facts<T> {
    fn default() -> Self {
        Self {
            classes: SecondaryMap::new(),
            edge_runs: SecondaryMap::new(),
            vertex_runs: SecondaryMap::new(),
            singular: SecondaryMap::new(),
            ties: SecondaryMap::new(),
            tied_faces: SecondaryMap::new(),
            on_plane: SecondaryMap::new(),
            vertices_on_plane: SecondaryMap::new(),
            end_pins: SecondaryMap::new(),
            closes: SecondaryMap::new(),
        }
    }
}

impl<T: geom_core::Real> Tier3Facts<T> {
    /// Keeps what check 4 passed of `edge`: its class, and where a
    /// crease's faces close at its ends.
    pub(crate) fn keep_wedge(&mut self, edge: EdgeKey, verdict: geom_brep::WedgeVerdict) {
        let Some(class) = EdgeClass::of(verdict) else {
            return;
        };
        self.classes.insert(edge, class);
        if let geom_brep::WedgeVerdict::Crease {
            closes: Some(closes),
            ..
        } = verdict
        {
            self.closes.insert(edge, closes);
        }
    }

    pub(crate) fn keep_edge_run(&mut self, face: FaceKey, edge: EdgeKey, run: Lever<T>) {
        if !self.edge_runs.contains_key(face) {
            self.edge_runs.insert(face, BTreeMap::new());
        }
        self.edge_runs[face].insert(edge, run);
    }

    pub(crate) fn keep_vertex_run(&mut self, face: FaceKey, vertex: VertexKey, run: Lever<T>) {
        if !self.vertex_runs.contains_key(face) {
            self.vertex_runs.insert(face, BTreeMap::new());
        }
        self.vertex_runs[face].insert(vertex, run);
    }

    /// **Keep each face's run from every vertex two faces can share
    /// with no edge on them**: those more than three face corners meet
    /// at. The corners about a vertex of a closed two-manifold form one
    /// cycle, each next to the two it shares an edge with, so two faces
    /// that share the vertex and no edge at it are not neighbours in a
    /// cycle of at least four. A vertex the rule misses keeps no run.
    /// No production reading reads these runs: the embedding question
    /// levers nothing at a run (PR 8634), and only the test meters
    /// beside the facts read them
    /// (`work/embed/tier-3-computes-face-runs-no-production-code-reads.md`).
    pub(crate) fn keep_fan_runs(&mut self, body: &Body<T>, wedges: &crate::WedgeReach<'_, T>)
    where
        T: geom_core::Decide,
    {
        let mut fans: SecondaryMap<VertexKey, Vec<FaceKey>> = SecondaryMap::new();
        for (he_key, he) in body.half_edges.iter() {
            if let Some(face) = body.face_of_half_edge(he_key) {
                if !fans.contains_key(he.start) {
                    fans.insert(he.start, Vec::new());
                }
                fans[he.start].push(face);
            }
        }
        for (vertex, faces) in fans.iter().filter(|(_, faces)| faces.len() > 3) {
            let Some(&at) = body
                .vertices
                .get(vertex)
                .and_then(|v| body.points.get(v.point))
            else {
                continue; // unreachable on tier-1 input
            };
            for &face in faces {
                self.keep_vertex_run(face, vertex, wedges.run_from_vertex(face, at));
            }
        }
    }

    pub(crate) fn keep_singular(&mut self, face: FaceKey, vertex: VertexKey) {
        keep_once(&mut self.singular, face, vertex);
    }

    pub(crate) fn keep_on_plane(&mut self, face: FaceKey, edge: EdgeKey, held: HeldResidual<T>) {
        keep_first(&mut self.on_plane, face, edge, held);
    }

    pub(crate) fn keep_vertex_on_plane(
        &mut self,
        face: FaceKey,
        vertex: VertexKey,
        held: HeldResidual<T>,
    ) {
        keep_first(&mut self.vertices_on_plane, face, vertex, held);
    }

    pub(crate) fn keep_end_pins(
        &mut self,
        edge: EdgeKey,
        pins: T::Carries<[geom_brep::Recorded<T>; 2]>,
    ) {
        self.end_pins.insert(edge, pins);
    }

    pub(crate) fn keep_tie(&mut self, vertex: VertexKey, tie: TiedVertex<T>) {
        if !self.ties.contains_key(vertex) {
            self.ties.insert(vertex, Vec::new());
        }
        self.ties[vertex].push(tie);
    }

    pub(crate) fn keep_tied_faces(&mut self, vertex: VertexKey, pair: TiedFaces<T>) {
        if !self.tied_faces.contains_key(vertex) {
            self.tied_faces.insert(vertex, Vec::new());
        }
        self.tied_faces[vertex].push(pair);
    }

    /// **`arrival`'s facts, on `src`, written into these**, the facts of
    /// the aggregate `dst` that `src` was grafted into with `keys`
    /// ([`crate::Assembled::graft_finished`]): every key re-keyed to the
    /// one the graft minted for it. They are written straight into the
    /// one table of the aggregate, and never into one of the arrival's
    /// own: a table is as long as the greatest slot it holds, so one of an
    /// arrival's alone would be about as long as the aggregate.
    ///
    /// A tie's sides are half-edges, which the key bridge does not name:
    /// each is the side of its edge's image in the same slot (`he_plus` or
    /// `he_minus`), as the transplant mints it. Nothing else changes: a
    /// disjoint graft moves no datum, so every length and class is the
    /// source's, and an edge's start and end are its curve's, which the
    /// graft carries on its own parameter.
    ///
    /// # Panics
    ///
    /// Where `keys` has no image of a key the facts hold, a half-edge
    /// the facts hold is not on `src`, or these facts already hold one in
    /// the slot of a key the graft minted, at whatever version: the graft
    /// maps every cell of its source, the facts are that source's, and the
    /// aggregate loses no cell a fact is kept at, so any of the three is a
    /// kernel bug.
    pub(crate) fn graft_in(
        &mut self,
        arrival: &Self,
        src: &crate::Body<T>,
        dst: &crate::Body<T>,
        keys: &crate::GraftKeys,
    ) {
        let face = |f: FaceKey| {
            keys.face(f).unwrap_or_else(|| {
                unreachable!("the graft maps every face of its source, {f:?} among them")
            })
        };
        let edge = |e: EdgeKey| {
            keys.edge(e).unwrap_or_else(|| {
                unreachable!("the graft maps every edge of its source, {e:?} among them")
            })
        };
        let vertex = |v: VertexKey| {
            keys.vertex(v).unwrap_or_else(|| {
                unreachable!("the graft maps every vertex of its source, {v:?} among them")
            })
        };
        let side = |he: HalfEdgeKey| {
            let on = src
                .half_edges
                .get(he)
                .unwrap_or_else(|| unreachable!("a kept tie's side {he:?} is its body's"))
                .edge;
            let plus = src.edges[on].he_plus == he;
            let image = &dst.edges[edge(on)];
            if plus { image.he_plus } else { image.he_minus }
        };
        let Self {
            classes,
            edge_runs,
            vertex_runs,
            singular,
            ties,
            tied_faces,
            on_plane,
            vertices_on_plane,
            end_pins,
            closes,
        } = arrival;
        for (e, class) in classes {
            keep_fresh(&mut self.classes, edge(e), *class);
        }
        for (f, runs) in edge_runs {
            keep_fresh(
                &mut self.edge_runs,
                face(f),
                runs.iter().map(|(&e, &run)| (edge(e), run)).collect(),
            );
        }
        for (f, runs) in vertex_runs {
            keep_fresh(
                &mut self.vertex_runs,
                face(f),
                runs.iter().map(|(&v, &run)| (vertex(v), run)).collect(),
            );
        }
        for (f, at) in singular {
            keep_fresh(
                &mut self.singular,
                face(f),
                at.iter().map(|&v| vertex(v)).collect(),
            );
        }
        for (f, edges) in on_plane {
            keep_fresh(
                &mut self.on_plane,
                face(f),
                edges
                    .iter()
                    .map(|(&e, held)| (edge(e), held.clone()))
                    .collect(),
            );
        }
        for (f, at) in vertices_on_plane {
            keep_fresh(
                &mut self.vertices_on_plane,
                face(f),
                at.iter()
                    .map(|(&v, held)| (vertex(v), held.clone()))
                    .collect(),
            );
        }
        for (e, pins) in end_pins {
            keep_fresh(&mut self.end_pins, edge(e), pins.clone());
        }
        for (e, at) in closes {
            keep_fresh(&mut self.closes, edge(e), *at);
        }
        for (v, ties) in ties {
            let ties = ties
                .iter()
                .map(|tie| TiedVertex {
                    sides: tie.sides.map(side),
                    edges: tie.edges.map(edge),
                    horn: tie.horn.map(|horn| Horn {
                        face: face(horn.face),
                        ..horn
                    }),
                    ..*tie
                })
                .collect();
            keep_fresh(&mut self.ties, vertex(v), ties);
        }
        for (v, pairs) in tied_faces {
            let pairs = pairs
                .iter()
                .map(|pair| TiedFaces {
                    faces: pair.faces.map(face),
                    edges: pair.edges.map(|corner| corner.map(edge)),
                    side: pair.side.map(|kept| KeptSide {
                        rims: kept.rims.map(|rim| match rim {
                            SectorRim::Crease(e) => SectorRim::Crease(edge(e)),
                            SectorRim::Decided => rim,
                        }),
                        ..kept
                    }),
                })
                .collect();
            keep_fresh(&mut self.tied_faces, vertex(v), pairs);
        }
    }

    /// **These facts on `body`'s image under `map`**, an isometry's
    /// affine form; `reflected` where it reverses orientation. A tie's
    /// directions (its ray, the direction it parts along, the whole
    /// parting and its unit direction) move with the body, as vectors.
    /// Under a reflection the image's loops run the other way, each
    /// half-edge arriving where it left, so a tie's sides are the mates
    /// of its sides, in the other order: the image's corner leaves along
    /// the edge it arrived along. Its edges swap with them, and the
    /// directions from the first side to the second turn over. A tied pair
    /// of faces is moved the same way: its normal is the image face's
    /// outward one, so the side it is read on stands, each corner's loop leaves
    /// by the edge it arrived by, and its rims, counterclockwise about that
    /// normal, change places. A fact of
    /// an edge's start and end (its end pins, where its faces close) is of
    /// its curve's ends, and holds as it stands: the image's curve keeps its
    /// parameter ([`crate::mirror`]), whichever half-edge walks it forward.
    /// Every other fact is a length, a class or a key of an edge, a face or
    /// a vertex, the same on the image.
    ///
    /// # Errors
    ///
    /// [`crate::TransformError::Corrupt`] where, under a reflection, a
    /// tie's side has no mate on `body`: a kept tie names its body's
    /// half-edges, so that is a stored contradiction.
    pub(crate) fn moved(
        &self,
        body: &Body<T>,
        map: &geom_core::Affine3<T>,
        reflected: bool,
    ) -> Result<Self, crate::TransformError> {
        if !reflected {
            return Ok(self.turned(map));
        }
        let mut moved = self.clone();
        let turned = |v: geom_core::Vec3<T>| {
            let v = map.transform_vec(v);
            if reflected { -v } else { v }
        };
        let mate = |he| {
            crate::validate::mate(body, he).ok_or(crate::TransformError::Corrupt {
                found: "a kept tie's side with no mate",
            })
        };
        for (_, ties) in &mut moved.ties {
            for tie in ties {
                tie.ray = map.transform_vec(tie.ray);
                tie.parting = turned(tie.parting);
                tie.parting_dir = turned(tie.parting_dir);
                if let Some(horn) = &mut tie.horn {
                    horn.across = turned(horn.across);
                }
                if reflected {
                    let [a, b] = tie.sides;
                    tie.sides = [mate(b)?, mate(a)?];
                    tie.edges = [tie.edges[1], tie.edges[0]];
                    // Each edge leaves the vertex at the end it did.
                    tie.from_start = [tie.from_start[1], tie.from_start[0]];
                }
            }
        }
        for (_, pairs) in &mut moved.tied_faces {
            for pair in pairs {
                pair.edges = pair.edges.map(|[out, back]| [back, out]);
                if let Ok(kept) = &mut pair.side {
                    kept.normal = map.transform_vec(kept.normal);
                    kept.rims = [kept.rims[1], kept.rims[0]];
                }
            }
        }
        Ok(moved)
    }

    /// **These facts on their body's image under a rigid motion's
    /// affine form `map`** ([`Self::moved`] without a reflection): each
    /// tie's and each tied pair of faces' directions move as vectors, and nothing else changes. A rigid
    /// motion keeps every loop's direction, so no side is read again and
    /// nothing can refuse.
    pub(crate) fn turned(&self, map: &geom_core::Affine3<T>) -> Self {
        let mut turned = self.clone();
        for (_, ties) in &mut turned.ties {
            for tie in ties {
                tie.ray = map.transform_vec(tie.ray);
                tie.parting = map.transform_vec(tie.parting);
                tie.parting_dir = map.transform_vec(tie.parting_dir);
                if let Some(horn) = &mut tie.horn {
                    horn.across = map.transform_vec(horn.across);
                }
            }
        }
        for (_, pairs) in &mut turned.tied_faces {
            for pair in pairs {
                if let Ok(kept) = &mut pair.side {
                    kept.normal = map.transform_vec(kept.normal);
                }
            }
        }
        turned
    }

    /// `vertex`'s pairs of tangent corners, each with the side kept or why
    /// none is; what no record of a pair says is [`TiedFaces`]' to state.
    #[must_use]
    pub fn tied_faces(&self, vertex: VertexKey) -> &[TiedFaces<T>] {
        self.tied_faces.get(vertex).map_or(&[], Vec::as_slice)
    }

    /// [`Self::tied_faces`], for a row that states what a rim read.
    #[cfg(test)]
    pub(crate) fn tied_faces_mut(&mut self, vertex: VertexKey) -> &mut [TiedFaces<T>] {
        self.tied_faces
            .get_mut(vertex)
            .map_or(&mut [], Vec::as_mut_slice)
    }

    /// `vertex`'s ties: empty where no two of its sides leave it along
    /// one ray.
    #[must_use]
    pub fn ties(&self, vertex: VertexKey) -> &[TiedVertex<T>] {
        self.ties.get(vertex).map_or(&[], Vec::as_slice)
    }

    /// The line edges check 5 read within ε of `face`'s plane, each with
    /// its held residual; empty for a face that is no plane.
    pub fn on_plane(&self, face: FaceKey) -> impl Iterator<Item = (EdgeKey, &HeldResidual<T>)> {
        self.on_plane
            .get(face)
            .into_iter()
            .flat_map(|edges| edges.iter().map(|(&e, held)| (e, held)))
    }

    /// The vertices check 3 read within ε of `face`'s plane, each with its
    /// held residual; empty for a face that is no plane.
    pub fn vertices_on_plane(
        &self,
        face: FaceKey,
    ) -> impl Iterator<Item = (VertexKey, &HeldResidual<T>)> {
        self.vertices_on_plane
            .get(face)
            .into_iter()
            .flat_map(|at| at.iter().map(|(&v, held)| (v, held)))
    }

    /// `edge`'s two end pins as its re-certification held them
    /// (`[start, end]`); `None` where check 2 kept none.
    #[must_use]
    pub fn end_pins(&self, edge: EdgeKey) -> Option<&T::Carries<[geom_brep::Recorded<T>; 2]>> {
        self.end_pins.get(edge)
    }

    /// Where the faces of `edge`, a crease, close toward its ends: its
    /// curve's start, then its end. `Some` with neither named where check 4
    /// decided them apart up to both; `None` where it did not read the ends
    /// of the crease ([`geom_brep::contact::CreaseCloses`]), or `edge` is no
    /// crease ([`Self::class`]).
    #[must_use]
    pub fn closes(&self, edge: EdgeKey) -> Option<geom_brep::contact::CreaseCloses> {
        self.closes.get(edge).copied()
    }

    /// `edge`'s class; `None` where check 4 read none.
    #[must_use]
    pub fn class(&self, edge: EdgeKey) -> Option<EdgeClass> {
        self.classes.get(edge).copied()
    }

    /// How far `face` runs from its `edge` as its boundary STATIONS read
    /// it; `None` for an edge off its boundary. For a face that spans
    /// the closed curve the edge lies on (a disc on its rim) this is a
    /// rounding: the embedding question raises it where it reads it
    /// (`injective::Facts::of`), the one place the raise is made, and
    /// no other reader should lever at this value for such a face.
    #[must_use]
    pub fn edge_run(&self, face: FaceKey, edge: EdgeKey) -> Option<Lever<T>> {
        self.edge_runs.get(face)?.get(&edge).copied()
    }

    /// How far `face` runs from its `vertex`; `None` for a vertex off
    /// its boundary, or one no two faces share alone.
    #[must_use]
    pub fn vertex_run(&self, face: FaceKey, vertex: VertexKey) -> Option<Lever<T>> {
        self.vertex_runs.get(face)?.get(&vertex).copied()
    }

    /// `face`'s poles and apexes, as vertices of its boundary.
    #[must_use]
    pub fn singular(&self, face: FaceKey) -> &[VertexKey] {
        self.singular.get(face).map_or(&[], Vec::as_slice)
    }
}

/// `fact` kept under `key`, a key a graft minted for it.
///
/// # Panics
///
/// Where `key`'s slot holds a fact already, at `key` or at another
/// version of it, which an insert would replace or drop without a word:
/// only a vacant slot makes the map longer.
fn keep_fresh<K: slotmap::Key, V>(map: &mut SecondaryMap<K, V>, key: K, fact: V) {
    let before = map.len();
    map.insert(key, fact);
    assert!(
        map.len() == before + 1,
        "a fact is kept already in the slot of {key:?}, which a disjoint graft minted for an \
         arrival's cell: the aggregate loses no cell a fact is kept at, so this is a kernel defect"
    );
}

/// `item` kept under `key` with its `held` residual, the first reading
/// standing where one is already kept.
fn keep_first<K: slotmap::Key, I: Ord, H>(
    map: &mut SecondaryMap<K, BTreeMap<I, H>>,
    key: K,
    item: I,
    held: H,
) {
    if !map.contains_key(key) {
        map.insert(key, BTreeMap::new());
    }
    map[key].entry(item).or_insert(held);
}

/// `item` kept under `key` once: a second keeping of it is the first.
fn keep_once<K: slotmap::Key, V: PartialEq>(map: &mut SecondaryMap<K, Vec<V>>, key: K, item: V) {
    if !map.contains_key(key) {
        map.insert(key, Vec::new());
    }
    let held = &mut map[key];
    if !held.contains(&item) {
        held.push(item);
    }
}

/// **A body with tier 3's facts on it**: what the embedding question
/// takes ([`crate::clearance::embedded`]). Its facts are tier 3's read
/// of this body ([`crate::geometric`]), or of the body a finished one was
/// moved from, carried onto the image by the move ([`Tier3Facts::moved`],
/// [`crate::AtRestBody::geometric`]), so they are never read against a
/// body they do not describe.
#[derive(Clone, Debug)]
pub struct Geometric<'b, T: geom_core::Real> {
    body: &'b Body<T>,
    facts: Arc<Tier3Facts<T>>,
}

/// One run tier 3 kept, beside what it is read from
/// ([`Geometric::edge_runs_beside_their_stations`]).
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug)]
pub struct KeptRun<T: geom_core::Real> {
    /// The edge's carrier.
    pub carrier: geom::Curve3<T>,
    /// The edge's span on it.
    pub span: (T, T),
    /// The run kept.
    pub kept: Lever<T>,
    /// The face's stations.
    pub stations: Vec<geom_core::Point3<T>>,
}

impl<'b, T: geom_core::Real> Geometric<'b, T> {
    pub(crate) fn new(body: &'b Body<T>, facts: Arc<Tier3Facts<T>>) -> Self {
        Self { body, facts }
    }

    /// **A hand-built body with the runs tier 3 would keep on it, and
    /// nothing check 4 or check 6 decides**: each face's run from each
    /// edge of its boundary and from each vertex more than three edges
    /// meet at, through the doors tier 3 keeps them by
    /// ([`crate::WedgeReach`], [`Tier3Facts::keep_fan_runs`]); no class
    /// and no singular vertex. For a row that asks the question of
    /// construction state tier 3 refuses (two open sheets, a lamina) to
    /// exercise a reading on it.
    ///
    /// **"No class" is a state no verdict holds on an edge between two
    /// analytic faces**: tier 3 classes every such edge or refuses the
    /// body. On a fixture every separator therefore runs across such an
    /// edge, the other face's carrier and the engine's own `cusp` reading
    /// among them, where a verdict would have barred some by the edge's
    /// class: a mitre's edge tier 3 refuses `MixedDihedral` is read so.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture(body: &'b Body<T>) -> Self
    where
        T: geom_core::Decide,
    {
        let wedges = crate::WedgeReach::for_runs(body);
        let mut facts = Tier3Facts::default();
        for (edge, record) in body.edges() {
            let Some(curve) = body
                .curves
                .get(record.curve)
                .and_then(crate::null::CurveGeom::certified)
            else {
                continue;
            };
            let faces = crate::edge_faces(body, edge);
            let runs = wedges.runs_from_edge(faces, curve.carrier(), curve.params());
            for (face, run) in faces.into_iter().zip(runs) {
                facts.keep_edge_run(face, edge, run);
            }
        }
        facts.keep_fan_runs(body, &wedges);
        Self::new(body, Arc::new(facts))
    }

    /// **Every kept edge run beside its reference**: for each face
    /// beside each certified edge, the edge's carrier's kind, the run
    /// tier 3 kept, and the run read with every station against each
    /// piece's whole cover
    /// ([`crate::WedgeReach::run_from_edge_by_covers`]). A slot tier 3
    /// kept no run on is not listed.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn edge_runs_beside_their_reference(&self) -> Vec<(geom::CurveKind, Lever<T>, Lever<T>)>
    where
        T: geom_core::Decide,
    {
        let body = self.body;
        let wedges = crate::WedgeReach::for_runs(body);
        let mut runs = Vec::new();
        for (edge, record) in body.edges() {
            let Some(curve) = body
                .curves
                .get(record.curve)
                .and_then(crate::null::CurveGeom::certified)
            else {
                continue;
            };
            for face in crate::edge_faces(body, edge) {
                if let Some(kept) = self.facts.edge_run(face, edge) {
                    let reference =
                        wedges.run_from_edge_by_covers(face, curve.carrier(), curve.params());
                    runs.push((curve.carrier().kind(), kept, reference));
                }
            }
        }
        runs
    }

    /// **Every kept edge run beside what it is read from**: for each
    /// face beside each certified edge, the edge's carrier and span, the
    /// run tier 3 kept, and the face's stations
    /// ([`crate::WedgeReach::stations_of`]). A slot tier 3 kept no run
    /// on is not listed.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn edge_runs_beside_their_stations(&self) -> Vec<KeptRun<T>>
    where
        T: geom_core::Decide,
    {
        let body = self.body;
        let wedges = crate::WedgeReach::for_runs(body);
        let mut runs = Vec::new();
        for (edge, record) in body.edges() {
            let Some(curve) = body
                .curves
                .get(record.curve)
                .and_then(crate::null::CurveGeom::certified)
            else {
                continue;
            };
            for face in crate::edge_faces(body, edge) {
                if let Some(kept) = self.facts.edge_run(face, edge) {
                    runs.push(KeptRun {
                        carrier: curve.carrier().clone(),
                        span: curve.params(),
                        kept,
                        stations: wedges.stations_of(face),
                    });
                }
            }
        }
        runs
    }

    /// The body.
    #[must_use]
    pub fn body(&self) -> &'b Body<T> {
        self.body
    }

    /// Tier 3's facts on it.
    #[must_use]
    pub fn facts(&self) -> &Tier3Facts<T> {
        &self.facts
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod rows {
    use geom_core::Tol;

    /// **Tier 3 keeps what it decided on a brick.** Every edge of a
    /// `2 × 3 × 5` brick is a convex crease; each face runs from each of
    /// its edges the face's own width across it, so of the 24 face-edge
    /// pairs eight read each of 2, 3 and 5; no vertex has more than
    /// three edges, so no vertex run is kept, and no face has a singular
    /// vertex. Red if a class or run is dropped, if a run is the
    /// farther face's or read from the edge's middle, or if a fact is
    /// invented.
    #[test]
    fn tier_3_keeps_a_bricks_classes_and_runs() {
        let tol = Tol::witness();
        let brick: crate::Body<f64> =
            crate::test_support_fixtures::brick((0.0, 2.0), (0.0, 3.0), (0.0, 5.0), tol);
        let geometric = crate::geometric(&brick, tol).expect("a brick passes tier 3");
        let facts = geometric.facts();
        let mut runs = Vec::new();
        for (edge, _) in brick.edges() {
            assert_eq!(
                facts.class(edge),
                Some(crate::EdgeClass::Crease(geom_brep::Convexity::Convex)),
                "{edge:?}"
            );
            for face in crate::edge_faces(&brick, edge) {
                runs.push(facts.edge_run(face, edge).expect("a run").length());
            }
        }
        for width in [2.0, 3.0, 5.0] {
            let count = runs.iter().filter(|r| (**r - width).abs() < 1e-12).count();
            assert_eq!(count, 8, "runs of {width}: {runs:?}");
        }
        for (face, _) in brick.faces() {
            assert!(facts.singular(face).is_empty(), "{face:?}");
            for (vertex, _) in brick.vertices() {
                assert!(
                    facts.vertex_run(face, vertex).is_none(),
                    "{face:?} {vertex:?}"
                );
            }
        }
        // A run from an edge off the face is not kept.
        let (edge, _) = brick.edges().next().unwrap();
        let off = brick
            .faces()
            .map(|(f, _)| f)
            .find(|f| !crate::edge_faces(&brick, edge).contains(f))
            .unwrap();
        assert!(facts.edge_run(off, edge).is_none());
    }

    /// A slot's first key and the key minted in it once that one is gone.
    fn two_versions() -> [crate::EdgeKey; 2] {
        let mut minted = slotmap::SlotMap::<crate::EdgeKey, ()>::with_key();
        let old = minted.insert(());
        minted.remove(old);
        [old, minted.insert(())]
    }

    #[test]
    #[should_panic(expected = "a fact is kept already in the slot")]
    fn a_fact_at_a_newer_key_never_replaces_the_slots_own() {
        let [old, new] = two_versions();
        let mut map = slotmap::SecondaryMap::new();
        super::keep_fresh(&mut map, old, ());
        super::keep_fresh(&mut map, new, ());
    }

    #[test]
    #[should_panic(expected = "a fact is kept already in the slot")]
    fn a_fact_at_an_older_key_is_never_dropped() {
        let [old, new] = two_versions();
        let mut map = slotmap::SecondaryMap::new();
        super::keep_fresh(&mut map, new, ());
        super::keep_fresh(&mut map, old, ());
    }
}
