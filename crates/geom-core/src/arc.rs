//! The planar arc carrier: a circle and a signed sweep on it, with no
//! endpoints.
//!
//! [`Arc2`] is the one arc value the sketch layers share: `profile`'s
//! stored and validated segments and `geom-brep`'s sketch segment all
//! hold one. It carries the carrier and the interval's signed length;
//! the endpoints belong to whatever holds it (a loop's vertex table, a
//! sketch segment's `a` and `b`), which is why its one evaluation,
//! [`Arc2::point_from`], takes the start point as an argument.
//!
//! [`Ellipse2`] is the same value on an ellipse, its sweep in the
//! eccentric anomaly.
//!
//! Two carriers in one plane, how they sit and where they cross, are
//! [`Circles`] and [`CirclesAt`].

mod ellipse;
mod pair;

pub use ellipse::Ellipse2;
pub use pair::{Circles, Circles2, CirclesAt};

use crate::linalg::{Point2, UnitVec2, Vec2};
use crate::real::SymRegistration;
use crate::{Real, Tol};

/// A circular arc in the plane, without its endpoints: the carrier
/// circle (`centre`, `radius`) and the signed sweep Δθ from the arc's
/// start to its end about `centre`, positive counterclockwise.
///
/// Plain data, checked nowhere at this type's door. The fields are
/// redundant with the endpoints of whatever holds the arc (they lie on
/// the circle, and the sweep turns the start into the end); that
/// consistency is the holder's to establish.
#[derive(Clone, Copy, Debug, crate::MapScalar)]
pub struct Arc2<T: Real> {
    /// The carrier circle's centre.
    pub centre: Point2<T>,
    /// The carrier circle's radius: positive in value, and spelled as
    /// its construction decided it, with no magnitude taken. A radius
    /// behind a gate that decided it positive is the authored `r`; one
    /// derived as a signed offset `ρ` is `σ·ρ`, `σ` the literal ±1 of
    /// the side or turn the construction decided; one measured from a
    /// point is that distance's norm. So the centre plus the radius
    /// along a recorded unit radial is the vertex as a form
    /// ([`Arc2::on_radial`]), at every value of the construction's
    /// inputs.
    pub radius: T,
    /// The signed sweep Δθ from the start to the end about `centre`,
    /// positive counterclockwise, with 0 < |Δθ| ≤ 2π (D1; a full turn
    /// is |Δθ| = 2π); the arc's parameter span is `|sweep|`.
    pub sweep: T,
}

/// **Which way an arc winds about its centre**: the one type of a
/// decided turn. Its [`ArcSweep::sign`] is the literal ±1 every stored
/// form multiplies by, so `sign² = 1` is a fact of the type and not of
/// a number a caller passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArcSweep {
    /// Counterclockwise sweep (positive included angle; positive bulge).
    Ccw,
    /// Clockwise sweep (negative included angle; negative bulge).
    Cw,
}

impl ArcSweep {
    /// The other sense: the same arc traversed backwards.
    #[must_use]
    pub fn reversed(self) -> Self {
        match self {
            Self::Ccw => Self::Cw,
            Self::Cw => Self::Ccw,
        }
    }

    /// The sense as the literal ±1: `+1` counterclockwise, `−1`
    /// clockwise.
    #[must_use]
    pub fn sign<T: Real>(self) -> T {
        match self {
            Self::Ccw => T::one(),
            Self::Cw => -T::one(),
        }
    }

    /// The sense an authored `f64` constant names: counterclockwise
    /// where it is positive. Test support, for a fixture's literal: a
    /// computed value's sense is a decision, taken by its gate, and no
    /// shipped build reads one off a number.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn of_constant(x: f64) -> Self {
        if x > 0.0 { Self::Ccw } else { Self::Cw }
    }
}

/// `(R − I)·v`, `R` the rotation by `s·sweep`: what a point standing at
/// `v` from its centre moves by over the fraction `s` of the sweep. Zero
/// at `s = 0`, with nothing cancelled ([`Arc2::point_from`] says why it
/// is this form).
fn turn_less_identity<T: Real>(v: Vec2<T>, s: T, sweep: T) -> Vec2<T> {
    let half = T::from_f64(0.5);
    let two = T::from_f64(2.0);
    let sin = (s * sweep).sin();
    // cos(s·Δθ) − 1, in the half-angle form that is exact
    // at s = 0 and free of the 1 − cos cancellation.
    let cos_m1 = -(two * (s * sweep * half).sin().powi(2));
    Vec2::new(v.x * cos_m1 - v.y * sin, v.x * sin + v.y * cos_m1)
}

impl<T: Real> Arc2<T> {
    /// **The arc on the chord `a → b` whose quarter-tangent is `x`**
    /// (x = tan(Δθ/4), the bulge), turning as `turn`, the sense of `x`
    /// as the caller decided it: the centre at apothem
    /// `L·(1 − x²)/(4x)` along the chord's unit left normal from its
    /// midpoint, the radius `σ·L·(1 + x²)/(4x)` (`σ` the turn's literal ±1), and Δθ =
    /// `4·atan(x)`. The one spelling of the chord lowering, shared by
    /// the sketch layers; pure arithmetic in a fixed order (D9), so it
    /// is the same expression at every scalar. Total: `x = 0` puts the
    /// centre at infinity and a zero chord poisons the normal, for the
    /// caller's own rule to have kept out; a `turn` against `x`'s
    /// stores a negative radius and negates both radials, which is the
    /// caller's turn decision to have right.
    #[must_use]
    pub fn from_chord(a: Point2<T>, b: Point2<T>, x: T, turn: ArcSweep) -> Self {
        Self::from_chord_radials(a, b, x, turn).0
    }

    /// [`Arc2::from_chord`], with the unit radials at its two ends that
    /// the lowering holds: with `û` the chord's unit direction, `n̂` its
    /// left normal and `s` the `turn`'s literal ±1,
    ///
    /// - at `a`: `s·(−2x·û − (1 − x²)·n̂)/(1 + x²)`,
    /// - at `b`: `s·( 2x·û − (1 − x²)·n̂)/(1 + x²)`.
    ///
    /// **Why they are the radials.** `a − centre = −(L/2)·û −
    /// n̂·L(1 − x²)/(4x)` and the radius is `s·L(1 + x²)/(4x)`, so the
    /// radius times the first is `a − centre` as rational functions of
    /// `x`, by `s² = 1`; `b` is the second by the chord's reflection
    /// `û ↦ −û`. Each is unit over the reals: `4x² + (1 − x²)² =
    /// (1 + x²)²`. Both are rational in `x` and the chord's own unit, so
    /// no further length is read.
    #[must_use]
    pub fn from_chord_radials(
        a: Point2<T>,
        b: Point2<T>,
        x: T,
        turn: ArcSweep,
    ) -> (Self, [UnitVec2<T>; 2]) {
        let sign: T = turn.sign();
        // The chord read as a direction is read (`Vec2::direction_and_length`'s
        // prescale): a chord far past or below the squares' range keeps
        // its direction and its length.
        let (unit, len) = (b - a).direction_and_length();
        let mid = a.mid(b);
        let normal = Vec2::new(-unit.y, unit.x);
        let x2 = x.powi(2);
        let four_x = T::from_f64(4.0) * x;
        let apothem = len * (T::one() - x2) / four_x;
        let arc = Self {
            centre: mid + normal * apothem,
            radius: sign * (len * (T::one() + x2) / four_x),
            sweep: T::from_f64(4.0) * x.atan(),
        };
        let scale = sign / (T::one() + x2);
        let along = unit * (x + x);
        let across = normal * (T::one() - x2);
        let radials = [(-along - across) * scale, (along - across) * scale];
        (arc, radials.map(UnitVec2::by_identity))
    }

    /// **The carrier point along the unit `radial`**: `centre +
    /// radial·radius`, the one spelling of "the centre plus the radius
    /// along a direction". At a radial its construction recorded it is
    /// the vertex that radial points at, as a form.
    pub fn on_radial(self, radial: UnitVec2<T>) -> Point2<T> {
        self.centre + radial.get() * self.radius
    }

    /// **The unit radial at fraction `s` of this arc's sweep**, from the
    /// unit `radial` at its start: `radial` turned by `s·sweep` in
    /// [`Arc2::point_from`]'s half-angle form about the unit circle at the
    /// origin, `r + (R − I)·r`. A rotation of a unit, so a unit over the
    /// reals at every value of `radial`, `sweep` and `s`; at `s = 0` it is
    /// `radial` itself, and nothing divides.
    #[must_use]
    pub fn radial_from(self, radial: UnitVec2<T>, s: T) -> UnitVec2<T> {
        let origin = Point2::new(T::zero(), T::zero());
        let unit = Self {
            centre: origin,
            radius: T::one(),
            ..self
        };
        let r = radial.get();
        UnitVec2::by_identity(unit.point_from(Point2::new(r.x, r.y), s) - origin)
    }

    /// **A test's fixture arc built at `U`**, every number through `f`,
    /// by the walk [`MapScalar`](crate::scalar_map::MapScalar) takes: test
    /// builds only. The one read of an arc at another scalar is its
    /// projection, or a named read ([`crate::scalar_map::Reads`]).
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(self, f: impl Fn(T) -> U) -> Arc2<U> {
        crate::scalar_map::MapScalar::walked(&self, &crate::lift::Stated(f))
    }

    /// The same carrier traversed the other way: the sweep negated, the
    /// centre and radius untouched. Negation is exact and flips the sign
    /// of a zero too, so reversal is an involution bit for bit.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self {
            sweep: -self.sweep,
            ..self
        }
    }

    /// The point at normalized parameter `s ∈ [0, 1]` of this arc
    /// started at `a`: `a` rotated about `centre` by `s·sweep` — over
    /// the reals `centre + radius·(cos, sin)(θ₀ + s·sweep)`, θ₀ the
    /// start angle. Reads `centre` and `sweep`, never `radius`. Fixed
    /// orders as written (D9); total — degenerate data yields poison
    /// values.
    ///
    /// **The start is exact and the end is not, by choice.** At `s = 0`
    /// the rotation term is identically zero and `a` comes back as
    /// given (at `f64`, bit for bit); at `s = 1` the result is `a`
    /// turned by the whole sweep, which is the end over the reals and
    /// within the rotation's rounding of it here. A form exact at both
    /// ends exists without any comparison — the blend
    /// `(1 − s)·rot_a(s·Δθ) + s·rot_b((s − 1)·Δθ)`, anchored on both
    /// endpoints — and it is not the one used: it evaluates two
    /// rotations and sums their enclosures, where the anchored form
    /// below carries one, and it builds a second rotation's nodes at
    /// every `Sym` sample. Endpoint authority is held by the caller's
    /// endpoints, never this evaluation
    /// (`work/profile/sketch-segment-eval-could-be-exact-at-both-ends.md`).
    ///
    /// **The rotation is anchored on `a`, not on the centre**: the
    /// evaluated form is `a + (R − I)·v` (v = a − centre, R the
    /// rotation by s·sweep), which is the identity `centre + R·v` over
    /// the reals but does not mention `centre` outside a factor that
    /// vanishes with the rotation. `cos − 1` is spelled
    /// `−2·sin²(s·sweep/2)` so it carries no cancellation of its own.
    /// The centre-anchored form adds and subtracts `centre`, and at
    /// `T = Interval` that cancellation does not happen: the enclosure
    /// pays `width(centre)` twice, and a centre derived from a short
    /// chord carries the chord's relative width amplified by the
    /// radius — a factor ∝ 1/sin(θ/2), unbounded for short arcs, which
    /// a caller storing evaluated points back as endpoints would
    /// compound. The anchored form is exactly `width(a)` wide at s = 0
    /// (R − I is identically zero there), never wider than the
    /// centre-anchored form at s = 0, and tighter wherever `|s·sweep|`
    /// is small, because `|R − I| = 2·|sin(s·sweep/2)|` scales the
    /// centre's width down instead of doubling it.
    ///
    /// Both claims are about the start `a` the caller hands in. A split
    /// edge's description (`geom_brep::MappedCurve`) hands in the
    /// authored arc's start and its own sub-range's parameter, so its
    /// start sample is not exact: it pays the sub-range start's rounding
    /// times `radius·sweep`
    /// (`work/nurbs/revolved-point-eval-levers-angle-width-by-the-coordinates.md`).
    pub fn point_from(self, a: Point2<T>, s: T) -> Point2<T> {
        a + turn_less_identity(a - self.centre, s, self.sweep)
    }

    /// The distance from `p` to the carrier's centre, `‖p − centre‖`:
    /// the rim at `p`, a measured distance. Whether `p` lies on the
    /// carrier is [`Arc2::off_carrier`]'s to read, never this against
    /// `radius`.
    pub fn rim(self, p: Point2<T>) -> T {
        (p - self.centre).norm()
    }

    /// **How far `p` stands off the carrier**, `‖p − centre‖ − radius`,
    /// signed (positive outside), as [`crate::radius_gap`] spells it: a
    /// vertex built at `centre + radius·x`, `x` a unit direction, reads
    /// the zero form.
    pub fn off_carrier(self, p: Point2<T>) -> T {
        let w = p - self.centre;
        w.radius_gap(self.radius)
    }

    /// Where this arc started at `a` ends: [`Arc2::point_from`] at
    /// `s = 1`. For a consistent arc from `a` to `b` it is `b` over the
    /// reals; the one spelling of that landing, for the same reason as
    /// [`Arc2::rim`].
    pub fn landing(self, a: Point2<T>) -> Point2<T> {
        self.point_from(a, T::one())
    }

    /// tan(Δθ/4), spelled `sin(Δθ/4) / cos(Δθ/4)`: the signed sagitta
    /// over the half-chord, the chord-scale reading of how far the arc
    /// bows. The quotient rather than `tan` because the symbolic tier
    /// folds `sin` and `cos` of a lowered sweep's `atan` (rule D) and
    /// holds `tan` as an opaque atom.
    pub fn quarter_tan(self) -> T {
        let quarter = self.sweep * T::from_f64(0.25);
        quarter.sin() / quarter.cos()
    }

    /// **The apex of this arc between `a` and `b`**: its midpoint, the
    /// chord's midpoint moved off the chord by the sagitta
    /// `L·tan(Δθ/4)/2` against the chord's left unit normal (a
    /// counterclockwise arc bows to the right of its chord). Over the
    /// reals it is `centre − n̂·sign(Δθ)·radius` for every |Δθ| < 2π.
    /// The one spelling of an arc's apex.
    ///
    /// **Chord-scale, not radius-scale**, which is why it is not written
    /// through the carrier: at `Interval` the centre carries the chord's
    /// relative width amplified by the radius (∝ 1/b for a flat arc),
    /// while the sagitta form stays at the endpoints' own scale.
    pub fn apex(self, a: Point2<T>, b: Point2<T>) -> Point2<T> {
        let len = a.distance(b);
        let unit = (b - a) / len;
        let mid = a.mid(b);
        let normal = Vec2::new(-unit.y, unit.x);
        mid - normal * (len * self.quarter_tan() * T::from_f64(0.5))
    }

    /// **The apex of a full turn started at `a`**: the carrier point
    /// opposite `a`, `centre + (centre − a)` — the sweep's midpoint at
    /// |Δθ| = 2π, where [`Arc2::apex`]'s chord is zero.
    pub fn antipode(self, a: Point2<T>) -> Point2<T> {
        self.centre + (self.centre - a)
    }

    /// The carrier's point at the end of the sweep, reached from the
    /// start vertex `a`: `centre + radius·R(sweep)·(a − centre)/radius`,
    /// [`Arc2::on_turned_radial`] at the radial a vertex makes with the
    /// stored radius, which is not zero. Over the reals it is
    /// [`Arc2::landing`] from `a`; unlike the landing it reads the
    /// radius, which is why [`Arc2::register_endpoints`] states both.
    pub fn carrier_end(self, a: Point2<T>) -> Point2<T> {
        self.on_turned_radial((a - self.centre) / self.radius)
    }

    /// The carrier's point at the end of the sweep, reached from the
    /// unit `radial`: `centre + radius·R(sweep)·radial`, the point a
    /// carrier built from this arc's centre, radius and sweep about that
    /// radial evaluates to at its span. The one spelling of an end
    /// reached through the carrier; [`Arc2::landing`] is the end reached
    /// from the start point, which reads no radius.
    pub fn on_turned_radial(self, radial: Vec2<T>) -> Point2<T> {
        let (sin, cos) = (self.sweep.sin(), self.sweep.cos());
        self.centre
            + Vec2::new(
                radial.x * cos - radial.y * sin,
                radial.x * sin + radial.y * cos,
            ) * self.radius
    }

    /// **Registers a tangency at a foot** ([`Real::register_equal`]),
    /// per component: the centre IS `foot` moved `offset` along the
    /// unit `dir`'s left normal — the arc touches the line through
    /// `foot` along `dir` there, `offset` the radius signed by the side
    /// it lies on. Each answer is handed back with the fact it states,
    /// for the caller to handle by arm.
    ///
    /// **An axiom, not a check**, as [`Arc2::register_endpoints`] is:
    /// sound only where the CALLER built the centre so that this holds
    /// over the reals at every value of its inputs, and its doc comment
    /// carries that proof — a fillet's centre spelled from its other
    /// tangent foot, say. The identity's shape is spelled here, not by
    /// the caller, so a registrant of any other identity is a new
    /// function in this file.
    #[must_use = "a registration can be REFUSED, and a refusal a caller \
                  drops is a lie nobody sees"]
    pub fn register_tangent_at(
        self,
        foot: Point2<T>,
        dir: UnitVec2<T>,
        offset: T,
        tol: Tol,
    ) -> [(&'static str, SymRegistration); 2] {
        let other = foot + dir.quarter_turn().get() * offset;
        [
            (
                "the centre's x from the tangent foot",
                self.centre.x.register_equal(other.x, tol),
            ),
            (
                "the centre's y from the tangent foot",
                self.centre.y.register_equal(other.y, tol),
            ),
        ]
    }

    /// **Registers the endpoint facts** of this arc between `a` and `b`
    /// ([`Real::register_equal`]): the landing from `a` is `b` and the
    /// reversed arc's landing from `b` is `a`, and the carrier's end
    /// from `a` is `b` and the reversed carrier's end from `b` is `a`
    /// ([`Arc2::carrier_end`]) — the points per component, which is
    /// what a consumer's `distance` asks of them. Each derived node is
    /// registered against the endpoint it lands on, and each answer is
    /// handed back with the fact it states, for the caller to handle by
    /// arm.
    ///
    /// Every fact is the start's offset turned by the sweep: `a +
    /// (R − I)·(a − centre)` for a landing, `centre + R·((a −
    /// centre)/radius)·radius` for a carrier end. Neither takes a root,
    /// so each is one function of the arc's data at every value of it
    /// with a radius that is not zero (the carrier end divides by it),
    /// either sign included. The carrier ends are the facts here that
    /// read the radius: for an arc that records no radial they are what
    /// the exact witness refuses a wrong radius on. That the rim at an
    /// end is the radius
    /// is not among them: it is `√(radius²)` against `radius`, true only
    /// where the radius is positive, and its readers ask
    /// [`Arc2::off_carrier`] instead.
    ///
    /// **An axiom, not a check.** The door's witness cannot tell an
    /// identity from a coincidence, so this is sound only where the
    /// CALLER built the arc so that these facts hold over the reals
    /// at every value of its inputs, and its doc comment carries that
    /// proof. The type states the facts in its own spelling
    /// ([`Arc2::landing`], [`Arc2::carrier_end`], [`Arc2::reversed`])
    /// and proves none of them.
    #[must_use = "a registration can be REFUSED, and a refusal a caller \
                  drops is a lie nobody sees"]
    pub fn register_endpoints(
        self,
        a: Point2<T>,
        b: Point2<T>,
        tol: Tol,
    ) -> [(&'static str, SymRegistration); 8] {
        let forward = self.landing(a);
        let backward = self.reversed().landing(b);
        let forward_end = self.carrier_end(a);
        let backward_end = self.reversed().carrier_end(b);
        [
            ("the landing's x", forward.x.register_equal(b.x, tol)),
            ("the landing's y", forward.y.register_equal(b.y, tol)),
            (
                "the reversed landing's x",
                backward.x.register_equal(a.x, tol),
            ),
            (
                "the reversed landing's y",
                backward.y.register_equal(a.y, tol),
            ),
            (
                "the carrier end's x",
                forward_end.x.register_equal(b.x, tol),
            ),
            (
                "the carrier end's y",
                forward_end.y.register_equal(b.y, tol),
            ),
            (
                "the reversed carrier end's x",
                backward_end.x.register_equal(a.x, tol),
            ),
            (
                "the reversed carrier end's y",
                backward_end.y.register_equal(a.y, tol),
            ),
        ]
    }

    /// **Registers the radial facts** of this arc between `a` and `b`
    /// ([`Real::register_equal`]), per component: the carrier point
    /// along the start radial is `a` and along the end radial is `b`
    /// ([`Arc2::on_radial`]), and the start radial turned by the sweep
    /// lands on `b` and the end radial turned back by it on `a`
    /// ([`Arc2::on_turned_radial`], of this arc and of its reversal).
    ///
    /// Each is `centre + radius·(R·)radial` against a vertex, with no
    /// root taken: for a construction that stores its radius as the
    /// literal it decided ([`Arc2::radius`]) the first two are
    /// identities of its own algebra at every value of its inputs, the
    /// radius's sign included, and the turned two are its landing in
    /// the radial's spelling. They are stated because the tier's ring
    /// does not always carry that algebra through (a bulge whose
    /// mantissa fills the coefficient budget freezes it), not because
    /// anything about a sign is assumed.
    ///
    /// **An axiom, not a check**, as [`Arc2::register_endpoints`] is:
    /// sound only where the CALLER built both radials so that these
    /// hold over the reals at every value of its inputs, and its doc
    /// comment carries that proof.
    #[must_use = "a registration can be REFUSED, and a refusal a caller \
                  drops is a lie nobody sees"]
    pub fn register_radials(
        self,
        a: Point2<T>,
        b: Point2<T>,
        [start, end]: [UnitVec2<T>; 2],
        tol: Tol,
    ) -> [(&'static str, SymRegistration); 8] {
        let (from, to) = (self.on_radial(start), self.on_radial(end));
        let (turned, back) = (
            self.on_turned_radial(start.get()),
            self.reversed().on_turned_radial(end.get()),
        );
        [
            ("the start radial's x", from.x.register_equal(a.x, tol)),
            ("the start radial's y", from.y.register_equal(a.y, tol)),
            ("the end radial's x", to.x.register_equal(b.x, tol)),
            ("the end radial's y", to.y.register_equal(b.y, tol)),
            (
                "the turned start radial's x",
                turned.x.register_equal(b.x, tol),
            ),
            (
                "the turned start radial's y",
                turned.y.register_equal(b.y, tol),
            ),
            (
                "the turned-back end radial's x",
                back.x.register_equal(a.x, tol),
            ),
            (
                "the turned-back end radial's y",
                back.y.register_equal(a.y, tol),
            ),
        ]
    }
}

impl<T: crate::SpanLocate> Arc2<T> {
    /// **The angle the arc sweeps, |Δθ|**: the sweep turned by `turn`,
    /// the decided sense of its sign — a clockwise arc's is its
    /// reversal's sweep. `turn` must be that sense, a precondition
    /// [`Arc2::debug_assert_turn`] checks in a debug build. Then this is
    /// `|sweep|` to the bit at `f64`, its enclosure at `Interval`, and at
    /// `Dual` `|sweep|` with the derivative the sweep's turned by the same
    /// literal ±1. It is spelled through the turn, not `abs`, so that at
    /// `Sym` it is `±sweep`, the node an evaluation turns through, which
    /// the symbolic tier's trig folds (rule D); `abs(sweep)` would be an
    /// opaque atom, and no sign is read off the number.
    #[must_use]
    pub fn angle_swept(self, turn: ArcSweep) -> T {
        self.debug_assert_turn(turn);
        match turn {
            ArcSweep::Cw => self.reversed().sweep,
            ArcSweep::Ccw => self.sweep,
        }
    }

    /// **A debug build's check that `turn` is this sweep's sense**: it
    /// fails only where the sweep's bracket lies strictly on the side
    /// opposite to `turn`, so a zero, poisoned or straddling sweep
    /// passes; nothing in a release build. No decided input can trip it:
    /// a turn decided off the band as the sign of a margin that is the
    /// sweep's own sign over the whole box (`tan(Δθ/4)` over a positive
    /// chord for |Δθ| < 2π, Δθ over a positive radius) leaves the
    /// sweep's bracket on the turn's side or across zero, so only a pair
    /// whose turn came from elsewhere fails it, a kernel defect.
    pub fn debug_assert_turn(self, turn: ArcSweep) {
        debug_assert!(
            self.sweep
                .structure_ends()
                .map(crate::Ends::pair)
                .is_none_or(|(lo, hi)| match turn {
                    ArcSweep::Ccw => hi >= 0.0,
                    ArcSweep::Cw => lo <= 0.0,
                }),
            "an arc's turn {turn:?} is against its sweep's bracket {:?}",
            self.sweep.structure_ends().map(crate::Ends::pair)
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use crate::Interval;
    use crate::test_support::RawEnds as _;

    fn quarter() -> Arc2<f64> {
        Arc2 {
            centre: Point2::new(0.25, -0.5),
            radius: 1.5,
            sweep: 0.75,
        }
    }

    /// **The angle swept reads the turn, and a debug build checks it**:
    /// a turn agreeing with the sweep's sign gives |Δθ| either way; a
    /// zero sweep and an `Interval` sweep straddling zero pass the check
    /// at either turn (neither is strictly on one side).
    #[test]
    fn the_angle_swept_reads_the_turn_and_passes_every_unsided_sweep() {
        let ccw = quarter();
        assert_eq!(ccw.angle_swept(ArcSweep::Ccw), 0.75, "counterclockwise");
        assert_eq!(ccw.reversed().angle_swept(ArcSweep::Cw), 0.75, "clockwise");
        let flat = Arc2 {
            sweep: 0.0,
            ..quarter()
        };
        for turn in [ArcSweep::Ccw, ArcSweep::Cw] {
            flat.debug_assert_turn(turn);
            Arc2 {
                centre: Point2::new(Interval::from_f64(0.0), Interval::from_f64(0.0)),
                radius: Interval::from_f64(1.0),
                sweep: Interval::from_bounds(-0.25, 0.5),
            }
            .debug_assert_turn(turn);
        }
    }

    /// **A turn against its sweep's sign fails the debug check**: the
    /// pair a public field write can make (a positive sweep held as
    /// clockwise), read by the one reader of an angle swept. Debug
    /// builds only: the check is a `debug_assert!`.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "is against its sweep's bracket")]
    fn a_turn_against_its_sweep_fails_the_debug_check() {
        let _ = quarter().angle_swept(ArcSweep::Cw);
    }

    /// **The chord lowering's radials at the format's edges**: a chord
    /// of `1e160` (whose squares overflow) and one of `1e-170` (whose
    /// squares underflow) each give unit radials pointing at their
    /// vertices; a non-finite end gives radials poison in both
    /// components.
    #[test]
    fn from_chord_radials_at_the_formats_edges_is_a_unit_or_poison_whole() {
        for scale in [1e160, 1e-170] {
            let (a, b) = (Point2::new(0.0, 0.0), Point2::new(scale, 0.0));
            let (_, [ra, rb]) = Arc2::from_chord_radials(a, b, 0.5, ArcSweep::Ccw);
            for (what, r, want) in [("start", ra, -0.8), ("end", rb, 0.8)] {
                let r = r.get();
                assert!(
                    (r.x - want).abs() <= 4.0 * f64::EPSILON
                        && (r.y + 0.6).abs() <= 4.0 * f64::EPSILON,
                    "chord {scale:e}: the {what} radial {r:?}"
                );
            }
        }
        let (_, [ra, rb]) = Arc2::from_chord_radials(
            Point2::new(0.0, 0.0),
            Point2::new(f64::INFINITY, 0.0),
            0.5,
            ArcSweep::Ccw,
        );
        for r in [ra, rb] {
            assert!(r.get().x.is_nan() && r.get().y.is_nan(), "{:?}", r.get());
        }
    }

    /// **The radial at a fraction of the sweep is the start radial
    /// turned that far**: at `s = 0` the start radial bit for bit, at
    /// `s = 1` the radial at the arc's end, and between them the radial
    /// at [`Arc2::point_from`]'s point, each a unit; over a box on the
    /// fraction the enclosure holds a unit at every member.
    #[test]
    fn the_radial_from_a_start_radial_is_the_radial_at_the_arcs_point() {
        let arc = quarter();
        let a = Point2::new(arc.centre.x + arc.radius, arc.centre.y);
        let start = UnitVec2::<f64>::exact_x();
        let at0 = arc.radial_from(start, 0.0).get();
        assert_eq!(
            [at0.x.to_bits(), at0.y.to_bits()],
            [1.0f64.to_bits(), 0.0f64.to_bits()],
            "s = 0 is the start radial"
        );
        for s in [0.25, 0.5, 1.0] {
            let r = arc.radial_from(start, s).get();
            let want = (arc.point_from(a, s) - arc.centre) / arc.radius;
            assert!((r - want).norm() < 1e-15, "s = {s}: {r:?} against {want:?}");
            assert!((r.norm() - 1.0).abs() < 1e-15, "s = {s}: a unit");
        }
        let boxed = Arc2 {
            centre: arc.centre.map(Interval::from_f64),
            radius: Interval::from_f64(arc.radius),
            sweep: Interval::from_f64(arc.sweep),
        };
        let r = boxed
            .radial_from(UnitVec2::exact_x(), Interval::from_bounds(0.4, 0.6))
            .get();
        let gram = r.x.powi(2) + r.y.powi(2);
        assert!(
            gram.lo() <= 1.0 && 1.0 <= gram.hi(),
            "over a box the enclosure holds a unit: {gram:?}"
        );
    }

    #[test]
    fn reversed_negates_the_sweep_and_keeps_the_carrier() {
        let (arc, rev) = (quarter(), quarter().reversed());
        assert_eq!(
            (rev.centre.x, rev.centre.y, rev.radius, rev.sweep),
            (arc.centre.x, arc.centre.y, arc.radius, -arc.sweep),
        );
    }

    /// Reversal is an involution bit for bit, a zero sweep's sign
    /// included.
    #[test]
    fn reversed_twice_is_the_arc_bit_for_bit_at_a_signed_zero() {
        for sweep in [-0.0, 0.0, 0.75, -0.75] {
            let arc = Arc2 { sweep, ..quarter() };
            let once = arc.reversed();
            let twice = once.reversed();
            assert_eq!(
                (once.sweep.to_bits(), twice.sweep.to_bits()),
                ((-sweep).to_bits(), sweep.to_bits()),
                "sweep {sweep:?}"
            );
        }
    }

    /// The carrier end is the landing in the carrier's spelling: the
    /// two agree from a start on the carrier, and from one off it, where
    /// neither projects the start.
    #[test]
    fn the_carrier_end_is_the_landing() {
        let arc = quarter();
        for scale in [1.0, 1.25] {
            let a = arc.centre + Vec2::new(0.6, 0.8) * (arc.radius * scale);
            let (end, landing) = (arc.carrier_end(a), arc.landing(a));
            assert!(
                end.distance(landing) < 1e-15,
                "start at {scale} radii: {end:?} vs {landing:?}"
            );
        }
    }

    /// The gap is the rim less the radius, outside positive, and zero to
    /// rounding on the carrier.
    #[test]
    fn off_carrier_is_the_rim_less_the_radius() {
        let arc = quarter();
        for scale in [0.25, 1.0, 1.25, 7.0] {
            let p = arc.centre + Vec2::new(0.6, 0.8) * (arc.radius * scale);
            let (gap, want) = (arc.off_carrier(p), arc.rim(p) - arc.radius);
            assert!(
                (gap - want).abs() <= 4.0 * f64::EPSILON * arc.radius * scale.max(1.0),
                "at {scale} radii: {gap:e} vs {want:e}"
            );
        }
    }

    #[test]
    fn map_carries_each_field_to_its_own_place() {
        let lifted = quarter().fixture_at(Interval::from_f64);
        let at = |i: Interval| (i.lo(), i.hi());
        assert_eq!(at(lifted.centre.x), (0.25, 0.25), "centre.x");
        assert_eq!(at(lifted.centre.y), (-0.5, -0.5), "centre.y");
        assert_eq!(at(lifted.radius), (1.5, 1.5), "radius");
        assert_eq!(at(lifted.sweep), (0.75, 0.75), "sweep");
    }

    /// The start comes back bit for bit, and the far end is the start
    /// turned by the whole sweep about the centre.
    #[test]
    fn point_from_is_exact_at_the_start_and_turns_by_the_sweep() {
        let arc = quarter();
        let a = arc.centre + Vec2::new(arc.radius, 0.0);
        let p0 = arc.point_from(a, 0.0);
        assert_eq!((p0.x, p0.y), (a.x, a.y), "s = 0 returns the start");
        let p1 = arc.point_from(a, 1.0);
        let want = arc.centre + Vec2::new(arc.sweep.cos(), arc.sweep.sin()) * arc.radius;
        assert!(p1.distance(want) < 1e-15, "s = 1: {p1:?} vs {want:?}");
    }

    /// The first quarter of the unit circle about the origin, from
    /// (1, 0) to (0, 1): every coordinate and the sweep enclose their
    /// reals, so the endpoint facts hold on the enclosures.
    fn quarter_circle<T: Real>() -> (Arc2<T>, Point2<T>, Point2<T>) {
        let arc = Arc2 {
            centre: Point2::new(T::zero(), T::zero()),
            radius: T::one(),
            sweep: T::pi() / T::from_f64(2.0),
        };
        let (a, b) = (
            Point2::new(T::one(), T::zero()),
            Point2::new(T::zero(), T::one()),
        );
        (arc, a, b)
    }

    /// **A planted lie is refused by the exact witness, typed.** The
    /// quarter circle's facts meet at `Interval`; a radius off by a half
    /// leaves the landings alone and moves the carrier ends, and
    /// swapping the ends sends both landings to the wrong vertex.
    #[test]
    fn register_endpoints_refuses_a_planted_lie_at_the_exact_witness() {
        let answers = |arc: Arc2<Interval>, a, b| {
            arc.register_endpoints(a, b, Tol::witness())
                .map(|(_, answer)| answer)
        };
        let (arc, a, b) = quarter_circle::<Interval>();
        assert!(
            answers(arc, a, b)
                .iter()
                .all(|&r| r == SymRegistration::Witnessed),
            "a consistent arc is witnessed on every fact"
        );
        // Swapped ends: the forward landing from (0, 1) is (−1, 0), off
        // the claimed (1, 0) in x; the reversed landing from (1, 0) is
        // (0, −1), off the claimed (0, 1) in y; and the carrier ends
        // with them. The other component of each meets.
        let got = answers(arc, b, a);
        assert_eq!(
            [got[0], got[3], got[4], got[7]],
            [SymRegistration::Contradicted; 4],
            "a sweep that turns the wrong end onto the other: {got:?}"
        );
        assert_eq!(
            [got[1], got[2], got[5], got[6]],
            [SymRegistration::Witnessed; 4],
            "the components the swap leaves alone: {got:?}"
        );
    }

    /// **The chord lowering's radials are its arc's**: at every bulge
    /// sign and size, the radius is positive, each radial is `(end −
    /// centre)/radius` of the arc it lowers to, within rounding, and
    /// unit; and the arc half is [`Arc2::from_chord`] bit for bit.
    #[test]
    fn from_chord_radials_are_the_centre_to_vertex_units() {
        let (a, b) = (Point2::new(0.3, -0.7), Point2::new(1.9, 0.4));
        for x in [1e-3, 0.2, 0.5, 1.0, 3.0, -1e-3, -0.4, -1.0, -2.5] {
            let (arc, [ra, rb]) = Arc2::from_chord_radials(a, b, x, ArcSweep::of_constant(x));
            let plain = Arc2::from_chord(a, b, x, ArcSweep::of_constant(x));
            assert_eq!(
                [arc.centre.x, arc.centre.y, arc.radius, arc.sweep].map(f64::to_bits),
                [plain.centre.x, plain.centre.y, plain.radius, plain.sweep].map(f64::to_bits),
                "x = {x}: the arc is from_chord's"
            );
            assert!(arc.radius > 0.0, "x = {x}: the radius {}", arc.radius);
            for (end, unit, what) in [(a, ra, "start"), (b, rb, "end")] {
                let radial = unit.get();
                let want = (end - arc.centre) / arc.radius;
                assert!(
                    (radial - want).norm() < 1e-12,
                    "x = {x}: the {what} radial {radial:?} against {want:?}"
                );
                assert!(
                    (radial.norm() - 1.0).abs() < 1e-15,
                    "x = {x}: the {what} radial is unit"
                );
                assert!(
                    arc.on_radial(unit).distance(end) < 1e-12,
                    "x = {x}: on_radial lands on the {what}"
                );
            }
        }
    }

    /// **The radial facts, and a planted lie, at the exact witness.**
    /// The quarter circle's radials (1, 0) and (0, 1) meet, as do they
    /// turned by the sweep and back; swapped, each is refused in both
    /// components.
    #[test]
    fn register_radials_refuses_a_planted_lie_at_the_exact_witness() {
        let (arc, a, b) = quarter_circle::<Interval>();
        let (x, y) = (
            UnitVec2::<Interval>::exact_x(),
            UnitVec2::<Interval>::exact_y(),
        );
        let answers = |radials| {
            arc.register_radials(a, b, radials, Tol::witness())
                .map(|(_, r)| r)
        };
        assert_eq!(
            answers([x, y]),
            [SymRegistration::Witnessed; 8],
            "the true radials"
        );
        assert_eq!(
            answers([y, x]),
            [SymRegistration::Contradicted; 8],
            "the radials swapped"
        );
    }

    /// **A tangency at a foot, and a planted lie, at the exact witness.**
    /// The quarter circle about the origin touches the vertical line
    /// through (1, 0) there, its centre the radius to the left of the
    /// upward direction: witnessed in both components. Read on the
    /// other side, the centre would be (2, 0): x is refused typed, and
    /// y is not.
    #[test]
    fn register_tangent_at_refuses_a_planted_lie_at_the_exact_witness() {
        let (arc, _, _) = quarter_circle::<Interval>();
        let foot = Point2::new(Interval::from_f64(1.0), Interval::from_f64(0.0));
        let up = UnitVec2::<Interval>::exact_y();
        let answers = |offset: f64| {
            arc.register_tangent_at(foot, up, Interval::from_f64(offset), Tol::witness())
                .map(|(_, a)| a)
        };
        assert_eq!(
            answers(1.0),
            [SymRegistration::Witnessed; 2],
            "the tangency on its own side"
        );
        assert_eq!(
            answers(-1.0),
            [SymRegistration::Contradicted, SymRegistration::Witnessed],
            "the tangency read on the other side"
        );
    }

    /// **A vertex on a recorded radial is on its carrier as a form**,
    /// with nothing registered: over a box on the radius, the gap at
    /// `centre + radius·x` and the carrier point along `x` less the
    /// vertex each decide Zero through the tier, while the rim less the
    /// radius, `√(ρ²) − ρ`, does not.
    #[test]
    fn a_vertex_on_a_radial_reads_on_its_carrier_through_the_tier() {
        use crate::predicate::{Band, Sign};
        use crate::sym::with_session_rules;
        use crate::{Decide, ParamSymbol, Sym, SymBudget, SymRules};
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let ((gap, along, rim), counts) = with_session_rules(budget, SymRules::shipped(), || {
            let rho = Sym::param(
                ParamSymbol::new(test_utils::symbol_id("rho")),
                Interval::from_bounds(1.0, 1.25),
            );
            let (zero, one) = (
                <Sym<Interval> as Real>::zero(),
                <Sym<Interval> as Real>::one(),
            );
            let arc = Arc2 {
                centre: Point2::new(one, zero),
                radius: rho,
                sweep: <Sym<Interval> as Real>::pi(),
            };
            let x = UnitVec2::<Sym<Interval>>::exact_x_sensed(ArcSweep::Cw);
            let a = Point2::new(arc.centre.x - rho, arc.centre.y);
            let sign = |m: Sym<Interval>| m.sign_within(band).map(|d| d.sign).ok();
            (
                sign(arc.off_carrier(a)),
                sign(arc.on_radial(x).distance(a)),
                sign(arc.rim(a) - arc.radius),
            )
        });
        assert_eq!(gap, Some(Sign::Zero), "the gap: {counts:?}");
        assert_eq!(along, Some(Sign::Zero), "along the radial: {counts:?}");
        assert_eq!(rim, None, "the rim less the radius is no form zero");
        assert_eq!(counts.symbolic, 2, "two proven by the tier: {counts:?}");
    }
}
