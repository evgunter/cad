//! **The conics: a circle and an ellipse carrier, and what they share.**
//!
//! [`Curve3::Circle`] and [`Curve3::Ellipse`] are two kinds: a circle is
//! not degraded into an ellipse with equal semi-axes, and an ellipse is
//! not a circle with a stretch. What the two share is named once and
//! held by each:
//!
//! - **The placement**, [`Frame`]: `axis` the unit plane normal and
//!   `u_ref` the unit seam, `θ = 0` on it, read at the conic's centre
//!   ([`Conic::frame`]). A reading of the placement alone (a point's
//!   in-plane components, the frame reversed or moved) is [`Frame`]'s.
//! - **The readings either kind answers**, the [`Conic`] trait: the point
//!   and the derivatives at `θ`, the angle of a point and its parameter on
//!   a branch, the speed bounds, the major frame. A reader that treats the
//!   two kinds alike takes a `&dyn Conic` ([`Curve3::conic`]); it never
//!   assembles its own `(centre, axis, u_ref, a, b)` from the fields.
//!
//! Each kind keeps its own shape beside its frame: a [`Circle`] its
//! `radius`, an [`Ellipse`] its `semi_u` along `u_ref` and `semi_v` along
//! `v_ref`, **in stored order**. An ellipse's `u_ref` is a principal
//! direction along either semi-axis, so the order is where the seam sits,
//! not which semi-axis is larger; which one is larger is a reading of the
//! ellipse ([`Ellipse::semi_axes_by_size`], [`Ellipse::major_frame`]), and
//! on a near-circle it is rounding, so a reader that needs the major
//! direction takes it from the surface the ellipse is a section of
//! ([`Ellipse::section_frame`]).
//!
//! # Where a conic is held
//!
//! A conic stores ONE point. A circle's is its centre. An ellipse's is
//! its centre or a point of its arc, and its private placement says
//! which; the other is derived by name on each read.
//!
//! - **Held at its centre** ([`Circle::new`], [`Ellipse::new`], and the
//!   doors over them): the placement stands at the centre as given, and
//!   a point is `center + u_ref·(a·cos θ) + v_ref·(b·sin θ)`. Every bit
//!   a file or a caller stated is kept, and a point at a quarter turn is
//!   the centre moved by one semi-axis exactly.
//! - **Held on its arc** ([`Ellipse::anchored`]): the placement stands
//!   at the **anchor**, a point of the ellipse, with the pair
//!   `(cos θ₀, sin θ₀)` of the anchor's eccentric anomaly from `u_ref`
//!   beside it. A point is summed from the anchor,
//!   `anchor + u_ref·a·(cos θ − cos θ₀) + v_ref·b·(sin θ − sin θ₀)`, the
//!   first offset read as `−(2·sin²(θ/2) − (1 − cos θ₀))`. The centre is
//!   `anchor − u_ref·(a·cos θ₀) − v_ref·(b·sin θ₀)` ([`Conic::center`],
//!   [`Conic::frame`]), derived on each read and so rounded at the
//!   semi-axes' scale; a reader that wants a centre as a datum reads
//!   that, and nothing stores it.
//!
//! An ellipse is minted on its arc with the anchor at the seam's own
//! vertex, `θ₀ = 0`, the pair `(1, 0)`: a point is then
//! `anchor − u_ref·a·2·sin²(θ/2) + v_ref·b·sin θ`, with no cancellation
//! at any `θ`, and a point near the anchor holds to the rounding of its
//! own coordinates however long the semi-axes. A section whose centre
//! lies a megametre off the arc it serves is stored at the arc.
//!
//! **A re-seam moves parameter zero and never the anchor.** Turning the
//! seam a quarter or a half turn ([`Ellipse::seamed_near`]) permutes
//! `u_ref`, the semi-axes and the pair exactly, and the anchor is the
//! stored one bit for bit; so the anchor is the point at `θ = 0` only
//! until the seam is turned. The parameter stays the eccentric anomaly
//! from `u_ref`, which is what every reader pairs with the principal
//! directions. With the anchor a quarter or a half turn from the seam
//! the parameter itself carries that turn, and a point near the anchor
//! holds to the semi-axis's rounding, not its own. The derived centre is
//! read from the same anchor at every seam, but not to the same bits: at
//! `f64` a quarter turn takes the turned seam renormalized
//! ([`Frame::quarter_turned_renormalized`]), a rounding apart from the
//! frame's own `v`, and the centre read through the turned frame moves
//! by a few roundings of the semi-axis, more as the seam handed in
//! nears the axis; across a half turn, which is exact, it does not move.
//!
//! The placement is private to this module, and nothing outside it asks
//! which point a conic holds. Where a conic is, against a foreign point
//! or along a direction, is read through it from the point it stores:
//! a point's height over its plane ([`Conic::height_of`]), its level and
//! direction ([`Conic::level_at`], [`Conic::azimuth`],
//! [`Conic::unit_in_plane`]), and the conic's height along a direction
//! as a first harmonic about that point, posed per placement inside one
//! opaque value that answers at a parameter, over a window, at its
//! extremes and at its roots ([`Conic::height_along`], [`Height`]). Its
//! centre is a datum of the whole conic ([`Conic::centre`], a
//! [`Centre`] no decision reads), and the stored
//! data are walked by name ([`Curve3::data`], whose datum for the stored
//! point is [`CurveDatum::Center`] or [`CurveDatum::Anchor`]). A motion
//! of the conic maps its one placement ([`Circle::placed`],
//! [`Ellipse::mapped`]), so the image is held as the conic was; a conic
//! made from a conic is such a map, never a constructor called on pieces
//! read off its frame: a translation ([`Circle::translated`],
//! [`Ellipse::translated`]), a concentric circle
//! ([`Circle::concentric`]), a homothety ([`Circle::homothety`]), a run
//! back ([`Ellipse::reversed`]), a re-seam at a vertex
//! ([`Ellipse::seamed_toward`]) or a circle's zero at an azimuth
//! ([`Circle::started_toward`]).
//!
//! A reader that asks where the conic is asks the conic: its point
//! ([`Conic::point_at`]), a point's parameter ([`Conic::azimuth`]), its
//! extent along a direction over a span ([`Conic::extent_along`]) and
//! its cover over a span ([`Conic::cover_over`]), each stated from the
//! stored point. The directions ([`Conic::axis`], and as its unit
//! witness [`Conic::axis_unit`]; [`Conic::u_ref`], [`Conic::v_ref`])
//! are stored and derive nothing.
//!
//! Each conic evaluates one way, [`Conic::point_at`], and
//! [`Conic::running_point`] is that evaluation operation for operation
//! with its bound. The derivatives read no position and are the same
//! however the conic is held.
//!
//! [`CurveDatum::Center`]: crate::CurveDatum::Center
//! [`CurveDatum::Anchor`]: crate::CurveDatum::Anchor
//!
//! # Conventions
//!
//! - **The parameter** `θ` is in radians, domain ℝ, period 2π, and winds
//!   counterclockwise viewed from the tip of `axis` (right-hand rule). A
//!   circle's is its angle, `|dP/dθ| = radius`; an ellipse's is its
//!   **eccentric anomaly**, not arc length and not the polar angle of the
//!   point: `|dP/dθ|² = semi_u²sin²θ + semi_v²cos²θ` varies between the
//!   two semi-axes.
//! - **A unit frame, by its type.** The frame is a `RigidMotion`, its
//!   axes unit and square to the rounding of the mint that made it, so
//!   nothing that reads a conic normalizes it: the sizes are the lengths
//!   every speed and curvature bound is stated at, and the frame's axes
//!   carry no length of their own to rescale them by. Square only to that
//!   rounding: a stored seam stands up to a few units of roundoff off
//!   square to its axis (6.8e-17 on a flat cone's section), and the curve
//!   the stored numbers state then leaves the plane through its stored
//!   point normal to its axis by `a·|u_ref·axis|·(1 − cos θ)` from the seam
//!   (8.3e-9 m at `θ = 0.5` on a semi-axis of 1e9).
//!   [`Conic::height_of`], [`Conic::along`] and every [`Height`] reading
//!   take the frame as square, so they read that plane and not the stated
//!   curve's departure from it
//!   (`work/onecopy/a-conics-harmonic-takes-its-stored-seam-as-square-to-its-axis.md`).
//! - **Sizes are [`Size`]s** (DESIGN `[sizes]`). A radius and both
//!   semi-axes are lengths, in metres, finite and strictly positive:
//!   the constructors ([`Circle::new`], [`Ellipse::new`]) take them
//!   minted, and a producer that computes one decides its own pose
//!   before it mints. The other orientation is the frame's, never a
//!   size's sign. An enclosure across zero is a size, and the speed
//!   readers read it soundly; a size near zero is a short length, which
//!   certification's span meter refuses ([`speed_floor`]).
//! - **Equal semi-axes are an ellipse.** Whether a configuration is a
//!   circle or an ellipse is decided once by its pose (a section table's
//!   tilt reading), never by comparing the semi-axes.
//! - **The seam.** A section's arcs are seamed at an end of one axis
//!   the ellipse decides ([`Ellipse::seamed_across`]), the end nearer the
//!   arc, so every arc of one section is an exact restatement of the
//!   others: a quarter turn rounds, and two arcs seamed a quarter apart
//!   would state two curves. An arc's parameter then lies within a
//!   quarter turn of zero. Re-seaming one ellipse at the principal vertex
//!   nearest a part of it ([`Ellipse::seamed_near`]) puts the parameter
//!   there near zero, at the cost of that rounding; held on its arc away
//!   from the seam, a point holds to the semi-axis's rounding ("Where a
//!   conic is held").
//! - **One branch rule.** A point's parameter is its direction
//!   ([`Conic::azimuth`]) read within half a turn of a reference
//!   ([`Azimuth::near`]): a parameter the caller holds, or a span's middle
//!   ([`Conic::param_in`]).
//!
//! # Two conics compared
//!
//! Code comparing two conics asks one of three questions, each a door of
//! the conic and none a read of two centres or frames:
//!
//! - **the same content** ([`Conic::same_content_by`]): the two store
//!   one conic, value for value; [`Curve3::same_content`] reads it;
//! - **the same locus, in either sense, exactly** ([`Conic::same_locus`]):
//!   the curves the two sets of stored numbers state are one point set,
//!   decided in exact arithmetic ([`Statement`]), and
//!   [`Conic::restates`] where one is the other's exact negation;
//! - **one's level along the other's position**, read as a sign pattern.
//!
//! [`speed_floor`]: crate::carrier_speed::speed_floor

#![allow(
    clippy::disallowed_methods,
    reason = "the conic's own module: the centre is derived here and nowhere else"
)]

use geom_core::k_stats::{Pick, choose};
use geom_core::lift::{Lift, TryLift};
use geom_core::spline::SpanLocate;
use geom_core::{
    Decide, Margin, Point3, Real, Rounded, Size, SizeRefusal, StoredHarmonic, UnitVec3, Vec3,
};

use crate::azimuth::{self, Azimuth};
use crate::cover::{Cover, EllipseGauge, ParamWindow, Pieced};
use crate::curves::boxes::ArcWindow;
use crate::curves::{Curve3, Line};
use crate::frame::Frame;

mod locus;
pub use locus::Statement;

/// **A full circle**, `P(θ) = center + (u_ref·cos θ + v_ref·sin θ)·radius`.
///
/// Its invariants: the axis is unit, the radius a [`Size`], and the seam (`u_ref`) is carried whether
/// or not a reader reads it.
#[derive(Clone, Copy, Debug)]
pub struct Circle<T: Real> {
    /// The placement, at the centre: `axis` the unit plane normal
    /// (right-hand winding), `u_ref` the seam, where `θ = 0` lives.
    at: Frame<T>,
    /// The radius in metres, a size.
    radius: Size<T>,
}

/// **Which point an ellipse's placement stands at** ([module
/// docs](self), "Where a conic is held"). Matched in this module only.
#[derive(Clone, Copy, Debug)]
enum Held<T: Real> {
    /// At the centre.
    Centre,
    /// At the anchor, a point of the arc.
    Arc {
        /// `(cos θ₀, sin θ₀)` of the anchor's eccentric anomaly from
        /// `u_ref`: `(1, 0)` as minted, and one of `(±1, 0)`, `(0, ±1)`
        /// wherever the seam's turns were decided. A re-seam turns
        /// `u_ref` and this pair by one exact permutation and leaves the
        /// anchor where it is.
        phase: (T, T),
    },
}

/// **A full ellipse**,
/// `P(θ) = center + u_ref·(semi_u·cos θ) + v_ref·(semi_v·sin θ)`, `u_ref`
/// a principal direction.
#[derive(Clone, Copy, Debug)]
pub struct Ellipse<T: Real> {
    /// The placement: `axis` the unit plane normal (right-hand
    /// winding), `u_ref` the seam, where `θ = 0` lives, a principal
    /// direction along either semi-axis, and `origin` the one point the
    /// ellipse stores, which `held` names.
    at: Frame<T>,
    /// Which point `at` stands at.
    held: Held<T>,
    /// The semi-axis along `u_ref`, in metres, a size.
    semi_u: Size<T>,
    /// The semi-axis along `axis × u_ref`, likewise.
    semi_v: Size<T>,
}

/// **A conic's centre, a datum of the whole conic and not a point of
/// it** ([`Conic::centre`]): stored on a conic held at its centre,
/// derived on one held on its arc and then rounded at the semi-axes'
/// scale ([module docs](self), "Where a conic is held").
///
/// It cannot be added to a vector, and no decision reads it: where the
/// conic is, at a parameter, along it or against a point, is read from
/// the point it stores. Its two doors, [`Self::axis_line`] and
/// [`Self::coordinates`], are gated (`clippy.toml`
/// `disallowed-methods`), each caller stating why, and the callers are a
/// closed list: a reporter into a format that is centre-form by its own
/// definition, and a mint of a new entity's datum (a surface about a
/// conic's axis, a section loop's turning axis).
#[derive(Clone, Copy, Debug)]
pub struct Centre<T: Real> {
    point: Point3<T>,
    axis: UnitVec3<T>,
}

impl<T: Real> Centre<T> {
    /// The line through the centre along the conic's stored axis.
    #[must_use]
    pub fn axis_line(&self) -> Line<T> {
        Line {
            origin: self.point,
            dir: self.axis,
        }
    }

    /// The centre's coordinates.
    #[must_use]
    pub fn coordinates(&self) -> Point3<T> {
        self.point
    }
}

/// An ellipse's principal frame with a chosen principal direction first
/// ([`Conic::major_frame`], [`Ellipse::section_frame`]): the reading of
/// which semi-axis is the major one, for a reader whose formula needs the
/// major vertex (a focus on the major axis, a lever at the farthest reach
/// along it).
#[derive(Clone, Copy, Debug)]
pub struct MajorFrame<T: Real> {
    /// The semi-axis along `major_dir`.
    pub major: T,
    /// The semi-axis along `axis × major_dir`.
    pub minor: T,
    /// The principal direction read as the major one: `u_ref`, or
    /// `axis × u_ref`.
    pub major_dir: Vec3<T>,
    /// The carrier parameter at `center + major_dir·major`: `0`, or
    /// `π/2` where `major_dir` is `axis × u_ref`.
    pub phase: T,
}

/// **The readings a circle and an ellipse both answer.** See the
/// [module docs](self) for the conventions every method reads.
///
/// The evaluators are each kind's own formula, fixed in its evaluation
/// order (D9), and [`Curve3`]'s evaluators call them, so a reader through
/// this trait builds the very bits [`Curve3::eval`] does.
pub trait Conic<T: Real>: core::fmt::Debug {
    /// **The principal frame at the centre**: the stored placement of a
    /// conic held at its centre, and for one held on its arc its
    /// placement moved back to the derived centre ([`Self::center`]).
    fn frame(&self) -> Frame<T>;

    /// The unit plane normal, as stored.
    fn axis(&self) -> Vec3<T>;

    /// [`Self::axis`] as the unit direction it is stored as
    /// ([`Frame::axis_unit`]), for a reader that hands the direction on
    /// as a witness.
    fn axis_unit(&self) -> UnitVec3<T>;

    /// The unit seam, as stored: the direction `θ = 0` lies along.
    fn u_ref(&self) -> Vec3<T>;

    /// `axis × u_ref`, crossed on each read as [`Frame::v_ref`] is.
    fn v_ref(&self) -> Vec3<T>;

    /// `(semi_u, semi_v)` in stored order: a circle's are its radius
    /// twice. Both are [`Size`]s; an enclosure may reach below zero, and
    /// the speed readers below read it soundly.
    fn semi_axes(&self) -> (T, T);

    /// [`Conic::semi_axes`] as the sizes they are stored as.
    fn semi_sizes(&self) -> (Size<T>, Size<T>);

    /// The point at `theta`.
    fn point_at(&self, theta: T) -> Point3<T>;

    /// `dP/dθ` at `theta`.
    fn derivative_at(&self, theta: T) -> Vec3<T>;

    /// The point and `dP/dθ` at `theta`, each half bit for bit its own
    /// evaluator's.
    fn jet_at(&self, theta: T) -> (Point3<T>, Vec3<T>);

    /// `d²P/dθ²` at `theta`, the negated offset from the centre
    /// (`P + P″ = center` in ℝ).
    fn second_derivative_at(&self, theta: T) -> Vec3<T>;

    /// **The direction of `p` about the centre, in the conic's unit
    /// coordinates**: the angle it is read as ([`Azimuth::near`],
    /// [`Azimuth::principal`]) is the parameter whose point `p` is, for a
    /// point of the conic, and the parameter of its projection along the
    /// centre's ray (scaled per axis on an ellipse) otherwise.
    fn azimuth(&self, p: Point3<T>) -> Azimuth<T>;

    /// The least speed `|P′|` over the carrier: the smaller semi-axis,
    /// floored at zero, which a speed never falls below.
    fn speed_lo(&self) -> T;

    /// The greatest speed `|P′|` over the carrier, and a bound on `|P″|`:
    /// the larger semi-axis, held above the smaller's negation so the
    /// bound holds over an enclosure that reaches below zero.
    fn speed_hi(&self) -> T;

    /// The speed `|P′(θ)|` at `theta`, held to
    /// `[`[`Self::speed_lo`]`, `[`Self::speed_hi`]`]`: a circle's is its
    /// radius's magnitude at every scalar, the radius itself wherever it
    /// is a point.
    fn speed_at(&self, theta: T) -> T;

    /// The principal frame with the larger semi-axis first, whichever the
    /// seam is at; a tie, and a circle, keep the seam's own axis.
    fn major_frame(&self) -> MajorFrame<T>;

    /// **The point at the parameter `theta` with a first-order running
    /// bound on its rounding** ([`Rounded`]): [`Self::point_at`]
    /// operation for operation, so its value is that point bit for bit.
    /// `theta`, the frame, the sizes and the stored centre or anchor are
    /// taken as exact. Every operation is charged its rounding: each sine
    /// or cosine read an ulp, and on an ellipse held on its arc the
    /// half-angle square and the two differences with the anchor's phase
    /// their own.
    fn running_point(&self, theta: T) -> [Rounded<T>; 3];

    /// **The conic's statement as it stores it** ([`Statement`]): opaque,
    /// read only by the comparisons of two conics below.
    fn statement(&self) -> Statement<T>;

    /// **Whether `other` stores the same conic, each value read by
    /// `same`** (the first of the three comparisons of two conics, module
    /// docs "Two conics compared"): one kind, one placement (the stored
    /// point, its axis and seam), held at one point and phase, one pair of
    /// semi-axes. It answers whether the two are one stored value, never
    /// whether two statements describe one locus.
    fn same_content_by(&self, other: &dyn Conic<T>, same: &dyn Fn(T, T) -> bool) -> bool {
        self.statement().same_content_by(&other.statement(), same)
    }

    /// **Whether `other` is this conic restated by exact negation**: this
    /// conic itself, its seam a half turn on, run back, or both, every
    /// number it stores (the stored frame's `v` too) one plain constant
    /// equal to its counterpart. Such a pair is one locus at every
    /// scalar and through every lift of its frame, as it is stated.
    fn restates(&self, other: &dyn Conic<T>) -> bool
    where
        T: SpanLocate,
    {
        self.statement().restated_as(&other.statement())
    }

    /// **Whether this conic and `other` are one locus, in either sense,
    /// exactly** (module docs, "Two conics compared"): the curves their
    /// stored numbers state are one point set in ℝ, whatever their kinds,
    /// placements, seams or senses. `Some(true)` where they are, decided
    /// in exact arithmetic on the stored numbers, or by [`Self::restates`];
    /// `Some(false)` where they are not. `None` where a number either
    /// stores is no plain `f64` constant (an enclosure wider than a point)
    /// or lies outside the range the exact arithmetic is exact over
    /// ([`Statement`]). A statement rounded from the other (a seam turned
    /// a quarter turn, a centre derived from an anchor) states another
    /// curve, and reads `Some(false)` wherever the rounding moved a bit.
    fn same_locus(&self, other: &dyn Conic<T>) -> Option<bool>
    where
        T: SpanLocate,
    {
        self.statement().same_locus(&other.statement())
    }

    /// **The conic's plane**: a point of it and its stored unit normal.
    /// The point is the one the conic stores (its centre, or the anchor of
    /// an ellipse held on its arc), which lies in the plane as stored; it
    /// is a datum of the plane, not a reading of where the conic is.
    fn plane(&self) -> (Point3<T>, Vec3<T>) {
        let at = self.statement().at;
        (at.origin(), at.axis())
    }

    /// **Whether `other` lies in this conic's plane, exactly**: the two
    /// stored axes one or opposed, and `other`'s stored point at height
    /// zero over this conic's plane in ℝ. `None` where a number either
    /// reads is no plain `f64` constant.
    fn same_plane(&self, other: &dyn Conic<T>) -> Option<bool>
    where
        T: SpanLocate,
    {
        self.statement().same_plane(&other.statement())
    }

    /// **How far a point of either conic can lie from the other**, a
    /// bound read for a band to decide one locus within it ([module
    /// docs](self), "Two conics compared"). Each conic is `c + L·x` over
    /// the unit circle's `x`, with `L = [a·û, b·v̂]` and `c` its constant
    /// (its stored centre, or its anchor less `L·(cos θ₀, sin θ₀)`). For
    /// any orthogonal `Q`, pairing `c_e + L_e·x` with `c_f + L_f·Q·x`
    /// pairs every point of each with a point of the other within
    /// `|c_e − c_f| + ‖L_e − L_f·Q‖`, for the `Q` that best matches the
    /// two. The stored order and signs of the semi-axes change `L` by an
    /// orthogonal factor, which `Q` absorbs. The constants' difference is
    /// formed from the two stored points' difference and each anchor's
    /// offset to its constant, so no constant is rounded alone. The gap
    /// read from either side is the same but for rounding, and the larger
    /// is taken, so the gap does not depend on the order of the pair; it
    /// is the same to the bit either way round.
    ///
    /// **Two round conics are the exception** (two circles, or an ellipse
    /// of equal semi-axes against either): their `‖L_e − L_f·Q‖` is read
    /// from their radii and the chord between their normals alone, with no
    /// `Q` between their seams, whose cosine and sine would round at a
    /// generic turn; it is the norm for the pairing through a line both
    /// planes hold.
    ///
    /// The gap is stated as computed, with no charge: a reader that
    /// decides it against a band, where its rounding is not inside the
    /// run's admission, charges it there. A degenerate side (a zero
    /// semi-axis, or `a·b·a′·b′` underflowing) has no way up, and its gap
    /// is NaN: a band reading it escalates.
    fn pairing_gap(&self, other: &dyn Conic<T>) -> T {
        self.statement().gap(&other.statement())
    }

    /// **The centre as a bare point**: the frame's origin. Stored where
    /// the conic is held at it; derived from the anchor where it is held
    /// on its arc, and then rounded at the semi-axes' own scale. A gated
    /// read (`clippy.toml`), each caller owed a reading through the
    /// conic's position; the centre as a datum, for a reporter or a mint
    /// of a new entity's datum, is [`Self::centre`], spelt one letter
    /// apart.
    fn center(&self) -> Point3<T> {
        self.frame().origin()
    }

    /// **The centre as a datum** ([`Centre`]): stored where the conic is
    /// held at it; derived from the stored point where it is held on its
    /// arc, and then rounded at the semi-axes' own scale. Never panics: a
    /// reader does not choose the placement, so it may not fail by it.
    /// Not [`Self::center`], one letter apart: that hands out the bare
    /// point, a gated read owed a reading through the position.
    fn centre(&self) -> Centre<T> {
        let frame = self.frame();
        Centre {
            point: frame.origin(),
            axis: frame.axis_unit(),
        }
    }

    /// **`p` in the conic's unit coordinates**: its in-plane components
    /// over the semi-axes, `((p − c)·u_ref/a, (p − c)·v_ref/b)`, in which
    /// the conic is the unit circle and its parameter the polar angle.
    /// Held on its arc, read from the anchor, `(cos θ₀ + x/a, sin θ₀ + y/b)`
    /// with `(x, y)` `p`'s components from it; the centre is not formed.
    fn unit_in_plane(&self, p: Point3<T>) -> (T, T) {
        self.unit_of(p - self.frame().origin())
    }

    /// **The `(lo, hi)` of `(P(θ) − origin)·n` over `window`**:
    /// [`Self::height_along`]'s [`Height::extent`]. `n` need not be unit.
    fn extent_along(&self, window: &ArcWindow<T>, origin: Point3<T>, n: Vec3<T>) -> (T, T) {
        self.height_along(origin, n).extent(window)
    }

    /// **The conic's height along `n` from `o`**, `(P(θ) − o)·n`, a first
    /// harmonic in `θ` stated from the point the conic stores ([`Height`]).
    /// `n` need not be unit. Its parts are [`Self::along`]'s, read with the
    /// frame taken as square ("A unit frame, by its type").
    fn height_along(&self, o: Point3<T>, n: Vec3<T>) -> Height<T>;

    /// **The cover of the arc over `window`**, stated from the point
    /// the conic stores. This body is a conic held at its centre's
    /// ([`Cover::arc`] on its frame); a kind that can be held elsewhere
    /// states its own. `None` for a datum that is not a finite number.
    fn cover_over(&self, window: ParamWindow<T>) -> Option<Cover<T>> {
        Cover::arc(&self.frame(), self.semi_axes(), window)
    }

    /// **The arc in pieces over `windows`, read for each piece's
    /// nearest from a point**: each piece as [`Self::cover_over`]
    /// covers it.
    fn pieces_over(&self, windows: &[ParamWindow<T>]) -> Pieced<T> {
        Pieced::arcs(&self.frame(), self.semi_axes(), windows)
    }

    /// **`p`'s height over the conic's plane**, `(p − x)·axis`, `x` the
    /// point the conic stores: its centre, or the anchor of an ellipse held
    /// on its arc, which lies in the plane as stored. Read at `p`'s own
    /// distance from that point, so a point beside the anchor reads at
    /// the arc's scale however far the centre lies; the offset is posed
    /// so its digits are its own ([`crate::plane_offset`]), and a point
    /// formed far from it carries only its own coordinates' rounding. The
    /// plane is the one normal to the stored axis: the frame is taken as
    /// square ("A unit frame, by its type").
    fn height_of(&self, p: Point3<T>) -> T {
        crate::frame::plane_offset(self.frame().origin(), self.axis(), p)
    }

    /// **The conic's level at the foreign point `p`** (the frame taken as
    /// square, "A unit frame, by its type"), with its
    /// gradient: `F = X²/a² + Y²/b² − 1`, `(X, Y)` the in-plane
    /// components of `p` from the centre along `(u_ref, v_ref)` and
    /// `(a, b)` the stored semi-axes, and `(∂F/∂X, ∂F/∂Y) = (2X/a², 2Y/b²)`.
    /// Negative inside, positive outside, zero on the conic; the height
    /// of `p` over the plane plays no part. Held at its centre, `X` and
    /// `Y` are read from it; held on its arc, from the anchor, and `F` is
    /// formed as `2(cos θ₀·x/a + sin θ₀·y/b) + (x/a)² + (y/b)²`, `(x, y)`
    /// `p`'s components from the anchor, with no cancellation: a point
    /// beside the arc there reads its defect at the arc's scale.
    fn level_at(&self, p: Point3<T>) -> (T, (T, T)) {
        centred_level(self.unit_in_plane(p), self.semi_axes())
    }

    /// **The vector `w` in the conic's unit coordinates**:
    /// `(w·u_ref/a, w·v_ref/b)`, [`Self::unit_in_plane`] for an offset
    /// rather than a point.
    fn unit_of(&self, w: Vec3<T>) -> (T, T) {
        let (a, b) = self.semi_axes();
        (w.dot(self.u_ref()) / a, w.dot(self.v_ref()) / b)
    }

    /// **The conic's harmonic along `n`**: `(a·(u_ref·n), b·(v_ref·n))`,
    /// so `(P(θ) − center)·n = first·cos θ + second·sin θ`. `n` need not
    /// be unit: the pair is linear in it.
    ///
    /// Read off `n`'s part across the conic's plane, `(â × n) × â`, which
    /// the frame's directions see as `n` itself, formed with no
    /// cancellation: as the conic turns parallel to `n`'s plane, `n·û` and
    /// `n·v̂` are differences of nearly equal terms, each off by `u`, so
    /// the harmonic's phase would be `u/sin` off and a graze's point
    /// `r·u/sin` along the conic. `â × n = â × (n ∓ |n|·â)`, and
    /// `n − |n|·â` (or `n + |n|·â`, the conic facing away) is formed to `u`
    /// of its own size, so its cross with `â` cancels nothing. Away from parallel both
    /// forms are as good, so the choice at `â·n = 0` is free.
    fn along(&self, n: Vec3<T>) -> (T, T) {
        let (a, b) = self.semi_axes();
        let axis = self.axis();
        let across = |m: Vec3<T>| axis.cross(m).cross(axis);
        // `|n|·â`, so the difference rounds at `n`'s own scale.
        let scaled = axis * n.norm();
        let (facing, away) = (across(n - scaled), across(n + scaled));
        let key = axis.dot(n);
        let d = Vec3::new(
            key.select_le_zero(away.x, facing.x),
            key.select_le_zero(away.y, facing.y),
            key.select_le_zero(away.z, facing.z),
        );
        // `(â × m) × â` is `m`'s part across the plane only for a unit
        // `â`; the frame's axis is unit by the conic's convention.
        (a * self.u_ref().dot(d), b * self.v_ref().dot(d))
    }

    /// **The conic's belly across the plane through `o` with unit
    /// normal `n`**: of its height there, `D + A cos θ + B sin θ`, the
    /// reach `√(A² + B²) − |D|` of its extreme nearer the plane past it
    /// (positive where the conic crosses the plane, negative where it
    /// stands clear by that much). Read from the placement the conic
    /// stores, which no reader sees: its stored point (its centre, or the
    /// anchor of an ellipse held on its arc), axis, seam and semi-axes,
    /// the across-seam direction crossed exactly rather than read rounded,
    /// and posed so its digits are the belly's own
    /// ([`Real::harmonic_belly`]); never as the difference of the swing
    /// and the offset, which are each of the conic's size where the belly
    /// is the band's (a far-centred conic grazing the plane).
    fn belly_along(&self, o: Point3<T>, n: Vec3<T>) -> T;

    /// **The parameter of `p` within half a turn of `span`'s middle**:
    /// its [direction](Self::azimuth) read [near](Azimuth::near) the
    /// middle.
    fn param_in(&self, p: Point3<T>, (t0, t1): (T, T)) -> T
    where
        T: Decide,
    {
        self.azimuth(p).near(crate::mid_param(t0, t1))
    }

    /// The semi-axis vectors `semi_u·u_ref` and `semi_v·v_ref`, in stored
    /// order: the conic is `center + cos θ·first + sin θ·second`.
    fn semi_axis_vectors(&self) -> (Vec3<T>, Vec3<T>) {
        self.statement().axes()
    }

    /// A bound on the curvature over the carrier, `speed_hi / speed_lo²`:
    /// an ellipse's tightest bend, at the ends of its larger semi-axis.
    fn curvature_hi(&self) -> T {
        self.speed_hi() / self.speed_lo().powi(2)
    }

    /// A bound on the speed `|P′(θ)|` over the span `(t0, t1)`: `sin θ`
    /// and `cos θ` move by at most the half-width `h` from their values
    /// at the span's middle, so `|sin θ| ≤ min(1, |sin m| + h)` and
    /// likewise `cos`; held to [`Self::speed_hi`].
    fn speed_over(&self, (t0, t1): (T, T)) -> T {
        let (a, b) = self.semi_axes();
        let h = (t1 - t0).abs() * T::from_f64(0.5);
        let (sin, cos) = crate::mid_param(t0, t1).sin_cos();
        let s = (sin.abs() + h).min(T::one());
        let c = (cos.abs() + h).min(T::one());
        ((a * s).powi(2) + (b * c).powi(2))
            .sqrt()
            .min(self.speed_hi())
    }
}

/// A borrowed conic reads as the conic, so a `&dyn Conic` held by value
/// passes where a conic is asked for.
impl<T: Real, C: Conic<T> + ?Sized> Conic<T> for &C {
    fn frame(&self) -> Frame<T> {
        (**self).frame()
    }
    fn axis(&self) -> Vec3<T> {
        (**self).axis()
    }
    fn axis_unit(&self) -> UnitVec3<T> {
        (**self).axis_unit()
    }
    fn u_ref(&self) -> Vec3<T> {
        (**self).u_ref()
    }
    fn v_ref(&self) -> Vec3<T> {
        (**self).v_ref()
    }
    fn semi_axes(&self) -> (T, T) {
        (**self).semi_axes()
    }
    fn semi_sizes(&self) -> (Size<T>, Size<T>) {
        (**self).semi_sizes()
    }
    fn point_at(&self, theta: T) -> Point3<T> {
        (**self).point_at(theta)
    }
    fn derivative_at(&self, theta: T) -> Vec3<T> {
        (**self).derivative_at(theta)
    }
    fn jet_at(&self, theta: T) -> (Point3<T>, Vec3<T>) {
        (**self).jet_at(theta)
    }
    fn second_derivative_at(&self, theta: T) -> Vec3<T> {
        (**self).second_derivative_at(theta)
    }
    fn azimuth(&self, p: Point3<T>) -> Azimuth<T> {
        (**self).azimuth(p)
    }
    fn speed_lo(&self) -> T {
        (**self).speed_lo()
    }
    fn speed_hi(&self) -> T {
        (**self).speed_hi()
    }
    fn speed_at(&self, theta: T) -> T {
        (**self).speed_at(theta)
    }
    fn major_frame(&self) -> MajorFrame<T> {
        (**self).major_frame()
    }
    fn running_point(&self, theta: T) -> [Rounded<T>; 3] {
        (**self).running_point(theta)
    }
    fn statement(&self) -> Statement<T> {
        (**self).statement()
    }
    fn center(&self) -> Point3<T> {
        (**self).center()
    }
    fn centre(&self) -> Centre<T> {
        (**self).centre()
    }
    fn extent_along(&self, window: &ArcWindow<T>, origin: Point3<T>, n: Vec3<T>) -> (T, T) {
        (**self).extent_along(window, origin, n)
    }
    fn cover_over(&self, window: ParamWindow<T>) -> Option<Cover<T>> {
        (**self).cover_over(window)
    }
    fn pieces_over(&self, windows: &[ParamWindow<T>]) -> Pieced<T> {
        (**self).pieces_over(windows)
    }
    fn along(&self, n: Vec3<T>) -> (T, T) {
        (**self).along(n)
    }
    fn belly_along(&self, o: Point3<T>, n: Vec3<T>) -> T {
        (**self).belly_along(o, n)
    }
    fn unit_in_plane(&self, p: Point3<T>) -> (T, T) {
        (**self).unit_in_plane(p)
    }
    fn height_of(&self, p: Point3<T>) -> T {
        (**self).height_of(p)
    }
    fn level_at(&self, p: Point3<T>) -> (T, (T, T)) {
        (**self).level_at(p)
    }
    fn height_along(&self, o: Point3<T>, n: Vec3<T>) -> Height<T> {
        (**self).height_along(o, n)
    }
    fn unit_of(&self, w: Vec3<T>) -> (T, T) {
        (**self).unit_of(w)
    }
    fn param_in(&self, p: Point3<T>, span: (T, T)) -> T
    where
        T: Decide,
    {
        (**self).param_in(p, span)
    }
    fn semi_axis_vectors(&self) -> (Vec3<T>, Vec3<T>) {
        (**self).semi_axis_vectors()
    }
    fn curvature_hi(&self) -> T {
        (**self).curvature_hi()
    }
    fn speed_over(&self, span: (T, T)) -> T {
        (**self).speed_over(span)
    }
}

/// A frame's origin, `u_ref` and `v_ref` entered exactly into running
/// arithmetic, `v_ref` crossed there in [`Vec3::cross`]'s order.
fn running_frame<T: Real>(f: &Frame<T>) -> RunningFrame<T> {
    use geom_core::running::{cross, exact_vec};
    let (n, u) = (exact_vec(f.axis()), exact_vec(f.u_ref()));
    (exact_point(f.origin()), u, cross(n, u))
}

/// A point's coordinates entered exactly into running arithmetic.
fn exact_point<T: Real>(p: Point3<T>) -> [Rounded<T>; 3] {
    geom_core::running::exact_vec(Vec3::new(p.x, p.y, p.z))
}

/// A frame in running arithmetic: origin, `u_ref`, `v_ref`.
type RunningFrame<T> = ([Rounded<T>; 3], [Rounded<T>; 3], [Rounded<T>; 3]);

/// **The two offsets an arc-held ellipse's point is summed from**, the
/// anchor at the anomaly whose `(cos, sin)` is `phase`:
/// `(cos θ − cos θ₀, sin θ − sin θ₀)`, the first read as
/// `−(2·sin²(θ/2) − (1 − cos θ₀))`. At the seam's own vertex,
/// `phase = (1, 0)`, they are `(−2·sin²(θ/2), sin θ)` to the bit, with no
/// cancellation at any `θ`. Each is a function of one sine of `θ` alone,
/// so an enclosure of `θ` gives the enclosure of each with no dependency
/// between two factors.
fn offsets<T: Real>(theta: T, (c0, s0): (T, T)) -> (T, T) {
    let (sh, _) = (theta * T::from_f64(0.5)).sin_cos();
    let (s, _) = theta.sin_cos();
    (-(T::from_f64(2.0) * sh.powi(2) - (T::one() - c0)), s - s0)
}

/// A sine or a cosine as computed, charged an ulp.
fn transcendental<T: Real>(x: T) -> Rounded<T> {
    Rounded {
        value: x,
        error: T::from_f64(2.0 * geom_core::UNIT_ROUNDOFF) * x.abs(),
    }
}

/// `(sin θ, cos θ)` in running arithmetic, each charged an ulp.
fn running_sin_cos<T: Real>(theta: T) -> (Rounded<T>, Rounded<T>) {
    let (s, c) = theta.sin_cos();
    (transcendental(s), transcendental(c))
}

/// [`offsets`] in running arithmetic: each sine charged an ulp, the
/// square its rounding, the halving, the doubling and the negation
/// exact.
fn running_offsets<T: Real>(theta: T, (c0, s0): (T, T)) -> (Rounded<T>, Rounded<T>) {
    let (sh, _) = (theta * T::from_f64(0.5)).sin_cos();
    let (s, _) = theta.sin_cos();
    let doubled = transcendental(sh).square().doubled();
    // The stored phase enters exact; its two differences are charged
    // their rounding, which is none at the seam's own vertex.
    let first = doubled - (Rounded::exact(T::one()) - Rounded::exact(c0));
    (-first, transcendental(s) - Rounded::exact(s0))
}

/// **The `(lo, hi)` of `p·(cos θ − cos θ₀) + q·(sin θ − sin θ₀)` over
/// `window`**, `(cos θ₀, sin θ₀)` the unit pair `phase`: an arc-held
/// conic's harmonic along a direction, less its anchor's height.
///
/// An end reads through [`offsets`], as the point there does. A crest
/// stands `A − k` over the anchor and a trough `A + k` under it,
/// `A = √(p² + q²)` and `k = p·cos θ₀ + q·sin θ₀` ([`over_anchor`]).
fn offset_extent<T: Real>(window: &ArcWindow<T>, p: T, q: T, phase: (T, T)) -> (T, T) {
    let (t0, t1) = window.span();
    let end = |t: T| {
        let (ku, kv) = offsets(t, phase);
        p * ku + q * kv
    };
    let (r0, r1) = (end(t0), end(t1));
    let (trough, crest) = offset_crests(p, q, phase);
    let hi = window.crest_outside(p, q).select_le_zero(crest, r0.max(r1));
    let lo = window
        .crest_outside(-p, -q)
        .select_le_zero(trough, r0.min(r1));
    (r0.min(r1).min(lo), r0.max(r1).max(hi))
}

/// **The trough and the crest of `p·(cos θ − cos θ₀) + q·(sin θ − sin θ₀)`
/// over the whole turn**, `−(A + k)` and `A − k`, each through
/// [`over_anchor`]: [`offset_extent`]'s and [`Height::extremes`]'.
fn offset_crests<T: Real>(p: T, q: T, (c0, s0): (T, T)) -> (T, T) {
    let amp = (p.powi(2) + q.powi(2)).sqrt();
    let k = p * c0 + q * s0;
    let cross = p * s0 - q * c0;
    (-over_anchor(amp, -k, cross), over_anchor(amp, k, cross))
}

/// The row a harmonic's crest angle records its cut side under.
const CREST_ROW: &str = "conic_harmonic_crest";

/// **[`Height::roots`] about the centre**: `c₀ + p·cos θ + q·sin θ`,
/// `c₀` already less the level, about the crest's angle ([`crest_roots`]).
fn centred_roots<T: Decide>(c0: T, p: T, q: T) -> [T; 2] {
    let swing = (p.powi(2) + q.powi(2)).sqrt();
    let (lo, hi) = (c0 - swing, c0 + swing);
    let two = swing + swing;
    let at_hi = Azimuth::of(q, p).principal_as(CREST_ROW, geom_core::Band::least());
    crest_roots(at_hi, ((T::zero() - lo) / two, hi / two))
}

/// **The angle from an extreme of a first harmonic `c₀ + A·cos ψ` to its
/// roots**, where that extreme has crossed zero by `ratio` of the swing
/// `2A` (`ratio ∈ [0, 1]`): `2·asin(√ratio)`, which reads the extreme to
/// its own relative precision.
pub fn arc_past<T: Real>(ratio: T) -> T {
    T::from_f64(2.0) * ratio.sqrt().asin()
}

/// **A first harmonic's two roots about its crest at `at_hi`**,
/// `[at_hi + ψ, at_hi − ψ]` (past the crest, then before it), `ψ` read
/// from the extreme that has crossed zero the less ([`arc_past`] of its
/// crossing, clamped to `[0, 1]`): `cross_lo` and `cross_hi` how far the
/// trough and the crest have crossed zero over the swing, positive where
/// they have. Where neither crosses, the extreme nearer zero, twice. The
/// one home of the rule for every harmonic solved about its crest.
pub fn crest_roots<T: Real>(at_hi: T, (cross_lo, cross_hi): (T, T)) -> [T; 2] {
    let past = |cross: T| arc_past(cross.max(T::zero()).min(T::one()));
    let from_hi = past(cross_hi);
    let from_lo = T::pi() - past(cross_lo);
    let psi = (cross_hi - cross_lo).select_le_zero(from_hi, from_lo);
    [at_hi + psi, at_hi - psi]
}

/// **[`Height::roots`] about an anchor at the anomaly `phase`**:
/// `h + p·(cos θ − cos θ₀) + q·(sin θ − sin θ₀)`, `h` the anchor's
/// height less the level. In `φ = θ − θ₀` it is
/// `h + P·(cos φ − 1) + Q·sin φ`, and with `t = tan(φ/2)`
/// `(h − 2P)·t² + 2Q·t + h = 0`; its roots are read as `w/(h − 2P)` and
/// `h/w`, `w = −(Q + sign(Q)·√(Q² − (h − 2P)·h))`, each turned to
/// `φ = 2·atan2(num, den)` without a division. `Q`'s sign is a choice
/// of conditioning, not a reading (`conic_anchored_root_side`, why in
/// ledger row F49); undecided, the side `Q ≤ 0` takes is taken. Where the
/// discriminant is not positive the harmonic does not cross zero (or
/// touches it), and both are the extreme nearer it, read from the
/// extremes' own values.
fn anchored_roots<T: Decide>(h: T, p: T, q: T, (c0, s0): (T, T)) -> [T; 2] {
    let two = T::from_f64(2.0);
    let big_p = p * c0 + q * s0;
    let big_q = q * c0 - p * s0;
    let a2 = h - two * big_p;
    let disc = big_q.powi(2) - a2 * h;
    let root = disc.max(T::zero()).sqrt();
    let w = match choose("conic_anchored_root_side", Margin::of(big_q), "F49") {
        Pick::Positive => T::zero() - (big_q + root),
        Pick::Negative | Pick::Tie => root - big_q,
    };
    // The anchor's anomaly within half a turn of the seam, `0` itself
    // at the seam's own vertex.
    let theta0 = Azimuth::of(s0, c0).near(T::zero());
    // `2·atan(num/den)`, read as one direction so no quotient is formed,
    // within half a turn of the anchor.
    let angle = |num: T, den: T| {
        theta0 + Azimuth::of(two * num * den, den.powi(2) - num.powi(2)).near(T::zero())
    };
    let (r1, r2) = (angle(w, a2), angle(h, w));
    // The falling one first: where `dH/dθ = q·cos θ − p·sin θ` is negative.
    let slope = |t: T| {
        let (s, c) = t.sin_cos();
        q * c - p * s
    };
    let falls = slope(r1);
    let (falling, rising) = (falls.select_le_zero(r1, r2), falls.select_le_zero(r2, r1));
    // Where it does not cross (a touch included), the extreme nearer
    // zero, each read as an angle from the anchor: the crest at
    // `φ = atan2(Q, P)`, the trough half a turn on. A tie in the
    // extremes' magnitudes reads the crest.
    let (trough, crest) = offset_crests(p, q, (c0, s0));
    let (lo, hi) = (h + trough, h + crest);
    let crest_at = theta0 + Azimuth::of(big_q, big_p).near(T::zero());
    let trough_at = theta0 + Azimuth::of(T::zero() - big_q, T::zero() - big_p).near(T::zero());
    let nearer = (hi.abs() - lo.abs()).select_le_zero(crest_at, trough_at);
    [
        disc.select_le_zero(nearer, falling),
        disc.select_le_zero(nearer, rising),
    ]
}

/// **[`Conic::level_at`] from unit coordinates** `(X/a, Y/b)`.
fn centred_level<T: Real>((u, v): (T, T), (a, b): (T, T)) -> (T, (T, T)) {
    let two = T::from_f64(2.0);
    (u.powi(2) + v.powi(2) - T::one(), (two * u / a, two * v / b))
}

/// **[`Conic::level_at`] from an anchor at the anomaly `(c₀, s₀)`**,
/// `(du, dv)` the foreign point's unit offsets from it: `F` formed as
/// `2(c₀·du + s₀·dv) + (du² + dv²) + (c₀² + s₀² − 1)`, the last zero for
/// a stored phase, with no cancellation beside the anchor.
fn anchored_level<T: Real>((du, dv): (T, T), (c0, s0): (T, T), (a, b): (T, T)) -> (T, (T, T)) {
    let two = T::from_f64(2.0);
    let (u, v) = (c0 + du, s0 + dv);
    (
        two * (c0 * du + s0 * dv)
            + (du.powi(2) + dv.powi(2))
            + (c0.powi(2) + s0.powi(2) - T::one()),
        (two * u / a, two * v / b),
    )
}

/// **`A − k`, how far a harmonic's crest stands over its anchor**, for
/// `A = √(p² + q²)`, `k` the anchor's own height in it and `cross` with
/// `cross² = A² − k²`. Never negative in ℝ.
///
/// Where `k ≤ 0` the difference adds. Where `k > 0` it cancels as the
/// anchor nears the crest, losing a rounding of `A`, the semi-axis's
/// scale; there it is read as the ratio `cross² / (A + k)`, the same
/// number as a quotient of sums, whose divisor is at least `A`.
///
/// An enclosure of `k` across zero takes both. Along the conic's own
/// normal `p` and `q` enclose zero, so `A + k` does too and the ratio
/// bounds nothing: the divisor is floored at the least positive number,
/// which keeps the ratio a bounded enclosure, and the reading is held
/// under `A + |k|`, which the number never passes and which is small
/// there.
fn over_anchor<T: Real>(amp: T, k: T, cross: T) -> T {
    let ratio = cross.powi(2) / (amp + k).max(T::from_f64(f64::MIN_POSITIVE));
    k.select_le_zero(amp - k, ratio).min(amp + k.abs())
}

impl<T: Real> Circle<T> {
    /// The circle of `radius` placed by `frame`.
    #[must_use]
    pub fn new(frame: Frame<T>, radius: Size<T>) -> Self {
        Self { at: frame, radius }
    }

    /// **This circle with its placement mapped by `map`**: its image
    /// under a map of space that keeps its radius (a motion).
    ///
    /// [`Frame::reversed`] handed here is the half turn about the line
    /// through the frame's origin along the seam. A circle's frame
    /// stands at its centre, so that line is a diameter and the half
    /// turn carries the circle onto itself with `θ ↦ −θ`: the same
    /// circle run back, which is how [`Curve3::reversed`] spells it. An
    /// ellipse's frame may stand on its arc, where that is another
    /// ellipse, so an ellipse is run back by its own door
    /// ([`Ellipse::reversed`]).
    #[must_use]
    pub fn placed(&self, map: impl FnOnce(&Frame<T>) -> Frame<T>) -> Self {
        Self {
            at: map(&self.at),
            radius: self.radius,
        }
    }

    /// **This circle at another scalar**: its placement as `frame`
    /// carries it, its radius through the sealed `lift`, a size there.
    pub fn map_scalar<U: Real>(
        &self,
        frame: impl FnOnce(&Frame<T>) -> Frame<U>,
        lift: &impl Lift<T, U>,
    ) -> Circle<U> {
        Circle {
            at: frame(&self.at),
            radius: self.radius.lifted(lift),
        }
    }

    /// **This circle at another scalar, where the sealed `lift` has an
    /// image for its radius** ([`TryLift`]): `None` where it has none.
    pub fn try_map_scalar<U: Real>(
        &self,
        frame: impl FnOnce(&Frame<T>) -> Frame<U>,
        lift: &impl TryLift<T, U>,
    ) -> Option<Circle<U>> {
        Some(Circle {
            radius: self.radius.try_lifted(lift)?,
            at: frame(&self.at),
        })
    }

    /// **This circle moved so that its centre stands at `center`.**
    #[must_use]
    pub fn centred_at(&self, center: Point3<T>) -> Self {
        self.placed(|at| at.with_origin(center))
    }

    /// **This circle moved by `by`**: a translation of its placement.
    #[must_use]
    pub fn translated(&self, by: Vec3<T>) -> Self {
        self.placed(|at| at.translated(by))
    }

    /// **The concentric circle of `radius`**: this circle's placement,
    /// its centre, axis and seam, with another radius, so a parameter
    /// names the point at the same azimuth on both.
    #[must_use]
    pub fn concentric(&self, radius: Size<T>) -> Self {
        Self { radius, ..*self }
    }

    /// **This circle's image under the homothety of `ratio` about
    /// `about`**, `ratio` positive: its centre carried to
    /// `about + (centre − about)·ratio`, its axis and seam kept (a
    /// positive ratio turns no direction), and its radius `radius`, the
    /// image's `ratio·radius()` as the caller decided it a size.
    #[must_use]
    pub fn homothety(&self, about: Point3<T>, ratio: T, radius: Size<T>) -> Self {
        Self {
            at: self
                .at
                .with_origin(about + (self.at.origin() - about) * ratio),
            radius,
        }
    }

    /// **The same circle with its parameter zero at the azimuth toward
    /// `p`**: its frame turned about its axis ([`Frame::turned_onto`]) so
    /// that `u_ref` points from the centre toward `p`'s foot on the
    /// circle's plane. Unlike an ellipse's re-seams
    /// ([`Ellipse::seamed_toward`]), which snap to a vertex, zero lands at
    /// an arbitrary azimuth: every parameter moves by the turn. The
    /// centre, axis and radius are kept.
    ///
    /// # Errors
    ///
    /// [`SizeRefusal`] where `p`'s offset from the axis is no size: `p`
    /// stands on the axis, where no azimuth is toward it, or the offset
    /// is not a finite number. A `p` a rounding off the axis is answered,
    /// its azimuth the rounding's: deciding nearness to the axis is the
    /// caller's, at its band.
    pub fn started_toward(&self, p: Point3<T>) -> Result<Self, SizeRefusal> {
        let axis = self.at.axis();
        let w = p - self.at.origin();
        let w = w - axis * w.dot(axis);
        Size::new(w.norm())?;
        Ok(self.placed(|at| at.turned_onto(w.normalize())))
    }

    /// The principal frame at the centre ([`Conic::frame`]).
    #[must_use]
    pub fn frame(&self) -> Frame<T> {
        self.at
    }

    /// The centre as a datum ([`Conic::centre`]).
    #[must_use]
    pub fn centre(&self) -> Centre<T> {
        Conic::centre(self)
    }

    /// The unit plane normal ([`Conic::axis`]).
    #[must_use]
    pub fn axis(&self) -> Vec3<T> {
        self.at.axis()
    }

    /// The plane normal as the unit direction it is stored as
    /// ([`Conic::axis_unit`]).
    #[must_use]
    pub fn axis_unit(&self) -> UnitVec3<T> {
        self.at.axis_unit()
    }

    /// The unit seam ([`Conic::u_ref`]).
    #[must_use]
    pub fn u_ref(&self) -> Vec3<T> {
        self.at.u_ref()
    }

    /// `axis × u_ref` ([`Conic::v_ref`]).
    #[must_use]
    pub fn v_ref(&self) -> Vec3<T> {
        self.at.v_ref()
    }

    /// The radius.
    #[must_use]
    pub fn radius(&self) -> T {
        self.radius.get()
    }

    /// The radius, the size it is stored as.
    #[must_use]
    pub fn radius_size(&self) -> Size<T> {
        self.radius
    }

    /// **The circle's period**: its parameter is an angle
    /// ([`crate::conic_period`]), so every circle repeats. Total, where
    /// [`crate::Curve3::period`], which reads it, is `None` on the kinds
    /// that do not repeat.
    #[must_use]
    pub fn period(&self) -> geom_core::period::Period<T> {
        crate::conic_period()
    }

    fn azimuth(&self, theta: T) -> azimuth::AzimuthFrame<T> {
        azimuth::frame(&self.at, theta)
    }
}

/// The placement `at` stores, with these semi-axes and phase, as
/// [`Real::harmonic_belly`] reads it.
fn stored_harmonic<T: Real>(at: &Frame<T>, semi: (T, T), phase: (T, T)) -> StoredHarmonic<T> {
    StoredHarmonic {
        at: point(at.origin()),
        axis: vector(at.axis()),
        u_ref: vector(at.u_ref()),
        semi,
        phase,
    }
}

fn point<T: Real>(p: Point3<T>) -> [T; 3] {
    [p.x, p.y, p.z]
}

fn vector<T: Real>(v: Vec3<T>) -> [T; 3] {
    [v.x, v.y, v.z]
}

impl<T: Real> Conic<T> for Circle<T> {
    fn frame(&self) -> Frame<T> {
        self.at
    }

    fn statement(&self) -> Statement<T> {
        Statement {
            at: self.at,
            phase: None,
            semi: (self.radius, self.radius),
            circle: true,
        }
    }

    fn height_along(&self, o: Point3<T>, n: Vec3<T>) -> Height<T> {
        let (p, q) = self.along(n);
        Height {
            at: crate::frame::plane_offset(o, n, self.at.origin()),
            p,
            q,
            held: Held::Centre,
        }
    }

    fn belly_along(&self, o: Point3<T>, n: Vec3<T>) -> T {
        let curve = stored_harmonic(
            &self.at,
            (self.radius.get(), self.radius.get()),
            (T::zero(), T::zero()),
        );
        T::harmonic_belly(curve, point(o), vector(n))
    }

    fn axis(&self) -> Vec3<T> {
        self.at.axis()
    }

    fn axis_unit(&self) -> UnitVec3<T> {
        self.at.axis_unit()
    }

    fn u_ref(&self) -> Vec3<T> {
        self.at.u_ref()
    }

    fn v_ref(&self) -> Vec3<T> {
        self.at.v_ref()
    }

    fn semi_axes(&self) -> (T, T) {
        (self.radius.get(), self.radius.get())
    }

    fn semi_sizes(&self) -> (Size<T>, Size<T>) {
        (self.radius, self.radius)
    }

    fn point_at(&self, theta: T) -> Point3<T> {
        self.at.origin() + self.azimuth(theta).radial.0 * self.radius.get()
    }

    fn derivative_at(&self, theta: T) -> Vec3<T> {
        self.azimuth(theta).tangential.0 * self.radius.get()
    }

    fn jet_at(&self, theta: T) -> (Point3<T>, Vec3<T>) {
        let frame = self.azimuth(theta);
        (
            self.at.origin() + frame.radial.0 * self.radius.get(),
            frame.tangential.0 * self.radius.get(),
        )
    }

    fn second_derivative_at(&self, theta: T) -> Vec3<T> {
        let ((s, c), v_ref) = azimuth::basis(&self.at, theta);
        (self.at.u_ref() * (-c) + v_ref * (-s)) * self.radius.get()
    }

    /// `(x/r, y/r)`'s direction, read as `(y·r, x·r)`, as an ellipse
    /// reads its own.
    fn azimuth(&self, p: Point3<T>) -> Azimuth<T> {
        self.at
            .azimuth(p)
            .scaled(self.radius.get(), self.radius.get())
    }

    fn speed_lo(&self) -> T {
        self.radius.get().max(T::zero())
    }

    fn speed_hi(&self) -> T {
        self.radius.get().abs()
    }

    fn speed_at(&self, _theta: T) -> T {
        self.radius.get().abs()
    }

    fn running_point(&self, theta: T) -> [Rounded<T>; 3] {
        let (c, u, v) = running_frame(&self.at);
        let r = Rounded::exact(self.radius.get());
        let (sin, cos) = running_sin_cos(theta);
        core::array::from_fn(|i| c[i] + (u[i] * cos + v[i] * sin) * r)
    }

    fn major_frame(&self) -> MajorFrame<T> {
        MajorFrame {
            major: self.radius.get(),
            minor: self.radius.get(),
            major_dir: self.at.u_ref(),
            phase: T::zero(),
        }
    }
}

/// **A conic's height along a direction from a point**, `(P(θ) − o)·n`
/// ([`Conic::height_along`]): a first harmonic in the conic's parameter,
/// stated from the point the conic stores and posed per placement, which
/// no reader sees. Held at its centre it is `c₀ + p·cos θ + q·sin θ`, `c₀`
/// the centre's height; held on its arc
/// `h + p·(cos θ − cos θ₀) + q·(sin θ − sin θ₀)`, `h` the anchor's height,
/// read through the evaluator's offsets, so beside the anchor every
/// reading below holds at the arc's scale however far the centre lies.
/// Opaque: its `Debug` names the type and no field.
#[derive(Clone, Copy)]
pub struct Height<T: Real> {
    /// The stored point's height.
    at: T,
    /// `(a·(u_ref·n), b·(v_ref·n))`, [`Conic::along`].
    p: T,
    q: T,
    held: Held<T>,
}

impl<T: Real> core::fmt::Debug for Height<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Height").finish_non_exhaustive()
    }
}

impl<T: Real> Height<T> {
    /// The height at `theta`.
    #[must_use]
    pub fn at(&self, theta: T) -> T {
        match self.held {
            Held::Centre => {
                let (s, c) = theta.sin_cos();
                self.at + self.p * c + self.q * s
            }
            Held::Arc { phase } => {
                let (ku, kv) = offsets(theta, phase);
                self.at + (self.p * ku + self.q * kv)
            }
        }
    }

    /// `dH/dθ` at `theta`, `q·cos θ − p·sin θ`: no position enters it.
    #[must_use]
    pub fn slope(&self, theta: T) -> T {
        let (s, c) = theta.sin_cos();
        self.q * c - self.p * s
    }

    /// The swing `√(p² + q²)`: half the height's range over a turn.
    #[must_use]
    pub fn swing(&self) -> T {
        (self.p.powi(2) + self.q.powi(2)).sqrt()
    }

    /// **The least and the greatest height over the whole conic**: about
    /// the centre its height less and plus the swing, about the anchor its
    /// height plus the trough's and the crest's offsets, each formed with
    /// no cancellation.
    #[must_use]
    pub fn extremes(&self) -> (T, T) {
        match self.held {
            Held::Centre => {
                let swing = self.swing();
                (self.at - swing, self.at + swing)
            }
            Held::Arc { phase } => {
                let (trough, crest) = offset_crests(self.p, self.q, phase);
                (self.at + trough, self.at + crest)
            }
        }
    }

    /// **The `(lo, hi)` of the height over `window`**: an end reads as
    /// [`Self::at`] does, and a crest or trough inside the window as
    /// [`Self::extremes`] does.
    #[must_use]
    pub fn extent(&self, window: &ArcWindow<T>) -> (T, T) {
        match self.held {
            Held::Centre => window.extent(self.at, self.p, self.q),
            Held::Arc { phase } => {
                let (lo, hi) = offset_extent(window, self.p, self.q, phase);
                (self.at + lo, self.at + hi)
            }
        }
    }
}

impl<T: Decide> Height<T> {
    /// The angle of the height's crest, in the angle window
    /// ([`Azimuth::principal_as`]).
    #[must_use]
    pub fn crest(&self) -> T {
        Azimuth::of(self.q, self.p).principal_as(CREST_ROW, geom_core::Band::least())
    }

    /// **Where the height equals `level`**: `[falling, rising]`, the root
    /// past the crest and the one before it, posed per placement. About
    /// the centre each is read from the extreme that has crossed `level`
    /// the less, to that extreme's own relative precision, the crest's
    /// angle plus and less the half-chord. About the anchor the roots
    /// solve the evaluator's own form in `t = tan(φ/2)`, `φ = θ − θ₀` the
    /// angle from the anchor, by the pair that cancels nothing where the
    /// slope at the anchor is decided, so a root beside the anchor reads
    /// to its own relative precision however far the centre lies. Where
    /// that slope is undecided its enclosure widens the roots, by its
    /// width against the square root (ledger row F49). Where the height
    /// does not reach `level`, both are its extreme nearer it.
    #[must_use]
    pub fn roots(&self, level: T) -> [T; 2] {
        let h = self.at - level;
        match self.held {
            Held::Centre => centred_roots(h, self.p, self.q),
            Held::Arc { phase } => anchored_roots(h, self.p, self.q, phase),
        }
    }

    /// **[`Self::roots`] with the extremes as the caller read them**:
    /// `(lo, hi)`, the height's least and greatest less `level`, the one
    /// nearer zero read to its own digits (`geom-brep`'s
    /// `nearer_by_belly`, through [`Conic::belly_along`]). About the centre
    /// the half-chord is read from the extreme that has crossed the less,
    /// as a fraction of the swing ([`crest_roots`]), so a shallow crossing
    /// of a far-centred conic reads its roots to the belly's precision,
    /// where `c₀ ∓ A` formed here would cancel; about the anchor the
    /// roots are [`Self::roots`]', the extremes unread.
    #[must_use]
    pub fn roots_from(&self, level: T, (lo, hi): (T, T)) -> [T; 2] {
        match self.held {
            Held::Centre => {
                let two = self.swing() + self.swing();
                crest_roots(self.crest(), ((T::zero() - lo) / two, hi / two))
            }
            Held::Arc { phase } => anchored_roots(self.at - level, self.p, self.q, phase),
        }
    }
}

/// **An ellipse's stored placement as its walk reads it**
/// ([`Ellipse::stored`]).
pub(super) struct Stored<T: Real> {
    /// What the stored point is: [`CurveDatum::Center`] or
    /// [`CurveDatum::Anchor`].
    ///
    /// [`CurveDatum::Center`]: super::CurveDatum::Center
    /// [`CurveDatum::Anchor`]: super::CurveDatum::Anchor
    pub(super) datum: super::CurveDatum,
    /// The stored point.
    pub(super) at: Point3<T>,
    /// The stored axis.
    pub(super) axis: Vec3<T>,
    /// The stored seam.
    pub(super) u_ref: Vec3<T>,
    /// Beside an anchor, where on the ellipse it sits: the in-plane unit
    /// direction `(cos θ₀, sin θ₀, 0)`.
    pub(super) phase: Option<Vec3<T>>,
}

impl<T: Real> Held<T> {
    /// This placement's kind with an arc's phase read through `f`.
    fn with_phase<U: Real>(self, f: impl FnOnce((T, T)) -> (U, U)) -> Held<U> {
        match self {
            Held::Centre => Held::Centre,
            Held::Arc { phase } => Held::Arc { phase: f(phase) },
        }
    }
}

impl<T: Real> Ellipse<T> {
    /// **The ellipse's period**: its parameter is the eccentric anomaly,
    /// an angle ([`crate::conic_period`]), so every ellipse repeats.
    /// Total, as [`Circle::period`] is.
    #[must_use]
    pub fn period(&self) -> geom_core::period::Period<T> {
        crate::conic_period()
    }

    /// **A bound from below on the distance to the ellipse**
    /// ([`EllipseGauge`]), read from its point at `theta`: a site beside
    /// that point is read at the scale of its offset from it, wherever
    /// the centre lies. The semi-axis vectors are the stored
    /// `u_ref·semi_u` and `v_ref·semi_v`, `v_ref = axis × u_ref`, which
    /// [`Conic::point_at`] reads every point from: perpendicular by
    /// construction, and no centre is derived.
    pub(crate) fn gauge_at(&self, theta: T) -> EllipseGauge<T> {
        EllipseGauge::through(
            self.point_at(theta),
            theta,
            self.at.u_ref() * self.semi_u.get(),
            self.at.v_ref() * self.semi_v.get(),
        )
    }

    /// The ellipse placed by `frame`, at its centre, with `semi_u` along
    /// its `u_ref` and `semi_v` along its `v_ref`.
    #[must_use]
    pub fn new(frame: Frame<T>, semi_u: Size<T>, semi_v: Size<T>) -> Self {
        Self {
            at: frame,
            held: Held::Centre,
            semi_u,
            semi_v,
        }
    }

    /// **The ellipse held on its arc at its vertex `anchor`** ([module
    /// docs](self), "Where a conic is held"): in the plane of normal
    /// `axis`, with `semi_u` along `toward` (the principal direction
    /// from the centre to the anchor, squared to the axis with no
    /// decision) and `semi_v` across it. The anchor is the datum it
    /// stores, and its point at `θ = 0` until its seam is turned; the
    /// centre, `semi_u` back from it, is derived. Unchecked;
    /// [`Curve3::ellipse_anchored`] is the deciding door.
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "the raw door squares its own frame; it is itself disallowed in production (clippy.toml)"
    )]
    pub fn anchored(
        anchor: Point3<T>,
        axis: Vec3<T>,
        toward: Vec3<T>,
        semi_u: Size<T>,
        semi_v: Size<T>,
    ) -> Self {
        Self::anchored_on(Frame::new(anchor, axis, toward), semi_u, semi_v)
    }

    /// **[`Ellipse::anchored`] on a frame already minted**: the frame's
    /// origin the anchor, its axis the plane's normal and its `u_ref` the
    /// principal direction toward the anchor. Unchecked;
    /// [`Curve3::ellipse_anchored`] mints the frame it hands here.
    #[must_use]
    pub fn anchored_on(at: Frame<T>, semi_u: Size<T>, semi_v: Size<T>) -> Self {
        Self {
            at,
            held: Held::Arc {
                phase: (T::one(), T::zero()),
            },
            semi_u,
            semi_v,
        }
    }

    /// **This ellipse's image under an isometry of space that keeps its
    /// parameter**, `map` that isometry on a frame (a motion's image of
    /// the frame, or under a reflection the frame the image is read by on
    /// the same parameter): the image's point at each parameter is the
    /// isometry's image of this ellipse's point there, so an anchor stays
    /// at its own anomaly and the image is held as this ellipse is.
    ///
    /// A re-parameterization of the same locus is not such a map:
    /// running the ellipse back is [`Self::reversed`], and
    /// [`Frame::reversed`] handed here is the half turn about the line
    /// through the stored point along the seam, which is the same locus
    /// only where that line passes through the centre.
    #[must_use]
    pub fn mapped(&self, map: impl FnOnce(&Frame<T>) -> Frame<T>) -> Self {
        Self {
            at: map(&self.at),
            ..*self
        }
    }

    /// **This ellipse moved by `by`**: a translation of its one
    /// placement.
    #[must_use]
    pub fn translated(&self, by: Vec3<T>) -> Self {
        self.mapped(|at| at.translated(by))
    }

    /// **The same locus run back** ([`Curve3::reversed`]): the axis
    /// flipped and the seam kept, so `θ ↦ −θ`, and an anchor's anomaly
    /// with it: the anchor stays where it is.
    #[must_use]
    pub fn reversed(&self) -> Self {
        Self {
            at: self.at.reversed(),
            held: self.held.with_phase(|(c0, s0)| (c0, -s0)),
            ..*self
        }
    }

    /// **The four statements of this ellipse's point set that its stored
    /// numbers reach exactly**: itself; its seam a half turn on (`u_ref`
    /// and an anchor's phase negated, `θ ↦ θ + π`); run back
    /// ([`Self::reversed`], `θ ↦ −θ`); and both (`θ ↦ π − θ`). Each
    /// negates stored numbers and rounds nothing, and the position
    /// ([`Conic::point_at`]) of each is the others' at the parameter
    /// named, as an identity in the stored numbers: `v_ref` is
    /// `axis × u_ref`, which negates with either factor, and an anchor's
    /// offsets `(cos θ − cos θ₀, sin θ − sin θ₀)` negate with the phase
    /// component and the parameter's map together.
    ///
    /// A quarter turn is not among them. It would state `u_ref` as the
    /// old `v_ref` and need `axis × (axis × u_ref)` to be `−u_ref`,
    /// which holds of stored axes only where they are rigid to the bit;
    /// [`Self::quarter_turned_where`] rounds, and its ellipse is another
    /// statement a rounding from this one.
    #[must_use]
    pub fn restatements(&self) -> [Self; 4] {
        Conic::statement(self).restatements().map(|s| Self {
            at: s.at,
            held: s.phase.map_or(Held::Centre, |phase| Held::Arc { phase }),
            semi_u: s.semi.0,
            semi_v: s.semi.1,
        })
    }

    /// **This ellipse with its seam a half turn on where `back > 0`**, as
    /// it is where `back ≤ 0`, read without a branch: `u_ref` and the
    /// derived `v_ref` reversed, and an anchor's anomaly less `π`, both
    /// phase components negated. The stored point stays where it is.
    fn half_turned_where(&self, back: T) -> Self {
        Self {
            // The axes alone are selected: the stored point is put back as
            // stored, its bits and its enclosure untouched by the selection.
            at: Frame::select_le_zero(back, self.at, self.at.half_turned())
                .with_origin(self.at.origin()),
            held: self.held.with_phase(|(c0, s0)| {
                (back.select_le_zero(c0, -c0), back.select_le_zero(s0, -s0))
            }),
            ..*self
        }
    }

    /// **This ellipse at another scalar**: its placement as `frame`
    /// carries it, its semi-axes and an anchor's phase through the
    /// sealed `lift`, the semi-axes sizes there.
    pub fn map_scalar<U: Real>(
        &self,
        frame: impl FnOnce(&Frame<T>) -> Frame<U>,
        lift: &impl Lift<T, U>,
    ) -> Ellipse<U> {
        Ellipse {
            at: frame(&self.at),
            held: self.held.with_phase(|(c0, s0)| (lift.of(c0), lift.of(s0))),
            semi_u: self.semi_u.lifted(lift),
            semi_v: self.semi_v.lifted(lift),
        }
    }

    /// **The stored placement, datum by datum**, for the walk of the
    /// stored data alone ([`Curve3::data`]).
    pub(super) fn stored(&self) -> Stored<T> {
        let (datum, phase) = match self.held {
            Held::Centre => (super::CurveDatum::Center, None),
            Held::Arc { phase: (c0, s0) } => (
                super::CurveDatum::Anchor,
                Some(Vec3::new(c0, s0, T::zero())),
            ),
        };
        Stored {
            datum,
            at: self.at.origin(),
            axis: self.at.axis(),
            u_ref: self.at.u_ref(),
            phase,
        }
    }

    /// **This ellipse moved so that its centre stands at `center`**: a
    /// translation of its one placement, exact on an ellipse held at its
    /// centre.
    #[must_use]
    pub fn centred_at(&self, center: Point3<T>) -> Self {
        self.mapped(|at| match self.held {
            Held::Centre => at.with_origin(center),
            Held::Arc { .. } => at.translated(center - Conic::center(self)),
        })
    }

    /// `at_centre`, a frame at this ellipse's centre, stood where this
    /// ellipse's placement stands: itself, or moved to the anchor.
    fn stood(&self, at_centre: Frame<T>) -> Frame<T> {
        match self.held {
            Held::Centre => at_centre,
            Held::Arc { .. } => at_centre.with_origin(self.at.origin()),
        }
    }

    /// The principal frame at the centre ([`Conic::frame`]).
    #[must_use]
    pub fn frame(&self) -> Frame<T> {
        Conic::frame(self)
    }

    /// The centre as a datum ([`Conic::centre`]).
    #[must_use]
    pub fn centre(&self) -> Centre<T> {
        Conic::centre(self)
    }

    /// The unit plane normal ([`Conic::axis`]).
    #[must_use]
    pub fn axis(&self) -> Vec3<T> {
        self.at.axis()
    }

    /// The plane normal as the unit direction it is stored as
    /// ([`Conic::axis_unit`]).
    #[must_use]
    pub fn axis_unit(&self) -> UnitVec3<T> {
        self.at.axis_unit()
    }

    /// The unit seam ([`Conic::u_ref`]).
    #[must_use]
    pub fn u_ref(&self) -> Vec3<T> {
        self.at.u_ref()
    }

    /// `axis × u_ref` ([`Conic::v_ref`]).
    #[must_use]
    pub fn v_ref(&self) -> Vec3<T> {
        self.at.v_ref()
    }

    /// **This ellipse at another scalar, where the sealed `lift` has an
    /// image for its semi-axes and an anchor's phase** ([`TryLift`]):
    /// `None` where it has none.
    pub fn try_map_scalar<U: Real>(
        &self,
        frame: impl FnOnce(&Frame<T>) -> Frame<U>,
        lift: &impl TryLift<T, U>,
    ) -> Option<Ellipse<U>> {
        let held = match self.held {
            Held::Centre => Held::Centre,
            Held::Arc { phase: (c0, s0) } => Held::Arc {
                phase: (lift.try_of(c0)?, lift.try_of(s0)?),
            },
        };
        Some(Ellipse {
            held,
            semi_u: self.semi_u.try_lifted(lift)?,
            semi_v: self.semi_v.try_lifted(lift)?,
            at: frame(&self.at),
        })
    }

    /// `(semi_u, semi_v)` in stored order.
    #[must_use]
    pub fn semi_axes(&self) -> (T, T) {
        (self.semi_u.get(), self.semi_v.get())
    }

    /// The semi-axis along `u_ref`: one stored size, no region.
    #[must_use]
    pub fn semi_u(&self) -> T {
        self.semi_u.get()
    }

    /// The semi-axis along `axis × u_ref`: one stored size, no region.
    #[must_use]
    pub fn semi_v(&self) -> T {
        self.semi_v.get()
    }

    /// `(semi_u, semi_v)` in stored order, the sizes they are stored as.
    #[must_use]
    pub fn semi_sizes(&self) -> (Size<T>, Size<T>) {
        (self.semi_u, self.semi_v)
    }

    /// **The semi-axes by size**: the larger and the smaller, in that
    /// order. The one reading of "the major semi-axis" off the stored
    /// pair, whose order is free.
    #[must_use]
    pub fn semi_axes_by_size(&self) -> (T, T) {
        (
            self.semi_u.get().max(self.semi_v.get()),
            self.semi_u.get().min(self.semi_v.get()),
        )
    }

    /// **The ellipse read as a plane section of a surface of revolution
    /// about `axis`** (a cylinder's or a cone's): its principal frame with
    /// the direction of the larger component along `axis` first. Such a
    /// section's minor axis is perpendicular to the axis of revolution, so
    /// in truth its major direction is the one `axis` has a component
    /// along, and the reading holds at a near-circle, where the semi-axes
    /// round past each other and [`Conic::major_frame`] has nothing to
    /// read. A tie (a plane across the axis, whose section is a circle)
    /// keeps the seam's own axis.
    #[must_use]
    pub fn section_frame(&self, axis: Vec3<T>) -> MajorFrame<T> {
        let f = &self.at;
        self.frame_turned_where(f.v_ref().dot(axis).abs() - f.u_ref().dot(axis).abs())
    }

    /// The frame as stored where `turn ≤ 0`, else
    /// [quarter-turned](Self::quarter_turned_where), at its phase.
    fn frame_turned_where(&self, turn: T) -> MajorFrame<T> {
        let e = self.quarter_turned_where(turn);
        MajorFrame {
            major: e.semi_u.get(),
            minor: e.semi_v.get(),
            major_dir: e.at.u_ref(),
            phase: turn.select_le_zero(T::zero(), T::pi() * T::from_f64(0.5)),
        }
    }

    /// **The same ellipse seamed a quarter turn on where `turn > 0`**, as
    /// stored where `turn ≤ 0`, read without a branch. `θ = s + π/2` reads
    /// `center + v·(semi_v·cos s) − u_ref·(semi_u·sin s)` with
    /// `v = axis × u_ref`: the seam turns to `v`, renormalized so the turn
    /// adds no length to the frame, and the semi-axes swap. The turned
    /// frame keeps its axis bit for bit. At an `Inexact` witness kind
    /// (`f64`, `Probe` and the duals and forms over them) its seam is
    /// `v_ref().normalize()` as given, not re-squared to the axis
    /// ([`Frame::quarter_turned_renormalized`], which decides nothing):
    /// the merge base's bits, a rounding apart from the frame's own `v`
    /// (`a_quarter_turned_seam_is_the_base_formula_bit_for_bit`). At
    /// an `Exact` kind (`Interval` and the duals and forms over it) it
    /// takes the exact turn ([`Frame::quarter_turned`], a permutation of
    /// the frame's axes), which encloses the same turned rotation and adds
    /// no width, where re-squaring there would widen every entry by the
    /// squaring's own.
    ///
    /// An ellipse held on its arc keeps its anchor: the seam turns under
    /// it, and its phase turns back by the same quarter.
    ///
    /// # Panics
    ///
    /// On a poison `turn`, which hulls the two sizes to poison: each
    /// size held is minted ([`Size::new`]), and the hull of two sizes
    /// is one wherever the turn is not poison.
    #[must_use]
    pub fn quarter_turned_where(&self, turn: T) -> Self {
        // The turn is read on the frame at the centre, which an ellipse
        // held there stores, so its bits are the stored frame's.
        let f = Conic::frame(self);
        let turned = if T::WITNESS == geom_core::Witness::Inexact {
            f.quarter_turned_renormalized()
        } else {
            f.quarter_turned()
        };
        let pick = |a: Size<T>, b: Size<T>| match Size::new(turn.select_le_zero(a.get(), b.get())) {
            Ok(size) => size,
            #[allow(clippy::panic)]
            Err(e) => panic!("Ellipse::quarter_turned_where: the turn {turn:?} picks no size: {e}"),
        };
        Self {
            at: self.stood(Frame::select_le_zero(turn, f, turned)),
            // `θ = s + π/2`: the anchor's anomaly from the turned seam
            // is `θ₀ − π/2`, an exact permutation of the stored pair.
            held: self
                .held
                .with_phase(|(c0, s0)| (turn.select_le_zero(c0, s0), turn.select_le_zero(s0, -c0))),
            semi_u: pick(self.semi_u, self.semi_v),
            semi_v: pick(self.semi_v, self.semi_u),
        }
    }

    /// **The same ellipse seamed at the principal vertex nearest the
    /// eccentric anomaly `theta`.** See [`Self::seamed_toward`].
    #[must_use]
    pub fn seamed_near(&self, theta: T) -> Self {
        let (sin, cos) = theta.sin_cos();
        self.seamed_toward(cos, sin)
    }

    /// **The same ellipse seamed at the principal vertex nearest the
    /// direction `(cos, sin)`** in its eccentric anomaly. Of the vertices
    /// at `0`, `π/2`, `π` and `3π/2`, the one on the axis whose component
    /// dominates, a tie keeping the seam's own axis; on that axis, the
    /// vertex the component's sign points to, a zero pointing forward.
    /// Near the new seam the parameter is near zero. An ellipse held on
    /// its arc keeps its anchor through the turn ([module docs](self),
    /// "Where a conic is held").
    #[must_use]
    pub fn seamed_toward(&self, cos: T, sin: T) -> Self {
        let turn = sin.abs() - cos.abs();
        // The direction's cosine in the turned frame, `θ − π/2`, is `sin`.
        let back = T::zero() - turn.select_le_zero(cos, sin);
        self.quarter_turned_where(turn).half_turned_where(back)
    }

    /// **The same ellipse seamed at an end of one axis, the end picked
    /// by the eccentric anomaly `theta`**, the axis read off this ellipse
    /// alone and never off `theta`: the stored seam's for an ellipse held
    /// on its arc, so on one as minted parameter zero stays at its anchor
    /// or a half turn from it, and an arc near a minor vertex lies a
    /// quarter turn from the seam, where a point holds to a few `u·a`, as
    /// the anchored form holds any point that far from its anchor; the
    /// minor axis for one held at its centre, so a quarter turn from the
    /// seam lies at a major vertex, where the ellipse moves slowest. The
    /// end is the one `theta`'s direction has a positive component toward,
    /// so `theta`'s parameter on the result lies within a quarter turn of
    /// zero. On an ellipse held at its centre the parameter's own rounding
    /// then moves a point by at most `|θ|·speed ≈ 0.56·u·a` on a thin
    /// ellipse, rising to `π/2·u·a` on a near-circle, under the `π·u·r` a
    /// circle's parameter carries.
    ///
    /// Either axis and either end state this ellipse's point set, so both
    /// are choices between sound statements, not decisions: each is made
    /// on its sign alone ([`choose`], under ledger row F52), a tie keeping
    /// the stored seam, and never refuses or hulls. One ellipse's stored
    /// numbers always pick one axis, by one rounding where it turns, so
    /// any two ellipses this seams from one ellipse are each among the
    /// other's [restatements](Self::restatements).
    #[must_use]
    pub fn seamed_across(&self, theta: T) -> Self
    where
        T: Decide,
    {
        let (sin, cos) = theta.sin_cos();
        let minor = match self.held {
            Held::Arc { .. } => false,
            Held::Centre => matches!(
                choose(
                    "conic_seam_axis",
                    Margin::of(self.semi_u.get() - self.semi_v.get()),
                    "F52"
                ),
                Pick::Positive
            ),
        };
        // `θ`'s cosine in the frame turned a quarter on, `θ − π/2`, is
        // `sin θ`.
        let (axis, along) = if minor {
            (self.quarter_turned_where(T::one()), sin)
        } else {
            (*self, cos)
        };
        match choose("conic_seam_end", Margin::of(along), "F52") {
            Pick::Negative => axis.half_turned_where(T::one()),
            Pick::Positive | Pick::Tie => axis,
        }
    }

    fn basis(&self, theta: T) -> ((T, T), Vec3<T>) {
        azimuth::basis(&self.at, theta)
    }
}

impl<T: Real> Conic<T> for Ellipse<T> {
    fn statement(&self) -> Statement<T> {
        Statement {
            at: self.at,
            phase: match self.held {
                Held::Centre => None,
                Held::Arc { phase } => Some(phase),
            },
            semi: (self.semi_u, self.semi_v),
            circle: false,
        }
    }

    fn belly_along(&self, o: Point3<T>, n: Vec3<T>) -> T {
        let phase = match self.held {
            Held::Centre => (T::zero(), T::zero()),
            Held::Arc { phase } => phase,
        };
        let curve = stored_harmonic(&self.at, (self.semi_u.get(), self.semi_v.get()), phase);
        T::harmonic_belly(curve, point(o), vector(n))
    }

    fn frame(&self) -> Frame<T> {
        // Held on its arc, the centre lies `u·wᵤ + v·wᵥ` back from the
        // anchor ([`Statement::weights`]): `u·a` at the seam's own vertex,
        // to the bit. Held at the centre, there are no weights.
        match Conic::statement(self).weights() {
            None => self.at,
            Some((wu, wv)) => self
                .at
                .with_origin(self.at.origin() - self.at.u_ref() * wu - self.at.v_ref() * wv),
        }
    }

    fn axis(&self) -> Vec3<T> {
        self.at.axis()
    }

    fn axis_unit(&self) -> UnitVec3<T> {
        self.at.axis_unit()
    }

    fn u_ref(&self) -> Vec3<T> {
        self.at.u_ref()
    }

    fn v_ref(&self) -> Vec3<T> {
        self.at.v_ref()
    }

    fn semi_axes(&self) -> (T, T) {
        Ellipse::semi_axes(self)
    }

    fn semi_sizes(&self) -> (Size<T>, Size<T>) {
        Ellipse::semi_sizes(self)
    }

    fn height_along(&self, o: Point3<T>, n: Vec3<T>) -> Height<T> {
        let (p, q) = self.along(n);
        Height {
            at: crate::frame::plane_offset(o, n, self.at.origin()),
            p,
            q,
            held: self.held,
        }
    }

    fn height_of(&self, p: Point3<T>) -> T {
        crate::frame::plane_offset(self.at.origin(), self.at.axis(), p)
    }

    fn unit_in_plane(&self, p: Point3<T>) -> (T, T) {
        let (du, dv) = self.unit_of(p - self.at.origin());
        match self.held {
            Held::Centre => (du, dv),
            Held::Arc { phase: (c0, s0) } => (c0 + du, s0 + dv),
        }
    }

    fn level_at(&self, p: Point3<T>) -> (T, (T, T)) {
        let (du, dv) = self.unit_of(p - self.at.origin());
        match self.held {
            Held::Centre => centred_level((du, dv), self.semi_axes()),
            Held::Arc { phase } => anchored_level((du, dv), phase, self.semi_axes()),
        }
    }

    fn cover_over(&self, window: ParamWindow<T>) -> Option<Cover<T>> {
        match self.held {
            Held::Centre => Cover::arc(&self.at, self.semi_axes(), window),
            Held::Arc { .. } => Cover::arc_of(*self, window),
        }
    }

    fn pieces_over(&self, windows: &[ParamWindow<T>]) -> Pieced<T> {
        match self.held {
            Held::Centre => Pieced::arcs(&self.at, self.semi_axes(), windows),
            Held::Arc { .. } => Pieced::covers(windows.iter().map(|&w| self.cover_over(w))),
        }
    }

    fn point_at(&self, theta: T) -> Point3<T> {
        match self.held {
            Held::Centre => {
                let ((s, c), v_ref) = self.basis(theta);
                self.at.origin()
                    + (self.at.u_ref() * (self.semi_u.get() * c) + v_ref * (self.semi_v.get() * s))
            }
            Held::Arc { phase } => {
                let (ku, kv) = offsets(theta, phase);
                let (u, v) = (self.at.u_ref(), self.at.v_ref());
                self.at.origin() + (u * (self.semi_u.get() * ku) + v * (self.semi_v.get() * kv))
            }
        }
    }

    fn derivative_at(&self, theta: T) -> Vec3<T> {
        let ((s, c), v_ref) = self.basis(theta);
        self.at.u_ref() * (-(self.semi_u.get() * s)) + v_ref * (self.semi_v.get() * c)
    }

    fn jet_at(&self, theta: T) -> (Point3<T>, Vec3<T>) {
        let ((s, c), v_ref) = self.basis(theta);
        let u_ref = self.at.u_ref();
        (
            self.point_at(theta),
            u_ref * (-(self.semi_u.get() * s)) + v_ref * (self.semi_v.get() * c),
        )
    }

    fn second_derivative_at(&self, theta: T) -> Vec3<T> {
        let ((s, c), v_ref) = self.basis(theta);
        self.at.u_ref() * (-(self.semi_u.get() * c)) + v_ref * (-(self.semi_v.get() * s))
    }

    /// `(x/a, y/b)`'s direction, read as `(y·a, x·b)`: the same
    /// direction scaled by `a·b`, with no division. An ellipse held on
    /// its arc reads `p` from its anchor, `x = a·cos θ₀ + (p − A)·u_ref`
    /// and `y = b·sin θ₀ + (p − A)·v_ref`, so near an anchor at the
    /// seam's own vertex the angle resolves at the arc's scale however
    /// far the derived centre lies.
    fn azimuth(&self, p: Point3<T>) -> Azimuth<T> {
        match self.held {
            Held::Centre => self.at.azimuth(p),
            Held::Arc { phase: (c0, s0) } => {
                let w = p - self.at.origin();
                // `y − (0 − b·sin θ₀)`: the anchor's own coordinates
                // added back, `y` itself (its zero's sign too) at the
                // seam's own vertex.
                Azimuth::of(
                    w.dot(self.at.v_ref()) - (T::zero() - self.semi_v.get() * s0),
                    self.semi_u.get() * c0 + w.dot(self.at.u_ref()),
                )
            }
        }
        .scaled(self.semi_u.get(), self.semi_v.get())
    }

    fn speed_lo(&self) -> T {
        self.semi_axes_by_size().1.max(T::zero())
    }

    fn speed_hi(&self) -> T {
        let (larger, smaller) = self.semi_axes_by_size();
        larger.max(-smaller)
    }

    fn speed_at(&self, theta: T) -> T {
        let (sin, cos) = theta.sin_cos();
        ((self.semi_u.get() * sin).powi(2) + (self.semi_v.get() * cos).powi(2))
            .sqrt()
            .max(self.speed_lo())
            .min(self.speed_hi())
    }

    fn major_frame(&self) -> MajorFrame<T> {
        self.frame_turned_where(self.semi_v.get() - self.semi_u.get())
    }

    fn running_point(&self, theta: T) -> [Rounded<T>; 3] {
        let (at, u, v) = running_frame(&self.at);
        let (a, b) = (
            Rounded::exact(self.semi_u.get()),
            Rounded::exact(self.semi_v.get()),
        );
        match self.held {
            Held::Centre => {
                let (sin, cos) = running_sin_cos(theta);
                let (ac, bs) = (a * cos, b * sin);
                core::array::from_fn(|i| at[i] + (u[i] * ac + v[i] * bs))
            }
            Held::Arc { phase } => {
                let (ku, kv) = running_offsets(theta, phase);
                let (ku, kv) = (a * ku, b * kv);
                core::array::from_fn(|i| at[i] + (u[i] * ku + v[i] * kv))
            }
        }
    }
}

impl<T: Real> Curve3<T> {
    /// The circle of `radius` at `center` with normal `axis` and seam
    /// `u_ref`.
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "the raw door squares its own frame; it is itself disallowed in production (clippy.toml)"
    )]
    pub fn circle(center: Point3<T>, axis: Vec3<T>, radius: Size<T>, u_ref: Vec3<T>) -> Self {
        Self::Circle(Circle::new(Frame::new(center, axis, u_ref), radius))
    }

    /// **The carrier read as a conic**: a circle or an ellipse as the
    /// readings they share; `None` for every other kind.
    #[must_use]
    pub fn conic(&self) -> Option<&dyn Conic<T>> {
        match self {
            Self::Circle(c) => Some(c),
            Self::Ellipse(e) => Some(e),
            Self::Line(_) | Self::Spiric { .. } | Self::Nurbs(_) | Self::Periodic(_) => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp)]
mod tests {

    use geom_core::{Point3, Real, Vec3};

    use crate::Curve3;

    fn carriers() -> [Curve3<f64>; 3] {
        let (c, n) = (Point3::new(0.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0) / 3.0);
        let u = Vec3::new(1.0, -2.0, 2.0) / 3.0;
        [
            Curve3::circle(c, n, geom_core::Size::fixture(0.7), u),
            Curve3::Ellipse(super::Ellipse::new(
                super::Frame::new(c, n, u),
                geom_core::Size::fixture(0.9),
                geom_core::Size::fixture(0.4),
            )),
            Curve3::Ellipse(super::Ellipse::new(
                super::Frame::new(c, n, u),
                geom_core::Size::fixture(0.4),
                geom_core::Size::fixture(0.9),
            )),
        ]
    }

    /// **A conic's centre as a datum is its frame's origin and its stored
    /// axis, to the bit, however the conic is held** ([`super::Centre`]):
    /// through both doors, on a circle, on ellipses held at their centre
    /// and on one held on its arc, as minted and re-seamed. The arc-held
    /// one's is derived, a semi-axis back from its anchor, and asking for
    /// it does not fail by the placement.
    #[test]
    fn a_centre_datum_is_the_frames_origin_and_stored_axis_however_the_conic_is_held() {
        use super::{Ellipse, Frame};
        let bits = |v: [f64; 3]| v.map(f64::to_bits);
        let (anchor, n) = (
            Point3::new(1.0e6, -3.0, 2.0),
            Vec3::new(2.0, 2.0, 1.0) / 3.0,
        );
        let u = Vec3::new(1.0, -2.0, 2.0) / 3.0;
        let arc = Ellipse::anchored_on(
            Frame::new(anchor, n, u),
            geom_core::Size::fixture(1.0e6),
            geom_core::Size::fixture(0.4),
        );
        let held = [Curve3::Ellipse(arc), Curve3::Ellipse(arc.seamed_near(3.0))];
        for curve in carriers().iter().chain(&held) {
            let conic = curve.conic().unwrap();
            let frame = conic.frame();
            let line = conic.centre().axis_line();
            let at = conic.centre().coordinates();
            let origin = frame.origin();
            assert_eq!(
                bits([line.origin.x, line.origin.y, line.origin.z]),
                bits([origin.x, origin.y, origin.z]),
                "{curve:?}: the axis line stands at the frame's origin"
            );
            assert_eq!(
                bits([at.x, at.y, at.z]),
                bits([origin.x, origin.y, origin.z]),
                "{curve:?}: the coordinates are the frame's origin"
            );
            let (dir, axis) = (line.dir.get(), conic.axis());
            assert_eq!(
                bits([dir.x, dir.y, dir.z]),
                bits([axis.x, axis.y, axis.z]),
                "{curve:?}: the axis line runs along the stored axis"
            );
        }
        let back = (anchor - arc.centre().coordinates()).norm();
        assert!(
            (back - 1.0e6).abs() <= 1.0e6 * 4.0 * f64::EPSILON,
            "an arc-held ellipse's centre is derived a semi-axis back from its anchor, not {back}"
        );
    }

    /// The D9 evaluators written out, independent of the trait: a
    /// circle's `c + (u·cos + v·sin)·r` and its derivatives, an ellipse's
    /// `c + (u·(a·cos) + v·(b·sin))` and its, `v = axis × u`. The oracle
    /// for [`the_conic_readings_are_the_carriers_own`].
    fn written_out(carrier: &Curve3<f64>, t: f64) -> [Vec3<f64>; 3] {
        let (s, c) = Real::sin_cos(t);
        let o = Point3::origin();
        match carrier {
            Curve3::Circle(k) => {
                let (u, r) = (k.frame().u_ref(), k.radius());
                let v = k.frame().axis().cross(u);
                [
                    (k.frame().origin() + (u * c + v * s) * r) - o,
                    (u * (-s) + v * c) * r,
                    (u * (-c) + v * (-s)) * r,
                ]
            }
            Curve3::Ellipse(k) => {
                let (u, (a, b)) = (k.frame().u_ref(), k.semi_axes());
                let v = k.frame().axis().cross(u);
                [
                    (k.frame().origin() + (u * (a * c) + v * (b * s))) - o,
                    u * (-(a * s)) + v * (b * c),
                    u * (-(a * c)) + v * (-(b * s)),
                ]
            }
            _ => unreachable!(),
        }
    }

    /// **The running offsets are the plain ones, to the bit**:
    /// [`running_offsets`] is [`offsets`] in running arithmetic, and at
    /// the seam's own vertex (`θ = 0`, phase `(1, 0)`) the plain first
    /// offset is `−(+0) = −0`.
    #[test]
    fn the_running_offsets_are_the_plain_ones_to_the_bit() {
        for theta in [0.0f64, 1e-9, 0.7] {
            let plain = super::offsets(theta, (1.0, 0.0));
            let (first, second) = super::running_offsets(theta, (1.0, 0.0));
            assert_eq!(
                (first.value.to_bits(), second.value.to_bits()),
                (plain.0.to_bits(), plain.1.to_bits()),
                "θ {theta}: running ({:?}, {:?}) against plain {plain:?}",
                first.value,
                second.value
            );
        }
    }

    /// The stored point and the phase of an ellipse held on its arc.
    fn anchor_of(e: &super::Ellipse<f64>) -> Option<(Point3<f64>, (f64, f64))> {
        match e.held {
            super::Held::Centre => None,
            super::Held::Arc { phase } => Some((e.at.origin(), phase)),
        }
    }

    /// **The arc-held chain's bound holds each charge it names.** At the
    /// seam's own vertex the first offset is `−2·sin²(θ/2)` and its bound
    /// is three terms: the half-angle sine's ulp carried through the
    /// square (`8u·sh²`), the square's own rounding (`2u·sh²` once
    /// doubled), and the charge of the difference with `1 − cos θ₀`
    /// (`u·2sh²`; the difference is exact there, and the charge is kept).
    /// The second offset's is the sine's ulp and its difference's charge.
    /// `mul_add` reads the square's rounding exactly, and the charge held
    /// for it covers that reading. Red where the square's rounding is
    /// uncharged, where either sine's ulp is, and where a difference's
    /// charge is dropped.
    #[test]
    fn the_arc_held_offsets_bound_holds_each_charge_it_names() {
        let u = geom_core::UNIT_ROUNDOFF;
        let mut inexact = 0;
        for i in 1..=600 {
            let theta = -3.1 + 0.0103 * f64::from(i);
            let (first, second) = super::running_offsets(theta, (1.0, 0.0));
            let (sh, s) = ((0.5 * theta).sin(), theta.sin());
            let sines_share = 2.0 * (2.0 * sh.abs() * (2.0 * u * sh.abs()));
            let squares = 2.0 * (u * sh * sh);
            let differences = u * (2.0 * sh * sh);
            assert!(
                first.error >= (sines_share + squares + differences) * (1.0 - 8.0 * u),
                "θ {theta}: the first offset's bound {:e} holds the sine's share \
                 {sines_share:e}, the square's {squares:e} and the difference's {differences:e}",
                first.error
            );
            let rounding = sh.mul_add(sh, -(sh * sh)).abs();
            assert!(
                2.0 * rounding <= squares,
                "θ {theta}: the square's charge covers its rounding"
            );
            assert!(
                second.error >= (2.0 * u * s.abs() + u * s.abs()) * (1.0 - 8.0 * u),
                "θ {theta}: the second offset's bound {:e} holds the sine's ulp and its \
                 difference's charge",
                second.error
            );
            inexact += usize::from(rounding > 0.0);
        }
        assert!(inexact > 500, "the square rounds at {inexact} of 600");
    }

    /// **An ellipse's restatements are the four exact ones, of the
    /// sixteen sign patterns on its statement** ([`Ellipse::restatements`]).
    /// An ellipse held on its arc at a phase with neither component zero,
    /// restated with each of the axis, `u_ref` and the two phase
    /// components kept or negated (sixteen patterns; the stored `v` is
    /// `axis × u_ref`'s, so the frame has no other): exactly the four of
    /// the group are a restatement by content, and those four alone keep
    /// the centre, so every other pattern states another ellipse. All
    /// negated at once (the axis, `u_ref` and both phase components) is
    /// not one of them: it is the mirror image across the tangent at the
    /// anchor. Held at the centre, where no phase exists, all four
    /// patterns on the axis and `u_ref` are restatements: the centre and
    /// both axis lines are kept by each. Each restatement's sum of stored
    /// point, vectors, sizes and offsets, at the offsets its identity
    /// gives (both negated a half turn on, the sine's run back, the
    /// cosine's for both), is the ellipse's point bit for bit, with no
    /// parameter rounded. Over frames not rigid to the bit, held either
    /// way, each restatement's stored axes are bit negations, run back is
    /// the ellipse's point at `−θ` and both the half turn's there, the
    /// half turn's derivatives at one `θ` are the ellipse's negated, and
    /// about a centre at the origin its point is. Nothing here is held to
    /// a tolerance: a half turn read through the evaluator at `θ + π`
    /// would be, the parameter being rounded, and is not asserted. Red if a pattern outside the group is a
    /// restatement, or one inside is not.
    #[test]
    fn an_ellipses_restatements_are_the_four_exact_ones_of_its_sign_patterns() {
        use super::Conic;
        let (anchor, n, u) = (
            Point3::new(0.3, -0.0, 2.9),
            Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
            Vec3::new(0.6, -0.8, 0.1),
        );
        // No constructor states a phase off the principal vertices, so
        // the statement is written out.
        let stated = |[sn, su, pc, ps]: [f64; 4]| super::Ellipse {
            at: crate::Frame::new(anchor, n * sn, u * su),
            held: super::Held::Arc {
                phase: (0.6 * pc, 0.8 * ps),
            },
            semi_u: geom_core::Size::fixture(0.75),
            semi_v: geom_core::Size::fixture(0.4),
        };
        let e = stated([1.0; 4]);
        let group = [
            [1.0, 1.0, 1.0, 1.0],
            [1.0, -1.0, -1.0, -1.0],
            [-1.0, 1.0, 1.0, -1.0],
            [-1.0, -1.0, -1.0, 1.0],
        ];
        let signs = [1.0, -1.0];
        let mut restated = Vec::new();
        for sn in signs {
            for su in signs {
                for pc in signs {
                    for ps in signs {
                        let pattern = [sn, su, pc, ps];
                        let other = stated(pattern);
                        let is = e
                            .restatements()
                            .iter()
                            .any(|r| Curve3::Ellipse(*r).same_content(&Curve3::Ellipse(other)));
                        let moved = (Conic::center(&other) - Conic::center(&e)).norm();
                        assert_eq!(is, group.contains(&pattern), "{pattern:?}");
                        assert!(
                            if is { moved == 0.0 } else { moved > 0.1 },
                            "{pattern:?}: the centre moves by {moved:e}"
                        );
                        if is {
                            restated.push(pattern);
                        }
                    }
                }
            }
        }
        assert_eq!(restated.len(), 4, "{restated:?}");
        // Held at the centre there is no phase to pair: every one of the
        // four sign patterns on the axis and `u_ref` is a restatement.
        let centred = |sn: f64, su: f64| {
            super::Ellipse::new(
                crate::Frame::new(anchor, n * sn, u * su),
                geom_core::Size::fixture(0.75),
                geom_core::Size::fixture(0.4),
            )
        };
        for sn in signs {
            for su in signs {
                assert!(
                    centred(1.0, 1.0).restatements().iter().any(|r| {
                        Curve3::Ellipse(*r).same_content(&Curve3::Ellipse(centred(sn, su)))
                    }),
                    "held at the centre: {sn} {su}"
                );
            }
        }
        let [_, half, back, both] = e.restatements();
        // The position as the evaluator sums it from a statement, at the
        // offsets `(ku, kv)`: the stored point plus two stored vectors
        // times two stored sizes times the offsets.
        let summed = |x: &super::Ellipse<f64>, (ku, kv): (f64, f64)| {
            x.at.origin()
                + (x.at.u_ref() * (x.semi_u.get() * ku) + x.at.v_ref() * (x.semi_v.get() * kv))
        };
        for theta in [-2.9, -0.7, 0.0, 0.3, 1.1, 2.4, 5.0] {
            let p = Conic::point_at(&e, theta);
            // Term by term at one cosine and sine, with no parameter
            // rounded: each restatement's sum at its own offsets, the
            // ellipse's with the signs its identity gives them, is the
            // ellipse's point to the bit. At `θ + π` both offsets negate;
            // at `π − θ` the first; at `−θ` the second.
            let (ku, kv) = super::offsets(theta, (0.6, 0.8));
            assert!(p.equals_exactly(summed(&e, (ku, kv))), "the sum at {theta}");
            for (what, r, k) in [
                ("a half turn on", &half, (-ku, -kv)),
                ("run back", &back, (ku, -kv)),
                ("both", &both, (-ku, kv)),
            ] {
                assert!(
                    p.equals_exactly(summed(r, k)),
                    "{what} at {theta}, term by term"
                );
            }
        }
        // The same over ellipses whose frames are not rigid to the bit,
        // held either way: each restatement's stored axes are the bit
        // negations its row of the group names, on the stored point; run
        // back is the ellipse's own point at `−θ`, and both is the half
        // turn's there; at one `θ` the half turn's two derivatives are
        // the ellipse's negated. Every comparison is of bits.
        let directions = [
            (n, u),
            (Vec3::new(0.3, -0.2, 0.9), Vec3::new(1.0, 0.7, -0.1)),
            (Vec3::new(-0.61, 0.13, 0.4), Vec3::new(0.2, 0.9, 0.33)),
            (Vec3::new(0.05, 0.99, -0.07), Vec3::new(-0.8, 0.1, 0.59)),
            (Vec3::new(0.577, 0.577, 0.578), Vec3::new(0.1, -0.3, 0.2)),
        ];
        let negated = |v: Vec3<f64>, s: f64| if s < 0.0 { -v } else { v };
        let mut bent = false;
        for (axis, seam) in directions {
            let at = crate::Frame::new(anchor, axis, seam);
            let m = at.motion();
            bent |= m.u().get().dot(m.u().get()) != 1.0 || m.w().get().dot(m.u().get()) != 0.0;
            for x in [
                super::Ellipse::new(
                    at,
                    geom_core::Size::fixture(0.75),
                    geom_core::Size::fixture(0.4),
                ),
                super::Ellipse {
                    held: super::Held::Arc { phase: (0.6, 0.8) },
                    ..super::Ellipse::new(
                        at,
                        geom_core::Size::fixture(0.75),
                        geom_core::Size::fixture(0.4),
                    )
                },
            ] {
                let [_, half, back, both] = x.restatements();
                for (what, r, [su, sv, sw]) in [
                    ("a half turn on", &half, [-1.0, -1.0, 1.0]),
                    ("run back", &back, [1.0, -1.0, -1.0]),
                    ("both", &both, [-1.0, 1.0, -1.0]),
                ] {
                    let k = r.at.motion();
                    assert!(
                        k.origin().same_bits(m.origin())
                            && k.u().get().same_bits(negated(m.u().get(), su))
                            && k.v().get().same_bits(negated(m.v().get(), sv))
                            && k.w().get().same_bits(negated(m.w().get(), sw)),
                        "{what}: the stored axes of {x:?}: {r:?}"
                    );
                }
                for theta in [-2.9, -0.7, 0.0, 0.3, 1.1, 2.4, 5.0] {
                    assert!(
                        Conic::point_at(&x, theta).same_bits(Conic::point_at(&back, -theta)),
                        "run back at {theta}: {x:?}"
                    );
                    assert!(
                        Conic::point_at(&both, theta).same_bits(Conic::point_at(&half, -theta)),
                        "both against the half turn at {theta}: {x:?}"
                    );
                    assert!(
                        Conic::derivative_at(&half, theta)
                            .same_bits(-Conic::derivative_at(&x, theta))
                            && Conic::second_derivative_at(&half, theta)
                                .same_bits(-Conic::second_derivative_at(&x, theta)),
                        "the half turn's derivatives at {theta}: {x:?}"
                    );
                }
            }
            // Held at a centre at the origin, the half turn's point is the
            // ellipse's negated.
            let x = super::Ellipse::new(
                at.with_origin(Point3::origin()),
                geom_core::Size::fixture(0.75),
                geom_core::Size::fixture(0.4),
            );
            let [_, half, ..] = x.restatements();
            for theta in [-2.9, -0.7, 0.3, 1.1, 2.4, 5.0] {
                let (p, q) = (Conic::point_at(&x, theta), Conic::point_at(&half, theta));
                assert!(
                    (q - Point3::origin()).same_bits(-(p - Point3::origin())),
                    "about the origin at {theta}: {p:?} {q:?}"
                );
            }
        }
        assert!(bent, "some frame here is not rigid to the bit");
    }

    /// **A re-seam and a half-turned restatement store what a half turn
    /// written out stores, every stored number and its enclosure**
    /// ([`Ellipse::seamed_toward`], [`Ellipse::restatements`]). The
    /// reference is test-only and written out apart from the helper the
    /// two share: the quarter turn, then the centre frame selected against
    /// its half turn and stood back at the stored point, the phase
    /// selected against its negation; and for the restatement the stored
    /// frame half-turned and the phase negated. Over frames rigid to the
    /// bit and not, anchors that carry `−0.0` in each coordinate, either
    /// holding at each phase a door states, and seams on the axes, on
    /// the ties, at signed zeros and between; at `f64`, and at `Interval`
    /// with the seam a point and a box across zero, where the selection
    /// hulls. Red if the stored point passes through the selection, which
    /// rewrites a `−0.0` as `+0.0` and weakens an enclosure hulled with
    /// itself, or if a turn selects another frame or phase.
    #[test]
    fn a_re_seam_stores_what_a_half_turn_written_out_stores() {
        use super::{Conic, Ellipse};
        use crate::Frame;
        use geom_core::interval::Interval;
        fn seamed<T: Real>(x: &Ellipse<T>, cos: T, sin: T) -> Ellipse<T> {
            let turn = sin.abs() - cos.abs();
            let back = T::zero() - turn.select_le_zero(cos, sin);
            let e = x.quarter_turned_where(turn);
            let f = Conic::frame(&e);
            Ellipse {
                at: e.stood(Frame::select_le_zero(back, f, f.half_turned())),
                held: e.held.with_phase(|(c0, s0)| {
                    (back.select_le_zero(c0, -c0), back.select_le_zero(s0, -s0))
                }),
                ..e
            }
        }
        fn half<T: Real>(x: &Ellipse<T>) -> Ellipse<T> {
            Ellipse {
                at: x.at.half_turned(),
                held: x.held.with_phase(|(c0, s0)| (-c0, -s0)),
                ..*x
            }
        }
        // Every stored number as printed, which tells `−0.0` from `0.0`
        // and one enclosure from another.
        fn stored<T: Real>(x: &Ellipse<T>) -> String {
            format!(
                "{:?} {:?} {:?} {:?}",
                x.at.motion(),
                x.held,
                x.semi_u,
                x.semi_v
            )
        }
        let frames = [
            (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
            (Vec3::new(-0.0, 1.0, 0.0), Vec3::new(0.0, -0.0, -1.0)),
            (
                Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
                Vec3::new(0.6, -0.8, 0.1),
            ),
            (Vec3::new(-0.61, 0.13, 0.4), Vec3::new(0.2, 0.9, 0.33)),
        ];
        let anchors = [
            Point3::new(-0.0, 1.25, -2.5),
            Point3::new(0.3, -0.0, 2.9),
            Point3::new(1.5, 0.75, -0.0),
            Point3::new(-0.0, -0.0, -0.0),
            Point3::new(0.3, -1.1, 2.9),
        ];
        let seams = [
            (1.0, 0.0),
            (0.0, 1.0),
            (-1.0, 0.0),
            (0.0, -1.0),
            (0.0, 0.0),
            (-0.0, -0.0),
            (-1.0, -0.0),
            (-0.0, 1.0),
            (0.5, 0.5),
            (-0.5, 0.5),
            (-0.5, -0.5),
            (0.9, -0.3),
            (-0.2, 0.7),
            (-0.8, -0.6),
            (6.123233995736766e-17, 1.0),
            (-1.0, 1.2246467991473532e-16),
        ];
        let lift = Interval::from_f64;
        let mut asked = 0usize;
        for (axis, seam) in frames {
            for anchor in anchors {
                let frame = Frame::new(anchor, axis, seam);
                let minted = Ellipse::anchored(
                    anchor,
                    axis,
                    seam,
                    geom_core::Size::fixture(0.75),
                    geom_core::Size::fixture(0.4),
                );
                let mut held = vec![
                    Ellipse::new(
                        frame,
                        geom_core::Size::fixture(0.75),
                        geom_core::Size::fixture(0.4),
                    ),
                    minted,
                ];
                // Each phase a door states, by the reference.
                held.extend(
                    [(0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)].map(|(c, s)| seamed(&minted, c, s)),
                );
                for x in held {
                    assert_eq!(
                        stored(&x.restatements()[1]),
                        stored(&half(&x)),
                        "the half-turned restatement of {x:?}"
                    );
                    let twin: Ellipse<Interval> =
                        x.map_scalar(|f| f.map_scalar(lift), &geom_core::lift::Embed);
                    assert_eq!(
                        stored(&twin.restatements()[1]),
                        stored(&half(&twin)),
                        "the half-turned restatement of {x:?} at Interval"
                    );
                    for (c, s) in seams {
                        assert_eq!(
                            stored(&x.seamed_toward(c, s)),
                            stored(&seamed(&x, c, s)),
                            "{x:?} toward ({c}, {s})"
                        );
                        let wide = |t: f64| Interval::from_bounds(t - 0.3, t + 0.3);
                        for (ci, si) in [(lift(c), lift(s)), (wide(c), wide(s))] {
                            assert_eq!(
                                stored(&twin.seamed_toward(ci, si)),
                                stored(&seamed(&twin, ci, si)),
                                "{x:?} at Interval toward ({ci:?}, {si:?})"
                            );
                        }
                        asked += 3;
                    }
                }
            }
        }
        assert_eq!(asked, 4 * 5 * 5 * 16 * 3, "every case is asked");
    }

    /// **An ellipse held on its arc reads from its anchor.** As minted
    /// its point at `θ = 0` is the anchor bit for bit, its centre is the
    /// anchor less the semi-axis along the seam, and round the turn it
    /// is the ellipse of that centre to the centre's own rounding. Its
    /// derivatives are that centre-held ellipse's bit for bit, a point's
    /// parameter reads back, and the anchor rides a reversal, a
    /// translation and a re-seam, whichever way the seam turns
    /// (`a_re_seam_moves_parameter_zero_and_never_the_anchor`). An
    /// ellipse held at its centre has no anchor.
    #[test]
    fn an_arc_held_ellipse_reads_from_its_anchor() {
        use super::{Conic, Ellipse};
        let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
        let o = Point3::origin();
        let (at, n) = (Point3::new(3.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0));
        let toward = Vec3::new(1.0, -2.0, 2.0);
        for far in [0.7, 30.0, 1500.0, 1e6] {
            for e in [
                Ellipse::anchored(
                    at,
                    n,
                    toward,
                    geom_core::Size::fixture(far),
                    geom_core::Size::fixture(far * 0.01),
                ),
                Ellipse::anchored(
                    at,
                    n,
                    toward,
                    geom_core::Size::fixture(far),
                    geom_core::Size::fixture(far),
                ),
            ] {
                let carrier = Curve3::Ellipse(e);
                let k = carrier.conic().unwrap();
                assert_eq!(anchor_of(&e).map(|(p, _)| bits(p - o)), Some(bits(at - o)));
                assert_eq!(bits(k.point_at(0.0) - o), bits(at - o), "{carrier:?}");
                assert_eq!(bits(carrier.eval(0.0) - o), bits(at - o), "{carrier:?}");
                let (a, b) = k.semi_axes();
                let f = k.frame();
                assert_eq!(bits(k.center() - o), bits((at - f.u_ref() * a) - o));
                // The same ellipse held at that centre holds the frame it
                // was given, bit for bit, and has no anchor.
                let centred =
                    Ellipse::new(f, geom_core::Size::fixture(a), geom_core::Size::fixture(b));
                let c: &dyn Conic<f64> = &centred;
                assert!(anchor_of(&centred).is_none());
                let held = c.frame();
                assert_eq!(bits(held.origin() - o), bits(f.origin() - o));
                assert_eq!(bits(held.axis()), bits(f.axis()));
                assert_eq!(bits(held.u_ref()), bits(f.u_ref()));
                assert!(carrier.same_content(&carrier.clone()));
                let scale = (f.origin() - o).norm() + 2.0 * a;
                for t in [-3.0, -1.2, -2e-3, 1e-7, 0.4, 1.55, 2.9] {
                    let gap = (k.point_at(t) - c.point_at(t)).norm();
                    assert!(
                        gap <= 8.0 * f64::EPSILON * scale,
                        "{carrier:?} at {t}: {gap:e} off its centre's ellipse"
                    );
                    assert_eq!(bits(k.derivative_at(t)), bits(c.derivative_at(t)));
                    assert_eq!(
                        bits(k.second_derivative_at(t)),
                        bits(c.second_derivative_at(t))
                    );
                    let (jp, jd) = k.jet_at(t);
                    assert_eq!(bits(jp - o), bits(k.point_at(t) - o));
                    assert_eq!(bits(jd), bits(k.derivative_at(t)));
                    // The parameter reads back at the arc's own scale,
                    // whatever the semi-axis: to the rounding of the
                    // point's offset from the anchor, over the smaller
                    // semi-axis it is divided by.
                    let back = k.param_in(k.point_at(t), (t - 0.3, t + 0.3));
                    assert!(
                        (back - t).abs() <= 8.0 * f64::EPSILON * (1.0 + t.abs()) * (a / b),
                        "{carrier:?}: {t} reads back as {back}"
                    );
                    // Run back, the point at `−t` is this one's at `t`.
                    let reversed = carrier.reversed().unwrap();
                    assert_eq!(
                        bits(reversed.eval(-t) - o),
                        bits(carrier.eval(t) - o),
                        "{carrier:?} reversed at {t}"
                    );
                }
                let by = Vec3::new(0.25, -4.0, 1.5);
                let Curve3::Ellipse(moved) = carrier.translated(by).unwrap() else {
                    unreachable!()
                };
                assert_eq!(
                    anchor_of(&moved).map(|(p, _)| bits(p - o)),
                    Some(bits((at + by) - o)),
                    "{carrier:?}: a translation carries the anchor"
                );
                for seam in [0.3, 1.4, 2.9, -1.5] {
                    assert_eq!(
                        anchor_of(&e.seamed_near(seam)).map(|(p, _)| bits(p - o)),
                        Some(bits(at - o)),
                        "a re-seam near {seam} keeps the anchor"
                    );
                }
                assert!(anchor_of(&centred.seamed_near(1.4)).is_none());
            }
        }
    }

    /// **An arc-held ellipse moved to a centre is that ellipse
    /// translated whole.** [`Ellipse::centred_at`] on an ellipse held on
    /// its arc, as minted and re-seamed: the centre stands at the point
    /// asked for, the anchor has moved by the same step, the phase is
    /// kept, and the point at every parameter is the original's moved by
    /// that step. Held at its centre, the origin is the point asked for
    /// to the bit. Red where the arc-held arm sets the placement's origin
    /// to the centre asked for, which puts the anchor there.
    #[test]
    fn an_arc_held_ellipse_centred_elsewhere_is_translated_whole() {
        use super::{Conic, Ellipse};
        let o = Point3::origin();
        let (at, n) = (Point3::new(3.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0));
        let toward = Vec3::new(1.0, -2.0, 2.0);
        let to = Point3::new(-7.25, 0.5, 11.0);
        for (a, b) in [(0.7, 0.3), (30.0, 41.0), (1500.0, 15.0)] {
            let minted = Ellipse::anchored(
                at,
                n,
                toward,
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            );
            for e in [minted, minted.seamed_near(1.4), minted.seamed_near(2.9)] {
                let step = to - e.center();
                let slack =
                    64.0 * f64::EPSILON * ((to - o).norm() + (at - o).norm() + 2.0 * a.max(b));
                let moved = e.centred_at(to);
                assert!(
                    moved.center().distance(to) <= slack,
                    "({a}, {b}): the centre"
                );
                let ((anchor, phase), (was, was_phase)) =
                    (anchor_of(&moved).unwrap(), anchor_of(&e).unwrap());
                assert_eq!(phase, was_phase);
                assert!(
                    anchor.distance(was + step) <= slack,
                    "({a}, {b}): the anchor"
                );
                for t in [-3.0, -1.2, 0.0, 0.4, 1.55, 2.9] {
                    assert!(
                        moved.point_at(t).distance(e.point_at(t) + step) <= slack,
                        "({a}, {b}) at {t}"
                    );
                }
            }
            let centred = Ellipse::new(
                minted.frame(),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            )
            .centred_at(to);
            assert!(anchor_of(&centred).is_none());
            let got = centred.frame().origin();
            assert_eq!(
                [got.x, got.y, got.z].map(f64::to_bits),
                [to.x, to.y, to.z].map(f64::to_bits)
            );
        }
    }

    /// **Two ellipses that differ only in how they are held are two
    /// carriers, and the walk says how.** On one stored frame and one
    /// pair of semi-axes: held at the frame's origin as the centre, held
    /// there on the arc, and held there on the arc at another phase, no
    /// two are the same content ([`Curve3::same_content`]). The walk of
    /// the stored data ([`Curve3::data`]) names the stored point
    /// `Center` or `Anchor`, and beside an anchor its phase, the pair as
    /// stored. Red where `same_content` does not read the kind of point,
    /// or not the phase, and where the walk leaves the phase out.
    #[test]
    fn the_walk_names_an_arc_held_ellipses_anchor_and_phase() {
        use super::{Ellipse, Held};
        use crate::{CurveDatum, DatumValue};
        let (at, n) = (Point3::new(3.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0));
        let toward = Vec3::new(1.0, -2.0, 2.0);
        let arc = Ellipse::anchored(
            at,
            n,
            toward,
            geom_core::Size::fixture(30.0),
            geom_core::Size::fixture(41.0),
        );
        let centre = Ellipse::new(
            super::Frame::new(at, n, toward),
            geom_core::Size::fixture(30.0),
            geom_core::Size::fixture(41.0),
        );
        let turned = Ellipse {
            held: Held::Arc { phase: (0.0, -1.0) },
            ..arc
        };
        let three = [centre, arc, turned].map(Curve3::Ellipse);
        for (i, a) in three.iter().enumerate() {
            for (j, b) in three.iter().enumerate() {
                assert_eq!(a.same_content(b), i == j, "{a:?} against {b:?}");
            }
        }
        let point = |c: &Curve3<f64>, d| match c.data().named(d) {
            Some(DatumValue::Point(p)) => Some((p.x, p.y, p.z)),
            _ => None,
        };
        let at = (at.x, at.y, at.z);
        let phase = |c: &Curve3<f64>| match c.data().named(CurveDatum::Phase) {
            Some(DatumValue::Direction(d)) => Some((d.x, d.y, d.z)),
            _ => None,
        };
        assert_eq!(point(&three[0], CurveDatum::Center), Some(at));
        assert!(point(&three[0], CurveDatum::Anchor).is_none() && phase(&three[0]).is_none());
        for (k, want) in [(1, (1.0, 0.0, 0.0)), (2, (0.0, -1.0, 0.0))] {
            assert_eq!(point(&three[k], CurveDatum::Anchor), Some(at));
            assert!(point(&three[k], CurveDatum::Center).is_none());
            assert_eq!(phase(&three[k]), Some(want));
        }
    }

    /// **A re-seamed arc-held ellipse reads back, lifts and moves as
    /// itself.** Seamed near each of its four principal vertices, and
    /// each of those run back:
    ///
    /// - a point's parameter reads back as the parameter it was
    ///   evaluated at (red where the direction of a point ignores the
    ///   phase's sine, or its cosine);
    /// - lifted to `Interval`, its phase is the stored pair, and its
    ///   point's and its centre's enclosures sit on the `f64` ones (red
    ///   where the lift drops the phase, which reads the anchor as the
    ///   turned seam's vertex);
    /// - moved, it is the same ellipse moved: translated, and carried by
    ///   a rotation, its point at each parameter is the image of the
    ///   original's there (red where the map drops the phase).
    #[test]
    fn a_re_seamed_arc_held_ellipse_reads_back_lifts_and_moves_as_itself() {
        use super::{Conic, Ellipse};
        use geom_core::{Bounds, Interval, RigidMotion};
        let o = Point3::origin();
        let (at, n) = (Point3::new(3.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0));
        let toward = Vec3::new(1.0, -2.0, 2.0);
        let lift = Interval::from_f64;
        let mid = |p: Point3<Interval>| {
            Point3::new(
                0.5 * (p.x.lo() + p.x.hi()),
                0.5 * (p.y.lo() + p.y.hi()),
                0.5 * (p.z.lo() + p.z.hi()),
            )
        };
        let turn = RigidMotion::rotation_about_axis(
            Point3::new(0.5, 2.0, -1.0),
            super::Frame::new(o, Vec3::new(1.0, 2.0, -2.0), Vec3::unit_x()).axis_unit(),
            0.7,
        )
        .unwrap();
        let by = Vec3::new(0.25, -4.0, 1.5);
        for (a, b) in [(0.7, 0.3), (30.0, 41.0), (1500.0, 15.0), (1e6, 1e4)] {
            let e = Ellipse::anchored(
                at,
                n,
                toward,
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            );
            let scale = (e.center() - o).norm() + 2.0 * a.max(b);
            let slack = 64.0 * f64::EPSILON * scale;
            for seam in [0.3, 1.4, 2.9, -1.5] {
                for r in [e.seamed_near(seam), e.seamed_near(seam).reversed()] {
                    let (_, phase) = anchor_of(&r).unwrap();
                    let lifted = r.map_scalar(|f| f.map_scalar(lift), &geom_core::lift::Embed);
                    let lifted_phase = match lifted.held {
                        super::Held::Arc { phase } => phase,
                        super::Held::Centre => {
                            unreachable!("the lift keeps the ellipse on its arc")
                        }
                    };
                    assert_eq!(
                        (
                            lifted_phase.0.lo(),
                            lifted_phase.0.hi(),
                            lifted_phase.1.lo(),
                            lifted_phase.1.hi()
                        ),
                        (phase.0, phase.0, phase.1, phase.1),
                        "({a}, {b}) seamed near {seam}: the lifted phase"
                    );
                    assert!(
                        mid(lifted.center()).distance(r.center()) <= slack,
                        "({a}, {b}) seamed near {seam}: the lifted centre"
                    );
                    let translated = r.translated(by);
                    let carried = r.mapped(|f| f.moved(&turn));
                    for t in [-3.0, -1.2, -2e-3, 0.0, 1e-7, 0.4, 1.55, 2.9] {
                        let p = r.point_at(t);
                        let back = r.param_in(p, (t - 0.3, t + 0.3));
                        assert!(
                            (back - t).abs() <= slack / a.min(b),
                            "({a}, {b}) seamed near {seam}: {t} reads back as {back}"
                        );
                        assert!(
                            mid(lifted.point_at(lift(t))).distance(p) <= slack,
                            "({a}, {b}) seamed near {seam}: the lifted point at {t}"
                        );
                        assert!(
                            (translated.point_at(t) - (p + by)).norm() <= slack,
                            "({a}, {b}) seamed near {seam}: translated, at {t}"
                        );
                        assert!(
                            (carried.point_at(t) - turn.transform_point(p)).norm() <= slack,
                            "({a}, {b}) seamed near {seam}: carried by a rotation, at {t}"
                        );
                    }
                }
            }
        }
    }

    /// **Running an ellipse back is [`Ellipse::reversed`], and a frame's
    /// reversal handed to [`Ellipse::mapped`] is another map.** On an
    /// arc-held ellipse seamed a quarter turn on, `reversed` at `−t` is
    /// the ellipse at `t` bit for bit. `mapped(Frame::reversed)` is the
    /// ellipse turned half a turn about the line through its anchor
    /// along its seam: the anchor is kept, each point is that half
    /// turn's image, and it is not the same locus (its point at `−t`
    /// stands up to twice the semi-axis across the seam from the
    /// ellipse's at `t`). Held at its centre the two agree, the line
    /// passing through the centre.
    #[test]
    fn running_an_ellipse_back_is_its_own_door_and_not_a_frames_reversal() {
        use super::{Conic, Ellipse, Frame};
        let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
        let o = Point3::origin();
        let (at, n) = (Point3::new(3.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0));
        let toward = Vec3::new(1.0, -2.0, 2.0);
        let params = [-3.0, -1.2, 0.0, 0.4, 1.55, 2.9];
        for (a, b) in [(30.0, 41.0), (1500.0, 15.0)] {
            let r = Ellipse::anchored(
                at,
                n,
                toward,
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            )
            .seamed_near(1.4);
            let (anchor, phase) = anchor_of(&r).unwrap();
            assert_eq!(phase, (0.0, -1.0));
            let (back, by_frame) = (r.reversed(), r.mapped(Frame::reversed));
            assert_eq!(
                anchor_of(&by_frame).map(|(p, _)| bits(p - o)),
                Some(bits(anchor - o))
            );
            let u = r.frame().u_ref();
            let slack = 64.0 * f64::EPSILON * ((r.center() - o).norm() + 2.0 * a.max(b));
            let mut apart = 0.0_f64;
            for t in params {
                let p = r.point_at(t);
                assert_eq!(
                    bits(back.point_at(-t) - o),
                    bits(p - o),
                    "({a}, {b}) at {t}"
                );
                let w = p - anchor;
                let half_turned = anchor + (u * (2.0 * w.dot(u)) - w);
                assert!(
                    (by_frame.point_at(t) - half_turned).norm() <= slack,
                    "({a}, {b}) at {t}: the frame's reversal is the half turn about the seam"
                );
                apart = apart.max((by_frame.point_at(-t) - p).norm());
            }
            // The anchor sits a quarter turn from the seam, so the two
            // centres are twice the semi-axis across the seam apart.
            assert!(
                (apart - 2.0 * r.semi_v()).abs() <= slack,
                "({a}, {b}): the frame's reversal stands {apart:e} off, not twice {}",
                r.semi_v()
            );
            let centred = Ellipse::new(
                r.frame(),
                geom_core::Size::fixture(r.semi_u()),
                geom_core::Size::fixture(r.semi_v()),
            );
            for t in params {
                assert_eq!(
                    bits(centred.mapped(Frame::reversed).point_at(-t) - o),
                    bits(centred.reversed().point_at(-t) - o)
                );
            }
        }
    }

    /// **A re-seam moves parameter zero and never the anchor.** An
    /// anchored ellipse seamed near each of its four principal vertices:
    ///
    /// - the anchor is the stored one, bit for bit, and the phase is the
    ///   exact quarter turn `(cos, sin)(−k·π/2)` (red where the re-seam
    ///   re-anchors at the turned seam's vertex);
    /// - it is the same ellipse: its point at `t − k·π/2` is the
    ///   original's at `t`, and its centre the original's, to the rounding
    ///   of their own size (red where the phase is dropped, which reads
    ///   the anchor as the new seam's vertex);
    /// - parameter zero is at the new seam's principal vertex,
    ///   `centre + u_ref·semi_u` of the turned frame, so the parameter is
    ///   still the eccentric anomaly from `u_ref` that every reader pairs
    ///   with the principal directions (red where parameter zero is left
    ///   at the anchor);
    /// - run back, its point at `−t` is its own at `t`, bit for bit (red
    ///   where the reversal keeps the phase's sine);
    /// - at `Interval`, its centre is as wide as the original's to within
    ///   a hundredth and a few roundings of the scale: the centre is read
    ///   from the stored anchor, and a re-seam re-sums nothing (red where the anchor is re-summed, which carries the
    ///   semi-axis into the centre three times).
    #[test]
    fn a_re_seam_moves_parameter_zero_and_never_the_anchor() {
        use super::{Conic, Ellipse};
        use core::f64::consts::FRAC_PI_2;
        use geom_core::{Bounds, Interval};
        let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
        let o = Point3::origin();
        let (at, n) = (Point3::new(3.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0));
        let toward = Vec3::new(1.0, -2.0, 2.0);
        for (a, b) in [(0.7, 0.3), (30.0, 41.0), (1500.0, 15.0), (1e6, 1e4)] {
            let e = Ellipse::anchored(
                at,
                n,
                toward,
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            );
            let scale = (e.center() - o).norm() + 2.0 * a.max(b);
            let slack = 16.0 * f64::EPSILON * scale;
            for (seam, k) in [(0.3, 0), (1.4, 1), (2.9, 2), (-1.5, 3), (3.3, 2), (4.6, 3)] {
                let r = e.seamed_near(seam);
                let (anchor, phase) = anchor_of(&r).unwrap();
                assert_eq!(bits(anchor - o), bits(at - o));
                let want = [(1.0, 0.0), (0.0, -1.0), (-1.0, 0.0), (0.0, 1.0)][k];
                assert_eq!(phase, want, "({a}, {b}) seamed near {seam}");
                // Across a half turn, which negates stored numbers and
                // rounds nothing, the derived centre does not move; across
                // a quarter it moves by the turned seam's rounding.
                if k % 2 == 0 {
                    assert_eq!(bits(r.center() - o), bits(e.center() - o), "the centre");
                } else {
                    assert!((r.center() - e.center()).norm() <= slack, "the centre");
                }
                let turn = FRAC_PI_2 * f64::from(u32::try_from(k).unwrap());
                for t in [-3.0, -1.2, -2e-3, 0.0, 1e-7, 0.4, 1.55, 2.9] {
                    let gap = (r.point_at(t - turn) - e.point_at(t)).norm();
                    assert!(
                        gap <= slack,
                        "({a}, {b}) seamed near {seam}: {gap:e} off the original at {t}"
                    );
                    let back = Curve3::Ellipse(r).reversed().unwrap();
                    assert_eq!(
                        bits(back.eval(-t) - o),
                        bits(r.point_at(t) - o),
                        "({a}, {b}) seamed near {seam}, reversed at {t}"
                    );
                }
                let f = r.frame();
                let vertex = f.origin() + f.u_ref() * r.semi_u();
                assert!(
                    (r.point_at(0.0) - vertex).norm() <= slack,
                    "({a}, {b}) seamed near {seam}: parameter zero is the seam's vertex"
                );
            }
            let lift = Interval::from_f64;
            let wide = |x: f64| Interval::from_bounds(x - 1e-13 * x.abs(), x + 1e-13 * x.abs());
            let ei = e.map_scalar(|f| f.map_scalar(lift), &geom_core::lift::Stated(wide));
            let width = |p: Point3<Interval>| {
                [p.x, p.y, p.z]
                    .into_iter()
                    .map(|c| c.hi() - c.lo())
                    .fold(0.0, f64::max)
            };
            for seam in [0.3, 1.4, 2.9, -1.5] {
                let ri = ei.seamed_near(lift(seam));
                assert!(
                    width(ri.center()) <= 1.01 * width(ei.center()) + 8.0 * f64::EPSILON * scale,
                    "({a}, {b}) seamed near {seam} at Interval: the centre {:e} wide against {:e}",
                    width(ri.center()),
                    width(ei.center())
                );
            }
        }
    }

    /// **A re-seamed ellipse holds a point near its anchor to the
    /// semi-axis's rounding, not the arc's.** As minted, parameter zero
    /// is at the anchor and a point a step `d` along the arc is the
    /// anchor plus `P′·d` to a few roundings of its own coordinates.
    /// Seamed a quarter turn on, the anchor has not moved but its
    /// parameter is `−π/2`, which the parameter itself now carries: the
    /// same step lands a rounding of the SEMI-AXIS off (measured 1.5 to
    /// 3.6 `u·a` over anchors a quarter and a half turn from the seam).
    ///
    /// The second half is a pin on a known shortfall, held from both
    /// sides: red if it gets worse than `8 u·a`, and red if it becomes
    /// arc-scale, which is what
    /// `work/conic/a-section-conic-is-anchored-at-a-general-point-of-its-arc.md`
    /// closes (parameter zero kept at the anchor through a re-seam); the
    /// unit that does it turns this half over.
    #[test]
    fn a_re_seamed_ellipse_resolves_near_its_anchor_at_the_semi_axis() {
        use super::{Conic, Ellipse};
        let u = geom_core::UNIT_ROUNDOFF;
        let (at, n) = (Point3::new(3.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0));
        let toward = Vec3::new(1.0, -2.0, 2.0);
        let own = (at - Point3::origin()).norm();
        for a in [1e4, 1e5, 1e6] {
            let e = Ellipse::anchored(
                at,
                n,
                toward,
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(0.37 * a),
            );
            let worst = |k: &Ellipse<f64>, at_param: f64| {
                let speed = k.derivative_at(at_param);
                [-3e-10, -1e-10, 7e-11, 2e-10, 3.3e-10]
                    .into_iter()
                    .map(|d: f64| (k.point_at(at_param + d) - (at + speed * d)).norm())
                    .fold(0.0, f64::max)
            };
            // The step's own curvature term, `a·d²/2`, is under 1e-13.
            let minted = worst(&e, 0.0);
            assert!(
                minted <= 16.0 * u * own + 1e-13,
                "a {a:e}, as minted: {minted:e} off, past its own rounding"
            );
            let turned = e.seamed_near(1.4);
            assert_eq!(anchor_of(&turned).map(|(_, p)| p), Some((0.0, -1.0)));
            let off = worst(&turned, -core::f64::consts::FRAC_PI_2);
            assert!(
                off <= 8.0 * u * a,
                "a {a:e}, seamed a quarter turn on: {off:e} off, past 8 u·a"
            );
            assert!(
                off >= 0.05 * u * a,
                "a {a:e}, seamed a quarter turn on: {off:e} off is arc-scale now: turn this \
                 half of the row over and close the general anchor's row"
            );
        }
    }

    /// **The conic readings are the D9 evaluators**: the point, the
    /// derivatives and the jet a reader takes through [`Conic`], and
    /// [`Curve3`]'s, are [`written_out`]'s bit for bit, on either kind and
    /// in either stored order, so a change to either kind's formula goes
    /// red here (a circle read with the ellipse formula at equal
    /// semi-axes rounds apart). A point's parameter on a span's branch is
    /// the parameter it was evaluated at, and the speed lies within its
    /// bounds.
    #[test]
    fn the_conic_readings_are_the_carriers_own() {
        let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
        let o = Point3::origin();
        for carrier in carriers() {
            let k = carrier.conic().unwrap();
            for t in [-2.5, -0.3, 0.0, 0.7, 2.0, 3.1] {
                let [p, d, d2] = written_out(&carrier, t).map(bits);
                assert_eq!(bits(k.point_at(t) - o), p, "{carrier:?} at {t}");
                assert_eq!(bits(carrier.eval(t) - o), p, "{carrier:?} at {t}");
                assert_eq!(bits(k.derivative_at(t)), d, "{carrier:?} at {t}");
                assert_eq!(bits(carrier.deriv(t)), d, "{carrier:?} at {t}");
                assert_eq!(bits(k.second_derivative_at(t)), d2, "{carrier:?} at {t}");
                assert_eq!(bits(carrier.deriv2(t)), d2, "{carrier:?} at {t}");
                let (jp, jd) = k.jet_at(t);
                assert_eq!((bits(jp - o), bits(jd)), (p, d), "{carrier:?} at {t}");
                let span = (t - 0.4, t + 0.9);
                let back = k.param_in(carrier.eval(t), span);
                assert!(
                    (back - t).abs() < 1e-14,
                    "{carrier:?}: {t} reads back as {back}"
                );
                let lo = k.speed_lo();
                assert!(
                    lo <= k.speed_at(t) && k.speed_at(t) <= k.speed_hi(),
                    "{carrier:?}"
                );
                assert!(lo > 0.0 && lo <= k.semi_axes().0.min(k.semi_axes().1));
            }
        }
    }

    /// **An enclosure across zero is representable, and the speed
    /// readers bound it**: `semi_u ∈ [−2, 1]`, `semi_v = 0.5` constructs
    /// (its sign is undecided, which a reader takes in band), the least
    /// speed is floored at zero, and the greatest reaches `2`, the
    /// magnitude the enclosure's negative end carries: read as the
    /// larger signed semi-axis it would be `1`, under the speed at
    /// `θ = π/2`.
    #[test]
    fn an_enclosure_across_zero_constructs_and_its_speeds_bound_it() {
        use geom_core::{Bounds, Interval};
        let f = super::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
            .map_scalar(Interval::from_f64);
        let e = super::Ellipse::new(
            f,
            geom_core::Size::fixture(Interval::from_bounds(-2.0, 1.0)),
            geom_core::Size::fixture(Interval::from_f64(0.5)),
        );
        let k: &dyn super::Conic<Interval> = &e;
        let (lo, hi) = (k.speed_lo(), k.speed_hi());
        assert!(lo.lo() >= 0.0 && lo.hi() >= 0.5, "speed_lo {lo:?}");
        assert!(hi.hi() >= 2.0, "speed_hi {hi:?} under |semi_u| = 2");
        let at = k.speed_at(Interval::from_f64(core::f64::consts::FRAC_PI_2));
        assert!(at.hi() >= 2.0 - 1e-12, "speed_at(π/2) {at:?}");
    }

    /// **A circle whose radius straddles zero has sound speeds**:
    /// `radius ∈ [−2, 1]` constructs, its least speed is floored at zero
    /// and its greatest, and its speed at any `θ`, reach `2`, the
    /// magnitude the enclosure's negative end carries. Read as the signed
    /// radius, the greatest would stop at `1`.
    #[test]
    fn a_circle_radius_across_zero_constructs_and_its_speeds_bound_it() {
        use geom_core::{Bounds, Interval};
        let f = super::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
            .map_scalar(Interval::from_f64);
        let c = super::Circle::new(
            f,
            geom_core::Size::fixture(Interval::from_bounds(-2.0, 1.0)),
        );
        let k: &dyn super::Conic<Interval> = &c;
        let (lo, hi) = (k.speed_lo(), k.speed_hi());
        assert!(lo.lo() >= 0.0 && lo.hi() >= 1.0, "speed_lo {lo:?}");
        assert!(hi.hi() >= 2.0, "speed_hi {hi:?} under |radius| = 2");
        let at = k.speed_at(Interval::from_f64(0.3));
        assert!(at.lo() >= 0.0 && at.hi() >= 2.0, "speed_at {at:?}");
    }

    /// A poison turn picks no size: the hull of two sizes under a
    /// poison turn is poison, which the mint refuses rather than store.
    #[test]
    #[should_panic(expected = "Ellipse::quarter_turned_where: the turn NaN picks no size")]
    fn a_poison_seam_turn_panics_at_construction() {
        let f = super::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let _ = super::Ellipse::new(
            f,
            geom_core::Size::fixture(0.9),
            geom_core::Size::fixture(0.4),
        )
        .seamed_near(f64::NAN);
    }

    /// A tilted circle about a centre off the origin, for the maps' rows.
    fn tilted_circle() -> super::Circle<f64> {
        let (c, n) = (Point3::new(0.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0) / 3.0);
        let u = Vec3::new(1.0, -2.0, 2.0) / 3.0;
        super::Circle::new(super::Frame::new(c, n, u), geom_core::Size::fixture(0.7))
    }

    /// A vector's bits.
    fn bits(v: Vec3<f64>) -> [u64; 3] {
        [v.x, v.y, v.z].map(f64::to_bits)
    }

    /// A circle's stored placement and radius, bit for bit.
    fn stored(k: super::Circle<f64>) -> ([u64; 3], [u64; 3], [u64; 3], u64) {
        let f = k.frame();
        (
            bits(f.origin() - Point3::origin()),
            bits(f.axis()),
            bits(f.u_ref()),
            k.radius().to_bits(),
        )
    }

    /// **The maps keep the stored placement to the bit**: the concentric
    /// circle is the original's centre, axis and seam with the radius
    /// handed; the translation moves the centre by `by` and nothing else;
    /// the homothety's centre is `about + (centre − about)·k` formed once,
    /// its axis and seam the original's and its radius the one handed.
    /// Red on any rounding of a direction or a centre moved by a bit.
    #[test]
    fn the_circle_maps_keep_the_stored_placement_to_the_bit() {
        let k = tilted_circle();
        let (o, n, u, _) = stored(k);
        let r = geom_core::Size::fixture(1.9);
        assert_eq!(
            stored(k.concentric(r)),
            (o, n, u, 1.9f64.to_bits()),
            "concentric: the placement as stored"
        );
        let by = Vec3::new(0.125, -3.0, 1e-9);
        let moved = k.frame().origin() + by;
        assert_eq!(
            stored(k.translated(by)),
            (bits(moved - Point3::origin()), n, u, 0.7f64.to_bits()),
            "translated: the centre moved by `by` alone"
        );
        let about = Point3::new(-3.0, 0.25, 1.5);
        let image = k.homothety(about, 2.5, r);
        let centre = about + (k.frame().origin() - about) * 2.5;
        assert_eq!(
            stored(image),
            (bits(centre - Point3::origin()), n, u, 1.9f64.to_bits()),
            "homothety: the centre carried, the directions kept"
        );
    }

    /// **A circle started toward a point starts at its foot on it**: its
    /// parameter zero is the circle's point toward `p`, off the plane and
    /// off the radius both, with centre, axis and radius kept to the bit
    /// and every point on the original circle. `p` far up the axis with a
    /// small offset is where the projection onto the plane carries the
    /// answer: unprojected, the seam is read off a vector nearly along the
    /// axis and lands a micron off. Red if the seam turns away from `p`,
    /// the projection goes, or the turn tilts the plane.
    #[test]
    fn a_circle_started_toward_a_point_starts_at_its_foot() {
        use super::Conic;
        let k = tilted_circle();
        let (u, v, n) = (k.u_ref(), k.v_ref(), k.axis());
        let centre = k.frame().origin();
        let toward = u * (-0.6) + v * 0.8;
        for (p, what) in [
            (centre + toward * 3.1 + n * 0.4, "beside the circle"),
            (centre + toward * 1e-3 + n * 1e6, "far up the axis"),
        ] {
            let started = k.started_toward(p).unwrap();
            assert!(
                (started.point_at(0.0) - (centre + toward * 0.7)).norm() < 1e-13,
                "{what}: zero stands toward p"
            );
            let (o0, n0, _, r0) = stored(k);
            let (o1, n1, _, r1) = stored(started);
            assert_eq!(
                (o1, n1, r1),
                (o0, n0, r0),
                "{what}: centre, axis, radius kept"
            );
            for i in 0..12 {
                let w = started.point_at(f64::from(i) * 0.53) - centre;
                assert!(w.dot(n).abs() < 1e-14, "{what}: a point is on the plane");
                assert!(
                    (w.norm() - 0.7).abs() < 1e-14,
                    "{what}: a point is at the radius"
                );
            }
        }
    }

    /// **A point on the axis has no azimuth and refuses**, typed, where it
    /// would otherwise mint a frame of poison: the reviewer's circle about
    /// z at `(0.5, −1, 2)` and `p` three up its axis.
    #[test]
    fn a_circle_started_toward_a_point_on_its_axis_refuses() {
        let k = super::Circle::new(
            super::Frame::new(Point3::new(0.5, -1.0, 2.0), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(0.7),
        );
        assert!(
            matches!(
                k.started_toward(Point3::new(0.5, -1.0, 5.0)),
                Err(geom_core::SizeRefusal::Zero { .. })
            ),
            "a point on the axis has no azimuth"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp)]
mod door_rows;
