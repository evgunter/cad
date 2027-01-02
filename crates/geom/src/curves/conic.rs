//! **The conics: a circle and an ellipse carrier, and what they share.**
//!
//! [`Curve3::Circle`] and [`Curve3::Ellipse`] are two kinds: a circle is
//! not degraded into an ellipse with equal semi-axes, and an ellipse is
//! not a circle with a stretch. What the two share is named once and
//! held by each:
//!
//! - **The placement**, [`Frame`]: `axis` the unit plane normal and
//!   `u_ref` a unit principal direction, read at the conic's centre
//!   ([`Conic::frame`]). On a circle and on an ellipse held at its centre
//!   `u_ref` is the seam, `θ = 0` on it; on an ellipse held on its arc the
//!   parameter's zero is the anchor ("Where a conic is held"). A reading of the placement alone (a point's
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
//! - **Held on its arc** ([`Ellipse::anchored_at`]): the placement
//!   stands at the **anchor**, a point of the ellipse, with its `u_ref` a
//!   principal direction and the pair `(cos θ₀, sin θ₀)` of the anchor's
//!   eccentric anomaly from it beside it. The parameter `t` is zero at
//!   the anchor, the eccentric anomaly `θ₀ + t`, and a point is summed
//!   from the anchor,
//!   `anchor + u_ref·a·(cos(θ₀ + t) − cos θ₀) + v_ref·b·(sin(θ₀ + t) − sin θ₀)`,
//!   each offset read as a sum of terms in `sin t` and `2·sin²(t/2)`
//!   ([`offsets`]), with no cancellation at any phase. The centre is
//!   `anchor − u_ref·(a·cos θ₀) − v_ref·(b·sin θ₀)` ([`Conic::center`],
//!   [`Conic::frame`]), derived on each read and so rounded at the
//!   semi-axes' scale; a reader that wants a centre as a datum reads
//!   that, and nothing stores it. The frame at the centre is a principal
//!   frame and not the parameter's: its `u_ref` lies at the parameter
//!   `−θ₀`.
//!
//! An ellipse is minted on its arc at a point of the arc it serves:
//! `plane_cone_section` at its vertex nearer the apex, `θ₀ = 0`;
//! `plane_cylinder_section` where its arc meets the consumed region,
//! wherever on the turn that lies. A point near the anchor holds to the
//! rounding of its own coordinates however long the semi-axes, and the
//! parameter there to the arc's scale, because it is zero at the anchor:
//! a section whose centre lies a megametre off the arc it serves is
//! stored, and parameterized, at the arc.
//!
//! **A re-seam never moves the anchor or the parameter's zero.** An
//! ellipse held on its arc is returned by a re-seam
//! ([`Ellipse::seamed_near`]) as it is, and turning its principal frame
//! ([`Ellipse::quarter_turned_where`], [`Ellipse::restatements`])
//! permutes `u_ref`, the semi-axes and the pair exactly and keeps its
//! point at each parameter. The derived centre is read from the same
//! anchor at every turn, but not to the same bits: a conic's `v` is read
//! as `axis × u_ref`, so the centre read through a frame a quarter turn on
//! moves by a few roundings of the semi-axis; across a half turn, which
//! only negates, it does not move.
//!
//! The placement is private to this module, and nothing outside it asks
//! which point a conic holds. Where a conic is, against a foreign point
//! or along a direction, is read through it from the point it stores:
//! a point's height over its plane ([`Conic::height_of`]), its level and
//! direction ([`Conic::level_at`], [`Conic::azimuth`],
//! [`Conic::unit_in_plane`]), and the conic's height along a direction
//! as a first harmonic about that point, posed per placement inside one
//! opaque value that answers at a parameter, over a window, at its
//! extremes and at its roots ([`Conic::height_along`], [`ConicPoly`]). Its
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
//! witness [`Conic::axis_unit`]; the principal directions,
//! [`Conic::plane_basis`], which state no parameter) are stored and
//! derive nothing; the parameter is paired with directions only by the
//! conic's own readings ([`Conic::semi_diameters`],
//! [`Conic::major_frame`]).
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
//!   [`Conic::height_of`] and [`Conic::along`] take the frame as square,
//!   so they read that plane and not the stated curve's departure from it
//!   (`work/onecopy/a-conics-harmonic-takes-its-stored-seam-as-square-to-its-axis.md`);
//!   a [`ConicPoly`] is read off the stated directions, so it is the
//!   stated curve's.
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
//!   others: a quarter turn's second direction rounds, and two arcs
//!   seamed a quarter apart would state two curves. On an ellipse held at its centre an arc's
//!   parameter then lies within a quarter turn of zero. Re-seaming one
//!   at the principal vertex nearest a part of it
//!   ([`Ellipse::seamed_near`]) puts the parameter there near zero, at
//!   the cost of that rounding. On one held on its arc the parameter's
//!   zero is the anchor, which its construction put on the arc it serves,
//!   and no re-seam moves it ("Where a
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

use geom_core::k_stats::{Pick, respell};
use geom_core::lift::{Lift, TryLift};
use geom_core::spline::SpanLocate;
use geom_core::{
    Decide, Margin, Point3, Real, Rounded, Size, SizeRefusal, StoredHarmonic, UnitVec3, Vec3,
};

use crate::azimuth::{self, Azimuth};
use crate::cover::{Cover, CoverSpan, EllipseGauge, ParamWindow, Pieced};
use crate::curves::boxes::ArcWindow;
use crate::curves::{Curve3, Line};
use crate::frame::Frame;

mod locus;
pub use locus::Statement;

geom_core::decisions! {
    /// The choices a conic's closed forms make between two formulas, each
    /// on a sign alone.
    pub enum ConicRead {
        /// Which side of its cut a harmonic's crest angle is read on.
        HarmonicCrest,
        /// Which of an anchored quadratic's two root formulas loses no
        /// digits: the sign of its linear coefficient.
        AnchoredRootSide,
        /// Which axis of an ellipse its seam is held on
        /// ([`Ellipse::seamed_across`]).
        SeamAxis,
        /// Which end of that axis.
        SeamEnd,
    }
}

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
        /// `u_ref`, a unit pair: `(1, 0)` at a vertex anchor, any phase on
        /// one minted at a general point ([`Ellipse::anchored_at`]). A
        /// quarter or half turn of the principal frame turns `u_ref` and
        /// this pair by one exact permutation and leaves the anchor and
        /// the parameter where they are.
        phase: (T, T),
    },
}

/// **The one turn by a placement's stored anomaly `θ₀`**: the identity
/// about a centre; about an anchor, the rotation by `θ₀` whose
/// `(cos θ₀, sin θ₀)` the placement stores. Every reading that relates
/// the principal frame to the parameter from the anchor turns through
/// it, so its sign convention is written here once:
///
/// - [`Self::back`], `R(−θ₀)`: a pair along the principal directions,
///   `(x, y)`, read along the anchor's conjugate pair,
///   `(x·cos θ₀ + y·sin θ₀, y·cos θ₀ − x·sin θ₀)`: the semi-diameters at
///   the parameter's zero, a harmonic's coefficients, a direction's
///   anomaly turned back to the parameter;
/// - [`Self::on`], `R(θ₀)`: a pair in the parameter read in the principal
///   anomaly, `(x·cos θ₀ − y·sin θ₀, x·sin θ₀ + y·cos θ₀)`, the angle sum
///   `(cos, sin)` of `θ₀ + t` from `t`'s.
///
/// In running arithmetic ([`Self::back_rounded`], [`Self::on_rounded`])
/// a product with the phase, and a sum with an exact zero, is charged
/// its rounding only where it has one: at a vertex phase, `(±1, 0)` or
/// `(0, ±1)`, the turn is an exact permutation and its bound is its
/// inputs'.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Turn<T: Real> {
    /// `(cos θ₀, sin θ₀)`; `None` about a centre.
    phase: Option<(T, T)>,
}

impl<T: Real> Turn<T> {
    /// The turn of the placement `held`.
    const fn of(held: Held<T>) -> Self {
        match held {
            Held::Centre => Self { phase: None },
            Held::Arc { phase } => Self { phase: Some(phase) },
        }
    }

    /// `R(−θ₀)`: the principal pair `(x, y)` along the anchor's
    /// conjugate pair.
    pub(crate) fn back<X>(self, (x, y): (X, X)) -> (X, X)
    where
        X: Copy
            + core::ops::Add<Output = X>
            + core::ops::Sub<Output = X>
            + core::ops::Mul<T, Output = X>,
    {
        match self.phase {
            None => (x, y),
            Some((c0, s0)) => (x * c0 + y * s0, y * c0 - x * s0),
        }
    }

    /// `R(θ₀)`: a pair in the parameter read in the principal anomaly.
    pub(crate) fn on<X>(self, (x, y): (X, X)) -> (X, X)
    where
        X: Copy
            + core::ops::Add<Output = X>
            + core::ops::Sub<Output = X>
            + core::ops::Mul<T, Output = X>,
    {
        match self.phase {
            None => (x, y),
            Some((c0, s0)) => (x * c0 - y * s0, x * s0 + y * c0),
        }
    }

    /// Magnitudes `(m_x, m_y)` turned as [`Self::back`] and [`Self::on`]
    /// turn their pair: each the sum of what it is formed from.
    pub(crate) fn magnitudes(self, (mx, my): (T, T)) -> (T, T) {
        match self.phase {
            None => (mx, my),
            Some((c0, s0)) => (mx * c0.abs() + my * s0.abs(), my * c0.abs() + mx * s0.abs()),
        }
    }

    /// `≤ 0` exactly where the phase is a vertex's, `(±1, 0)` or
    /// `(0, ±1)`, so every product with it and every sum with the zero
    /// product is exact.
    fn off_vertex(c0: T, s0: T) -> T {
        let one = T::one();
        (s0.abs() + (c0.abs() - one).abs()).min(c0.abs() + (s0.abs() - one).abs())
    }

    /// `x·k + y·l` in running arithmetic, charged as [`Self`]'s rule says.
    fn combine(x: Rounded<T>, k: T, y: Rounded<T>, l: T, exact_at: T) -> Rounded<T> {
        // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
        let charged = x * Rounded::exact(k) + y * Rounded::exact(l);
        let carried = x.error * k.abs() + y.error * l.abs();
        // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
        Rounded {
            value: charged.value,
            error: exact_at.select_le_zero(carried, charged.error),
        }
    }

    /// [`Self::back`] in running arithmetic, the stored phase exact.
    pub(crate) fn back_rounded(self, (x, y): (Rounded<T>, Rounded<T>)) -> (Rounded<T>, Rounded<T>) {
        match self.phase {
            None => (x, y),
            Some((c0, s0)) => {
                let at = Self::off_vertex(c0, s0);
                (
                    Self::combine(x, c0, y, s0, at),
                    Self::combine(y, c0, -x, s0, at),
                )
            }
        }
    }

    /// [`Self::on`] in running arithmetic, the stored phase exact.
    pub(crate) fn on_rounded(self, (x, y): (Rounded<T>, Rounded<T>)) -> (Rounded<T>, Rounded<T>) {
        match self.phase {
            None => (x, y),
            Some((c0, s0)) => {
                let at = Self::off_vertex(c0, s0);
                (
                    Self::combine(x, c0, -y, s0, at),
                    Self::combine(x, s0, y, c0, at),
                )
            }
        }
    }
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
    /// The principal direction read as the major one.
    pub major_dir: Vec3<T>,
    /// The carrier parameter at `center + major_dir·major`: on an
    /// ellipse held at its centre `0`, or `π/2` where `major_dir` is a
    /// quarter turn from its seam; on one held on its arc, that vertex's
    /// angle from the anchor.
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

    /// **A unit basis of the conic's plane along its principal
    /// directions**, `(û, axis × û)` as stored, the second crossed on each
    /// read as [`Frame::v_ref`] is. It states no parameter: on a circle and
    /// on an ellipse held at its centre the parameter's zero lies along
    /// `û`, and on an ellipse held on its arc at its anchor, wherever on
    /// the turn that is. A reader that pairs a direction with the
    /// parameter reads [`Self::semi_diameters`], [`Self::major_frame`] or
    /// the conic's own evaluators.
    fn plane_basis(&self) -> (Vec3<T>, Vec3<T>);

    /// [`Self::plane_basis`]'s first direction as the unit direction it is
    /// stored as ([`Frame::u_ref_unit`]), for a reader that hands the
    /// direction on as a witness.
    fn principal_unit(&self) -> UnitVec3<T>;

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

    /// **[`Self::same_content_by`] with the stored frame's `v` beside**:
    /// every number the conic stores, for a compare that is to tell two
    /// conics apart wherever a reading of them could differ.
    fn same_numbers_by(&self, other: &dyn Conic<T>, same: &dyn Fn(T, T) -> bool) -> bool {
        self.statement().same_numbers_by(&other.statement(), same)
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
    /// [`Self::height_along`]'s [`ConicPoly::extent`]. `n` need not be unit.
    fn extent_along(&self, window: &ArcWindow<T>, origin: Point3<T>, n: Vec3<T>) -> (T, T) {
        self.height_along(origin, n).extent(window)
    }

    /// **The conic's height along `n` from `o`**, `(P(θ) − o)·n`, a first
    /// harmonic in `θ` stated from the point the conic stores ([`ConicPoly`]).
    /// `n` need not be unit. Its parts are [`Self::along`]'s, read with the
    /// frame taken as square ("A unit frame, by its type").
    fn height_along(&self, o: Point3<T>, n: Vec3<T>) -> ConicPoly<T> {
        self.position().height(o, n)
    }

    /// **Where the conic is**: its opaque [`Position`] about the point it
    /// stores, from which a reader builds the [`ConicPoly`] it asks.
    fn position(&self) -> Position<T>;

    /// **The cover of the arc over `span`**, the whole conic's or a
    /// window's, stated from the point
    /// the conic stores. This body is a conic held at its centre's
    /// ([`Cover::arc`] on its frame); a kind that can be held elsewhere
    /// states its own. `None` for a datum that is not a finite number.
    fn cover_over(&self, span: CoverSpan<T>) -> Option<Cover<T>> {
        Cover::arc(&self.frame(), self.semi_axes(), span)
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
        let (u, v) = self.plane_basis();
        (w.dot(u) / a, w.dot(v) / b)
    }

    /// **The conic's harmonic along `n`**: its semi-diameters'
    /// ([`Self::semi_diameters`]) components along `n`, so
    /// `(P(θ) − center)·n = first·cos θ + second·sin θ` in the parameter:
    /// `(a·(û·n), b·(v̂·n))` on a circle and on an ellipse held at its
    /// centre, turned by the anchor's anomaly on one held on its arc. `n`
    /// need not be unit: the pair is linear in it.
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
        self.position().along(n)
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

    /// **The conjugate semi-diameters at the parameter's zero and a
    /// quarter turn on**: the conic is `center + cos θ·first + sin θ·second`.
    /// On a circle and on an ellipse held at its centre they are the
    /// semi-axis vectors `semi_u·û` and `semi_v·(axis × û)` in stored order
    /// ([`Self::plane_basis`]); on an ellipse held on its arc at the
    /// anomaly `θ₀` they are those turned by it,
    /// `(U·cos θ₀ + V·sin θ₀, V·cos θ₀ − U·sin θ₀)`, which are not
    /// perpendicular off a vertex.
    fn semi_diameters(&self) -> (Vec3<T>, Vec3<T>) {
        let (a, b) = self.semi_axes();
        let (u, v) = self.plane_basis();
        (u * a, v * b)
    }

    /// **`(sin θ, cos θ)` of the eccentric anomaly from the principal
    /// direction `û` ([`Self::plane_basis`]) at the parameter `t`**: `t`'s
    /// own on a circle and on an ellipse held at its centre, and those of
    /// `θ₀ + t` on one held on its arc at the anomaly `θ₀`. For a reader
    /// that states the conic about its centre in its principal frame
    /// ([`Self::frame`], `centre + û·a·cos θ + v̂·b·sin θ`) and evaluates
    /// that statement at a parameter; it leaves with the frame.
    fn principal_anomaly(&self, t: T) -> (T, T) {
        t.sin_cos()
    }

    /// [`Self::principal_anomaly`] in running arithmetic: each sine and
    /// cosine charged an ulp, and on an ellipse held on its arc the angle
    /// sum's products and sums their rounding, the stored phase exact.
    fn running_principal_anomaly(&self, t: T) -> (Rounded<T>, Rounded<T>) {
        running_sin_cos(t)
    }

    /// **A harmonic of order `k` written in the principal anomaly,
    /// `c·cos kθ + s·sin kθ`, restated in the parameter**: the pair as
    /// given on a circle and on an ellipse held at its centre, and on one
    /// held on its arc at `θ₀`, `θ = θ₀ + t`, the pair turned by `kθ₀`
    /// (to the bit at a vertex anchor, `θ₀ = 0`). For a reader that forms
    /// a harmonic about the centre in the principal frame
    /// ([`Self::frame`]) and reads or solves it at parameters; it leaves
    /// with the frame.
    fn harmonic_in_parameter(&self, _k: u32, cs: (T, T)) -> (T, T) {
        cs
    }

    /// **The length of the terms a point over `(t0, t1)` is summed
    /// from, per unit of [`Self::speed_hi`]**: about a centre the
    /// semi-axes, `2`; about an anchor the offsets from it, each at most
    /// `|t|` of its semi-axis, so `2τ` (`τ` the window's larger end in
    /// magnitude), held to `4`, and beside them the anchor's own, which its
    /// construction forms at the smaller semi-axis's scale, `speed_lo /
    /// speed_hi`.
    fn summand_reach(&self, _window: (T, T)) -> T {
        T::from_f64(2.0)
    }

    /// **How much farther the point at [`Self::param_in`]'s read can stand
    /// from `p` than `miss`, `p`'s distance from it**: about a centre the
    /// read is radial and this reads nothing; about an anchor the foot
    /// step's second-order remainder, `miss²·a/(2b²)` (`a`, `b` the larger
    /// and smaller semi-axis), which passes the coordinates' own rounding
    /// on a needle (`a/b²` past about `1/(u·|p|)`).
    fn readback_residual(&self, _miss: T) -> T {
        T::zero()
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
    fn plane_basis(&self) -> (Vec3<T>, Vec3<T>) {
        (**self).plane_basis()
    }
    fn principal_unit(&self) -> UnitVec3<T> {
        (**self).principal_unit()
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
    fn cover_over(&self, span: CoverSpan<T>) -> Option<Cover<T>> {
        (**self).cover_over(span)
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
    fn height_along(&self, o: Point3<T>, n: Vec3<T>) -> ConicPoly<T> {
        (**self).height_along(o, n)
    }

    fn position(&self) -> Position<T> {
        (**self).position()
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
    fn semi_diameters(&self) -> (Vec3<T>, Vec3<T>) {
        (**self).semi_diameters()
    }
    fn principal_anomaly(&self, t: T) -> (T, T) {
        (**self).principal_anomaly(t)
    }
    fn summand_reach(&self, window: (T, T)) -> T {
        (**self).summand_reach(window)
    }
    fn readback_residual(&self, miss: T) -> T {
        (**self).readback_residual(miss)
    }
    fn running_principal_anomaly(&self, t: T) -> (Rounded<T>, Rounded<T>) {
        (**self).running_principal_anomaly(t)
    }
    fn harmonic_in_parameter(&self, k: u32, cs: (T, T)) -> (T, T) {
        (**self).harmonic_in_parameter(k, cs)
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
    // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
    let (n, u) = (exact_vec(f.axis()), exact_vec(f.u_ref()));
    // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
    (exact_point(f.origin()), u, cross(n, u))
}

/// A point's coordinates entered exactly into running arithmetic.
fn exact_point<T: Real>(p: Point3<T>) -> [Rounded<T>; 3] {
    // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
    geom_core::running::exact_vec(Vec3::new(p.x, p.y, p.z))
}

/// A frame in running arithmetic: origin, `u_ref`, `v_ref`.
type RunningFrame<T> = ([Rounded<T>; 3], [Rounded<T>; 3], [Rounded<T>; 3]);

/// **The two offsets an arc-held ellipse's point is summed from**, the
/// anchor at the anomaly `θ₀` whose `(cos, sin)` is `phase` and `t` the
/// parameter from it: `(cos(θ₀ + t) − cos θ₀, sin(θ₀ + t) − sin θ₀)`,
/// read as `(−(cos θ₀·2·sin²(t/2) + sin θ₀·sin t),
/// cos θ₀·sin t − sin θ₀·2·sin²(t/2))`. Each term is of the size of
/// `t` or its square, so beside the anchor, `|t|` under twice the
/// anomaly's distance from the nearest vertex, nothing cancels. The first
/// cancels where `cos(θ₀ + t) = cos θ₀`, at `t = −2θ₀`, the anchor's
/// mirror across the principal axis (and the second at `t = π − 2θ₀`):
/// there the point is summed from terms as long as the semi-axis, and
/// resolves at its scale, as about a centre. At `phase = (1, 0)` they
/// are `(−2·sin²(t/2), sin t)` to the bit.
fn offsets<T: Real>(t: T, (c0, s0): (T, T)) -> (T, T) {
    let (sh, _) = (t * T::from_f64(0.5)).sin_cos();
    let (s, _) = t.sin_cos();
    let d = T::from_f64(2.0) * sh.powi(2);
    let (k, l) = Turn::of(Held::Arc { phase: (c0, s0) }).back((d, s));
    (-k, l)
}

/// **A [`ConicPoly`]'s two functions about an anchor at the anomaly
/// `phase`, at the anomaly `θ`**: `(cos θ − cos θ₀, sin θ − sin θ₀)`, the
/// first read as `−(2·sin²(θ/2) − (1 − cos θ₀))`. The polynomial's
/// general-phase arms (its roots, crests and extents about an anchor)
/// read their variable as the anomaly; a conic's own position is always
/// written at `phase = (1, 0)` ([`Position`]), where this is [`offsets`]
/// to the bit and `θ` is the parameter from the anchor.
fn anomaly_offsets<T: Real>(theta: T, (c0, s0): (T, T)) -> (T, T) {
    let (sh, _) = (theta * T::from_f64(0.5)).sin_cos();
    let (s, _) = theta.sin_cos();
    (-(T::from_f64(2.0) * sh.powi(2) - (T::one() - c0)), s - s0)
}

/// [`anomaly_offsets`] in running arithmetic: each sine charged an ulp,
/// the square its rounding, the halving, the doubling and the negation
/// exact, and each difference with the stored phase its rounding where
/// it has one (none at `(1, 0)`, where both subtract an exact zero).
fn running_anomaly_offsets<T: Real>(theta: T, (c0, s0): (T, T)) -> (Rounded<T>, Rounded<T>) {
    let (sh, _) = (theta * T::from_f64(0.5)).sin_cos();
    let (s, _) = theta.sin_cos();
    let doubled = transcendental(sh).square().doubled();
    // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
    let gap = Rounded::exact(T::one()) - Rounded::exact(c0);
    let less = |x: Rounded<T>, k: Rounded<T>| {
        let charged = x - k;
        // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
        Rounded {
            value: charged.value,
            error: k.value.abs().select_le_zero(x.error, charged.error),
        }
    };
    // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
    (
        -less(doubled, gap),
        less(transcendental(s), Rounded::exact(s0)),
    )
}

/// **`(sin, cos)` of an arc-held ellipse's eccentric anomaly at the
/// parameter `t`**, `θ₀ + t` with `(cos θ₀, sin θ₀)` the unit pair
/// `phase`, by the angle sum: `t`'s own `(sin, cos)` to the bit at
/// `phase = (1, 0)`.
fn anomaly<T: Real>(t: T, phase: (T, T)) -> (T, T) {
    let (s, c) = t.sin_cos();
    let (c, s) = Turn::of(Held::Arc { phase }).on((c, s));
    (s, c)
}

/// **A sine or a cosine as computed, charged an ulp**: the one home of
/// that charge for every running reading of a conic's parameter.
pub fn transcendental<T: Real>(x: T) -> Rounded<T> {
    // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
    Rounded {
        // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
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
/// square, the two products with the stored phase and their sums their
/// rounding, the halving, the doubling and the negation exact.
fn running_offsets<T: Real>(t: T, (c0, s0): (T, T)) -> (Rounded<T>, Rounded<T>) {
    let (sh, _) = (t * T::from_f64(0.5)).sin_cos();
    let (s, _) = t.sin_cos();
    let d = transcendental(sh).square().doubled();
    let s = transcendental(s);
    let (k, l) = Turn::of(Held::Arc { phase: (c0, s0) }).back_rounded((d, s));
    (-k, l)
}

/// **The `(lo, hi)` of `p·(cos θ − cos θ₀) + q·(sin θ − sin θ₀)` over
/// `window`**, `(cos θ₀, sin θ₀)` the unit pair `phase`: an arc-held
/// conic's harmonic along a direction, less its anchor's height.
///
/// An end reads through [`anomaly_offsets`], as the polynomial does. A crest
/// stands `A − k` over the anchor and a trough `A + k` under it,
/// `A = √(p² + q²)` and `k = p·cos θ₀ + q·sin θ₀` ([`over_anchor`]).
fn offset_extent<T: Real>(window: &ArcWindow<T>, p: T, q: T, phase: (T, T)) -> (T, T) {
    let (t0, t1) = window.span();
    let end = |t: T| {
        let (ku, kv) = anomaly_offsets(t, phase);
        p * ku + q * kv
    };
    let (r0, r1) = (end(t0), end(t1));
    let (trough, crest) = offset_crests(p, q, phase);
    let hi = window.at_crest(p, q, crest, r0.max(r1));
    let lo = window.at_crest(-p, -q, trough, r0.min(r1));
    (r0.min(r1).min(lo), r0.max(r1).max(hi))
}

/// **The trough and the crest of `p·(cos θ − cos θ₀) + q·(sin θ − sin θ₀)`
/// over the whole turn**, `−(A + k)` and `A − k`, each through
/// [`over_anchor`]: [`offset_extent`]'s and [`ConicPoly::extremes`]'.
fn offset_crests<T: Real>(p: T, q: T, (c0, s0): (T, T)) -> (T, T) {
    let amp = (p.powi(2) + q.powi(2)).sqrt();
    let (k, back) = Turn::of(Held::Arc { phase: (c0, s0) }).back((p, q));
    let cross = -back;
    (-over_anchor(amp, -k, cross), over_anchor(amp, k, cross))
}

/// **[`ConicPoly::roots`] about the centre**: `c₀ + p·cos θ + q·sin θ`,
/// `c₀` already less the level, about the crest's angle ([`crest_roots`]).
fn centred_roots<T: Decide>(c0: T, p: T, q: T) -> [T; 2] {
    let swing = (p.powi(2) + q.powi(2)).sqrt();
    let (lo, hi) = (c0 - swing, c0 + swing);
    let two = swing + swing;
    let at_hi = Azimuth::of(q, p).principal_as(ConicRead::HarmonicCrest, geom_core::Band::least());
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

/// **[`ConicPoly::roots`] about an anchor at the anomaly `phase`**:
/// `h + p·(cos θ − cos θ₀) + q·(sin θ − sin θ₀)`, `h` the anchor's
/// height less the level. In `φ = θ − θ₀` it is
/// `h + P·(cos φ − 1) + Q·sin φ`, and with `t = tan(φ/2)`
/// `(h − 2P)·t² + 2Q·t + h = 0`; its roots are read as `w/(h − 2P)` and
/// `h/w`, `w = −(Q + sign(Q)·√(Q² − (h − 2P)·h))`, each turned to
/// `φ = 2·atan2(num, den)` without a division. `Q`'s sign is a choice
/// of conditioning, not a reading (`ConicRead::AnchoredRootSide`, why in
/// ledger row F49); undecided, the side `Q ≤ 0` takes is taken. Where the
/// discriminant is not positive the harmonic does not cross zero (or
/// touches it), and both are the extreme nearer it, read from the
/// extremes' own values.
fn anchored_roots<T: Decide>(h: T, p: T, q: T, (c0, s0): (T, T)) -> [T; 2] {
    let two = T::from_f64(2.0);
    let (big_p, big_q) = Turn::of(Held::Arc { phase: (c0, s0) }).back((p, q));
    let a2 = h - two * big_p;
    let disc = big_q.powi(2) - a2 * h;
    let root = disc.max(T::zero()).sqrt();
    let w = match respell(ConicRead::AnchoredRootSide, Margin::of(big_q), "F49") {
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
/// `2(c₀·du + s₀·dv) + (du² + dv²)`, with no cancellation beside the
/// anchor. The curve the stored numbers state is the unit coordinates'
/// circle through the anchor, of radius `|(c₀, s₀)|`, which is one only
/// to the pair's rounding, so its level is `X² + Y² − (c₀² + s₀²)` and no
/// term of the pair's norm defect enters it (at a general phase that
/// defect is a rounding of one, `u·b` of level).
fn anchored_level<T: Real>((du, dv): (T, T), (c0, s0): (T, T), (a, b): (T, T)) -> (T, (T, T)) {
    let two = T::from_f64(2.0);
    let (u, v) = (c0 + du, s0 + dv);
    (
        two * (c0 * du + s0 * dv) + (du.powi(2) + dv.powi(2)),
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
#[must_use]
pub fn over_anchor<T: Real>(amp: T, k: T, cross: T) -> T {
    let ratio = cross.powi(2) / (amp + k).max(T::from_f64(f64::MIN_POSITIVE));
    k.select_le_zero(amp - k, ratio).min(amp + k.abs())
}

impl<T: Real> Circle<T> {
    /// **The extent this circle stores** ([`crate::StoredExtent`]): its
    /// centre, with its radius.
    #[must_use]
    pub fn stored_extent(&self) -> crate::StoredExtent<T> {
        crate::StoredExtent::one(
            crate::StoredPoint::Centre,
            self.at.origin(),
            self.radius.get(),
        )
    }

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

    /// **A test's fixture circle built at `U`** ([`Self::walk_by`]): test
    /// builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(
        &self,
        frame: impl FnOnce(&Frame<T>) -> Frame<U>,
        lift: &impl Lift<T, U>,
    ) -> Circle<U> {
        self.walk_by(frame, lift)
    }

    /// **This circle at another scalar** (its curve's walk): its placement as `frame`
    /// carries it, its radius through the sealed `lift`, a size there.
    pub(crate) fn walk_by<U: Real>(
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
    /// image for its radius** ([`TryLift`]) and `frame` one for its
    /// placement: `None` where either has none.
    pub(crate) fn try_walk_by<U: Real>(
        &self,
        frame: impl FnOnce(&Frame<T>) -> Option<Frame<U>>,
        lift: &impl TryLift<T, U>,
    ) -> Option<Circle<U>> {
        Some(Circle {
            radius: self.radius.try_lifted(lift)?,
            at: frame(&self.at)?,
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

    /// The unit seam, `θ = 0` along it.
    #[must_use]
    pub fn u_ref(&self) -> Vec3<T> {
        self.at.u_ref()
    }

    /// `axis × u_ref`.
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

    fn position(&self) -> Position<T> {
        Position::new(
            self.at.origin(),
            (self.at.u_ref(), self.at.v_ref(), self.at.axis()),
            self.semi_axes(),
            Held::Centre,
        )
    }

    fn statement(&self) -> Statement<T> {
        Statement {
            at: self.at,
            phase: None,
            semi: (self.radius, self.radius),
            circle: true,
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

    fn plane_basis(&self) -> (Vec3<T>, Vec3<T>) {
        (self.at.u_ref(), self.at.v_ref())
    }

    fn principal_unit(&self) -> UnitVec3<T> {
        self.at.u_ref_unit()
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
        // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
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

/// How far short of its pole [`Ellipse::distance_below`] holds its
/// multiplier, as a share of the least semi-axis squared: `2⁻²⁰`.
const FOOT_GAP: f64 = 1.0 / 1_048_576.0;

/// The Newton steps [`Ellipse::distance_below`] takes: they read 0.98 of the
/// distance or more at random points at aspects to `10⁸`, and four 0.89.
// work-bound: unspendable — every step runs, and how near the bound comes turns on how many
const FOOT_STEPS: u32 = 8;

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
    #[must_use]
    pub fn gauge_at(&self, theta: T) -> EllipseGauge<T> {
        EllipseGauge::through(
            self.point_at(theta),
            self.basis(theta).0,
            self.at.u_ref() * self.semi_u.get(),
            self.at.v_ref() * self.semi_v.get(),
        )
    }

    /// **How far `p` stands from the ellipse, from below**: the greater of
    /// its gauge ([`Self::gauge_at`]) and a bound that is the distance
    /// itself at the right multiplier.
    ///
    /// With `(u, v)` the unit coordinates of `p`'s foot
    /// ([`Conic::unit_in_plane`]), `h` its height, `m = min(a, b)²`,
    /// `r = τ·m/a²` and `s = τ·m/b²`, every `τ > −1` has
    ///
    /// `|p − q|² ≥ h² + m·τ·G`, `G = u²/(1 + r) + v²/(1 + s) − 1`
    ///
    /// for every point `q` of the ellipse: the right side is `h²` plus the
    /// least over the whole plane of `|foot − q|² + m·τ·F(q)`, a convex
    /// quadratic in `q` for such a `τ`, and `F`, the ellipse's level
    /// ([`Conic::level_at`]), is zero on it. So no choice of `τ` reads past
    /// the distance, and the greatest of the bounds at a few is taken.
    ///
    /// The best `τ` makes the bound the distance: the root of
    /// `(u/(1 + r))² + (v/(1 + s))² = 1`, or `−1` where that has none (a
    /// point of the long axis past the tip's centre of curvature). It is
    /// approached from below by [`FOOT_STEPS`] Newton steps, from the
    /// greatest of: `−1`, held a [`FOOT_GAP`] short; the `τ` at which one
    /// term alone is 1; and, inside the ellipse, the `τ` at which one term
    /// is what the other leaves of 1 at `τ = 0`, which is next to the root
    /// in a long ellipse, whose long term hardly moves with `τ`.
    ///
    /// **`G` is read so that it keeps its digits at every distance.** As
    /// written it cancels beside the ellipse; as the level less
    /// `r·u²/(1 + r) + s·v²/(1 + s)`, far from it, by the square of the
    /// distance. With `u = c + δ`, `c` the anchor's coordinate (about a
    /// centre `c` is 0 and the `−1` stays), and `l = δ·(2c + δ)`, which is
    /// `u² − c²`, `u`'s share of `G` is `(l − c²·r)/(1 + r)` and is
    /// `l − u²·r/(1 + r)`. It is the first where `r` and `l` are over zero
    /// and the second elsewhere, in one reading that decides neither:
    ///
    /// `l⁺/(1 + r⁺) + l⁻ − min(u², c²)·r⁺/(1 + r⁺) − u²·r⁻/(1 + r⁻)`,
    ///
    /// `⁺` and `⁻` a number's parts over and under zero. No term taken
    /// away passes `c²` in size, and the pole's `1/(1 + r)` multiplies
    /// nothing but `u²`. At `f64` it is computed as if exact.
    ///
    /// At a box scalar every step is enclosed, and the low end is under
    /// the distance of every point and every ellipse in the boxes. `m/a²`
    /// and `m/b²` are read no greater than 1, so `r` and `s` are over `−1`
    /// at semi-axes of any width, and no division is undecided.
    #[must_use]
    pub fn distance_below(&self, p: Point3<T>) -> T {
        let (zero, one, two) = (T::zero(), T::one(), T::from_f64(2.0));
        let tiny = T::from_f64(f64::MIN_POSITIVE);
        let (a, b) = self.semi_axes();
        let m = a.min(b).powi(2);
        let (du, dv) = self.unit_of(p - self.at.origin());
        let ((cu, cv), left) = match self.held {
            Held::Centre => ((zero, zero), -one),
            Held::Arc { phase } => (phase, zero),
        };
        // Each axis: `c²`, `δ`, `2c + δ`, `c + δ`, and `m` over its square.
        let axes = [(cu, du, b / a), (cv, dv, a / b)]
            .map(|(c, d, over)| (c.powi(2), d, two * c + d, c + d, over.powi(2).min(one)));
        let [(.., u, ku), (.., v, kv)] = axes;
        let (u, v) = (u.abs(), v.abs());
        // What each term leaves of 1 at `τ = 0`.
        let [by_u, by_v] = axes.map(|(cc, d, wide, ..)| (one - cc - d * wide).max(tiny).sqrt());
        let start = T::from_f64(FOOT_GAP - 1.0)
            .max((u - one) / ku)
            .max((v - one) / kv)
            .max(((u / by_v - one) / ku).min(zero))
            .max(((v / by_u - one) / kv).min(zero));
        // Past this the two terms' sum is under 1.
        let most = (u + v) / ku.min(kv);
        let (mut best, mut t) = (zero, start);
        for _ in 0..=FOOT_STEPS {
            let (over, under) = (t.max(zero), t.min(zero));
            // `G`; the two terms' sum, less 1 and whole; and the sum's
            // rate in `−2τ`.
            let (mut g, mut excess, mut sum, mut slope) = (left, left, zero, zero);
            for (cc, d, wide, x, k) in axes {
                let (up, down) = (k * over, k * under);
                let (wu, wd) = (one / (one + up), one / (one + down));
                let (near, held) = (d * wu, x * wd);
                // `l⁻`: `l` is `u² − c²`, so never under `−c²`.
                let short = (d * wide).min(zero).max(-cc);
                let taken = x.powi(2).min(cc) * up * wu;
                g = g + ((near * wide).max(zero) + short - taken) - x * down * held;
                excess = excess + ((near * (wide * wu)).max(zero) + short - taken * (one + wu))
                    - held * (down * (two + down)) * held;
                let term = (held * wu).powi(2);
                sum = sum + term;
                slope = slope + term * k * wu * wd;
            }
            best = best.max(m * t * g);
            t = (t + sum * excess / ((sum.sqrt() + one) * slope.max(tiny)))
                .max(start)
                .min(most);
        }
        let foot = (self.height_of(p).powi(2) + best).sqrt();
        foot.max(self.gauge_at(zero).distance_below(p))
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
        Self::anchored_at(at, (semi_u, semi_v), (T::one(), T::zero()))
    }

    /// **The ellipse held on its arc at a general point** ([module
    /// docs](self), "Where a conic is held"): the frame's origin the
    /// anchor, its axis the plane's normal and its `u_ref` a principal
    /// direction, `semi_u` along it and `semi_v` across, and `phase` the
    /// `(cos θ₀, sin θ₀)` of the anchor's eccentric anomaly from `u_ref`, a
    /// unit pair. The parameter is zero at the anchor. Unchecked;
    /// [`Curve3::ellipse_anchored_at`] mints the frame it hands here.
    #[must_use]
    pub fn anchored_at(at: Frame<T>, (semi_u, semi_v): (Size<T>, Size<T>), phase: (T, T)) -> Self {
        Self {
            at,
            held: Held::Arc { phase },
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
    /// numbers reach exactly**: itself; its principal frame a half turn on
    /// (`u_ref` and an anchor's phase negated: `θ ↦ θ + π` held at its
    /// centre, and the same parameter held on its arc, whose zero is the
    /// anchor's); run back ([`Self::reversed`], `θ ↦ −θ`); and both
    /// (`θ ↦ π − θ` at a centre, `θ ↦ −θ` on the arc). Each
    /// negates stored numbers and rounds nothing, and the position
    /// ([`Conic::point_at`]) of each is the others' at the parameter
    /// named, as an identity in the stored numbers: `v_ref` is
    /// `axis × u_ref`, which negates with either factor, and an anchor's
    /// offsets ([`offsets`]) negate with the phase components.
    ///
    /// A quarter turn is not among them. It would state `u_ref` as the
    /// old `v_ref` and need `axis × (axis × u_ref)` to be `−u_ref`,
    /// which holds of stored axes only where they are rigid to the bit;
    /// [`Self::quarter_turned_where`] permutes the stored axes exactly,
    /// but its `v_ref` is that product, rounded, so its ellipse is another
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

    /// **A test's fixture ellipse built at `U`** ([`Self::walk_by`]): test
    /// builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(
        &self,
        frame: impl FnOnce(&Frame<T>) -> Frame<U>,
        lift: &impl Lift<T, U>,
    ) -> Ellipse<U> {
        self.walk_by(frame, lift)
    }

    /// **This ellipse at another scalar** (its curve's walk): its placement as `frame`
    /// carries it, its semi-axes and an anchor's phase through the
    /// sealed `lift`, the semi-axes sizes there.
    pub(crate) fn walk_by<U: Real>(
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

    /// **This ellipse at `f64`, on the middle of each of its numbers**, its
    /// placement as `frame` makes it there ([`crate::cover::Cover::middle`]).
    /// `None` where `frame` has none or a number has no middle.
    pub(crate) fn middle_by(
        &self,
        frame: impl FnOnce(&Frame<T>) -> Option<Frame<f64>>,
    ) -> Option<Ellipse<f64>>
    where
        T: geom_core::SpanLocate,
    {
        let (a, b) = self.semi_axes();
        a.middle().zip(b.middle())?;
        let at = frame(&self.at)?;
        Some(self.walk_by(|_| at, &geom_core::lift::Middles::new()))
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

    /// The principal frame at the centre ([`Conic::frame`]).
    #[must_use]
    pub fn frame(&self) -> Frame<T> {
        Conic::frame(self)
    }

    /// **The extent this ellipse stores** ([`crate::StoredExtent`]): held
    /// at its centre, the centre with its larger semi-axis; held on its
    /// arc, its anchor alone, its semi-axes read about the anchor.
    #[must_use]
    pub fn stored_extent(&self) -> crate::StoredExtent<T> {
        use crate::StoredPoint::{Anchor, Centre};
        match self.held {
            Held::Centre => crate::StoredExtent::one(
                Centre,
                self.at.origin(),
                self.semi_u.get().max(self.semi_v.get()),
            ),
            Held::Arc { .. } => crate::StoredExtent::one(Anchor, self.at.origin(), T::zero()),
        }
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

    /// The unit principal directions, stating no parameter
    /// ([`Conic::plane_basis`]).
    #[must_use]
    pub fn plane_basis(&self) -> (Vec3<T>, Vec3<T>) {
        (self.at.u_ref(), self.at.v_ref())
    }

    /// **This ellipse at another scalar, where the sealed `lift` has an
    /// image for its semi-axes and an anchor's phase** ([`TryLift`]) and
    /// `frame` one for its placement: `None` where either has none.
    pub(crate) fn try_walk_by<U: Real>(
        &self,
        frame: impl FnOnce(&Frame<T>) -> Option<Frame<U>>,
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
            at: frame(&self.at)?,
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

    /// **This ellipse with its larger semi-axis first**: its principal
    /// frame a quarter turn on where the second is the larger, as
    /// [`Conic::major_frame`] reads it, and as it is otherwise. Its point
    /// at each parameter is this ellipse's on an ellipse held on its arc,
    /// and at the parameter a quarter turn on where it turned on one held
    /// at its centre ([`Self::quarter_turned_where`]).
    #[must_use]
    pub fn major_first(&self) -> Self {
        self.quarter_turned_where(self.semi_v.get() - self.semi_u.get())
    }

    /// The frame as stored where `turn ≤ 0`, else
    /// [quarter-turned](Self::quarter_turned_where), at its phase.
    fn frame_turned_where(&self, turn: T) -> MajorFrame<T> {
        let e = self.quarter_turned_where(turn);
        MajorFrame {
            major: e.semi_u.get(),
            minor: e.semi_v.get(),
            major_dir: e.at.u_ref(),
            phase: match e.held {
                Held::Centre => turn.select_le_zero(T::zero(), T::pi() * T::from_f64(0.5)),
                // The vertex at anomaly zero lies `−θ₀` from the anchor.
                Held::Arc { phase: (c0, s0) } => azimuth::of_unit_pair(c0, T::zero() - s0),
            },
        }
    }

    /// **The same ellipse with its principal frame a quarter turn on where
    /// `turn > 0`**, as stored where `turn ≤ 0`, read without a branch.
    /// Held at its centre the seam turns with it: `θ = s + π/2` reads
    /// `center + v·(semi_v·cos s) − u_ref·(semi_u·sin s)` with
    /// `v = axis × u_ref`: the seam turns to the frame's own second axis
    /// and the semi-axes swap. The turned frame is the frame's axes
    /// permuted and signed ([`Frame::quarter_turned`]), so it keeps its
    /// axis bit for bit and takes no arithmetic at any scalar.
    ///
    /// An ellipse held on its arc keeps its anchor and its parameter: the
    /// principal direction turns under the anchor and the phase turns back
    /// by the same quarter, so its point at each parameter is the one it
    /// was, to the turned direction's rounding.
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
        let f = self.at;
        let turned = f.quarter_turned();
        let pick = |a: Size<T>, b: Size<T>| match Size::new(turn.select_le_zero(a.get(), b.get())) {
            Ok(size) => size,
            #[allow(clippy::panic)]
            Err(e) => panic!("Ellipse::quarter_turned_where: the turn {turn:?} picks no size: {e}"),
        };
        Self {
            // Held on its arc, the axes alone are selected: the anchor is
            // put back as stored.
            at: match self.held {
                Held::Centre => Frame::select_le_zero(turn, f, turned),
                Held::Arc { .. } => Frame::select_le_zero(turn, f, turned).with_origin(f.origin()),
            },
            // The anchor's anomaly from the turned principal direction is
            // `θ₀ − π/2`, an exact permutation of the stored pair, and its
            // point at each parameter is the one it was.
            held: self
                .held
                .with_phase(|(c0, s0)| (turn.select_le_zero(c0, s0), turn.select_le_zero(s0, -c0))),
            semi_u: pick(self.semi_u, self.semi_v),
            semi_v: pick(self.semi_v, self.semi_u),
        }
    }

    /// **The same ellipse seamed at the principal vertex nearest the
    /// eccentric anomaly `theta`**, or one held on its arc as it is. See
    /// [`Self::seamed_toward`].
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
    /// its arc has its parameter's zero at its anchor, which no re-seam
    /// moves, and is returned as it is ([module docs](self), "Where a
    /// conic is held").
    #[must_use]
    pub fn seamed_toward(&self, cos: T, sin: T) -> Self {
        if let Held::Arc { .. } = self.held {
            return *self;
        }
        let turn = sin.abs() - cos.abs();
        // The direction's cosine in the turned frame, `θ − π/2`, is `sin`.
        let back = T::zero() - turn.select_le_zero(cos, sin);
        self.quarter_turned_where(turn).half_turned_where(back)
    }

    /// **The same ellipse seamed at an end of one axis, the end picked
    /// by the eccentric anomaly `theta`**, the axis read off this ellipse
    /// alone and never off `theta`: the minor axis for one held at its
    /// centre, so a quarter turn from the seam lies at a major vertex,
    /// where the ellipse moves slowest. An ellipse held on its arc is
    /// returned as it is: its parameter's zero is its anchor, which no
    /// re-seam moves ([`Self::seamed_toward`]). The
    /// end is the one `theta`'s direction has a positive component toward,
    /// so `theta`'s parameter on the result lies within a quarter turn of
    /// zero. On an ellipse held at its centre the parameter's own rounding
    /// then moves a point by at most `|θ|·speed ≈ 0.56·u·a` on a thin
    /// ellipse, rising to `π/2·u·a` on a near-circle, under the `π·u·r` a
    /// circle's parameter carries.
    ///
    /// Either axis and either end state this ellipse's point set, so both
    /// are choices between sound statements, not decisions: each is made
    /// on its sign alone ([`respell`], under ledger row F52), a tie keeping
    /// the stored seam, and never refuses or hulls. One ellipse's stored
    /// numbers always pick one axis, by one rounding where it turns, so
    /// any two ellipses this seams from one ellipse are each among the
    /// other's [restatements](Self::restatements).
    #[must_use]
    pub fn seamed_across(&self, theta: T) -> Self
    where
        T: Decide,
    {
        let (axis, far) = self.seam_across(theta);
        if far {
            axis.half_turned_where(T::one())
        } else {
            axis
        }
    }

    /// **[`Self::seamed_across`] in its two choices**: this ellipse seamed
    /// on the axis its own numbers pick, one statement for every `theta`,
    /// and whether the end `theta` picks is that seam's far one
    /// ([`Self::half_turned`]). One held on its arc comes back as it is,
    /// at its near end.
    #[must_use]
    pub fn seam_across(&self, theta: T) -> (Self, bool)
    where
        T: Decide,
    {
        if let Held::Arc { .. } = self.held {
            return (*self, false);
        }
        let (sin, cos) = theta.sin_cos();
        let minor = matches!(
            respell(
                ConicRead::SeamAxis,
                Margin::of(self.semi_u.get() - self.semi_v.get()),
                "F52"
            ),
            Pick::Positive
        );
        // `θ`'s cosine in the frame turned a quarter on, `θ − π/2`, is
        // `sin θ`.
        let (axis, along) = if minor {
            (self.quarter_turned_where(T::one()), sin)
        } else {
            (*self, cos)
        };
        match respell(ConicRead::SeamEnd, Margin::of(along), "F52") {
            Pick::Negative => (axis, true),
            Pick::Positive | Pick::Tie => (axis, false),
        }
    }

    /// **This ellipse with its seam a half turn on**, one held at its
    /// centre: the point at `t` is this one's at `t + π`. Exact: the
    /// seam's axes change sign and no number is rounded. `None` for one
    /// held on its arc, whose parameter's zero is its anchor: turning its
    /// frame moves no parameter ([`Self::restatements`]), so there is no
    /// seam to turn.
    #[must_use]
    pub fn half_turned(&self) -> Option<Self> {
        matches!(self.held, Held::Centre).then(|| self.half_turned_where(T::one()))
    }

    /// `(sin, cos)` of the eccentric anomaly at the parameter `theta`, and
    /// `v_ref`: the anomaly is the parameter itself on an ellipse held at
    /// its centre, and `θ₀ + theta` on one held on its arc ([`anomaly`]).
    fn basis(&self, theta: T) -> ((T, T), Vec3<T>) {
        match self.held {
            Held::Centre => azimuth::basis(&self.at, theta),
            Held::Arc { phase } => (anomaly(theta, phase), self.at.v_ref()),
        }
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

    fn plane_basis(&self) -> (Vec3<T>, Vec3<T>) {
        Ellipse::plane_basis(self)
    }

    fn principal_unit(&self) -> UnitVec3<T> {
        self.at.u_ref_unit()
    }

    fn semi_diameters(&self) -> (Vec3<T>, Vec3<T>) {
        let (u, v) = (
            self.at.u_ref() * self.semi_u.get(),
            self.at.v_ref() * self.semi_v.get(),
        );
        match self.held {
            Held::Centre => (u, v),
            Held::Arc { .. } => Turn::of(self.held).back((u, v)),
        }
    }

    fn principal_anomaly(&self, t: T) -> (T, T) {
        self.basis(t).0
    }

    fn summand_reach(&self, (t0, t1): (T, T)) -> T {
        let two = T::from_f64(2.0);
        match self.held {
            Held::Centre => two,
            Held::Arc { .. } => {
                (two * t0.abs().max(t1.abs())).min(two + two) + self.speed_lo() / self.speed_hi()
            }
        }
    }

    fn readback_residual(&self, miss: T) -> T {
        match self.held {
            Held::Centre => T::zero(),
            Held::Arc { .. } => {
                miss.powi(2) * self.speed_hi() / (T::from_f64(2.0) * self.speed_lo().powi(2))
            }
        }
    }

    fn running_principal_anomaly(&self, t: T) -> (Rounded<T>, Rounded<T>) {
        let (s, c) = running_sin_cos(t);
        match self.held {
            Held::Centre => (s, c),
            Held::Arc { .. } => {
                let (c, s) = Turn::of(self.held).on_rounded((c, s));
                (s, c)
            }
        }
    }

    fn harmonic_in_parameter(&self, k: u32, (c, s): (T, T)) -> (T, T) {
        match self.held {
            Held::Centre => (c, s),
            // `cos k(θ₀ + t)` and `sin k(θ₀ + t)` by the angle sum, `kθ₀`
            // turned in `k` exact-phase steps.
            Held::Arc { .. } => {
                let turn = Turn::of(self.held);
                (0..k).fold((c, s), |pair, _| turn.back(pair))
            }
        }
    }

    fn semi_axes(&self) -> (T, T) {
        Ellipse::semi_axes(self)
    }

    fn semi_sizes(&self) -> (Size<T>, Size<T>) {
        Ellipse::semi_sizes(self)
    }

    fn position(&self) -> Position<T> {
        Position::new(
            self.at.origin(),
            (self.at.u_ref(), self.at.v_ref(), self.at.axis()),
            self.semi_axes(),
            self.held,
        )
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

    fn cover_over(&self, span: CoverSpan<T>) -> Option<Cover<T>> {
        match self.held {
            Held::Centre => Cover::arc(&self.at, self.semi_axes(), span),
            Held::Arc { .. } => Cover::arc_of(*self, span),
        }
    }

    fn pieces_over(&self, windows: &[ParamWindow<T>]) -> Pieced<T> {
        match self.held {
            Held::Centre => Pieced::arcs(&self.at, self.semi_axes(), windows),
            Held::Arc { .. } => Pieced::covers(windows.iter().map(|&w| self.cover_over(w.into()))),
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
    /// and `y = b·sin θ₀ + (p − A)·v_ref`, and turns the direction back
    /// by the anchor's anomaly, so the angle is the parameter from the
    /// anchor. The turned `y` is formed from the offsets alone,
    /// `cos θ₀·a·((p − A)·v_ref) − sin θ₀·b·((p − A)·u_ref)` (the anchor's
    /// own terms cancel in ℝ and are not formed), so near the anchor the
    /// angle resolves at the arc's scale however far the derived centre
    /// lies, at any phase.
    fn azimuth(&self, p: Point3<T>) -> Azimuth<T> {
        let (a, b) = (self.semi_u.get(), self.semi_v.get());
        match self.held {
            Held::Centre => self.at.azimuth(p).scaled(a, b),
            Held::Arc { phase: (c0, s0) } => {
                let w = p - self.at.origin();
                let (wu, wv) = (w.dot(self.at.u_ref()), w.dot(self.at.v_ref()));
                // `y − (0 − b·sin θ₀)`: the anchor's own coordinates
                // added back, `y` itself (its zero's sign too) at the
                // seam's own vertex.
                let (x, y) = (a * c0 + wu, wv - (T::zero() - b * s0));
                let turn = Turn::of(self.held);
                let (_, across) = turn.back((wu * b, wv * a));
                let (along, _) = turn.back((x * b, y * a));
                Azimuth::of(across, along)
            }
        }
    }

    /// About a centre, the trait's read. About an anchor, the foot of
    /// `p`'s perpendicular on the conic, to second order: the radial read
    /// `φ` ([`Self::azimuth`]) moved by
    /// `−(F/2)·(a² − b²)·sin φ·cos φ / |P′(φ)|²` in the principal anomaly,
    /// `F` the conic's level at `p` ([`Self::level_at`], formed about the
    /// anchor with no cancellation). The radial read carries `p`'s
    /// distance across the arc, `δ`, along it by up to `δ·a/b`, and that
    /// step is the first-order part of the move to the foot. What is left
    /// puts the read point at most `δ²·a/(2b²)` farther from `p` than `δ`
    /// ([`Self::readback_residual`]): under the coordinates' own rounding
    /// on a fat arc, past it on a needle (`δ/b` `1e-3` and `a/b` `1e6`
    /// read `483·δ`), where a reader of the miss charges it. No read about
    /// the moved parameter is repeated, so an enclosure is not widened by
    /// its own dependency.
    fn param_in(&self, p: Point3<T>, (t0, t1): (T, T)) -> T
    where
        T: Decide,
    {
        let t = self.azimuth(p).near(crate::mid_param(t0, t1));
        match self.held {
            Held::Centre => t,
            Held::Arc { .. } => {
                let (a, b) = (self.semi_u.get(), self.semi_v.get());
                let (level, _) = self.level_at(p);
                let ((sin, cos), _) = self.basis(t);
                let speed2 = (a * sin).powi(2) + (b * cos).powi(2);
                let half = T::from_f64(0.5);
                t - level * half * ((a - b) * (a + b)) * (sin * cos) / speed2
            }
        }
    }

    fn speed_lo(&self) -> T {
        self.semi_axes_by_size().1.max(T::zero())
    }

    fn speed_hi(&self) -> T {
        let (larger, smaller) = self.semi_axes_by_size();
        larger.max(-smaller)
    }

    fn speed_at(&self, theta: T) -> T {
        let ((sin, cos), _) = self.basis(theta);
        ((self.semi_u.get() * sin).powi(2) + (self.semi_v.get() * cos).powi(2))
            .sqrt()
            .max(self.speed_lo())
            .min(self.speed_hi())
    }

    fn speed_over(&self, (t0, t1): (T, T)) -> T {
        let (a, b) = self.semi_axes();
        let h = (t1 - t0).abs() * T::from_f64(0.5);
        let ((sin, cos), _) = self.basis(crate::mid_param(t0, t1));
        let s = (sin.abs() + h).min(T::one());
        let c = (cos.abs() + h).min(T::one());
        ((a * s).powi(2) + (b * c).powi(2))
            .sqrt()
            .min(self.speed_hi())
    }

    fn major_frame(&self) -> MajorFrame<T> {
        self.frame_turned_where(self.semi_v.get() - self.semi_u.get())
    }

    fn running_point(&self, theta: T) -> [Rounded<T>; 3] {
        let (at, u, v) = running_frame(&self.at);
        // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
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
    use geom_core::scalar_map::Included as _;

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

    /// **The arc-held chain's bound holds each charge it names, and no
    /// charge for an exact product.** At the seam's own vertex the first
    /// offset is `−2·sin²(θ/2)` and its bound is the half-angle sine's ulp
    /// carried through the square (`8u·sh²`) and the square's own rounding
    /// (`2u·sh²` once doubled); its product with `cos θ₀ = 1` and its sum
    /// with `sin θ₀·sin θ = 0` are exact and charged nothing
    /// ([`super::Turn`]). The second offset's is the sine's ulp alone.
    /// Off a vertex, at `(0.6, 0.8)`, each product and sum is charged its
    /// rounding. `two_product` reads the square's rounding exactly, and the
    /// charge held for it covers that reading. Red where the square's
    /// rounding is uncharged, where either sine's ulp is, where a vertex
    /// phase's exact products are charged, and where a general phase's
    /// products or sums are not.
    #[test]
    fn the_arc_held_offsets_bound_holds_each_charge_it_names() {
        let u = geom_core::UNIT_ROUNDOFF;
        let near = |got: f64, want: f64| (got - want).abs() <= 8.0 * u * want;
        let mut inexact = 0;
        for i in 1..=600 {
            let theta = -3.1 + 0.0103 * f64::from(i);
            let (first, second) = super::running_offsets(theta, (1.0, 0.0));
            let (sh, s) = ((0.5 * theta).sin(), theta.sin());
            let sines_share = 2.0 * (2.0 * sh.abs() * (2.0 * u * sh.abs()));
            let squares = 2.0 * (u * sh * sh);
            assert!(
                near(first.error, sines_share + squares),
                "θ {theta}: the first offset's bound {:e} is the sine's share \
                 {sines_share:e} and the square's {squares:e}, its exact products uncharged",
                first.error
            );
            let rounding = geom_core::exact::two_product(sh, sh).1.abs();
            assert!(
                2.0 * rounding <= squares,
                "θ {theta}: the square's charge covers its rounding"
            );
            assert!(
                near(second.error, 2.0 * u * s.abs()),
                "θ {theta}: the second offset's bound {:e} is the sine's ulp alone",
                second.error
            );
            let (c0, s0) = (0.6, 0.8);
            let (g1, g2) = super::running_offsets(theta, (c0, s0));
            let d = 2.0 * sh * sh;
            let (dk, sk) = ((c0 * d).abs(), (s0 * s).abs());
            let carried = c0 * (sines_share + squares) + s0 * (2.0 * u * s.abs());
            assert!(
                g1.error >= (carried + u * (dk + sk + g1.value.abs())) * (1.0 - 8.0 * u),
                "θ {theta}: off a vertex the first offset's bound {:e} charges its products \
                 and sum",
                g1.error
            );
            assert!(
                g2.error
                    >= (u * ((c0 * s).abs() + (s0 * d).abs() + g2.value.abs())) * (1.0 - 8.0 * u),
                "θ {theta}: off a vertex the second offset's bound {:e} charges its products \
                 and difference",
                g2.error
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
            bent |=
                m.linear().c0.dot(m.linear().c0) != 1.0 || m.linear().c2.dot(m.linear().c0) != 0.0;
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
                            && k.linear().c0.same_bits(negated(m.linear().c0, su))
                            && k.linear().c1.same_bits(negated(m.linear().c1, sv))
                            && k.linear().c2.same_bits(negated(m.linear().c2, sw)),
                        "{what}: the stored axes of {x:?}: {r:?}"
                    );
                }
                for theta in [-2.9, -0.7, 0.0, 0.3, 1.1, 2.4, 5.0] {
                    // At the anchor both offsets are zero, and the signs of
                    // the zeros summed onto a stored `−0.0` are the
                    // statement's: there the points are equal as numbers.
                    let same = |p: Point3<f64>, q: Point3<f64>| match x.held {
                        super::Held::Arc { .. } if theta == 0.0 => p.equals_exactly(q),
                        _ => p.same_bits(q),
                    };
                    assert!(
                        same(Conic::point_at(&x, theta), Conic::point_at(&back, -theta)),
                        "run back at {theta}: {x:?}"
                    );
                    assert!(
                        same(
                            Conic::point_at(&both, theta),
                            Conic::point_at(&half, -theta)
                        ),
                        "both against the half turn at {theta}: {x:?}"
                    );
                    // Held at its centre the half turn is `θ ↦ θ + π`, and
                    // its derivatives are the ellipse's negated; held on its
                    // arc the parameter's zero stays at the anchor, so the
                    // half turn is the ellipse's own parameter, point and
                    // derivatives alike.
                    let sign = match x.held {
                        super::Held::Centre => -1.0,
                        super::Held::Arc { .. } => 1.0,
                    };
                    assert!(
                        Conic::derivative_at(&half, theta)
                            .same_bits(Conic::derivative_at(&x, theta) * sign)
                            && Conic::second_derivative_at(&half, theta)
                                .same_bits(Conic::second_derivative_at(&x, theta) * sign),
                        "the half turn's derivatives at {theta}: {x:?}"
                    );
                    if sign > 0.0 {
                        assert!(
                            same(Conic::point_at(&half, theta), Conic::point_at(&x, theta)),
                            "the half turn's point at {theta}: {x:?}"
                        );
                    }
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
            // Held on its arc, the parameter's zero is the anchor's, and
            // no re-seam moves it.
            if let super::Held::Arc { .. } = x.held {
                return *x;
            }
            let turn = sin.abs() - cos.abs();
            let back = T::zero() - turn.select_le_zero(cos, sin);
            let e = x.quarter_turned_where(turn);
            let f = Conic::frame(&e);
            Ellipse {
                at: Frame::select_le_zero(back, f, f.half_turned()),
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
                        x.fixture_at(|f| f.fixture_at(lift), &geom_core::lift::Embed);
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
                    let reversed = carrier.reversed();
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
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, RigidMotion};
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
                    let lifted = r.fixture_at(|f| f.fixture_at(lift), &geom_core::lift::Embed);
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
    /// arc-held ellipse with its anchor a quarter turn from its principal
    /// seam, `reversed` at `−t` is
    /// the ellipse at `t` bit for bit. `mapped(Frame::reversed)` is the
    /// ellipse turned half a turn about the line through its anchor
    /// along its seam: the anchor is kept, each point is that half
    /// turn's image, and it is not the same locus (its point at `−t`
    /// stands at the semi-axes' scale from the ellipse's at `t`). Held at
    /// its centre the two agree, the line passing through the centre.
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
            .quarter_turned_where(1.0);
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
            // Another locus: its point at `−t` stands at the semi-axes'
            // scale off the ellipse's at `t`.
            assert!(
                apart >= a.min(b),
                "({a}, {b}): the frame's reversal stands only {apart:e} off"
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

    /// **A re-seam keeps parameter zero at the anchor.** Anchored
    /// ellipses at a principal vertex and at general phases:
    ///
    /// - seamed near any parameter, the stored numbers are the ellipse's
    ///   bit for bit, and so is every point (red where a re-seam turns
    ///   the parameter under the anchor);
    /// - the point at zero is the anchor;
    /// - with its principal frame a quarter turn on
    ///   ([`Ellipse::quarter_turned_where`]), the anchor is the stored one
    ///   bit for bit, the phase the exact permutation `(sin θ₀, −cos θ₀)`,
    ///   and its point at each parameter the ellipse's, and its centre,
    ///   to the turned direction's rounding (red where the turn moves the
    ///   parameter);
    /// - run back, its point at `−t` is its own at `t`, bit for bit;
    /// - at `Interval`, the turned centre is as wide as the original's to
    ///   within a hundredth and a few roundings of the scale: the centre
    ///   is read from the stored anchor, and a turn re-sums nothing.
    #[test]
    fn a_re_seam_keeps_parameter_zero_at_the_anchor() {
        use super::{Conic, Ellipse};
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
        let o = Point3::origin();
        let (at, n) = (Point3::new(3.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0));
        let toward = Vec3::new(1.0, -2.0, 2.0);
        let frame = crate::Frame::new(at, n, toward);
        for (a, b) in [(0.7, 0.3), (30.0, 41.0), (1500.0, 15.0), (1e6, 1e4)] {
            for phase in [(1.0, 0.0), (0.6, 0.8), (-0.28, 0.96), (0.0, -1.0)] {
                let e = Ellipse::anchored_at(
                    frame,
                    (geom_core::Size::fixture(a), geom_core::Size::fixture(b)),
                    phase,
                );
                let scale = (e.center() - o).norm() + 2.0 * a.max(b);
                let slack = 16.0 * f64::EPSILON * scale;
                let params = [-3.0, -1.2, -2e-3, 0.0, 1e-7, 0.4, 1.55, 2.9];
                assert!(
                    e.point_at(0.0).equals_exactly(at),
                    "({a}, {b}) at {phase:?}: zero is the anchor"
                );
                for seam in [0.3, 1.4, 2.9, -1.5, 3.3, 4.6] {
                    let r = e.seamed_near(seam);
                    assert_eq!(
                        format!("{r:?}"),
                        format!("{e:?}"),
                        "({a}, {b}) at {phase:?} seamed near {seam}"
                    );
                }
                let r = e.quarter_turned_where(1.0);
                let (anchor, turned) = anchor_of(&r).unwrap();
                assert_eq!(bits(anchor - o), bits(at - o));
                assert_eq!(turned, (phase.1, -phase.0), "({a}, {b}) at {phase:?}");
                assert!((r.center() - e.center()).norm() <= slack, "the centre");
                for t in params {
                    let gap = (r.point_at(t) - e.point_at(t)).norm();
                    assert!(
                        gap <= slack,
                        "({a}, {b}) at {phase:?}, turned: {gap:e} off the original at {t}"
                    );
                    let back = Curve3::Ellipse(r).reversed();
                    assert_eq!(
                        bits(back.eval(-t) - o),
                        bits(r.point_at(t) - o),
                        "({a}, {b}) at {phase:?}, reversed at {t}"
                    );
                }
                let lift = Interval::from_f64;
                let wide = |x: f64| Interval::from_bounds(x - 1e-13 * x.abs(), x + 1e-13 * x.abs());
                let ei = e.fixture_at(|f| f.fixture_at(lift), &geom_core::lift::Stated(wide));
                let width = |p: Point3<Interval>| {
                    [p.x, p.y, p.z]
                        .into_iter()
                        .map(|c| c.hi() - c.lo())
                        .fold(0.0, f64::max)
                };
                for turn in [-1.0, 1.0] {
                    let ri = ei.quarter_turned_where(lift(turn));
                    assert!(
                        width(ri.center())
                            <= 1.01 * width(ei.center()) + 8.0 * f64::EPSILON * scale,
                        "({a}, {b}) at {phase:?} turned {turn} at Interval: the centre {:e} \
                         wide against {:e}",
                        width(ri.center()),
                        width(ei.center())
                    );
                }
            }
        }
    }

    /// **A point beside the anchor holds to its own rounding at every
    /// phase, and through a re-seam.** A point a step `d` along the arc
    /// from the anchor is the anchor plus `P′(0)·d` to a few roundings of
    /// its own coordinates, held at a principal vertex or at a general
    /// anomaly, seamed near any parameter or with its principal frame a
    /// quarter turn on: the parameter's zero is the anchor's in each. Red
    /// where the parameter carries the anchor's anomaly (measured 1.5 to
    /// 3.6 `u·a` where it did).
    #[test]
    fn a_point_beside_the_anchor_holds_to_its_own_rounding_at_every_phase() {
        use super::{Conic, Ellipse};
        let u = geom_core::UNIT_ROUNDOFF;
        let (at, n) = (Point3::new(3.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0));
        let toward = Vec3::new(1.0, -2.0, 2.0);
        let frame = crate::Frame::new(at, n, toward);
        let own = (at - Point3::origin()).norm();
        for a in [1e4, 1e5, 1e6] {
            let semi = (
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(0.37 * a),
            );
            let worst = |k: &Ellipse<f64>| {
                let speed = k.derivative_at(0.0);
                [-3e-10, -1e-10, 7e-11, 2e-10, 3.3e-10]
                    .into_iter()
                    .map(|d: f64| (k.point_at(d) - (at + speed * d)).norm())
                    .fold(0.0, f64::max)
            };
            for phase in [
                (1.0, 0.0),
                (0.0, -1.0),
                (0.6, 0.8),
                (-0.28, 0.96),
                (-0.8, -0.6),
            ] {
                let e = Ellipse::anchored_at(frame, semi, phase);
                for (what, k) in [
                    ("as minted", e),
                    ("turned a quarter", e.quarter_turned_where(1.0)),
                ] {
                    // The step's own curvature term, `a·d²/2`, is under 1e-13.
                    let off = worst(&k);
                    assert!(
                        off <= 16.0 * u * own + 1e-13,
                        "a {a:e} at {phase:?}, {what}: {off:e} off, past its own rounding"
                    );
                }
            }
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
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let f = super::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
            .included::<geom_core::Interval>();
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
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let f = super::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
            .included::<geom_core::Interval>();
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp)]
mod distance_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp)]
mod phase_rows;

mod polynomial;
pub use polynomial::{ConicPoly, MAX_DEGREE, Position, jet_product, trig_product};
