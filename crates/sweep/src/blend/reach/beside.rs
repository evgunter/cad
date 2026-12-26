//! **A face of another piece against the material a band adds**, read
//! exactly where both are flat: what [`super::face_beside`] asks before it
//! cuts the face into cells.
//!
//! - [`no_deeper`]: a plane face with a straight outline is clipped by the
//!   planes of the reach. What is left lies in the hull of the clip's
//!   corners, so where every corner is within the band's tube, or no corner
//!   is left, the face comes no deeper than the band's zero width: it
//!   touches the material at most, and the reading of the cells the blend
//!   made says so. A face with a window, or a notch, round the material is
//!   read by its edges instead, all of them straight, each clipped so. Where
//!   none comes deeper, the face covers each part of its plane's section of
//!   the material whole or not at all. A part is the section less the tube,
//!   which is convex, so each has a corner of the section, and where every
//!   such corner is out of the solid the face covers none.
//! - [`point_within`]: the other way, a point of the other solid that is
//!   certainly in the material. The places it looks at are only a choice;
//!   each is decided where it is read. Of a flat face with straight edges it
//!   misses none but a sliver: the part of such a face in the material is
//!   bounded by a piece of one of its own edges or by one of the plane's
//!   section of the material, a region bounded by the tube alone being
//!   outside it.

use geom::{Curve3, Frame, Surface};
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

/// The frame of a plane `face`.
fn flat<T: Decide>(body: &Body<T>, face: FaceKey) -> Result<Option<Frame<T::Value>>, BlendError> {
    Ok(match surface_of(body, face)?.projected() {
        Surface::Plane { frame, .. } => Some(frame),
        _ => None,
    })
}

/// **A straight edge as its face's cycle walks it**: entered at `from` and
/// left at `to`, whichever way the edge itself runs. So the `from`s of a
/// cycle's runs are its corners, each once and in order.
#[derive(Clone, Copy)]
struct Run<T: Real> {
    from: Point3<T>,
    to: Point3<T>,
}

impl<T: Real> Run<T> {
    /// The straight edge from `start` to `end`, walked `along` it or against it.
    fn walked([start, end]: [Point3<T>; 2], along: bool) -> Self {
        let (from, to) = if along { (start, end) } else { (end, start) };
        Self { from, to }
    }
}

/// One edge of `face`: its straight run, or the places read along it.
enum Side<T: Real> {
    Straight(Run<T>),
    Bent(Vec<Point3<T>>),
}

/// The edges of each cycle of `face` in the order it walks them, the outer
/// cycle first.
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
                    let half = body.get_half_edge(he);
                    let edge = half.and_then(|h| Some((h.edge, body.get_edge(h.edge)?)));
                    let (edge, along) =
                        edge.map(|(key, e)| (key, e.he_plus == he)).ok_or_else(|| {
                            unresolved(topo::EntityId::HalfEdge(he), "a face's boundary")
                        })?;
                    let (c, t0, t1) = carrier_of(body, edge)?;
                    cycle.push(match c {
                        Curve3::Line(_) => {
                            Side::Straight(Run::walked([t0, t1].map(|t| place(&c, t)), along))
                        }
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

/// The corners of the section of `reach`'s flat `bounds`, each cut in by
/// `set`, by the plane of `frame`, in order: cut from a square that holds the
/// reach's box.
// sole-bounds: selection — `cut`'s own reading, of a square that holds the reach's box
fn section<T: Bounds>(
    frame: &Frame<T>,
    reach: &Stretch<T>,
    bounds: &[&Bound<T>],
    set: T,
) -> Vec<Point3<T>> {
    let middle = reach.lo.mid(reach.hi);
    let half = (reach.hi - reach.lo).norm();
    let n = frame.axis();
    let at = middle - n * (middle - frame.origin()).dot(n);
    let (u, v) = (frame.u_ref() * half, frame.v_ref() * half);
    cut_by_all(
        vec![at + u + v, at - u + v, at - u - v, at + u - v],
        bounds,
        set,
    )
}

/// `polygon` cut by each flat bound of `bounds` ([`cut`]).
// sole-bounds: selection — `cut`'s own reading, bound by bound
fn cut_by_all<T: Bounds>(polygon: Vec<Point3<T>>, bounds: &[&Bound<T>], set: T) -> Vec<Point3<T>> {
    let flat = bounds.iter().filter(|g| matches!(g, Bound::Affine { .. }));
    flat.fold(polygon, |polygon, g| cut(&polygon, g, set))
}

/// Whether a bound's far side is convex: a tube's or a ball's outside.
fn hollow<T: Real>(g: &Bound<T>) -> bool {
    matches!(
        g,
        Bound::Tube { inside: false, .. } | Bound::OutsideBall { .. }
    )
}

/// **Whether `face` of `solid`, another piece, comes no deeper into `reach`
/// than the band's zero width** (module docs). `false` says nothing.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] for a face whose boundary does not read.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
pub(super) fn no_deeper<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    (solid, face): (SolidKey, FaceKey),
    reach: &Stretch<T::Value>,
    (band, tol): (Band, Tol),
) -> Result<bool, BlendError>
where
    T::Value: Bounds,
{
    let Some(frame) = flat(body, face)? else {
        return Ok(false);
    };
    // The runs of each cycle whose edges are all straight.
    let straight = |cycle: Vec<Side<T::Value>>| {
        let runs = cycle.into_iter().map(|side| match side {
            Side::Straight(run) => Some(run),
            Side::Bent(_) => None,
        });
        runs.collect::<Option<Vec<_>>>()
    };
    let cycles: Vec<_> = sides(body, face)?.into_iter().map(straight).collect();
    let Some(outer) = cycles.first().cloned().flatten() else {
        return Ok(false);
    };
    // All that the band may add: its core is only the part that is known to be
    // material whole, and stops short of a corner's patch.
    let bounds: Vec<&Bound<T::Value>> = reach.bounds.iter().map(|(_, b)| b).collect();
    let zero = band.zero_width().at::<T::Value>();
    // Within a convex far side, to the zero width.
    let past = |g: &Bound<T::Value>, x| certified_lo(g.at(x) + zero) >= 0.0;
    let round: Vec<&Bound<T::Value>> = bounds.iter().copied().filter(|g| hollow(g)).collect();
    let hull_is_out = |corners: Vec<Point3<T::Value>>| {
        let left = cut_by_all(corners, &bounds, zero);
        left.is_empty() || round.iter().any(|g| left.iter().all(|&x| past(g, x)))
    };
    let by_edges = || {
        let out = |cycle: &Option<Vec<Run<T::Value>>>| {
            let edges = cycle.as_ref();
            edges.is_some_and(|edges| edges.iter().all(|run| hull_is_out(vec![run.from, run.to])))
        };
        round.len() <= 1
            && cycles.iter().all(out)
            && section(&frame, reach, &bounds, zero).into_iter().all(|x| {
                let out = || {
                    let at = box_corner(middle(x));
                    topo::point_in_solid_of(body, solid, at, band, tol)
                };
                round.iter().any(|g| past(g, x)) || out() == Ok(topo::SolidContainment::Out)
            })
    };
    Ok(mark_outcome(
        NO_DEEPER,
        hull_is_out(outer.iter().map(|run| run.from).collect()) || by_edges(),
    ))
}

/// A place at the middle of `x`'s brackets.
// sole-bounds: selection — the middle of a bracket, which picks a place to read
fn middle<T: Bounds>(x: Point3<T>) -> [f64; 3] {
    let mid = |x: T| bracket_mid((certified_lo(x), certified_hi(x)));
    x.to_array().map(mid)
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
        let disc = pd.powi(2) - dd * (pp - r.powi(2));
        (dd > 0.0 && disc > 0.0 && r > 0.0)
            .then(|| ((-pd - disc.sqrt()) / dd, (-pd + disc.sqrt()) / dd))
            .or_else(|| (dd <= 0.0 && pp < r.powi(2)).then_some((f64::NEG_INFINITY, f64::INFINITY)))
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
    // What a place is looked for in by, over the `escalate` that it is decided
    // at, and less than the section is cut in by, whose edges are then in.
    let set = 1.5 * band.escalate();
    let mut segments = Vec::new();
    let mut places: Vec<[f64; 3]> = Vec::new();
    for side in sides(body, face)?.into_iter().flatten() {
        match side {
            Side::Straight(run) => segments.push((run.from, run.to)),
            Side::Bent(read) => places.extend(read.into_iter().map(middle)),
        }
    }
    if let Some(frame) = flat(body, face)? {
        let core: Vec<&Bound<T::Value>> = reach.core.iter().collect();
        let inner = band.escalate_width().times(geom_core::lit!(2.0)).at();
        let corners = section(&frame, reach, &core, inner);
        let next = corners.iter().cycle().skip(1);
        segments.extend(corners.iter().copied().zip(next.copied()));
    }
    for (a, b) in segments {
        let (from, to) = (middle(a), middle(b));
        for (lo, hi) in runs(&reach.core, a, b, set) {
            places.extend(ALONG.map(|s| {
                let t = lo + (hi - lo) * s;
                core::array::from_fn(|k| from[k] + (to[k] - from[k]) * t)
            }));
        }
    }
    let read = |at| within(body, solid, at, (reach, request), (band, tol));
    Ok(places.into_iter().any(read))
}

/// Whether the place `at` is certainly in the material
/// `reach` adds, and in `solid` as the request leaves it. A place on the
/// solid's boundary has its material beside it, nearer than the place is deep.
fn within<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    solid: SolidKey,
    at: [f64; 3],
    (reach, request): (&Stretch<T::Value>, AmongPieces<'_, T::Value>),
    (band, tol): (Band, Tol),
) -> bool
where
    T::Value: Bounds,
{
    let place: Point3<T::Value> = box_corner(at);
    let deepest = reach.core.iter().map(|g| g.at_strict(place));
    let Some(depth) = deepest.reduce(|m, g| m.max(g)) else {
        return false;
    };
    sure_below(PLACE_WITHIN, depth, band)
        && request.leaves(solid, &(at, at))
        && matches!(
            topo::point_in_solid_of(body, solid, box_corner(at), band, tol),
            Ok(topo::SolidContainment::In | topo::SolidContainment::OnBoundary)
        )
}
