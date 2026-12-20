//! **A body's base values, copied out as a body at its base scalar**
//! (DUAL-DESIGN DL3: at each finish the body's base values are copied
//! out as a body at the base scalar, by the one scalar map every stored
//! record derives; no certificate is copied from the dual body, each is
//! earned at the base).
//!
//! [`copied_out`] maps every record of a body at `T` to `T::Value` by
//! [`geom_core::scalar_map`] through the value channel
//! ([`geom_core::lift::ValueChannel`]), keys for keys:
//!
//! - the topology arenas, the joints, the null-face records and the
//!   provenance hold no scalar and are cloned;
//! - points and surfaces are mapped, a spline or approximating surface
//!   two slots share mapped once and shared at the base, where a reader
//!   names it by its address; an approximating surface crosses as its
//!   spec and is certified by the base's offset fit;
//! - each edge crosses as its spec ([`geom_brep::EdgeCurve`]'s map) and
//!   is minted and certified by the base's own edge door
//!   ([`geom_brep::EdgeCurve::attach`]), its reach read on the
//!   source's value channel ([`geom_brep::TangentFree`]) and its stated
//!   image the source's, mapped;
//! - each chart row crosses as its image and span
//!   ([`geom_brep::RowImage`]) and is certified by the door its kind
//!   names, on the base edge's carrier and the base face's surface.
//!
//! What it is at each scalar: at a dual the value channel, the base
//! certifying every record again; at a scalar that is its own value
//! channel (`f64`, `Interval`, `Sym`) a copy whose every certificate is
//! derived again.
//!
//! **What is shown, at which scalar.** At `Dual64` a copy is the plain
//! build's body bit for bit (but for the certificate-kind fields below),
//! on every node body of the corpus. At `Dual<Interval>` it is on the
//! bodies `sweep`'s review rows name, a rod filleted on a crease
//! included.
//!
//! Its callers in the kernel are a dual's finish, leaf and flush
//! ([`crate::OverBase`]), which gate the copy at its base, and a dual's
//! role read ([`crate::props::AtRestPolicy::roles_at_base`]).
//!
//! **A copy's certificates are earned for the record as it stands, never
//! carried.** A plain build carries some certificates from the
//! certification that first made them (a move carries every certificate
//! as data and drops the locus, which the copy derives; a remap keeps a
//! locus over its pair as it was ordered), so a
//! copy is compared with a plain build in two parts: every stored number
//! but a certificate-kind field (an edge's certificate and locus, a row's
//! certificate and support) bit for bit against the plain body, and the
//! certificate-kind fields against the plain body copied out at its own
//! scalar, which earns them as this copy does.
//!
//! A key's arena slot is kept with its version; a free slot is kept
//! free, though neither the version a freed slot restarts at nor the
//! order the arena's free list hands slots out in is (no reader of a
//! finished body inserts).

use slotmap::{Key, SecondaryMap, SlotMap};

use geom_core::lift::ValueChannel;
use geom_core::scalar_map::MapScalar;
use geom_core::{Band, Tol};

use crate::body::Body;
use crate::entity::{EdgeKey, HalfEdgeKey};
use crate::geometry::{CurveKey, SurfaceKey, SurfaceSlot};
use crate::null::CurveGeom;
use crate::props::AtRestPolicy;

/// **Why a body did not copy out**: a record its base scalar does not
/// certify, or a link the source does not resolve.
#[derive(Clone, Debug, PartialEq)]
pub enum CopyOutError {
    /// An edge's spec, refused by the base's edge door.
    Edge {
        /// The edge.
        edge: EdgeKey,
        /// The door's refusal.
        error: geom_brep::CertifyError,
    },
    /// A chart row's image, refused by the door its kind names.
    Row {
        /// The half-edge the row is stored on.
        half_edge: HalfEdgeKey,
        /// The door's refusal.
        error: geom_brep::PcurveCertifyError,
    },
    /// An approximating surface, refused by the base's offset fit.
    Approx {
        /// The surface.
        surface: SurfaceKey,
        /// The fit's refusal.
        error: geom_brep::OffsetFitError,
    },
    /// An approximating surface at a base scalar that holds no offset
    /// fit.
    ApproxUnfitted {
        /// The surface.
        surface: SurfaceKey,
    },
    /// The run's band does not form at `tol`.
    Band(geom_core::BandError),
    /// A curve no edge names.
    OrphanCurve {
        /// The curve.
        curve: CurveKey,
    },
    /// A row on a half-edge whose edge holds no certified carrier.
    RowCarrier {
        /// The half-edge the row is stored on.
        half_edge: HalfEdgeKey,
        /// Why its edge has no carrier.
        error: crate::pcurves::PcurveMintError,
    },
    /// A row on a half-edge of a face whose surface is pending.
    RowOnPendingFace {
        /// The half-edge the row is stored on.
        half_edge: HalfEdgeKey,
        /// Its face.
        face: crate::entity::FaceKey,
    },
}

/// **The state a refused copy stopped on**, where it is one a walk of
/// the source body would stop on too ([`CopyOutError::stopped_on`]):
/// the one place that decides which refusals of the copy are a face
/// pending its surface and which an edge with no carrier, read alike by
/// the validator's reading of a refused copy and by point containment's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CopyStop {
    /// A face pending its surface: the face where the copy names it, else
    /// the pending surface's key.
    PendingFace(Result<crate::entity::FaceKey, SurfaceKey>),
    /// A row on a half-edge whose edge holds no carrier.
    NoCarrier(HalfEdgeKey),
    /// Any other refusal: the copy's own.
    Other,
}

impl CopyOutError {
    /// **This refusal as the base's own validator spells it**: the finding
    /// a finish at a dual refuses with, read off the record the copy
    /// stopped on (`body` is the source the copy was taken of, whose keys
    /// the copy keeps), so a dual's finish refuses in the words the base
    /// scalar's gate uses for that record. It is one finding: the copy
    /// stops on the first record its base does not earn, where the base's
    /// gate reads on and names every finding of the defect (a lifted
    /// corner: one edge, against the base's three edges and a face), and
    /// an edge past the session box is the edge door's
    /// (`EdgeCertification` holding `OutsideSessionBox`) where the base
    /// names the walls. `base` names the base scalar.
    pub(crate) fn finding<T: geom_core::Real>(
        &self,
        body: &Body<T>,
        base: &'static str,
    ) -> crate::ValidationError {
        use crate::ValidationError as V;
        use crate::entity::GeomRef;
        let face_of = |surface: SurfaceKey| {
            body.faces()
                .find(|(_, face)| face.surface == surface)
                .map(|(key, _)| key)
        };
        match self {
            Self::Edge { edge, error } => V::EdgeCertification {
                edge: *edge,
                error: *error,
            },
            Self::Row { half_edge, error } => V::Pcurve {
                finding: crate::pcurves::PcurveMintError::Certify {
                    half_edge: *half_edge,
                    error: error.clone(),
                },
            },
            Self::Approx { surface, error } => match face_of(*surface) {
                Some(face) => V::ApproxCertification {
                    face,
                    error: error.clone(),
                },
                None => V::OrphanGeometry {
                    geometry: GeomRef::Surface(*surface),
                },
            },
            // Unreached from a body a door builds: every base scalar a dual
            // stands over (`f64`, `Interval`) holds the offset fit.
            Self::ApproxUnfitted { surface } => match face_of(*surface) {
                Some(face) => V::ApproxLaneUnsupported { face, scalar: base },
                None => V::OrphanGeometry {
                    geometry: GeomRef::Surface(*surface),
                },
            },
            // Unreached past the dual's own finish, whose completion forms
            // the same band first.
            Self::Band(error) => V::Band { error: *error },
            // Unreached from a body a door builds: tier 1 (pass 8) refuses
            // an orphan curve at the dual's own completion first.
            Self::OrphanCurve { curve } => V::OrphanGeometry {
                geometry: GeomRef::Curve(*curve),
            },
            Self::RowCarrier { error, .. } => V::Pcurve {
                finding: error.clone(),
            },
            // Unreached from a body a door builds: no door hands a finish
            // a face pending its surface.
            Self::RowOnPendingFace { face, .. } => V::Pcurve {
                finding: crate::pcurves::PcurveMintError::PlaceholderChart { face: *face },
            },
        }
    }

    /// The state this refusal stopped on ([`CopyStop`]).
    pub(crate) fn stopped_on(&self) -> CopyStop {
        match self {
            Self::RowOnPendingFace { face, .. } => CopyStop::PendingFace(Ok(*face)),
            Self::Edge {
                error: geom_brep::CertifyError::PendingSurface { key },
                ..
            } => CopyStop::PendingFace(Err(*key)),
            Self::RowCarrier {
                half_edge,
                error: crate::pcurves::PcurveMintError::NoCarrier { .. },
            } => CopyStop::NoCarrier(*half_edge),
            _ => CopyStop::Other,
        }
    }
}

/// **`body` at its base scalar** (the module docs).
///
/// # Errors
///
/// [`CopyOutError`]: a record the base does not certify, or a link the
/// source does not resolve.
pub fn copied_out<T>(body: &Body<T>, tol: Tol) -> Result<Body<T::Value>, CopyOutError>
where
    T: AtRestPolicy,
    T::Value: AtRestPolicy,
{
    let band = Band::linear(tol).map_err(CopyOutError::Band)?;
    let lift = ValueChannel;

    let points = rekeyed(&body.points, |_, p| Ok(MapScalar::crossed_to(p, &lift)))?;
    // A spline payload two slots share is one payload at the base, read
    // by its address (`geom::Surface::shares_content_by`), and an
    // approximating surface two slots share is certified once.
    let mut shared: std::collections::HashMap<usize, SurfaceSlot<T::Value>> =
        std::collections::HashMap::new();
    let surfaces = rekeyed(&body.surfaces, |key, slot| {
        let Ok(surface) = slot.described() else {
            return Ok(SurfaceSlot::pending());
        };
        let payload = payload_of(surface);
        if let Some(image) = payload.and_then(|p| shared.get(&p)) {
            return Ok(image.clone());
        }
        let image = match MapScalar::crossed_to(surface, &lift) {
            geom::Surface::Approx(image) => approx_earned::<T::Value>(key, image.spec(), tol)?,
            plain => match SurfaceSlot::plain(plain) {
                Ok(slot) => slot,
                Err(crate::UncertifiedApprox) => {
                    unreachable!("an approximating surface took the arm above")
                }
            },
        };
        if let Some(p) = payload {
            shared.insert(p, image.clone());
        }
        Ok(image)
    })?;

    let mut base = Body::<T::Value> {
        solids: body.solids.clone(),
        shells: body.shells.clone(),
        faces: body.faces.clone(),
        loops: body.loops.clone(),
        half_edges: body.half_edges.clone(),
        edges: body.edges.clone(),
        vertices: body.vertices.clone(),
        points,
        curves: SlotMap::with_key(),
        surfaces,
        pcurves: SecondaryMap::new(),
        joints: body.joints.clone(),
        null_faces: body.null_faces.clone(),
        solid_provenance: body.solid_provenance.clone(),
        shell_provenance: body.shell_provenance.clone(),
        face_provenance: body.face_provenance.clone(),
        loop_provenance: body.loop_provenance.clone(),
        half_edge_provenance: body.half_edge_provenance.clone(),
        edge_provenance: body.edge_provenance.clone(),
        vertex_provenance: body.vertex_provenance.clone(),
        #[cfg(debug_assertions)]
        surgery: crate::surgery::SurgeryDepth::default(),
    };

    let mut edge_of: SecondaryMap<CurveKey, EdgeKey> = SecondaryMap::new();
    for (edge, record) in &body.edges {
        edge_of.insert(record.curve, edge);
    }
    // One reader for every edge's reach, as tier 3's check 2 holds one.
    let wedges = crate::wedge_reach::WedgeReach::new(body, band);
    // The arena is read raw, not through the edge view: the rebuild keeps
    // every slot at its version, and a curve no edge names is refused by
    // name, neither of which a per-edge view offers.
    let curves = rekeyed(&body.curves, |curve, geom| match geom {
        CurveGeom::NoCarrier(none) => Ok(CurveGeom::NoCarrier(*none)),
        CurveGeom::Certified(stored) => {
            let edge = *edge_of
                .get(curve)
                .ok_or(CopyOutError::OrphanCurve { curve })?;
            edge_earned(body, &base, &wedges, edge, stored, band).map(CurveGeom::Certified)
        }
    })?;
    base.curves = curves;

    for (half_edge, row) in &body.pcurves {
        let image = MapScalar::crossed_to(row, &lift);
        let (carrier, _, _) = crate::pcurves::half_edge_carrier(&base, half_edge)
            .map_err(|error| CopyOutError::RowCarrier { half_edge, error })?;
        let Some(face) = base.face_of_half_edge(half_edge) else {
            unreachable!(
                "{half_edge:?} stores a row, so its loop bounds a face: {}",
                crate::live::OPERATORS_KEEP_LINKS
            )
        };
        let view = base.proven_face(face);
        let surface = view
            .surface()
            .map_err(|_| CopyOutError::RowOnPendingFace {
                half_edge,
                face: view.key(),
            })?
            .clone();
        let earned = image
            .earned(
                &carrier,
                &surface,
                band,
                <T::Value as AtRestPolicy>::fitted_lane(),
            )
            .map_err(|error| CopyOutError::Row { half_edge, error })?;
        base.pcurves.insert(half_edge, earned);
    }
    Ok(base)
}

/// One edge at the base: its spec minted and certified by the base's own
/// door, at its ends' base points, its reach read on the source's value
/// channel through `wedges`, its stated image the source's.
///
/// # Panics
///
/// Where a link from `edge` does not resolve: a body handed to a finish
/// keeps every link ([`crate::live::OPERATORS_KEEP_LINKS`]).
fn edge_earned<'w, T>(
    body: &'w Body<T>,
    base: &Body<T::Value>,
    wedges: &crate::wedge_reach::WedgeReach<'w, T>,
    edge: EdgeKey,
    curve: &geom_brep::EdgeCurve<T>,
    band: Band,
) -> Result<geom_brep::EdgeCurve<T::Value>, CopyOutError>
where
    T: AtRestPolicy,
    T::Value: AtRestPolicy,
{
    let record = body.proven_edge(edge).record();
    let point = |he: HalfEdgeKey| {
        let start =
            crate::live::proven(&base.half_edges, he, crate::entity::EntityId::HalfEdge).start;
        base.resolve_vertex_point(start, crate::live::Proven)
    };
    let (start, end) = (point(record.he_plus), point(record.he_minus));
    let spec = MapScalar::crossed_to(curve, &ValueChannel);
    let stated = curve
        .description()
        .resting_pair()
        .and_then(|pair| body.stated_pair_image(edge, pair))
        .map(|stated| geom_brep::StatedImage {
            surface: stated.surface,
            pcurve: MapScalar::crossed_to(&stated.pcurve, &ValueChannel),
        });
    let Some(reach) = wedges.edge(edge) else {
        unreachable!(
            "{edge:?} holds a certified curve, so its wedge reads one: {}",
            crate::live::OPERATORS_KEEP_LINKS
        )
    };
    let read = geom_brep::TangentFree::of(reach.bounds());
    // `Callers`, not `Kernels`: the interval was decided at the source's
    // scalar, and where the source is not its base bit for bit (a dual
    // over an enclosure) the base may read it refused; that is a finding
    // the finish reports, not a kernel bug to panic on.
    crate::policy_lane::attach(
        crate::policy_lane::Origin::Callers,
        spec,
        start,
        end,
        |k| base.resolve_surface(k),
        read.bounds(),
        band,
        stated.as_ref(),
        &[],
    )
    .map_err(|error| CopyOutError::Edge { edge, error })
}

/// An approximating surface at the base: its spec certified by the
/// base's offset fit, the base's earning (no certificate crosses).
fn approx_earned<V: AtRestPolicy>(
    surface: SurfaceKey,
    spec: geom::SurfaceSpec<V>,
    tol: Tol,
) -> Result<SurfaceSlot<V>, CopyOutError> {
    let lane = V::offset_fit_lane().ok_or(CopyOutError::ApproxUnfitted { surface })?;
    SurfaceSlot::certify_by(spec, |description, fit, window| {
        geom_brep::OffsetFitLaneOf::remap(lane, description, fit, window, tol)
    })
    .map_err(|error| CopyOutError::Approx { surface, error })
}

/// The address a reader names a spline or approximating payload by
/// (`geom::Surface::shares_content_by`); `None` for an analytic surface.
fn payload_of<T: geom_core::Real>(surface: &geom::Surface<T>) -> Option<usize> {
    match surface {
        geom::Surface::Nurbs(n) => Some(std::sync::Arc::as_ptr(n).cast::<()>() as usize),
        geom::Surface::Approx(a) => Some(std::sync::Arc::as_ptr(a).cast::<()>() as usize),
        geom::Surface::Plane { .. }
        | geom::Surface::Cylinder { .. }
        | geom::Surface::Cone { .. }
        | geom::Surface::Sphere { .. }
        | geom::Surface::Torus { .. }
        | geom::Surface::Spindle { .. } => None,
    }
}

/// `source` rebuilt with `f` of each value, every key in its slot at its
/// version: a slot is filled in index order and refilled until it holds
/// the key's version, and a free slot is filled and freed after.
fn rekeyed<K: Key, A, B: Clone, E>(
    source: &SlotMap<K, A>,
    mut f: impl FnMut(K, &A) -> Result<B, E>,
) -> Result<SlotMap<K, B>, E> {
    let mut values = Vec::with_capacity(source.len());
    for (key, value) in source {
        values.push((key, f(key, value)?));
    }
    let Some(filler) = values.first().map(|(_, v)| v.clone()) else {
        return Ok(SlotMap::with_key());
    };
    // slotmap 1.x packs a key's FFI form as `version << 32 | index`
    // (`KeyData::as_ffi`); `a_rebuilt_arena_keeps_every_key` pins the
    // reading.
    let slot_of = |k: K| k.data().as_ffi() & 0xffff_ffff;
    let highest = values.last().map_or(0, |(k, _)| slot_of(*k));
    let mut out = SlotMap::with_capacity_and_key(values.len());
    let mut vacant = Vec::new();
    let mut values = values.into_iter().peekable();
    for slot in 1..=highest {
        let mut key = out.insert(filler.clone());
        match values.next_if(|(k, _)| slot_of(*k) == slot) {
            Some((wanted, value)) => {
                while key != wanted {
                    out.remove(key);
                    key = out.insert(filler.clone());
                }
                out[key] = value;
            }
            None => vacant.push(key),
        }
    }
    for key in vacant.into_iter().rev() {
        out.remove(key);
    }
    Ok(out)
}

/// **Where two bodies store different numbers or structure**, arena by
/// arena and key by key, every field of every record compared
/// ([`geom_brep::EdgeCurve::stored_differences`],
/// [`geom_brep::PcurveCache::stored_differences`]), and which surface
/// slots share a payload: each line names an
/// arena, a key and what differs. Empty where the two are one body.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn stored_differences<T: geom_core::CertifiedEnclosure, U: geom_core::CertifiedEnclosure>(
    a: &Body<T>,
    b: &Body<U>,
) -> Vec<String> {
    use geom_core::scalar_map::stored_numbers as n;
    let mut out = Vec::new();
    macro_rules! by_key {
        ($arena:ident, $same:expr) => {{
            if a.$arena.keys().collect::<Vec<_>>() != b.$arena.keys().collect::<Vec<_>>() {
                out.push(format!("{}: keys", stringify!($arena)));
            } else {
                for (k, x) in a.$arena.iter() {
                    let y = &b.$arena[k];
                    let same: &dyn Fn(_, _) -> Vec<&'static str> = &$same;
                    for what in same(x, y) {
                        out.push(format!("{} {k:?}: {what}", stringify!($arena)));
                    }
                }
            }
        }};
    }
    let debug = |x: &dyn core::fmt::Debug, y: &dyn core::fmt::Debug| {
        if format!("{x:?}") == format!("{y:?}") {
            vec![]
        } else {
            vec!["record"]
        }
    };
    by_key!(solids, |x, y| debug(x, y));
    by_key!(shells, |x, y| debug(x, y));
    by_key!(faces, |x, y| debug(x, y));
    by_key!(loops, |x, y| debug(x, y));
    by_key!(half_edges, |x, y| debug(x, y));
    by_key!(edges, |x, y| debug(x, y));
    by_key!(vertices, |x, y| debug(x, y));
    by_key!(points, |x: &geom_core::Point3<T>,
                     y: &geom_core::Point3<U>| if n(x) == n(y) {
        vec![]
    } else {
        vec!["point"]
    });
    by_key!(
        surfaces,
        |x: &SurfaceSlot<T>, y: &SurfaceSlot<U>| match (x.described(), y.described()) {
            (Err(_), Err(_)) => vec![],
            (Ok(xs), Ok(ys)) => {
                let x_shape = format!("{:?}", MapScalar::crossed_to(xs, &ValueChannel));
                let y_shape = format!("{:?}", MapScalar::crossed_to(ys, &ValueChannel));
                let mut differ = Vec::new();
                if n(xs) != n(ys) || x_shape != y_shape {
                    differ.push("surface");
                }
                // An approximating slot's certificate, whole: the one
                // record a slot holds that its surface's map leaves
                // behind.
                if format!("{:?}", x.certificate()) != format!("{:?}", y.certificate()) {
                    differ.push("certificate");
                }
                differ
            }
            _ => vec!["slot"],
        }
    );
    if sharing(a) != sharing(b) {
        out.push("surfaces: sharing".to_string());
    }
    by_key!(curves, |x: &CurveGeom<T>, y: &CurveGeom<U>| match (x, y) {
        (CurveGeom::Certified(x), CurveGeom::Certified(y)) => x.stored_differences(y),
        (CurveGeom::NoCarrier(x), CurveGeom::NoCarrier(y)) => debug(x, y),
        _ => vec!["kind"],
    });
    by_key!(
        pcurves,
        |x: &geom_brep::PcurveCache<T>, y: &geom_brep::PcurveCache<U>| x.stored_differences(y)
    );
    by_key!(joints, |x, y| debug(x, y));
    by_key!(null_faces, |x, y| debug(x, y));
    by_key!(solid_provenance, |x, y| debug(x, y));
    by_key!(shell_provenance, |x, y| debug(x, y));
    by_key!(face_provenance, |x, y| debug(x, y));
    by_key!(loop_provenance, |x, y| debug(x, y));
    by_key!(half_edge_provenance, |x, y| debug(x, y));
    by_key!(edge_provenance, |x, y| debug(x, y));
    by_key!(vertex_provenance, |x, y| debug(x, y));
    out
}

/// Each described slot's payload by the first slot that holds it: what a
/// reader that names a spline or approximating payload by its address
/// reads as one surface.
#[cfg(any(test, feature = "test-support"))]
fn sharing<T: geom_core::Real>(body: &Body<T>) -> Vec<(SurfaceKey, SurfaceKey)> {
    let payload = |slot: &SurfaceSlot<T>| slot.described().ok().and_then(payload_of);
    let mut first = std::collections::HashMap::new();
    body.surfaces
        .iter()
        .filter_map(|(key, slot)| payload(slot).map(|p| (key, *first.entry(p).or_insert(key))))
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::rekeyed;
    use slotmap::SlotMap;

    /// **Each arm of a refused copy reads as the finding its base's
    /// validator makes of that record**: every arm, on a brick's own keys
    /// (a face's surface reads as that face), and a surface no face names
    /// as orphan geometry. Red with any arm mapped to another finding.
    #[test]
    fn each_refused_copy_reads_as_its_bases_finding() {
        use super::CopyOutError as C;
        use crate::ValidationError as V;
        use crate::entity::GeomRef;
        use crate::pcurves::PcurveMintError as M;
        let tol = geom_core::Tol::witness();
        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let (edge, e) = body.edges().next().unwrap();
        let half_edge = e.he_plus;
        let (face, f) = body.faces().next().unwrap();
        let surface = f.surface;
        let (curve, _) = body.curves().next().unwrap();
        let orphan = crate::geometry::SurfaceKey::default();
        let certify = geom_brep::CertifyError::Unimplemented;
        let row = geom_brep::PcurveCertifyError::UnsupportedChart {
            chart: geom::SurfaceKind::Plane,
        };
        let fit = geom_brep::OffsetFitError::InvalidRequest {
            d: 0.0,
            tolerance: 0.0,
        };
        let band = geom_core::BandError::InvalidLeverArm { value: -1.0 };
        let rows: Vec<(C, V)> = vec![
            (
                C::Edge {
                    edge,
                    error: certify,
                },
                V::EdgeCertification {
                    edge,
                    error: certify,
                },
            ),
            (
                C::Row {
                    half_edge,
                    error: row.clone(),
                },
                V::Pcurve {
                    finding: M::Certify {
                        half_edge,
                        error: row,
                    },
                },
            ),
            (
                C::Approx {
                    surface,
                    error: fit.clone(),
                },
                V::ApproxCertification {
                    face,
                    error: fit.clone(),
                },
            ),
            (
                C::Approx {
                    surface: orphan,
                    error: fit,
                },
                V::OrphanGeometry {
                    geometry: GeomRef::Surface(orphan),
                },
            ),
            (
                C::ApproxUnfitted { surface },
                V::ApproxLaneUnsupported {
                    face,
                    scalar: "f64",
                },
            ),
            (
                C::ApproxUnfitted { surface: orphan },
                V::OrphanGeometry {
                    geometry: GeomRef::Surface(orphan),
                },
            ),
            (C::Band(band), V::Band { error: band }),
            (
                C::OrphanCurve { curve },
                V::OrphanGeometry {
                    geometry: GeomRef::Curve(curve),
                },
            ),
            (
                C::RowCarrier {
                    half_edge,
                    error: M::NoCarrier { half_edge },
                },
                V::Pcurve {
                    finding: M::NoCarrier { half_edge },
                },
            ),
            (
                C::RowOnPendingFace { half_edge, face },
                V::Pcurve {
                    finding: M::PlaceholderChart { face },
                },
            ),
        ];
        for (refused, finding) in rows {
            assert_eq!(refused.finding(&body, "f64"), finding, "{refused:?}");
        }
    }

    /// **Every key keeps its slot and version**: a slot refilled three
    /// times, a freed slot between two held ones. Red with the refill
    /// loop dropped (the key reads at version 1).
    #[test]
    fn a_rebuilt_arena_keeps_every_key() {
        let mut arena: SlotMap<crate::geometry::PointKey, u32> = SlotMap::with_key();
        let a = arena.insert(1);
        let b = arena.insert(2);
        let c = arena.insert(3);
        for _ in 0..3 {
            arena.remove(b);
            arena.insert(9);
        }
        arena.remove(c);
        let d = arena.insert(4);
        let e = arena.insert(5);
        arena.remove(d);
        let rebuilt: SlotMap<_, u64> =
            rekeyed(&arena, |_, v| Ok::<_, ()>(u64::from(*v) * 10)).unwrap();
        assert_eq!(
            rebuilt.keys().collect::<Vec<_>>(),
            arena.keys().collect::<Vec<_>>(),
            "the same keys, versions included"
        );
        assert_eq!(rebuilt[a], 10, "a value mapped");
        assert_eq!(rebuilt[e], 50, "past a freed slot");
        assert!(!rebuilt.contains_key(d), "a freed key stays free");
    }

    /// **A payload two slots share is one payload in the copy, and two
    /// equal payloads stay two**: a spline patch held by two surface slots
    /// and an equal one held by a third, at `Dual64`. Red with the copy's
    /// surface memo dropped (the two images are two `Arc`s).
    #[test]
    fn a_shared_surface_payload_stays_shared() {
        use geom_core::Dual64;
        let lifted = || geom::test_support::unit_patch().map_scalar(geom_core::lift::Embed);
        let patch: geom::Surface<Dual64> = lifted();
        let mut body = crate::Body::<Dual64>::new();
        let plain = |s| super::SurfaceSlot::plain(s).unwrap();
        let a = body.surfaces.insert(plain(patch.clone()));
        let b = body.surfaces.insert(plain(patch));
        let c = body.surfaces.insert(plain(lifted()));
        let copy = super::copied_out(&body, geom_core::Tol::witness()).unwrap();
        let payload = |k| match copy.surfaces[k].described() {
            Ok(geom::Surface::Nurbs(n)) => std::sync::Arc::clone(n),
            _ => unreachable!("a spline slot copies to a spline slot"),
        };
        assert!(
            std::sync::Arc::ptr_eq(&payload(a), &payload(b)),
            "one shared payload"
        );
        assert!(
            !std::sync::Arc::ptr_eq(&payload(a), &payload(c)),
            "two equal payloads"
        );
        assert_eq!(
            super::sharing(&copy),
            super::sharing(&body),
            "the comparison reads it"
        );
    }

    fn brick<T: geom_core::Decide + crate::AtRestPolicy>() -> crate::Body<T> {
        crate::test_support::brick(
            (0.0, 1.0),
            (0.0, 2.0),
            (0.0, 3.0),
            geom_core::Tol::witness(),
        )
    }

    fn annotated<T: geom_core::Real>(mut body: crate::Body<T>) -> crate::Body<T> {
        let (face, outer) = body.faces.iter().next().map(|(k, f)| (k, f.outer)).unwrap();
        let pair = crate::null::NullFacePair::Split {
            above_loop: outer,
            below_loop: outer,
        };
        body.null_faces.insert(face, pair);
        body
    }

    /// **A null-face record crosses as it is**: a brick annotated with a
    /// split's section pair on one face. Red with the null-face records
    /// dropped from the copy.
    #[test]
    fn a_null_face_record_crosses() {
        let body = annotated(brick::<geom_core::Dual64>());
        let plain = annotated(brick::<f64>());
        let copy = super::copied_out(&body, geom_core::Tol::witness()).unwrap();
        assert_eq!(
            super::stored_differences(&copy, &plain),
            Vec::<String>::new(),
            "the copy is the annotated plain brick, its pair included"
        );
    }

    /// **A curve no edge names refuses by name**, not as a link the walk
    /// lost. Red with the orphan folded into another refusal.
    #[test]
    fn an_orphan_curve_refuses_by_name() {
        let mut body = brick::<geom_core::Dual64>();
        let named = body.edges.iter().next().map(|(_, e)| e.curve).unwrap();
        let stray = body.curves[named].clone();
        let orphan = body.curves.insert(stray);
        assert!(matches!(
            super::copied_out(&body, geom_core::Tol::witness()),
            Err(super::CopyOutError::OrphanCurve { curve }) if curve == orphan
        ));
    }

    /// **An edge the base does not certify refuses as that edge's**: a
    /// brick whose one vertex is moved off its three edges' carriers.
    /// Red with the edge's refusal dropped (the copy holds an edge the
    /// base never certified).
    #[test]
    fn an_edge_the_base_refuses_names_its_edge() {
        let mut body = brick::<geom_core::Dual64>();
        let (point, _) = body.points.iter().next().unwrap();
        let moved = body.points[point];
        body.points[point] = geom_core::Point3::new(
            moved.x,
            moved.y,
            moved.z + geom_core::Dual64::new(0.25, 0.0),
        );
        match super::copied_out(&body, geom_core::Tol::witness()) {
            Err(super::CopyOutError::Edge { edge, .. }) => {
                let (plus, minus) = (body.edges[edge].he_plus, body.edges[edge].he_minus);
                let ends = [plus, minus].map(|he| body.vertices[body.half_edges[he].start].point);
                assert!(ends.contains(&point), "{edge:?} ends at the moved point");
            }
            other => panic!("the moved brick refuses at an edge: {other:?}"),
        }
    }
}
