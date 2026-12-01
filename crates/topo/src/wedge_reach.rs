//! **The faces' extent an edge's wedge is levered at** — the one home
//! of the `reach` of the dihedral between an edge's two faces, which
//! every reading levered at it is decided against through one door
//! ([`geom_brep::decide_at_reach`]).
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
//! cover holds them by construction, and a miss there panics), or where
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
use geom_core::{Band, Decide, Point3};
use slotmap::SecondaryMap;

use crate::body::Body;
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
    cover: OnceCell<Option<Cover<T>>>,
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

    /// `face`'s cover, read on first ask, once per reader, with the
    /// question whether it holds the face's stored points asked once
    /// beside it. A plane face's cover is the convex hull of its
    /// boundary's edge covers, each hulled with its stored ends
    /// ([`crate::cover::face_cover`]: a plane bounds no region whole), so
    /// it holds every stored vertex by its construction, and one it
    /// definitely does not hold is the cover's own bug: a panic, naming
    /// the face. Every other kind is met with its surface's cover (a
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
/// its construction.
fn held<T: Decide>(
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
         hulled with its stored ends, does not hold a stored vertex of the face",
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

    /// The bound from below ([`reach_over`]): the farthest of the stored
    /// points the reach is read off.
    #[must_use]
    pub fn below(&self) -> geom_core::Lever<T> {
        self.below
    }

    /// The bound from above, read now under the reader's band
    /// ([`ReachBounds::above`]).
    pub(crate) fn above_now(&self) -> Option<geom_core::Lever<T>> {
        self.bounds().above(self.reader.band)
    }

    /// Whether nothing bounds the reach from above: the reader's faces
    /// are unfinished.
    fn unbounded(&self) -> bool {
        self.reader.unfinished
    }
}

impl<T: Decide> ReadAbove<T> for EdgeReach<'_, '_, '_, T> {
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
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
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
        for key in [cyl, slot] {
            if let Some(geom::Surface::Cylinder { radius, .. }) = body.surface_mut(key) {
                *radius *= 1e-3;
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
            *radius *= 1e-3;
        }
        let read = super::WedgeReach::new(&cap, band());
        let points = read.face(face);
        assert!(
            read.cover(&points, face).is_none(),
            "a sphere its vertices are off holds none of them"
        );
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
            radius: 1.0,
        };
        let cover = sphere.cover().unwrap();
        let on = [Point3::new(1.0, 0.0, 0.0)];
        let off = [Point3::new(3.0, 0.0, 0.0)];
        assert!(super::held(face, Some(&sphere), cover.clone(), &on, band()).is_some());
        assert!(super::held(face, Some(&sphere), cover, &off, band()).is_none());
    }

    /// **The doors whose faces are not on their own surface or boundary
    /// say so** (module docs): a rebased run, a surface set before its
    /// boundary moves, and the graft's working face read their reaches
    /// unfinished. The fourth, an edge certified onto a face whose slot is
    /// pending, reads no cover of the slot
    /// ([`a_pending_face_bounds_no_reach_from_above`]).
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
