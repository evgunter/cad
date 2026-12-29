//! **The faces' extent an edge's wedge is levered at** — the one home
//! of the `reach` of the dihedral between an edge's two faces, which
//! every reading levered at it is decided against through one door
//! ([`geom_brep::decide_at_reach`]).
//!
//! Beside it, [`WedgeReach::runs_from_edge`] reads how far each face runs
//! from an edge, measured across it.
//!
//! A dihedral is how far the two faces separate as they leave the edge,
//! so it is levered at how far they run (D4 ¶1's face extent) and how
//! they curve (the fold's curvature arms, [`geom_brep::folded_lever_arm`]),
//! not at how long the edge is: an edge's own extent reads a short arc
//! between large faces at dihedral δ as a wedge of δ², where the faces
//! open one of δ. The reach is the farther face's, and what is levered at
//! it is a sign, a pairing and the second order. **Whether the edge is a
//! crease, and how thick a blade or a slit is beside it, are not**: the faces
//! part, and stand one over the other, only as far as the shorter one goes,
//! so both are read over the shorter run ([`geom_brep::ReadRun`]). A face's
//! run is the farthest its boundary stands from the edge's carrier anywhere,
//! so a strip beside the edge answers with a wide part elsewhere
//! (`work/restfront/a-crease-beside-a-strip-passes-when-its-face-is-wide-past-the-edges-end.md`).
//! An edge that its faces' boundaries do not hold yet has none, and reads its
//! class at the reach.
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
//! (`work/lever/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`).

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use geom::cover::Cover;
use geom::{Conic, Curve3, Frame, Surface};
use geom_brep::{ExtentBall, ReachBounds, ReadAbove};
use geom_core::{Band, Decide, Point3};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::live::BoundaryMember;

mod describing;
pub(crate) use describing::Describing;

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
    FacePoints::of(body).wedge_reach(faces, carrier, interval, band)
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
    FacePoints::of(body).edge(edge, band)
}

/// **The boundary points of `body`'s faces, each face's boundary walked
/// once, on first ask.** The walk decides nothing and logs nothing, so
/// any number of readers may share one, and what they decide does not
/// say which of them walked.
pub(crate) struct FacePoints<'a, T: geom_core::Real> {
    body: &'a Body<T>,
    walked: Rc<Walked<T>>,
}

/// What a [`FacePoints`] has walked. It names no body, so what holds one
/// across writes to a body answers for it ([`Describing`], the one
/// holder).
type Walked<T> = RefCell<SecondaryMap<FaceKey, Rc<[Point3<T>]>>>;

#[cfg(test)]
std::thread_local! {
    /// The boundary members the point walks have visited on this thread.
    pub(crate) static POINTS_WALKED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

impl<'a, T: geom_core::Real> FacePoints<'a, T> {
    /// `body`'s faces, none walked yet.
    pub(crate) fn of(body: &'a Body<T>) -> Self {
        Self {
            body,
            walked: Rc::default(),
        }
    }

    /// The body.
    pub(crate) fn body(&self) -> &'a Body<T> {
        self.body
    }

    /// `face`'s points: every loop's vertices, a lone vertex included.
    pub(crate) fn points(&self, face: FaceKey) -> Rc<[Point3<T>]> {
        if let Some(points) = self.walked.borrow().get(face) {
            return Rc::clone(points);
        }
        let body = self.body;
        let mut points = Vec::new();
        for (_, members, _) in body.proven_face(face).boundary_by_loop() {
            for member in members {
                points.push(match member {
                    BoundaryMember::Isolated { point, .. } => point,
                    BoundaryMember::Edge { he, half, .. } => {
                        body.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start")
                    }
                });
            }
        }
        #[cfg(test)]
        POINTS_WALKED.with(|n| n.set(n.get() + points.len()));
        let points: Rc<[Point3<T>]> = points.into();
        self.walked.borrow_mut().insert(face, Rc::clone(&points));
        points
    }
}

impl<'a, T: Decide> FacePoints<'a, T> {
    /// [`edge_wedge_reach`] through these points, as
    /// [`Self::wedge_reach`].
    ///
    /// # Panics
    ///
    /// As [`edge_wedge_reach`].
    pub(crate) fn edge(&self, edge: EdgeKey, band: Band) -> Option<EdgeReach<'a, 'a, 'a, T>> {
        let (faces, curve) = stored(self.body, edge)?;
        Some(
            self.wedge_reach(faces, curve.carrier(), curve.params(), band)
                .of_edge(edge),
        )
    }

    /// [`wedge_reach`] through these points, its faces' covers read for
    /// this edge alone. A cover's decisions are logged where it is read,
    /// so an edge's stand in the log beside its own reading, whichever
    /// edges were read before it.
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    pub(crate) fn wedge_reach<'c>(
        &self,
        faces: [FaceKey; 2],
        carrier: &'c Curve3<T>,
        interval: (T, T),
        band: Band,
    ) -> EdgeReach<'a, 'a, 'c, T> {
        let points = Self {
            body: self.body,
            walked: Rc::clone(&self.walked),
        };
        EdgeReach::over(
            Reader::Owned(WedgeReach::through(points, band)),
            faces,
            carrier,
            interval,
        )
    }
}

/// **[`wedge_reach`] over one body, each face's boundary points read
/// once and its cover on first ask**, kept for every later edge the face
/// bounds. The body is borrowed, so it cannot change under the cache.
pub struct WedgeReach<'a, T: Decide> {
    points: FacePoints<'a, T>,
    band: Band,
    /// Whether a face's cover reads its lift ([`crate::cover::face_cover`])
    /// or not ([`crate::cover::face_cover_built`]).
    lifts: bool,
    /// Whether the faces are known not to be on their own surface or
    /// boundary yet: then nothing bounds a reach from above.
    unfinished: bool,
    /// Each face's cover asked for so far: held by the faces asked, since
    /// most edges ask for none.
    covers: RefCell<BTreeMap<FaceKey, KeptBound<Rc<Cover<T>>>>>,
    stations: RefCell<SecondaryMap<FaceKey, Rc<Stations<T>>>>,
}

/// A face's boundary stations.
struct Stations<T: Decide> {
    of: geom_brep::BoundaryStations<T>,
}

impl<'a, T: Decide> WedgeReach<'a, T> {
    /// A reader of `body`'s faces' runs alone ([`Self::run_from_edge`],
    /// [`Self::runs_from_edge`]): its stations read no cover, so it is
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
        Self::through(FacePoints::of(body), band)
    }

    /// [`Self::new`] of `points`' body, its faces' points read through
    /// them.
    fn through(points: FacePoints<'a, T>, band: Band) -> Self {
        Self {
            points,
            band,
            lifts: true,
            unfinished: false,
            covers: RefCell::new(BTreeMap::new()),
            stations: RefCell::new(SecondaryMap::new()),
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
    /// without its lift ([`crate::cover::face_cover_built`]), since
    /// a face's cover can ask that lift.
    #[must_use]
    pub(crate) fn unlifted(body: &'a Body<T>, band: Band) -> Self {
        Self {
            lifts: false,
            ..Self::new(body, band)
        }
    }

    /// **How far `face` runs from the edge on `carrier`**, measured
    /// across it and from below, as its boundary stations read it
    /// ([`geom_brep::BoundaryStations::run_from_edge`]). `span` is
    /// unread: the run is from the carrier whole, and a caller wanting a
    /// run from an arc of it does not get one here. **A face that
    /// spans the closed curve the edge lies on** (a disc on its rim, a
    /// cap, a tilted cut) has every station on that curve and reads a
    /// rounding here, which [`EdgeReach`]'s own runs raise.
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    #[must_use]
    pub fn run_from_edge(
        &self,
        face: FaceKey,
        carrier: &Curve3<T>,
        span: (T, T),
    ) -> geom_core::Lever<T> {
        self.face_stations(face).of.run_from_edge(carrier, span)
    }

    /// [`Self::run_from_edge`] of each of an edge's two `faces`, the
    /// edge's locus built once for both. `span` is unread: the runs are
    /// from the carrier whole.
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    #[must_use]
    pub fn runs_from_edge(
        &self,
        faces: [FaceKey; 2],
        carrier: &Curve3<T>,
        span: (T, T),
    ) -> [geom_core::Lever<T>; 2] {
        let locus = geom_brep::EdgeLocus::of(carrier, span);
        faces.map(|face| self.face_stations(face).of.run_from(&locus))
    }

    /// The stations `face`'s runs are read from
    /// ([`geom_brep::BoundaryStations::points`]).
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn stations_of(&self, face: FaceKey) -> Vec<Point3<T>> {
        self.face_stations(face).of.points().to_vec()
    }

    /// `face`'s boundary stations: each certified edge of its loops
    /// once, and each lone vertex. Collected on first ask.
    fn face_stations(&self, face: FaceKey) -> Rc<Stations<T>> {
        if let Some(stations) = self.stations.borrow().get(face) {
            return Rc::clone(stations);
        }
        let view = self.points.body.proven_face(face);
        let (mut edges, mut lone) = (std::collections::BTreeMap::new(), Vec::new());
        for (_, members, _) in view.boundary_by_loop() {
            for member in members {
                match member {
                    BoundaryMember::Isolated { point, .. } => lone.push(point),
                    BoundaryMember::Edge { edge, .. } => {
                        edges.entry(edge.key()).or_insert((edge, 0_usize)).1 += 1;
                    }
                }
            }
        }
        let stations = Rc::new(Stations {
            of: geom_brep::BoundaryStations::of_boundary(
                edges.values().filter_map(|&(edge, _)| {
                    let curve = edge.certified()?;
                    Some((curve.carrier(), curve.params()))
                }),
                lone,
            ),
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
        let (faces, curve) = stored(self.points.body, edge)?;
        Some(
            self.reach(faces, curve.carrier(), curve.params())
                .of_edge(edge),
        )
    }
}

/// What a live `edge`'s reach is read of ([`edge_wedge_reach`]): its two
/// faces, and its stored curve. `None` where it
/// carries no certified curve.
fn stored<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Option<([FaceKey; 2], &geom_brep::EdgeCurve<T>)> {
    let curve = body.proven_edge(edge).certified()?;
    Some((edge_faces(body, edge), curve))
}

impl<T: geom_brep::ScalarLanes> WedgeReach<'_, T> {
    /// `face`'s cover, read on first ask, once per reader, with the
    /// question whether it holds the face's stored points asked once
    /// beside it. A plane face's cover is the convex hull of its
    /// boundary's edge covers, each holding its stored ends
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
    /// A vertex left undecided stands on the record of every reading that
    /// asks for the cover ([`KeptBound`]).
    fn cover(&self, face: FaceKey) -> Option<Rc<Cover<T>>> {
        if let Some(kept) = self.covers.borrow().get(&face) {
            return kept.read();
        }
        let kept = KeptBound::of(|| self.cover_read(face));
        let cover = kept.first();
        self.covers.borrow_mut().insert(face, kept);
        cover
    }

    /// [`Self::cover`], read.
    fn cover_read(&self, face: FaceKey) -> Option<Rc<Cover<T>>> {
        let body = self.points.body;
        // A cone's cover decides whether its face may hold the apex, and a run
        // that does not decide it keeps the apex, for a longer bound. That may go
        // unsaid here and not for every reader of a cover: nobody takes a definite
        // sign at this bound (`ReachBounds::above`). A Zero at the longer is one at
        // the shorter, and a sign there turns a Zero into a straddle. What the
        // build left open stays.
        let built = built_apart(|| {
            // cover-reader: refuses — the cover is the reach's bound from above (geom_brep::ReachBounds), read where the bound from below reads a Zero, and for a turn's reach wherever a joint on the singular set asks for it; the door reads it only on a Zero, and a reading's sign does not move with its lever, so a looser cover turns that Zero into a definite sign at the bound from above, a straddle the door refuses, never a different granted sign
            crate::cover::face_cover_built(body, face, self.band, self.lifts)
        });
        let surface = body.proven_face(face).surface().ok();
        let points = self.points.points(face);
        built
            .ok()
            .and_then(|built| held(face, surface, built, &points, self.band))
            .map(Rc::new)
    }
}

/// `build`, a cover for a reach's bound from above: what it decided leaves the
/// record, unless it left something open, and then all of it stays.
fn built_apart<R>(build: impl FnOnce() -> R) -> R {
    use geom_core::k_stats::{rests_undecided, step};
    let why = "a definite sign is taken at the bound from below, and a looser cover turns a Zero \
               into a straddle";
    step(why, || rests_undecided(build), |(_, open)| !open).0
}

/// **`built`'s cover where it holds `points`**, the stored vertices of `face`
/// on `surface` ([`WedgeReach`]'s cover read): `None` where it does not,
/// and a panic where the cover is a plane face's, which holds them by
/// its construction, to the rounding the hold is charged.
fn held<T: geom_brep::ScalarLanes>(
    face: FaceKey,
    surface: Option<&Surface<T>>,
    built: crate::cover::Built<'_, T>,
    points: &[Point3<T>],
    band: Band,
) -> Option<Cover<T>> {
    // cover-reader: refuses — a face's cover read as its reach's bound from above (geom_brep::ReachBounds) is kept only where it holds the face's stored vertices, which the reach's bound from below is read off: a plane face's cover holds them by construction and a miss panics; a surface's cover that misses one bounds nothing from above, and the door then refuses a Zero; a looser cover keeps a bound the true face reads farther than, a farther bound from above, which turns a Zero into a straddle the door refuses, never a different granted sign
    if crate::cover::holds_points(&built, points, band) {
        return Some(built.cover);
    }
    assert!(
        !matches!(surface, Some(Surface::Plane { .. })),
        "{}: its plane face's cover, the convex hull of its boundary's edge covers each \
         holding its stored ends, does not hold a stored vertex of the face, past the \
         rounding its distance is charged",
        EntityId::Face(face)
    );
    None
}

/// **A bound kept for the readings that ask for it again**, with what its
/// reading left undecided ([`crate::cover::holds_points`]). Each of them rests
/// on that, and the first one's record may be set aside, so each records it.
#[derive(Clone)]
pub(crate) struct KeptBound<B> {
    bound: Option<B>,
    undecided: Option<geom_core::k_stats::Undecided>,
}

impl<B: Clone> KeptBound<B> {
    /// `read`, which records as it would by itself.
    fn of(read: impl FnOnce() -> Option<B>) -> Self {
        let (bound, undecided) = geom_core::k_stats::undecided_in(read);
        Self { bound, undecided }
    }

    /// `read` before anything rests on it: it leaves nothing where it is
    /// read, and what it left undecided stands where the bound is
    /// ([`Self::read`]).
    pub(crate) fn apart(read: impl FnOnce() -> Option<B>) -> Self {
        geom_core::k_stats::step(
            "a bound is read ahead of its use, and records what it left undecided where it is used",
            || Self::of(read),
            |_| true,
        )
    }

    /// The bound for the reading that made it.
    fn first(&self) -> Option<B> {
        self.bound.clone()
    }

    /// The bound for a later reading, what it rests on recorded there too.
    pub(crate) fn read(&self) -> Option<B> {
        if let Some(undecided) = &self.undecided {
            undecided.stand();
        }
        self.bound.clone()
    }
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
    above: OnceCell<KeptBound<geom_core::Lever<T>>>,
    /// The stored edge the reach is of, where it is one: its faces' runs from
    /// it are read ([`geom_brep::ReadRun`]). `None` for an edge its faces'
    /// boundaries do not hold yet.
    edge: Option<EdgeKey>,
    runs: OnceCell<[geom_core::Lever<T>; 2]>,
}

impl<'w, 'a, 'c, T: Decide> EdgeReach<'w, 'a, 'c, T> {
    fn over(
        reader: Reader<'w, 'a, T>,
        faces: [FaceKey; 2],
        carrier: &'c Curve3<T>,
        interval: (T, T),
    ) -> Self {
        let [a, b] = faces;
        let points = &reader.points;
        let reads = [Some(points.points(a)), (b != a).then(|| points.points(b))];
        let below = reach_over(
            carrier,
            interval,
            reads.iter().flatten().flat_map(|read| read.iter().copied()),
        );
        Self {
            reader,
            faces,
            carrier,
            interval,
            below,
            above: OnceCell::new(),
            edge: None,
            runs: OnceCell::new(),
        }
    }

    /// The reach of the stored edge `edge`, whose faces' boundaries hold
    /// it: the shorter run of its two faces is read where its class or its
    /// thickness is ([`geom_brep::ReachBounds::with_run`]).
    pub(crate) fn of_edge(self, edge: EdgeKey) -> Self {
        Self {
            edge: Some(edge),
            ..self
        }
    }

    /// **How far `face` runs from this edge where the edge's own closed
    /// curve is its whole boundary** (a disc on its rim, a sphere's cap or
    /// the rest of the sphere, a tilted cut), from below; `None` for any
    /// other face, which is not raised.
    ///
    /// **When the boundary goes round the whole curve.** The face has one
    /// loop, and this edge is an arc of a circle, an ellipse or a spiric oval
    /// ([`turned_about`]). Two things put the loop round all of that oval,
    /// however many arcs it is cut into.
    ///
    /// It lies on the one oval, in either of two cases:
    ///
    /// - every edge states that conic ([`stated_as_one`]), whatever the
    ///   surfaces are;
    /// - past every edge lies one and the same other surface, and the two
    ///   meet in ovals that do not touch each other ([`meet_apart`]), so a
    ///   loop keeps to one. Arcs that each derive their circle, as a bulge's
    ///   do, round apart and do not state one.
    ///
    /// And it is walked one way round ([`turns_ahead`]): a closed walk along a
    /// closed curve that never turns back goes round it, once at least. A
    /// loop that goes out along an arc and back along it bounds a face of no
    /// width, and is not raised.
    ///
    /// An edge on a line or a spline is not raised.
    ///
    /// **How far it then runs.** The oval links the line through its centre
    /// square to its plane once, so the loop links it as often as it goes
    /// round, and every surface the loop bounds meets that line, flat or not
    /// and on either side. No point of the line is nearer the oval than
    /// [`geom_brep::oval_run`].
    fn spanned_run(&self, face: FaceKey) -> Option<geom_core::Lever<T>> {
        let body = self.reader.points.body;
        let own_axis = turned_about(self.carrier)?;
        let own = body.get_face(face)?.surface;
        let mut loops = 0;
        let mut way = None;
        let (mut stated_one, mut across_one) = (true, true);
        let mut across = None;
        for (_, members, _) in body.proven_face(face).boundary_by_loop() {
            loops += 1;
            for member in members {
                // loop-discard: audited — the face is not raised and keeps its
                // stations' run: a lone vertex is no part of the edge's curve
                let BoundaryMember::Edge { he, edge, .. } = member else {
                    return None;
                };
                let carrier = edge.certified()?.carrier();
                let along = body.get_edge(edge.key())?.he_plus == he;
                let ahead = turns_ahead(own_axis, turned_about(carrier)?)? == along;
                if *way.get_or_insert(ahead) != ahead {
                    return None;
                }
                stated_one &= match (self.carrier.conic(), carrier.conic()) {
                    (Some(own), Some(conic)) => stated_as_one(own, conic),
                    _ => false,
                };
                let [a, b] = edge_faces(body, edge.key());
                let other = body.get_face(if a == face { b } else { a })?.surface;
                across_one &= *across.get_or_insert(other) == other;
            }
        }
        let across = across.filter(|_| loops == 1)?;
        if stated_one {
            return geom_brep::oval_run(self.carrier);
        }
        if !across_one || across == own {
            return None;
        }
        let surface = |key| body.get_surface(key).ok();
        meet_apart(self.carrier, [surface(own)?, surface(across)?])
            .then(|| geom_brep::oval_run(self.carrier))?
    }

    /// Each face's run from the edge's carrier
    /// ([`WedgeReach::runs_from_edge`]), read once, a face the edge's own
    /// closed curve bounds at that curve's centre ([`Self::spanned_run`]):
    /// its stations all lie on the curve, and read no run.
    pub(crate) fn runs(&self) -> [geom_core::Lever<T>; 2] {
        *self.runs.get_or_init(|| {
            let stations = self
                .reader
                .runs_from_edge(self.faces, self.carrier, self.interval);
            [0, 1].map(|k| self.spanned_run(self.faces[k]).unwrap_or(stations[k]))
        })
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
            return ReachBounds::below_only(self.below);
        }
        let reach = ReachBounds::lazy(self.below, self);
        match self.edge {
            Some(_) => reach.with_run(self),
            None => reach,
        }
    }

    /// The bound from above, read now, for a reach that is kept to be decided
    /// through [`geom_brep::ReachBounds`] later (`pcurves`' `TurnReach`): no sign
    /// is taken at it here.
    pub(crate) fn above_now(&self) -> Option<geom_core::Lever<T>> {
        (!self.unbounded()).then(|| self.above()).flatten()
    }
}

impl<T: Decide> geom_brep::ReadRun<T> for EdgeReach<'_, '_, '_, T> {
    fn run(&self) -> geom_core::Lever<T> {
        let [a, b] = self.runs();
        a.min(b)
    }
}

/// **Whether the two surfaces, which meet along the oval `carrier`, meet in
/// ovals that do not touch each other**, one of the two a plane.
///
/// - A quadric's section is one conic.
/// - **A spiric** is one of two ovals apart, by its own convention
///   ([`Curve3::Spiric`]).
/// - **A ring torus is met in circles** in three ways: through its axis, in
///   two sections of the tube, apart by the hole; square to its axis, in two
///   circles about it, or one; and leaned to touch the tube twice, in two
///   circles that cross. Only the last are centred on its axis and leaned
///   from it, at the sine `minor / major`: a section of the tube is centred
///   `major` off the axis, and a circle about the axis is not leaned. So half
///   of either length tells them, and `false` where an enclosure holds it.
/// - **A spindle** is met in circles that cross through its axis, and in ones
///   that do not square to it.
fn meet_apart<T: Decide>(carrier: &Curve3<T>, surfaces: [&Surface<T>; 2]) -> bool {
    let ([Surface::Plane { .. }, past] | [past, Surface::Plane { .. }]) = surfaces else {
        return false;
    };
    let two = T::integer(2);
    let lean = |conic: &dyn Conic<T>, frame: &Frame<T>| conic.axis().cross(frame.axis()).norm();
    match (past, carrier.conic()) {
        (
            Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_)
            | Surface::Sphere { .. }
            | Surface::Spheroid { .. },
            Some(_),
        ) => true,
        (Surface::Torus { .. }, None) => matches!(carrier, Curve3::Spiric { .. }),
        (Surface::Torus { frame, ring }, Some(own)) => {
            let (major, minor) = (ring.major_radius(), ring.minor_radius());
            let out = own.frame().origin() - frame.origin();
            let off = out.cross(frame.axis()).norm();
            (off - major / two).structure_positive()
                || (minor / two - lean(own, frame) * major).structure_positive()
        }
        (Surface::Spindle { frame, .. }, Some(own)) => {
            (T::one() / two - lean(own, frame)).structure_positive()
        }
        _ => false,
    }
}

/// The unit vector that a closed oval's parameter turns about, a conic's axis
/// or the normal of a spiric's plane; `None` for any other carrier.
fn turned_about<T: Decide>(carrier: &Curve3<T>) -> Option<geom_core::Vec3<T>> {
    match carrier {
        Curve3::Spiric { frame, .. } => Some(frame.u_ref()),
        _ => carrier.conic().map(|conic| conic.axis()),
    }
}

/// **Whether an arc turned about `axis` runs the way one about `own` does**,
/// for two arcs in one plane: their axes are one unit vector or its opposite,
/// so the sign of their product tells which with no length to compare. `None`
/// where an enclosure of it holds zero, and says neither.
fn turns_ahead<T: Decide>(own: geom_core::Vec3<T>, axis: geom_core::Vec3<T>) -> Option<bool> {
    let turn = own.dot(axis);
    if turn.structure_positive() {
        return Some(true);
    }
    (-turn).structure_positive().then_some(false)
}

/// **Whether two conics are stated as one locus** in either sense
/// ([`Conic::same_locus_by`]), each number the same real as the other's: one
/// point at a scalar that holds one, or one expression. Two enclosures wider
/// than a point that carry no expression are not read as one.
fn stated_as_one<T: Decide>(a: &dyn Conic<T>, b: &dyn Conic<T>) -> bool {
    a.same_locus_by(b, &|x, y| {
        let point = x.point_value();
        (point.is_some() && point == y.point_value())
            || (x - y)
                .expression()
                .and_then(geom_core::Expression::proves_zero)
                .is_some()
    })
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
        if let Some(kept) = self.above.get() {
            return kept.read();
        }
        let read = || {
            let (carrier, (t0, t1)) = (self.carrier, self.interval);
            let at: Point3<T> = carrier.mid_point(t0, t1);
            let far = |cover: &Cover<T>| ExtentBall::of_cover_from(Some(cover), at).lever();
            let ends = (carrier.eval(t0), carrier.eval(t1));
            // cover-reader: refuses — the cover is the reach's bound from above (geom_brep::ReachBounds), read where the bound from below reads a Zero, and for a turn's reach wherever a joint on the singular set asks for it; the door reads it only on a Zero, and a reading's sign does not move with its lever, so a looser cover turns that Zero into a definite sign at the bound from above, a straddle the door refuses, never a different granted sign
            let own =
                crate::cover::edge_cover_over(carrier, geom::cover::ParamWindow::new(t0, t1), ends)
                    .ok()?;
            let [a, b] = self.faces;
            let mut above = far(&own);
            for face in if a == b { vec![a] } else { vec![a, b] } {
                above = above.max(far(&*self.reader.cover(face)?));
            }
            Some(above)
        };
        self.above.get_or_init(|| KeptBound::of(read)).first()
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
#[track_caller]
pub fn edge_faces<T: geom_core::Real>(body: &Body<T>, edge: EdgeKey) -> [FaceKey; 2] {
    let data = crate::live::proven(&body.edges, edge, EntityId::Edge);
    [(data.he_plus, "he_plus"), (data.he_minus, "he_minus")].map(|(he, link)| {
        let half = crate::live::linked(
            &body.half_edges,
            he,
            EntityId::HalfEdge,
            EntityId::Edge(edge),
            link,
        );
        body.face_of_parent_loop(he, half.parent_loop)
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod wedge_reach_rows {
    use geom::cover::Cover;
    use geom_core::{Band, Point3, Tol, Vec3};

    use crate::body::Body;
    use crate::cover::holds_asked::{self, Asked};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **Each face runs from its edge its own width across it.** Of the
    /// 24 face-edge pairs of a `2 × 3 × 5` brick eight run each of 2, 3
    /// and 5. Red if a run is the other face's, or read from the edge's
    /// middle.
    #[test]
    fn a_bricks_faces_run_their_widths_from_their_edges() {
        let tol = Tol::witness();
        let brick: Body<f64> =
            crate::test_support_fixtures::brick((0.0, 2.0), (0.0, 3.0), (0.0, 5.0), tol);
        let wedges = super::WedgeReach::for_runs(&brick);
        let mut runs = Vec::new();
        for (edge, _) in brick.edges() {
            let curve = brick.proven_edge(edge).certified().expect("a line edge");
            let faces = crate::edge_faces(&brick, edge);
            let read = wedges.runs_from_edge(faces, curve.carrier(), curve.params());
            for (face, run) in faces.into_iter().zip(read) {
                let run = run.length();
                let own = wedges.run_from_edge(face, curve.carrier(), curve.params());
                assert_eq!(run.to_bits(), own.length().to_bits(), "{face:?} {edge:?}");
                runs.push(run);
            }
        }
        for width in [2.0, 3.0, 5.0] {
            let count = runs.iter().filter(|r| (**r - width).abs() < 1e-12).count();
            assert_eq!(count, 8, "runs of {width}: {runs:?}");
        }
    }

    /// **A loop out along an arc and back along it bounds no disc**: a plane
    /// and a sphere's two faces between two edges on one half of their
    /// circle, the second run back, its circle stated as the first's or with
    /// its seam turned to round apart from it. Its run is 0 off either edge.
    /// Red, at the circle's radius, where a loop is read by its curves alone
    /// and not by the way it walks them.
    #[test]
    fn a_loop_out_and_back_along_one_arc_is_no_disc() {
        use crate::euler::{FaceSurface, MefSite, MevSite};
        use crate::{EdgeCurveSpec, EdgeDescriptionSpec};
        use core::f64::consts::PI;
        use geom::{Curve3, Frame, Surface};
        use geom_brep::{FaceSense, ReadRun as _, SurfacePair};
        let tol = Tol::witness();
        let (z, r) = (-0.5, 0.75_f64.sqrt());
        let centre = Point3::new(0.0, 0.0, z);
        let at = |x: f64| Point3::new(x, 0.0, z);
        for seam in [0.0_f64, 0.3] {
            let mut body = Body::<f64>::new();
            let seed = body.mvfs(at(r), FaceSense::ALONG).unwrap();
            let plane = body.add_surface(Surface::Plane {
                frame: Frame::new(centre, Vec3::unit_z(), Vec3::unit_x()),
            });
            let on = |key| FaceSurface::Shared {
                key,
                sense: FaceSense::ALONG,
            };
            body.set_face_surface(seed.face, on(plane)).unwrap();
            let sphere = body.add_surface(Surface::Sphere {
                frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, tol),
            });
            let arc = |axis: Vec3<f64>, u: Vec3<f64>, from: f64| EdgeCurveSpec {
                description: EdgeDescriptionSpec::OnPair {
                    pair: SurfacePair::new(sphere, plane),
                    declared: None,
                },
                carrier: geom_brep::StatedCurve::new(Curve3::circle(
                    centre,
                    axis,
                    geom_core::Size::fixture(r),
                    u,
                )),
                param_start: from,
                param_end: from + PI,
            };
            let lone = MevSite::Lone {
                r#loop: seed.r#loop,
            };
            let out = arc(Vec3::unit_z(), Vec3::unit_x(), 0.0);
            let e = body.mev(lone, at(-r), out, tol).unwrap();
            // Turned about `-z`, the angle runs from `-x` over `+y` to `+x`.
            let u = Vec3::new(seam.cos(), -seam.sin(), 0.0);
            let back = arc(-Vec3::unit_z(), u, PI - seam);
            let site = MefSite::Chords {
                he1: e.he_minus,
                he2: e.he_plus,
            };
            body.lifting_rechart_refusals_for_tests(|body| body.mef(site, back, on(sphere), tol))
                .unwrap();
            assert_eq!(body.edges().count(), 2, "out and back");
            for (edge, _) in body.edges() {
                let run = super::edge_wedge_reach(&body, edge, band()).unwrap().run();
                assert!(run.length().abs() < 1e-12, "seam {seam}, {edge:?}: {run:?}");
            }
        }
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
                reach.bounds().above_for_tests(band()).is_none(),
                "{edge:?}: a pending face's edge reads a bound from above"
            );
        }
        assert!(read > 0, "the fixture has certified edges");
    }

    /// **A face's points are every loop's vertices, a ring of one vertex
    /// among them**: a box's top face that bounds its square and a lone
    /// vertex reads five.
    #[test]
    fn a_faces_points_hold_its_lone_vertex() {
        let (body, top, lone) = crate::test_support_fixtures::box_with_a_lone_ring(Tol::witness());
        let at = body.resolve_vertex_point(lone, crate::live::Proven);
        let points = super::FacePoints::of(&body).points(top);
        assert_eq!(points.len(), 5);
        let there = |p: &&Point3<f64>| p.same_bits(at);
        assert_eq!(points.iter().filter(there).count(), 1);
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
            geom_brep::FaceSense::ALONG,
            tol,
        );
        let edge = described_edge(&mut body, face, cyl);
        let reach = super::edge_wedge_reach(&body, edge, band()).unwrap();
        assert!(
            reach.bounds().above_for_tests(band()).is_some(),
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
            reach.bounds().above_for_tests(band()).is_none(),
            "a wall its vertices are off bounds nothing from above"
        );
        let (mut cap, face) = crate::test_support_fixtures::sphere_cap(-0.5, tol);
        let sphere = cap.faces[face].surface;
        if let Some(geom::Surface::Sphere { radius, .. }) = cap.surface_mut(sphere) {
            *radius = geom::Radius::fixture(radius.get() * 1e-3, tol);
        }
        let read = super::WedgeReach::new(&cap, band());
        assert!(
            read.cover(face).is_none(),
            "a sphere its vertices are off holds none of them"
        );
    }

    /// A wall sheet at a box scalar, its radius restated `1` to twenty zeros
    /// more under its unchanged vertices: at some members they stand off it.
    fn wall_its_vertices_may_stand_off() -> (Body<geom_core::Interval>, crate::entity::FaceKey) {
        use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed};
        let tol = Tol::witness();
        let mut body = Body::<geom_core::Interval>::new();
        let frame = CylFrame::canonical(1.0);
        let window = ((0.0, 1.5), (0.0, 1.0));
        let (face, cyl) =
            cyl_wall_sheet_keyed(&mut body, frame, CylKey::Bare, window.0, window.1, tol);
        let Some(geom::Surface::Cylinder { radius, .. }) = body.surface_mut(cyl) else {
            panic!("the sheet's wall")
        };
        let grown = geom_core::Interval::from_bounds(1.0, 1.0 + 20.0 * band().zero());
        *radius = geom::Radius::fixture(grown, tol);
        (body, face)
    }

    /// **A vertex that may stand off its wall leaves its question on every
    /// reading that rests on the wall's cover**, the first and those that find
    /// the cover kept: an edge's reach read twice, a second edge of the wall
    /// through the same reader, and two operands' farther reach
    /// ([`super::Farther`]), as a touch of two sheets is levered. So no leaf
    /// certifies on a bound that some member does not have. The final check
    /// refuses such a wall by itself, on its edges' certificates. Red where a
    /// kept cover is handed on in silence.
    #[test]
    fn a_vertex_that_may_stand_off_its_wall_stands_on_each_reading() {
        let (body, face) = wall_its_vertices_may_stand_off();
        let holds = crate::cover::CoverRead::HoldsPoint.erased();
        let left = |read: &dyn Fn() -> bool| {
            let (bounded, log) = geom_core::k_stats::detached(read);
            let open = log.recorded().escalations.iter();
            (bounded, open.filter(|e| e.predicate() == holds).count())
        };
        let edges: Vec<_> = (body.proven_face(face).half_edges().into_iter())
            .map(|he| body.half_edges[he].edge)
            .filter(|&e| body.proven_edge(e).certified().is_some())
            .collect();
        let curve = |e| body.proven_edge(e).certified().unwrap();
        let reader = super::WedgeReach::new(&body, band());
        let [first, second] = [edges[0], edges[1]]
            .map(|e| reader.reach([face; 2], curve(e).carrier(), curve(e).params()));
        let read = |reach: &super::EdgeReach<'_, '_, '_, _>| reach.above_now().is_some();
        let once = left(&|| read(&first));
        assert!(once.0 && once.1 > 0, "the first reading: {once:?}");
        assert_eq!(left(&|| read(&first)), once, "the reach kept");
        assert_eq!(left(&|| read(&second)), once, "the cover kept");
        let operand = |e| {
            crate::wedge_reach(
                &body,
                [face; 2],
                curve(e).carrier(),
                curve(e).params(),
                band(),
            )
        };
        let (x, y) = (operand(edges[0]), operand(edges[1]));
        let farther = super::Farther(&x, &y);
        let farther = || farther.bounds().above_for_tests(band()).is_some();
        assert_eq!(left(&farther), (true, 2 * once.1), "two operands' reach");
        let refused = crate::validate_geometric(&body, Tol::witness());
        assert!(refused.is_err(), "the final check takes the wall");
    }

    /// **A cover's build that decides everything leaves nothing, and one that
    /// answers past an open question leaves it all** ([`super::built_apart`]).
    /// The open question is planted: no build is known that answers past one.
    #[test]
    fn a_covers_build_leaves_its_record_where_it_left_something_open() {
        use crate::cover::CoverRead::HoldsPoint;
        use geom_core::{
            Margin,
            k_stats::{Recorded, decide, detached},
        };
        let gap = f64::midpoint(band().zero(), band().escalate());
        let left = |last: f64| {
            let build = || {
                decide(HoldsPoint, Margin::of(1.0), band()).unwrap();
                decide(HoldsPoint, Margin::of(last), band()).is_ok()
            };
            let (_, log) = detached(|| super::built_apart(build));
            log.recorded().clone()
        };
        assert_eq!(left(1.0), Recorded::default());
        let open = left(gap);
        assert_eq!((open.verdicts.len(), open.escalations.len()), (1, 1));
    }

    /// **A run that reads a cone's cover records as one that does not**: a
    /// fold's arm about as long as the points' reach is open over a box, which
    /// goes on to read the cover, and the nearer at a member, which does not.
    /// Red where what a cone's cover decides about its apex is on the record.
    #[test]
    fn a_cones_cover_leaves_nothing_on_the_reach_it_bounds() {
        use crate::test_support_fixtures::cone_cap_in;
        use geom_core::{Interval, Lever, k_stats::detached};
        fn read<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
            less: T,
        ) -> (geom_core::Sign, geom_core::k_stats::Recorded) {
            let (body, face) = cone_cap_in::<T>(0.5, 1.0, Tol::witness());
            let edge = (body.proven_face(face).half_edges().into_iter())
                .map(|he| body.half_edges[he].edge)
                .find(|&e| body.proven_edge(e).certified().is_some())
                .unwrap();
            let reader = super::WedgeReach::new(&body, band());
            let reach = reader.edge(edge).unwrap();
            let arm = Lever::curvature_radius(reach.below().length() - less);
            let (sign, log) = detached(|| {
                let on = geom_brep::Levered::first(T::from_f64(0.0));
                let bounds = reach.bounds().folded(arm);
                geom_brep::decide_at_reach(geom_brep::DIHEDRAL_WEDGE_ROWS, on, bounds, band())
            });
            (sign.unwrap().sign, log.recorded().clone())
        }
        let boxed = read(Interval::from_bounds(-1e-3, 1e-3));
        assert_eq!(boxed.0, geom_core::Sign::Zero);
        assert_eq!(boxed.1.escalations, []);
        for less in [-1e-4_f64, 1e-4, 1e-3] {
            assert_eq!(read(less), boxed, "{less}");
        }
    }

    /// **A cone's cover that keeps the apex turns a Zero into a straddle and
    /// never into another sign**: a slender band far from its apex, read as a
    /// member whose lift leaves the apex out, and as a box that leaves the lift
    /// open keeps it (by the reader that asks no lift, whose cover is that one).
    /// Where the member reads Zero the other is Zero or open, and a definite sign
    /// is both's. Red where a sign is read at the bound from above alone.
    #[test]
    fn a_cones_cover_that_keeps_the_apex_never_answers_otherwise() {
        use crate::test_support_fixtures::seamless_cone_band_on;
        use geom_core::Sign;
        let tol = Tol::witness();
        let (body, face) = seamless_cone_band_on((0.0, 0.01), 100.0, 101.0, tol);
        let edge = (body.proven_face(face).half_edges().into_iter())
            .map(|he| body.half_edges[he].edge)
            .find(|&e| body.proven_edge(e).certified().is_some())
            .unwrap();
        let [member, open] = [
            super::WedgeReach::new(&body, band()),
            super::WedgeReach::unlifted(&body, band()),
        ];
        let length = |r: &super::WedgeReach<'_, f64>| {
            let reach = r.edge(edge).unwrap();
            reach.above_now().unwrap().length()
        };
        let (short, long) = (length(&member), length(&open));
        assert!(short < 5.0 && long > 50.0, "{short} and {long}");
        let mut straddled = 0;
        for tilt in [0.0, 0.005, 0.02, 0.1, 0.19, 30.0, -0.1, -30.0] {
            let read = |r: &super::WedgeReach<'_, f64>| {
                let on = geom_brep::Levered::first(tilt * band().zero());
                let reach = r.edge(edge).unwrap();
                let rows = geom_brep::DIHEDRAL_WEDGE_ROWS;
                geom_brep::decide_at_reach(rows, on, reach.bounds(), band()).map(|d| d.sign)
            };
            match (read(&member).unwrap(), read(&open)) {
                (Sign::Zero, Ok(sign)) => assert_eq!(sign, Sign::Zero, "{tilt}"),
                (Sign::Zero, Err(_)) => straddled += 1,
                (sign, other) => assert_eq!(other.unwrap(), sign, "{tilt}"),
            }
        }
        assert!(straddled > 0, "the longer bound leaves one of them open");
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
            geom_brep::FaceSense::ALONG,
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
            geom_brep::FaceSense::ALONG,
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
            reach.bounds().above_for_tests(band()).unwrap().length(),
        );
        assert!(
            theta * below < band().zero() && theta * above > band().escalate(),
            "the fixture: {theta} at {below} is in band and at {above} past it"
        );
        match crate::edge_wedge(&body, ruling, band()) {
            Some(geom_brep::WedgeVerdict::InBand(refusal)) => assert_eq!(
                refusal.diag().predicate,
                geom_brep::DIHEDRAL_WEDGE_ROWS.straddle.erased(),
                "refused on the wedge's straddle row"
            ),
            other => panic!("a straddle of the band, got {other:?}"),
        }
    }

    /// **A far brick's plane covers hold its vertices, at every ε**
    /// (reviewer r1's `a_far_bricks_plane_covers_hold_their_vertices_r1`,
    /// as a suite row): a brick 0.3 × 0.7 × 1.1 at an odd offset from the
    /// origin, 1 to 100 and 800 (a brick at an offset of 1e3 or more stands
    /// past the session box, and its first edge is refused at
    /// certification, so it cannot be built; the far offsets' witness is
    /// filed, `work/topo/a-far-bricks-cover-rounding-witness-stands-past-the-session-box.md`),
    /// every edge's bound from above read through the
    /// public doors at ε 1e-6, 1e-9 and 1e-12. The hold is decided on
    /// the nearest distance charged its rounding ([`crate::cover::holds_points`]),
    /// which grows with the offset. No vertex reads definitely off its
    /// cover, and every edge has a bound from above. The uncharged miss
    /// (the plane's cover read as missing a vertex by rounding, and the
    /// reader's panic) was witnessed at an offset of 1e6 and ε 1e-12, past
    /// the box; this row no longer reaches it, and the filed row holds it.
    #[test]
    fn a_far_bricks_plane_covers_hold_their_vertices() {
        let tol = Tol::witness();
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::linear_at(tol, eps).unwrap();
            for (exp, s) in [(0, 1.0), (1, 10.0), (2, 100.0), (3, 800.0)] {
                let (x, y, z) = (s * 1.234_567, s * 0.987_654_3, s * 1.111_111_1);
                let body = crate::test_support_fixtures::brick::<f64>(
                    (x, x + 0.3),
                    (y, y + 0.7),
                    (z, z + 1.1),
                    tol,
                );
                let (bounded, asked) = holds_asked::during(|| {
                    body.edges()
                        .filter(|&(e, _)| {
                            crate::edge_wedge_reach(&body, e, band)
                                .unwrap()
                                .bounds()
                                .above_for_tests(band)
                                .is_some()
                        })
                        .count()
                });
                let at = format!("ε {eps:e}, offset {s:e} (row {exp})");
                assert_eq!(bounded, 12, "{at}: every edge is bounded above");
                let every = Asked {
                    held: 96,
                    ..Asked::default()
                };
                assert_eq!(
                    asked, every,
                    "{at}: every vertex of the two faces of every edge reads held, decided"
                );
            }
        }
    }

    /// **A plane face's cover that misses one of its stored vertices is
    /// the kernel's bug, and panics**: the cover is the convex hull of
    /// the face's boundary's edge covers, each holding its stored
    /// ends, so a miss can be only the cover's. A cover standing a metre
    /// off the face's one vertex stands in for one.
    #[test]
    #[should_panic(expected = "does not hold a stored vertex of the face")]
    fn a_plane_faces_cover_that_misses_a_vertex_panics() {
        let mut body = Body::<f64>::new();
        let face = body
            .mvfs(Point3::origin(), geom_brep::FaceSense::ALONG)
            .unwrap()
            .face;
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let wrong = Cover::points(vec![Point3::new(1.0, 0.0, 0.0)]).unwrap();
        let _ = super::held(
            face,
            Some(&plane),
            crate::cover::Built {
                cover: wrong,
                on: None,
            },
            &[Point3::origin()],
            band(),
        );
    }

    /// **A cover that holds a curved face's vertices is the bound from
    /// above, and one that misses them is no bound**: the second kind's
    /// row beside the plane's panic.
    #[test]
    fn a_curved_faces_cover_that_misses_a_vertex_is_no_bound() {
        let mut body = Body::<f64>::new();
        let face = body
            .mvfs(Point3::origin(), geom_brep::FaceSense::ALONG)
            .unwrap()
            .face;
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let whole = || crate::cover::Built {
            cover: sphere.cover().unwrap(),
            on: Some(&sphere),
        };
        let on = [Point3::new(1.0, 0.0, 0.0)];
        let off = [Point3::new(3.0, 0.0, 0.0)];
        assert!(super::held(face, Some(&sphere), whole(), &on, band()).is_some());
        assert!(super::held(face, Some(&sphere), whole(), &off, band()).is_none());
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
                "fn certify_rebased_run(",
                "wedge_reach_unfinished(",
                "crate::wedge_reach(",
            ),
            (
                "attach.rs",
                include_str!("attach.rs"),
                "fn set_face_surfaces_certifying(",
                "WedgeReach::unfinished(",
                "WedgeReach::new(",
            ),
            (
                "graft.rs",
                include_str!("graft.rs"),
                "fn graft_solids_impl<",
                "wedge_reach_unfinished(",
                "crate::wedge_reach(",
            ),
        ] {
            let code = test_utils::source::code_only(src);
            // Red where the name is gone, or names more than one item.
            let mut heads = code.match_indices(function);
            let (Some((at, _)), None) = (heads.next(), heads.next()) else {
                panic!("{file}: {function} is defined once")
            };
            let test_utils::source::ItemBody::Body(range) =
                test_utils::source::item_body(&code, at)
            else {
                panic!("{file}: {function} has a body")
            };
            let body = &code[range];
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
            geom_brep::FaceSense::ALONG,
            tol,
        );
        let edge = described_edge(&mut body, face, cyl);
        let curve = body.proven_edge(edge).certified().unwrap().clone();
        let faces = crate::edge_faces(&body, edge);
        let small = geom_brep::Levered::first(tol.eps() / 10.0);
        let rows = geom_brep::DIHEDRAL_WEDGE_ROWS;
        let read = |reader: super::WedgeReach<'_, f64>| {
            let reach = reader.reach(faces, curve.carrier(), curve.params());
            holds_asked::during(|| geom_brep::decide_at_reach(rows, small, reach.bounds(), band()))
        };
        let (finished, asked) = read(super::WedgeReach::new(&body, band()));
        assert_eq!(finished.map(|d| d.sign), Ok(geom_core::Sign::Zero));
        assert!(asked.held > 0, "the finished reader reads the covers");
        let (unfinished, asked) = read(super::WedgeReach::unfinished(&body, band()));
        assert_eq!(unfinished.unwrap_err().decision(), rows.name);
        assert_eq!(
            asked,
            Asked::default(),
            "the unfinished reader reads no cover"
        );
    }
}
