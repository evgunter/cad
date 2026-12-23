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
        for (_, members, _) in body.proven_face(face).boundary_by_loop() {
            for member in members {
                if let BoundaryMember::Edge { edge, .. } = member {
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
        Some(Self::bounded_by(edges?))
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
        Self { edges }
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
    /// carrier, in closed form ([`conic_again`]).
    pub(crate) fn run_across(&self, own: EdgeKey, station: &Station<T>) -> Option<Lever<T>> {
        let edge = self.edges.iter().find(|edge| edge.key == own)?;
        self.run_across_joined(&[own], (&edge.carrier, edge.span), station)
    }

    /// [`Rim::run_across`] at a vertex that the two edges `at` run through
    /// as one, each with its parameter there: neither bounds the face
    /// beside the vertex, and each meets the plane again on its own span.
    /// `None` where the face does not use both an odd number of times.
    pub(crate) fn run_across_through(&self, at: [(EdgeKey, T); 2]) -> Option<Lever<T>> {
        let own = at.map(|(key, _)| key);
        let [a, b] = at.map(|(key, param)| {
            let edge = self.edges.iter().find(|edge| edge.key == key)?;
            let station = Station::on(&edge.carrier, param);
            Some((&edge.carrier, edge.span, station))
        });
        self.run_over(&own, &[a?, b?])
    }

    /// [`Rim::run_across`] of an edge about to be stored on `carrier` over
    /// `span` in place of the edges `own`: none of them bounds the face
    /// beside it, and what it meets again is its own span's. `None` as
    /// there, where the face uses none of `own` an odd number of times.
    pub(crate) fn run_across_joined(
        &self,
        own: &[EdgeKey],
        (carrier, span): (&Curve3<T>, (T, T)),
        station: &Station<T>,
    ) -> Option<Lever<T>> {
        self.edges.iter().find(|edge| own.contains(&edge.key))?;
        self.run_over(own, &[(carrier, span, *station)])
    }

    /// The nearest crossing of the plane across the first of `pieces` at
    /// its station, off the boundary without `own` and off each piece past
    /// its own touch there.
    fn run_over(&self, own: &[EdgeKey], pieces: &[OwnPiece<'_, T>]) -> Option<Lever<T>> {
        let (_, _, station) = pieces.first()?;
        let p = station.point();
        let tau = station.tangent().normalize();
        let level = tau.dot(p - Point3::origin());
        let far = T::from_f64(f64::MAX);
        let nearest = |pieces: &Pieced<T>| {
            let near = pieces.nearest_from(&Site::Point(p));
            let along = pieces.range_along(tau);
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
        let others = self
            .edges
            .iter()
            .filter(|edge| !own.contains(&edge.key))
            .map(|edge| nearest(&edge.pieces))
            .fold(far, T::min);
        let again = |(carrier, span, station): &OwnPiece<'_, T>| match carrier.conic() {
            Some(conic) => conic_again(conic, *span, station),
            None if carrier.kind() == geom::CurveKind::Line => far,
            None => nearest(&carrier.pieces_over(&rest_beside(carrier, *span, station))),
        };
        let run = pieces.iter().map(again).fold(others, T::min);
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

/// A piece of the edge a run is read across: its carrier, its span, and
/// the station of it the run leaves from.
type OwnPiece<'c, T> = (&'c Curve3<T>, (T, T), Station<T>);

/// A crossing at `at`, or none, as far as can be, where the plane stands
/// clear of it by `gap`. One whose gap is not read positive counts whole,
/// so no enclosure of the run spans the two answers.
fn counted<T: Decide>(gap: T, at: T) -> T {
    match gap.structure_bracket() {
        Some((lo, _)) if lo > 0.0 => T::from_f64(f64::MAX),
        _ => at,
    }
}

/// What a range along a direction is padded by, relative to its own
/// size, before a piece is read clear of the plane: well over the
/// rounding of the reading at `f64`, and nothing at a certified scalar.
const ROUNDING: f64 = 1.0 / (1_u64 << 40) as f64;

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
fn conic_again<T: Decide>(conic: &dyn Conic<T>, span: (T, T), station: &Station<T>) -> T {
    let two = T::integer(2);
    let c1 = station.tangent();
    let v = c1.norm();
    let k = -conic.second_derivative_at(station.param()).dot(c1) / v;
    let (a, b) = conic.semi_axes();
    let again = two * v * a * b / (v.powi(2) + k.powi(2));
    // atan2: harmonic — the harmonic's other zero, read once
    let u = two * v.atan2(k);
    let (start, end) = span;
    let t = station.param();
    // Past the edge's end going on, and short of its start coming back.
    let past = (u - (end - t)).min((start - t) + T::tau() - u);
    counted(
        past - T::tau() * T::from_f64(ROUNDING),
        again * (T::one() - T::from_f64(ROUNDING)),
    )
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
fn rest_beside<T: Decide>(
    carrier: &Curve3<T>,
    span: (T, T),
    station: &Station<T>,
) -> Vec<ParamWindow<T>> {
    let (start, end) = span;
    let period = end - start;
    let speed = station.tangent().norm();
    // No wider than the period: a curve that does not bend is all
    // window.
    let window = speed / carrier_speed::accel_hi(carrier).max(speed / period);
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows;
