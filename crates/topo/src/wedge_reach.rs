//! **The faces' extent an edge's wedge is levered at** — the one home
//! of the `reach` of the dihedral between an edge's two faces. Tier 3's
//! check 4, certification of an `Intersection` or `TangentIntersection`,
//! and the must-carry rule wherever a door decides what a join stores
//! pass it to [`geom_brep::folded_lever_arm`]. The embedding question
//! (`crate::injective`'s `arm_of`) levers at it alone, with no fold
//! (`work/embed/the-departure-is-levered-at-the-reach-alone-where-check-4-folds-the-faces-curvature-arms.md`).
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
//! **The reach is known from both sides** ([`geom_brep::ReachBounds`]),
//! each read from the carrier's middle, and every reading levered at it
//! is decided against both through one door ([`geom_brep::decide_at_reach`];
//! `crates/geom-core/README.md`, "Float rounding", the lever bullet). From below: the faces' boundary vertices and the
//! edge's own ends ([`reach_over`], the reach's one recipe), each a
//! point of the region, so a short arc of a large circle reads the
//! arc's ends and not the circle, and a lune of a large sphere its own
//! extent, not the sphere's diameter. From above: the faces' covers
//! ([`crate::cover::face_cover`]), which hold what bulges past the
//! boundary (a curved edge's bulge, a sphere's far side), and the
//! edge's own cover over its span, for a door minting it into a face it
//! does not bound yet. The two are read apart: the points are not maxed into
//! the bound from above, nor the covers into the bound from below. The
//! bound from above is read on first ask, once per face, and nothing
//! bounds the reach from above where a face has no cover, where a cover
//! reads short of the faces' own points ([`geom_brep::checked_above`]),
//! or where the door's faces are not yet on their own surface or
//! boundary ([`WedgeReach::unfinished`], a face whose surface slot is
//! pending): there a definite sign stands and a Zero is refused. The reach is measured from the
//! edge's middle, so a face's run ALONG the edge counts as lever,
//! though two faces separate only with distance from the edge
//! (`work/honeone/the-wedge-reach-counts-a-faces-run-along-its-edge.md`).
//! The embedding question levers at the bound from below alone
//! (`crate::injective`'s `arm_of` proves a definite sign), with no fold.
//! A face's vertices and cover do not depend on the edge being read, so
//! [`WedgeReach`] reads them once per face and a pass over many edges
//! (tier 3) reads each face once; the vertices are points, not the
//! trigonometric forms a curved edge's interior point would be, which
//! the symbolic tier pays for at every margin the lever enters.

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

use geom::Curve3;
use geom::cover::Cover;
use geom_brep::{ExtentBall, ReachBounds, ReadAbove};
use geom_core::{Band, Decide, Point3};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::cover::FaceCovered;
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::live::BoundaryMember;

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
}

/// What a face contributes to every wedge it bounds: its boundary's
/// vertices, points of the face, and its cover, which holds it, read on
/// first ask.
struct FaceRead<T: geom_core::Real> {
    points: Vec<Point3<T>>,
    cover: OnceCell<FaceCovered<T>>,
}

impl<'a, T: Decide> WedgeReach<'a, T> {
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

    /// `face`'s cover, read on first ask.
    fn cover<'r>(&self, read: &'r FaceRead<T>, face: FaceKey) -> &'r FaceCovered<T> {
        read.cover.get_or_init(|| {
            if self.lifts {
                crate::cover::face_cover(self.body, face, self.band)
            } else {
                crate::cover::face_cover_unlifted(self.body, face, self.band)
            }
        })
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

    /// The reach, bounded from below and, unless the reader's faces are
    /// unfinished or a face's surface slot is pending, from above on
    /// first ask: what every reading levered
    /// at it is decided through ([`geom_brep::decide_at_reach`]).
    #[must_use]
    pub fn bounds(&self) -> ReachBounds<'_, T> {
        if self.unbounded() {
            ReachBounds::below_only(self.below)
        } else {
            ReachBounds::lazy(self.below, self)
        }
    }

    /// Whether nothing bounds the reach from above: the reader's faces
    /// are unfinished, or a face's surface slot is pending.
    fn unbounded(&self) -> bool {
        let body = self.reader.body;
        let pending = |face| body.face(face).is_some_and(|f| f.slot().is_pending());
        self.reader.unfinished || self.faces.into_iter().any(pending)
    }
}

impl<T: Decide> ReadAbove<T> for EdgeReach<'_, '_, '_, T> {
    /// The farthest of the faces' covers and the edge's own cover over
    /// its span, from the carrier's middle; nothing folded in. A face
    /// with no cover reads none, and neither does a cover read short of
    /// the faces' own points ([`geom_brep::checked_above`]): nothing
    /// bounds the reach from above.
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
                let cover = self.reader.cover(&read, face).as_ref().ok()?;
                above = above.max(far(cover));
            }
            geom_brep::checked_above(self.below, above, self.reader.band)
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

impl<T: Decide> Farther<'_, '_, '_, '_, '_, '_, '_, T> {
    /// The farther reach ([`EdgeReach::bounds`]).
    #[must_use]
    pub(crate) fn bounds(&self) -> ReachBounds<'_, T> {
        let below = self.0.below.max(self.1.below);
        if self.0.unbounded() || self.1.unbounded() {
            ReachBounds::below_only(below)
        } else {
            ReachBounds::lazy(below, self)
        }
    }
}

impl<T: Decide> ReadAbove<T> for Farther<'_, '_, '_, '_, '_, '_, '_, T> {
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

#[cfg(test)]
mod tests {
    use geom_core::{Band, Tol};

    use crate::body::Body;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **A face whose surface slot is pending bounds no reach from
    /// above**: the reach of every edge of an all-pending prism is its
    /// points' alone, and no cover is read.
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
                reach.bounds().above().is_none(),
                "{edge:?}: a pending face's edge reads a bound from above"
            );
        }
        assert!(read > 0, "the fixture has certified edges");
    }

    /// **A cover read short of its face's own points is no bound, and is
    /// counted**: a cylinder wall restated at a thousandth of its radius
    /// under its unchanged boundary, the state a door leaves a face in
    /// before its boundary moves. Folding the points into the bound from
    /// above would hide it.
    #[test]
    fn a_cover_short_of_its_faces_points_bounds_nothing_and_is_counted() {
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
        let edge = body
            .proven_face(face)
            .half_edges()
            .into_iter()
            .map(|he| body.half_edges[he].edge)
            .find(|&e| super::edge_wedge_reach(&body, e, band()).is_some())
            .expect("the sheet has a certified edge");
        // The sheet's other side is pending: describe it as the wall, so
        // the edge's reach is bounded from above at rest.
        let other = crate::edge_faces(&body, edge)
            .into_iter()
            .find(|&f| f != face)
            .expect("an edge between two faces");
        let wall = body.resolve_surface(cyl).expect("the wall is described");
        let slot = body.faces[other].surface;
        assert!(
            body.describe_slot_for_tests(slot, wall),
            "the other side's slot is live"
        );
        let before = geom_brep::inverted_reaches();
        {
            let reach = super::edge_wedge_reach(&body, edge, band()).unwrap();
            assert!(
                reach.bounds().above().is_some(),
                "the wall's cover holds its points"
            );
        }
        assert_eq!(
            geom_brep::inverted_reaches(),
            before,
            "nothing inverted at rest"
        );
        for key in [cyl, slot] {
            if let Some(geom::Surface::Cylinder { radius, .. }) = body.surface_mut(key) {
                *radius *= 1e-3;
            }
        }
        let reach = super::edge_wedge_reach(&body, edge, band()).unwrap();
        assert!(
            reach.bounds().above().is_none(),
            "a cover short of the points bounds nothing from above"
        );
        assert_eq!(
            geom_brep::inverted_reaches(),
            before + 1,
            "and it is counted"
        );
    }

    /// **The doors whose faces are not on their own surface or boundary
    /// say so** (module docs): a rebased run, a surface set before its
    /// boundary moves, and the graft's working face read their reaches
    /// unfinished. The fourth, an edge certified onto a face whose slot is
    /// pending, is read off the slot ([`a_pending_face_bounds_no_reach_from_above`]).
    #[test]
    fn the_unfinished_doors_read_their_reaches_unfinished() {
        for (file, src, function, needle) in [
            (
                "euler.rs",
                include_str!("euler.rs"),
                "fn certify_rebased_run",
                "wedge_reach_unfinished(",
            ),
            (
                "attach.rs",
                include_str!("attach.rs"),
                "fn set_face_surfaces_certifying",
                "WedgeReach::unfinished(",
            ),
            (
                "boolean/combine.rs",
                include_str!("boolean/combine.rs"),
                "fn graft_solids_impl",
                "wedge_reach_unfinished(",
            ),
        ] {
            let start = src
                .find(function)
                .unwrap_or_else(|| panic!("{file}: {function} is gone"));
            let body = &src[start..];
            let end = body[1..].find("\nfn ").map_or(body.len(), |i| i + 1);
            let end = end.min(
                body[1..]
                    .find("\n    pub(crate) fn ")
                    .map_or(body.len(), |i| i + 1),
            );
            assert!(
                body[..end].contains(needle),
                "{file}: {function} reads its reach as a finished face's"
            );
        }
    }
}
