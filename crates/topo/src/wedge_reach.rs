//! **The faces' extent an edge's wedge is levered at** — the one home
//! of the `reach` of the dihedral between an edge's two faces. Tier 3's
//! check 4, certification of an `Intersection` or `TangentIntersection`,
//! and the must-carry rule wherever a door decides what a join stores
//! pass it to [`geom_brep::folded_lever_arm`]. The embedding question
//! does not lever at it: it reads each face's run from what a pair
//! shares, measured across it ([`WedgeReach::run_from_edge`],
//! [`WedgeReach::run_from_vertex`]), which tier 3 keeps beside its
//! verdict ([`crate::Tier3Facts`]).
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
use crate::entity::{EdgeKey, EntityId, FaceKey};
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
}

/// One edge of a face's boundary as the crossing count reads it: its
/// carrier, its span, and how many times the face uses it.
pub(crate) type Used<T> = (Curve3<T>, (T, T), usize);

/// A face's boundary stations.
struct Stations<T: Decide> {
    of: geom_brep::BoundaryStations<T>,
}

impl<'a, T: Decide> WedgeReach<'a, T> {
    /// A reader of `body`'s wedges, nothing collected yet.
    #[must_use]
    pub fn new(body: &'a Body<T>) -> Self {
        Self {
            body,
            points: RefCell::new(SecondaryMap::new()),
            stations: RefCell::new(SecondaryMap::new()),
        }
    }

    /// **How far `face` runs from the edge on `carrier` over `span`**,
    /// measured across it and from below, as its boundary stations read
    /// it ([`geom_brep::BoundaryStations::run_from_edge`]). **A face that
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
    /// edge's locus built once for both.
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
mod rv_probe {
    //! REVIEW PROBE: the crossing count on `RimPieces` against the
    //! function it replaced, on random rims and lines, both scalars.
    use super::*;
    use geom_core::{Interval, Real};

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
        }
        fn in_(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * self.next()
        }
    }

    fn rim(r: &mut Lcg) -> Vec<Used<f64>> {
        use core::f64::consts::TAU;
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let n = 1 + (r.next() * 4.0) as usize;
        (0..n)
            .filter_map(|_| {
                let p = Point3::new(r.in_(-2.0, 2.0), r.in_(-2.0, 2.0), r.in_(-2.0, 2.0));
                let axis = if r.next() < 0.5 {
                    Vec3::new(0.0, 0.0, 1.0)
                } else {
                    Vec3::new(r.in_(-1.0, 1.0), r.in_(-1.0, 1.0), r.in_(0.2, 1.0))
                };
                let u = axis.cross(Vec3::new(0.3, -0.8, 0.1));
                let span = match (r.next() * 5.0) as usize {
                    0 => (0.0, TAU),
                    1 => (r.in_(4.0, 6.0), r.in_(6.5, 9.0)),
                    2 => (r.in_(-2.0, -0.1), r.in_(0.1, 2.0)),
                    3 => (r.in_(1.0, 3.0), r.in_(0.0, 1.0)),
                    _ => (0.0, core::f64::consts::PI),
                };
                let uses = 1 + (r.next() * 2.2) as usize;
                let curve = match (r.next() * 4.0) as usize {
                    0 => Curve3::circle(p, axis, r.in_(0.3, 3.0), u),
                    1 => Curve3::ellipse(p, axis, r.in_(0.3, 3.0), r.in_(0.3, 3.0), u, band).ok()?,
                    2 => Curve3::circle(Point3::new(0.0, 0.0, r.in_(-1.0, 1.0)), Vec3::new(0.0, 0.0, 1.0), r.in_(0.3, 3.0), Vec3::new(1.0, 0.0, 0.0)),
                    _ => {
                        let (dir, _) = geom_core::UnitVec3::chord(Vec3::new(r.in_(-1.0, 1.0), r.in_(-1.0, 1.0), r.in_(-1.0, 1.0)));
                        return Some((Curve3::line(p, dir), (0.0, r.in_(0.5, 4.0)), uses));
                    }
                };
                Some((curve, span, uses))
            })
            .collect()
    }

    #[test]
    fn rv_probe_random_rims_count_as_the_old_function_did() {
        let mut r = Lcg(0xc0de_5eed);
        let (mut some_true, mut some_false, mut none, mut total) = (0, 0, 0, 0);
        for trial in 0..400 {
            let edges = rim(&mut r);
            let (dir, _) = if trial % 3 == 0 {
                geom_core::UnitVec3::chord(Vec3::new(0.0, 0.0, 1.0))
            } else {
                geom_core::UnitVec3::chord(Vec3::new(r.in_(-1.0, 1.0), r.in_(-1.0, 1.0), r.in_(0.1, 1.0)))
            };
            let origin = if trial % 3 == 0 {
                Point3::new(0.0, 0.0, 0.0)
            } else {
                Point3::new(r.in_(-1.0, 1.0), r.in_(-1.0, 1.0), r.in_(-1.0, 1.0))
            };
            let line = geom::Line { origin, dir };
            for off in [world_off::<f64>(), Vec3::new(1.0, 0.0, 0.0), Vec3::new(r.in_(-1.0, 1.0), r.in_(-1.0, 1.0), r.in_(-1.0, 1.0))] {
                let new = RimPieces::of(&edges).crossings(&line, off);
                let old = old_crossings(&edges, &line, off);
                assert_eq!(new, old, "f64 trial {trial}: {edges:?} {line:?} {off:?}");
                match new {
                    Some(true) => some_true += 1,
                    Some(false) => some_false += 1,
                    None => none += 1,
                }
                total += 1;
            }
            if trial % 4 == 0 {
                let lift = Interval::from_f64;
                let edges: Vec<Used<Interval>> = edges
                    .iter()
                    .map(|(c, (a, b), u)| (c.map_scalar(lift), (lift(*a), lift(*b)), *u))
                    .collect();
                let line = geom::Line {
                    origin: origin.map(lift),
                    dir: geom_core::UnitVec3::chord(line.dir.get().map(lift)).0,
                };
                let off = world_off::<Interval>();
                let rim = RimPieces::of(&edges);
                // Asked twice of one rim: the pieces are cut once.
                let new = rim.crossings(&line, off);
                assert_eq!(new, old_crossings(&edges, &line, off), "Interval trial {trial}");
                assert_eq!(rim.crossings(&line, off), new, "Interval trial {trial}, asked again");
            }
        }
        println!("[rv] counts compared {total}: odd {some_true}, even {some_false}, no count {none}");
        assert!(some_true > 5 && some_false > 5 && none > 5);
    }

    /// The crossing count as it stood at 330642ad20, unchanged.
    fn old_crossings<T: Decide>(
        edges: &[Used<T>],
        line: &geom::Line<T>,
        off: Vec3<T>,
    ) -> Option<bool> {
        let dir = line.dir.get();
        let normal = dir.cross(off);
        let toward = normal.cross(dir);
        let height = |n: Vec3<T>, p: Point3<T>| n.dot(p - line.origin);
        let floor = |n: Vec3<T>| n.dot(line.origin - Point3::origin());
        let mut odd = false;
        for e in edges {
            let (carrier, span, uses) = e;
            if uses % 2 == 0 {
                continue;
            }
            for ((t0, t1), cover) in geom_brep::span_pieces(carrier, *span) {
                let cover = cover?;
                let side_of = |n: Vec3<T>| {
                    let (lo, hi) = cover.range_along(n);
                    match (enclosure_side(lo - floor(n)), enclosure_side(hi - floor(n))) {
                        (Some(Sign::Positive), _) => Some(Sign::Positive),
                        (_, Some(Sign::Negative)) => Some(Sign::Negative),
                        _ => None,
                    }
                };
                if side_of(normal).is_some() {
                    continue;
                }
                if side_of(toward)? == Sign::Positive {
                    let a = enclosure_side(height(normal, carrier.eval(t0)))?;
                    let b = enclosure_side(height(normal, carrier.eval(t1)))?;
                    odd ^= a != b;
                }
            }
        }
        Some(odd)
    }
}
