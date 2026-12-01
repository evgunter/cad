//! **The faces' extent an edge's wedge is levered at** — the one home
//! of the `reach` of the dihedral between an edge's two faces. Tier 3's
//! check 4, certification of an `Intersection` or `TangentIntersection`,
//! and the must-carry rule wherever a door decides what a join stores
//! pass it to [`geom_brep::folded_lever_arm`]. The embedding question
//! does not lever at it: it reads how far each face runs out from what
//! a pair shares to where it first ends ([`WedgeReach::run_from_edge`],
//! [`WedgeReach::run_from_vertex`]), which tier 3 keeps beside its
//! verdict ([`crate::Tier3Facts`]). Which parts of a face's boundary do
//! not meet what a pair shares is decided here, by key ([`Keyed`]).
//!
//! A dihedral is how far the two faces separate as they leave the edge,
//! so it is levered at how far they run (D4 ¶1's face extent) and how
//! they curve (the fold's curvature arms), never at how long the edge
//! is: an edge's own extent reads a short arc between large faces at
//! dihedral δ as a wedge of δ², where the faces open one of δ. The reach
//! is the farther face's: how far either face's boundary runs from the
//! edge's middle, so two small faces at a small angle read a small
//! wedge, and one large face beside a small one reads the gap the large
//! one opens.
//!
//! **The measure never over-states the faces' boundaries**, the unsafe
//! direction for a lever, which would read a corner more definitely
//! than the faces support. One over-statement remains: the reach is
//! measured from the edge's middle, so a face's run ALONG the edge
//! counts as lever, though two faces separate only with distance from
//! the edge (`work/honeone/the-wedge-reach-counts-a-faces-run-along-its-edge.md`;
//! the edge's own extent read it the same way). A face is read at its
//! boundary's vertices, so a short
//! arc of a large circle reads the arc's ends and not the circle, and a
//! lune of a large sphere its own extent, not the sphere's diameter.
//! That falls short of the boundary by at most a curved edge's bulge
//! past its ends, and of a curved face that stands farther inside its
//! boundary than on it, both the safe direction; for the readers that
//! fold, the curvature arm ([`geom_brep::folded_lever_arm`]) caps the
//! lever at the face's radius in any case. The embedding question does
//! not fold, so nothing caps its lever there. The edge's own ends are read too, for a door
//! minting it into a face it does not bound yet. A face's vertices do
//! not depend on the edge being read, so [`WedgeReach`] collects them
//! once per face and a pass over many edges (tier 3) reads each face's
//! boundary once; and they are points, not the trigonometric forms a
//! curved edge's interior point would be, which the symbolic tier pays
//! for at every margin the lever enters.

use std::cell::RefCell;
use std::rc::Rc;

use geom::Curve3;
use geom_core::{Band, Decide, Lever, Margin, Point3, Sign, Vec3};
use slotmap::SecondaryMap;

use crate::body::Body;
use std::collections::{BTreeMap, BTreeSet};

use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};
use crate::live::BoundaryMember;
use crate::validate::decide;

/// The reach of the wedge between `faces` along the edge on `carrier`
/// over `(t0, t1)`: the farthest either face's boundary vertices (module
/// docs) and the edge's own ends stand from the carrier's middle. At
/// rest the edge bounds both faces already; a door minting the edge
/// names the faces it reads (both one face, where the edge is a strut
/// in it or a chord dividing it). [`WedgeReach`] is the same reading
/// with each face's points collected once, for a caller reading many
/// edges of one body.
///
/// # Panics
///
/// Where a face, or a record its boundary walk reaches, does not
/// resolve: every caller read `faces` out of `body`.
#[must_use]
pub fn wedge_reach<T: Decide>(
    body: &Body<T>,
    faces: [FaceKey; 2],
    carrier: &Curve3<T>,
    interval: (T, T),
) -> geom_core::Lever<T> {
    WedgeReach::new(body).reach(faces, carrier, interval)
}

/// **The reach's one recipe**: the farthest of `faces`, the two faces'
/// boundary vertices (module docs), and the edge's own ends from the
/// carrier's middle over `(t0, t1)`. The ends are read for a door
/// minting the edge into a face it does not bound yet. Every reader of
/// an edge's reach builds it here, at whichever scalar it holds the
/// carrier and the points: [`WedgeReach`] off the body, the embedding
/// question off its lifted boundaries (`crate::injective`).
pub(crate) fn reach_over<T: geom_core::spline::SpanLocate>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    faces: impl IntoIterator<Item = Point3<T>>,
) -> geom_core::Lever<T> {
    reach_from_vertex(
        carrier.mid_point(t0, t1),
        [carrier.eval(t0), carrier.eval(t1)]
            .into_iter()
            .chain(faces),
    )
}

/// **The reach of two faces from a vertex**: the farthest of `faces`,
/// both faces' boundary vertices, from `vertex`. [`reach_over`] reads an
/// edge's from its middle through this; two faces that share a vertex
/// and no edge on it are read from that vertex, there being no edge
/// whose middle to read from: each face ε off over its run from the
/// vertex turns by ε over that run there, so how the two leave the
/// vertex is levered at the farther face's run.
///
/// It reads vertices alone, so a face bounded by a closed edge on that
/// one vertex (a disc's rim) adds nothing, and two such faces read a
/// zero arm. A margin levered at a zero or undecided arm is not
/// definite, so the reader refuses; no default stands in.
///
/// It hands its caller's points to the points' door, as
/// [`WedgeReach::reach`] always has: the reach is not yet read off the
/// faces' covers
/// (`work/oneround/lever-doors-pinned-sites-await-a-geometry-read.md`).
pub(crate) fn reach_from_vertex<T: geom_core::Real>(
    vertex: Point3<T>,
    faces: impl IntoIterator<Item = Point3<T>>,
) -> geom_core::Lever<T> {
    geom_brep::points_lever_from(vertex, faces)
}

/// [`wedge_reach`] of a live `edge`, over its two faces and its stored
/// carrier; `None` where the edge carries no certified curve (null
/// scaffolding, mid-op).
///
/// # Panics
///
/// Where `edge` or a record on the walk from it does not resolve: every
/// caller read `edge` out of `body`.
#[must_use]
pub fn edge_wedge_reach<T: Decide>(body: &Body<T>, edge: EdgeKey) -> Option<geom_core::Lever<T>> {
    WedgeReach::new(body).edge(edge)
}

/// **[`wedge_reach`] over one body, each face's boundary points
/// collected once** and kept for every later edge the face bounds. The
/// body is borrowed, so it cannot change under the cache.
pub struct WedgeReach<'a, T: Decide> {
    body: &'a Body<T>,
    points: RefCell<SecondaryMap<FaceKey, Rc<[Point3<T>]>>>,
    stations: RefCell<SecondaryMap<FaceKey, Rc<Stations<T>>>>,
    chords: RefCell<SecondaryMap<EdgeKey, Rc<geom_brep::Chords<T>>>>,
}

/// One edge of a face's boundary, by key: its end vertices, how many
/// times the face uses it, and its geometry as the near run reads it
/// (`None` for an edge with no certified curve).
#[derive(Clone, Debug)]
pub(crate) struct Part<T: geom_core::Real> {
    pub(crate) ends: [VertexKey; 2],
    pub(crate) uses: usize,
    pub(crate) chords: Option<Rc<geom_brep::Chords<T>>>,
}

/// **A face's whole boundary by key**: every edge of every loop, and
/// every vertex, a lone one too. The one place it is decided which parts
/// of the boundary do not meet what two faces share
/// (`docs/DESIGN.md` `[topology.tiers]`: "an edge with no vertex on it,
/// a vertex off it"), for tier 3 over a body and for a fixture over its
/// lifted boundary alike.
#[derive(Clone, Debug)]
pub(crate) struct Keyed<T: geom_core::Real> {
    pub(crate) edges: BTreeMap<EdgeKey, Part<T>>,
    pub(crate) vertices: BTreeMap<VertexKey, Point3<T>>,
}

/// The face a shared edge's other side is ([`Keyed::near_from_edge`]).
pub(crate) enum Beside<'a, T: geom_core::Real> {
    /// Another face, with its boundary.
    Face(&'a Keyed<T>),
    /// The face itself, across a seam.
    Itself,
    /// No face is held: a fixture's one boundary. What is shared is then
    /// the edge alone, which never names fewer strangers than a face
    /// would.
    #[cfg(test)]
    Alone,
}

impl<T: geom_core::spline::SpanLocate> Keyed<T> {
    /// The parts with no vertex among `met`, less the edges `on_both`
    /// faces.
    fn strangers(
        &self,
        on_both: impl Fn(EdgeKey, &Part<T>) -> bool,
        met: &BTreeSet<VertexKey>,
    ) -> geom_brep::Strangers<'_, T> {
        geom_brep::Strangers::new(
            self.edges
                .iter()
                .filter(|&(&key, part)| {
                    !on_both(key, part) && part.ends.iter().all(|end| !met.contains(end))
                })
                .map(|(_, part)| part.chords.as_deref())
                .collect(),
            self.vertices
                .iter()
                .filter(|(vertex, _)| !met.contains(vertex))
                .map(|(_, &point)| point)
                .collect(),
        )
    }

    /// **The near run from `edge`, whose other side is `beside`**: the
    /// outer `None` where the edge is off the face or has no readable
    /// geometry.
    ///
    /// **What the two faces share is every cell on both**: each edge on
    /// both (one the face uses twice, across a seam) and each vertex on
    /// both. Not the edge's own two ends: a rim cut into four arcs is
    /// shared whole by a cap and a wall, and read from one arc by its own
    /// ends the arc across from it would be a part that "does not meet",
    /// a quarter turn's chord away, where the cap runs its radius.
    /// Distances are from `edge`'s own span.
    pub(crate) fn near_from_edge(
        &self,
        edge: EdgeKey,
        beside: &Beside<'_, T>,
    ) -> Option<Option<geom_core::Lever<T>>> {
        let from = self.edges.get(&edge)?.chords.as_deref()?;
        let on_both = |key: EdgeKey, part: &Part<T>| match beside {
            Beside::Face(other) => other.edges.contains_key(&key),
            Beside::Itself => part.uses > 1,
            #[cfg(test)]
            Beside::Alone => key == edge,
        };
        let mut met: BTreeSet<VertexKey> = self
            .edges
            .iter()
            .filter(|&(&key, part)| on_both(key, part))
            .flat_map(|(_, part)| part.ends)
            .collect();
        if let Beside::Face(other) = beside {
            met.extend(
                self.vertices
                    .keys()
                    .filter(|vertex| other.vertices.contains_key(vertex)),
            );
        }
        Some(self.strangers(on_both, &met).near_from_edge(from))
    }

    /// **The near run from `vertex`, at `at`**: from the parts of the
    /// boundary that do not hold it. A vertex is shared alone by several
    /// faces at once, so the parts are the face's own and not a pair's:
    /// never fewer than a pair's would be, so never a longer run.
    pub(crate) fn near_from_vertex(
        &self,
        vertex: VertexKey,
        at: Point3<T>,
    ) -> Option<geom_core::Lever<T>> {
        self.strangers(|_, _| false, &BTreeSet::from([vertex]))
            .near_from_vertex(at)
    }
}

/// One edge of a face's boundary as the crossing count reads it: its
/// carrier, its span, and how many times the face uses it.
pub(crate) type Used<T> = (Curve3<T>, (T, T), usize);

/// A face's boundary stations, and its boundary by key.
struct Stations<T: Decide> {
    of: geom_brep::BoundaryStations<T>,
    keyed: Keyed<T>,
}

impl<'a, T: Decide> WedgeReach<'a, T> {
    /// A reader of `body`'s wedges, nothing collected yet.
    #[must_use]
    pub fn new(body: &'a Body<T>) -> Self {
        Self {
            body,
            points: RefCell::new(SecondaryMap::new()),
            stations: RefCell::new(SecondaryMap::new()),
            chords: RefCell::new(SecondaryMap::new()),
        }
    }

    /// **How far `face` runs out from its `edge` to where it first
    /// ends** ([`geom_brep::Run`]), each part from below: the near run,
    /// from the edge's own span to the parts of the face's boundary that
    /// do not meet what the face shares with the edge's other face
    /// ([`Keyed::near_from_edge`]); and the far run, as the face's
    /// boundary stations read it
    /// ([`geom_brep::BoundaryStations::run_from_edge`]). `None` for an
    /// edge with no certified curve, or off the face.
    ///
    /// **A face that spans the closed curve the edge lies on** (a disc
    /// on its rim, a cap, a tilted cut) has every station on that curve
    /// and reads a rounding for its far run here: the embedding question
    /// raises it where it reads it (`injective::Facts::of`, by
    /// [`spanned`]), the one place the raise is made
    /// (`work/embed/a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3.md`).
    /// The extent the question levers a pair's parting at is the lesser
    /// of the two faces' runs. Not the reach above, which is the farther
    /// face's, from the edge's middle.
    ///
    /// Nothing here decides: the near run is distances, least and
    /// greatest, at the body's scalar.
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    #[must_use]
    pub fn run_from_edge(&self, face: FaceKey, edge: EdgeKey) -> Option<geom_brep::Run<T>> {
        let curve = self.body.proven_edge(edge).certified()?;
        let stations = self.face_stations(face);
        let far = stations.of.run_from_edge(curve.carrier(), curve.params());
        let other = edge_faces(self.body, edge)
            .into_iter()
            .find(|&f| f != face)
            .map(|f| self.face_stations(f));
        let beside = other
            .as_ref()
            .map_or(Beside::Itself, |other| Beside::Face(&other.keyed));
        Some(geom_brep::Run::new(
            stations.keyed.near_from_edge(edge, &beside)?,
            far,
        ))
    }

    /// **How far `face` runs out from `vertex`, at `at`, to where it
    /// first ends**: the near run from the parts of its boundary that do
    /// not hold the vertex ([`Keyed::near_from_vertex`]), and the far
    /// run ([`geom_brep::BoundaryStations::run_from_vertex`]).
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    #[must_use]
    pub fn run_from_vertex(
        &self,
        face: FaceKey,
        vertex: VertexKey,
        at: Point3<T>,
    ) -> geom_brep::Run<T> {
        let stations = self.face_stations(face);
        geom_brep::Run::new(
            stations.keyed.near_from_vertex(vertex, at),
            stations.of.run_from_vertex(at),
        )
    }

    /// `edge` as the near run reads it, built once.
    fn edge_chords(&self, edge: crate::live::EdgeView<'_, T>) -> Option<Rc<geom_brep::Chords<T>>> {
        if let Some(chords) = self.chords.borrow().get(edge.key()) {
            return Some(Rc::clone(chords));
        }
        let curve = edge.certified()?;
        let chords = Rc::new(geom_brep::Chords::of(curve.carrier(), curve.params()));
        self.chords
            .borrow_mut()
            .insert(edge.key(), Rc::clone(&chords));
        Some(chords)
    }

    /// [`Self::run_from_edge`] of each of `edge`'s two `faces`, the
    /// edge's locus built once for both far runs.
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    #[must_use]
    pub fn runs_from_edge(
        &self,
        faces: [FaceKey; 2],
        edge: EdgeKey,
        carrier: &Curve3<T>,
        span: (T, T),
    ) -> [Option<geom_brep::Run<T>>; 2] {
        let locus = geom_brep::EdgeLocus::of(carrier, span);
        let stations = faces.map(|face| self.face_stations(face));
        [0, 1].map(|side| {
            let (mine, other) = (&stations[side], &stations[1 - side]);
            let beside = if faces[0] == faces[1] {
                Beside::Itself
            } else {
                Beside::Face(&other.keyed)
            };
            Some(geom_brep::Run::new(
                mine.keyed.near_from_edge(edge, &beside)?,
                mine.of.run_from(&locus),
            ))
        })
    }

    /// [`Self::run_from_edge`] with every station read against each
    /// piece's whole cover
    /// ([`geom_brep::BoundaryStations::run_from_edge_by_covers`]): the
    /// reference a row holds a kept run to.
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn run_from_edge_by_covers(
        &self,
        face: FaceKey,
        carrier: &Curve3<T>,
        span: (T, T),
    ) -> geom_core::Lever<T> {
        self.face_stations(face)
            .of
            .run_from_edge_by_covers(carrier, span)
    }

    /// `face`'s boundary stations (each certified edge of its loops
    /// once, and each lone vertex) and its boundary by key. Collected on
    /// first ask.
    fn face_stations(&self, face: FaceKey) -> Rc<Stations<T>> {
        if let Some(stations) = self.stations.borrow().get(face) {
            return Rc::clone(stations);
        }
        let body = self.body;
        let view = body.proven_face(face);
        let (mut edges, mut lone) = (BTreeMap::new(), Vec::new());
        let mut vertices = BTreeMap::new();
        for (_, members, _) in view.boundary_by_loop() {
            for member in members {
                match member {
                    BoundaryMember::Isolated { vertex, point } => {
                        lone.push(point);
                        vertices.insert(vertex, point);
                    }
                    BoundaryMember::Edge { edge, he, half } => {
                        edges.entry(edge.key()).or_insert((edge, 0_usize)).1 += 1;
                        vertices.entry(half.start).or_insert_with(|| {
                            body.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start")
                        });
                    }
                }
            }
        }
        let keyed = Keyed {
            edges: edges
                .iter()
                .map(|(&key, &(edge, uses))| {
                    let (start, end) = body.edge_vertices(key).unwrap_or_else(|| {
                        unreachable!("{key:?}, an edge of live {face:?}, has no ends")
                    });
                    let part = Part {
                        ends: [start, end],
                        uses,
                        chords: self.edge_chords(edge),
                    };
                    (key, part)
                })
                .collect(),
            vertices,
        };
        let stations = Rc::new(Stations {
            of: geom_brep::BoundaryStations::of_boundary(
                edges.values().filter_map(|&(edge, _)| {
                    let curve = edge.certified()?;
                    Some((curve.carrier(), curve.params()))
                }),
                lone,
            ),
            keyed,
        });
        self.stations
            .borrow_mut()
            .insert(face, Rc::clone(&stations));
        stations
    }

    /// [`wedge_reach`] of the edge on `carrier` over `(t0, t1)` between
    /// `faces`.
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    #[must_use]
    pub fn reach(
        &self,
        faces: [FaceKey; 2],
        carrier: &Curve3<T>,
        (t0, t1): (T, T),
    ) -> geom_core::Lever<T> {
        let [a, b] = faces;
        let (pa, pb) = (self.face_points(a), (b != a).then(|| self.face_points(b)));
        reach_over(
            carrier,
            (t0, t1),
            pa.iter()
                .copied()
                .chain(pb.iter().flat_map(|p| p.iter().copied())),
        )
    }

    /// [`edge_wedge_reach`], reading faces through this cache.
    ///
    /// # Panics
    ///
    /// As [`edge_wedge_reach`].
    #[must_use]
    pub fn edge(&self, edge: EdgeKey) -> Option<geom_core::Lever<T>> {
        let curve = self.body.proven_edge(edge).certified()?;
        Some(self.reach(edge_faces(self.body, edge), curve.carrier(), curve.params()))
    }

    /// `face`'s boundary points (module docs): every loop's vertices, a
    /// lone vertex included. Collected on first ask.
    fn face_points(&self, face: FaceKey) -> Rc<[Point3<T>]> {
        if let Some(points) = self.points.borrow().get(face) {
            return Rc::clone(points);
        }
        let body = self.body;
        let view = body.proven_face(face);
        let mut points = Vec::new();
        for (_, members, _) in view.boundary_by_loop() {
            for member in members {
                match member {
                    BoundaryMember::Isolated { point, .. } => points.push(point),
                    BoundaryMember::Edge { he, half, .. } => {
                        points.push(body.linked_vertex_point(
                            half.start,
                            EntityId::HalfEdge(he),
                            "start",
                        ));
                    }
                }
            }
        }
        let points: Rc<[Point3<T>]> = points.into();
        self.points.borrow_mut().insert(face, Rc::clone(&points));
        points
    }
}

/// `edge`'s two faces, `he_plus`'s first.
///
/// # Panics
///
/// As [`edge_wedge_reach`].
#[must_use]
pub fn edge_faces<T: geom_core::Real>(body: &Body<T>, edge: EdgeKey) -> [FaceKey; 2] {
    let data = &body.edges[edge];
    [data.he_plus, data.he_minus].map(|he| {
        body.face_of_half_edge(he)
            .unwrap_or_else(|| unreachable!("{he:?}, a half of live {edge:?}, has no face"))
    })
}

/// The funnel site of a side of the half-plane a face's boundary is
/// counted across ([`RimPieces::crosses_oddly`]): a point's or a cover's signed
/// height off it, read for its sign alone.
///
/// An enclosure sign ([`Band::enclosure_sign`]), not a concession of
/// ε: a side is read only where the whole enclosure excludes zero, and
/// an enclosure that holds zero is no side and no crossing — never a
/// coincidence, an incidence or any other fact about the body. Nothing
/// reads `Zero` from this site.
pub(crate) const SELF_INTERSECTION_SPANS: &str = "self_intersection_spans";

/// The side `x` is decided on by its enclosure alone, or `None`.
fn enclosure_side<T: Decide>(x: T) -> Option<Sign> {
    match decide(
        SELF_INTERSECTION_SPANS,
        Margin::sign_of(x),
        Band::enclosure_sign(),
    ) {
        Ok(s @ (Sign::Positive | Sign::Negative)) => Some(s),
        _ => None,
    }
}

/// **A face's whole boundary in pieces, as the crossing count reads
/// it** ([`RimPieces::crossings`]): each edge the face uses an odd
/// number of times, its pieces' spans and the pieces
/// ([`geom_brep::span_pieced`]). Cut
/// on the first count asked and kept, so a face counted across several
/// lines (one for each closed curve an edge of it lies on) is cut once.
pub(crate) struct RimPieces<'e, T: Decide> {
    edges: &'e [Used<T>],
    pieces: std::cell::OnceCell<Vec<RimEdge<'e, T>>>,
}

/// One edge of a [`RimPieces`]: its carrier, its pieces' spans and the
/// pieces.
type RimEdge<'e, T> = (&'e Curve3<T>, Vec<(T, T)>, geom::cover::Pieced<T>);

impl<'e, T: Decide> RimPieces<'e, T> {
    /// The boundary `edges`, not yet cut.
    pub(crate) fn of(edges: &'e [Used<T>]) -> Self {
        Self {
            edges,
            pieces: std::cell::OnceCell::new(),
        }
    }

    fn pieces(&self) -> &[RimEdge<'e, T>] {
        self.pieces.get_or_init(|| {
            self.edges
                .iter()
                .filter(|(_, _, uses)| uses % 2 == 1)
                .map(|(carrier, span, _)| {
                    let (spans, pieces) = geom_brep::span_pieced(carrier, *span);
                    (carrier, spans, pieces)
                })
                .collect()
        })
    }

    /// **Whether a face's boundary crosses a half-plane bounded
    /// by `line` an odd number of times**: then the face meets the line.
    ///
    /// The argument is one of linking. A face is a compact surface, and
    /// `edges` is its whole boundary: every edge of every loop, each use of
    /// an edge by the face counted. A closed curve off a line links it or
    /// does not, and the parity of its crossings of a half-plane the line
    /// bounds is that linking: turning the half-plane about the line to
    /// another sweeps it across the curve, which stays off the line, so
    /// crossings appear and vanish two at a time and **the parity is the
    /// same for every half-plane**. A surface whose boundary links the line
    /// an odd number of times in all meets the line, since one that missed
    /// it could be pushed off the line's neighbourhood and its boundary
    /// would bound in the complement, where it links nothing. So an odd
    /// count shows a point of the face on the line; an even count shows
    /// nothing, and is read as no bound.
    ///
    /// What a crossing asks is only that the curve passes from one side of
    /// the half-plane's plane to the other while on the half-plane's side
    /// of the line: it need not be transversal, since a piece whose ends
    /// are on opposite sides crosses an odd number of times however it
    /// touches on the way, and one whose ends are on one side an even
    /// number. It does ask that the boundary is **off the line**: a piece
    /// near the line is decided on neither side of it and the count is
    /// refused, so a rim through the line (a cone's rulings at its apex, a
    /// meridian at a pole on the axis) lends no bound.
    ///
    /// A disc's rim crosses such a half-plane once, whatever arcs it is cut
    /// into; an annulus's two rims once each, and it does not meet its
    /// axis. A seam, which the face lies on both sides of, is its boundary
    /// twice, once each way, and its two uses cancel: an edge used an even
    /// number of times counts for nothing. No arc is compared with
    /// another, so nothing is asked of how the carriers are stored: the
    /// count is of the curves themselves, and at a box scalar it holds for
    /// every member, each side being decided by an enclosure that excludes
    /// zero ([`SELF_INTERSECTION_SPANS`]).
    ///
    /// The half-plane is the part of a plane through `line` on one side of
    /// it, the plane's normal the line's direction crossed with `off`. Each
    /// edge is read in pieces ([`geom_brep::span_pieced`]). A piece whose
    /// cover is decided on one side of the plane does not cross it. One
    /// whose cover is decided on the half-plane's side of the line crosses
    /// the plane only in the half-plane, an odd number of times where its
    /// two ends are decided on opposite sides and an even number where on
    /// one. One decided on the line's other side crosses the half-plane
    /// nowhere.
    ///
    /// `None` where a side is not decided (a piece near the line, a piece
    /// in the plane, an end on the plane, a piece with no cover) or an edge
    /// has no carrier: no crossing is counted that was not shown.
    pub(crate) fn crossings(&self, line: &geom::Line<T>, off: Vec3<T>) -> Option<bool> {
        let dir = line.dir.get();
        let normal = dir.cross(off);
        let toward = normal.cross(dir);
        let height = |n: Vec3<T>, p: Point3<T>| n.dot(p - line.origin);
        let floor = |n: Vec3<T>| n.dot(line.origin - Point3::origin());
        let side_of = |n: Vec3<T>, (lo, hi): (T, T)| match (
            enclosure_side(lo - floor(n)),
            enclosure_side(hi - floor(n)),
        ) {
            (Some(Sign::Positive), _) => Some(Sign::Positive),
            (_, Some(Sign::Negative)) => Some(Sign::Negative),
            _ => None,
        };
        let mut odd = false;
        for (carrier, spans, pieces) in self.pieces() {
            let across = pieces.range_along(normal);
            // Read only for an edge with a piece the plane's side does
            // not decide.
            let ahead = std::cell::OnceCell::new();
            for (k, (&(t0, t1), across)) in spans.iter().zip(across).enumerate() {
                if side_of(normal, across?).is_some() {
                    continue;
                }
                let ahead = ahead.get_or_init(|| pieces.range_along(toward));
                if side_of(toward, ahead[k]?)? == Sign::Positive {
                    let a = enclosure_side(height(normal, carrier.eval(t0)))?;
                    let b = enclosure_side(height(normal, carrier.eval(t1)))?;
                    odd ^= a != b;
                }
            }
        }
        Some(odd)
    }

    /// [`Self::crossings`] of the half-plane whose plane's normal is the line's
    /// direction crossed with a fixed vector no modelling direction is
    /// likely to be along. Any half-plane reads the one parity; this one is
    /// seldom one an edge lies in. The vector is the world's, so a curve
    /// whose centre line lies along it has no such half-plane and reads no
    /// count in that one pose: a bound withheld, never one granted.
    pub(crate) fn crosses_oddly(&self, line: &geom::Line<T>) -> Option<bool> {
        self.crossings(line, world_off())
    }
}

/// The fixed vector of [`RimPieces::crosses_oddly`]'s half-plane.
fn world_off<T: Decide>() -> Vec3<T> {
    Vec3::new(
        T::from_f64(0.5377),
        T::from_f64(-0.2913),
        T::from_f64(0.7896),
    )
}

/// **The least run of a face from an edge on `carrier`, where the face
/// spans that curve** (`injective::Facts::of`): where `carrier` is a closed curve with a centre
/// and the face's boundary, `edges`, crosses a half-plane bounded by
/// that curve's centre line an odd number of times, the face meets the
/// line ([`RimPieces::crosses_oddly`]), and runs from the curve at least as far as
/// the line stands from it ([`geom_brep::centre_line`], which argues
/// it). `None` for any other face.
pub(crate) fn spanned<T: Decide>(rim: &RimPieces<'_, T>, carrier: &Curve3<T>) -> Option<Lever<T>> {
    let line = geom_brep::centre_line(carrier)?;
    if !rim.crosses_oddly(&line)? {
        return None;
    }
    geom_brep::oval_clearance(carrier, line)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::*;

    fn edge(n: u64) -> EdgeKey {
        EdgeKey::from(slotmap::KeyData::from_ffi(n | (1 << 32)))
    }

    fn vertex(n: u64) -> VertexKey {
        VertexKey::from(slotmap::KeyData::from_ffi(n | (1 << 32)))
    }

    /// The unit circle's point at `k` quarter turns.
    fn at(k: u64) -> Point3<f64> {
        let t = core::f64::consts::FRAC_PI_2 * k as f64;
        Point3::new(t.cos(), t.sin(), 0.0)
    }

    /// The unit circle's quarter arc from `k` quarter turns on, as the
    /// edge `k + 1` between the vertices `k + 1` and `k + 2` (mod 4).
    fn quarter(k: u64, uses: usize) -> (EdgeKey, Part<f64>) {
        let circle = Curve3::circle(Point3::origin(), Vec3::unit_z(), 1.0, Vec3::unit_x());
        let h = core::f64::consts::FRAC_PI_2;
        let span = (h * k as f64, h * (k + 1) as f64);
        let part = Part {
            ends: [vertex(k + 1), vertex((k + 1) % 4 + 1)],
            uses,
            chords: Some(Rc::new(geom_brep::Chords::of(&circle, span))),
        };
        (edge(k + 1), part)
    }

    /// A face bounded by the quarter arcs `arcs` of the unit circle.
    fn face(arcs: &[u64]) -> Keyed<f64> {
        Keyed {
            edges: arcs.iter().map(|&k| quarter(k, 1)).collect(),
            vertices: arcs
                .iter()
                .flat_map(|&k| [(vertex(k + 1), at(k)), (vertex((k + 1) % 4 + 1), at(k + 1))])
                .collect(),
        }
    }

    /// **What two faces share is every cell on both, not one edge's own
    /// ends.** A cap on a rim cut into four arcs:
    /// - against a wall that holds the whole rim, no part of the cap's
    ///   boundary fails to meet what they share, and the cap has no near
    ///   run from any arc: it runs to its own far side;
    /// - against a wall that holds the first arc alone (the wall cut in
    ///   four too), the arc across the rim is a part that does not meet
    ///   it, `√2` off: the chord from the first arc's end (read at 0.989
    ///   of it, through the two arcs' chords and bulges);
    /// - read by the edge alone, as a fixture with no partner is, the
    ///   same `√2`;
    /// - across a seam, an edge the face uses twice is shared and one it
    ///   uses once is not.
    ///
    /// Red if the first reads `√2` (what meets is then one edge's ends,
    /// and a rim in many arcs would read one arc's length).
    #[test]
    fn what_two_faces_share_is_every_cell_on_both() {
        let cap = face(&[0, 1, 2, 3]);
        let near = |beside: &Beside<'_, f64>| {
            cap.near_from_edge(edge(1), beside)
                .expect("the arc is on the cap")
                .map(|run| run.length())
        };
        assert_eq!(
            near(&Beside::Face(&face(&[0, 1, 2, 3]))),
            None,
            "a whole wall"
        );
        let chord = 2.0_f64.sqrt();
        for (what, got) in [
            ("a quarter wall", near(&Beside::Face(&face(&[0])))),
            ("the edge alone", near(&Beside::Alone)),
        ] {
            let got = got.unwrap_or_else(|| panic!("{what}: a near run"));
            assert!(got <= chord + 1e-12 && got > chord * 0.98, "{what}: {got}");
        }
        let mut seamed = face(&[0, 1, 2, 3]);
        for k in [0, 2] {
            let (key, part) = quarter(k, 2);
            seamed.edges.insert(key, part);
        }
        assert_eq!(
            seamed
                .near_from_edge(edge(1), &Beside::Itself)
                .expect("the arc is on the face")
                .map(|run| run.length()),
            None,
            "across a seam: the two edges used twice hold every vertex"
        );
        assert!(
            cap.near_from_edge(edge(9), &Beside::Alone).is_none(),
            "off the face"
        );
    }

    /// **From a vertex the parts are those that do not hold it**: the
    /// cap's first vertex stands `√2` from the two arcs that end
    /// elsewhere and from its two neighbours, and 2 from the vertex
    /// across; the near run is the least, the neighbours'.
    #[test]
    fn a_vertexs_strangers_are_the_parts_that_do_not_hold_it() {
        let cap = face(&[0, 1, 2, 3]);
        let got = cap
            .near_from_vertex(vertex(1), at(0))
            .expect("a near run")
            .length();
        let chord = 2.0_f64.sqrt();
        assert!(got <= chord + 1e-12 && got > chord * 0.98, "{got}");
    }
}
