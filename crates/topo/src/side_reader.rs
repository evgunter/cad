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
//! ([`crate::solid_contain`]'s crossing walk), decided under their
//! own rows ([`AIMED_ROWS`]) so the two readers' samples stay apart. The
//! reader tries its rays and its volume in turn through the reader door
//! ([`geom_core::k_stats::read_in_turn`]): a node's record holds the side
//! it read, once, and nothing of which ray read it.

use geom_core::UnitVec3;
use geom_core::k_stats::AttemptEnd;
use geom_core::{Band, Decide, Indeterminate, Point3, Vec3};

use crate::body::Body;
use crate::entity::{EntityId, FaceKey};
use crate::live::proven;
use crate::ray_walk::AttemptRefusal;
use crate::ray_walk::RayFault;
use crate::solid_contain::{
    FaceGeo, PointInSolidError, QueryFaces, RayHit, RayRows, SolidFaces, ray_crossings,
    side_before, uncrossable,
};
use crate::stands::Strict;

geom_core::decisions! {
    /// What a ray aimed at a solid's boundary from beyond it reads.
    pub enum SideAtInfinityRead {
        /// Which side of the selection lies outside every face, whichever
        /// attempt read it.
        ///
        /// **The name the reader's answer is recorded under**:
        /// which side it read, once per reading, in its caller's
        /// role, and the name of its escalation where no ray and no
        /// volume answered ([`geom_core::k_stats::read_in_turn`]).
        ///
        /// **Why its rays and its volume are checks, and its answer
        /// is not.** The side a ray reads is the same for every ray
        /// from outside the body, on a shell whose every face's
        /// sense agrees with its traversal: check 6 refuses a face
        /// where the two disagree, before any role is read, and a curved
        /// face whose side it does not read, unless its loops encode none.
        /// Those are the premise's gap, and
        /// `ValidationError::CurvedSenseInverted` lists them. So where
        /// one ray reads and another reads differently is a
        /// tie-break the band forbids the instrument to represent
        /// (`[verdicts]`). One verdict is no tie-break:
        /// `SideAtInfinityRead::Order` is a pair's gap, geometry, and
        /// its other sign moves a ray between reading and refusing
        /// on that pair. Either way another sign among the rays
        /// changes whether the side is read, never which side, and
        /// the volume reads the same side where it reads: each can
        /// only make the reader refuse, so [`side_at_infinity`]
        /// runs each attempt in a check scope
        /// ([`geom_core::k_stats::checking`]), and every
        /// per-decision record that reads the role (the symbolic
        /// re-valuation recorder among them) holds their decisions
        /// as checks. Which side it read is what its caller builds
        /// from (a shell's role sorts the pieces; a point's side
        /// keeps or drops a piece), and that answer is a function
        /// of those checks no verdict states, so the door records
        /// it once, in the caller's role.
        ///
        /// **Why nothing of its rays or its volume is on the node's
        /// record.** The reader tries them in turn and the first
        /// that answers decides. Which one answered is its route,
        /// not its answer: an answer rests only on readings
        /// definite over the run (or carries beside it the
        /// escalations it read past), so it holds at every member,
        /// and its caller builds from the side alone.
        Side,
        /// A crossing is ahead along the ray.
        Advance,
        /// The ray crosses a face's plane.
        Denom,
        /// The ray stands clear of a face's boundary.
        Clearance,
        /// A face lies to one side of the ray.
        Beside,
        /// Which of two crossings comes first.
        Order,
        /// The ray meets a vertex.
        Vertex,
        /// The ray meets an edge.
        Edge,
        /// The ray meets an edge within its span.
        EdgeSpan,
        /// Which way the boundary winds about the ray.
        Winding,
        /// An edge the ray meets stands for the crossing.
        MetEdgeRepresents,
        /// An edge the ray meets is within reach.
        MetEdgeReaches,
    }
}

/// An aimed ray's rows ([`side_at_infinity`]).
pub(crate) const AIMED_ROWS: RayRows<SideAtInfinityRead> = crate::rows::AIMED_RAY;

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
    /// Their gap along the ray (`SolidPointRead::Order`), in band: a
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
/// decision rather than an omission.** No refusal on those lists holds
/// it directly, so `scripts/payload-rung-sweep.py` does not name it. A
/// Rust caller can already name and match it — `pncad` re-exports `topo`
/// whole — and the Python door says which refusal it rides in
/// (`orientation_undecided`) and carries its sentence, which names each
/// ray set aside and why. Publishing it
/// owes the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must tell a corner from
/// a crossing in band of a face's boundary** without reading the
/// sentence. When the façade carries the reading, delete this paragraph.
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
    /// It crossed a face's carrier where the face's reading of the crossing
    /// stopped on no margin: a narrower box, or nothing, may place it.
    Unplaced,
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
            Self::Crossing(_) | Self::Graze | Self::Unplaced | Self::Limit(_) => None,
        }
    }

    /// **The reading a ray set aside for this ended on**, as the reader
    /// door counts it ([`side_at_infinity`]): a corner's, a wedge's or an
    /// unordered crossing's gap and a crossing's margin are readings a
    /// narrower box may decide; an unplaced crossing did not settle; a
    /// graze and a limit read nothing.
    pub(crate) fn ending(&self) -> geom_core::k_stats::AttemptEnd {
        use geom_core::k_stats::AttemptEnd;
        match self {
            Self::Corner { gap, .. } | Self::Wedge { gap, .. } | Self::Order { gap, .. } => {
                AttemptEnd::Undecided(*gap)
            }
            Self::Crossing(e) => AttemptRefusal::ending(e),
            Self::Unplaced => AttemptEnd::Unsettled,
            Self::Graze | Self::Limit(_) => AttemptEnd::Unread,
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

/// **A pair's words**: the question the two faces the ray met put, at
/// the aimed point, and their gap, the one text every refusal naming an
/// [`AimedPair`] renders. The faces are named in words, not keys (which
/// ride in `Debug`): a reader at rest has no arena to look them up in.
pub(crate) struct PairPayload<'a>(pub(crate) &'a AimedPair);

impl core::fmt::Display for PairPayload<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let p = self.0;
        write!(
            f,
            "whether the two faces a ray aimed at {} met stand apart is undecided: {}",
            p.aim,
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
                SetAsideWhy::Unplaced => f.write_str(
                    ", a crossing of a face's surface whose place against the face's boundary \
                     was not settled",
                )?,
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
/// candidate certifies. **A face with no aim says how its ray ends**: with
/// nothing to read at any member ([`AttemptEnd::Unread`]), or, where the search
/// refused a point on no margin, unsettled, since nothing on the record says
/// that every member refuses it. A cylinder or cone face aims at its region's
/// own aim (its boundary's middle points carried onto the surface), a trimmed
/// sphere at its region's own (its first arc's golden-section point stepped
/// toward the face), a torus and a closed sphere at a fixed point of their
/// charts; none of these needs to lie inside the
/// face: the ray's start lies beyond every face whatever it aims at, so
/// its count reads the side wherever it lands, and an aim off the face
/// only steers it. A spheroid face aims as a sphere's does, a trimmed one
/// at its image's aim carried back. A cylinder's, a sphere's or a
/// spheroid's aim lies on its surface by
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
fn aim_at<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    geo: &FaceGeo<T>,
    band: Band,
) -> Result<Result<Aim<T>, AttemptEnd>, PointInSolidError> {
    use AttemptEnd::{Unread, Unsettled};
    if let Some(geom_brep::PlaneDesc { normal, .. }) = crate::face_normal::face_plane(body, face) {
        if let Some(aim) = loop_aim(body, face, normal) {
            return Ok(Ok((aim, normal)));
        }
        let offered = crate::stands::planar_interior_point(body, face, band)?;
        // What is left in band is in the attempt's own frame, which the reader
        // door reads ahead of the claim that no member has an aim.
        let none = match offered.left {
            crate::stands::Left::Unshown => Unsettled,
            crate::stands::Left::InBand | crate::stands::Left::Nothing => Unread,
        };
        return Ok(offered.at.map(|aim| (aim, normal)).ok_or(none));
    }
    let f = body
        .face(face)
        .ok_or(PointInSolidError::CorruptFace { face })?;
    // A pending face is aimed at nowhere.
    let Ok(surface) = f.surface() else {
        return Ok(Err(Unread));
    };
    let aim = match *geo {
        FaceGeo::Cylinder { ref region, .. }
        | FaceGeo::EllipticCylinder { ref region, .. }
        | FaceGeo::Cone { ref region, .. } => match region.aim() {
            Some(aim) => aim,
            None => return Ok(Err(Unread)),
        },
        FaceGeo::SpherePatch { ref region, .. } => match region.aim() {
            Some(aim) => aim,
            None => return Ok(Err(Unread)),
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
            // The chart's normal is as long as its partials' area, and the
            // incidence is about a unit one.
            let normal =
                geom_brep::OutwardNormal::from_chart(jet.du.cross(jet.dv).normalize(), f.sense());
            return Ok(Ok((jet.point, normal.vec())));
        }
        _ => return Ok(Err(Unread)),
    };
    // A cylinder's, a sphere's or a spheroid's aim lies on its surface by construction,
    // where the chart's gradient is its unit normal: the aim only steers,
    // so nothing certifies it onto the surface. A torus's normal is read
    // where its chart reads it, and a cone's gradient is unit everywhere off its axis and undefined at
    // its apex, so for those two the face's own reader gives the normal,
    // and a normal it cannot give (an in-band residual, a horn or spindle
    // torus, an apex) leaves no incidence to aim at: the face offers none.
    if matches!(
        *geo,
        FaceGeo::Cone { .. } | FaceGeo::Torus { .. } | FaceGeo::TorusPatch { .. }
    ) {
        return Ok(
            crate::face_normal::face_outward_normal_at(body, face, aim, band)
                // A refusal is definite, or its escalation is in the attempt's frame.
                .ok()
                .flatten()
                .map(|normal| (aim, normal.vec()))
                .ok_or(Unread),
        );
    }
    let chart = geom_brep::implicit_gradient(surface, aim);
    Ok(Ok((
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
/// Written out, `(sin, cos)`: the ray is scratch and its turn a free
/// choice, so it is a number the source fixes, a point at every scalar
/// (`the_aim_turn_is_the_golden_angles`, in this module's tests, holds
/// it to the angle).
const AIM_TURN: (geom_core::Lit, geom_core::Lit) = (
    geom_core::lit!(0.6754902942615238),
    geom_core::lit!(-0.7373688780783197),
);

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
/// planes ([`AIM_TURN`]). It reads the side as the sign of its count of
/// crossings (D10, Booleans; [`ray_crossings`]): a ray within the band
/// of an edge meets it, half a crossing for each face the edge bounds,
/// crossings in band of each other are summed, and the first nonzero
/// running count's sign is the side, as a schedule ray's is (point
/// containment's), its decisions taken under the aimed rows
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
/// arm for ([`crate::solid_contain::ray_crosses`]: a spindle sheet's), and
/// reading every face for each ray, casts no ray at all: every ray would
/// fault on that face, whatever it aimed at, so the volume reads with it
/// as the limit. One that reads what is near casts them, and a ray that
/// does not reach the face reads past it.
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
/// **What is recorded.** The rays and the volume are the attempts of
/// one question ([`geom_core::k_stats::read_in_turn`]): nothing any of
/// them decided reaches the open frame. The side read is recorded once,
/// under [`SideAtInfinityRead::Side`]; where nothing answered and some attempt ended on a
/// margin, one escalation under [`SideAtInfinityRead::Side`] is, on the first such margin
/// in the attempts' order (the faces', then the volume's).
///
/// # Errors
///
/// A refusal about the body: a face that does not walk, or whose plane
/// or in-face walk refuses other than in band.
pub(crate) fn side_at_infinity<T: geom_brep::ScalarLanes, V: AttemptRefusal>(
    sel: &SolidFaces<'_, T>,
    band: Band,
    volume: impl FnOnce() -> Result<Strict, V>,
) -> Result<Result<Strict, SideUnread<V>>, PointInSolidError> {
    use geom_core::k_stats::{Ended, read_in_turn_after};
    // Each face's geometry is read once for every attempt, and in a check
    // scope: a face's chart can only make the reader refuse. A selection
    // with face boxes resolves only the faces its rays reach, as they do.
    let mut query = QueryFaces::of(sel, band);
    let limit = if sel.reads_near() {
        None
    } else {
        geom_core::k_stats::checking(|| resolve_every(&mut query, sel)).err()
    };
    let body = sel.body();
    let aims = if limit.is_none() { sel.faces() } else { &[] };
    // The volume is the last attempt.
    let attempts = aims
        .iter()
        .copied()
        .map(Attempt::Face)
        .chain(core::iter::once(Attempt::Volume(volume)));
    // Each attempt runs in a check scope (`SideAtInfinityRead::Side`'s doc): what a ray or the
    // volume decides can only make the reader refuse. The door records
    // the answer outside it, in the caller's role.
    let read = read_in_turn_after(SideAtInfinityRead::Side, attempts, |attempt, earlier| {
        let ended = |ending, report| Ok::<_, PointInSolidError>(Err(Ended { ending, report }));
        geom_core::k_stats::checking(|| match attempt {
            Attempt::Face(face) => {
                let geo = match query.geo(face) {
                    Ok(geo) => geo,
                    Err(e) => {
                        return ended(
                            AttemptEnd::Unread,
                            Kept::SetAside(SetAside {
                                aimed: face,
                                aim: None,
                                why: SetAsideWhy::Limit(e),
                            }),
                        );
                    }
                };
                let (aim, normal) = match aim_at(body, face, geo, band)? {
                    Ok(aim) => aim,
                    Err(ending) => return ended(ending, Kept::NoAim),
                };
                match aimed_ray(body, &mut query, face, aim, normal, band)? {
                    Aimed::Side(side) => Ok(Ok(side.sign())),
                    Aimed::Pair(pair) => ended(AttemptEnd::Undecided(pair.gap), Kept::Pair(pair)),
                    Aimed::SetAside(why) => ended(
                        why.ending(),
                        Kept::SetAside(SetAside {
                            aimed: face,
                            aim: Some(crate::census::witness(aim)),
                            why,
                        }),
                    ),
                }
            }
            // A pair in band is the answer where no ray decides: the
            // volume is read only where no earlier ray ended on one.
            Attempt::Volume(_) if earlier.any(|_, kept| matches!(kept, Kept::Pair(_))) => {
                ended(AttemptEnd::Unread, Kept::NoVolume)
            }
            Attempt::Volume(volume) => match volume() {
                Ok(side) => Ok(Ok(side.sign())),
                Err(refusal) => ended(refusal.ending(), Kept::Volume(refusal)),
            },
        })
    })?;
    let attempts = match read {
        Ok(sign) => return Ok(Ok(Strict::of_sign(sign))),
        // reader_door: door — the reader's refusal, built from the attempts' reports where none answered
        Err(unanswered) => unanswered.into_attempts(),
    };
    let mut aimed = 0;
    let mut set_aside: Vec<SetAside> = limit.into_iter().collect();
    let mut fallback = None;
    for (_, kept) in attempts {
        match kept {
            Kept::Pair(pair) => return Ok(Err(SideUnread::InBand(pair))),
            Kept::SetAside(s) => {
                aimed += 1;
                set_aside.push(s);
            }
            Kept::NoAim | Kept::NoVolume => {}
            Kept::Volume(refusal) => fallback = Some(refusal),
        }
    }
    let Some(volume) = fallback else {
        unreachable!("no ray kept a pair, so the volume was read, and it did not answer")
    };
    Ok(Err(SideUnread::Fallback {
        volume,
        aimed,
        set_aside,
    }))
}

/// **A volume that is never asked**: the fallback of a read that wants
/// the rays alone (the probes' [`cast_aims`], and rows), which refuses
/// with no reading.
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct VolumeUnasked;

#[cfg(any(test, feature = "test-support"))]
impl AttemptRefusal for VolumeUnasked {
    fn ending(&self) -> geom_core::k_stats::AttemptEnd {
        geom_core::k_stats::AttemptEnd::Unread
    }
}

/// One attempt of the side reader: a face's aimed ray, or the volume,
/// read by the closure its caller hands in.
enum Attempt<F> {
    Face(FaceKey),
    Volume(F),
}

/// What the side reader keeps of an attempt that did not answer, for
/// its refusal ([`SideUnread`]).
enum Kept<V> {
    /// A ray that read in band on two faces that do not meet.
    Pair(AimedPair),
    /// A ray set aside.
    SetAside(SetAside),
    /// A face that offers no aim.
    NoAim,
    /// The volume, not read: an earlier ray kept a pair.
    NoVolume,
    /// The volume's refusal.
    Volume(V),
}

/// **Every face's geometry, resolved in `query` for every aimed ray**, or
/// the set-aside that leaves the volume to read alone: a face the ray test
/// has no arm for faults every ray at `face_geo`, whatever it aims at,
/// and a face whose geometry refuses refuses every ray that reaches it,
/// so no ray is cast and that face is the limit. Asked only of a selection
/// that reads every face for each ray.
fn resolve_every<T: geom_brep::ScalarLanes>(
    query: &mut QueryFaces<'_, '_, T>,
    sel: &SolidFaces<'_, T>,
) -> Result<(), SetAside> {
    let limit = |face, e| SetAside {
        aimed: face,
        aim: None,
        why: SetAsideWhy::Limit(e),
    };
    let (body, faces) = (sel.body(), sel.faces());
    if let Some((face, e)) = faces
        .iter()
        .find_map(|&face| uncrossable(body, face).map(|e| (face, e)))
    {
        return Err(limit(face, e));
    }
    for &face in faces {
        query.geo(face).map_err(|e| limit(face, e))?;
    }
    Ok(())
}

/// What one aimed ray's count reads in band: a pair, or a corner or a
/// wedge it meets ([`aimed_ray`]).
enum Unread {
    Pair(AimedPair),
    Mark(SetAsideWhy),
}

/// What the aimed rays read ([`cast_aims`]).
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug)]
#[expect(dead_code, reason = "the probes read it through its `Debug` text")]
enum Rays {
    /// A ray decided the side.
    Side(Strict),
    /// A ray read in band on two faces that do not meet.
    InBand(AimedPair),
    /// No ray read: how many were aimed, and each set aside.
    Unread {
        aimed: usize,
        set_aside: Vec<SetAside>,
    },
}

/// The aimed rays of [`side_at_infinity`], before the volume: the
/// probes' report of them, read by the reader itself with a volume that
/// is never asked ([`VolumeUnasked`]), so the report and the reader are
/// one loop.
#[cfg(any(test, feature = "test-support"))]
fn cast_aims<T: geom_brep::ScalarLanes>(
    sel: &SolidFaces<'_, T>,
    band: Band,
) -> Result<Rays, PointInSolidError> {
    Ok(match side_at_infinity(sel, band, || Err(VolumeUnasked))? {
        Ok(side) => Rays::Side(side),
        // reader_door: assertion — the probes' report of the rays (test-support), read as text
        Err(SideUnread::InBand(pair)) => Rays::InBand(pair),
        // reader_door: assertion — the probes' report of the rays (test-support), read as text
        Err(SideUnread::Fallback {
            aimed, set_aside, ..
        }) => Rays::Unread { aimed, set_aside },
    })
}

/// What one aimed ray reads ([`aimed_ray`]).
#[derive(Debug)]
enum Aimed {
    /// The side it decided.
    Side(Strict),
    /// A pair in band.
    Pair(AimedPair),
    /// Why it read nothing.
    SetAside(SetAsideWhy),
}

/// **One aimed ray**: the line through `aim` on `face` at
/// [`AIM_INCIDENCE`] to `normal`, turned off the coordinate planes
/// ([`AIM_TURN`]), read off the sign of its count from a start a radius
/// before the near end of the selection's ball about `aim`
/// ([`crate::solid_contain::selection_ball`]).
///
/// The ray is its line through `aim` along `−out` and the advance it
/// starts at, never a start point and a direction read back off it: the
/// crossing walk reads every crossing from `aim`
/// ([`geom::Ray::starting`]), so a crossing is as wide as `aim`, `out`
/// and the face crossed make it, and the start's width, which is the
/// ball's, enters only the forward tests ([`geom::Ray::ahead`]), where
/// a crossing of a face lies at least the ball's radius past the start. `out` is
/// unit as `normal` is, so an advance along it is a length; that a
/// face's stored normal is unit is the body's to hold, and nothing here
/// checks it.
fn aimed_ray<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    query: &mut QueryFaces<'_, '_, T>,
    face: FaceKey,
    aim: Point3<T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<Aimed, PointInSolidError> {
    // The ray is scratch: no output keeps its aim, and only the
    // crossings it reads decide.
    let (b1, b2) = normal.orthonormal_basis();
    let (turn_sin, turn_cos) = AIM_TURN;
    let tangent = b1 * T::lit(turn_cos) + b2 * T::lit(turn_sin);
    let out = normal * T::lit(geom_core::lit!(AIM_INCIDENCE.0))
        + tangent * T::lit(geom_core::lit!(AIM_INCIDENCE.1));
    ray_through(body, query, (face, aim), -UnitVec3::along(out), band)
}

/// **The ray through `aim` along `dir`**, read as [`aimed_ray`] reads its own,
/// which this casts.
fn ray_through<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    query: &mut QueryFaces<'_, '_, T>,
    (face, aim): (FaceKey, Point3<T>),
    dir: UnitVec3<T>,
    band: Band,
) -> Result<Aimed, PointInSolidError> {
    let at = crate::census::witness(aim);
    let shell = body
        .get_face(face)
        .ok_or(PointInSolidError::CorruptFace { face })?
        .shell;
    let ball = query.ball(aim)?;
    // A radius before the ball's near end along the line through `aim`.
    let start = ball.radius() * T::from_f64(-2.0);
    let read = query
        .along(&geom::Ray::starting(aim, dir, start))
        .and_then(|faces| ray_crossings(body, &faces, (ball, dir, start), band, AIMED_ROWS));
    let crossings = match read {
        Ok(crossings) => crossings,
        Err(RayFault::Blocked(e) | RayFault::Fatal(e)) => {
            return Ok(Aimed::SetAside(SetAsideWhy::Limit(e)));
        }
        // reader_door: door — an aimed ray, an attempt of the side reader, ends set aside on an unordered crossing
        Err(RayFault::InBand(e)) => return Ok(Aimed::SetAside(SetAsideWhy::Crossing(e))),
        Err(RayFault::Graze | RayFault::Unread) => return Ok(Aimed::SetAside(SetAsideWhy::Graze)),
        Err(RayFault::Unsettled) => return Ok(Aimed::SetAside(SetAsideWhy::Unplaced)),
    };
    let along = crate::solid_contain::OnSurfaces::new(body, geom::Line { origin: aim, dir });
    Ok(
        match crossings.first_count_as(
            (AIMED_ROWS.order(), &along),
            band,
            RayHit::count,
            |at, place| {
                place
                    .read(at, AIMED_ROWS, band)
                    .map_err(|f| f.map(|e| Unread::Mark(SetAsideWhy::Crossing(e))))
            },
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
            // reader_door: door — an aimed ray ends on the pair it kept
            Err(RayFault::InBand(Unread::Pair(pair))) => Aimed::Pair(pair),
            // reader_door: door — an aimed ray ends set aside at a corner or a wedge
            Err(RayFault::InBand(Unread::Mark(why))) => Aimed::SetAside(why),
            Err(RayFault::Unsettled) => Aimed::SetAside(SetAsideWhy::Unplaced),
            // The count reads no limit: a tie between two faces that do
            // not meet, a graze, or nothing that counts.
            Ok(None) | Err(_) => Aimed::SetAside(SetAsideWhy::Graze),
        },
    )
}
/// **The radius of each solid's ball about `aim`** ([`crate::solid_contain::selection_ball`]):
/// an aimed ray from `aim` starts a radius before the ball's near end
/// ([`aimed_ray`]), and the probes read the ball's scale off it. A solid
/// with no face aims no ray, and reads as such: the ball is asked only of
/// a selection holding a face, as every production caller asks.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn aim_ball_radii(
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
            crate::solid_contain::selection_ball(body, sel.faces(), aim, band)
                .map(crate::solid_contain::SelectionBall::radius)
                .map_err(|e| format!("{e:?}"))
        })
        .collect()
}

/// **What each solid's aimed rays read**, before the volume, as text:
/// the probe surface `test_support::aimed_rays` renders.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn aimed_rays_report<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
) -> Vec<String> {
    body.solids()
        .map(|(solid, _)| match SolidFaces::of(body, solid) {
            Ok(sel) => format!("{:?}", cast_aims(&sel, band)),
            Err(e) => format!("no selection: {e:?}"),
        })
        .collect()
}

/// **What each shell's aimed rays read**, before the volume, as text:
/// a shell's role is read off its own faces (`SolidFaces::of_shell`).
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn shell_aims_report<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
) -> Vec<String> {
    body.shells()
        .map(|(shell, _)| format!("{:?}", cast_aims(&SolidFaces::of_shell(body, shell), band)))
        .collect()
}

/// **Each aim's own reading**, every face of every solid aimed at (not
/// only until one decides), as `(face, reading)` text: the curved
/// edge-meeting ray's probes read it.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn each_aim_report<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
) -> Vec<String> {
    let mut out = Vec::new();
    for (solid, _) in body.solids() {
        let Ok(sel) = SolidFaces::of(body, solid) else {
            out.push("no selection".to_owned());
            continue;
        };
        let mut query = QueryFaces::of(&sel, band);
        if let Some(e) = sel.faces().iter().find_map(|&f| query.geo(f).err()) {
            out.push(format!("no geometry: {e:?}"));
            continue;
        }
        for &face in sel.faces() {
            let aim = query
                .geo(face)
                .and_then(|geo| aim_at(body, face, geo, band));
            let read = match aim {
                Ok(Ok((aim, normal))) => {
                    format!("{:?}", aimed_ray(body, &mut query, face, aim, normal, band))
                }
                Ok(Err(_)) => "no aim".to_owned(),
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
/// aimed incidence to `normal`, so 10° off it, read as an aimed ray is: the
/// probes aim it at and about an edge. [`ray_along_report`] casts a ray along a
/// direction as it is given.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn ray_at_report<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    aim: Point3<T>,
    normal: Vec3<T>,
    band: Band,
) -> String {
    probe(body, face, band, |query| {
        aimed_ray(body, query, face, aim, normal, band)
    })
}

/// **The ray through `aim` along `dir`**, against the solid holding `face`, read
/// as an aimed ray is.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn ray_along_report<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    aim: Point3<T>,
    dir: Vec3<T>,
    band: Band,
) -> String {
    probe(body, face, band, |query| {
        ray_through(body, query, (face, aim), UnitVec3::along(dir), band)
    })
}

/// What `cast` reads of the solid holding `face`, as text.
#[cfg(any(test, feature = "test-support"))]
fn probe<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
    cast: impl FnOnce(&mut QueryFaces<'_, '_, T>) -> Result<Aimed, PointInSolidError>,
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
    let mut query = QueryFaces::of(&sel, band);
    match sel.faces().iter().find_map(|&f| query.geo(f).err()) {
        None => format!("{:?}", cast(&mut query)),
        Some(e) => format!("no geometry: {e:?}"),
    }
}

/// **Every crossing of `ray`** with the solid holding
/// `face`, its faces' order turned left by `turn` and reversed where
/// `reversed` (an order permutation), each as `(from, to, count,
/// sideless)` — a mark is sideless — or the fault the walk raised, as
/// text. **It reads every place along the ray**, where a count reads only
/// those it reaches ([`crate::ray_walk::Crossings::read_every_place`]), so
/// a mark or a fault here may be one that no answer of the ray meets.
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
        .map(|&f| crate::solid_contain::face_geo(body, f, &sel.charts, band).map(|g| (f, g)))
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{e:?}"))?;
    if reversed {
        geos.reverse();
    }
    let n = geos.len().max(1);
    geos.rotate_left(turn % n);
    let ball = crate::solid_contain::selection_ball(body, sel.faces(), ray.line().origin, band)
        .map_err(|e| format!("{e:?}"))?;
    let mut crossings = ray_crossings(
        body,
        &crate::solid_contain::RayFaces::every(&geos),
        (ball, ray.line().dir, ray.start()),
        band,
        AIMED_ROWS,
    )
    .map_err(|e| format!("{e:?}"))?;
    crossings
        .read_every_place(|at, place| place.read(at, AIMED_ROWS, band))
        .map_err(|e| format!("{e:?}"))?;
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

    /// The written turn lies in the enclosure of the golden angle's
    /// `(sin, cos)` (`Interval::sin_cos` of the angle's point), so the
    /// pair is the angle's to the enclosure's width on every platform,
    /// whichever way a platform's own `sin_cos` rounds.
    #[test]
    fn the_aim_turn_is_the_golden_angles() {
        use geom_core::{Interval, Real};
        let (sin, cos) = Interval::from_f64(geom_core::GOLDEN_ANGLE).sin_cos();
        let (s, c) = (AIM_TURN.0.get(), AIM_TURN.1.get());
        assert!(
            geom_core::test_support::RawEnds::lo(sin) <= s
                && s <= geom_core::test_support::RawEnds::hi(sin),
            "sin {s}"
        );
        assert!(
            geom_core::test_support::RawEnds::lo(cos) <= c
                && c <= geom_core::test_support::RawEnds::hi(cos),
            "cos {c}"
        );
        // Narrow enough to tell a mistyped digit.
        assert!(
            geom_core::test_support::RawEnds::hi(sin) - geom_core::test_support::RawEnds::lo(sin)
                < 1e-12
        );
    }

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

    /// **A ray aimed at some faces reads the edges of those faces, and no
    /// other edge of the body**: beside a brick, another whose every edge
    /// names a curve that is gone, which a read of it panics on, and
    /// claims the two sides of one of the first brick's edges. Red for a
    /// pass over the body's edges, which costs a body of many solids the
    /// square of them: one that reads each edge, and one that passes over
    /// those whose sides the ray does not cross.
    #[test]
    fn an_aimed_ray_reads_no_edge_off_its_selection() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let (mut body, faces) = brick_and_faces(tol);
        let beside = brick::<f64>((5.0, 6.0), (0.0, 1.0), (0.0, 1.0), tol);
        let grafted = crate::graft_disjoint_all_keyed(&mut body, &beside).expect("grafts");
        let own: Vec<_> = body.edges().map(|(_, e)| (e.he_plus, e.he_minus)).collect();
        for ((edge, _), (he_plus, he_minus)) in beside.edges().zip(own) {
            let edge = grafted.edge(edge).expect("a graft maps every edge");
            let record = body.get_edge_mut(edge).expect("the edge resolves");
            record.curve = crate::geometry::CurveKey::default();
            record.he_plus = he_plus;
            record.he_minus = he_minus;
        }
        let sel = SolidFaces::select(&body, faces).expect("the faces select");
        let read = side_at_infinity(&sel, band, || Err::<Strict, _>(VolumeUnasked));
        assert!(matches!(read, Ok(Ok(Strict::Out))), "{read:?}");
    }

    /// The predicates an aimed ray logs.
    fn aimed(log: &geom_core::k_stats::Recorded) -> Vec<geom_core::Predicate> {
        log.verdicts
            .iter()
            .map(|v| v.predicate)
            .filter(|&p| {
                <super::SideAtInfinityRead as geom_core::decision::Decision>::of(p)
                    .is_some_and(|read| read != super::SideAtInfinityRead::Side)
            })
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
            crate::SurfaceSlot::plain(geom::test_support::unit_patch()).expect("a plain chart");
        let sel = SolidFaces::select(&body, faces).expect("the faces select");
        let bracket = Bracket::open();
        let read = side_at_infinity(&sel, band, || Err::<Strict, _>(VolumeUnasked));
        // Nothing read, and nothing undecided: the reader refuses, the
        // same at every member, and records no answer and no escalation;
        // what is on the frame is the faces' charts, read before any
        // attempt, as checks.
        let log = bracket.finish();
        assert!(
            log.escalations.is_empty()
                && log
                    .verdicts
                    .iter()
                    .all(|v| v.role == geom_core::k_stats::Role::Check
                        && v.predicate != SideAtInfinityRead::Side.erased()),
            "an unread question records no answer and no escalation: {log:?}"
        );
        let want = PointInSolidError::PartialSplineFace { face: spline };
        assert!(
            matches!(
                &read,
                Ok(Err(unread @ SideUnread::Fallback {
                    volume: VolumeUnasked,
                    ..
                })) if unread.limit() == Some(&want)
            ),
            "the volume reads, limited by the spline face: {read:?}"
        );
        assert!(
            matches!(crate::solid_contain::face_geo(&body, spline, &sel.charts, band), Err(e) if e == want),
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
            crate::SurfaceSlot::plain(geom::test_support::unit_patch()).expect("a plain chart");
        let sel = SolidFaces::select(&body, faces).expect("the faces select");
        let at = |x: f64| {
            crate::solid_contain::point_in_solid_faces(&sel, Point3::new(x, x, x), band, tol)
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
            crate::solid_contain::selection_ball(&body, &faces, aim, band).is_ok(),
            "the planar brick has a reach"
        );
        let spline = *faces.last().expect("a brick has faces");
        let key = body.get_face(spline).expect("the face resolves").surface;
        *body.surfaces.get_mut(key).expect("its surface resolves") =
            crate::SurfaceSlot::plain(crate::fixtures::poisoned_net(|_| true))
                .expect("a plain chart");
        assert_eq!(
            crate::solid_contain::selection_ball(&body, &faces, aim, band).map(|b| b.radius()),
            Err(PointInSolidError::CorruptFace { face: spline }),
            "the poisoned net's face refuses"
        );
    }

    /// **A planar selection's side is read by an aimed ray and recorded
    /// once**: the volume is not read where a ray decides, and the open
    /// frame holds the side read under [`SideAtInfinityRead::Side`] and nothing of the ray
    /// that read it. Red where an attempt's steps reach the record.
    #[test]
    fn a_planar_selection_aims() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let (body, faces) = brick_and_faces(tol);
        let sel = SolidFaces::select(&body, faces).expect("the faces select");

        let bracket = Bracket::open();
        let read = side_at_infinity(&sel, band, || -> Result<Strict, VolumeUnasked> {
            panic!("the volume is read only where no aim decides")
        });
        let log = bracket.finish();

        assert!(matches!(read, Ok(Ok(Strict::Out))), "an aim reads the side");
        assert!(aimed(&log).is_empty(), "no ray's step is recorded: {log:?}");
        assert_eq!(
            log.verdicts
                .iter()
                .map(|v| (v.predicate, v.sign))
                .collect::<Vec<_>>(),
            [(SideAtInfinityRead::Side.erased(), geom_core::Sign::Positive)],
            "the side read, once"
        );
        assert!(
            log.escalations.is_empty() && log.marks.is_empty(),
            "{log:?}"
        );
    }

    /// **A face whose search for an aim ran out ends its ray unsettled**, and not
    /// as one that no member of a box aims at: a plane cap whose every point
    /// tried is under a spline edge that outruns its halving there. The same cap
    /// under a shorter edge is aimed at. Red where what the search left is dropped.
    #[test]
    fn a_face_whose_search_for_an_aim_ran_out_ends_its_ray_unsettled() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let ends = |spans| {
            let (body, face) = crate::containment::spline_cap_rows::to_and_fro::<f64>(spans, false);
            let sel = SolidFaces::select(&body, vec![face]).expect("the face selects");
            let mut query = QueryFaces::of(&sel, band);
            let geo = query.geo(face).expect("a plane");
            aim_at(&body, face, geo, band)
                .expect("the face walks")
                .err()
        };
        assert_eq!(ends(10), None, "aimed at");
        assert_eq!(
            ends(crate::containment::spline_cap_rows::RUNS_OUT),
            Some(AttemptEnd::Unsettled)
        );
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
        set_sheet_sense(&mut body, face, geom_brep::FaceSense::ALONG, tol);
        let senses: Vec<bool> = body.faces().map(|(_, f)| f.sense.same_sense()).collect();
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
            predicate: geom_core::test_support::StandIn::Reading.erased(),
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
