//! **The half-angle ladder, and the subdivision that answers**: the
//! certified real roots, round a whole turn, of a residual along a conic
//! that is a trigonometric polynomial in the conic's own angle. The
//! caller (a "door") forms the residual's polynomial along the conic
//! ([`geom::ConicPoly`]) and names its rows; what this answers is a value or a typed refusal
//! ([`RootRefusal`]), and the caller's own decision and error
//! vocabulary wrap it.
//!
//! A residual that is a trigonometric polynomial `F(θ)` of degree TWO —
//! a circle against a torus's implicit, or against a cylinder wall it is
//! tilted to, an ellipse against a sphere or a wall — has at most four
//! roots round the turn. [`half_angle_roots_past`] answers it with
//! [`certified_subdivision`], decided on the residual itself in the
//! band's own metres (its docs: Taylor bounds on pieces, each piece
//! clear or monotone, each root bisected and read ON the surface, a
//! tangency refused typed, [`crate::roots::RootRefusal`]).
//! [`certified_subdivision_touching`] is the same walk, placing a touch
//! on a convex piece where the plain walk refuses one.
//!
//! The subdivision is not bound to degree two: a residual of degree `N`
//! (at most [`MAX_DEGREE`]) has at most `2N` roots, and its Taylor
//! bounds read every degree up to `N`. An ellipse against a
//! torus's implicit is of degree four, an octic in the half-angle with no
//! ladder, and it goes to the subdivision alone with a root-slack meter
//! ([`RootSlack`]).
//!
//! **The ladder runs first, for its escalations only.** Under the
//! tangent half-angle `t = tan(φ/2)`, `F·(1 + t²)²` is a quartic in `t`,
//! which the certified quartic ladder ([`crate::quartic`]) decides; an in-band
//! sign it meets escalates ([`RootRefusal::Escalated`]), and that `Err` is
//! all [`half_angle_roots_past`] keeps. Its answers are dropped: they are
//! decided in its root variable `τ`, arc length only to first order
//! about the anchor (and along an ellipse only up to the ratio of its
//! semi-axes), and measured, it placed roots fifteen zero bands off the
//! wall, certified a `Miss` for definite crossings and for grazes inside
//! the band, and answered `CountDisagrees` across definite crossings
//! (`work/germ/the-half-angle-ladder-certifies-in-band-configurations.md`).
//! That its escalations are still read in that metric is filed
//! (`work/hone/half-angle-ladder-escalates-in-its-own-metric.md`).
//!
//! **The pole, and why it must be well conditioned.** `φ = θ − θₐ` is
//! measured from an anchor `θₐ`, and the map covers every `θ` except its
//! pole `θₐ + π`; the quartic's leading coefficient is `F` there. A pole
//! near a root puts a root near `t = ∞` and the monic coefficients grow
//! like the inverse of that distance (review of PR 3375), which would
//! make the ladder's escalations spurious. So an anchor is used only
//! when its pole passes two decisions:
//!
//! - **pole** — the residual there is definitely non-zero (it shares
//!   `F`'s sign);
//! - **conditioning** — `|F(pole)| ≥ κ·A` with
//!   `A = |c₀| + |(c₁, s₁)| + |(c₂, s₂)|`, which bounds `|F|` everywhere
//!   and `|F′|` by `2A`: every root is then at least `κ/2` radians from
//!   the pole, and the monic coefficients are at most `6/κ`. Metered as
//!   the arc length `ρ·(|F(pole)| − κA)/A`, `ρ` the carrier's least
//!   speed; `κ = 1/16`.
//!
//! Some anchor among 32 evenly spaced ones always passes unless `F ≡ 0`:
//! by Parseval and Cauchy–Schwarz `|F|` reaches `A/√5 ≈ 0.45A`
//! somewhere, and within `π/32` of there it is still at least
//! `0.45A − 2A·π/32 ≈ 0.25A > κA`.
//!
//! **Units.** The ladder's root variable is the LENGTH `τ = 2ρ·t`; its
//! lever, the length its roots spread over, is each door's own.
//!
//! # The form's noise
//!
//! `F`'s coefficients are sums of terms much larger than `F` where the
//! crossings live, so at `f64` their rounding is an error in `F` of about
//! `u·T` (`T` a bound on the terms' magnitudes, [`geom_core::SHORT_CHAIN_ULPS`] of them
//! charged): `noise`, a residual error of `noise / f_per_metre` metres,
//! `f_per_metre` the door's floor on `|F|` per metre of residual. The
//! subdivision reads each Taylor term with the bound that holds at its
//! point ([`Terms::Poly`], [`geom::ConicPoly::jet_at`]), or the door's
//! own jet ([`Terms::Local`]): `F` and its derivatives read at the
//! carrier point, each charged its own rounding, and a bound on `|F⁗|`
//! of the door's own. A rounding estimate on `f64`, run on every
//! scalar; the `Interval` lane carries its own enclosure.
//!
//! The ladder meters the same noise before it runs: a reading definitely
//! past the band keeps it from running, and any other — one in the band's
//! gap, or none — lets it run, because all it can add is an escalation.
//! The rounding of its own later stages (the anchor rotation, the pole
//! division, the rescale, the depression) is left to its band decisions.

pub use crate::rows::{HalfAngleRows, SubdivisionRows, TouchRows};
use geom_core::bisect::{Step, bisect};
use geom_core::decision::Escalation;
use geom_core::k_stats::{Wanting, decide};
use geom_core::ladder::{Answering, Climb, Rung, climb, decided};
use geom_core::period::Period;
use geom_core::{Band, Decide, Indeterminate, Margin, Real, Rounded, Sign};

use crate::piece::{Ends, Side, Taylor, sign_change};
use crate::quartic::depressed_quartic_roots;
use crate::roots::{RootFault, RootRefusal, Roots, Unsettled, touch_or_tangency};

geom_core::decisions! {
    /// What the half-angle ladder reads of its own bisections and roots.
    pub enum HalfAngleRead {
        /// A root's own slope has room to place it by.
        SlopeRoom,
        /// The residual's side at a halving of a root's bracket.
        BisectedSide,
        /// The slope's side at a halving towards a touch's turn.
        TurnSlope,
        /// A piece that was refused lies off the arc asked about.
        RefusedOffArc,
    }
}

/// The highest degree [`certified_subdivision`] reads: a conic against a
/// torus ([`crate::ConicTorusForm`]).
// work-bound: unspendable — no loop: a degree
pub const MAX_DEGREE: usize = 4;

/// What [`certified_subdivision`] answers about a residual round the
/// whole turn (a door's wrapper reads only its arc of it, so its `Miss`
/// is a miss of the arc): [`Roots::Miss`], or a
/// certified count (even, at most twice the residual's degree) of
/// carrier parameters `θ`, each within `π` of the arc's midpoint
/// ([`geom_core::period::Period::near`]). A
/// trigonometric residual is never read as a zero constant here, so it
/// has no [`Roots::On`] arm.
pub type TrigRoots<T> = Roots<T, { 2 * MAX_DEGREE }>;

/// Where [`certified_subdivision`] works: the arc `[t0, t1]` its roots
/// are reported about, the carrier's top speed `|C′|` (metres per
/// radian), and `F`'s units per metre of the residual `residual` reads:
/// `f_per_metre`, a FLOOR on `|F| / |residual|` (which turns the
/// ladder's noise into metres, [`HalfAngleFrame::noise_reading`]), and
/// `f_per_metre_hi`, a CEILING on it wherever `|residual|` is below
/// `residual_reach`, so that `|residual| ≥ min(residual_reach,
/// |F| / f_per_metre_hi)` everywhere — the lower bound a clear piece is
/// read in. A door whose `F` IS that residual passes exactly `1` for
/// both ratios and no reach (`None`: the ceiling holds everywhere).
pub struct SubdivisionFrame<T> {
    /// The arc's start.
    pub t0: T,
    /// The arc's end.
    pub t1: T,
    /// The carrier's top speed, metres per radian.
    pub speed_hi: T,
    /// The floor on `|F| / |residual|`.
    pub f_per_metre: T,
    /// The ceiling on `|F| / |residual|` below `residual_reach`.
    pub f_per_metre_hi: T,
    /// Where the ceiling stops holding; `None`, everywhere.
    pub residual_reach: Option<T>,
}

/// **What [`certified_subdivision`] reads `F` from.**
#[derive(Clone, Copy)]
pub enum Terms<'a, T: geom_core::Real> {
    /// The polynomial along the conic ([`geom::ConicPoly`]): each Taylor
    /// term read at the point with the bound that holds there, and
    /// `|F⁗|` bounded by its coefficients ([`geom::ConicPoly::fourth_bound`]).
    Poly(&'a geom::ConicPoly<T>),
    /// `F` read at the carrier point by the door's own jet ([`Local`]).
    Local(Local<'a, T>),
}

/// **`F` read locally**: its jet at a carrier parameter, how `|F⁗|` is
/// bounded ([`Fourth`]), and the degree `F` has as a trigonometric
/// polynomial (at most four), which bounds the roots round the turn. A
/// reading of the true `F` that does not pass through harmonics, so
/// posing `F` about a far origin charges it nothing.
#[derive(Clone, Copy)]
pub struct Local<'a, T> {
    /// `F`, `F′`, `F″` and `F‴` at a parameter ([`LocalJet`]).
    pub at: LocalJet<'a, T>,
    /// How `|F⁗|` is bounded: over every angle, or per piece.
    pub fourth: Fourth<'a, T>,
    /// `F`'s degree.
    pub degree: u8,
}

/// **How a door bounds `|F⁗|`** ([`Local::fourth`]).
#[derive(Clone, Copy)]
pub enum Fourth<'a, T> {
    /// One bound over every angle.
    Everywhere {
        /// The bound on `|F⁗|`.
        bound: T,
        /// A ceiling on `|F| / |residual|` over each piece `[m − w, m + w]`,
        /// `per_metre(m, w)`, read in place of the frame's
        /// `f_per_metre_hi`; `None`, the frame's.
        per_metre: Option<&'a dyn Fn(T, T) -> T>,
    },
    /// A bound per piece ([`PerPiece`]), the frame's ceiling on `|F|` per
    /// metre read on every piece.
    PerPiece(PerPiece<'a, T>),
}

/// **A bound on `|F⁗|` over each piece** `[m − w, m + w]`, `over(m, w)`,
/// or `None` where the piece may reach where `F`'s jet is not read (a
/// spine its reading divides by): such a piece is decided on its value
/// alone, `|F|` moving at most `slope_hi` per radian, and is clear or
/// cut, never read monotone.
#[derive(Clone, Copy)]
pub struct PerPiece<'a, T> {
    /// The piece's bound, or `None`.
    pub over: &'a dyn Fn(T, T) -> Option<T>,
    /// A bound on `|F′|` everywhere.
    pub slope_hi: T,
}

/// `F` and its first three derivatives at a carrier parameter, each
/// with a bound on its rounding ([`Local`]).
pub type Jet<'a, T> = dyn Fn(T) -> [Rounded<T>; 4] + 'a;

/// **How a door reads `F`'s jet** ([`Local::at`]).
#[derive(Clone, Copy)]
pub enum LocalJet<'a, T> {
    /// Each term with a bound on its rounding, which the walk's Taylor
    /// bounds charge.
    Charged(&'a Jet<'a, T>),
    /// Each term's value as read, with no claim about its rounding: the
    /// walk reads the values alone (`crates/geom-core/README.md` DL5.2).
    /// A walk with a root-slack meter or a touch reader charges a jet's
    /// rounding, and refuses this one as [`RootFault::UnchargedJet`].
    Read(&'a dyn Fn(T) -> [T; 4]),
}

/// **The root-slack meter** a caller of [`certified_subdivision`] may
/// hand it: `residual`, the surface's residual (metres) at a carrier
/// parameter carried with a running bound on its own rounding, and
/// `f_per_metre_hi`, a CEILING on `|F| / |residual|` near the surface
/// (where a root the band reads ON it lies). A caller may instead read
/// `F` itself (in `F`'s units, the circle × torus door's quartic in m⁴)
/// and pass a ceiling of `1`: the reading then bounds the true `|F|` at
/// the root directly, and every "metres of residual" below reads as
/// `F`'s units.
///
/// A root located on its monotone piece is off the true one by at most
/// `|residual(θ)| + error` metres of residual — the reading's own
/// magnitude plus the bound on its rounding — over the residual's least
/// slope where the true root can be, which is at least `F`'s least slope
/// there over `f_per_metre_hi`. That slope is read on a window about the
/// root twice the slack it gives (Taylor about the root; the window is
/// used only when the root's own slope clears its bound and that slack
/// fits inside it), else on the whole piece, which holds the true root:
/// a piece can pass the monotone test with a least slope barely above
/// zero. At the carrier's top speed that is an
/// arc length,
/// and it must be definitely inside the band under `row`, or the span
/// and trim decisions the caller makes on the root are made on the wrong
/// point; an unreadable reading refuses too. A first-order bound, as the
/// running bound is.
pub struct RootSlack<'a, N, T> {
    /// The row the slack is decided under.
    pub row: N,
    /// The surface's residual, with a running bound on its rounding.
    pub residual: &'a dyn Fn(T) -> Rounded<T>,
    /// The ceiling on `|F| / |residual|` near the surface.
    pub f_per_metre_hi: T,
}

/// The roots and touches [`certified_subdivision_touching`] certifies:
/// `roots` as [`certified_subdivision`]'s, and `touches` the double
/// roots it placed, each standing for every root of `F` on its piece.
pub struct Touching<T> {
    /// The simple roots.
    pub roots: TrigRoots<T>,
    /// The touches, each with its spread.
    pub touches: Vec<Touch<T>>,
    /// Whether these are the turn's, or only the arc's `[t0, t1]`: a piece
    /// that lies clear of the arc was refused, and nothing is said of it.
    pub whole: bool,
}

/// **A touch the subdivision placed** ([`certified_subdivision_touching`]):
/// the parameter it is reported at, and how far in that parameter it can
/// lie from the extremum's own.
///
/// `at` is the midpoint of a bisection bracket on `F′`, and `G″ ≥ c > 0`
/// on the piece, read. So `|G′(θ*) − G′(θ_ext)| ≥ c·|θ* − θ_ext|`, and
/// since `G′(θ_ext) = 0`, `θ*` lies within `(|G′(θ*)| + e₁)/c` of the
/// extremum, `e₁` the bound on `F′`'s rounding: the `spread`. Two
/// readings of one `F` therefore place the touch within twice that of
/// each other, which the reader takes to metres at the carrier's speed
/// there and holds to its band
/// (`work/onecopy/touch-point-spread.md`). Read with the operands swapped,
/// `F` is the other carrier's, and its point lies from this one's by up
/// to twice the spread and the carriers' gap there (at most the zero
/// band).
#[derive(Clone, Copy, Debug)]
pub struct Touch<T> {
    /// The touch's parameter, within `π` of the arc's midpoint.
    pub at: T,
    /// How far in the parameter the reported point can lie from the
    /// extremum's.
    pub spread: T,
    /// The parameters either side of the touch where the residual reads
    /// [`clear_of_a_touch`], the lower first: the ends of the convex piece
    /// where it does not reach that. The piece holds no other touch or root.
    /// They are on [`Self::at`]'s own turn, moved by the count that moves it,
    /// so `at` lies between them.
    pub clear: (T, T),
    /// Whether the residual is positive off the touch, and not negative.
    pub above: bool,
}

/// How far apart two touching curves stand where they are read as parted
/// (`curve_pair::Parting`): twice the band's escalation, so that a decision
/// of the gap there is clear of the band's edge.
pub(crate) fn clear_of_a_touch<T: Decide>(band: Band) -> T {
    band.escalate_width().at::<T>() * T::integer(2)
}

/// `F·(1 + t²)²` in `t = tan((θ − anchor)/2)`, low coefficient first:
/// the ladder's quartic, its half-angle coefficients formed about the
/// candidate anchor ([`geom::ConicPoly::half_angle_about`]) from a
/// polynomial along the conic of degree at most two. A polynomial of
/// degree below two is lifted to two by the `(1 + t²)` it was formed
/// without.
fn quartic_about<T: geom_core::Real>(f: &geom::ConicPoly<T>, anchor: T) -> [T; 5] {
    let a = f.half_angle_about(anchor);
    match f.degree() {
        0 => [a[0], T::zero(), T::from_f64(2.0) * a[0], T::zero(), a[0]],
        1 => [a[0], a[1], a[0] + a[2], a[1], a[2]],
        _ => [a[0], a[1], a[2], a[3], a[4]],
    }
}

/// Where [`half_angle_roots_past`] works: the subdivision's frame (`walk`)
/// and its local reading of `F` where the door has one (`jet`),
/// the carrier's least speed `|C′|` (a circle's radius; an ellipse's
/// semi-minor axis; the top speed is `walk`'s), the ladder's `lever`
/// (a length), and `noise`, a bound on the `f64` evaluation error of the
/// ladder's form (in `F`'s units), which the ladder's noise meter reads.
pub struct HalfAngleFrame<'a, T> {
    /// The subdivision's frame.
    pub walk: SubdivisionFrame<T>,
    /// `F` read locally for the subdivision, where the door has it
    /// ([`Local`]); the ladder reads its form either way.
    pub jet: Option<Local<'a, T>>,
    /// The carrier's least speed.
    pub speed_lo: T,
    /// The length the ladder's roots spread over.
    pub lever: T,
    /// The bound on the ladder's form's `f64` evaluation error, in `F`'s
    /// units.
    pub noise: T,
}

impl<T: Decide> HalfAngleFrame<'_, T> {
    /// The ladder's noise meter's reading: its form's evaluation
    /// error, `noise / f_per_metre`, in metres of residual.
    pub fn noise_reading(&self) -> T {
        self.noise / self.walk.f_per_metre
    }
}

/// The conditioning floor `κ` (module docs): the pole's `|F|` must be at
/// least this share of `F`'s amplitude bound.
const POLE_CONDITIONING: f64 = 1.0 / 16.0;

/// How many evenly spaced poles round the carrier the anchor search may
/// try (module docs: 32 is what makes some candidate always pass
/// [`POLE_CONDITIONING`]).
// work-bound: unspendable — every pole is tried before the search gives up, and which quartic is read turns on how many
const POLE_CANDIDATES: u32 = 32;

/// [`half_angle_roots_past`]'s ladder: the quartic in the tangent half-angle
/// (module docs). It answers nothing but an escalation (the `Err`): its
/// quartic's count and roots are not read, and [`certified_subdivision`]
/// decides the roots in the residual's own metres.
#[allow(clippy::too_many_lines)] // the anchor search and the quartic, one walk
fn ladder_roots<N: geom_core::decision::Names, T: Decide>(
    f: &geom::ConicPoly<T>,
    residual: &impl Fn(T) -> T,
    frame: &HalfAngleFrame<'_, T>,
    rows: &HalfAngleRows<N>,
    band: Band,
) -> Result<(), Indeterminate> {
    let HalfAngleFrame {
        walk: SubdivisionFrame { t0, t1, .. },
        speed_lo,
        lever,
        ..
    } = *frame;
    // **The noise meter** (module docs, "The form's noise"): where
    // the form's evaluation error, `noise / f_per_metre` metres, is
    // definitely past the band's escalation threshold, the ladder does
    // not run, so it cannot escalate on its own rounding; the
    // subdivision, which charges that noise, answers alone. A reading in
    // the gap, or none, runs it: it answers nothing, so running it can
    // only refuse. The stages after it (rotation, pole division, rescale,
    // depression, discriminant) round again; those are left to the
    // ladder's own band decisions, which is the premise the module docs
    // state.
    match decide(rows.noise(), Margin::of(frame.noise_reading()), band) {
        Ok(Sign::Positive) => return Ok(()),
        // discard: not-a-search — the noise meter's reading in the gap runs the ladder, which then
        // reads (and keeps) its own margins; no search passes over it.
        Ok(Sign::Zero | Sign::Negative) | Err(_) => {}
    }
    let two = T::from_f64(2.0);
    let four = T::from_f64(4.0);
    let amplitude = f.sup();
    let mid = (t0 + t1) / two;
    // An arc length that must be a LOWER bound (the root variable, the
    // conditioning margin) is metered at `speed_lo`; one that must be an
    // UPPER bound (a root's slack) at `speed_hi`.
    let scale = two * speed_lo;
    // The candidate anchors: the arc's midpoint first (its pole is the
    // antipode), then every `τ/32` step either side of it, nearest
    // first — so a pole off the arc is preferred and a pole inside it
    // (certified not a root by the residual decision) is used only when
    // none off it is well conditioned. Thirty-two steps are what make
    // the list complete: some candidate always passes the conditioning
    // floor unless `F` is identically zero (module docs).
    let step = T::tau() / T::integer(POLE_CANDIDATES);
    let shifts = (0..=POLE_CANDIDATES / 2).flat_map(|k| {
        let k = T::integer(k);
        [step * k, T::zero() - step * k]
    });
    // `k = 0` yields the zero shift twice; the second copy is dropped.
    // The search is the ladder ([`climb`]) whose answer is the first
    // candidate whose pole reads apart from a root and well conditioned:
    // which candidate answers chooses the quartic read, so a candidate in
    // band ahead of it stays live ([`Answering::First`]). Where none
    // answers, the ladder answers nothing and the subdivision answers
    // alone, so a kept candidate is no refusal.
    let climbed = climb(Answering::First, shifts.skip(1), |shift| {
        let anchor = mid + shift;
        // The pole decided apart from a root goes on; a root passes.
        let pole = Margin::of(residual(anchor + T::pi()));
        match decided(rows.pole(), pole, band) {
            Ok(d) if d.sign == Sign::Zero => return Rung::Passes,
            Ok(_) => {}
            Err(kept) => return kept.into(),
        }
        // `F·(1 + t²)²` in `t = tan(φ/2)`, low coefficient first,
        // formed about the anchor.
        let a = quartic_about(f, anchor);
        let lead = a[4];
        // A pole conditioned past the floor goes on; one at or under it
        // passes.
        let conditioning = Margin::over_lever(
            speed_lo * (lead.abs() - T::from_f64(POLE_CONDITIONING) * amplitude),
            amplitude,
        );
        match decided(rows.conditioning(), conditioning, band) {
            Ok(d) if d.sign == Sign::Positive => {}
            Ok(_) => return Rung::Passes,
            Err(kept) => return kept.into(),
        }
        // Monic in `τ = 2ρ·t` (a length): `τ⁴ + B τ³ + C τ² + D τ + E`.
        let b3 = scale * a[3] / lead;
        let c2m = scale.powi(2) * a[2] / lead;
        let d1 = scale.powi(3) * a[1] / lead;
        let e0 = scale.powi(4) * a[0] / lead;
        // Depress by `τ = y − B/4`.
        let p = c2m - T::from_f64(3.0) * b3.powi(2) / T::from_f64(8.0);
        let q = d1 - b3 * c2m / two + b3.powi(3) / T::from_f64(8.0);
        let s = e0 - b3 * d1 / four + b3.powi(2) * c2m / T::from_f64(16.0)
            - T::from_f64(3.0) * b3.powi(4) / T::from_f64(256.0);
        // Its answer is not read (the subdivision answers); an in-band
        // sign it meets is the door's escalation. A repeated root it reads
        // is dropped with its count, as is its `CountDisagrees`, unlike
        // the line × torus door's, where the quartic's coefficients are
        // the residual's own and a disagreement is a classification
        // invariant: here they come
        // through the anchor rotation, pole division and rescale, whose
        // rounding nothing meters (module docs), and the module docs
        // record it disagreeing across definite crossings.
        Rung::Answers(
            match depressed_quartic_roots(p, q, s, lever, rows.quartic(), band) {
                Err(RootRefusal::Escalated(diag)) => Err(diag),
                Ok(_)
                | Err(RootRefusal::Touch(_) | RootRefusal::Unsettled(_) | RootRefusal::Fault(_)) => {
                    Ok(())
                }
            },
        )
    });
    match climbed {
        Climb::Answered { answer, .. } => answer,
        Climb::Passed | Climb::Undecided(_) => Ok(()),
    }
}

/// The pieces the whole turn is cut into before [`certified_subdivision`]
/// starts.
// work-bound: unspendable — every piece is read, and where the halving starts from turns on how many
pub(crate) const SUBDIVISION_START: u32 = 16;

/// Where a piece may be split, as shares of its width, tried in order
/// until the residual's sign there is definite. The same shares, of one
/// starting piece, are the offsets tried for the turn's first cut.
///
/// No answer depends on their values: every end is a point whose sign
/// was DECIDED, so any share in `(0, 1)` keeps the walk sound. The values
/// are chosen for what they avoid and for what they bound:
///
/// - **None is `1/2`, and the first is no short fraction.** A pose
///   symmetric about the arc — a graze at a vertex, a wall square to an
///   axis — puts its root or its tangency at the arc's midpoint, or a
///   short dyadic share `j/2ᵐ` of the turn from it: exactly where
///   sixteenths from `mid − π` and halving splits would land, and where
///   a sign reads in the band. The first share is the `f64` nearest
///   `2√5 − 4 = 2/φ³ ≈ 0.4721`. That number is irrational; the stored
///   value is a dyadic rational like every `f64`, but one with a 53-bit
///   denominator, so the points it places are no short dyadic share of
///   the turn from the midpoint. The rest are
///   fallbacks, distinct and spread across the piece, so that a share
///   whose point reads in the band is followed by one away from it.
/// - **Each lies in `[0.12, 0.88]`**, so a split leaves each part at most
///   `0.88` of its piece: `k` levels down, a piece is at most `0.88ᵏ` of
///   a sixteenth of the turn, and the width row is reached in a number
///   of levels logarithmic in the band.
///
/// `curve_pair`'s reading of two spans past a shared end cuts at them too
/// (`curve_pair::beside`), at a share that reads clear of the other span.
/// There a piece with no such share is read as one stretch, so an answer
/// does depend on where they fall: what a stretch may hold between them is
/// that module's to state and to bound.
pub(crate) const SPLITS: [geom_core::Lit; 9] = [
    geom_core::lit!(0.472_135_954_999_579_4),
    geom_core::lit!(0.3),
    geom_core::lit!(0.618),
    geom_core::lit!(0.2),
    geom_core::lit!(0.8),
    geom_core::lit!(0.4),
    geom_core::lit!(0.55),
    geom_core::lit!(0.12),
    geom_core::lit!(0.88),
];

/// **The certified real roots of a trigonometric polynomial `F(θ)` of
/// degree `N ≤ MAX_DEGREE` over the whole turn about the arc's midpoint,
/// by subdivision decided in the RESIDUAL's metres.** It is
/// [`half_angle_roots_past`]' answer at `N = 2`, the ladder before it keeping
/// only its escalations, and the whole answer at `N = 4` (e.g. an ellipse
/// against a torus).
///
/// Why it is needed: the ladder decides on a quartic in a root variable
/// whose length is arc length only to first order about the anchor, and
/// only on a circle — along an ellipse an arc is up to `a/b` times its
/// `τ`-length. Its count and its roots were therefore certified in a
/// metric the band does not speak, and both went wrong: certified roots
/// fifteen zero bands off the wall (an eccentric ellipse at ε = 1e-6),
/// and a `Miss` for a carrier crossing a wall by a definite depth (an
/// ellipse or a circle grazing into a wall of radius 5–500 m).
///
/// What it decides instead is Taylor's theorem about the piece's
/// midpoint `m`, with the derivatives there to third order and the one
/// global bound the harmonics give exactly, `|F⁗| ≤ M₄ = Σ k⁴Aₖ`. The
/// turn is cut into pieces whose every end has a DEFINITE residual sign
/// (a cut that would land in the band is moved along its piece, and a
/// starting sixteenth with no definite share is left inside its
/// neighbours' piece). On a piece of half-width `w`:
///
/// - **clear** — `|F(m)| − (|F′(m)|w + |F″(m)|w²/2 + |F‴(m)|w³/6 +
///   M₄w⁴/24)` (less the noise) definitely positive, in metres: `F`
///   cannot reach zero on the piece;
/// - **monotone** — `|F′(m)| − (|F″(m)|w + |F‴(m)|w²/2 + M₄w³/6)`, the
///   least `|F′|` on the piece, definitely positive once read as the arc
///   length over which it provably stays so — that least slope over the
///   most `|F″|` can be on the piece, at the carrier's top speed: the
///   piece holds at most one root, and holds one exactly when its ends'
///   signs differ; that root is bisected on the residual itself to the
///   scalar's resolution and must then read ON the surface (`side`,
///   `Zero`): in the gap it is a touch, and definitely off it refuses
///   [`Unsettled::Meter`], the residual's step between two adjacent
///   scalars being past the band — and, where the caller hands
///   a [`RootSlack`] meter, its slack must be definitely inside the band
///   too, or it refuses [`Unsettled::Meter`]. The bisection closes on two adjacent scalars
///   ([`Bisected`]), and the root is the one whose residual is nearer zero;
/// - otherwise the piece is split, until its arc length is inside the
///   band (`width`): a piece that small, neither clear nor monotone,
///   holds a double root — a tangency — and the walk refuses it
///   [`Unsettled::Tangency`], never a certified `Miss`. Its clear margin
///   is a lower bound on `|F|`, which a looser bound reads lower, so it
///   is no reading of the band (a bound in the gap and one below it are
///   one refusal).
///
/// A piece none of whose split shares reads a definite sign, and a turn
/// with no definite share at all, refuse the same way: a touch on the
/// first share read in the gap, or [`Unsettled::Tangency`] where every
/// share read zero. The walk has cut wherever it can.
///
/// # Errors
///
/// [`RootRefusal::Touch`], [`Unsettled::Tangency`] and
/// [`Unsettled::Meter`] as above,
/// [`Unsettled::Exhausted`] past the piece budget, and
/// [`RootFault::ImpossibleCount`] for an odd count round the turn or more
/// roots than the degree allows.
///
/// The Taylor bound is `piece::Taylor`, which
/// `curve_pair::pose::window` and `pair_section::gap` read too.
///
/// `F` shares the residual's sign. The clear margin is read in metres
/// through the CEILING `f_per_metre_hi` (capped at `residual_reach`), so
/// it is a lower bound on the residual's least magnitude over the piece —
/// read through a floor it would overstate it, and a carrier within the
/// band could read clear.
/// `terms` says where `F` is read ([`Terms`]): off the polynomial along
/// the conic, each Taylor term with the bound that holds at its point
/// and `M₄` bounded by its harmonics, or locally, from the door's jet
/// and its own `M₄`.
///
/// **Without a meter** (`slack` `None`) a root is only a scalar whose
/// residual, as evaluated, reads ON beside a sign change of it: within
/// one scalar step of a true root of that evaluation, not within the
/// band of the true root, and a pair inside the band of a true graze
/// can stand for none. No answer rests on such roots: every door that
/// answers meters its walk ([`half_angle_roots_past`] takes its meter by
/// type; `ellipse_torus`'s `torus_walk` takes an `Option` that only its
/// own rows pass as `None`), and the meterless walks are the ruling
/// charts' uncharged reading, which only chooses a refusal's row, and
/// the rows.
pub fn certified_subdivision<N: geom_core::decision::Names, T: Decide>(
    terms: Terms<'_, T>,
    residual: &impl Fn(T) -> T,
    frame: &SubdivisionFrame<T>,
    rows: &SubdivisionRows<N>,
    slack: Option<&RootSlack<'_, N, T>>,
    band: Band,
) -> Result<TrigRoots<T>, RootRefusal> {
    subdivision(terms, residual, frame, rows, slack, None, Past::None, band)
        .map(|walk| walk.held().roots)
}

/// **[`certified_subdivision`] read past what it refuses**: a refused
/// piece is recorded with its window and the walk goes on, so the roots it
/// answers are every root outside the windows. A window is where its
/// meetings lie, the refused piece or a refused root's slack about it,
/// its middle within `π` of the arc's midpoint (it may run past `±π`
/// from it); how much wider a reader holds it, and where it meets the
/// caller's arc at each turn, are the reader's to read (`curve_face`'s W2,
/// W3). The turn's parity and degree checks read only a walk with no
/// window: the count inside one is unknown.
///
/// # Errors
///
/// As [`certified_subdivision`], for the turn as a whole: no first cut,
/// the piece budget, or an impossible count where every piece was read.
pub fn certified_subdivision_past<N: geom_core::decision::Names, T: Decide>(
    terms: Terms<'_, T>,
    residual: &impl Fn(T) -> T,
    frame: &SubdivisionFrame<T>,
    rows: &SubdivisionRows<N>,
    slack: Option<&RootSlack<'_, N, T>>,
    band: Band,
) -> Result<ReadPast<T>, RootRefusal> {
    subdivision(terms, residual, frame, rows, slack, None, Past::All, band).map(|walk| ReadPast {
        roots: walk.roots,
        brackets: walk.brackets,
        touched: walk.touched,
        refused: walk.refused,
    })
}

/// **The certified real roots of a degree-2 trigonometric polynomial
/// `F(θ)` along a conic** (module docs). General over the surface: `residual` is
/// the surface's residual (metres) along the carrier, which must share
/// `F`'s sign. The answer is [`certified_subdivision_past`]'s, read past what it
/// refuses; the half-angle ladder runs first and only its escalations
/// are kept, its in-band sign refusing the turn whole.
///
/// `slack` is the subdivision's root-slack meter: an answer rests on
/// the roots it reports.
///
/// # Errors
///
/// [`RootRefusal::Escalated`], the ladder's in-band sign, and what
/// [`certified_subdivision_past`] refuses for the turn as a whole.
pub fn half_angle_roots_past<N: geom_core::decision::Names, T: Decide>(
    f: &geom::ConicPoly<T>,
    residual: impl Fn(T) -> T,
    frame: HalfAngleFrame<'_, T>,
    rows: &HalfAngleRows<N>,
    slack: &RootSlack<'_, N, T>,
    band: Band,
) -> Result<ReadPast<T>, RootRefusal> {
    ladder_roots(f, &residual, &frame, rows, band)?;
    let terms = frame.jet.map_or(Terms::Poly(f), Terms::Local);
    certified_subdivision_past(
        terms,
        &residual,
        &frame.walk,
        rows.verify(),
        Some(slack),
        band,
    )
}

/// **The bracket a root was bisected to** ([`ReadPast::brackets`], and
/// a ring composite's crossing, `curve_face::composite::Bracket`): the
/// two scalars the bisection stopped at, on a stretch its walk showed
/// holds one root, with the residual's sign proved one way at the first
/// and the other way, or zero, at the second
/// ([`crate::piece::sign_change`]), read on the scalars the root is
/// reported at. At `f64` they are adjacent. At an enclosure scalar they are
/// not: each is a parameter that the residual's sign is proved at, as near as
/// [`Ends`] says to the stretch where none is, so the two together hold every
/// member's root. The root reported is one of them, or the stretch between them.
///
/// Only a proof makes one: that the stretch holds one root is shown by
/// the walk, or by the pose that decided a conic's two extremes on either
/// side of the surface (`curve_face::circle_roots`), which a reader of the
/// bracket cannot show again, so a bracket is never a pair of numbers a
/// caller states. What a reader can
/// read again is the residual's sign at its two ends, at the scalars it
/// was proved at.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct Bisected<T> {
    lo: T,
    hi: T,
    speed_hi: T,
}

impl<T: Real> Bisected<T> {
    /// The two scalars, in the walk's order along the piece.
    pub const fn ends(&self) -> (T, T) {
        (self.lo, self.hi)
    }

    /// An upper bound on the carrier's length between the two, at its top
    /// speed.
    pub fn length(&self) -> T {
        self.speed_hi * (self.hi - self.lo).abs()
    }

    /// A bracket a row states, as the walk would have closed it on a
    /// carrier of top speed `speed_hi`.
    #[cfg(test)]
    pub(crate) const fn stated(lo: T, hi: T, speed_hi: T) -> Self {
        Self { lo, hi, speed_hi }
    }
}

impl<T: Decide> Bisected<T> {
    /// **The bracket a walk closes on `(l, r)`**, a stretch it showed
    /// holds one root, `side` the residual's proved side at a parameter
    /// ([`crate::piece::sign_change`], its ends brought as near as `ends`
    /// says), the carrier at most `speed_hi` fast over it.
    pub(crate) fn closed(
        side: &impl Fn(T) -> Side,
        (l, r): (T, T),
        ends: Ends,
        speed_hi: T,
    ) -> Self {
        let (lo, hi) = sign_change(side, (l, r), ends);
        Self { lo, hi, speed_hi }
    }
}

/// A root and the bracket its bisection closed on ([`placed_between`]).
pub(crate) struct Placed<T> {
    pub(crate) root: T,
    pub(crate) bracket: Bisected<T>,
}

/// A root whose residual does not read on the surface ([`placed_between`]).
pub(crate) struct Unplaced<T> {
    pub(crate) why: RootRefusal,
    /// The root and where it lies, its bracket, where that is open and the
    /// residual at the root is in the band's gap. `None` says no more than
    /// the stretch.
    pub(crate) located: Option<Located<T>>,
}

/// **The one root on a stretch, placed**: `residual`'s sign change
/// between `l`, where its sign is `start`, and `r`, on a stretch the
/// caller showed holds one root, bisected to its bracket ([`Bisected`]) on
/// a carrier at most `speed_hi` fast. The root is the end whose residual
/// is shown nearer zero, on the copy of the turn nearest `mid`. Over a box
/// seldom is either, and the root is then the whole bracket, from one end to the
/// other, which holds every member's.
///
/// It serves a conic against a face (`curve_face::cross`) as well as two curves
/// in one plane.
///
/// The residual is the surface's, evaluated at the carrier's point, and
/// not a form's from its coefficients: the two share their zero set, and
/// near a graze a form's slope is small enough that its rounding moves
/// its sign change along the arc by more than the band.
///
/// # Errors
///
/// Both under `row`:
/// - the residual at the root in the band's gap ([`RootRefusal::Touch`]).
///   The root is within its bracket where that is open, its middle on no
///   proved side: the gap is then the enclosure's width there. A bracket
///   whose middle has a side is closed to neighbouring scalars, and steps
///   past the band between them: its signs are no better than that step,
///   and say only that the root is on the stretch;
/// - the residual there definitely off, beside a sign change
///   ([`Unsettled::Meter`]): its step between adjacent scalars is past the
///   band.
pub(crate) fn placed_between<N: geom_core::decision::Names, T: Decide>(
    residual: &impl Fn(T) -> T,
    ((l, start), r): ((T, Sign), T),
    (mid, speed_hi): (T, T),
    row: N,
    band: Band,
) -> Result<Placed<T>, Unplaced<T>> {
    let turn = geom_core::period::Period::angle();
    let side =
        |t: T| geom_core::k_stats::prove(HalfAngleRead::BisectedSide, Margin::sign_of(residual(t)));
    let close = |l: T, r: T| {
        let start = match side(l) {
            Ok(s @ (Sign::Positive | Sign::Negative)) => s,
            _ => start,
        };
        Bisected::closed(
            &|t| Side::of(side(t).map_err(Escalation::erased), start),
            (l, r),
            Ends::Near,
            speed_hi,
        )
    };
    let bracket = close(l, r);
    // A root is reported on the copy of the turn nearest the arc's
    // midpoint, and a turn is `2π` only to rounding: the residual
    // at a scalar of that copy is not the one the bisection read a
    // turn away. So a root reported a turn from where it was found
    // is bisected again on its stretch moved to that copy, and its
    // bracket's ends are two scalars of the copy it is reported
    // on, with the sign change read at them. The copy is the one
    // `near` names the root by, by its one decision, and both ends
    // are moved by that count.
    let bracket = match turn.near_turns(bracket.lo, mid) {
        Some(0) => bracket,
        Some(k) => {
            let by = turn.times(k);
            close(l + by, r + by)
        }
        None => Bisected {
            lo: T::from_f64(f64::NAN),
            hi: T::from_f64(f64::NAN),
            speed_hi,
        },
    };
    let (lo, hi) = bracket.ends();
    let (at_lo, at_hi) = (residual(lo), residual(hi));
    let nearer = at_lo.abs() - at_hi.abs();
    let root = nearer.select_le_zero(lo, hi);
    // Read at the end chosen, and not over the root: an enclosure that tells
    // neither end the nearer holds both as its root, and the residual over
    // that stretch is as wide as the carrier's way along it.
    let at_root = nearer.select_le_zero(at_lo, at_hi);
    match decide(row, Margin::of(at_root), band) {
        Ok(Sign::Zero) => Ok(Placed { root, bracket }),
        Err(diag) => {
            let open = lo.is_bounded() && hi.is_bounded() && side(geom::mid_param(lo, hi)).is_err();
            Err(Unplaced {
                why: RootRefusal::Touch(N::erase(diag)),
                located: open.then(|| Located {
                    root,
                    within: Bisected {
                        lo: lo.min(hi),
                        hi: lo.max(hi),
                        speed_hi,
                    },
                    bracket: true,
                }),
            })
        }
        Ok(Sign::Positive | Sign::Negative) => Err(Unplaced {
            why: Unsettled::Meter {
                row: row.predicate(),
            }
            .into(),
            located: None,
        }),
    }
}

/// **What [`certified_subdivision_past`] read**: the roots outside every
/// window, each within `π` of the arc's midpoint, and the windows, each
/// with what refused it, in the walk's order.
#[derive(Clone, Debug)]
pub struct ReadPast<T> {
    /// The roots.
    pub roots: Vec<T>,
    /// Each root's bracket, in the roots' order.
    pub brackets: Vec<Bisected<T>>,
    /// **Whether the walk read a point of the turn on the surface**: a cut
    /// whose residual decided zero, so zero at every member. It says nothing of
    /// where: on the span, off it, or in a window. A root is not one: its
    /// bracket's ends read off the surface, on either side.
    pub touched: bool,
    /// The windows, each with what refused it and, where it is one
    /// root's slack or bracket, that root ([`Located`]).
    pub refused: Vec<UnsettledPiece<T>>,
}

/// **What a refused window says beside why it was refused**, off the record.
#[derive(Clone, Copy, Debug)]
#[must_use = "a refused window holds what its piece left undecided"]
pub(crate) struct Left {
    /// What the walk left undecided on the way to it.
    open: Wanting,
    /// **The one side the curve keeps to in it**, to within the band's zero, at
    /// every member: the residual's sign there. A member may tell two roots
    /// apart in the window only by a cut decided on the other side, and there is
    /// none. `None` where that is not shown.
    side: Option<Sign>,
    /// Whether the window is open brackets and nothing else
    /// ([`Self::bracketed`]).
    brackets: bool,
}

impl Left {
    /// A window, or a refusal, that says no more than its reason: what it left
    /// undecided, if anything, is on the record.
    pub(crate) fn on_the_record() -> Self {
        Self::open(Wanting::default())
    }

    /// What a refusal rests on, and no side.
    pub(crate) fn open(open: Wanting) -> Self {
        Self {
            open,
            side: None,
            brackets: false,
        }
    }

    /// One window over what two held: a side only where both keep to it.
    pub(crate) fn then(self, later: Self) -> Self {
        Self {
            open: self.open.then(later.open),
            side: self.side.filter(|_| self.side == later.side),
            brackets: self.brackets && later.brackets,
        }
    }

    /// The window with a meeting taken in: it keeps to no side.
    pub(crate) fn crossed(self) -> Self {
        Self::open(self.open)
    }

    /// These readings, in a window that keeps to `side`.
    #[cfg(test)]
    pub(crate) const fn keeping(self, side: Sign) -> Self {
        Self {
            side: Some(side),
            ..self
        }
    }

    /// These readings, in a window that is open brackets and nothing else.
    #[cfg(test)]
    pub(crate) const fn of_brackets(self) -> Self {
        Self {
            brackets: true,
            ..self
        }
    }

    /// The side the curve keeps to in the window.
    #[cfg(test)]
    pub(crate) const fn keeps_to(&self) -> Option<Sign> {
        self.side
    }

    /// The first reading that a refusal rests on, still off the record.
    #[cfg(test)]
    pub(crate) fn undecided(&self) -> Option<Indeterminate> {
        self.open.undecided()
    }

    /// A refusal on the window: what it left undecided goes on the record.
    pub(crate) fn rests(self) {
        let _ = self.open.rests();
    }

    /// **What a window of brackets rests on**, for a reader that asks where the
    /// roots lie and may answer it of the whole window.
    ///
    /// Such an answer does not rest on these readings. An open bracket
    /// ([`placed_between`]) is a box's: its two ends are read on opposite sides
    /// of the surface at every member, on a stretch that holds one root. So each
    /// member's root is in the window, and what is so of the whole window is so
    /// of each. A closed one, `f64`'s, does not enclose its root, and is none.
    /// Nor is a window made any other way: a root's slack, two windows joined
    /// of which one is no bracket, or one that took a meeting in. A bracket
    /// between two extremes that the pose read (`Walked::between`) leaves its
    /// readings on the record as it is made, and comes here as none.
    ///
    /// # Errors
    ///
    /// The window back, where it is of any other kind.
    pub(crate) fn bracketed(self) -> Result<Wanting, Self> {
        if self.brackets {
            Ok(self.open)
        } else {
            Err(self)
        }
    }

    /// **A reader steps over the window and answers that the curve leaves
    /// `to` past it**: its answer rests on the window, but where the window
    /// keeps to that side.
    pub(crate) fn stepped_over(self, to: Option<Sign>) {
        if to.is_none() || self.side != to {
            self.rests();
        }
    }
}

/// **A piece that the walk could not settle, as a window of [`ReadPast`]**:
/// where its meetings lie, why the walk refused it, the root it holds where it
/// is that root's slack, and what else it says ([`Left`]).
#[derive(Clone, Debug)]
#[must_use = "an unsettled piece holds what the walk left undecided"]
pub struct UnsettledPiece<T> {
    pub(crate) window: (T, T),
    pub(crate) why: RootRefusal,
    pub(crate) located: Option<Located<T>>,
    left: Left,
}

impl<T> UnsettledPiece<T> {
    /// What the window rests on, for its next holder.
    #[must_use = "what a refusal on the window rests on"]
    pub(crate) fn left(self) -> Left {
        self.left
    }
}

/// `F` read to be positive on `side`.
fn facing<F: core::ops::Neg<Output = F>>(side: Sign, f: F) -> F {
    if side == Sign::Positive { f } else { -f }
}

/// **The least that `F`, [`facing`] a side, bends over a piece**: its second
/// derivative at the middle, `bend` or more, less the most that it moves over the
/// piece. A lower bound where it is positive, the one place it is read.
fn least_bend<T: Real>(bend: T, piece: &Taylor<T>) -> T {
    bend - piece.bend_drift
}

/// A piece of [`subdivision`]'s walk: its two ends with the residual's sign
/// at each, and what the walk left undecided on the way to it.
type Piece<T> = (((T, Sign), (T, Sign)), Wanting);

/// [`subdivision`]'s walk: its roots, touches and refused pieces.
struct Walk<T> {
    roots: Vec<T>,
    brackets: Vec<Bisected<T>>,
    /// Whether a cut read on the surface ([`ReadPast::touched`]).
    touched: bool,
    touches: Vec<Touch<T>>,
    refused: Vec<UnsettledPiece<T>>,
}

/// **A root located and not placed**: the root bisected on a stretch that
/// holds one, and the two parameters it lies between ([`Self::ends`]).
/// That it lies between them is all that a reader may take: no sign of the
/// residual is claimed at either, so the two are no bracket for a store to
/// read again, though they are held as one's two scalars.
///
/// Two readings make one:
/// - a walk's slack meter refused the root ([`RootSlack`]): the two are its
///   slack away each side. They are not clipped to the walk's piece, so
///   past the piece's ends they may hold roots of `F` that other pieces
///   read too;
/// - the residual at the root reads in the band's gap beside an open
///   bracket ([`placed_between`], for a walk or for a pose that decided the
///   conic's two extremes): the two are that bracket's ends.
///
/// Only those make one: that the root lies there is their own proof, which
/// a reader of the two scalars cannot make again. Which of them it was is kept
/// for the window over it alone ([`Left::bracketed`]).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct Located<T> {
    root: T,
    within: Bisected<T>,
    /// Whether the two are an open bracket's ends.
    bracket: bool,
}

#[cfg(test)]
impl Located<f64> {
    /// A root located at `root` to within `slack` on a curve of unit speed.
    pub(crate) const fn stated(root: f64, slack: f64) -> Self {
        Self {
            root,
            within: Bisected::stated(root - slack, root + slack, 1.0),
            bracket: false,
        }
    }
}

impl<T: Real> Located<T> {
    /// The root as bisected.
    pub const fn root(&self) -> T {
        self.root
    }

    /// The parameters that hold the root, ascending.
    pub const fn ends(&self) -> (T, T) {
        self.within.ends()
    }

    /// An upper bound on the carrier's length between the two, at its top
    /// speed.
    pub fn length(&self) -> T {
        self.within.length()
    }
}

impl<T: Real> Walk<T> {
    /// A walk that stopped at its first refusal, which therefore refused
    /// nothing it answers, as [`Touching`].
    fn held(self) -> Touching<T> {
        // At most `2N ≤ 2·MAX_DEGREE` roots: the walk's degree check held.
        Touching {
            roots: Roots::of(&self.roots)
                .unwrap_or_else(|| unreachable!("at most 2N roots, within the capacity")),
            touches: self.touches,
            whole: true,
        }
    }
}

/// **[`certified_subdivision`] that places a touch** where the walk
/// would refuse one. Take a piece that is neither clear nor monotone and
/// whose ends read one side. Let `G = ±F` be positive at those ends, and
/// `c` the least `G″` on the piece, from the same Taylor terms and
/// charges as the monotone reading. Where `c` and the slopes `G′` toward
/// the extremum at the ends, each moved toward zero by its bound, read
/// positive (`convex`), the piece holds `G`'s one extremum `θ*` and no
/// root or two (a double root counted twice). `θ*` is bisected on `F′`
/// as read, and the residual there is read (`side`).
///
/// - **ON** (the zero band). `G″ ≥ c > 0` on the piece, read, so `G` is
///   convex there with its least at its one extremum, and
///   `G(x) ≥ G(θ*) + G′(θ*)(x − θ*) + c(x − θ*)²/2` puts that least at no
///   less than `G(θ*) − (|G′(θ*)| + e₁)²/(2c)`, `e₁` the bound on `F′`'s
///   rounding. So over the arc where `G ≤ 0`, the arc between the
///   piece's roots, `|F|` is at most the *fall*:
///   `max(0, −G(θ*) + e₀) + (|G′(θ*)| + e₁)²/(2c)`, `e₀` the bound on
///   `F`'s own rounding. The residual there is at most the fall over the
///   frame's floor on `|F|` per metre of it (`f_per_metre`), and that
///   bound is read (`stretch`):
///   - zero is one touch at `θ*`, and the piece settles;
///   - in the gap it refuses [`RootRefusal::Touch`];
///   - definite, the walk goes on as [`certified_subdivision`]'s. It
///     cuts the piece only where a share reads a definite sign, so
///     roots within one in-band arc end in its refusal.
/// - **Otherwise** the walk goes on as [`certified_subdivision`]'s.
///
/// **What a touch certifies** (C5, `crates/geom-brep/README.md`: a
/// meeting is a longest interval of one span everywhere definitely on
/// the other, and a stretch holding exactly one is reported as it). The
/// arc between the roots lies everywhere within the zero band of the
/// other carrier, so it is one meeting, however long it runs: a touch's
/// in-band run is about `√(2z/κ)` long, `κ` the relative bend, far past
/// the band. The touch is placed at `θ*`, a point of that run. No
/// square root of `F`'s value is taken: at a touch the true value is
/// zero, and its root would turn `F`'s rounding into an arc.
///
/// A touch counts two roots toward the degree's bound. Without
/// `touch` the walk is [`certified_subdivision`]'s. With it, a piece
/// that reads convex can also settle on a touch, or refuse where the
/// plain walk would cut on.
///
/// **A piece refused off the arc refuses nothing on it.** Every piece ends
/// where the residual is definite, so no stretch in the band runs out of one,
/// and what a piece clear of the arc holds is no part of a meeting on it. So
/// the walk is read past such a piece, and answers for the arc alone
/// ([`Touching::whole`]). The turn's parity and degree, which count what is
/// in that piece, are then not read, and what the piece left undecided is not on
/// the record. Where a refused piece may be on the arc, the walk refuses as the
/// first one refused, and rests on what that one left undecided.
///
/// # Errors
///
/// As [`certified_subdivision`], and [`RootRefusal::Touch`] where the
/// stretch's bound reads in the band's gap.
pub fn certified_subdivision_touching<N: geom_core::decision::Names, T: Decide>(
    terms: Terms<'_, T>,
    residual: &impl Fn(T) -> T,
    frame: &SubdivisionFrame<T>,
    rows: &SubdivisionRows<N>,
    touch: &TouchRows<N>,
    band: Band,
) -> Result<Touching<T>, RootRefusal> {
    let (t0, t1) = (frame.t0, frame.t1);
    let past = |by: T| {
        geom_core::k_stats::proved(
            HalfAngleRead::RefusedOffArc,
            Margin::sign_of(by),
            "the piece is read as on the arc",
        )
    };
    // A piece is reported with its middle within half a turn of the arc's. One
    // past an end there and on the arc a turn round would have its middle past
    // that half turn, so the one place is asked.
    let off_arc = |(lo, hi): (T, T)| past(lo - t1) || past(t0 - hi);
    let passed = Past::Where(&off_arc);
    let mut read = subdivision(
        terms,
        residual,
        frame,
        rows,
        None,
        Some(touch),
        passed,
        band,
    )?;
    if read.refused.is_empty() {
        return Ok(read.held());
    }
    // The walk asked this of each piece off the record. The answer rests on it, so
    // it is asked again here, on the record.
    if !read.refused.iter().all(|piece| off_arc(piece.window)) {
        let first = read.refused.swap_remove(0);
        first.left.rests();
        return Err(first.why);
    }
    Ok(Touching {
        roots: Roots::of(&read.roots).ok_or(RootFault::ImpossibleCount)?,
        touches: read.touches,
        whole: false,
    })
}

/// **Which refused pieces a walk is read past** ([`subdivision`]): one that it
/// is not ends the walk.
#[derive(Clone, Copy)]
enum Past<'a, T> {
    /// None: the first one refused is the walk's refusal.
    None,
    /// All of them, each kept with its window.
    All,
    /// Each whose window this says is no part of the question. At one that may be
    /// the walk refuses, as the first refused: nothing read after it could answer.
    Where(&'a dyn Fn((T, T)) -> bool),
}

/// Why a walk's own readings are off the record ([`subdivision`]).
const ROUTE: &str = "a proof: each piece settled is settled at every member by a bound over the whole \
                     piece, wherever the cuts fell";

/// [`certified_subdivision`]'s walk, placing touches where `touch` is
/// given ([`certified_subdivision_touching`]).
///
/// **What it leaves on the record: nothing of an answer.** A root or a touch is
/// handed on only where its residual reads zero, so that reading says no more
/// than the root does. Where the walk cuts, and which test settles a piece, are
/// its route (DESIGN `[verdicts.consumers]`): a member of the box may cut
/// elsewhere, and what the walk hands on holds there all the same.
/// - A piece settled holds no root, by a bound over the whole piece.
/// - A root's enclosure holds each member's one root on a piece shown monotone.
/// - Outside the windows there is no other root. The walk goes round the whole
///   turn, so a member may read one past the span where the box refuses a window.
/// - A touch parts from no member as roots or as nothing. Over its piece `±F` is
///   convex and its residual nowhere past the zero band below, at every member,
///   so no member cuts there on the other side and none has a sign change. A
///   member's piece that holds the extremum is not monotone, its slope being
///   zero inside, and not clear, its residual there being in the zero band. So
///   the member places the touch too, or refuses.
///
/// **What a refusal rests on.** A piece refused keeps what was left
/// undecided on the way to it: at the cuts that made it, in every piece it
/// was cut from, and in it. Read past, that goes with its window
/// ([`UnsettledPiece`]); else the walk refuses, and it is put to rest here. A
/// refusal of the whole turn rests on all that the walk left undecided.
#[allow(clippy::too_many_arguments)] // `walk_the_turn`'s
fn subdivision<N: geom_core::decision::Names, T: Decide>(
    terms: Terms<'_, T>,
    residual: &impl Fn(T) -> T,
    frame: &SubdivisionFrame<T>,
    rows: &SubdivisionRows<N>,
    slack: Option<&RootSlack<'_, N, T>>,
    touch: Option<&TouchRows<N>>,
    past: Past<'_, T>,
    band: Band,
) -> Result<Walk<T>, RootRefusal> {
    // What a refusal rests on is taken in the walk's own frames.
    let (walk, _route) = Wanting::reading(ROUTE, || {
        walk_the_turn(terms, residual, frame, rows, slack, touch, past, band)
    });
    walk.map_err(|refused| {
        let (why, left) = *refused;
        left.rests();
        why
    })
}

/// [`subdivision`]'s walk, a refusal beside what it rests on.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)] // one walk: the cut, the pieces, the bisection
fn walk_the_turn<N: geom_core::decision::Names, T: Decide>(
    terms: Terms<'_, T>,
    residual: &impl Fn(T) -> T,
    frame: &SubdivisionFrame<T>,
    rows: &SubdivisionRows<N>,
    slack: Option<&RootSlack<'_, N, T>>,
    touch: Option<&TouchRows<N>>,
    past: Past<'_, T>,
    band: Band,
) -> Result<Walk<T>, Box<(RootRefusal, Left)>> {
    let SubdivisionFrame {
        t0,
        t1,
        speed_hi,
        f_per_metre,
        f_per_metre_hi,
        residual_reach,
        ..
    } = *frame;
    let two = T::from_f64(2.0);
    // How `|F⁗|` is bounded: a polynomial's by its coefficients, over
    // every angle; a local reading's as its door says.
    let (degree, top) = match terms {
        Terms::Poly(f) => (
            f.degree(),
            Fourth::Everywhere {
                bound: f.fourth_bound(),
                per_metre: None,
            },
        ),
        Terms::Local(local) => (local.degree, local.fourth),
    };
    let n_deg = usize::from(degree);
    // `F` and its first three derivatives at `t`, each with a bound on
    // its distance from the true one: the door's jet where it reads `F`
    // locally, else the polynomial's at the point.
    let read = match terms {
        Terms::Local(Local {
            at: LocalJet::Read(read),
            ..
        }) => {
            if slack.is_some() || touch.is_some() {
                return Err(Box::new((
                    RootFault::UnchargedJet.into(),
                    Left::on_the_record(),
                )));
            }
            Some(read)
        }
        _ => None,
    };
    // A charged jet, which every reader of a term's bound reads: the slack
    // meter and the touch reader, which a `Read` jet never reaches (above).
    let taylor = |t: T| -> [Rounded<T>; 4] {
        match terms {
            Terms::Local(Local {
                at: LocalJet::Charged(jet),
                ..
            }) => jet(t),
            Terms::Poly(f) => f.jet_at(t),
            Terms::Local(Local {
                at: LocalJet::Read(_),
                ..
            }) => unreachable!("a read jet is refused before a charged reader"),
        }
    };
    // `F` at `t` and the Taylor bounds over the piece of half-width `w`
    // about it, on the jet as the door reads it.
    let piece_at = |t: T, top: T, w: T| -> (T, Taylor<T>) {
        match read {
            Some(read) => {
                let jet = read(t);
                (jet[0], Taylor::of_values(jet, top, w))
            }
            None => {
                let jet = taylor(t);
                (jet[0].value, Taylor::over(jet, top, w))
            }
        }
    };
    let definitely_as = |row, m: T| matches!(decide(row, Margin::of(m), band), Ok(Sign::Positive));
    // The first reading in the band's gap at a cut the walk tried: what a
    // walk that can cut nowhere definite refuses on.
    let first_in_gap = core::cell::Cell::new(None);
    let touched = core::cell::Cell::new(false);
    let side = |t: T| match decide(rows.side(), Margin::of(residual(t)), band) {
        Ok(s @ (Sign::Positive | Sign::Negative)) => Some(s),
        Ok(Sign::Zero) => {
            touched.set(true);
            None
        }
        Err(diag) => {
            if first_in_gap.get().is_none() {
                first_in_gap.set(Some(N::erase(diag)));
            }
            None
        }
    };
    // Every cut tried reads in band: a touch on the gap's reading where
    // one read there, and a touch decided in the zero band where none did.
    let uncut = || touch_or_tangency(first_in_gap.get(), RootRefusal::Touch);
    // The first cut: one end in each sixteenth of the turn, each moved
    // along its sixteenth until its sign is definite; a sixteenth with no
    // such share is re-cut by leaving it inside its neighbours' piece, so
    // a stretch in band at the walk's own cuts is walked, not refused. The
    // last end is the first a turn on.
    // `θ` is an angle by construction: one turn of it, cut and closed.
    let turn = Period::<T>::angle();
    let n = SUBDIVISION_START;
    let piece = turn.length() / T::integer(n);
    let base = (t0 + t1) / two - turn.half();
    //
    // Each end carries what its own sixteenth left undecided, and what
    // those left since the end before it.
    let mut all = Wanting::default();
    let mut since = Wanting::default();
    let mut ends: Vec<((T, Sign), Wanting, Wanting)> = Vec::new();
    for k in 0..n {
        let from = base + piece * T::integer(k);
        let (cut, open) = Wanting::reading(ROUTE, || {
            SPLITS.iter().find_map(|&share| {
                let t = from + piece * T::lit(share);
                side(t).map(|s| (t, s))
            })
        });
        all = all.then(open);
        since = since.then(open);
        if let Some(end) = cut {
            ends.push((end, since, open));
            since = Wanting::default();
        }
    }
    let Some(&((first, first_side), leading, _)) = ends.first() else {
        return Err(Box::new((uncut(), Left::open(all))));
    };
    // The walk closes one turn on.
    ends.push((
        (first + turn.length(), first_side),
        since.then(leading),
        Wanting::default(),
    ));
    // The pieces are walked left to right ([`geom_core::bisect`]), so the
    // bisection's raw midpoints come out in order; the reported roots do
    // not, since one in the walk's tail past `mid + π` re-centres to the
    // front, and no reader relies on the order (the type is documented
    // unordered). A walk past the core's piece budget answers
    // [`Unsettled::Exhausted`].
    let pieces: Vec<Piece<T>> = ends
        .windows(2)
        .map(|w| ((w[0].0, w[1].0), w[0].2.then(w[1].1)))
        .collect();
    // A root or a touch is reported within `π` of the arc's midpoint, so
    // a caller compares it with `[t0, t1]` directly: the first cut's ends
    // are moved along their pieces, so the last piece runs past the
    // half-turn. Of the two adjacent scalars a bracket closes on, a steep
    // residual can read ON at one only, and their midpoint rounds onto
    // either. Sound at every scalar by `Period::near`'s span argument.
    // `rows.side` reads the residual, which is
    // periodic. The readers read an end of a whole-turn span alike: the
    // wall crossing's `at_end`, and the ruling's fixed `(−π, π)` window,
    // which re-sorts its roots. None reads the root as an identity.
    let mid = geom::mid_param(t0, t1);
    let reported = |t: T| Period::angle().near(t, mid);
    let mut roots: Vec<T> = Vec::new();
    let mut brackets: Vec<Bisected<T>> = Vec::new();
    let mut touches: Vec<Touch<T>> = Vec::new();
    // **The side a refused piece keeps to** ([`Left::side`]). `G = ±F` is
    // positive at the piece's ends. With `c` the least `G″` over the piece,
    // positive, `G ≥ G(m) − G′(m)²/2c` on it, and that over the floor on
    // `|F|` per metre bounds the residual where it is negative. Every number is
    // read over the box: `m` and the jet there are enclosures of every member's,
    // `c` is `G″(m)` less the most that it moves over the piece, and both tests
    // hold of the whole enclosure or are not shown. A walk with a
    // ceiling per piece states no floor (the torus's quartic), and shows none.
    let one_side = |((l, sl), (r, sr)): ((T, Sign), (T, Sign))| -> Option<Sign> {
        let half = (r - l) / two;
        let m = l + half;
        let fourth = match top {
            Fourth::Everywhere {
                bound,
                per_metre: None,
            } => bound,
            Fourth::Everywhere {
                per_metre: Some(_), ..
            } => return None,
            Fourth::PerPiece(cell) => (cell.over)(m, half)?,
        };
        if sl != sr {
            return None;
        }
        // `G`, the size of its slope and its bend at the middle, on the jet as
        // the door reads it.
        let (value, slope, bend, piece) = match read {
            Some(read) => {
                let jet = read(m);
                let piece = Taylor::of_values(jet, fourth, half);
                (facing(sl, jet[0]), jet[1].abs(), facing(sl, jet[2]), piece)
            }
            None => {
                let jet = taylor(m);
                let piece = Taylor::over(jet, fourth, half);
                let value = facing(sl, jet[0]).lower_end();
                let bend = facing(sl, jet[2]).toward_zero();
                (value, jet[1].magnitude(), bend, piece)
            }
        };
        let curve = least_bend(bend, &piece);
        if !geom_core::k_stats::prove_one_sided(rows.side(), Margin::of(curve), ROUTE)
            .prunes(geom_core::SizedPass::Positive)
            .is_some()
        {
            return None;
        }
        let least = value - slope.powi(2) / (two * curve);
        match decide(rows.side(), Margin::of(least / f_per_metre), band) {
            Ok(Sign::Zero | Sign::Positive) => Some(sl),
            Ok(Sign::Negative) | Err(_) => None,
        }
    };
    // A piece neither settled nor refused: cut at a share whose sign is
    // definite, until its arc length is inside the band.
    let cut_piece = |l: T, sl: Sign, r: T, sr: Sign| {
        if !definitely_as(rows.width(), speed_hi * (r - l)) {
            return Step::Stop((None, Unsettled::Tangency.into()));
        }
        first_in_gap.set(None);
        let Some((c, sc)) = SPLITS.iter().find_map(|&share| {
            let c = l + (r - l) * T::lit(share);
            side(c).map(|s| (c, s))
        }) else {
            return Step::Stop((None, uncut()));
        };
        Step::Halve([((l, sl), (c, sc)), ((c, sc), (r, sr))])
    };
    let mut visit = |((l, sl), (r, sr)): ((T, Sign), (T, Sign))| {
        let half = (r - l) / two;
        let m = l + half;
        // The piece's bound on `|F⁗|` and its ceiling on `|F|` per metre
        // of residual: the everywhere bound and the door's ceiling per
        // piece, else the frame's ([`Fourth::Everywhere`]); or the door's
        // bound per piece and the frame's ceiling ([`Fourth::PerPiece`]).
        let (fourth_hi, f_per_metre_hi) = match top {
            Fourth::Everywhere { bound, per_metre } => (
                bound,
                per_metre.map_or(f_per_metre_hi, |over| over(m, half)),
            ),
            Fourth::PerPiece(cell) => {
                let fourth = match (cell.over)(m, half) {
                    Some(bound) => bound,
                    None => {
                        // Decided on its value alone: `|F|` moves at most
                        // `slope_hi` per radian, and the piece is clear or cut.
                        let clear = (piece_at(m, T::zero(), T::zero()).0.abs()
                            - cell.slope_hi * half)
                            / f_per_metre_hi;
                        let clear = residual_reach.map_or(clear, |reach| clear.min(reach));
                        if definitely_as(rows.clear(), clear) {
                            return Step::Settled;
                        }
                        return cut_piece(l, sl, r, sr);
                    }
                };
                (fourth, f_per_metre_hi)
            }
        };
        // The true `F` over the piece, from its jet at `m`.
        let (_, piece) = piece_at(m, fourth_hi, half);
        let clear = piece.least / f_per_metre_hi;
        let clear = residual_reach.map_or(clear, |reach| clear.min(reach));
        if definitely_as(rows.clear(), clear) {
            return Step::Settled;
        }
        let least_slope = piece.least_slope;
        if definitely_as(rows.monotone(), speed_hi * least_slope / piece.most_bend) {
            if sl == sr {
                return Step::Settled;
            }
            let Placed { root, bracket } =
                match placed_between(residual, ((l, sl), r), (mid, speed_hi), rows.side(), band) {
                    Ok(placed) => placed,
                    Err(unplaced) => return Step::Stop((unplaced.located, unplaced.why)),
                };
            if let Some(meter) = slack {
                // `|F|` at the root, true to within `reach`: the true root
                // lies within `reach / L` of it wherever `|F′| ≥ L` holds
                // that far ([`RootSlack`]).
                let reach = meter.f_per_metre_hi * (meter.residual)(root).magnitude();
                let at_root = taylor(root);
                let lever =
                    at_root[1]
                        .divisor(HalfAngleRead::SlopeRoom)
                        .map_or(least_slope, |_| {
                            // Any width will do: `reach ≤ window · w` below is
                            // what admits the window's slope. The room is the one
                            // the divisor just read positive.
                            let w = (two * reach / at_root[1].room()).min(half);
                            let window = Taylor::over(at_root, fourth_hi, w).least_slope;
                            (reach - window * w)
                                .select_le_zero(window.max(least_slope), least_slope)
                        });
                let arc = speed_hi * reach / lever;
                match decide(meter.row, Margin::of(arc), band) {
                    Ok(Sign::Zero | Sign::Negative) => {}
                    Ok(Sign::Positive) | Err(_) => {
                        // The true root lies within the slack of it.
                        let slack = reach / lever;
                        return Step::Stop((
                            Some(Located {
                                root,
                                within: Bisected {
                                    lo: root - slack,
                                    hi: root + slack,
                                    speed_hi,
                                },
                                bracket: false,
                            }),
                            Unsettled::Meter {
                                row: meter.row.predicate(),
                            }
                            .into(),
                        ));
                    }
                }
            }
            roots.push(root);
            brackets.push(bracket);
            return Step::Settled;
        }
        if let Some(touch) = touch
            && sl == sr
        {
            // `G = ±F`, positive at the piece's ends.
            let oriented = |r: Rounded<T>| facing(sl, r);
            let exactly = |x: T| geom_core::k_stats::prove(touch.convex(), Margin::of(x)).ok();
            let curve = least_bend(oriented(taylor(m)[2]).toward_zero(), &piece);
            // Locates `θ*` and bounds nothing: the spread charges `F′`'s
            // bound, and the end signs are proved past it below.
            let slope = |t: T| oriented(taylor(t)[1]).value;
            let slope_past_its_bound = |t: T| exactly(oriented(taylor(t)[1]).toward_zero());
            if exactly(curve) == Some(Sign::Positive)
                && slope_past_its_bound(l) == Some(Sign::Negative)
                && slope_past_its_bound(r) == Some(Sign::Positive)
            {
                let (lo, hi) = sign_change(
                    &|t| {
                        Side::of(
                            geom_core::k_stats::prove(
                                HalfAngleRead::TurnSlope,
                                Margin::sign_of(slope(t)),
                            )
                            .map_err(Escalation::erased),
                            Sign::Negative,
                        )
                    },
                    (l, r),
                    Ends::Near,
                );
                let at = (lo + hi) / two;
                if matches!(
                    decide(rows.side(), Margin::of(residual(at)), band),
                    Ok(Sign::Zero)
                ) {
                    // Convex on the piece (`curve`, read above), `G` is
                    // least near `θ*`: where `G ≤ 0`, `|F|` is at most
                    // the fall, and the residual at most that over the
                    // floor.
                    let [g0, g1, _, _] = taylor(at);
                    let slope_hi = g1.magnitude();
                    let fall = (-oriented(g0)).upper_end().max(T::zero())
                        + slope_hi.powi(2) / (two * curve);
                    match decide(touch.stretch(), Margin::of(fall / f_per_metre), band) {
                        Ok(Sign::Zero) => {
                            let level = clear_of_a_touch::<T>(band);
                            let past = |t: T, start: Sign| {
                                let r = residual(t);
                                let r = if sl == Sign::Positive { r } else { -r };
                                Side::of(
                                    geom_core::k_stats::prove(
                                        HalfAngleRead::BisectedSide,
                                        Margin::sign_of(r - level),
                                    )
                                    .map_err(Escalation::erased),
                                    start,
                                )
                            };
                            // The outer end of each bracket, where the
                            // residual is still past the level.
                            let (from, _) =
                                sign_change(&|t| past(t, Sign::Positive), (l, at), Ends::Near);
                            let (_, to) =
                                sign_change(&|t| past(t, Sign::Negative), (at, r), Ends::Near);
                            // All three by the touch's one count of turns.
                            let turns = turn.near_turns(at, mid);
                            let on_its_turn = |t: T| {
                                turns.map_or(T::from_f64(f64::NAN), |k| match k {
                                    0 => t,
                                    k => t + turn.times(k),
                                })
                            };
                            let [at, from, to] = [at, from, to].map(on_its_turn);
                            touches.push(Touch {
                                at,
                                spread: slope_hi / curve,
                                clear: (from, to),
                                above: sl == Sign::Positive,
                            });
                            return Step::Settled;
                        }
                        Err(diag) => return Step::Stop((None, RootRefusal::Touch(N::erase(diag)))),
                        Ok(Sign::Positive | Sign::Negative) => {}
                    }
                }
            }
        }
        // The clear margin is a lower bound on the residual, not a
        // reading of it: a looser bound reads it lower, so where it falls
        // says how good the bound is, not how near the carrier passes.
        cut_piece(l, sl, r, sr)
    };
    // Read past: a refused piece is recorded and the walk goes on, or ends
    // there ([`Past`]), which stops it on no refusal of its own. Each
    // window is the piece, or a root's slack, where its meetings lie, its
    // middle within half a turn of the arc's (the piece moved by the turn
    // its middle is reported at).
    let mut refused: Vec<UnsettledPiece<T>> = Vec::new();
    let walk = bisect(pieces, |(ends, before): Piece<T>| {
        let ((l, _), (r, _)) = ends;
        let (step, here) = Wanting::reading(ROUTE, || visit(ends));
        all = all.then(here);
        let open = before.then(here);
        match (step, past) {
            (Step::Settled, _) => Step::Settled,
            (Step::Halve(halves) | Step::HalveWanting(halves, _), _) => {
                Step::Halve(halves.map(|half| (half, open)))
            }
            (Step::Stop((_, why)), Past::None) => Step::Stop(Box::new((why, Left::open(open)))),
            (Step::Stop((located, why)), Past::All | Past::Where(_)) => {
                let middle = l + (r - l) / two;
                let moved = middle - reported(middle);
                // A root's slack is about a crossing, and keeps to no side. A side
                // left undecided leaves nothing: where nothing on the way to the
                // piece is open, every member cut in the same places and refused
                // the same piece, and steps over it to the same side.
                let (side, _undecided) = match located {
                    Some(_) => (None, Wanting::default()),
                    None => Wanting::reading(ROUTE, || one_side(ends)),
                };
                let window = located.map_or((l - moved, r - moved), |w| w.ends());
                refused.push(UnsettledPiece {
                    window,
                    why,
                    located,
                    left: Left {
                        open,
                        side,
                        brackets: located.is_some_and(|root| root.bracket),
                    },
                });
                match past {
                    Past::Where(passed) if !passed(window) => {
                        let first = refused.swap_remove(0);
                        Step::Stop(Box::new((first.why, first.left)))
                    }
                    _ => Step::Settled,
                }
            }
        }
    });
    match walk {
        Ok(None) => {}
        Ok(Some(why)) => return Err(why),
        Err(_) => return Err(Box::new((Unsettled::Exhausted.into(), Left::open(all)))),
    }
    let touched = touched.get();
    if !refused.is_empty() {
        // The count inside a window is unknown: the turn's parity and
        // degree are not read.
        return Ok(Walk {
            roots,
            brackets,
            touched,
            touches,
            refused,
        });
    }
    // Round the closed turn the ends' signs change an even number of
    // times, and every change on a monotone piece was bisected; an odd
    // count therefore means a change on a piece read CLEAR — the residual
    // and `F` disagreeing by more than their bounds — and more than
    // `2N` is more than a degree-`N` polynomial has. Either way a root was
    // lost or invented, and nothing is certified.
    if roots.len() + 2 * touches.len() > 2 * n_deg || roots.len() % 2 == 1 {
        return Err(Box::new((
            RootFault::ImpossibleCount.into(),
            Left::open(all),
        )));
    }
    Ok(Walk {
        roots,
        brackets,
        touched,
        touches,
        refused,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod subdivision_guard_rows {
    //! [`certified_subdivision`]'s guards, each on a residual built to sit
    //! where that guard is the only thing between the walk and a wrong
    //! answer. The harmonics and the residual are given separately — the
    //! harmonics standing in for rounded ones, the residual for the true
    //! one. Physical poses do put the rounding near the band (metre-scale
    //! carriers against micrometre balls at ε = 1e-12, which is why the
    //! noise is charged at all), but none the graze fuzz drew made one of
    //! these guards the ONLY thing deciding: there the charged noise
    //! refuses first, or the residual's sign changes are clean. These
    //! rows are where each guard is exercised alone.

    use core::f64::consts::PI;

    use super::fixture::{DegreeTwo, TrigPoly};
    use super::*;

    const ROWS: SubdivisionRows<crate::ConicQuadricRead> =
        *crate::rows::CONIC_QUADRIC_LADDER.verify();

    fn walk(
        f: &TrigPoly<f64>,
        residual: &impl Fn(f64) -> f64,
        noise: f64,
        eps: f64,
    ) -> Result<TrigRoots<f64>, RootRefusal> {
        let frame = SubdivisionFrame {
            t0: -0.5,
            t1: 0.5,
            speed_hi: 1.0,
            f_per_metre: 1.0,
            f_per_metre_hi: 1.0,
            residual_reach: None,
        };
        f.read(noise, |terms| {
            certified_subdivision(
                terms,
                residual,
                &frame,
                &ROWS,
                None,
                Band::new(eps, 10.0 * eps).unwrap(),
            )
        })
    }

    /// **The walk reads the polynomial along the conic at the point**
    /// ([`Terms::Poly`]): an ellipse of semi-axes `1e4` and `3e3`, held on
    /// its arc at its vertex, against a sphere of radius `0.5` whose
    /// centre stands `0.3` off the vertex across the ellipse's plane. Its
    /// form's coefficients are of the semi-axes' size, so its whole-turn
    /// noise stands past the band (asserted), while each value read
    /// beside the vertex carries the bound that holds there. The walk
    /// certifies the two crossings, each on the sphere. Red where the
    /// arm reads a whole-turn noise in place of the point's bound.
    #[test]
    fn the_walk_reads_the_polynomial_at_the_point() {
        let (a, b) = (1e4, 3e3);
        let anchor = geom_core::Point3::new(3.0, -2.0, 1.0);
        let n = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let ellipse = geom::Curve3::ellipse_anchored(
            anchor,
            n,
            geom_core::Vec3::new(1.0, 0.0, 0.0),
            (geom_core::Size::fixture(a), geom_core::Size::fixture(b)),
        )
        .unwrap();
        let conic = ellipse.conic().unwrap();
        let (centre, r) = (anchor + n * 0.3, 0.5);
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(centre, n, geom_core::Vec3::new(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let form = crate::conic_sphere_form(conic, centre, r);
        assert!(
            form.f.noise() > 1e-12,
            "the whole-turn noise {:e} stands past the band",
            form.f.noise()
        );
        let wa = 4.0 / b;
        let frame = SubdivisionFrame {
            t0: -wa,
            t1: wa,
            speed_hi: conic.speed_hi(),
            f_per_metre: 1.0,
            f_per_metre_hi: 1.0,
            residual_reach: None,
        };
        let residual = |t: f64| crate::implicit_residual(&sphere, conic.point_at(t));
        let band = Band::new(1e-9, 1e-8).unwrap();
        let got = certified_subdivision(Terms::Poly(&form.f), &residual, &frame, &ROWS, None, band);
        let Ok(Roots::Certified(found)) = got else {
            panic!("the walk did not certify the two crossings: {got:?}")
        };
        assert_eq!(found.count(), 2, "{:?}", found.roots());
        for &t in found.roots() {
            assert!(
                residual(t).abs() <= band.zero(),
                "a root off the sphere at {t}"
            );
            assert!(
                (t.abs() * b - 0.4).abs() < 1e-3,
                "a root at {t}, not at ±0.4/b"
            );
        }
    }

    /// The residual's sign changes round the turn, read on a grid fine
    /// enough for the residuals below.
    fn sign_changes(residual: &impl Fn(f64) -> f64) -> usize {
        let n = 200_000_u32;
        let samples: Vec<f64> = (0..=n)
            .map(|k| residual(-PI + 2.0 * PI * f64::from(k) / f64::from(n)))
            .collect();
        samples
            .windows(2)
            .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
            .count()
    }

    fn sine(s1: f64) -> TrigPoly<f64> {
        DegreeTwo::new(0.0, 0.0, s1, 0.0, 0.0).poly()
    }

    /// **The monotone test charges `F′` its share of the noise.** `F` read
    /// from the harmonics is `10⁻³·sin θ`; the true residual differs from
    /// it by at most `0.7·10⁻³` — inside the declared `noise` of
    /// `0.8·10⁻³` — as a wiggle about `θ = 0` that crosses zero several
    /// times. `F′` there is `10⁻³`, less than the `2·noise` its rounding
    /// may move it by, so the piece is not certified monotone and the
    /// walk refuses. Charged nothing, the piece reads monotone,
    /// one crossing is bisected, and two certified roots stand for a
    /// residual that crosses zero more often.
    #[test]
    fn a_slope_inside_its_noise_is_not_monotone() {
        let f = sine(1e-3);
        let residual = |t: f64| {
            let t = (t + PI).rem_euclid(2.0 * PI) - PI;
            1e-3 * t.sin() - 0.7e-3 * (t / 0.01).sin() * (-(t / 0.03).powi(2)).exp()
        };
        let truth = sign_changes(&residual);
        assert!(truth > 2, "the wiggle crosses zero, read {truth} changes");
        match walk(&f, &residual, 0.8e-3, 1e-9) {
            Ok(Roots::Certified(found)) => {
                let count = found.count();
                assert_eq!(count, truth, "certified {count} roots of {truth}");
            }
            Err(_) => {}
            other => panic!("{other:?} for a residual crossing {truth} times"),
        }
    }

    /// **The Taylor remainder is charged.** `F = c₀ + 4 cos θ − cos 2θ`
    /// has `F′ = F″ = F‴ = 0` at `θ = 0` and `F⁗ = −12`: a fourth-order
    /// graze, `F ≈ F(0) − θ⁴/2`. With `F(0) = 3·10⁻⁴` it crosses at
    /// `θ ≈ ±0.156`, inside the first cut's piece about zero, whose ends
    /// read the same sign. The derivatives to third order at that piece's
    /// midpoint say `F` barely moves; only `M₄ = A₁ + 16A₂` says it can
    /// fall `1.2·10⁻³` over the half-width, so the piece is split and the
    /// two roots found. Without it the piece reads clear, and the turn a
    /// certified `Miss`.
    #[test]
    fn a_fourth_order_graze_is_not_read_clear() {
        let f = DegreeTwo::new(-3.0 + 3e-4, 4.0, 0.0, -1.0, 0.0).poly();
        let value = |t: f64| f.cos[0] + f.cos[1] * t.cos() + f.cos[2] * (2.0 * t).cos();
        assert_eq!(sign_changes(&value), 2);
        match walk(&f, &value, 0.0, 1e-9) {
            Ok(Roots::Certified(found)) => {
                let count = found.count();
                assert_eq!(count, 2, "certified {count} roots of 2");
                for &t in found.roots() {
                    assert!(value(t).abs() <= 1e-9, "root {t} reads {:e}", value(t));
                }
            }
            Err(_) => {}
            other => panic!("{other:?} for a residual crossing twice"),
        }
    }

    /// **The remainder reads every harmonic up to the degree.**
    /// `F = −7 + 3·10⁻⁴ + 16 cos 3φ − 9 cos 4φ`, `φ = θ − θg`, has no first
    /// or second harmonic, so `A₁ + 16A₂` is zero, and at `φ = 0` its
    /// derivatives to third order vanish (`9·16 = 16·9`) while
    /// `F⁗ = 81·16 − 256·9 = −1008`: a fourth-order graze,
    /// `F ≈ 3·10⁻⁴ − 42φ⁴`, crossing at `φ ≈ ±0.052`. `θg` is the midpoint
    /// of the first cut's piece about zero, whose ends read the same sign,
    /// so the derivatives the walk reads there say `F` barely moves. Only
    /// `M₄ = Σ k⁴Aₖ` over all four harmonics says it can fall `0.2` over
    /// the piece; read at degree two the piece is clear, the pair is lost,
    /// and the count is certified short by two.
    #[test]
    fn a_fourth_harmonic_graze_is_not_read_clear() {
        let piece = core::f64::consts::TAU / f64::from(SUBDIVISION_START);
        let (l, r) = (
            (-PI + piece * 7.0) + piece * SPLITS[0].get(),
            (-PI + piece * 8.0) + piece * SPLITS[0].get(),
        );
        let at = l + (r - l) / 2.0;
        let (s3, c3) = (3.0 * at).sin_cos();
        let (s4, c4) = (4.0 * at).sin_cos();
        let f = TrigPoly {
            cos: [-7.0 + 3e-4, 0.0, 0.0, 16.0 * c3, -9.0 * c4],
            sin: [0.0, 0.0, 0.0, 16.0 * s3, -9.0 * s4],
            degree: 4,
        };
        let value =
            |t: f64| f.cos[0] + 16.0 * (3.0 * (t - at)).cos() - 9.0 * (4.0 * (t - at)).cos();
        let truth = sign_changes(&value);
        assert!(truth > 2, "the graze pair and the rest, read {truth}");
        let frame = SubdivisionFrame {
            t0: -0.5,
            t1: 0.5,
            speed_hi: 1.0,
            f_per_metre: 1.0,
            f_per_metre_hi: 1.0,
            residual_reach: None,
        };
        let band = Band::new(1e-9, 1e-8).unwrap();
        match f.read(0.0, |terms| {
            certified_subdivision(terms, &value, &frame, &ROWS, None, band)
        }) {
            Ok(Roots::Certified(found)) => {
                let count = found.count();
                assert_eq!(count, truth, "certified {count} roots of {truth}");
            }
            Err(_) => {}
            other => panic!("{other:?} for a residual crossing {truth} times"),
        }
    }

    /// **A located root must read ON the surface.** The residual is
    /// `sin θ` resolved only to steps of `20ε` — never zero, its sign
    /// change a jump from `−10ε` to `+10ε` — the harmonics exact to within
    /// that step (declared as the noise). Bisection closes on the jump,
    /// where the residual reads `10ε` off, so the walk refuses;
    /// not checked, the jump is certified a root.
    #[test]
    fn a_root_that_reads_off_the_surface_is_not_certified() {
        let eps = 1e-9;
        let step = 20.0 * eps;
        let residual = |t: f64| step * ((t.sin() / step).floor() + 0.5);
        let got = walk(&sine(1.0), &residual, step, eps);
        if let Ok(Roots::Certified(found)) = got {
            for &t in found.roots() {
                let off = residual(t).abs();
                assert!(off <= eps, "root {t} reads {off:e} off the surface");
            }
        }
    }

    /// **A bisected root is the bracket end nearer the surface.** The
    /// residual is `sin(θ − a)` steepened `8.1·10⁶`-fold about `a` and
    /// shifted `0.3` of the band's zero down there, so between `a` and the
    /// next scalar `b` it steps from `−0.3` to `+1.5` zeros: the bracket
    /// closes on them, `a` reads ON and `b` does not. `a`'s last bit is
    /// odd, so their midpoint rounds onto `b`; reported there the root
    /// reads off the surface and the walk refuses.
    #[test]
    fn a_steep_root_is_reported_at_the_bracket_end_on_the_surface() {
        let eps = 1e-9;
        let a = f64::from_bits(1.0f64.to_bits() + 3);
        let b = f64::from_bits(a.to_bits() + 1);
        assert_eq!((a + b) / 2.0, b, "the midpoint rounds onto b");
        let (steep, shift) = (1.8 * eps / (b - a), 0.3 * eps);
        let residual = |t: f64| {
            let near = (-((t - a) / 0.1).powi(2)).exp();
            (t - a).sin() * (1.0 + (steep - 1.0) * near) - shift * near
        };
        assert!(residual(a).abs() < eps && residual(b) > eps, "a ON, b off");
        let (s, c) = a.sin_cos();
        let f = DegreeTwo::new(0.0, -s, c, 0.0, 0.0).poly();
        match walk(&f, &residual, 0.0, eps) {
            Ok(Roots::Certified(found)) if found.count() == 2 => {
                assert!(
                    found.roots().contains(&a),
                    "the roots {:?} miss a",
                    found.roots()
                );
            }
            other => panic!("{other:?} for a residual crossing twice, once at a"),
        }
    }

    /// **A touch's fall charges `F`'s own bound at the extremum.**
    /// `F = 1 − cos(θ − 0.3) + 10⁻¹¹` read locally, a hair off zero at its
    /// least: read exactly, the piece about the least is one touch. With
    /// `F` within `2·10⁻⁸` there (two escalation bands), `F` may reach
    /// `−2·10⁻⁸` between the roots that bound admits, so the fall is past
    /// the band and no touch is placed. Read at the fall's other end
    /// (`−G − e₀`) the bound drops out and the touch stands on a value
    /// the reading does not hold.
    #[test]
    fn a_touchs_fall_charges_the_values_bound() {
        let (eps, a, delta) = (1e-9, 0.3, 1e-11);
        let touching = |e0: f64| {
            let jet = move |t: f64| {
                let (s, c) = (t - a).sin_cos();
                let mut terms = [1.0 - c + delta, s, c, -s].map(Rounded::exact);
                terms[0].error = e0;
                terms
            };
            let frame = SubdivisionFrame {
                t0: -0.5,
                t1: 0.5,
                speed_hi: 1.0,
                f_per_metre: 1.0,
                f_per_metre_hi: 1.0,
                residual_reach: None,
            };
            certified_subdivision_touching(
                Terms::Local(Local {
                    at: LocalJet::Charged(&jet),
                    fourth: crate::half_angle::Fourth::Everywhere {
                        bound: 1.0,
                        per_metre: None,
                    },
                    degree: 1,
                }),
                &|t: f64| 1.0 - (t - a).cos() + delta,
                &frame,
                &crate::rows::COPLANAR,
                &crate::rows::COPLANAR_TOUCH,
                Band::new(eps, 10.0 * eps).unwrap(),
            )
            .map(|t| t.touches.len())
        };
        let exact = touching(0.0);
        assert!(
            matches!(exact, Ok(1)),
            "{exact:?}: an exact reading of the least is one touch"
        );
        let charged = touching(2e-8);
        assert!(
            !matches!(charged, Ok(n) if n > 0),
            "{charged:?}: a touch placed where F's bound reaches two bands past zero"
        );
    }

    /// **A turn is read no further than a refused piece that may be on the
    /// arc, and to its end past one that is not.** `F = 1 − cos(θ − 0.3)` read
    /// locally within two escalation bands, so the piece about its touch is
    /// refused. With the touch on the arc the walk refuses, and its jet is asked
    /// nowhere past the sixteenths of the turn about it. With the arc clear of it the walk
    /// reads the whole turn and answers that the arc holds nothing.
    #[test]
    fn a_walk_ends_at_a_refused_piece_on_the_arc() {
        let (eps, a) = (1e-9, 0.3);
        let walked = |(t0, t1): (f64, f64)| {
            let farthest = core::cell::Cell::new(f64::NEG_INFINITY);
            let jet = |t: f64| {
                farthest.set(farthest.get().max(t));
                let (s, c) = (t - a).sin_cos();
                let mut terms = [1.0 - c, s, c, -s].map(Rounded::exact);
                terms[0].error = 2e-8;
                terms
            };
            let found = certified_subdivision_touching(
                Terms::Local(Local {
                    at: LocalJet::Charged(&jet),
                    fourth: Fourth::Everywhere {
                        bound: 1.0,
                        per_metre: None,
                    },
                    degree: 1,
                }),
                &|t: f64| 1.0 - (t - a).cos(),
                &SubdivisionFrame {
                    t0,
                    t1,
                    speed_hi: 1.0,
                    f_per_metre: 1.0,
                    f_per_metre_hi: 1.0,
                    residual_reach: None,
                },
                &crate::rows::COPLANAR,
                &crate::rows::COPLANAR_TOUCH,
                Band::new(eps, 10.0 * eps).unwrap(),
            )
            .map(|t| (t.whole, t.touches.len(), matches!(t.roots, Roots::Miss)));
            (found, farthest.get())
        };
        let piece = core::f64::consts::TAU / f64::from(SUBDIVISION_START);
        let (found, farthest) = walked((-0.5, 0.5));
        assert!(found.is_err(), "{found:?}: the touch is on the arc");
        assert!(farthest < a + 2.0 * piece, "read as far as {farthest}");
        let (found, farthest) = walked((-1.5, -0.5));
        assert!(
            matches!(found, Ok((false, 0, true))),
            "{found:?}: the arc is clear of the touch"
        );
        let end = -1.0 + core::f64::consts::PI;
        assert!(farthest > end - 2.0 * piece, "read as far as {farthest}");
    }

    /// **A walk refused on its arc refuses as the first piece refused, and spends
    /// no more pieces to say so.** `F = 1 − cos 2(θ − 0.3)` has two touches, half a
    /// turn apart and each refused, the earlier's lifted off zero by part of the band. With
    /// the later on the arc the walk ends there and says what the earlier left
    /// undecided. Past it, a stretch where the jet says nothing would spend every
    /// piece: read so far, the walk could say only that it ran out.
    #[test]
    fn a_walk_refused_on_its_arc_says_the_first_refusal_and_not_that_it_ran_out() {
        let (eps, a) = (1e-9, 0.3);
        let walked = |(t0, t1): (f64, f64), earlier: f64| {
            let asked = core::cell::Cell::new(0_usize);
            let lift = |t: f64| if t < -1.0 { earlier } else { 0.0 };
            let jet = |t: f64| {
                asked.set(asked.get() + 1);
                let (s, c) = (2.0 * (t - a)).sin_cos();
                let mut terms = [1.0 - c + lift(t), 2.0 * s, 4.0 * c, -8.0 * s].map(Rounded::exact);
                terms[0].error = 2e-8;
                if t > 2.0 {
                    terms[0].error = 10.0;
                    terms[1].error = 10.0;
                }
                terms
            };
            let found = certified_subdivision_touching(
                Terms::Local(Local {
                    at: LocalJet::Charged(&jet),
                    fourth: Fourth::Everywhere {
                        bound: 16.0,
                        per_metre: None,
                    },
                    degree: 2,
                }),
                &|t: f64| 1.0 - (2.0 * (t - a)).cos() + lift(t),
                &SubdivisionFrame {
                    t0,
                    t1,
                    speed_hi: 1.0,
                    f_per_metre: 1.0,
                    f_per_metre_hi: 1.0,
                    residual_reach: None,
                },
                &crate::rows::COPLANAR,
                &crate::rows::COPLANAR_TOUCH,
                Band::new(eps, 10.0 * eps).unwrap(),
            );
            let why = found.map(|t| (t.whole, t.touches.len())).unwrap_err();
            (format!("{why:?}"), asked.get())
        };
        let arc = (-0.5, 0.5);
        let (why, asked) = walked(arc, 3e-10);
        assert!(!why.contains("Exhausted"), "{why}");
        assert!(asked < 2000, "{asked} jets");
        // Both touches are refused alike where neither is lifted.
        assert_ne!(why, walked(arc, 0.0).0, "the earlier's is said");
    }

    /// **Over a box each of the walk's bisections stops near the stretch that
    /// has no side, and asks nothing finer**: a crossing, a touch's turn and the two
    /// ends clear of it, each known to `1e-10`. A turn is read by the jets and the
    /// others by the residual, so the count says which went on. Closed on neighbouring
    /// scalars any one of them asks a dozen more at least.
    #[test]
    fn each_bisection_of_a_walk_over_a_box_stops_near() {
        use geom_core::Interval;
        let k = Interval::from_f64;
        let a = Interval::from_bounds(0.3 - 1e-10, 0.3 + 1e-10);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (jets, residuals) = (core::cell::Cell::new(0), core::cell::Cell::new(0));
        let crossing = |t: Interval| {
            residuals.set(residuals.get() + 1);
            (t - a).sin()
        };
        let placed = placed_between(
            &crossing,
            ((k(0.0), Sign::Negative), k(1.0)),
            (k(0.5), k(1.0)),
            crate::EdgePairPose::CoplanarSubSide,
            band,
        );
        assert!(placed.is_ok());
        let asked = residuals.replace(0);
        assert!(asked <= 60, "{asked} readings of a crossing");
        let jet = |t: Interval| {
            jets.set(jets.get() + 1);
            let (s, c) = (t - a).sin_cos();
            [k(1.0) - c, s, c, -s].map(Rounded::exact)
        };
        let found = certified_subdivision_touching(
            Terms::Local(Local {
                at: LocalJet::Charged(&jet),
                fourth: Fourth::Everywhere {
                    bound: k(1.0),
                    per_metre: None,
                },
                degree: 1,
            }),
            &|t: Interval| {
                residuals.set(residuals.get() + 1);
                k(1.0) - (t - a).cos()
            },
            &SubdivisionFrame {
                t0: k(-0.5),
                t1: k(0.5),
                speed_hi: k(1.0),
                f_per_metre: k(1.0),
                f_per_metre_hi: k(1.0),
                residual_reach: None,
            },
            &crate::rows::COPLANAR,
            &crate::rows::COPLANAR_TOUCH,
            band,
        );
        assert_eq!(found.map(|t| t.touches.len()).unwrap(), 1);
        assert!(jets.get() <= 75, "{} jets about a touch", jets.get());
        let asked = residuals.get();
        assert!(asked <= 118, "{asked} readings of a touch's clear ends");
    }

    /// **A root whose own slope has no room is metered on its piece.**
    /// `F = sin(θ − 0.3)` read locally, its jet exact but for `F′` within
    /// `10⁻⁶` of a root, where the bound is `2` against a slope of `1`:
    /// the root's reading does not hold `F′` off zero, though each piece's
    /// midpoint reads it monotone. The slack is then the residual's bound
    /// over the piece's least slope (about `0.9`): `10⁻¹²` is inside the
    /// band and the roots are certified; `10⁻⁷`, ten bands, refuses the
    /// meter. Read on the root's own negative room, the second's arc is
    /// negative and it is certified.
    /// **A jet read with no claim on its rounding is refused by a walk
    /// that charges it** ([`LocalJet::Read`], [`RootFault::UnchargedJet`]):
    /// the same `sin (θ − a)` handed as a `Read` jet to a walk with a
    /// root-slack meter is a kernel fault, not an answer; with no meter it
    /// answers its two roots.
    #[test]
    fn a_read_jet_handed_to_a_metered_walk_is_a_fault() {
        let eps = 1e-9;
        let a = 0.3;
        let read = |t: f64| {
            let (s, c) = (t - a).sin_cos();
            [s, c, -s, -c]
        };
        let frame = SubdivisionFrame {
            t0: -0.5,
            t1: 0.5,
            speed_hi: 1.0,
            f_per_metre: 1.0,
            f_per_metre_hi: 1.0,
            residual_reach: None,
        };
        let residual = |t: f64| Rounded::exact((t - a).sin());
        let walk = |slack: Option<&RootSlack<'_, _, f64>>| {
            certified_subdivision(
                Terms::Local(Local {
                    at: LocalJet::Read(&read),
                    fourth: Fourth::Everywhere {
                        bound: 1.0,
                        per_metre: None,
                    },
                    degree: 1,
                }),
                &|t: f64| (t - a).sin(),
                &frame,
                &ROWS,
                slack,
                Band::new(eps, 10.0 * eps).unwrap(),
            )
        };
        let meter = RootSlack {
            row: crate::ConicQuadricRead::ConeRootSlack,
            residual: &residual,
            f_per_metre_hi: 1.0,
        };
        assert!(
            matches!(
                walk(Some(&meter)),
                Err(RootRefusal::Fault(RootFault::UnchargedJet))
            ),
            "a metered walk on a read jet answered"
        );
        match walk(None) {
            Ok(Roots::Certified(found)) => assert_eq!(found.count(), 2, "{:?}", found.roots()),
            other => panic!("{other:?} for the read jet with no meter"),
        }
    }

    #[test]
    fn a_root_slope_inside_its_bound_is_metered_on_the_piece() {
        let eps = 1e-9;
        let a = 0.3;
        let jet = |t: f64| {
            let (s, c) = (t - a).sin_cos();
            let mut terms = [s, c, -s, -c].map(Rounded::exact);
            terms[1].error = if s.abs() < 1e-6 { 2.0 } else { 0.0 };
            terms
        };
        let metered = |bound: f64| {
            let frame = SubdivisionFrame {
                t0: -0.5,
                t1: 0.5,
                speed_hi: 1.0,
                f_per_metre: 1.0,
                f_per_metre_hi: 1.0,
                residual_reach: None,
            };
            let residual = |t: f64| Rounded {
                value: (t - a).sin(),
                error: bound,
            };
            certified_subdivision(
                Terms::Local(Local {
                    at: LocalJet::Charged(&jet),
                    fourth: crate::half_angle::Fourth::Everywhere {
                        bound: 1.0,
                        per_metre: None,
                    },
                    degree: 1,
                }),
                &|t: f64| (t - a).sin(),
                &frame,
                &ROWS,
                Some(&RootSlack {
                    row: crate::ConicQuadricRead::ConeRootSlack,
                    residual: &residual,
                    f_per_metre_hi: 1.0,
                }),
                Band::new(eps, 10.0 * eps).unwrap(),
            )
        };
        match metered(1e-12) {
            Ok(Roots::Certified(found)) => assert_eq!(found.count(), 2, "{:?}", found.roots()),
            other => panic!("{other:?} for a slack inside the band on the piece's slope"),
        }
        assert!(
            matches!(
                metered(1e-7),
                Err(RootRefusal::Unsettled(Unsettled::Meter {
                    row
                })) if row == crate::ConicQuadricRead::ConeRootSlack.erased()),
            "a slack of ten bands on the piece's slope is certified"
        );
    }

    /// **The piece's slope is the lever, not the root's unbounded one.**
    /// `F = sin(θ − 0.3)` read locally; within `10⁻⁶` of a root the jet
    /// reads `F′` as `2.9 cos` under a bound of `3`, which holds the
    /// true slope of `±1` and does not hold `F′` off zero. A residual bound
    /// of `2·10⁻⁹` over the piece's least slope (about `0.96`) is an arc
    /// of two zero bands, which is not inside the band, so the meter
    /// refuses. Read on the root's own value (`2.9`) or its magnitude
    /// (`5.9`), the arc is under one band and the roots are certified on
    /// a slope the reading does not hold.
    #[test]
    fn a_root_slope_inside_its_bound_is_not_read_as_the_lever() {
        let eps = 1e-9;
        let a = 0.3;
        let jet = |t: f64| {
            let (s, c) = (t - a).sin_cos();
            let (off, wide) = if s.abs() < 1e-6 {
                (1.9 * c.signum(), 3.0)
            } else {
                (0.0, 0.0)
            };
            [(s, 0.0), (c + off, wide), (-s, 0.0), (-c, 0.0)]
                .map(|(value, error)| Rounded { value, error })
        };
        let frame = SubdivisionFrame {
            t0: -0.5,
            t1: 0.5,
            speed_hi: 1.0,
            f_per_metre: 1.0,
            f_per_metre_hi: 1.0,
            residual_reach: None,
        };
        let residual = |t: f64| Rounded {
            value: (t - a).sin(),
            error: 2e-9,
        };
        let got = certified_subdivision(
            Terms::Local(Local {
                at: LocalJet::Charged(&jet),
                fourth: crate::half_angle::Fourth::Everywhere {
                    bound: 1.0,
                    per_metre: None,
                },
                degree: 1,
            }),
            &|t: f64| (t - a).sin(),
            &frame,
            &ROWS,
            Some(&RootSlack {
                row: crate::ConicQuadricRead::ConeRootSlack,
                residual: &residual,
                f_per_metre_hi: 1.0,
            }),
            Band::new(eps, 10.0 * eps).unwrap(),
        );
        assert!(
            matches!(
                got,
                Err(RootRefusal::Unsettled(Unsettled::Meter {
                    row
                })) if row == crate::ConicQuadricRead::ConeRootSlack.erased()),
            "{got:?}: a slack of two bands on the piece's slope is certified"
        );
    }

    /// **At `Interval`, a root slope whose enclosure holds zero is
    /// metered on the piece too.** `F = sin(θ − 0.3)` read locally, the
    /// jet's `F′` an enclosure `cos ± 2` within `10⁻⁶` of a root: it holds
    /// zero, so it is no divisor, though each piece's midpoint reads `F`
    /// monotone. The slack is the residual's bound over the piece's least
    /// slope: `10⁻¹²` is inside the band and the roots are certified;
    /// `10⁻⁷` refuses the meter. Divided by that enclosure, the window's
    /// width is the whole line and the first refuses too.
    #[test]
    fn at_interval_a_root_slope_holding_zero_is_metered_on_the_piece() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Real};
        let eps = 1e-9;
        let a = Interval::from_f64(0.3);
        let zero = Interval::zero();
        let jet = |t: Interval| {
            let (s, c) = (t - a).sin_cos();
            let c = if s.abs().hi() < 1e-6 {
                c + Interval::from_bounds(-2.0, 2.0)
            } else {
                c
            };
            [s, c, zero - s, zero - c].map(|value| Rounded { value, error: zero })
        };
        let metered = |bound: f64| {
            let frame = SubdivisionFrame {
                t0: Interval::from_f64(-0.5),
                t1: Interval::from_f64(0.5),
                speed_hi: Interval::one(),
                f_per_metre: Interval::one(),
                f_per_metre_hi: Interval::one(),
                residual_reach: None,
            };
            let residual = |t: Interval| Rounded {
                value: (t - a).sin_cos().0,
                error: Interval::from_f64(bound),
            };
            certified_subdivision(
                Terms::Local(Local {
                    at: LocalJet::Charged(&jet),
                    fourth: crate::half_angle::Fourth::Everywhere {
                        bound: Interval::one(),
                        per_metre: None,
                    },
                    degree: 1,
                }),
                &|t: Interval| (t - a).sin_cos().0,
                &frame,
                &ROWS,
                Some(&RootSlack {
                    row: crate::ConicQuadricRead::ConeRootSlack,
                    residual: &residual,
                    f_per_metre_hi: Interval::one(),
                }),
                Band::new(eps, 10.0 * eps).unwrap(),
            )
        };
        match metered(1e-12) {
            Ok(Roots::Certified(found)) => assert_eq!(found.count(), 2, "{:?}", found.roots()),
            other => panic!("{other:?} for a slack inside the band on the piece's slope"),
        }
        assert!(
            matches!(
                metered(1e-7),
                Err(RootRefusal::Unsettled(Unsettled::Meter {
                    row
                })) if row == crate::ConicQuadricRead::ConeRootSlack.erased()),
            "a slack of ten bands on the piece's slope is certified"
        );
    }

    /// **An odd count is not certified.** The harmonics read `sin θ`; the
    /// residual is `−1` from `θ = −0.05` to `0.4` and `sin θ` elsewhere —
    /// a disagreement no declared noise covers — so its one sign change
    /// near the arc falls on a piece the harmonics read clear (the first
    /// cut's piece from `0.185` to `0.578`) and is lost, while the change
    /// at `π` is bisected. Round a closed turn that leaves an odd count,
    /// which the walk refuses; not checked, one root is certified for a
    /// residual that crosses twice.
    #[test]
    fn an_odd_count_is_not_certified() {
        let residual = |t: f64| {
            let t = (t + PI).rem_euclid(2.0 * PI) - PI;
            if t > -0.05 && t < 0.4 { -1.0 } else { t.sin() }
        };
        assert_eq!(sign_changes(&residual), 2);
        match walk(&sine(1.0), &residual, 0.0, 1e-9) {
            Ok(Roots::Certified(found)) => {
                let count = found.count();
                assert_eq!(count % 2, 0, "certified an odd count, {count}");
            }
            Err(_) => {}
            other => panic!("{other:?} for a residual crossing twice"),
        }
    }

    /// **Review R1 (PR 5993): the re-cut never loses or merges a root.**
    /// `F = A(1 − cos φ)² − c`, `φ = θ − θ₀`, is flat to fourth order at
    /// `θ₀` (`F ≈ Aφ⁴/4 − c`), so with `A = 10⁻⁶` a whole sixteenth about
    /// `θ₀` reads in band at every share and the first cut leaves it
    /// inside its neighbours' piece. Swept over `θ₀` (so the flat stretch
    /// lands on a cut, across two sixteenths, and inside one) and over
    /// `c` (no root, a double root, two roots within the band of each
    /// other, two roots in adjacent sixteenths, two roots well apart):
    /// every certified answer has the true count with each root on the
    /// residual, and every refusal is a touch or a limit, never a fault
    /// and never a certified miss of a residual that crosses.
    #[test]
    fn review_r1_the_recut_keeps_every_root() {
        let a = 1e-6;
        let (mut certified, mut touched, mut limited) = (0, 0, 0);
        // Every third of a sixteenth, so the flat stretch sits on a cut,
        // across one, and inside a sixteenth.
        for i in 0..48 {
            let t0 = -PI + 2.0 * PI * f64::from(i) / 48.0 + 1e-3;
            for c in [-1e-11, 0.0, 1e-11, 1e-10, 4e-9, 3e-8, 1e-7, 1e-6] {
                let f = DegreeTwo::new(
                    1.5 * a - c,
                    -2.0 * a * t0.cos(),
                    -2.0 * a * t0.sin(),
                    0.5 * a * (2.0 * t0).cos(),
                    0.5 * a * (2.0 * t0).sin(),
                )
                .poly();
                let value = |t: f64| a * (1.0 - (t - t0).cos()).powi(2) - c;
                // The nearest roots stand `0.16` apart, so a coarser grid
                // than `sign_changes`' reads them.
                let truth = (0..=2_000_u32)
                    .map(|k| value(-PI + 2.0 * PI * f64::from(k) / 2_000.0))
                    .collect::<Vec<_>>()
                    .windows(2)
                    .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
                    .count();
                match walk(&f, &value, 0.0, 1e-9) {
                    Ok(Roots::Certified(found)) => {
                        certified += 1;
                        assert_eq!(found.count(), truth, "θ₀ {t0}, c {c:e}: {found:?}");
                        for &t in found.roots() {
                            assert!(value(t).abs() <= 1e-8, "θ₀ {t0}, c {c:e}: root {t}");
                        }
                    }
                    Ok(Roots::Miss) => {
                        assert_eq!(truth, 0, "θ₀ {t0}, c {c:e}: a miss of {truth} crossings");
                        certified += 1;
                    }
                    Err(RootRefusal::Touch(_)) => touched += 1,
                    Err(RootRefusal::Unsettled(_)) => limited += 1,
                    other => panic!("θ₀ {t0}, c {c:e} ({truth} crossings): {other:?}"),
                }
            }
        }
        assert!(
            touched > 0 && certified > 0,
            "certified {certified}, touched {touched}, limited {limited}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod review_5993_recut_rows {
    //! Review rows (PR 5993, R2): the first cut's re-cut of a sixteenth
    //! with no definite share. Each residual is read against a dense
    //! sampling of its sign changes; the walk may refuse, but a certified
    //! count must be the true one.

    use core::f64::consts::PI;

    use super::fixture::{DegreeTwo, TrigPoly};
    use super::*;

    const ROWS: SubdivisionRows<crate::ConicQuadricRead> =
        *crate::rows::CONIC_QUADRIC_LADDER.verify();

    fn walk(f: &TrigPoly<f64>, eps: f64) -> Result<TrigRoots<f64>, RootRefusal> {
        let frame = SubdivisionFrame {
            t0: -0.5,
            t1: 0.5,
            speed_hi: 1.0,
            f_per_metre: 1.0,
            f_per_metre_hi: 1.0,
            residual_reach: None,
        };
        let value = |t: f64| {
            f.cos[0]
                + f.cos[1] * t.cos()
                + f.sin[1] * t.sin()
                + f.cos[2] * (2.0 * t).cos()
                + f.sin[2] * (2.0 * t).sin()
        };
        f.read(0.0, |terms| {
            certified_subdivision(
                terms,
                &value,
                &frame,
                &ROWS,
                None,
                Band::new(eps, 10.0 * eps).unwrap(),
            )
        })
    }

    fn sign_changes(f: &TrigPoly<f64>) -> usize {
        let value = |t: f64| {
            f.cos[0]
                + f.cos[1] * t.cos()
                + f.sin[1] * t.sin()
                + f.cos[2] * (2.0 * t).cos()
                + f.sin[2] * (2.0 * t).sin()
        };
        let n = 400_000_u32;
        let s: Vec<f64> = (0..=n)
            .map(|k| value(-PI + 2.0 * PI * f64::from(k) / f64::from(n)))
            .collect();
        s.windows(2)
            .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
            .count()
    }

    /// How many sixteenths of the first cut have no definite share.
    fn dropped(f: &TrigPoly<f64>, eps: f64) -> usize {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let value = |t: f64| {
            f.cos[0]
                + f.cos[1] * t.cos()
                + f.sin[1] * t.sin()
                + f.cos[2] * (2.0 * t).cos()
                + f.sin[2] * (2.0 * t).sin()
        };
        let piece = core::f64::consts::TAU / f64::from(SUBDIVISION_START);
        let base = 0.0 - PI;
        (0..SUBDIVISION_START)
            .filter(|&k| {
                let from = base + piece * f64::from(k);
                !SPLITS.iter().any(|&s| {
                    matches!(
                        decide(ROWS.side(), Margin::of(value(from + piece * s.get())), band),
                        Ok(Sign::Positive | Sign::Negative)
                    )
                })
            })
            .count()
    }

    #[test]
    fn review_5993_recut_never_certifies_a_wrong_count() {
        let eps = 1e-9;
        // A small-amplitude second harmonic over a near-cancelling first:
        // wide in-band stretches at the first cut's shares.
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let (mut recut, mut certified, mut touched, mut other) = (0, 0, 0, 0);
        for _ in 0..4000 {
            let amp = 10f64.powf(-9.0 + 3.0 * rnd()); // 1e-9 .. 1e-6
            let c0 = amp * (2.0 * rnd() - 1.0);
            let f = DegreeTwo::new(
                c0,
                amp * (2.0 * rnd() - 1.0),
                amp * (2.0 * rnd() - 1.0),
                amp * (2.0 * rnd() - 1.0),
                amp * (2.0 * rnd() - 1.0),
            )
            .poly();
            let drops = dropped(&f, eps);
            let got = walk(&f, eps);
            if drops == 0 {
                continue;
            }
            recut += 1;
            match got {
                Ok(Roots::Certified(found)) => {
                    certified += 1;
                    let truth = sign_changes(&f);
                    assert_eq!(
                        found.count(),
                        truth,
                        "{:?}: dropped {drops}",
                        (f.cos, f.sin)
                    );
                }
                Ok(Roots::Miss) => {
                    certified += 1;
                    assert_eq!(
                        sign_changes(&f),
                        0,
                        "{:?}: a miss, dropped {drops}",
                        (f.cos, f.sin)
                    );
                }
                Err(RootRefusal::Touch(_)) => touched += 1,
                _ => other += 1,
            }
        }
        println!("recut {recut}: certified {certified}, touch {touched}, other {other}");
        assert!(
            certified > 0,
            "the re-cut certified nothing in {recut} draws"
        );
    }

    /// Two transverse roots in adjacent sixteenths about a stretch in band.
    #[test]
    fn review_5993_two_roots_beside_a_dropped_sixteenth() {
        let eps = 1e-9;
        for &(a, d) in &[
            (1e-7, 5e-10),
            (1e-7, 2e-9),
            (1e-7, 4e-9),
            (3e-8, 1e-9),
            (1e-6, 2e-8),
        ] {
            // a·(1 − cos t) − d: roots at ±acos(1 − d/a).
            let f = DegreeTwo::new(a - d, -a, 0.0, 0.0, 0.0).poly();
            let got = walk(&f, eps);
            println!(
                "a {a:e} d {d:e} dropped {} truth {} -> {got:?}",
                dropped(&f, eps),
                sign_changes(&f)
            );
            if let Ok(Roots::Certified(found)) = got {
                assert_eq!(found.count(), sign_changes(&f));
            }
            assert!(!matches!(got, Ok(Roots::Miss)), "a miss of two roots");
        }
    }

    /// An exact double root, and a root exactly at a cut's first share.
    #[test]
    fn review_5993_double_root_and_root_at_a_cut() {
        let eps = 1e-9;
        let f = DegreeTwo::new(1e-7, -1e-7, 0.0, 0.0, 0.0).poly();
        let got = walk(&f, eps);
        println!("double: dropped {} -> {got:?}", dropped(&f, eps));
        assert!(got.is_err(), "a double root certified: {got:?}");
        let piece = core::f64::consts::TAU / f64::from(SUBDIVISION_START);
        let at = -PI + piece * 9.0 + piece * SPLITS[0].get();
        // sin(t − at) · 1e-3: roots at `at` and `at + π`.
        let (s, c) = at.sin_cos();
        let f = DegreeTwo::new(0.0, -1e-3 * s, 1e-3 * c, 0.0, 0.0).poly();
        let got = walk(&f, eps);
        println!("root at a cut -> {got:?}");
        match got {
            Ok(Roots::Certified(found)) => assert_eq!(found.count(), 2),
            other => panic!("{other:?}"),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod review3_fault_rows {
    //! Review 3 (PR 5993): `RootFault::ImpossibleCount` from legal input.
    //! The residual is the harmonics summed in another order, and the
    //! frame charges that evaluation's rounding honestly: a door that does
    //! this is legal input, so a fault here is reachable.

    use super::fixture::DegreeTwo;
    use super::*;

    const ROWS: SubdivisionRows<crate::ConicQuadricRead> =
        *crate::rows::CONIC_QUADRIC_LADDER.verify();

    #[test]
    #[ignore = "review probe"]
    fn review3_no_legal_residual_reaches_impossible_count() {
        let mut seed = 0x2545_f491_4f6c_dd1d_u64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut tally = std::collections::BTreeMap::<String, usize>::new();
        let mut faults = Vec::new();
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for i in 0..30_000 {
                let scale = 10f64.powf(-3.0 * rnd());
                let phi = core::f64::consts::TAU * rnd();
                // A near-double root (family 0), a near-quadruple one
                // (1), or a random pair of harmonics (2).
                let d = eps * 10f64.powf(3.0 * rnd() - 1.0) * (2.0 * rnd() - 1.0);
                let tiny = eps * 10f64.powf(2.0 * rnd() - 1.0);
                let (c, s) = match i % 3 {
                    0 => (
                        [scale - d, -scale * phi.cos(), tiny * (2.0 * rnd() - 1.0)],
                        [0.0, -scale * phi.sin(), tiny * (2.0 * rnd() - 1.0)],
                    ),
                    1 => (
                        // (1 − cos(t−φ))² = 3/2 − 2cos(t−φ) + cos(2(t−φ))/2
                        [
                            scale * 1.5 - d,
                            -2.0 * scale * phi.cos(),
                            0.5 * scale * (2.0 * phi).cos(),
                        ],
                        [
                            0.0,
                            -2.0 * scale * phi.sin(),
                            0.5 * scale * (2.0 * phi).sin(),
                        ],
                    ),
                    _ => (
                        [
                            scale * (2.0 * rnd() - 1.0),
                            scale * (2.0 * rnd() - 1.0),
                            scale * (2.0 * rnd() - 1.0),
                        ],
                        [
                            0.0,
                            scale * (2.0 * rnd() - 1.0),
                            scale * (2.0 * rnd() - 1.0),
                        ],
                    ),
                };
                let f = DegreeTwo::new(c[0], c[1], s[1], c[2], s[2]).poly();
                let sum: f64 = c.iter().chain(&s).map(|x| x.abs()).sum();
                let frame = SubdivisionFrame {
                    t0: -0.5,
                    t1: 0.5,
                    speed_hi: 1.0,
                    f_per_metre: 1.0,
                    f_per_metre_hi: 1.0,
                    residual_reach: None,
                };
                let residual = |t: f64| {
                    ((s[2] * (2.0 * t).sin() + c[2] * (2.0 * t).cos()) + s[1] * t.sin())
                        + (c[1] * t.cos() + c[0])
                };
                let noise = 16.0 * f64::EPSILON * sum;
                let got = f.read(noise, |terms| {
                    certified_subdivision(terms, &residual, &frame, &ROWS, None, band)
                });
                let key = match &got {
                    Ok(Roots::Certified(found)) => format!("certified {}", found.count()),
                    Ok(other) => format!("{other:?}").chars().take(12).collect(),
                    Err(RootRefusal::Touch(_)) => "touch".into(),
                    Err(RootRefusal::Escalated(_)) => "escalated".into(),
                    Err(RootRefusal::Unsettled(u)) => format!("{u:?}"),
                    Err(RootRefusal::Fault(fault)) => {
                        faults.push((eps, i % 3, c, s));
                        format!("FAULT {fault:?}")
                    }
                };
                *tally.entry(format!("{eps:e} {key}")).or_default() += 1;
            }
        }
        println!("{tally:#?}");
        assert!(faults.is_empty(), "legal residuals fault: {faults:?}");
    }
}

/// **A trigonometric polynomial standing for a rounded `F`**, for the
/// rows of the subdivision and its readers: its harmonics, the true `F`
/// to within a declared `noise`, read as [`Local`].
#[cfg(test)]
pub(crate) mod fixture {
    use super::{Local, MAX_DEGREE, Terms};
    use geom_core::Rounded;

    /// A trigonometric polynomial `Σₖ cos[k]·cos kθ + sin[k]·sin kθ` of
    /// degree `degree ≤ MAX_DEGREE`; coefficients past `degree`, and
    /// `sin[0]`, are not read.
    pub(crate) struct TrigPoly<T> {
        /// The cosine coefficients, by harmonic.
        pub(crate) cos: [T; MAX_DEGREE + 1],
        /// The sine coefficients, by harmonic.
        pub(crate) sin: [T; MAX_DEGREE + 1],
        /// The highest harmonic read.
        pub(crate) degree: u8,
    }

    impl<T: geom_core::Real> TrigPoly<T> {
        /// The harmonics `1..=N` read, `N` the degree capped at four, each
        /// with its `k` as a scalar.
        fn harmonics(&self) -> impl Iterator<Item = (usize, T)> {
            (1..=self.degree.min(4)).map(|k| (usize::from(k), T::integer(k)))
        }

        /// **A bound on the true `F`'s `|F⁗|`** where the harmonics are
        /// within `noise` of it: `Σ k⁴Aₖ`, the error charged at `N⁴·noise`
        /// (Bernstein's inequality at degree `N`, carried on the top
        /// harmonic's term).
        pub(crate) fn fourth_bound(&self, noise: T) -> T {
            let top = usize::from(self.degree.min(4));
            self.harmonics().fold(T::zero(), |acc, (k, kf)| {
                let amp = (self.cos[k].powi(2) + self.sin[k].powi(2)).sqrt();
                let amp = if k == top { amp + noise } else { amp };
                acc + kf.powi(4) * amp
            })
        }

        /// **The polynomial read as the walk's [`Terms`] under `noise`**:
        /// [`Terms::Local`] with its jet ([`Self::taylor_at`]), its `|F⁗|`
        /// bound ([`Self::fourth_bound`]) and its degree, each under the
        /// one `noise`, handed to `go`.
        pub(crate) fn read<R>(&self, noise: T, go: impl FnOnce(Terms<'_, T>) -> R) -> R {
            let jet = |t| self.taylor_at(t, noise);
            go(Terms::Local(Local {
                at: crate::half_angle::LocalJet::Charged(&jet),
                fourth: crate::half_angle::Fourth::Everywhere {
                    bound: self.fourth_bound(noise),
                    per_metre: None,
                },
                degree: self.degree.min(4),
            }))
        }

        /// **`F` and its first three derivatives at `t`**, each with a bound
        /// on its distance from the true one where the harmonics are within
        /// `noise` of it: the `k`-th derivative of an error bounded by
        /// `noise` is bounded by `Nᵏ·noise` (Bernstein's inequality, degree
        /// `N`). The `j`-th derivative's harmonic `k` is `kʲ` times the
        /// harmonic turned by `jπ/2`: the four turns repeat with period four.
        pub(crate) fn taylor_at(&self, t: T, noise: T) -> [Rounded<T>; 4] {
            let mut sc = [(T::zero(), T::one()); MAX_DEGREE + 1];
            for (k, kf) in self.harmonics() {
                sc[k] = (kf * t).sin_cos();
            }
            let derivative = |j: u8| {
                self.harmonics().fold(T::zero(), |acc, (k, kf)| {
                    let (sk, ck) = sc[k];
                    let (c, s) = (self.cos[k], self.sin[k]);
                    let lever = kf.powi(i32::from(j));
                    match j % 4 {
                        0 => acc + lever * (c * ck + s * sk),
                        1 => acc + lever * (s * ck - c * sk),
                        2 => acc - lever * (c * ck + s * sk),
                        _ => acc + lever * (c * sk - s * ck),
                    }
                })
            };
            let value = self.harmonics().fold(self.cos[0], |acc, (k, _)| {
                acc + self.cos[k] * sc[k].1 + self.sin[k] * sc[k].0
            });
            let top = self.degree.min(4);
            let deg = T::integer(top);
            let charged = |value: T, order: i32| Rounded {
                value,
                error: deg.powi(order) * noise,
            };
            [
                charged(value, 0),
                charged(derivative(1), 1),
                charged(derivative(2), 2),
                charged(derivative(3), 3),
            ]
        }
    }

    /// A trigonometric polynomial of degree two,
    /// `c₀ + c₁ cos θ + s₁ sin θ + c₂ cos 2θ + s₂ sin 2θ`: what
    /// the ladder's quartic in the tangent half-angle describes.
    #[derive(Clone, Copy)]
    pub(crate) struct DegreeTwo<T> {
        /// The constant.
        pub(crate) c0: T,
        /// The first harmonic's cosine coefficient.
        pub(crate) c1: T,
        /// The first harmonic's sine coefficient.
        pub(crate) s1: T,
        /// The second harmonic's cosine coefficient.
        pub(crate) c2: T,
        /// The second harmonic's sine coefficient.
        pub(crate) s2: T,
    }

    impl<T: geom_core::Real> DegreeTwo<T> {
        /// `c₀ + c₁ cos θ + s₁ sin θ + c₂ cos 2θ + s₂ sin 2θ`.
        pub(crate) fn new(c0: T, c1: T, s1: T, c2: T, s2: T) -> Self {
            Self { c0, c1, s1, c2, s2 }
        }

        /// The same polynomial as a [`TrigPoly`].
        #[must_use]
        pub(crate) fn poly(&self) -> TrigPoly<T> {
            let z = T::zero();
            TrigPoly {
                cos: [self.c0, self.c1, self.c2, z, z],
                sin: [z, self.s1, self.s2, z, z],
                degree: 2,
            }
        }
    }
}
