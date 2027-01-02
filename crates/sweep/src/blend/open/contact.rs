//! **The band at a line contact** — one band per void crescent of a
//! contact the battery lowered ([`crate::blend::contact`]), carved across
//! the two pieces the contact parts and cut off at its plane caps.
//!
//! The walk, per contact, its two crescents read together:
//!
//! 1. Two solids become one: the second side's solid is folded into the
//!    first's ([`topo::construction::Construct::fold_solid_into`]).
//! 2. Per end and side: the rim splits at the touch where the side's end
//!    cell is a rim edge, so the touch is a vertex of each side. Per
//!    crescent, end and side: the cap's rim splits at the foot, where
//!    the support's trimline crosses the cap's plane. The foot is sought
//!    on the rim of every face on the support's stored surface facing the
//!    same way, so a chart seam between the line and the foot does not
//!    decide the build (a seam within the tolerance of a foot refuses
//!    [`crate::blend::ContactUnbuilt::Foot`]).
//! 3. Per crescent and side that stops at both ends: the trimline `mef`
//!    along the ruling between the two feet. The new face is the side
//!    toward the line, the STRIP; the support keeps its key. Which side
//!    that is is read on the cap's cycle, which holds the whole rim: from
//!    the foot, the trimline's run leaves along the rim the way that meets
//!    the touch before the other crescent's foot. A side that runs on past
//!    one end (its piece is longer there, so the band ends on its wall,
//!    across the other piece's cap): from each foot on the rim of the end
//!    it stops at, its trimline runs up the wall to a foot minted where
//!    the band ends (`mev`), and the TRIM across the wall joins the two
//!    (`mef`, the strip the new face): a line across a plane wall, or
//!    the arc of the circle the end's plane cuts from a cylinder between
//!    the feet that passes the touch, past a half turn where the ball is
//!    large against the wall (`ContactPlan::cross`). A seam of a
//!    cylinder wall that runs on, in the strip the band replaces, refuses
//!    [`crate::blend::ContactUnbuilt::Foot`] before any of it is built
//!    (`ContactPlan::seams_off_the_strip`). A second edge on the trim's locus inside the
//!    strip (`mef`) parts off a LENS, which step 4 fuses into the cap the
//!    band ends in. A side that runs on past both ends is cut in step 5.
//! 4. Per end: the two caps become one face, a cross-shell `kfmrh`
//!    fusing the shells where they are two faces ([`fuse`]): the cap whose
//!    touch lies on one of its rings (a bore the other piece rests in)
//!    stays, every ring of the cap that goes is carried across, and the
//!    rims of the cap that goes are restated on the plane of the cap that
//!    stays (its stored plane may be another key). Where one side runs on
//!    past the end, the end has the other side's one cap: the lens a side
//!    that stops at its other end brought is fused into it the same way,
//!    and a side that runs on past both ends has its outline drawn in it
//!    from the feet there instead (`mev` an end arc, `mev` the trim across
//!    the wall, `mef` the other arc back, the sliver the new face). Then
//!    per crescent the
//!    end arc in that face between its two feet, an `mekr` where the feet
//!    stand in two of its loops and an `mef` (its new face the side
//!    toward the line, the SLIVER, the run of the cycle holding a touch
//!    vertex) where they stand in one. A face of the
//!    cap left beside the cap, a loop round the void a self-touching cap
//!    enclosed, becomes the cap's ring ([`fuse`] again).
//! 5. The strips and slivers are one annulus between the two crescents'
//!    bands, flooded from the faces about the touch vertices across every
//!    edge but the trimlines, the trims and the end arcs: every edge
//!    between two of them dies (`kev` a spur, `kef` two faces, `kemr` one
//!    face), and the annulus's ring becomes the second band's face
//!    (`mfkrh`). Where a side runs on past both ends the annulus is one
//!    disc instead: that side's trimlines cut each crescent's band off it
//!    (`mef`), and the rest, the strip of the wall the band replaces, is
//!    fused back into the wall as a ring (`kfmrh`).
//! 6. Each face left beside a band merges, transitively, with every
//!    neighbour on its stored surface facing the same way that is not a
//!    band and that it meets across one edge alone (`kef` of that edge,
//!    the face holding no ring dying first): a support the trimlines or a
//!    seam left in pieces is one face again, and a wall the band notches
//!    from one end, whose two pieces meet across both of its seams, stays
//!    two faces (one face across one of them would have the other for a
//!    seam, which only a wrap edge may be). A record another contact holds on such an edge is
//!    carried onto the merged face.
//!
//! Every new edge's carrier is described in the shared description pass:
//! the trimlines as the band's tangent contact with its support, the end
//! arcs and the trims across a wall as its transverse section by the
//! cap's plane. What the carve made of each
//! source cell is stated in [`ContactCarve`]: a support or a cap divided,
//! its strip or sliver removed; a rim divided at its feet, its middle
//! removed; every edge and vertex on the line removed. An edge another
//! record holds a touch on that step 6 merges across is carried onto the
//! face it merged into, so another contact's record moves with it. The
//! contact's own records lie on removed members alone, and the carry
//! consumes them.

use std::collections::BTreeMap;

use geom::{Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::{Band, Decide, Margin, NonzeroSign, Point3, Real, Sign, Tol, Vec3};
use topo::construction::{
    Construct, FaceSurface, LoopWinding, MefCreated, MefSite, MevSite, Unwound,
};
use topo::{Body, Cell, Contact, EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, VertexKey};

use crate::blend::chain::{ContactEnd, ContactLink, Crescent, Meet};
use crate::blend::naming::BlendNaming;
use crate::blend::surgery::{
    ContactCarrier, Described, SourceFaces, contact_arc_frame, disagrees, halves_of, op,
    open_trimline, point_of, unbuilt_geometry, unresolved,
};
use crate::blend::trihedron::faces_of;
use crate::blend::{BlendDecision, BlendError};

/// **The axis of `face`'s surface where it is a cylinder**, else `None`.
fn cylinder_axis<T: Real>(body: &Body<T>, face: FaceKey) -> Option<Vec3<T>> {
    match body.face_surface(face) {
        Ok(Surface::Cylinder { frame, .. }) => Some(frame.axis()),
        _ => None,
    }
}

/// **`to`'s parameter on `circle` within a half turn past `through`**,
/// the touch's parameter on it: the far end of a wall's trim, which runs
/// from its first foot through the touch and stands less than a half
/// turn past it (`ContactPlan::cross`).
fn turn_on<T: Decide>(circle: &geom::Circle<T>, to: Point3<T>, through: T) -> T {
    geom::Conic::azimuth(circle, to).near(through + T::from_f64(core::f64::consts::FRAC_PI_2))
}

/// **Where a foot lands on a rim**: the parameter of `foot` on the
/// edge, strictly inside its span, or `None`. The surgery hands in the
/// cut-off's own reading (`surgery::split_param_in_span`), so a contact's
/// foot lands by the rule a ruled band's does.
pub(in crate::blend) type FootOnRim<'f, T> =
    &'f dyn Fn(&Body<T>, EdgeKey, Point3<T>) -> Result<Option<T>, BlendError>;

/// **One contact's bands, planned**: its two crescents' links, its ends,
/// and per crescent, end and side the foot, per crescent and end the
/// arc. Read off the source body before any mutation.
pub(in crate::blend) struct ContactPlan<'a, T: Real> {
    contact: Contact,
    /// The band the plan's readings are decided at.
    band: Band,
    links: [&'a ContactLink<T>; 2],
    ends: [ContactEnd<T>; 2],
    /// `[crescent][end][side]`.
    feet: [[[Point3<T>; 2]; 2]; 2],
    /// `[crescent][end]`, run from the side-0 foot to the side-1 foot.
    arcs: [[Curve3<T>; 2]; 2],
}

impl<'a, T: Decide> ContactPlan<'a, T> {
    /// Plan the bands of the contact `links` (its two crescents, in
    /// crescent order) lowered to.
    ///
    /// **Each end arc runs from the side-0 foot to the side-1 foot**, laid
    /// in its cap about the line's direction `τ`, the way the lowering
    /// numbered the crescents. A ball tangent to both supports has its
    /// feet along each support's outward normal from its centre `C`, so
    /// the arc turns from `n_a` to `n_b` about `τ` by the sign of
    /// `(n_a × n_b)·τ`. Writing each normal against `n₀`, side 0's
    /// outward normal at the touch, and the crescent's direction `s`:
    /// `n_a = c_a n₀ + σ_a s`, `n_b = −c_b n₀ + σ_b s` with `c_a, c_b > 0`,
    /// so `n_a × n_b = (c_a σ_b + c_b σ_a) n₀ × s`. That bracket is
    /// positive for every pair the lowering reads: two rods
    /// (`σ_a, σ_b > 0`), a rod on a plane (`σ_b = 0`), and a rod in a bore
    /// (`c_a σ_b + c_b σ_a = sin(φ − ψ)`, `φ > ψ` the feet's angles about
    /// the rod's and the bore's axes, the rod's axis lying between the
    /// bore's and the touch). The first crescent's `s` is `n₀ × τ`, and
    /// `(n₀ × (n₀ × τ))·τ = −1`: its arc turns backward about `τ`, the
    /// second's forward.
    ///
    /// # Errors
    ///
    /// [`BlendError::BodyNotIntact`] where the links are not one
    /// contact's two crescents; [`BlendError::UnsupportedGeometry`] where
    /// a band is not a cylinder or a trimline not a line; the frame mint's
    /// refusal where an end arc's frame is not decided.
    pub(in crate::blend) fn plan(
        links: [&'a ContactLink<T>; 2],
        band: Band,
    ) -> Result<Self, BlendError> {
        let contact = links[0].site.contact;
        let at = links[0].meet().entity();
        if links[1].site.contact != contact
            || links[0].site.crescent != Crescent::First
            || links[1].site.crescent != Crescent::Second
        {
            return Err(disagrees(
                at,
                "a contact's links are its two crescents, in order",
            ));
        }
        let ends = links[0].site.ends;
        let tau = (ends[1].point - ends[0].point).direction_and_length().0;
        let mut feet = [[[Point3::new(T::zero(), T::zero(), T::zero()); 2]; 2]; 2];
        let mut arcs: Vec<[Curve3<T>; 2]> = Vec::with_capacity(2);
        for (c, l) in links.iter().enumerate() {
            let Surface::Cylinder { frame, radius } = l.blend.surface else {
                return Err(unbuilt_geometry(
                    at,
                    "a contact's band is not a cylinder about its line",
                ));
            };
            let trims = [open_trimline(l, l.face_a)?, open_trimline(l, l.face_b)?];
            let mut per_end: Vec<Curve3<T>> = Vec::with_capacity(2);
            for (j, end) in ends.iter().enumerate() {
                let along = |q: Point3<T>, d: Vec3<T>| q + d * ((end.point - q).dot(d) / d.dot(d));
                for (k, trim) in trims.iter().enumerate() {
                    feet[c][j][k] = along(trim.origin, trim.dir.get());
                }
                let center = along(frame.origin(), frame.axis());
                let circle_frame =
                    crate::blend::arms::frame_along(center, tau, frame.u_ref(), band)
                        .map_err(crate::blend::carrier_frame_refused(l.blend_site(), at))?;
                let circle = Curve3::Circle(geom::Circle::new(circle_frame, radius.size()));
                per_end.push(if c == 0 { circle.reversed() } else { circle });
            }
            let Ok(per_end) = <[Curve3<T>; 2]>::try_from(per_end) else {
                unreachable!("one arc per end of two")
            };
            arcs.push(per_end);
        }
        let Ok(arcs) = <[[Curve3<T>; 2]; 2]>::try_from(arcs) else {
            unreachable!("one arc pair per crescent of two")
        };
        Ok(Self {
            contact,
            band,
            links,
            ends,
            feet,
            arcs,
        })
    }

    /// **The trim across side `k`'s wall where it runs on past end `j`**,
    /// from `from` to `to`: the section of the wall's surface by the
    /// plane square to the line through the end's touch, the plane the
    /// one cap there was decided one with (`BlendDecision::ContactCapsOnePlane`)
    /// — a line along a plane, or about a cylinder's axis the arc of the
    /// circle between the two feet that passes the touch, where the band
    /// lies. Each foot of a ball on a cylinder stands less than a half
    /// turn from the touch, and past a quarter turn once the ball is large
    /// against the wall's radius, so the arc is named by the touch, never
    /// by its length: framed from `from` to the touch as an end arc is
    /// (`contact_arc_frame`, a sweep under a half turn), then on to `to`
    /// within a half turn past the touch. The spec the Euler operator
    /// takes, and the carrier the description pass states the edge on.
    fn cross(
        &self,
        body: &Body<T>,
        (j, k): (usize, usize),
        (from, to): (Point3<T>, Point3<T>),
    ) -> Result<(EdgeCurveSpec<T>, ContactCarrier<T>), BlendError> {
        let at = Meet::Contact(self.contact).entity();
        let l = self.links[0];
        let wall = if k == 0 { l.face_a } else { l.face_b };
        let surface = body.face_surface(wall).map_err(|_| {
            unresolved(
                EntityId::Face(wall),
                "a wall running on past a contact's end",
            )
        })?;
        match surface {
            Surface::Plane { .. } => {
                Ok((EdgeCurveSpec::line_between(from, to), ContactCarrier::Chord))
            }
            Surface::Cylinder { frame, radius } => {
                let axis = frame.axis();
                let o = frame.origin();
                let point = self.ends[j].point;
                let center = o + axis * ((point - o).dot(axis) / axis.dot(axis));
                let (circle, through) = contact_arc_frame(
                    center,
                    radius.size(),
                    (from, point),
                    Some(frame.axis_unit()),
                    self.band,
                )
                .map_err(crate::blend::carrier_frame_refused(l.blend_site(), at))?;
                let end = turn_on(&circle, to, through);
                let circle = Curve3::Circle(circle);
                let spec = EdgeCurveSpec::arc_of_circle(
                    geom_brep::StatedCurve::new(circle.clone()),
                    T::zero(),
                    end,
                )
                .ok_or_else(|| {
                    unbuilt_geometry(at, "the trim across a wall running on past an end")
                })?;
                Ok((spec, ContactCarrier::TransverseVia(circle, point)))
            }
            _ => Err(unbuilt_geometry(
                at,
                "a wall running on past a contact's end is neither a plane nor a cylinder",
            )),
        }
    }

    /// **No seam of side `k`'s wall stands in the strip the band
    /// replaces where the side runs on past end `j`**: the arc of the
    /// wall's circle between the trim's feet that passes the touch. A
    /// seam there, the wall's own face on both sides of it (a wrap) or a
    /// face on its surface beyond it, would leave the trim, or the strip
    /// the wall takes back as a ring, across it, which the carve does not
    /// build. A seam of a cylinder wall is a ruling, so each endpoint of
    /// one is read: its distance past the chord between the feet, away
    /// from the touch, square to the chord and to the axis, the circle's
    /// arc through the touch lying wholly on the touch's side of the
    /// chord. Decided as a trimline's clearance of an edge in its face
    /// (`BlendDecision::RingClearance`); a seam decided on the chord or the
    /// touch's side of it refuses as `refused` says, and one in band
    /// escalates. A plane wall has no rulings to read: an edge across
    /// it is the plate's own, which the annulus reads.
    fn seams_off_the_strip(
        &self,
        body: &Body<T>,
        (j, k): (usize, usize),
        refused: impl Fn() -> BlendError,
    ) -> Result<(), BlendError> {
        let l = self.links[0];
        let wall = if k == 0 { l.face_a } else { l.face_b };
        let Some(axis) = cylinder_axis(body, wall) else {
            return Ok(());
        };
        let (f0, f1, touch) = (self.feet[0][j][k], self.feet[1][j][k], self.ends[j].point);
        let axis = axis.normalize();
        let chord = f1 - f0;
        let chord = (chord - axis * chord.dot(axis)).normalize();
        let d = touch - f0;
        let toward = (d - axis * d.dot(axis) - chord * d.dot(chord)).normalize();
        let sheet = sheet_of(body, wall);
        let site = l.blend_site();
        for h in half_edges_of(body, wall)? {
            let e = edge_of(body, h)?;
            if !faces_of(body, e)?
                .iter()
                .all(|&f| sheet_of(body, f) == sheet)
            {
                continue;
            }
            let (a, b) = body
                .edge_vertices(e)
                .ok_or_else(|| unresolved(EntityId::Edge(e), "a seam of a wall running on"))?;
            for v in [a, b] {
                let p = point_of(body, v).ok_or_else(|| {
                    unresolved(EntityId::Vertex(v), "a seam of a wall running on")
                })?;
                let past = -(p - f0).dot(toward);
                let sign = crate::blend::classify(
                    site,
                    BlendDecision::RingClearance,
                    Margin::of(past),
                    self.band,
                )?;
                if sign != Sign::Positive {
                    return Err(refused());
                }
            }
        }
        Ok(())
    }

    /// The contact's two ends.
    pub(in crate::blend) fn ends(&self) -> &[ContactEnd<T>; 2] {
        &self.ends
    }
}

/// **What one contact's carve made of the source** — the minted cells
/// each band and arc and trimline are, and the fate of every source cell
/// it changed — and the faces the second half of the walk kills.
pub(in crate::blend) struct ContactCarve {
    contact: Contact,
    /// The band face per crescent, once carved.
    pub(in crate::blend) bands: Vec<FaceKey>,
    /// `[crescent][side]`: a side that runs on past both ends has its
    /// trimlines cut from the annulus (`carve_bands`).
    trims: [[Option<EdgeKey>; 2]; 2],
    /// `[crescent][end]`.
    arcs: [[EdgeKey; 2]; 2],
    /// `[end][side]`: the trim across a side's wall where it runs on past
    /// the end, between the wall and the cap the band ends in.
    crosses: [[Option<EdgeKey>; 2]; 2],
    /// `[crescent][end][side]`.
    feet: [[[Option<VertexKey>; 2]; 2]; 2],
    /// The side that runs on past both ends, if one does: its wall keeps
    /// the band's outline as a ring, glued in by `carve_bands`.
    island: Option<usize>,
    /// Each minted face, with the source face it was cut from.
    minted_from: BTreeMap<FaceKey, FaceKey>,
    /// Each split rim piece, with the source edge it is a piece of.
    piece_of: BTreeMap<EdgeKey, EdgeKey>,
    /// The cap face each end ended with.
    caps: [FaceKey; 2],
    /// The source caps.
    source_caps: [[FaceKey; 2]; 2],
    /// The faces step 5 merges into the bands: the region the trimlines
    /// and end arcs enclose about the touch vertices.
    annulus: Vec<FaceKey>,
    /// Each face step 6 killed, with the face it merged into.
    merged_into: BTreeMap<FaceKey, FaceKey>,
    /// The contact's own records, its line's and its two ends': the only
    /// records a cell the carve kills may hold.
    own: [Contact; 3],
    /// Each edge step 6 merged across that another record holds a touch
    /// on, with the face it merged into: the record is carried onto that
    /// face ([`ContactCarve::substitutions`]).
    rehomed: Vec<(EdgeKey, FaceKey)>,
    /// The supports' sheets, each a stored surface and its sense: a source
    /// face the annulus holds lies on one of them.
    sheets: Vec<(topo::SurfaceKey, geom_brep::FaceSense)>,
    /// The supports' rest faces step 6 merges.
    rest: Vec<FaceKey>,
}

/// Every half-edge whose face is `face`: its outer loop's, then each
/// ring's, in loop order ([`topo::FaceView::half_edges`]).
fn half_edges_of<T: Real>(body: &Body<T>, face: FaceKey) -> Result<Vec<HalfEdgeKey>, BlendError> {
    body.face(face)
        .map(topo::FaceView::half_edges)
        .ok_or_else(|| unresolved(EntityId::Face(face), "a face the contact carve walks"))
}

/// The half-edge of `face` that starts at `v`.
fn he_from<T: Real>(
    body: &Body<T>,
    face: FaceKey,
    v: VertexKey,
) -> Result<HalfEdgeKey, BlendError> {
    half_edges_of(body, face)?
        .into_iter()
        .find(|&h| body.get_half_edge(h).is_some_and(|x| x.start == v))
        .ok_or_else(|| {
            disagrees(
                EntityId::Vertex(v),
                "a foot on the face the contact carve reads",
            )
        })
}

fn edge_of<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Result<EdgeKey, BlendError> {
    body.get_half_edge(he).map(|h| h.edge).ok_or_else(|| {
        unresolved(
            EntityId::HalfEdge(he),
            "a half-edge the contact carve walks",
        )
    })
}

fn loop_of<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> Result<LoopKey, BlendError> {
    crate::blend::surgery::loop_of_half(body, he).ok_or_else(|| {
        unresolved(
            EntityId::HalfEdge(he),
            "a half-edge the contact carve walks",
        )
    })
}

/// **The sheet `face` lies on**: its stored surface and the sense it
/// faces it with. Two faces on one sheet are one smooth surface facing
/// one way, which a carve reads as one support across a seam.
fn sheet_of<T: Real>(
    body: &Body<T>,
    face: FaceKey,
) -> Option<(topo::SurfaceKey, geom_brep::FaceSense)> {
    body.get_face(face).map(|d| (d.surface, d.sense))
}

/// **`edge` split at `t`**, the two pieces each recorded against the
/// source rim the edge is a piece of. A split the edge's span reads at
/// an end or in band refuses as `foot` says: it is where the user's
/// seam stands, not a defect.
fn split_rim<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    piece_of: &mut BTreeMap<EdgeKey, EdgeKey>,
    (edge, t): (EdgeKey, T),
    tol: Tol,
    foot: impl Fn() -> BlendError,
) -> Result<VertexKey, BlendError> {
    let created = body.split_edge(edge, t, tol).map_err(|e| match e {
        topo::EulerOpError::SplitParamNotInterior { .. }
        | topo::EulerOpError::SplitParamEscalated { .. } => foot(),
        e => op("contact rim split", e),
    })?;
    let source = *piece_of.get(&edge).unwrap_or(&edge);
    piece_of.insert(edge, source);
    piece_of.insert(created.new_edge, source);
    Ok(created.vertex)
}

/// **`die` fused into `keep`** (`kfmrh`): `die`'s outer loop becomes a
/// loop of `keep`, and `die` goes, whatever rings either face holds and
/// whichever stored plane each wears. Two caps on one plane may wear two
/// surface keys (a union leaves them so), so every rim edge of `die`
/// described on `die`'s key is restated on `keep`'s
/// (`kfmrh_carried_redescriptions`) and certified there; on one key
/// nothing is restated.
///
/// One path for every fusion, a cap pair across two shells or a cap and
/// the loop round a void in one: `kfmrh` asks the dying face to hold no
/// ring, and a ring cannot move between shells (`ring_move`), so each of
/// `die`'s rings is first bridged to its outer loop by a chord between a
/// vertex of each (`mekr_chord`), which leaves `die` one loop; the fusion
/// moves that loop onto `keep`; and each bridge is killed again (`kemr`),
/// which parts its ring off as a ring of `keep`, in the same place. So
/// which piece's cap holds a hole, and which order the pieces were
/// unioned in, does not decide the build.
///
/// Where a chord crosses another loop of `die` it does no harm: nothing
/// between its `mekr` and its `kemr` reads where it runs against other
/// loops. `kfmrh` moves keys, and the loop's rows on the plane's chart,
/// which a straight chord in the plane has; the bridge is never
/// described, certified against a face, or seen by a finish.
fn fuse<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    keep: FaceKey,
    die: FaceKey,
    tol: Tol,
) -> Result<(), BlendError> {
    let unread = |l: LoopKey| unresolved(EntityId::Loop(l), "a cap loop the contact carve fuses");
    let face = body
        .get_face(die)
        .ok_or_else(|| unresolved(EntityId::Face(die), "a cap the contact carve fuses"))?;
    let (outer, rings) = (face.outer, face.rings.clone());
    let first = |body: &Body<T>, l: LoopKey| match body.get_loop(l).map(|x| x.boundary) {
        Some(topo::LoopBoundary::Cycle { first }) => Ok(first),
        _ => Err(unread(l)),
    };
    let mut bridges = Vec::with_capacity(rings.len());
    for ring in rings {
        let (target, from) = (first(body, outer)?, first(body, ring)?);
        let bridge = body
            .mekr_chord(
                topo::construction::MekrSite::Cycles { target, ring: from },
                tol,
            )
            .map_err(|e| op("contact cap ring bridge", e))?
            .edge;
        bridges.push(bridge);
    }
    let rims = body
        .kfmrh_carried_redescriptions(keep, die)
        .map_err(|e| op("contact cap rims restated on the cap that stays", e))?;
    body.kfmrh_describing(keep, die, &rims, tol)
        .map_err(|e| op("contact cap kfmrh", e))?;
    for bridge in bridges {
        let (hp, hm) = halves_of(body, bridge)
            .ok_or_else(|| unresolved(EntityId::Edge(bridge), "a cap ring's bridge"))?;
        body.kemr_minting(hp, hm, tol)
            .map_err(|e| op("contact cap ring unbridge", e))?;
    }
    Ok(())
}

/// **Whether the run leaving `foot` along its rim reaches `touch` before
/// `other`** (the other crescent's foot on that rim): walked on `cap`'s
/// cycle backward from `foot`, which is the way the rim runs from `foot`
/// in the support face across the rim from the cap.
fn toward_touch<T: Real>(
    body: &Body<T>,
    cap: FaceKey,
    foot: VertexKey,
    touch: VertexKey,
    other: VertexKey,
) -> Result<bool, BlendError> {
    let out = he_from(body, cap, foot)?;
    let unread = || {
        unresolved(
            EntityId::HalfEdge(out),
            "a cap cycle the contact carve walks",
        )
    };
    let mut h = body.get_half_edge(out).ok_or_else(unread)?.prev;
    while h != out {
        let he = body.get_half_edge(h).ok_or_else(unread)?;
        if he.start == touch {
            return Ok(true);
        }
        if he.start == other {
            return Ok(false);
        }
        h = he.prev;
    }
    Err(disagrees(
        EntityId::Vertex(foot),
        "a cap's cycle holds the touch and both crescents' feet",
    ))
}

/// Whether the run of a cycle from `from` up to `to` (exclusive) passes
/// one of `vertices`.
fn run_holds<T: Real>(
    body: &Body<T>,
    from: HalfEdgeKey,
    to: HalfEdgeKey,
    vertices: &[VertexKey],
) -> Result<bool, BlendError> {
    let unread = || unresolved(EntityId::HalfEdge(from), "a cycle the contact carve walks");
    let mut h = from;
    loop {
        let he = body.get_half_edge(h).ok_or_else(unread)?;
        if h != from && vertices.contains(&he.start) {
            return Ok(true);
        }
        h = he.next;
        if h == to {
            return Ok(false);
        }
        if h == from {
            return Err(disagrees(
                EntityId::HalfEdge(from),
                "a cut's two feet stand in one cycle",
            ));
        }
    }
}

/// Whether a cycle of `face` passes one of `vertices`.
fn holds_any<T: Real>(
    body: &Body<T>,
    face: FaceKey,
    vertices: &[VertexKey],
) -> Result<bool, BlendError> {
    Ok(half_edges_of(body, face)?.into_iter().any(|h| {
        body.get_half_edge(h)
            .is_some_and(|x| vertices.contains(&x.start))
    }))
}

impl<T: Decide> ContactPlan<'_, T> {
    /// The face holding both `x` and `y`.
    fn common_face(
        &self,
        body: &Body<T>,
        x: VertexKey,
        y: VertexKey,
    ) -> Result<FaceKey, BlendError> {
        let about = |v: VertexKey| {
            body.faces_of_vertex(v)
                .ok_or_else(|| unresolved(EntityId::Vertex(v), "a foot the contact carve reads"))
        };
        let (fx, fy) = (about(x)?, about(y)?);
        let mut common = fx.into_iter().filter(|f| fy.contains(f));
        match (common.next(), common.next()) {
            (Some(f), None) => Ok(f),
            _ => Err(disagrees(
                EntityId::Vertex(x),
                "a trimline's two feet stand on one face the contact carve reads",
            )),
        }
    }

    /// **Steps 1–4** of the walk (module docs) on `body`.
    ///
    /// # Errors
    ///
    /// [`BlendError::Op`] where an Euler operator refuses;
    /// [`BlendError::ContactUnbuilt`] ([`crate::blend::ContactUnbuilt::Foot`])
    /// where a foot does not land strictly inside a rim of its cap;
    /// [`BlendError::BodyNotIntact`] where a cycle read disagrees with the
    /// plan.
    pub(in crate::blend) fn carve_ends(
        &self,
        body: &mut Body<T>,
        source: &Body<T>,
        foot_on_rim: FootOnRim<'_, T>,
        rec: &mut BlendNaming,
        described: &mut Described<T>,
        tol: Tol,
    ) -> Result<ContactCarve, BlendError>
    where
        T: topo::AtRestPolicy,
    {
        let at = Meet::Contact(self.contact).entity();
        let support = |c: usize, k: usize| {
            let l = self.links[c];
            if k == 0 { l.face_a } else { l.face_b }
        };
        let mut minted_from: BTreeMap<FaceKey, FaceKey> = BTreeMap::new();
        let mut piece_of: BTreeMap<EdgeKey, EdgeKey> = BTreeMap::new();
        let source_of = |f: FaceKey, minted_from: &BTreeMap<FaceKey, FaceKey>| {
            *minted_from.get(&f).unwrap_or(&f)
        };

        // ---- (1) One solid.
        let solid = |f: FaceKey| {
            body.solid_of_face(f)
                .ok_or_else(|| unresolved(EntityId::Face(f), "a contact's support face"))
        };
        let (s0, s1) = (solid(support(0, 0))?, solid(support(0, 1))?);
        if s0 != s1 {
            body.fold_solid_into(s1, s0)
                .map_err(|e| op("contact solid fold", e))?;
        }

        // ---- (2) The touch at each end, a vertex of each side that stops
        // there; then the feet on the rims of the caps. Where a side's end
        // cell is a rim edge, the rim splits at the touch, so which side
        // of a cut holds the line is read off the cycles alone (steps 3
        // and 4). A side that runs on past an end has neither there: its
        // feet are minted on its wall in step 3 or 4.
        let foot_refused = || BlendError::ContactUnbuilt {
            contact: self.contact,
            why: crate::blend::ContactUnbuilt::Foot,
        };
        let runs = |j: usize, k: usize| self.links[0].site.runs_on(j, k);
        for j in 0..2 {
            for k in 0..2 {
                if runs(j, k) {
                    self.seams_off_the_strip(body, (j, k), foot_refused)?;
                }
            }
        }
        let mut touch: [[Option<VertexKey>; 2]; 2] = [[None; 2]; 2];
        for (j, end) in self.ends.iter().enumerate() {
            for (k, &cell) in end.cells.iter().enumerate() {
                if runs(j, k) {
                    continue;
                }
                touch[j][k] = Some(match cell {
                    Cell::Vertex(v) => v,
                    Cell::Edge(e) => {
                        let mut pieces = vec![e];
                        pieces.extend(piece_of.iter().filter(|(_, s)| **s == e).map(|(p, _)| *p));
                        let mut split = None;
                        for piece in pieces {
                            if let Some(t) = foot_on_rim(body, piece, end.point)? {
                                split = Some((piece, t));
                                break;
                            }
                        }
                        // The record holds the touch inside this rim: a rim
                        // that does not hold it disagrees with the record.
                        let disagree = || {
                            disagrees(
                                EntityId::Edge(e),
                                "a contact's end touch lies inside its record's rim edge",
                            )
                        };
                        let Some(at) = split else {
                            return Err(disagree());
                        };
                        split_rim(body, &mut piece_of, at, tol, disagree)?
                    }
                    Cell::Face(f) => {
                        return Err(disagrees(
                            EntityId::Face(f),
                            "a contact's end touch is on a cell of its sides' boundary",
                        ));
                    }
                });
            }
        }
        let touches: Vec<VertexKey> = touch.iter().flatten().flatten().copied().collect();
        let mut sheets = Vec::new();
        for c in 0..2 {
            for k in 0..2 {
                let f = support(c, k);
                let sheet = sheet_of(body, f)
                    .ok_or_else(|| unresolved(EntityId::Face(f), "a contact's support face"))?;
                if !sheets.contains(&sheet) {
                    sheets.push(sheet);
                }
            }
        }
        let mut feet: [[[Option<VertexKey>; 2]; 2]; 2] = [[[None; 2]; 2]; 2];
        #[allow(clippy::needless_range_loop)] // `[crescent][end][side]`, three arrays read alike.
        for c in 0..2 {
            for (j, end) in self.ends.iter().enumerate() {
                for k in 0..2 {
                    if runs(j, k) {
                        continue;
                    }
                    let f = support(c, k);
                    let cap = end.caps[k];
                    let foot = self.feet[c][j][k];
                    let mut rims: Vec<EdgeKey> = half_edges_of(body, cap)?
                        .into_iter()
                        .map(|h| edge_of(body, h))
                        .collect::<Result<_, _>>()?;
                    // The foot lies on the support's surface, on a rim of
                    // the support or of a face beyond a smooth seam of that
                    // surface: where a chart is split is no part of the
                    // touch.
                    let on_sheet = sheet_of(body, f);
                    rims.retain(|&e| {
                        faces_of(body, e).is_ok_and(|fs| {
                            fs.iter().any(|&g| {
                                g != cap && on_sheet.is_some() && sheet_of(body, g) == on_sheet
                            })
                        })
                    });
                    rims.sort_unstable();
                    rims.dedup();
                    let mut split = None;
                    for rim in rims {
                        if let Some(t) = foot_on_rim(body, rim, foot)? {
                            split = Some((rim, t));
                            break;
                        }
                    }
                    // A foot on a vertex of the rim (a seam at the foot) is
                    // the user's geometry, not a defect. (A foot off its
                    // support is the reach's to refuse, before the carve.)
                    let Some((rim, t)) = split else {
                        return Err(foot_refused());
                    };
                    let vertex = split_rim(body, &mut piece_of, (rim, t), tol, foot_refused)?;
                    feet[c][j][k] = Some(vertex);
                    let lies_in = faces_of(body, rim)?
                        .into_iter()
                        .find(|&g| g != cap)
                        .map_or(f, |g| source_of(g, &minted_from));
                    rec.contact_feet.push((vertex, self.contact, lies_in));
                }
            }
        }
        let got = |v: Option<VertexKey>| {
            v.ok_or_else(|| disagrees(at, "a contact's foot is placed before the carve reads it"))
        };
        let place = |body: &Body<T>, v: VertexKey| {
            point_of(body, v).ok_or_else(|| unresolved(EntityId::Vertex(v), "a foot"))
        };

        // ---- (3) The trimlines, the strip the new face, on each side that
        // stops at both ends. Which side of a trimline holds the line is
        // read on its cap, whose loop holds the whole rim across every
        // seam of the support: from the foot, the way the trimline's run
        // leaves along the rim reaches the touch before the other
        // crescent's foot exactly when it runs toward the line.
        //
        // A side that runs on past one end: from each foot on the rim of
        // the end it stops at, its trimline runs up its wall to a foot
        // minted where the band ends (`mev`), and the trim across the wall
        // joins the two (`mef`), the strip the new face, the run holding
        // that end's touch. A second edge on the trim's locus inside the
        // strip (`mef`) parts off a LENS, the face between the two, whose
        // one loop step 4 fuses into the cap the band ends in: so the trim
        // bounds the wall on one side and the cap on the other, and the
        // second edge parts the strip from the sliver.
        let mut trims: [[Option<EdgeKey>; 2]; 2] = [[None; 2]; 2];
        let mut crosses: [[Option<EdgeKey>; 2]; 2] = [[None; 2]; 2];
        let mut lenses: [Option<FaceKey>; 2] = [None; 2];
        for k in 0..2 {
            match (runs(0, k), runs(1, k)) {
                (false, false) => {
                    for c in 0..2 {
                        let (x, y) = (got(feet[c][0][k])?, got(feet[c][1][k])?);
                        let face = self.common_face(body, x, y)?;
                        let (hx, hy) = (he_from(body, face, x)?, he_from(body, face, y)?);
                        let toward = |j: usize, foot: VertexKey| -> Result<bool, BlendError> {
                            toward_touch(
                                body,
                                self.ends[j].caps[k],
                                foot,
                                got(touch[j][k])?,
                                got(feet[1 - c][j][k])?,
                            )
                        };
                        let (he1, he2, from, to) = match (toward(0, x)?, toward(1, y)?) {
                            (true, false) => (hx, hy, x, y),
                            (false, true) => (hy, hx, y, x),
                            _ => {
                                return Err(disagrees(
                                    at,
                                    "a trimline's one side runs toward the touch at both its ends",
                                ));
                            }
                        };
                        let (px, py) = (place(body, from)?, place(body, to)?);
                        let created = body
                            .mef(
                                MefSite::Chords { he1, he2 },
                                EdgeCurveSpec::line_between(px, py),
                                FaceSurface::Inherit,
                                tol,
                            )
                            .map_err(|e| op("contact trimline mef", e))?;
                        let l = self.links[c];
                        let s = support(c, k);
                        minted_from.insert(created.face, source_of(face, &minted_from));
                        described.push((
                            created.edge,
                            ContactCarrier::TrimLine(open_trimline(l, s)?),
                            l.at(),
                        ));
                        rec.contact_trims.push((
                            created.edge,
                            self.contact,
                            source_of(face, &minted_from),
                        ));
                        trims[c][k] = Some(created.edge);
                    }
                }
                // Cut from the annulus once it is one face (`carve_bands`).
                (true, true) => {}
                (first, _) => {
                    let (on, stops) = if first { (0, 1) } else { (1, 0) };
                    // A side that runs on is a face: both crescents' support.
                    let wall = support(0, k);
                    let mut tips = [VertexKey::default(); 2];
                    for c in 0..2 {
                        let foot = got(feet[c][stops][k])?;
                        // The foot stands on the wall's own rim: one beyond
                        // a seam of its surface would put the trim across
                        // the seam, which is not built.
                        let h = he_from(body, wall, foot).map_err(|_| foot_refused())?;
                        let (p, q) = (place(body, foot)?, self.feet[c][on][k]);
                        let created = body
                            .mev(
                                MevSite::Fan { he1: h, he2: h },
                                q,
                                EdgeCurveSpec::line_between(p, q),
                                tol,
                            )
                            .map_err(|e| op("contact trimline mev", e))?;
                        let l = self.links[c];
                        described.push((
                            created.edge,
                            ContactCarrier::TrimLine(open_trimline(l, wall)?),
                            l.at(),
                        ));
                        let lies_in = source_of(wall, &minted_from);
                        rec.contact_trims
                            .push((created.edge, self.contact, lies_in));
                        rec.contact_feet
                            .push((created.vertex, self.contact, lies_in));
                        trims[c][k] = Some(created.edge);
                        feet[c][on][k] = Some(created.vertex);
                        tips[c] = created.vertex;
                    }
                    let held = [got(touch[stops][k])?];
                    let cut = |body: &mut Body<T>,
                               face: FaceKey,
                               strip_new: bool|
                     -> Result<MefCreated, BlendError> {
                        let (h0, h1) =
                            (he_from(body, face, tips[0])?, he_from(body, face, tips[1])?);
                        let holds = |from, to| run_holds(body, from, to, &held);
                        let (he1, he2, from, to) = match (holds(h0, h1)?, holds(h1, h0)?) {
                            (x, y) if x != y && x == strip_new => (h0, h1, tips[0], tips[1]),
                            (x, y) if x != y => (h1, h0, tips[1], tips[0]),
                            _ => {
                                return Err(disagrees(
                                    at,
                                    "a trim across a wall leaves the stopping end's touch on one \
                                     side of it",
                                ));
                            }
                        };
                        let (spec, _) =
                            self.cross(body, (on, k), (place(body, from)?, place(body, to)?))?;
                        body.mef(
                            MefSite::Chords { he1, he2 },
                            spec,
                            FaceSurface::Inherit,
                            tol,
                        )
                        .map_err(|e| op("contact wall trim mef", e))
                    };
                    let strip = cut(body, wall, true)?;
                    minted_from.insert(strip.face, source_of(wall, &minted_from));
                    let (from, to) = body
                        .edge_vertices(strip.edge)
                        .ok_or_else(|| unresolved(EntityId::Edge(strip.edge), "a wall's trim"))?;
                    let (_, carrier) =
                        self.cross(body, (on, k), (place(body, from)?, place(body, to)?))?;
                    described.push((strip.edge, carrier, self.links[0].at()));
                    rec.contact_arcs.push((strip.edge, self.contact));
                    crosses[on][k] = Some(strip.edge);
                    let lens = cut(body, strip.face, false)?;
                    minted_from.insert(lens.face, source_of(wall, &minted_from));
                    lenses[on] = Some(lens.face);
                }
            }
        }

        // ---- (4) Per end: one cap, the arcs across it. An arc that
        // splits its face leaves the touch's side the new face (the
        // sliver), read off which run of the cycle holds a touch vertex.
        //
        // Where both pieces stop, the two caps fuse first. Where one runs
        // on past the end the band ends in the other's one cap: a side
        // that stops at its other end brought its lens, which fuses into
        // the cap, and the arcs then run as at two caps; one that runs on
        // past both ends brings nothing, and the band's outline is drawn
        // in the cap from its feet there (`mev` an arc to the wall's first
        // foot, `mev` the trim across the wall to its second, `mef` the
        // other arc back), the sliver the new face.
        let mut arcs = [[EdgeKey::default(); 2]; 2];
        let mut caps = [FaceKey::default(); 2];
        let mut source_caps = [[FaceKey::default(); 2]; 2];
        let mut island = None;
        for (j, end) in self.ends.iter().enumerate() {
            let [cap0, cap1] = end.caps;
            source_caps[j] = [cap0, cap1];
            let held: Vec<VertexKey> = touch[j].iter().flatten().copied().collect();
            let runner = (0..2).find(|&k| runs(j, k));
            if let Some(k) = runner
                && runs(1 - j, k)
            {
                // Side `k` runs on past both ends: its outline, in the cap.
                island = Some(k);
                let s = 1 - k;
                let cap = end.caps[s];
                let mut wall_feet = [VertexKey::default(); 2];
                let foot0 = got(feet[0][j][s])?;
                let h = he_from(body, cap, foot0)?;
                let q = self.feet[0][j][k];
                let arc0 = body
                    .mev(
                        MevSite::Fan { he1: h, he2: h },
                        q,
                        EdgeCurveSpec::line_between(place(body, foot0)?, q),
                        tol,
                    )
                    .map_err(|e| op("contact end arc mev", e))?;
                wall_feet[0] = arc0.vertex;
                let h = he_from(body, cap, arc0.vertex)?;
                let q = self.feet[1][j][k];
                let (spec, carrier) = self.cross(body, (j, k), (self.feet[0][j][k], q))?;
                let across = body
                    .mev(MevSite::Fan { he1: h, he2: h }, q, spec, tol)
                    .map_err(|e| op("contact wall trim mev", e))?;
                wall_feet[1] = across.vertex;
                let foot1 = got(feet[1][j][s])?;
                let (hx, hy) = (
                    he_from(body, cap, across.vertex)?,
                    he_from(body, cap, foot1)?,
                );
                let holds = |from, to| run_holds(body, from, to, &held);
                let (he1, he2, from, to) = match (holds(hx, hy)?, holds(hy, hx)?) {
                    (true, false) => (hx, hy, across.vertex, foot1),
                    (false, true) => (hy, hx, foot1, across.vertex),
                    _ => {
                        return Err(disagrees(
                            at,
                            "an end arc leaves the touch on one side of it",
                        ));
                    }
                };
                let arc1 = body
                    .mef(
                        MefSite::Chords { he1, he2 },
                        EdgeCurveSpec::line_between(place(body, from)?, place(body, to)?),
                        FaceSurface::Inherit,
                        tol,
                    )
                    .map_err(|e| op("contact end arc mef", e))?;
                minted_from.insert(arc1.face, cap);
                let lies_in = source_of(support(0, k), &minted_from);
                for (c, (edge, v)) in [(arc0.edge, arc0.vertex), (arc1.edge, across.vertex)]
                    .into_iter()
                    .enumerate()
                {
                    described.push((
                        edge,
                        ContactCarrier::Transverse(self.arcs[c][j].clone()),
                        self.links[c].at(),
                    ));
                    rec.contact_arcs.push((edge, self.contact));
                    rec.contact_feet.push((v, self.contact, lies_in));
                    arcs[c][j] = edge;
                    feet[c][j][k] = Some(wall_feet[c]);
                }
                described.push((across.edge, carrier, self.links[0].at()));
                rec.contact_arcs.push((across.edge, self.contact));
                crosses[j][k] = Some(across.edge);
                caps[j] = cap;
                continue;
            }
            let mut fused = cap0;
            if let Some(k) = runner {
                // The lens the side brought, fused into the one cap.
                let lens = lenses[j].ok_or_else(|| {
                    disagrees(at, "a side running on past one end brings its lens to it")
                })?;
                fused = end.caps[1 - k];
                fuse(body, fused, lens, tol)?;
            } else if cap0 != cap1 {
                // The cap whose touch lies on one of its rings (a bore
                // the other piece rests in) encloses the other, so its
                // outer loop stays the fused face's outer; at a touch of
                // two outer loops either does, the first arc joining them.
                let on_ring = |body: &Body<T>, k: usize| -> Result<bool, BlendError> {
                    let cap = end.caps[k];
                    let outer = body
                        .get_face(cap)
                        .map(|f| f.outer)
                        .ok_or_else(|| unresolved(EntityId::Face(cap), "a contact's cap"))?;
                    Ok(loop_of(body, he_from(body, cap, got(touch[j][k])?)?)? != outer)
                };
                let stays = match (on_ring(body, 0)?, on_ring(body, 1)?) {
                    (false, true) => {
                        fuse(body, cap1, cap0, tol)?;
                        cap1
                    }
                    (_, false) => {
                        fuse(body, cap0, cap1, tol)?;
                        cap0
                    }
                    (true, true) => {
                        return Err(disagrees(
                            at,
                            "a contact's two caps hold its touch on a ring each, two holes \
                             touching from outside",
                        ));
                    }
                };
                fused = stays;
            }
            let mut beside: Vec<FaceKey> = Vec::new();
            for c in 0..2 {
                let (x, y) = (got(feet[c][j][0])?, got(feet[c][j][1])?);
                let (px, py) = (place(body, x)?, place(body, y)?);
                let face = self.common_face(body, x, y)?;
                let (hx, hy) = (he_from(body, face, x)?, he_from(body, face, y)?);
                let edge = if loop_of(body, hx)? == loop_of(body, hy)? {
                    let holds = |from, to| run_holds(body, from, to, &held);
                    let (he1, he2, from, to) = match (holds(hx, hy)?, holds(hy, hx)?) {
                        (true, false) => (hx, hy, px, py),
                        (false, true) => (hy, hx, py, px),
                        _ => {
                            return Err(disagrees(
                                at,
                                "an end arc leaves the touch on one side of it",
                            ));
                        }
                    };
                    let created = body
                        .mef(
                            MefSite::Chords { he1, he2 },
                            EdgeCurveSpec::line_between(from, to),
                            FaceSurface::Inherit,
                            tol,
                        )
                        .map_err(|e| op("contact end arc mef", e))?;
                    minted_from.insert(created.face, fused);
                    created.edge
                } else {
                    // The ring joins the face's outer loop: a cap's outer
                    // where the other piece's cap or a lens was fused in
                    // as a ring of it.
                    let outer = body
                        .get_face(face)
                        .map(|f| f.outer)
                        .ok_or_else(|| unresolved(EntityId::Face(face), "a contact's cap"))?;
                    let (target, ring, from, to) = if loop_of(body, hy)? == outer {
                        (hy, hx, py, px)
                    } else {
                        (hx, hy, px, py)
                    };
                    body.mekr(
                        topo::construction::MekrSite::Cycles { target, ring },
                        EdgeCurveSpec::line_between(from, to),
                        tol,
                    )
                    .map_err(|e| op("contact end arc mekr", e))?
                    .edge
                };
                described.push((
                    edge,
                    ContactCarrier::Transverse(self.arcs[c][j].clone()),
                    self.links[c].at(),
                ));
                rec.contact_arcs.push((edge, self.contact));
                arcs[c][j] = edge;
                for f in faces_of(body, edge)? {
                    if !holds_any(body, f, &touches)? && !beside.contains(&f) {
                        beside.push(f);
                    }
                }
            }
            // The cap, and a face beside it round the void a
            // self-touching cap enclosed, which becomes its ring.
            caps[j] = match beside[..] {
                [cap] => cap,
                [a, b] => {
                    let (outer, inner) = self.cap_and_ring(body, source, fused, [a, b])?;
                    fuse(body, outer, inner, tol)?;
                    outer
                }
                _ => {
                    return Err(disagrees(
                        at,
                        "a contact's end arcs leave its cap one face, or two round a void",
                    ));
                }
            };
            // The trim across a wall that runs on bounds the cap: the lens
            // fused the right way round.
            if let Some(k) = runner {
                let across = crosses[j][k].ok_or_else(|| {
                    disagrees(at, "a side running on past an end is trimmed across there")
                })?;
                if !faces_of(body, across)?.contains(&caps[j]) {
                    return Err(disagrees(
                        at,
                        "the trim across a wall running on past an end bounds the cap the band \
                         ends in",
                    ));
                }
            }
        }

        // The annulus: the region the trimlines, the trims across a wall
        // and the end arcs enclose round the line. It is seeded by the
        // faces about the touch vertices, and grows across every other
        // edge: a seam of a support inside a crescent puts a piece of the
        // strip beyond it.
        let annulus: Vec<FaceKey> = {
            let walls: Vec<EdgeKey> = trims
                .iter()
                .chain(crosses.iter())
                .flatten()
                .flatten()
                .chain(arcs.iter().flatten())
                .copied()
                .collect();
            let mut region: Vec<FaceKey> = Vec::new();
            for &v in &touches {
                let about = body.faces_of_vertex(v).ok_or_else(|| {
                    unresolved(
                        EntityId::Vertex(v),
                        "a touch vertex the contact carve reads",
                    )
                })?;
                for f in about {
                    if !caps.contains(&f) && !region.contains(&f) {
                        region.push(f);
                    }
                }
            }
            let mut next = 0;
            while next < region.len() {
                let f = region[next];
                next += 1;
                for h in half_edges_of(body, f)? {
                    let e = edge_of(body, h)?;
                    if walls.contains(&e) {
                        continue;
                    }
                    for g in faces_of(body, e)? {
                        if caps.contains(&g) {
                            return Err(disagrees(
                                at,
                                "a contact's strips and slivers meet its cap only along its end \
                                 arcs",
                            ));
                        }
                        if !region.contains(&g) {
                            region.push(g);
                        }
                    }
                }
            }
            region
        };
        Ok(ContactCarve {
            contact: self.contact,
            bands: Vec::new(),
            trims,
            arcs,
            crosses,
            feet,
            island,
            minted_from,
            piece_of,
            caps,
            source_caps,
            annulus,
            merged_into: BTreeMap::new(),
            own: [self.contact, self.ends[0].record, self.ends[1].record],
            rehomed: Vec::new(),
            sheets,
            rest: Vec::new(),
        })
    }

    /// [`which_is_the_ring`] of the faces `a` and `b` that this contact's
    /// end arcs leave of `source`'s `cap`.
    fn cap_and_ring(
        &self,
        body: &Body<T>,
        source: &Body<T>,
        cap: FaceKey,
        [a, b]: [FaceKey; 2],
    ) -> Result<(FaceKey, FaceKey), BlendError>
    where
        T: topo::AtRestPolicy,
    {
        which_is_the_ring(self.contact, (source, cap), (body, [a, b]), self.band)
    }
}

/// **Which of two faces a self-touching cap leaves is the cap**, and
/// which the loop round the void it enclosed, in that order: the cap's
/// outer loop turns about the plane's normal as the source cap's did, the
/// void's the other way.
///
/// Not structural: a cap pinched at the line into a lobe round a void
/// and one pinched into two lobes of material are one topology, told
/// apart only by the way each lobe turns in the plane. So each turn is
/// read, by the one reader of a planar loop's
/// ([`Construct::planar_loop_winding`]).
///
/// # Errors
///
/// [`BlendError::CapTurnUnread`] where a turn is not read;
/// [`BlendError::BodyNotIntact`] where the source's cap is no plane, a
/// loop encloses nothing, or the two do not turn one each way;
/// [`BlendError::UnsupportedGeometry`] where a loop holds an edge that the
/// reader has no reading of.
fn which_is_the_ring<T: Decide + topo::AtRestPolicy>(
    contact: Contact,
    (source, cap): (&Body<T>, FaceKey),
    (body, [a, b]): (&Body<T>, [FaceKey; 2]),
    band: Band,
) -> Result<(FaceKey, FaceKey), BlendError> {
    let at = Meet::Contact(contact).entity();
    let Ok(Surface::Plane { frame, .. }) = source.face_surface(cap) else {
        return Err(disagrees(at, "a contact's cap is a plane"));
    };
    let n = frame.axis();
    let turn_of = |b: &Body<T>, f: FaceKey| -> Result<NonzeroSign, BlendError> {
        let outer = b
            .get_face(f)
            .map(|face| face.outer)
            .ok_or_else(|| unresolved(EntityId::Face(f), "a cap face's outer loop"))?;
        match b.planar_loop_winding(outer, n, band) {
            LoopWinding::Wound(turn) => {
                turn.map_err(|unread| BlendError::CapTurnUnread { contact, unread })
            }
            LoopWinding::EnclosesNothing => {
                Err(disagrees(at, "a self-touching cap's loop encloses nothing"))
            }
            LoopWinding::Unsupported(Unwound::Undescribed) => Err(unresolved(
                EntityId::Face(f),
                "an edge of a cap face's outer loop",
            )),
            LoopWinding::Unsupported(Unwound::Uncertified) => Err(unbuilt_geometry(
                EntityId::Face(f),
                "a self-touching cap's loop has an edge whose area is not enclosed",
            )),
        }
    };
    let source_turn = turn_of(source, cap)?;
    match (turn_of(body, a)?, turn_of(body, b)?) {
        (x, y) if x == source_turn && y == source_turn.flip() => Ok((a, b)),
        (x, y) if y == source_turn && x == source_turn.flip() => Ok((b, a)),
        _ => Err(disagrees(
            at,
            "a self-touching cap's two faces turn one each way about its plane",
        )),
    }
}

/// **The next edge inside `annulus` to kill**: one between two of its
/// faces or ending in a spur first, so the faces merge into one before
/// any edge with that one face on both sides is read; such an edge is
/// then the ring's bridge, and its `kemr` leaves the annulus its one
/// ring. Read off the annulus's own loops.
fn inner_edge<T: Decide>(
    body: &Body<T>,
    annulus: &[FaceKey],
) -> Result<Option<EdgeKey>, BlendError> {
    let spur = |e: EdgeKey| {
        body.edge_vertices(e).is_some_and(|(a, b)| {
            [a, b]
                .iter()
                .any(|&v| body.edges_of_vertex(v).is_some_and(|es| es.len() == 1))
        })
    };
    let mut bridge = None;
    for &f in annulus {
        for h in half_edges_of(body, f)? {
            let e = edge_of(body, h)?;
            let [a, b] = faces_of(body, e)?;
            if !(annulus.contains(&a) && annulus.contains(&b)) {
                continue;
            }
            if a != b || spur(e) {
                return Ok(Some(e));
            }
            bridge.get_or_insert(e);
        }
    }
    Ok(bridge)
}

impl ContactCarve {
    /// **Steps 5 and 6** of the walk (module docs): the annulus merged and
    /// split into the two bands, each support whole again, and the fates.
    ///
    /// # Errors
    ///
    /// [`BlendError::Op`] where an Euler operator refuses;
    /// [`BlendError::BodyNotIntact`] where the annulus is not one.
    pub(in crate::blend) fn carve_bands<T: Decide + topo::AtRestPolicy>(
        &mut self,
        body: &mut Body<T>,
        (source, records): (&Body<T>, &topo::ContactRecords),
        (plan, described): (&ContactPlan<'_, T>, &mut Described<T>),
        sources: &SourceFaces,
        rec: &mut BlendNaming,
        tol: Tol,
    ) -> Result<(), BlendError> {
        let at = Meet::Contact(self.contact).entity();
        // An edge another record holds a touch on (another contact's line
        // or end) that step 6 merges across is not retired: its interior
        // is the merged face's, and the record is carried onto that face,
        // as the coplanar merge carries one. A face at rest is maximal,
        // so the merge cannot be left undone.
        let others: Vec<Cell> = records
            .rows()
            .iter()
            .filter(|r| !self.own.contains(&r.record))
            .flat_map(|r| r.record.cells())
            .collect();
        let held: Vec<EdgeKey> = others
            .iter()
            .filter_map(|c| match *c {
                Cell::Edge(e) => Some(e),
                _ => None,
            })
            .collect();
        let mut annulus = self.annulus.clone();
        // The annulus may kill a source face only where it is a piece of a
        // support's sheet lying wholly inside a crescent (beyond a seam):
        // anything else the flood reached is a leak, which the reach is
        // the guard against before construction.
        for &f in &annulus {
            if source.get_face(f).is_some() {
                let on_sheet = sheet_of(body, f).is_some_and(|d| self.sheets.contains(&d));
                if !on_sheet {
                    return Err(disagrees(
                        EntityId::Face(f),
                        "a contact's annulus holds a source face only on its supports' sheets",
                    ));
                }
                // The cells the annulus kills hold the contact's own
                // records alone ([`ContactCarve::own`]): a face another
                // record holds a touch on is no part of the horn.
                if others.contains(&Cell::Face(f)) {
                    return Err(disagrees(
                        EntityId::Face(f),
                        "a contact's annulus kills no face another record holds",
                    ));
                }
            }
        }
        // ---- (5) Every edge between two annulus faces dies.
        while let Some(edge) = inner_edge(body, &annulus)? {
            let (hp, hm) = halves_of(body, edge)
                .ok_or_else(|| unresolved(EntityId::Edge(edge), "an annulus edge"))?;
            let (v0, v1) = body
                .edge_vertices(edge)
                .ok_or_else(|| unresolved(EntityId::Edge(edge), "an annulus edge"))?;
            let degree = |v: VertexKey| body.edges_of_vertex(v).map_or(0, |es| es.len());
            let [fp, fm] = faces_of(body, edge)?;
            // A piece of a split rim is stated in the rim's division, which
            // a record on the rim is carried through; an edge killed whole
            // holds the contact's own records alone.
            if held.contains(&edge) && !self.piece_of.contains_key(&edge) {
                return Err(disagrees(
                    EntityId::Edge(edge),
                    "a contact's annulus kills no edge another record holds",
                ));
            }
            self.retire(rec, source, edge);
            if degree(v1) == 1 || degree(v0) == 1 {
                let he = if degree(v1) == 1 { hp } else { hm };
                let killed = body.kev(he).map_err(|e| op("contact annulus kev", e))?;
                if source.get_vertex(killed.killed_vertex).is_some() {
                    rec.dead.vertices.push(killed.killed_vertex);
                }
            } else if fp != fm {
                // A source face dies before a minted one, so the band left
                // is a minted face. A source face here is a support's piece
                // wholly inside a crescent, checked above.
                let (he, dies) = if source.get_face(fp).is_none() && source.get_face(fm).is_some() {
                    (hm, fm)
                } else {
                    (hp, fp)
                };
                sources
                    .allowing(&self.annulus)
                    .kef_minted(body, he, "contact annulus kef", tol)?;
                annulus.retain(|f| *f != dies);
            } else if loop_of(body, hp)? == loop_of(body, hm)? {
                body.kemr_minting(hp, hm, tol)
                    .map_err(|e| op("contact annulus kemr", e))?;
            } else {
                return Err(disagrees(
                    EntityId::Edge(edge),
                    "an edge between two loops of one annulus face",
                ));
            }
        }
        let [face] = annulus[..] else {
            return Err(disagrees(
                at,
                "a contact's strips and slivers merge into one annulus",
            ));
        };
        let rings = body
            .get_face(face)
            .map(|f| f.rings.clone())
            .ok_or_else(|| unresolved(EntityId::Face(face), "the annulus"))?;
        let mut bands = Vec::with_capacity(2);
        if let Some(k) = self.island {
            // A side that runs on past both ends: the annulus is one disc,
            // its outline the other side's trimlines, the end arcs and the
            // trims across the wall. Each of the side's trimlines cuts its
            // crescent's band off it (`mef`, the band the new face, the
            // run holding the other side's feet of that crescent), and
            // what is left is the strip of the wall the band replaces,
            // which the wall takes back as a ring (`kfmrh`, across the two
            // pieces' shells).
            if !rings.is_empty() {
                return Err(disagrees(
                    at,
                    "a contact's annulus is one disc where a side runs on past both ends",
                ));
            }
            let wall = plan.links[0].face_a;
            let wall = if k == 0 { wall } else { plan.links[0].face_b };
            let foot = |c: usize, j: usize, side: usize| {
                self.feet[c][j][side].ok_or_else(|| {
                    disagrees(at, "a contact's foot is placed before the carve reads it")
                })
            };
            for c in 0..2 {
                let (x, y) = (foot(c, 0, k)?, foot(c, 1, k)?);
                let (hx, hy) = (he_from(body, face, x)?, he_from(body, face, y)?);
                let theirs = [foot(c, 0, 1 - k)?, foot(c, 1, 1 - k)?];
                let holds = |from, to| run_holds(body, from, to, &theirs);
                let (he1, he2, from, to) = match (holds(hx, hy)?, holds(hy, hx)?) {
                    (true, false) => (hx, hy, x, y),
                    (false, true) => (hy, hx, y, x),
                    _ => {
                        return Err(disagrees(
                            at,
                            "a trimline cut from the annulus leaves its crescent's band on one \
                             side of it",
                        ));
                    }
                };
                let place = |v: VertexKey| {
                    point_of(body, v).ok_or_else(|| unresolved(EntityId::Vertex(v), "a foot"))
                };
                let created = body
                    .mef(
                        MefSite::Chords { he1, he2 },
                        EdgeCurveSpec::line_between(place(from)?, place(to)?),
                        FaceSurface::Inherit,
                        tol,
                    )
                    .map_err(|e| op("contact trimline mef", e))?;
                let l = plan.links[c];
                described.push((
                    created.edge,
                    ContactCarrier::TrimLine(open_trimline(l, wall)?),
                    l.at(),
                ));
                rec.contact_trims.push((created.edge, self.contact, wall));
                self.trims[c][k] = Some(created.edge);
                bands.push(created.face);
                rec.contact_bands.push((created.face, self.contact));
            }
            fuse(body, wall, face, tol)?;
        } else {
            let [ring] = rings[..] else {
                return Err(disagrees(
                    at,
                    "a contact's annulus has two boundaries, one per band",
                ));
            };
            let second = body
                .mfkrh_minting(ring, FaceSurface::Inherit, tol)
                .map_err(|e| op("contact band mfkrh", e))?
                .face;
            // Each band is the face its crescent's trimline bounds.
            for c in 0..2 {
                let trim = self.trims[c][0]
                    .ok_or_else(|| disagrees(at, "a crescent's trimline is cut before its band"))?;
                let fs = faces_of(body, trim)?;
                let band = [face, second]
                    .into_iter()
                    .find(|f| fs.contains(f))
                    .ok_or_else(|| {
                        disagrees(at, "a crescent's trimline bounds one of the bands")
                    })?;
                bands.push(band);
                rec.contact_bands.push((band, self.contact));
            }
        }
        if bands[0] == bands[1] {
            return Err(disagrees(at, "a contact's two crescents carve two bands"));
        }
        // ---- (6) Each side's rest is one face wherever two of its faces
        // lie on one stored surface facing one way across an edge: a
        // support the trimlines left in two pieces across its own seam,
        // or a surface's two halves whose other seam was the line, merged
        // only across exactly one shared edge. The face without a ring
        // dies first, then a minted one before a source one, then the
        // greater key.
        for trim in self.trims.iter().flatten().flatten() {
            for f in faces_of(body, *trim)? {
                if !bands.contains(&f) && !self.rest.contains(&f) {
                    self.rest.push(f);
                }
            }
        }
        loop {
            self.rest.retain(|f| body.get_face(*f).is_some());
            let rest = self.rest.clone();
            let mut merge = None;
            'pairs: for &f in &rest {
                for h in half_edges_of(body, f)? {
                    let edge = edge_of(body, h)?;
                    let [a, b] = faces_of(body, edge)?;
                    let other = if a == f { b } else { a };
                    let alike = |x: FaceKey, y: FaceKey| {
                        sheet_of(body, x).is_some_and(|d| sheet_of(body, y) == Some(d))
                    };
                    // Two faces merge only across exactly one shared
                    // edge: a wall the band notches from one end wraps
                    // round its surface below the notch, its two pieces
                    // meeting across both its seams, and merging them
                    // across one would leave the other a seam of one
                    // face, which only a wrap edge may be.
                    let shared = half_edges_of(body, f)?
                        .into_iter()
                        .filter(|&g| {
                            edge_of(body, g)
                                .and_then(|e| faces_of(body, e))
                                .is_ok_and(|fs| fs.contains(&other))
                        })
                        .count();
                    if other != f && !bands.contains(&other) && alike(f, other) && shared == 1 {
                        // The dying side, in order: the face holding no
                        // ring where the other holds one (the band's
                        // outline, in a wall running on past both ends);
                        // else the minted face where the other is a source
                        // face; else the greater key.
                        let ringed =
                            |x: FaceKey| body.get_face(x).is_some_and(|d| !d.rings.is_empty());
                        let dies = match (
                            ringed(f),
                            ringed(other),
                            source.get_face(f).is_some(),
                            source.get_face(other).is_some(),
                        ) {
                            (true, false, ..) => other,
                            (false, true, ..) => f,
                            (_, _, false, true) => f,
                            (_, _, true, false) => other,
                            _ => f.max(other),
                        };
                        let he = if dies == f {
                            h
                        } else {
                            let (p, m) = halves_of(body, edge)
                                .ok_or_else(|| unresolved(EntityId::Edge(edge), "a seam"))?;
                            if p == h { m } else { p }
                        };
                        merge = Some((edge, he, dies, if dies == f { other } else { f }));
                        break 'pairs;
                    }
                }
            }
            let Some((edge, he, dies, keeps)) = merge else {
                break;
            };
            if held.contains(&edge) {
                self.rehomed.push((edge, keeps));
            } else {
                self.retire(rec, source, edge);
            }
            sources.kef_merging(body, he, "contact rest kef", tol)?;
            self.merged_into.insert(dies, keeps);
            if !self.rest.contains(&keeps) {
                self.rest.push(keeps);
            }
        }
        self.bands = bands;
        Ok(())
    }

    /// **What the carve made of each source cell it changed** (module
    /// docs), read against `result`, the body the carve left: a support
    /// or a cap divided into the face that holds it now and the edges
    /// minted in it, a rim into its surviving pieces and the feet that
    /// split it. A cell the contact or an end record names lost the
    /// touch the record held: its removed member is the cell itself, read
    /// in the source, so the carry consumes the record there and only
    /// where the touch lands on no piece of the result.
    pub(in crate::blend) fn fates<T: Decide>(
        &self,
        result: &Body<T>,
        ends: &[ContactEnd<T>; 2],
    ) -> Vec<(Cell, topo::Fate)> {
        use topo::{Division, Fate};
        let on_line: Vec<Cell> = self
            .contact
            .cells()
            .into_iter()
            .chain(ends.iter().flat_map(|e| e.record.cells()))
            .collect();
        let lost = |cell: Cell| {
            if on_line.contains(&cell) {
                vec![cell]
            } else {
                Vec::new()
            }
        };
        let mut fates: Vec<(Cell, Fate)> = Vec::new();
        let is_cap = |s: FaceKey| self.source_caps.iter().flatten().any(|c| *c == s);
        let mut sources: Vec<FaceKey> = self.minted_from.values().copied().collect();
        sources.extend(self.source_caps.iter().flatten());
        sources.sort_unstable();
        sources.dedup();
        let follow = |f| self.follow(f);
        for s in sources {
            // Every face of the result the source face's points went to:
            // the cap an end ended with, or the support itself and every
            // face cut from it that survives, each through the merges
            // step 6 made. A plane support two trimlines cross keeps a
            // piece on each side, and a touch on either lands on it.
            let mut held: Vec<FaceKey> = if is_cap(s) {
                vec![
                    self.source_caps
                        .iter()
                        .zip(self.caps)
                        .find(|(cs, _)| cs.contains(&s))
                        .map_or(s, |(_, cap)| cap),
                ]
            } else {
                core::iter::once(s)
                    .chain(
                        self.minted_from
                            .iter()
                            .filter(|(_, from)| **from == s)
                            .map(|(m, _)| *m),
                    )
                    .map(follow)
                    .filter(|f| result.get_face(*f).is_some() && !self.bands.contains(f))
                    .collect()
            };
            held.sort_unstable();
            held.dedup();
            let mut minted: Vec<Cell> = self
                .trims
                .iter()
                .chain(self.crosses.iter())
                .flatten()
                .flatten()
                .chain(self.arcs.iter().flatten())
                .map(|&e| Cell::Edge(e))
                .collect();
            minted.sort_unstable();
            minted.dedup();
            minted.retain(|cell| match *cell {
                Cell::Edge(e) => {
                    result.get_edge(e).is_some() && held.iter().any(|&h| edge_bounds(result, e, h))
                }
                _ => false,
            });
            fates.push((
                Cell::Face(s),
                Fate::Divided(Division {
                    pieces: held.into_iter().map(Cell::Face).collect(),
                    minted,
                    removed: lost(Cell::Face(s)),
                }),
            ));
        }
        // A source face wholly inside the annulus, no trimline crossing
        // it (a support both feet stand beyond): removed whole, its touch
        // with it.
        for &f in &self.annulus {
            if !self.minted_from.contains_key(&f)
                && !self.minted_from.values().any(|&from| from == f)
                && !fates.iter().any(|(c, _)| *c == Cell::Face(f))
            {
                fates.push((Cell::Face(f), Fate::Removed));
            }
        }
        // A source face step 6 merged into another: held by it.
        for &dies in self.merged_into.keys() {
            if fates.iter().any(|(c, _)| *c == Cell::Face(dies))
                || self.minted_from.contains_key(&dies)
            {
                continue;
            }
            let held = self.follow(dies);
            fates.push((
                Cell::Face(dies),
                Fate::Divided(Division {
                    pieces: vec![Cell::Face(held)],
                    minted: Vec::new(),
                    removed: Vec::new(),
                }),
            ));
        }
        let mut rims: Vec<EdgeKey> = self.piece_of.values().copied().collect();
        rims.sort_unstable();
        rims.dedup();
        for rim in rims {
            let pieces: Vec<EdgeKey> = self
                .piece_of
                .iter()
                .filter(|(p, s)| **s == rim && result.get_edge(**p).is_some())
                .map(|(p, _)| *p)
                .collect();
            let feet: Vec<Cell> = self
                .feet
                .iter()
                .flatten()
                .flatten()
                .flatten()
                .filter(|&&v| {
                    self.piece_of.iter().any(|(&p, &s)| {
                        s == rim
                            && result.get_vertex(v).is_some()
                            && result
                                .edge_vertices(p)
                                .is_some_and(|(a, b)| a == v || b == v)
                    })
                })
                .map(|&v| Cell::Vertex(v))
                .collect();
            // A rim wholly inside the annulus (both feet beyond its ends,
            // the touch split all that was in it) is removed whole.
            if pieces.is_empty() && feet.is_empty() {
                fates.push((Cell::Edge(rim), Fate::Removed));
                continue;
            }
            fates.push((
                Cell::Edge(rim),
                Fate::Divided(Division {
                    pieces: pieces.into_iter().map(Cell::Edge).collect(),
                    minted: feet,
                    removed: lost(Cell::Edge(rim)),
                }),
            ));
        }
        fates
    }
}

impl ContactCarve {
    /// The contact this carve is of.
    pub(in crate::blend) fn contact(&self) -> Contact {
        self.contact
    }

    /// **Each face of the result that the carve gave more to**: the cap the
    /// bands' arcs end in, which has the fill's end beside it now, and a face
    /// that step 6 merged another source face into.
    pub(in crate::blend) fn grown(&self) -> Vec<FaceKey> {
        let of = |f: FaceKey| self.minted_from.get(&f).copied().unwrap_or(f);
        let merged = self.merged_into.iter();
        let merged = merged.filter(|&(&dies, &keeps)| of(dies) != of(keeps));
        let grown = self.caps.iter().chain(merged.map(|(_, keeps)| keeps));
        grown.map(|&f| self.follow(f)).collect()
    }

    /// **Each edge step 6 merged across that another record holds**, with
    /// the face holding its interior now (through every later merge): the
    /// record rows on it are carried onto that face
    /// ([`BlendNaming::contact_substitutions`]).
    pub(in crate::blend) fn substitutions(&self) -> Vec<(Cell, Cell)> {
        self.rehomed
            .iter()
            .map(|&(edge, keeps)| (Cell::Edge(edge), Cell::Face(self.follow(keeps))))
            .collect()
    }

    /// `edge`, killed, retired from the source when it is a source edge
    /// whole (a rim's piece is stated in the rim's division instead).
    fn retire<T: Real>(&self, rec: &mut BlendNaming, source: &Body<T>, edge: EdgeKey) {
        if source.get_edge(edge).is_some() && !self.piece_of.contains_key(&edge) {
            rec.dead.edges.push(edge);
        }
    }

    /// The face `face` ended in, through every step-6 merge it took part
    /// in.
    fn follow(&self, mut face: FaceKey) -> FaceKey {
        while let Some(&next) = self.merged_into.get(&face) {
            face = next;
        }
        face
    }
}

/// Whether `edge` bounds `face` in `body`.
fn edge_bounds<T: Decide>(body: &Body<T>, edge: EdgeKey, face: FaceKey) -> bool {
    halves_of(body, edge).is_some_and(|(a, b)| {
        body.face_of_half_edge(a) == Some(face) || body.face_of_half_edge(b) == Some(face)
    })
}

/// The band faces' link, for the surface pass.
pub(in crate::blend) fn band_links<'a, T: Real>(
    plan: &ContactPlan<'a, T>,
    carve: &ContactCarve,
) -> Vec<(FaceKey, &'a ContactLink<T>)> {
    carve.bands.iter().copied().zip(plan.links).collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Band, Decide, Interval, Point2, Real, Tol};
    use topo::{AtRestPolicy, Body, Cell, Contact, FaceKey, LoopTurnWhy};

    use super::which_is_the_ring;
    use crate::blend::BlendError;
    use crate::test_support::keyed::prism;
    use crate::test_support::rims::Cap;

    /// A prism, its top and its bottom. Read about the top's normal, the
    /// top's loop turns as a cap's does and the bottom's as the loop round
    /// a void.
    struct Pinched<T: Real> {
        body: Body<T>,
        cap: FaceKey,
        ring: FaceKey,
    }

    /// What bounds the void, and how far across it is at its widest, in ε.
    #[derive(Clone, Copy, Debug)]
    enum Void {
        /// Three segments, the longest `10³ε`.
        Straight(f64),
        /// A segment and an arc, `10⁴ε` long.
        Arc(f64),
    }

    fn pinched<T: Decide + AtRestPolicy>(void: Void, tol: Tol) -> Pinched<T> {
        let eps = tol.eps();
        match void {
            Void::Straight(by) => {
                let (c, w) = (1.0e3 * eps, by * eps);
                let corners = [(0.0, 0.0), (c, 0.0), (0.5 * c, w)];
                let made = topo::test_support::prism_z::<T>(&corners, 0.0, 1.0, tol);
                Pinched {
                    cap: made.top_face,
                    ring: made.bottom_face,
                    body: made.body,
                }
            }
            Void::Arc(by) => {
                let (c, w) = (1.0e4 * eps, by * eps);
                let vert = |x: f64, bulge: f64| {
                    let p = Point2::new(T::from_f64(x), T::zero());
                    (p, T::from_f64(bulge))
                };
                let made = prism(vec![vert(0.0, 0.0), vert(c, 2.0 * w / c)], T::one(), tol);
                Pinched {
                    cap: made.cap(Cap::Top),
                    ring: made.cap(Cap::Bottom),
                    body: made.body,
                }
            }
        }
    }

    /// Two vertices of `body` that bound no cell in common, for the
    /// contact a refusal names.
    fn contact<T: Real>(body: &Body<T>) -> Contact {
        let mut vs = body.vertices().map(|(v, _)| Cell::Vertex(v));
        Contact::new(body, vs.next().unwrap(), vs.next().unwrap()).unwrap()
    }

    /// The body whose cap touches itself, and that cap: a brick's top.
    fn source<T: Decide + AtRestPolicy>(tol: Tol) -> (Body<T>, FaceKey) {
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let made = topo::test_support::prism_z::<T>(&square, 0.0, 1.0, tol);
        (made.body, made.top_face)
    }

    fn read<T: Decide + AtRestPolicy>(
        (source, cap): &(Body<T>, FaceKey),
        of: &Pinched<T>,
        faces: [FaceKey; 2],
        tol: Tol,
    ) -> Result<(FaceKey, FaceKey), BlendError> {
        let band = Band::linear(tol).unwrap();
        which_is_the_ring(contact(source), (source, *cap), (&of.body, faces), band)
    }

    fn told_apart<T: Decide + AtRestPolicy>() {
        let tol = Tol::witness();
        let source = source::<T>(tol);
        let straight = [2.5, 3.0, 5.0, 9.0, 12.0, 40.0].map(Void::Straight);
        for void in straight
            .into_iter()
            .chain([12.0, 14.0, 40.0].map(Void::Arc))
        {
            let of = pinched::<T>(void, tol);
            let (cap, ring) = (of.cap, of.ring);
            for faces in [[cap, ring], [ring, cap]] {
                let got =
                    read(&source, &of, faces, tol).unwrap_or_else(|e| panic!("{void:?}: {e}"));
                assert_eq!(got, (cap, ring), "{void:?}");
            }
        }
    }

    /// **A void a few ε across is told from the cap it lies in**, in
    /// either order of the two faces.
    #[test]
    fn a_void_a_few_eps_across_is_told_from_its_cap() {
        told_apart::<f64>();
    }

    /// The same at `Interval`.
    #[test]
    fn a_void_a_few_eps_across_is_told_from_its_cap_at_interval() {
        told_apart::<Interval>();
    }

    /// **A void too thin to read refuses with the reader's reason** and
    /// the lever on it, not as geometry the surgery does not build.
    #[test]
    fn a_void_too_thin_to_read_refuses_with_the_readers_reason() {
        let tol = Tol::witness();
        let source = source::<f64>(tol);
        for void in [0.5, 1.2, 1.5].map(Void::Straight) {
            let of = pinched::<f64>(void, tol);
            let got = read(&source, &of, [of.cap, of.ring], tol);
            let Err(e @ BlendError::CapTurnUnread { unread, .. }) = &got else {
                panic!("{void:?}: {got:?}")
            };
            assert_ne!(unread.why, LoopTurnWhy::Crosses, "{void:?}");
            let said = e.render(geom_brep::recourse::Reading::Build);
            assert!(
                said.ends_with(&format!(
                    "Recourse: {}",
                    crate::blend::CONTACT_CAP_RING_RECOURSE
                )),
                "{void:?}: {said}"
            );
        }
    }

    /// **Two loops that turn one way are no cap and its ring**: a defect.
    #[test]
    fn two_loops_that_turn_one_way_are_a_defect() {
        let tol = Tol::witness();
        let source = source::<f64>(tol);
        let of = pinched::<f64>(Void::Straight(40.0), tol);
        for f in [of.cap, of.ring] {
            let got = read(&source, &of, [f, f], tol);
            assert!(
                matches!(got, Err(BlendError::BodyNotIntact { .. })),
                "{got:?}"
            );
        }
    }
}
