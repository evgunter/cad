//! **What tier 3 decided per entity, kept with its verdict**
//! (`docs/DESIGN.md` `[topology.tiers]`): the embedding question reads
//! these and decides none of them.
//!
//! - **An edge's class** ([`EdgeClass`]): what check 4's whole-edge fold
//!   read there, beside a spline face as beside an analytic one.
//! - **Where a crease closes** ([`geom_brep::contact::CreaseCloses`]): the
//!   ends of its edge its two faces close at, and the order each was read
//!   at, as the same fold decided it.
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
//! - **An edge along a face at a vertex** ([`EdgeAlongFace`]): each edge
//!   that leaves the vertex in a face's tangent plane, inside its corner,
//!   with the side of the face it goes to: its bend at the vertex, decided
//!   one order down, and a point of it past the band there
//!   ([`crate::edge_in_corner`]).
//! - **A solid's recorded ties** ([`RecordTies`]): tier 3′'s, read at
//!   the gate on the records it confirmed between two cells of one solid
//!   (`crate::census::self_ties`), the runs of each face at a vertex
//!   one of them ties, and the ties between the sides at two vertices they
//!   make one ([`RecordTies::across`]).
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
//! isometry, so a finished body moved by one keeps them, a tie's
//! directions moved with it and, under a reflection, the sides of a tie
//! and of an edge along a face read off the image's reversed loops
//! ([`Tier3Facts::moved`]).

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
/// order down**: the vertex analogue of [`EdgeClass::End`]. The two may
/// leave two vertices that the body holds as one, on one point key or by a
/// contact record, up to the band apart
/// ([`crate::tied_vertex`], "Across two vertices"); [`Tier3Facts::ties`] hands
/// out only those of one vertex. The second
/// side stands past the first toward [`Self::across`] by
/// `κ_rel·s²/2` at a distance `s` along [`Self::ray`], that sagitta
/// decided past the band at [`Self::arm`]. Where the two sides are one face's corner
/// the face is the horn between them or everything but it
/// ([`Self::horn`]). Two edges a record ties at a point inside both, tangent
/// there, hold one each way along their tangent, the point standing for the
/// vertex and each side a half-edge that leaves it.
#[derive(Clone, Copy, Debug)]
pub struct TiedVertex<T: geom_core::Real> {
    pub(crate) sides: [HalfEdgeKey; 2],
    pub(crate) edges: [EdgeKey; 2],
    /// Whether each side is its edge's positive half, and so leaves along
    /// its edge's parameter: at a vertex, from the edge's start (which end
    /// of a closed edge the side is), and at a point inside the edge, up the
    /// parameter from there.
    pub(crate) from_start: [bool; 2],
    pub(crate) ray: geom_core::Vec3<T>,
    pub(crate) kappa_rel: T,
    pub(crate) parting: geom_core::Vec3<T>,
    pub(crate) parting_dir: geom_core::Vec3<T>,
    pub(crate) arm: Lever<T>,
    pub(crate) horn: Option<Horn<T>>,
}

/// **An edge that leaves a vertex along a face, inside the face's corner
/// there, decided off it one order down** (`[topology.tiers]`, "an edge
/// and a face at a vertex"). A tie of its own kind, beside
/// [`TiedVertex`]'s two edges. It holds the side the edge bends to alone
/// ([`Self::outward`]): how far the two run within the band of each other,
/// and whether they cross further on, is the embedding question's.
#[derive(Clone, Copy, Debug)]
pub struct EdgeAlongFace {
    pub(crate) side: HalfEdgeKey,
    pub(crate) edge: EdgeKey,
    pub(crate) from_start: bool,
    pub(crate) face: FaceKey,
    pub(crate) outward: bool,
}

impl EdgeAlongFace {
    /// The half-edge leaving the vertex.
    #[must_use]
    pub fn side(&self) -> HalfEdgeKey {
        self.side
    }

    /// Its edge.
    #[must_use]
    pub fn edge(&self) -> EdgeKey {
        self.edge
    }

    /// Whether it leaves the vertex at its edge's start.
    #[must_use]
    pub fn from_start(&self) -> bool {
        self.from_start
    }

    /// The face it leaves along.
    #[must_use]
    pub fn face(&self) -> FaceKey {
        self.face
    }

    /// This fact of `body`'s on its image under a reflection: the side is its
    /// side's mate ([`Tier3Facts::moved`]).
    fn reflected<T: geom_core::Real>(
        &mut self,
        body: &Body<T>,
    ) -> Result<(), crate::TransformError> {
        self.side =
            crate::validate::mate(body, self.side).ok_or(crate::TransformError::Corrupt {
                found: "an edge along a face with no mate",
            })?;
        Ok(())
    }

    /// The side of the face's carrier the edge bends to at the vertex: the
    /// one the face's outward normal points to, else the one behind it. **It
    /// states two things and no more**: the bend at the vertex, decided; and
    /// one point of the edge past the band of the carrier on that side, no
    /// farther from the vertex than the shorter of the edge's own extent and
    /// the corner's sides'. That point is read against the carrier, not the
    /// face: it may lie past the face's rim, or over a hole.
    ///
    /// **Which side, not that it is the right one**: tier 3 does not read
    /// whether the edge's own material faces the face there, so an edge
    /// bending into the other face's material is kept like any other. A
    /// reader holds its own reading to this side only where it is the side
    /// that reading proves.
    ///
    /// **No evidence of where the edge runs between or after.** Before that
    /// point the edge may stand within the band of the face for any length,
    /// or go through it and stand any distance past the band on the other
    /// side, and it may cross it again after. A reader of this fact must
    /// itself refuse such an edge.
    #[must_use]
    pub fn outward(&self) -> bool {
        self.outward
    }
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

    /// Whether each of [`Self::sides`] leaves along its edge's parameter, in
    /// their order. At a vertex that is the one that leaves it at its edge's
    /// start. Where a record ties the point inside a side's edge, that edge
    /// does not start there, and it is the side running up the
    /// parameter from the point; of such a tie [`Self::sides`] names only
    /// which half of each edge runs that way, and [`Self::horn`] is `None`.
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

    /// This tie as one between the starts of two other edges, for a row that
    /// asks only where a tie is read.
    #[cfg(test)]
    pub(crate) fn between(mut self, edges: [EdgeKey; 2]) -> Self {
        self.edges = edges;
        self.from_start = [true; 2];
        self
    }

    /// This tie with its second side on the other side of its first, for a row.
    #[cfg(test)]
    pub(crate) fn parting_the_other_way(mut self) -> Self {
        self.parting = -self.parting;
        self.parting_dir = -self.parting_dir;
        self
    }

    /// This tie on its body's image under a rigid motion's affine form.
    fn turned(&mut self, map: &geom_core::Affine3<T>) {
        self.ray = map.transform_vec(self.ray);
        self.parting = map.transform_vec(self.parting);
        self.parting_dir = map.transform_vec(self.parting_dir);
        if let Some(horn) = &mut self.horn {
            horn.across = map.transform_vec(horn.across);
        }
    }

    /// This tie, one of `body`'s, on its image under a reflection's affine
    /// form: the sides are its sides' mates in the other order, so the
    /// directions from the first to the second turn over
    /// ([`Tier3Facts::moved`]).
    ///
    /// # Errors
    ///
    /// [`crate::TransformError::Corrupt`] where a side has no mate.
    fn reflected(
        &mut self,
        body: &Body<T>,
        map: &geom_core::Affine3<T>,
    ) -> Result<(), crate::TransformError> {
        self.turned(map);
        self.parting = -self.parting;
        self.parting_dir = -self.parting_dir;
        if let Some(horn) = &mut self.horn {
            horn.across = -horn.across;
        }
        let mate = |he| {
            crate::validate::mate(body, he).ok_or(crate::TransformError::Corrupt {
                found: "a kept tie's side with no mate",
            })
        };
        let [a, b] = self.sides;
        self.sides = [mate(b)?, mate(a)?];
        self.edges = [self.edges[1], self.edges[0]];
        // Each edge leaves the vertex at the end it did.
        self.from_start = [self.from_start[1], self.from_start[0]];
        Ok(())
    }

    /// The face whose corner the two sides are, and whether it is the
    /// horn between them (`Cusp`, wedge 0) or the whole turn but it
    /// (`Slit`, wedge 2π); `None` where they are no face's corner.
    #[must_use]
    pub fn horn(&self) -> Option<(FaceKey, geom_brep::WedgeEnd)> {
        self.horn.map(|h| (h.face, h.end))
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
    edges_along: SecondaryMap<VertexKey, Vec<EdgeAlongFace>>,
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
    records: RecordTies<T>,
}

/// **The ties a solid's confirmed records make, as the injectivity
/// question reads them** (`[topology.tiers]`, the finished body): two
/// vertices one shared vertex, edges tied end to end one shared edge.
/// Derived at each finish from the records it confirmed; the records store
/// no witness, and the one point kept here, a meeting's, is the confirm's
/// own reading of the record's cells.
///
/// One field holds ties no record need have made ([`Self::across`]): of two
/// vertices on one point key, which the question reads as one as it reads two
/// that a record ties.
#[derive(Clone, Debug)]
pub(crate) struct RecordTies<T: geom_core::Real> {
    pub(crate) vertices: Vec<[VertexKey; 2]>,
    /// **Each class of edges tied end to end**, the least edge first,
    /// each with whether it runs the other way from the least. Every pair
    /// of a class is a confirmed record of its own
    /// (`census::self_ties`).
    pub(crate) edges: Vec<Vec<(EdgeKey, bool)>>,
    /// **Each vertex a record ties to a point inside a line edge**: the
    /// question reads the vertex and that point as one shared vertex, the
    /// edge's rim cut there on each of its faces
    /// (`clearance::PointTies::cuts`).
    pub(crate) on_edges: Vec<(VertexKey, EdgeKey)>,
    /// **Each vertex a record ties to a point inside a face**: the
    /// question reads the vertex and that point as one shared vertex, a
    /// puncture of the face (`clearance::PointTies::punctures`).
    pub(crate) on_faces: Vec<(VertexKey, FaceKey)>,
    /// **Each pair of line edges a record ties along part of one line**,
    /// with the two vertices that end the span they share: an end of
    /// both, or an end of one that a record ties inside the other. The
    /// question cuts each edge at the other's end inside it and reads the
    /// two pieces over the span as one shared edge
    /// (`clearance::PointTies::spans`).
    pub(crate) spans: Vec<SpanTie>,
    /// **Each line edge a record ties along part of a plane or cylinder
    /// face's interior**, with the two points that end the overlap: the
    /// question reads the overlap as a slit of the face, a rim of no loop
    /// with a use each way (`clearance::PointTies::slits`).
    pub(crate) slits: Vec<SlitTie>,
    /// **Each pair of line edges a record ties at one point inside
    /// both**, no vertex there, the record citing the door's decision of
    /// the meeting: the question cuts each edge's rim at the point and
    /// reads the two cuts as one shared vertex, named
    /// [`TiePoint::Meeting`] by its place here
    /// (`clearance::PointTies::cuts`).
    pub(crate) meetings: Vec<MeetingTie<T>>,
    /// **The sides that leave two vertices the question reads as one along
    /// one ray, decided apart one order down**
    /// ([`crate::tied_vertex::ties_across`]): two of [`Self::vertices`], or
    /// two on one point key with no record. It is
    /// what [`Tier3Facts::ties`] keeps of one vertex's sides, kept under
    /// each of the two. The two are one shared vertex to the question, so
    /// it reads both alike.
    pub(crate) across: SecondaryMap<VertexKey, Vec<TiedVertex<T>>>,
    /// **The same of a vertex of [`Self::on_edges`] and the two ways its edge
    /// runs from it** ([`crate::tied_vertex::ties_at_feet`]): each tie with the
    /// vertex's class and which of its sides are pieces of a cut edge, which
    /// the question names (`clearance::boundary_of`).
    pub(crate) feet: Vec<crate::tied_vertex::FootTie<T>>,
    /// **Each pair of faces a record ties along a straight line inside
    /// both**: the question reads the two faces' cells across the line by
    /// one sign of their second derivative (`injective::touch_apart`), and
    /// the census cuts the two faces' sectors along it where it ends
    /// (`link::Link::cut_at_touches`).
    pub(crate) touches: Vec<TouchTie<T>>,
    /// **Each edge a record ties to a face at one point inside both**: the
    /// question cuts the edge's rim at the point and punctures the face
    /// there, and reads the two as one shared vertex, named
    /// [`TiePoint::Touch`] by its place here.
    pub(crate) edge_touches: Vec<EdgeTouch<T>>,
}

/// **An edge a record ties to a face at one point inside both**
/// ([`RecordTies::edge_touches`]), as tier 3′'s confirm reads the record: the
/// point, and the edge's parameter there. Tier 3 keeps an edge's side off a
/// face at a vertex, and here is none, so the tie brings the two it would
/// keep, one each way along the edge from the point, decided by the same
/// readings (`crate::edge_in_corner::touch_sides`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct EdgeTouch<T: geom_core::Real> {
    pub(crate) edge: EdgeKey,
    pub(crate) face: FaceKey,
    pub(crate) at: geom_core::Point3<T>,
    pub(crate) t: T,
    pub(crate) sides: [EdgeAlongFace; 2],
}

/// **Two faces a record ties along one straight line inside both**
/// ([`RecordTies::touches`]): the faces, a point of the line inside both,
/// and the two points that end it, each named by a record or a shared
/// vertex and never by where the line leaves a face. That the faces bound
/// an empty gap beside the line is what tier 3′ confirmed the record by
/// (`census::confirm_face_pair`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct TouchTie<T: geom_core::Real> {
    pub(crate) faces: [FaceKey; 2],
    pub(crate) at: geom_core::Point3<T>,
    pub(crate) ends: [TiePoint; 2],
}

/// **Whether two carriers tangent along a line meet nowhere else**: a plane
/// and a cylinder, or two cylinders, whose axes that line makes parallel. A
/// cone and a cylinder tangent along one ruling can cross further round, so
/// no other two are read by a touch line's tie.
pub(crate) fn meet_along_one_line<T: geom_core::Real>(
    a: &geom::Surface<T>,
    b: &geom::Surface<T>,
) -> bool {
    use geom::Surface::{Cylinder, Plane};
    matches!(
        (a, b),
        (Cylinder { .. }, Plane { .. } | Cylinder { .. }) | (Plane { .. }, Cylinder { .. })
    )
}

/// **What one record tie reaches** ([`RecordTies::reaches`]).
struct Reach {
    /// The point tier 3′ keeps the faces' runs from, where the faces meet
    /// there with no edge they share.
    from: Option<TiePoint>,
    /// The vertices the tie names.
    vertices: Vec<VertexKey>,
    /// The faces it reaches: those it names, the sides of an edge it
    /// names and the faces at `from`.
    faces: std::collections::BTreeSet<FaceKey>,
}

impl<T: geom_core::Real> RecordTies<T> {
    /// Each touch line's point, and each edge's touch point, on the image
    /// under `map`.
    fn place_touches(&mut self, map: &geom_core::Affine3<T>) {
        for touch in &mut self.touches {
            touch.at = map.transform_point(touch.at);
        }
        for touch in &mut self.edge_touches {
            touch.at = map.transform_point(touch.at);
        }
    }

    /// **What each tie reaches in `body`**: the one statement of which
    /// faces a kind of tie bears on, read by the runs tier 3′ keeps at it
    /// ([`Tier3Facts::keep_record_ties`]) and by the carry
    /// ([`Self::faces_read`]).
    fn reaches(&self, body: &Body<T>) -> Vec<Reach> {
        // Every kind of tie by name, so a new kind is named here before it
        // compiles. Naming is not reading, and a new cell inside a
        // `SpanTie`, `SlitTie`, `MeetingTie` or `TouchTie` compiles unread.
        let Self {
            vertices,
            edges,
            on_edges,
            on_faces,
            spans,
            slits,
            meetings,
            touches,
            edge_touches,
            // Of vertices a record ties, whose faces `vertices` names, or of
            // vertices on one point key, which no record reaches: a face
            // with such a tie is matched by no carry (`FaceFacts::same_as`).
            across: _,
            // Of the vertices and edges `on_edges` ties.
            feet: _,
        } = self;
        let sides = |e: EdgeKey| {
            let sides = (body.edges.get(e)).and_then(|e| {
                let [plus, minus] = [e.he_plus, e.he_minus].map(|he| body.face_of_half_edge(he));
                Some([plus?, minus?])
            });
            debug_assert!(
                sides.is_some(),
                "a tie names {e:?}, which bounds no face of the body"
            );
            sides.into_iter().flatten()
        };
        let at = |v: VertexKey| {
            body.half_edges
                .iter()
                .filter(move |(_, he)| he.start == v)
                .filter_map(|(k, _)| body.face_of_half_edge(k))
        };
        let mut out = Vec::new();
        // A tie's vertex, met by `others` with no edge they share.
        let mut met = |v: VertexKey, others: &[FaceKey]| {
            out.push(Reach {
                from: Some(TiePoint::Vertex(v)),
                vertices: vec![v],
                faces: at(v).chain(others.iter().copied()).collect(),
            });
        };
        for &v in vertices.iter().flatten() {
            met(v, &[]);
        }
        for &(v, e) in on_edges {
            met(v, &sides(e).collect::<Vec<_>>());
        }
        for &(v, f) in on_faces {
            met(v, &[f]);
        }
        for slit in slits {
            for end in slit.ends {
                // A meeting reaches the slit's face with its own edges'
                // below: the face holds the edge the slit's crosses.
                if let TiePoint::Vertex(v) = end {
                    met(v, &[slit.face]);
                }
            }
        }
        // A tie along an edge: its faces share the edge, so no run is kept
        // from a point of it.
        let mut along = |vertices: &[VertexKey], edges: &[EdgeKey], face: Option<FaceKey>| {
            out.push(Reach {
                from: None,
                vertices: vertices.to_vec(),
                faces: edges.iter().flat_map(|&e| sides(e)).chain(face).collect(),
            });
        };
        for class in edges {
            along(
                &[],
                &class.iter().map(|&(e, _)| e).collect::<Vec<_>>(),
                None,
            );
        }
        for span in spans {
            along(&span.ends, &span.edges, None);
        }
        for slit in slits {
            along(&[], &[slit.edge], Some(slit.face));
        }
        for (i, meeting) in meetings.iter().enumerate() {
            out.push(Reach {
                from: Some(TiePoint::Meeting(i)),
                vertices: Vec::new(),
                faces: meeting.edges.iter().flat_map(|&e| sides(e)).collect(),
            });
        }
        for (i, touch) in edge_touches.iter().enumerate() {
            out.push(Reach {
                from: Some(TiePoint::Touch(i)),
                vertices: Vec::new(),
                faces: sides(touch.edge).chain([touch.face]).collect(),
            });
        }
        // A touch line's ends are ties of their own, which reach the faces
        // there.
        for touch in touches {
            let vertex = |end: &TiePoint| match *end {
                TiePoint::Vertex(v) => Some(v),
                TiePoint::Meeting(_) | TiePoint::Touch(_) => None,
            };
            out.push(Reach {
                from: None,
                vertices: touch.ends.iter().filter_map(vertex).collect(),
                faces: touch.faces.into_iter().collect(),
            });
        }
        out
    }

    /// **The faces of `body` the question reads under one of these
    /// ties**: each face a tie reaches ([`Self::reaches`]), and each face
    /// holding a vertex on the point key of one it names, which the
    /// question reads by one class with it (`clearance::PointTies::of_tied`).
    /// What the question answered of such a face it answered beside the
    /// tie.
    pub(crate) fn faces_read(&self, body: &Body<T>) -> std::collections::BTreeSet<FaceKey> {
        let mut faces = std::collections::BTreeSet::new();
        let mut points = std::collections::BTreeSet::new();
        for reach in self.reaches(body) {
            faces.extend(reach.faces);
            for v in reach.vertices {
                let point = body.vertices.get(v).map(|v| v.point);
                debug_assert!(point.is_some(), "a tie names {v:?}, no vertex of the body");
                points.extend(point);
            }
        }
        debug_assert!(
            faces.iter().all(|&f| body.faces.contains_key(f)),
            "a tie names a face the body does not hold: {faces:?}"
        );
        if !points.is_empty() {
            let named = |v: VertexKey| {
                let vertex = body.vertices.get(v);
                vertex.is_some_and(|v| points.contains(&v.point))
            };
            faces.extend(
                body.face_views()
                    .filter(|f| f.boundary().any(|m| named(m.vertex())))
                    .map(crate::live::FaceView::key),
            );
        }
        faces
    }
}

impl<T: geom_core::Real> Default for RecordTies<T> {
    fn default() -> Self {
        Self {
            vertices: Vec::new(),
            edges: Vec::new(),
            on_edges: Vec::new(),
            on_faces: Vec::new(),
            spans: Vec::new(),
            slits: Vec::new(),
            meetings: Vec::new(),
            touches: Vec::new(),
            edge_touches: Vec::new(),
            across: SecondaryMap::new(),
            feet: Vec::new(),
        }
    }
}

/// **A point a solid's ties name** (`[topology.tiers]`): a vertex, read
/// by its class (alone, or with the vertices a point key or a
/// vertex–vertex, vertex–edge or vertex–face record ties to it), or a
/// point a record names where its two cells' interiors meet with no
/// vertex there ([`RecordTies::meetings`]). The question reads either as
/// one shared vertex of the faces that hold it, and tier 3′ keeps each
/// face's run from it under its key ([`Self::key`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum TiePoint {
    /// A vertex of the body.
    Vertex(VertexKey),
    /// The meeting at this place of [`RecordTies::meetings`].
    Meeting(usize),
    /// The touch at this place of [`RecordTies::edge_touches`].
    Touch(usize),
}

impl TiePoint {
    /// **The vertex key the point is read by**: a vertex's own; a
    /// meeting's on a slot past `2³¹`, its place above it, so no vertex
    /// of `body` shares it. `None` where that slot could be one `body`
    /// holds, or the place is too large to name so.
    pub(crate) fn key<T: geom_core::Real>(self, body: &Body<T>) -> Option<VertexKey> {
        // Meetings on the even slots, touches on the odd.
        let slot = match self {
            Self::Vertex(v) => return Some(v),
            Self::Meeting(i) => i.checked_mul(2)?,
            Self::Touch(i) => i.checked_mul(2)?.checked_add(1)?,
        };
        minted_past_the_arena(body.vertices.capacity(), u64::try_from(slot).ok()?).map(Into::into)
    }
}

/// **A key the question mints for a cell no arena holds**: slot `2³¹ +
/// offset`, version 1, so no key of an arena of `capacity` slots shares
/// it. `None` where the arena could hold that slot or the slot is too
/// large to name. The one minting of the question's own names: a
/// meeting's ([`TiePoint::key`]) and a cut rim's pieces'
/// (`clearance::piece_key`).
pub(crate) fn minted_past_the_arena(capacity: usize, offset: u64) -> Option<slotmap::KeyData> {
    const FIRST: u64 = 1 << 31;
    let idx = FIRST.checked_add(offset)?;
    let held = u64::try_from(capacity).ok()?;
    (held < FIRST && idx < u64::from(u32::MAX)).then(|| slotmap::KeyData::from_ffi((1 << 32) | idx))
}

/// **Two edges a record ties at one point inside both**, each a line or a
/// circle
/// ([`RecordTies::meetings`]): the point as tier 3′'s confirm reads the
/// record's cells meeting, and its parameter on each edge's carrier, the
/// first edge's first. The question cuts each rim at its own parameter,
/// at the carrier's point there; the point itself is read only where
/// tier 3′ keeps each face's run from it, at the gate.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MeetingTie<T: geom_core::Real> {
    pub(crate) edges: [EdgeKey; 2],
    pub(crate) at: geom_core::Point3<T>,
    pub(crate) params: [T; 2],
    pub(crate) part: MeetingPart<T>,
}

/// **How the two edges of a [`MeetingTie`] part at it**, at the first order
/// that decides it: no meeting is a tie with that undecided.
#[derive(Clone, Copy, Debug)]
pub(crate) enum MeetingPart<T: geom_core::Real> {
    /// Their tangents are decided apart: they cross at first order.
    Crossing,
    /// Their tangents are not, and they are decided apart one order down
    /// each way along them ([`crate::tied_vertex::read_meeting`]). Tier 3
    /// keeps no fact at a point that is no vertex, so the tie brings what it
    /// keeps at one: each a [`TiedVertex`] whose sides leave the meeting,
    /// `from_start` where along the edge's parameter.
    Tangent([TiedVertex<T>; 2]),
}

impl<T: geom_core::Real> MeetingTie<T> {
    fn ties_mut(&mut self) -> &mut [TiedVertex<T>] {
        match &mut self.part {
            MeetingPart::Crossing => &mut [],
            MeetingPart::Tangent(ties) => ties,
        }
    }
}

/// A line edge a record ties along part of a plane or cylinder face's interior, and
/// the two points that end the overlap ([`RecordTies::slits`]): a vertex, or
/// the recorded meeting of the edge with an edge of the face's rim, by its
/// place among the same ties' [`RecordTies::meetings`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SlitTie {
    pub(crate) edge: EdgeKey,
    pub(crate) face: FaceKey,
    pub(crate) ends: [TiePoint; 2],
}

/// Two line edges a record ties along part of one line, and the two
/// vertices that end the span they share ([`RecordTies::spans`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SpanTie {
    pub(crate) edges: [EdgeKey; 2],
    pub(crate) ends: [VertexKey; 2],
}

/// **A residual a tier-3 check decided zero, as the body's scalar holds
/// it** ([`geom_brep::Recorded`]): the record where the scalar certifies
/// and `None` where the check holds none (a read on a spline chart), and
/// nothing at a dual, which holds no certificate (the `geom-core` README,
/// DL5.3). Kept beside the verdict, never decided again here.
pub type HeldResidual<T> = <T as geom_core::Real>::Carries<Option<geom_brep::Recorded<T>>>;

/// **A place the solid meets itself**, as tier 3 found it, in the
/// census's words: two edges leaving a vertex along one carrier
/// (`crate::tied_vertex::settle`), a coincidence and not a tie; an edge
/// leaving a vertex along a face it lies on, inside the face's corner
/// there (`crate::edge_in_corner`), a coincidence too; or a face's
/// boundary touching itself (`crate::loop_crossing`). No fact of it is
/// kept.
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

    /// Whether tier 3 found `x` and `y` along one carrier **from a vertex
    /// they share**. Its one reader is [`crate::edge_in_corner`], and tier 3
    /// (`validate::tier3_errors`) runs that after the tied vertices
    /// ([`crate::tied_vertex`]), which hand on such a pair alone, and before
    /// check 9's loop arm ([`crate::loop_crossing`]), which hands on two
    /// edges of a loop that overlap anywhere along it: two arcs of one circle
    /// that overlap on their far side are not held yet when a corner between
    /// them is read.
    pub(crate) fn holds(&self, x: EdgeKey, y: EdgeKey) -> bool {
        let [a, b] = crate::census::ordered(x, y);
        let along = crate::CensusContact::EdgeEdgeOverlap { a, b };
        self.0.iter().any(|t| t.contact == along)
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
            edges_along: SecondaryMap::new(),
            records: RecordTies::default(),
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
    /// at, and those on a point key another vertex of their solid holds
    /// ([`crate::clearance::PointTies`], the question's own classes). The corners
    /// about a vertex of a closed two-manifold form one cycle, each next
    /// to the two it shares an edge with, so two faces that share the
    /// vertex and no edge at it are not neighbours in a cycle of at least
    /// four. Two vertices on one point key are one shared vertex to the
    /// embedding question, so every face at either meets the other's
    /// faces there with no edge. A vertex the
    /// rule misses keeps no run, and a pair near it alone then reads no
    /// extent and is not certified: the miss refuses, it does not
    /// permit.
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
        let ties = crate::clearance::PointTies::of(body);
        for (vertex, faces) in fans
            .iter()
            .filter(|&(vertex, faces)| faces.len() > 3 || ties.is_tied(vertex))
        {
            self.keep_runs_at(body, wedges, vertex, faces);
        }
    }

    /// Each of `faces`' run from `vertex`.
    fn keep_runs_at(
        &mut self,
        body: &Body<T>,
        wedges: &crate::WedgeReach<'_, T>,
        vertex: VertexKey,
        faces: &[FaceKey],
    ) where
        T: geom_core::Decide,
    {
        let Some(&at) = body
            .vertices
            .get(vertex)
            .and_then(|v| body.points.get(v.point))
        else {
            return; // unreachable on tier-1 input
        };
        for &face in faces {
            self.keep_vertex_run(face, vertex, wedges.run_from_vertex(face, at));
        }
    }

    /// **Keep tier 3′'s ties** ([`RecordTies`]) and each face's run from
    /// each vertex one of them ties: the faces at either vertex meet the
    /// other's there with no edge, as at a shared point key
    /// ([`Self::keep_fan_runs`]). A vertex tied inside an edge or a face
    /// is met there by the edge's faces or the face too, so each keeps its
    /// run from the vertex's point under the vertex's key; and each face
    /// of a meeting's two edges keeps its run from the meeting's point
    /// under the meeting's key ([`TiePoint::key`]).
    pub(crate) fn keep_record_ties(
        &mut self,
        body: &Body<T>,
        ties: RecordTies<T>,
        band: geom_core::Band,
    ) where
        T: geom_core::Decide,
    {
        let reaches = ties.reaches(body);
        if reaches.iter().any(|r| r.from.is_some()) {
            let wedges = crate::WedgeReach::new(body, band);
            for Reach { from, faces, .. } in reaches {
                let faces: Vec<FaceKey> = faces.into_iter().collect();
                match from {
                    None => {}
                    Some(TiePoint::Vertex(v)) => self.keep_runs_at(body, &wedges, v, &faces),
                    // A meeting's four faces (three where one face holds
                    // both edges) run from its point, under its key; a
                    // point the question cannot name it refuses.
                    Some(point @ (TiePoint::Meeting(_) | TiePoint::Touch(_))) => {
                        let at = match point {
                            TiePoint::Meeting(i) => ties.meetings[i].at,
                            TiePoint::Touch(i) => ties.edge_touches[i].at,
                            TiePoint::Vertex(_) => continue,
                        };
                        if let Some(key) = point.key(body) {
                            for face in faces {
                                let run = wedges.run_from_vertex(face, at);
                                self.keep_vertex_run(face, key, run);
                            }
                        }
                    }
                }
            }
            // A slit's face runs from the edge too, as a face does from an
            // edge of its own.
            for slit in &ties.slits {
                if let Some(curve) = body.edge(slit.edge).and_then(|e| e.certified()) {
                    let run = wedges.run_from_edge(slit.face, curve.carrier(), curve.params());
                    self.keep_edge_run(slit.face, slit.edge, run);
                }
            }
        }
        self.records = ties;
    }

    /// Tier 3′'s ties ([`Self::keep_record_ties`]).
    pub(crate) fn record_ties(&self) -> &RecordTies<T> {
        &self.records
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

    pub(crate) fn keep_edge_along(&mut self, vertex: VertexKey, fact: EdgeAlongFace) {
        if !self.edges_along.contains_key(vertex) {
            self.edges_along.insert(vertex, Vec::new());
        }
        self.edges_along[vertex].push(fact);
    }

    /// **These facts on the aggregate `dst` their body `src` was grafted
    /// into** with `keys` ([`crate::Assembled::graft_finished`]): every
    /// key re-keyed to the one the graft minted for it. The sides of a tie
    /// and of an edge along a face are half-edges, which the key bridge does
    /// not name: each is the side
    /// of its edge's image in the same slot (`he_plus` or `he_minus`), as
    /// the transplant mints it. Nothing else changes: a disjoint graft
    /// moves no datum, so every length and class is the source's, and an
    /// edge's start and end are its curve's, which the graft carries on its
    /// own parameter.
    ///
    /// # Panics
    ///
    /// Where `keys` has no image of a key the facts hold, or a half-edge
    /// the facts hold is not on `src`: the graft maps every cell of its
    /// source and the facts are that source's, so either is a kernel bug.
    pub(crate) fn grafted_into(
        &self,
        src: &crate::Body<T>,
        dst: &crate::Body<T>,
        keys: &crate::GraftKeys,
    ) -> Self {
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
            edges_along,
            on_plane,
            // Re-derived over the graft's own records at its gate
            // (`AtRestBody::read_ties`), never carried from an arrival.
            records: _,
            vertices_on_plane,
            end_pins,
            closes,
        } = self;
        let mut grafted = Self::default();
        for (e, class) in classes {
            grafted.classes.insert(edge(e), *class);
        }
        for (f, runs) in edge_runs {
            grafted.edge_runs.insert(
                face(f),
                runs.iter().map(|(&e, &run)| (edge(e), run)).collect(),
            );
        }
        // A run under a meeting's key ([`TiePoint::key`]) names no vertex
        // of `src`: it is the records' reading, re-derived with them at the
        // graft's gate.
        for (f, runs) in vertex_runs {
            grafted.vertex_runs.insert(
                face(f),
                runs.iter()
                    .filter(|&(&v, _)| src.vertices.contains_key(v))
                    .map(|(&v, &run)| (vertex(v), run))
                    .collect(),
            );
        }
        for (f, at) in singular {
            grafted
                .singular
                .insert(face(f), at.iter().map(|&v| vertex(v)).collect());
        }
        for (f, edges) in on_plane {
            grafted.on_plane.insert(
                face(f),
                edges
                    .iter()
                    .map(|(&e, held)| (edge(e), held.clone()))
                    .collect(),
            );
        }
        for (f, at) in vertices_on_plane {
            grafted.vertices_on_plane.insert(
                face(f),
                at.iter()
                    .map(|(&v, held)| (vertex(v), held.clone()))
                    .collect(),
            );
        }
        for (e, pins) in end_pins {
            grafted.end_pins.insert(edge(e), pins.clone());
        }
        for (e, at) in closes {
            grafted.closes.insert(edge(e), *at);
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
            grafted.ties.insert(vertex(v), ties);
        }
        for (v, facts) in edges_along {
            let facts = facts
                .iter()
                .map(|fact| EdgeAlongFace {
                    side: side(fact.side),
                    edge: edge(fact.edge),
                    face: face(fact.face),
                    ..*fact
                })
                .collect();
            grafted.edges_along.insert(vertex(v), facts);
        }
        grafted
    }

    /// **`other`'s facts beside these**: the facts of two arrivals of one
    /// disjoint graft, whose keys no two share.
    ///
    /// # Panics
    ///
    /// Where a key is held by both: two arrivals of a disjoint graft
    /// share no cell, so that is a kernel bug.
    pub(crate) fn absorb(&mut self, other: Self) {
        fn into<K: slotmap::Key, V>(mine: &mut SecondaryMap<K, V>, theirs: SecondaryMap<K, V>) {
            for (k, v) in theirs {
                if mine.insert(k, v).is_some() {
                    unreachable!(
                        "two arrivals of one disjoint graft hold a fact at one key: the graft \
                         mints fresh keys for every cell, so this is a kernel defect"
                    );
                }
            }
        }
        let Self {
            classes,
            edge_runs,
            vertex_runs,
            singular,
            ties,
            edges_along,
            // Re-derived over the graft's own records at its gate
            // (`AtRestBody::read_ties`), never carried from an arrival.
            records: _,
            on_plane,
            vertices_on_plane,
            end_pins,
            closes,
        } = other;
        into(&mut self.classes, classes);
        into(&mut self.edge_runs, edge_runs);
        into(&mut self.vertex_runs, vertex_runs);
        into(&mut self.singular, singular);
        into(&mut self.ties, ties);
        into(&mut self.edges_along, edges_along);
        into(&mut self.on_plane, on_plane);
        into(&mut self.vertices_on_plane, vertices_on_plane);
        into(&mut self.end_pins, end_pins);
        into(&mut self.closes, closes);
    }

    /// **These facts on `body`'s image under `map`**, an isometry's
    /// affine form; `reflected` where it reverses orientation. A tie's
    /// directions (its ray, the direction it parts along, the whole
    /// parting and its unit direction) move with the body, as vectors.
    /// Under a reflection the image's loops run the other way, each
    /// half-edge arriving where it left, so a tie's sides are the mates
    /// of its sides, in the other order: the image's corner leaves along
    /// the edge it arrived along. Its edges swap with them, and which end of
    /// each it leaves, and the directions from the first side to the second
    /// turn over. An edge along a face has the mate of its side; the side of
    /// the face it goes to is kept, the outward normal reflected with the
    /// body. A fact of an edge's start and end (its end pins, where its faces
    /// close) is of its curve's ends, and holds as it stands: the image's
    /// curve keeps its parameter ([`crate::mirror`]), whichever half-edge
    /// walks it forward. Every other fact is a length, a class or a key of an
    /// edge, a face or a vertex, the same on the image.
    ///
    /// # Errors
    ///
    /// [`crate::TransformError::Corrupt`] where, under a reflection, a side
    /// of a tie or of an edge along a face has no mate on `body`: a kept
    /// fact names its body's half-edges, so that is a stored contradiction.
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
        moved.records.place_touches(map);
        for touch in &mut moved.records.edge_touches {
            for fact in &mut touch.sides {
                fact.reflected(body)?;
            }
        }
        for meeting in &mut moved.records.meetings {
            meeting.at = map.transform_point(meeting.at);
            for tie in meeting.ties_mut() {
                tie.reflected(body, map)?;
            }
        }
        let Self { ties, records, .. } = &mut moved;
        for (_, ties) in ties.iter_mut().chain(&mut records.across) {
            for tie in ties {
                tie.reflected(body, map)?;
            }
        }
        for foot in &mut records.feet {
            foot.tie.reflected(body, map)?;
            // The tie's sides change places.
            foot.inside.reverse();
        }
        for (_, facts) in &mut moved.edges_along {
            for fact in facts {
                fact.reflected(body)?;
            }
        }
        Ok(moved)
    }

    /// **These facts on their body's image under a rigid motion's
    /// affine form `map`** ([`Self::moved`] without a reflection): each
    /// tie's directions move as vectors, and nothing else changes. A rigid
    /// motion keeps every loop's direction, so no side is read again and
    /// nothing can refuse.
    pub(crate) fn turned(&self, map: &geom_core::Affine3<T>) -> Self {
        let mut turned = self.clone();
        turned.records.place_touches(map);
        for meeting in &mut turned.records.meetings {
            meeting.at = map.transform_point(meeting.at);
            for tie in meeting.ties_mut() {
                tie.turned(map);
            }
        }
        let Self { ties, records, .. } = &mut turned;
        for (_, ties) in ties.iter_mut().chain(&mut records.across) {
            for tie in ties {
                tie.turned(map);
            }
        }
        for foot in &mut records.feet {
            foot.tie.turned(map);
        }
        turned
    }

    /// The edges that leave `vertex` along a face, inside its corner.
    #[must_use]
    pub fn edges_along(&self, vertex: VertexKey) -> &[EdgeAlongFace] {
        self.edges_along.get(vertex).map_or(&[], Vec::as_slice)
    }

    /// The ties between `vertex`'s own sides: empty where no two of them
    /// leave it along one ray. A tie between one of its sides and one at
    /// another vertex, one with it on its point key or by a contact record, is not among
    /// them: the embedding question alone reads those, with these.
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

/// **Tier 3's facts at the cells of one face**: what the embedding
/// question's facts are built from (`injective::Facts::of`), and what the
/// carry compares ([`Self::same_as`]). A class, an edge's end pins and a
/// kept tie are of an edge or a vertex, whatever the face, so those are held for the cells it
/// was made over alone and answer nothing of any other. An edge along a
/// face is of a vertex as a tie is. The runs, the
/// singular vertices and the edges and vertices read on the plane, each with
/// the residual its check held, are kept under the face
/// and held whole, so one kept at a cell that is no place of it still
/// answers, and [`Self::same_as`] matches no face with one. A fact is stored in [`Tier3Facts`], named in [`Self::of`],
/// and then compared or left out by name in [`Self::same_as`]: until it is,
/// it does not compile, and until it is here, `Facts::of` cannot read it.
#[derive(Clone, Debug)]
pub(crate) struct FaceFacts<'a, T: geom_core::Real> {
    classes: BTreeMap<EdgeKey, EdgeClass>,
    edge_runs: Option<&'a BTreeMap<EdgeKey, Lever<T>>>,
    vertex_runs: Option<&'a BTreeMap<VertexKey, Lever<T>>>,
    singular: &'a [VertexKey],
    ties: BTreeMap<VertexKey, &'a [TiedVertex<T>]>,
    edges_along: BTreeMap<VertexKey, &'a [EdgeAlongFace]>,
    across: BTreeMap<VertexKey, &'a [TiedVertex<T>]>,
    on_plane: Option<&'a BTreeMap<EdgeKey, HeldResidual<T>>>,
    vertices_on_plane: Option<&'a BTreeMap<VertexKey, HeldResidual<T>>>,
    end_pins: BTreeMap<EdgeKey, &'a T::Carries<[geom_brep::Recorded<T>; 2]>>,
    /// No reading of a face takes it yet; compared, so that one that does
    /// finds a carried answer given on the same.
    closes: BTreeMap<EdgeKey, geom_brep::contact::CreaseCloses>,
}

impl<'a, T: geom_core::Real> FaceFacts<'a, T> {
    /// `kept`'s facts of `face`, over its cells `edges` and `vertices`.
    pub(crate) fn of(
        kept: &'a Tier3Facts<T>,
        face: FaceKey,
        edges: impl IntoIterator<Item = EdgeKey>,
        vertices: impl IntoIterator<Item = VertexKey>,
    ) -> Self {
        let Tier3Facts {
            classes,
            edge_runs,
            vertex_runs,
            singular,
            ties,
            edges_along,
            on_plane,
            vertices_on_plane,
            end_pins,
            closes,
            // Read as the names of the face's own cells
            // (`clearance::PointTies`), and no fact of the face but the
            // sides it reads apart across two tied vertices. Those are the
            // face's own to compare ([`Self::same_as`]): the carry leaves out
            // a face that reads a tie a record made
            // ([`RecordTies::faces_read`]), and one made on a point key alone
            // is in no record and is told by them.
            records: RecordTies { across, .. },
        } = kept;
        let edges: Vec<EdgeKey> = edges.into_iter().collect();
        let vertices: Vec<VertexKey> = vertices.into_iter().collect();
        let at = |ties: &'a SecondaryMap<VertexKey, Vec<TiedVertex<T>>>| {
            (vertices.iter())
                .filter_map(|&v| Some((v, ties.get(v)?.as_slice())))
                .collect()
        };
        Self {
            classes: (edges.iter())
                .filter_map(|&e| Some((e, *classes.get(e)?)))
                .collect(),
            end_pins: (edges.iter())
                .filter_map(|&e| Some((e, end_pins.get(e)?)))
                .collect(),
            closes: (edges.iter())
                .filter_map(|&e| Some((e, *closes.get(e)?)))
                .collect(),
            edge_runs: edge_runs.get(face),
            vertex_runs: vertex_runs.get(face),
            singular: singular.get(face).map_or(&[], Vec::as_slice),
            ties: at(ties),
            across: at(across),
            edges_along: (vertices.iter())
                .filter_map(|&v| Some((v, edges_along.get(v)?.as_slice())))
                .collect(),
            on_plane: on_plane.get(face),
            vertices_on_plane: vertices_on_plane.get(face),
        }
    }

    /// [`Tier3Facts::class`]; `None` for an edge the face was not made over.
    pub(crate) fn class(&self, edge: EdgeKey) -> Option<EdgeClass> {
        self.classes.get(&edge).copied()
    }

    /// [`Tier3Facts::edge_run`] of the face.
    pub(crate) fn edge_run(&self, edge: EdgeKey) -> Option<Lever<T>> {
        self.edge_runs?.get(&edge).copied()
    }

    /// [`Tier3Facts::vertex_run`] of the face.
    pub(crate) fn vertex_run(&self, vertex: VertexKey) -> Option<Lever<T>> {
        self.vertex_runs?.get(&vertex).copied()
    }

    /// [`Tier3Facts::singular`] of the face.
    pub(crate) fn singular(&self) -> &'a [VertexKey] {
        self.singular
    }

    /// **Every tie the question reads at `vertex`**: those between its own
    /// sides ([`Tier3Facts::ties`]), and those across two
    /// vertices ([`RecordTies::across`]) that part this face from another, `own`
    /// telling the face's edges. None for a vertex the face was not made
    /// over.
    ///
    /// A tie across two vertices between two edges of this one face is left out:
    /// it would reach only the readers of a face's lens or horn, and no row
    /// shows what they make of one
    /// (`work/embedgate/a-tie-across-a-record-between-one-faces-own-edges-is-not-read.md`).
    pub(crate) fn ties(
        &self,
        vertex: VertexKey,
        own: impl Fn(EdgeKey) -> bool,
    ) -> impl Iterator<Item = &'a TiedVertex<T>> {
        let at = |ties: &BTreeMap<VertexKey, &'a [TiedVertex<T>]>| {
            ties.get(&vertex).copied().unwrap_or_default()
        };
        let across = at(&self.across).iter();
        at(&self.ties)
            .iter()
            .chain(across.filter(move |t| !t.edges().into_iter().all(&own)))
    }

    /// [`Tier3Facts::edges_along`]; none for a vertex the face was not made
    /// over.
    pub(crate) fn edges_along(&self, vertex: VertexKey) -> &'a [EdgeAlongFace] {
        self.edges_along.get(&vertex).copied().unwrap_or_default()
    }

    /// [`Tier3Facts::on_plane`] of the face.
    pub(crate) fn on_plane(&self) -> impl Iterator<Item = (EdgeKey, &'a HeldResidual<T>)> {
        self.on_plane
            .into_iter()
            .flatten()
            .map(|(&e, held)| (e, held))
    }

    /// [`Tier3Facts::vertices_on_plane`] of the face.
    pub(crate) fn vertices_on_plane(
        &self,
    ) -> impl Iterator<Item = (VertexKey, &'a HeldResidual<T>)> {
        self.vertices_on_plane
            .into_iter()
            .flatten()
            .map(|(&v, held)| (v, held))
    }

    /// [`Tier3Facts::end_pins`]; `None` for an edge the face was not made
    /// over.
    pub(crate) fn end_pins(
        &self,
        edge: EdgeKey,
    ) -> Option<&'a T::Carries<[geom_brep::Recorded<T>; 2]>> {
        self.end_pins.get(&edge).copied()
    }
}

impl<T: geom_core::CertifiedEnclosure> FaceFacts<'_, T> {
    /// **Whether these are `other`'s facts, place for place**: `edges` and
    /// `vertices` the places of the two faces' boundaries, this face's
    /// beside the other's. No kept tie, and no edge along a face, at a place
    /// of either: a face with one matches none. A fact kept of the face at a cell that is none of its
    /// places (a run under a key the question mints) is no place's to
    /// compare, and matches none.
    ///
    /// A residual a check held is compared by its value and by how it was
    /// decided ([`geom_brep::Recorded::same_as`]), not by its cell's being
    /// there alone, and an edge's two pins, and where its faces close, start
    /// with start, end with end:
    /// two places name one edge the same way round.
    pub(crate) fn same_as(
        &self,
        other: &Self,
        edges: &[(EdgeKey, EdgeKey)],
        vertices: &[(VertexKey, VertexKey)],
    ) -> bool {
        let Self {
            classes,
            edge_runs,
            vertex_runs,
            singular,
            ties,
            edges_along,
            across,
            on_plane,
            vertices_on_plane,
            end_pins,
            closes,
        } = self;
        let held = |a: Option<&HeldResidual<T>>, b: Option<&HeldResidual<T>>| match (a, b) {
            (None, None) => true,
            (Some(a), Some(b)) => match (T::held(a), T::held(b)) {
                (None, None) => true,
                (Some(a), Some(b)) => a.same_as(b),
                _ => false,
            },
            _ => false,
        };
        let pins = |a: EdgeKey, b: EdgeKey| match (end_pins.get(&a), other.end_pins.get(&b)) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                let ([a0, a1], [b0, b1]) = (T::held(a), T::held(b));
                a0.same_as(b0) && a1.same_as(b1)
            }
            _ => false,
        };
        let run = |a: Option<&Lever<T>>, b: Option<&Lever<T>>| match (a, b) {
            (None, None) => true,
            (Some(a), Some(b)) => a.length().same_value(b.length()),
            _ => false,
        };
        let edge_places = |mine: &[EdgeKey], theirs: &[EdgeKey]| {
            mine.iter().all(|e| edges.iter().any(|(a, _)| a == e))
                && theirs.iter().all(|e| edges.iter().any(|(_, b)| b == e))
        };
        let vertex_places = |mine: &[VertexKey], theirs: &[VertexKey]| {
            mine.iter().all(|v| vertices.iter().any(|(a, _)| a == v))
                && theirs.iter().all(|v| vertices.iter().any(|(_, b)| b == v))
        };
        fn keys<K: Copy, V>(runs: Option<&BTreeMap<K, V>>) -> Vec<K> {
            runs.into_iter().flat_map(|r| r.keys().copied()).collect()
        }
        edge_places(&keys(*edge_runs), &keys(other.edge_runs))
            && vertex_places(&keys(*vertex_runs), &keys(other.vertex_runs))
            && edge_places(&keys(*on_plane), &keys(other.on_plane))
            && vertex_places(&keys(*vertices_on_plane), &keys(other.vertices_on_plane))
            && vertex_places(singular, other.singular)
            && edges.iter().all(|&(a, b)| {
                classes.get(&a) == other.classes.get(&b)
                    && closes.get(&a) == other.closes.get(&b)
                    && run(
                        edge_runs.and_then(|r| r.get(&a)),
                        other.edge_runs.and_then(|r| r.get(&b)),
                    )
                    && held(
                        on_plane.and_then(|r| r.get(&a)),
                        other.on_plane.and_then(|r| r.get(&b)),
                    )
                    && pins(a, b)
            })
            && vertices.iter().all(|&(a, b)| {
                run(
                    vertex_runs.and_then(|r| r.get(&a)),
                    other.vertex_runs.and_then(|r| r.get(&b)),
                ) && singular.contains(&a) == other.singular.contains(&b)
                    && held(
                        vertices_on_plane.and_then(|r| r.get(&a)),
                        other.vertices_on_plane.and_then(|r| r.get(&b)),
                    )
            })
            && [ties, across, &other.ties, &other.across]
                .into_iter()
                .all(|kept| kept.values().all(|t| t.is_empty()))
            && [edges_along, &other.edges_along]
                .into_iter()
                .all(|kept| kept.values().all(|f| f.is_empty()))
    }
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
    /// meet at or on a shared point key, through the doors tier 3 keeps
    /// them by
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
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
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

    /// **An edge along a face keeps its side through every door that carries
    /// facts.** A fact stated by hand on a brick, an edge leaving a corner
    /// against the face opposite it: turned, it is unchanged; mirrored, its
    /// half-edge is the other of the same edge, which leaves the vertex on
    /// the image's reversed loops, and the edge, the end it leaves by, the
    /// face and the side are the same; grafted beside another brick, every
    /// key is the graft's and the side the image of its side; absorbed into
    /// the other's facts, it is still there. Red if any door drops the fact,
    /// or turns its side or its end over.
    #[test]
    fn an_edge_along_a_face_keeps_its_side_through_every_carry() {
        let tol = Tol::witness();
        let brick = |x: f64| {
            crate::test_support_fixtures::brick::<f64>((x, x + 1.0), (0.0, 1.0), (0.0, 1.0), tol)
        };
        let body = brick(0.0);
        for (side, h) in body.half_edges() {
            let (vertex, edge) = (h.start, h.edge);
            let from_start = body.get_edge(edge).unwrap().he_plus == side;
            let face = body
                .faces()
                .map(|(f, _)| f)
                .find(|&f| !crate::edge_faces(&body, edge).contains(&f))
                .unwrap();
            for outward in [true, false] {
                let mut facts = super::Tier3Facts::default();
                facts.keep_edge_along(
                    vertex,
                    super::EdgeAlongFace {
                        side,
                        edge,
                        from_start,
                        face,
                        outward,
                    },
                );
                let read = |facts: &super::Tier3Facts<f64>, v| {
                    let [f] = facts.edges_along(v) else {
                        panic!("one fact kept: {:?}", facts.edges_along(v));
                    };
                    (f.side(), f.edge(), f.from_start(), f.face(), f.outward())
                };
                let z = geom_core::Vec3::unit_z();
                let turn =
                    geom_core::Affine3::rotation_about_axis(geom_core::Point3::origin(), z, 1.0);
                let turned = facts.moved(&body, &turn, false).unwrap();
                assert_eq!(
                    read(&turned, vertex),
                    (side, edge, from_start, face, outward)
                );
                let mirror = geom_core::linalg::frame::mirror_across_unit_plane(
                    geom_core::Point3::origin(),
                    geom_core::UnitVec3::squared(z),
                );
                let mirrored = facts.moved(&body, &mirror, true).unwrap();
                let mate = crate::validate::mate(&body, side).unwrap();
                assert_eq!(
                    read(&mirrored, vertex),
                    (mate, edge, from_start, face, outward)
                );
                let mut both = brick(5.0);
                let keys = crate::instance::graft_disjoint_all_keyed(&mut both, &body).unwrap();
                let grafted = facts.grafted_into(&body, &both, &keys);
                let (v, e) = (keys.vertex(vertex).unwrap(), keys.edge(edge).unwrap());
                let record = both.get_edge(e).unwrap();
                let image = if from_start {
                    record.he_plus
                } else {
                    record.he_minus
                };
                let want = (image, e, from_start, keys.face(face).unwrap(), outward);
                assert_eq!(read(&grafted, v), want);
                let mut held = super::Tier3Facts::default();
                held.absorb(grafted);
                assert_eq!(read(&held, v), want);
            }
        }
    }

    /// **Every fact tier 3 keeps of a face is compared**
    /// ([`super::FaceFacts::same_as`]): a brick's face against itself, then
    /// with one fact of it taken away, moved or added, on one side and then
    /// the other. Red if a fact is left out of the comparison.
    #[test]
    fn a_face_with_any_fact_changed_is_not_the_same() {
        use super::{EdgeClass, FaceFacts, Tier3Facts};
        type Change = fn(&mut Tier3Facts<f64>, crate::FaceKey, crate::EdgeKey, crate::VertexKey);
        fn band(value: f64) -> geom_brep::Recorded<f64> {
            geom_brep::Recorded::stated(value, geom_brep::DecidedBy::Band)
        }
        fn value(value: f64) -> geom_brep::Recorded<f64> {
            geom_brep::Recorded::stated(value, geom_brep::DecidedBy::Value)
        }
        let tol = Tol::witness();
        let body = crate::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let kept = crate::geometric(&body, tol)
            .expect("tier 3")
            .facts()
            .clone();
        let (face, _) = body.faces().next().expect("a face");
        let view = body.proven_face(face);
        let edges: Vec<_> = view.edge_set().into_iter().map(|e| (e, e)).collect();
        let vertices: Vec<_> = (view.boundary())
            .map(|m| (m.vertex(), m.vertex()))
            .collect();
        fn at<'a>(
            kept: &'a Tier3Facts<f64>,
            face: crate::FaceKey,
            edges: &[(crate::EdgeKey, crate::EdgeKey)],
            vertices: &[(crate::VertexKey, crate::VertexKey)],
        ) -> FaceFacts<'a, f64> {
            FaceFacts::of(
                kept,
                face,
                edges.iter().map(|e| e.0),
                vertices.iter().map(|v| v.0),
            )
        }
        let same = |a: &Tier3Facts<f64>, b: &Tier3Facts<f64>| {
            at(a, face, &edges, &vertices).same_as(
                &at(b, face, &edges, &vertices),
                &edges,
                &vertices,
            )
        };
        assert!(same(&kept, &kept), "a face against itself");
        // Another face's edge, which tier 3 classed, is no cell of this
        // one: its facts answer nothing of it.
        let facts = at(&kept, face, &edges, &vertices);
        let foreign = (body.edges())
            .map(|(e, _)| e)
            .find(|&e| edges.iter().all(|&(own, _)| own != e))
            .expect("an edge off the face");
        assert!(kept.class(foreign).is_some() && facts.class(edges[0].0).is_some());
        assert_eq!(facts.class(foreign), None, "an edge off the face");
        assert!(facts.edge_run(foreign).is_none());
        // The first edge's two pins and its residual, and the first vertex's,
        // stated apart from each other, so a swap or a move of one shows.
        let kept = {
            let (mut k, e, v) = (kept, edges[0].0, vertices[0].0);
            assert!(k.end_pins(e).is_some(), "check 2 kept the edge's pins");
            assert!(k.on_plane[face].contains_key(&e), "check 5 kept the edge");
            assert!(
                k.vertices_on_plane[face].contains_key(&v),
                "check 3 kept the vertex"
            );
            k.end_pins.insert(e, [band(1e-10), band(2e-10)]);
            k.on_plane[face].insert(e, Some(band(3e-10)));
            k.vertices_on_plane[face].insert(v, Some(band(4e-10)));
            k
        };
        assert!(
            same(&kept, &kept),
            "the stated residuals against themselves"
        );
        let changes: [(&str, Change); 28] = [
            ("class gone", |k, _, e, _| {
                k.classes.remove(e);
            }),
            ("class changed", |k, _, e, _| {
                // A brick's edges are creases.
                assert_ne!(k.class(e), Some(EdgeClass::Seam));
                k.classes.insert(e, EdgeClass::Seam);
            }),
            ("where a crease closes gone", |k, _, e, _| {
                assert!(k.closes.remove(e).is_some(), "read on a brick's edge");
            }),
            ("where a crease closes changed", |k, _, e, _| {
                // A brick's faces stand apart up to both ends.
                let order = geom_brep::contact::CloseOrder::First;
                let closes = k.closes.get_mut(e).expect("read on a brick's edge");
                assert_eq!(closes.start, None);
                closes.start = Some(order);
            }),
            ("edge run gone", |k, f, e, _| {
                k.edge_runs[f].remove(&e);
            }),
            ("edge run changed", |k, f, e, _| {
                let run = k.edge_run(f, e).expect("a run");
                k.keep_edge_run(f, e, run.max(geom_core::test_support::fixture_lever(7.0)));
            }),
            ("vertex run added", |k, f, _, v| {
                k.keep_vertex_run(f, v, geom_core::test_support::fixture_lever(7.0));
            }),
            ("a run from no place of the face", |k, f, _, _| {
                let minted = super::minted_past_the_arena(0, 3).expect("a key").into();
                k.keep_vertex_run(f, minted, geom_core::test_support::fixture_lever(7.0));
            }),
            ("singular vertex added", |k, f, _, v| k.keep_singular(f, v)),
            ("edge along a face added", |k, f, e, v| {
                k.keep_edge_along(
                    v,
                    super::EdgeAlongFace {
                        side: crate::HalfEdgeKey::default(),
                        edge: e,
                        from_start: true,
                        face: f,
                        outward: true,
                    },
                );
            }),
            ("edge no longer read on the plane", |k, f, e, _| {
                k.on_plane[f].remove(&e);
            }),
            ("no edge read on the plane", |k, f, _, _| {
                k.on_plane.remove(f);
            }),
            ("the start pin changed", |k, _, e, _| {
                k.end_pins[e][0] = band(5e-10);
            }),
            ("the end pin changed", |k, _, e, _| {
                k.end_pins[e][1] = band(5e-10);
            }),
            ("the two pins swapped", |k, _, e, _| k.end_pins[e].reverse()),
            ("the pins gone", |k, _, e, _| {
                k.end_pins.remove(e);
            }),
            ("the start pin decided another way", |k, _, e, _| {
                k.end_pins[e][0] = value(1e-10);
            }),
            ("the end pin decided another way", |k, _, e, _| {
                k.end_pins[e][1] = value(2e-10);
            }),
            ("the edge's residual changed", |k, f, e, _| {
                k.on_plane[f].insert(e, Some(band(5e-10)));
            }),
            ("the edge's residual decided another way", |k, f, e, _| {
                k.on_plane[f].insert(e, Some(value(3e-10)));
            }),
            ("the edge's residual gone, the edge kept", |k, f, e, _| {
                k.on_plane[f].insert(e, None);
            }),
            ("an edge of no place read on the plane", |k, f, _, _| {
                let minted = super::minted_past_the_arena(0, 3).expect("a key").into();
                k.on_plane[f].insert(minted, None);
            }),
            ("the vertex's residual changed", |k, f, _, v| {
                k.vertices_on_plane[f].insert(v, Some(band(5e-10)));
            }),
            ("the vertex's residual decided another way", |k, f, _, v| {
                k.vertices_on_plane[f].insert(v, Some(value(4e-10)));
            }),
            (
                "the vertex's residual gone, the vertex kept",
                |k, f, _, v| {
                    k.vertices_on_plane[f].insert(v, None);
                },
            ),
            ("the vertex no longer read on the plane", |k, f, _, v| {
                k.vertices_on_plane[f].remove(&v);
            }),
            ("no vertex read on the plane", |k, f, _, _| {
                k.vertices_on_plane.remove(f);
            }),
            ("a vertex of no place read on the plane", |k, f, _, _| {
                let minted = super::minted_past_the_arena(0, 3).expect("a key").into();
                k.vertices_on_plane[f].insert(minted, None);
            }),
        ];
        let missed: Vec<_> = changes
            .iter()
            .filter(|(_, change)| {
                let mut other = kept.clone();
                change(&mut other, face, edges[0].0, vertices[0].0);
                same(&kept, &other) || same(&other, &kept)
            })
            .map(|(what, _)| what)
            .collect();
        assert!(missed.is_empty(), "read as the same face: {missed:?}");
    }
}
