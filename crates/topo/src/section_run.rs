//! **How far a face runs straight across one of its own edges**, from
//! below: the run an edge's class is read over at a station
//! ([`geom_brep::ReadAcross::run_at`]) where the face's farthest point
//! from the edge's whole carrier says nothing (a disc on its rim, a face
//! whose whole boundary is one closed curve) or only the edge's far
//! neighbourhood (a sliver between two arcs, near its tip).
//!
//! # The bound
//!
//! At a station `p` of the edge, with unit tangent `τ`, let `N` be the
//! plane through `p` square to `τ` and `h(x) = (x − p)·τ`. **Unless the
//! face's boundary meets `N` within `d` of `p` at a point other than `p`
//! itself, the face's section by `N` leaves `p` and gets `d` away from
//! it.**
//!
//! Take the edge as one the face lies on one side of (used once, or an
//! odd number of times). `h` is strictly monotone on the edge over a
//! window about `p` ([`Rim::run_across`]), so for almost every level `δ`
//! near zero the edge meets `h = δ` once in the window, and the face's
//! part of that level is a compact curve whose ends are the boundary's
//! crossings of it. The piece that starts at the edge's crossing in the
//! window ends at another crossing, one that is not in the window. As
//! `δ → 0` those pieces close on a connected part of the face's section
//! by `N` that holds `p` and a boundary point of `N` outside the window.
//! So the section reaches at least as far from `p` as the nearest such
//! point, whichever way it leaves, and whether or not `N` is tangent to
//! the boundary somewhere or passes a cone's apex.
//!
//! The nearest is taken over the whole boundary, on both sides of the
//! edge, so the face's material side is not asked for: a crossing on the
//! other side only makes the run shorter. The cost is a run short of the
//! truth where the boundary crosses `N` near `p` on a side the section
//! does not go (the far rim of a small hole, read from the hole's edge);
//! there the face's farthest point from the carrier serves, and a reader
//! takes the greater of the two.
//!
//! **An edge the face uses an even number of times** (a seam, a strut)
//! has the face on both sides and bounds nothing there: it is left out
//! of the boundary, and no run across it is read.
//!
//! The run is a straight distance, no longer than the section to that
//! point, which is the distance `s` a parting is read over
//! ([`geom_brep`]'s parting meter), so it is a run from below.
//!
//! No verdict is taken: a piece of boundary counts unless its cover's
//! range of `h` is read clear of zero, so an undecided piece counts, and
//! counting one more only shortens the run.

use geom::cover::{ParamWindow, Pieced, Site};
use geom::{Conic, Curve3, carrier_speed};
use geom_brep::Station;
use geom_core::{Decide, Lever, Point3};

use crate::Body;
use crate::entity::{EdgeKey, FaceKey};
use crate::live::BoundaryMember;

/// How many doublings of the window beside the station the edge's own
/// remainder is cut at before the rest of it is cut evenly
/// ([`Rim::run_across`]).
const OWN_DOUBLINGS: u32 = 12;

/// How many pieces each doubling is cut in.
const OWN_CUTS: u32 = 4;

/// How many pieces the rest is cut in.
const OWN_REST: u32 = 32;

/// **A face's boundary in pieces**: each edge it uses an odd number of
/// times, over its span.
pub(crate) struct Rim<T: Decide> {
    edges: Vec<RimEdge<T>>,
    /// PROBE: the face's surface and sense, and the edges it walks along
    /// their carriers.
    face: Option<(geom::Surface<T>, geom_brep::FaceSense)>,
    along: std::collections::BTreeMap<EdgeKey, bool>,
}

struct RimEdge<T: Decide> {
    key: EdgeKey,
    carrier: Curve3<T>,
    span: (T, T),
    pieces: Pieced<T>,
}

impl<T: Decide> Rim<T> {
    /// `face`'s boundary; `None` where an edge of it carries no certified
    /// curve, since a boundary not known whole bounds no run.
    pub(crate) fn of(body: &Body<T>, face: FaceKey) -> Option<Self> {
        let mut used = std::collections::BTreeMap::new();
        let mut ways = std::collections::BTreeMap::new();
        for (_, members, _) in body.proven_face(face).boundary_by_loop() {
            for member in members {
                if let BoundaryMember::Edge { he, edge, .. } = member {
                    let plus = body.get_edge(edge.key()).is_some_and(|e| e.he_plus == he);
                    ways.insert(edge.key(), plus);
                    used.entry(edge.key()).or_insert((edge, 0_usize)).1 += 1;
                }
            }
        }
        let edges: Option<Vec<_>> = used
            .into_iter()
            .filter(|(_, (_, uses))| uses % 2 == 1)
            .map(|(key, (edge, _))| {
                let curve = edge.certified()?;
                Some((key, curve.carrier().clone(), curve.params()))
            })
            .collect();
        let mut rim = Self::bounded_by(edges?);
        rim.along = ways;
        rim.face = body
            .proven_face(face)
            .surface()
            .ok()
            .zip(body.get_face(face))
            .map(|(surface, f)| (surface.clone(), f.sense));
        Some(rim)
    }

    /// The boundary of `edges`, each its key, its carrier and its span,
    /// used once.
    fn bounded_by(edges: Vec<(EdgeKey, Curve3<T>, (T, T))>) -> Self {
        let edges = edges
            .into_iter()
            .map(|(key, carrier, span)| {
                let (_, pieces) = geom_brep::span_pieced(&carrier, span);
                RimEdge {
                    key,
                    carrier,
                    span,
                    pieces,
                }
            })
            .collect();
        Self {
            edges,
            face: None,
            along: std::collections::BTreeMap::new(),
        }
    }

    /// PROBE: each edge's ends, and the range along `along` it covers.
    pub(crate) fn marks(&self, along: geom_core::Vec3<T>) -> Vec<Result<Point3<T>, T>> {
        let mut marks = Vec::new();
        for edge in &self.edges {
            marks.push(Ok(edge.carrier.eval(edge.span.0)));
            marks.push(Ok(edge.carrier.eval(edge.span.1)));
            if edge.carrier.kind() != geom::CurveKind::Line {
                let ranges = edge.pieces.range_along(along);
                let ranges = ranges.into_iter().flatten();
                if let Some((lo, hi)) = ranges.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))) {
                    marks.push(Err(lo));
                    marks.push(Err(hi));
                }
            }
        }
        marks
    }

    /// **How far the face runs from `station` of its edge `own` straight
    /// across it**, from below (module docs). `None` where the face does not
    /// use `own` an odd number of times or the reading is poisoned.
    ///
    /// **The edge's own touch at the station is left out by argument.**
    /// With `c` the edge's curve, `c(t₀) = p`, `v = |c′(t₀)|` and `M` no
    /// less than `|c″|` anywhere ([`carrier_speed::accel_hi`]),
    /// `h(c(t₀ ± u)) ≥ ±(v·u − ½M·u²)` on that side, which is positive
    /// and rising for `0 < u ≤ v/M`. So over the window `u ≤ v/M` the
    /// edge meets `N` at `p` alone, `h` monotone. A line has `M = 0` and
    /// is its window whole. A spline with a crease bounds no `M`: its
    /// window is empty, and the edge's own piece at the station reads a
    /// run of zero. A conic meets the plane once more on its whole
    /// carrier, in closed form ([`RimEdge::conic_again`]).
    pub(crate) fn run_across(&self, own: EdgeKey, station: &Station<T>) -> Option<Lever<T>> {
        let p = station.point();
        let tau = station.tangent().normalize();
        let level = tau.dot(p - Point3::origin());
        let far = T::from_f64(f64::MAX);
        let own_way = self.along.get(&own).copied();
        let inward = self
            .face
            .as_ref()
            .zip(own_way)
            .and_then(|((s, sense), way)| {
                if s.spline_chart().is_some() {
                    return None;
                }
                let n = geom_brep::implicit_gradient(s, p).normalize();
                let n = if *sense == geom_brep::FaceSense::ALONG {
                    n
                } else {
                    -n
                };
                let m = n.cross(if way { tau } else { -tau });
                let round = match s {
                    geom::Surface::Plane { .. } => far,
                    _ => geom_brep::curvature_lever_arm(s, p).length() * T::from_f64(0.25),
                };
                Some((m, round))
            });
        let nearest = |pieces: &Pieced<T>| {
            let near = pieces.nearest_from(&Site::Point(p));
            let along = pieces.range_along(tau);
            let near: Vec<_> = match &inward {
                None => near,
                Some((m, round)) => {
                    let base = m.dot(p - Point3::origin());
                    let front = pieces.range_along(*m);
                    near.into_iter()
                        .zip(front)
                        .map(|(near, front)| match (near, front) {
                            (Some(near), Some((lo, hi))) => {
                                let pad =
                                    (lo.abs() + hi.abs() + base.abs()) * T::from_f64(ROUNDING);
                                // Wholly behind the edge.
                                Some(match (hi - base - pad).structure_bracket() {
                                    Some((_, most)) if most <= 0.0 => near.max(*round),
                                    _ => near,
                                })
                            }
                            (near, _) => near,
                        })
                        .collect()
                }
            };
            near.into_iter()
                .zip(along)
                .map(|(near, along)| match (near, along) {
                    (Some(near), Some((lo, hi))) => {
                        // Off the plane by more than the readings' own
                        // rounding: counted otherwise.
                        let pad = (lo.abs() + hi.abs() + level.abs()) * T::from_f64(ROUNDING);
                        counted((lo - level).max(level - hi) - pad, near)
                    }
                    // A piece nothing covers may be anywhere.
                    _ => T::zero(),
                })
                .fold(far, T::min)
        };
        let own = self.edges.iter().find(|edge| edge.key == own)?;
        let others = self
            .edges
            .iter()
            .filter(|edge| edge.key != own.key)
            .map(|edge| match (own.carrier.conic(), edge.carrier.conic()) {
                // On the edge's own conic, which meets the plane at the
                // station and at one point more.
                (Some(conic), Some(other)) if one_conic(conic, other) => {
                    RimEdge::conic_meeting(conic, station).0
                }
                _ => nearest(&edge.pieces),
            })
            .fold(far, T::min);
        let again = match own.carrier.conic() {
            Some(conic) => own.conic_again(conic, station),
            None if own.carrier.kind() == geom::CurveKind::Line => far,
            None => {
                let rest = own.rest_beside(station);
                let pieces = own.carrier.pieces_over(&rest);
                if std::env::var_os("METER_DEBUG").is_some() {
                    let near = pieces.nearest_from(&Site::Point(p));
                    let along = pieces.range_along(tau);
                    for ((w, n), a) in rest.iter().zip(near).zip(along) {
                        let n = n.map(|n| n.structure_bracket());
                        if !matches!(n, Some(Some((lo, _))) if lo > 1e-6) {
                            eprintln!("    piece {w:?} near {n:?} along {a:?} level {level:?}");
                        }
                    }
                }
                nearest(&pieces)
            }
        };
        let run = others.min(again);
        if std::env::var_os("METER_DEBUG").is_some() {
            eprintln!(
                "  others {:?} again {:?} accel {:?} tau {:?}",
                others.structure_bracket(),
                again.structure_bracket(),
                carrier_speed::accel_hi(&own.carrier).structure_bracket(),
                tau.x.structure_bracket()
            );
        }
        // The boundary meets the plane again wherever the edge leaves it
        // once, so a run no crossing ends is a reading that missed one.
        let run = if run
            .structure_bracket()
            .is_some_and(|(_, hi)| hi >= f64::MAX)
        {
            T::zero()
        } else {
            run
        };
        (!run.is_poison()).then(|| geom_brep::face_run_lever(run))
    }
}

/// A crossing at `at`, or none, as far as can be, where the plane stands
/// clear of it by `gap`. One whose gap is not read positive counts whole,
/// so no enclosure of the run spans the two answers.
fn counted<T: Decide>(gap: T, at: T) -> T {
    match gap.structure_bracket() {
        Some((lo, _)) if lo > 0.0 => T::from_f64(f64::MAX),
        _ => at,
    }
}

/// Whether two conics are stored as one, each number the same expression:
/// two arcs of one circle drawn over a box, whose pieces, each a box of its
/// own, cannot be told apart near where the arcs meet. No answer at a
/// scalar that carries no expression, where pieces are read.
fn one_conic<T: Decide>(a: &dyn Conic<T>, b: &dyn Conic<T>) -> bool {
    a.same_content_by(b, &|x, y| {
        (x - y)
            .expression()
            .and_then(geom_core::Expression::proves_zero)
            .is_some()
    })
}

/// What a range along a direction is padded by, relative to its own
/// size, before a piece is read clear of the plane: well over the
/// rounding of the reading at `f64`, and nothing at a certified scalar.
const ROUNDING: f64 = 1.0 / (1_u64 << 40) as f64;

impl<T: Decide> RimEdge<T> {
    /// **Where a conic edge meets the plane across it again**: how far
    /// from the station, or as far as can be where the edge ends before it.
    ///
    /// With `r = c(t₀) − C = −c″` off the centre and `c′` the derivative,
    /// `h(c(t₀ + u)) = v·sin u − k·(1 − cos u)`, `v = |c′|`, `k = r·τ`: a
    /// sinusoid with one more zero, at `tan(u/2) = v/k`. There
    /// `c − p = 2v(k·c′ − v·r)/(v² + k²)`, square to `τ`, of length
    /// `2v²·|r × τ|/(v² + k²) = 2v·ab/(v² + k²)` on semi-axes `a` and `b`,
    /// whose product is the constant `|r × c′|`. A crossing a rounding
    /// past the edge's end counts as the edge's.
    fn conic_again(&self, conic: &dyn Conic<T>, station: &Station<T>) -> T {
        let (again, u) = Self::conic_meeting(conic, station);
        let (start, end) = self.span;
        let t = station.param();
        // Past the edge's end going on, and short of its start coming back.
        let past = (u - (end - t)).min((start - t) + T::tau() - u);
        counted(past - T::tau() * T::from_f64(ROUNDING), again)
    }

    /// The conic's other meeting with the plane across it at `station`
    /// ([`Self::conic_again`]): how far off, and the parameter gone round
    /// to it.
    fn conic_meeting(conic: &dyn Conic<T>, station: &Station<T>) -> (T, T) {
        let two = T::integer(2);
        let t = station.param();
        let c1 = station.tangent();
        let v = c1.norm();
        let k = -conic.second_derivative_at(t).dot(c1) / v;
        let (a, b) = conic.semi_axes();
        let again = two * v * a * b / (v.powi(2) + k.powi(2));
        // atan2: harmonic — the harmonic's other zero, read once
        let u = two * v.atan2(k);
        (again * (T::one() - T::from_f64(ROUNDING)), u)
    }

    /// The edge's own parameters past the window about `station` in which
    /// it crosses the plane there alone ([`Rim::run_across`]), in pieces:
    /// cut at doublings of the window, so a piece near the station is as
    /// short as it is near, then evenly.
    ///
    /// Nearness is counted both ways round the span, so the far end of a
    /// closed edge, which comes back to the station, is cut as finely as
    /// the near one. Past the span's ends the window says nothing, since
    /// the two may meet at a corner: what of it wraps round is among the
    /// pieces.
    fn rest_beside(&self, station: &Station<T>) -> Vec<ParamWindow<T>> {
        let (start, end) = self.span;
        let period = end - start;
        let speed = station.tangent().norm();
        // No wider than the period: a curve that does not bend is all
        // window.
        let window = speed / carrier_speed::accel_hi(&self.carrier).max(speed / period);
        let half = period / T::integer(2);
        let mut pieces = Vec::new();
        for back in [false, true] {
            // The offsets `[near, far]` off the station, on this side, a
            // turn of the period either way, as far as they are the edge's.
            let mut push = |near: T, far: T, wrapped: &[i64]| {
                for &turns in wrapped {
                    let at = |u: T| {
                        let u = if back { -u } else { u };
                        (station.param() + u + period * T::integer(turns))
                            .max(start)
                            .min(end)
                    };
                    let (lo, hi) = if back {
                        (at(far), at(near))
                    } else {
                        (at(near), at(far))
                    };
                    // Offsets past the edge's end are none of it.
                    if !matches!(
                        (lo.structure_bracket(), hi.structure_bracket()),
                        (Some((lo, _)), Some((_, hi))) if lo >= hi
                    ) {
                        pieces.push(ParamWindow::new(lo, hi));
                    }
                }
            };
            push(T::zero(), window.min(half), &[-1, 1]);
            let mut near = window;
            for _ in 0..OWN_DOUBLINGS {
                let step = near / T::integer(i64::from(OWN_CUTS));
                for k in 0..OWN_CUTS {
                    let from = near + step * T::integer(i64::from(k));
                    push(from.min(half), (from + step).min(half), &[-1, 0, 1]);
                }
                near = near * T::integer(2);
            }
            let from = near.min(half);
            let step = (half - from) / T::integer(i64::from(OWN_REST));
            for k in 0..OWN_REST {
                push(
                    from + step * T::integer(i64::from(k)),
                    from + step * T::integer(i64::from(k + 1)),
                    &[-1, 0, 1],
                );
            }
        }
        pieces
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows;
