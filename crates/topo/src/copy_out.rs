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
//! - points and surfaces are mapped, an `Arc` the body shares mapped
//!   once; an approximating surface crosses as its spec and is certified
//!   by the base's offset fit;
//! - each edge crosses as its spec ([`geom_brep::EdgeCurve`]'s map) and
//!   is minted and certified by the base's own edge door
//!   ([`crate::AtRestPolicy::attach_edge`]), its reach read on the
//!   source's value channel ([`geom_brep::TangentFree`]) and its stated
//!   image the source's, mapped;
//! - each chart row crosses as its image and span
//!   ([`geom_brep::RowImage`]) and is certified by the door its kind
//!   names, on the base edge's carrier and the base face's surface.
//!
//! What it is at each scalar: at a dual the value channel, the base
//! certifying every record again; at a scalar that is its own value
//! channel (`f64`, `Interval`) a copy whose every certificate is derived
//! again. Nothing calls it yet but tests: the finish that will gate the
//! copy is the next unit's.
//!
//! A key's arena slot is kept with its version; a free slot is kept
//! free, though the order the arena's free list hands slots out in is
//! not (no reader of a finished body inserts).

use slotmap::{Key, SecondaryMap, SlotMap};

use geom_core::lift::ValueChannel;
use geom_core::scalar_map::{MapScalar, Mapping};
use geom_core::{Band, Tol};

use crate::body::Body;
use crate::entity::{EdgeKey, HalfEdgeKey};
use crate::geometry::{CurveKey, SurfaceKey, SurfaceSlot};
use crate::null::CurveGeom;
use crate::props::AtRestPolicy;

/// **Why a body did not copy out**: a record its base scalar does not
/// certify, or a link the source does not resolve.
#[derive(Clone, Debug)]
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
    /// A record whose links do not resolve: a curve no edge names, an
    /// edge whose ends, faces or curve are missing.
    Unlinked {
        /// What did not resolve.
        what: &'static str,
    },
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
    let band = Band::linear(tol).map_err(|_| CopyOutError::Unlinked {
        what: "the run's band",
    })?;
    let lift = ValueChannel;
    let mut by = Mapping::new(&lift);

    let points = rekeyed(&body.points, |_, p| Ok(MapScalar::map_scalar(p, &mut by)))?;
    let surfaces = rekeyed(&body.surfaces, |key, slot| match slot {
        SurfaceSlot::Pending => Ok(SurfaceSlot::Pending),
        SurfaceSlot::Described(surface) => match MapScalar::map_scalar(surface, &mut by) {
            geom::SurfaceImage::Surface(s) => Ok(SurfaceSlot::Described(s)),
            geom::SurfaceImage::Approx(spec) => approx_earned::<T::Value>(key, spec, tol),
        },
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
    let curves = rekeyed(&body.curves, |key, geom| match geom {
        CurveGeom::NullScaffold(null) => Ok(CurveGeom::NullScaffold(*null)),
        CurveGeom::Certified(curve) => {
            let edge = *edge_of.get(key).ok_or(CopyOutError::Unlinked {
                what: "a curve no edge names",
            })?;
            edge_earned(body, &base, edge, curve, &mut by, band).map(CurveGeom::Certified)
        }
    })?;
    base.curves = curves;

    for (half_edge, row) in &body.pcurves {
        let image = MapScalar::map_scalar(row, &mut by);
        let (carrier, _, _) =
            crate::pcurves::half_edge_carrier(&base, half_edge).map_err(|_| {
                CopyOutError::Unlinked {
                    what: "a row on a half-edge with no certified carrier",
                }
            })?;
        let face = base
            .face_of_half_edge(half_edge)
            .ok_or(CopyOutError::Unlinked {
                what: "a row on a half-edge with no face",
            })?;
        let surface = base
            .proven_face(face)
            .surface()
            .map_err(|_| CopyOutError::Unlinked {
                what: "a row on a pending face",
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
/// channel, its stated image the source's.
fn edge_earned<T>(
    body: &Body<T>,
    base: &Body<T::Value>,
    edge: EdgeKey,
    curve: &geom_brep::EdgeCurve<T>,
    by: &mut Mapping<'_, T, T::Value>,
    band: Band,
) -> Result<geom_brep::EdgeCurve<T::Value>, CopyOutError>
where
    T: AtRestPolicy,
    T::Value: AtRestPolicy,
{
    let unlinked = |what| CopyOutError::Unlinked { what };
    let record = body.edges.get(edge).ok_or(unlinked("an edge"))?;
    let point = |he: HalfEdgeKey| {
        let start = base.half_edges.get(he)?.start;
        base.points.get(base.vertices.get(start)?.point).copied()
    };
    let start = point(record.he_plus).ok_or(unlinked("an edge's start"))?;
    let end = point(record.he_minus).ok_or(unlinked("an edge's end"))?;
    let spec = MapScalar::map_scalar(curve, by);
    let stated = match curve.description() {
        geom_brep::EdgeDescription::OnPair { pair } => {
            body.stated_pair_image(edge, *pair)
                .map(|stated| geom_brep::StatedImage {
                    surface: stated.surface,
                    pcurve: MapScalar::map_scalar(&stated.pcurve, by),
                })
        }
        _ => None,
    };
    let reach = crate::wedge_reach::edge_wedge_reach(body, edge, band)
        .ok_or(unlinked("an edge's reach"))?;
    let read = geom_brep::TangentFree::of(reach.bounds());
    crate::policy_lane::certify_stated(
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
/// base's offset fit.
fn approx_earned<V: AtRestPolicy>(
    surface: SurfaceKey,
    spec: geom::SurfaceSpec<V>,
    tol: Tol,
) -> Result<SurfaceSlot<V>, CopyOutError> {
    use geom_brep::OffsetFitLaneOf;
    let lane = V::offset_fit_lane().ok_or(CopyOutError::ApproxUnfitted { surface })?;
    geom::ApproxSurface::certify(spec, |description, fit, window| {
        lane.remap(description, fit, window, tol)
    })
    .map(|approx| SurfaceSlot::Described(geom::Surface::Approx(std::sync::Arc::new(approx))))
    .map_err(|error| CopyOutError::Approx { surface, error })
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
    let index = |k: K| k.data().as_ffi() & 0xffff_ffff;
    let last = values.last().map_or(0, |(k, _)| index(*k));
    let mut out = SlotMap::with_capacity_and_key(values.len());
    let mut free = Vec::new();
    let mut values = values.into_iter().peekable();
    for slot in 1..=last {
        let mut key = out.insert(filler.clone());
        match values.next_if(|(k, _)| index(*k) == slot) {
            Some((wanted, value)) => {
                while key != wanted {
                    out.remove(key);
                    key = out.insert(filler.clone());
                }
                out[key] = value;
            }
            None => free.push(key),
        }
    }
    for key in free.into_iter().rev() {
        out.remove(key);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::rekeyed;
    use slotmap::SlotMap;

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
        let keys = |m: &SlotMap<_, _>| m.keys().collect::<Vec<_>>();
        assert_eq!(
            keys(&rebuilt),
            keys(&arena),
            "the same keys, versions included"
        );
        assert_eq!(rebuilt[a], 10, "a value mapped");
        assert_eq!(rebuilt[e], 50, "past a freed slot");
        assert!(!rebuilt.contains_key(d), "a freed key stays free");
    }
}
