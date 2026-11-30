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
//! No ball about a piece holding an end that lies on the face's boundary
//! is off the face. Such an end `p` is an **exit** where, within the
//! reach `R = √(parting·escalate)` about it, the face's only boundary is
//! lines or circles each passing within the band of `p`. Their foot `b`
//! of `p` and the unit `w` across them into the face (signed by placing
//! the carrier `R/2` across on either side, `In` one way and `Out` the
//! other) bound every face point `z` within `R` of `p`:
//! `(z − b)·w ≥ −σ − κ·|z − b|²`, for `κ` the edges' and the carrier's
//! curvature, `R·κ ≤ ¼`, and `σ` the slack between the edges' tangent
//! lines. A piece about `m` reaching `ℓ` inside that ball is off the face
//! where `(m − b)·w + ℓ + σ + κ·((r + e)² + e·r)` is proved negative
//! (`bool_touch_exit_side`; `r = |m − b| + ℓ`, `e = escalate` for the
//! feet of points in band), a reading no band governs. A piece within the
//! reach whose middle's own side proves negative is cut past the floor
//! until its side is proved. A piece every point of which lies within
//! the band of an end of the span is that end's meeting, which the caller
//! reads by its vertex ([`geom_brep::curve_pair::Span::place_param`]'s
//! rule).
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
/// band of an end of the span, which is the end's. `false` keeps the
/// caller's door.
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
    let exit_reach = (parting * escalate).sqrt();
    let [start, stop] =
        [t0, t1].map(|t| exit_at(y, face, surface, carrier.eval(t), (rho, exit_reach), band));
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
    // A piece certified off the face by its ball as it is read. A refusal
    // in band is no verdict, and leaves the piece to be read finer; a
    // fault stops.
    let off = |(a, b): (T, T)| -> Result<bool, BooleanError> {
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
        ends: [carrier.eval(t0), carrier.eval(t1)],
        exits: &exits,
        escalate,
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

/// **An end of the span decided on the face's boundary, and the face's
/// side of it there** (module docs, "An end on the face's boundary"):
/// the end, its foot on the boundary curve, the unit direction across it
/// into the face in the carrier's tangent plane, the bound `κ` on the
/// curve's and the carrier's curvature, the slack between the near edges'
/// tangent lines, and the reach `R` about the end within which those
/// edges are the face's only boundary.
#[derive(Clone, Copy)]
struct Exit<T: geom_core::Real> {
    at: Point3<T>,
    base: Point3<T>,
    inward: Vec3<T>,
    curl: T,
    slack: T,
    reach: T,
}

impl<T: Decide> Exit<T> {
    /// The farthest a point of the piece about `m`, reaching `ell` along
    /// the curve from it, lies from the exit's foot.
    fn span_of(&self, m: Point3<T>, ell: T) -> T {
        (m - self.base).norm() + ell
    }

    /// Whether the piece about `m` lies, with every foot an `escalate` off
    /// it, in the ball about the end where the near edges alone bound the
    /// face (`bool_touch_exit_within`). The `escalate` and the end's offset
    /// `|p − b|` (decided within the band) keep the containment exact; the
    /// near edges' clearance is itself decided past the band, so neither
    /// moves a verdict a row can read.
    fn holds(&self, m: Point3<T>, ell: T, escalate: T) -> bool {
        let r = self.span_of(m, ell) + escalate + (self.at - self.base).norm();
        matches!(
            prove("bool_touch_exit_within", Margin::sign_of(self.reach - r)),
            Ok(Sign::Positive)
        )
    }

    /// The side of the piece about `m` reaching `ell`: an upper bound on
    /// how far into the face any of its points, or any foot an `escalate`
    /// off one, lies past the face's turn from the tangent line.
    fn side(&self, m: Point3<T>, ell: T, escalate: T) -> T {
        let r = self.span_of(m, ell);
        (m - self.base).dot(self.inward)
            + ell
            + self.slack
            + self.curl * ((r + escalate).powi(2) + escalate * r)
    }

    /// The exit's reading of the piece about `m` reaching `ell`: whether
    /// its side is proved off the face (`bool_touch_exit_side`), and, where
    /// not, whether a piece about `m` short enough would be, its middle's
    /// own side proved negative (`bool_touch_exit_would_clear`). A piece
    /// the exit does not hold reads neither: the bound says nothing of it,
    /// and cutting it finer would only spend pieces.
    fn read(&self, m: Point3<T>, ell: T, escalate: T) -> ExitReading {
        if !self.holds(m, ell, escalate) {
            return ExitReading::default();
        }
        let negative =
            |name, side: T| matches!(prove(name, Margin::sign_of(side)), Ok(Sign::Negative));
        let clears = negative("bool_touch_exit_side", self.side(m, ell, escalate));
        ExitReading {
            clears,
            finer: !clears
                && negative(
                    "bool_touch_exit_would_clear",
                    self.side(m, T::zero(), escalate),
                ),
        }
    }
}

/// What an exit reads of a piece ([`Exit::read`]).
#[derive(Clone, Copy, Default)]
struct ExitReading {
    /// The piece is proved off the face.
    clears: bool,
    /// A finer cut of it would be.
    finer: bool,
}

/// The share of the reach the face's sides are placed at across the
/// boundary, to sign the exit: any distance past the band and inside the
/// reach places alike, the near edges being the face's only boundary in
/// the ball; half the reach is the middle of that range.
const SIDE_PROBE_SHARE: f64 = 0.5;

/// The most the reach may be of the radius the edges and the carrier turn
/// over, `R·κ ≤ ¼`: the premise under which the carrier is a graph over
/// its tangent plane within the reach and the edges' turn from their
/// tangent lines is second order. A line or a circle edge on these
/// carriers never reaches it: `R·κ_S ≤ √(escalate/ρ)` on every carrier,
/// and a circle's points lie within `D²/(2a)` of its tangent line at any
/// distance `D` (its chord identity), so it binds only an edge of radius
/// below `4·R` and then decides no verdict the bound would not.
const TURN_SHARE: f64 = 0.25;

/// **The exit at the span's end `p`, if it is one**: the face's edges
/// not clear of the `reach` about `p`, read by [`exit`]. A lone vertex
/// of the face's boundary is no boundary the face lies on one side of: the
/// face holds every point about it but itself, so it bounds no side and is
/// not read. A reach not proved positive reads no exit: on a plane, a span
/// whose curvature has no finite bound (a crease, a polyline) has no
/// parting radius to size one by.
///
/// # Errors
///
/// An edge of the face with no certified carrier.
fn exit_at<T: Decide + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    p: Point3<T>,
    (rho, reach): (MedialDistance<T>, T),
    band: Band,
) -> Result<Option<Exit<T>>, BooleanError> {
    if !matches!(
        prove("bool_touch_exit_reach", Margin::sign_of(reach)),
        Ok(Sign::Positive)
    ) {
        return Ok(None);
    }
    let mut near = Vec::new();
    for member in y.proven_face(face).boundary() {
        if let BoundaryMember::Edge { edge, .. } = member
            && !edge_clear_of_ball(y, edge.key(), p, reach, band)?
        {
            near.push(edge.key());
        }
    }
    exit(y, face, surface, (p, &near), (rho, reach), band)
}

/// **The exit at the span's end `p`** (module docs, "An end on the face's
/// boundary"), given the face's edges `near` within the `reach` about
/// it: `None` unless some edge is near, every near edge is a line or a
/// circle whose foot of `p` is decided within the band of it
/// (`bool_touch_exit_on_edge`), the reach is within a quarter of the
/// radius the edges and the carrier turn over, and the carrier half the
/// reach across the boundary places `In` on one side and `Out` on the
/// other.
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
    let Some((_, _, normal)) = distance(surface, p) else {
        return Ok(None);
    };
    // Every near edge's tangent line at its foot of the end: the end lies
    // on each, the boundary's curvature is their largest, and the slack
    // between their lines over the reach is charged to the side.
    let mut lines = Vec::with_capacity(near.len());
    for &edge in near {
        let curve = super::reduce::certified(y.proven_edge(edge))?;
        let Some(line @ (foot, _, _)) = tangent_line(curve.carrier(), p, band) else {
            return Ok(None);
        };
        if !matches!(
            decide("bool_touch_exit_on_edge", Margin::norm3(p - foot), band),
            Ok(Sign::Zero)
        ) {
            return Ok(None);
        }
        lines.push(line);
    }
    let Some(&(base, along, mut bent)) = lines.first() else {
        return Ok(None);
    };
    // The boundary's curvature is the largest near edge's: where a line
    // meets a circle tangent at the end, the face reaches past the line's
    // tangent line by the circle's turn. A plane row cannot pin the
    // circle's share: the reach there is sized by the span's own bend, so
    // the face's reach past the line within it is at most `escalate/2`,
    // finer than the walk resolves within its budget; a curved carrier
    // with two circle edges of different radii tangent at an end would.
    // The slack's feet term is at most twice the band's zero (each foot
    // decided within it of `p`): it keeps the bound exact, below what a
    // row resolves; the lines' angle over the reach is what a kink costs.
    let mut slack = T::zero();
    for &(b, d, k) in &lines[1..] {
        slack = slack.max((b - base).norm() + d.cross(along).norm() * reach);
        bent = bent.max(k);
    }
    let across = normal.cross(along).normalize();
    // The carrier's own curvature turns its normal between the foot and a
    // face point, which reaches the side only through the feet of points
    // in band (`κ·escalate·r`, about 1e-12 m at ε 1e-9) and the reach's
    // turn premise; the face's points themselves sit past the tangent
    // line by the edges' turn alone.
    let curl = bent
        + match rho {
            MedialDistance::Bounded(rho) => T::one() / rho,
            MedialDistance::Unbounded => T::zero(),
        };
    if !matches!(
        prove(
            "bool_touch_exit_turn",
            Margin::sign_of(T::from_f64(TURN_SHARE) - reach * curl)
        ),
        Ok(Sign::Positive)
    ) {
        return Ok(None);
    }
    // The face's side of the edge, placed half the reach across it on
    // either side, where the edge is the only boundary near.
    let side = |dir: Vec3<T>| {
        let (_, q, _) = distance(
            surface,
            base + dir * (reach * T::from_f64(SIDE_PROBE_SHARE)),
        )?;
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
        at: p,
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

/// Why the localization walk stopped before every piece settled.
enum Stopped {
    /// No clusters to answer: a piece with no distance, or more clusters
    /// than [`CLUSTER_BUDGET`].
    Unlocalized,
    /// A fault a piece's ball read.
    Fault(BooleanError),
}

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
    ends: [Point3<T>; 2],
    exits: &'a [Option<Exit<T>>; 2],
    escalate: T,
    band: Band,
}

impl<T: Decide + Bounds> Walk<'_, T> {
    /// The exits' reading of the piece about `m`: cleared where either
    /// exit's side clears it, and cut finer where either would. Either
    /// end's exit may: its bound is about the face beside that exit's
    /// foot, whichever end of the span the piece lies beside.
    fn exit_reading(&self, m: Point3<T>, ell: T) -> ExitReading {
        self.exits
            .iter()
            .flatten()
            .map(|e| e.read(m, ell, self.escalate))
            .fold(ExitReading::default(), |a, b| ExitReading {
                clears: a.clears || b.clears,
                finer: a.finer || b.finer,
            })
    }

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
        let walk = geom_core::bisect::bisect([(t0, t1)], |(a, b)| {
            let mid = (a + b) * half;
            let ell = geom_core::bisect::reach(self.speed, (a, b));
            let Some((dist, _, normal)) = distance(self.surface, carrier.eval(mid)) else {
                return Step::Stop(Stopped::Unlocalized);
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
            // A piece every point of which lies within the band of an end
            // of the span is that end's meeting (`bool_touch_end_chord`).
            let m = carrier.eval(mid);
            let at_end = self.ends.iter().any(|&end| {
                matches!(
                    decide(
                        "bool_touch_end_chord",
                        Margin::of((m - end).norm() + ell),
                        band
                    ),
                    Ok(Sign::Zero)
                )
            });
            if at_end {
                broken = true;
                return Step::Settled;
            }
            let by_exit = self.exit_reading(m, ell);
            if by_exit.clears {
                broken = true;
                return Step::Settled;
            }
            match off((a, b)) {
                Ok(true) => {
                    broken = true;
                    return Step::Settled;
                }
                Ok(false) => {}
                Err(e) => return Step::Stop(Stopped::Fault(e)),
            }
            // A piece within an exit's reach that a finer cut would clear is
            // read past the floor until its side is proved: its side tends
            // to its middle's, which is proved negative.
            if ell.hi() > self.floor || by_exit.finer {
                return Step::Halve([(a, mid), (mid, b)]);
            }
            match out.last_mut() {
                Some(last) if !broken => last.1 = b,
                _ => {
                    if out.len() == CLUSTER_BUDGET {
                        return Step::Stop(Stopped::Unlocalized);
                    }
                    out.push((a, b));
                }
            }
            broken = false;
            Step::Settled
        });
        match walk {
            Ok(None) => Ok(Some(out)),
            Ok(Some(Stopped::Fault(e))) => Err(e),
            Ok(Some(Stopped::Unlocalized)) | Err(_) => Ok(None),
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
