//! **Where an edge may touch a curved carrier, read against the face.**
//!
//! The crossing layer's root doors answer a span whose meetings with a
//! carrier they cannot certify — a tangency, whose roots coincide within
//! the band, or a count the door cannot settle — as uncertain. That is a
//! statement about the CARRIER. Whether the span meets the FACE is a
//! second question, and [`off_face`] answers it where it can: the span's
//! meetings with the carrier are localized into a few small balls, and a
//! ball whose centre is placed `Out` of the face, with no vertex or edge
//! of the face reaching it, holds no point of the face.
//!
//! # Localizing
//!
//! The span is bisected. A piece reaches at most `ℓ` metres along the
//! curve from its middle point `m`, and it meets the carrier nowhere when
//! a lower bound on `|dist|` over it decides positive. Two bounds are
//! taken, the larger deciding: `|dist(m)| − ℓ`, since the distance is
//! 1-Lipschitz; and, where the piece keeps clear of the carrier's medial
//! axis, the second-order `|dist(m)| − ℓ·|g| − ℓ²·H/2`, `g` the
//! distance's derivative along the curve at `m` and `H` a bound on its
//! second: `1/(ρ − |dist(m)| − ℓ)` for the carrier's level sets (ρ
//! below), plus the curve's own curvature
//! ([`geom::carrier_speed::curvature_hi`]). `ℓ` is metered at the curve's
//! speed bound ([`geom::carrier_speed::speed_range`]) on every kind. The
//! second bound needs the curve `C¹` across the piece, and a curvature
//! bound is finite only where it is: a spline with a crease, or whose
//! speed floor certifies nothing, bounds none, and the first bound
//! decides alone (at `Interval`, a bound unbounded above leaves the
//! second bound unbounded below, which the larger-of drops). Near a tangency the first
//! clears nothing finer than the band, the second clears pieces in
//! proportion to their distance from the touch. A piece neither bound
//! clears is also settled where its own ball (below) is certified off the
//! face, so a stretch beside the carrier that runs off the face is read
//! at its own scale rather than cut to the floor. The pieces that do not
//! clear, bisected down to [`geom_core::bisect::tangency_floor`] of ρ, run
//! together into clusters. A cluster reaching `ℓ` about `m` meets the
//! carrier, if at all, within `ℓ + |dist(m)|` of `m`'s foot on the
//! carrier, and that radius, widened by `escalate`, is its ball's.
//!
//! # An end on the face's boundary
//!
//! A span ending on the face's boundary may run within the band of the
//! carrier from that end, tangent to it to any order, and no ball about a
//! piece holding the end is off the face: the end lies on the face's
//! edge. Where the end `p` is on the carrier, and within the reach
//! `R = √(parting·escalate)` about it the face's boundary is one curve
//! (one edge, or edges whose tangent lines at the end's foot agree within
//! the band, as a rim split at the end), a line or a circle, the end is
//! an **exit**: the foot `b` of `p` on that curve, its unit tangent, and
//! the unit `w` across it in the carrier's tangent plane, signed into the
//! face by placing the carrier half `R` across on either side (`In` one
//! way, `Out` the other). Within `R`, with `R·κ ≤ ¼` (`κ` the curve's
//! curvature and the carrier's, `1/ρ`), every point `z` of the face has
//! `(z − b)·w ≥ −κ·|z − b|²`, so a piece about `m` reaching `ℓ`, with
//! `r = |m − b| + ℓ`, is off the face where
//! `(m − b)·w + ℓ + κ·(r² + escalate·r)` is proved negative
//! (`bool_touch_exit_side`; the last term the foot of a point an
//! `escalate` off the carrier), the slack between several edges' lines
//! added. That inequality is the geometry's, which no band governs, so a
//! piece a few `escalate` from the end, which no ball clears, is read
//! there. A piece within `R` of an exit is bisected past the floor until
//! its side is proved or its chord is within the band, and the piece
//! holding the end with its chord within the band (`2ℓ`,
//! `bool_touch_end_chord`) is the end's meeting, which the caller reads
//! by its vertex, as the span's own placement reads a meeting at an end
//! ([`geom_brep::curve_pair::Span::place_param`]). A span leaving the
//! face across its edge so settles every piece; one entering it, or
//! running along the edge, keeps a cluster beside the end.
//!
//! # Reading a ball against the face
//!
//! ρ is the carrier's reach — the distance from it to its medial axis:
//! a sphere's or a cylinder's radius, a ring torus's `min(r, R − r)`,
//! and no bound on a plane. A ball about a point of the carrier with
//! radius below ρ meets the carrier in one disc. With no vertex or edge of the face inside the
//! ball, the face holds all of that disc or none of it, and the foot,
//! placed `Out` of the face by its door
//! ([`crate::contain::curved_face_placement`]), says none. Every edge is
//! decided clear by a lower bound on its distance from the foot
//! ([`edge_clear_of_ball`]).
//!
//! On a plane the level sets are flat, so the second bound charges the
//! curve's curvature alone, and the walk stops at the floor the curve's
//! own bend sets.
//!
//! A carrier with no closed-form distance and foot (a cone, a spline)
//! localizes nothing, and the door stays.

use geom_core::k_stats::prove;
use geom_core::{Band, Bounds, Decide, Margin, Point3, Sign, SupSpeed, Vec3};

use super::BooleanError;
use super::face_reading::{MedialDistance, ball_off_face, distance, reach};
use crate::body::Body;
use crate::boxes;
use crate::contain::{CurvedPlacement, FaceContainment};
use crate::entity::{EdgeKey, FaceKey};
use crate::live::BoundaryMember;
use crate::validate::decide;
use geom_core::bisect::Step;
use geom_core::ladder::{Answering, Climb, Rung, climb};

/// The most clusters a span may localize into: the most meetings a span
/// of a line or a conic has with these carriers. A conic against a
/// torus is degree 8 in the conic's half-angle tangent, and every other
/// such pair (a line against a torus, any of them against a quadric) is
/// at most 4. A spiric or spline span meeting the carrier more often
/// than that is not localized.
const CLUSTER_BUDGET: usize = 8;

/// **Whether every meeting of the span `carrier(t0..t1)` with
/// `surface` is certified off `face`** (module docs), save one within the
/// band of an end the span leaves the face from across its boundary,
/// which is the end's. `false` keeps the caller's door.
///
/// # Errors
///
/// The placement's escalation, a stale face, and an edge of the face
/// with no certified carrier.
pub(super) fn off_face<T: Decide + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<bool, BooleanError> {
    let Some(rho) = reach(surface) else {
        return Ok(false);
    };
    let speed = geom::carrier_speed::speed_range(carrier).1;
    let bend = geom::carrier_speed::curvature_hi(carrier);
    let parting = parting(rho, bend);
    let half = T::from_f64(0.5);
    let escalate = T::from_f64(band.escalate());
    // The exit's reach about an end (module docs), and the face's edges
    // within it of `p`: `None` where an isolated vertex is.
    let exit_reach = (parting * escalate).sqrt();
    let near = |p: Point3<T>| -> Result<Option<Vec<EdgeKey>>, BooleanError> {
        let mut near = Vec::new();
        for member in y.proven_face(face).boundary() {
            match member {
                BoundaryMember::Isolated { point, .. } => {
                    if !gap_clears((point - p).norm(), exit_reach, band) {
                        return Ok(None);
                    }
                }
                BoundaryMember::Edge { edge, .. } => {
                    if !edge_clear_of_ball(y, edge.key(), p, exit_reach, band)? {
                        near.push(edge.key());
                    }
                }
            }
        }
        Ok(Some(near))
    };
    let [start, stop] = [t0, t1].map(|t| {
        let p = carrier.eval(t);
        match near(p)? {
            Some(edges) => exit(y, face, surface, (p, &edges), (rho, exit_reach), band),
            None => Ok(None),
        }
    });
    let exits = [start?, stop?];
    // A piece's ball: about its middle's foot on the carrier, holding
    // every meeting of the piece within the band (module docs).
    let ball = |(a, b): (T, T)| {
        let (dist, foot, _) = distance(surface, carrier.eval((a + b) * half))?;
        Some((
            foot,
            geom_core::bisect::reach(speed, (a, b)) + dist.abs() + escalate,
        ))
    };
    // A piece certified off the face as it is read: its ball, or its side
    // of the edge an exit is read across. A refusal in band is no
    // verdict, and leaves the piece to be read finer; a fault stops.
    let off = |(a, b): (T, T)| -> Result<bool, BooleanError> {
        let m = carrier.eval((a + b) * half);
        let ell = geom_core::bisect::reach(speed, (a, b));
        if exits.iter().flatten().any(|e| e.clears(m, ell, escalate)) {
            return Ok(true);
        }
        let Some((foot, radius)) = ball((a, b)) else {
            return Ok(false);
        };
        match ball_off_face(y, face, foot, radius, rho, band) {
            Ok(off) => Ok(off),
            Err(e) if e.refusal().is_ok() => Ok(false),
            Err(e) => Err(e),
        }
    };
    let walk = Walk {
        carrier,
        surface,
        speed,
        bend,
        rho,
        floor: geom_core::bisect::tangency_floor(parting, band.escalate()).hi(),
        exits: &exits,
        band,
    };
    let Some(clusters) = walk.clusters((t0, t1), off)? else {
        return Ok(false);
    };
    // Every cluster off the face, an identity: any cluster not certified
    // off answers `false`, whatever an earlier cluster read ([`climb`],
    // [`Answering::Any`]). A cluster in band is kept by its standing
    // ([`BooleanError::refusal`]), refusing only where every other is off.
    let not_off = climb(Answering::Any, clusters, |(a, b)| {
        let Some((foot, radius)) = ball((a, b)) else {
            return Rung::Answers(Ok(()));
        };
        Rung::holds(
            ball_off_face(y, face, foot, radius, rho, band).map(|off| !off),
            (),
            BooleanError::refusal,
        )
    });
    match not_off {
        Climb::Answered { answer, .. } => answer.map(|()| false),
        Climb::Passed => Ok(true),
        Climb::Undecided(e) => Err(e),
    }
}

/// The radius the carrier's level sets part from a tangent curve over
/// (module docs): its reach, or on a plane the curve's own radius of
/// curvature. A bend with no finite bound sets no floor, and the walk
/// runs to its budget.
fn parting<T: Decide>(rho: MedialDistance<T>, bend: T) -> T {
    match rho {
        MedialDistance::Bounded(rho) => rho,
        MedialDistance::Unbounded if geom_core::is_finite_length(bend) => T::one() / bend,
        MedialDistance::Unbounded => T::zero(),
    }
}

/// **A span's end on one edge of the face, and the face's side of that
/// edge there** (module docs, "An end on the face's boundary"): the end's
/// foot on the edge's carrier, the unit direction across the edge into
/// the face, in the carrier's tangent plane there, the summed curvature
/// of the edge and the carrier, and the reach about the end within which
/// the edge is the face's only boundary.
#[derive(Clone, Copy)]
struct Exit<T: geom_core::Real> {
    base: Point3<T>,
    inward: Vec3<T>,
    curl: T,
    slack: T,
    reach: T,
}

impl<T: Decide> Exit<T> {
    /// Whether the piece about `m`, reaching `ell` along the curve from
    /// it, is proved on the far side of the edge from the face, by more
    /// than the face's second-order turn away from its tangent plane over
    /// the piece's reach (and that of a foot an `escalate` off the
    /// curve), within the exit's reach (`bool_touch_exit_side`).
    fn clears(&self, m: Point3<T>, ell: T, escalate: T) -> bool {
        let r = (m - self.base).norm() + ell;
        let side = (m - self.base).dot(self.inward)
            + ell
            + self.slack
            + self.curl * (r.powi(2) + escalate * r);
        self.holds(m, ell)
            && matches!(
                prove("bool_touch_exit_side", Margin::sign_of(side)),
                Ok(Sign::Negative)
            )
    }

    /// Whether `m` is proved past the edge from the face
    /// (`bool_touch_exit_beyond`).
    fn beyond(&self, m: Point3<T>) -> bool {
        matches!(
            prove(
                "bool_touch_exit_beyond",
                Margin::sign_of((m - self.base).dot(self.inward))
            ),
            Ok(Sign::Negative)
        )
    }

    /// Whether the piece about `m`, reaching `ell` from it, lies within
    /// the exit's reach (`bool_touch_exit_within`).
    fn holds(&self, m: Point3<T>, ell: T) -> bool {
        let r = (m - self.base).norm() + ell;
        matches!(
            prove("bool_touch_exit_within", Margin::sign_of(self.reach - r)),
            Ok(Sign::Positive)
        )
    }
}

/// **The exit at the span's end `p`** (module docs, "An end on the face's
/// boundary"), given the face's edges `near` within the `reach` about
/// it: `None` where `p` is not on the carrier, where no edge is near, or
/// the near edges have no common foot or a carrier neither a line nor a
/// circle, where the reach is not within a quarter of the
/// radius the edge and carrier turn over, or where the face's two sides
/// of the edge do not place `In` and `Out`.
///
/// # Errors
///
/// An edge of the face with no certified carrier.
fn exit<T: Decide>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    (p, near): (Point3<T>, &[EdgeKey]),
    (rho, reach): (MedialDistance<T>, T),
    band: Band,
) -> Result<Option<Exit<T>>, BooleanError> {
    let Some((dist, _, normal)) = distance(surface, p) else {
        return Ok(None);
    };
    if !matches!(
        decide("bool_touch_exit_on_carrier", Margin::of(dist), band),
        Ok(Sign::Zero)
    ) {
        return Ok(None);
    }
    // Every near edge's tangent line at the end's foot: the boundary near
    // the end is one curve through it where they agree (two arcs of a
    // rim split at the end), its curvature the largest, and the slack
    // between their lines charged to the side.
    let mut lines = Vec::with_capacity(near.len());
    for &edge in near {
        let curve = super::reduce::certified(y.proven_edge(edge))?;
        let Some(line) = tangent_line(curve.carrier(), p, band) else {
            return Ok(None);
        };
        lines.push(line);
    }
    let Some(&(base, along, mut bent)) = lines.first() else {
        return Ok(None);
    };
    let mut slack = T::zero();
    for &(b, d, k) in &lines[1..] {
        let apart = (b - base).norm();
        if !matches!(
            decide("bool_touch_exit_one_edge", Margin::of(apart), band),
            Ok(Sign::Zero)
        ) {
            return Ok(None);
        }
        slack = slack.max(apart + d.cross(along).norm() * reach);
        bent = bent.max(k);
    }
    let across = normal.cross(along).normalize();
    let curl = bent
        + match rho {
            MedialDistance::Bounded(rho) => T::one() / rho,
            MedialDistance::Unbounded => T::zero(),
        };
    if !matches!(
        prove(
            "bool_touch_exit_turn",
            Margin::sign_of(T::from_f64(0.25) - reach * curl)
        ),
        Ok(Sign::Positive)
    ) {
        return Ok(None);
    }
    // The face's side of the edge, placed half the reach across it on
    // either side, where the edge is the only boundary near.
    let side = |dir: Vec3<T>| {
        let (_, q, _) = distance(surface, base + dir * (reach * T::from_f64(0.5)))?;
        let q = crate::held::Held::constructed(q, "a point of the face's carrier beside an exit");
        match crate::contain::placement_on_carrier(y, face, q, band) {
            Ok((CurvedPlacement::Trim(Some(at)), _, _)) => Some(at),
            _ => None,
        }
    };
    let inward = match (side(across), side(across * -T::one())) {
        (Some(FaceContainment::In), Some(FaceContainment::Out)) => across,
        (Some(FaceContainment::Out), Some(FaceContainment::In)) => across * -T::one(),
        _ => return Ok(None),
    };
    Ok(Some(Exit {
        base,
        inward,
        curl,
        slack,
        reach,
    }))
}

/// **An edge carrier's tangent line at the foot of `p`**: the foot, the
/// unit tangent there and the carrier's curvature, on a line or a circle;
/// `None` on any other kind.
fn tangent_line<T: Decide>(
    carrier: &geom::Curve3<T>,
    p: Point3<T>,
    band: Band,
) -> Option<(Point3<T>, Vec3<T>, T)> {
    match carrier {
        geom::Curve3::Line(line) => {
            let d = line.dir.get();
            Some((line.origin + d * (p - line.origin).dot(d), d, T::zero()))
        }
        geom::Curve3::Circle(circle) => {
            use geom::Conic;
            let at = circle.azimuth(p).principal_as("bool_touch_exit_foot", band);
            let d = circle.derivative_at(at);
            Some((
                circle.point_at(at),
                d.normalize(),
                T::one() / circle.radius(),
            ))
        }
        _ => None,
    }
}

/// A localization that stopped with no clusters to answer: a piece
/// with no distance, or more clusters than [`CLUSTER_BUDGET`].
struct Unlocalized;

/// The localization's fixed reading (module docs): the span's carrier,
/// the face's, the curve's speed and curvature bounds, the carrier's
/// reach, the piece floor, and the exits at the span's start and stop.
struct Walk<'a, T: geom_core::Real> {
    carrier: &'a geom::Curve3<T>,
    surface: &'a geom::Surface<T>,
    speed: SupSpeed<T>,
    bend: T,
    rho: MedialDistance<T>,
    floor: f64,
    exits: &'a [Option<Exit<T>>; 2],
    band: Band,
}

impl<T: Decide + Bounds> Walk<'_, T> {
    /// The parameter runs of `(t0, t1)` that may meet the carrier on the
    /// face, in order (module docs), each piece also settled where `off`
    /// certifies it off the face; `None` past the budgets.
    ///
    /// # Errors
    ///
    /// `off`'s.
    fn clusters(
        &self,
        (t0, t1): (T, T),
        mut off: impl FnMut((T, T)) -> Result<bool, BooleanError>,
    ) -> Result<Option<Vec<(T, T)>>, BooleanError> {
        let (carrier, band) = (self.carrier, self.band);
        let mut out: Vec<(T, T)> = Vec::new();
        // Whether a cleared piece came after the last open one: the next
        // open piece starts a cluster.
        let mut broken = true;
        let half = T::from_f64(0.5);
        // A piece, and which of the span's ends it holds.
        let walk = geom_core::bisect::bisect([(t0, t1, [true, true])], |(a, b, ends)| {
            let mid = (a + b) * half;
            let ell = geom_core::bisect::reach(self.speed, (a, b));
            let Some((dist, _, normal)) = distance(self.surface, carrier.eval(mid)) else {
                return Step::Stop(Err(Unlocalized));
            };
            let tangent = carrier.deriv(mid);
            let slope = (normal.dot(tangent) / tangent.norm()).abs();
            let lipschitz = dist.abs() - ell;
            // A bend with no finite bound (a spline's crease or cusp) takes
            // the first bound alone. At `Interval` a bend unbounded above (a
            // speed floor straddling zero) passes here, and leaves the second
            // bound's lower end unbounded below, so the `max` keeps the
            // first's. A plane's level sets do not bend.
            let curl = match self.rho {
                _ if !geom_core::is_finite_length(self.bend) => None,
                MedialDistance::Unbounded => Some(self.bend),
                MedialDistance::Bounded(rho) => {
                    let axis_gap = rho - dist.abs() - ell;
                    matches!(
                        decide("bool_touch_piece_off_axis", Margin::of(axis_gap), band),
                        Ok(Sign::Positive)
                    )
                    .then(|| T::one() / axis_gap + self.bend)
                }
            };
            let bound = match curl {
                Some(curl) => lipschitz.max(dist.abs() - ell * slope - ell.powi(2) * curl * half),
                None => lipschitz,
            };
            if let Ok(Sign::Positive) = decide("bool_touch_piece_clear", Margin::of(bound), band) {
                broken = true;
                return Step::Settled;
            }
            // Within the band of an end the span leaves the face from, the
            // end's meeting (`bool_touch_end_chord`): every point of the
            // piece lies within `2ℓ` of it.
            let at_exit = |i: usize| ends[i] && self.exits[i].is_some();
            let chord_zero = matches!(
                decide("bool_touch_end_chord", Margin::of(ell + ell), band),
                Ok(Sign::Zero)
            );
            if (at_exit(0) || at_exit(1)) && chord_zero {
                broken = true;
                return Step::Settled;
            }
            match off((a, b)) {
                Ok(true) => {
                    broken = true;
                    return Step::Settled;
                }
                Ok(false) => {}
                Err(e) => return Step::Stop(Ok(e)),
            }
            // A piece within an exit's reach whose middle lies past the
            // edge from the face is read past the floor, until its side is
            // proved or its chord is within the band.
            let m = carrier.eval(mid);
            let by_exit = self
                .exits
                .iter()
                .flatten()
                .any(|e| e.holds(m, ell) && e.beyond(m));
            if ell.hi() > self.floor || (by_exit && !chord_zero) {
                return Step::Halve([(a, mid, [ends[0], false]), (mid, b, [false, ends[1]])]);
            }
            match out.last_mut() {
                Some(last) if !broken => last.1 = b,
                _ => {
                    if out.len() == CLUSTER_BUDGET {
                        return Step::Stop(Err(Unlocalized));
                    }
                    out.push((a, b));
                }
            }
            broken = false;
            Step::Settled
        });
        match walk {
            Ok(None) => Ok(Some(out)),
            Ok(Some(Ok(e))) => Err(e),
            Ok(Some(Err(Unlocalized))) | Err(_) => Ok(None),
        }
    }
}

/// Whether a lower bound `gap` on a distance from a ball's centre
/// definitely exceeds its `radius`.
pub(super) fn gap_clears<T: Decide>(gap: T, radius: T, band: Band) -> bool {
    matches!(
        decide("bool_touch_edge_clear", Margin::of(gap - radius), band),
        Ok(Sign::Positive)
    )
}

/// **Whether `edge` of `y` stays definitely farther than `radius` from
/// `at`.** Its certified box, padded by the sweep's pad, clear of the
/// ball's box answers at once. Otherwise a lower bound on the distance
/// is decided against `radius`, read on the edge's own carrier
/// ([`crate::splitting::containment::arc_distance_floor`]: a segment,
/// any other carrier's cover, and then a spiric's or a spline's arc's
/// pieces). A carrier with no cover over its span (a spline net carrying
/// poison) is not clear.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for an edge with no
/// certified carrier.
pub(super) fn edge_clear_of_ball<T: Decide + Bounds>(
    y: &Body<T>,
    edge: EdgeKey,
    at: Point3<T>,
    radius: T,
    band: Band,
) -> Result<bool, BooleanError> {
    let pad = boxes::sweep_pad(band);
    if !boxes::edge_box(y, edge, pad).overlaps(&boxes::centred_box(at, radius, pad)) {
        return Ok(true);
    }
    let curve = super::reduce::certified(y.proven_edge(edge))?;
    Ok(arc_clear_of_ball(
        curve.carrier(),
        curve.params(),
        at,
        radius,
        band,
    ))
}

/// **Whether the arc `span` of `carrier` stays definitely farther than
/// `radius` from `at`**: its distance floor
/// ([`crate::splitting::containment::arc_distance_floor`]) decided past
/// `radius`. A carrier with no cover over the span is not clear.
pub(super) fn arc_clear_of_ball<T: Decide>(
    carrier: &geom::Curve3<T>,
    span: (T, T),
    at: Point3<T>,
    radius: T,
    band: Band,
) -> bool {
    crate::splitting::containment::arc_distance_floor(carrier, span, at)
        .is_some_and(|floor| floor.clears(|gap| gap_clears(gap, radius, band)))
}

#[cfg(test)]
#[path = "carrier_touch_rows.rs"]
mod carrier_touch_rows;
