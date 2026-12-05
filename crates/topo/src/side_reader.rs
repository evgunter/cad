//! **The side at infinity of a selection of faces**: which side of its
//! boundary lies outside every face, read off rays aimed at its faces
//! from beyond them, and off its certified volume only where no aim
//! reads ([`side_at_infinity`]). It is the one reader of that fact,
//! and every question that is that fact asks it:
//!
//! - a shell's role, outer or cavity ([`crate::props`]'s
//!   `shell_role`), which check 10 ([`fn@crate::validate`]), the pieces
//!   sort ([`crate::pieces`]), the cavity read of `shell`, the census's
//!   role gate ([`crate::census`]) and `classify_shells` read;
//! - a solid's orientation, check 7 ([`fn@crate::validate`]);
//! - the side of a point no schedule ray reaches, point containment's
//!   missed-ray side ([`crate::solid_contain`]).
//!
//! The rays it casts are point containment's
//! ([`crate::solid_contain`]'s crossing walk), logged under their
//! own rows ([`AIMED_ROWS`]) so the two readers' verdicts stay apart.

use geom_brep::ladder::{Answering, Climb, Rung, climb};
use geom_core::UnitVec3;
use geom_core::{Band, Decide, Indeterminate, Point3, Vec3};

use crate::body::Body;
use crate::entity::{EntityId, FaceKey};
use crate::live::proven;
use crate::ray_walk::RayFault;
use crate::solid_contain::SolidContainment;
use crate::solid_contain::{
    FaceGeo, PointInSolidError, RayHit, RayRows, SolidFaces, face_geo, ray_crossings,
    selection_reach, side_before, uncrossable,
};

/// An aimed ray's rows ([`side_at_infinity`]).
pub(crate) const AIMED_ROWS: RayRows = crate::rows::AIMED_RAY;

/// **Two crossings of an aimed ray in band of each other along it** —
/// what a side-at-infinity reading that lies in band found
/// ([`side_at_infinity`]). Two faces that do not meet, whose crossings
/// of one ray lie in band, are a pair of cells at most that far apart, so
/// a ray reads in band only where a pair does.
#[derive(Clone, Debug, PartialEq)]
pub struct AimedPair {
    /// The shell of the face the ray was aimed at.
    pub shell: crate::entity::ShellKey,
    /// The face the ray was aimed at.
    pub aimed: FaceKey,
    /// The point on it the ray was aimed at, as coordinates: a witness
    /// rendered once, never a value to compare. The point exists only at
    /// the run's scalar, and a refusal payload carries no `f64` out of a
    /// `T: Decide` (#990, `geom_core::real`'s "two shapes that are not
    /// decisions"), so it takes the witness posture
    /// (`census::witness`).
    pub aim: String,
    /// The face of one crossing.
    pub near: FaceKey,
    /// The face of the crossing in band of it.
    pub far: FaceKey,
    /// Their gap along the ray (`bool_point_in_solid_order`), in band: a
    /// magnitude.
    pub gap: Indeterminate,
}

/// **An aimed ray the reader set aside**, and why
/// ([`side_at_infinity`]): the face it was aimed at, where it aimed, and
/// what kept it from reading the side.
#[derive(Clone, Debug, PartialEq)]
pub struct SetAside {
    /// The face the ray was aimed at.
    pub aimed: FaceKey,
    /// The point on it the ray was aimed at, as coordinates; `None`
    /// where no ray was cast at it (a face the ray test has no arm for).
    /// A witness, as [`AimedPair::aim`] is, by #990.
    pub aim: Option<String>,
    /// Why it read nothing.
    pub why: SetAsideWhy,
}

/// Which in-band mark set a ray aside: a corner, a wedge, or a crossing
/// the passage could not order (the point-in-solid door's marks, read
/// into [`SetAsideWhy`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MarkKind {
    /// [`SetAsideWhy::Corner`].
    Corner,
    /// [`SetAsideWhy::Wedge`].
    Wedge,
    /// [`SetAsideWhy::Order`].
    Order,
}

/// Why an aimed ray read nothing ([`SetAside`]).
///
/// **NOT carried to the façade's curated list, and that is a
/// decision rather than an omission** (`scripts/payload-rung-sweep.py`
/// names this rung; the disposition table cites this paragraph as its
/// home). A Rust caller can already name and match it — `pncad`
/// re-exports `topo` whole — and the Python door says which refusal it
/// rides in (`orientation_undecided`, a shell's `corner`) and carries
/// its sentence, which names each ray set aside and why. Publishing it
/// owes the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must tell a corner from
/// a crossing in band of a face's boundary** without reading the
/// sentence. When the façade carries the reading, delete this paragraph
/// and the disposition row with it.
#[derive(Clone, Debug, PartialEq)]
pub enum SetAsideWhy {
    /// It passes within the band of a vertex, and reads nothing (D10,
    /// Booleans): a corner, never a pair.
    Corner {
        /// Two faces at the corner.
        faces: [FaceKey; 2],
        /// The ray's distance from the vertex, in band.
        gap: Indeterminate,
    },
    /// It passes within the band of two edges of one face, narrower than
    /// the band there, and reads nothing (D10, Booleans): a wedge, never
    /// a pair.
    Wedge {
        /// The face and the other face of one of its edges.
        faces: [FaceKey; 2],
        /// The ray's distance from the nearer edge met in band.
        gap: Indeterminate,
    },
    /// It met a face at an edge where the passage's two crossings could
    /// not be ordered at this tolerance, and reads nothing there: an
    /// unordered crossing, never a pair.
    Order {
        /// The two faces of the edge.
        faces: [FaceKey; 2],
        /// The in-band reading of which crossing is nearer.
        gap: Indeterminate,
    },
    /// A crossing it could not place: in band of a face's boundary, or
    /// of a face it met tangentially.
    Crossing(PointInSolidError),
    /// It grazed a face, or crossed nothing it could read.
    Graze,
    /// A face it could not read, or a broken one: a limit, no tolerance
    /// moves.
    Limit(PointInSolidError),
}

impl SetAsideWhy {
    /// **The set-aside a mark of `kind` reads**, at `faces` with its
    /// margin `gap`: the one map from a mark's kind to its reason, which
    /// [`Self::mark`] inverts.
    pub(crate) const fn marked(kind: MarkKind, faces: [FaceKey; 2], gap: Indeterminate) -> Self {
        match kind {
            MarkKind::Corner => Self::Corner { faces, gap },
            MarkKind::Wedge => Self::Wedge { faces, gap },
            MarkKind::Order => Self::Order { faces, gap },
        }
    }

    /// **The mark that set the ray aside**, if a mark in band did: its
    /// kind, its two faces and its margin. The one list of the reasons a
    /// mark gives, which every reader asking "was this ray set aside at a
    /// mark" reads, so a kind added to [`MarkKind`] reaches each of them.
    pub(crate) const fn mark(&self) -> Option<(MarkKind, [FaceKey; 2], Indeterminate)> {
        match *self {
            Self::Corner { faces, gap } => Some((MarkKind::Corner, faces, gap)),
            Self::Wedge { faces, gap } => Some((MarkKind::Wedge, faces, gap)),
            Self::Order { faces, gap } => Some((MarkKind::Order, faces, gap)),
            Self::Crossing(_) | Self::Graze | Self::Limit(_) => None,
        }
    }
}

/// What [`side_at_infinity`] could not read.
#[derive(Clone, Debug)]
pub(crate) enum SideUnread<V> {
    /// An aimed ray read in band on two faces that do not meet, and no
    /// other decided: the first such ray's pair.
    InBand(AimedPair),
    /// No aimed ray read the side, none read a pair in band, and the
    /// fallback refused with `volume`.
    Fallback {
        /// The fallback's refusal.
        volume: V,
        /// How many faces offered an aim.
        aimed: usize,
        /// The rays set aside, in face order.
        set_aside: Vec<SetAside>,
    },
}

/// **A pair's words**: the aimed face and point, the two faces met and
/// their gap, the one text every refusal naming an [`AimedPair`] renders.
pub(crate) struct PairPayload<'a>(pub(crate) &'a AimedPair);

impl core::fmt::Display for PairPayload<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let p = self.0;
        write!(
            f,
            "a ray aimed at {} at {} met {} and {} in band of each other: {}",
            EntityId::Face(p.aimed),
            p.aim,
            EntityId::Face(p.near),
            EntityId::Face(p.far),
            p.gap.payload()
        )
    }
}

/// **What no aimed ray read**, in words: that no face offered an aim,
/// or each ray set aside and why ([`SetAside`]).
pub(crate) struct UnreadRays<'a> {
    /// How many faces offered an aim.
    pub(crate) aimed: usize,
    /// The rays set aside.
    pub(crate) set_aside: &'a [SetAside],
}

impl core::fmt::Display for UnreadRays<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.set_aside.is_empty() {
            return f.write_str(
                "no face of it offers a ray to aim (a point more than the tolerance inside a \
                 planar face, or a point of a curved face)",
            );
        }
        if self.aimed == 0 {
            f.write_str("no ray was aimed: ")?;
        } else {
            write!(
                f,
                "{} of the {} rays aimed at its faces read nothing: ",
                self.set_aside.len(),
                self.aimed
            )?;
        }
        for (k, s) in self.set_aside.iter().enumerate() {
            if k > 0 {
                f.write_str("; ")?;
            }
            write!(f, "at {}", EntityId::Face(s.aimed))?;
            if let Some(aim) = &s.aim {
                write!(f, " (aimed at {aim})")?;
            }
            match &s.why {
                SetAsideWhy::Corner { faces, gap } => write!(
                    f,
                    ", it passed in band of a corner of {} and {}: {}",
                    EntityId::Face(faces[0]),
                    EntityId::Face(faces[1]),
                    gap.payload()
                )?,
                SetAsideWhy::Wedge { faces, gap } => write!(
                    f,
                    ", it passed in band of two edges of {}, narrower than the band there \
                     (one of them shared with {}): {}",
                    EntityId::Face(faces[0]),
                    EntityId::Face(faces[1]),
                    gap.payload()
                )?,
                SetAsideWhy::Order { faces, gap } => write!(
                    f,
                    ", it met the edge between {} and {} where its two crossings could not be \
                     ordered: {}",
                    EntityId::Face(faces[0]),
                    EntityId::Face(faces[1]),
                    gap.payload()
                )?,
                SetAsideWhy::Crossing(PointInSolidError::Escalated { face, diag }) => write!(
                    f,
                    ", its crossing of {} in band of that face's boundary: {}",
                    EntityId::Face(*face),
                    diag.payload()
                )?,
                SetAsideWhy::Crossing(e) => write!(f, ", a crossing in band: {}", e.summary())?,
                SetAsideWhy::Graze => {
                    f.write_str(", a graze or a tie, or no crossing it could place")?;
                }
                SetAsideWhy::Limit(PointInSolidError::KindUnsupported { face, kind }) => write!(
                    f,
                    ", {} is a {} surface, which no ray can cross yet",
                    EntityId::Face(*face),
                    kind.word()
                )?,
                SetAsideWhy::Limit(e) => write!(f, ", {}", e.summary())?,
            }
        }
        Ok(())
    }
}

impl<V> SideUnread<V> {
    /// The first limit an aimed ray met, where one did: a face it could
    /// not read (a spindle sheet's, a spline face with no trim), or a
    /// broken one.
    pub(crate) fn limit(&self) -> Option<&PointInSolidError> {
        match self {
            Self::Fallback { set_aside, .. } => set_aside.iter().find_map(|s| match &s.why {
                SetAsideWhy::Limit(e) => Some(e),
                _ => None,
            }),
            Self::InBand(_) => None,
        }
    }
}

/// An aim: a point on a face and the face's outward normal there.
type Aim<T> = (Point3<T>, Vec3<T>);

/// **Where a ray aimed at `face` aims**, and the face's outward normal
/// there. A planar face whose every edge is a line or a circle arc aims at
/// a point stepped in from its first edge ([`loop_aim`]), which asks
/// nothing: the ray meets the edges it passes, however near, and crosses
/// the face by the turn of its loops ([`ray_crossings`]). Another planar
/// face aims at a point certified strictly inside it
/// ([`crate::stands::planar_interior_point`]), and offers none where no
/// candidate certifies. A cylinder or cone face aims at its region's own
/// aim (its boundary's middle points carried onto the surface), a
/// trimmed sphere at its region's own (its first arc's golden-section
/// point stepped toward the face), a torus and a closed sphere at a
/// fixed point of their charts; none of these needs to lie inside the
/// face: the ray's start lies beyond every face whatever it aims at, so
/// its count reads the side wherever it lands, and an aim off the face
/// only steers it. A cylinder's or a sphere's aim lies on its surface by
/// construction, so its normal is the chart's, read without certifying
/// the aim onto the surface; a torus's and a cone's are their face's
/// reader's (below). A cylinder or cone face whose
/// region cannot be read ([`FaceGeo::PartialWall`],
/// [`FaceGeo::PartialCone`]) has no window to aim in and offers none. A
/// spline face's aim is its chart window's middle, its normal the
/// chart's `S_u × S_v` there with the face's sense folded in.
///
/// # Errors
///
/// A planar face that does not walk, or whose in-face walk refuses
/// other than in band; a face that does not resolve.
fn aim_at<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    geo: &FaceGeo<T>,
    band: Band,
) -> Result<Option<Aim<T>>, PointInSolidError> {
    if let Some(geom_brep::PlaneDesc { normal, .. }) = crate::face_normal::face_plane(body, face) {
        let normal = if probe_plane_mid() {
            probe_mid_vec(normal)
        } else {
            normal
        };
        if let Some(aim) = loop_aim(body, face, normal) {
            return Ok(Some((aim, normal)));
        }
        return Ok(crate::stands::planar_interior_point(body, face, band)?.map(|aim| (aim, normal)));
    }
    let f = body
        .face(face)
        .ok_or(PointInSolidError::CorruptFace { face })?;
    // A pending face is aimed at nowhere.
    let Ok(surface) = f.surface() else {
        return Ok(None);
    };
    let aim = match *geo {
        FaceGeo::Cylinder { ref region, .. } | FaceGeo::Cone { ref region, .. } => {
            match region.aim() {
                Some(aim) => aim,
                None => return Ok(None),
            }
        }
        FaceGeo::SpherePatch { ref region, .. } => match region.aim() {
            Some(aim) => aim,
            None => return Ok(None),
        },
        // A torus face, whole or trimmed, is aimed at one point of its
        // surface: the ray starts beyond every face whatever it aims at.
        FaceGeo::Torus { .. } | FaceGeo::TorusPatch { .. } => surface.eval(T::pi(), T::pi()),
        FaceGeo::Sphere { .. } => surface.eval(T::from_f64(1.0), T::from_f64(0.3)),
        // A spline face is aimed at its chart window's middle, a point of
        // its carrier whether or not the trim holds it: the aim only
        // steers, and the ray reads the trim where it crosses.
        FaceGeo::Spline { ref surface, .. } => {
            let Some(chart) = surface.spline_chart() else {
                unreachable!("a spline face has a spline chart")
            };
            let two = T::from_f64(2.0);
            let ((u0, u1), (v0, v1)) = (
                chart.knot_values_u().domain(),
                chart.knot_values_v().domain(),
            );
            let jet = chart.ders((u0 + u1) / two, (v0 + v1) / two);
            let normal = geom_brep::OutwardNormal::from_chart(jet.du.cross(jet.dv), f.sense());
            return Ok(Some((jet.point, normal.vec())));
        }
        _ => return Ok(None),
    };
    // A cylinder's or a sphere's aim lies on its surface by construction,
    // where the chart's gradient is its unit normal: the aim only steers,
    // so nothing certifies it onto the surface. A torus's chart is singular
    // outside the ring convention, which nothing here has asked of it, and
    // a cone's gradient is unit everywhere off its axis and undefined at
    // its apex, so for those two the face's own reader gives the normal,
    // and a normal it cannot give (an in-band residual, a horn or spindle
    // torus, an apex) leaves no incidence to aim at: the face offers none.
    if matches!(
        *geo,
        FaceGeo::Cone { .. } | FaceGeo::Torus { .. } | FaceGeo::TorusPatch { .. }
    ) {
        return Ok(
            crate::face_normal::face_outward_normal_at(body, face, aim, band)
                .ok()
                .flatten()
                .map(|normal| (aim, normal.vec())),
        );
    }
    let chart = geom_brep::implicit_gradient(surface, aim);
    Ok(Some((
        aim,
        geom_brep::OutwardNormal::from_chart(chart, f.sense()).vec(),
    )))
}

/// **Where a ray aimed at planar `face` aims**, where every edge of it is
/// a line or a circle arc, found by evaluation alone: the point `m` of the
/// outer loop's first edge (in walk order, so a body rebuilt with another
/// first half-edge aims elsewhere) at the golden section of its span
/// ([`geom_core::GOLDEN_SECTION`]), stepped into the face along
/// `normal × τ` ([`crate::stands::inward`]) by half a lower bound on `m`'s
/// distance from every other edge of every loop, read in the face's
/// plane ([`crate::solid_contain::edge_clearance`], across the normal), and
/// by at most half its own arc's radius. The step's path meets no edge,
/// so the aim lies in the face, off its middles and its boundary; a face
/// narrower than the rounding there steps nowhere, and its aim only
/// steers. It asks nothing, and the ray crosses the face edge by edge or
/// by the turn of its loops however near an edge it lands
/// ([`ray_crossings`]). `None` for a face with another edge, or one whose
/// outer loop has none.
fn loop_aim<T: Decide>(body: &Body<T>, face: FaceKey, normal: Vec3<T>) -> Option<Point3<T>> {
    let edges = body.proven_face(face).edges();
    let outer = proven(&body.faces, face, EntityId::Face).outer;
    let first = *edges.first()?;
    if proven(&body.half_edges, first.half, EntityId::HalfEdge).parent_loop != outer {
        return None;
    }
    let curve = |e: crate::entity::EdgeKey| body.proven_edge(e).certified();
    let (m, tau) =
        crate::solid_contain::along_half(body, first.half, 1.0 - geom_core::GOLDEN_SECTION)?;
    let half = T::from_f64(0.5);
    let mut step = match *curve(first.edge)?.carrier() {
        geom::Curve3::Line(_) => None,
        geom::Curve3::Circle(circle) => {
            let radius = circle.radius();
            Some(radius * half)
        }
        _ => return None,
    };
    for e in &edges {
        if e.edge == first.edge || e.across == face {
            continue;
        }
        let room = crate::solid_contain::edge_clearance(body, e, m, Some(normal))? * half;
        step = Some(step.map_or(room, |s: T| s.min(room)));
    }
    let into = crate::stands::inward(normal, tau);
    Some(m + into.normalize() * step.unwrap_or(T::zero()).max(T::zero()))
}

/// **Whether faces `a` and `b` meet**, so that a ray's two crossings of
/// them in band of each other are no pair: the gap between them closes
/// at the cell they share, and the ray sums them.
/// - A face meets itself: a curved face crossed twice in band (a ray
///   grazing near its silhouette) is no pair either.
/// - Two faces meet where they share an edge, or only a vertex (a
///   pyramid's opposite flanks at its apex): some half-edge of one starts
///   where a half-edge of the other does.
///
/// Both faces' loops are walked in place, a loop at a time; `a` and `b`
/// are faces a ray crossed, so a stale one panics
/// ([`crate::live::FaceView::boundary`]).
pub(crate) fn meet<T: geom_core::Real>(body: &Body<T>, a: FaceKey, b: FaceKey) -> bool {
    if a == b {
        return true;
    }
    // Not `FaceView::edges`, which collects and resolves every mate: this reads
    // only the starts, in place, once per pair of faces.
    let starts = |face: FaceKey| {
        body.proven_face(face)
            .boundary()
            .filter_map(|member| member.half_edge().map(|_| member.vertex()))
    };
    starts(a).any(|v| starts(b).any(|w| w == v))
}

/// The incidence an aimed ray meets its face at: `cos 10°` along the
/// face's outward normal and `sin 10°` along the face. Near the normal,
/// a face is as wide to the ray as it is, so a ray through a narrow face
/// passes its two edges as far apart as they are; the tilt keeps the ray
/// off the planes of a box's faces square to the aimed one.
pub(crate) const AIM_INCIDENCE: (f64, f64) = (0.984_807_753_012_208, 0.173_648_177_666_930_33);

/// The turn about the face's normal its aimed ray's tangent component
/// makes off the normal's frame (`Vec3::orthonormal_basis`), as
/// `(sin, cos)` of the golden angle ([`geom_core::GOLDEN_ANGLE`], which
/// profile's planar ray schedule also steps by; topo's own ray schedules,
/// `SCHEDULE` and `SCHEDULE_2D`, are dyadic tables and no reader of
/// it): an axis frame's tangent would lay the ray in a coordinate plane,
/// parallel to every face of a box across it, where a turn the model has
/// no reason to share lays it parallel to none.
fn aim_turn() -> (f64, f64) {
    geom_core::GOLDEN_ANGLE.sin_cos()
}

/// **The side at infinity of `sel`'s faces** — the one reader of a
/// shell's role (D10, Booleans: `Out` is an outer boundary, `In` a
/// cavity's) and of a solid's orientation (D1 tier 3, check 7: `In` is
/// inside out).
///
/// **Aimed rays first.** Each face of the selection that offers an aim
/// ([`aim_at`]: a point stepped into a planar face from its first edge
/// where its edges are lines and circle arcs, another planar face's certified interior
/// point, a point of a curved face's surface)
/// is aimed at, in face order: the ray leaves from twice the
/// selection's reach from that point, beyond every face, so its start
/// lies on the side at infinity, and meets the face at 10° from its
/// outward normal ([`AIM_INCIDENCE`]), turned about it off the coordinate
/// planes ([`aim_turn`]). It reads the side as the sign of its count of
/// crossings (D10, Booleans; [`ray_crossings`]): a ray within the band
/// of an edge meets it, half a crossing for each face the edge bounds,
/// crossings in band of each other are summed, and the first nonzero
/// running count's sign is the side, as a schedule ray's is (point
/// containment's), its decisions logged under the aimed rows
/// ([`AIMED_ROWS`]). The first ray that decides answers.
///
/// **A pair is two crossings of faces that do not meet** (`meet`), in
/// band of each other along the ray, each read where the ray meets its
/// faces ([`RayHit::pair_as`]): a face's crossing, or the point where the
/// ray passes an edge, in band of both its faces; an edge the ray passes
/// without crossing is no party. Two faces `t` apart are met about `t`
/// apart along the ray, less what the band lets an edge's passage slide
/// along it, so the ray refuses only where its parties' faces lie about
/// in band. Where the ray crosses their carriers is no such read: on a
/// ray shallow to a face, its carrier crossing lands far off the face,
/// beside another face.
///
/// **A corner or a wedge reads nothing, and is read before a pair** in
/// the same cluster ([`crate::ray_walk::Crossings::first_count_as`]): D10
/// refuses only on a pair, which restricts refusal and does not demand
/// it, and a ray that meets a corner or a wedge reads nothing. A ray
/// that grazes a face, meets a corner (a vertex in band of it) or a
/// wedge (a face it passes within the band of at two of its edges,
/// narrower than the band there), or crosses a curved face in band of
/// its trim, reads nothing and is set aside, and the next face is aimed
/// at. A needle narrower than about `2Kε` across offers no ray that
/// reads: every ray through it meets a wedge.
///
/// **The volume only where no face offers an aim that reads.**
/// Where no aimed ray decided and none read in band, `volume` reads
/// the side: a selection all of whose faces are cylinders or cones whose
/// region cannot be read, or whose rays all grazed, met a limit, a
/// corner or a wedge. A selection holding a face the ray test has no
/// arm for ([`crate::solid_contain::ray_crosses`]: a spindle sheet's) casts no ray at all: every ray
/// would fault on that face, whatever it aimed at, so the volume reads
/// with it as the limit.
/// An aimed ray read in band on two faces that do not meet refuses on
/// its pair ([`SideUnread::InBand`]) without the volume: a pair in band
/// is the answer. A pair is a gap in band
/// ([`crate::validate::in_band`]): two crossings whose gap is an
/// enclosure reaching past the band (an `Interval`'s or a box's) are
/// placed nowhere against each other, and the ray is set aside on that
/// gap ([`SetAsideWhy::Crossing`], with its margin). The volume's sign is certified by its enclosure alone,
/// never held against the band (D10), so it reads a thin selection as
/// surely as a thick one. A ray that meets a corner or a wedge is set
/// aside ([`SetAsideWhy::Corner`], [`SetAsideWhy::Wedge`]): it reads
/// nothing and is never the refusal,
/// and where the volume does not read either, the volume's refusal is,
/// carrying the rays set aside ([`SideUnread::Fallback`]).
///
/// # Errors
///
/// A refusal about the body: a face that does not walk, or whose plane
/// or in-face walk refuses other than in band.
#[track_caller]
pub(crate) fn side_at_infinity<T: Decide, V>(
    body: &Body<T>,
    sel: &SolidFaces,
    band: Band,
    volume: impl FnOnce() -> Result<SolidContainment, V>,
) -> Result<Result<SolidContainment, SideUnread<V>>, PointInSolidError> {
    let m20_at = {
        let at = std::panic::Location::caller();
        format!(
            "{}:{}",
            at.file().rsplit('/').next().unwrap_or("?"),
            at.line()
        )
    };
    // PROBE (M20, "answer only"): the casts run in a frame of their own,
    // dropped; the answer is logged below as it is today.
    let m20_only = geom_core::k_stats::m20::answer_only();
    let cast = if m20_only {
        let scope = geom_core::k_stats::Bracket::open();
        let cast = geom_core::k_stats::checking(|| cast_aims(body, sel, band));
        drop(scope.finish());
        cast?
    } else {
        geom_core::k_stats::checking(|| cast_aims(body, sel, band))?
    };
    let m20_reading = |s: &SetAside| match &s.why {
        SetAsideWhy::Crossing(crate::solid_contain::PointInSolidError::Escalated {
            diag, ..
        }) => Some(*diag),
        why => why.mark().map(|(_, _, gap)| gap),
    };
    let read = match cast {
        Rays::Side(side) => {
            geom_core::k_stats::m20::after(&format!("SIDE {m20_at} cast answers {side:?}"));
            Ok(side)
        }
        Rays::InBand(pair) => {
            geom_core::k_stats::m20::after(&format!("SIDE {m20_at} cast in band"));
            if m20_only {
                geom_core::k_stats::m20::escalate(pair.gap);
            }
            Err(SideUnread::InBand(pair))
        }
        Rays::Unread { aimed, set_aside } => {
            let n = set_aside.len();
            let fell = geom_core::k_stats::checking(volume);
            geom_core::k_stats::m20::after(&format!(
                "SIDE {m20_at} unread aimed={aimed} set_aside={n} fallback={}",
                match &fell {
                    Ok(side) => format!("side {side:?}"),
                    Err(_) => "refuses".to_owned(),
                }
            ));
            if m20_only && fell.is_err() {
                if let Some(reading) = set_aside.iter().find_map(m20_reading) {
                    geom_core::k_stats::m20::escalate(reading);
                }
            }
            fell.map_err(|volume| SideUnread::Fallback {
                volume,
                aimed,
                set_aside,
            })
        }
    };
    if let Ok(side) = read {
        geom_core::k_stats::answered(SIDE, side_sign(side));
    }
    Ok(read)
}

/// **The name the reader's answer is recorded under**: which side it
/// read, once per reading, as its caller's choice
/// ([`geom_core::k_stats::answered`]).
///
/// **Why its rays and its volume are checks, and its answer is not.**
/// The side a ray reads is the same for every ray from outside the body,
/// so where one ray reads and another reads differently is a tie-break
/// the band forbids the instrument to represent (`[verdicts]`). One
/// verdict is no tie-break: `side_at_infinity_order` is a pair's gap,
/// geometry, and its other sign moves a ray between reading and refusing
/// on that pair. Either way another sign among the rays changes whether
/// the side is read, never which side, and the volume reads the same side
/// where it reads: each can only make the reader refuse, so
/// [`side_at_infinity`] records them in a check scope. Which side it
/// read is what its caller builds from (a shell's role sorts the pieces;
/// a point's side keeps or drops a piece), and that answer is a function
/// of those checks no verdict states, so it is recorded once, here.
pub const SIDE: &str = "side_read";

/// The side as a sign: inside the material negative, outside positive,
/// on the boundary zero.
const fn side_sign(side: SolidContainment) -> geom_core::Sign {
    match side {
        SolidContainment::In => geom_core::Sign::Negative,
        SolidContainment::OnBoundary => geom_core::Sign::Zero,
        SolidContainment::Out => geom_core::Sign::Positive,
    }
}

/// What one aimed ray's count reads in band: a pair, or a corner or a
/// wedge it meets ([`cast_aims`]).
enum Unread {
    Pair(AimedPair),
    Mark(SetAsideWhy),
}

/// What the aimed rays read ([`cast_aims`]).
#[derive(Debug)]
enum Rays {
    /// A ray decided the side.
    Side(SolidContainment),
    /// A ray read in band on two faces that do not meet.
    InBand(AimedPair),
    /// No ray read: how many were aimed, and each set aside.
    Unread {
        aimed: usize,
        set_aside: Vec<SetAside>,
    },
}

/// The aimed rays of [`side_at_infinity`], before the volume.
fn cast_aims<T: Decide>(
    body: &Body<T>,
    sel: &SolidFaces,
    band: Band,
) -> Result<Rays, PointInSolidError> {
    let faces = sel.faces();
    // A face the ray test has no arm for faults EVERY ray at
    // `face_geo`, whatever it aims at: no aim can read, so none is cast,
    // and the volume reads with that face as the limit.
    for &face in faces {
        if let Some(e) = uncrossable(body, face) {
            return Ok(Rays::Unread {
                aimed: 0,
                set_aside: vec![SetAside {
                    aimed: face,
                    aim: None,
                    why: SetAsideWhy::Limit(e),
                }],
            });
        }
    }
    // Each face's geometry, resolved once for every aimed ray. A face
    // whose geometry refuses refuses every ray that reaches it, so none
    // is cast, and the volume reads with that face as the limit.
    let mut geos = Vec::with_capacity(faces.len());
    for &face in faces {
        match face_geo(body, face, &sel.charts, band) {
            Ok(geo) => geos.push((face, geo)),
            Err(e) => {
                return Ok(Rays::Unread {
                    aimed: 0,
                    set_aside: vec![SetAside {
                        aimed: face,
                        aim: None,
                        why: SetAsideWhy::Limit(e),
                    }],
                });
            }
        }
    }
    // PROBE: `BOXFINISH_PLANE=mid` collapses each planar face's stored
    // normal to its enclosure's midpoint, a constant, so the rays read
    // the planes with only their origins' width.
    if probe_plane_mid() {
        for (_, geo) in &mut geos {
            if let FaceGeo::Plane(desc) = geo {
                desc.normal = probe_mid_vec(desc.normal);
            }
        }
    }
    // The ladder ([`climb`]) whose answer is the first aimed ray's side:
    // every ray from outside reads the one side ([`Answering::Any`]) where
    // the selection bounds a region (embedded shells, nested as their
    // roles say); where it does not, the first ray's side is the one read
    // (work row `side-at-infinity-aimed-rays-disagree`, `[ev]` PR 6592). A
    // pair in band is kept, and refuses where no ray decides. A set-aside
    // ray passes, collected for the volume reader that answers after
    // the rays: a limit a ray met is NOT ranked ahead of a pair, since
    // the volume, not a refusal, is what follows it.
    let (mut aimed, mut set_aside) = (0, Vec::new());
    let read = climb(Answering::Any, &geos, |&(face, ref geo)| {
        let (aim, normal) = match aim_at(body, face, geo, band) {
            Ok(Some(aimed_at)) => aimed_at,
            Ok(None) => return Rung::Passes,
            Err(e) => return Rung::Aborts(Err(e)),
        };
        aimed += 1;
        match aimed_ray(body, faces, &geos, face, aim, normal, band) {
            Ok(Aimed::Side(side)) => Rung::Answers(Ok(side)),
            Ok(Aimed::Pair(pair)) => Rung::InBand(pair),
            Ok(Aimed::SetAside(why)) => {
                set_aside.push(SetAside {
                    aimed: face,
                    aim: Some(crate::census::witness(aim)),
                    why,
                });
                Rung::Passes
            }
            Err(e) => Rung::Aborts(Err(e)),
        }
    });
    match read {
        Climb::Answered { answer, .. } => answer.map(Rays::Side),
        Climb::Undecided(pair) => Ok(Rays::InBand(pair)),
        Climb::Passed => Ok(Rays::Unread { aimed, set_aside }),
    }
}

/// Probe (M14): the middle of a scalar's enclosure, by lane.
pub(crate) fn m14_mid<T: geom_core::Real>(x: T) -> f64 {
    use geom_core::Bounds;
    let any: &dyn std::any::Any = &x;
    if let Some(v) = any.downcast_ref::<f64>() {
        *v
    } else if let Some(v) = any.downcast_ref::<geom_core::Interval>() {
        0.5 * (v.lo() + v.hi())
    } else if let Some(v) = any.downcast_ref::<geom_core::Sym<geom_core::Interval>>() {
        0.5 * (v.lo() + v.hi())
    } else {
        panic!("m14_mid: an unknown lane")
    }
}

/// Probe (M22c): the fixed lines `BOXFINISH_M14_FIX` casts, by face:
/// `(face, aim, out, start)` at their middles.
#[cfg(any(test, feature = "test-support"))]
type P2Line = (FaceKey, [f64; 3], [f64; 3], f64);
#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static P2_LINES: std::cell::RefCell<Vec<P2Line>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Probe (M22c): a planar face's label off its normal's middle.
#[cfg(any(test, feature = "test-support"))]
fn p2_label<T: Decide>(body: &Body<T>, face: FaceKey) -> String {
    match crate::face_normal::face_plane(body, face) {
        Some(p) => {
            let n = [p.normal.x, p.normal.y, p.normal.z].map(m14_mid);
            if n[2] > 0.5 {
                "top".to_owned()
            } else if n[2] < -0.5 {
                "bottom".to_owned()
            } else {
                format!("wall({:+.0},{:+.0})", n[0], n[1])
            }
        }
        None => "?".to_owned(),
    }
}

/// Probe (M22c): each face's aim reading by label, with the fixed line
/// it cast when `BOXFINISH_M14_FIX` is set.
#[cfg(any(test, feature = "test-support"))]
fn p2_aims<T: Decide>(body: &Body<T>, band: Band) -> Vec<(String, String, Option<P2Line>)> {
    let mut out = Vec::new();
    for (solid, _) in body.solids() {
        let Ok(sel) = SolidFaces::of(body, solid) else {
            out.push(("?".to_owned(), "no selection".to_owned(), None));
            continue;
        };
        let geos: Vec<_> = match sel
            .faces()
            .iter()
            .map(|&f| face_geo(body, f, &sel.charts, band).map(|g| (f, g)))
            .collect()
        {
            Ok(geos) => geos,
            Err(e) => {
                out.push(("?".to_owned(), format!("no geometry: {e:?}"), None));
                continue;
            }
        };
        for (face, geo) in &geos {
            P2_LINES.with(|l| l.borrow_mut().clear());
            let read = match aim_at(body, *face, geo, band) {
                Ok(Some((aim, normal))) => {
                    format!(
                        "{:?}",
                        aimed_ray(body, sel.faces(), &geos, *face, aim, normal, band)
                    )
                }
                Ok(None) => "no aim".to_owned(),
                Err(e) => format!("aim refuses: {e:?}"),
            };
            let line = P2_LINES.with(|l| l.borrow().last().copied());
            out.push((p2_label(body, *face), read, line));
        }
    }
    out
}

/// Probe (M22c): the faces a line crosses at `f64`, by label, in order
/// of advance past `start` (each face's loops' vertices as one polygon
/// per loop; a crossing is inside the outer loop and outside the rest).
#[cfg(any(test, feature = "test-support"))]
fn p2_crossed(body: &Body<f64>, line: &P2Line) -> Vec<(f64, String)> {
    use crate::live::BoundaryMember;
    let (_, q, out, start) = *line;
    let n = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2]).sqrt();
    let d = [-out[0] / n, -out[1] / n, -out[2] / n];
    let mut hits = Vec::new();
    for (face, _) in body.faces() {
        let view = body.proven_face(face);
        let mut loops: Vec<Vec<[f64; 3]>> = Vec::new();
        for (_, members, _) in view.boundary_by_loop() {
            let mut pts = Vec::new();
            for member in members {
                if let BoundaryMember::Edge { he, half, .. } = member {
                    let p = body.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start");
                    pts.push([p.x, p.y, p.z]);
                }
            }
            if pts.len() >= 3 {
                loops.push(pts);
            }
        }
        let Some(outer) = loops.first() else { continue };
        // Newell normal of the outer loop.
        let mut nn = [0.0f64; 3];
        for i in 0..outer.len() {
            let (a, b) = (outer[i], outer[(i + 1) % outer.len()]);
            nn[0] += (a[1] - b[1]) * (a[2] + b[2]);
            nn[1] += (a[2] - b[2]) * (a[0] + b[0]);
            nn[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let den = dot(nn, d);
        if den.abs() < 1e-300 {
            continue;
        }
        let o = outer[0];
        let t = dot(nn, [o[0] - q[0], o[1] - q[1], o[2] - q[2]]) / den;
        if t < start {
            continue;
        }
        let x = [q[0] + t * d[0], q[1] + t * d[1], q[2] + t * d[2]];
        // Project on the dominant plane and wind.
        let k = (0..3)
            .max_by(|&i, &j| nn[i].abs().total_cmp(&nn[j].abs()))
            .unwrap_or(2);
        let (u, v) = ((k + 1) % 3, (k + 2) % 3);
        let inside = |pts: &Vec<[f64; 3]>| {
            let mut c = false;
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                if (a[v] > x[v]) != (b[v] > x[v]) {
                    let s = a[u] + (x[v] - a[v]) * (b[u] - a[u]) / (b[v] - a[v]);
                    if x[u] < s {
                        c = !c;
                    }
                }
            }
            c
        };
        if inside(outer) && !loops[1..].iter().any(inside) {
            hits.push((t, p2_label(body, face)));
        }
    }
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    hits
}

#[cfg(any(test, feature = "test-support"))]
fn p2_side(read: &str) -> &'static str {
    if read.contains("Side(Out)") {
        "Out"
    } else if read.contains("Side(In)") {
        "In"
    } else if read.contains("Side(") {
        "Side?"
    } else if read.contains("Pair(") {
        "Pair"
    } else {
        "-"
    }
}

/// Probe (M22c): one boxed body against `members` `f64` members across
/// `[lo, hi]`: each aim's reading by label, the reader's, wrong sides,
/// and the fixed lines' crossings at the members. Prints `P2 ` lines.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn p2_report<T: Decide>(
    name: &str,
    body: &Body<T>,
    member: &dyn Fn(f64) -> Body<f64>,
    (lo, hi): (f64, f64),
    members: usize,
    band: Band,
) {
    let started = std::time::Instant::now();
    let aims = p2_aims(body, band);
    let reader = aimed_rays_report(body, band);
    let aims_t = started.elapsed().as_secs_f64();
    for (label, read, _) in &aims {
        let cut: String = read.chars().take(400).collect();
        println!("P2 {name} aim {label} side={} | {cut}", p2_side(read));
    }
    for r in &reader {
        let cut: String = r.chars().take(200).collect();
        println!("P2 {name} reader side={} | {cut}", p2_side(r));
    }
    println!("P2 {name} sym_seconds {aims_t:.3}");
    let mut wrong = 0usize;
    let mut member_unread = std::collections::BTreeMap::<String, usize>::new();
    // label -> (pattern of faces crossed -> members)
    let mut patterns =
        std::collections::BTreeMap::<String, std::collections::BTreeMap<String, usize>>::new();
    for i in 0..members {
        let at = lo + (hi - lo) * (i as f64) / ((members - 1) as f64);
        let m = member(at);
        let maims = p2_aims(&m, band);
        for (label, read, line) in &aims {
            let sym = p2_side(read);
            for (ml, mr, _) in maims.iter().filter(|(ml, _, _)| ml == label) {
                let ms = p2_side(mr);
                if ms != "Out" && ms != "In" {
                    *member_unread.entry(ml.clone()).or_default() += 1;
                }
                if (sym == "Out" || sym == "In") && (ms == "Out" || ms == "In") && sym != ms {
                    wrong += 1;
                    println!("P2 {name} WRONG aim {label} at {at}: sym {sym} member {ms}");
                }
            }
            if let Some(line) = line {
                let crossed: Vec<String> =
                    p2_crossed(&m, line).into_iter().map(|(_, l)| l).collect();
                *patterns
                    .entry(label.clone())
                    .or_default()
                    .entry(crossed.join(">"))
                    .or_default() += 1;
            }
        }
        let mr = aimed_rays_report(&m, band);
        for (s, r) in reader.iter().zip(&mr) {
            let (a, b) = (p2_side(s), p2_side(r));
            if (a == "Out" || a == "In") && (b == "Out" || b == "In") && a != b {
                wrong += 1;
                println!("P2 {name} WRONG reader at {at}: sym {a} member {b}");
            }
        }
    }
    println!("P2 {name} wrong {wrong} of {members} members; member aims unread {member_unread:?}");
    for (label, _, line) in &aims {
        if let Some((_, q, out, start)) = line {
            println!("P2 {name} fixedline {label} q {q:?} out {out:?} start {start}");
        }
    }
    for (label, pats) in &patterns {
        println!("P2 {name} line {label} crosses {pats:?}");
    }
}

/// What one aimed ray reads ([`aimed_ray`]).
#[derive(Debug)]
enum Aimed {
    /// The side it decided.
    Side(SolidContainment),
    /// A pair in band.
    Pair(AimedPair),
    /// Why it read nothing.
    SetAside(SetAsideWhy),
}

/// **One aimed ray**: the line through `aim` on `face` at
/// [`AIM_INCIDENCE`] to `normal`, turned off the coordinate planes
/// ([`aim_turn`]), read from twice the selection's reach before `aim`
/// off the sign of its count.
///
/// The ray is its line through `aim` along `−out` and the advance it
/// starts at, never a start point and a direction read back off it: the
/// crossing walk reads every crossing from `aim`
/// ([`geom::Ray::starting`]), so a crossing is as wide as `aim`, `out`
/// and the face crossed make it, and the start's width, which is the
/// reach's, enters only the forward tests ([`geom::Ray::ahead`]), where
/// a crossing of a face lies at least the reach past the start. `out` is
/// unit as `normal` is, so an advance along it is a length; that a
/// face's stored normal is unit is the body's to hold, and nothing here
/// checks it.
#[allow(clippy::too_many_arguments)] // the selection, the aim and the band
fn aimed_ray<T: Decide>(
    body: &Body<T>,
    faces: &[FaceKey],
    geos: &[(FaceKey, FaceGeo<T>)],
    face: FaceKey,
    aim: Point3<T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<Aimed, PointInSolidError> {
    // PROBE (boxfinish/probe-switch-off): each aimed ray's decisions, by
    // predicate, its escalations with their margins, and what it read.
    if !geom_core::k_stats::probe_tally::on() {
        return aimed_ray_inner(body, faces, geos, face, aim, normal, band);
    }
    let scope = geom_core::k_stats::Bracket::open();
    let read = aimed_ray_inner(body, faces, geos, face, aim, normal, band);
    let record = scope.finish();
    geom_core::k_stats::relog(&record);
    let mut by_name = std::collections::BTreeMap::<&'static str, u64>::new();
    for v in &record.verdicts {
        *by_name.entry(v.predicate).or_default() += 1;
    }
    eprintln!("[bf-ray]   definite: {by_name:?}");
    for e in &record.escalations {
        eprintln!("[bf-ray]   ESCALATED {:?}", e.source);
    }
    eprintln!("[bf-ray] => {face:?} read {read:?}");
    read
}

/// PROBE: the enclosure a scalar's `Debug` shows, as `(lo, hi)`.
pub(crate) fn probe_bounds<T: core::fmt::Debug>(x: &T) -> Option<(f64, f64)> {
    let s = format!("{x:?}");
    let grab = |key: &str| -> Option<f64> {
        let rest = &s[s.find(key)? + key.len()..];
        let end = rest
            .find(|c: char| c == ',' || c == ' ' || c == '}' || c == ')')
            .unwrap_or(rest.len());
        rest[..end].trim().parse().ok()
    };
    match (grab("lo: "), grab("hi: ")) {
        (Some(lo), Some(hi)) => Some((lo, hi)),
        _ => s.trim().parse::<f64>().ok().map(|v| (v, v)),
    }
}

/// PROBE: a scalar's enclosure and width, as text.
pub(crate) fn probe_w<T: core::fmt::Debug>(x: &T) -> String {
    match probe_bounds(x) {
        Some((lo, hi)) => format!("[{lo:.9}, {hi:.9}] w={:.3e}", hi - lo),
        None => format!("?{x:?}"),
    }
}

/// PROBE: the midpoint of a scalar's enclosure, as a constant.
fn probe_mid<T: Decide>(x: T) -> T {
    probe_bounds(&x).map_or(x, |(lo, hi)| T::from_f64(0.5 * (lo + hi)))
}

/// PROBE: whether `BOXFINISH_PLANE=mid` is set.
fn probe_plane_mid() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BOXFINISH_PLANE").is_ok_and(|v| v == "mid"))
}

/// PROBE: a vector collapsed to its enclosure's midpoint and made unit.
fn probe_mid_vec<T: Decide>(v: Vec3<T>) -> Vec3<T> {
    Vec3::new(probe_mid(v.x), probe_mid(v.y), probe_mid(v.z)).normalize()
}

/// PROBE: the local aim experiment, `BOXFINISH_AIM`: `dir` (the
/// direction read off `out`, not off `aim - from`), `midaim` (the aim
/// collapsed to its enclosure's midpoint), `mid` (aim, normal and reach
/// collapsed, so the ray is a constant).
fn probe_aim_mode() -> &'static str {
    static MODE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    MODE.get_or_init(|| std::env::var("BOXFINISH_AIM").unwrap_or_default())
}

#[allow(clippy::too_many_arguments)] // the selection, the aim and the band
fn aimed_ray_inner<T: Decide>(
    body: &Body<T>,
    faces: &[FaceKey],
    geos: &[(FaceKey, FaceGeo<T>)],
    face: FaceKey,
    aim: Point3<T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<Aimed, PointInSolidError> {
    let (along, across) = AIM_INCIDENCE;
    let at = crate::census::witness(aim);
    let shell = body
        .get_face(face)
        .ok_or(PointInSolidError::CorruptFace { face })?
        .shell;
    let mode = probe_aim_mode();
    let trace = geom_core::k_stats::probe_tally::on();
    let p3 = |p: Point3<T>| format!("({}, {}, {})", probe_w(&p.x), probe_w(&p.y), probe_w(&p.z));
    let v3 = |p: Vec3<T>| format!("({}, {}, {})", probe_w(&p.x), probe_w(&p.y), probe_w(&p.z));
    if trace {
        eprintln!("[bf-ray] aim at {face:?} mode={mode:?}");
        eprintln!("[bf-ray]   aim(as built)={}", p3(aim));
        eprintln!("[bf-ray]   normal(as built)={}", v3(normal));
    }
    let (aim, normal) = match mode {
        "mid" => (
            Point3::new(probe_mid(aim.x), probe_mid(aim.y), probe_mid(aim.z)),
            Vec3::new(
                probe_mid(normal.x),
                probe_mid(normal.y),
                probe_mid(normal.z),
            ),
        ),
        "midaim" => (
            Point3::new(probe_mid(aim.x), probe_mid(aim.y), probe_mid(aim.z)),
            normal,
        ),
        _ => (aim, normal),
    };
    // The ray is scratch: no output keeps its aim, and only the
    // crossings it reads decide.
    let (b1, b2) = normal.orthonormal_basis();
    let (turn_sin, turn_cos) = aim_turn();
    let tangent = b1 * T::from_f64(turn_cos) + b2 * T::from_f64(turn_sin);
    let out = normal * T::from_f64(along) + tangent * T::from_f64(across);
    let reach = selection_reach(body, faces, aim, band)?;
    let start = reach.length() * T::from_f64(-2.0);
    if trace {
        eprintln!("[bf-ray]   out={}", v3(out));
        eprintln!("[bf-ray]   reach={}", probe_w(&reach.length()));
    }
    let (aim, out) = if std::env::var_os("BOXFINISH_M14_FIX").is_some() {
        let m = |x: T| T::from_f64(m14_mid(x));
        #[cfg(any(test, feature = "test-support"))]
        P2_LINES.with(|l| {
            l.borrow_mut().push((
                face,
                [aim.x, aim.y, aim.z].map(m14_mid),
                [out.x, out.y, out.z].map(m14_mid),
                m14_mid(start.clone()),
            ));
        });
        (Point3::new(m(aim.x), m(aim.y), m(aim.z)), out.map(m))
    } else {
        (aim, out)
    };
    let crossings = match ray_crossings(
        body,
        geos,
        // The aim squared: the face's normal is unit only to its
        // carrier's convention, and the ray's advance is in metres.
        &geom::Ray::starting(aim, -UnitVec3::squared(out), start),
        reach,
        band,
        AIMED_ROWS,
    ) {
        Ok(crossings) => crossings,
        Err(RayFault::Blocked(e) | RayFault::Fatal(e)) => {
            return Ok(Aimed::SetAside(SetAsideWhy::Limit(e)));
        }
        Err(RayFault::InBand(e)) => return Ok(Aimed::SetAside(SetAsideWhy::Crossing(e))),
        Err(RayFault::Graze | RayFault::Unread) => return Ok(Aimed::SetAside(SetAsideWhy::Graze)),
    };
    Ok(
        match crossings.first_count_as(
            AIMED_ROWS.order(),
            band,
            RayHit::count,
            |a, b| {
                a.pair_as(body, b, AIMED_ROWS.order(), band).map_err(|f| {
                    f.map(|(near, gap, far)| {
                        // A pair is a gap in band. One that reaches past
                        // it places the two crossings nowhere against
                        // each other: the ray is set aside on it, with
                        // its margin.
                        if !crate::validate::in_band(&gap) {
                            return Unread::Mark(SetAsideWhy::Crossing(
                                PointInSolidError::Escalated {
                                    face: near,
                                    diag: gap,
                                },
                            ));
                        }
                        Unread::Pair(AimedPair {
                            shell,
                            aimed: face,
                            aim: at.clone(),
                            near,
                            far,
                            gap,
                        })
                    })
                })
            },
            |hits| {
                RayHit::unread(hits, |kind, faces, gap| {
                    Unread::Mark(SetAsideWhy::marked(kind, faces, gap))
                })
            },
        ) {
            Ok(Some(outward)) => Aimed::Side(side_before(outward)),
            Err(RayFault::InBand(Unread::Pair(pair))) => Aimed::Pair(pair),
            Err(RayFault::InBand(Unread::Mark(why))) => Aimed::SetAside(why),
            // The count reads no limit: a tie between two faces that do
            // not meet, a graze, or nothing that counts.
            Ok(None) | Err(_) => Aimed::SetAside(SetAsideWhy::Graze),
        },
    )
}
/// **How far each solid's aimed rays start from `aim`, over two**
/// ([`selection_reach`]): the probes read the reach's scale off it. A
/// solid with no face aims no ray, and reads as such: the reach is asked
/// only of a selection holding a face, as every production caller asks.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn beyond_report(
    body: &Body<f64>,
    aim: Point3<f64>,
    band: Band,
) -> Vec<Result<f64, String>> {
    body.solids()
        .map(|(solid, _)| {
            let sel = SolidFaces::of(body, solid).map_err(|e| format!("{e:?}"))?;
            if sel.faces().is_empty() {
                return Err("a solid with no face aims no ray".to_owned());
            }
            selection_reach(body, sel.faces(), aim, band)
                .map(|reach| reach.length())
                .map_err(|e| format!("{e:?}"))
        })
        .collect()
}

/// **What each solid's aimed rays read**, before the volume, as text:
/// the probe surface `test_support::aimed_rays` renders.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn aimed_rays_report<T: Decide>(body: &Body<T>, band: Band) -> Vec<String> {
    body.solids()
        .map(|(solid, _)| match SolidFaces::of(body, solid) {
            Ok(sel) => format!("{:?}", cast_aims(body, &sel, band)),
            Err(e) => format!("no selection: {e:?}"),
        })
        .collect()
}

/// **What each shell's aimed rays read**, before the volume, as text:
/// a shell's role is read off its own faces (`SolidFaces::of_shell`).
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn shell_aims_report<T: Decide>(body: &Body<T>, band: Band) -> Vec<String> {
    body.shells()
        .map(|(shell, _)| {
            format!(
                "{:?}",
                cast_aims(body, &SolidFaces::of_shell(body, shell), band)
            )
        })
        .collect()
}

/// **Each aim's own reading**, every face of every solid aimed at (not
/// only until one decides), as `(face, reading)` text: the curved
/// edge-meeting ray's probes read it.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn each_aim_report<T: Decide>(body: &Body<T>, band: Band) -> Vec<String> {
    let mut out = Vec::new();
    for (solid, _) in body.solids() {
        let Ok(sel) = SolidFaces::of(body, solid) else {
            out.push("no selection".to_owned());
            continue;
        };
        let geos: Vec<_> = match sel
            .faces()
            .iter()
            .map(|&f| face_geo(body, f, &sel.charts, band).map(|g| (f, g)))
            .collect()
        {
            Ok(geos) => geos,
            Err(e) => {
                out.push(format!("no geometry: {e:?}"));
                continue;
            }
        };
        for (face, geo) in &geos {
            let read = match aim_at(body, *face, geo, band) {
                Ok(Some((aim, normal))) => {
                    format!(
                        "{:?}",
                        aimed_ray(body, sel.faces(), &geos, *face, aim, normal, band)
                    )
                }
                Ok(None) => "no aim".to_owned(),
                Err(e) => format!("aim refuses: {e:?}"),
            };
            out.push(format!("{face:?}: {read}"));
        }
    }
    out
}

/// **A frame at a point of an edge, on one of its faces**: what the
/// probes aim at and about an edge ([`edge_frames`]).
#[cfg(any(test, feature = "test-support"))]
pub struct EdgeFrame {
    /// The edge's carrier kind, its key and its two faces' surface kinds.
    pub label: String,
    /// The face.
    pub face: FaceKey,
    /// The point of the edge.
    pub point: Point3<f64>,
    /// The unit direction into the face there, `N × τ`.
    pub into: Vec3<f64>,
    /// The face's outward unit normal there.
    pub normal: Vec3<f64>,
}

/// **Each edge's frames, on each of its faces**, at each fraction of
/// `fractions` along the edge's span (`N` the face's outward normal at
/// the point, `τ` its loop's tangent): the probes aim rays at and about
/// an edge from them. An edge whose face has no normal at the point is
/// left out.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn edge_frames(body: &Body<f64>, fractions: &[f64], band: Band) -> Vec<EdgeFrame> {
    let kind = |f: FaceKey| {
        body.face(f)
            .and_then(|f| f.surface().ok())
            .map_or("?".to_owned(), |s| format!("{:?}", s.kind()))
    };
    let mut out = Vec::new();
    for (face, _) in body.faces() {
        for fe in body.proven_face(face).edges() {
            let edge =
                body.linked_edge(fe.edge, crate::entity::EntityId::HalfEdge(fe.half), "edge");
            // Null scaffolding has no carrier to aim along.
            let Some(curve) = edge.certified() else {
                continue;
            };
            let (t0, t1) = curve.params();
            for &x in fractions {
                let t = t0 + (t1 - t0) * x;
                let point = curve.carrier().eval(t);
                let mut tau = curve.carrier().deriv(t).normalize();
                if edge.record().he_minus == fe.half {
                    tau = tau * -1.0;
                }
                let Ok(Some(normal)) =
                    crate::face_normal::face_outward_normal_at(body, face, point, band)
                else {
                    continue;
                };
                let normal = normal.vec();
                out.push(EdgeFrame {
                    label: format!(
                        "{:?} {:?} [{} | {}]",
                        curve.carrier().kind(),
                        fe.edge,
                        kind(face),
                        kind(fe.across),
                    ),
                    face,
                    point,
                    into: normal.cross(tau).normalize(),
                    normal,
                });
            }
        }
    }
    out
}

/// **Rays aimed at and beside every edge**: for each face and each edge
/// of its loops, a ray aimed at the edge's middle offset `o` into the
/// face ([`edge_frames`]), for each `o` of `offsets`, read as an aimed
/// ray is. Each line is `edge kind, the two faces' surface kinds,
/// offset: reading`.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn edge_rays_report(body: &Body<f64>, offsets: &[f64], band: Band) -> Vec<String> {
    let mut out = Vec::new();
    for f in edge_frames(body, &[0.5], band) {
        for &o in offsets {
            out.push(format!(
                "{} o={o:e}: {}",
                f.label,
                ray_at_report(body, f.face, f.point + f.into * o, f.normal, band)
            ));
        }
    }
    out
}

/// **One ray aimed at `aim` on `face`** of the solid holding it, at the
/// aimed incidence to `normal`, read as an aimed ray is: the probes aim
/// it at and about an edge.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn ray_at_report<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    aim: Point3<T>,
    normal: Vec3<T>,
    band: Band,
) -> String {
    let Some(solid) = body
        .get_face(face)
        .and_then(|f| body.get_shell(f.shell))
        .map(|sh| sh.solid)
    else {
        return "no solid".to_owned();
    };
    let Ok(sel) = SolidFaces::of(body, solid) else {
        return "no selection".to_owned();
    };
    let geos: Result<Vec<_>, _> = sel
        .faces()
        .iter()
        .map(|&f| face_geo(body, f, &sel.charts, band).map(|g| (f, g)))
        .collect();
    match geos {
        Ok(geos) => format!(
            "{:?}",
            aimed_ray(body, sel.faces(), &geos, face, aim, normal, band)
        ),
        Err(e) => format!("no geometry: {e:?}"),
    }
}

/// **Every crossing of `ray`** with the solid holding
/// `face`, its faces' order turned left by `turn` and reversed where
/// `reversed` (an order permutation), each as `(from, to, count,
/// sideless)` — a mark is sideless — or the fault the walk raised, as
/// text: the probes read a whole ray's count off it.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn ray_counts(
    body: &Body<f64>,
    face: FaceKey,
    ray: &geom::Ray<f64>,
    band: Band,
    (turn, reversed): (usize, bool),
) -> Result<Vec<(f64, f64, i32, bool)>, String> {
    let solid = body
        .get_face(face)
        .and_then(|f| body.get_shell(f.shell))
        .map(|sh| sh.solid)
        .ok_or("no solid")?;
    let sel = SolidFaces::of(body, solid).map_err(|e| format!("{e:?}"))?;
    let mut geos: Vec<_> = sel
        .faces()
        .iter()
        .map(|&f| face_geo(body, f, &sel.charts, band).map(|g| (f, g)))
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{e:?}"))?;
    if reversed {
        geos.reverse();
    }
    let n = geos.len().max(1);
    geos.rotate_left(turn % n);
    let reach = selection_reach(body, sel.faces(), ray.line().origin, band)
        .map_err(|e| format!("{e:?}"))?;
    let crossings =
        ray_crossings(body, &geos, ray, reach, band, AIMED_ROWS).map_err(|e| format!("{e:?}"))?;
    Ok(crossings
        .all()
        .into_iter()
        .map(|((from, to), hit, sideless)| (from, to, hit.count(), sideless || hit.mark.is_some()))
        .collect())
}

#[cfg(test)]
mod aimed_ray_tests {
    #![allow(clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::test_support_fixtures::brick;
    use geom_core::Tol;

    /// **A ray that starts before its line's origin reads what lies
    /// between them**: the crossings and marks of a ray from its start
    /// are those of the same half-line given through a point `k` further
    /// along it, each advance `k` less. One line crosses two faces of a
    /// brick clear of its edges; the other runs through two opposite
    /// corners, where only its marks are compared (a crossing read at a
    /// corner is rounding's, and the mark there is what the count
    /// reads). Red against a walk that drops what lies behind the origin,
    /// or holds a vertex's distance from the ray at the origin and not at
    /// the start.
    #[test]
    fn a_ray_started_before_its_origin_reads_what_lies_between() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let face = body.faces().next().expect("a brick has faces").0;
        let counts = |ray: &geom::Ray<f64>, marks_only: bool| {
            let mut hits = ray_counts(&body, face, ray, band, (0, false)).expect("the ray reads");
            hits.retain(|hit| hit.3 || !marks_only);
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            hits
        };
        let through_faces = (Point3::new(-1.0, 0.4, 0.3), Vec3::new(1.0, 0.0, 0.0));
        let third = 1.0 / 3.0_f64.sqrt();
        let through_corners = (
            Point3::new(-1.0, -1.0, -1.0),
            Vec3::new(third, third, third),
        );
        for (what, (start, d), hits, marks_only) in [
            ("through two faces", through_faces, 2, false),
            ("through two corners", through_corners, 2, true),
        ] {
            let from_start = counts(
                &geom::Ray::new(start, geom::stated_direction(d)),
                marks_only,
            );
            assert!(
                from_start.len() >= hits,
                "{what}: the ray from its start reads the brick: {from_start:?}"
            );
            for k in [0.5, 3.0, 7.0] {
                let given = counts(
                    &geom::Ray::starting(start + d * k, geom::stated_direction(d), -k),
                    marks_only,
                );
                assert_eq!(
                    given.len(),
                    from_start.len(),
                    "{what}, origin {k} along: {given:?} against {from_start:?}"
                );
                for (a, b) in from_start.iter().zip(&given) {
                    assert!(
                        (a.0 - k - b.0).abs() < 1e-9
                            && (a.1 - k - b.1).abs() < 1e-9
                            && (a.2, a.3) == (b.2, b.3),
                        "{what}, origin {k} along: {b:?} is not {a:?} less {k}"
                    );
                }
            }
            // The same origin with no start before it reads nothing
            // behind itself.
            let past = counts(
                &geom::Ray::new(start + d * 7.0, geom::stated_direction(d)),
                marks_only,
            );
            assert!(past.is_empty(), "{what}: past the brick: {past:?}");
        }
    }
}

#[cfg(test)]
mod pre_filter_tests {
    #![allow(clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::test_support_fixtures::brick;
    use geom_core::Tol;
    use geom_core::k_stats::Bracket;

    /// A unit brick, and its faces.
    fn brick_and_faces(tol: Tol) -> (Body<f64>, Vec<FaceKey>) {
        let body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let faces = body.faces().map(|(k, _)| k).collect();
        (body, faces)
    }

    /// The predicates an aimed ray logs.
    fn aimed(log: &geom_core::k_stats::Recorded) -> Vec<&'static str> {
        log.verdicts
            .iter()
            .map(|v| v.predicate)
            .filter(|p| p.starts_with("side_at_infinity"))
            .collect()
    }

    /// **A spline face whose trim its chart cannot read** limits the
    /// volume with that face's refusal: a brick face re-carried on a
    /// patch its edges do not lie on has no trim in the patch's chart, so
    /// every ray would meet the refusal there, whatever it aimed at.
    #[test]
    fn a_spline_face_with_no_trim_limits_the_volume_as_a_ray_would() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let (mut body, faces) = brick_and_faces(tol);
        let spline = *faces.last().expect("a brick has faces");
        let key = body.get_face(spline).expect("the face resolves").surface;
        *body.surfaces.get_mut(key).expect("its surface resolves") =
            geom::test_support::unit_patch().into();
        let sel = SolidFaces::select(&body, faces).expect("the faces select");
        let read = side_at_infinity(&body, &sel, band, || {
            Err::<SolidContainment, _>("the volume")
        });
        let want = PointInSolidError::PartialSplineFace { face: spline };
        assert!(
            matches!(
                &read,
                Ok(Err(unread @ SideUnread::Fallback {
                    volume: "the volume",
                    ..
                })) if unread.limit() == Some(&want)
            ),
            "the volume reads, limited by the spline face: {read:?}"
        );
        assert!(
            matches!(face_geo(&body, spline, &sel.charts, band), Err(e) if e == want),
            "a ray meets the same refusal"
        );
    }

    /// **A point past every reach is read past a spline face whose trim
    /// does not read**, as past a face of a kind the ray cannot cross: no
    /// ray from it meets the face, so it takes the side at infinity, not
    /// the face's refusal. That side is the selection's signed volume,
    /// which a brick face re-carried on a patch its edges do not lie on
    /// leaves uncertified, so it refuses as the volume; a point inside the
    /// hull refuses with the face's refusal.
    #[test]
    fn a_point_past_every_reach_answers_past_a_spline_face_with_no_trim() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let (mut body, faces) = brick_and_faces(tol);
        let spline = *faces.last().expect("a brick has faces");
        let key = body.get_face(spline).expect("the face resolves").surface;
        *body.surfaces.get_mut(key).expect("its surface resolves") =
            geom::test_support::unit_patch().into();
        let sel = SolidFaces::select(&body, faces).expect("the faces select");
        let at = |x: f64| {
            crate::solid_contain::point_in_solid_faces(&body, &sel, Point3::new(x, x, x), band, tol)
        };
        assert_eq!(
            at(9.0),
            Err(PointInSolidError::VolumeUncertified),
            "past every reach"
        );
        assert_eq!(
            at(0.5),
            Err(PointInSolidError::PartialSplineFace { face: spline }),
            "inside the hull"
        );
    }

    /// **A face whose carrier bounds no region refuses the reach**: a
    /// net that is not finite bounds nothing, so no start is shown beyond
    /// it, and the selection's reach refuses naming the face rather than
    /// reading the face as adding nothing. The brick's planar faces alone
    /// read.
    #[test]
    fn a_face_whose_carrier_bounds_no_region_refuses_the_reach() {
        let (mut body, faces) = brick_and_faces(Tol::witness());
        let aim = Point3::new(0.5, 0.5, 0.5);
        let band = Band::linear(Tol::witness()).expect("the witness tolerance is a band");
        assert!(
            selection_reach(&body, &faces, aim, band).is_ok(),
            "the planar brick has a reach"
        );
        let spline = *faces.last().expect("a brick has faces");
        let key = body.get_face(spline).expect("the face resolves").surface;
        *body.surfaces.get_mut(key).expect("its surface resolves") =
            crate::fixtures::poisoned_net(|_| true).into();
        assert_eq!(
            selection_reach(&body, &faces, aim, band).map(|r| r.length()),
            Err(PointInSolidError::CorruptFace { face: spline }),
            "the poisoned net's face refuses"
        );
    }

    /// **A planar selection casts its rays**, and the volume is not read
    /// where one decides.
    #[test]
    fn a_planar_selection_aims() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let (body, faces) = brick_and_faces(tol);
        let sel = SolidFaces::select(&body, faces).expect("the faces select");

        let bracket = Bracket::open();
        let read = side_at_infinity(&body, &sel, band, || -> Result<SolidContainment, ()> {
            panic!("the volume is read only where no aim decides")
        });
        let log = bracket.finish();

        assert!(
            matches!(read, Ok(Ok(SolidContainment::Out))),
            "an aim reads the side"
        );
        assert!(!aimed(&log).is_empty(), "an aimed ray is cast");
    }

    /// **A sheet's two faces cancel on every aimed ray**: the faces of a
    /// cylinder-wall sheet, its material sides set, lie on one carrier
    /// with opposite senses over one trim, so a ray that crosses one
    /// crosses both, and no aim reads a side, from either face. Red when
    /// a carrier's root is held by its first face alone: each ray then
    /// counts one face, and the aims at the two faces, from opposite
    /// sides, read opposite sides.
    #[test]
    fn a_sheets_two_faces_cancel_on_every_aim() {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let mut body = Body::<f64>::new();
        let frame = CylFrame {
            origin: Point3::new(0.0, 0.0, 2.0),
            axis: Vec3::unit_x(),
            radius: 1.0,
            u_ref: -Vec3::unit_z(),
        };
        let face = cyl_wall_sheet(&mut body, frame, (-0.5, 0.5), (0.5, 3.5), tol);
        set_sheet_sense(&mut body, face, true, tol);
        let senses: Vec<bool> = body.faces().map(|(_, f)| f.sense).collect();
        assert!(
            senses.len() == 2 && senses[0] != senses[1],
            "a sheet is two faces of opposite senses: {senses:?}"
        );
        let read = shell_aims_report(&body, band);
        assert!(
            read.len() == 1 && read[0].starts_with("Ok(Unread { aimed: 2,"),
            "both faces are aimed at and no aim at a sheet reads a side: {read:?}"
        );
    }
}

#[cfg(test)]
mod mark_kind_rows {
    use super::*;

    const KINDS: [MarkKind; 3] = [MarkKind::Corner, MarkKind::Wedge, MarkKind::Order];

    fn gap() -> Indeterminate {
        Indeterminate {
            margin: geom_core::MarginDiag::value(5e-10),
            band: Band::new(1e-9, 1e-8).unwrap_or_else(|_| unreachable!("a valid band")),
            // UNDECIDED-NAME: a fixture's label; the row reads the mark's kind and margin, not the name
            predicate: Some("ray_order"),
            terminal_sliver: false,
        }
    }

    /// **Every mark's kind reads back off its set-aside, and nothing
    /// else reads as a mark**: [`SetAsideWhy::mark`] inverts
    /// [`SetAsideWhy::marked`] kind by kind, so a reader asking whether a
    /// ray was set aside at a mark (the shell classifier, the
    /// point-in-solid evidence) meets every kind. Red if a kind is left
    /// out of either.
    #[test]
    fn every_marks_kind_reads_back_off_its_set_aside() {
        let faces = [FaceKey::default(); 2];
        for kind in KINDS {
            let why = SetAsideWhy::marked(kind, faces, gap());
            assert_eq!(why.mark().map(|(k, _, _)| k), Some(kind), "{why:?}");
        }
        assert!(SetAsideWhy::Graze.mark().is_none(), "a graze is no mark");
    }

    /// **An unordered crossing says so, with its margin**: the set-aside
    /// [`SetAsideWhy::Order`] names the edge's two faces, that its
    /// crossings could not be ordered, and the reading's payload.
    #[test]
    fn an_unordered_crossing_says_so_with_its_margin() {
        let set_aside = [SetAside {
            aimed: FaceKey::default(),
            aim: None,
            why: SetAsideWhy::marked(MarkKind::Order, [FaceKey::default(); 2], gap()),
        }];
        let text = UnreadRays {
            aimed: 1,
            set_aside: &set_aside,
        }
        .to_string();
        assert!(
            text.contains("where its two crossings could not be ordered")
                && text.contains(&gap().payload().to_string()),
            "{text}"
        );
    }
}

#[cfg(test)]
#[path = "side_reader_boxed_brick_rows.rs"]
mod boxed_brick_rows;
