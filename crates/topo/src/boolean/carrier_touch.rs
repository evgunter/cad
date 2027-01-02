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
//! 1-Lipschitz, a length under it standing for `|dist(m)|` past the reach of a
//! carrier whose distance is found and not solved for
//! ([`geom_brep::curve_face::carrier_distance::Nearest::least`]); and, where the piece keeps clear of the carrier's medial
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
//! at its own scale rather than cut to the floor. And a piece whose middle
//! may itself be a meeting on the face ends the walk
//! ([`Walk::meets_on_the_face`]). The pieces that do not
//! clear, bisected down to [`geom_core::bisect::tangency_floor`] of ρ, run
//! together into clusters. A cluster reaching `ℓ` about `m` meets the
//! carrier, if at all, within `ℓ + |dist(m)|` of `m`'s foot on the
//! carrier, and that radius, widened by `escalate`, is its ball's.
//!
//! # A span's ends, and the face's boundary
//!
//! A piece every point of which lies within the band of an end of the
//! span is that end's meeting (`CarrierTouchRead::EndChord`), which the caller
//! reads by its vertex, as the span's own placement reads a meeting at an
//! end ([`geom_brep::curve_pair::Span::place_param`]: the chord decided
//! zero). A cluster whose ball the face's boundary reaches, a span ending
//! on the face's edge among them, is read by the stretch reading
//! ([`super::stretch_reading`]): at its meetings with the boundary and
//! between them, the stretch of an end's meeting the end's.
//!
//! The face reading's windows are read by this one localization too
//! ([`super::face_reading::window_off_face`]).
//!
//! # Reading a ball against the face
//!
//! ρ is the carrier's reach, no greater than the distance from it to its
//! medial axis: a sphere's or a cylinder's radius, a ring torus's
//! `min(r, R − r)`, the depth to which an elliptic cylinder's nearest point is
//! found, and no bound on a plane. A ball about a point of the carrier with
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
//! A carrier with no one reach (a cone, whose reach shrinks to nothing at
//! its apex) or no distance and foot for a point (a spline) localizes
//! nothing, and the door stays. A run of a span is shorter than the span,
//! and is walked on a cone too ([`Walk::read_run`]).

use geom_core::interval::certified_hi;
use geom_core::{Band, Bounds, Decide, Indeterminate, Margin, Point3, Sign, SizedPass, SupSpeed};

use super::BooleanError;
use super::face_reading::{
    BallHolds, MedialDistance, ball_against_face, cluster_off_face, foot, reach, reach_over,
};
use super::stretch_reading::{Class, RunOutcome, RunWalk};
use crate::body::Body;
use crate::boxes;
use crate::entity::{EdgeKey, FaceKey};
use crate::validate::decide;
use geom_brep::curve_face::carrier_distance::{piece_curl, piece_range, slope_along};
use geom_brep::curve_pair::Span;
use geom_core::bisect::Step;
use geom_core::k_stats::one_sided;
use geom_core::ladder::climb_every;

geom_core::decisions! {
    /// Where two carriers touch along an edge.
    pub enum CarrierTouchRead {
        /// Every cluster of a span is off the face, asked of them together.
        OffFace,
        /// A piece stands off the axis.
        PieceOffAxis,
        /// A piece is clear of the carrier.
        PieceClear,
        /// A piece's middle is clear of the carrier.
        MiddleClear,
        /// Two touches are apart along the edge.
        EndChord,
        /// The edge is clear of the touch's ball.
        EdgeClear,
    }
}

/// The most clusters a span may localize into: the most meetings a span
/// of a line or a conic has with these carriers. A conic against a
/// torus is degree 8 in the conic's half-angle tangent, and every other
/// such pair (a line against a torus, any of them against a quadric) is
/// at most 4. A spiric or spline span meeting the carrier more often
/// than that is not localized.
// work-bound: cap — the window is not shown off the face, so the face reading refuses it, and a touch there is read as the face's
const CLUSTER_BUDGET: usize = 8;

/// **Whether every meeting of the window `(t0, t1)` of `span` with
/// `surface` is certified off `face`** (module docs), save one within the
/// band of an end of the span, or in the stretch of an end's meeting with
/// the face's boundary, which is the end's. `false` keeps the caller's
/// door.
///
/// **A window shown off the face leaves nothing.** A piece not shown clear goes
/// into a cluster, so the clusters hold every meeting at every member of a box,
/// however its own pieces read, and each is decided off the face for them all.
/// How the pieces came out is the route there, and differs from member to
/// member. A window with one cluster not shown off keeps all of it.
///
/// # Errors
///
/// The placement's escalation, a stale face, and an edge of the face
/// with no certified carrier.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading;
// the bound is not a certifying one, its reads prune and stop a bisection
pub(super) fn off_face<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<bool, BooleanError> {
    let Some(rho) = reach(surface) else {
        return Ok(false);
    };
    let carrier = span.carrier();
    let speed = geom::carrier_speed::speed_sup(carrier);
    let ball = |piece| cluster_ball(surface, carrier, speed, piece, band);
    // What a piece's ball holds of the face, as it is read. A refusal
    // in band is no verdict, and leaves the piece to be read finer; a
    // fault stops. Over a box the foot's place on its carrier refuses. No
    // `f64` row reaches the refusal: the ball's foot is placed
    // only once every boundary member is decided clear of it past its
    // radius, itself at least `escalate`, so the placement's boundary
    // reading is past the band, and what is left is a ray walk's in-band
    // reading, which no fixture here builds.
    let holds = |(a, b): (T, T)| -> Result<BallHolds, BooleanError> {
        let Some((foot, radius)) = ball((a, b)) else {
            return Ok(BallHolds::Unsaid);
        };
        match ball_against_face(y, face, foot, radius, rho, band) {
            Ok(holds) => Ok(holds),
            Err(e) if e.refusal().is_ok() => Ok(BallHolds::Unsaid),
            Err(e) => Err(e),
        }
    };
    let walk = Walk::over(span, surface, rho, band);
    let read = || {
        let Some(clusters) = walk.clusters((t0, t1), holds)? else {
            return Ok(false);
        };
        every_cluster_off(y, (face, surface), span, (clusters, rho), band)
    };
    geom_core::k_stats::step(
        "each cluster is decided off the face, and they hold every meeting",
        read,
        |off| matches!(off, Ok(true)),
    )
}

/// **Whether every one of `clusters`, runs of `span` about its meetings
/// with `surface`, is off `face`** ([`cluster_off_face`]), `rho` the
/// carrier's reach.
///
/// Any cluster not certified off answers `false`, whatever an earlier
/// cluster read. A cluster that refuses in band is kept by its standing
/// ([`BooleanError::refusal`]), refusing only where every other is off.
///
/// # Errors
///
/// As [`off_face`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading,
// carrying the bound to call Walk and the edge prune
fn every_cluster_off<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    (face, surface): (FaceKey, &geom::Surface<T>),
    span: &Span<'_, T>,
    (clusters, rho): (Vec<(T, T)>, MedialDistance<T>),
    band: Band,
) -> Result<bool, BooleanError> {
    let carrier = span.carrier();
    let speed = geom::carrier_speed::speed_sup(carrier);
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    climb_every(
        CarrierTouchRead::OffFace,
        clusters,
        |cluster| {
            let Some((foot, radius)) = cluster_ball(surface, carrier, speed, cluster, band) else {
                return Ok(false);
            };
            cluster_off_face(y, (face, surface), span, cluster, (foot, radius, rho), band)
        },
        BooleanError::refusal,
    )
}

/// **A piece's ball**: about its middle's foot on the carrier, holding every
/// meeting of the piece within the band (module docs); `None` where the
/// middle has no one foot.
///
/// The radius is a bound: a meeting's foot lies within `ℓ` of the middle's
/// foot, up to the normal's turn across a piece `|dist|` off a carrier of
/// reach ρ (`ℓ·|dist|/(ρ − |dist|)`), and a touch in band moves its foot by
/// its own distance, at most `escalate`. `|dist|` and `escalate` keep the
/// bound exact there; no row resolves either from `ℓ`, the sup-speed reach
/// overstating a piece's own.
fn cluster_ball<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    speed: SupSpeed<T>,
    (a, b): (T, T),
    band: Band,
) -> Option<(Point3<T>, T)> {
    let near = foot(surface, carrier.eval((a + b) * T::from_f64(0.5)))?;
    let escalate = band.escalate_width().at::<T>();
    let radius = geom_core::bisect::reach(speed, (a, b)) + near.most + escalate;
    Some((near.foot, radius))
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

/// Why the localization walk stopped before every piece settled.
enum Stopped {
    /// No clusters to answer: more clusters than [`CLUSTER_BUDGET`], or a
    /// place on the face that none could clear ([`Walk::meets_on_the_face`]).
    Unlocalized,
    /// A fault a piece's ball read.
    Fault(BooleanError),
}

/// **A piece as the one walk reads it** ([`Walk::walk`]): its parameters,
/// middle and reach `ℓ` along the curve, the range of the carrier's
/// distance `|dist|` over it (the one home of the bound,
/// `geom_brep::curve_face::carrier_distance::piece_range`), whether that
/// range is decided clear of the carrier past the band
/// (`CarrierTouchRead::PieceClear`), and whether its reach is at the tangency
/// floor, past which it is not halved.
pub(super) struct Piece<T: geom_core::Real> {
    pub(super) span: (T, T),
    pub(super) mid: T,
    /// The carrier's distance at `mid`, or a length under it
    /// ([`geom_brep::curve_face::carrier_distance::Nearest::least`]).
    pub(super) least: T,
    pub(super) ell: T,
    pub(super) range: (T, T),
    pub(super) clear: bool,
    pub(super) at_floor: bool,
}

/// What a reader makes of a piece the walk hands it.
pub(super) enum Visit<R> {
    /// Nothing more to read in it.
    Settled,
    /// Read its two halves; at the floor the walk stops unread.
    Halve,
    /// Stop the walk with this answer.
    Stop(R),
}

/// The walk ended unread: a piece with no distance here, a halving asked
/// past the floor, or the budget spent.
pub(super) struct Unwalked;

/// **The one walk** (module docs): the span's carrier, the face's, the
/// curve's speed and curvature bounds, the carrier's reach, the piece
/// floor, and the span's end points.
pub(super) struct Walk<'a, T: geom_core::Real> {
    carrier: &'a geom::Curve3<T>,
    surface: &'a geom::Surface<T>,
    speed: SupSpeed<T>,
    bend: T,
    rho: MedialDistance<T>,
    floor: f64,
    ends: Vec<Point3<T>>,
    band: Band,
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading;
// the bound is not a certifying one, its reads prune and stop a bisection
impl<'a, T: geom_brep::ScalarLanes + Bounds> Walk<'a, T> {
    /// The walk over `span`'s carrier against `surface`, of reach `rho`.
    fn over(
        span: &Span<'a, T>,
        surface: &'a geom::Surface<T>,
        rho: MedialDistance<T>,
        band: Band,
    ) -> Self {
        let carrier = span.carrier();
        let bend = geom::carrier_speed::curvature_hi(carrier);
        Walk {
            carrier,
            surface,
            speed: geom::carrier_speed::speed_sup(carrier),
            bend,
            rho,
            floor: certified_hi(geom_core::bisect::tangency_floor(
                parting(rho, bend),
                band.escalate_width(),
            )),
            ends: span.ends().map(|(_, p)| p).collect(),
            band,
        }
    }

    /// **Each piece of `roots` read once** (module docs), depth first and
    /// in order, and handed to `visit`, which settles it, halves it, or
    /// stops the walk.
    ///
    /// # Errors
    ///
    /// [`Unwalked`].
    fn walk<R>(
        &self,
        roots: Vec<(T, T)>,
        mut visit: impl FnMut(&Piece<T>) -> Visit<R>,
    ) -> Result<Option<R>, Unwalked> {
        let (carrier, band) = (self.carrier, self.band);
        let half = T::from_f64(0.5);
        let walk = geom_core::bisect::bisect(roots, |(a, b)| {
            let mid = (a + b) * half;
            let ell = geom_core::bisect::reach(self.speed, (a, b));
            let Some(near) = foot(self.surface, carrier.eval(mid)) else {
                return Step::Stop(Err(Unwalked));
            };
            let curl = piece_curl(self.rho, self.bend, near.most, ell, |axis_gap| {
                matches!(
                    decide(
                        CarrierTouchRead::PieceOffAxis,
                        Margin::of(axis_gap).zero_as_read(),
                        band
                    ),
                    Ok(Sign::Positive)
                )
            });
            let range = piece_range(
                &near,
                slope_along(
                    geom_core::UnitVec3::along(near.normal),
                    geom_core::UnitVec3::along(carrier.deriv(mid)),
                ),
                ell,
                curl,
            );
            let clear = matches!(
                decide(
                    CarrierTouchRead::PieceClear,
                    Margin::of(range.0).zero_as_read(),
                    band
                ),
                Ok(Sign::Positive)
            );
            // A piece whose reach does not certify is not halved either.
            let at_floor = !ell.ends().is_some_and(|x| x.hi() > self.floor);
            let piece = Piece {
                span: (a, b),
                mid,
                least: near.least,
                ell,
                range,
                clear,
                at_floor,
            };
            match visit(&piece) {
                Visit::Settled => Step::Settled,
                Visit::Halve if at_floor => Step::Stop(Err(Unwalked)),
                Visit::Halve => Step::Halve([(a, mid), (mid, b)]),
                Visit::Stop(r) => Step::Stop(Ok(r)),
            }
        });
        match walk {
            Ok(None) => Ok(None),
            Ok(Some(Ok(r))) => Ok(Some(r)),
            Ok(Some(Err(u))) => Err(u),
            Err(_) => Err(Unwalked),
        }
    }

    /// **Whether the middle of `p`, whose foot is strictly inside the face,
    /// may be a meeting there**: it is not read clear of the carrier.
    ///
    /// Then halving `p` shows nothing off the face. The half that keeps the
    /// middle is clear of the carrier only where the middle is, and its ball
    /// holds the middle's foot. Nor does the stretch reading, which has the last
    /// word on the cluster that the floor's pieces make
    /// ([`super::face_reading::cluster_off_face`]): no boundary member reaches
    /// the ball, so the middle stands farther than `ℓ + escalate` from each, in
    /// no meeting's `within`, and its run is placed inside the face or not read.
    ///
    /// Over a box this is no proof. A half reads a middle of its own, which may
    /// be read more closely, so the stop may keep a window that the floor would
    /// clear. A reading that a member may show clear is then on the record, and
    /// no leaf rests on it (`a_held_window_records_what_every_member_records`
    /// draws it).
    fn meets_on_the_face(&self, p: &Piece<T>) -> bool {
        one_sided(
            CarrierTouchRead::MiddleClear,
            Margin::of(p.least.abs()).zero_as_read(),
            self.band,
            "no proof over a box: the function's doc says why, and the reading is on the record",
        )
        .answers(SizedPass::Positive)
        .is_none()
    }

    /// The parameter runs of `(t0, t1)` that may meet the carrier on the
    /// face, in order (module docs), each piece also settled where its ball
    /// `holds` nothing of the face; `None` past the budgets, and where a
    /// piece's middle may be a meeting on the face.
    ///
    /// # Errors
    ///
    /// `holds`'s.
    fn clusters(
        &self,
        (t0, t1): (T, T),
        mut holds: impl FnMut((T, T)) -> Result<BallHolds, BooleanError>,
    ) -> Result<Option<Vec<(T, T)>>, BooleanError> {
        let (carrier, band) = (self.carrier, self.band);
        let mut out: Vec<(T, T)> = Vec::new();
        // Whether a cleared piece came after the last open one: the next
        // open piece starts a cluster.
        let mut broken = true;
        let walk = self.walk(vec![(t0, t1)], |p| {
            if p.clear {
                broken = true;
                return Visit::Settled;
            }
            // A piece every point of which lies within the band of an end
            // of the span is that end's meeting (`CarrierTouchRead::EndChord`).
            // A piece is cut no finer than the floor, far coarser than the
            // band, so only a span, or a window of one, shorter than it
            // is read here, about its middle from either end alike.
            let m = carrier.eval(p.mid);
            let at_end = self.ends.iter().any(|&end| {
                matches!(
                    decide(
                        CarrierTouchRead::EndChord,
                        Margin::of((m - end).norm() + p.ell),
                        band
                    ),
                    Ok(Sign::Zero)
                )
            });
            if at_end {
                broken = true;
                return Visit::Settled;
            }
            match holds(p.span) {
                Ok(BallHolds::Nothing) => {
                    broken = true;
                    return Visit::Settled;
                }
                Ok(BallHolds::ItsCentre) if self.meets_on_the_face(p) => {
                    return Visit::Stop(Stopped::Unlocalized);
                }
                Ok(BallHolds::ItsCentre | BallHolds::Unsaid) => {}
                Err(e) => return Visit::Stop(Stopped::Fault(e)),
            }
            if !p.at_floor {
                return Visit::Halve;
            }
            match out.last_mut() {
                Some(last) if !broken => last.1 = p.span.1,
                _ => {
                    if out.len() == CLUSTER_BUDGET {
                        return Visit::Stop(Stopped::Unlocalized);
                    }
                    out.push(p.span);
                }
            }
            broken = false;
            Visit::Settled
        });
        match walk {
            Ok(None) => Ok(Some(out)),
            Ok(Some(Stopped::Fault(e))) => Err(e),
            Ok(Some(Stopped::Unlocalized)) | Err(Unwalked) => Ok(None),
        }
    }

    /// **The run `window` of `span` read against `face`'s trim**
    /// ([`super::stretch_reading`]), by this walk; held on a carrier with
    /// no distance here.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] for a kernel fault of the
    /// boundary pass's, the face's boundary or the placement's, and no
    /// other error: a stale face is a kernel bug, which the placement's
    /// driver fails loud on ([`crate::contain::driver_face_stale`]).
    pub(super) fn read_run(
        y: &Body<T>,
        face: FaceKey,
        surface: &'a geom::Surface<T>,
        span: &Span<'a, T>,
        window: (T, T),
        band: Band,
    ) -> Result<RunOutcome<T>, BooleanError> {
        let Some(rho) = reach_over(surface, span.carrier(), window, band) else {
            return Ok(RunOutcome::Held);
        };
        let mut run = match RunWalk::new(y, face, span, window, rho, band)? {
            Ok(run) => run,
            Err(outcome) => return Ok(outcome),
        };
        let walk = Walk::over(span, surface, rho, band);
        // Root by root, each in its class, in order: a run runs on across
        // two free roots.
        for (root, class) in run.roots() {
            if class == Class::End {
                run.settle_end(root);
                continue;
            }
            let walked = walk.walk(vec![root], |p| run.visit(p, class));
            match walked {
                Ok(None) => {}
                Ok(Some(never)) => match never {},
                Err(Unwalked) => return Ok(RunOutcome::Held),
            }
        }
        run.finish(y, face, surface, span.carrier())
    }
}

/// Whether a lower bound `gap` on a distance from a ball's centre
/// definitely exceeds its `radius`.
pub(super) fn gap_clears<T: Decide>(gap: T, radius: T, band: Band) -> bool {
    gap_reads(gap, radius, band) == Ok(Sign::Positive)
}

/// How a distance `gap` from a ball's centre reads against its `radius`.
pub(super) fn gap_reads<T: Decide>(gap: T, radius: T, band: Band) -> Result<Sign, Indeterminate> {
    decide(CarrierTouchRead::EdgeClear, Margin::of(gap - radius), band)
        .map_err(geom_core::decision::Escalation::erased)
}

/// **Whether `edge` of `y` stays definitely farther than `radius` from
/// `at`.** Its certified box, padded by the sweep's pad, clear of the
/// ball's box answers at once. Otherwise a lower bound on the distance
/// is decided against `radius`, read on the edge's own carrier
/// ([`crate::containment::arc_distance_floor`]: a segment's
/// or a circle arc's cover, any other carrier's cover and then its arc's
/// pieces). A carrier with no cover over its span (a spline net carrying
/// poison) is not clear, and nor is one whose pieces ran out of budget:
/// `None`, since nothing says that the edge comes near.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for an edge with no
/// certified carrier.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading;
// the bound is not a certifying one, its reads prune and stop a bisection
pub(super) fn edge_clear_of_ball<T: Decide + Bounds>(
    y: &Body<T>,
    edge: EdgeKey,
    at: Point3<T>,
    radius: T,
    band: Band,
) -> Result<Option<bool>, BooleanError> {
    let pad = boxes::sweep_pad(band);
    // cover-reader: prunes — an edge box clear of the touch ball's box is clear at once, any other is decided on its floor: a bigger box costs that floor, and refuses only where the edge has none
    if !boxes::edge_box(y, edge, pad).overlaps(&boxes::centred_box(at, radius, pad)) {
        return Ok(Some(true));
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
/// ([`crate::containment::arc_distance_floor`]) decided past
/// `radius`. `None` for a carrier with no cover over the span, and where
/// the arc's pieces ran out of budget.
pub(super) fn arc_clear_of_ball<T: Decide>(
    carrier: &geom::Curve3<T>,
    span: (T, T),
    at: Point3<T>,
    radius: T,
    band: Band,
) -> Option<bool> {
    crate::containment::arc_distance_floor(carrier, span, at)
        .and_then(|floor| floor.reads_clear(|gap| gap_clears(gap, radius, band)))
}

#[cfg(test)]
#[path = "carrier_touch_rows.rs"]
mod carrier_touch_rows;

#[cfg(test)]
#[path = "off_face_question_rows.rs"]
mod off_face_question_rows;
