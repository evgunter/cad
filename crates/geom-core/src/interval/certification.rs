//! The certification doors: the [`Certification`] trait, the surface
//! certification arithmetic builds and reads [`Interval`] brackets
//! through.
//!
//! A file opts into certification arithmetic by importing the trait by
//! name — `use geom_core::interval::certification::Certification;` — and
//! a file that does so has no [`crate::Real`] in scope in its production
//! code, so a value typed `Interval` there reaches neither
//! `Real::is_poison` (NaI or empty, which answers `false` on a `Trv`
//! bracket with real endpoints) nor a transcendental (which
//! certification does not call — `crates/geom-brep/README.md` C9).
//! `scripts/gates/certification-doors.sh` holds that separation over its
//! allowlist of importers. The trait is not re-exported at the crate
//! root or beside [`Interval`], so no glob import carries it in; the
//! gate reds a `pub` re-export of it anywhere; and this module is the one
//! place it is defined with `Real` in scope.
//!
//! **What the separation does not cover, by design.** [`crate::Bounds`],
//! [`crate::CertifiedBounds`] and [`crate::Decide`] are `Real`
//! subtraits, so generic code over a lane `T` in an importing file calls
//! every `Real` method without naming `Real`, and does so at
//! `T = Interval` too. That is lane evaluation — the quadrature lane's
//! norms, the chord ladder — and its result crosses into certification
//! arithmetic only through [`Interval::from_certified`], whose
//! `Def`/`Trv` cap carries the lane's verdict across. The gate reads
//! tokens and cannot tell lane evaluation at `T = Interval` from
//! certification arithmetic written generically over the same bound; its
//! header states this as a known gap. What holds the line is the type: a
//! value typed `Interval` in an importing file has no `is_poison` and no
//! transcendental to call, and its `sqrt` is [`Certification::sqrt`].
//!
//! **When rustc suggests `use geom_core::Real`.** Its help for
//! `is_poison` or a transcendental on an `Interval` here (E0599) is the
//! one import the gate forbids in an importing file. Write instead:
//! [`Certification::sqrt`] for a root; [`Certification::mag`],
//! [`Certification::width`] or [`Certification::sqr`] for a
//! certification bound; the lane `T` the function already holds, for
//! evaluation; [`Interval::from_certified`] to cross a lane value in;
//! and `!is_certified()` for the refusal.
//!
//! What stays inherent on [`Interval`]: [`Interval::from_bounds`] (the
//! driver's door in), [`Interval::repr_bits`] (the identity channel),
//! [`Interval::is_certified`] (the refusal predicate, which evaluation's
//! [`crate::Decide::sign_within`] asks too), and
//! [`Interval::from_certified`] — the crossing from a lane scalar INTO
//! certification arithmetic, called from files that legitimately hold
//! a lane `T: Real`.

use interval_transcendentals::{DInterval, Decoration};

use super::Interval;
use crate::real::Real;

/// Seals [`Certification`]: implemented for [`Interval`] alone.
pub(crate) mod sealed {
    /// The sealing supertrait (pub-in-private: unnameable downstream).
    pub trait Sealed {}
    impl Sealed for super::Interval {}
}

/// # The certification doors
///
/// Certification arithmetic — de Boor over coefficient enclosures, hull
/// bounds, implicit residuals, the mass-property quadrature's
/// certificates — runs on [`Interval`], and these are the doors it builds
/// and reads brackets through. Every one of them treats a value that is
/// not [`Interval::is_certified`] as a **refusal**: it hulls to NaI,
/// clamps to NaI, contains nothing, and has a NaN width and magnitude.
/// The arithmetic operators need no door of their own — every backend
/// operation propagates the minimum decoration of its operands, so a
/// refusal flows through `+ − × ÷` and every power and stays one.
///
/// **A refusal is not a NaN pair.** A quotient by a divisor that touches
/// zero, a negative power of a zero-straddling base, and a crossing from
/// a scalar that may not certify all carry ORDINARY endpoints below
/// `Def`, so a site that reads one endpoint and compares it asks
/// [`Interval::is_certified`] first, by name. That is the refusal
/// predicate here, and it is deliberately not [`Real::is_poison`], which
/// at this scalar asks only whether the value is NaI or empty — the
/// evaluation scalar's poison, a strictly weaker question.
///
/// The endpoints are read through [`crate::Bounds`], the door out, and
/// its `lo`/`hi` are NaN only for NaI and the empty set: a refusal
/// carrying real endpoints reports them.
///
/// The doors that restate a [`Real`] method (`point`, `zero`, `one`,
/// `powi`, `sqrt`) delegate to it and add nothing: they are the
/// spellings a certification file, which has no `Real` in scope, builds
/// brackets with.
///
/// Sealed: implemented for [`Interval`] alone.
pub trait Certification: sealed::Sealed + Copy {
    /// The ill-formed interval (NaI): the permanent refusal. Never
    /// certifies, flows through every operation.
    #[must_use]
    fn refused() -> Self;

    /// The degenerate enclosure of an exactly-known value —
    /// [`Real::from_f64`]. A non-finite `x` (NaN **or** ±inf) is NaI:
    /// neither stands for a real number, and an infinite *point* would
    /// launder overflow into data.
    #[must_use]
    fn point(x: f64) -> Self;

    /// The exact zero enclosure `[0, 0]` — [`Real::zero`].
    #[must_use]
    fn zero() -> Self;

    /// The exact one enclosure `[1, 1]` — [`Real::one`].
    #[must_use]
    fn one() -> Self;

    /// The smallest enclosure containing both arguments, at the weaker
    /// of their two decorations. A refusal in either argument makes the
    /// hull NaI — a hull that quietly dropped a refused member would
    /// certify geometry it never bounded, and the backend's `hull` treats
    /// the empty set as an identity, which is a different operation from
    /// this one. The evaluation scalar's hull,
    /// through which a refusal flows at the minimum decoration, is
    /// [`crate::SpanLocate::enclosure_hull`]: a different operation
    /// under a different name.
    #[must_use]
    fn hull(a: Self, b: Self) -> Self;

    /// The intersection with the window `[lo, hi]` — narrowing an
    /// enclosure by a fact known independently of the arithmetic that
    /// produced it (`cos` lies in `[−1, 1]` however the series was
    /// summed).
    ///
    /// **Refusal first**, and that is the whole reason this is a method
    /// rather than the two-line spelling at each call site: `f64::max`
    /// and `f64::min` return the *non*-NaN operand, so
    /// `from_bounds(x.lo().max(lo), x.hi().min(hi))` resurrects a
    /// refused enclosure as the window itself — a plausible,
    /// sound-looking bracket with no argument behind it, which is the
    /// laundering D4 ¶2 exists to prevent. A refused enclosure, a NaN
    /// window bound, and a window whose intersection with the enclosure
    /// holds no real number all yield NaI: the intersection
    /// `[max(x.lo, lo), min(x.hi, hi)]` is refused when it is empty
    /// (lower above upper, an inverted window included) and when it is
    /// an infinity alone (lower `+inf`, or upper `-inf`).
    ///
    /// The endpoints are the backend's `intersection`'s, so a choice
    /// between zeros of opposite sign follows the backend's rule (`-0`
    /// below, `+0` above) rather than whatever `f64::max`/`min` compile
    /// to. The decoration is the enclosure's own, not `intersection`'s:
    /// that one is `Trv` on every input, a statement about set
    /// operations rather than about this narrowing, and keeping it
    /// would refuse every clamp.
    ///
    /// The evaluation lane's narrowing is a different operation,
    /// `SpanLocate::clip_to`: it keeps an uncertified value's decoration
    /// rather than refusing it, and answers its input on a miss.
    #[must_use]
    fn clamped_to(self, lo: f64, hi: f64) -> Self;

    /// The intersection with `other`, where both enclose the SAME true
    /// value by independent arguments — each is sound, so whatever lies
    /// outside either is not the value, and the meet is the tighter
    /// enclosure of the two.
    ///
    /// Refusal first: a refused argument makes the meet NaI, and so does
    /// an empty meet, because two sound enclosures of one value cannot
    /// be disjoint — an empty one says an argument behind either was
    /// wrong. The endpoints are the backend's `intersection`'s, as in
    /// [`Certification::clamped_to`], and the decoration the weaker of
    /// the two arguments', since the meet rests on both.
    #[must_use]
    fn meet(self, other: Self) -> Self;

    /// **The meet of two enclosures of one value that keeps whichever
    /// certifies**: [`Certification::meet`] where both are certified;
    /// the certified one, whichever argument it is, where only one is,
    /// since each sound enclosure bounds the value alone; NaI where
    /// neither is. Two certified enclosures that are disjoint are two
    /// proofs that disagree: NaI, and a debug assertion.
    #[must_use]
    fn meet_sound(self, other: Self) -> Self;

    /// The two-point combination `(1 − λ)·x + λ·y` over every `x ∈ x`,
    /// `y ∈ y` and `λ ∈ lambda` — the one certified step of the spline
    /// layer (a Boehm insertion, a de Boor or de Casteljau level, a
    /// blossom).
    ///
    /// **Precondition: the true `λ` lies in `[0, 1]`.** The callers'
    /// ratios are quotients of ordered knots (or of a parameter clamped
    /// to its span), so the real ratio is in `[0, 1]` even where the
    /// outward-rounded enclosure pokes past an end. Under it, `lambda`
    /// is first met with `[0, 1]` (sound, by the precondition; refused
    /// when that meet is empty, which only a broken precondition makes).
    /// A `λ` outside `[0, 1]` inside an enclosure that also reaches into
    /// it is a broken precondition no door can see: the result then
    /// encloses the clamped combination, not the extrapolation.
    ///
    /// **Each corner, two ways.** For a fixed `λ ∈ [0, 1]` the
    /// combination increases in each of `x` and `y`, so its range over
    /// the two brackets is spanned by the lower ends combined together and
    /// the upper ends combined together, and the step is the hull of the
    /// two corners. Each corner is a combination of two POINTS, enclosed
    /// twice and met ([`Certification::meet`]): both forms enclose the
    /// same corner range, and either can be the narrower.
    ///
    /// - **The monotone lerp** from the nearer source:
    ///   `xl + (yl − xl)·Λ` when `Λ`'s midpoint is at most `½`,
    ///   `yl + (xl − yl)·(1 − Λ)` otherwise, so for a thin `Λ` the lever
    ///   on the ratio is at most about half the chord (a wide `Λ`,
    ///   `[0.1, 1]` say, levers up to its far end). The branch reads the
    ///   midpoint as rounded; either branch is sound, and the choice moves
    ///   only the rounding. For `Λ ⊆ [½, 1]` the complement `1 − Λ` is
    ///   exact (Sterbenz). Over drawn ratios it is the narrower form, by
    ///   1.4–4× on the designers' battery.
    /// - **The convex form** `xl·(1 − Λ) + yl·Λ`. At an exact dyadic
    ///   ratio (`½`, an equal split's) both products are exact and it
    ///   rounds once, at the sum, where the lerp rounds at the difference
    ///   too; at a thin knot-quotient ratio it is the narrower corner on
    ///   about a fifth of drawn steps, by up to 62.5% of the width.
    ///
    /// Each source bound is read once, so a fold of steps adds rounding
    /// per step rather than multiplying inherited width; the ratio's
    /// width is levered by the chord `|y − x|` and never by the
    /// coordinates' distance from the origin.
    ///
    /// **Met with `hull(x, y)`**: a combination with `λ ∈ [0, 1]` lies
    /// between its sources, an enclosure argued without reading `Λ` at
    /// all, so the meet is sound. It keeps a constant column its point
    /// and a combination of positive weights above the smaller of them,
    /// wherever the corner rounding falls.
    ///
    /// Refused for a refused argument, and for a source with an infinite
    /// end: its corner is not a real number.
    ///
    /// **The rows that guard the form**, found by mutation:
    /// - the convex meet, dropped: `a_dyadic_point_ratio_rounds_once`,
    ///   `a_thin_interval_ratio_takes_the_narrower_corner` and
    ///   `geom-brep`'s `ssi::section` row
    ///   `a_sign_at_the_rows_floor_reads_on_halves_of_halves`; skipped at
    ///   interval ratios only, the thin-ratio row;
    /// - the monotone lerp, dropped (the convex form alone):
    ///   `a_segment_cut_many_times_keeps_its_rows_ulp_wide`,
    ///   `the_monotone_step_is_no_wider_than_the_convex_step_on_every_battery_row`
    ///   and `geom-brep`'s
    ///   `m5_pr7_ssi::refinement_whose_margin_does_not_fall_meets_the_wall_typed`;
    /// - the hull meet, dropped: `a_refined_weight_stays_between_its_sources`
    ///   and `between_exact_fuzz` (its hull bound).
    ///
    /// The containment rows are soundness rows and stay green under every
    /// mutant: each is sound.
    #[must_use]
    fn between(x: Self, y: Self, lambda: Self) -> Self;

    /// Whether `x` lies in the enclosure. False for a refusal (nothing is
    /// known to lie in a bracket that may not certify) and for an `x` that
    /// is not a real number — NaN, or `±inf` even on an unbounded side.
    #[must_use]
    fn contains(self, x: f64) -> bool;

    /// An upper bound on the bracket's width: `hi − lo` rounded to
    /// nearest, then one step up (`next_up`), since the difference is
    /// inexact in general; `0` for a point, `+inf` for an infinite side
    /// or a difference that overflows, and `NaN` for a refusal.
    #[must_use]
    fn width(self) -> f64;

    /// An upper bound on `|x|` over the enclosure (`NaN` for a refusal).
    /// This is the scalar sup-norm reading: `max(|lo|, |hi|)` is exact
    /// under negation (sign-bit only), so no widening is needed.
    #[must_use]
    fn mag(self) -> f64;

    /// The tight square, `x²` over the enclosure — **the operation to
    /// use instead of `x * x`** whenever the argument can straddle
    /// zero. `[-a, b]` squared is `[0, max(a², b²)]`, but the product
    /// of two *independent* enclosures `[-a, b] · [-a, b]` is
    /// `[-ab, …]`: a spurious negative lower bound that refuses a
    /// downstream `sqrt`. The backend's even power, whose zero lower
    /// bound for a zero-straddling argument is exact.
    #[must_use]
    fn sqr(self) -> Self;

    /// Integer powers — [`Real::powi`], the backend's: `n == 0` refuses
    /// a refused base (`NaN⁰` is not 1), a negative `n` is the
    /// reciprocal of the positive power (so a zero-straddling base
    /// refuses through the division), and every even power of a
    /// zero-straddling enclosure keeps the exact lower bound `0`.
    #[must_use]
    fn powi(self, n: i32) -> Self;

    /// The square root — [`Real::sqrt`], the backend's: each endpoint is
    /// the correctly rounded `f64` root stepped one ulp outward, with no
    /// step where the root is provably exact (`√4 = 2`, `√0 = 0`).
    ///
    /// **A radicand that may be negative refuses.** One that straddles
    /// zero comes back `Trv` (the backend roots its non-negative part
    /// and records the domain miss), and one wholly below zero comes
    /// back empty; a refused radicand stays refused. Where an outside
    /// fact makes the radicand non-negative — Lagrange's identity, real
    /// principal curvatures — that fact is stated first with
    /// [`Certification::clamped_to`]`(0.0, f64::INFINITY)`, which keeps
    /// the radicand's decoration; the root itself never clamps.
    ///
    /// An upper bound on the root is [`Certification::mag`] of it
    /// (`NaN` for a refusal; the root's lower end is never negative).
    #[must_use]
    fn sqrt(self) -> Self;
}

impl Interval {
    /// The one body of [`Certification::clamped_to`] and
    /// [`Certification::meet`]: the backend's `intersection` with
    /// `window`, re-read through `from_bounds` (so an empty or
    /// infinity-only meet refuses) and capped at `dec`.
    fn narrowed_to(self, window: DInterval, dec: Decoration) -> Self {
        if !self.is_certified() {
            return Self::refused();
        }
        let meet = self.0.intersection(window);
        Self(DInterval::from_bounds(meet.lo(), meet.hi()).with_dec_capped(dec))
    }
}

/// Raw `f64` comparisons inside these bodies are scalar-implementation
/// code (Q1's allowance, as in [`Real::min`] at `f64`): the endpoints are
/// concrete structure, and there is no `T` here.
impl Certification for Interval {
    fn refused() -> Self {
        Self(DInterval::nai())
    }

    fn point(x: f64) -> Self {
        // from_f64: concrete — Certification's point at Interval: the f64 it is handed, exactly
        <Interval as Real>::from_f64(x)
    }

    fn zero() -> Self {
        <Self as Real>::zero()
    }

    fn one() -> Self {
        <Self as Real>::one()
    }

    fn hull(a: Self, b: Self) -> Self {
        if !a.is_certified() || !b.is_certified() {
            return Self::refused();
        }
        Self(a.0.hull(b.0))
    }

    fn clamped_to(self, lo: f64, hi: f64) -> Self {
        if lo.is_nan() || hi.is_nan() {
            return Self::refused();
        }
        self.narrowed_to(DInterval::from_bounds(lo, hi), self.0.decoration())
    }

    fn meet_sound(self, other: Self) -> Self {
        match (self.is_certified(), other.is_certified()) {
            (true, true) => {
                let met = <Self as Certification>::meet(self, other);
                debug_assert!(
                    met.is_certified(),
                    "two certified enclosures of one value are disjoint: {self:?} and {other:?}"
                );
                met
            }
            (true, false) => self,
            (false, true) => other,
            (false, false) => Self::refused(),
        }
    }

    fn meet(self, other: Self) -> Self {
        if !other.is_certified() {
            return Self::refused();
        }
        let weaker = if other.0.decoration() < self.0.decoration() {
            other.0.decoration()
        } else {
            self.0.decoration()
        };
        self.narrowed_to(other.0, weaker)
    }

    fn between(x: Self, y: Self, lambda: Self) -> Self {
        if !x.is_certified() || !y.is_certified() {
            return Self::refused();
        }
        // The clamp hands back any finite certified ratio within `[0, 1]`
        // unchanged; this skips it for the ones strictly inside.
        let inside = lambda.is_certified() && lambda.0.lo() > 0.0 && lambda.0.hi() < 1.0;
        let lambda = if inside {
            lambda
        } else {
            lambda.clamped_to(0.0, 1.0)
        };
        if !lambda.is_certified() {
            return Self::refused();
        }
        let (from, to, t) = if lambda.0.lo() + lambda.0.hi() <= 1.0 {
            (x, y, lambda)
        } else {
            (y, x, <Self as Certification>::one() - lambda)
        };
        // An exact end ratio is the nearer source itself: the corners
        // and the meet would return it bit for bit, at the weakest
        // decoration of the three arguments.
        if t.0.lo() == 0.0 && t.0.hi() == 0.0 {
            let weakest = [x, y, lambda]
                .iter()
                .map(|v| v.0.decoration())
                .min()
                .unwrap_or_else(|| from.0.decoration());
            return Self(from.0.with_dec_capped(weakest));
        }
        let rest = <Self as Certification>::one() - t;
        // Each corner twice, met: the monotone lerp and the convex form
        // enclose the same corner range, and either can be the narrower.
        let corner = |a: f64, b: f64| {
            let (a, b) = (Self::point(a), Self::point(b));
            (a + (b - a) * t).meet(a * rest + b * t)
        };
        let low = corner(from.0.lo(), to.0.lo());
        // Two point sources have one corner.
        let corners = if from.0.lo() == from.0.hi() && to.0.lo() == to.0.hi() {
            low
        } else {
            Self::hull(low, corner(from.0.hi(), to.0.hi()))
        };
        corners.meet(Self::hull(x, y))
    }

    fn contains(self, x: f64) -> bool {
        self.is_certified() && self.0.contains(x)
    }

    fn width(self) -> f64 {
        if !self.is_certified() {
            return f64::NAN;
        }
        let (lo, hi) = (self.0.lo(), self.0.hi());
        if lo == hi {
            return 0.0;
        }
        (hi - lo).next_up()
    }

    fn mag(self) -> f64 {
        if !self.is_certified() {
            return f64::NAN;
        }
        let (a, b) = (self.0.lo().abs(), self.0.hi().abs());
        if a > b { a } else { b }
    }

    fn sqr(self) -> Self {
        Real::powi(self, 2)
    }

    fn powi(self, n: i32) -> Self {
        Real::powi(self, n)
    }

    fn sqrt(self) -> Self {
        Real::sqrt(self)
    }
}

/// The certification doors' own rows: every door refuses a value that
/// is not certified, whatever its endpoints say.
#[cfg(test)]
mod certification_door_tests {
    use super::{Certification, Interval};
    use crate::real::Bounds;
    use crate::test_support::RawEnds as _;

    fn ri(lo: f64, hi: f64) -> Interval {
        Interval::from_bounds(lo, hi)
    }

    /// **At an exact dyadic ratio the step rounds once.** With point
    /// sources and `Λ = ½`, `x·½` and `y·½` are exact, so the convex form
    /// rounds once, at the sum; the monotone corner `x + (y − x)·½`
    /// rounds at the difference too. The ratio is a point, so the door
    /// meets the corner with its convex form and is never wider than
    /// that one rounding. Asserted over a drawn grid of pairs, and the
    /// probe's power with it: on some pairs the monotone corner alone is
    /// wider. Red under the convex meet dropped.
    #[test]
    fn a_dyadic_point_ratio_rounds_once() {
        let half = Interval::point(0.5);
        let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut draw = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            #[allow(clippy::cast_precision_loss)]
            let u = (s >> 11) as f64 / (1u64 << 53) as f64;
            2.0 * u - 1.0
        };
        let mut pairs = vec![(0.489_999_999_999_999_94, -0.21), (0.1, 0.7)];
        pairs.extend((0..2_000).map(|_| (draw(), draw())));
        let mut lerp_wider = 0;
        for (x, y) in pairs {
            let (xi, yi) = (Interval::point(x), Interval::point(y));
            let got = Interval::between(xi, yi, half);
            let convex = xi * half + yi * half;
            assert!(
                convex.lo() <= got.lo() && got.hi() <= convex.hi(),
                "between({x:e}, {y:e}, ½) = {got:?}, wider than its one rounding {convex:?}"
            );
            let lerp = xi + (yi - xi) * half;
            if got.width() < lerp.width() {
                lerp_wider += 1;
            }
        }
        assert!(lerp_wider > 0, "no pair where the second rounding shows");
    }

    /// **At a thin interval ratio the convex form can be the narrower
    /// corner.** A pinned draw of the equivalence probe (point sources,
    /// a knot-quotient ratio two ulps wide): the monotone corner alone
    /// reads `[0.008486841064675565, 0.008486841064675898]`, the convex
    /// form `x·(1 − Λ) + y·Λ` ends 0.008486841064675843, a sixth
    /// narrower. Red when the convex meet is skipped at an interval ratio.
    #[test]
    fn a_thin_interval_ratio_takes_the_narrower_corner() {
        let (x, y) = (
            Interval::point(0.569_312_807_232_765_6),
            Interval::point(-0.684_852_236_318_085_1),
        );
        let lambda = ri(0.447_170_784_301_444_97, 0.447_170_784_301_445_1);
        let got = Interval::between(x, y, lambda);
        let convex = x * (Interval::point(1.0) - lambda) + y * lambda;
        let lerp = x + (y - x) * lambda;
        assert!(
            convex.lo() <= got.lo() && got.hi() <= convex.hi(),
            "{got:?} not within the convex corner {convex:?}"
        );
        assert!(
            got.width() < lerp.width(),
            "{got:?} no narrower than the monotone corner alone {lerp:?}"
        );
    }

    #[test]
    fn construction_poison_paths() {
        assert!(!Interval::point(f64::NAN).is_certified());
        assert!(!Interval::point(f64::INFINITY).is_certified());
        assert!(!Interval::point(f64::NEG_INFINITY).is_certified());
        assert!(!ri(1.0, 0.0).is_certified());
        assert!(!ri(f64::NAN, 1.0).is_certified());
        assert!(!ri(0.0, f64::NAN).is_certified());
        assert!(ri(f64::MAX, f64::INFINITY).is_certified());
        assert!(ri(f64::NEG_INFINITY, f64::MIN).is_certified());
        // Brackets that contain no real number at all.
        assert!(!ri(f64::INFINITY, f64::INFINITY).is_certified());
        assert!(!ri(f64::NEG_INFINITY, f64::NEG_INFINITY).is_certified());
        assert!(!ri(f64::INFINITY, f64::NEG_INFINITY).is_certified());
        assert!(ri(f64::NEG_INFINITY, f64::INFINITY).width().is_infinite());
        assert!(Interval::point(0.0).contains(0.0));
        assert!(!Interval::refused().contains(0.0));
        assert!(!Interval::point(0.0).contains(f64::NAN));
    }

    #[test]
    fn poison_flows_through_every_op() {
        let p = Interval::refused();
        let x = ri(1.0, 2.0);
        for r in [p + x, x + p, p - x, x - p, p * x, x * p, p / x, x / p, -p] {
            assert!(!r.is_certified());
        }
        assert!(!p.powi(0).is_certified(), "NaN^0 is not 1");
        assert!(!p.powi(3).is_certified());
        assert!(!p.sqr().is_certified());
        assert!(!Interval::hull(p, x).is_certified());
        assert!(p.width().is_nan());
        assert!(p.mag().is_nan());
    }

    /// The hull's refusing guard, where it differs from the backend's
    /// hull. A `Trv` operand is refused either way (the backend's hull
    /// carries the minimum decoration); an EMPTY one is not — the backend
    /// treats the empty set as a hull identity, so without the guard
    /// `hull(∅, x)` is `x`, certified, and a refused member has vanished.
    #[test]
    fn hull_refuses_an_empty_operand_the_backend_would_absorb() {
        let x = ri(1.0, 2.0);
        let empty = x / Interval::zero();
        assert!(!empty.is_certified(), "{empty:?}");
        assert!(!Interval::hull(empty, x).is_certified());
        assert!(!Interval::hull(x, empty).is_certified());
        let trv = ri(-2.0, -1.0) / ri(0.0, 1.0);
        assert!(!Interval::hull(trv, x).is_certified());
    }

    /// `meet`'s three rules, each on the branch that carries it.
    #[test]
    fn the_meet_refuses_a_refused_or_disjoint_pair_and_keeps_the_weaker_decoration() {
        let x = ri(1.0, 3.0);
        let p = Interval::refused();
        assert!(!p.meet(x).is_certified(), "refused receiver");
        assert!(!x.meet(p).is_certified(), "refused argument");

        let disjoint = x.meet(ri(4.0, 5.0));
        assert!(
            !disjoint.is_certified(),
            "an empty meet refuses: {disjoint:?}"
        );
        let touching = x.meet(ri(3.0, 5.0));
        assert!(touching.is_certified(), "{touching:?}");
        assert!(touching.lo() == 3.0 && touching.hi() == 3.0, "{touching:?}");

        // `x` is `Com`; an unbounded bracket is at best `Dac`. The meet
        // is bounded, so without the cap it would read `Com` again.
        let unbounded = ri(2.0, f64::INFINITY);
        assert!(
            x.0.decoration() > unbounded.0.decoration(),
            "{x:?} {unbounded:?}"
        );
        for m in [x.meet(unbounded), unbounded.meet(x)] {
            assert!(m.lo() == 2.0 && m.hi() == 3.0, "{m:?}");
            assert!(
                m.0.decoration() == unbounded.0.decoration(),
                "the minimum: {m:?}"
            );
        }
    }

    /// `meet_sound`'s four arms: both certified meet, either one alone
    /// stands, whichever argument it is, and neither refuses, a `Trv`
    /// bracket with finite ends included.
    #[test]
    fn the_sound_meet_keeps_whichever_side_certifies() {
        let (x, y) = (ri(1.0, 3.0), ri(2.0, 5.0));
        let m = x.meet_sound(y);
        assert!(m.is_certified() && m.lo() == 2.0 && m.hi() == 3.0, "{m:?}");
        let p = Interval::refused();
        let trv = ri(-2.0, -1.0) / ri(0.0, 1.0);
        for bad in [p, trv] {
            for (got, which) in [(x.meet_sound(bad), "first"), (bad.meet_sound(x), "second")] {
                assert!(
                    got.is_certified() && got.lo() == 1.0 && got.hi() == 3.0,
                    "the certified {which} side stands: {got:?}"
                );
            }
        }
        for (a, b) in [(p, p), (trv, p), (p, trv), (trv, trv)] {
            let got = a.meet_sound(b);
            assert!(
                got.0.is_nai(),
                "neither certified refuses as NaI: {a:?} {b:?} -> {got:?}"
            );
        }
    }

    #[test]
    fn division_refuses_zero_straddling_divisors() {
        let x = ri(1.0, 2.0);
        for d in [ri(-1.0, 1.0), ri(0.0, 1.0), ri(-1.0, 0.0), ri(0.0, 0.0)] {
            assert!(!(x / d).is_certified(), "divisor touching zero must refuse");
        }
        assert!((x / ri(1.0, 2.0)).is_certified());
        assert!((x / ri(-2.0, -1.0)).is_certified());
        // Negative powers inherit the refusal.
        assert!(!ri(-1.0, 1.0).powi(-1).is_certified());
    }

    /// The shape a NaN-endpoint poison rule cannot see: the refusal is
    /// in the decoration and the endpoints are real numbers, so every
    /// consumer comparing one side has to ask `is_certified()` first.
    #[test]
    fn a_refusal_can_carry_real_endpoints() {
        let q = ri(-2.0, -1.0) / ri(0.0, 5e-324);
        assert!(!q.is_certified());
        assert!(q.lo().is_finite() || q.hi().is_finite(), "{q:?}");
        // The whole hazard in one line: the comparison a consumer writes
        // is TRUE on a value that refuses.
        assert!(q.hi() < 0.0, "{q:?}");
        // And a finite one, through a multiply that annihilates the
        // unbounded side.
        let f = (ri(-2.0, -1.0) / ri(-1.0, 1.0)) * Interval::zero();
        assert!(!f.is_certified());
        assert!(f.lo() == 0.0 && f.hi() == 0.0, "{f:?}");
    }

    #[test]
    fn ops_contain_the_true_result_and_widen_outward() {
        // 0.1 + 0.2 is inexact at f64; the bracket must contain both the
        // RN result and the exact sum.
        let s = Interval::point(0.1) + Interval::point(0.2);
        assert!(s.contains(0.1 + 0.2));
        assert!(s.lo() < 0.1 + 0.2 && 0.1 + 0.2 < s.hi());
        let q = Interval::point(1.0) / Interval::point(3.0);
        assert!(q.contains(1.0 / 3.0) && q.lo() < q.hi());
        let m = ri(-2.0, 3.0) * ri(-5.0, 7.0);
        assert!(m.lo() <= -15.0 && m.hi() >= 21.0);
    }

    #[test]
    fn even_powers_of_straddling_enclosures_keep_lower_bound_zero() {
        // The zero-straddling-square lesson.
        let x = ri(-3.0, 2.0);
        assert!(x.sqr().lo() == 0.0 && x.sqr().hi() >= 9.0);
        for n in [2, 4, 6, 8, 10, 12] {
            let p = x.powi(n);
            assert!(p.lo() == 0.0, "x^{n} lower bound {} != 0", p.lo());
            assert!(p.hi() >= 3.0f64.powi(n));
        }
        // The independent-factor product is exactly the trap avoided.
        assert!((x * x).lo() < 0.0, "plain Mul is the trap sqr avoids");
        // Odd powers keep the sign structure.
        assert!(x.powi(3).lo() <= -27.0 && x.powi(3).hi() >= 8.0);
        // A zero factor annihilates exactly: the backend's corner
        // convention answers `0 · x = 0`, with no pad to clamp back.
        let z = Interval::zero() * ri(-1e300, 1e300);
        assert!(z.lo() == 0.0 && z.hi() == 0.0);
    }

    #[test]
    fn powi_edges() {
        let x = ri(2.0, 3.0);
        assert!(x.powi(0).contains(1.0) && x.powi(0).width() == 0.0);
        assert!(x.powi(1).lo() == 2.0 && x.powi(1).hi() == 3.0);
        assert!(x.powi(-2).contains(1.0 / 9.0) && x.powi(-2).contains(0.25));
        // i32::MIN must not overflow the exponent: the magnitude goes
        // through `unsigned_abs`, and the overflowed positive power is
        // the honest `[MAX, +inf]` rather than a refusal, so its
        // reciprocal is a finite underflowed bracket of zero.
        let tiny = x.powi(i32::MIN);
        assert!(tiny.is_certified(), "{tiny:?}");
        assert!(tiny.contains(0.0) && tiny.hi() < 1e-300, "{tiny:?}");
    }

    /// The root's three rows: a refused radicand stays refused (the
    /// `Trv` ones with real endpoints included, one of them over a
    /// non-negative bracket), a radicand that may be
    /// negative refuses — straddling or wholly below zero — unless an
    /// outside fact clamps it first, and a representable root takes no
    /// outward step.
    #[test]
    fn sqrt_refuses_what_it_cannot_root_and_is_tight_where_exact() {
        let trv = ri(-2.0, -1.0) / ri(0.0, 1.0);
        assert!(trv.lo().is_finite() || trv.hi().is_finite(), "{trv:?}");
        // The C9 hazard: a refusal whose endpoints are an ordinary
        // non-negative radicand, which a root that re-minted its bracket
        // from the endpoints would certify.
        let trv_rootable = ri(-1.0, 16.0).sqrt() + Interval::one();
        assert!(
            !trv_rootable.is_certified() && trv_rootable.lo() >= 1.0 && trv_rootable.hi() <= 5.5,
            "{trv_rootable:?}"
        );
        for refused in [Interval::refused(), trv, trv_rootable] {
            let r = refused.sqrt();
            assert!(!r.is_certified(), "refused in, refused out: {r:?}");
            assert!(r.mag().is_nan(), "no upper bound read off a refusal: {r:?}");
        }

        let straddle = ri(-1e-300, 4.0);
        let r = straddle.sqrt();
        assert!(!r.is_certified(), "a straddling radicand refuses: {r:?}");
        assert!(
            !ri(-4.0, -1.0).sqrt().is_certified(),
            "a negative radicand refuses"
        );
        let clamped = straddle.clamped_to(0.0, f64::INFINITY).sqrt();
        assert!(clamped.is_certified(), "{clamped:?}");
        assert!(clamped.lo() == 0.0 && clamped.hi() == 2.0, "{clamped:?}");

        for (sq, root) in [
            (4.0, 2.0),
            (0.0, 0.0),
            (0.25, 0.5),
            (2f64.powi(100), 2f64.powi(50)),
        ] {
            let r = Interval::point(sq).sqrt();
            assert!(
                r.is_certified() && r.lo() == root && r.hi() == root,
                "√{sq} = {root} exactly: {r:?}"
            );
        }
        let two = Interval::point(2.0).sqrt();
        assert!(
            two.lo() < two.hi() && two.contains(2.0f64.sqrt()),
            "{two:?}"
        );
    }

    /// The crossing carries the scalar's refusal in the decoration and
    /// its endpoints unchanged: an uncertified scalar is refused here
    /// without becoming a NaN bracket.
    #[test]
    fn the_crossing_carries_the_refusal_in_the_decoration() {
        assert!(Interval::from_certified(1.5).is_certified());
        assert!(!Interval::from_certified(f64::NAN).is_certified());
        let crossed = Interval::from_certified(2.0f64);
        assert!(crossed.lo() == 2.0 && crossed.hi() == 2.0);
    }
}
