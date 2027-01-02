//! **The cut-off** — how a band ENDS at a vertex where the
//! request names its edge alone: in the end face's plane section of it
//! (the battery's `BandEnd::CutOff`). Both open
//! bands end this way, the ruled band at each of its caps, and the
//! planar band at each end the request does not close with a corner
//! patch, whether its last link is straight or about a circular rim, so the end's plan, its two carve steps and the region it takes
//! from the end face live here once.
//!
//! At the old vertex `V` the two edges other than the band's own are the
//! RIMS the end face `C` shares with the band's supports; each support's
//! trimline meets `C`'s plane at a FOOT on that support's rim. The band's
//! section by `C` is the END CURVE between the two feet: a chord for a
//! plane band (the chamfer, at any angle); for a cylinder band (the
//! plane–plane fillet, the ruled band) an arc of `C`'s section of it: of
//! a circle of the band's radius about the spine's crossing where the
//! spine is perpendicular to `C`, and of an ellipse, held at `face_a`'s
//! foot, where it is oblique — the kind `BlendDecision::CapTransverse`
//! picked ([`EndSection`]). A band
//! about a circular rim ends in a face that holds the rim's axis: a
//! torus in the ball's circle there, a frustum in the chord along its
//! generator.
//!
//! The carve, per end:
//!
//! 1. [`cut_off`]: split each rim at its foot and `mef` the end curve
//!    across `C`, in the cycle that carries `V`. The run from one foot
//!    through `V` to the other moves onto the new face — the SLIVER — so
//!    `C` keeps its key, surface, sense, its cut cycle's designation and
//!    its other cycles.
//! 2. The band's carve between its ends (the supports' trimlines, the
//!    crease's `kef`), which is each band's own.
//! 3. [`fold_sliver`]: `kef` the sliver into the band across the
//!    `face_a`-side rim remnant, and `kev` the `face_b`-side remnant —
//!    now a spur — together with `V`.
//!
//! **What the cut-off changes on `C`, metered first.** Where `C`'s corner
//! at `V` points out, `C` loses the sliver: a convex edge's band cuts it
//! away, and a concave one's fill covers it. Where the corner points in,
//! the sliver lies beyond `C`, which gains it: the top that a fill ends
//! in, and the wall that a cut lays bare ([`end_takes`]). Every other edge of `C` stays where it was, so each is metered
//! before any mutation against a region that encloses the sliver
//! ([`CapSliver`]), whichever the band's convexity, and a cycle not
//! clear of it is read against the sliver itself: wholly inside it,
//! crossing it, or neither certified.

use geom::Curve3;
use geom::Surface;
use geom_brep::{Convexity, EdgeCurveSpec};
use geom_core::UnitVec3;
use geom_core::k_stats::TestSite;
use geom_core::scalar_map::resting_on;
use geom_core::{Band, Bounds, Decide, InfSpeed, Margin, Point3, Real, Sign, Size, Tol, Vec3};
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite};
use topo::{Body, EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};

use crate::blend::arms::frame_along;
use crate::blend::band_end::EndSection;
use crate::blend::battery::{cap_incidence, outward};
use crate::blend::naming::BlendNaming;
use crate::blend::reach::{EDGE_SAMPLES, sure};
use crate::blend::surgery::{
    ContactCarrier, Piece, SourceFaces, SplitFragments, arc_window, chord_site, disagrees,
    halves_of, op, piece_along, piece_distance, point_of, retire_fragment, split_fragment,
    split_param_in_span, stored_piece, surface_missed, unbuilt_end, unbuilt_geometry, unresolved,
};
use crate::blend::{
    BlendDecision, BlendError, BlendSite, ClassifiedMargin, Link, UnbuiltEnd,
    carrier_frame_refused, classify_reported,
};

/// **What a round section is placed by**: a point of the band's spine,
/// which a circle is carried to the end plane from, the ball's radius,
/// and the direction from the spine to `face_a`'s foot, which seams a
/// circle and states where on an ellipse that foot is.
pub(in crate::blend) struct SpineAt<T: Real> {
    pub(in crate::blend) point: Point3<T>,
    pub(in crate::blend) radius: Size<T>,
    pub(in crate::blend) toward_a: Vec3<T>,
    /// The normal of the plane the section lies in, where that is the
    /// band's own and not the end face's: a band about a circular rim is
    /// cut in the plane through its axis, which the end face was decided
    /// to be over the section's own reach. The torus is read against that
    /// plane at the whole distance from its axis, where a tilt the
    /// section does not feel would be a distance.
    pub(in crate::blend) across: Option<UnitVec3<T>>,
}

impl<T: Real> SpineAt<T> {
    /// A cylinder band's, whose seam reference points at `face_a`'s
    /// trimline (`arms`); `None` for any other band.
    pub(in crate::blend) fn of_cylinder(band: &Surface<T>) -> Option<Self> {
        let Surface::Cylinder { frame, radius, .. } = band else {
            return None;
        };
        Some(Self {
            point: frame.origin(),
            radius: radius.size(),
            toward_a: frame.u_ref(),
            across: None,
        })
    }
}

/// The band's section by the end face, between the two feet.
#[derive(Clone)]
pub(in crate::blend) enum EndCurve<T: Real> {
    /// A plane band's: the straight chord.
    Chord,
    /// A rolling-ball band's: the circle or ellipse the end face cuts
    /// from it ([`EndSection`]): the circle about the spine's crossing of
    /// the end plane, the ellipse held at `face_a`'s foot. Its axis is
    /// turned so the arc from there to `face_b`'s foot runs forward, the
    /// short way.
    Round(Curve3<T>),
}

/// One cut-off end of a band, as the plan read it off the source body.
pub(in crate::blend) struct EndCut<T: Real> {
    /// The old vertex, which dies with the sliver.
    pub(in crate::blend) vertex: VertexKey,
    /// The end face — the one face at `vertex` that is not a support.
    /// The carve reads its two rims live ([`end_rims`]) rather than off
    /// the sliver's source keys: two bands may end on one end face and
    /// share a rim (the flat's chord between a rod's two creases, a box
    /// face's edge between two cut-offs), which the first carve splits.
    pub(in crate::blend) face: FaceKey,
    /// The foot of `face_a`'s trimline, on the rim the end face shares
    /// with `face_a`.
    pub(in crate::blend) foot_a: Point3<T>,
    /// Likewise for `face_b`.
    pub(in crate::blend) foot_b: Point3<T>,
    /// The end curve between the feet.
    curve: EndCurve<T>,
    /// The region the cut-off removes from the end face.
    pub(in crate::blend) sliver: CapSliver<T>,
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
impl<T: Decide + Bounds> EndCut<T> {
    /// **Plan one cut-off end** of the band over `crease` between
    /// `face_a` and `face_b`, whose trimlines on those faces pass
    /// through `q_a` and `q_b` along `along`; `section` is what the
    /// battery read the band's section to be, and `spine` what a round
    /// section is placed about. A trim circle passes through its point at
    /// the rim's end along the rim's tangent there, which is how a band
    /// about a circular rim is carried.
    ///
    /// Every point is a stored trimline or spine point carried along
    /// `along` to the stored end plane; nothing is sampled. `along` is
    /// transverse to the plane by the battery's classification of this
    /// end (independent face normals at the vertex, read by
    /// `BlendDecision::CornerIndependence` on a planar band's corner and on a
    /// ruled band's tilted cap, or an end face perpendicular to the
    /// band's spine), so the quotient is total.
    ///
    /// # Errors
    ///
    /// [`BlendError::UnbuiltEnd`] when a foot does not land
    /// inside its rim's span ([`UnbuiltEnd::FootInsideAFace`]);
    /// [`BlendError::UnsupportedGeometry`] when a rim carries no
    /// certified line, circle or ellipse, or a round section has no
    /// spine;
    /// [`BlendError::BodyNotIntact`] when the end is not the incidence
    /// the verdict classified or the end face is not a plane.
    #[allow(clippy::too_many_arguments)] // the band's own reads, one per argument.
    pub(in crate::blend) fn plan(
        body: &Body<T>,
        vertex: VertexKey,
        crease: EdgeKey,
        (face_a, face_b): (FaceKey, FaceKey),
        (q_a, q_b): (Point3<T>, Point3<T>),
        along: Vec3<T>,
        section: EndSection<T>,
        (spine, tolerance): (Option<SpineAt<T>>, Band),
    ) -> Result<Self, BlendError> {
        let (rim_a, rim_b, face) = end_rims(body, vertex, crease, face_a, face_b)?;
        // The end plane, from the STORED surface — the battery's
        // classification read the same one.
        let stored = body
            .face_surface(face)
            .map_err(|miss| surface_missed(face, "a cut-off's end face's stored surface", miss))?;
        let Surface::Plane {
            frame: carrier_frame,
            ..
        } = stored
        else {
            return Err(disagrees(
                EntityId::Face(face),
                "a cut-off's end face's stored surface is not a plane",
            ));
        };
        let (po, n) = (carrier_frame.origin(), carrier_frame.axis());
        let carry = |p: Point3<T>| p + along * ((po - p).dot(n) / along.dot(n));
        let (foot_a, foot_b) = (carry(q_a), carry(q_b));
        // The feet must land on the rims, strictly inside their spans:
        // anywhere else the band runs into a face the cut-off does not
        // touch.
        for (rim, foot) in [(rim_a, foot_a), (rim_b, foot_b)] {
            foot_param(body, rim, vertex, foot)?;
        }
        // A round section is seamed at `face_a`'s foot and run forward
        // from it: the arc between the feet is under half a turn, so its
        // sense is the side of the foot's semi-diameter that `face_b`'s
        // foot stands on.
        let round = |placed: Curve3<T>| -> Result<EndCurve<T>, BlendError> {
            let unbuilt = || unbuilt_geometry(EntityId::Vertex(vertex), "a cut-off's section");
            let conic = placed.conic().ok_or_else(unbuilt)?;
            let (to_a, _) = conic.semi_diameters();
            let turn = to_a.cross(foot_b - foot_a).dot(conic.axis());
            let backward = turn.ends().ok_or_else(unbuilt)?.hi() < 0.0;
            Ok(EndCurve::Round(if backward {
                placed.reversed()
            } else {
                placed
            }))
        };
        let curve = match (section, spine) {
            (EndSection::Chord, _) => EndCurve::Chord,
            (EndSection::Circle(square), Some(spine)) => {
                let (center, n) = match spine.across {
                    Some(across) => (spine.point, across.get()),
                    None => (carry(spine.point), n),
                };
                let frame = frame_along(center, n, spine.toward_a, tolerance).map_err(
                    carrier_frame_refused(BlendSite::Joint { vertex }, EntityId::Vertex(vertex)),
                )?;
                debug_assert!(
                    (foot_a - center)
                        .dot(frame.u_ref())
                        .ends()
                        .is_none_or(|x| x.lo() > 0.0),
                    "the band's seam reference points at face_a's foot"
                );
                let circle = Curve3::Circle(geom::Circle::new(frame, spine.radius));
                round(resting_on(&circle, square))?
            }
            (EndSection::Ellipse(ellipse), Some(spine)) => {
                // Held at `face_a`'s foot, which stands off the spine along
                // the band's own seam, its frame's axis in a bare vector;
                // its centre, the spine's crossing, runs off as the end
                // face nears the spine.
                let out = UnitVec3::along(spine.toward_a);
                let held =
                    ellipse
                        .through(foot_a, out)
                        .map_err(|_| BlendError::SurgeryInvariant {
                            at: EntityId::Vertex(vertex),
                            detail: "an oblique end face's ellipse has no frame, though its normal \
                                 and its major direction are unit and square",
                        })?;
                round(held)?
            }
            (_, None) => {
                return Err(unbuilt_geometry(
                    EntityId::Vertex(vertex),
                    "a round cut-off's band has no spine",
                ));
            }
        };
        let sliver = CapSliver::of(
            body,
            vertex,
            face,
            [(rim_a, foot_a), (rim_b, foot_b)],
            &curve,
        )?;
        Ok(Self {
            vertex,
            face,
            foot_a,
            foot_b,
            curve,
            sliver,
        })
    }

    /// Each foot with the rim it lands on and the old vertex, as
    /// [`shared_rims_clear`] reads them.
    pub(in crate::blend) fn feet(&self) -> [(EdgeKey, VertexKey, Point3<T>); 2] {
        let [a, b] = self.sliver.rims;
        [(a, self.vertex, self.foot_a), (b, self.vertex, self.foot_b)]
    }

    /// The end curve's carrier, as the description pass reads it.
    pub(in crate::blend) fn carrier(&self) -> ContactCarrier<T> {
        match &self.curve {
            EndCurve::Chord => ContactCarrier::Chord,
            EndCurve::Round(curve) => ContactCarrier::Transverse(curve.clone()),
        }
    }
}

/// **A region that encloses what a cut-off removes from its end face**,
/// on either side, as the surgery's ring carry-through pass meters it.
///
/// The sliver `S` is bounded by the end curve `A` from one foot to the
/// other and the two rim pieces from the feet to the old vertex `V`. It
/// lies in the region
///
/// `Ω = { ‖p − center‖ ≤ reach } ∖ E ∩ ⋂ₖ { (p − center)·dₖ ≥ floorₖ }`:
///
/// - outside `E`, the inside of the band's section: on a round end the
///   section — a circle of the band's radius, or an ellipse whose minor
///   semi-axis it is — is convex, tangent to both rims, and lies on the
///   far side of `A` from `V` (in the material the band keeps on the
///   convex side, in the void it leaves on the concave side), and `S`
///   lies outside it; on a chord end `E` is empty;
/// - within `reach` and above every `floorₖ`, because `‖p − center‖` is
///   convex and `(p − center)·dₖ` linear, so over the compact `S` the
///   first is largest, and each second smallest, somewhere on `S`'s
///   boundary, which is `A` and the two rim pieces. `A` adds no
///   extreme of its own: its ends are the feet, which end the rim
///   pieces too; a chord is extreme only at its ends; and inside its
///   window an arc of the convex `E` is farthest from `center`, or
///   lowest along `dₖ`, only where `E`'s outward normal is the
///   direction in which the function keeps growing (the reach) or
///   falling (a floor); `S` lies outside `E` there — and `center`,
///   `E`'s own centre, inside it — so `S` runs on past that point. So
///   `reach` and the floors are those extremes over the two rim
///   pieces, each read over its own window ([`piece_distance`],
///   [`piece_along`]).
///
/// The directions `dₖ` are free for soundness — every unit direction
/// gives a sound floor. They are `toward`, the unit direction from
/// `center` to `V`, which lays a half-plane's edge across the corner so
/// the part of the section on the far side of `center` from `V` lies
/// outside `Ω`; and on a round end both senses of the section's two
/// axes, which hold `Ω` to the box the sliver spans in the section's
/// own frame however far a tilted section's major axis reaches.
///
/// A round `A` is the section's arc from one foot to the other, run
/// forward ([`EndCurve::Round`]); a chord `A` is the segment between
/// the feet, and `center` its midpoint.
///
/// An edge that misses `Ω` misses `S`; the converse does not hold, and
/// that is the meter's conservative direction. So `Ω` answers only
/// "clear": a cycle wholly inside `S`, or crossing its boundary, is read
/// against that boundary itself ([`Exact`]). That reading certifies
/// inside or crossing, never outside, so a cycle not clear of `Ω` that
/// it certifies neither way is a bound — on a chord end too, where the
/// exact triangle could certify it outside (work item
/// `a-chord-ends-triangle-could-read-a-cycle-outside`).
pub(in crate::blend) struct CapSliver<T: Real> {
    /// The end face the sliver is cut from.
    pub(in crate::blend) cap: FaceKey,
    /// The two rim edges the cut shortens, which the meter skips: they
    /// bound the sliver rather than lie across it. Each joins the end
    /// face to one support, so neither appears in any cycle of the end
    /// face but the one the cut runs in.
    pub(in crate::blend) rims: [EdgeKey; 2],
    center: Point3<T>,
    /// `E`, on a round end: the section's frame, and its semi-axes.
    inside: Option<SectionFrame<T>>,
    /// `Ω`'s outer radius.
    reach: T,
    /// Each direction `dₖ`, with the least `(p − center)·dₖ` over the
    /// sliver.
    floors: Vec<(Vec3<T>, T)>,
    /// What the reading against `S` itself takes
    /// ([`Self::ring_inside`], [`Self::reaches_in`]).
    exact: Exact<T>,
}

/// **`S` itself, as the reading against it takes it**: one per end's
/// shape.
enum Exact<T: Real> {
    /// A round end: the sliver's own boundary, read with `E`.
    Round(SliverBoundary<T>),
    /// A chord end whose rims are lines: the triangle of the old vertex
    /// and the two feet, as its three sides, each a point on it and the
    /// unit normal into `S` in the end plane ([`Exact::triangle`]).
    Triangle([(Point3<T>, Vec3<T>); 3]),
    /// Neither: `Ω` alone, which reads nothing inside `S`.
    Unread,
}

impl<T: Real> Exact<T> {
    /// The triangle `v, foot_a, foot_b`, which runs counter-clockwise
    /// about `n = (foot_a − v) × (foot_b − v)`: each side's inward
    /// normal is `n × (its run)`.
    fn triangle(v: Point3<T>, foot_a: Point3<T>, foot_b: Point3<T>) -> Self {
        let n = (foot_a - v).cross(foot_b - v);
        Self::Triangle(
            [(v, foot_a), (foot_a, foot_b), (foot_b, v)]
                .map(|(from, to)| (from, n.cross(to - from).normalize())),
        )
    }
}

/// **How a cycle of an end face not clear of `Ω` reads against `S`**
/// ([`CapSliver::read_cycle`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::blend) enum CycleReading<T> {
    /// A witness certainly inside `S` and another certainly outside: the
    /// inside one's depth, negative.
    Crossing(T),
    /// Wholly inside `S`, in closed form: the cycle's depth, negative.
    Inside(T),
    /// Neither certified.
    Bound,
}

/// **The sliver's own boundary on a round end**: the end curve's two
/// feet, the axis the arc runs forward about from `face_a`'s foot to
/// `face_b`'s (under half a turn), and the two rim pieces from the feet
/// to the old vertex. With the arc they close the Jordan curve that
/// bounds `S`.
struct SliverBoundary<T: Real> {
    feet: [Point3<T>; 2],
    axis: Vec3<T>,
    rims: [(Curve3<T>, (T, T)); 2],
}

/// A round section in the end plane, as the conic `shape` centred at
/// the origin and seamed along its larger semi-axis: `p − center` is
/// inside it when its unit coordinates ([`geom::Conic::unit_in_plane`])
/// lie inside the unit circle. `1/minor` bounds the scaling's stretch
/// ([`Self::depth`], [`Self::outside`]).
#[derive(Clone, Copy)]
struct SectionFrame<T: Real> {
    shape: SectionShape<T>,
}

/// The end curve's carrier moved to the origin, major semi-axis first:
/// a circle as it is, an ellipse quarter-turned where its seam is the
/// minor axis ([`geom::Ellipse::quarter_turned_where`]).
#[derive(Clone, Copy)]
enum SectionShape<T: Real> {
    Circle(geom::Circle<T>),
    Ellipse(geom::Ellipse<T>),
}

// sole-bounds: selection — the cut-off's round-section depth (`scaled`, `depth`) for the sliver
// meter. It reads no bracket itself — scaled radii by arithmetic alone — and its result is one term
// of `CapSliver::clearance`, the margin `ring_clearance` decides, so it inherits that door's DL5(b)
// disposition and no other
impl<T: Bounds> SectionFrame<T> {
    /// The section's conic.
    fn conic(&self) -> &dyn geom::Conic<T> {
        match &self.shape {
            SectionShape::Circle(c) => c,
            SectionShape::Ellipse(e) => e,
        }
    }

    /// The section's smaller semi-axis.
    fn minor(self) -> T {
        self.conic().speed_lo()
    }

    /// **The section's unit coordinates as two rows**: `d`'s are
    /// `(d·r₀, d·r₁)`. The section conic's own offset door
    /// ([`geom::Conic::unit_of`]) read on the three basis vectors, so a
    /// point ([`Self::unit`]) and a conic ([`Self::scaled_over`]) are
    /// read through the one linear map; the section is held at the
    /// origin, so no centre enters it.
    fn rows(self) -> [Vec3<T>; 2] {
        let conic = self.conic();
        let [x, y, z] = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].map(|e| conic.unit_of(e));
        [Vec3::new(x.0, y.0, z.0), Vec3::new(x.1, y.1, z.1)]
    }

    /// `d` in the section's unit coordinates ([`Self::rows`]).
    fn unit(self, d: Vec3<T>) -> (T, T) {
        let [r0, r1] = self.rows();
        (d.dot(r0), d.dot(r1))
    }

    /// The section's scaled radius at `d`: below one inside it.
    fn scaled(self, d: Vec3<T>) -> T {
        let (x, y) = self.unit(d);
        (x.powi(2) + y.powi(2)).sqrt()
    }

    /// **The least and the greatest scaled radius of the conic `k` over
    /// `window`**, about `center`: the norm of `k`'s heights from
    /// `center` along [`Self::rows`], read as a distance in the scaled
    /// frame from the point `k` stores ([`geom::Position::norm_over`]).
    fn scaled_over(self, k: &dyn geom::Conic<T>, window: (T, T), center: Point3<T>) -> (T, T) {
        k.position().norm_over(center, self.rows(), window)
    }

    /// **How far inside the section an edge stays**, in meters: positive
    /// when every point of `carrier` over `window` lies inside it. The
    /// scaled radius is convex in the point, so a segment's largest is
    /// at an end; a circle's or an ellipse's is the greatest
    /// [`Self::scaled_over`] reads over the window. A scaled radius
    /// `ρ < 1` is at least `minor·(1 − ρ)` from the section, which
    /// shrinks no length by less than `minor`. `None` for a carrier with no closed form.
    fn depth(self, carrier: &Curve3<T>, (ta, tb): (T, T), center: Point3<T>) -> Option<T> {
        let rho = match *carrier {
            Curve3::Line(geom::Line { origin, dir }) => self
                .scaled(origin + dir.get() * ta - center)
                .max(self.scaled(origin + dir.get() * tb - center)),
            Curve3::Circle(_) | Curve3::Ellipse(_) => match carrier.conic() {
                Some(k) => self.scaled_over(k, (ta, tb), center).1,
                None => unreachable!("a circle or an ellipse is a conic"),
            },
            Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_) => return None,
        };
        Some(self.minor() * (T::one() - rho))
    }

    /// **How far outside the section an edge stays**, in meters:
    /// positive when every point of `carrier` over `window` lies outside
    /// it. The least scaled radius of a segment is its distance from the
    /// origin in the scaled frame, the scaling being linear; a circle's
    /// or an ellipse's is the least [`Self::scaled_over`] reads over the
    /// window. A scaled radius `ρ > 1` is at least `minor·(ρ − 1)` from
    /// the section, as in [`Self::depth`]. `None` for a carrier with no
    /// closed form.
    fn outside(self, carrier: &Curve3<T>, (ta, tb): (T, T), center: Point3<T>) -> Option<T> {
        let rho = match *carrier {
            Curve3::Line(geom::Line { origin, dir }) => {
                let at = |p: Point3<T>| self.unit(p - center);
                let (a, b) = (at(origin + dir.get() * ta), at(origin + dir.get() * tb));
                let (ex, ey) = (b.0 - a.0, b.1 - a.1);
                let s = (T::zero() - (a.0 * ex + a.1 * ey) / (ex.powi(2) + ey.powi(2)))
                    .max(T::zero())
                    .min(T::one());
                ((a.0 + ex * s).powi(2) + (a.1 + ey * s).powi(2)).sqrt()
            }
            Curve3::Circle(_) | Curve3::Ellipse(_) => match carrier.conic() {
                Some(k) => self.scaled_over(k, (ta, tb), center).0,
                None => unreachable!("a circle or an ellipse is a conic"),
            },
            Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_) => return None,
        };
        Some(self.minor() * (rho - T::one()))
    }
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
impl<T: Decide + Bounds> CapSliver<T> {
    /// **How clear one end-face edge is of the sliver**: the `carrier`
    /// over `window` misses `Ω` when this is positive. `None` for a
    /// carrier with no closed form ([`piece_distance`]).
    ///
    /// A curved edge is read term by term ([`Self::whole_clearance`]),
    /// so one that misses `Ω` only by leaving it through different
    /// faces at different points reads not-clear — a conservative
    /// refusal, never a silent pass. A straight edge is also read point
    /// by point ([`Self::line_clearance`]) and the larger reading kept:
    /// the whole-edge one still carries an elliptic section's own depth,
    /// which the pointwise read replaces by the disc of its minor
    /// semi-axis.
    pub(in crate::blend) fn clearance(&self, carrier: &Curve3<T>, window: (T, T)) -> Option<T> {
        let whole = self.whole_clearance(carrier, window)?;
        Some(match carrier.as_line() {
            Some(line) => whole.max(self.line_clearance(line, window)),
            None => whole,
        })
    }

    /// The largest of how far the whole edge stays inside the section
    /// (or the disc of its minor semi-axis), beyond `reach`, and short
    /// of each floor: each term clears the whole edge on its own.
    fn whole_clearance(&self, carrier: &Curve3<T>, window: (T, T)) -> Option<T> {
        let (near, far) = piece_distance(carrier, window, self.center)?;
        let mut clear = near - self.reach;
        if let Some(section) = self.inside {
            // The disc of the minor semi-axis lies inside the section,
            // and `far` is exact where the section's own bound is not.
            clear = clear.max(section.minor() - far).max(section.depth(
                carrier,
                window,
                self.center,
            )?);
        }
        for &(d, floor) in &self.floors {
            let (_, high) = piece_along(carrier, window, self.center, d)?;
            clear = clear.max(floor - high);
        }
        Some(clear)
    }

    /// **`G` at `q = p − center`**: the largest of `‖q‖ − reach`,
    /// `minor − ‖q‖` on a round end, and each `floorₖ − q·dₖ`. Each term
    /// bounds from below `p`'s distance from a set containing `Ω` (the
    /// disc to `reach`, the outside of the disc of the minor semi-axis, a
    /// half-plane), so `G > 0` puts `p` outside `Ω`.
    fn beyond(&self, q: Vec3<T>) -> T {
        let rho = q.norm();
        let v = self.inside.map_or(rho - self.reach, |s| {
            (rho - self.reach).max(s.minor() - rho)
        });
        self.floors
            .iter()
            .fold(v, |v, &(d, floor)| v.max(floor - q.dot(d)))
    }

    /// **How clear a straight edge is of `Ω`, point by point**: the
    /// least over the segment of `G` ([`Self::beyond`]).
    ///
    /// In arc length `s` each term is affine, convex (`‖q‖ − reach`) or
    /// concave (`minor − ‖q‖`), so `G`'s least is at an end, at the
    /// foot of `center` on the line, or where two terms cross, each
    /// crossing closed-form. A candidate off any crossing is still a
    /// point of the segment, where `G` is no lower than its least.
    ///
    /// Against the sliver `S` itself only the ends carry soundness: a
    /// line meets the end curve at most twice, so a segment that meets
    /// `S` has an end in it. The rest of the candidates buy carves, and
    /// only a unit test against a sampled least can see one go missing.
    fn line_clearance(&self, line: geom::Line<T>, (ta, tb): (T, T)) -> T {
        let zero = T::zero();
        let one = T::one();
        let pa = line.at(ta);
        let chord = line.at(tb) - pa;
        // The chord is not the zero vector: the window is a certified
        // edge's, decided forward at certification (`ta < tb`), and the
        // line's direction is unit, so over the reals the chord's length
        // is `tb − ta > 0`. A chord shorter than the format's squares
        // reach (about 1e-154 m at `f64`) still reads its length as zero,
        // as any plain norm does, and the chord door then answers poison
        // ([`UnitVec3::chord`]) rather than a direction.
        let (e_unit, len) = UnitVec3::chord(chord);
        let e = e_unit.get();
        let q0 = pa - self.center;
        // `‖q‖² = (s + b)² + d2`, `d2` read off the foot's own offset
        // as [`piece_distance`] reads it, which does not cancel far
        // from `center` as `q0·q0 − b²` does.
        let (b, rho) = geom::Line {
            origin: self.center,
            dir: e_unit,
        }
        .height_and_distance(pa);
        let d2 = rho.powi(2);
        let minor = self.inside.map(|s| s.minor());
        // Each floor as `a + k·s`.
        let affine = || {
            self.floors
                .iter()
                .map(move |&(d, floor)| (floor - q0.dot(d), zero - e.dot(d)))
        };
        // `G` along the segment, each term reading `s` once. Read at the
        // point `q0 + e·s`, every coordinate carries `s`, and at
        // `Interval` a candidate's spread then lowers even a term flat
        // along the segment by about the spread itself.
        let g = |s: T| {
            let s = s.max(zero).min(len);
            let rho = ((s + b).powi(2) + d2).sqrt();
            let v = minor.map_or(rho - self.reach, |m| (rho - self.reach).max(m - rho));
            affine().fold(v, |v, (a, k)| v.max(a + k * s))
        };
        // A quotient whose divisor's bracket meets zero is skipped: at
        // `f64` that is a divisor that vanishes (below), and at `Interval`
        // the candidate would spread over the segment and read `G` over
        // all of it. A skipped candidate can only raise the reading, and
        // never past the ends.
        let over = |x: T, y: T| y.ends().filter(|y| y.mig() > 0.0).map(|_| x / y);
        // Both ends, though a clamped crossing would reach either: they
        // are what soundness against `S` reads, so no skipped quotient
        // may lose one.
        let mut least = g(zero).min(g(len)).min(g(zero - b));
        let mut at = |s: Option<T>| {
            if let Some(s) = s {
                least = least.min(g(s));
            }
        };
        // `‖q‖ = a + k·s`, `|k| ≤ 1`: with `τ = s + b` and `a′ = a − k·b`,
        // `(1 − k²)·τ² − 2·a′·k·τ + d2 − a′² = 0`, whose roots are
        // `(d2 − a′²)/(a′·k ∓ r)`, both signs taken where `topo`'s
        // `geom_brep::quartic::quadratic_roots` picks one. It never divides by
        // `1 − k²`, which vanishes on an edge along a floor's direction
        // and leaves the equation linear with the one root it takes. A
        // divisor vanishes alone only where `a′² = d2`: the other root
        // is then the foot, and `G` runs monotonically through the root
        // lost, since between the two crossings the larger term is the
        // one heading away from the foot's value.
        let mut radial = |a: T, k: T| {
            let a1 = a - k * b;
            let r = (a1.powi(2) - (one - k.powi(2)) * d2).max(zero).sqrt();
            for r in [r, zero - r] {
                at(over(d2 - a1.powi(2), a1 * k - r).map(|t| t - b));
            }
        };
        for (a, k) in affine() {
            radial(self.reach + a, k);
            if let Some(m) = minor {
                radial(m - a, zero - k);
            }
        }
        if let Some(m) = minor {
            let h = ((m + self.reach) / T::from_f64(2.0)).powi(2) - d2;
            let h = h.max(zero).sqrt();
            at(Some(h - b));
            at(Some(zero - h - b));
        }
        for (i, (ai, ki)) in affine().enumerate() {
            for (aj, kj) in affine().skip(i + 1) {
                // The two differ by `δ0` at the start and `δ1` at the end,
                // so where they cross inside the segment it is at
                // `len·|δ0|/(|δ0| + |δ1|)`.
                let d0 = (ai - aj).abs();
                let d1 = (ai - aj + (ki - kj) * len).abs();
                at(over(len * d0, d0 + d1));
            }
        }
        least
    }
}

/// **A lower bound on the distance between two pieces lying in one
/// plane** of unit normal `n`: positive certifies that they do not meet;
/// `None` for a carrier with no closed form here.
///
/// A segment and a circle or an ellipse are read on the conic
/// ([`conic_off_segment`]); two conics by their discs
/// ([`rounds_apart`]). Two segments are read by each one's line: two
/// segments that do not meet always leave one of them wholly on one
/// side of the other's line.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
fn apart<T: Decide + Bounds>(a: Piece<'_, T>, b: Piece<'_, T>, n: Vec3<T>) -> Option<T> {
    let side = |(x, _): Piece<'_, T>, (y, window): Piece<'_, T>| {
        let geom::Line { origin, dir } = x.as_line()?;
        let (low, high) = piece_along(y, window, origin, n.cross(dir.get()).normalize())?;
        Some(low.max(T::zero() - high))
    };
    match (a.0.conic(), b.0.conic()) {
        (Some(_), Some(_)) => rounds_apart(a, b),
        (Some(k), None) => conic_off_segment(k, a.1, b),
        (None, Some(k)) => conic_off_segment(k, b.1, a),
        (None, None) => Some(side(a, b)?.max(side(b, a)?)),
    }
}

/// **A lower bound on the distance between the conic `k` over `window`
/// and a segment** (`None` when the piece is not a segment), read as a
/// distance from the point the conic stores
/// ([`geom::Position::segment_distance_over`]).
// sole-bounds: selection — `apart`'s segment-against-a-conic reading: it reads no bracket itself
// (its reads are `Position::segment_distance_over`'s), and its result is one term of
// `CapSliver::inside_point` or `ring_inside`, which only `sure` decides, so it inherits that door's
// DL5(b) disposition and no other
fn conic_off_segment<T: Bounds>(
    k: &dyn geom::Conic<T>,
    window: (T, T),
    (carrier, span): Piece<'_, T>,
) -> Option<T> {
    let geom::Line { origin, dir } = carrier.as_line()?;
    Some(
        k.position()
            .segment_distance_over(origin, dir, span, window),
    )
}

/// **A lower bound on the distance between two conic pieces in one
/// plane**, each conic's whole carrier read against the other's piece:
/// every point of the other piece is
/// `‖x − o‖ ∈ [near, far]` from its centre ([`piece_distance`]), so at
/// least `near − radius` from it outside and `radius − far` inside. An
/// ellipse is read the same way through the disc of its major
/// semi-axis, which holds it, and the disc of its minor, which it holds.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
#[expect(
    clippy::disallowed_methods,
    reason = "two conics compared through one's centre: owed one's level along the other's position (work/curve/two-conics-are-compared-through-three-doors.md)"
)]
fn rounds_apart<T: Decide + Bounds>(a: Piece<'_, T>, b: Piece<'_, T>) -> Option<T> {
    let round = |c: &Curve3<T>| {
        c.conic()
            .map(|k| (k.frame().origin(), k.speed_hi(), k.speed_lo()))
    };
    let about = |(o, outer, inner): (Point3<T>, T, T), (carrier, window): Piece<'_, T>| {
        let (near, far) = piece_distance(carrier, window, o)?;
        Some((near - outer).max(inner - far))
    };
    Some(about(round(a.0)?, b)?.max(about(round(b.0)?, a)?))
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
impl<T: Decide + Bounds> CapSliver<T> {
    /// **How surely the point `p` of the end plane lies inside `S`**:
    /// positive when it certainly does; `None` on a chord end whose rims
    /// are not lines, or where a rim has no closed form.
    ///
    /// `S` is the region the Jordan curve `A ∪ Pa ∪ Pb` bounds (the arc
    /// and the two rim pieces), and the section's centre `c` is not in
    /// it: the section is convex and `S` lies outside it. The segment
    /// `[c, p]` meets the section's boundary once, and that point is on
    /// `A` when `p` lies outside the section and strictly inside the
    /// wedge `A` subtends at `c`, the arc running under half a turn. If
    /// the segment also misses both rim pieces it crosses the curve once,
    /// so `p` is inside. The reading is the least of `p`'s distance
    /// outside the section (`minor·(ρ − 1)`, `ρ` its scaled radius), its
    /// distance inside each of the wedge's two lines, and the segment's
    /// clearance from each rim piece ([`apart`]).
    ///
    /// On a chord end `S` is the triangle ([`Exact::Triangle`]), and the
    /// reading is `p`'s least distance inside its three sides.
    fn inside_point(&self, p: Point3<T>) -> Option<T> {
        let b = match &self.exact {
            Exact::Round(b) => b,
            Exact::Triangle(sides) => {
                return sides
                    .iter()
                    .map(|(o, m)| (p - *o).dot(*m))
                    .reduce(|a, b| a.min(b));
            }
            Exact::Unread => return None,
        };
        let section = self.inside?;
        let q = p - self.center;
        let [ua, ub] = b.feet.map(|f| f - self.center);
        let mut least = (section.minor() * (section.scaled(q) - T::one()))
            .min(b.axis.cross(ua).normalize().dot(q))
            .min(ub.cross(b.axis).normalize().dot(q));
        let (ray, reach) = geom::Line::chord(self.center, p);
        let (ray, span) = (Curve3::Line(ray), (T::zero(), reach));
        for (rim, window) in &b.rims {
            least = least.min(apart((&ray, span), (rim, *window), b.axis)?);
        }
        Some(least)
    }

    /// **Whether `S` is read as its exact triangle**, which is convex.
    pub(in crate::blend) fn convex(&self) -> bool {
        matches!(self.exact, Exact::Triangle(_))
    }

    /// **How surely the point `p` of the end plane lies outside `S`**:
    /// positive when it certainly does — outside `Ω` ([`Self::beyond`]),
    /// or inside the section, which `S` lies outside of
    /// (`minor·(1 − ρ)`, as [`SectionFrame::depth`] reads it), or on a
    /// chord end past a side of the triangle.
    fn outside_point(&self, p: Point3<T>) -> T {
        let q = p - self.center;
        let beyond = self.beyond(q);
        if let Exact::Triangle(sides) = &self.exact {
            return sides
                .iter()
                .map(|(o, m)| T::zero() - (p - *o).dot(*m))
                .fold(beyond, |a, b| a.max(b));
        }
        self.inside.map_or(beyond, |section| {
            beyond.max(section.minor() * (T::one() - section.scaled(q)))
        })
    }

    /// [`EDGE_SAMPLES`] places along the `carrier` over `window`, ends
    /// included: the witnesses the reading against `S` decides, exactly
    /// where each is read, so how many there are decides only how
    /// readily a crossing is told from a bound.
    fn places(carrier: &Curve3<T>, (ta, tb): (T, T)) -> impl Iterator<Item = Point3<T>> + '_ {
        (0..EDGE_SAMPLES)
            .map(move |i| carrier.eval(geom_brep::schedule_param(ta, tb, i, EDGE_SAMPLES)))
    }

    /// **A cycle of the end face read against `S` itself**, three ways
    /// ([`CycleReading`]): `pieces` is every edge of the cycle but the
    /// two rims the cut shortens, and `cut` whether the cycle carries
    /// them. A crossing needs a witness on each side; the cut cycle always
    /// has points outside, its rims running on past the feet, and is
    /// never read inside. The witnesses are samples, so a cycle that
    /// crosses with none on one side reads as a bound, never as inside.
    pub(in crate::blend) fn read_cycle(
        &self,
        pieces: &[Piece<'_, T>],
        cut: bool,
        band: Band,
    ) -> CycleReading<T> {
        if !cut
            && let Some(depth) = self
                .ring_inside(pieces)
                .filter(|d| sure(RING_INSIDE, *d, band))
        {
            return CycleReading::Inside(T::zero() - depth);
        }
        let deepest = pieces
            .iter()
            .filter_map(|&(carrier, window)| self.reaches_in(carrier, window))
            .filter(|x| sure(REACHES_IN, *x, band))
            .reduce(|m, x| m.max(x));
        let reaches_out = cut
            || pieces.iter().any(|&(carrier, window)| {
                self.reaches_out(carrier, window)
                    .is_some_and(|x| sure(REACHES_OUT, x, band))
            });
        match deepest.filter(|_| reaches_out) {
            Some(depth) => CycleReading::Crossing(T::zero() - depth),
            None => CycleReading::Bound,
        }
    }

    /// **How surely some point of an end-face edge lies inside `S`**:
    /// positive when one of its witnesses does ([`Self::inside_point`]).
    fn reaches_in(&self, carrier: &Curve3<T>, window: (T, T)) -> Option<T> {
        Self::places(carrier, window).try_fold(None, |most: Option<T>, p| {
            let x = self.inside_point(p)?;
            Some(Some(most.map_or(x, |m| m.max(x))))
        })?
    }

    /// **How surely some point of an end-face edge lies outside `S`**:
    /// positive when one of its witnesses does ([`Self::outside_point`]).
    fn reaches_out(&self, carrier: &Curve3<T>, window: (T, T)) -> Option<T> {
        Self::places(carrier, window)
            .map(|p| self.outside_point(p))
            .reduce(|m, x| m.max(x))
    }

    /// **How surely a whole cycle of the end face lies inside `S`**:
    /// positive when it certainly does, and then a lower bound on its
    /// distance from `∂S`; `None` on a chord end whose rims are not
    /// lines, or for a piece with no closed form. `pieces` is every edge
    /// of the cycle.
    ///
    /// A connected curve that misses `∂S` lies wholly inside `S` or
    /// wholly outside it, so it is inside when it misses the arc, misses
    /// both rim pieces and has one point inside. Each piece misses the
    /// arc by lying outside the section ([`SectionFrame::outside`]), and
    /// the cycle's first point is read by [`Self::inside_point`]. A cycle
    /// that carries no rim misses the rim pieces already, a face's cycles
    /// being disjoint; their clearance ([`apart`]) is read for the depth,
    /// which it bounds where the cycle is nearest a rim.
    ///
    /// On a chord end `S` is the triangle, the intersection of three
    /// half-planes, so a cycle lies inside it when every piece stays
    /// inside each side, its least reach along the side's inward normal
    /// ([`piece_along`]) positive; the least of those is its depth.
    fn ring_inside(&self, pieces: &[Piece<'_, T>]) -> Option<T> {
        let b = match &self.exact {
            Exact::Round(b) => b,
            Exact::Triangle(sides) => {
                let mut least: Option<T> = None;
                for &(carrier, window) in pieces {
                    for (o, m) in sides {
                        let (low, _) = piece_along(carrier, window, *o, *m)?;
                        least = Some(least.map_or(low, |l| l.min(low)));
                    }
                }
                return least;
            }
            Exact::Unread => return None,
        };
        let section = self.inside?;
        let (first, (t0, _)) = *pieces.first()?;
        let mut least = self.inside_point(first.eval(t0))?;
        for &(carrier, window) in pieces {
            least = least.min(section.outside(carrier, window, self.center)?);
            for (rim, rim_window) in &b.rims {
                least = least.min(apart((carrier, window), (rim, *rim_window), b.axis)?);
            }
        }
        Some(least)
    }

    /// **The region a cut-off removes from its end face**, read off the
    /// source before any mutation. `rims` pairs each rim with its foot,
    /// `face_a`'s first. `reach` and the floors are read over the rim
    /// pieces alone (the type's doc says why the end curve adds none);
    /// the end curves differ in `center`, `inside` and `exact`, and a
    /// round end's window from `face_a`'s foot to `face_b`'s is read
    /// only to check that it runs forward.
    ///
    /// # Errors
    ///
    /// [`BlendError::UnsupportedGeometry`] when a rim carries no
    /// certified line, circle or ellipse; [`BlendError::UnbuiltEnd`] from
    /// a foot off its rim's span; [`BlendError::BodyNotIntact`] when the
    /// old vertex, a rim, or the end face's half of a rim does not
    /// resolve, or a round end curve does not run forward from one foot
    /// to the other.
    #[expect(
        clippy::disallowed_methods,
        reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn of(
        body: &Body<T>,
        vertex: VertexKey,
        cap: FaceKey,
        rims: [(EdgeKey, Point3<T>); 2],
        curve: &EndCurve<T>,
    ) -> Result<Self, BlendError> {
        let pv = point_of(body, vertex)
            .ok_or_else(|| unresolved(EntityId::Vertex(vertex), "a cut-off's old vertex"))?;
        let [(rim_a, foot_a), (rim_b, foot_b)] = rims;
        // The rims' pieces from their feet to the old vertex.
        let pieces = [
            rim_piece(body, rim_a, vertex, foot_a)?,
            rim_piece(body, rim_b, vertex, foot_b)?,
        ];
        // The end curve's centre, and on a round end the section's frame.
        let (center, round) = match curve {
            EndCurve::Chord => (foot_a.mid(foot_b), None),
            EndCurve::Round(arc) => {
                // The carrier moved to the origin, its major semi-axis
                // first (as `Curve3::major_frame` reads it).
                let origin = Point3::origin();
                let (center, axis, shape) = match *arc {
                    Curve3::Circle(circle) => (
                        circle.frame().origin(),
                        circle.axis(),
                        SectionShape::Circle(circle.centred_at(origin)),
                    ),
                    Curve3::Ellipse(the_ellipse) => {
                        let major_first = the_ellipse.major_first();
                        (
                            the_ellipse.frame().origin(),
                            the_ellipse.axis(),
                            SectionShape::Ellipse(major_first.centred_at(origin)),
                        )
                    }
                    Curve3::Line(_)
                    | Curve3::Spiric { .. }
                    | Curve3::Nurbs(_)
                    | Curve3::Periodic(_) => {
                        return Err(unbuilt_geometry(
                            EntityId::Vertex(vertex),
                            "a cut-off's round end curve is neither a circle nor an ellipse",
                        ));
                    }
                };
                let backward = || {
                    disagrees(
                        EntityId::Vertex(vertex),
                        "a cut-off's round end curve does not run forward from one foot to \
                         the other",
                    )
                };
                let (ta, tb) = arc_window(arc, foot_a, None, foot_b).ok_or_else(backward)?;
                if !(tb - ta).ends().is_some_and(|x| x.lo() > 0.0) {
                    return Err(backward());
                }
                let frame = SectionFrame { shape };
                (center, Some((frame, axis)))
            }
        };
        let toward = (pv - center).normalize();
        let mut directions = vec![toward];
        if let Some((frame, _)) = round {
            let (u, w) = frame.conic().plane_basis();
            directions.extend([u, -u, w, -w]);
        }
        // `reach` and the floors over the rim pieces alone: `A` adds no
        // extreme of its own.
        let extent = |i: usize| {
            let (carrier, window) = &pieces[i];
            let unsupported = || {
                unbuilt_geometry(
                    EntityId::Edge(rims[i].0),
                    "an end face's rim is neither a line, a circle nor an ellipse, the only \
                     rims the sliver's extent is read over",
                )
            };
            let (_, far) = piece_distance(carrier, *window, center).ok_or_else(unsupported)?;
            let lows = directions
                .iter()
                .map(|&d| Some(piece_along(carrier, *window, center, d)?.0))
                .collect::<Option<Vec<T>>>()
                .ok_or_else(unsupported)?;
            Ok::<_, BlendError>((far, lows))
        };
        let ((far_a, lows_a), (far_b, lows_b)) = (extent(0)?, extent(1)?);
        let reach = far_a.max(far_b);
        let floors = directions
            .iter()
            .zip(lows_a.into_iter().zip(lows_b))
            .map(|(&d, (a, b))| (d, a.min(b)))
            .collect();
        // A chord end whose rims are lines cuts off the triangle
        // `V, foot_a, foot_b`.
        let lines = pieces.iter().all(|(c, _)| !c.is_curved());
        let exact = match round {
            Some((_, axis)) => Exact::Round(SliverBoundary {
                feet: [foot_a, foot_b],
                axis,
                rims: pieces.map(|(carrier, window)| (carrier.clone(), window)),
            }),
            None if lines => Exact::triangle(pv, foot_a, foot_b),
            None => Exact::Unread,
        };
        Ok(Self {
            cap,
            rims: [rim_a, rim_b],
            center,
            inside: round.map(|(frame, _)| frame),
            reach,
            floors,
            exact,
        })
    }
}

/// **Where a foot lands on its rim**: the parameter the carve splits the
/// rim at, strictly inside the rim's stored span — or the one refusal
/// for a foot that is not ([`UnbuiltEnd::FootInsideAFace`]), read at the plan on
/// the source rim and again by the carve on the live one. Between the
/// two reads the only thing that changes a rim is another cut-off's
/// split from its other end, which [`shared_rims_clear`] meters first.
///
/// # Errors
///
/// [`BlendError::UnbuiltEnd`] for a foot off its rim's span;
/// [`BlendError::UnsupportedGeometry`] / [`BlendError::BodyNotIntact`]
/// from the read ([`split_param_in_span`]).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
pub(in crate::blend) fn foot_param<T: Decide + Bounds>(
    body: &Body<T>,
    rim: EdgeKey,
    vertex: VertexKey,
    foot: Point3<T>,
) -> Result<T, BlendError> {
    split_param_in_span(body, rim, foot)?
        .ok_or_else(|| unbuilt_end(UnbuiltEnd::FootInsideAFace { vertex }))
}

/// **Two splits on one rim, metered before any mutation.** A rim
/// joins two vertices and a band may be cut off at each — two bands
/// on one end face share its rim, and so do two bands whose end faces
/// are each other's supports — and a turn splits its third edge at its
/// foot, which may be a cut-off's rim at its other end or another
/// turn's third edge. `feet` lists every such split as `(rim, the
/// vertex the split is taken beside, the foot)`. The first carve splits
/// the rim at its foot and the second splits the piece that is left, so
/// the second foot must lie on that piece: the two feet in order along
/// the rim,
/// each nearer its own cut-off's vertex, apart by a margin
/// (`BlendDecision::CutOffFeet`, the span between them metered into meters
/// as `topo`'s edge split meters its interior test) decided definitely
/// positive. Feet that cross or coincide refuse typed here, naming the
/// shared rim; feet apart only within the band escalate.
///
/// # Errors
///
/// [`BlendError::UnbuiltEnd`] ([`UnbuiltEnd::FeetCross`] on the rim, or
/// [`UnbuiltEnd::FootInsideAFace`] from a foot's read);
/// [`BlendError::Escalated`] for feet apart within the band;
/// [`BlendError::UnsupportedGeometry`] / [`BlendError::BodyNotIntact`]
/// from a rim's read.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
pub(in crate::blend) fn shared_rims_clear<T: Decide + Bounds>(
    body: &Body<T>,
    feet: impl IntoIterator<Item = (EdgeKey, VertexKey, Point3<T>)>,
    band: Band,
) -> Result<(), BlendError> {
    let mut feet: Vec<(EdgeKey, VertexKey, Point3<T>)> = feet.into_iter().collect();
    feet.sort_by_key(|&(rim, v, _)| (rim, v));
    for pair in feet.windows(2) {
        let [(rim, v0, f0), (r1, v1, f1)] = [pair[0], pair[1]];
        if rim != r1 {
            continue;
        }
        let (t0, t1) = (
            foot_param(body, rim, v0, f0)?,
            foot_param(body, rim, v1, f1)?,
        );
        let (carrier, _) = stored_piece(body, rim)?;
        let rate = match *carrier {
            Curve3::Line(_) => InfSpeed::new(T::one()),
            // A conic's speed is never below its floor (its smaller
            // semi-axis).
            Curve3::Circle(_) | Curve3::Ellipse(_) => {
                match geom::carrier_speed::speed_floor(carrier) {
                    Some(floor) => floor,
                    None => unreachable!("`speed_floor` answers a circle and an ellipse"),
                }
            }
            Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_) => {
                return Err(unbuilt_geometry(
                    EntityId::Edge(rim),
                    "a rim two cut-offs share is neither a line, a circle nor an ellipse",
                ));
            }
        };
        let he_plus = body
            .get_edge(rim)
            .ok_or_else(|| unresolved(EntityId::Edge(rim), "a shared rim"))?
            .he_plus;
        // The stored window runs along `he_plus`, so the foot of the
        // cut-off at its start must come first.
        let span = if body.get_half_edge(he_plus).map(|h| h.start) == Some(v0) {
            t1 - t0
        } else {
            t0 - t1
        };
        feet_in_order(rim, Margin::metered(span, rate), band)?;
    }
    Ok(())
}

/// **Two of a band's feet in order and definitely apart along `edge`**
/// (`BlendDecision::CutOffFeet`): the one decision behind every feet-order
/// meter, two cut-offs' feet on a shared rim ([`shared_rims_clear`]) and
/// a straight link's two feet beside a junction
/// ([`crate::blend::junction::feet_clear`]). `margin` is the separation
/// from the first foot to the second in metres, as
/// [`UnbuiltEnd::FeetCross`]'s field says for each caller.
///
/// # Errors
///
/// [`BlendError::UnbuiltEnd`] ([`UnbuiltEnd::FeetCross`], with the margin)
/// where the feet cross or coincide; [`BlendError::Escalated`] for feet
/// apart only within the band.
pub(in crate::blend) fn feet_in_order<T: Decide>(
    edge: EdgeKey,
    margin: Margin<T>,
    band: Band,
) -> Result<(), BlendError> {
    let decision = BlendDecision::CutOffFeet;
    let decided = classify_reported(BlendSite::edge(edge), decision, margin, band)?;
    match decided.sign {
        Sign::Positive => Ok(()),
        Sign::Zero | Sign::Negative => Err(unbuilt_end(UnbuiltEnd::FeetCross {
            edge,
            margin: ClassifiedMargin::of(decided, band),
        })),
    }
}

/// **One rim's piece from its foot to the old vertex**: the rim's stored
/// carrier and the window of the piece on it. The stored window runs
/// along `he_plus` (`topo`'s edge-direction invariant), so the vertex
/// sits at the window's start when `he_plus` starts there and at its
/// end otherwise; the foot's parameter is the one the carve splits the
/// rim at.
///
/// # Errors
///
/// [`BlendError::UnbuiltEnd`] from the foot's parameter
/// ([`foot_param`]); [`BlendError::BodyNotIntact`] when the rim does not
/// resolve, carries no certified carrier, or does not end at `vertex`.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
fn rim_piece<T: Decide + Bounds>(
    body: &Body<T>,
    rim: EdgeKey,
    vertex: VertexKey,
    foot: Point3<T>,
) -> Result<Piece<'_, T>, BlendError> {
    let (start, end) = body
        .edge_vertices(rim)
        .ok_or_else(|| unresolved(EntityId::Edge(rim), "an end face's rim"))?;
    let (carrier, (t0, t1)) = stored_piece(body, rim)?;
    let t = foot_param(body, rim, vertex, foot)?;
    if start == vertex {
        Ok((carrier, (t0, t)))
    } else if end == vertex {
        Ok((carrier, (t, t1)))
    } else {
        Err(disagrees(
            EntityId::Edge(rim),
            "an end face's rim does not end at the band's old vertex",
        ))
    }
}

/// **The two rims of an end face at `vertex`**, and the end face, read
/// off the LIVE body through the battery's one home for the rule
/// ([`cap_incidence`]): of the three edges at the vertex, the two other
/// than the crease each join one of the band's supports to one third
/// face, and that face — one face, shared — is the end face. Returned as
/// `(rim on face_a, rim on face_b, end face)`. Where the battery reports
/// an end that does not have this shape as unclassifiable, the surgery
/// reports it as a body that disagrees with the verdict it was handed —
/// the same fact, in each door's own words.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`]: the incidence is not the end face the
/// battery classified.
pub(in crate::blend) fn end_rims<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
    crease: EdgeKey,
    face_a: FaceKey,
    face_b: FaceKey,
) -> Result<(EdgeKey, EdgeKey, FaceKey), BlendError> {
    cap_incidence(body, vertex, crease, face_a, face_b).ok_or_else(|| {
        disagrees(
            EntityId::Vertex(vertex),
            "a band's end is not the end face the verdict classified: its other two edges do \
             not each join one support to one shared end face",
        )
    })
}

/// Split one rim at the trimline's foot on it, recording the foot and
/// the surviving piece as births of this carve.
///
/// The split's provenance — which piece is a fragment of which source,
/// and whether the dying piece is a retirement — is [`split_fragment`]'s
/// and [`retire_fragment`]'s, shared with the ladder rim phase's
/// meridian splits. The `near` piece always dies here: it is the remnant
/// the end face's `kev` folds away with the sliver.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
#[allow(clippy::too_many_arguments)]
fn split_rim<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    rim: EdgeKey,
    vertex: VertexKey,
    support: FaceKey,
    foot: Point3<T>,
    rec: &mut BlendNaming,
    tol: Tol,
) -> Result<SplitFragments, BlendError> {
    let t = foot_param(body, rim, vertex, foot)?;
    let frag = split_fragment(body, rim, vertex, t, None, rec, "end rim split", tol)?;
    rec.feet.push((frag.vertex, vertex, support));
    retire_fragment(rec, frag.near, frag.source);
    Ok(frag)
}

/// One new edge awaiting its description, as
/// [`Described`](crate::blend::surgery::Described) holds it.
pub(in crate::blend) type DescribedEdge<T> =
    (EdgeKey, ContactCarrier<T>, crate::blend::chain::LinkAt);

/// The two split rims of one cut-off end — `face_a`'s, then `face_b`'s —
/// as [`cut_off`] leaves them for [`fold_sliver`].
pub(in crate::blend) struct CutRims {
    pub(in crate::blend) a: SplitFragments,
    pub(in crate::blend) b: SplitFragments,
}

/// **Whether a band's end takes from the end face `face` at `v`, or gives to
/// it.** The face's corner there is the blended edge's wedge where that edge
/// runs into the solid behind the face, and what the wedge leaves where it runs
/// out in front. At a corner that points out the end curve crosses the face, so
/// the band cuts a part of it off or covers it; at one that points in, it runs
/// beyond the face. So an edge's convexity alone does not say: a fill gives to
/// the top it ends in, and covers a part of the wall or floor it ends at.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when a cell does not resolve;
/// [`BlendError::UnsupportedGeometry`] where the side does not read, which the
/// battery's classification of the end as transverse leaves no route to.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
fn end_takes<T: Decide + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    v: VertexKey,
    link: &Link<T>,
) -> Result<bool, BlendError> {
    let crease = link.edge();
    let at = point_of(body, v).ok_or_else(|| unresolved(EntityId::Vertex(v), "a band's end"))?;
    let out = outward(body, face, at)
        .map_err(|miss| surface_missed(face, "a cut-off's end face's stored surface", miss))?;
    let (start, _) = body
        .edge_vertices(crease)
        .ok_or_else(|| unresolved(EntityId::Edge(crease), "a blended edge"))?;
    let (carrier, (t0, t1)) = stored_piece(body, crease)?;
    let leaves = if start == v {
        carrier.deriv(t0)
    } else {
        -carrier.deriv(t1)
    };
    let ahead = leaves.dot(out).ends();
    let into = match ahead.map(|x| (x.lo() > 0.0, x.hi() < 0.0)) {
        Some((true, _)) => false,
        Some((_, true)) => true,
        _ => {
            return Err(unbuilt_geometry(
                EntityId::Edge(crease),
                "the side of its end face that a blended edge leaves on",
            ));
        }
    };
    Ok(into == (link.convexity == Convexity::Convex))
}

/// **Carve step 1 at one end**: split both rims at their feet, then
/// `mef` the end curve across the end face between them, in the end
/// face's cycle that carries the old vertex. Returns the split rims and
/// the end curve's edge with the carrier the description pass attaches
/// (a scaffold chord until then).
///
/// # Errors
///
/// [`BlendError::Op`] when an Euler operator refuses;
/// [`BlendError::UnbuiltEnd`] for a foot off its live rim's span
/// ([`foot_param`]), which the plan's reads and [`shared_rims_clear`]
/// leave no route to; [`BlendError::UnsupportedGeometry`] from a rim's
/// read; [`BlendError::BodyNotIntact`] where a cycle read disagrees with
/// the plan.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the shared
// cut-off, reading brackets only through the piece meters and seam_split_param's window test
pub(in crate::blend) fn cut_off<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    end: &EndCut<T>,
    link: &Link<T>,
    rec: &mut BlendNaming,
    tol: Tol,
) -> Result<(CutRims, DescribedEdge<T>), BlendError> {
    let v = end.vertex;
    let (crease, face_a, face_b) = (link.edge(), link.face_a, link.face_b);
    // Live, not planned: an earlier carve on the same end face may have
    // split the rim this end shares with it.
    let (rim_a, rim_b, face) = end_rims(body, v, crease, face_a, face_b)?;
    if face != end.face {
        return Err(disagrees(
            EntityId::Vertex(v),
            "a cut-off's end face is not the one the plan read",
        ));
    }
    let a = split_rim(body, rim_a, v, face_a, end.foot_a, rec, tol)?;
    let b = split_rim(body, rim_b, v, face_b, end.foot_b, rec, tol)?;
    // In the end face's cycle the half-edge ENDING at the old vertex
    // starts at one foot; two positions on, the half-edge starts at the
    // other.
    let ends_at_v = |body: &Body<T>, he: HalfEdgeKey| body.half_edge_end(he) == Some(v);
    let (he1, he2, x, y) = chord_site(body, end.face, |row| ends_at_v(body, row.0), 0, 2)?;
    if !((x == a.vertex && y == b.vertex) || (x == b.vertex && y == a.vertex)) {
        return Err(disagrees(
            EntityId::Vertex(v),
            "an end face's cycle around the old vertex is not flanked by the two feet just split",
        ));
    }
    let (px, py) = (
        point_of(body, x).ok_or_else(|| unresolved(EntityId::Vertex(x), "a foot"))?,
        point_of(body, y).ok_or_else(|| unresolved(EntityId::Vertex(y), "a foot"))?,
    );
    let created = body
        .mef(
            MefSite::Chords { he1, he2 },
            EdgeCurveSpec::line_between(px, py),
            FaceSurface::Inherit,
            tol,
        )
        .map_err(|e| op("end cut-off mef", e))?;
    rec.arcs.push((created.edge, v, crease));
    // What the cut runs round is the end face's own, or it lies beyond the
    // face's old corner, which the face then reaches.
    if end_takes(body, end.face, v, link)? {
        rec.cut_part(body, &created, (crease, link.convexity));
    } else {
        rec.grown.push(end.face);
    }
    Ok((
        CutRims { a, b },
        (
            created.edge,
            end.carrier(),
            crate::blend::chain::LinkAt::edge(crease),
        ),
    ))
}

/// **Carve step 3 at one end**: fold the sliver into `band` across the
/// `face_a`-side rim remnant, then retire the `face_b`-side remnant —
/// now a spur — together with the old vertex.
///
/// # Errors
///
/// [`BlendError::Op`] when an Euler operator refuses;
/// [`BlendError::BodyNotIntact`] when a remnant does not resolve;
/// [`BlendError::SurgeryInvariant`] from the face-destroying door.
pub(in crate::blend) fn fold_sliver<T: Decide>(
    body: &mut Body<T>,
    sources: &SourceFaces,
    band: FaceKey,
    vertex: VertexKey,
    rims: &CutRims,
    rec: &mut BlendNaming,
    tol: Tol,
) -> Result<(), BlendError> {
    let (ahp, ahm) = halves_of(body, rims.a.near)
        .ok_or_else(|| unresolved(EntityId::Edge(rims.a.near), "a split rim's near piece"))?;
    // The sliver is on whichever side of the near piece is NOT the band.
    let dying = if body.face_of_half_edge(ahp) == Some(band) {
        ahm
    } else {
        ahp
    };
    sources.kef_minted(body, dying, "end sliver kef", tol)?;
    let (bhp, bhm) = halves_of(body, rims.b.near)
        .ok_or_else(|| unresolved(EntityId::Edge(rims.b.near), "a split rim's near piece"))?;
    let spur = if body.half_edge_end(bhm) == Some(vertex) {
        bhm
    } else {
        bhp
    };
    // The sliver's `kef` left the near piece a spur at the old vertex,
    // so it has valence one and the keys-only kill merges no fan.
    debug_assert!(
        body.kev_merged_members(spur).is_ok_and(|m| m.is_empty()),
        "end vertex kev: the near piece is a spur at the old vertex"
    );
    body.kev(spur).map_err(|e| op("end vertex kev", e))?;
    rec.dead.vertices.push(vertex);
    Ok(())
}

/// The end face's calls of `reach::sure`, one site per call.
const RING_INSIDE: TestSite = TestSite::new(
    "blend_end_face_ring_inside",
    "a ring lies surely inside the end face",
);
const REACHES_IN: TestSite = TestSite::new(
    "blend_end_face_reaches_in",
    "a piece reaches surely into the end face",
);
const REACHES_OUT: TestSite = TestSite::new(
    "blend_end_face_reaches_out",
    "a piece reaches surely out of the end face",
);

#[cfg(test)]
mod line_meter_fuzz;
#[cfg(test)]
mod poly_rows;

#[cfg(test)]
mod tests {
    use super::{CapSliver, CycleReading, Exact, SectionFrame, SliverBoundary};
    use geom::Curve3;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};
    use topo::{EdgeKey, FaceKey};

    /// A sliver enclosure about the origin in the `z = 0` plane, spelled
    /// in plain numbers so one region builds at every scalar.
    pub(super) struct Region {
        /// The section's major axis's angle, its major and minor
        /// semi-axes; `None` on a chord end.
        pub(super) section: Option<(f64, f64, f64)>,
        pub(super) reach: f64,
        /// Each unit direction `dₖ` and its floor.
        pub(super) floors: Vec<((f64, f64), f64)>,
    }

    impl Region {
        pub(super) fn sliver<T: Real>(&self) -> CapSliver<T> {
            let f = T::from_f64;
            let v = |x: f64, y: f64| Vec3::new(f(x), f(y), f(0.0));
            CapSliver {
                cap: FaceKey::default(),
                rims: [EdgeKey::default(); 2],
                center: Point3::new(f(0.0), f(0.0), f(0.0)),
                inside: self.section.map(|(a, major, minor)| SectionFrame {
                    shape: super::SectionShape::Ellipse(geom::Ellipse::new(
                        geom::Frame::new(
                            Point3::new(f(0.0), f(0.0), f(0.0)),
                            Vec3::new(f(0.0), f(0.0), f(1.0)),
                            v(a.cos(), a.sin()),
                        ),
                        geom_core::Size::fixture(f(major)),
                        geom_core::Size::fixture(f(minor)),
                    )),
                }),
                reach: f(self.reach),
                floors: self
                    .floors
                    .iter()
                    .map(|&((x, y), floor)| (v(x, y), f(floor)))
                    .collect(),
                exact: Exact::Unread,
            }
        }

        /// The straight-edge meter on the segment `a → b`, at `f64` and at
        /// `Interval`.
        pub(super) fn meter(&self, a: (f64, f64), b: (f64, f64)) -> (f64, Interval) {
            let at = |x: f64, y: f64| Point3::new(x, y, 0.0);
            let iv = Interval::from_f64;
            // The segment is its chord, its span in metres, at each scalar
            // from its own two ends.
            let ip = |x: f64, y: f64| Point3::new(iv(x), iv(y), iv(0.0));
            let (line, len) = geom::Line::chord(at(a.0, a.1), at(b.0, b.1));
            let (line_i, len_i) = geom::Line::chord(ip(a.0, a.1), ip(b.0, b.1));
            (
                self.sliver::<f64>().line_clearance(line, (0.0, len)),
                self.sliver::<Interval>()
                    .line_clearance(line_i, (iv(0.0), len_i)),
            )
        }

        /// `G` at `p`, from its definition.
        pub(super) fn g(&self, p: (f64, f64)) -> f64 {
            let rho = p.0.hypot(p.1);
            let v = self.section.map_or(rho - self.reach, |(_, _, minor)| {
                (rho - self.reach).max(minor - rho)
            });
            self.floors
                .iter()
                .fold(v, |v, &((x, y), floor)| v.max(floor - p.0 * x - p.1 * y))
        }

        /// Whether `p` is in `Ω`: within `reach`, outside the section
        /// itself (an ellipse, not its minor disc), and above every floor.
        fn holds(&self, p: (f64, f64)) -> bool {
            let outside = self.section.is_none_or(|(a, major, minor)| {
                let (x, y) = (p.0 * a.cos() + p.1 * a.sin(), p.1 * a.cos() - p.0 * a.sin());
                (x / major).powi(2) + (y / minor).powi(2) >= 1.0
            });
            p.0.hypot(p.1) <= self.reach
                && outside
                && self
                    .floors
                    .iter()
                    .all(|&((x, y), floor)| p.0 * x + p.1 * y >= floor)
        }
    }

    /// The distance from `p` to the segment `a → b`.
    fn to_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx.powi(2) + dy.powi(2))).clamp(0.0, 1.0);
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    }

    /// **The straight-edge meter never reads a segment farther from `Ω`
    /// than it is**, on every segment between two points of a lattice
    /// over and around four regions, at `f64` and at `Interval`: below
    /// the segment's distance to each point of a grid over `Ω`, and not
    /// positive where a sample of the segment is in `Ω`. `Ω` is read off
    /// its own definition, with an elliptic section, so this goes red
    /// if a term of `G` stops bounding the distance to `Ω`.
    ///
    /// It is also the segment's least `G` (the candidate set is
    /// complete): never above a dense run of samples, and never more
    /// than their spacing below their least, `G` being 1-Lipschitz along
    /// the segment. The lattice holds segments along the box's floor
    /// directions, whose crossings with a radial term have a vanishing
    /// leading coefficient and at `Interval` one that straddles zero, and
    /// through the centre; one region repeats a direction, so two affine
    /// terms coincide.
    #[test]
    fn the_line_meter_is_the_least_of_g_and_never_reads_past_omega() {
        let (c, s) = (40f64.to_radians().cos(), 40f64.to_radians().sin());
        let box_floors = vec![
            ((c, s), 0.85),
            ((1.0, 0.0), 0.5),
            ((-1.0, 0.0), -1.3),
            ((0.0, 1.0), 0.1),
            ((0.0, -1.0), -1.25),
        ];
        let regions = [
            (
                "round end",
                Region {
                    section: Some((0.0, 1.0, 1.0)),
                    reach: 1.3,
                    floors: box_floors.clone(),
                },
            ),
            (
                "tilted elliptic end",
                Region {
                    section: Some((0.3, 1.4, 0.8)),
                    reach: 1.5,
                    floors: vec![((c, s), 0.2), ((0.0, -1.0), -1.4)],
                },
            ),
            (
                "chord end",
                Region {
                    section: None,
                    reach: 1.3,
                    floors: vec![((c, s), 0.4)],
                },
            ),
            (
                "a repeated direction",
                Region {
                    section: Some((0.0, 1.0, 1.0)),
                    reach: 1.3,
                    floors: vec![((1.0, 0.0), 0.5), ((1.0, 0.0), 0.5), ((0.0, 1.0), 0.1)],
                },
            ),
        ];
        let lattice: Vec<(f64, f64)> = (0..7)
            .flat_map(|i| (0..7).map(move |j| (i, j)))
            .map(|(i, j)| (-2.0 + f64::from(i) / 1.5, -2.0 + f64::from(j) / 1.5))
            .collect();
        const N: u32 = 400;
        for (what, region) in &regions {
            let omega: Vec<(f64, f64)> = (0..=80)
                .flat_map(|i| (0..=80).map(move |j| (i, j)))
                .map(|(i, j)| (-1.6 + f64::from(i) / 25.0, -1.6 + f64::from(j) / 25.0))
                .filter(|&p| region.holds(p))
                .collect();
            assert!(omega.len() > 100, "{what}: the grid meets Ω");
            let (mut handed_over, mut through) = (0usize, 0usize);
            for (k, &a) in lattice.iter().enumerate() {
                for &b in &lattice[k + 1..] {
                    let len = (b.0 - a.0).hypot(b.1 - a.1);
                    let (m, iv) = region.meter(a, b);
                    let near = omega
                        .iter()
                        .map(|&p| to_segment(p, a, b))
                        .fold(f64::INFINITY, f64::min);
                    let samples = (0..=N).map(|n| {
                        let t = f64::from(n) / f64::from(N);
                        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
                    });
                    let meets = samples.clone().any(|p| region.holds(p));
                    through += usize::from(meets);
                    let least = samples.map(|p| region.g(p)).fold(f64::INFINITY, f64::min);
                    for (scalar, read) in [("f64", m), ("Interval", iv.lo())] {
                        assert!(
                            read <= near + 1e-12 && !(meets && read > 0.0),
                            "{what}, {scalar}: {a:?} → {b:?} reads {read}, but is {near} from \
                             a point of Ω (meets it: {meets})"
                        );
                        assert!(
                            read <= least + 1e-12,
                            "{what}, {scalar}: {a:?} → {b:?}: {read} is above a sampled G {least}"
                        );
                        assert!(
                            read >= least - len / f64::from(2 * N) - 1e-12,
                            "{what}, {scalar}: {a:?} → {b:?}: {read} is below the least G {least}"
                        );
                    }
                    let (chord, chord_len) =
                        geom::Line::chord(Point3::new(a.0, a.1, 0.0), Point3::new(b.0, b.1, 0.0));
                    let carrier = Curve3::Line(chord);
                    let whole = region
                        .sliver::<f64>()
                        .whole_clearance(&carrier, (0.0, chord_len));
                    handed_over += usize::from(m > 1e-3 && whole.is_some_and(|w| w <= 0.0));
                }
            }
            assert!(through > 0, "{what}: some segment runs through Ω");
            if *what == "round end" {
                assert!(
                    handed_over > 0,
                    "{what}: some segment the meter clears is cleared by no one term over its \
                     whole length"
                );
            }
        }
    }

    /// **Far from the centre the meter keeps its digits**: a segment
    /// `10⁴` from `center` at its start, passing `0.9` from it, between
    /// the disc of the minor semi-axis and `reach`. `G` there is least
    /// where the two radial terms cross, at `‖q‖ = 1.15`, and that least
    /// is `−0.15` exactly; the crossing is placed from the line's
    /// distance to `center`, which a spelling that squares `‖q‖` and
    /// subtracts reads `~10⁻⁸` off.
    #[test]
    fn a_segment_far_from_the_centre_reads_its_least_to_rounding() {
        let region = Region {
            section: Some((0.0, 1.0, 1.0)),
            reach: 1.3,
            floors: Vec::new(),
        };
        let t = 0.37f64;
        let (u, n) = ((t.cos(), t.sin()), (-t.sin(), t.cos()));
        let at = |s: f64| (0.9 * n.0 + s * u.0, 0.9 * n.1 + s * u.1);
        let (a, b) = (at(-1.0e4), at(1.0e4));
        let (m, iv) = region.meter(a, b);
        assert!((m + 0.15).abs() < 1e-11, "f64 reads {m}, not −0.15");
        // `1.0047e-10` under: the chord's far end rounds at `1e4` m on
        // its unit direction, where a stated `b − a` landed on `b`.
        assert!(
            iv.lo() <= -0.15 && iv.lo() > -0.15 - 2e-10,
            "Interval reads {iv:?}, not −0.15"
        );
    }

    /// The least of `G` over `a → b`: the least of a dense run of samples,
    /// refined by ternary search about it. Never below the true least.
    fn sampled_least(region: &Region, a: (f64, f64), b: (f64, f64)) -> f64 {
        let at = |t: f64| region.g((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        const N: u32 = 2000;
        let (best, n) = (0..=N)
            .map(|n| (at(f64::from(n) / f64::from(N)), n))
            .fold((f64::INFINITY, 0), |l, r| if r.0 < l.0 { r } else { l });
        let (mut lo, mut hi) = (
            f64::from(n.saturating_sub(1)) / f64::from(N),
            f64::from((n + 1).min(N)) / f64::from(N),
        );
        for _ in 0..100 {
            let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if at(m1) < at(m2) {
                hi = m2;
            } else {
                lo = m1;
            }
        }
        best.min(at(0.5 * (lo + hi)))
    }

    /// **The meter's two claims on `a → b`**: at `f64` it reads the least
    /// `G` to the samples' slack; at `Interval` its enclosure's low end lies
    /// at or below that least and within rounding of the `f64` reading, the
    /// enclosure carrying the gain rather than the whole segment's spread.
    pub(super) fn check(region: &Region, a: (f64, f64), b: (f64, f64), case: impl Fn() -> String) {
        let least = sampled_least(region, a, b);
        // `G` is 1-Lipschitz, so the samples' least is within half a
        // spacing of the true one; rounding grows with the distance from
        // the centre.
        let scale = (b.0 - a.0).hypot(b.1 - a.1);
        let slack = scale / 4000.0 + 1e-14 * (1.0 + a.0.hypot(a.1) + scale);
        let (m, iv) = region.meter(a, b);
        let what = || {
            format!(
                "{}: {a:?} → {b:?}, reach {}, section {:?}, floors {:?}",
                case(),
                region.reach,
                region.section,
                region.floors,
            )
        };
        assert!(
            m <= least + slack && m >= least - slack,
            "f64 reads {m}, the least G is {least}: {}",
            what()
        );
        // The chord's far end is `a + e·len` on its unit direction,
        // rounded at the reach of `a`, where a stated `b − a` landed on `b`
        // exactly: over the length, that rounding is `e`'s width, and the
        // reading carries it at the reach of the centre.
        let far_end = 8.0 * f64::EPSILON * (1.0 + a.0.hypot(a.1)).powi(2) / scale;
        assert!(
            iv.lo() <= least + slack
                && iv.lo() >= m - 1e-12 * (1.0 + a.0.hypot(a.1) + scale) - far_end,
            "Interval reads {iv:?}, f64 {m}, the least G is {least}: {}",
            what()
        );
    }

    /// **A segment `~5·10³` from the centre at its ends, run along one
    /// floor's line, whose least is that floor's flat term**, met near the
    /// foot by a second floor crossing the minor disc's term where the two
    /// differ by little (`a′² ≈ d2`): that crossing's quotient of two
    /// differences reads at `Interval` as a run `10⁻⁷` long. Found by the
    /// line-meter fuzzer at `CAD_FUZZ_SEED=0xa9b25b00fc22acb2`, case 80.
    #[test]
    fn a_far_segment_reads_a_floor_crossing_the_minor_disc_to_rounding() {
        let (a, b) = (
            (2778.682165969168, -3803.6929153369833),
            (-3120.380308781379, 4271.024536003959),
        );
        let region = Region {
            section: Some((0.0, 0.3739873428335117, 0.3739873428335117)),
            reach: 1.168384052714115,
            floors: vec![
                (
                    (0.8074717451340941, 0.5899062474750547),
                    -0.11487650578226152,
                ),
                (
                    (-0.9665909248993477, 0.256323982300181),
                    0.33182995179051883,
                ),
            ],
        };
        check(&region, a, b, || "the far crossing".into());
    }

    /// **Two opposite floors whose terms run all but parallel along the
    /// segment**: their crossing is ill-conditioned (`~10⁻¹¹` here) where
    /// `G` is flat, so only a reading that spreads a term over the
    /// candidate's whole box, rather than along the segment, loses it.
    /// Found by the line-meter fuzzer at `CAD_FUZZ_SEED=0x1281277f8dfa215d`,
    /// case 30.
    #[test]
    fn two_floors_parallel_along_a_segment_read_their_crossing_to_rounding() {
        let region = Region {
            section: Some((0.0, 0.25299113746373153, 0.25299113746373153)),
            reach: 0.7804898663095933,
            floors: vec![
                (
                    (0.7972795443729409, -0.6036102452116562),
                    -0.3595462882329724,
                ),
                (
                    (-0.7972795443729409, 0.6036102452116562),
                    0.3588416431553506,
                ),
                (
                    (0.9816386005106127, 0.19075025029489656),
                    0.11024723871746345,
                ),
                (
                    (-0.9005322168633404, 0.434789289646373),
                    0.021858290386058923,
                ),
                ((0.818640532000699, 0.5743062592081098), -0.0035775011289499),
            ],
        };
        check(
            &region,
            (-0.8131924792185901, -0.4784468841887551),
            (0.9976382564163786, 1.9133917489300676),
            || "the parallel floors".into(),
        );
    }

    /// **The quarter sliver**: a right dihedral's supports `y = −1` and
    /// `x = −1` in the end plane `z = 0`, the unit section about the
    /// origin, so `S` is the square `[−1, 0]²` less the unit disc. The
    /// arc runs a quarter turn about `−z` from the foot `(0, −1)` to
    /// `(−1, 0)`, and the rims from the feet to `V = (−1, −1)`. No
    /// floors: `Ω` is the annulus out to `‖V‖`, which contains `S`.
    fn quarter() -> CapSliver<f64> {
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let v = |x: f64, y: f64| Vec3::new(x, y, 0.0);
        let rim = |o: Point3<f64>, d: Vec3<f64>| {
            // The rim is its chord `o → o + d`, its span in metres.
            (
                Curve3::Line(geom::Line {
                    origin: o,
                    dir: geom_core::UnitVec3::along(d),
                }),
                (0.0, d.norm()),
            )
        };
        CapSliver {
            cap: FaceKey::default(),
            rims: [EdgeKey::default(); 2],
            center: p(0.0, 0.0),
            inside: Some(SectionFrame {
                shape: super::SectionShape::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(p(0.0, 0.0), Vec3::unit_z(), v(1.0, 0.0)),
                    geom_core::Size::fixture(1.0),
                    geom_core::Size::fixture(1.0),
                )),
            }),
            reach: 2f64.sqrt(),
            floors: Vec::new(),
            exact: Exact::Round(SliverBoundary {
                feet: [p(0.0, -1.0), p(-1.0, 0.0)],
                axis: Vec3::new(0.0, 0.0, -1.0),
                rims: [
                    rim(p(0.0, -1.0), v(-1.0, 0.0)),
                    rim(p(-1.0, 0.0), v(0.0, -1.0)),
                ],
            }),
        }
    }

    /// A whole circle of radius `r` about `(x, y)` in the end plane.
    fn ring(x: f64, y: f64, r: f64) -> Curve3<f64> {
        Curve3::circle(
            Point3::new(x, y, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            Vec3::new(1.0, 0.0, 0.0),
        )
    }

    #[allow(clippy::expect_used)]
    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band")
    }

    /// **A point is read inside `S` only inside the wedge between the
    /// feet**: `(−0.9, −0.9)` is inside, `0.1` from both rims (the
    /// segment from the centre clears each by that much); `(0.5, −0.95)`
    /// lies past the foot `(0, −1)`, outside the section and clear of
    /// both rims along its segment from the centre, and only the wedge's
    /// line through that foot reads it out (at `−0.5`, its `x`).
    #[test]
    fn a_point_past_a_foot_is_read_out_by_the_wedge_alone() {
        let s = quarter();
        let inside = s.inside_point(Point3::new(-0.9, -0.9, 0.0));
        assert!(
            inside.is_some_and(|x| (x - 0.1).abs() < 1e-12),
            "(−0.9, −0.9) reads 0.1 inside: {inside:?}"
        );
        let past = s.inside_point(Point3::new(0.5, -0.95, 0.0));
        assert!(
            past.is_some_and(|x| (x + 0.5).abs() < 1e-12),
            "(0.5, −0.95) reads out at −0.5, the wedge's: {past:?}"
        );
    }

    /// **The sliver's three readings of a cycle, with their depths.**
    /// - A ring of radius `0.05` about `(−0.85, −0.85)` is wholly inside,
    ///   `0.1` from both rims: that, not its first point's `0.15` from
    ///   the flat nor its `0.152` from the arc, is its depth.
    /// - A ring of radius `0.3` about `(−0.6, −0.6)` crosses the arc,
    ///   with witnesses on both sides.
    /// - A ring of radius `0.05` touching the arc from outside the
    ///   section has witnesses inside `S` and none certainly outside it:
    ///   a bound, not a crossing.
    /// - The cut cycle has points outside by construction: one inside
    ///   witness makes it a crossing, and it is never read inside.
    #[test]
    fn a_cycle_reads_inside_crossing_or_bound_with_its_depth() {
        let s = quarter();
        let whole = (0.0, std::f64::consts::TAU);
        let inside = ring(-0.85, -0.85, 0.05);
        let got = s.read_cycle(&[(&inside, whole)], false, band());
        assert!(
            matches!(got, CycleReading::Inside(d) if (d + 0.1).abs() < 1e-12),
            "a ring 0.1 from the rims is inside at −0.1: {got:?}"
        );
        let across = ring(-0.6, -0.6, 0.3);
        let got = s.read_cycle(&[(&across, whole)], false, band());
        assert!(
            matches!(got, CycleReading::Crossing(d) if d < 0.0),
            "a ring across the arc crosses: {got:?}"
        );
        let k = 1.05 / 2f64.sqrt();
        let touching = ring(-k, -k, 0.05);
        let got = s.read_cycle(&[(&touching, whole)], false, band());
        assert_eq!(
            got,
            CycleReading::Bound,
            "a ring touching the arc from inside S has no outside witness"
        );
        let got = s.read_cycle(&[(&inside, whole)], true, band());
        assert!(
            matches!(got, CycleReading::Crossing(d) if d < -0.1),
            "the cut cycle crosses on one inside witness: {got:?}"
        );
    }

    /// **The chord end's triangle**: the same dihedral cut off by the
    /// chord between the feet `(0, −1)` and `(−1, 0)`, so `S` is the
    /// triangle with the old vertex `V = (−1, −1)`, read through its
    /// three sides. `Ω` is the disc about the chord's midpoint out to
    /// `V`, on `V`'s side of the chord.
    fn chord_triangle() -> CapSliver<f64> {
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let toward = Vec3::new(-1.0, -1.0, 0.0) / 2f64.sqrt();
        CapSliver {
            cap: FaceKey::default(),
            rims: [EdgeKey::default(); 2],
            center: p(-0.5, -0.5),
            inside: None,
            reach: 0.5 * 2f64.sqrt(),
            floors: vec![(toward, 0.0)],
            exact: Exact::triangle(p(-1.0, -1.0), p(0.0, -1.0), p(-1.0, 0.0)),
        }
    }

    /// **A chord end reads a cycle three ways through its triangle**: a
    /// ring of radius `0.05` about `(−0.85, −0.85)` is inside at exactly
    /// its distance from the two rims, `0.1`; one of radius `0.2` about
    /// the chord's midpoint crosses it, witnesses on both sides; and a
    /// point's reading is its least distance inside the three sides,
    /// negative past one.
    #[test]
    fn a_chord_end_reads_a_cycle_through_its_triangle() {
        let s = chord_triangle();
        let whole = (0.0, std::f64::consts::TAU);
        let inside = ring(-0.85, -0.85, 0.05);
        let got = s.read_cycle(&[(&inside, whole)], false, band());
        assert!(
            matches!(got, CycleReading::Inside(d) if (d + 0.1).abs() < 1e-12),
            "a ring 0.1 from the rims is inside at −0.1: {got:?}"
        );
        let across = ring(-0.5, -0.5, 0.2);
        let got = s.read_cycle(&[(&across, whole)], false, band());
        assert!(
            matches!(got, CycleReading::Crossing(d) if d < 0.0),
            "a ring across the chord crosses: {got:?}"
        );
        let deep = s.inside_point(Point3::new(-0.9, -0.8, 0.0));
        assert!(
            deep.is_some_and(|x| (x - 0.1).abs() < 1e-12),
            "(−0.9, −0.8) reads 0.1 inside, its distance from x = −1: {deep:?}"
        );
        let past = s.inside_point(Point3::new(-0.3, -0.3, 0.0));
        assert!(
            past.is_some_and(|x| (x + 0.4 / 2f64.sqrt()).abs() < 1e-12),
            "(−0.3, −0.3) reads out by its distance past the chord: {past:?}"
        );
    }

    /// **Two crossed feet on a shared ARC read their distance along it**
    /// (`BlendDecision::CutOffFeet`): the parameter span metered at the
    /// carrier's speed, which on a circle of radius one half is that
    /// radius. On the top rim arc from azimuth 0 to 120° of a cylinder
    /// of radius 0.5, the foot beside the 0° vertex stands at 80° and
    /// the foot beside the 120° vertex at 40°, so they cross by 40° of
    /// arc, `0.5 · 2π/9` metres.
    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    fn crossed_feet_on_a_shared_arc_read_their_distance_along_it() {
        use crate::blend::BlendError;
        use crate::blend::UnbuiltEnd;
        let r = 0.5;
        let body = crate::test_support::disc_of_arcs(3, r, 1.0, Tol::witness());
        let at = |deg: f64| {
            let a = deg.to_radians();
            Point3::new(r * Real::cos(a), r * Real::sin(a), 1.0)
        };
        let azimuth = |v: topo::VertexKey| {
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            (p.z == 1.0).then(|| Real::atan2(p.y, p.x).to_degrees().round())
        };
        let (rim, v0, v120) = body
            .edges()
            .find_map(|(k, _)| {
                let (a, b) = body.edge_vertices(k)?;
                match (azimuth(a)?, azimuth(b)?) {
                    (x, y) if x == 0.0 && y == 120.0 => Some((k, a, b)),
                    (x, y) if x == 120.0 && y == 0.0 => Some((k, b, a)),
                    _ => None,
                }
            })
            .expect("the top rim arc from 0 to 120 degrees");
        let band = Band::linear(Tol::witness()).unwrap();
        let got =
            super::shared_rims_clear(&body, [(rim, v0, at(80.0)), (rim, v120, at(40.0))], band);
        let Err(BlendError::UnbuiltEnd(UnbuiltEnd::FeetCross { edge, margin })) = got else {
            panic!("crossed feet on the arc refuse, got {got:?}")
        };
        assert_eq!(edge, rim, "the shared rim");
        assert_eq!(margin.sign, geom_core::Sign::Negative, "crossed feet");
        let reading = margin
            .reading
            .diagnostic_f64_for_error_text()
            .value()
            .expect("a point reading at f64");
        let along = r * 40f64.to_radians();
        assert!(
            (reading + along).abs() < 1e-9,
            "40 degrees of a 0.5 m arc, {along:e} m crossed, got {reading:e} m"
        );
    }
}
