//! **A face of another piece against the material a band adds**, read
//! exactly where both are flat: what [`super::face_beside`] asks before it
//! cuts the face into cells.
//!
//! - [`no_deeper`]: a plane face with straight edges is clipped by the
//!   planes of the reach. What is left lies in the hull of the clip's
//!   corners, so where every corner is within the band's tube, or no corner
//!   is left, the face comes no deeper than the band's zero width: it
//!   touches the material at most, and the reading of the cells the blend
//!   made says so.
//! - [`point_within`]: the other way, a point of the other solid that is
//!   certainly in the material. The places it looks at are only a choice;
//!   each is decided where it is read. Of a flat face with straight edges it
//!   misses none but a sliver: the part of such a face in the material is
//!   bounded by a piece of one of its own edges or by one of the plane's
//!   section of the material, a region bounded by the tube alone being
//!   outside it.

use geom::{Curve3, Surface};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::k_stats::{TestSite, mark_outcome};
use geom_core::scalar_map::MapScalar;
use geom_core::{Band, Bounds, Decide, Point3, Real, Tol, Vec3, bracket_mid};
use topo::{Body, FaceKey, SolidKey};

use super::{AmongPieces, Bound, Stretch, box_corner, sure_below, surface_of};
use crate::blend::BlendError;
use crate::blend::battery::carrier_of;
use crate::blend::surgery::{unresolved, unwalked};

const NO_DEEPER: TestSite = TestSite::new(
    "blend::reach::no_deeper",
    "whether a flat face of another piece comes no deeper into a band's material than a touch",
);
const PLACE_WITHIN: TestSite = TestSite::new(
    "blend::reach::place_within",
    "whether a place read for another piece is in a band's material",
);

/// One edge of `face`: its straight run, or the places read along it.
enum Side<T: Real> {
    Straight(Point3<T>, Point3<T>),
    Bent(Vec<Point3<T>>),
}

/// The edges of each cycle of `face`, the outer one first.
fn sides<T: Decide>(body: &Body<T>, face: FaceKey) -> Result<Vec<Vec<Side<T::Value>>>, BlendError> {
    let f = body
        .face(face)
        .ok_or_else(|| unresolved(topo::EntityId::Face(face), "a face the band reach reads"))?;
    let place = |c: &Curve3<T>, t: T| c.eval(t).map(Real::without_tangent);
    let mut cycles = Vec::new();
    for (lp, l, role) in f.loops() {
        let mut cycle = Vec::new();
        match l.boundary {
            topo::LoopBoundary::Empty { vertex } => {
                let at = super::point_of(body, vertex)?;
                cycle.push(Side::Bent(vec![at.map(Real::without_tangent)]));
            }
            topo::LoopBoundary::Cycle { first } => {
                let walk = body
                    .loop_cycle(first)
                    .ok_or_else(|| unwalked(topo::EntityId::Loop(lp), "a face's cycle"))?;
                for he in walk {
                    let edge = body
                        .get_half_edge(he)
                        .ok_or_else(|| {
                            unresolved(topo::EntityId::HalfEdge(he), "a face's boundary")
                        })?
                        .edge;
                    let (c, t0, t1) = carrier_of(body, edge)?;
                    cycle.push(match c {
                        Curve3::Line(_) => Side::Straight(place(&c, t0), place(&c, t1)),
                        _ => Side::Bent(
                            (0..super::EDGE_SAMPLES)
                                .map(|i| {
                                    let t =
                                        geom_brep::schedule_param(t0, t1, i, super::EDGE_SAMPLES);
                                    place(&c, t)
                                })
                                .collect(),
                        ),
                    });
                }
            }
        }
        if role.is_outer() {
            cycles.insert(0, cycle);
        } else {
            cycles.push(cycle);
        }
    }
    Ok(cycles)
}

/// The corners of `polygon` cut to `{g ≤ −set}` of an affine `g`, whose hull
/// holds all of the polygon's region there: a corner is dropped only where
/// it is certainly past the plane, and each edge that leaves one so is cut
/// at the plane.
// sole-bounds: selection — which corners are certainly past a plane; one that may be is kept, which
// only widens what is read
fn cut<T: Bounds>(polygon: &[Point3<T>], g: &Bound<T>, set: T) -> Vec<Point3<T>> {
    let past = |x: Point3<T>| g.at(x) + set;
    let mut kept = Vec::with_capacity(polygon.len() + 1);
    for (i, &a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % polygon.len()];
        let (ga, gb) = (past(a), past(b));
        let (out_a, out_b) = (certified_lo(ga) > 0.0, certified_lo(gb) > 0.0);
        if !out_a {
            kept.push(a);
        }
        if out_a != out_b {
            kept.push(a + (b - a) * (ga / (ga - gb)));
        }
    }
    kept
}

/// **Whether `face`, of another piece, comes no deeper into `reach` than the
/// band's zero width** (module docs). `false` says nothing.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] for a face whose boundary does not read.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
pub(super) fn no_deeper<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    reach: &Stretch<T::Value>,
    band: Band,
) -> Result<bool, BlendError>
where
    T::Value: Bounds,
{
    if !matches!(surface_of(body, face)?, Surface::Plane { .. }) {
        return Ok(false);
    }
    let corners: Option<Vec<Point3<T::Value>>> = sides(body, face)?
        .into_iter()
        .next()
        .into_iter()
        .flatten()
        .map(|side| match side {
            Side::Straight(a, _) => Some(a),
            Side::Bent(_) => None,
        })
        .collect();
    let Some(mut corners) = corners.filter(|c| !c.is_empty()) else {
        return Ok(false);
    };
    // The reach's bounds enclose the material, and are it where the core is
    // empty for want of a curved support.
    let bounds: Vec<&Bound<T::Value>> = if reach.core.is_empty() {
        reach.bounds.iter().map(|(_, b)| b).collect()
    } else {
        reach.core.iter().collect()
    };
    let zero = band.zero_width().at::<T::Value>();
    for g in &bounds {
        if matches!(g, Bound::Affine { .. }) {
            corners = cut(&corners, g, zero);
        }
    }
    // Where a bound's far side is convex, a hull whose corners are all on it
    // is on it whole.
    let within = |g: &&Bound<T::Value>| {
        matches!(
            g,
            Bound::Tube { inside: false, .. } | Bound::OutsideBall { .. }
        ) && corners.iter().all(|&x| certified_lo(g.at(x) + zero) >= 0.0)
    };
    Ok(mark_outcome(
        NO_DEEPER,
        corners.is_empty() || bounds.iter().any(within),
    ))
}

/// The parameters of `[0, 1]` along `a → b`, as runs, where every flat or
/// round bound of `core` reads below `−set`, to rounding: a choice of places,
/// and no reading.
// sole-bounds: selection — the middles of brackets, which pick places to read
fn runs<T: Bounds>(core: &[Bound<T>], a: Point3<T>, b: Point3<T>, set: f64) -> Vec<(f64, f64)> {
    let mid = |x: T| bracket_mid((certified_lo(x), certified_hi(x)));
    let mut runs = vec![(0.0_f64, 1.0_f64)];
    // The roots of `|p + t·d| = r`, for the offset `p` of `a` and `d` of
    // `b − a` from an axis or a centre.
    let chord = |p: Vec3<T>, q: Vec3<T>, r: f64| {
        let d = q - p;
        let (dd, pd, pp) = (mid(d.dot(d)), mid(p.dot(d)), mid(p.dot(p)));
        let disc = pd * pd - dd * (pp - r * r);
        (dd > 0.0 && disc > 0.0 && r > 0.0)
            .then(|| ((-pd - disc.sqrt()) / dd, (-pd + disc.sqrt()) / dd))
            .or_else(|| (dd <= 0.0 && pp < r * r).then_some((f64::NEG_INFINITY, f64::INFINITY)))
    };
    let keep = |runs: Vec<(f64, f64)>, (lo, hi): (f64, f64)| -> Vec<(f64, f64)> {
        runs.into_iter()
            .map(|(s, t)| (s.max(lo), t.min(hi)))
            .filter(|(s, t)| s < t)
            .collect()
    };
    for g in core {
        let from = |at: &dyn Fn(Point3<T>) -> Vec3<T>, r: T, inside: bool| {
            let r = mid(r);
            (
                chord(at(a), at(b), if inside { r - set } else { r + set }),
                inside,
            )
        };
        let (round, inside) = match g {
            Bound::Affine { .. } => {
                let (ga, gb) = (mid(g.at(a)) + set, mid(g.at(b)) + set);
                let t = ga / (ga - gb);
                runs = match (ga < 0.0, gb < 0.0) {
                    (true, true) => runs,
                    (true, false) => keep(runs, (0.0, t)),
                    (false, true) => keep(runs, (t, 1.0)),
                    (false, false) => Vec::new(),
                };
                continue;
            }
            Bound::Tube { axis, r, inside } => from(&|x| x - axis.foot(x), *r, *inside),
            Bound::OutsideBall { o, r } => from(&|x| x - *o, *r, false),
            Bound::InsideBall { o, r } => from(&|x| x - *o, *r, true),
            Bound::Sheet { .. } | Bound::Side { .. } => continue,
        };
        runs = match (round, inside) {
            (Some(within), true) => keep(runs, within),
            (None, true) => Vec::new(),
            (None, false) => runs,
            (Some((lo, hi)), false) => {
                let mut parts = keep(runs.clone(), (0.0, lo));
                parts.extend(keep(runs, (hi, 1.0)));
                parts
            }
        };
    }
    runs
}

/// How far along a run each place read of it is. A run of a flat face's edge
/// is in the solid's boundary whole, and one of the plane's section is on one
/// side of the face's boundary whole where no straight edge enters the
/// material, so one place reads either; the others are for a curved edge that
/// crosses it.
// work-bound: unspendable — each place is read until one is within
const ALONG: [f64; 3] = [0.5, 0.25, 0.75];

/// **Whether a point of `solid`, another piece, is certainly in the material
/// of `reach`**, looked for on `face` (module docs). Each place counts only
/// where the request leaves the solid as it is
/// ([`AmongPieces::leaves`]). `false` says nothing.
///
/// # Errors
///
/// As [`no_deeper`].
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
pub(super) fn point_within<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    (solid, face): (SolidKey, FaceKey),
    reach: &Stretch<T::Value>,
    request: AmongPieces<'_, T::Value>,
    (band, tol): (Band, Tol),
) -> Result<bool, BlendError>
where
    T::Value: Bounds,
{
    if reach.core.is_empty() {
        return Ok(false);
    }
    // Twice what a place has to be in by, so that rounding costs none.
    let set = 2.0 * band.escalate();
    let mut segments = Vec::new();
    let mut places: Vec<Point3<T::Value>> = Vec::new();
    for side in sides(body, face)?.into_iter().flatten() {
        match side {
            Side::Straight(a, b) => segments.push((a, b)),
            Side::Bent(read) => places.extend(read),
        }
    }
    if let Surface::Plane { frame, .. } = surface_of(body, face)?.projected() {
        // The plane's section of the core's flat bounds, cut from a square
        // that holds the reach's box.
        let middle = reach.lo.mid(reach.hi);
        let half = (reach.hi - reach.lo).norm();
        let n = frame.axis();
        let at = middle - n * (middle - frame.origin()).dot(n);
        let (u, v) = (frame.u_ref() * half, frame.v_ref() * half);
        let mut section = vec![at + u + v, at - u + v, at - u - v, at + u - v];
        let inner = band.escalate_width().times(geom_core::lit!(2.0)).at();
        for g in reach
            .core
            .iter()
            .filter(|g| matches!(g, Bound::Affine { .. }))
        {
            section = cut(&section, g, inner);
        }
        let next = section.iter().cycle().skip(1);
        segments.extend(section.iter().copied().zip(next.copied()));
    }
    for (a, b) in segments {
        for (lo, hi) in runs(&reach.core, a, b, set) {
            places.extend(ALONG.map(|s| a + (b - a) * T::Value::from_f64(lo + (hi - lo) * s)));
        }
    }
    for place in places {
        if within(body, solid, place, (reach, request), (band, tol)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the place at the middle of `near` is certainly in the material
/// `reach` adds, and in `solid` as the request leaves it. A place on the
/// solid's boundary has its material beside it, nearer than the place is deep.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
pub(super) fn within<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    solid: SolidKey,
    near: Point3<T::Value>,
    (reach, request): (&Stretch<T::Value>, AmongPieces<'_, T::Value>),
    (band, tol): (Band, Tol),
) -> bool
where
    T::Value: Bounds,
{
    let at = near
        .to_array()
        .map(|x| bracket_mid((certified_lo(x), certified_hi(x))));
    let place: Point3<T::Value> = box_corner(at);
    let deepest = reach.core.iter().map(|g| g.at_strict(place));
    let Some(depth) = deepest.reduce(|m, g| m.max(g)) else {
        return false;
    };
    sure_below(PLACE_WITHIN, depth, band)
        && request.leaves(solid, &(at, at))
        && request.keeps(reach.chain, place)
        && matches!(
            topo::point_in_solid_of(body, solid, box_corner(at), band, tol),
            Ok(topo::SolidContainment::In | topo::SolidContainment::OnBoundary)
        )
}
