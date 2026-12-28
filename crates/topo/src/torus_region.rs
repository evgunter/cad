//! **A torus face's region, read from its boundary edges** — the one
//! reading both point doors take of a torus face outside a closed group:
//! the ray lane's hit test and boundary pre-pass
//! ([`crate::solid_contain`]) and the pierce arm's landing test
//! ([`crate::contain::curved_face_containment`]), which reads a spindle
//! sheet's face by it too (# A spindle sheet). It is
//! [`crate::sphere_region`]'s method on the torus.
//!
//! # Method: the closest crossing along a path of circles
//!
//! Every boundary edge of such a face is a curve on the torus: a
//! parallel, a meridian or a Villarceau circle, an arc of a spiric oval
//! (the section by a plane parallel to the axis), or a spline (the fitted
//! section another surface leaves on it). The face is the side of its
//! loops to their left under its OUTWARD normal `N` (the torus's chart
//! normal with the face's sense folded in), so at a point of an edge's
//! interior with traversal tangent `τ` the face lies along `N × τ`. The
//! closest crossing carries that reference to the query:
//!
//! 1. Walk a PATH from `p` along circles of the torus: `p`'s parallel or
//!    its meridian, either way round; or, where neither settles, a
//!    parallel then a meridian (or the mirror) through a corner, aimed
//!    at a point of the boundary. Each leg is a circle in a plane: a
//!    parallel's is normal to the axis, a meridian's holds it.
//! 2. Every edge meets a leg at a root of one across a surface through the
//!    other ([`region::meetings`]): every circle edge
//!    across a meridian leg's plane, which is normal to the torus
//!    everywhere (a parallel by the top or bottom circle among them, whose
//!    own plane is tangent to the tube there); a parallel leg across every
//!    circle's or oval's plane, since its own is tangent to the torus by
//!    its top and bottom circles; an oval's plane, which has no closed form
//!    across a leg's, by every leg; and a spline across a meridian leg's
//!    plane, and along a parallel leg across the sphere square to the torus
//!    there, or by an equator, where that sphere grows without bound, the
//!    leg's own plane, by the door's spline reader.
//!    Each meets the torus in more than one curve, so each root is then
//!    asked which one it lies on: a leg's through the chart's channels (its
//!    half-plane, its tube side), an edge's against its mirror or its
//!    oval's side. A root within the band of an edge's end reads no side
//!    there. The legs start at `p`'s foot ([`region::QueryFoot`]).
//! 3. At the closest crossing along the path, the leg's heading against
//!    `N × τ` says whether the path leaves the face there (so `p` is in
//!    it) or enters it.
//!
//! An edge lying on a leg's own circle — the leg runs along it — grazes
//! where the path reaches it; a first leg that turns at its corner short
//! of it does not. A parallel past twice the band from a parallel leg is not
//! on it, and is no meeting, read by the distance between the two circles
//! ([`region::Course::clear_of`]): by the torus's top and bottom circles
//! their planes are one to second order, and do not tell them apart.
//!
//! The paths read every loop of the face at once, rings included. An
//! edge both of whose sides are the face (a seam) is no boundary of it
//! and is left out. A slit's two edges, one arc's two copies run
//! opposite ways ([`region::mark_slits`]), have the face on both sides
//! too: the boundary pass reads them and no path crosses them. So a face
//! whose every edge is a seam or a slit's covers the torus less its
//! slits. Nothing is read in the chart: the torus's two periods never
//! enter a reading.
//!
//! # A spindle sheet
//!
//! A sheet ([`geom::Surface::Spindle`]) is the torus's chart with `R`
//! signed, cut to `ρ = R + r·cos v ≥ 0`: every parallel of it is a whole
//! circle on it, and a meridian's tube circle is on it from apex to apex
//! (`|v| ≤ v*`) and past the apexes on the spindle's other sheet. So a
//! meridian leg ends at the apex it runs into, an open end
//! ([`region::End::open`]): a closest crossing short of it is one along
//! the sheet, and a leg that reaches it uncrossed reads nothing. An
//! aimed path whose first meridian reaches its apex before its corner
//! leaves the sheet, and one whose corner is on the axis has no parallel
//! there; each is set aside. The rest is the torus's reading: a plane's
//! curves on a sheet are a subset of the torus formula's, a meridian
//! plane's one arc in each half-plane and a parallel plane's circles one
//! on each tube side, and the sheet's normal is the formula's. A sheet
//! holds no ring and decides none: no leg leaves `ρ ≥ 0`. A point on or near
//! its axis (an apex, or within the band's zero of the axis: some 5e-5 of
//! a horn's cusp, where the sheet meets the axis tangentially) has no
//! foot, and is left unread.
//!
//! # The boundary first
//!
//! Before any path, `p` is read against every edge on its own carrier
//! ([`ConicArc::hit`](crate::containment::ConicArc::hit) for a circle, [`PiecedArc::contact`](crate::pieced_arc::PiecedArc::contact) for an oval or a spline):
//! on an edge, or within the band of one of its ends, is the point on
//! the boundary ([`None`]); in the band of one refuses.
//!
//! # Grazing
//!
//! Past that, every reading is about one path ([`crate::ray_walk`]): a
//! closest crossing at a vertex, a tie with the closest crossing, a
//! crossing at the path's start or within the band of its corner, a
//! tangency of a leg with an edge (not of an edge with another curve that
//! what it is read across cuts from the torus, [`region::meetings`]), a
//! root or a component in band, or a
//! leg running along an edge grazes; a path that meets no edge gives nothing to read; and the next
//! is tried.
//!
//! # Predicates (meters)
//!
//! - `TorusRegionRead::FrameRadius`: `p`'s distance from the axis, on which
//!   every azimuth names a foot, and on a sheet an aimed path's corner's.
//!   A ring torus's station is not asked it: its ring holds it off the
//!   axis ([`TorusFaceRegion::contains_at_chart`]).
//! - `TorusRegionRead::At`: a crossing's place along its leg, from the
//!   leg's start, at the leg's radius.
//! - `TorusRegionRead::Corner`: a first leg's crossing, or an end of an
//!   edge on its circle, against its corner; on a sheet, a meridian's
//!   crossing or corner against its apex.
//! - `TorusRegionRead::Order`: two crossings' places along the path.
//! - `TorusRegionRead::Cross`: the sine between the leg and the edge's
//!   face side at the closest crossing, at the tube's radius.
//! - `TorusRegionRead::Component`: which of the two curves that a plane,
//!   or the sphere square to the torus along a parallel leg, cuts from the
//!   torus a root lies on, an edge's offset from a leg's plane it is
//!   parallel to, and a parallel's distance from a parallel leg, on the band
//!   padded by its own top.
//! - `geom_brep::OnSurfaceRead::LegClear`: how far a leg's nearer extreme
//!   stands from an edge's plane past what the edge stands off the
//!   torus. `geom_brep::OnSurfaceRead::EndClear`: a crossing's distance from
//!   its edge's end past what its reach may turn it.
//! - `curve_face_pose_*` and `curve_face_cross_*`: the roots, the
//!   plane door's class and their places (the curve × face pose's and
//!   crossing's rows).
//! - `TorusRegionRead`'s `Arc*`, `Spiric*` and `Spline*` rows: the
//!   boundary readings' rows.
//! - Where a spline edge crosses what it is read across along a leg, and
//!   where its ends lie against it, is the ring composite's (`spline_composite_*`,
//!   [`region::meetings`]).
//!
//! # Which bound makes each verdict sound
//!
//! A verdict is read only off a path whose every decision is definite;
//! every `Zero` below abandons the path and is never read as an answer,
//! and so does an edge on a leg's own circle. Where a leg meets an edge
//! is the crossing reading's root, sound under its own rows, on the curve
//! the component reads.
//!
//! - **an edge off the torus**: a leg read across an edge's plane crosses
//!   the torus's section by it, as far from the edge as the edge stands
//!   off the torus over the sine between the two. The root's reach holds
//!   both, and is read against the leg's start, its corner, the edge's
//!   ends and the other crossings, so a point between the section and the
//!   edge is on no path that decides
//!   ([`geom_brep::curve_pair::on_surface::OnSurface::meet`]). An edge read
//!   across a surface that holds the torus's normals along the leg (a
//!   meridian's plane, the sphere square to the torus along a parallel) is
//!   crossed where its foot crosses the leg, however far off it stands. By
//!   an equator the parallel's own plane holds them within one in 8, and
//!   the root's reach holds what it leaves
//!   ([`geom_brep::curve_pair::on_surface::Square::reach`]).
//! - **at, corner, order**: positions on circles, each an angle times the
//!   leg's radius — arc length, the metre a root's slack is bounded in.
//! - **cross**: a sine times the tube's radius, the displacement the
//!   crossing angle buys within one tube radius of the crossing.
//! - **a sheet's apex**: a meridian's crossing in the band of its apex is
//!   off the leg, not a graze, and is dropped before its plane section is
//!   asked, which cannot tell the meridian plane's two arcs apart on the
//!   axis ([`region::meetings`]). It is sound as the cone's apex end is: a
//!   crossing kept is decided short of the apex past the band, so closer
//!   than any crossing set aside there, and a leg left with none reads
//!   nothing. A root the section cannot tell short of the apex grazes. A
//!   corner or a corner's radius decided zero sets the path aside.

use geom_core::{Band, Decide, Margin, Point2, Point3, Vec3};

use geom_brep::curve_pair::on_surface::{Charted, SurfaceCurve};

use crate::UncrossableCarrier;
use crate::body::Body;
use crate::containment::ConicRows;
use crate::entity::FaceKey;
use crate::pieced_arc::ArcRows;
use crate::read_as::{AsStored, ReadAs};
use crate::region::{
    self, End, Fault, LegFamily, Legs, Paths, QueryFoot, Region, RegionEdge, RegionRefusal, Round,
    circle_edge_hit, pieced_edge_hit, spline_edge_hit,
};
use crate::solid_contain::PointInSolidError;
use crate::spiric_arc::SpiricArc;
use crate::spiric_oval::SpiricOval;

geom_core::decisions! {
    /// Where a point lies against a torus face's boundary.
    pub enum TorusRegionRead {
        /// A point is on the face's boundary, asked of every edge together.
        OnBoundary,
        /// Whether a point off the boundary is in the face, whichever ray
        /// read it.
        Read,
        /// The point stands off the axis, so its azimuth is one.
        FrameRadius,
        /// A leg meets a boundary corner.
        Corner,
        /// The point is on an edge.
        At,
        /// A leg crosses an edge.
        Component,
        /// Which of two crossings comes first.
        Order,
        /// Which way a leg crosses an edge.
        Cross,
        /// A circle edge's span holds the point.
        ArcSpan,
        /// A circle span's two readings disagree.
        ArcStraddle,
        /// A circle edge winds past a whole turn.
        ArcWound,
        /// The point is an end of a spiric edge.
        SpiricEnd,
        /// The point is clear of a piece of a spiric edge.
        SpiricClear,
        /// The point is on a spiric edge.
        SpiricOn,
        /// A piece of a spiric edge is a point within the band.
        SpiricLeaf,
        /// The point is an end of a spline edge.
        SplineEnd,
        /// The point is clear of a piece of a spline edge.
        SplineClear,
        /// The point is on a spline edge.
        SplineOn,
        /// A piece of a spline edge is a point within the band.
        SplineLeaf,
    }
}

/// A circle edge's boundary reading's rows (module docs).
const BOUNDARY: ConicRows<TorusRegionRead> = crate::rows::TORUS_REGION_CONIC;

/// An oval edge's boundary reading's rows (module docs).
const SPIRIC: ArcRows<TorusRegionRead> = crate::rows::TORUS_REGION_SPIRIC;

/// A spline edge's boundary reading's rows (module docs).
const SPLINE: ArcRows<TorusRegionRead> = crate::rows::TORUS_REGION_SPLINE;

/// A trimmed torus face's boundary: every edge of every loop, each with
/// the direction its loop traverses it.
#[derive(Clone, Debug)]
pub(crate) struct TorusFaceRegion<T: geom_core::Real> {
    /// The face's surface record, its key and torus: every leg is charted
    /// on it and every edge keyed by it. The fields below are read off it
    /// ([`Self::on`]).
    charted: Charted<T>,
    /// The torus's frame, as its surface holds it.
    frame: geom::Frame<T>,
    minor: T,
    /// A spindle sheet's apex height ([`geom::sheet_apex`]), where its
    /// meridians leave it; `None` on a ring torus, which has no apex.
    apex: Option<T>,
    /// The face's sense bit: `false` points its outward normal into the
    /// tube.
    sense: geom_brep::FaceSense,
    edges: Vec<Edge<T>>,
}

/// One boundary edge: a circle, an oval of a spiric, or a spline.
type Edge<T> = RegionEdge<T>;

/// One leg of a path, round a circle of the torus.
type Leg<T> = region::Leg<T, Round<T>>;

/// `face`'s region on its torus, or `None` when an edge of it is neither
/// a circle, a spiric nor a spline. A circle
/// or a spiric is taken as a plane section of this torus, and a spline as
/// a curve on it, unchecked: every such edge of a torus face is one at
/// rest (tier 3 places each edge on both its faces' carriers (at a dual,
/// [`crate::OverBase`]'s "A tier-3 premise at a dual")). A spline is read on
/// its certified carrier, and crossed by the curve × face table's ring
/// composite at the region's scalar ([`region::meetings`]).
///
/// `None` too where [`region::boundary`] reads a gap in the boundary.
///
/// # Errors
///
/// [`PointInSolidError::CorruptFace`] for a surface that is not a torus; a
/// face with no outline as [`region::boundary`] refuses it.
///
/// # Panics
///
/// Where `face`, a face the kernel enumerated, or a boundary edge's
/// curve does not resolve (D2 row 4): a torn
/// curve is not null scaffolding. The links hold at rest and, on the
/// reduction's working copies, by
/// [`crate::live::OPERATORS_KEEP_LINKS`].
pub(crate) fn torus_face_region<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Option<TorusFaceRegion<T>>, PointInSolidError> {
    torus_face_region_as::<AsStored, T>(body, face)
}

/// [`torus_face_region`], read as `A` takes the body.
///
/// # Errors
///
/// As [`torus_face_region`].
///
/// # Panics
///
/// As [`torus_face_region`].
pub(crate) fn torus_face_region_as<A: ReadAs<T, At: Decide>, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Option<TorusFaceRegion<A::At>>, PointInSolidError> {
    let corrupt = || PointInSolidError::CorruptFace { face };
    let f = body.proven_face(face);
    let surface = f
        .surface()
        .map_err(|_| PointInSolidError::PendingFace { face })?;
    let (geom::Surface::Torus { .. } | geom::Surface::Spindle { .. }) = surface else {
        return Err(corrupt());
    };
    let admits = &[
        geom::CurveKind::Circle,
        geom::CurveKind::Spiric,
        geom::CurveKind::Nurbs,
    ];
    let Some(edges) = region::boundary::<A, T>(body, face, admits)? else {
        return Ok(None);
    };
    Ok(Some(TorusFaceRegion::on(
        Charted::record(f.record().surface, &A::surface(surface)),
        f.sense(),
        edges,
    )))
}

impl<T: Decide> TorusFaceRegion<T> {
    /// The region on `charted`'s torus bounded by `edges`.
    ///
    /// # Panics
    ///
    /// Where `charted` is not a torus or a spindle sheet: the caller reads
    /// the record first.
    pub(crate) fn on(
        charted: Charted<T>,
        sense: geom_brep::FaceSense,
        edges: Vec<Edge<T>>,
    ) -> Self {
        let (frame, minor, apex) = match *charted.surface() {
            geom::Surface::Torus { frame, ring } => (frame, ring.minor_radius(), None),
            geom::Surface::Spindle { frame, sheet, .. } => {
                let (major_radius, minor_radius) = sheet.radii();
                (
                    frame,
                    minor_radius,
                    Some(geom::sheet_apex(major_radius, minor_radius).height),
                )
            }
            _ => unreachable!("a torus region is built on a torus or a sheet record"),
        };
        Self {
            charted,
            frame,
            minor,
            apex,
            sense,
            edges,
        }
    }

    /// Is `p`, a point on the torus, in the face: `Some(true)` inside,
    /// `Some(false)` outside, `None` on its boundary or, on a sheet, on or
    /// near its axis, where no foot reads it (module docs).
    ///
    /// # Errors
    ///
    /// [`RegionRefusal`]: `p` in the band of an edge, a ring torus off
    /// its convention or a point on its axis, a sheet's point in the band
    /// of its axis, no path decided
    /// ([`crate::ray_walk::walk`]), or an arc that bounds nothing.
    pub(crate) fn contains(&self, p: Point3<T>, band: Band) -> Result<Option<bool>, RegionRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        self.contains_beside(p, &[], band)
    }

    /// [`Self::contains`], beside points of the surface that this region
    /// has `placed` ([`region::Path::Joined`]).
    ///
    /// # Errors
    ///
    /// As [`Self::contains`].
    pub(crate) fn contains_beside(
        &self,
        p: Point3<T>,
        placed: &[region::Placed<T>],
        band: Band,
    ) -> Result<Option<bool>, RegionRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        if self.edges.is_empty() {
            return Ok(Some(true));
        }
        // A point on the axis has no foot of its own: every azimuth names
        // one. A ring torus's point there refuses. A sheet's point on or
        // near it (an apex, or within the band's zero of the axis) is left
        // unread, `None`: that is this door's contract with tier 3, whose
        // chart-singularity arm reads an apex's side by its own walk of the
        // face's cycles through the sheet's chart wherever the door does
        // not place it.
        let (x, y, _) = self.frame().local(p);
        let rho = (x.powi(2) + y.powi(2)).sqrt();
        if self.apex.is_none() {
            crate::validate::decide_positive(TorusRegionRead::FrameRadius, Margin::of(rho), band)
                .map_err(|e| RegionRefusal::Escalated(e.erased()))?;
        } else if crate::validate::decide(TorusRegionRead::FrameRadius, Margin::of(rho), band)
            .map_err(|e| RegionRefusal::Escalated(e.erased()))?
            == geom_core::Sign::Zero
        {
            return Ok(None);
        }
        let foot = QueryFoot::read(self.charted.surface(), p, band);
        self.contains_at_foot(foot, placed, band)
    }

    /// [`Self::contains`] for the station at `uv` of the face's own stored
    /// chart, its point the surface's evaluation there
    /// ([`QueryFoot::of_chart`]): a station a reader built from its chart,
    /// as [`crate::contain::Station`] holds it, one argument so the point
    /// cannot be handed apart from its coordinates. On a ring torus the
    /// axis is not asked and the chart is not read again:
    ///
    /// - **Off the axis by the ring's decision.** The surface holds a
    ///   [`geom::RingTorus`], whose convention was decided where it was
    ///   minted: `R > r`, so every point of its chart lies
    ///   `ρ = R + r·cos v ≥ R − r > 0` from the axis. Asking `ρ` again
    ///   would decide the ring's half once more (at the inner equator,
    ///   `ρ` is `R − r` itself), at the query's band rather than the
    ///   mint's: where `R − r` is in that band's zero the point's reading
    ///   refuses `Escalated` on a ring the mint decided, and the station
    ///   takes the mint's decision.
    /// - **The foot is the station's own**: its coordinates are `uv`, so
    ///   no chart inversion reads them back (`chart_point_on_axis`), and
    ///   a `u` past the chart's principal window is read where it stands.
    ///
    /// A spindle sheet (a horn's or a spindle's, holding an apex) holds
    /// no such decision: its station is read as any point is, the axis
    /// asked, its foot read ([`Self::contains`]).
    ///
    /// # Errors
    ///
    /// As [`Self::contains`].
    pub(crate) fn contains_at_chart(
        &self,
        uv: Point2<T>,
        band: Band,
    ) -> Result<Option<bool>, RegionRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        let station = QueryFoot::of_chart(self.charted.surface(), uv);
        match self.charted.surface() {
            geom::Surface::Torus { .. } if !self.edges.is_empty() => {
                self.contains_at_foot(station, &[], band)
            }
            _ => self.contains(station.at(), band),
        }
    }

    /// The region read from `foot`, a point of the surface off its axis,
    /// beside points it has `placed`: on the boundary, or by a walk.
    fn contains_at_foot(
        &self,
        foot: QueryFoot<T>,
        placed: &[region::Placed<T>],
        band: Band,
    ) -> Result<Option<bool>, RegionRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        if self.on_boundary(TorusRegionRead::OnBoundary, foot.at(), band)? {
            return Ok(None);
        }
        if region::slits_only(&self.edges) {
            return Ok(Some(true));
        }
        region::walk(self, foot, placed, band).map(Some)
    }

    fn frame(&self) -> geom::Frame<T> {
        self.frame
    }

    /// The parallel through `p`, run `forward` (the major angle
    /// increasing) or back: the tube's circle at `p`'s tube angle, on
    /// the tube side `p` lies on
    /// ([`Section::TubeSide`](geom_brep::curve_pair::on_surface::Section::TubeSide)).
    fn parallel(&self, p: QueryFoot<T>, forward: bool) -> Result<Leg<T>, Fault> {
        let curve = SurfaceCurve::parallel(&self.charted, p.uv(), forward)
            .and_then(|c| c.starting_at(p.at()));
        Ok(Leg::whole(Round::on(region::built(curve)?)))
    }

    /// The meridian through `p`, run `forward` (the minor angle
    /// increasing) or back: the tube's circle at `p`'s azimuth, whole on a
    /// ring torus and up to the apex it runs into on a sheet, an open end
    /// ([`End::open`]): past it the circle is on the spindle's other sheet.
    fn meridian(&self, p: QueryFoot<T>, forward: bool) -> Result<Leg<T>, Fault> {
        let curve = SurfaceCurve::meridian(&self.charted, p.uv(), forward)
            .and_then(|c| c.starting_at(p.at()));
        let course = Round::on(region::built(curve)?);
        Ok(Leg {
            course,
            // The corner's row: a crossing's arc length against where the
            // leg stops, as at a corner, the lever and the metre the same.
            end: self.apex_ahead(forward).map(|apex| End {
                place: course.arc(apex),
                row: TorusRegionRead::Corner.erased(),
                open: true,
            }),
        })
    }

    /// The apex a meridian run `forward` or back reaches, on a sheet:
    /// the minor angle increasing climbs the axis.
    fn apex_ahead(&self, forward: bool) -> Option<Point3<T>> {
        self.apex.map(|height| {
            let rise = if forward { height } else { -height };
            self.frame.origin() + self.frame.axis() * rise
        })
    }

    /// The unit chart normal at `y`.
    fn chart_normal(&self, y: Point3<T>) -> Vec3<T> {
        geom_brep::implicit_gradient(self.charted.surface(), y).normalize()
    }
}

impl<T: geom::StoresFoot> Region<T> for TorusFaceRegion<T> {
    fn edges(&self) -> &[Edge<T>] {
        &self.edges
    }

    fn edges_mut(&mut self) -> &mut Vec<Edge<T>> {
        &mut self.edges
    }

    /// A circle on its own carrier, an oval or a spline by its contact
    /// ([`PiecedArc::contact`](crate::pieced_arc::PiecedArc::contact)).
    fn on_edge(&self, edge: &Edge<T>, p: Point3<T>, band: Band) -> Result<bool, RegionRefusal> {
        match edge.carrier {
            geom::Curve3::Circle(..) => {
                circle_edge_hit(&edge.carrier, edge.turn.as_ref(), BOUNDARY, p, band)
            }
            geom::Curve3::Spiric { .. } => {
                let Some(oval) = SpiricOval::of(&edge.carrier) else {
                    unreachable!("a spiric carrier is an oval")
                };
                pieced_edge_hit(
                    &SpiricArc::new(oval, (edge.t0, edge.t1)),
                    edge,
                    (SPIRIC, UncrossableCarrier::Spiric),
                    p,
                    band,
                )
            }
            geom::Curve3::Nurbs(ref spline) => spline_edge_hit(spline, edge, SPLINE, p, band),
            _ => unreachable!("torus_face_region admits circles, spirics and splines only"),
        }
    }
}

impl<T: geom::StoresFoot> Paths<T> for TorusFaceRegion<T> {
    /// `p`'s parallel, or its meridian.
    fn single(
        &self,
        p: QueryFoot<T>,
        family: LegFamily,
        forward: bool,
        _: Band,
    ) -> Result<Leg<T>, Fault> {
        match family {
            LegFamily::Parallels => self.parallel(p, forward),
            LegFamily::Crossing => self.meridian(p, forward),
        }
    }

    /// A first leg from `p` to the corner at `target`'s major angle
    /// (`first` the parallels) or minor angle, then the other family's leg
    /// through the corner. On a sheet a first meridian that reaches its
    /// apex before the corner leaves the sheet, and a corner on the axis
    /// has no parallel: either sets the path aside.
    fn aimed(
        &self,
        p: QueryFoot<T>,
        target: Point3<T>,
        first: LegFamily,
        first_forward: bool,
        then_forward: bool,
        band: Band,
    ) -> Result<(Round<T>, End<T>, impl FnOnce() -> Result<Leg<T>, Fault>), Fault> {
        let surface = self.charted.surface();
        let (up, vp) = (p.uv().x, p.uv().y);
        let (leg, corner) = match first {
            LegFamily::Parallels => {
                let ut = QueryFoot::read(surface, target, band).uv().x;
                (
                    self.parallel(p, first_forward)?,
                    QueryFoot::of_chart(surface, geom_core::Point2::new(ut, vp)),
                )
            }
            LegFamily::Crossing => {
                let vt = region::level(surface, target, band);
                (
                    self.meridian(p, first_forward)?,
                    QueryFoot::of_chart(surface, geom_core::Point2::new(up, vt)),
                )
            }
        };
        let end = End {
            place: leg.course.arc(corner.at()),
            row: TorusRegionRead::Corner.erased(),
            open: false,
        };
        if let Some(apex) = leg.end {
            on_the_sheet(apex.place - end.place, geom_core::Handed(apex.row), band)?;
        }
        if self.apex.is_some() && first == LegFamily::Crossing {
            let (x, y, _) = self.frame().local(corner.at());
            on_the_sheet(
                (x.powi(2) + y.powi(2)).sqrt(),
                TorusRegionRead::FrameRadius,
                band,
            )?;
        }
        let then = move || match first {
            LegFamily::Parallels => self.meridian(corner, then_forward),
            LegFamily::Crossing => self.parallel(corner, then_forward),
        };
        Ok((leg.course, end, then))
    }
}

/// A sheet's aimed path kept where `margin`, a length, is decided
/// positive on `row`: set aside as a graze at zero.
fn on_the_sheet<N: geom_core::decision::Names, T: Decide>(
    margin: T,
    row: N,
    band: Band,
) -> Result<(), Fault> {
    match crate::validate::decide(row, Margin::of(margin), band)
        .map_err(|e| region::in_band(N::erase(e)))?
    {
        geom_core::Sign::Positive => Ok(()),
        geom_core::Sign::Zero | geom_core::Sign::Negative => Err(crate::ray_walk::RayFault::Graze),
    }
}

impl<T: geom::StoresFoot> Legs<T> for TorusFaceRegion<T> {
    type Course = Round<T>;

    type Row = TorusRegionRead;

    const AT: TorusRegionRead = TorusRegionRead::At;

    const READ: TorusRegionRead = TorusRegionRead::Read;

    const COMPONENT: TorusRegionRead = TorusRegionRead::Component;

    const SIDE_ROWS: (TorusRegionRead, TorusRegionRead) =
        (TorusRegionRead::Order, TorusRegionRead::Cross);

    fn lever(&self) -> T {
        self.minor
    }

    fn charted(&self) -> &Charted<T> {
        &self.charted
    }

    fn outward(&self, y: Point3<T>) -> Vec3<T> {
        geom_brep::OutwardNormal::from_chart(self.chart_normal(y), self.sense).vec()
    }

    fn outward_value(&self, y: Point3<T::Value>) -> Vec3<T::Value> {
        let surface = self.charted.surface().value_view();
        let normal = geom_brep::implicit_gradient(&surface, y).normalize();
        geom_brep::OutwardNormal::from_chart(normal, self.sense).vec()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
#[path = "leg_over_edge_rows.rs"]
mod leg_over_edge_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
#[path = "crest_leg_rows.rs"]
mod crest_leg_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
#[path = "off_leg_rows.rs"]
mod off_leg_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::entity::{EdgeKey, LoopKey};
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    use slotmap::KeyData;

    const R: f64 = 2.0;
    const MINOR: f64 = 0.5;

    /// A torus fixture's sine and cosine, from the workspace's pure-Rust
    /// `libm` ([`geom_core::Real`]): the same bits on every platform,
    /// where std's are the system's.
    fn sin_cos(x: f64) -> (f64, f64) {
        geom_core::Real::sin_cos(x)
    }

    /// The parallel at minor angle `v` of the torus `(R, r)` about `z`,
    /// run with the major angle (`forward`) or against it.
    fn parallel(v: f64, forward: bool, key: u64) -> Edge<f64> {
        let (s, c) = sin_cos(v);
        RegionEdge {
            edge: EdgeKey::from(KeyData::from_ffi(key)),
            r#loop: LoopKey::default(),
            cycle: 0,
            carrier: geom::Curve3::circle(
                Point3::new(0.0, 0.0, MINOR * s),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(R + MINOR * c),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            t0: 0.0,
            t1: TAU,
            turn: crate::region::fixture_turn(0.0, TAU),
            forward,
            slit: false,
            covered: Default::default(),
        }
    }

    /// **The torus less a slit holds every point off it**: two copies of
    /// the parallel at minor angle `1`, over `[0.1, 2π − 0.1]`, run
    /// opposite ways ([`crate::region::mark_slits`]). The point in its gap
    /// lies on its carrier, and every path from there meets the slit at
    /// one point of both its edges, or nothing.
    #[test]
    fn the_torus_less_a_slit_holds_every_point_off_it() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let span = |mut e: Edge<f64>, forward| {
            (e.t0, e.t1) = (0.1, TAU - 0.1);
            e.turn = crate::region::fixture_turn(e.t0, e.t1);
            e.forward = forward;
            e
        };
        let mut edges = vec![
            span(parallel(1.0, true, 1), true),
            span(parallel(1.0, false, 2), false),
        ];
        crate::region::mark_slits(&mut edges);
        let region = region(R, MINOR, edges);
        for (what, p, want) in [
            ("in the slit's gap", at(0.0, 1.0), Some(true)),
            ("off the slit", at(1.0, 2.0), Some(true)),
            ("on the slit", at(PI, 1.0), None),
        ] {
            assert_eq!(region.contains(p, b), Ok(want), "{what}");
        }
    }

    /// The region on the torus `(major, minor)` about `z` through the
    /// origin, its seam at `x`, bounded by `edges`.
    pub(super) fn region(major: f64, minor: f64, edges: Vec<Edge<f64>>) -> TorusFaceRegion<f64> {
        let torus = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        };
        TorusFaceRegion::on(
            Charted::record(Default::default(), &torus),
            geom_brep::FaceSense::ALONG,
            edges,
        )
    }

    /// The band of the torus between the minor angles `v0 < v1`, every
    /// major angle: its loops run CCW in the chart, so it lies to their
    /// left under the outward normal.
    fn band(v0: f64, v1: f64) -> TorusFaceRegion<f64> {
        region(
            R,
            MINOR,
            vec![parallel(v0, true, 1), parallel(v1, false, 2)],
        )
    }

    /// A spindle sheet `(big, 1)` on `frame`, its parallel at minor angle
    /// `v` over the major angles `us`, and its meridian at major angle `u`
    /// over the minor angles `vs`, each run `forward` along its parameter.
    struct Sheet {
        frame: geom::Frame<f64>,
        big: f64,
    }

    impl Sheet {
        fn plain(big: f64) -> Self {
            Self::on(
                big,
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            )
        }

        /// A frame no axis or seam of the world's holds.
        fn tilted(big: f64) -> Self {
            let axis = Vec3::new(0.3, -0.5, 0.81).normalize();
            let w = Vec3::new(1.0, 0.2, -0.1);
            let u_ref = (w - axis * w.dot(axis)).normalize();
            Self::on(big, Point3::new(1.7, -2.3, 0.45), axis, u_ref)
        }

        fn on(big: f64, origin: Point3<f64>, axis: Vec3<f64>, u_ref: Vec3<f64>) -> Self {
            Self {
                frame: geom::Frame::new(origin, axis, u_ref),
                big,
            }
        }

        fn apex(&self) -> geom::SheetApex<f64> {
            geom::sheet_apex(self.big, 1.0)
        }

        fn at(&self, u: f64, v: f64) -> Point3<f64> {
            let rho = self.big + v.cos();
            self.frame.at_local((rho * u.cos(), rho * u.sin(), v.sin()))
        }

        fn edge(
            &self,
            carrier: geom::Curve3<f64>,
            (t0, t1): (f64, f64),
            forward: bool,
            key: u64,
        ) -> Edge<f64> {
            RegionEdge {
                edge: EdgeKey::from(KeyData::from_ffi(key)),
                r#loop: LoopKey::default(),
                cycle: 0,
                carrier,
                t0,
                t1,
                turn: crate::region::fixture_turn(t0, t1),
                forward,
                slit: false,
                covered: Default::default(),
            }
        }

        fn parallel(&self, v: f64, us: (f64, f64), forward: bool, key: u64) -> Edge<f64> {
            let f = self.frame;
            let carrier = geom::Curve3::circle(
                f.at_local((0.0, 0.0, v.sin())),
                f.axis(),
                geom_core::Size::fixture(self.big + v.cos()),
                f.u_ref(),
            );
            self.edge(carrier, us, forward, key)
        }

        fn meridian(&self, u: f64, vs: (f64, f64), forward: bool, key: u64) -> Edge<f64> {
            let (f, radial) = (self.frame, self.frame.radial(u));
            let carrier = geom::Curve3::circle(
                f.origin() + radial * self.big,
                radial.cross(f.axis()),
                geom_core::Size::fixture(1.0),
                radial,
            );
            self.edge(carrier, vs, forward, key)
        }

        fn region(&self, edges: Vec<Edge<f64>>) -> TorusFaceRegion<f64> {
            let sheet = geom::Surface::Spindle {
                frame: self.frame,
                sheet: geom::SpindleSheet::fixture(self.big, 1.0, geom_core::Tol::witness()),
            };
            TorusFaceRegion::on(
                Charted::record(Default::default(), &sheet),
                geom_brep::FaceSense::ALONG,
                edges,
            )
        }
    }

    /// **A lemon's cap reads its side along the sheet, not past its
    /// apex** (`R = −1/2`, the cap above the parallel at `v = 1/5`, its
    /// top apex inside it). `p`'s meridian run up meets no edge before the
    /// apex, and reads nothing there; run on round the whole tube circle
    /// it would come back up through the other sheet and meet the rim from
    /// below, entering the cap, and read a point of it outside. Every point
    /// above the rim is in, every point below out, and the apex itself is
    /// left unread. Red if a sheet's meridian runs past its apex, or the
    /// sheet's reading answers at its axis.
    #[test]
    fn a_lemons_cap_reads_its_side_along_the_sheet() {
        let lemon = Sheet::plain(-0.5);
        let cap = lemon.region(vec![lemon.parallel(0.2, (0.0, TAU), true, 1)]);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let apex = lemon.apex();
        for u in [0.3, 2.0, 4.5] {
            let leg = cap
                .single(
                    foot(&cap, lemon.at(u, 0.6)),
                    LegFamily::Crossing,
                    true,
                    band,
                )
                .unwrap();
            assert!(
                region::read_leg(&cap, &leg, band).is_err(),
                "the meridian run up from ({u}, 0.6) reads nothing at the apex"
            );
            for v in [0.4, 0.6, 0.95 * apex.v] {
                assert_eq!(
                    cap.contains(lemon.at(u, v), band),
                    Ok(Some(true)),
                    "({u}, {v}) is in the cap"
                );
            }
            for v in [0.0, -0.6, -0.95 * apex.v] {
                assert_eq!(
                    cap.contains(lemon.at(u, v), band),
                    Ok(Some(false)),
                    "({u}, {v}) is below it"
                );
            }
        }
        assert_eq!(
            cap.contains(Point3::new(0.0, 0.0, apex.height), band),
            Ok(None),
            "the apex has no foot"
        );
    }

    /// **A meridian that meets an edge at its apex drops the meeting
    /// there and reads on**: a lemon wedge over the major angles
    /// `[0, 0.6]`, above a rim arc at `v₀ = −0.3·v*`, its two meridians
    /// running from the rim to the top apex, where they meet. A point
    /// below the rim reads out. Each leg up from it ends at the apex,
    /// where both meridians' roots lie and the section cannot tell the
    /// meridian plane's two arcs apart, so the roots are dropped before
    /// it is asked. Red if the section is asked first: every path grazes
    /// at the apex and the point refuses.
    #[test]
    fn a_meridian_drops_a_meeting_at_its_apex() {
        let lemon = Sheet::plain(-0.5);
        let (v0, top, a) = (-0.3 * lemon.apex().v, lemon.apex().v, 0.6);
        let wedge = lemon.region(vec![
            lemon.parallel(v0, (0.0, a), true, 1),
            lemon.meridian(a, (v0, top), true, 2),
            lemon.meridian(0.0, (v0, top), false, 3),
        ]);
        let band = Band::new(1e-9, 1e-8).unwrap();
        assert_eq!(
            wedge.contains(lemon.at(0.3, -0.6 * top), band),
            Ok(Some(false)),
            "below the rim"
        );
        assert_eq!(
            wedge.contains(lemon.at(0.3, 0.5 * top), band),
            Ok(Some(true)),
            "in the wedge"
        );
    }

    /// **A sheet face reads the side its chart says**, on a lemon and an
    /// apple on a tilted frame: a cap above a parallel, a band between two,
    /// a chart rectangle of two parallels and two meridians, and a wedge
    /// whose meridians end at the apex. Every point decided is decided
    /// right, and every point a hundredth of a radian clear of every edge
    /// and of the apexes is decided. Red on a wrong side anywhere, or a
    /// refusal or an unread point in the open.
    #[test]
    fn a_sheet_face_reads_the_side_its_chart_says() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for (what, big) in [("the lemon", -0.5), ("the apple", 0.4)] {
            let sheet = Sheet::tilted(big);
            let top = sheet.apex().v;
            let (v0, v1, a, b) = (-0.3 * top, 0.45 * top, 0.6, 2.4);
            type Truth = fn(f64, f64, [f64; 4]) -> bool;
            let faces: [(&str, Vec<Edge<f64>>, Truth); 4] = [
                (
                    "cap",
                    vec![sheet.parallel(v0, (0.0, TAU), true, 1)],
                    |_, v, [v0, ..]| v > v0,
                ),
                (
                    "band",
                    vec![
                        sheet.parallel(v0, (0.0, TAU), true, 1),
                        sheet.parallel(v1, (0.0, TAU), false, 2),
                    ],
                    |_, v, [v0, v1, ..]| v0 < v && v < v1,
                ),
                (
                    "rectangle",
                    vec![
                        sheet.parallel(v0, (a, b), true, 1),
                        sheet.meridian(b, (v0, v1), true, 2),
                        sheet.parallel(v1, (a, b), false, 3),
                        sheet.meridian(a, (v0, v1), false, 4),
                    ],
                    |u, v, [v0, v1, a, b]| a < u && u < b && v0 < v && v < v1,
                ),
                (
                    "wedge",
                    vec![
                        sheet.parallel(v0, (0.0, a), true, 1),
                        sheet.meridian(a, (v0, top), true, 2),
                        sheet.meridian(0.0, (v0, top), false, 3),
                    ],
                    |u, v, [v0, _, a, _]| 0.0 < u && u < a && v > v0,
                ),
            ];
            for (face, edges, truth) in faces {
                let region = sheet.region(edges);
                for i in 0..8 {
                    let u = f64::from(i) * TAU / 8.0 + 0.071;
                    for j in 0..9 {
                        let v = (-0.95 + f64::from(j) * 0.2375) * top;
                        let clear = [v0, v1, top, -top].iter().all(|&e| (v - e).abs() > 1e-2)
                            && [0.0, a, b].iter().all(|&e| (u - e).abs() > 1e-2);
                        let want = truth(u, v, [v0, v1, a, b]);
                        match region.contains(sheet.at(u, v), band) {
                            Ok(Some(got)) => assert_eq!(got, want, "{what} {face}: ({u}, {v})"),
                            other => {
                                assert!(!clear, "{what} {face}: ({u}, {v}) in the open: {other:?}")
                            }
                        }
                    }
                }
            }
        }
    }

    /// The verdicts `run` decided under `row`, counted off its log.
    fn decided_under(row: geom_core::Predicate, run: impl FnOnce()) -> usize {
        let log = geom_core::k_stats::Bracket::open();
        run();
        log.finish()
            .verdicts
            .iter()
            .filter(|v| v.predicate == row)
            .count()
    }

    /// **A ring torus's station is placed off its axis by its ring's
    /// decision, at its own coordinates.** Stations of the band between
    /// the minor angles 1 and 5 at the chart's own `(u, v)`, the inner
    /// equator `v = π` among them, where a point's axis distance is
    /// `R − r` itself: placed at the chart ([`TorusFaceRegion::contains_at_chart`])
    /// they answer as the point does ([`TorusFaceRegion::contains`]), and
    /// decide nothing under [`TorusRegionRead::FrameRadius`] or
    /// [`geom::ChartPointRead::OnAxis`], where the point's reading decides
    /// both. Red where a ring station asks the axis again, or reads its chart back.
    #[test]
    fn a_ring_torus_station_is_off_its_axis_by_the_ring() {
        const READ_BACK: geom_core::Predicate = geom::ChartPointRead::OnAxis.erased();
        let b = Band::new(1e-9, 1e-8).unwrap();
        let region = band(1.0, 5.0);
        let surface = Legs::charted(&region).surface().clone();
        for (u, v) in [(0.3, PI), (2.0, PI), (4.0, 3.0), (5.5, 4.5), (1.0, 0.5)] {
            let p = surface.eval(u, v);
            let uv = geom_core::Point2::new(u, v);
            let mut at_chart = None;
            let mut at_point = None;
            let mut asked = |row| {
                decided_under(row, || {
                    at_chart = Some(region.contains_at_chart(uv, b));
                })
            };
            assert_eq!(
                asked(TorusRegionRead::FrameRadius.erased()),
                0,
                "({u}, {v}): the axis asked again"
            );
            assert_eq!(asked(READ_BACK), 0, "({u}, {v}): the chart read back");
            let read = decided_under(TorusRegionRead::FrameRadius.erased(), || {
                at_point = Some(region.contains(p, b))
            });
            assert!(read > 0, "({u}, {v}): the point's reading asks the axis");
            let read = decided_under(READ_BACK, || at_point = Some(region.contains(p, b)));
            assert!(read > 0, "({u}, {v}): the point's chart is read back");
            assert_eq!(
                at_chart, at_point,
                "({u}, {v}): one answer at the chart and the point"
            );
        }
    }

    /// **A spindle sheet's station still asks its axis.** A sheet holds no
    /// ring's decision (its `R ≤ r`, an apex on the axis), so a station of
    /// its own chart is read as any point is: the axis asked under
    /// [`TorusRegionRead::FrameRadius`]. Red where the ring's skip reaches every
    /// torus kind.
    #[test]
    fn a_spindle_sheets_station_still_asks_its_axis() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        for big in [0.5, -0.5] {
            let sheet = Sheet::plain(big);
            let cap = sheet.region(vec![sheet.parallel(0.2, (0.0, TAU), true, 1)]);
            let (u, v) = (2.0, 0.6);
            let asked = decided_under(TorusRegionRead::FrameRadius.erased(), || {
                let _ = cap.contains_at_chart(geom_core::Point2::new(u, v), b);
            });
            assert!(asked > 0, "R = {big}: the sheet's station asks its axis");
        }
    }

    /// **A station's chart foot is the one the point's reading finds.**
    /// At stations of the ring torus's chart, `v = π` among them, the
    /// foot set from the station's own coordinates
    /// ([`QueryFoot::of_chart`]) holds the coordinates and the point
    /// [`QueryFoot::read`] reads off the station's point: equal to
    /// rounding, the coordinates modulo a turn. Red where the chart foot
    /// would read a different point than the door's own reading.
    #[test]
    fn a_stations_chart_foot_is_the_points_own_foot() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let region = band(1.0, 5.0);
        let surface = Legs::charted(&region).surface().clone();
        let turn = |a: f64, b: f64| {
            let d = (a - b).rem_euclid(TAU);
            d.min(TAU - d)
        };
        for (u, v) in [
            (0.3, PI),
            (2.0, PI),
            (4.0, 3.0),
            (5.5, 4.5),
            (1.0, 0.5),
            (6.0, 6.2),
        ] {
            let p = surface.eval(u, v);
            let chart = QueryFoot::of_chart(&surface, geom_core::Point2::new(u, v));
            let read = QueryFoot::read(&surface, p, b);
            assert!(
                turn(chart.uv().x, read.uv().x) < 1e-12 && turn(chart.uv().y, read.uv().y) < 1e-12,
                "({u}, {v}): coordinates {:?} against {:?}",
                chart.uv(),
                read.uv()
            );
            assert!(
                (chart.at() - read.at()).norm() < 1e-12,
                "({u}, {v}): points {:?} against {:?}",
                chart.at(),
                read.at()
            );
        }
    }

    /// `p`'s foot on the region's torus, as the door reads it.
    fn foot(region: &TorusFaceRegion<f64>, p: Point3<f64>) -> QueryFoot<f64> {
        QueryFoot::read(
            Legs::charted(region).surface(),
            p,
            Band::new(1e-9, 1e-8).unwrap(),
        )
    }

    /// The point at chart `(u, v)`.
    fn at(u: f64, v: f64) -> Point3<f64> {
        let ((su, cu), (sv, cv)) = (sin_cos(u), sin_cos(v));
        let rho = R + MINOR * cv;
        Point3::new(rho * cu, rho * su, MINOR * sv)
    }

    /// **A point joined to one already placed reads its own side**
    /// ([`region::Path::Joined`]): on a patch of the torus and off it. A
    /// path's meridian is a whole circle of the tube, so a band's rims are
    /// in the way of every one.
    #[test]
    fn a_point_joined_to_a_placed_one_reads_its_own_side() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let ((u0, u1), (v0, v1)) = ((0.3, 1.1), (0.4, 1.2));
        let along = |v, forward, key| Edge {
            t0: u0,
            t1: u1,
            turn: crate::region::fixture_turn(u0, u1),
            ..parallel(v, forward, key)
        };
        let round = |u, forward| Edge {
            forward,
            ..meridian_arc(u, (v0, v1))
        };
        let region = region(
            R,
            MINOR,
            vec![
                along(v0, true, 1),
                round(u1, true),
                along(v1, false, 2),
                round(u0, false),
            ],
        );
        let points: Vec<_> = [-2.0, 0.3, 0.5, 1.1, 2.6]
            .iter()
            .flat_map(|&v| [-2.0, 0.32, 0.7, 1.4].map(|u| at(u, v)))
            .collect();
        let joined = region::joined_as_alone(
            "patch",
            (&region, &points),
            |p, placed| region.contains_beside(p, placed, b),
            b,
        );
        assert!(joined > points.len(), "{joined} joined");
    }

    /// **A point off the torus reads as its foot**: ten times the band's
    /// escalation off along the tube's normal, every lattice point clear
    /// of the fillet band's rims reads the side its foot reads, and a
    /// point off a rim is on the boundary.
    #[test]
    fn a_point_off_the_torus_reads_as_its_foot() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let off = 10.0 * b.escalate();
        let region = band(FRAC_PI_2, PI);
        let normal = |u: f64, v: f64| Vec3::new(v.cos() * u.cos(), v.cos() * u.sin(), v.sin());
        for d in [off, -off] {
            for i in 0..12 {
                let u = f64::from(i) * TAU / 12.0 + 0.05;
                for j in 0..16 {
                    let v = f64::from(j) * TAU / 16.0 + 0.03;
                    let truth = v > FRAC_PI_2 && v < PI;
                    let p = at(u, v) + normal(u, v) * d;
                    assert_eq!(
                        region.contains(p, b),
                        Ok(Some(truth)),
                        "({u}, {v}) off by {d:e}"
                    );
                }
            }
            assert_eq!(
                region.contains(at(0.7, PI) + normal(0.7, PI) * d, b),
                Ok(None),
                "off the inner equator by {d:e}: on the boundary"
            );
        }
    }

    /// **A fillet's band reads across the tube's top circle.** The band
    /// from the top circle (`v = π/2`) to the inner equator (`v = π`), a
    /// fillet's shape: the top circle's plane is tangent to the torus
    /// along it, so no leg meets it at a simple root of that plane's
    /// residual, and a meridian leg reads it in the circle's own
    /// parameter. Every point of a lattice over the chart reads its side,
    /// on the top circle itself the boundary, and a micron either side of
    /// it its side.
    #[test]
    fn a_fillets_band_reads_across_the_top_circle() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let region = band(FRAC_PI_2, PI);
        for i in 0..12 {
            let u = f64::from(i) * TAU / 12.0 + 0.1;
            for j in 0..16 {
                let v = f64::from(j) * TAU / 16.0 + 0.05 - PI;
                let inside = (FRAC_PI_2..PI).contains(&v);
                assert_eq!(region.contains(at(u, v), b), Ok(Some(inside)), "({u}, {v})");
            }
            assert_eq!(
                region.contains(at(u, FRAC_PI_2), b),
                Ok(None),
                "u {u}: on the rim"
            );
            for (off, inside) in [(1e-6, true), (-1e-6, false)] {
                assert_eq!(
                    region.contains(at(u, FRAC_PI_2 + off), b),
                    Ok(Some(inside)),
                    "u {u}: {off:e} off the rim"
                );
            }
        }
    }
    /// The strip `0 < φ < φ₁` between two circles of one Villarceau
    /// family of the torus `(R, MINOR)`: the circle at family parameter
    /// `φ` is the one at `0` turned by `φ` about the axis.
    fn villarceau_strip(phi1: f64) -> TorusFaceRegion<f64> {
        let (c0, n0, e0) = villarceau_frame(R, MINOR);
        let circle = |phi: f64, forward: bool, key: u64| RegionEdge {
            edge: EdgeKey::from(KeyData::from_ffi(key)),
            r#loop: LoopKey::default(),
            cycle: 0,
            carrier: geom::Curve3::circle(
                Point3::origin() + turned(phi, c0),
                turned(phi, n0),
                geom_core::Size::fixture(R),
                turned(phi, e0),
            ),
            t0: 0.0,
            t1: TAU,
            turn: crate::region::fixture_turn(0.0, TAU),
            forward,
            slit: false,
            covered: Default::default(),
        };
        region(R, MINOR, vec![circle(0.0, true, 1), circle(phi1, false, 2)])
    }

    /// The family's circle at `φ = 0` on the torus `(major, minor)`: its
    /// centre, axis and `u_ref`.
    pub(super) fn villarceau_frame(major: f64, minor: f64) -> (Vec3<f64>, Vec3<f64>, Vec3<f64>) {
        let sa = minor / major;
        let ca = (1.0 - sa * sa).sqrt();
        (
            Vec3::new(0.0, minor, 0.0),
            Vec3::new(-sa, 0.0, ca),
            Vec3::new(ca, 0.0, sa),
        )
    }

    /// `v` turned by `phi` about `z`.
    pub(super) fn turned(phi: f64, v: Vec3<f64>) -> Vec3<f64> {
        let (s, c) = phi.sin_cos();
        Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z)
    }

    /// The family parameter of `p` on the torus: the `φ` whose circle
    /// holds it, in closed form. `p` lies in the plane of circle `φ`
    /// where `n(φ)·w = ca·w_z − sa·ρ·cos(φ − θ)` vanishes, at
    /// `φ = θ ± acos(ca·w_z / (sa·ρ))`. That cosine is at most one on
    /// the torus, and is one where a bitangent plane touches it: a
    /// double root, which no sign change brackets. Of the two planes
    /// through `p`, the one whose family circle holds `p` is kept. A
    /// rounding of the cosine near one moves the root by its square
    /// root, so the circle is asked to hold `p` within `10⁻⁶`, far
    /// inside the `10⁻⁴` the strip's readers keep off its edges.
    fn villarceau_family(p: Point3<f64>) -> f64 {
        let (c0, n0, _) = villarceau_frame(R, MINOR);
        let w = p - Point3::origin();
        let (theta, rho) = (w.y.atan2(w.x), w.x.hypot(w.y));
        let half = (n0.z * w.z / (-n0.x * rho)).clamp(-1.0, 1.0).acos();
        let on = |phi: f64| ((w - turned(phi, c0)).norm() - R).abs();
        let best = [theta + half, theta - half]
            .map(|phi| (on(phi), phi.rem_euclid(TAU)))
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        assert!(best.0 < 1e-6, "no family circle holds {p:?}: {best:?}");
        best.1
    }

    /// **A strip between two Villarceau circles reads its side at random
    /// points** (a counterexample search: the seed varies and is logged,
    /// the count rides `CAD_FUZZ_EFFORT`). The circles of one family, at
    /// family parameters `0` and `φ₁`, bound the strip `0 < φ < φ₁`;
    /// each point's parameter is [`villarceau_family`]'s, and every
    /// answer is that membership.
    #[test]
    fn a_villarceau_strip_reads_its_side_at_random_points() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        for phi1 in [0.7, 2.5, 4.0] {
            let region = villarceau_strip(phi1);
            let (mut agree, mut wrong) = (0, Vec::new());
            let mut rng = test_utils::fuzz::start("torus_region_villarceau");
            let mut rnd = || rng.unit();
            for _ in 0..test_utils::fuzz::scaled(60) {
                let (u, v) = (rnd() * TAU, rnd() * TAU);
                let p = at(u, v);
                let f = villarceau_family(p);
                if f.min(TAU - f) < 1e-4 || (f - phi1).abs() < 1e-4 {
                    continue;
                }
                let inside = f < phi1;
                match region.contains(p, b) {
                    Ok(Some(got)) if got == inside => agree += 1,
                    Ok(Some(got)) => wrong.push((u, v, got)),
                    _ => {}
                }
            }
            assert!(
                wrong.is_empty() && agree > 0,
                "φ₁ {phi1}: {agree} right, wrong at {wrong:?} ({})",
                test_utils::fuzz::replay()
            );
        }
    }

    /// **A point where a bitangent plane touches the torus reads the
    /// strip's side**: the chart point seed `0xaaece85fd941a95f` drew for
    /// [`a_villarceau_strip_reads_its_side_at_random_points`]. Its two
    /// plane roots lie `2·10⁻⁴` apart, inside one step of a sign scan;
    /// the family circle that holds it is the one at `φ ≈ 0.5332`,
    /// inside the strip to `0.7`.
    #[test]
    fn a_bitangent_point_reads_the_strips_side() {
        let p = at(3.674_920_436_474_422, 4.459_602_276_695_849);
        let f = villarceau_family(p);
        assert!((f - 0.533_2).abs() < 1e-4, "family parameter {f}");
        assert_eq!(
            villarceau_strip(0.7).contains(p, Band::new(1e-9, 1e-8).unwrap()),
            Ok(Some(true))
        );
    }
    /// **The Villarceau strip reads its side near its edges**: at points
    /// `10⁻⁷` to `0.1` rad of family parameter either side of each edge
    /// circle, and at the strip's middle, on four tori (the donut, a fat
    /// one, the wide ring and a thin tube), every answer is the side, and
    /// at least three in four of them answer (the thin tube reads four in
    /// five).
    #[test]
    fn a_villarceau_strip_reads_its_side_near_its_edges() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        for (big, small) in [(2.0_f64, 0.5_f64), (2.0, 1.9), (100.0, 1.0), (1.0, 0.05)] {
            let sa = small / big;
            let ca = (1.0 - sa * sa).sqrt();
            let rot = |phi: f64, v: Vec3<f64>| {
                let (s, c) = phi.sin_cos();
                Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z)
            };
            let c0 = Vec3::new(0.0, small, 0.0);
            let n0 = Vec3::new(-sa, 0.0, ca);
            let e0 = Vec3::new(ca, 0.0, sa);
            let circle = |phi: f64, forward: bool, key: u64| RegionEdge {
                edge: EdgeKey::from(KeyData::from_ffi(key)),
                r#loop: LoopKey::default(),
                cycle: 0,
                carrier: geom::Curve3::circle(
                    Point3::origin() + rot(phi, c0),
                    rot(phi, n0),
                    geom_core::Size::fixture(big),
                    rot(phi, e0),
                ),
                t0: 0.0,
                t1: TAU,
                turn: crate::region::fixture_turn(0.0, TAU),
                forward,
                slit: false,
                covered: Default::default(),
            };
            let point = |phi: f64, t: f64| {
                let (s, c) = t.sin_cos();
                let y = n0.cross(e0);
                Point3::origin() + rot(phi, c0 + (e0 * c + y * s) * big)
            };
            for phi1 in [0.7, 4.0] {
                let region = region(
                    big,
                    small,
                    vec![circle(0.0, true, 1), circle(phi1, false, 2)],
                );
                let (mut a, mut r, mut wrong) = (0, 0, vec![]);
                for k in 0..40 {
                    let t = 0.05 + TAU * f64::from(k) / 40.0;
                    for delta in [1e-7, 1e-5, 1e-3, 0.1] {
                        for phi in [delta, -delta, phi1 - delta, phi1 + delta, phi1 * 0.5] {
                            let p = point(phi, t);
                            let inside = phi > 0.0 && phi < phi1;
                            match region.contains(p, b) {
                                Ok(Some(got)) if got == inside => a += 1,
                                Ok(Some(got)) => wrong.push((phi, t, got)),
                                _ => r += 1,
                            }
                        }
                    }
                }
                assert!(
                    wrong.is_empty() && a >= 3 * r,
                    "({big}, {small}), φ₁ {phi1}: {a} right, {r} refused, wrong at {wrong:?}"
                );
            }
        }
    }

    /// **The axis is decided where the region is read, not premised.** A
    /// point on the axis refuses under `TorusRegionRead::FrameRadius`, where
    /// no foot is its own; the ring torus with the same band answers.
    /// The ring is the surface's (`geom::RingTorus`), and asked nothing
    /// here.
    #[test]
    fn the_region_decides_the_axis() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let refusal = |major: f64, minor: f64, p: Point3<f64>| {
            let region = region(major, minor, band(0.3, 1.0).edges);
            match region.contains(p, b) {
                Err(RegionRefusal::Escalated(diag)) => diag.predicate,
                other => panic!("({major}, {minor}) at {p:?}: {other:?}"),
            }
        };
        assert_eq!(
            refusal(R, MINOR, Point3::new(0.0, 0.0, 0.2)),
            Some(TorusRegionRead::FrameRadius.erased())
        );
        assert!(
            band(0.3, 1.0).contains(at(0.4, 0.6), b).is_ok(),
            "a ring torus answers"
        );
    }

    /// A region on the torus `(R, r)` about `z` whose one edge is `edge`.
    fn holding(edge: Edge<f64>) -> TorusFaceRegion<f64> {
        region(R, MINOR, vec![edge])
    }

    /// The circle `center + radius(û cos θ + (axis × û) sin θ)` over
    /// `(t0, t1)`, run forward.
    fn arc(
        center: Point3<f64>,
        axis: Vec3<f64>,
        radius: f64,
        u_ref: Vec3<f64>,
        (t0, t1): (f64, f64),
    ) -> Edge<f64> {
        RegionEdge {
            edge: EdgeKey::from(KeyData::from_ffi(9)),
            r#loop: LoopKey::default(),
            cycle: 0,
            carrier: geom::Curve3::Circle(geom::Circle::new(
                geom::Frame::new(center, axis, u_ref),
                geom_core::Size::fixture(radius),
            )),
            t0,
            t1,
            turn: crate::region::fixture_turn(t0, t1),
            forward: true,
            slit: false,
            covered: Default::default(),
        }
    }

    /// The meridian at major angle `u`, minor angle over `vs`.
    fn meridian_arc(u: f64, vs: (f64, f64)) -> Edge<f64> {
        let (s, c) = sin_cos(u);
        let radial = Vec3::new(c, s, 0.0);
        arc(
            Point3::origin() + radial * R,
            radial.cross(Vec3::new(0.0, 0.0, 1.0)),
            MINOR,
            radial,
            vs,
        )
    }

    /// **A meridian leg keeps the crossing on its own meridian.** A rim
    /// circle (the top circle, read in its own parameter) meets the
    /// meridian leg's plane at the leg's major angle and the opposite
    /// one; only the first is a crossing, and it lands where the leg is.
    #[test]
    fn a_meridian_leg_keeps_its_own_meridians_crossing() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let top = parallel(FRAC_PI_2, true, 1);
        let region = holding(top.clone());
        for u in [0.3, 2.0, 4.4] {
            let leg = region.meridian(foot(&region, at(u, 2.0)), true).unwrap();
            let got = region::landings(&region, &top, &leg, b).unwrap();
            assert_eq!(got.len(), 1, "u {u}: {got:?}");
            assert!(
                (got[0].0.into_parts().0 - at(u, FRAC_PI_2)).norm() < 1e-12,
                "u {u}: {got:?}"
            );
        }
    }

    /// **A meridian meets a parallel by the tube's top circle once, and
    /// decides.** Parallels `3e-5` either side of the top circle
    /// (`v = π/2 ± 3e-5`): their planes are within `r·(3e-5)²/2` of
    /// tangent to the meridian, so the meridian is read across nothing
    /// but its own plane, which every parallel crosses square. Each
    /// meridian leg meets each such parallel once, at its own azimuth,
    /// and the path reads the band between them.
    #[test]
    fn a_meridian_meets_a_parallel_by_the_top_circle_once() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        for v in [FRAC_PI_2 - 3e-5, FRAC_PI_2 + 3e-5] {
            let edge = parallel(v, true, 1);
            let region = holding(edge.clone());
            for (u, from) in [(0.3, 2.0), (2.0, 0.4), (4.4, -2.5)] {
                let leg = region.meridian(foot(&region, at(u, from)), true).unwrap();
                let got = region::landings(&region, &edge, &leg, b);
                let Ok(got) = got else {
                    panic!("v {v}, u {u}: the meridian reads the parallel: {got:?}")
                };
                assert_eq!(got.len(), 1, "v {v}, u {u}: {got:?}");
                assert!(
                    (got[0].0.into_parts().0 - at(u, v)).norm() < 1e-12,
                    "v {v}, u {u}: {got:?}"
                );
            }
        }
        let fillet = band(FRAC_PI_2 + 3e-5, PI);
        for (u, v, inside) in [(0.3, 2.0, true), (1.0, 1.0, false), (5.0, 3.0, true)] {
            assert_eq!(fillet.contains(at(u, v), b), Ok(Some(inside)), "({u}, {v})");
        }
    }

    /// **A parallel leg keeps the crossing on the edge's own meridian.** A
    /// meridian arc's plane holds the axis, so a parallel meets it at the
    /// arc's major angle and the opposite one, which lies on the mirror
    /// meridian and is no crossing of the arc. The arc runs past the inner
    /// equator, where the mirror crossing's nearest point of the arc's
    /// circle is, so the arc's span does not drop that crossing and only
    /// its side of the axis does.
    #[test]
    fn a_parallel_leg_keeps_the_edges_own_meridian() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let side = meridian_arc(1.0, (-1.2, 3.8));
        let region = holding(side.clone());
        for v in [-0.9, 0.3, 1.0] {
            let leg = region.parallel(foot(&region, at(0.2, v)), true).unwrap();
            let got = region::landings(&region, &side, &leg, b).unwrap();
            assert_eq!(got.len(), 1, "v {v}: {got:?}");
            assert!(
                (got[0].0.into_parts().0 - at(1.0, v)).norm() < 1e-12,
                "v {v}: {got:?}"
            );
        }
    }

    /// **A parallel leg near the crest still lands on a meridian.** A
    /// parallel's own plane is tangent to the torus along the crest, so
    /// near it a meridian arc read across the parallel's plane meets it at
    /// a graze the band cannot part, within about `√(Kε/r)` of the crest.
    /// Read the other way, the parallel across the meridian's plane,
    /// which it crosses square, it lands once at the arc's azimuth. The
    /// arc `u = 1`, `v ∈ (0.5, 2.6)`, against parallels `d` below the
    /// crest down to `1e-7`.
    #[test]
    fn a_parallel_leg_near_the_crest_lands_on_a_meridian() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let side = meridian_arc(1.0, (0.5, 2.6));
        let region = holding(side.clone());
        for d in [1e-4, 1e-5, 1e-6, 1e-7] {
            let v = core::f64::consts::FRAC_PI_2 - d;
            let leg = region.parallel(foot(&region, at(0.2, v)), true).unwrap();
            let got = region::landings(&region, &side, &leg, b);
            let Ok(got) = got else {
                panic!("d {d:e}: the parallel reads the meridian: {got:?}")
            };
            assert_eq!(got.len(), 1, "d {d:e}: {got:?}");
            assert!(
                (got[0].0.into_parts().0 - at(1.0, v)).norm() < 1e-12,
                "d {d:e}: {got:?}"
            );
        }
    }

    /// **A point just past the crest, beside a corner, reads its side off
    /// the first path aimed along its parallel**, the fifth of the schedule,
    /// after the four legs of its own. The patch
    /// `0.4 < u < 2.9`, `0.3 < v < π/2` ends at the crest, and the point
    /// stands `1.1e-8` or more past it, over ten times the band, and
    /// `3e-10` past the corner's meridian, inside it. So neither meridian
    /// leg reads it. Its parallel lies in the crest's own plane to `1e-16`
    /// and never comes nearer than that `1.1e-8` to the crest: read as
    /// running along it, every path of the schedule is set aside.
    #[test]
    fn a_point_past_the_crest_beside_a_corner_reads_its_side_at_once() {
        let b = Band::new(5e-10, 1e-9).unwrap();
        let (us, vs) = ((0.4, 2.9), (0.3, FRAC_PI_2));
        let mut sides = [meridian_arc(us.1, vs), meridian_arc(us.0, vs)];
        sides[1].forward = false;
        for (side, key) in sides.iter_mut().zip([3, 4]) {
            side.edge = EdgeKey::from(KeyData::from_ffi(key));
        }
        let mut edges = vec![
            parallel_arc(vs.0, us, true, 1),
            parallel_arc(vs.1, us, false, 2),
        ];
        edges.extend(sides);
        let region = region(R, MINOR, edges);
        for off in [1.1e-8, 2.2e-8, 3.3e-8, 1e-6] {
            for u in [us.0 - 3e-10 / R, us.0 + 3e-10 / R, us.1 + 3e-10 / R] {
                let p = at(u, vs.1 + off / MINOR);
                assert_eq!(region.contains(p, b), Ok(Some(false)), "{off:e} off at {u}");
                let tried = region::schedule(&region)
                    .position(|path| region::read_path(&region, foot(&region, p), path, b).is_ok());
                assert_eq!(tried, Some(4), "{off:e} off at {u}: the paths set aside");
            }
        }
    }

    /// **A leg slips through no corner beside an edge that stands off the
    /// torus.** A patch over `0.4 < u < 2` whose lower parallel stands `n`
    /// bands off along the normal and `t` over the leg, its meridians ending
    /// `l` over the leg and `r` under it, each end within the band of one vertex
    /// that is within the band of the parallel's. The leg passes under the one
    /// and over the other. From a point well outside the patch it must not read
    /// inside.
    ///
    /// Read by its distance from the leg alone, the parallel is past the band
    /// and called clear, and the leg then meets the far meridian from within.
    #[test]
    fn a_leg_slips_through_no_corner_beside_an_edge_off_the_torus() {
        let b = 1e-9;
        let band = Band::new(0.5 * b, b).unwrap();
        let corners = [
            (0.99, 0.2, 1.6, -1.25),
            (1.0, 0.7, 1.6, -1.02),
            (0.99, 0.3, 1.6, -1.3),
            (0.9, 0.5, 1.6, -1.1),
            (0.0, 1.05, 1.1, -0.9),
            (0.0, 0.2, 1.6, -1.25),
        ];
        for (n, t, l, r) in corners {
            for v0 in [0.0, 0.8, FRAC_PI_2, 2.0] {
                for off in [n, -n] {
                    let (us, v1) = ((0.4, 2.0), v0 + 1.0);
                    let over = |bands: f64| v0 + bands * b / MINOR;
                    let mut low = parallel_arc(over(t), us, true, 1);
                    let (sin, cos) = sin_cos(over(t));
                    let tube = MINOR + off * b;
                    low.carrier = geom::Curve3::circle(
                        Point3::new(0.0, 0.0, tube * sin),
                        Vec3::new(0.0, 0.0, 1.0),
                        geom_core::Size::fixture(R + tube * cos),
                        Vec3::new(1.0, 0.0, 0.0),
                    );
                    let mut left = meridian_arc(us.0, (over(l), v1));
                    left.forward = false;
                    let region = region(
                        R,
                        MINOR,
                        vec![
                            low,
                            meridian_arc(us.1, (over(r), v1)),
                            parallel_arc(v1, us, false, 3),
                            left,
                        ],
                    );
                    let got = region.contains(at(-1.0, v0), band);
                    assert_ne!(got, Ok(Some(true)), "{off} off, {t}, {l}, {r} at v {v0}");
                }
            }
        }
    }

    /// **A leg ending in band of an edge's plane sets the path aside.** A
    /// parallel leg read across a meridian arc's plane, bounded so its end
    /// lies `5e-9` (in the band's gap) short of that plane: the leg's
    /// crossing is read round its whole turn, and where it stands against
    /// the leg's end is the path's one reading ([`region::Leg::place`]),
    /// in band, never placed short of the end or past it.
    #[test]
    fn a_leg_ending_in_band_of_an_edges_plane_sets_the_path_aside() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let side = meridian_arc(1.0, (-1.2, 1.2));
        let region = holding(side.clone());
        let v = 0.3;
        let mut leg = region.parallel(foot(&region, at(0.2, v)), true).unwrap();
        let rho = R + MINOR * f64::cos(v);
        leg.end = Some(region::End {
            place: rho * 0.8 - 5e-9,
            row: <TorusFaceRegion<f64> as Legs<f64>>::AT.erased(),
            open: false,
        });
        let got = region::landings(&region, &side, &leg, b).unwrap();
        let [(at, _, _)] = &got[..] else {
            panic!("one landing: {got:?}")
        };
        let (y, reach) = at.into_parts();
        let placed = leg
            .values()
            .place(y, reach, <TorusFaceRegion<f64> as Legs<f64>>::AT, b);
        assert!(
            matches!(&placed, Err(crate::ray_walk::RayFault::InBand(_))),
            "{placed:?}"
        );
    }

    /// **A parallel edge is read against a parallel leg by the distance
    /// between the two, and escalates in band of it.** `g` is in the band's
    /// gap. By the outer equator an edge `g` over the leg's plane is `g` from
    /// the leg: whether it lies in that plane is no reading the band can
    /// call, and the path is set aside on that margin, never read as no
    /// crossing. By the tube's top, whose plane touches the torus along the
    /// leg, an edge `g` under it is `√(2·r·g)`, some `7e-5`, from the leg,
    /// and is no crossing of it.
    #[test]
    fn a_parallel_edge_is_read_by_its_distance_from_a_parallel_leg() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let g = 0.5 * (b.zero() + b.escalate());
        let read = |edge_v: f64, leg_v: f64| {
            let edge = parallel(edge_v, true, 9);
            let region = holding(edge.clone());
            let leg = region.parallel(foot(&region, at(0.3, leg_v)), true);
            region::landings(&region, &edge, &leg.unwrap(), b)
        };
        let got = read((g / MINOR).asin(), 0.0);
        assert!(
            matches!(
                &got,
                Err(crate::ray_walk::RayFault::InBand(RegionRefusal::Escalated(diag)))
                    if diag.predicate == Some(geom_brep::EdgeFacePose::PlaneOffset.erased())
            ),
            "by the equator: {got:?}"
        );
        let got = read((1.0 - g / MINOR).asin(), FRAC_PI_2);
        assert!(
            matches!(&got, Ok(none) if none.is_empty()),
            "by the top: {got:?}"
        );
    }

    /// **A leg keeps the crossing on the edge's own oval.** The plane
    /// `x = 1` cuts the torus in two ovals, `y > 0` and `y < 0`; an arc of
    /// the first is crossed by the outer equator once, at `y > 0`. The
    /// `(Spiric, Plane)` route is unbuilt, so the leg is read across the
    /// oval's plane.
    #[test]
    fn a_leg_keeps_the_crossing_on_the_edges_own_oval() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let oval = RegionEdge {
            edge: EdgeKey::from(KeyData::from_ffi(9)),
            r#loop: LoopKey::default(),
            cycle: 0,
            carrier: geom::Curve3::Spiric {
                frame: geom::Frame::new(
                    Point3::origin(),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                ring: geom::RingTorus::fixture(R, MINOR, geom_core::Tol::witness()),
                offset: 1.0,
            },
            t0: -2.5,
            t1: 2.5,
            turn: crate::region::fixture_turn(-2.5, 2.5),
            forward: true,
            slit: false,
            covered: Default::default(),
        };
        let region = holding(oval.clone());
        for p in [at(0.2, 0.0), at(2.0, 0.4), at(3.5, -0.3)] {
            let leg = region.parallel(foot(&region, p), true).unwrap();
            let got = region::landings(&region, &oval, &leg, b).unwrap();
            assert_eq!(got.len(), 1, "{p:?}: {got:?}");
            assert!(
                got[0].0.into_parts().0.y > 0.0 && (got[0].0.into_parts().0.x - 1.0).abs() < 1e-12,
                "{p:?}: {got:?}"
            );
        }
    }

    /// **A crossing at an edge's end reads no side there.** A meridian leg
    /// through the start of a parallel arc meets it at its end: the
    /// landing is sideless, so a path whose closest crossing it is grazes
    /// instead of reading the side of the arc's interior.
    #[test]
    fn a_crossing_at_an_edges_end_is_sideless() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let rim = arc(
            Point3::new(0.0, 0.0, MINOR * 0.5f64.sin()),
            Vec3::new(0.0, 0.0, 1.0),
            R + MINOR * 0.5f64.cos(),
            Vec3::new(1.0, 0.0, 0.0),
            (0.0, 1.0),
        );
        let region = holding(rim.clone());
        let leg = region.meridian(foot(&region, at(0.0, 1.4)), false).unwrap();
        let got = region::landings(&region, &rim, &leg, b).unwrap();
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].2, "the arc's end is sideless: {got:?}");
        let inner = region.meridian(foot(&region, at(0.5, 1.4)), false).unwrap();
        let got = region::landings(&region, &rim, &inner, b).unwrap();
        assert!(
            got.len() == 1 && !got[0].2,
            "the arc's interior reads its side: {got:?}"
        );
        // A path whose only crossing is that end grazes.
        assert!(matches!(
            region::read_path(
                &region,
                foot(&region, at(0.0, 1.4)),
                region::Path::Single {
                    family: LegFamily::Crossing,
                    forward: false
                },
                b
            ),
            Err(crate::ray_walk::RayFault::Graze)
        ));
    }

    /// **A point near an edge is read by its distance from it, before
    /// any path.** Round the fillet band's rim, a point within the band's
    /// zero of it is on the boundary and one in the band refuses, whatever
    /// a path from it would read.
    #[test]
    fn a_point_near_an_edge_is_read_before_any_path() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let region = band(FRAC_PI_2, PI);
        for i in 0..24 {
            let u = f64::from(i) * TAU / 24.0 + 0.01;
            for off in [-1.6e-9, -0.8e-9, 0.8e-9, 1.6e-9] {
                assert_eq!(
                    region.contains(at(u, FRAC_PI_2 + off), b),
                    Ok(None),
                    "u {u}: {off:e} off the rim"
                );
            }
            for off in [-8e-9, 6e-9] {
                assert!(
                    matches!(
                        region.contains(at(u, FRAC_PI_2 + off), b),
                        Err(RegionRefusal::Escalated(diag))
                            if diag.predicate == Some(geom::CarrierRead::Gap.erased())
                    ),
                    "u {u}: {off:e} off the rim"
                );
            }
        }
    }

    /// **Null scaffolding is stepped over**: a wall with a null edge
    /// fanned into its outer loop has the same region as the wall
    /// without it, where an uncertified edge between two points has
    /// none: the same null edge with its far end parted.
    #[test]
    fn a_walls_null_edge_bounds_nothing() {
        let wall = || {
            crate::boxes::tests::torus_wall(
                Point3::origin(),
                Vec3::unit_z(),
                Vec3::unit_x(),
                R,
                MINOR,
                (0.3, 1.9),
                (-0.7, 0.8),
            )
        };
        let (body, face) = wall();
        let (mut nulled, nulled_face) = wall();
        crate::region::with_null_edge(&mut nulled, nulled_face);
        let plain = torus_face_region(&body, face).unwrap().unwrap();
        // The null edge stepped over, not refused.
        let held = torus_face_region(&nulled, nulled_face).unwrap().unwrap();
        assert_eq!(held.edges.len(), plain.edges.len(), "the same boundary");
        let b = Band::new(1e-9, 1e-8).unwrap();
        for (u, v) in [(1.0, 0.0), (1.0, 1.5), (2.5, 0.0)] {
            let got = held.contains(at(u, v), b);
            assert!(
                matches!(got, Ok(Some(_))),
                "a definite reading at ({u}, {v})"
            );
            assert_eq!(got, plain.contains(at(u, v), b), "at ({u}, {v})");
        }
        crate::region::part_null_edge(&mut nulled, at(1.0, 0.0));
        assert!(
            matches!(torus_face_region(&nulled, nulled_face), Ok(None)),
            "a parted null edge is a gap in the boundary"
        );
    }

    /// The parallel at minor angle `v` over the major angles `us`.
    fn parallel_arc(v: f64, us: (f64, f64), forward: bool, key: u64) -> Edge<f64> {
        let (s, c) = sin_cos(v);
        let mut e = arc(
            Point3::new(0.0, 0.0, MINOR * s),
            Vec3::new(0.0, 0.0, 1.0),
            R + MINOR * c,
            Vec3::new(1.0, 0.0, 0.0),
            us,
        );
        e.forward = forward;
        e.edge = EdgeKey::from(KeyData::from_ffi(key));
        e
    }

    /// **A torus face's answer about the band's zero depends on no chart
    /// frame.** The patch `0.4 < u < 2.9`, `−0.5 < v < 0.8`, two parallels
    /// and two meridians, is read on the six frames of
    /// [`geom::test_support::CHART_FRAMES`] (the axis flipped on one), at
    /// 60 stations along each edge, at `±5e-10`, `±1e-9` and `±5e-9` off
    /// it, 1440 queries, and every frame answers as the first. (The
    /// measurement on the row read 2400, adding `±1e-8` and `±2e-8`: at
    /// `±1e-8` the legs, built from the chart's coordinates, still answer
    /// by frame, filed.)
    #[test]
    fn a_torus_faces_answer_about_the_bands_zero_depends_on_no_chart_frame() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let regions = patch_on_frames();
        let class = crate::region::refusal_class;
        for (what, p) in patch_edge_queries(&[-5e-9, -1e-9, -5e-10, 5e-10, 1e-9, 5e-9]) {
            let first = class(regions[0].contains(p, band));
            for (k, region) in regions.iter().enumerate().skip(1) {
                assert_eq!(class(region.contains(p, band)), first, "frame {k}: {what}");
            }
        }
    }

    /// **A torus face's circle legs start at the query's closed-form foot,
    /// so the crossing's place along them reads no chart frame in their
    /// start.** The patch of
    /// [`a_torus_faces_answer_about_the_bands_zero_depends_on_no_chart_frame`]
    /// on its six frames, read at the band's escalation, `±1e-8` off each
    /// edge at 60 stations (480 queries). A query counts where any frame
    /// answers otherwise than the first. With the legs started at
    /// `surface.eval(uv)`, the chart's round trip of the foot, 142 did;
    /// started at the foot, 35 on frames squared where they are stated,
    /// each a frame that answers where another refuses: none answers
    /// against another; with the plane door's roots read from the extreme
    /// that has crossed the less, 25; with those roots posed from the
    /// belly ([`geom::ConicPoly::roots_from`]), 19; and with each leg's plane
    /// holding its curve's normal rather than squaring it again
    /// ([`KEPT_TORUS`]) beside that, 20 on one machine: 55 of the 480
    /// queries enter or leave the count on one ulp of one coordinate of
    /// their point, and the count moves on an ulp of the belly's `hypot`
    /// ([`geom_core::Real::harmonic_belly`]), so the count is one number
    /// only where both are the same bits on every platform. With the
    /// patch's points and frames built on the workspace's pure-Rust
    /// `libm` ([`sin_cos`]) and the belly's `hypot` taken from it too,
    /// 19, still none answering against another ([`KEPT_TORUS`] says
    /// what the count is now).
    /// What is left is the frame a curve
    /// carries in its section and plane
    /// (`work/onecopy/a-cone-or-torus-leg-carries-its-charts-frame-into-a-crossing-at-the-band.md`).
    #[test]
    fn a_torus_faces_circle_legs_read_no_chart_frame_at_the_escalation() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let regions = patch_on_frames();
        let class = crate::region::refusal_class;
        let mut by_frame = Vec::new();
        for (what, p) in patch_edge_queries(&[-1e-8, 1e-8]) {
            let classes: Vec<_> = regions.iter().map(|r| class(r.contains(p, band))).collect();
            if classes.iter().any(|c| *c != classes[0]) {
                by_frame.push(format!("{what}: {classes:?}"));
            }
            // A frame may refuse where another answers; none answers
            // against another.
            let answers: Vec<bool> = classes.iter().filter_map(|c| c.ok().flatten()).collect();
            assert!(
                answers.iter().all(|&a| a == answers[0]),
                "{what}: frames answer against each other: {classes:?}"
            );
        }
        assert_eq!(
            by_frame.len(),
            KEPT_TORUS,
            "queries a frame answers at the escalation:\n{}",
            by_frame.join("\n")
        );
    }

    /// [`a_torus_faces_circle_legs_read_no_chart_frame_at_the_escalation`]'s
    /// count: the queries at the band's escalation that some frame answers or
    /// refuses otherwise than the first, by its last bits. It may rise or fall
    /// with nothing wrong. What must hold is the row's other assertion, that
    /// no frame answers against another.
    const KEPT_TORUS: usize = 28;

    /// The frame pins' patch, `0.4 < u < 2.9`, `−0.5 < v < 0.8`, on each of
    /// [`geom::test_support::CHART_FRAMES`], its 3D edges fixed.
    fn patch_on_frames() -> Vec<TorusFaceRegion<f64>> {
        let torus = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(R, MINOR, geom_core::Tol::witness()),
        };
        let (us, vs) = PATCH;
        geom::test_support::CHART_FRAMES
            .iter()
            .map(|&(t, flip)| {
                let torus = geom::test_support::reframed(&torus, t, flip);
                let meridian = |u: f64, forward: bool, key: u64| {
                    let mut e = meridian_arc(u, vs);
                    e.forward = forward;
                    e.edge = EdgeKey::from(KeyData::from_ffi(key));
                    e
                };
                TorusFaceRegion::on(
                    Charted::record(Default::default(), &torus),
                    geom_brep::FaceSense::ALONG,
                    vec![
                        parallel_arc(vs.0, us, true, 1),
                        meridian(us.1, true, 2),
                        parallel_arc(vs.1, us, false, 3),
                        meridian(us.0, false, 4),
                    ],
                )
            })
            .collect()
    }

    /// [`patch_on_frames`]'s `u` and `v` windows.
    const PATCH: ((f64, f64), (f64, f64)) = ((0.4, 2.9), (-0.5, 0.8));

    /// Queries `o` off each of the patch's four edges, for each offset in
    /// `offsets`, at 60 stations along them, each named.
    fn patch_edge_queries(offsets: &[f64]) -> Vec<(String, Point3<f64>)> {
        let (us, vs) = PATCH;
        let mut queries = Vec::new();
        for i in 0..60 {
            let t = f64::from(i) / 60.0 + 0.004;
            let (u, v) = (us.0 + t * (us.1 - us.0), vs.0 + t * (vs.1 - vs.0));
            let rho = R + MINOR * sin_cos(v).1;
            for &o in offsets {
                for (what, p) in [
                    ("parallel v0", at(u, vs.0 + o / MINOR)),
                    ("parallel v1", at(u, vs.1 + o / MINOR)),
                    ("meridian u0", at(us.0 + o / rho, v)),
                    ("meridian u1", at(us.1 + o / rho, v)),
                ] {
                    queries.push((format!("{what} at station {t}, {o:e} off"), p));
                }
            }
        }
        queries
    }

    /// **A patch bounded by spline edges reads its side**: the patch of
    /// [`patch_on_frames`] (two parallels, two meridians) with each edge
    /// carried on the exact rational quadratic of its arc, read through
    /// the certifying scalar's spline reader. Every point of a 9 × 8
    /// lattice over the whole chart and a 4 × 3 one over the patch, none
    /// within 0.05 rad of an edge's circle, answers definitely, and as its
    /// chart coordinates say. The meridian legs cross the parallels and
    /// the parallel legs the meridians, so both families read a spline. A
    /// point on a spline edge, or
    /// half the band's zero off it, at 60 stations along each edge, is on
    /// the boundary: the pre-pass reads the spline piece by piece.
    #[test]
    fn a_patch_bounded_by_spline_edges_reads_its_side() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let (us, vs) = PATCH;
        let circles = patch_on_frames().swap_remove(0);
        let edges = circles
            .edges
            .iter()
            .map(crate::region::fixture_spline_of_arc)
            .collect();
        let torus = circles.charted.surface().clone();
        let splines = TorusFaceRegion::on(
            Charted::record(Default::default(), &torus),
            geom_brep::FaceSense::ALONG,
            edges,
        );
        let clear = |x: f64, ends: (f64, f64)| {
            let gap = |e: f64| (x - e).rem_euclid(TAU).min((e - x).rem_euclid(TAU));
            gap(ends.0) > 0.05 && gap(ends.1) > 0.05
        };
        let lattice = (0..9).flat_map(|i| {
            (0..8).map(move |j| {
                let u = f64::from(i) * TAU / 9.0 + 0.11;
                (u, f64::from(j) * TAU / 8.0 - PI + 0.07)
            })
        });
        let within = (0..4).flat_map(|i| {
            (0..3).map(move |j| {
                let u = us.0 + (us.1 - us.0) * (f64::from(i) + 0.6) / 4.0;
                (u, vs.0 + (vs.1 - vs.0) * (f64::from(j) + 0.4) / 3.0)
            })
        });
        let (mut inside, mut asked) = (0, 0);
        for (u, v) in lattice.chain(within) {
            if !clear(u, us) || !clear(v, vs) || !clear(v, (PI - vs.0, PI - vs.1)) {
                continue;
            }
            let truth = (us.0..us.1).contains(&u) && (vs.0..vs.1).contains(&v);
            assert_eq!(splines.contains(at(u, v), b), Ok(Some(truth)), "({u}, {v})");
            asked += 1;
            inside += usize::from(truth);
        }
        for (what, p) in patch_edge_queries(&[0.0, -5e-10, 5e-10]) {
            assert_eq!(splines.contains(p, b), Ok(None), "{what}: on the boundary");
        }
        assert!(
            asked >= 60 && inside >= 12,
            "the lattice reads both sides: {inside} inside of {asked}"
        );
    }

    /// The patch `us × vs` of the torus `(R, MINOR)` about `z`: two
    /// parallels and two meridians, carried on the exact rational
    /// quadratics of their arcs and read through the certifying scalar's
    /// spline reader.
    fn spline_patch(us: (f64, f64), vs: (f64, f64)) -> TorusFaceRegion<f64> {
        let torus = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(R, MINOR, geom_core::Tol::witness()),
        };
        let meridian = |u: f64, forward: bool, key: u64| {
            let mut e = meridian_arc(u, vs);
            e.forward = forward;
            e.edge = EdgeKey::from(KeyData::from_ffi(key));
            e
        };
        let circles = [
            parallel_arc(vs.0, us, true, 1),
            meridian(us.1, true, 2),
            parallel_arc(vs.1, us, false, 3),
            meridian(us.0, false, 4),
        ];
        TorusFaceRegion::on(
            Charted::record(Default::default(), &torus),
            geom_brep::FaceSense::ALONG,
            circles
                .iter()
                .map(crate::region::fixture_spline_of_arc)
                .collect(),
        )
    }

    /// **A spline patch reaching the tube's top or bottom circle reads no
    /// wrong side there.** The top and bottom circles' planes (`v = ±π/2`)
    /// are tangent to the torus along them, so a parallel leg there meets
    /// a spline meridian at a tangency of the ring composite, which reads
    /// it in band: the path is set aside, never read as a crossing missed.
    /// Four patches span or end on a crest; each is asked at points on
    /// both crests and `1e-9`, `1e-4` and `0.03` rad off them, and on a
    /// coarse lattice, at azimuths in and out of the patch and a
    /// millimetre either side of its meridians. No answer is a wrong
    /// definite one, and each patch answers most queries definitely.
    #[test]
    fn a_spline_patch_reaching_a_crest_reads_no_wrong_side() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let us = (0.4, 2.9);
        let cases = [
            ("spans the top crest", (-0.5, 2.2)),
            ("ends on the top crest", (0.2, FRAC_PI_2)),
            ("ends on the bottom crest", (-FRAC_PI_2, 0.3)),
            ("spans both crests", (-2.0, 2.0)),
        ];
        let gap = |x: f64, e: f64| (x - e).rem_euclid(TAU).min((e - x).rem_euclid(TAU));
        for (name, vs) in cases {
            let region = spline_patch(us, vs);
            let mut vset = vec![FRAC_PI_2, -FRAC_PI_2];
            for d in [1e-9, 1e-4, 0.03] {
                vset.extend([FRAC_PI_2 + d, FRAC_PI_2 - d, -FRAC_PI_2 + d, -FRAC_PI_2 - d]);
            }
            vset.extend((0..6).map(|j| -PI + 0.013 + f64::from(j) * TAU / 6.0));
            let mut uset: Vec<f64> = (0..6).map(|i| 0.021 + f64::from(i) * TAU / 6.0).collect();
            uset.extend([1.65, us.0 + 1e-3, us.1 - 1e-3, us.0 - 1e-3, us.1 + 1e-3]);
            let (mut definite, mut asked) = (0, 0);
            for &u in &uset {
                for &v in &vset {
                    if gap(u, us.0) < 1e-6 || gap(u, us.1) < 1e-6 {
                        continue;
                    }
                    if gap(v, vs.0) < 1e-6 || gap(v, vs.1) < 1e-6 {
                        continue;
                    }
                    let vn = (v + PI).rem_euclid(TAU) - PI;
                    let truth = (us.0..us.1).contains(&u) && (vs.0..vs.1).contains(&vn);
                    asked += 1;
                    if let Ok(Some(side)) = region.contains(at(u, v), b) {
                        assert_eq!(side, truth, "{name}: ({u}, {v}) reads the wrong side");
                        definite += 1;
                    }
                }
            }
            assert!(
                2 * definite > asked,
                "{name}: {definite} of {asked} answered definitely"
            );
        }
    }

    /// **A leg through a spline edge's ends reads no wrong side.** The
    /// strip between the Villarceau circles at `φ = 0` and `φ₁ = 0.7`,
    /// each carried on the exact rational quadratic of the whole circle
    /// from `θ = 1` (the first) or `θ = 2` (the second), so each spline's
    /// two ends meet at one point off the crests, where a parallel and a
    /// meridian leg each cross the circle transversally. There the ring
    /// composite reads both ends near the leg's plane, and the path grazes
    /// rather than reading a side. Queries on the parallel and the meridian
    /// through each joint, `10⁻³` to `0.1` rad from it either side, read
    /// their family parameter's side whenever they answer, and most
    /// answer.
    #[test]
    fn a_leg_through_a_splines_joint_reads_no_wrong_side() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let phi1 = 0.7;
        let (c0, n0, e0) = villarceau_frame(R, MINOR);
        let circle = |phi: f64, start: f64, forward: bool, key: u64| {
            crate::region::fixture_spline_of_arc(&RegionEdge {
                edge: EdgeKey::from(KeyData::from_ffi(key)),
                r#loop: LoopKey::default(),
                cycle: 0,
                carrier: geom::Curve3::circle(
                    Point3::origin() + turned(phi, c0),
                    turned(phi, n0),
                    geom_core::Size::fixture(R),
                    turned(phi, e0),
                ),
                t0: start,
                t1: start + TAU,
                turn: None,
                forward,
                slit: false,
                covered: Default::default(),
            })
        };
        let edges = vec![circle(0.0, 1.0, true, 1), circle(phi1, 2.0, false, 2)];
        let joints: Vec<Point3<f64>> = edges.iter().map(|e| e.at(e.t0)).collect();
        let strip = region(R, MINOR, edges);
        let (mut definite, mut asked) = (0, 0);
        for joint in joints {
            let u = joint.y.atan2(joint.x);
            let v = joint.z.atan2(joint.x.hypot(joint.y) - R);
            for d in [1e-3, 1e-2, 0.1] {
                for (du, dv) in [(d, 0.0), (-d, 0.0), (0.0, d), (0.0, -d)] {
                    let p = at(u + du, v + dv);
                    let f = villarceau_family(p);
                    if f.min(TAU - f) < 1e-6 || (f - phi1).abs() < 1e-6 {
                        continue;
                    }
                    asked += 1;
                    if let Ok(Some(side)) = strip.contains(p, b) {
                        assert_eq!(
                            side,
                            f < phi1,
                            "({du}, {dv}) off the joint at ({u}, {v}): the wrong side"
                        );
                        definite += 1;
                    }
                }
            }
        }
        assert!(
            asked >= 20 && 2 * definite > asked,
            "{definite} of {asked} answered definitely"
        );
    }

    /// **A crossing beside a spline edge's end is landed or set aside,
    /// never lost.** Meridian legs, either way round, cross spline
    /// parallel arcs (`u ∈ (0.4, 2.9)` at three tube angles), and parallel
    /// legs cross a spline meridian arc (`u = 1`, `v ∈ (−0.5, 0.8)`), `d`
    /// metres along the edge from either end, `d` from inside the band's
    /// zero to `10⁻⁴` and finely about its escalation: each reading lands
    /// within the band of the crossing (at the end itself where the end
    /// lies on the leg's plane) or sets the path aside. None answers that
    /// the leg misses the edge.
    #[test]
    fn a_crossing_beside_a_spline_end_is_never_lost() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let reading = holding;
        let ds: Vec<f64> = (-10..-3)
            .flat_map(|k| [1.0, 2.0, 5.0].map(|m| m * 10f64.powi(k)))
            .chain([0.6, 0.8, 0.9, 1.1, 1.2, 1.5].map(|m| m * 1e-8))
            .collect();
        let mut lost: Vec<String> = Vec::new();
        let mut keep =
            |what: String, got: Result<Vec<region::Landing<f64>>, Fault>, want: Point3<f64>| {
                if let Ok(got) = got
                    && !got
                        .iter()
                        .any(|l| (l.0.into_parts().0 - want).norm() <= b.escalate())
                {
                    lost.push(format!("{what}: landings {got:?}"));
                }
            };
        let us = (0.4, 2.9);
        for vp in [-0.5, 0.8, 2.0] {
            let edge = crate::region::fixture_spline_of_arc(&parallel_arc(vp, us, true, 1));
            let region = reading(edge.clone());
            let rho = R + MINOR * vp.cos();
            for &d in &ds {
                for (end, u) in [("start", us.0 + d / rho), ("end", us.1 - d / rho)] {
                    for forward in [true, false] {
                        let leg = region
                            .meridian(foot(&region, at(u, vp + 1.0)), forward)
                            .unwrap();
                        let got = region::landings(&region, &edge, &leg, b);
                        keep(
                            format!("parallel {vp}, {d:e} from its {end}"),
                            got,
                            at(u, vp),
                        );
                    }
                }
            }
        }
        let vs = (-0.5, 0.8);
        let edge = crate::region::fixture_spline_of_arc(&meridian_arc(1.0, vs));
        let region = reading(edge.clone());
        for &d in &ds {
            for (end, v) in [("start", vs.0 + d / MINOR), ("end", vs.1 - d / MINOR)] {
                for forward in [true, false] {
                    let leg = region.parallel(foot(&region, at(0.2, v)), forward).unwrap();
                    let got = region::landings(&region, &edge, &leg, b);
                    keep(format!("meridian, {d:e} from its {end}"), got, at(1.0, v));
                }
            }
        }
        assert!(lost.is_empty(), "crossings lost: {lost:#?}");
    }
}
