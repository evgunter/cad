//! **The ring composite's walk at the scalar** ([`method`]): the module
//! docs' reading of `f ∘ C` (`super`), every quantity computed in the
//! scalar's own arithmetic and every verdict a [`Decide`] sign.
//!
//! The carrier's net is written in the surface's chart frame and cut to
//! its Bézier pieces by Boehm's insertion at the scalar
//! ([`crate::pcurve_cache::spline_incidence::refined`]), each held as
//! its parameter's ends and the composite's numerator and denominator
//! rows ([`geom_core::spline::compose::CanonicalSurface::piece_rows`],
//! `geom_core::spline::canonical_rows`). At `f64` the rows are real
//! numbers, with no rounding charged or padded (DESIGN
//! `[simple.conditioned]`); at an interval scalar they are enclosures.
//! Every cut is at a constant share of a piece (a halving, or one of
//! [`SPLITS`]), entered as a constant: a cut's parameter is computed
//! from the knots, never re-entered from an `f64` place. Each piece
//! carries an `f64` shadow of its parameter ends, which orders and
//! floors the walk and decides nothing.
//!
//! The verdicts, on a piece whose weight row is shown positive (so the
//! composite lies in the hull of its coefficient ratios `Nᵢ/Dᵢ`):
//!
//! - **clear** where every ratio, metered, is decided past the band on
//!   one side (`spline_composite_past_the_band`): the carrier is
//!   definitely apart from the surface over the piece;
//! - **monotone** where every coefficient of `N′D − ND′` is proved one
//!   side of zero (`spline_composite_slope`, [`prove`]): the cut's own
//!   inequality, which no tolerance governs;
//! - a crossing of a monotone piece whose ends read past the band on
//!   opposite sides is closed on the surface's metred residual at the
//!   carrier's point ([`closed`], `spline_composite_bracket_side`): its
//!   sign proved at both ends, and the change halved to two adjacent
//!   scalars. The form says the piece holds one crossing; the residual,
//!   which is posed where the root is decided, says where. The bracket's
//!   middle must read ON (`spline_composite_root_on`).
//!
//! **A span end within the band** is read once, here, on the monotone
//! piece that holds it ([`near_end`]), by `f`'s sign there proved
//! against the piece's far side:
//!
//! - **opposite**: the crossing between is located, a crossing like any
//!   other, or the end's meeting where the end reads ON and the crossing
//!   is bracketed within the band's zero of it along the carrier;
//! - **zero**: the end is the meeting, a root at the end;
//! - **the same side**: the piece holds no crossing, so a meeting is
//!   where the surface comes within the band at the end itself
//!   ([`past_the_end`]). The end's point decided off the surface is no
//!   meeting. Read ON, it is the end's meeting only where the root of
//!   the end piece's polynomial continued past the end lies within the
//!   band of the end by a chord bound (the bracket's parameter reach
//!   times the continuation's sup speed); else a window at the end. A
//!   continuation holds no point of the carrier, so no distance read
//!   off it places a meeting past the band;
//! - **unproved** (an interval scalar's straddle): the end's stretch, to
//!   where `f` is proved on the far side so every meeting lies on it,
//!   is a meeting at the end where its chord is within the band, and a
//!   window otherwise (a tangency past the band, a meeting in band
//!   within its gap).
//!
//! Every root found, and every end meeting, is placed against the span's
//! ends by the table's own placement ([`super::super::cross::place`]),
//! so no end is decided twice; the crossings' count is held against the
//! sides of the span's ends read past the band (the parity guard), and
//! a count that disagrees is a kernel fault
//! ([`CompositeRefusal::Contradiction`]), which no reader lays on an
//! operand.

use crate::pcurve_cache::projected::Meters;
use geom::{NurbsCurve3, Surface};
use geom_core::bisect::{Budget, PIECE_BUDGET, Step, bisect_within};
use geom_core::k_stats::{decide, prove};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Sign};

use super::CompositeRefusal;
use crate::curve_face::cross::{Held, Reads, Walked};
use crate::curve_pair::{MeetFault, Span};
use crate::half_angle::SPLITS;
use crate::ladder::{Answering, Rung, climb};
use crate::pcurve_cache::spline_incidence::{Control, refined};
use crate::roots::{Unsettled, touch_or_tangency};

/// A coefficient ratio, metered, against the band.
const PAST_THE_BAND: &str = "spline_composite_past_the_band";
/// The form's distance divisor (the majorant that meters a ratio),
/// proved positive.
const DIVISOR: &str = "spline_composite_divisor";
/// A coefficient of `N′D − ND′`, proved one side of zero.
const SLOPE: &str = "spline_composite_slope";
/// `f` at a halving or an end, proved one side of zero.
const SIDE: &str = "spline_composite_side";
/// A weight coefficient, proved positive.
const WEIGHT: &str = "spline_composite_weight";
/// The surface's residual at a located crossing or an end.
const ROOT_ON: &str = "spline_composite_root_on";
/// A meeting's point against a crease's.
const AT_CREASE: &str = "spline_composite_root_at_crease";
/// A near end's stretch, by its chord.
const STRETCH: &str = "spline_composite_end_stretch";
/// The metred residual at a crossing's bracket end, proved one side.
const BRACKET_SIDE: &str = "spline_composite_bracket_side";

/// **The shortest piece cut**, as a share of the span: `2⁻⁴⁰`. A piece
/// is cut no finer, and one at the floor its readings do not settle
/// refuses ([`Unsettled::Floor`]). Forty halvings of a span's `f64`
/// shadow leave it twelve of its 52 bits, so the floor is met well
/// before the shadow closes on adjacent `f64`s, and the walk refuses on
/// its own floor rather than on the shadow's granularity; a piece that
/// narrow is far below any length the band reads on a curve of unit
/// speed, so nothing a coarser cut would settle is lost to it.
const FLOOR_SHARE: f64 = 1.0 / 1_099_511_627_776.0;

/// **The halvings that close on a crossing** in its monotone piece (and
/// on a stretch's or a continuation's bracket): 64, past the 53 an `f64`
/// shadow can halve before it closes on adjacent `f64`s, which ends
/// each loop first. The count is a backstop that keeps every loop
/// finite, not a precision.
const BISECTIONS: u32 = 64;

/// One piece of the composite: its parameter's ends at the scalar, their
/// `f64` shadow, the numerator's and denominator's Bernstein rows, and
/// the carrier's own homogeneous rows in the chart frame (`w·x`, `w·y`,
/// `w·z`, `w`), which bound its speed over the piece ([`sup_speed`]).
#[derive(Clone)]
struct Piece<T> {
    a: T,
    b: T,
    shadow: (f64, f64),
    num: Vec<T>,
    den: Vec<T>,
    carrier: [Vec<T>; 4],
}

/// An end of a piece, read: definitely past the band on a side, or not,
/// with the band's escalation where the reading fell in its gap.
#[derive(Clone, Copy)]
enum Reading {
    Past(Sign),
    Near(Option<Indeterminate>),
}

impl Reading {
    /// The refusal of a reading the walk needed past the band.
    fn refused(self) -> CompositeRefusal {
        match self {
            Self::Near(gap) => touch_or_tangency(gap, CompositeRefusal::Escalated),
            Self::Past(_) => Unsettled::Tangency.into(),
        }
    }
}

/// What the walk found, before it is placed.
enum Meeting<T> {
    /// A crossing located at the parameter, to be read ON, and the
    /// bracket the residual's sign change was closed on ([`closed`]).
    Crossing(T, Bracket<T>),
    /// A touch at a knot, the two pieces that meet there (every meeting
    /// of theirs lies on them), and the refusal the band's reading there
    /// makes.
    Touch(T, (T, T), CompositeRefusal),
    /// A span end within the band: its meeting, where its point reads ON.
    End(T),
    /// A span end's stretch, from the end to where `f` reads past the
    /// band, that no reading places, and why.
    Stretch((T, T), MeetFault),
    /// A near end whose meeting lies past the end, beyond the band: no
    /// meeting of the span.
    Past,
}

/// **The ring composite's method** for the curve × face table: the
/// span's crossings of `surface`, each read ON it, and a root at each
/// end the band reads there. A piece the walk cannot settle, and a
/// meeting it cannot read, is a window over that piece or that meeting's
/// bracket, the walk reading on past it ([`read`]); a refusal of the
/// whole reading (a composite that does not form, the budget, a fault)
/// is one window over the span. Each fault is
/// [`CompositeRefusal::fault`].
pub(in crate::curve_face) fn method<T: Decide>(
    span: &Span<'_, T>,
    surface: &Surface<T>,
    band: Band,
) -> Walked<T> {
    let params = span.params();
    let geom::Curve3::Nurbs(net) = span.carrier() else {
        return Walked::whole(params, MeetFault::Desync);
    };
    read(net, crate::curve_face::ascending(params), surface, band)
        .unwrap_or_else(|refusal| Walked::whole(params, refusal.fault()))
}

/// The walk over `[t0, t1]` (the module docs).
fn read<T: Decide>(
    net: &NurbsCurve3<T>,
    (t0, t1): (T, T),
    surface: &Surface<T>,
    band: Band,
) -> Result<Walked<T>, CompositeRefusal> {
    let shadow = (t0.value_channel(), t1.value_channel());
    // `!(a < b)` is deliberate: a NaN end refuses.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(shadow.0 < shadow.1) {
        return Err(CompositeRefusal::Unread(
            "the span's ends do not read forward",
        ));
    }
    let (pieces, divisor) = pieces(net, (t0, t1), shadow, surface)?;
    let ends = match (pieces.first(), pieces.last()) {
        (Some(first), Some(last)) => [end_value(first, true), end_value(last, false)],
        _ => return Err(CompositeRefusal::Unread("the span holds no piece")),
    };
    let floor = (shadow.1 - shadow.0) * FLOOR_SHARE;
    let read = |v: T| match decide(PAST_THE_BAND, Margin::of(v / divisor), band) {
        Ok(s @ (Sign::Positive | Sign::Negative)) => Reading::Past(s),
        Ok(Sign::Zero) => Reading::Near(None),
        Err(diag) => Reading::Near(Some(diag)),
    };
    let off = |t: T| -> (Point3<T>, Margin<T>) {
        let p = net.eval(t);
        (p, Margin::of(crate::implicit_residual(surface, p)))
    };
    // The knot at which a piece ended within the band, that piece, and
    // its other end's side: read with the piece that starts there.
    let mut open: Option<(f64, Piece<T>, Sign)> = None;
    let mut meetings: Vec<Meeting<T>> = Vec::new();
    // The pieces the walk could not settle, each a window: every other
    // piece is settled on its own closed interval, so the meetings
    // outside the windows are exactly the ones found.
    let mut windows: Vec<((T, T), MeetFault)> = Vec::new();
    let mut budget = Budget::new(PIECE_BUDGET.saturating_add(pieces.len()));
    let walked = bisect_within(pieces, &mut budget, |piece: Piece<T>| {
        // Whether the piece before is open at this piece's start. One this
        // piece does not read stays open, and is a window where the next
        // piece opens or the walk ends.
        let pending = open.as_ref().is_some_and(|o| o.0 == piece.shadow.0);
        let bounds = (piece.a, piece.b);
        let visit = || -> Result<Step<Piece<T>, CompositeRefusal>, CompositeRefusal> {
            if clear(&piece, &read) {
                return Ok(Step::Settled);
            }
            if slope_row(&piece.num, &piece.den)
                .as_deref()
                .and_then(one_signed)
                .is_none()
            {
                return cut(piece, floor, &read).map(Step::Halve);
            }
            let (ra, rb) = (
                read(end_value(&piece, true)),
                read(end_value(&piece, false)),
            );
            match (ra, rb) {
                (Reading::Past(l), Reading::Past(r)) if l == r => {}
                (Reading::Past(_), Reading::Past(_)) => {
                    let speed = sup_speed(&piece).ok_or(Unsettled::Reach)?;
                    let (t, bracket) = closed(net, surface, (piece.a, piece.b), speed)?;
                    meetings.push(Meeting::Crossing(t, bracket));
                }
                (Reading::Near(_), Reading::Near(_)) => {
                    return cut(piece, floor, &read).map(Step::Halve);
                }
                (Reading::Near(_), Reading::Past(far)) if piece.shadow.0 == shadow.0 => {
                    meetings.push(near_end(&piece, true, far, &off, (net, surface), band)?);
                }
                (Reading::Past(far), Reading::Near(_)) if piece.shadow.1 == shadow.1 => {
                    meetings.push(near_end(&piece, false, far, &off, (net, surface), band)?);
                }
                (Reading::Past(far), Reading::Near(_)) => {
                    // A piece still open was read by none: its run at its
                    // knot is a window. This one opens in its turn.
                    if let Some((_, before, _)) = open.take() {
                        windows.push((
                            (near_run(&before, false, &read), before.b),
                            MeetFault::Unsettled(Unsettled::Tangency),
                        ));
                    }
                    open = Some((piece.shadow.1, piece, far));
                }
                (Reading::Near(_), Reading::Past(far)) => {
                    let Some((_, before, l)) = (if pending { open.take() } else { None }) else {
                        // The piece before this knot read definitely
                        // past the band there, and this one not: they
                        // part only by their rows' rounding.
                        windows.push((
                            (piece.a, near_run(&piece, true, &read)),
                            MeetFault::Unsettled(Unsettled::Tangency),
                        ));
                        return Ok(Step::Settled);
                    };
                    // Every point of the two pieces within the band lies
                    // between their runs at the knot.
                    let run = (
                        near_run(&before, false, &read),
                        near_run(&piece, true, &read),
                    );
                    meetings.push(if l == far {
                        Meeting::Touch(piece.a, run, ra.refused())
                    } else {
                        let (Some(first), Some(second)) = (sup_speed(&before), sup_speed(&piece))
                        else {
                            return Err(Unsettled::Reach.into());
                        };
                        let (t, bracket) = closed(net, surface, run, first.max(second))?;
                        Meeting::Crossing(t, bracket)
                    });
                }
            }
            Ok(Step::Settled)
        };
        match visit() {
            Ok(step) => step,
            // A fault is the reading's, never a stretch's.
            Err(refusal @ CompositeRefusal::Contradiction(_)) => Step::Stop(refusal),
            Err(refusal) => {
                windows.push((bounds, refusal.fault()));
                Step::Settled
            }
        }
    });
    match walked {
        Err(geom_core::bisect::Exhausted) => return Err(Unsettled::Exhausted.into()),
        Ok(Some(refusal)) => return Err(refusal),
        Ok(None) => {}
    }
    if let Some((_, piece, _)) = open {
        windows.push((
            (near_run(&piece, false, &read), piece.b),
            read(end_value(&piece, false)).refused().fault(),
        ));
    }
    // Both ends past the band: the crossings' count has the parity of
    // the ends' sides, an even count where they agree. A count that does
    // not is a reading of this span that came out wrong, a kernel fault.
    // No input reaches it while the walk holds its own invariants: every
    // piece end it reads past the band is decided past it, so adjacent
    // pieces agree on the side at a shared end; a clear piece is one-sided
    // past the band and holds no crossing; a monotone piece holds a
    // crossing exactly where its ends are proved opposite; and every
    // other piece end within the band either locates its crossing or
    // is a window. The guard is the backstop for a
    // walk that breaks one of them, with no seam to inject one. With a
    // window open the count inside it is unknown, and the guard reads
    // nothing.
    if windows.is_empty()
        && let [Reading::Past(start), Reading::Past(stop)] = ends.map(read)
    {
        let crossings = meetings
            .iter()
            .filter(|m| matches!(m, Meeting::Crossing(..)))
            .count();
        if (crossings % 2 == 1) != (start != stop) {
            return Err(CompositeRefusal::Contradiction(
                "the crossings' count disagrees with the sides of the span's ends",
            ));
        }
    }
    let mut walked = settle(net, shadow, band, meetings, &off);
    walked.windows.extend(windows);
    Ok(walked)
}

/// The pieces of a span ([`pieces`]) and the divisor over the net's
/// hull.
type Pieces<T> = (Vec<Piece<T>>, T);

/// The carrier's Bézier pieces over `[t0, t1]`, each with its composite
/// rows, and an upper bound on the form's distance divisor over the
/// net's hull (one on the plane).
fn pieces<T: Decide>(
    net: &NurbsCurve3<T>,
    (t0, t1): (T, T),
    (s0, s1): (f64, f64),
    surface: &Surface<T>,
) -> Result<Pieces<T>, CompositeRefusal> {
    let unread = CompositeRefusal::Unread;
    let super::Chart {
        origin,
        axes: e,
        form,
        meters,
    } = super::chart(surface, |v| v, |v: T| !v.is_poison())?;
    let divisor = divisor(
        meters,
        net.control().iter().map(|&p| {
            let g = p - origin;
            [g.dot(e[0]), g.dot(e[1]), g.dot(e[2])]
        }),
    );
    if !matches!(prove(DIVISOR, Margin::sign_of(divisor)), Ok(Sign::Positive)) {
        return Err(CompositeRefusal::FaceDegenerate(
            "the form's distance divisor is not shown positive",
        ));
    }
    let row: Vec<Control<T>> = net
        .control()
        .iter()
        .zip(net.weights())
        .map(|(&p, &w)| {
            let g = p - origin;
            [g.dot(e[0]) * w, g.dot(e[1]) * w, g.dot(e[2]) * w, w]
        })
        .collect();
    let knots = net.knot_values();
    let p = knots.degree();
    let runs: Vec<T> = knots.breakpoints().collect();
    let row = refined(knots, row)
        .filter(|row| p > 0 && runs.len() >= 2 && row.len() == (runs.len() - 1) * p + 1)
        .ok_or(unread("the carrier does not cut to its Bézier pieces"))?;
    let mut out = Vec::new();
    for (j, ends) in runs.windows(2).enumerate() {
        let (k0, k1) = (ends[0], ends[1]);
        let (v0, v1) = (k0.value_channel(), k1.value_channel());
        if !(v1 > s0 && v0 < s1) {
            continue;
        }
        let mut rows: [Vec<T>; 4] =
            core::array::from_fn(|c| row[j * p..=j * p + p].iter().map(|h| h[c]).collect());
        let (mut a, mut b, mut shadow) = (k0, k1, (v0, v1));
        if v0 < s0 {
            let s = (t0 - a) / (b - a);
            rows = rows.map(|r| split_row(&r, s).1);
            (a, shadow.0) = (t0, s0);
        }
        if v1 > s1 {
            let s = (t1 - a) / (b - a);
            rows = rows.map(|r| split_row(&r, s).0);
            (b, shadow.1) = (t1, s1);
        }
        if !positive(&rows[3]) {
            return Err(unread("a weight of the carrier is not shown positive"));
        }
        // The slope row `N′D − ND′` is the widest product the walk
        // forms, of degree `2d − 1` on a composite of degree `d`: past the
        // exact binomials no product weight is a constant.
        let shadows = rows
            .each_ref()
            .map(|r| r.iter().map(|v| v.value_channel()).collect::<Vec<f64>>());
        let pose = form.pose(
            [&shadows[0], &shadows[1], &shadows[2]],
            &shadows[3],
            |v: T| v.value_channel(),
        );
        let (num, den) = form
            .piece_rows([&rows[0], &rows[1], &rows[2]], &rows[3], pose)
            .filter(|(num, _)| {
                2 * num.len().saturating_sub(1)
                    <= geom_core::spline::derivative::QUOTIENT_MAX_DEGREE + 1
            })
            .ok_or(unread(
                "the composite's degree passes the exact binomials' degree",
            ))?;
        out.push(Piece {
            a,
            b,
            shadow,
            num,
            den,
            carrier: rows,
        });
    }
    if out.is_empty() {
        return Err(unread("the span holds no piece"));
    }
    Ok((out, divisor))
}

/// An upper bound on the form's distance divisor
/// (`projected::Meters::divisor`) over the box of `points` in the chart
/// frame, each term read where it only grows over the box. On the torus
/// the two tube distances are `a² = (ρ − R)² + z²` and
/// `b² = (ρ + R)² + z²`, each at most its greatest over the box's range
/// of `ρ` and `|z|`, and `|x² − r²| ≤ x² + r²`, so the divisor is at most
/// `max((a + r)·(b² + r²), (b + r)·(a² + r²))`: about `8R²r` on a box
/// near the tube, and about `8R³` on one that reaches the axis. One on
/// the plane.
fn divisor<T: Decide>(meters: Meters<T>, points: impl Iterator<Item = [T; 3]>) -> T {
    // Each coordinate's least and greatest over the points.
    let mut lo = [T::zero(); 3];
    let mut hi = [T::zero(); 3];
    for (i, q) in points.enumerate() {
        for k in 0..3 {
            (lo[k], hi[k]) = if i == 0 {
                (q[k], q[k])
            } else {
                (lo[k].min(q[k]), hi[k].max(q[k]))
            };
        }
    }
    let most = |k: usize| hi[k].abs().max(lo[k].abs());
    // The box's distance from the axis, least: zero on a box the axis
    // passes through.
    let least = |k: usize| T::zero().max(lo[k]).max(-hi[k]);
    let rho = (most(0).powi(2) + most(1).powi(2)).sqrt();
    let rho_lo = (least(0).powi(2) + least(1).powi(2)).sqrt();
    let norm = (rho.powi(2) + most(2).powi(2)).sqrt();
    match meters {
        Meters::Plane => T::one(),
        Meters::Cylinder { radius } => rho + radius,
        Meters::Sphere { radius } => norm + radius,
        Meters::Cone { sin, cos, .. } => rho * cos + most(2) * sin,
        Meters::Torus { major, minor } | Meters::Spindle { major, minor } => {
            let z2 = most(2).powi(2);
            let tube = |r: T| ((rho_lo - r).powi(2)).max((rho - r).powi(2)) + z2;
            let (a2, b2) = (tube(major), tube(-major));
            let r2 = minor.powi(2);
            let r = minor.abs();
            ((a2.sqrt() + r) * (b2 + r2)).max((b2.sqrt() + r) * (a2 + r2))
        }
    }
}

/// Whether every coefficient ratio of the piece is decided past the band
/// on one side.
fn clear<T: Decide>(piece: &Piece<T>, read: &impl Fn(T) -> Reading) -> bool {
    let mut side = None;
    for (&n, &d) in piece.num.iter().zip(&piece.den) {
        match read(n / d) {
            Reading::Past(s) if side.is_none_or(|held| held == s) => side = Some(s),
            _ => return false,
        }
    }
    side.is_some()
}

/// The sign every coefficient of the slope row `row` (`N′D − ND′`) is
/// proved to hold (`spline_composite_slope`): `None` where one is not
/// proved strictly signed, or they differ, or there is none.
fn one_signed<T: Decide>(row: &[T]) -> Option<Sign> {
    let mut sign = None;
    for &v in row {
        let s = slope_sign(v)?;
        if sign.is_some_and(|held| held != s) {
            return None;
        }
        sign = Some(s);
    }
    sign
}

/// A slope coefficient `v`'s sign, proved strictly one side of zero
/// (`spline_composite_slope`).
fn slope_sign<T: Decide>(v: T) -> Option<Sign> {
    match prove(SLOPE, Margin::sign_of(v)) {
        Ok(s @ (Sign::Positive | Sign::Negative)) => Some(s),
        _ => None,
    }
}

/// `f` at the piece's start (`at_start`) or end: the ratio of the rows'
/// end coefficients, which a Bernstein row interpolates.
fn end_value<T: Decide>(piece: &Piece<T>, at_start: bool) -> T {
    let pick = |row: &[T]| {
        if at_start { row.first() } else { row.last() }
            .copied()
            .unwrap_or_else(|| unreachable!("a piece's row holds its degree's coefficients"))
    };
    pick(&piece.num) / pick(&piece.den)
}

/// The derivative's Bernstein row over the piece's own unit parameter
/// (whose positive scale changes no sign): `n·(c[i+1] − c[i])`.
fn derivative<T: Decide>(row: &[T]) -> Vec<T> {
    let n = T::integer(row.len().saturating_sub(1));
    row.windows(2).map(|w| n * (w[1] - w[0])).collect()
}

/// `N′D − ND′`, whose sign is `f′`'s (`D > 0`), as one Bernstein row:
/// `None` past the exact binomials' degree, which [`pieces`] refuses
/// before any piece is read.
fn slope_row<T: Decide>(num: &[T], den: &[T]) -> Option<Vec<T>> {
    use geom_core::spline::derivative::row_product as product;
    let left = product(&derivative(num), den)?;
    let right = product(num, &derivative(den))?;
    Some(left.iter().zip(&right).map(|(l, r)| *l - *r).collect())
}

/// De Casteljau's split of `row` at the share `s` of its piece: the rows
/// over the two parts.
fn split_row<T: Decide>(row: &[T], s: T) -> (Vec<T>, Vec<T>) {
    let n = row.len();
    let mut work = row.to_vec();
    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);
    let one_minus = T::one() - s;
    for level in 0..n {
        left.push(work[0]);
        right.push(work[n - 1 - level]);
        for i in 0..n - 1 - level {
            work[i] = work[i] * one_minus + work[i + 1] * s;
        }
    }
    right.reverse();
    (left, right)
}

/// The piece split at the constant share `k`: its two parts, in order.
fn split<T: Decide>(piece: &Piece<T>, k: geom_core::Lit) -> [Piece<T>; 2] {
    let s = T::lit(k);
    let (num_l, num_r) = split_row(&piece.num, s);
    let (den_l, den_r) = split_row(&piece.den, s);
    let halves = piece.carrier.each_ref().map(|r| split_row(r, s));
    let c = at_share(piece, s);
    let (a, b) = piece.shadow;
    let m = a + (b - a) * k.get();
    [
        Piece {
            a: piece.a,
            b: c,
            shadow: (a, m),
            num: num_l,
            den: den_l,
            carrier: halves.clone().map(|h| h.0),
        },
        Piece {
            a: c,
            b: piece.b,
            shadow: (m, b),
            num: num_r,
            den: den_r,
            carrier: halves.map(|h| h.1),
        },
    ]
}

/// The piece's parameter at the share `s`, as the convex combination
/// `a·(1 − s) + b·s`: at an enclosure scalar each end enters once, so a
/// chain of cuts does not widen the ends it inherits.
fn at_share<T: Decide>(piece: &Piece<T>, s: T) -> T {
    piece.a * (T::one() - s) + piece.b * s
}

/// `f` at the constant share `k` of the piece.
fn value_at<T: Decide>(piece: &Piece<T>, k: geom_core::Lit) -> T {
    let s = T::lit(k);
    let at = |row: &[T]| {
        split_row(row, s)
            .0
            .last()
            .copied()
            .unwrap_or_else(|| unreachable!("a piece's row holds its degree's coefficients"))
    };
    at(&piece.num) / at(&piece.den)
}

/// A piece not settled by its readings, cut at the first of [`SPLITS`]
/// where `f` is definitely past the band, its parts in walk order.
fn cut<T: Decide>(
    piece: Piece<T>,
    floor: f64,
    read: &impl Fn(T) -> Reading,
) -> Result<[Piece<T>; 2], CompositeRefusal> {
    let (a, b) = piece.shadow;
    if b - a <= floor {
        return Err(Unsettled::Floor.into());
    }
    // The ladder over the shares: the first share definitely past the
    // band answers, and which one answers is where the piece is cut. A
    // piece within the band at every share runs along the surface here,
    // or crosses it twice within the band.
    let cut_at = climb(Answering::First, SPLITS, |k| {
        let c = a + (b - a) * k.get();
        if !(a < c && c < b) {
            return Rung::Passes;
        }
        match read(value_at(&piece, k)) {
            Reading::Past(_) => Rung::Answers(k),
            Reading::Near(Some(diag)) => Rung::kept(diag),
            Reading::Near(None) => Rung::Passes,
        }
    })
    .into_reading();
    match cut_at {
        Ok(Some(k)) => Ok(split(&piece, k)),
        Ok(None) => Err(touch_or_tangency(None, CompositeRefusal::Escalated)),
        Err(diag) => Err(touch_or_tangency(Some(diag), CompositeRefusal::Escalated)),
    }
}

/// **A crossing's bracket, closed on the metred residual** (`geom-core`
/// README, DL5.2): `lo` and `hi`, which the form shows hold one crossing
/// (one monotone piece, or two that meet at a knot with the same sense),
/// are each proved one side of the surface's residual at the carrier's
/// point (`spline_composite_bracket_side`), on opposite sides, and the
/// residual's sign change between them is bisected to two adjacent
/// scalars ([`sign_change`]; at an enclosure scalar to the nearest
/// parameters either side whose sign is proved). The
/// residual is the surface's own distance, posed where its root is
/// decided (DESIGN `[simple.conditioned]`): the form's sign change is a
/// search step and is not the bracket, since the form, a product of the
/// carrier's coordinates, rounds bands of the band away at `f64` on a
/// far or thin surface. `speed` bounds the carrier's speed over
/// `[lo, hi]`. With the bracket, its middle: the candidate proposed.
///
/// # Errors
///
/// [`CompositeRefusal::Escalated`] where an end's side is not proved,
/// and [`Unsettled::Meter`] where the two ends are proved on one side
/// (the residual parts from the form there by its rounding).
fn closed<T: Decide>(
    net: &NurbsCurve3<T>,
    surface: &Surface<T>,
    (lo, hi): (T, T),
    speed: T,
) -> Result<(T, Bracket<T>), CompositeRefusal> {
    let side = |t: T| {
        prove(
            BRACKET_SIDE,
            Margin::sign_of(crate::implicit_residual(surface, net.eval(t))),
        )
    };
    let left = match (side(lo), side(hi)) {
        (Ok(l @ Sign::Positive), Ok(Sign::Negative))
        | (Ok(l @ Sign::Negative), Ok(Sign::Positive)) => l,
        (Err(diag), _) | (_, Err(diag)) => return Err(CompositeRefusal::Escalated(diag)),
        _ => return Err(Unsettled::Meter { row: BRACKET_SIDE }.into()),
    };
    let (lo, hi) = sign_change(&side, (lo, hi), left);
    let t = geom_core::mid_param(lo, hi);
    Ok((
        t,
        Bracket {
            lo,
            hi,
            speed_hi: speed,
            crosses: true,
        },
    ))
}

/// **The residual's sign change between `lo` and `hi`**, `left` its
/// proved side at `lo` and the other at `hi` ([`closed`]): halved while
/// the side at the halving is proved, the part that holds the change
/// kept. Where a halving's side is not proved (an enclosure scalar's
/// straddle) each end is then moved towards it alone, as far as a
/// parameter whose side is proved, so the two ends are each a parameter
/// read one side and every member's change lies between them. Each loop
/// halves [`BISECTIONS`] times: at `f64` the ends are adjacent before
/// that, and a middle that rounds to an end keeps it.
fn sign_change<T: Decide>(
    side: &impl Fn(T) -> Result<Sign, Indeterminate>,
    (mut lo, mut hi): (T, T),
    left: Sign,
) -> (T, T) {
    let middle = geom_core::mid_param::<T>;
    let mut unproved = None;
    for _ in 0..BISECTIONS {
        let c = middle(lo, hi);
        match side(c) {
            Ok(Sign::Zero) => return (c, c),
            Ok(s) if s == left => lo = c,
            Ok(_) => hi = c,
            Err(_) => {
                unproved = Some(c);
                break;
            }
        }
    }
    let Some(gap) = unproved else {
        return (lo, hi);
    };
    // Each end towards the middle no side was proved at.
    let (mut a, mut b) = (lo, gap);
    for _ in 0..BISECTIONS {
        let c = middle(a, b);
        match side(c) {
            Ok(s) if s == left => a = c,
            _ => b = c,
        }
    }
    let (mut c0, mut d) = (gap, hi);
    for _ in 0..BISECTIONS {
        let c = middle(c0, d);
        match side(c) {
            Ok(s) if s == left.flip() => d = c,
            _ => c0 = c,
        }
    }
    (a, d)
}

/// **The bracket the ring composite's walk proved holds a meeting**
/// ([`closed`]): two parameters about the metred residual's sign change
/// on a stretch the form shows holds one crossing, and an upper bound on
/// the carrier's speed over them. At `f64` they are adjacent; at an
/// enclosure scalar each is a parameter the residual's sign is proved
/// at, so the two together hold every member's root. A span end the walk reads as the meeting is its own bracket,
/// with no sign change (the end's parameter is the model's).
///
/// Only the walk makes one: that the stretch holds one crossing is the
/// form's monotonicity, which a reader cannot read again, so a bracket is
/// never a pair of numbers a caller states. What a reader can read again
/// is the residual's sign at its two ends.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bracket<T> {
    lo: T,
    hi: T,
    speed_hi: T,
    crosses: bool,
}

impl<T: geom_core::Real> Bracket<T> {
    /// The span end `t`, the meeting itself.
    fn end(t: T) -> Self {
        Self {
            lo: t,
            hi: t,
            speed_hi: T::zero(),
            crosses: false,
        }
    }

    /// The two parameters, ascending.
    pub(crate) const fn ends(&self) -> (T, T) {
        (self.lo, self.hi)
    }

    /// Whether the residual changes sign between them: `false` for a
    /// span end's own.
    pub(crate) const fn crosses(&self) -> bool {
        self.crosses
    }

    /// An upper bound on the carrier's length between the two.
    pub(crate) fn length(&self) -> T {
        self.speed_hi * (self.hi - self.lo).abs()
    }

    /// A bracket a row states, as the walk would have closed it on a
    /// carrier of top speed `speed_hi`.
    #[cfg(test)]
    pub(crate) const fn stated(lo: T, hi: T, speed_hi: T) -> Self {
        Self {
            lo,
            hi,
            speed_hi,
            crosses: true,
        }
    }

    /// A span end a row states as the meeting.
    #[cfg(test)]
    pub(crate) fn stated_end(t: T) -> Self {
        Self::end(t)
    }
}

/// **A dual's bracket on its value channel**, for the storing door's
/// dual side alone, as [`crate::half_angle::Bisected`]'s.
impl<B: geom_core::Real, D> Bracket<geom_core::Dual<B, D>>
where
    geom_core::Dual<B, D>: geom_core::Real<Value = B>,
{
    pub(crate) fn on_value_channel(&self) -> Bracket<B> {
        Bracket {
            lo: geom_core::Real::without_tangent(self.lo),
            hi: geom_core::Real::without_tangent(self.hi),
            speed_hi: geom_core::Real::without_tangent(self.speed_hi),
            crosses: self.crosses,
        }
    }
}

/// **The enclosure the door admits a ring composite's crossing inside**
/// (`geom_core::solved::Encloses`): the bracket the walk closed on, its two
/// ends' outer bounds, and the carrier's length over it at its top speed.
/// A span end's own bracket is the end, of length zero.
impl<T: geom_core::Certifies + geom_core::Bounds> geom_core::solved::Encloses for Bracket<T> {
    fn over(&self) -> (f64, f64) {
        let (a, b) = self.ends();
        (a.lo().min(b.lo()), a.hi().max(b.hi()))
    }

    fn length(&self) -> f64 {
        self.length().hi()
    }
}

/// Which half of a piece a halving keeps, or neither (the halving ends
/// there) ([`halved`]).
enum Keep {
    Left,
    Right,
    Neither,
}

/// **The one halving loop**: `piece` cut at its middle, and the half
/// `keep` names kept, until `keep` names neither or the shadow closes on
/// adjacent `f64`s, at most [`BISECTIONS`] times. A continuation's
/// bracket ([`bracket_root`]) and a near end's stretch ([`stretch`])
/// each say what a halving keeps; the loop is theirs alike.
fn halved<T: Decide>(piece: &Piece<T>, keep: impl Fn(&Piece<T>) -> Keep) -> Piece<T> {
    let mut piece = piece.clone();
    for _ in 0..BISECTIONS {
        let (a, b) = piece.shadow;
        let m = geom::bracket_mid((a, b));
        if !(a < m && m < b) {
            break;
        }
        let kept = keep(&piece);
        let [l, r] = split(&piece, HALF);
        piece = match kept {
            Keep::Left => l,
            Keep::Right => r,
            Keep::Neither => break,
        };
    }
    piece
}

/// **A span end within the band**, read on the monotone `piece` that
/// starts (`at_start`) or ends at it, its far end past the band on the
/// side `far` (the module docs).
fn near_end<T: Decide>(
    piece: &Piece<T>,
    at_start: bool,
    far: Sign,
    off: &impl Fn(T) -> (Point3<T>, Margin<T>),
    (net, surface): (&NurbsCurve3<T>, &Surface<T>),
    band: Band,
) -> Result<Meeting<T>, CompositeRefusal> {
    let end = if at_start { piece.a } else { piece.b };
    match prove(SIDE, Margin::sign_of(end_value(piece, at_start))) {
        Ok(s @ (Sign::Positive | Sign::Negative)) if s != far => {
            let speed = sup_speed(piece).ok_or(Unsettled::Reach)?;
            let (t, bracket) = match closed(net, surface, (piece.a, piece.b), speed) {
                Ok(closed) => closed,
                // The residual at the end, within the band, reads the far
                // side's sign: its change is past the end, and the piece
                // holds none of the residual's.
                Err(CompositeRefusal::Unsettled(Unsettled::Meter { row: BRACKET_SIDE })) => {
                    return past_the_end(piece, at_start, far, off, band);
                }
                Err(refusal) => return Err(refusal),
            };
            // A crossing bracketed within the band's zero of the end, by
            // its arc, where the end's own point reads ON, is the end's
            // meeting: read of the end, whichever parameter of the bracket
            // stands for the crossing.
            let (lo, hi) = bracket.ends();
            let reach_to_end = if at_start { hi - end } else { end - lo };
            // Each reading answers only where it is decided zero. One past
            // the band, or in its gap, is not propagated: this arm only
            // adds the end's answer, and without it the crossing is
            // located like any other below and placed against the end
            // for every candidate within its reach (`cross::place`),
            // which is where a reading of the end in the gap refuses.
            let is_zero = |read: Result<Sign, Indeterminate>| match read {
                Ok(Sign::Zero) => true,
                Ok(Sign::Positive | Sign::Negative) | Err(_) => false,
            };
            if is_zero(decide(ROOT_ON, off(end).1, band))
                && is_zero(decide(STRETCH, Margin::of(reach_to_end * speed), band))
            {
                return Ok(Meeting::End(end));
            }
            Ok(Meeting::Crossing(t, bracket))
        }
        Ok(Sign::Zero) => Ok(Meeting::End(end)),
        Ok(_) => past_the_end(piece, at_start, far, off, band),
        Err(_) => {
            let proved = |v: T| matches!(prove(SIDE, Margin::sign_of(v)), Ok(s) if s == far);
            let until = stretch(piece, at_start, proved);
            let window = if at_start { (end, until) } else { (until, end) };
            match decide(
                STRETCH,
                Margin::norm3(net.eval(until) - net.eval(end)),
                band,
            ) {
                Ok(Sign::Zero) => Ok(Meeting::End(end)),
                Ok(_) => Ok(Meeting::Stretch(
                    window,
                    MeetFault::Unsettled(Unsettled::Tangency),
                )),
                // A stretch is no band's reach about one root: its meeting
                // may lie anywhere on it, a meeting in band.
                Err(diag) => Ok(Meeting::Stretch(window, MeetFault::Touch(diag))),
            }
        }
    }
}

/// The shares of a piece's width its polynomial is continued past an end
/// by, tried in order until a continuation reads: the whole width first,
/// then a sixteenth, then a 256th. A long continuation may bend back
/// (lose monotonicity, or its weight's positivity) before it crosses; a
/// shorter one stays monotone over a root a few rounding steps past the
/// end. Three tries, each a power of two so its cut is exact, cover the
/// roots the chord bound can place within the band; a root further out
/// reads a window at the end, never a placement.
const CONTINUATIONS: [geom_core::Lit; 3] = [
    geom_core::lit!(1.0),
    geom_core::lit!(0.0625),
    geom_core::lit!(0.003_906_25),
];

/// The halving's share.
const HALF: geom_core::Lit = geom_core::lit!(0.5);

/// **A near end whose `f` is on the side `far` of the piece's far end**:
/// the piece holds no crossing (`f` is monotone over it and one-signed),
/// so the end's meeting, if there is one, is where the surface comes
/// within the band at the end. Each verdict, and the bound it rests on:
///
/// - the end's point is decided definitely off the surface
///   (`spline_composite_root_on`): no meeting of the span, the piece being
///   one-signed and the end past the band;
/// - the end's point reads ON, and the end piece's polynomial continued
///   past the end ([`continued`]) is proved monotone with its weight row
///   positive and crosses zero within a bracket whose parameter reach,
///   times an upper bound on the continuation's own speed over it
///   ([`sup_speed`]), is decided within the band's zero
///   (`spline_composite_end_stretch`): the end's meeting. The reach times
///   the sup speed bounds the arc, so the chord, from the end to the
///   continuation's point on the surface;
/// - anything else, a window at the end. A continuation's point is no
///   point of the span (past a knot or the domain's end the carrier is
///   another piece or nothing), so no distance read off it places a
///   meeting past the band: that would need a lower bound on a chord,
///   which no reach along a curve that may bend back gives.
fn past_the_end<T: Decide>(
    piece: &Piece<T>,
    at_start: bool,
    far: Sign,
    off: &impl Fn(T) -> (Point3<T>, Margin<T>),
    band: Band,
) -> Result<Meeting<T>, CompositeRefusal> {
    let end = if at_start { piece.a } else { piece.b };
    match decide(ROOT_ON, off(end).1, band) {
        Ok(Sign::Positive | Sign::Negative) => return Ok(Meeting::Past),
        Ok(Sign::Zero) => {}
        Err(diag) => return Ok(Meeting::Stretch((end, end), MeetFault::Escalated(diag))),
    }
    let tangency = Meeting::Stretch((end, end), MeetFault::Unsettled(Unsettled::Tangency));
    for k in CONTINUATIONS {
        let beyond = continued(piece, at_start, k);
        if !positive(&beyond.carrier[3])
            || slope_row(&beyond.num, &beyond.den)
                .as_deref()
                .and_then(one_signed)
                .is_none()
        {
            continue;
        }
        // Its far end proved past zero on the other side: it crosses.
        match prove(SIDE, Margin::sign_of(end_value(&beyond, at_start))) {
            Ok(s @ (Sign::Positive | Sign::Negative)) if s != far => {}
            _ => continue,
        }
        let left = if at_start { far.flip() } else { far };
        let bracket = bracket_root(&beyond, left);
        let reach = if at_start {
            end - bracket.a
        } else {
            bracket.b - end
        };
        let Some(speed) = sup_speed(&beyond) else {
            continue;
        };
        return Ok(match decide(STRETCH, Margin::of(reach * speed), band) {
            Ok(Sign::Zero) => Meeting::End(end),
            Ok(_) => tangency,
            Err(diag) => Meeting::Stretch((end, end), MeetFault::Escalated(diag)),
        });
    }
    Ok(tangency)
}

/// **The piece's polynomial continued past its start (`at_start`) or its
/// end** by the share `k` of its width: every row over
/// `[a − k·(b − a), a]` or `[b, b + k·(b − a)]`, by de Casteljau's split
/// at a share outside `[0, 1]`, which the polynomial identity holds at
/// every share.
fn continued<T: Decide>(piece: &Piece<T>, at_start: bool, k: geom_core::Lit) -> Piece<T> {
    let (sa, sb) = piece.shadow;
    let w = sb - sa;
    let width = piece.b - piece.a;
    let kk = T::lit(k);
    let rows = |row: &[T]| -> Vec<T> {
        if at_start {
            // Over `[a − k·w, b]`, then its part before `a`.
            let (_, right) = split_row(row, -kk);
            let share = kk / (T::one() + kk);
            split_row(&right, share).0
        } else {
            // Over `[a, b + k·w]`, then its part past `b`.
            let (left, _) = split_row(row, T::one() + kk);
            let share = T::one() / (T::one() + kk);
            split_row(&left, share).1
        }
    };
    let (a, b, shadow) = if at_start {
        (piece.a - width * kk, piece.a, (sa - w * k.get(), sa))
    } else {
        (piece.b, piece.b + width * kk, (sb, sb + w * k.get()))
    };
    Piece {
        a,
        b,
        shadow,
        num: rows(&piece.num),
        den: rows(&piece.den),
        carrier: piece.carrier.each_ref().map(|r| rows(r)),
    }
}

/// **The crossing's bracket on a monotone piece** whose `f` changes sign,
/// `left` its side at the piece's start: halved while `f`'s side at the
/// halving is proved, the part that holds the sign change kept. It reads
/// nothing but the piece's own rows, so it serves a continuation, which
/// holds no point of the carrier.
fn bracket_root<T: Decide>(piece: &Piece<T>, left: Sign) -> Piece<T> {
    halved(piece, |p| {
        match prove(SIDE, Margin::sign_of(value_at(p, HALF))) {
            Ok(s @ (Sign::Positive | Sign::Negative)) if s == left => Keep::Right,
            Ok(Sign::Positive | Sign::Negative) => Keep::Left,
            _ => Keep::Neither,
        }
    })
}

/// **An upper bound on the carrier's speed over the piece**, per unit of
/// its parameter: with `C = P/w`, `C′ = (P′w − Pw′)/w²`, each numerator
/// row's coefficient hull bounds its coordinate (the convex-hull
/// property), and the least weight coefficient bounds `w` from below
/// (`w` lies in the hull of its own coefficients). Over the piece's own
/// unit share, divided by the piece's width. `None` where a weight
/// coefficient is not proved positive.
fn sup_speed<T: Decide>(piece: &Piece<T>) -> Option<T> {
    use geom_core::spline::derivative::row_product as product;
    let w = &piece.carrier[3];
    if !positive(w) {
        return None;
    }
    let dw = derivative(w);
    let mut sum = T::zero();
    for coordinate in &piece.carrier[..3] {
        let left = product(&derivative(coordinate), w)?;
        let right = product(coordinate, &dw)?;
        let most = left
            .iter()
            .zip(&right)
            .map(|(l, r)| (*l - *r).abs())
            .fold(T::zero(), T::max);
        sum = sum + most.powi(2);
    }
    let least = w.iter().copied().fold(w[0], T::min);
    Some(sum.sqrt() / least.powi(2) / (piece.b - piece.a).abs())
}

/// Whether every coefficient of `row` is proved positive
/// (`spline_composite_weight`).
fn positive<T: Decide>(row: &[T]) -> bool {
    !row.is_empty()
        && row
            .iter()
            .all(|&w| matches!(prove(WEIGHT, Margin::sign_of(w)), Ok(Sign::Positive)))
}

/// **How far a near end's stretch runs** along the monotone `piece`
/// that starts (`at_start`) or ends at it: the parameter, found by
/// halving, past which `f` is proved on its far side (`proved`). `f` is
/// monotone over the piece, so every meeting of it lies on the stretch.
fn stretch<T: Decide>(piece: &Piece<T>, at_start: bool, proved: impl Fn(T) -> bool) -> T {
    let run = halved(piece, |p| {
        if proved(value_at(p, HALF)) == at_start {
            Keep::Left
        } else {
            Keep::Right
        }
    });
    if at_start { run.b } else { run.a }
}

/// **A monotone piece's run within the band at its start (`at_start`) or
/// its end**, whose other end reads past the band: the parameter, found
/// by halving ([`stretch`]), from which on towards that other end `f` is
/// decided past the band. `f` is monotone over the piece, so every point
/// of it within the band, and every meeting, lies on the run.
fn near_run<T: Decide>(piece: &Piece<T>, at_start: bool, read: &impl Fn(T) -> Reading) -> T {
    stretch(piece, at_start, |v| matches!(read(v), Reading::Past(_)))
}

/// **The meetings found, each read**: against the creases (where the
/// carrier has no tangent), then ON the surface. A crossing must read
/// ON; an end reads ON (a root at the end), off (no meeting), or in the
/// band's gap (a window at the end). A crossing or a touch that does not
/// read is a window over its bracket, which holds it. Each root is the
/// walk's proposal, with its bracket (an end's is the end itself); they
/// are placed against the span's ends and each other by the table
/// ([`Walked`]'s reader).
fn settle<T: Decide>(
    net: &NurbsCurve3<T>,
    (s0, s1): (f64, f64),
    band: Band,
    meetings: Vec<Meeting<T>>,
    off: &impl Fn(T) -> (Point3<T>, Margin<T>),
) -> Walked<T> {
    let creases: Vec<Point3<T>> = net
        .knot_values()
        .crease_values()
        .into_iter()
        .filter(|u| {
            let v = u.value_channel();
            s0 < v && v < s1
        })
        .map(|u| net.eval(u))
        .collect();
    let mut walked = Walked::searched();
    'meetings: for meeting in meetings {
        let (t, bracket) = match &meeting {
            Meeting::Crossing(t, bracket) => (*t, *bracket),
            // An end's parameter is the model's own, with no other
            // candidate; a touch is read at its knot.
            Meeting::Touch(t, _, _) | Meeting::End(t) => (*t, Bracket::end(*t)),
            Meeting::Stretch(window, fault) => {
                walked.windows.push((*window, *fault));
                continue;
            }
            Meeting::Past => continue,
        };
        // A touch's window is the two runs that hold it.
        let held = match &meeting {
            Meeting::Touch(_, run, _) => *run,
            _ => bracket.ends(),
        };
        let along = Held::Composite(bracket).along();
        let (p, on) = off(t);
        for &crease in &creases {
            let refusal: CompositeRefusal = match decide(AT_CREASE, Margin::norm3(p - crease), band)
            {
                Ok(Sign::Zero) => Unsettled::Crease.into(),
                // Apart from the crease at every parameter that reads ON,
                // or its place against the crease is not read.
                Ok(_) => match along.decide_every(AT_CREASE, p - crease, band) {
                    Ok(Reads::Apart) => continue,
                    Ok(Reads::Within | Reads::Neither) => Unsettled::Reach.into(),
                    Err(diag) => CompositeRefusal::Escalated(diag),
                },
                Err(diag) => CompositeRefusal::Escalated(diag),
            };
            walked.windows.push((held, refusal.fault()));
            continue 'meetings;
        }
        if let Meeting::Touch(_, _, refusal) = meeting {
            walked.windows.push((held, refusal.fault()));
            continue;
        }
        match (decide(ROOT_ON, on, band), &meeting) {
            (Ok(Sign::Zero), _) => walked.propose(t, bracket),
            (Ok(_), Meeting::End(_)) => {}
            (Ok(_), _) => walked.windows.push((
                held,
                MeetFault::Unsettled(Unsettled::Meter { row: ROOT_ON }),
            )),
            (Err(diag), Meeting::End(_)) => {
                walked.windows.push(((t, t), MeetFault::Escalated(diag)));
            }
            (Err(diag), _) => walked
                .windows
                .push((held, CompositeRefusal::Escalated(diag).fault())),
        }
    }
    walked
}
