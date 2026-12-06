//! **The faces' extent an edge's wedge is levered at** — the one home
//! of the `reach` of the dihedral between an edge's two faces, which
//! every reading levered at it is decided against through one door
//! ([`geom_brep::decide_at_reach`]).
//! The embedding question does not lever at it: it reads each face's
//! run from what a pair shares, measured across it
//! ([`WedgeReach::run_from_edge`], [`WedgeReach::run_from_vertex`]),
//! which tier 3 keeps beside its verdict ([`crate::Tier3Facts`]).
//! Beside a shared cell that run is to where the face first ends, and
//! which parts of a face's boundary do not meet what a pair shares is
//! decided here, by key ([`Keyed`]).
//!
//! A dihedral is how far the two faces separate as they leave the edge,
//! so it is levered at how far they run (D4 ¶1's face extent) and how
//! they curve (the fold's curvature arms, [`geom_brep::folded_lever_arm`]),
//! not at how long the edge is: an edge's own extent reads a short arc
//! between large faces at dihedral δ as a wedge of δ², where the faces
//! open one of δ. The reach is the farther face's.
//!
//! **The reach is known from both sides** ([`geom_brep::ReachBounds`]),
//! each read from the carrier's point at the middle of the span. From
//! below: the faces' stored boundary vertices and the edge's own ends
//! ([`reach_over`], the reach's one recipe), points of the region, so a
//! short arc of a large circle reads the arc's ends and not the circle.
//! From above: the faces' covers ([`crate::cover::face_cover`]), which
//! hold what bulges past the vertices (a curved edge's bulge, a sphere's
//! far side), and the edge's own cover over its span. The two are read
//! apart, and the bound from above only where a Zero at the bound from
//! below asks for it ([`EdgeReach`]), each face's cover once per reader
//! ([`WedgeReach`]). Nothing bounds the reach from above where a face has
//! no cover (a pending slot has none), where a face's cover does not hold
//! its stored vertices (a vertex off its face's surface; a plane face's
//! cover holds them by construction, to a rounding the hold is charged,
//! and a miss past it panics), or where
//! the door's faces are not yet on their own surface or boundary
//! ([`WedgeReach::unfinished`]); there a definite sign stands and a Zero
//! is refused, unless a fold's arm bounds the reach.
//!
//! The reach is measured from the edge's middle, so a face's run ALONG
//! the edge counts as lever, though two faces separate only with
//! distance from the edge
//! (`work/honeone/the-wedge-reach-counts-a-faces-run-along-its-edge.md`).
//! On a curved edge the middle is off the tangent line at the stations
//! the normals are read at
//! (`work/oneround/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`).

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

use geom::cover::Cover;
use geom::{Curve3, Surface};
use geom_brep::{ExtentBall, ReachBounds, ReadAbove};
use geom_core::{Band, Decide, Lever, Margin, Point3, Sign, Vec3};
use slotmap::SecondaryMap;

use crate::body::Body;
use std::collections::{BTreeMap, BTreeSet};

use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};
use crate::live::BoundaryMember;
use crate::validate::decide;

/// The reach of the wedge between `faces` along the edge on `carrier`
/// over `(t0, t1)`, from the carrier's middle (module docs): from below
/// the farthest of the faces' boundary vertices and the edge's own ends
/// ([`reach_over`]), from above the farthest of the faces' covers
/// ([`crate::cover::face_cover`]) and the edge's own cover over the
/// span, read on first ask ([`EdgeReach::bounds`]). At rest the edge
/// bounds both faces already; a door minting the edge names the faces
/// it reads (both one face, where the edge is a strut in it or a chord
/// dividing it). [`WedgeReach`] is the same reading with each face's
/// points and cover read once, for a caller reading many edges of one
/// body.
///
/// # Panics
///
/// Where a face, or a record its boundary walk reaches, does not
/// resolve: every caller read `faces` out of `body`.
#[must_use]
pub fn wedge_reach<'a, 'c, T: Decide>(
    body: &'a Body<T>,
    faces: [FaceKey; 2],
    carrier: &'c Curve3<T>,
    interval: (T, T),
    band: Band,
) -> EdgeReach<'a, 'a, 'c, T> {
    EdgeReach::over(
        Reader::Owned(WedgeReach::new(body, band)),
        faces,
        carrier,
        interval,
    )
}

/// [`wedge_reach`] at a door whose faces are not yet on their own
/// surface or boundary ([`WedgeReach::unfinished`]): nothing bounds the
/// reach from above, and no cover is read.
///
/// # Panics
///
/// As [`wedge_reach`].
#[must_use]
pub(crate) fn wedge_reach_unfinished<'a, 'c, T: Decide>(
    body: &'a Body<T>,
    faces: [FaceKey; 2],
    carrier: &'c Curve3<T>,
    interval: (T, T),
    band: Band,
) -> EdgeReach<'a, 'a, 'c, T> {
    EdgeReach::over(
        Reader::Owned(WedgeReach::unfinished(body, band)),
        faces,
        carrier,
        interval,
    )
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
/// It is the bound from below: [`WedgeReach::reach`] reads the bound
/// from above off the faces' covers.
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
pub fn edge_wedge_reach<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Option<EdgeReach<'_, '_, '_, T>> {
    let curve = body.proven_edge(edge).certified()?;
    Some(EdgeReach::over(
        Reader::Owned(WedgeReach::new(body, band)),
        edge_faces(body, edge),
        curve.carrier(),
        curve.params(),
    ))
}

/// **[`wedge_reach`] over one body, each face's boundary points read
/// once and its cover on first ask**, kept for every later edge the face
/// bounds. The body is borrowed, so it cannot change under the cache.
pub struct WedgeReach<'a, T: Decide> {
    body: &'a Body<T>,
    band: Band,
    /// Whether a face's cover reads its lift ([`crate::cover::face_cover`])
    /// or not ([`crate::cover::face_cover_unlifted`]).
    lifts: bool,
    /// Whether the faces are known not to be on their own surface or
    /// boundary yet: then nothing bounds a reach from above.
    unfinished: bool,
    faces: RefCell<SecondaryMap<FaceKey, Rc<FaceRead<T>>>>,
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
        self.near_from_edge_over(edge, beside, from)
    }

    /// [`Self::near_from_edge`] with the distance read from `from`, the
    /// shared locus as its caller cuts it, in place of `edge`'s own span.
    fn near_from_edge_over(
        &self,
        edge: EdgeKey,
        beside: &Beside<'_, T>,
        from: &geom_brep::Chords<T>,
    ) -> Option<Option<geom_core::Lever<T>>> {
        self.edges.get(&edge)?;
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

/// The near-locus census probe (measurement only).
#[cfg(any(test, feature = "test-support"))]
#[path = "near_locus_probe.rs"]
pub mod near_locus_probe;

/// One edge of a face's boundary as the crossing count reads it: its
/// carrier, its span, and how many times the face uses it.
pub(crate) type Used<T> = (Curve3<T>, (T, T), usize);

/// A face's boundary stations, and its boundary by key.
struct Stations<T: Decide> {
    of: geom_brep::BoundaryStations<T>,
    keyed: Keyed<T>,
}

/// What a face contributes to every wedge it bounds: its boundary's
/// vertices, points of the face, and its cover, which holds it, read on
/// first ask.
struct FaceRead<T: geom_core::Real> {
    points: Vec<Point3<T>>,
    cover: OnceCell<Option<Cover<T>>>,
}

impl<'a, T: Decide> WedgeReach<'a, T> {
    /// A reader of `body`'s faces' runs alone ([`Self::run_from_edge`],
    /// [`Self::run_from_vertex`]): its stations read no cover, so it is
    /// handed no band, and the band it holds (the enclosure's) decides
    /// nothing. A reach read through it would read its covers at that
    /// band, so a reader of reaches takes [`Self::new`].
    #[must_use]
    pub fn for_runs(body: &'a Body<T>) -> Self {
        Self::new(body, Band::enclosure_sign())
    }

    /// A reader of `body`'s wedges, its faces' covers read under
    /// `band`; nothing read yet.
    #[must_use]
    pub fn new(body: &'a Body<T>, band: Band) -> Self {
        Self {
            body,
            band,
            lifts: true,
            unfinished: false,
            faces: RefCell::new(SecondaryMap::new()),
            stations: RefCell::new(SecondaryMap::new()),
            chords: RefCell::new(SecondaryMap::new()),
        }
    }

    /// [`Self::new`] for a door whose faces are not yet on their own
    /// surface or boundary (a rebased run before its move lands, an
    /// edge certified onto a face still carrying its seed's surface, a
    /// surface set before its boundary moves, a graft's working face):
    /// every reach it reads is bounded from below alone
    /// ([`ReachBounds::below_only`]), and no cover is read.
    #[must_use]
    pub fn unfinished(body: &'a Body<T>, band: Band) -> Self {
        Self {
            unfinished: true,
            ..Self::new(body, band)
        }
    }

    /// [`Self::new`] for the turns a lift decides: each face's cover read
    /// without its lift ([`crate::cover::face_cover_unlifted`]), since
    /// a face's cover can ask that lift.
    #[must_use]
    pub(crate) fn unlifted(body: &'a Body<T>, band: Band) -> Self {
        Self {
            lifts: false,
            ..Self::new(body, band)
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

    /// [`wedge_reach`] of the edge on `carrier` over `interval` between
    /// `faces`.
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    #[must_use]
    pub fn reach<'w, 'c>(
        &'w self,
        faces: [FaceKey; 2],
        carrier: &'c Curve3<T>,
        interval: (T, T),
    ) -> EdgeReach<'w, 'a, 'c, T> {
        EdgeReach::over(Reader::Borrowed(self), faces, carrier, interval)
    }

    /// [`edge_wedge_reach`], reading faces through this cache.
    ///
    /// # Panics
    ///
    /// As [`edge_wedge_reach`].
    #[must_use]
    pub fn edge(&self, edge: EdgeKey) -> Option<EdgeReach<'_, 'a, 'a, T>> {
        let curve = self.body.proven_edge(edge).certified()?;
        Some(self.reach(edge_faces(self.body, edge), curve.carrier(), curve.params()))
    }

    /// `face`'s read (module docs): every loop's vertices, a lone vertex
    /// included, its cover not yet read.
    fn face(&self, face: FaceKey) -> Rc<FaceRead<T>> {
        if let Some(read) = self.faces.borrow().get(face) {
            return Rc::clone(read);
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
        let read = Rc::new(FaceRead {
            points,
            cover: OnceCell::new(),
        });
        self.faces.borrow_mut().insert(face, Rc::clone(&read));
        read
    }
}

impl<T: geom_brep::ScalarLanes> WedgeReach<'_, T> {
    /// `face`'s cover, read on first ask, once per reader, with the
    /// question whether it holds the face's stored points asked once
    /// beside it. A plane face's cover is the convex hull of its
    /// boundary's edge covers, each hulled with its stored ends
    /// ([`crate::cover::face_cover`]: a plane bounds no region whole), so
    /// it holds every stored vertex by its construction, to rounding. The
    /// hold is decided on the nearest distance charged that rounding
    /// ([`crate::cover::holds_points`]), so a vertex it definitely does
    /// not hold is missed by the exact distance: the cover's own bug, a
    /// panic, naming the face. Every other kind is met with its surface's cover (a
    /// cylinder's wall, a cone's frustum, a sphere's, a torus's or a
    /// net's), which a stored vertex off its face's surface is outside:
    /// input a body can carry, which tier 3's check 2 refuses, typed.
    /// There nothing bounds the reach from above
    /// ([`crate::cover::holds_points`]). `None` where the face has no cover.
    fn cover<'r>(&self, read: &'r FaceRead<T>, face: FaceKey) -> Option<&'r Cover<T>> {
        read.cover
            .get_or_init(|| {
                let covered = if self.lifts {
                    crate::cover::face_cover(self.body, face, self.band)
                } else {
                    crate::cover::face_cover_unlifted(self.body, face, self.band)
                };
                let surface = self.body.proven_face(face).surface().ok();
                held(face, surface, covered.ok()?, &read.points, self.band)
            })
            .as_ref()
    }
}

/// **`cover` where it holds `points`**, the stored vertices of `face`
/// on `surface` ([`WedgeReach`]'s cover read): `None` where it does not,
/// and a panic where the cover is a plane face's, which holds them by
/// its construction, to the rounding the hold is charged.
fn held<T: geom_brep::ScalarLanes>(
    face: FaceKey,
    surface: Option<&Surface<T>>,
    cover: Cover<T>,
    points: &[Point3<T>],
    band: Band,
) -> Option<Cover<T>> {
    if crate::cover::holds_points(&cover, points, band) {
        return Some(cover);
    }
    assert!(
        !matches!(surface, Some(Surface::Plane { .. })),
        "{}: its plane face's cover, the convex hull of its boundary's edge covers each \
         hulled with its stored ends, does not hold a stored vertex of the face, past the \
         rounding its distance is charged",
        EntityId::Face(face)
    );
    None
}

/// The reader an [`EdgeReach`] reads its faces through: a caller's
/// cache, or one of its own.
enum Reader<'w, 'a, T: Decide> {
    Borrowed(&'w WedgeReach<'a, T>),
    Owned(WedgeReach<'a, T>),
}

impl<'a, T: Decide> core::ops::Deref for Reader<'_, 'a, T> {
    type Target = WedgeReach<'a, T>;
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Borrowed(reader) => reader,
            Self::Owned(reader) => reader,
        }
    }
}

/// **One edge's reach** ([`wedge_reach`]): its bound from below read,
/// its bound from above read on first ask ([`ReadAbove`]) through the
/// reader's cache of the faces' covers.
pub struct EdgeReach<'w, 'a, 'c, T: Decide> {
    reader: Reader<'w, 'a, T>,
    faces: [FaceKey; 2],
    carrier: &'c Curve3<T>,
    interval: (T, T),
    below: geom_core::Lever<T>,
    above: OnceCell<Option<geom_core::Lever<T>>>,
}

impl<'w, 'a, 'c, T: Decide> EdgeReach<'w, 'a, 'c, T> {
    fn over(
        reader: Reader<'w, 'a, T>,
        faces: [FaceKey; 2],
        carrier: &'c Curve3<T>,
        interval: (T, T),
    ) -> Self {
        let [a, b] = faces;
        let reads = [Some(reader.face(a)), (b != a).then(|| reader.face(b))];
        let below = reach_over(
            carrier,
            interval,
            reads
                .iter()
                .flatten()
                .flat_map(|read| read.points.iter().copied()),
        );
        Self {
            reader,
            faces,
            carrier,
            interval,
            below,
            above: OnceCell::new(),
        }
    }

    /// The bound from below ([`reach_over`]): the farthest of the stored
    /// points the reach is read off.
    #[must_use]
    pub(crate) fn below(&self) -> geom_core::Lever<T> {
        self.below
    }

    /// Whether nothing bounds the reach from above: the reader's faces
    /// are unfinished.
    fn unbounded(&self) -> bool {
        self.reader.unfinished
    }
}

impl<T: geom_brep::ScalarLanes> EdgeReach<'_, '_, '_, T> {
    /// The reach, bounded from below and, unless the reader's faces are
    /// unfinished, from above on first ask: what every reading levered
    /// at it is decided through ([`geom_brep::decide_at_reach`]).
    #[must_use]
    pub fn bounds(&self) -> ReachBounds<'_, T> {
        if self.unbounded() {
            ReachBounds::below_only(self.below)
        } else {
            ReachBounds::lazy(self.below, self)
        }
    }

    /// The bound from above, read now under the reader's band
    /// ([`ReachBounds::above`]).
    pub(crate) fn above_now(&self) -> Option<geom_core::Lever<T>> {
        self.bounds().above(self.reader.band)
    }
}

impl<T: geom_brep::ScalarLanes> ReadAbove<T> for EdgeReach<'_, '_, '_, T> {
    /// The farthest of the faces' covers and the edge's own cover over
    /// its span, from the carrier's middle; nothing folded in. Each holds
    /// the points the bound from below is read off (the edge's ends, its
    /// own cover by construction; each face's vertices, asked once per
    /// face per reader, [`WedgeReach`]'s cover read), so it is not short
    /// of the bound from below. A face with no cover, or one that does
    /// not hold its stored vertices, reads none: nothing bounds the reach
    /// from above.
    fn above(&self) -> Option<geom_core::Lever<T>> {
        *self.above.get_or_init(|| {
            let (carrier, (t0, t1)) = (self.carrier, self.interval);
            let at: Point3<T> = carrier.mid_point(t0, t1);
            let far = |cover: &Cover<T>| ExtentBall::of_cover_from(Some(cover), at).lever();
            let ends = (carrier.eval(t0), carrier.eval(t1));
            let own = crate::cover::edge_cover_over(carrier, (t0, t1), ends).ok()?;
            let [a, b] = self.faces;
            let mut above = far(&own);
            for face in if a == b { vec![a] } else { vec![a, b] } {
                let read = self.reader.face(face);
                let cover = self.reader.cover(&read, face)?;
                above = above.max(far(cover));
            }
            Some(above)
        })
    }
}

/// **The farther of two edges' reaches**, each read in its own body (two
/// operands' faces along one rim): bounded from below by the farther of
/// the two bounds from below, and from above by the farther of the two
/// bounds from above, read on first ask; unbounded from above where
/// either is.
pub(crate) struct Farther<'e, 'w, 'a, 'c, 'x, 'b, 'd, T: Decide>(
    pub(crate) &'e EdgeReach<'w, 'a, 'c, T>,
    pub(crate) &'e EdgeReach<'x, 'b, 'd, T>,
);

impl<T: geom_brep::ScalarLanes> Farther<'_, '_, '_, '_, '_, '_, '_, T> {
    /// The farther reach ([`EdgeReach::bounds`]).
    #[must_use]
    pub(crate) fn bounds(&self) -> ReachBounds<'_, T> {
        let below = self.below();
        if self.0.unbounded() || self.1.unbounded() {
            ReachBounds::below_only(below)
        } else {
            ReachBounds::lazy(below, self)
        }
    }
}

impl<T: Decide> Farther<'_, '_, '_, '_, '_, '_, '_, T> {
    /// The farther bound from below.
    pub(crate) fn below(&self) -> geom_core::Lever<T> {
        self.0.below.max(self.1.below)
    }
}

impl<T: geom_brep::ScalarLanes> ReadAbove<T> for Farther<'_, '_, '_, '_, '_, '_, '_, T> {
    fn above(&self) -> Option<geom_core::Lever<T>> {
        Some(self.0.above()?.max(self.1.above()?))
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
        let circle = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod wedge_reach_rows {
    use geom::cover::Cover;
    use geom_core::{Band, Point3, Tol, Vec3};

    use crate::body::Body;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **A face whose surface slot is pending bounds no reach from
    /// above**: the reach of every edge of an all-pending prism is its
    /// points' alone, the slot's cover refused.
    #[test]
    fn a_pending_face_bounds_no_reach_from_above() {
        let body = crate::fixtures::raw_prism(4, Tol::witness()).body;
        let mut read = 0;
        for (edge, _) in body.edges() {
            let Some(reach) = super::edge_wedge_reach(&body, edge, band()) else {
                continue;
            };
            read += 1;
            assert!(
                reach.bounds().above(band()).is_none(),
                "{edge:?}: a pending face's edge reads a bound from above"
            );
        }
        assert!(read > 0, "the fixture has certified edges");
    }

    /// The certified edge of `face`, `body`'s other face along it
    /// described as `surface` so that both sides have a cover.
    fn described_edge(
        body: &mut Body<f64>,
        face: crate::entity::FaceKey,
        surface: crate::geometry::SurfaceKey,
    ) -> crate::entity::EdgeKey {
        let edge = body
            .proven_face(face)
            .half_edges()
            .into_iter()
            .map(|he| body.half_edges[he].edge)
            .find(|&e| super::edge_wedge_reach(body, e, band()).is_some())
            .expect("the sheet has a certified edge");
        let other = crate::edge_faces(body, edge)
            .into_iter()
            .find(|&f| f != face)
            .expect("an edge between two faces");
        let described = body
            .resolve_surface(surface)
            .expect("the face is described");
        let slot = body.faces[other].surface;
        assert!(
            body.describe_slot_for_tests(slot, described),
            "the other side's slot is live"
        );
        edge
    }

    /// **A stored vertex off its face's surface bounds no reach from
    /// above, and is no kernel bug**: a cylinder wall and a sphere cap
    /// each restated at a thousandth of their radius under their
    /// unchanged boundaries, their vertices off the surface by most of a
    /// radius. A curved face's cover is met with its surface's, which a
    /// vertex off it is outside, input a body can carry: the reach has no
    /// bound from above, and nothing panics.
    #[test]
    fn a_vertex_off_its_faces_curved_surface_bounds_no_reach_from_above() {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let (face, cyl) = crate::test_support_fixtures::unit_cyl_sheet(
            &mut body,
            None,
            (0.0, 1.5),
            (0.0, 1.0),
            true,
            tol,
        );
        let edge = described_edge(&mut body, face, cyl);
        let reach = super::edge_wedge_reach(&body, edge, band()).unwrap();
        assert!(
            reach.bounds().above(band()).is_some(),
            "the wall's cover holds its vertices"
        );
        let slot = body.faces[crate::edge_faces(&body, edge)[1]].surface;
        // The two sides may share one surface key: each key is shrunk once.
        let keys = if slot == cyl {
            vec![cyl]
        } else {
            vec![cyl, slot]
        };
        for key in keys {
            if let Some(geom::Surface::Cylinder { radius, .. }) = body.surface_mut(key) {
                *radius = geom::Radius::fixture(radius.get() * 1e-3, tol);
            }
        }
        let reach = super::edge_wedge_reach(&body, edge, band()).unwrap();
        assert!(
            reach.bounds().above(band()).is_none(),
            "a wall its vertices are off bounds nothing from above"
        );
        let (mut cap, face) = crate::test_support_fixtures::sphere_cap(-0.5, tol);
        let sphere = cap.faces[face].surface;
        if let Some(geom::Surface::Sphere { radius, .. }) = cap.surface_mut(sphere) {
            *radius = geom::Radius::fixture(radius.get() * 1e-3, tol);
        }
        let read = super::WedgeReach::new(&cap, band());
        let points = read.face(face);
        assert!(
            read.cover(&points, face).is_none(),
            "a sphere its vertices are off holds none of them"
        );
    }

    /// **The farther of two reaches is the farther at both bounds**: two
    /// edges of a cylinder sheet, its straight side and its arc, read
    /// from their own middles.
    #[test]
    fn the_farther_reach_is_the_farther_at_both_bounds() {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let (face, _) = crate::test_support_fixtures::unit_cyl_sheet(
            &mut body,
            None,
            (0.0, 1.5),
            (0.0, 1.0),
            true,
            tol,
        );
        let reads: Vec<_> = body
            .proven_face(face)
            .half_edges()
            .into_iter()
            .filter_map(|he| super::edge_wedge_reach(&body, body.half_edges[he].edge, band()))
            .collect();
        let (near, far) = reads
            .iter()
            .flat_map(|a| reads.iter().map(move |b| (a, b)))
            .find(|(a, b)| a.below().length() < b.below().length())
            .expect("two edges of the sheet reach unlike lengths");
        let farther = super::Farther(near, far);
        assert_eq!(farther.below().length(), far.below().length());
        let (a, b) = (near.above_now(), far.above_now());
        assert_eq!(
            geom_brep::ReadAbove::above(&farther).map(geom_core::Lever::length),
            a.zip(b).map(|(a, b)| a.length().max(b.length()))
        );
    }

    /// **A wedge in band at its vertices' reach and past it at its faces'
    /// is refused as a straddle** (`geom_brep::DIHEDRAL_WEDGE_ROWS`),
    /// through the public door (`crate::edge_wedge`). A cylinder sheet
    /// 0.01 high spans the whole turn but 0.01, so its vertices stand
    /// within about 0.011 of its ruling at `u = 0`, while its arcs bulge a
    /// diameter away, its curvature arm 1. Its other side is described as
    /// the plane through that ruling turned `θ` off the cylinder's
    /// tangent plane, `θ = 30ε`. `sin θ` levered at the vertices' reach is
    /// in the zero band, and at the cylinder's arm past the band: the two bounds
    /// straddle it, and the wedge is refused. A single reading at the
    /// vertices' reach would serve it as smooth. The body is not valid:
    /// the plane side is bounded by the cylinder's arcs. It is the reach's
    /// two bounds that it holds to the door, as no body of the suites does.
    /// It is built on the Euler fixtures because no public door was found
    /// to build the pose: the sketch door refuses it as a touch, the
    /// boolean's D-flat reads the flat tangent, and a conical cap is capped
    /// by its curvature arm.
    #[test]
    fn a_wedge_in_band_at_its_vertices_and_past_it_at_its_faces_straddles() {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let (face, _) = crate::test_support_fixtures::unit_cyl_sheet(
            &mut body,
            None,
            (0.0, core::f64::consts::TAU - 0.01),
            (0.0, 0.01),
            true,
            tol,
        );
        let ruling = body
            .proven_face(face)
            .half_edges()
            .into_iter()
            .map(|he| body.half_edges[he].edge)
            .find(|&e| {
                body.proven_edge(e).certified().is_some_and(|c| {
                    let p = c.carrier().eval(c.params().0);
                    matches!(c.carrier(), geom::Curve3::Line(_))
                        && (p.x - 1.0).abs() < 1e-9
                        && p.y.abs() < 1e-9
                })
            })
            .expect("the sheet's ruling at u = 0");
        // 30ε: a third of the zero band at the vertices' reach, at every ε.
        let theta = 30.0 * band().zero();
        let other = crate::edge_faces(&body, ruling)
            .into_iter()
            .find(|&f| f != face)
            .expect("an edge between two faces");
        let slot = body.faces[other].surface;
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(1.0, 0.0, 0.0),
                Vec3::new(theta.cos(), theta.sin(), 0.0),
                Vec3::unit_z(),
            ),
        };
        assert!(
            body.describe_slot_for_tests(slot, plane),
            "the other side's slot is live"
        );
        let reach = super::edge_wedge_reach(&body, ruling, band()).unwrap();
        let (below, above) = (
            reach.below().length(),
            reach.bounds().above(band()).unwrap().length(),
        );
        assert!(
            theta * below < band().zero() && theta * above > band().escalate(),
            "the fixture: {theta} at {below} is in band and at {above} past it"
        );
        match crate::edge_wedge(&body, ruling, band()) {
            Some(geom_brep::WedgeVerdict::InBand(refusal)) => assert_eq!(
                refusal.diag().predicate,
                Some(geom_brep::DIHEDRAL_WEDGE_ROWS.straddle),
                "refused on the wedge's straddle row"
            ),
            other => panic!("a straddle of the band, got {other:?}"),
        }
    }

    /// **A far brick's plane covers hold its vertices, at every ε**
    /// (reviewer r1's `a_far_bricks_plane_covers_hold_their_vertices_r1`,
    /// as a suite row): a brick 0.3 × 0.7 × 1.1 at an odd offset from the
    /// origin, 1 to 1e8, every edge's bound from above read through the
    /// public doors at ε 1e-6, 1e-9 and 1e-12. The hold is decided on
    /// the nearest distance charged its rounding ([`crate::cover::holds_points`]),
    /// which grows with the offset: uncharged, the plane's cover reads
    /// as missing a vertex by rounding at 1e6 and ε 1e-12, and the reader
    /// panicked. No vertex reads definitely off its cover, and every edge
    /// has a bound from above.
    #[test]
    fn a_far_bricks_plane_covers_hold_their_vertices() {
        let tol = Tol::witness();
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::linear_at(tol, eps).unwrap();
            for exp in 0..=8 {
                let s = 10f64.powi(exp);
                let (x, y, z) = (s * 1.234_567, s * 0.987_654_3, s * 1.111_111_1);
                let body = crate::test_support_fixtures::brick::<f64>(
                    (x, x + 0.3),
                    (y, y + 0.7),
                    (z, z + 1.1),
                    tol,
                );
                let (bounded, log) = geom_core::k_stats::detached(|| {
                    body.edges()
                        .filter(|&(e, _)| {
                            crate::edge_wedge_reach(&body, e, band)
                                .unwrap()
                                .bounds()
                                .above(band)
                                .is_some()
                        })
                        .count()
                });
                let held = |sign| {
                    log.recorded()
                        .verdicts
                        .iter()
                        .filter(|v| {
                            v.predicate == crate::cover::COVER_HOLDS_POINT && v.sign == sign
                        })
                        .count()
                };
                let at = format!("ε {eps:e}, offset 1e{exp}");
                assert_eq!(bounded, 12, "{at}: every edge is bounded above");
                assert_eq!(
                    held(geom_core::Sign::Positive),
                    0,
                    "{at}: no vertex stands definitely off its cover"
                );
                assert_eq!(
                    held(geom_core::Sign::Zero),
                    96,
                    "{at}: every vertex of the two faces of every edge reads held, decided"
                );
            }
        }
    }

    /// **A plane face's cover that misses one of its stored vertices is
    /// the kernel's bug, and panics**: the cover is the convex hull of
    /// the face's boundary's edge covers, each hulled with its stored
    /// ends, so a miss can be only the cover's. A cover standing a metre
    /// off the face's one vertex stands in for one.
    #[test]
    #[should_panic(expected = "does not hold a stored vertex of the face")]
    fn a_plane_faces_cover_that_misses_a_vertex_panics() {
        let mut body = Body::<f64>::new();
        let face = body.mvfs(Point3::origin(), true).unwrap().face;
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let wrong = Cover::points(vec![Point3::new(1.0, 0.0, 0.0)]).unwrap();
        let _ = super::held(face, Some(&plane), wrong, &[Point3::origin()], band());
    }

    /// **A cover that holds a curved face's vertices is the bound from
    /// above, and one that misses them is no bound**: the second kind's
    /// row beside the plane's panic.
    #[test]
    fn a_curved_faces_cover_that_misses_a_vertex_is_no_bound() {
        let mut body = Body::<f64>::new();
        let face = body.mvfs(Point3::origin(), true).unwrap().face;
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let cover = sphere.cover().unwrap();
        let on = [Point3::new(1.0, 0.0, 0.0)];
        let off = [Point3::new(3.0, 0.0, 0.0)];
        assert!(super::held(face, Some(&sphere), cover.clone(), &on, band()).is_some());
        assert!(super::held(face, Some(&sphere), cover, &off, band()).is_none());
    }

    /// `src` with its comments and its string and char literals blanked,
    /// so a needle is found only in code.
    fn code_of(src: &str) -> String {
        let b = src.as_bytes();
        let mut out = String::with_capacity(src.len());
        let mut i = 0;
        while i < b.len() {
            if b[i..].starts_with(b"//") {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            } else if b[i..].starts_with(b"/*") {
                let end = src[i + 2..].find("*/").map_or(b.len(), |k| i + 2 + k + 2);
                i = end;
            } else if b[i] == b'"' {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
                out.push_str("\"\"");
            } else {
                out.push(char::from(b[i]));
                i += 1;
            }
        }
        out
    }

    /// The body of `function` in `code`, from its opening brace to the
    /// brace that closes it.
    fn body_of<'c>(code: &'c str, function: &str) -> &'c str {
        let start = code
            .find(function)
            .unwrap_or_else(|| panic!("{function} is gone"));
        let open = start + code[start..].find('{').expect("a body");
        let mut depth = 0usize;
        for (k, c) in code[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return &code[open..=open + k];
                    }
                }
                _ => {}
            }
        }
        panic!("{function}'s body does not close")
    }

    /// **The doors whose faces are not on their own surface or boundary
    /// read their reaches unfinished** (module docs): a rebased run, a
    /// surface set before its boundary moves, and the graft's working
    /// face. No test meets a Zero at the bound from below at these doors
    /// (where the type would change a reading), so the wiring is read off
    /// the code: each door's own body, comments and literals blanked,
    /// calls the unfinished reader and not the finished one.
    #[test]
    fn the_unfinished_doors_read_their_reaches_unfinished() {
        for (file, src, function, unfinished, finished) in [
            (
                "euler.rs",
                include_str!("euler.rs"),
                "fn certify_rebased_run",
                "wedge_reach_unfinished(",
                "crate::wedge_reach(",
            ),
            (
                "attach.rs",
                include_str!("attach.rs"),
                "fn set_face_surfaces_certifying",
                "WedgeReach::unfinished(",
                "WedgeReach::new(",
            ),
            (
                "boolean/combine.rs",
                include_str!("boolean/combine.rs"),
                "fn graft_solids_impl",
                "wedge_reach_unfinished(",
                "crate::wedge_reach(",
            ),
        ] {
            let code = code_of(src);
            let body = body_of(&code, function);
            assert!(
                body.contains(unfinished) && !body.contains(finished),
                "{file}: {function} reads its reach as a finished face's"
            );
        }
    }

    /// **An unfinished reader reads no cover, and refuses the Zero a
    /// finished one serves**: a cylinder sheet's edge, its other side
    /// described as the wall, reads a Zero at both bounds through a
    /// finished reader, with the faces' covers asked whether they hold
    /// their vertices; through an unfinished one no cover is read and the
    /// Zero is refused on the reading's own row.
    #[test]
    fn an_unfinished_reader_reads_no_cover_and_refuses_a_zero() {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let (face, cyl) = crate::test_support_fixtures::unit_cyl_sheet(
            &mut body,
            None,
            (0.0, 1.5),
            (0.0, 1.0),
            true,
            tol,
        );
        let edge = described_edge(&mut body, face, cyl);
        let curve = body.proven_edge(edge).certified().unwrap().clone();
        let faces = crate::edge_faces(&body, edge);
        let small = geom_brep::Levered::first(tol.eps() / 10.0);
        let rows = geom_brep::DIHEDRAL_WEDGE_ROWS;
        let read = |reader: super::WedgeReach<'_, f64>| {
            let reach = reader.reach(faces, curve.carrier(), curve.params());
            geom_core::k_stats::detached(|| {
                geom_brep::decide_at_reach(rows, small, reach.bounds(), band())
            })
        };
        let covers_read = |log: &geom_core::k_stats::Detached| {
            log.recorded()
                .verdicts
                .iter()
                .filter(|v| v.predicate == crate::cover::COVER_HOLDS_POINT)
                .count()
        };
        let (finished, log) = read(super::WedgeReach::new(&body, band()));
        assert_eq!(finished.map(|d| d.sign), Ok(geom_core::Sign::Zero));
        assert!(
            covers_read(&log) > 0,
            "the finished reader reads the covers"
        );
        let (unfinished, log) = read(super::WedgeReach::unfinished(&body, band()));
        assert_eq!(unfinished.unwrap_err().predicate, Some(rows.name));
        assert_eq!(covers_read(&log), 0, "the unfinished reader reads no cover");
    }
}
