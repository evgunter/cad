//! **The faces' extent an edge's wedge is levered at** — the one home
//! of the `reach` of the dihedral between an edge's two faces, which
//! every reading levered at it is decided against through one door
//! ([`geom_brep::decide_at_reach`]).
//! The embedding question does not lever at it: it reads each face's
//! run from what a pair shares, measured across it
//! ([`WedgeReach::run_from_edge`], [`WedgeReach::run_from_vertex`]),
//! which tier 3 keeps beside its verdict ([`crate::Tier3Facts`]).
//!
//! A dihedral is how far the two faces separate as they leave the edge,
//! so it is levered at how far they run (D4 ¶1's face extent) and how
//! they curve (the fold's curvature arms, [`geom_brep::folded_lever_arm`]),
//! not at how long the edge is: an edge's own extent reads a short arc
//! between large faces at dihedral δ as a wedge of δ², where the faces
//! open one of δ. The reach is the farther face's, and what is levered
//! at it is a sign, a pairing and the second order. **The edge's class
//! is not**: the faces part only as far as the narrower one goes, so the
//! class reads the narrower face's run from the edge
//! ([`geom_brep::ReadAcross`], [`EdgeReach`]), at each station the
//! farther of the face's stations' distance from the edge's carrier
//! ([`WedgeReach::runs_from_edge`]) and its run straight across the edge
//! there ([`crate::section_run`]). An edge a door is about to write
//! is read so from the stored edge it stands for
//! ([`edge_wedge_reach_over`]); one whose faces are not there yet, or not
//! finished ([`EdgeReach::written`]), has neither, and reads its class at
//! the reach.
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
//! It is measured from the edge's middle, so a face's run ALONG the edge
//! counts in it. On a curved edge the middle is off the tangent line at
//! the stations the normals are read at
//! (`work/lever/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`).

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

use geom::cover::Cover;
use geom::{Curve3, Surface};
use geom_brep::{ExtentBall, ReachBounds, ReadAbove};
use geom_core::{Band, Decide, Lever, Margin, Point3, Sign, Vec3};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::euler::SpecEdge;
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

/// **[`wedge_reach`] of the stored `edge` over a carrier its door is
/// about to write**, between the two faces it bounds: a re-description, an
/// edge a moved face carries with it. The runs across
/// it are read off the faces as the body holds them, from `carrier`.
///
/// # Panics
///
/// As [`edge_wedge_reach`].
#[must_use]
pub fn edge_wedge_reach_over<'a, 'c, T: Decide>(
    body: &'a Body<T>,
    edge: EdgeKey,
    carrier: &'c Curve3<T>,
    interval: (T, T),
    band: Band,
) -> EdgeReach<'a, 'a, 'c, T> {
    wedge_reach(body, edge_faces(body, edge), carrier, interval, band)
        .written(SpecEdge::Moved(edge))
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
    Some(
        EdgeReach::over(
            Reader::Owned(WedgeReach::new(body, band)),
            edge_faces(body, edge),
            curve.carrier(),
            curve.params(),
        )
        .across(edge),
    )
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
}

/// One edge of a face's boundary as the crossing count reads it: its
/// carrier, its span, and how many times the face uses it.
pub(crate) type Used<T> = (Curve3<T>, (T, T), usize);

/// A face's boundary stations.
struct Stations<T: Decide> {
    of: geom_brep::BoundaryStations<T>,
    /// Whether every edge of the boundary carries a certified curve: a
    /// boundary not known whole bounds no run ([`EdgeReach::bounds`]).
    whole: bool,
    /// The edges still on a construction's chord
    /// ([`geom_brep::EdgeDescription::Scaffold`]).
    scaffolds: Vec<EdgeKey>,
    /// The boundary cut in pieces ([`Rim`]), on the first run asked at a
    /// station.
    rim: OnceCell<Option<crate::section_run::Rim<T>>>,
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

    /// **How far `face` runs from the edge on `carrier`**, measured
    /// across it and from below, as its boundary stations read it
    /// ([`geom_brep::BoundaryStations::run_from_edge`]). `span` is
    /// unread: the run is from the carrier whole, and a caller wanting a
    /// run from an arc of it does not get one here. **A face that
    /// spans the closed curve the edge lies on** (a disc on its rim, a
    /// cap, a tilted cut) has every station on that curve and reads a
    /// rounding here: the embedding question raises that run, where it
    /// reads it (`injective::Facts::of`, by [`spanned`]), and that is
    /// the one place the raise is made
    /// (`work/embed/a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3.md`).
    /// The extent the embedding question levers a pair's parting at is
    /// the lesser of the two faces' runs. Not the reach above, which is
    /// the farther face's, from the edge's middle.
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

    /// **How far `face` runs from `vertex`**, from below
    /// ([`geom_brep::BoundaryStations::run_from_vertex`]).
    ///
    /// # Panics
    ///
    /// As [`wedge_reach`].
    #[must_use]
    pub fn run_from_vertex(&self, face: FaceKey, vertex: Point3<T>) -> geom_core::Lever<T> {
        self.face_stations(face).of.run_from_vertex(vertex)
    }

    /// `face`'s boundary stations: each certified edge of its loops
    /// once, and each lone vertex. Collected on first ask.
    fn face_stations(&self, face: FaceKey) -> Rc<Stations<T>> {
        if let Some(stations) = self.stations.borrow().get(face) {
            return Rc::clone(stations);
        }
        let body = self.body;
        let view = body.proven_face(face);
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
            whole: edges.values().all(|(edge, _)| edge.certified().is_some()),
            scaffolds: edges
                .iter()
                .filter(|(_, (edge, _))| {
                    edge.certified()
                        .is_some_and(|curve| curve.description().is_scaffold())
                })
                .map(|(&key, _)| key)
                .collect(),
            of: geom_brep::BoundaryStations::of_boundary(
                edges.values().filter_map(|&(edge, _)| {
                    let curve = edge.certified()?;
                    Some((curve.carrier(), curve.params()))
                }),
                lone,
            ),
            rim: OnceCell::new(),
        });
        self.stations
            .borrow_mut()
            .insert(face, Rc::clone(&stations));
        stations
    }

    /// **How far `face` runs straight across an edge of its own**, as
    /// `run` reads it off the face's boundary ([`crate::section_run::Rim`]),
    /// from below; zero where that is not read.
    fn run_across(
        &self,
        face: FaceKey,
        run: impl FnOnce(&crate::section_run::Rim<T>) -> Option<Lever<T>>,
    ) -> Lever<T> {
        let stations = self.face_stations(face);
        let rim = stations
            .rim
            .get_or_init(|| crate::section_run::Rim::of(self.body, face));
        rim.as_ref()
            .and_then(run)
            .unwrap_or_else(|| geom_brep::face_run_lever(T::zero()))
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
        Some(
            self.reach(edge_faces(self.body, edge), curve.carrier(), curve.params())
                .across(edge),
        )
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
                    // cover-reader: refuses — the cover is the reach's bound from above (geom_brep::ReachBounds), read where the bound from below reads a Zero, and for a turn's reach wherever a joint on the singular set asks for it; the door reads it only on a Zero, and a reading's sign does not move with its lever, so a looser cover turns that Zero into a definite sign at the bound from above, a straddle the door refuses, never a different granted sign
                    crate::cover::face_cover(self.body, face, self.band)
                } else {
                    // cover-reader: refuses — the cover is the reach's bound from above (geom_brep::ReachBounds), read where the bound from below reads a Zero, and for a turn's reach wherever a joint on the singular set asks for it; the door reads it only on a Zero, and a reading's sign does not move with its lever, so a looser cover turns that Zero into a definite sign at the bound from above, a straddle the door refuses, never a different granted sign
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
    // cover-reader: refuses — a face's cover read as its reach's bound from above (geom_brep::ReachBounds) is kept only where it holds the face's stored vertices, which the reach's bound from below is read off: a plane face's cover holds them by construction and a miss panics; a surface's cover that misses one bounds nothing from above, and the door then refuses a Zero; a looser cover keeps a bound the true face reads farther than, a farther bound from above, which turns a Zero into a straddle the door refuses, never a different granted sign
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
    across: Across<T>,
    runs: OnceCell<[Lever<T>; 2]>,
    run_above: OnceCell<Option<Lever<T>>>,
}

/// **What an [`EdgeReach`] knows of its edge on its faces' boundaries**,
/// and so which runs across it are read ([`geom_brep::ReadAcross`]).
#[derive(Clone, Copy, Debug)]
enum Across<T> {
    /// The faces the edge will bound are not there yet: no run is read,
    /// and the reach is its own.
    Unread,
    /// The line of an edge that divides a face or lies in one, on no
    /// boundary: each face's run from the carrier alone.
    Beside,
    /// A stored edge, read at its own stations.
    Edge(EdgeKey),
    /// A piece of a stored edge: its stations read on the whole edge, which
    /// the faces' boundaries hold.
    PieceOf(EdgeKey),
    /// The edge about to be stored on the reach's carrier and interval in
    /// place of these two, which its faces' boundaries still hold.
    Joined([EdgeKey; 2]),
    /// The vertex two stored edges run through as one, each with its
    /// parameter there: the run is the one at the vertex.
    Through([(EdgeKey, T); 2]),
    /// A stored edge, read at one of its ends: the run is the one at its
    /// middle. The faces' other edges meet the plane across the edge at
    /// the end itself, so no run across it is read there.
    EndOf(EdgeKey),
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
            across: Across::Unread,
            runs: OnceCell::new(),
            run_above: OnceCell::new(),
        }
    }

    /// The reach of the stored edge `edge`, whose faces' boundaries hold
    /// it: the narrower face's run across it is read where a class is
    /// ([`geom_brep::ReachBounds::with_across`]).
    pub(crate) fn across(self, edge: EdgeKey) -> Self {
        Self {
            across: Across::Edge(edge),
            ..self
        }
    }

    /// The reach of the edge a door is about to write, whose faces are the
    /// ones the door leaves.
    ///
    /// The narrower face's run is read where both faces are there to run.
    /// They are not for a minted edge, nor where
    ///
    /// - one face is on both sides: the edge ends that face nowhere;
    /// - the edge moves off the carrier it holds and a face's other edges
    ///   are scaffolds: a construction places them one at a time, so what
    ///   bounds the face is not its boundary yet;
    /// - a face is a sliver ([`crate::boolean::sliver_halves`]): it has no
    ///   width at all, and the op merges it away.
    ///
    /// There the reach is the plain one, and tier 3 reads the edge at the
    /// faces it comes to rest on.
    pub(crate) fn written(self, written: SpecEdge) -> Self {
        let own = match written {
            SpecEdge::Minted => return self,
            SpecEdge::Stored(edge) | SpecEdge::Moved(edge) | SpecEdge::Piece(edge) => [edge, edge],
            SpecEdge::Merged { edge, gone } => [edge, gone],
        };
        let unfinished = |face: FaceKey| {
            let scaffolds = &self.reader.face_stations(face).scaffolds;
            (matches!(written, SpecEdge::Moved(_)) && scaffolds.iter().any(|&edge| edge != own[0]))
                || crate::boolean::sliver_halves(self.reader.body, face).is_some()
        };
        if self.faces[0] == self.faces[1] || self.faces.into_iter().any(unfinished) {
            return self;
        }
        Self {
            across: match written {
                SpecEdge::Merged { .. } => Across::Joined(own),
                SpecEdge::Piece(edge) => Across::PieceOf(edge),
                _ => Across::Edge(own[0]),
            },
            ..self
        }
    }

    /// The reach of an edge on no boundary of its faces, which are
    /// finished: the line of a chord dividing one, or of an edge lying in
    /// one. Each face's run is read from the carrier.
    pub(crate) fn beside(self) -> Self {
        Self {
            across: Across::Beside,
            ..self
        }
    }

    /// The reach read at an end of its edge: the run across the edge is
    /// the one at its middle.
    pub(crate) fn at_an_end(self) -> Self {
        let across = match self.across {
            Across::Edge(edge) => Across::EndOf(edge),
            other => other,
        };
        Self { across, ..self }
    }

    /// The reach read at the vertex that `at`, this edge and another, run
    /// through as one, each with its parameter there.
    pub(crate) fn through(self, at: [(EdgeKey, T); 2]) -> Self {
        Self {
            across: Across::Through(at),
            ..self
        }
    }

    /// Whether the runs across the edge are read: it names what its faces'
    /// boundaries hold of it, and both boundaries are known whole.
    fn reads_across(&self) -> bool {
        !matches!(self.across, Across::Unread)
            && self
                .faces
                .iter()
                .all(|&face| self.reader.face_stations(face).whole)
    }

    /// Each face's run from the edge's carrier
    /// ([`WedgeReach::runs_from_edge`]), read once.
    pub(crate) fn runs(&self) -> [Lever<T>; 2] {
        *self.runs.get_or_init(|| {
            self.reader
                .runs_from_edge(self.faces, self.carrier, self.interval)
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
        if self.reads_across() {
            reach.with_across(self)
        } else {
            reach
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
            // cover-reader: refuses — the cover is the reach's bound from above (geom_brep::ReachBounds), read where the bound from below reads a Zero, and for a turn's reach wherever a joint on the singular set asks for it; the door reads it only on a Zero, and a reading's sign does not move with its lever, so a looser cover turns that Zero into a definite sign at the bound from above, a straddle the door refuses, never a different granted sign
            let own =
                crate::cover::edge_cover_over(carrier, geom::cover::ParamWindow::new(t0, t1), ends)
                    .ok()?;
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

impl<T: geom_brep::ScalarLanes> geom_brep::ReadAcross<T> for EdgeReach<'_, '_, '_, T> {
    fn run(&self) -> Lever<T> {
        let [a, b] = self.runs();
        a.min(b)
    }

    fn run_at(&self, station: &geom_brep::Station<T>) -> Lever<T> {
        let [a, b] = self.runs_at(station);
        a.min(b)
    }

    /// The lesser of the two faces' runs bounded by their covers: the
    /// farthest any point of the face's section across the edge stands
    /// from the station it is at, at every station.
    fn above(&self) -> Option<Lever<T>> {
        *self
            .run_above
            .get_or_init(|| lesser(self.faces.map(|face| self.run_above_of(face))))
    }
}

/// The lesser of two faces' bounds from above, or the one there is.
fn lesser<T: Decide>([a, b]: [Option<Lever<T>>; 2]) -> Option<Lever<T>> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

impl<T: geom_brep::ScalarLanes> EdgeReach<'_, '_, '_, T> {
    /// Each face's run from below at `station`, the faces in the reach's
    /// order.
    fn runs_at(&self, station: &geom_brep::Station<T>) -> [Lever<T>; 2] {
        let read = |rim: &crate::section_run::Rim<T>| match self.across {
            Across::Unread | Across::Beside => None,
            Across::Edge(edge) => {
                rim.run_across_joined(&[edge], (self.carrier, self.interval), station)
            }
            Across::PieceOf(edge) => rim.run_across(edge, station),
            Across::Through(at) => rim.run_across_through(at),
            Across::Joined(edges) => {
                rim.run_across_joined(&edges, (self.carrier, self.interval), station)
            }
            Across::EndOf(edge) => {
                let (t0, t1) = self.interval;
                let middle = geom_brep::Station::on(self.carrier, geom::mid_param(t0, t1));
                rim.run_across(edge, &middle)
            }
        };
        let runs = self.runs();
        if matches!(self.across, Across::Unread | Across::Beside) {
            return runs;
        }
        [0, 1].map(|k| runs[k].max(self.reader.run_across(self.faces[k], read)))
    }

    /// `face`'s run from above, at every station ([`crate::cover::section_above`]).
    fn run_above_of(&self, face: FaceKey) -> Option<Lever<T>> {
        let read = self.reader.face(face);
        let cover = self.reader.cover(&read, face)?;
        // cover-reader: refuses — the covers bound the parting's run from above (geom_brep::ReachBounds::run_above), read only where the parting reads Zero from below: a looser cover turns that Zero into a straddle the door refuses, never into a different granted sign
        crate::cover::section_above(cover, self.carrier, self.interval)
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
            return ReachBounds::below_only(below);
        }
        let reach = ReachBounds::lazy(below, self);
        if self.0.reads_across() && self.1.reads_across() && self.in_order([(), ()]).is_some() {
            reach.with_across(self)
        } else {
            reach
        }
    }

    /// `second`, read of the second edge's faces, in the order of the
    /// first edge's; `None` where the two edges lie between other faces.
    fn in_order<X>(&self, second: [X; 2]) -> Option<[X; 2]> {
        let ([a, b], faces) = (self.0.faces, self.1.faces);
        let [x, y] = second;
        if faces == [a, b] {
            Some([x, y])
        } else if faces == [b, a] {
            Some([y, x])
        } else {
            None
        }
    }

    /// The lesser of the two faces' runs, each the greater of its two.
    fn narrower(&self, first: [Lever<T>; 2], second: [Lever<T>; 2]) -> Lever<T> {
        let Some([a, b]) = self.in_order(second) else {
            unreachable!("a run across two edges is read where both lie between one pair of faces")
        };
        first[0].max(a).min(first[1].max(b))
    }
}

/// **Two edges of one joined edge**: a face's run from it is no less than
/// its run from either piece, and no more than the farther of the two
/// bounds from above.
impl<T: geom_brep::ScalarLanes> geom_brep::ReadAcross<T>
    for Farther<'_, '_, '_, '_, '_, '_, '_, T>
{
    fn run(&self) -> Lever<T> {
        self.narrower(self.0.runs(), self.1.runs())
    }

    fn run_at(&self, station: &geom_brep::Station<T>) -> Lever<T> {
        self.narrower(self.0.runs_at(station), self.1.runs_at(station))
    }

    fn above(&self) -> Option<Lever<T>> {
        let [a, b] = self.0.faces.map(|face| self.0.run_above_of(face));
        let [c, d] = self.in_order(self.1.faces.map(|face| self.1.run_above_of(face)))?;
        let farther = |x: Option<Lever<T>>, y: Option<Lever<T>>| Some(x?.max(y?));
        lesser([farther(a, c), farther(b, d)])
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
mod rim_fuzz;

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
            geom_brep::FaceSense::ALONG,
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
    /// is refused**, through the public door (`crate::edge_wedge`). A cylinder sheet
    /// 0.01 high spans the whole turn but 0.01, so its vertices stand
    /// within about 0.011 of its ruling at `u = 0`, while its arcs bulge a
    /// diameter away, its curvature arm 1. Its other side is described as
    /// the plane through that ruling turned `θ` off the cylinder's
    /// tangent plane, `θ = 30ε`. The two part by `sin²θ/2`, zero over any
    /// reach, and `sin θ` at the cylinder's arm is past the band: neither a
    /// tangency's description nor a corner's holds, and the wedge is
    /// refused as the sliver it is. A reading of `sin θ` at the vertices' reach would serve it
    /// as smooth. The body is not valid:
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
            reach.bounds().above(band()).unwrap().length(),
        );
        assert!(
            theta * below < band().zero() && theta * above > band().escalate(),
            "the fixture: {theta} at {below} is in band and at {above} past it"
        );
        match crate::edge_wedge(&body, ruling, band()) {
            Some(geom_brep::WedgeVerdict::InBand(refusal)) => assert_eq!(
                refusal.diag().predicate,
                Some("dihedral_wedge_straddle"),
                "refused as a sliver"
            ),
            other => panic!("a straddle of the band, got {other:?}"),
        }
    }

    /// **A face its rim's edges close about runs from an end of one what it
    /// runs from the middle**, bounded from below: a sphere cap and its lid, on a rim of two
    /// half circles, whose shared vertex the other half leaves from. Read
    /// there, neither face runs at all.
    #[test]
    fn a_disc_on_a_rim_of_two_arcs_runs_its_width_at_their_vertex() {
        let (cap, face) = crate::test_support_fixtures::sphere_cap(-0.5, Tol::witness());
        for (edge, _) in cap.edges() {
            let curve = cap.proven_edge(edge).certified().unwrap();
            let end = geom_brep::Station::on(curve.carrier(), curve.params().0);
            let reach = super::edge_wedge_reach(&cap, edge, band()).unwrap();
            let there = reach.runs_at(&end).map(|run| run.length());
            assert!(there.iter().all(|run| *run < 1e-9), "{there:?}");
            let read = reach.at_an_end();
            let runs = read.runs_at(&end).map(|run| run.length());
            let across = 3.0_f64.sqrt();
            assert!(
                runs.iter()
                    .all(|run| *run <= across && *run > 0.99 * across),
                "{face:?}'s rim is {across} across: {runs:?}"
            );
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
                let at = format!("ε {eps:e}, offset {s:e} (row {exp})");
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
        let face = body
            .mvfs(Point3::origin(), geom_brep::FaceSense::ALONG)
            .unwrap()
            .face;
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
        let face = body
            .mvfs(Point3::origin(), geom_brep::FaceSense::ALONG)
            .unwrap()
            .face;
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
            let code = test_utils::source::code_only(src);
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
