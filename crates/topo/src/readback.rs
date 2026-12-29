//! **Read-back doors: what did the model choose?**
//!
//! A construction answers questions its author asked implicitly —
//! where a cap plane landed, what frame a wall's carrier sits in,
//! where a corner vertex ended up, which faces an edge lies between.
//! Without these doors the only way to ask is to hand-scan the body's
//! arenas (or to transcribe the answer as a literal and hope it stayed
//! true). These doors ask the model instead.
//!
//! Most of them read geometry: a carrier's frame or kind tag, a
//! vertex's point. [`edge_sides`] reads topology alone — the
//! adjacency an edge's two half-edges record — and keeps the same
//! rules: keys copied out, nothing compared, a dangling reference
//! named rather than skipped.
//!
//! # The three rules these doors keep
//!
//! 1. **Values, never verdicts.** A door answers "this face's carrier
//!    frame is (o, n, u)", "this face's carrier is a plane", "this
//!    face's sense is reversed". No door answers "is this edge convex"
//!    or "is this at z ≈ 1" — NUMERIC predicates are decided-predicate
//!    sites under the margins discipline and stay deferred. A stored
//!    TAG is not one of those: "is this face planar" is a comparison
//!    of the carrier's kind tag against `Plane`, the same exact read
//!    `select_where`'s surface-kind filter makes, and
//!    [`face_carrier_kind`] hands the tag out for exactly that
//!    comparison — as [`edge_carrier_kind`] does for an edge's
//!    certified carrier, one door per stored tag on either side.
//!    Nothing here decides anything: every answer is stored data,
//!    copied out.
//! 2. **Definitional re-read carries no pad.** The produced surface IS
//!    the definition (DESIGN Q8) — reading a plane's stored origin and
//!    normal back is a re-read of authored data, not a measurement, so
//!    there is no residual to certify. The rule's other half binds
//!    too: any answer sourced from an APPROXIMATING or quadrature
//!    construction must carry its certified residual, exactly as
//!    [`crate::MassProperties`] carries `volume_pad`. No door here
//!    reads such a source; when one does, it grows a pad field.
//! 3. **No invented conventions.** Where the stored geometry fixes no
//!    frame — a NURBS patch has no canonical origin or axis, a line
//!    has no distinguished perpendicular — the door says so
//!    ([`ReadbackError::NoCanonicalFrame`], [`Pose::u_ref`]'s `None`)
//!    rather than fabricating one that would then be quoted back as
//!    though the model had chosen it.
//!
//! # Layering
//!
//! These are KERNEL doors, and their home is what they read: a
//! [`Body`], its topology and geometry arenas, and nothing else. No operation crate
//! is involved on either side — reading a face's plane costs a caller
//! a dependency on the topology crate, not on whichever op happened to
//! build the face. The document-layer twins that take a `StableName`
//! instead of an arena key live in `editor-core` and delegate here, so
//! there is one reading of any given piece of geometry, not two.
//!
//! Op-specific doors — "where did THIS extrusion's caps land" — belong
//! with their op, phrased in its own result vocabulary, and delegate
//! to [`face_pose`] for the read itself.

use geom::Curve3;
use geom::Surface;
use geom::SurfaceKind;
use geom_core::{Point3, Real, Vec3};

use crate::body::Body;
use crate::entity::{Edge, EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::geometry::SurfaceKey;
use geom::CurveKind;

/// **A frame read off stored geometry**: an origin plus the carrier's
/// own reference directions, verbatim but for an ellipse's `u_ref`,
/// which is read off its semi-axes ([`Curve3::major_frame`]): its seam
/// may sit at either principal vertex.
///
/// The triad is right-handed where it is complete: `u_ref`,
/// `v_ref = axis × u_ref` ([`Pose::v_ref`]), `axis`.
///
/// - `origin` is the carrier's own distinguished point — a plane's
///   `origin`, a cylinder's `v = 0` axis point, a cone's apex, a
///   sphere's or torus's centre, a circle's centre, a line's `t = 0`
///   point. It is the CARRIER's, not the trimmed face's or edge's:
///   a plane face's origin need not lie inside the face (the plane it
///   names is the same plane either way).
/// - `axis` is the carrier's principal direction: a plane's normal,
///   every other analytic surface's axis (a cone's from its apex into the
///   wall, whichever way the wall was swept), a circle's or ellipse's
///   plane normal, a line's direction — and a spiric's TORUS axis,
///   which lies IN the curve's plane: the spiric's stored frame is
///   its torus's, and the curve's plane normal is its `u_ref` (the
///   cutting plane's normal), so for that one kind the two roles are
///   the other way round from a circle's. It is the CHART's direction,
///   NOT corrected by a face's orientation sense — the sense is a
///   separate fact about the face, and folding it in silently would
///   make two different questions share one answer. That second fact
///   travels BESIDE the axis as [`Pose::sense`], so a reader that
///   wants the outward normal mints it through
///   `geom_brep::OutwardNormal::from_chart(axis, sense)` rather than
///   receiving it pre-folded.
/// - `u_ref` is the in-frame reference direction where the carrier's
///   convention fixes one (the seam of every closed chart, θ = 0 of a
///   circle, an ellipse's semi-major direction) — and a spiric's
///   cutting-plane normal, which is NOT in the curve's plane (above).
///   It is `None` where
///   the convention fixes none: a line has a direction and no
///   distinguished perpendicular, and inventing one would be a
///   fabricated convention (rule 3).
#[derive(Clone, Copy, Debug)]
pub struct Pose<T: Real> {
    /// The carrier's distinguished point (see the type docs).
    pub origin: Point3<T>,
    /// The carrier's principal direction, chart sense (see the type
    /// docs).
    pub axis: Vec3<T>,
    /// The in-frame reference direction, where the carrier fixes one.
    pub u_ref: Option<Vec3<T>>,
    /// **The face's orientation sense**, copied out of the face record
    /// ([`crate::entity::Face::sense`]): `ALONG` when the face's outward
    /// normal is `+axis`, `AGAINST` when it is `-axis`. This is the
    /// second fact [`Pose::axis`] deliberately does not fold in — the
    /// axis stays the chart's, and the reader mints the outward normal
    /// through `geom_brep::OutwardNormal::from_chart(axis, sense)`, the
    /// one constructor that takes the sense.
    ///
    /// An EDGE has no orientation sense, so [`edge_pose`] carries
    /// `ALONG` here — the sign that leaves `axis` exactly as the chart
    /// stores it — and the field says nothing about the edge.
    pub sense: geom_brep::FaceSense,
}

impl<T: Real> Pose<T> {
    /// The third leg of the right-handed triad, `axis × u_ref` —
    /// computed, never stored, exactly as the carriers do it. `None`
    /// when [`Pose::u_ref`] is.
    #[must_use]
    pub fn v_ref(&self) -> Option<Vec3<T>> {
        self.u_ref.map(|u| self.axis.cross(u))
    }
}

/// The kind of a face's or an edge's carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrierKind {
    /// A face's surface.
    Surface(SurfaceKind),
    /// An edge's curve.
    Curve(CurveKind),
}

/// The kind's own name and which of the two it is: "nurbs surface".
impl core::fmt::Display for CarrierKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Surface(kind) => write!(f, "{} surface", kind.name()),
            Self::Curve(kind) => write!(f, "{} curve", kind.name()),
        }
    }
}

/// Typed refusal of a read-back (closed enum, D4 ¶3). Every arm is a
/// fact about the model, not a lane to swallow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadbackError {
    /// The key the caller passed does not resolve in this body — a
    /// stale key, or a key from another body's lineage that happens not
    /// to land on a live slot (see [stale vs. foreign keys](crate::body#key-validity-stale-vs-foreign)).
    /// A key a live record names always resolves (D2 row 4), so the
    /// walk on from the caller's key never refuses.
    Dangling {
        /// The caller's key.
        what: EntityId,
    },
    /// The carrier stores no canonical frame, so there is none to
    /// report: a NURBS patch or curve has no distinguished origin or
    /// axis, and picking one would fabricate a convention the model
    /// never chose (rule 3).
    NoCanonicalFrame {
        /// The carrier kind that has none.
        carrier: CarrierKind,
    },
    /// The edge has no carrier ([`crate::NoCarrier`]) rather than a
    /// certified one — a transient state tier 2 refuses at rest,
    /// surfaced rather than guessed around.
    NoCarrier,
    /// The face has no surface yet ([`crate::SurfaceMiss::Pending`]) — a
    /// transient state tier 3 refuses at rest, surfaced rather than
    /// guessed around.
    PendingSurface {
        /// The pending face.
        face: FaceKey,
    },
}

// The human-readable rendering (LIB-DOORS F6 shape): each arm states
// the PROBLEM in read-back's own vocabulary. The key renders through
// [`EntityId`]'s own `Display`, this crate's noun function, so a
// read-back refusal reads exactly like the euler layer's stale-argument
// refusal.
impl core::fmt::Display for ReadbackError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Dangling { what } => write!(
                f,
                "{what} does not resolve in this body — the handle is \
                 stale, or it belongs to another body's lineage"
            ),
            Self::NoCanonicalFrame { carrier } => write!(
                f,
                "the carrier ({carrier}) stores no canonical frame, so \
                 there is none to report — it has no distinguished origin or \
                 axis, and picking one would fabricate a convention the model \
                 never chose"
            ),
            Self::NoCarrier => f.write_str(
                "the edge carries null-edge scaffolding rather than a \
                 certified carrier — a transient state tier 2 refuses at rest; \
                 let the body reach rest before reading it back",
            ),
            Self::PendingSurface { face } => write!(
                f,
                "{} has no surface yet — a transient state tier 3 refuses at \
                 rest; let the body reach rest before reading it back",
                EntityId::Face(*face)
            ),
        }
    }
}

impl std::error::Error for ReadbackError {}

/// **A face's carrier surface, as the read-back doors refuse it**:
/// [`Body::face`]'s [`crate::live::FaceView::surface`], a stale face key
/// spelled [`ReadbackError::Dangling`] and a pending face
/// [`ReadbackError::PendingSurface`], with the surface's key and the
/// face's orientation sense read off the record beside it.
pub(crate) fn carrier_surface<T: Real>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<(SurfaceKey, &Surface<T>, geom_brep::FaceSense), ReadbackError> {
    let f = body.face(face).ok_or(ReadbackError::Dangling {
        what: EntityId::Face(face),
    })?;
    let surface = f
        .surface()
        .map_err(|crate::Pending| ReadbackError::PendingSurface { face })?;
    Ok((f.record().surface, surface, f.sense()))
}

/// **A face's carrier frame** — the stored plane/axis data of the
/// surface the face is a region of, copied out.
///
/// This is rule 2's definitional re-read: no measurement, no pad. It
/// is also rule 1's line — the answer is the frame, never a verdict
/// about what kind of frame it is (that kind is its own read,
/// [`face_carrier_kind`]).
///
/// The face's orientation sense comes back BESIDE the frame
/// ([`Pose::sense`]): `axis` stays the chart's direction, and the
/// caller mints the outward normal through
/// `geom_brep::OutwardNormal::from_chart(axis, sense)`.
///
/// **A cone's axis runs from its apex into the wall**: a cone is one half
/// of the double cone, the half its axis runs into (`docs/DESIGN.md`
/// `[surfaces]`). The wall's geometry fixes that direction, and not the
/// heading it was revolved about, so a wall that is turned from widening
/// along a heading to narrowing along it turns its axis over.
///
/// # Errors
///
/// [`ReadbackError::Dangling`] for a stale face key;
/// [`ReadbackError::PendingSurface`] for a face with no surface yet;
/// [`ReadbackError::NoCanonicalFrame`] for a NURBS carrier.
///
/// ```
/// use geom_core::{Point3, Vec3};
/// use topo::readback::{ReadbackError, face_pose};
/// use topo::{Body, Surface};
/// use topo::construction::{Construct, FaceSurface};
///
/// let mut body = Body::<f64>::new();
/// let seed = body.mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG).expect("mvfs has no preconditions");
///
/// // A seed face has no surface yet, so it fixes no frame — and the
/// // door says so rather than inventing one.
/// assert!(matches!(
///     face_pose(&body, seed.face),
///     Err(ReadbackError::PendingSurface { .. })
/// ));
///
/// // Attach a real plane, and the door hands back what was attached.
/// body.set_face_surface(
///     seed.face,
///     FaceSurface::New {
///         surface: Surface::Plane {
///             frame: geom::Frame::new(
///                 Point3::new(0.0, 0.0, 1.0),
///                 Vec3::new(0.0, 0.0, 1.0),
///                 Vec3::new(1.0, 0.0, 0.0),
///             ),
///         },
///         sense: geom_brep::FaceSense::ALONG,
///     },
/// )
/// .expect("a live face takes a surface");
///
/// let pose = face_pose(&body, seed.face).expect("a planar carrier");
/// assert_eq!(pose.origin.z, 1.0);
/// assert_eq!(pose.axis.z, 1.0);
/// // A plane fixes its in-plane reference direction; the triad is
/// // right-handed.
/// assert_eq!(pose.v_ref().expect("a complete triad").y, 1.0);
/// // The sense is the face's stored flag, beside the chart axis —
/// // a seed face is minted agreeing with its chart.
/// assert_eq!(pose.sense, geom_brep::FaceSense::ALONG);
/// ```
pub fn face_pose<T: Real>(body: &Body<T>, face: FaceKey) -> Result<Pose<T>, ReadbackError> {
    let (_, surface, sense) = carrier_surface(body, face)?;
    let frame = |origin: Point3<T>, axis: Vec3<T>, u_ref: Vec3<T>| Pose {
        origin,
        axis,
        u_ref: Some(u_ref),
        sense,
    };
    match surface {
        Surface::Plane {
            frame: carrier_frame,
        } => {
            let (origin, normal, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Ok(frame(origin, normal, u_ref))
        }
        Surface::Cylinder {
            frame: carrier_frame,
            ..
        } => {
            let (origin, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Ok(frame(origin, axis, u_ref))
        }
        Surface::Cone(cone) => {
            let (apex, axis, u_ref) = (cone.apex(), cone.axis(), cone.u_ref());
            Ok(frame(apex, axis, u_ref))
        }
        Surface::Sphere {
            frame: carrier_frame,
            ..
        } => {
            let (center, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Ok(frame(center, axis, u_ref))
        }
        Surface::EllipticCylinder {
            frame: carrier_frame,
            ..
        }
        | Surface::Spheroid {
            frame: carrier_frame,
            ..
        }
        | Surface::Torus {
            frame: carrier_frame,
            ..
        }
        | Surface::Spindle {
            frame: carrier_frame,
            ..
        } => {
            let (center, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Ok(frame(center, axis, u_ref))
        }
        Surface::Nurbs(_) => Err(ReadbackError::NoCanonicalFrame {
            carrier: CarrierKind::Surface(SurfaceKind::Nurbs),
        }),
        // No canonical frame: neither the fit (a spline) nor the
        // description (an offset of one) fixes an origin and an axis.
        Surface::Approx(_) => Err(ReadbackError::NoCanonicalFrame {
            carrier: CarrierKind::Surface(SurfaceKind::Approx),
        }),
    }
}

/// **A face's stored surface and sense** — the surface the face is a
/// region of, copied out whole, beside the face's orientation sense
/// (`geom_brep::implicit_outward_normal` folds the two). A definitional
/// re-read, as [`face_pose`] is: what a reader that cuts the carrier in
/// closed form (a trace, `crate::boolean::trace`) needs.
///
/// # Errors
///
/// [`ReadbackError::Dangling`] for a stale face key;
/// [`ReadbackError::PendingSurface`] for a face with no surface yet.
pub fn face_stored_surface<T: Real>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<(Surface<T>, bool), ReadbackError> {
    let (_, surface, sense) = carrier_surface(body, face)?;
    Ok((surface.clone(), sense.same_sense()))
}

/// **A face's carrier kind** — the [`SurfaceKind`] tag of the surface
/// the face is a region of, copied out.
///
/// A tag read, not a verdict (rule 1): the answer is which closed
/// variant the stored surface IS, which is where the model's intent is
/// kept, and comparing it against a kind is the same exact comparison
/// `select_where`'s surface-kind filter makes. "Is this face planar"
/// is `face_carrier_kind(..)? == SurfaceKind::Plane`, and no number
/// is consulted on the way. The total flattening
/// [`crate::query::face_surface_kind`] reads through this door and
/// answers `None` where it refuses typed; the predicate seat wants an
/// honest NO, a read-back wants to know WHICH lookup came back empty.
/// That division of labour is the same one on the edge side
/// ([`edge_carrier_kind`] and its seat), and this is where it is said.
///
/// # Errors
///
/// [`ReadbackError::Dangling`] for a stale face key, and
/// [`ReadbackError::PendingSurface`] for a face whose surface is still
/// pending: every carrier, NURBS and approximating included, has a
/// kind, and a pending face has no carrier.
///
/// ```
/// use geom::SurfaceKind;
/// use geom_core::{Point3, Vec3};
/// use topo::readback::face_carrier_kind;
/// use topo::{Body, Surface};
/// use topo::construction::{Construct, FaceSurface};
///
/// let mut body = Body::<f64>::new();
/// let seed = body.mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG).expect("mvfs has no preconditions");
/// body.set_face_surface(
///     seed.face,
///     FaceSurface::New {
///         surface: Surface::Plane {
///             frame: geom::Frame::new(
///                 Point3::new(0.0, 0.0, 0.0),
///                 Vec3::new(0.0, 0.0, 1.0),
///                 Vec3::new(1.0, 0.0, 0.0),
///             ),
///         },
///         sense: geom_brep::FaceSense::ALONG,
///     },
/// )
/// .expect("a live face takes a surface");
///
/// assert_eq!(face_carrier_kind(&body, seed.face), Ok(SurfaceKind::Plane));
/// ```
pub fn face_carrier_kind<T: Real>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<SurfaceKind, ReadbackError> {
    let (_, surface, _sense) = carrier_surface(body, face)?;
    Ok(surface.kind())
}

/// **A vertex's position** — the stored point, copied out. The
/// simplest definitional re-read there is.
///
/// # Errors
///
/// [`ReadbackError::Dangling`] for a stale vertex key.
///
/// # Panics
///
/// Where the live vertex's point key does not resolve: every public
/// door keeps the body tier-1-valid (D2 row 4).
///
/// ```
/// use geom_core::Point3;
/// use topo::Body;
/// use topo::construction::Construct;
/// use topo::readback::vertex_point;
///
/// let mut body = Body::<f64>::new();
/// let seed = body.mvfs(Point3::new(1.0, 2.0, 3.0), geom_brep::FaceSense::ALONG).expect("mvfs has no preconditions");
///
/// assert_eq!(vertex_point(&body, seed.vertex).expect("a live vertex").y, 2.0);
/// ```
pub fn vertex_point<T: Real>(
    body: &Body<T>,
    vertex: VertexKey,
) -> Result<Point3<T>, ReadbackError> {
    let v = body.get_vertex(vertex).ok_or(ReadbackError::Dangling {
        what: EntityId::Vertex(vertex),
    })?;
    Ok(body.point_of(vertex, v))
}

/// **An edge's certified carrier, as the read-back doors refuse it**:
/// [`Body::edge`]'s [`crate::live::EdgeView::certified`], its two
/// refusals (a stale edge key, null scaffolding) spelled
/// [`ReadbackError::Dangling`] and [`ReadbackError::NoCarrier`]. The
/// edge twin of [`carrier_surface`].
pub(crate) fn carrier_curve<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Result<&Curve3<T>, ReadbackError> {
    let e = body.edge(edge).ok_or(ReadbackError::Dangling {
        what: EntityId::Edge(edge),
    })?;
    Ok(e.certified().ok_or(ReadbackError::NoCarrier)?.carrier())
}

/// **An edge's carrier kind** — the [`CurveKind`] tag of the curve the
/// edge's certified carrier IS, copied out.
///
/// The edge-side twin of [`face_carrier_kind`], and a tag read rather
/// than a verdict (rule 1) for the same reason: the answer is which
/// closed variant the stored carrier is, with no number consulted on
/// the way. "Is this edge straight" is the carrier's own reading,
/// [`Curve3::is_curved`] on the carrier [`Body::edge`]'s view reaches. The
/// total flattening
/// [`crate::query::edge_carrier_kind`] reads through this door and
/// answers `None` where it refuses typed, for the reason
/// [`face_carrier_kind`] states once for both pairs.
///
/// It answers where [`edge_pose`] cannot: a NURBS carrier fixes no
/// frame (rule 3) and has a kind all the same, which is exactly what
/// the model stores about it.
///
/// # Errors
///
/// [`ReadbackError::Dangling`] for a stale edge key, and
/// [`ReadbackError::NoCarrier`] for M3 null-edge scaffolding — the
/// only refusals: every certified carrier, NURBS included, has a
/// kind, so [`ReadbackError::NoCanonicalFrame`] is not one of them.
///
/// # Panics
///
/// Where the live edge's curve key does not resolve (D2 row 4).
///
/// ```
/// use geom_core::{Point3, Tol};
/// use topo::CurveKind;
/// use topo::readback::edge_carrier_kind;
/// use topo::Body;
/// use topo::construction::{Construct, MevSite};
///
/// let mut body = Body::<f64>::new();
/// let seed = body.mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG).expect("mvfs has no preconditions");
/// let seg = body
///     .mev_line(
///         MevSite::Lone { r#loop: seed.r#loop },
///         Point3::new(1.0, 0.0, 0.0),
///         Tol::witness(),
///     )
///     .expect("a straight strut off the seed vertex");
///
/// assert_eq!(edge_carrier_kind(&body, seg.edge), Ok(CurveKind::Line));
/// ```
pub fn edge_carrier_kind<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Result<CurveKind, ReadbackError> {
    Ok(carrier_curve(body, edge)?.kind())
}

/// **An edge's carrier frame** — the certified carrier's own stored
/// frame, copied out.
///
/// The carrier is a cache certified against the edge's intensional
/// description (D4 ¶2), so what comes back is the concrete curve the
/// model actually holds, and its `u_ref` is the seam convention that
/// curve carries — but for a [`Curve3::Ellipse`], whose seam may sit at
/// either principal vertex: its `u_ref` is its major direction
/// ([`Curve3::major_frame`]). A [`Curve3::Line`] answers with `u_ref: None`: it
/// fixes a direction and no perpendicular (rule 3). A
/// [`Curve3::Spiric`] answers its stored TORUS frame — `origin` the
/// torus centre (off the curve, by `≥ R − r − |offset|`), `axis` the
/// torus axis (in the curve's plane), `u_ref` the cutting plane's
/// normal — the six fields ARE its canonical frame, and a reader that
/// wants a point ON the curve evaluates the carrier.
///
/// The frame is the answer, never a verdict about what KIND of frame
/// it is — that kind is its own read, [`edge_carrier_kind`], which
/// walks to the same certified carrier and still answers where this
/// door has no frame to report.
///
/// # Errors
///
/// [`ReadbackError::Dangling`] for a stale edge key;
/// [`ReadbackError::NoCarrier`] for null-edge scaffolding;
/// [`ReadbackError::NoCanonicalFrame`] for a NURBS carrier.
///
/// # Panics
///
/// Where the live edge's curve key does not resolve (D2 row 4).
#[expect(
    clippy::disallowed_methods,
    reason = "a reporter into a centre-form format: the public `Pose` of a conic edge is its centre's axis line"
)]
pub fn edge_pose<T: Real>(body: &Body<T>, edge: EdgeKey) -> Result<Pose<T>, ReadbackError> {
    match carrier_curve(body, edge)? {
        Curve3::Line(geom::Line { origin, dir }) => Ok(Pose {
            origin: *origin,
            axis: dir.get(),
            u_ref: None,
            sense: geom_brep::FaceSense::ALONG,
        }),
        ellipse @ Curve3::Ellipse(the_ellipse @ geom::Ellipse { .. }) => {
            let geom::Line { origin, dir } = the_ellipse.centre().axis_line();
            Ok(Pose {
                origin,
                axis: dir.get(),
                u_ref: ellipse.major_frame().map(|f| f.major_dir),
                sense: geom_brep::FaceSense::ALONG,
            })
        }
        Curve3::Circle(circle) => {
            let geom::Line { origin, dir } = circle.centre().axis_line();
            Ok(Pose {
                origin,
                axis: dir.get(),
                u_ref: Some(circle.u_ref()),
                sense: geom_brep::FaceSense::ALONG,
            })
        }
        // The spiric's frame is a canonical one: the torus centre, its
        // axis and the cutting plane's normal — the frame the model
        // holds, answered as the pose.
        Curve3::Spiric { frame, .. } => Ok(Pose {
            origin: frame.origin(),
            axis: frame.axis(),
            u_ref: Some(frame.u_ref()),
            sense: geom_brep::FaceSense::ALONG,
        }),
        spline @ (Curve3::Nurbs(_) | Curve3::Periodic(_)) => Err(ReadbackError::NoCanonicalFrame {
            carrier: CarrierKind::Curve(spline.kind()),
        }),
    }
}

/// One side of an edge: the half-edge on that side, the face its loop
/// bounds, and the surface key that face's record names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeSide {
    /// The edge's half-edge on this side.
    pub half_edge: HalfEdgeKey,
    /// The face on this side.
    pub face: FaceKey,
    /// The surface key `face` names, as stored.
    pub surface: SurfaceKey,
}

/// An edge's two sides, in half-edge order: `plus` is the side
/// `he_plus` bounds, `minus` the side `he_minus` bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeSides {
    /// The side of the edge's `he_plus`.
    pub plus: EdgeSide,
    /// The side of the edge's `he_minus`.
    pub minus: EdgeSide,
}

impl EdgeSides {
    /// The two faces, `plus`'s first.
    #[must_use]
    pub fn faces(&self) -> (FaceKey, FaceKey) {
        (self.plus.face, self.minus.face)
    }

    /// The two surface keys, `plus`'s first.
    #[must_use]
    pub fn surfaces(&self) -> (SurfaceKey, SurfaceKey) {
        (self.plus.surface, self.minus.surface)
    }
}

/// **An edge's two sides** — for each half-edge, the face its loop
/// bounds and that face's surface key, copied out in half-edge order
/// ([`EdgeSides`]).
///
/// Every answer is a key the body stores (rule 1): the two sides are
/// reported as they are, never compared. A seam edge (a chart-seam
/// meridian, a wire strut) has one face on both sides and answers it
/// twice; a co-surface edge between two faces of one surface answers
/// two faces and one surface key twice. Which of those an edge is
/// stays the caller's comparison.
///
/// The surface key is the face record's, not a resolved surface: the
/// door reads topology and no carrier, so it answers for null-edge
/// scaffolding too. A reader that resolves the key meets a dangling
/// one there, as [`face_carrier_kind`] reports it.
///
/// # Errors
///
/// [`ReadbackError::Dangling`] for a stale edge key.
///
/// # Panics
///
/// Where a record on the walk from the live edge — each side's
/// half-edge, its loop, the loop's face — does not resolve (D2 row 4).
///
/// ```
/// use geom_core::{Point3, Tol};
/// use topo::readback::edge_sides;
/// use topo::Body;
/// use topo::construction::{Construct, MevSite};
///
/// let mut body = Body::<f64>::new();
/// let seed = body.mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG).expect("mvfs has no preconditions");
/// let strut = body
///     .mev_line(
///         MevSite::Lone { r#loop: seed.r#loop },
///         Point3::new(1.0, 0.0, 0.0),
///         Tol::witness(),
///     )
///     .expect("a straight strut off the seed vertex");
///
/// // A strut's two half-edges run round one loop, so both sides are
/// // the seed face — reported twice, not refused — each with its own
/// // half-edge.
/// let sides = edge_sides(&body, strut.edge).expect("a live edge");
/// assert_eq!(sides.faces(), (seed.face, seed.face));
/// assert_eq!(sides.surfaces().0, sides.surfaces().1);
/// assert_ne!(sides.plus.half_edge, sides.minus.half_edge);
/// ```
pub fn edge_sides<T: Real>(body: &Body<T>, edge: EdgeKey) -> Result<EdgeSides, ReadbackError> {
    let e = body.get_edge(edge).ok_or(ReadbackError::Dangling {
        what: EntityId::Edge(edge),
    })?;
    Ok(edge_sides_of(body, edge, e))
}

/// [`edge_sides`] of `edge`, whose record `e` the caller resolved.
#[track_caller]
pub(crate) fn edge_sides_of<T: Real>(body: &Body<T>, edge: EdgeKey, e: &Edge) -> EdgeSides {
    EdgeSides {
        plus: side_of(body, edge, e.he_plus, "he_plus"),
        minus: side_of(body, edge, e.he_minus, "he_minus"),
    }
}

/// The side `he`, `edge`'s field `field`, bounds: half-edge, loop,
/// face, each a link of the record before it.
#[track_caller]
fn side_of<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
    he: HalfEdgeKey,
    field: &'static str,
) -> EdgeSide {
    use crate::live::linked;
    let h = linked(
        &body.half_edges,
        he,
        EntityId::HalfEdge,
        EntityId::Edge(edge),
        field,
    );
    let l = linked(
        &body.loops,
        h.parent_loop,
        EntityId::Loop,
        EntityId::HalfEdge(he),
        "parent_loop",
    );
    let f = linked(
        &body.faces,
        l.face,
        EntityId::Face,
        EntityId::Loop(h.parent_loop),
        "face",
    );
    EdgeSide {
        half_edge: he,
        face: l.face,
        surface: f.surface,
    }
}

/// **The Euler–Poincaré census** — the five arena counts the identity
/// `v − e + f − r = 2(s − h)` relates, read off a whole body.
///
/// A count is stored data counted (rule 1: nothing here is decided),
/// and the identity is exact integer arithmetic on the counts (rule
/// 2: no measurement, so no pad). The one thing the census can SAY
/// beyond its numbers is [`EulerCounts::h`], and it says it typed.
///
/// - `v`, `e`, `f`: the vertex, edge and face arenas' lengths.
/// - `r`: the ring count — every face's ring loops, summed. A face's
///   outer loop is not a ring; only its holes are.
/// - `s`: the SHELL count, which is the identity's `S`. Not the solid
///   count: a solid holding a void has one solid and two shells, and it
///   is the second shell the `2s` term pays for. The two agree only
///   while every solid has exactly one shell; the shell partition
///   (`movefac`) and the shell fusion (`kfmrh`) move `s` and leave the
///   solid count alone.
///
/// The counts are `i64` so that a delta between two censuses, or the
/// identity's own subtraction, needs no cast at the site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EulerCounts {
    /// Vertices.
    pub v: i64,
    /// Edges.
    pub e: i64,
    /// Faces.
    pub f: i64,
    /// Rings: every face's ring loops, summed.
    pub r: i64,
    /// Shells — the identity's `S`.
    pub s: i64,
}

impl EulerCounts {
    /// **The operator coordinate** `h = s − (v − e + f − r) / 2` the
    /// identity assigns to the census — the `h` the Euler operators
    /// move.
    ///
    /// Wherever every shell is one connected piece, which tier 2
    /// guarantees, `h` is the body's genus: the handles summed over its
    /// shells. Otherwise it need not be: a shell whose faces have fallen into
    /// several components (after `mfkrh` on a detached ring, before the
    /// shell partition that follows it) still contributes one `s`, so
    /// `h` can come back NEGATIVE there. That is the identity's honest
    /// arithmetic on that census, not a refusal.
    ///
    /// # Errors
    ///
    /// [`EulerParityError`] when `v − e + f − r` is odd. The identity's
    /// left side is even on EVERY body it applies to — every operator
    /// moves it by an even amount — so an odd census is not a body with
    /// a surprising `h`, it is a store that is not a B-rep: an entity
    /// minted or killed outside the operators. Halving it would turn
    /// that into a plausible number, so the check comes before the
    /// divide and the refusal carries the census that failed it.
    /// Every arena writer is `pub(crate)`, so today an odd census is
    /// reachable only from inside the crate: the refusal guards the
    /// store, not a caller's input.
    ///
    /// ```
    /// use geom_core::Point3;
    /// use topo::Body;
    /// use topo::construction::Construct;
    /// use topo::readback::euler_counts;
    ///
    /// let mut body = Body::<f64>::new();
    /// body.mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG).expect("mvfs has no preconditions");
    ///
    /// // One vertex, one face, one shell: v − e + f − r = 2 = 2(1 − 0).
    /// let counts = euler_counts(&body);
    /// assert_eq!((counts.v, counts.e, counts.f, counts.r, counts.s), (1, 0, 1, 0, 1));
    /// assert_eq!(counts.h(), Ok(0));
    ///
    /// // A second seed is a second shell, and the identity's `s` counts
    /// // shells: both seeds together are still h = 0.
    /// body.mvfs(Point3::new(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG).expect("mvfs has no preconditions");
    /// let counts = euler_counts(&body);
    /// assert_eq!(counts.s, 2);
    /// assert_eq!(counts.h(), Ok(0));
    /// ```
    pub fn h(self) -> Result<i64, EulerParityError> {
        let chi = self.v - self.e + self.f - self.r;
        if chi.rem_euclid(2) != 0 {
            return Err(EulerParityError { counts: self });
        }
        Ok(self.s - chi / 2)
    }
}

/// Typed refusal of [`EulerCounts::h`]: the census does not satisfy
/// the Euler–Poincaré identity's parity, so no `h` follows from it.
///
/// Its own type rather than a [`ReadbackError`] arm: every
/// `ReadbackError` arm is a refusal about one entity, from a door that
/// takes its key; this one is about the whole store, from a value
/// already read, and [`euler_counts`] itself cannot refuse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EulerParityError {
    /// The census that failed the parity check, verbatim.
    pub counts: EulerCounts,
}

impl core::fmt::Display for EulerParityError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let EulerCounts {
            v,
            e,
            f: faces,
            r,
            s,
        } = self.counts;
        write!(
            f,
            "read-back: the census v={v} e={e} f={faces} r={r} s={s} has odd \
             v − e + f − r = {}, which no Euler–Poincaré body has — the store is \
             torn (an entity was minted or killed outside the operators), so no \
             h follows from it",
            v - e + faces - r
        )
    }
}

impl std::error::Error for EulerParityError {}

/// **The body's Euler–Poincaré census** — [`EulerCounts`], read off the
/// arenas of the whole body.
///
/// Infallible: an arena always has a length, and a ring count is a
/// length summed. What the census then says about itself is
/// [`EulerCounts::h`], which is where the identity's one refusal
/// lives.
///
/// ```
/// use geom_core::Point3;
/// use topo::Body;
/// use topo::construction::Construct;
/// use topo::readback::euler_counts;
///
/// let mut body = Body::<f64>::new();
/// let seed = body.mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG).expect("mvfs has no preconditions");
/// let counts = euler_counts(&body);
/// assert_eq!(counts.v, 1);
/// assert_eq!(counts.s, 1);
/// assert_eq!(body.get_face(seed.face).map(|face| face.rings.len()), Some(0));
/// assert_eq!(counts.r, 0);
/// ```
#[must_use]
pub fn euler_counts<T: Real>(body: &Body<T>) -> EulerCounts {
    EulerCounts {
        v: body.vertices().count() as i64,
        e: body.edges().count() as i64,
        f: body.faces().count() as i64,
        r: body.faces().map(|(_, face)| face.rings.len() as i64).sum(),
        s: body.shells().count() as i64,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Point3, Tol};

    use super::{
        EulerCounts, EulerParityError, ReadbackError, edge_carrier_kind, edge_pose, edge_sides,
        euler_counts,
    };
    use crate::body::Body;
    use crate::entity::{EntityId, GeomRef, Vertex};
    use crate::euler::{MefSite, MevSite};
    use crate::fixtures::{ops_genus2, ops_holed_box, prov};
    use crate::geometry::CurveKey;
    use crate::test_support_fixtures::declined_cube;
    use crate::validate::validate;

    #[test]
    fn cube_counts_and_genus_zero() {
        let body = declined_cube::<f64>(Tol::witness()).body;
        let counts = euler_counts(&body);
        assert_eq!(
            counts,
            EulerCounts {
                v: 8,
                e: 12,
                f: 6,
                r: 0,
                s: 1
            }
        );
        assert_eq!(counts.h(), Ok(0));
    }

    #[test]
    fn holed_box_counts_and_genus_one() {
        // v − e + f − r = 16 − 24 + 10 − 2 = 0 = 2(1 − 1): the through-hole
        // leaves a ring on each of the top and bottom faces.
        let body = ops_holed_box(Tol::witness()).body;
        let counts = euler_counts(&body);
        assert_eq!(
            counts,
            EulerCounts {
                v: 16,
                e: 24,
                f: 10,
                r: 2,
                s: 1
            }
        );
        assert_eq!(counts.h(), Ok(1));
    }

    /// The shell term, through the public operators: a planted ring
    /// promoted by `mfkrh_plug` disconnects the pillow's shell surface
    /// (the whole-body reading goes to −1, reported not refused), and
    /// `movefac` then partitions that ONE shell into two inside the ONE
    /// solid. The door's `s` follows the shell arena — 2 — while the
    /// solid count stays 1, and the genus returns to 0.
    #[test]
    fn two_shells_in_one_solid_through_movefac() {
        let tol = Tol::witness();
        let p = |x: f64| Point3::new(x, 0.0, 0.0);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p(0.0), geom_brep::FaceSense::ALONG).unwrap();
        let seg = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p(1.0),
                tol,
            )
            .unwrap();
        body.mef_chord(
            MefSite::Chords {
                he1: seg.he_plus,
                he2: seg.he_minus,
            },
            tol,
        )
        .unwrap();
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: seg.he_plus,
                    he2: seg.he_plus,
                },
                p(2.0),
                tol,
            )
            .unwrap();
        let kill = body.kemr(strut.he_plus, strut.he_minus).unwrap();
        assert_eq!(
            euler_counts(&body),
            EulerCounts {
                v: 3,
                e: 2,
                f: 2,
                r: 1,
                s: 1
            }
        );
        assert_eq!(euler_counts(&body).h(), Ok(0));

        body.mfkrh_plug(kill.ring, geom_brep::FaceSense::ALONG)
            .unwrap();
        assert_eq!(validate(&body), Ok(()));
        let before = euler_counts(&body);
        assert_eq!(
            before,
            EulerCounts {
                v: 3,
                e: 2,
                f: 3,
                r: 0,
                s: 1
            }
        );
        assert_eq!(before.h(), Ok(-1), "the whole-body reading goes negative");

        let shells = body.movefac(seed.shell).unwrap();
        assert_eq!(shells.len(), 2, "the partition minted a second shell");
        assert_eq!(body.solids().count(), 1, "…inside the one solid");
        let after = euler_counts(&body);
        assert_eq!(
            (after.v, after.e, after.f, after.r),
            (before.v, before.e, before.f, before.r),
            "movefac moves no v/e/f/r"
        );
        assert_eq!(after.s, 2, "the door's s is the SHELL count");
        assert_eq!(after.h(), Ok(0));
        assert_eq!(validate(&body), Ok(()));
    }

    /// `r` is the SUM of every face's rings, not the number of ringed
    /// faces: moving the holed box's bottom ring onto its top face
    /// leaves one face carrying two rings and no other ring anywhere,
    /// and the census does not move.
    #[test]
    fn rings_are_summed_per_face_not_counted_per_ringed_face() {
        let t = ops_holed_box(Tol::witness());
        let mut body = t.body;
        let before = euler_counts(&body);
        body.ring_move(t.plug.ring, t.seed.face).unwrap();
        assert_eq!(body.get_face(t.seed.face).unwrap().rings.len(), 2);
        assert_eq!(
            body.faces()
                .filter(|(_, face)| !face.rings.is_empty())
                .count(),
            1
        );
        let after = euler_counts(&body);
        assert_eq!(after, before);
        assert_eq!(after.r, 2);
        assert_eq!(after.h(), Ok(1));
    }

    /// The genus-2 body: `v − e + f − r = 22 − 33 + 13 − 4 = −2 = 2(1 − 2)`.
    #[test]
    fn genus_two_body_reads_two() {
        let body = ops_genus2(Tol::witness());
        let counts = euler_counts(&body);
        assert_eq!(
            counts,
            EulerCounts {
                v: 22,
                e: 33,
                f: 13,
                r: 4,
                s: 1
            }
        );
        assert_eq!(counts.h(), Ok(2));
    }

    /// Red-first: a vertex minted outside the operators tears the
    /// store's parity, and `h` refuses typed with the census that
    /// failed rather than halving an odd number into a plausible one.
    #[test]
    fn torn_store_refuses_typed() {
        let mut body = declined_cube::<f64>(Tol::witness()).body;
        let point = body.add_point(Point3::new(0.5, 0.5, 0.5));
        body.add_vertex(
            Vertex {
                point,
                emanating: None,
            },
            prov(),
        );
        let counts = euler_counts(&body);
        assert_eq!(counts.v, 9);
        let refusal = counts.h().expect_err("9 − 12 + 6 − 0 = 3 is odd");
        assert_eq!(refusal, EulerParityError { counts });
        let text = refusal.to_string();
        assert!(text.contains("v=9 e=12 f=6 r=0 s=1"), "{text}");
    }

    /// **A live edge whose curve key does not resolve panics naming
    /// the edge, at both edge doors, the seat and the rim door** — the
    /// one walk, so one premise (D2 row 4). No public door can reach the
    /// state; minting it needs a crate-private arena writer, so the row
    /// lives here rather than in `tests/`.
    #[test]
    fn a_live_edge_with_a_torn_curve_key_panics_naming_the_edge_on_every_door() {
        let mut body = declined_cube::<f64>(Tol::witness()).body;
        let edge = body.edges().next().expect("a cube has edges").0;
        let torn = CurveKey::default();
        body.get_edge_mut(edge).expect("a live edge").curve = torn;
        let want = format!(
            "{}'s curve names {}, which does not resolve",
            EntityId::Edge(edge),
            GeomRef::Curve(torn)
        );
        type Door<'a> = &'a dyn Fn(&Body<f64>);
        let doors: [(&str, Door<'_>); 5] = [
            ("edge_carrier_kind", &|b| {
                let _ = edge_carrier_kind(b, edge);
            }),
            ("edge_pose", &|b| {
                let _ = edge_pose(b, edge);
            }),
            ("Body::edge", &|b| {
                let _ = b.edge(edge).map(crate::live::EdgeView::certified);
            }),
            ("query::edge_carrier_kind", &|b| {
                let _ = crate::query::edge_carrier_kind(b, edge);
            }),
            ("rim_of", &|b| {
                let _ = crate::query::rim_of(b, edge);
            }),
        ];
        for (door, read) in doors {
            let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
                read(&body);
            }));
            assert!(
                report.contains(&want) && report.contains(crate::live::NAMES_ONLY_LIVE),
                "{door}: {report}"
            );
        }
        let stale = crate::entity::EdgeKey::default();
        assert!(
            body.edge(stale).is_none(),
            "the caller's stale edge stays typed"
        );
        assert_eq!(
            edge_pose(&body, stale).err(),
            Some(ReadbackError::Dangling {
                what: EntityId::Edge(stale)
            })
        );
    }

    /// The two sides come back in half-edge order, each its half-edge,
    /// the face its loop bounds and that face's own surface key. A stale
    /// edge refuses typed; each of the six record hops after it panics
    /// naming the record that holds the dangling key, `he_plus`'s side
    /// first.
    #[test]
    fn edge_sides_reads_both_sides_in_half_edge_order_and_names_each_miss() {
        use crate::entity::{FaceKey, HalfEdgeKey, LoopKey};
        use crate::fixtures::{NgonPillow, pillow};
        let fresh = || pillow(Tol::witness());
        let t = fresh();
        let e = t.edges[0];
        let sides = edge_sides(&t.body, e).expect("a live edge");
        assert_eq!(
            (sides.plus.half_edge, sides.minus.half_edge),
            (t.hes_a[0], t.hes_b[0]),
            "each side carries its own half-edge, he_plus's first"
        );
        assert_eq!(sides.faces(), (t.face_a, t.face_b), "he_plus's face first");
        assert_eq!(
            sides.surfaces(),
            (t.surface_a, t.surface_b),
            "each side carries its own face's surface key"
        );
        assert_ne!(
            t.surface_a, t.surface_b,
            "the fixture tells the sides apart"
        );

        let stale = crate::entity::EdgeKey::default();
        assert_eq!(
            edge_sides(&t.body, stale),
            Err(ReadbackError::Dangling {
                what: EntityId::Edge(stale)
            }),
            "a stale edge is the caller's"
        );

        let stale_he = HalfEdgeKey::default();
        let stale_loop = LoopKey::default();
        let stale_face = FaceKey::default();
        let panics = |label: &str, t: &NgonPillow, holder: EntityId, link: &str, key: EntityId| {
            let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
                let _ = edge_sides(&t.body, e);
            }));
            let want = format!("{holder}'s {link} names {key}, which does not resolve");
            assert!(report.contains(&want), "{label}: {report}");
        };
        // The plus side: half-edge, loop, face — each torn while the
        // minus side is torn too, so the plus miss is the one named.
        let mut t2 = fresh();
        t2.body.get_half_edge_mut(t2.hes_b[0]).unwrap().parent_loop = stale_loop;
        t2.body.get_edge_mut(e).unwrap().he_plus = stale_he;
        let edge = EntityId::Edge(e);
        panics(
            "plus half-edge",
            &t2,
            edge,
            "he_plus",
            EntityId::HalfEdge(stale_he),
        );
        let mut t3 = fresh();
        t3.body.get_half_edge_mut(t3.hes_b[0]).unwrap().parent_loop = stale_loop;
        t3.body.get_half_edge_mut(t3.hes_a[0]).unwrap().parent_loop = stale_loop;
        let plus = EntityId::HalfEdge(t.hes_a[0]);
        panics(
            "plus loop",
            &t3,
            plus,
            "parent_loop",
            EntityId::Loop(stale_loop),
        );
        let mut t4 = fresh();
        t4.body.get_edge_mut(e).unwrap().he_minus = stale_he;
        t4.body.get_loop_mut(t4.loop_a).unwrap().face = stale_face;
        let loop_a = EntityId::Loop(t.loop_a);
        panics("plus face", &t4, loop_a, "face", EntityId::Face(stale_face));
        // The minus side, with the plus side intact.
        let mut t5 = fresh();
        t5.body.get_edge_mut(e).unwrap().he_minus = stale_he;
        panics(
            "minus half-edge",
            &t5,
            edge,
            "he_minus",
            EntityId::HalfEdge(stale_he),
        );
        let mut t6 = fresh();
        t6.body.get_half_edge_mut(t6.hes_b[0]).unwrap().parent_loop = stale_loop;
        let minus = EntityId::HalfEdge(t.hes_b[0]);
        panics(
            "minus loop",
            &t6,
            minus,
            "parent_loop",
            EntityId::Loop(stale_loop),
        );
        let mut t7 = fresh();
        t7.body.get_loop_mut(t7.loop_b).unwrap().face = stale_face;
        let loop_b = EntityId::Loop(t.loop_b);
        panics(
            "minus face",
            &t7,
            loop_b,
            "face",
            EntityId::Face(stale_face),
        );
    }
}
