//! **Certified control-hull bounds on a NURBS patch's partials**, per
//! knot-span cell — the surface-side companion of
//! [`geom_core::spline::hull`]'s scalar span hulls.
//!
//! # The convexity fact, one dimension up
//!
//! For a NON-RATIONAL tensor-product B-spline
//! `S(u,v) = Σᵢⱼ Nᵢ(u)·Nⱼ(v)·Pᵢⱼ`, every partial is itself a
//! tensor-product B-spline whose coefficient net comes from knot
//! differencing per direction (The NURBS Book Eq. 3.24 — exactly
//! [`geom_core::spline::net::TensorCoeffs::diff_u`], which is
//! [`geom_core::spline::SplineCoeffs::derivative_coeffs`] iterated across the
//! net's lines; that iteration is the ONE spelling, here and in every
//! other tensor consumer). Both
//! bases are nonnegative partitions of unity, so on a knot-span cell
//! every value of a partial is a convex combination of the derived
//! coefficients active there and lies in their **signed** hull.
//!
//! # One reading
//!
//! Every cell reports **signed componentwise enclosures**
//! ([`PatchCell::s_u`] … [`PatchCell::s_vv`]) of the DESCRIBED patch
//! — on both arms and with no carve-out, because the cut or the
//! refinement an arm performs is itself part of the enclosure
//! ([`PatchCell`], "What the enclosure encloses"). An inf-side consumer
//! needs them as such — a magnitude sup cannot bound `‖S_u × S_v‖`
//! from below, because the cross product's sign structure is exactly
//! the information a magnitude throws away — and a sup-side consumer
//! reads a vector magnitude off them with
//! [`norm_sq`], whose
//! `√hi` is a sup bound on the norm.
//!
//! **The signed reading is the only one**: a consumer wanting a
//! magnitude takes `norm_sq` of a signed enclosure and never a
//! magnitude recurrence.
//!
//! # The rational arm
//!
//! A RATIONAL patch's partials are quotients with polynomial
//! numerators — `S_u = Ã_u/W²` and `S_u × S_v = M̃/W³` at the first
//! order, `S_uu`, `S_uv`, `S_vv` as `M/W³` at the second — and the
//! arm reads every one of them from one statement
//! ([`geom_core::spline::derivative`], "The surface statement" and
//! "The second order"), a [`PatchCell`]'s through
//! [`geom_core::spline::cell_second_quotients_and_ruled`] and
//! [`chart_sups`]' partials alone through
//! [`geom_core::spline::cell_second_quotients`]: on each exact dyadic
//! piece of a span cell,
//! numerator and denominator are raised to one degree, and the
//! quantity is a convex combination of the coefficient ratios
//! `m_k/b_k`. So per piece:
//!
//! - each coordinate lies between its least and greatest ratio — the
//!   signed enclosures [`PatchCell::s_u`] … [`PatchCell::s_vv`]
//!   ([`QuotientPiece::coordinate_range`]);
//! - the norm is at most the largest `‖m_k‖/b_k` —
//!   [`PatchCell::s_u_sup`], [`PatchCell::s_v_sup`],
//!   [`PatchCell::m_sup`];
//! - the area's norm is at least the distance from zero to the ratios'
//!   convex hull — [`PatchCell::m_inf`], read by [`hull_norm_inf`].
//!
//! The cells are those pieces, [`RATIONAL_CERT_SPLITS`] per span
//! direction, halved from the cell's quotients in interval arithmetic,
//! restriction being exact in ℝ, so what the cells enclose is the
//! described patch; there is no refined net on this arm.
//!
//! # Conservatism
//!
//! The answer is a bound, not an estimate. Its slack is the spread of
//! the coefficient ratios over a piece, which shrinks with the piece;
//! extreme weight ratios widen it. The cost is only how finely a
//! consumer must subdivide; the bound is never wrong.
//!
//! # Refusal (fail-loud, D4 ¶2)
//!
//! Structural refusals are typed ([`PatchBoundError`]); arithmetic
//! failures are refusals, and a refused hull fails every `≤ ε`
//! comparison it reaches.
//!
//! **No table of binomials refuses a degree.** Every quotient here is an
//! exact Bernstein product or an enclosure of one
//! (`geom_core::spline::derivative`'s module docs, "Binomials"). A high
//! degree costs time, and a rational patch whose degrees and spans ask too
//! much of it refuses typed for that ([`PatchBoundError::TooCostly`]).
//!
//! **A wide weight spread at a high degree can refuse.** The
//! weight power's coefficients are interval enclosures, and a spread
//! wide enough at a high enough degree lets the rounding of their
//! products reach zero (`geom_core::spline::derivative`'s module docs,
//! "Binomials, and what refuses", which says why where is not pinned): the
//! quotient then does not certify, its sups
//! read `NaN` and its boxes refused, and every consumer's `≤ ε` check
//! refuses the face.

use geom_core::Bounds;
use std::borrow::Cow;
use std::ops::RangeInclusive;
use std::sync::{Arc, LazyLock, Mutex};

#[cfg(test)]
use crate::recourse::{NARROW_SPAN, NARROW_SPAN_RECOURSE};
use geom::surfaces::NurbsSurface;
use geom_core::interval::certification::Certification;
use geom_core::interval::{
    Interval, certified_hi, certified_lo, cross, max_bound, norm_sq, norm_sup,
};
use geom_core::linalg::min_norm::hull_norm_inf;
use geom_core::scalar_map::Included as _;
use geom_core::spline::net::{TensorChannels, TensorCoeffs, TensorNet};
use geom_core::spline::weight_scale::{unit_scale_exact, unit_scaled};
use geom_core::spline::{
    C1Break, CellAxis, CellBlock, CellQuotients, CellSecondQuotients, Derived, KnotVector,
    QuotientPiece, Span, cell_second_quotients, cell_second_quotients_and_ruled,
    polynomial_area_pieces,
};

use crate::memo::Memo;

/// The fixed piece count of the RATIONAL arm: every nonempty span of
/// every direction is read on this many equal pieces (module docs).
/// **Certificate resolution** (`crates/mesh/README.md`): it sets how
/// tight the rational bound is, and sizes no mesh directly. A
/// CONSTANT (D9: structure, never a data-dependent iteration), and this
/// arm's own: `geom::curves`' rational meters count their pieces by
/// their own constant, which prices one curve bound against the
/// refusal frontier its own tests pin, while this one prices the
/// per-cell partial readings every [`patch_cells`] consumer reads.
/// Cutting is exact in ℝ, so it changes no geometry; it only narrows
/// each piece's spread of coefficient ratios.
// work-bound: unspendable — every piece is read, and how tight the bound is turns on how many
pub const RATIONAL_CERT_SPLITS: usize = 16;

/// A typed refusal of the patch-bound assembly (fail-loud). Each
/// carries the prose its consumers print, so a lifted consumer's
/// message is this module's message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// The variant roster `topo`'s sample list and this module's tests
// iterate (this crate's `test-support` feature, or its own test build):
// fieldless, so the enum is its own discriminant.
#[cfg_attr(any(test, feature = "test-support"), derive(strum::EnumIter))]
pub enum PatchBoundError {
    /// A degree-0 direction — a degenerate patch description: a
    /// degree-0 locus is a step function rather than a surface
    /// direction, and the form is a designed absence.
    DegreeZero,
    /// A degree-1 direction carrying interior knots: a C⁰ crease. The
    /// interpolation Taylor bound needs C¹.
    Degree1Crease,
    /// A direction whose interior multiplicity equals its degree: a
    /// C⁰ crease. The interpolation Taylor bound needs C¹.
    Crease,
    /// A rational description with a non-positive or non-finite
    /// weight — the convex-combination licence every hull fact rests
    /// on never held. Supplying strictly positive weights lets the face
    /// certify through the rational arm; the door that mints a NURBS
    /// surface refuses these already, so a face reaching this bound
    /// carrying one is also a finding.
    NonPositiveWeight,
    /// A rational patch whose degrees and knot spans take too long to
    /// bound ([`TooCostly`]): a limit of time, and of nothing the bound can
    /// show.
    TooCostly,
    /// A refinement's knot-insertion chain refused: the narrow-span
    /// decision ([`NARROW_SPAN`](crate::recourse::NARROW_SPAN)), as [`Self::DerivedKnots`] is.
    RefinementFailed,
    /// A refined direction whose first derivative is discontinuous, a
    /// multiplicity the C¹ gate never saw: the narrow-span decision
    /// ([`NARROW_SPAN`](crate::recourse::NARROW_SPAN)), as [`Self::RefinementFailed`] is. The answer
    /// is a typed refusal, never a second partial read as zero.
    DerivedKnots,
    /// A knot that is an enclosure wider than a point: a part of a span is
    /// read between two numbers, and its span has none ([`Parts`]).
    WideKnots,
}

/// **The work of the quotient statement on a rational patch** of degrees
/// `(p, q)` and `cells` span cells, as a solid with such a wall spends it
/// from its bounds to its checked volume: `cells·P·Q·(P + 3Q)`, with
/// `P = p + 1` and `Q = q + 1`. The restrictions of a hull's rows are most
/// of it, over lines of `Q` and of `P` coefficients, and the `v` lines are
/// cut again for every part of `u`.
///
/// **Measured** (release, the import of a solid with one elliptic wall, over
/// some twenty walls from (29, 1) to (100, 1) and (29, 29), and up to
/// sixteen span cells): 0.3 to 0.7 ms of CPU a unit, and to 1.2 ms on a
/// slower machine at up to 44.
fn quotient_work(p: usize, q: usize, cells: usize) -> usize {
    let (p, q) = (p.saturating_add(1), q.saturating_add(1));
    cells
        .saturating_mul(p)
        .saturating_mul(q)
        .saturating_mul(p.saturating_add(q.saturating_mul(3)))
}

/// The most work ([`quotient_work`]) the statement is read at: some ten
/// to thirty seconds of CPU, by the machine and the shape. The first Bézier
/// walls past it are of degree (101, 1), (24, 13) and (17, 17).
// work-bound: unsettled — the mesh, the fit and the quadrature refuse, and a body at rest stands on the edge left unread (work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on)
const QUOTIENT_WORK_MAX: usize = 22_000;

/// **A rational patch the quotient statement is not read on, for its
/// time**: its degrees, its span cells and its work, past the most that is
/// spent. No bound fails there and no table ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooCostly {
    /// The patch's degrees in `u` and `v`.
    pub degrees: (usize, usize),
    /// Its knot spans, `u` by `v`.
    pub spans: (usize, usize),
}

/// What the patch is: "a rational spline face of degree 29 by 29 takes too
/// long".
impl core::fmt::Display for TooCostly {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let ((p, q), (m, n)) = (self.degrees, self.spans);
        write!(f, "a rational spline face of degree {p} by {q}")?;
        if (m, n) != (1, 1) {
            write!(f, ", in {m} by {n} knot spans,")?;
        }
        f.write_str(" takes too long")
    }
}

impl TooCostly {
    /// What the caller can do: a lower degree, and fewer spans where the
    /// patch has several.
    #[must_use]
    pub fn recourse(&self) -> &'static str {
        if self.spans == (1, 1) {
            "state the face at lower degrees"
        } else {
            "state the face at lower degrees, or as several faces of fewer knot spans each"
        }
    }

    /// The one stop on what the statement costs on a patch of the degree
    /// and the breakpoints' count given for each direction. A reader whose
    /// products
    /// stand at `raise` times the degree spends whatever a patch asks while
    /// they stay within the exact binomials' degree (56): what a wall of
    /// ordinary degree costs is its spans', which are the model's own.
    ///
    /// The spans counted are the whole patch's, also for a face that covers
    /// a few of them: such a face can stop here for work it would not ask.
    ///
    /// # Errors
    ///
    /// The patch, where its work passes [`QUOTIENT_WORK_MAX`] and a product
    /// passes that degree.
    pub(crate) fn check(
        (p, breaks_u): (usize, usize),
        (q, breaks_v): (usize, usize),
        raise: usize,
    ) -> Result<(), Self> {
        let spans = (breaks_u.saturating_sub(1), breaks_v.saturating_sub(1));
        let ordinary =
            raise.saturating_mul(p.max(q)) <= geom_core::spline::pieces::BINOMIAL_EXACT_MAX;
        if ordinary || quotient_work(p, q, spans.0.saturating_mul(spans.1)) <= QUOTIENT_WORK_MAX {
            Ok(())
        } else {
            Err(Self {
                degrees: (p, q),
                spans,
            })
        }
    }
}

impl PatchBoundError {
    /// The refusal's prose — one spelling, shared by every consumer
    /// that reports a patch-bound refusal in its own error type.
    pub fn note(self) -> &'static str {
        match self {
            Self::DegreeZero => {
                "NURBS face of degree 0 in one direction, which is a step rather than a \
                 surface. Recourse: describe that direction at degree 1 or above"
            }
            Self::Degree1Crease => {
                "NURBS face of degree 1 with a sharp crease inside it. Recourse: split the \
                 face at the crease"
            }
            Self::Crease => {
                "NURBS face with a sharp crease inside it. Recourse: split the face at the \
                 crease"
            }
            Self::TooCostly => {
                "rational NURBS face whose degrees and knot spans together take too long to \
                 bound. Recourse: describe the face at lower degrees, or, where it has \
                 several knot spans, as a face for each few of them"
            }
            Self::NonPositiveWeight => {
                "rational NURBS face with a non-positive or non-finite weight, which \
                 describes no valid surface. Recourse: supply strictly positive, finite weights"
            }
            Self::RefinementFailed | Self::DerivedKnots => concat!(
                "NURBS face with ",
                crate::recourse::narrow_span!(),
                " for bounding. ",
                crate::recourse::narrow_span_recourse!()
            ),
            Self::WideKnots => {
                "NURBS face whose knots are ranges and not single numbers, which is read \
                 only at single numbers. Recourse: describe the face at one value of its \
                 parameters"
            }
        }
    }
}

impl core::fmt::Display for PatchBoundError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.note())
    }
}

impl core::error::Error for PatchBoundError {}

/// One knot-span cell's certified bounds on the patch's partials, with
/// the UV rectangle they hold on.
///
/// # What the enclosure encloses
///
/// **The DESCRIBED patch, on both arms, with no carve-out.** Where
/// the integral arm refines it inserts knots into certification
/// enclosures of the described net
/// ([`geom_core::spline::net::TensorNet::refine_u`]), each Boehm ratio
/// an outward-rounded quotient of the knots it is made of, so the
/// insertion widens like every later step instead of rounding the net
/// to a nearby one; the rational arm cuts its pieces from the described
/// net the same way (module docs, "The rational arm").
///
/// That makes a STRUCTURAL predicate sound to read off these cells. A
/// component whose true value is identically zero comes back as an
/// enclosure CONTAINING zero on every cell, which is what a
/// `contains(0)` or an exact-sign test needs and what a bound on a
/// nearby patch could never give. The witnessed case is a quarter
/// cylinder's `S_vv`: degree 1 in `v` with the weights CONSTANT along
/// `v` and the control points affine in it, which together make the
/// described surface affine in `v`. Degree 1 alone does not — a
/// degree-1 direction whose weights vary is a Möbius
/// reparameterization and genuinely curves in parameter, as the module
/// header says of the cross terms.
///
/// What it costs is width, and the width is the honest one: an
/// enclosure says what the arithmetic it was formed in can say. On
/// that ruled face the quotient's coefficients of `S_vv` are exact
/// zeros, so the zero reads as one; a reading formed through more
/// arithmetic would carry its rounding as dust around zero. A consumer
/// asking whether zero is in there gets the right answer either way.
#[derive(Clone, Copy, Debug)]
pub struct PatchCell {
    /// The cell's `u` extent, `[lo, hi]`.
    pub u: (f64, f64),
    /// The cell's `v` extent, `[lo, hi]`.
    pub v: (f64, f64),
    /// Signed componentwise enclosure of `S_u` on the cell — of the
    /// DESCRIBED patch (see the type's docs, "What the enclosure
    /// encloses").
    pub s_u: [Interval; 3],
    /// Signed componentwise enclosure of `S_v` on the cell.
    pub s_v: [Interval; 3],
    /// Signed componentwise enclosure of `S_uu` on the cell.
    pub s_uu: [Interval; 3],
    /// Signed componentwise enclosure of `S_uv` on the cell.
    pub s_uv: [Interval; 3],
    /// Signed componentwise enclosure of `S_vv` on the cell.
    pub s_vv: [Interval; 3],
    /// Certified upper bound on `‖S_u‖` over the cell, read from the
    /// Euclidean norms of coefficient VECTORS (D4 ¶2), so a rigid map
    /// moves it only by rounding: on the integral arm the derived
    /// control vectors active on the cell; on the rational arm the
    /// largest `‖ã_k‖/b_k` of the quotient `Ã_u/W²` on the piece
    /// (module docs, "The rational arm"). `NaN` when refused.
    pub s_u_sup: f64,
    /// Certified upper bound on `‖S_v‖` over the cell, read as
    /// [`Self::s_u_sup`] is.
    pub s_v_sup: f64,
    /// Certified upper bound on `‖S_u × S_v‖` over the cell, read from
    /// coefficient vectors as [`Self::s_u_sup`] is: on the integral arm
    /// the cross product of the two hulls of active derived control
    /// vectors, bounded about their centres; on the rational arm the
    /// largest `‖m̃_k‖/b_k` of the area quotient `M̃/W³`. `NaN` when
    /// refused.
    pub m_sup: f64,
    /// Certified LOWER bound on `‖S_u × S_v‖` over the cell: the area
    /// quotient's own floor (its ratio vectors' [`hull_norm_inf`]), on the
    /// rational arm `M̃/W³` on the piece and on the integral arm
    /// `A_u × A_v` over one, one piece per span cell
    /// ([`polynomial_area_pieces`]). `0.0` — the floor's conservative
    /// answer — when the reading does not certify, separates nothing
    /// from zero.
    pub m_inf: f64,
    /// The five partials `S_u, S_v, S_uu, S_uv, S_vv` on the cell, each
    /// as a [`Ball`] about its coefficient vectors' centre: the readings
    /// a vector-valued bound is formed from (DESIGN `[tolerance.residuals]`),
    /// where the signed boxes above are per coordinate and a rotation
    /// moves what they fold into a norm.
    pub balls: [Ball; 5],
    /// The cell's reading in the frame that does not vanish at a side the
    /// chart's ruling shrinks to a point at, on a piece of a span cell with
    /// one ([`DividedCell`]). `None` elsewhere, and where the pieces are not
    /// the quotient statement's.
    pub divided: Option<DividedCell>,
}

/// **A cell's readings with a vanishing ruling's factor divided out.**
/// Where a wall is ruled along a side that is one point, the partial along
/// the ruling vanishes there, and `S_u × S_v` with it, so a cell holding
/// the side bounds no normal and no curvature however fine it is. Dividing
/// that partial by its vanishing factor gives a frame of the same tangent
/// plane that need not vanish, and a principal curvature belongs to the
/// surface and not to the frame, so it is bounded off this frame's two
/// forms as off the chart's own
/// ([`geom_core::spline::cell_second_quotients_and_ruled`]).
#[derive(Clone, Copy, Debug)]
pub struct DividedCell {
    /// Upper and lower bounds on the norm of the frame's cross product,
    /// as [`PatchCell::m_sup`] and [`PatchCell::m_inf`] are on the
    /// chart's.
    pub area: (f64, f64),
    /// The frame's two vectors, in the order of `S_u` and `S_v`, whose
    /// tangent plane they span.
    pub frame: [Ball; 2],
    /// Three vectors whose parts along the normal are the frame's second
    /// form, in the order `uu, uv, vv`. Not the chart's second partials:
    /// the one between is off the mixed partial's share by a tangent.
    pub form: [Ball; 3],
}

/// **A vector enclosure as a ball**: every value lies within `reach` of
/// one exact centre, which `centre` encloses. Read from a list of
/// coefficient vectors whose convex hull holds the quantity, about the
/// mean of the coefficient vectors' midpoints ([`centre`]), so it is a
/// function of the vectors and a rotation moves it only by rounding.
/// `reach` is `NaN` when refused.
///
/// One type, not [`crate::ExtentBall`]: that one is a lever's extent over
/// points, generic over the scalar and built only inside this crate,
/// while this one carries the meters' algebra over a vector-valued
/// quantity ([`Self::dot`], [`Self::cross`], [`Self::norm_sq`]).
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    /// An enclosure of the exact centre: a point per coordinate where the
    /// centre is chosen (any finite centre is sound; [`Self::of_vectors`]
    /// takes the mean of the coefficient vectors' midpoints), and a
    /// rounding width where it is computed ([`Self::cross`]).
    pub centre: [Interval; 3],
    /// A certified upper bound on the distance of every value from
    /// `centre`.
    pub reach: f64,
}

impl Ball {
    /// The ball holding the convex hull of `vectors`; refused for none.
    #[must_use]
    pub fn of_vectors(vectors: &[[Interval; 3]]) -> Self {
        if vectors.is_empty() {
            return Self::refused();
        }
        let c = centre(vectors);
        let about: Vec<[Interval; 3]> = vectors
            .iter()
            .map(|v| [v[0] - c[0], v[1] - c[1], v[2] - c[2]])
            .collect();
        Self {
            centre: c,
            reach: vectors_norm_sup(&about),
        }
    }

    /// The ball of the exact zero vector.
    #[must_use]
    pub fn zero() -> Self {
        Self {
            centre: [Interval::zero(); 3],
            reach: 0.0,
        }
    }

    /// A refused ball: it bounds nothing.
    #[must_use]
    pub fn refused() -> Self {
        Self {
            centre: [Interval::zero(); 3],
            reach: f64::NAN,
        }
    }

    /// The ball holding a signed box, about its midpoint, out to its
    /// half-diagonal: for a test that holds only a box (a hand-built
    /// cell). Refused for a refused coordinate.
    #[cfg(test)]
    #[must_use]
    pub fn of_box(b: &[Interval; 3]) -> Self {
        use geom_core::test_support::RawEnds as _;
        if !b.iter().all(|x| x.is_certified()) {
            return Self::refused();
        }
        let centre = b.map(|x| Interval::point(geom_core::mid_param(x.lo(), x.hi())));
        let half: [Interval; 3] =
            core::array::from_fn(|k| Interval::point((b[k] - centre[k]).mag()));
        Self {
            centre,
            reach: norm_sup(&half),
        }
    }

    /// Whether the ball bounds anything: a finite reach and a finite,
    /// certified centre.
    #[must_use]
    pub fn is_certified(&self) -> bool {
        self.reach.is_finite() && self.centre.iter().all(|c| c.is_certified())
    }

    /// `‖centre‖`, enclosed.
    fn centre_norm(&self) -> Interval {
        (self.centre[0].sqr() + self.centre[1].sqr() + self.centre[2].sqr()).sqrt()
    }

    /// The dot product of every pair of values two balls hold:
    /// `a·b = c_a·c_b + c_a·η + δ·c_b + δ·η` with `‖δ‖ ≤ r_a`, `‖η‖ ≤ r_b`,
    /// so it lies within `‖c_a‖·r_b + r_a·‖c_b‖ + r_a·r_b` of `c_a·c_b`.
    /// Refused unless both balls certify.
    #[must_use]
    pub fn dot(&self, other: &Self) -> Interval {
        if !self.is_certified() || !other.is_certified() {
            return Interval::refused();
        }
        let (a, b) = (self, other);
        let cc = a.centre[0] * b.centre[0] + a.centre[1] * b.centre[1] + a.centre[2] * b.centre[2];
        let (ra, rb) = (Interval::point(a.reach), Interval::point(b.reach));
        let r = certified_hi(a.centre_norm() * rb + ra * b.centre_norm() + ra * rb);
        cc + Interval::from_bounds(-r, r)
    }

    /// `‖x‖²` over the ball: `[max(0, ‖c‖ − r)², (‖c‖ + r)²]`. Refused
    /// unless the ball certifies.
    #[must_use]
    pub fn norm_sq(&self) -> Interval {
        if !self.is_certified() {
            return Interval::refused();
        }
        let c = self.centre_norm();
        let r = Interval::point(self.reach);
        let lo = max_bound(certified_lo(c - r), 0.0);
        let hi = certified_hi(c + r);
        Interval::from_bounds(lo, hi).sqr()
    }

    /// The ball holding every cross product of two balls' values: centre
    /// `c_a × c_b`, reach `‖c_a‖·r_b + r_a·‖c_b‖ + r_a·r_b` (as
    /// [`Self::dot`]'s, the cross product being bilinear and `‖x × y‖ ≤
    /// ‖x‖·‖y‖`). Refused unless both balls certify.
    #[must_use]
    pub fn cross(&self, other: &Self) -> Self {
        if !self.is_certified() || !other.is_certified() {
            return Self::refused();
        }
        let [a0, a1, a2] = self.centre;
        let [b0, b1, b2] = other.centre;
        let (ra, rb) = (Interval::point(self.reach), Interval::point(other.reach));
        Self {
            centre: [a1 * b2 - a2 * b1, a2 * b0 - a0 * b2, a0 * b1 - a1 * b0],
            reach: certified_hi(self.centre_norm() * rb + ra * other.centre_norm() + ra * rb),
        }
    }
}

/// `n` with its weights at unit scale
/// ([`geom_core::spline::weight_scale::unit_scale_exact`]), or `n`
/// itself where that rescale is a no-op or would drop a bit. The
/// rescaled net describes the same surface; what it buys is range for
/// the weight powers the enclosures form (`w²` here, up to `w⁴` in
/// [`crate::offset_fit`]'s composite). Which arm reads a net is decided
/// on the DESCRIBED weights ([`NurbsSurface::constant_weight`]), before
/// this runs.
pub(crate) fn unit_scaled_weights(n: &NurbsSurface<f64>) -> Cow<'_, NurbsSurface<f64>> {
    let Some((_, scaled)) = unit_scale_exact(n.weights()) else {
        return Cow::Borrowed(n);
    };
    match NurbsSurface::new(
        n.knots_u_f64_interim().clone(),
        n.knots_v_f64_interim().clone(),
        n.control().to_vec(),
        scaled,
    ) {
        Ok(rescaled) => Cow::Owned(rescaled),
        Err(e) => unreachable!(
            "the door refused an exact power-of-two rescale of weights it admitted: {e}"
        ),
    }
}

/// **The per-cell certified bounds** on a described NURBS patch's
/// first and second partials (module docs).
///
/// Cell granularity is the arm's own: the integral arm reports the
/// raw knot-span cells, the rational arm each span cell's exact dyadic
/// pieces, [`RATIONAL_CERT_SPLITS`] per direction at most (module docs,
/// "The rational arm").
///
/// # Errors
///
/// [`PatchBoundError`] — a C⁰-creased or degree-0 direction, an
/// illegal rational description, a rational patch past the work
/// spent on one ([`PatchBoundError::TooCostly`]).
pub fn patch_cells(n: &NurbsSurface<f64>) -> Result<Vec<PatchCell>, PatchBoundError> {
    cells(&n.included())
}

/// **[`patch_cells`] of a patch over a box**: every coordinate of `n` a
/// bracket (a patch at `f64` read as points). The cells are formed from
/// the net in interval arithmetic, which is inclusion isotone, so each
/// cell's enclosure and bound holds of that cell of every patch whose net
/// lies in the brackets.
fn cells(n: &NurbsSurface<Interval>) -> Result<Vec<PatchCell>, PatchBoundError> {
    gate(n, false)?;
    if n.constant_weight().is_none() {
        rational_cells(n, RATIONAL_CERT_SPLITS)
    } else {
        integral_cells(n)
    }
}

/// [`patch_cells`] for a consumer that keeps its own reads off a C⁰
/// crease: the rational arm admits an interior knot of multiplicity
/// equal to the degree (degree ≥ 2), where [`check_direction`]
/// refuses one.
///
/// **Why the rational arm can, and the integral arm cannot.** The
/// rational arm reads each span cell's own control window
/// ([`rational_cells`]): a span's Bernstein block, its weights and its
/// derivatives all live inside the span, so a crease at the span's end
/// is the end of one block and the start of the next, and each cell
/// bounds the one-sided partials of its own side exactly. The integral
/// arm differences the whole net first, and a derivative across a knot
/// of multiplicity `p` is discontinuous there, which no clamped vector
/// describes; it keeps [`check_direction`]'s refusal. Which arm reads
/// a net is [`NurbsSurface::constant_weight`]'s, so a creased net of one
/// constant weight `c`, `1` or any other, is the integral arm's and
/// refuses: the polynomial patch it is has the same crease the unit net
/// does.
///
/// **What the caller owns.** Every cell bounds its own span; no bound
/// holds for a region that crosses a crease, so the max over cells on
/// both sides does not certify a box straddling one. The mesher's
/// `NurbsCellGrid::cert` refuses such a box, and its chart lane cuts
/// every triangle at the crease.
///
/// # Errors
///
/// As [`patch_cells`], with [`PatchBoundError::Crease`] left only to
/// the integral arm.
pub fn patch_cells_across_creases(
    n: &NurbsSurface<f64>,
) -> Result<Vec<PatchCell>, PatchBoundError> {
    cells_across_creases(&n.included())
}

/// **[`patch_cells`] of a wall that a screw sweeps**: the cells of the one
/// span that every span is, moved ([`geom::surfaces::screw_fit::ScrewNet::span`]), each once for
/// every span of the chart along the screw, in ascending `(u, v)`. The
/// vectors of a cell are its own span's turned into the first's, so only
/// what a rigid motion keeps is to be read of them. `None` where the wall
/// has no such span.
///
/// # Errors
///
/// As [`patch_cells`].
pub fn screw_cells(
    net: &geom::surfaces::screw_fit::ScrewNet,
) -> Option<Result<Vec<PatchCell>, PatchBoundError>> {
    let one = net.span()?;
    let (spans, width) = net.spans();
    Some(cells(&one).map(|cells| {
        cells
            .iter()
            .flat_map(|c| {
                (0..spans).map(move |k| {
                    #[allow(clippy::cast_precision_loss)] // a count of spans, far below 2^53
                    let at = |k: usize| k as f64 * width;
                    PatchCell {
                        v: (at(k), at(k + 1)),
                        ..*c
                    }
                })
            })
            .collect()
    }))
}

/// [`patch_cells_across_creases`] of a patch over a box ([`cells`]).
pub(crate) fn cells_across_creases(
    n: &NurbsSurface<Interval>,
) -> Result<Vec<PatchCell>, PatchBoundError> {
    if n.constant_weight().is_some() {
        return cells(n);
    }
    gate(n, true)?;
    rational_cells(n, RATIONAL_CERT_SPLITS)
}

/// A chart's data, bit for bit: its degrees, knots, control points and
/// weights, each number both its bracket's ends, the key every memo of a
/// reading of it is held under. A bracket that does not certify is NaN at
/// both, whatever its ends.
pub(crate) fn chart_key(net: &NurbsSurface<Interval>) -> Vec<u64> {
    let (ku, kv) = (net.knot_values_u(), net.knot_values_v());
    let ends = crate::memo::ends_bits;
    let mut key = vec![
        ku.degree() as u64,
        kv.degree() as u64,
        ku.values().len() as u64,
    ];
    key.extend(ku.values().iter().chain(kv.values()).flat_map(|&k| ends(k)));
    key.extend(
        net.control()
            .iter()
            .flat_map(|p| [p.x, p.y, p.z])
            .chain(net.held_weights().iter().copied())
            .flat_map(ends),
    );
    key
}

impl PatchCell {
    /// The cell's sup bounds.
    #[must_use]
    pub fn sups(&self) -> CellSups {
        let signed = [self.s_u, self.s_v, self.s_uu, self.s_uv, self.s_vv];
        CellSups::of((self.u, self.v), signed)
    }
}

/// **A cell's five sup bounds and nothing else of it**: what a chart's
/// mesh is sized and certified from. Each is a certified upper bound on
/// the partial's norm over the cell, `NaN` when refused, read off the
/// partial's signed box ([`PatchCell::s_u`]) by [`box_norm_sup`].
#[derive(Clone, Copy, Debug)]
pub struct CellSups {
    /// The cell's `u` extent, `[lo, hi]`.
    pub u: (f64, f64),
    /// The cell's `v` extent, `[lo, hi]`.
    pub v: (f64, f64),
    /// `sup ‖S_u‖`.
    pub s_u: f64,
    /// `sup ‖S_v‖`.
    pub s_v: f64,
    /// `sup ‖S_uu‖`.
    pub s_uu: f64,
    /// `sup ‖S_uv‖`.
    pub s_uv: f64,
    /// `sup ‖S_vv‖`.
    pub s_vv: f64,
}

impl CellSups {
    /// The bounds over the cell `u × v` whose partials `S_u, S_v, S_uu,
    /// S_uv, S_vv` lie in the boxes `signed`.
    fn of((u, v): ((f64, f64), (f64, f64)), signed: [[Interval; 3]; 5]) -> Self {
        let [s_u, s_v, s_uu, s_uv, s_vv] = signed.map(|b| box_norm_sup(&b));
        Self {
            u,
            v,
            s_u,
            s_v,
            s_uu,
            s_uv,
            s_vv,
        }
    }
}

/// A certified upper bound on the norm of every vector in a signed box,
/// `√(Σ_c sup²)` rounded out; `NaN` when the box is refused.
///
/// **An exactly-zero box reads exactly `0.0`**: `0 · 0`, `0 + 0` and `√0`
/// do not round, and the outward steps are taken only where an operation
/// did. A caller that tells a direction with no curvature by `== 0.0` gets
/// it from a partial proved zero, and from no other: a box that is merely
/// narrow about zero reads above it.
#[must_use]
pub fn box_norm_sup(signed: &[Interval; 3]) -> f64 {
    norm_sq(signed).sqrt().mag()
}

/// A chart's [`CellSups`], one for each cell of
/// [`patch_cells_across_creases`] and in its order.
pub type ChartSups = Arc<[CellSups]>;

/// The bytes [`CHART_SUPS`] holds: some 3600 rational span cells, at
/// [`RATIONAL_CERT_SPLITS`]² sups each. The tour's largest spline wall has
/// 22.
// work-bound: unspendable — no loop: the size of a memo, past which a table is formed again
const SUPS_ROOM: usize = 64 << 20;

type SupsMemo = Memo<Vec<u64>, Result<ChartSups, PatchBoundError>>;

/// The sup tables of the charts lately read, under their numbers.
// kept-result: charged — a `memo::Memo`, by its alias
static CHART_SUPS: LazyLock<Mutex<SupsMemo>> = LazyLock::new(|| {
    Mutex::new(Memo::weighing("chart_sups", SUPS_ROOM, |key, sups| {
        size_of_val(key)
            + key.capacity() * size_of::<u64>()
            + sups.as_ref().map_or(0, |sups| size_of_val(&sups[..]))
    }))
});

#[cfg(any(test, feature = "test-support"))]
std::thread_local! {
    static SUPS_FORMED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// How many sup tables this thread has formed, where it asked for one that
/// was not held ([`chart_sups`]).
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn chart_sups_formed() -> usize {
    SUPS_FORMED.with(core::cell::Cell::get)
}

/// **The five sup bounds on each cell of a chart**
/// ([`patch_cells_across_creases`]'s cells, gates and refusals), held under
/// the chart's numbers ([`chart_key`]), so while a table is held it is
/// formed once however often it is asked for, on whatever thread, and
/// through whatever surface value holds the same numbers. The once is this
/// table's: `offset_meters` holds whole [`PatchCell`]s of the same chart
/// under the same key in a memo of its own, and forms them apart.
///
/// **Held by its numbers and not on the surface.** An edit builds again
/// everything that stands on the edited step, so a wall that it does not
/// change comes back as another value of the same bits, wherever a loft, a
/// placement or a mirror stands between. The table is a pure function of
/// those bits ([`crate::memo`]): a hit is what a miss forms, bit for bit.
///
/// **On a rational chart only the sups are formed**, its span cells in
/// parallel: of a [`PatchCell`] the area, its floor, the balls and the frame
/// of a vanishing ruling are most of the cost, and no sup reads them. A
/// chart of one constant weight has one cell a span and its cells are
/// formed whole ([`cells`]).
///
/// # Errors
///
/// As [`patch_cells_across_creases`].
pub fn chart_sups(n: &NurbsSurface<f64>) -> Result<ChartSups, PatchBoundError> {
    let n = n.included();
    crate::memo::read_shared(&CHART_SUPS, chart_key(&n), || {
        #[cfg(any(test, feature = "test-support"))]
        SUPS_FORMED.with(|c| c.set(c.get() + 1));
        form_chart_sups(&n)
    })
}

/// [`chart_sups`], formed.
fn form_chart_sups(n: &NurbsSurface<Interval>) -> Result<ChartSups, PatchBoundError> {
    if n.constant_weight().is_some() {
        return Ok(cells(n)?.iter().map(PatchCell::sups).collect());
    }
    let chart = SpanCells::of(n)?;
    // A span cell reads its own window alone, and the map's results stand
    // in the span cells' order whatever order they are worked out in (D9).
    let sups = geom_core::k_stats::par_map(chart.cells(), |&(at, ..)| {
        chart.sups(RATIONAL_CERT_SPLITS, at)
    });
    Ok(sups.into_iter().flatten().collect())
}

/// [`check_direction`] on both directions, with a degree-≥ 2 crease
/// let through when `admit_crease`.
fn gate(n: &NurbsSurface<Interval>, admit_crease: bool) -> Result<(), PatchBoundError> {
    for kv in [n.knots_u_f64_interim(), n.knots_v_f64_interim()] {
        match check_direction(kv) {
            Err(PatchBoundError::Crease) if admit_crease => {}
            other => other?,
        }
    }
    Ok(())
}

/// [`patch_cells`] on an EXPLICIT schedule, in **both** arms: the
/// integral arm refines every nonempty span of every direction into
/// `splits` equal pieces first, and the rational arm reads the largest
/// power of two at most `splits` equal pieces per span direction
/// (module docs).
///
/// Why a consumer would ask for more than [`patch_cells`] gives: a
/// cell's enclosure is as wide as its coefficients spread — on the
/// integral arm a hull over the `(p + 1)`-span support of the basis
/// functions active there, on the rational arm the coefficient ratios
/// of a piece — and that width shrinks only LINEARLY in the cell size.
/// A sup-side consumer barely notices; an inf-side one does, because
/// the width is subtracted from the quantity it is trying to prove
/// positive. The measured case is the exactly-umbilic sphere band
/// (`r = 2`): at 16 splits the first fundamental form's own `F` —
/// identically zero on an orthogonal chart — encloses as
/// `[−0.094, 0.094]` on its widest cell, and the certified curvature
/// range `[−0.75, −0.27]` is about as wide as the surface's single
/// value `−0.5`.
/// Refinement and cutting are exact in ℝ, so this buys tightness and
/// nothing else.
///
/// # Errors
///
/// As [`patch_cells`], plus the narrow-span refusals on the integral
/// arm's refinement: [`PatchBoundError::RefinementFailed`] (its
/// insertion chain) and [`PatchBoundError::DerivedKnots`] (its refined
/// vector).
pub fn patch_cells_refined(
    n: &NurbsSurface<f64>,
    splits: usize,
) -> Result<Vec<PatchCell>, PatchBoundError> {
    cells_refined(&n.included(), splits)
}

/// [`patch_cells_refined`] of a patch over a box ([`cells`]).
pub(crate) fn cells_refined(
    n: &NurbsSurface<Interval>,
    splits: usize,
) -> Result<Vec<PatchCell>, PatchBoundError> {
    check_direction(n.knots_u_f64_interim())?;
    check_direction(n.knots_v_f64_interim())?;
    if n.constant_weight().is_none() {
        rational_cells(n, splits)
    } else {
        integral_cells_refined(n, splits)
    }
}

/// The equal-split refinement of every channel of `nets`
/// ([`TensorChannels::refine_equal_split`]), IN INTERVAL ARITHMETIC. The
/// chains are built from structure alone (the homogeneous nets this
/// module refines are polynomial, so their weights are unit): the same
/// chain the surface refinement applies through
/// [`geom_core::spline::CurvePlan::apply_rational`], with interval
/// arithmetic re-deriving each insertion ratio from the knots it is made
/// of instead of widening the plan's `f64` `λ`.
///
/// # Errors
///
/// [`PatchBoundError::RefinementFailed`] — a refused insertion chain,
/// which only [`NARROW_SPAN`](crate::recourse::NARROW_SPAN) reaches: the points lie strictly inside
/// their spans and the weights are unit.
fn refine_split<'s, const C: usize>(
    nets: &'s TensorChannels<'_, C>,
    splits: usize,
) -> Result<TensorChannels<'s, C>, PatchBoundError> {
    nets.refine_equal_split(splits)
        .map_err(|_| PatchBoundError::RefinementFailed)
}

/// The C¹ gate per direction: degree 0 refuses; degree 1 must be
/// single-span (an interior knot is a C⁰ crease); degree ≥ 2 needs
/// interior multiplicities ≤ p − 1.
///
/// # Errors
///
/// [`PatchBoundError::DegreeZero`], [`PatchBoundError::Degree1Crease`],
/// [`PatchBoundError::Crease`].
pub fn check_direction(kv: &KnotVector) -> Result<(), PatchBoundError> {
    if kv.degree() == 0 {
        return Err(PatchBoundError::DegreeZero);
    }
    kv.c1().map_err(|b| match b {
        C1Break::Degree1Crease => PatchBoundError::Degree1Crease,
        C1Break::Crease => PatchBoundError::Crease,
    })
}

/// A coefficient net as certification enclosures — the shared tensor assembly,
/// homed in [`geom_core::spline::net`] (issue 1006). The alias is kept
/// so this module's own prose and its consumers keep naming the thing
/// they read; the differencing is not this module's any more.
pub type Net = TensorNet;

/// The signed hull of `net[i][j]` over the window `wu × wv` —
/// [`TensorNet::window_hull`], re-exported under the name this
/// module's consumers already use.
pub fn window_hull(net: &Net, wu: &RangeInclusive<usize>, wv: &RangeInclusive<usize>) -> Interval {
    net.window_hull(wu, wv)
}

/// A span's `[knot, next knot]` extent (the caller has already
/// established the span is nonempty, so both knots exist).
fn span_extent(kv: &KnotVector, span: usize) -> (f64, f64) {
    let k = kv.knots();
    (
        k.get(span).copied().unwrap_or(f64::NAN),
        k.get(span + 1).copied().unwrap_or(f64::NAN),
    )
}

/// The three spatial channels of a control net, as enclosure points
/// over the surface's one pair of vectors — the integral arm's nets;
/// [`rational_cells`] builds the homogeneous ones beside `w`.
///
/// It shares its storage shape with `offset_fit::channel`: both build
/// [`TensorCoeffs`] against the surface's own knot vectors, which
/// `PatchSpans::decompose` consumes and whose net [`window_hull`]
/// reads.
///
/// **No frame.** These nets are the points themselves: the integral
/// arm reads their differences (the derivative nets, and the area
/// pieces of [`integral_area_floor`]), in which any frame cancels. A
/// frame changes only rounding — every certified quantity is the same
/// set in ℝ wherever it sits — so where one is read it is an exact
/// point near the data, and where near the data is each site's free
/// choice: [`rational_cells`] reads each span window in the frame of
/// its first point, `offset_fit` its whole patch about the control
/// net's bbox midpoint.
fn comp_nets(n: &NurbsSurface<Interval>) -> TensorChannels<'_, 3> {
    let nv = n.knot_values_v().structure().control_count();
    TensorChannels::from_fn(n.knots_u_f64_interim(), n.knots_v_f64_interim(), |i, j| {
        // Row-major layout: control[iu·nv + iv] — the net's own.
        let p = n.control()[i * nv + j];
        p.to_array()
    })
}

/// A second partial along one direction: identically zero (a degree-1
/// direction, which the C¹ gate admits only as one linear span, so its
/// refinement's knots are removable), or the twice-differenced net.
/// There is no third case: a degree ≥ 2 direction whose derived vector
/// is not clamped is refused when the nets are built, never read as
/// zero.
enum Second {
    Zero,
    Net(Net),
}

impl Second {
    /// The second partial along a direction whose first partial is
    /// `derived`, `diff` differencing that partial again along the same
    /// direction.
    ///
    /// # Errors
    ///
    /// [`PatchBoundError::DerivedKnots`] at [`Derived::Discontinuous`]
    /// ([`NARROW_SPAN`](crate::recourse::NARROW_SPAN)).
    fn of(
        derived: Derived<TensorCoeffs<'_>>,
        diff: impl FnOnce(&TensorCoeffs<'_>) -> Net,
    ) -> Result<Self, PatchBoundError> {
        match derived {
            Derived::Vector(t) => Ok(Self::Net(diff(&t))),
            Derived::SpanConstant(_) => Ok(Self::Zero),
            Derived::Discontinuous(_) => Err(PatchBoundError::DerivedKnots),
        }
    }

    /// The hull over a cell: exactly zero for [`Second::Zero`]; for a
    /// net, `read` over the span's second derived window, which every
    /// degree ≥ 2 span has — refused, never zero, if it were missing.
    fn hull(
        &self,
        d2: Option<&RangeInclusive<usize>>,
        read: impl Fn(&Net, &RangeInclusive<usize>) -> Interval,
    ) -> Interval {
        match self {
            Self::Zero => Interval::zero(),
            Self::Net(net) => d2.map_or_else(Interval::refused, |w| read(net, w)),
        }
    }
}

/// The five per-direction derivative nets one channel needs.
struct DNets {
    d10: Net,
    d01: Net,
    d11: Net,
    d20: Second,
    d02: Second,
}

impl DNets {
    /// # Errors
    ///
    /// As [`Second::of`].
    fn build(base: &TensorCoeffs<'_>) -> Result<Self, PatchBoundError> {
        Ok(Self {
            d10: base.diff_u(),
            d01: base.diff_v(),
            d11: base.diff_uv(),
            d20: Second::of(base.derived_u(), |t| t.diff_u())?,
            d02: Second::of(base.derived_v(), |t| t.diff_v())?,
        })
    }
}

/// The active windows of one cell, both directions, all three orders.
struct CellWindows {
    u_val: RangeInclusive<usize>,
    v_val: RangeInclusive<usize>,
    u_d1: RangeInclusive<usize>,
    v_d1: RangeInclusive<usize>,
    u_d2: Option<RangeInclusive<usize>>,
    v_d2: Option<RangeInclusive<usize>>,
}

/// Assembles a cell from the five signed componentwise enclosures
/// (`S_u, S_v, S_uu, S_uv, S_vv`, in that order), the upper bounds
/// on `‖S_u‖`, `‖S_v‖` and `‖S_u × S_v‖`, and the lower bound on
/// `‖S_u × S_v‖`.
fn cell_from(
    uv: ((f64, f64), (f64, f64)),
    signed: [[Interval; 3]; 5],
    [s_u_sup, s_v_sup, m_sup, m_inf]: [f64; 4],
    balls: [Ball; 5],
) -> PatchCell {
    PatchCell {
        u: uv.0,
        v: uv.1,
        s_u: signed[0],
        s_v: signed[1],
        s_uu: signed[2],
        s_uv: signed[3],
        s_vv: signed[4],
        s_u_sup,
        s_v_sup,
        m_sup,
        m_inf,
        balls,
        divided: None,
    }
}

/// The control VECTORS active on the cell whose window is `wu × wv`,
/// one per `(i, j)`, `u`-major: entry `c` of each is `vector(c, i, j)`.
fn window_vectors(
    wu: &RangeInclusive<usize>,
    wv: &RangeInclusive<usize>,
    vector: impl Fn(usize, usize, usize) -> Interval,
) -> Vec<[Interval; 3]> {
    wu.clone()
        .flat_map(|i| wv.clone().map(move |j| (i, j)))
        .map(|(i, j)| core::array::from_fn(|c| vector(c, i, j)))
        .collect()
}

/// A certified upper bound on `‖x‖` over every `x` in the convex hull of
/// `vectors`: the largest norm of one of them, the norm being convex. On
/// one knot span a VECTOR B-spline is a convex combination of its active
/// control vectors, so this bounds the form's norm over the cell. `NaN`
/// for no vectors, or when one is refused.
fn vectors_norm_sup(vectors: &[[Interval; 3]]) -> f64 {
    vectors
        .iter()
        .map(norm_sup)
        .reduce(max_bound)
        .unwrap_or(f64::NAN)
}

/// [`vectors_norm_sup`] over the vector B-spline whose coordinates are
/// `nets`, on the cell whose active window is `wu × wv`.
fn window_norm_sup(nets: [&Net; 3], wu: &RangeInclusive<usize>, wv: &RangeInclusive<usize>) -> f64 {
    vectors_norm_sup(&window_vectors(wu, wv, |c, i, j| nets[c].get(i, j)))
}

/// A certified upper bound on `‖x × y‖` over every `x` in the convex
/// hull of `a` and every `y` in that of `b` — the cross product of two
/// vector B-splines on one cell, each a convex combination of its
/// active coefficient vectors there.
///
/// Centred: for any centres `ā` and `b̄`, with `δ = x − ā` and
/// `η = y − b̄`, `x × y = ā × b̄ + ā × η + δ × b̄ + δ × η`, and the norm
/// being convex, `‖δ‖ ≤ δ̂ = max_i ‖a_i − ā‖` and `‖η‖ ≤ η̂ = max_j
/// ‖b_j − b̄‖`; so the bound is `‖ā × b̄‖ + ‖ā‖·η̂ + δ̂·‖b̄‖ + δ̂·η̂`.
/// Every term is a norm of vectors, so a rotation moves it only by
/// rounding; the slack is the hulls' reach about their
/// centres, which shrinks with the cell. The centres are a translation
/// CHOICE — the mean of the coefficient vectors' midpoints, any finite
/// value being sound — and a non-finite one is taken as `0`. `NaN` when
/// either list is empty or a term is refused.
fn cross_norm_sup(a: &[[Interval; 3]], b: &[[Interval; 3]]) -> f64 {
    let reach = |vs: &[[Interval; 3]], c: &[Interval; 3]| {
        let about: Vec<[Interval; 3]> = vs
            .iter()
            .map(|v| [v[0] - c[0], v[1] - c[1], v[2] - c[2]])
            .collect();
        vectors_norm_sup(&about)
    };
    let (ca, cb) = (centre(a), centre(b));
    let terms = [
        norm_sup(&cross(&ca, &cb)),
        norm_sup(&ca),
        reach(b, &cb),
        reach(a, &ca),
        norm_sup(&cb),
    ];
    if terms.iter().any(|t| !t.is_finite()) {
        return f64::NAN;
    }
    let [m, na, eb, da, nb] = terms.map(Interval::point);
    certified_hi(m + na * eb + da * nb + da * eb)
}

/// A centre for `vectors` — a translation CHOICE, so any finite value is
/// sound and none of it has to be enclosed: the mean of the coefficient
/// vectors' midpoints, per coordinate in their order. A non-finite midpoint (an
/// overflowed or refused enclosure) contributes `0`, and a non-finite
/// mean is taken as `0`, so the centre is always finite and the reach
/// about it is what reports the trouble.
fn centre(vectors: &[[Interval; 3]]) -> [Interval; 3] {
    core::array::from_fn(|c| {
        let sum: f64 = vectors
            .iter()
            .map(|v| geom_core::interval::middle_of(v[c]))
            .filter(|m| m.is_finite())
            .sum();
        #[allow(clippy::cast_precision_loss)]
        let m = sum / vectors.len() as f64;
        Interval::point(if m.is_finite() { m } else { 0.0 })
    })
}

/// The INTEGRAL arm (one constant weight,
/// [`NurbsSurface::constant_weight`]): the plain hull assembly on the
/// spatial nets — no quotient rule intervenes, so the enclosure IS the
/// coefficient hull.
fn integral_cells(n: &NurbsSurface<Interval>) -> Result<Vec<PatchCell>, PatchBoundError> {
    integral_cells_on(&comp_nets(n))
}

/// [`integral_cells`] after refining every nonempty span into `splits`
/// equal pieces, IN INTERVAL ARITHMETIC: an integral net's spatial net
/// is the polynomial patch itself ([`NurbsSurface::constant_weight`]),
/// so [`refine_split`]'s schedule applies to it directly. The cells
/// therefore enclose the described patch, where an `f64` refinement
/// would have them enclose the refined-`f64` one.
///
/// # Errors
///
/// As [`integral_cells`], plus [`PatchBoundError::RefinementFailed`];
/// [`PatchBoundError::DerivedKnots`] is reachable only here.
fn integral_cells_refined(
    n: &NurbsSurface<Interval>,
    splits: usize,
) -> Result<Vec<PatchCell>, PatchBoundError> {
    integral_cells_on(&refine_split(&comp_nets(n), splits)?)
}

/// The integral arm's per-cell assembly over ALREADY-BUILT spatial nets
/// and their directions — the one body [`integral_cells`] and
/// [`integral_cells_refined`] share, so refinement changes what is
/// assembled and nothing about how.
///
/// # Errors
///
/// [`PatchBoundError::DerivedKnots`] ([`Second::of`]).
fn integral_cells_on(base_nets: &TensorChannels<'_, 3>) -> Result<Vec<PatchCell>, PatchBoundError> {
    let (kv_u, kv_v) = (base_nets.knots_u(), base_nets.knots_v());
    let nets = base_nets
        .channels()
        .iter()
        .map(DNets::build)
        .collect::<Result<Vec<_>, _>>()?;
    let zero = Interval::zero();
    let (held_u, held_v) = (held(kv_u), held(kv_v));
    let mut cells = Vec::new();
    for su in kv_u.first_span()..=kv_u.last_span() {
        let Some(span_u) = kv_u.span(su) else {
            continue;
        };
        for sv in kv_v.first_span()..=kv_v.last_span() {
            let Some(span_v) = kv_v.span(sv) else {
                continue;
            };
            let w = CellWindows {
                u_val: span_u.window(),
                v_val: span_v.window(),
                u_d1: span_u.first_derived_window(),
                v_d1: span_v.first_derived_window(),
                u_d2: span_u.derived_window(2),
                v_d2: span_v.derived_window(2),
            };
            let mut s_u = [zero; 3];
            let mut s_v = [zero; 3];
            let mut s_uu = [zero; 3];
            let mut s_uv = [zero; 3];
            let mut s_vv = [zero; 3];
            for (c, d) in nets.iter().enumerate() {
                let g20 = d
                    .d20
                    .hull(w.u_d2.as_ref(), |net, wu2| window_hull(net, wu2, &w.v_val));
                let g02 = d
                    .d02
                    .hull(w.v_d2.as_ref(), |net, wv2| window_hull(net, &w.u_val, wv2));
                let g11 = window_hull(&d.d11, &w.u_d1, &w.v_d1);
                let g10 = window_hull(&d.d10, &w.u_d1, &w.v_val);
                let g01 = window_hull(&d.d01, &w.u_val, &w.v_d1);
                s_uu[c] = g20;
                s_vv[c] = g02;
                s_uv[c] = g11;
                s_u[c] = g10;
                s_v[c] = g01;
            }
            let s_u_sup = window_norm_sup(
                [&nets[0].d10, &nets[1].d10, &nets[2].d10],
                &w.u_d1,
                &w.v_val,
            );
            let s_v_sup = window_norm_sup(
                [&nets[0].d01, &nets[1].d01, &nets[2].d01],
                &w.u_val,
                &w.v_d1,
            );
            let m_sup = cross_norm_sup(
                &window_vectors(&w.u_d1, &w.v_val, |c, i, j| nets[c].d10.get(i, j)),
                &window_vectors(&w.u_val, &w.v_d1, |c, i, j| nets[c].d01.get(i, j)),
            );
            let m_inf = integral_area_floor(base_nets, (&held_u, &held_v), span_u, span_v);
            // Each partial's ball about its active derived control
            // vectors, whose convex hull holds it on the span cell.
            let ball_of =
                |net: [&Net; 3], wu: &RangeInclusive<usize>, wv: &RangeInclusive<usize>| {
                    Ball::of_vectors(&window_vectors(wu, wv, |c, i, j| net[c].get(i, j)))
                };
            let second_ball = |sec: [&Second; 3],
                               wu: Option<&RangeInclusive<usize>>,
                               wv: Option<&RangeInclusive<usize>>| {
                if sec.iter().all(|s| matches!(s, Second::Zero)) {
                    return Ball::zero();
                }
                let (Some(wu), Some(wv)) = (wu, wv) else {
                    return Ball::refused();
                };
                // A channel whose second partial is exactly zero
                // contributes a zero coordinate to every vector.
                Ball::of_vectors(&window_vectors(wu, wv, |c, i, j| match sec[c] {
                    Second::Net(net) => net.get(i, j),
                    Second::Zero => Interval::zero(),
                }))
            };
            let balls = [
                ball_of(
                    [&nets[0].d10, &nets[1].d10, &nets[2].d10],
                    &w.u_d1,
                    &w.v_val,
                ),
                ball_of(
                    [&nets[0].d01, &nets[1].d01, &nets[2].d01],
                    &w.u_val,
                    &w.v_d1,
                ),
                second_ball(
                    [&nets[0].d20, &nets[1].d20, &nets[2].d20],
                    w.u_d2.as_ref(),
                    Some(&w.v_val),
                ),
                ball_of([&nets[0].d11, &nets[1].d11, &nets[2].d11], &w.u_d1, &w.v_d1),
                second_ball(
                    [&nets[0].d02, &nets[1].d02, &nets[2].d02],
                    Some(&w.u_val),
                    w.v_d2.as_ref(),
                ),
            ];
            cells.push(cell_from(
                (span_extent(kv_u, su), span_extent(kv_v, sv)),
                [s_u, s_v, s_uu, s_uv, s_vv],
                [s_u_sup, s_v_sup, m_sup, m_inf],
                balls,
            ));
        }
    }
    Ok(cells)
}

/// The RATIONAL arm: the quotient statement on each nonempty cell's
/// exact dyadic pieces, `splits` per direction (module docs).
fn rational_cells(
    n: &NurbsSurface<Interval>,
    splits: usize,
) -> Result<Vec<PatchCell>, PatchBoundError> {
    quotient_cells(n, splits)
}

/// The weights the quotient statement reads `n` with: at unit scale (the
/// same surface, with range for the weight powers, `W³` here, at either
/// end of the `f64` range), its licence checked. A weight that is an
/// interval is carried as one, and the licence is asked of both its ends,
/// so of every member's.
///
/// # Errors
///
/// [`PatchBoundError::NonPositiveWeight`], [`PatchBoundError::TooCostly`].
fn quotient_weights(n: &NurbsSurface<Interval>) -> Result<Vec<Interval>, PatchBoundError> {
    // The second partials stand over `W³`.
    let (u, v) = (n.knot_values_u(), n.knot_values_v());
    TooCostly::check(
        (u.degree(), u.breakpoints().count()),
        (v.degree(), v.breakpoints().count()),
        3,
    )
    .map_err(|_| PatchBoundError::TooCostly)?;
    // The licence: `NurbsSurface::new` refuses these at the door; re-checked
    // here so THIS bound never reads an unproven weight.
    let weights = n.held_weights();
    let in_regime = |w: &Interval| {
        w.ends().is_some_and(|e| {
            [e.lo(), e.hi()]
                .into_iter()
                .all(geom_core::spline::weight_in_regime)
        })
    };
    if !weights.iter().all(in_regime) {
        return Err(PatchBoundError::NonPositiveWeight);
    }
    Ok(unit_scaled(weights))
}

/// A span cell of a chart: its knot spans' indices, and its `u` and `v`
/// extents.
pub(crate) type SpanCell = ((usize, usize), (f64, f64), (f64, f64));

/// The knot vectors that [`SpanCells`] reads its chart on, `u` then `v`.
fn knots_of(n: &NurbsSurface<Interval>) -> (&KnotVector, &KnotVector) {
    (n.knots_u_f64_interim(), n.knots_v_f64_interim())
}

/// **A chart's span cells, each ready to be read by the quotient
/// statement on its own**: what every cell needs of the chart as a whole
/// (its gates, its weights at one scale, its knots held as enclosures) is
/// formed once, and a cell is then read off its own control window. So one
/// cell costs what its window does, however long the chart is.
///
/// Integral or rational, the statement at unit weights encloses an integral
/// chart as it does a rational one.
pub(crate) struct SpanCells<'n> {
    net: &'n NurbsSurface<Interval>,
    /// The weights the statement reads ([`quotient_weights`]).
    scaled: Vec<Interval>,
    held: (Vec<Interval>, Vec<Interval>),
    cells: Vec<SpanCell>,
}

impl<'n> SpanCells<'n> {
    /// The span cells of `n`, a degree-≥ 2 crease admitted as
    /// [`patch_cells_across_creases`] admits it.
    ///
    /// # Errors
    ///
    /// As [`patch_cells_across_creases`].
    pub(crate) fn of(n: &'n NurbsSurface<Interval>) -> Result<Self, PatchBoundError> {
        gate(n, true)?;
        Self::ungated(n)
    }

    /// [`Self::of`] with no gate on the knots' creases.
    ///
    /// # Errors
    ///
    /// [`PatchBoundError::NonPositiveWeight`], [`PatchBoundError::TooCostly`].
    fn ungated(n: &'n NurbsSurface<Interval>) -> Result<Self, PatchBoundError> {
        let scaled = quotient_weights(n)?;
        let (kv_u, kv_v) = knots_of(n);
        let along = |kv: &KnotVector| -> Vec<(usize, (f64, f64))> {
            (kv.first_span()..=kv.last_span())
                .filter_map(|i| kv.span(i))
                .map(|s| (s.index(), span_extent(kv, s.index())))
                .collect()
        };
        let across = along(kv_v);
        let cells = along(kv_u)
            .into_iter()
            .flat_map(|(iu, eu)| across.iter().map(move |&(iv, ev)| ((iu, iv), eu, ev)))
            .collect();
        Ok(Self {
            net: n,
            scaled,
            held: (held(kv_u), held(kv_v)),
            cells,
        })
    }

    /// The cells, in ascending `(u, v)`.
    pub(crate) fn cells(&self) -> &[SpanCell] {
        &self.cells
    }

    /// The two knot spans of the cell `at`.
    fn spans(&self, (iu, iv): (usize, usize)) -> (Span<'_>, Span<'_>) {
        let (kv_u, kv_v) = knots_of(self.net);
        let (Some(su), Some(sv)) = (kv_u.span(iu), kv_v.span(iv)) else {
            unreachable!("a span cell is named by two nonempty spans of its chart")
        };
        (su, sv)
    }

    /// **Everything [`Self::cut`] reads for the cell `at`**, in words: the
    /// degrees, the knots about each span, and the window's control points
    /// and scaled weights, each number both its bracket's ends (NaN at both
    /// where it does not certify, as no cell it reaches does). Two cells of
    /// one key have one reading, whatever charts they are of.
    pub(crate) fn key(&self, splits: usize, at: (usize, usize)) -> Vec<u64> {
        let (su, sv) = self.spans(at);
        let nv = knots_of(self.net).1.control_count();
        let mut key = vec![splits as u64, su.degree() as u64, sv.degree() as u64];
        let ends = crate::memo::ends_bits;
        // A span's window reads the `2p` knots that its basis stands on,
        // and one more at each end says whether the chart ends there.
        for (span, held) in [(su, &self.held.0), (sv, &self.held.1)] {
            let (i, p) = (span.index(), span.degree());
            key.extend(held[i - p..=i + p + 1].iter().flat_map(|&k| ends(k)));
        }
        key.extend(
            on_window(su, sv, |iu, iv| {
                let at = iu * nv + iv;
                let [x, y, z] = self.net.control()[at].to_array().map(ends);
                let w = ends(self.scaled[at]);
                [x[0], x[1], y[0], y[1], z[0], z[1], w[0], w[1]]
            })
            .into_iter()
            .flatten(),
        );
        key
    }

    /// **The quotient statement's cells on the span cell `at`**, on
    /// `splits` pieces per direction (the largest power of two at most it):
    /// the cells [`patch_cells_across_creases`] reads there at its own
    /// count.
    pub(crate) fn cut(&self, splits: usize, at: (usize, usize)) -> Vec<PatchCell> {
        let (points, weights, frame) = self.block(at);
        let (counts, pieces, ruled) = cell_second_quotients_and_ruled(
            self.axes(at),
            (&points, &weights, frame),
            (splits, splits),
        )
        .unwrap_or_else(|| self.unformed());
        let extents = self.extents(at);
        let mut cells: Vec<PatchCell> = pieces
            .iter()
            .enumerate()
            .map(|(k, (first, second))| {
                cell_from(
                    piece_at(extents, k, counts),
                    [
                        signed_box(&first.u),
                        signed_box(&first.v),
                        signed_box(&second.uu),
                        signed_box(&second.uv),
                        signed_box(&second.vv),
                    ],
                    [
                        certified_sup(&first.u),
                        certified_sup(&first.v),
                        first.area.as_ref().map_or(f64::NAN, certified_sup),
                        first.area.as_ref().map_or(0.0, certified_inf),
                    ],
                    [&first.u, &first.v, &second.uu, &second.uv, &second.vv]
                        .map(|q| Ball::of_vectors(&q.ratio_vectors())),
                )
            })
            .collect();
        for (cell, piece) in cells.iter_mut().zip(ruled.iter().flatten()) {
            let ball = |q: &QuotientPiece<_, 3>| Ball::of_vectors(&q.ratio_vectors());
            cell.divided = Some(DividedCell {
                area: (certified_sup(&piece.area), certified_inf(&piece.area)),
                frame: piece.frame.each_ref().map(ball),
                form: piece.form.each_ref().map(ball),
            });
        }
        cells
    }

    /// The sup bounds of [`Self::cut`]'s cells and nothing else of them,
    /// with no area formed.
    fn sups(&self, splits: usize, at: (usize, usize)) -> Vec<CellSups> {
        let (points, weights, frame) = self.block(at);
        let with_area = false;
        let (counts, pieces) = cell_second_quotients(
            self.axes(at),
            CellBlock::points_about(&points, &weights, frame),
            (splits, splits),
            with_area,
        )
        .unwrap_or_else(|| self.unformed());
        let extents = self.extents(at);
        let read = |(k, (first, second)): (usize, &(_, _))| {
            let (first, second): (&CellQuotients<_>, &CellSecondQuotients<_>) = (first, second);
            let boxes = [&first.u, &first.v, &second.uu, &second.uv, &second.vv].map(signed_box);
            CellSups::of(piece_at(extents, k, counts), boxes)
        };
        pieces.iter().enumerate().map(read).collect()
    }

    /// The `u` and `v` extents of the cell `at`.
    fn extents(&self, at: (usize, usize)) -> ((f64, f64), (f64, f64)) {
        let (kv_u, kv_v) = knots_of(self.net);
        (span_extent(kv_u, at.0), span_extent(kv_v, at.1))
    }

    /// The two axes of the cell `at`.
    fn axes(&self, at: (usize, usize)) -> (CellAxis<'_, Interval>, CellAxis<'_, Interval>) {
        let (su, sv) = self.spans(at);
        (
            CellAxis::Span(su, &self.held.0),
            CellAxis::Span(sv, &self.held.1),
        )
    }

    /// The control points and weights of the cell `at`, and the frame they
    /// are read about: the window's first point, or a point in its bracket,
    /// an exact point near the data.
    #[allow(clippy::type_complexity)]
    fn block(&self, at: (usize, usize)) -> (Vec<[Interval; 3]>, Vec<Interval>, [f64; 3]) {
        let (su, sv) = self.spans(at);
        let nv = knots_of(self.net).1.control_count();
        let points = on_window(su, sv, |iu, iv| self.net.control()[iu * nv + iv].to_array());
        let weights = on_window(su, sv, |iu, iv| self.scaled[iu * nv + iv]);
        let frame = points[0].map(geom_core::interval::middle_of);
        (points, weights, frame)
    }

    /// The statement refused a block that it always forms.
    fn unformed(&self) -> ! {
        let (kv_u, kv_v) = knots_of(self.net);
        unreachable!(
            "the quotient statement refused a block it always forms: its refusals \
             (geom-core `whole_pieces`, `cell_whole`, `product`) are structural, and this \
             block is a span window of a patch of degrees ({}, {})",
            kv_u.degree(),
            kv_v.degree()
        )
    }
}

/// [`SpanCells::cut`] on every span cell of `n`, in order, no crease
/// refused.
///
/// # Errors
///
/// [`PatchBoundError::NonPositiveWeight`], [`PatchBoundError::TooCostly`].
fn quotient_cells(
    n: &NurbsSurface<Interval>,
    splits: usize,
) -> Result<Vec<PatchCell>, PatchBoundError> {
    let chart = SpanCells::ungated(n)?;
    let cut = |&(at, ..): &SpanCell| chart.cut(splits, at);
    Ok(chart.cells().iter().flat_map(cut).collect())
}

/// **A patch read part by part**: `S_u` and `S_v` on any part of a span
/// cell, for a reader that cuts a chart where its own question needs it
/// cut and nowhere else (a pole's rows, halved toward the pole).
///
/// A part is a box inside one span cell, so no part crosses a knot, and
/// a crease of any multiplicity is the border of two parts. Each span
/// cell's first-order quotients are formed once
/// ([`geom_core::spline::CellFirstQuotients`]) and restricted to every
/// part asked of it. No second derivative is formed: they are most of what
/// a whole [`PatchCell`] costs.
pub(crate) struct Parts {
    spans: Vec<PartSpan>,
}

/// One span cell of [`Parts`].
struct PartSpan {
    u: (f64, f64),
    v: (f64, f64),
    whole: geom_core::spline::CellFirstQuotients<Interval>,
}

/// A part of a chart ([`Parts`]): which of its span cells it lies in, and
/// its extents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PartAt {
    pub(crate) span: usize,
    pub(crate) u: (f64, f64),
    pub(crate) v: (f64, f64),
}

/// What is read of a part: `S_u` and `S_v` over it, each as the ball of
/// its values and as the greatest norm it reaches.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PartRead {
    pub(crate) s_u: Ball,
    pub(crate) s_v: Ball,
    pub(crate) s_u_sup: f64,
    pub(crate) s_v_sup: f64,
}

impl Parts {
    /// `n`, ready to be read.
    ///
    /// # Errors
    ///
    /// [`PatchBoundError::DegreeZero`], [`PatchBoundError::NonPositiveWeight`],
    /// [`PatchBoundError::WideKnots`].
    pub(crate) fn of(n: &NurbsSurface<Interval>) -> Result<Self, PatchBoundError> {
        let (ku, kv) = (n.knot_values_u(), n.knot_values_v());
        if [ku, kv].iter().any(|k| k.degree() == 0) {
            return Err(PatchBoundError::DegreeZero);
        }
        if ![ku, kv].iter().all(|k| k.is_point()) {
            return Err(PatchBoundError::WideKnots);
        }
        let scaled = quotient_weights(n)?;
        let along = |k: &geom_core::spline::Knots<Interval>| -> Vec<usize> {
            let kinds = k.structure();
            (kinds.first_span()..=kinds.last_span())
                .filter(|&i| kinds.span_is_nonempty(i))
                .collect()
        };
        // Every knot is a point, so its lower end is it.
        let extent = |k: &geom_core::spline::Knots<Interval>, i: usize| {
            (certified_lo(k.values()[i]), certified_lo(k.values()[i + 1]))
        };
        let nv = kv.structure().control_count();
        let mut spans = Vec::new();
        for iu in along(ku) {
            for iv in along(kv) {
                let (Some(su), Some(sv)) = (ku.span(iu), kv.span(iv)) else {
                    unreachable!("a nonempty span is one of its knots'")
                };
                let (su, sv) = (su.span(), sv.span());
                let points = on_window(su, sv, |i, j| n.control()[i * nv + j].to_array());
                let weights = on_window(su, sv, |i, j| scaled[i * nv + j]);
                let frame =
                    points[0].map(|x| geom::bracket_mid((certified_lo(x), certified_hi(x))));
                let axes = (
                    CellAxis::Span(su, ku.values()),
                    CellAxis::Span(sv, kv.values()),
                );
                let block = CellBlock::points_about(&points, &weights, frame);
                let Some(whole) = geom_core::spline::cell_first_quotients(axes, block) else {
                    unreachable!(
                        "`cell_first_quotients` refused a span window under the degree \
                         ceiling `quotient_weights` passed: its refusals are structural"
                    )
                };
                spans.push(PartSpan {
                    u: extent(ku, iu),
                    v: extent(kv, iv),
                    whole,
                });
            }
        }
        Ok(Self { spans })
    }

    /// The span cells, each a part whole, in order.
    pub(crate) fn whole(&self) -> impl Iterator<Item = PartAt> + '_ {
        self.spans.iter().enumerate().map(|(span, at)| PartAt {
            span,
            u: at.u,
            v: at.v,
        })
    }

    /// The patch read on `part`.
    pub(crate) fn read(&self, part: PartAt) -> PartRead {
        let span = &self.spans[part.span];
        let cut = |whole: (f64, f64), kept: (f64, f64)| (whole != kept).then_some((whole, kept));
        let cuts = (cut(span.u, part.u), cut(span.v, part.v));
        let (Some(u), Some(v)) = span.whole.cut_pieces(cuts, (true, true), (1, 1)) else {
            // A cut refuses on its grids' shape alone, and both numerators
            // were raised to one bidegree over one `W²`.
            unreachable!("a cut refused grids that formed at one shape")
        };
        let ([u], [v]) = (&u[..], &v[..]) else {
            unreachable!("a cell read whole is one piece")
        };
        PartRead {
            s_u: Ball::of_vectors(&u.ratio_vectors()),
            s_v: Ball::of_vectors(&v.ratio_vectors()),
            s_u_sup: certified_sup(u),
            s_v_sup: certified_sup(v),
        }
    }
}

/// Piece `i` of `count` equal pieces of `[lo, hi]`, in `f64`: the
/// dyadic points the pieces are cut at, rounded as
/// [`geom_core::spline::algebra::equal_split_points`] rounds them.
fn piece_extent((lo, hi): (f64, f64), i: usize, count: usize) -> (f64, f64) {
    #[allow(clippy::cast_precision_loss)]
    let at = |k: usize| {
        if k == 0 {
            lo
        } else if k == count {
            hi
        } else {
            lo + (hi - lo) * (k as f64 / count as f64)
        }
    };
    (at(i), at(i + 1))
}

/// The `u` and `v` extents of piece `k` of a span cell of `counts` pieces
/// per direction, row-major in `u`.
fn piece_at(
    (u, v): ((f64, f64), (f64, f64)),
    k: usize,
    counts: (usize, usize),
) -> ((f64, f64), (f64, f64)) {
    (
        piece_extent(u, k / counts.1, counts.0),
        piece_extent(v, k % counts.1, counts.1),
    )
}

/// The signed componentwise box of a quotient over its piece: each
/// coordinate between its least and greatest coefficient ratio
/// ([`QuotientPiece::coordinate_range`]).
fn signed_box(q: &QuotientPiece<Interval, 3>) -> [Interval; 3] {
    q.coordinate_range().map(|(lo, hi)| Interval::hull(lo, hi))
}

/// The quotient's norm sup over its piece, read from above; `NaN` when
/// it does not certify.
pub(crate) fn certified_sup(q: &QuotientPiece<Interval, 3>) -> f64 {
    certified_hi(q.sup_norm())
}

/// The quotient's norm inf over its piece, read from below; `0.0` when
/// it does not certify or does not separate the piece from zero. The
/// quantity is a convex combination of the piece's ratio vectors, whose
/// hull's distance from zero [`hull_norm_inf`] bounds.
pub(crate) fn certified_inf(q: &QuotientPiece<Interval, 3>) -> f64 {
    // `max` reads the refusal's `NaN` as zero.
    hull_norm_inf(&q.ratio_vectors()).max(0.0)
}

/// The integral arm's [`PatchCell::m_inf`] on the span cell
/// `span_u × span_v`: the area's least ratio along each piece's own
/// direction, `A_u × A_v` over one on a single piece
/// ([`polynomial_area_pieces`] at splits `(1, 1)`).
fn integral_area_floor(
    nets: &TensorChannels<'_, 3>,
    (held_u, held_v): (&[Interval], &[Interval]),
    span_u: Span<'_>,
    span_v: Span<'_>,
) -> f64 {
    let channels = nets.channels();
    let points = on_window(span_u, span_v, |iu, iv| {
        core::array::from_fn(|c| channels[c].net().get(iu, iv))
    });
    let pieces = polynomial_area_pieces(
        (
            CellAxis::Span(span_u, held_u),
            CellAxis::Span(span_v, held_v),
        ),
        &points,
        (1, 1),
    )
    .unwrap_or_else(|| {
        unreachable!(
            "`polynomial_area_pieces` refused a block it always forms: its refusals \
             (geom-core `polynomial_area_pieces`, `product`) are structural, and this block \
             is a span window of a C¹-gated patch of degrees ({}, {})",
            span_u.degree(),
            span_v.degree()
        )
    });
    pieces
        .iter()
        .map(certified_inf)
        .fold(f64::INFINITY, f64::min)
}

/// A knot vector's knots held as certification points.
fn held(kv: &KnotVector) -> Vec<Interval> {
    kv.knots().iter().map(|k| Interval::point(*k)).collect()
}

/// `at(i, j)` over the control window of the span cell `su × sv`,
/// row-major in `u` then `v`: the block a cell's quotients read.
fn on_window<X>(su: Span<'_>, sv: Span<'_>, at: impl Fn(usize, usize) -> X) -> Vec<X> {
    su.window()
        .flat_map(|iu| sv.window().map(move |iv| (iu, iv)))
        .map(|(iu, iv)| at(iu, iv))
        .collect()
}

#[cfg(test)]
mod moving_rows;

#[cfg(test)]
#[allow(clippy::expect_used)]
mod sups_fuzz;

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
pub(crate) mod tests {
    use super::*;
    use geom_core::spline::weight_scale::pow2_scaled;
    use geom_core::test_support::RawEnds as _;

    /// **The rational arm reads a crease as the end of one span and the
    /// start of the next.** A half cylinder, two rational quarter arcs
    /// in `u` joined at a double knot (a C⁰ crease at degree 2), has
    /// exactly the cells of its two halves built as separate patches:
    /// each cell reads its own span's window and nothing across the
    /// crease. [`patch_cells`] refuses the whole (`Crease`), and
    /// [`patch_cells_across_creases`] still refuses an integral one,
    /// whose arm differences the whole net.
    #[test]
    fn a_rational_crease_reads_as_two_patches() {
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let arc = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0)];
        let patch = |ku: Vec<f64>, rows: &[(f64, f64)], ws: &[f64]| {
            let ku = KnotVector::clamped(ku, 2).expect("kv");
            let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("kv");
            let mut control = Vec::new();
            let mut weights = Vec::new();
            for (&(x, y), &wt) in rows.iter().zip(ws) {
                for z in [0.0, 1.0] {
                    control.push(geom_core::Point3::new(x, y, z));
                    weights.push(wt);
                }
            }
            NurbsSurface::new(ku, kv, control, weights).expect("ok")
        };
        let whole = patch(
            vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
            &arc,
            &[1.0, w, 1.0, w, 1.0],
        );
        let left = patch(
            vec![0.0, 0.0, 0.0, 0.5, 0.5, 0.5],
            &arc[..3],
            &[1.0, w, 1.0],
        );
        let right = patch(
            vec![0.5, 0.5, 0.5, 1.0, 1.0, 1.0],
            &arc[2..],
            &[1.0, w, 1.0],
        );
        assert!(matches!(patch_cells(&whole), Err(PatchBoundError::Crease)));
        let read = |cells: Vec<PatchCell>| -> Vec<String> {
            cells.iter().map(|c| format!("{c:?}")).collect()
        };
        let mut halves = read(patch_cells(&left).expect("left"));
        halves.extend(read(patch_cells(&right).expect("right")));
        assert_eq!(
            read(patch_cells_across_creases(&whole).expect("whole")),
            halves
        );
        // A constant weight is the integral arm's, `1` or not.
        for c in [1.0, 2.0] {
            let integral = patch(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], &arc, &[c; 5]);
            assert!(
                matches!(
                    patch_cells_across_creases(&integral),
                    Err(PatchBoundError::Crease)
                ),
                "weights {c}"
            );
        }
    }

    /// **A wall of interval weights is bounded for every member**: each
    /// cell's lengths, area and curvature hold what the walls of numbers that
    /// its weights hold have there, both ends and mixed, at a scale that is
    /// not the unit one. *Breaks if* any of the five partials, or a ball about
    /// one, is read at one end of a weight.
    #[test]
    fn a_wall_of_interval_weights_is_bounded_for_every_member() {
        let ku = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("kv");
        let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("kv");
        let control: Vec<_> = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .into_iter()
            .flat_map(|(x, y)| [0.0, 1.0].map(|z| geom_core::Point3::new(x, y, z)))
            .collect();
        let middle = 5.0 * core::f64::consts::FRAC_1_SQRT_2;
        let ends = |k: usize| match k / 2 {
            1 => (middle - 0.01, middle + 0.01),
            _ => (5.0, 5.0),
        };
        let held = |k: KnotVector| {
            geom_core::spline::Knots::from(k)
                .map(Interval::point)
                .expect("held knots")
        };
        let wide = NurbsSurface::new(
            held(ku()),
            held(kv()),
            control
                .iter()
                .map(|p| geom_core::Point3::from_array(p.to_array().map(Interval::point)))
                .collect(),
            (0..6)
                .map(|k| Interval::from_bounds(ends(k).0, ends(k).1))
                .collect(),
        )
        .expect("a wall of interval weights");
        let held = rational_cells(&wide, 4).expect("bounded");
        assert!(held.iter().all(|c| c.m_inf > 0.0), "each normal is read");
        for way in 0..4 {
            let weights = (0..6)
                .map(|k| {
                    if way >> (k % 2) & 1 == 0 {
                        ends(k).0
                    } else {
                        ends(k).1
                    }
                })
                .collect();
            let member = NurbsSurface::new(ku(), kv(), control.clone(), weights).expect("a wall");
            let cells = rational_cells(&member.included(), 4).expect("bounded");
            assert_eq!(cells.len(), held.len());
            for (h, c) in held.iter().zip(&cells) {
                assert!(
                    h.m_inf <= c.m_inf
                        && h.m_sup >= c.m_sup
                        && h.s_u_sup >= c.s_u_sup
                        && h.s_v_sup >= c.s_v_sup,
                    "member {way}: {h:?} against {c:?}"
                );
                for (u, v) in [(0.0, 0.0), (0.5, 0.5), (1.0, 0.25), (0.25, 1.0)] {
                    let along = |(lo, hi): (f64, f64), t: f64| lo + t * (hi - lo);
                    let j = member.ders(along(h.u, u), along(h.v, v));
                    let read = [
                        (j.du, h.s_u),
                        (j.dv, h.s_v),
                        (j.duu, h.s_uu),
                        (j.duv, h.s_uv),
                        (j.dvv, h.s_vv),
                    ];
                    for ((d, held), ball) in read.into_iter().zip(h.balls) {
                        let d = d.to_array();
                        // The rounding of the member's own derivative.
                        let slack = 1e-13 * (1.0 + d.iter().fold(0.0, |m: f64, x| m.max(x.abs())));
                        let within = |(d, b): (&f64, &Interval)| {
                            b.lo() - slack <= *d && *d <= b.hi() + slack
                        };
                        assert!(
                            d.iter().zip(&held).all(within),
                            "member {way}: {d:?} {held:?}"
                        );
                        let off = d
                            .iter()
                            .zip(&ball.centre)
                            .map(|(d, c)| (d - c.lo()).powi(2));
                        let wide = ball.centre.iter().map(|c| c.hi() - c.lo()).sum::<f64>();
                        assert!(
                            off.sum::<f64>().sqrt() <= ball.reach + wide + slack,
                            "member {way}: {d:?} outside {ball:?}"
                        );
                    }
                }
            }
        }
    }

    /// **A span cell's key holds both ends of each weight**, so two walls
    /// whose weights part at either end alone have two readings, and the memo
    /// that is read at the key keeps them apart. *Breaks if* the key names a
    /// weight by one end.
    #[test]
    fn a_cells_key_holds_both_ends_of_a_weight() {
        let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("kv");
        let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
            .map(|(x, y)| geom_core::Point3::new(x, y, 0.0))
            .to_vec();
        let net = NurbsSurface::new(kv(), kv(), control, vec![1.0, 1.0, 1.0, 5.0]).expect("ok");
        let key = |lo: f64, hi: f64| {
            let wall = net.fixture_at(|x: f64| match x {
                5.0 => Interval::from_bounds(lo, hi),
                _ => Interval::point(x),
            });
            let chart = SpanCells::of(&wall).expect("a chart");
            assert_eq!(chart.cells().len(), 1);
            chart.key(1, chart.cells()[0].0)
        };
        // One scale for all three, so that only the end read differs.
        let whole = key(1.25, 1.75);
        assert_eq!(whole, key(1.25, 1.75));
        assert_ne!(whole, key(1.25, 1.5), "the upper end");
        assert_ne!(whole, key(1.5, 1.75), "the lower end");
    }

    /// **The bound refuses a weight that some members take out of the regime**,
    /// at either end. A carrier's door refuses such a weight, so the net is
    /// made past it. *Breaks if* the licence is asked of one end.
    #[test]
    fn a_weight_out_of_the_regime_at_one_end_is_refused() {
        let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("kv");
        let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
            .map(|(x, y)| geom_core::Point3::new(x, y, 0.0))
            .to_vec();
        let net = NurbsSurface::new(kv(), kv(), control, vec![1.0, 1.0, 1.0, 5.0]).expect("ok");
        let read = |lo: f64, hi: f64| {
            let held = |x: f64| match x {
                5.0 => Interval::from_bounds(lo, hi),
                _ => Interval::point(x),
            };
            quotient_weights(&net.fixture_at(held)).map(|_| ())
        };
        assert!(read(4.0, 6.0).is_ok());
        for (lo, hi) in [(-1.0, 6.0), (0.0, 6.0), (4.0, f64::INFINITY)] {
            assert!(
                matches!(read(lo, hi), Err(PatchBoundError::NonPositiveWeight)),
                "[{lo}, {hi}]: {:?}",
                read(lo, hi)
            );
        }
    }

    /// **The stop is on the work, both degrees and the spans counted**: a
    /// long thin patch reads where a square one of a third its degree does
    /// not, spans count as degree does, and a patch of ordinary degree is
    /// read however many spans it has.
    #[test]
    fn a_patch_is_stopped_for_its_work_and_not_its_degree() {
        let check = |(p, m): (usize, usize), (q, n): (usize, usize), raise: usize| {
            TooCostly::check((p, m + 1), (q, n + 1), raise)
        };
        let reads = |u, v, raise| check(u, v, raise).is_ok();
        assert!(reads((100, 1), (1, 1), 5) && reads((1, 1), (57, 1), 5));
        assert!(reads((16, 1), (16, 1), 5) && !reads((29, 1), (29, 1), 5));
        assert!(!reads((200, 1), (1, 1), 5) && !reads((1, 1), (100, 1), 5));
        assert!(reads((29, 10), (1, 1), 5) && !reads((29, 20), (1, 1), 5));
        // 5·11 and 3·18 are within 56, 5·12 and 3·19 are not.
        assert!(reads((11, 40), (11, 40), 5) && !reads((12, 40), (11, 40), 5));
        assert!(reads((18, 40), (18, 40), 3) && !reads((19, 40), (18, 40), 3));
        assert_eq!(
            check((29, 2), (29, 1), 5).err(),
            Some(TooCostly {
                degrees: (29, 29),
                spans: (2, 1),
            })
        );
    }

    /// **A rational patch too costly to bound refuses, and an integral one
    /// of those degrees reads.**
    #[test]
    fn a_rational_patch_too_costly_to_bound_refuses() {
        let p = 200;
        let kv = |p: usize| {
            KnotVector::clamped([vec![0.0; p + 1], vec![1.0; p + 1]].concat(), p).expect("kv")
        };
        #[allow(clippy::cast_precision_loss)]
        let control: Vec<_> = (0..2 * (p + 1))
            .map(|k| geom_core::Point3::new((k / 2) as f64 / p as f64, (k % 2) as f64, 0.0))
            .collect();
        let mut weights = vec![1.0; 2 * (p + 1)];
        let cells = |weights: &[f64]| {
            patch_cells(
                &NurbsSurface::new(kv(p), kv(1), control.clone(), weights.to_vec()).expect("ok"),
            )
        };
        assert!(cells(&weights).is_ok());
        weights[7] = 1.5;
        assert_eq!(cells(&weights).err(), Some(PatchBoundError::TooCostly));
    }

    /// **A high degree certifies on both arms, past the binomials an
    /// `f64` holds.** An integral bidegree `(19, 1)` Bézier, and the same
    /// net with one weight off `1`, whose second partials are read at
    /// `3 · 19 = 57`: every cell of each has an area floor above zero
    /// and at most its sup. An integral patch of
    /// degree 29 reads its area floor at `57`.
    #[test]
    fn a_high_degree_certifies_on_both_arms() {
        let ku = KnotVector::clamped([vec![0.0; 20], vec![1.0; 20]].concat(), 19).expect("kv");
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("kv");
        let mut control = Vec::new();
        for i in 0..20u32 {
            for j in 0..2u32 {
                let (u, v) = (f64::from(i) / 19.0, f64::from(j));
                control.push(geom_core::Point3::new(u, v, 0.2 * u * v + 0.1 * u * u));
            }
        }
        let mut off = vec![1.0; 40];
        off[7] = 1.5;
        for (arm, weights) in [("integral", vec![1.0; 40]), ("rational", off)] {
            let n =
                NurbsSurface::new(ku.clone(), kv.clone(), control.clone(), weights).expect("ok");
            let cells = if arm == "integral" {
                patch_cells(&n)
            } else {
                // One piece a cell, for the row's own cost.
                rational_cells(&n.included(), 1)
            };
            for c in cells.expect("a (19, 1) patch certifies") {
                assert!(
                    0.0 < c.m_inf && c.m_inf <= c.m_sup && c.m_sup.is_finite(),
                    "{arm}: floor {} and sup {}",
                    c.m_inf,
                    c.m_sup
                );
            }
        }
        let p = 29;
        let ku = KnotVector::clamped([vec![0.0; p + 1], vec![1.0; p + 1]].concat(), p).expect("kv");
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("kv");
        let mut control = Vec::new();
        for i in 0..=p {
            for j in 0..2u32 {
                #[allow(clippy::cast_precision_loss)]
                let u = i as f64 / p as f64;
                let v = f64::from(j);
                control.push(geom_core::Point3::new(u, v, 0.1 * u * u + 0.2 * u * v));
            }
        }
        let n = NurbsSurface::new(ku, kv, control, vec![1.0; 2 * (p + 1)]).expect("ok");
        let cells = patch_cells(&n).expect("an integral patch certifies");
        // `S_u × S_v = (−z_u, −z_v, 1)`, a norm of at least one.
        assert!(
            cells.iter().all(|c| 0.9 < c.m_inf && c.m_inf <= c.m_sup),
            "p = {p}: {:?}",
            cells.iter().map(|c| c.m_inf).collect::<Vec<_>>()
        );
    }

    /// `n` with every weight multiplied by `2^k`.
    pub(crate) fn weights_times_pow2(n: &NurbsSurface<f64>, k: i32) -> NurbsSurface<f64> {
        NurbsSurface::new(
            n.knots_u_f64_interim().clone(),
            n.knots_v_f64_interim().clone(),
            n.control().to_vec(),
            n.weights().iter().map(|&w| pow2_scaled(w, k)).collect(),
        )
        .expect("an exact power-of-two scale of door-valid weights")
    }

    /// The rational quarter cylinder, weights `1, 1, s, s, 1, 1`.
    fn quarter_cylinder() -> NurbsSurface<f64> {
        let s = core::f64::consts::FRAC_PI_4.cos();
        let kv2 = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("kv2");
        let kv1 = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("kv1");
        let control = vec![
            geom_core::Point3::new(1.0, 0.0, 0.0),
            geom_core::Point3::new(1.0, 0.0, 1.0),
            geom_core::Point3::new(1.0, 1.0, 0.0),
            geom_core::Point3::new(1.0, 1.0, 1.0),
            geom_core::Point3::new(0.0, 1.0, 0.0),
            geom_core::Point3::new(0.0, 1.0, 1.0),
        ];
        NurbsSurface::new(kv2, kv1, control, vec![1.0, 1.0, s, s, 1.0, 1.0]).expect("door")
    }

    /// **One power of two on every weight moves no cell**, at either
    /// end of the `f64` range. At `2⁻³⁰⁰` the `w²` the cross-product
    /// sup divides by underflows to zero, at `2³⁰⁰` it overflows, and
    /// at `2⁻¹⁰⁷⁰` the weights themselves are subnormal — on the
    /// dyadic net, whose weights keep every bit there. Each scale
    /// describes the same surface, so every cell is the unit face's to
    /// the bit.
    #[test]
    fn a_uniform_weight_scale_moves_no_cell() {
        let cylinder = quarter_cylinder();
        let dyadic = NurbsSurface::new(
            cylinder.knots_u_f64_interim().clone(),
            cylinder.knots_v_f64_interim().clone(),
            cylinder.control().to_vec(),
            vec![1.0, 1.0, 0.75, 0.75, 1.0, 1.0],
        )
        .expect("door");
        for (name, unit, scales) in [
            ("cylinder", &cylinder, &[-1000, -300, -1, 1, 300, 1000][..]),
            ("dyadic", &dyadic, &[-1070][..]),
        ] {
            let want = format!("{:?}", patch_cells(unit).expect("the unit face's cells"));
            for &k in scales {
                let scaled = weights_times_pow2(unit, k);
                let got = patch_cells(&scaled).unwrap_or_else(|e| {
                    panic!("{name} at 2^{k}: a uniformly scaled face refused: {e}")
                });
                assert_eq!(format!("{got:?}"), want, "{name} at 2^{k}: the cells moved");
            }
        }
    }

    /// **A constant weight is the integral arm's.** The quarter
    /// cylinder's net with every weight one constant (`2`, `3`, `0.1`) is
    /// the polynomial patch on that net (`constant_weight`). Its cells,
    /// plain and refined, are the unit-weight net's to the bit, since
    /// that arm reads the control net alone; the rational arm would cut
    /// each span into its own pieces.
    #[test]
    fn a_constant_weight_takes_the_integral_arm() {
        let cylinder = quarter_cylinder();
        let constant = |w: f64| {
            NurbsSurface::new(
                cylinder.knots_u_f64_interim().clone(),
                cylinder.knots_v_f64_interim().clone(),
                cylinder.control().to_vec(),
                vec![w; 6],
            )
            .expect("door")
        };
        let unit = constant(1.0);
        let want = format!("{:?}", patch_cells(&unit).expect("unit"));
        let want_refined = format!("{:?}", patch_cells_refined(&unit, 4).expect("unit"));
        for w in [2.0, 3.0, 0.1] {
            let net = constant(w);
            assert_eq!(
                format!("{:?}", patch_cells(&net).expect("constant")),
                want,
                "weight {w}: the cells are not the unit net's"
            );
            assert_eq!(
                format!("{:?}", patch_cells_refined(&net, 4).expect("constant")),
                want_refined,
                "weight {w}: the refined cells are not the unit net's"
            );
        }
    }

    /// Every patch-bound refusal names what the caller changes in the
    /// description, not only which structural fact refused. Nothing
    /// here delegates: the prose is this module's at every arm, which
    /// is what its consumers print.
    #[test]
    fn every_patch_bound_error_arm_names_a_recourse() {
        // A vocabulary, not a part-of-speech test: an arm that names
        // the thing a caller supplies satisfies the claim the same way
        // an imperative does.
        const RECOURSE_WORDS: &[&str] = &["describe", "supply", "widen", "split"];
        use strum::IntoEnumIterator;
        for arm in PatchBoundError::iter() {
            let msg = arm.to_string();
            assert_eq!(msg, arm.note(), "Display is the shared note");
            // One ending, a labelled repair: a valid face reaches every
            // arm, so none ends on the kernel-defect dead end.
            assert_eq!(
                test_utils::refusal::recourse_markers(&msg),
                1,
                "not exactly one ending: {msg}"
            );
            assert!(
                !msg.contains(geom_core::KERNEL_DEFECT_ENDING),
                "a refusal input reaches ends on the dead end: {msg}"
            );
            // The narrow-span decision tells one story on both arms.
            let narrow = matches!(
                arm,
                PatchBoundError::RefinementFailed | PatchBoundError::DerivedKnots
            );
            assert_eq!(
                msg.contains(NARROW_SPAN) && msg.ends_with(NARROW_SPAN_RECOURSE),
                narrow,
                "the narrow span's story on the wrong arms: {msg}"
            );
            let lower = msg.to_lowercase();
            assert!(
                RECOURSE_WORDS.iter().any(|w| lower.contains(w)),
                "no recourse in: {msg}"
            );
        }
    }

    /// **Colliding split points do not zero a second partial.** On a
    /// [`NARROW_SPAN`] refinement can raise a multiplicity to `p` after
    /// the C¹ gate passed, and the derived vector stops being clamped.
    /// That must refuse typed or bound the partial — never read it as
    /// zero.
    /// `x = Σ i³·N_i(u)` on a degree-3 `u` with knots `½, ½ + 3 ulp` has
    /// `S_uu ≠ 0`; both arms (unit and non-unit weights), at two split
    /// counts.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn colliding_split_points_do_not_zero_the_second_partial() {
        let (a, b) = (0.5_f64, f64::from_bits(0.5_f64.to_bits() + 3));
        let ku =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, a, b, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let mut control = Vec::new();
        for i in 0..nu {
            for j in 0..nv {
                #[allow(clippy::cast_precision_loss)]
                let (x, y) = (i as f64, j as f64);
                control.push(geom_core::Point3::new(x * x * x, y, 0.0));
            }
        }
        for (arm, w) in [("integral", 1.0), ("rational", 1.5)] {
            let mut weights = vec![1.0; nu * nv];
            weights[nv] = w;
            let n = NurbsSurface::new(ku.clone(), kv.clone(), control.clone(), weights).unwrap();
            for splits in [8, 12] {
                match patch_cells_refined(&n, splits) {
                    // A typed refusal is an honest answer: `DerivedKnots`
                    // at 8 splits; at 12 the insertion chain itself
                    // refuses, `RefinementFailed`. Either names the span
                    // as the lever.
                    Err(e) => {
                        assert_eq!(
                            e,
                            if splits == 8 {
                                PatchBoundError::DerivedKnots
                            } else {
                                PatchBoundError::RefinementFailed
                            },
                            "{arm} @ {splits}"
                        );
                        assert!(
                            e.to_string().ends_with(NARROW_SPAN_RECOURSE),
                            "{arm} @ {splits}: {e}"
                        );
                    }
                    Ok(cells) => assert!(
                        cells.iter().any(|c| c.s_uu[0].hi() > 0.0),
                        "{arm} @ {splits}: x = Σ i³·N_i(u) has S_uu ≠ 0, but every cell's \
                         S_uu.x is {:?}",
                        cells[0].s_uu[0]
                    ),
                }
            }
        }
    }

    /// An integral biquadratic with interior knots, or its rational twin
    /// with weights varying along both directions.
    fn biquadratic(rational: bool) -> NurbsSurface<f64> {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2)
            .expect("valid");
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for i in 0..6u32 {
            for j in 0..6u32 {
                let (u, v) = (f64::from(i) * 0.2, f64::from(j) * 0.2);
                control.push(geom_core::Point3::new(
                    u + 0.1 * v * v,
                    v,
                    0.3 * u * (1.0 - u) + 0.2 * v * v,
                ));
                weights.push(if rational {
                    1.0 + 0.6 * f64::from((i * 6 + j) % 5) / 4.0
                } else {
                    1.0
                });
            }
        }
        NurbsSurface::new(kv.clone(), kv, control, weights).expect("valid")
    }

    /// A rational biquadratic whose weights vary strongly along `v` (the
    /// middle `v` column carries the large weights), found by a seeded
    /// search for a patch on which the `w_v` term of the retired `m_sup`
    /// recipe kept the bound above the sample.
    fn strong_v() -> NurbsSurface<f64> {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("valid");
        let control = [
            (-0.891, -0.073, -0.646),
            (0.257, -0.311, -0.081),
            (0.577, -0.584, 0.283),
            (-0.841, -0.157, 0.184),
            (0.203, 0.789, 0.876),
            (0.146, 0.698, 0.284),
            (0.739, -0.405, 0.519),
            (0.801, -0.122, -0.214),
            (0.903, -0.323, -0.794),
        ]
        .map(|(x, y, z)| geom_core::Point3::new(x, y, z))
        .to_vec();
        let weights = vec![
            0.287, 2.163, 0.446, 0.227, 0.857, 0.908, 0.399, 7.160, 0.861,
        ];
        NurbsSurface::new(kv.clone(), kv, control, weights).expect("valid")
    }

    /// A rational patch of bidegree `(2, 1)` whose weights vary along the
    /// degree-1 direction.
    fn ruled() -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("valid");
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("valid");
        let control = [
            (1.0, 0.0, 0.0),
            (1.0, 0.0, 1.0),
            (1.0, 1.0, 0.0),
            (1.0, 1.0, 1.2),
            (0.0, 1.0, 0.0),
            (0.0, 1.0, 0.9),
        ]
        .map(|(x, y, z)| geom_core::Point3::new(x, y, z))
        .to_vec();
        let weights = vec![1.0, 2.5, 0.7, 1.6, 1.0, 0.5];
        NurbsSurface::new(ku, kv, control, weights).expect("valid")
    }

    /// Two rational quarter arcs in `u` joined at a double knot, ruled in
    /// `v`: a half cylinder with a crease that only the doors across
    /// creases admit. `s` is the arcs' middle weight, `cos 45°`.
    fn creased(s: f64) -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).expect("ku");
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("kv");
        let arc = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0)];
        let control = arc
            .iter()
            .flat_map(|&(x, y)| [0.0, 1.0].map(|z| geom_core::Point3::new(x, y, z)))
            .collect();
        let weights = [1.0, s, 1.0, s, 1.0].iter().flat_map(|&w| [w; 2]).collect();
        NurbsSurface::new(ku, kv, control, weights).expect("door")
    }

    /// **A chart's sups are its cells' own**, cell for cell and bit for
    /// bit: the table that forms no area and no ball, its span cells in
    /// parallel, reads what [`patch_cells_across_creases`] reads serially.
    /// On both arms, across a crease, over a weight that varies along one
    /// axis, along both and along none.
    #[test]
    fn a_charts_sups_are_its_cells() {
        use core::f64::consts::FRAC_1_SQRT_2;
        for (name, chart) in [
            ("a quarter cylinder", quarter_cylinder()),
            ("a creased half cylinder", creased(FRAC_1_SQRT_2)),
            ("sixteen rational spans", biquadratic(true)),
            ("sixteen integral spans", biquadratic(false)),
            ("one constant weight", {
                weights_times_pow2(&biquadratic(false), 3)
            }),
            ("a Möbius ruling", ruled()),
            ("strong weights", strong_v()),
        ] {
            let cells = patch_cells_across_creases(&chart).expect("covered");
            let sups = chart_sups(&chart).expect("covered");
            assert_eq!(cells.len(), sups.len(), "{name}");
            for (c, s) in cells.iter().zip(sups.iter()) {
                assert_eq!((c.u, c.v), (s.u, s.v), "{name}");
                let want = [c.s_u, c.s_v, c.s_uu, c.s_uv, c.s_vv].map(|b| box_norm_sup(&b));
                assert_eq!(want, [s.s_u, s.s_v, s.s_uu, s.s_uv, s.s_vv], "{name}");
            }
        }
        // The two doors refuse alike: a crease on the integral arm.
        let flat = creased(1.0);
        for _ in 0..2 {
            assert_eq!(chart_sups(&flat).err(), Some(PatchBoundError::Crease));
        }
    }

    /// **A chart is bounded once for its numbers**: another surface value
    /// of the same bits, on this thread or another, reads the table that is
    /// held, and a chart that differs in one control point, one weight or
    /// one knot has its own. Red where the table is held on the surface or
    /// on the thread, or where the key leaves a number out.
    #[test]
    fn a_chart_is_bounded_once_for_its_numbers() {
        // No other row's chart, since the tables are the process's.
        let chart = |x: f64, w: f64, k: f64| {
            let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, k, 1.0, 1.0, 1.0], 2).expect("ku");
            let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("kv");
            let control = [(x, 0.0), (1.0, 0.7), (0.4, 1.0), (0.0, 1.1)]
                .iter()
                .flat_map(|&(x, y)| [0.0, 1.0].map(|z| geom_core::Point3::new(x, y, z)))
                .collect();
            let weights = vec![1.0, 1.0, w, 0.9, 1.0, 1.0, 1.0, 1.0];
            NurbsSurface::new(ku, kv, control, weights).expect("door")
        };
        let formed = |chart: &NurbsSurface<f64>| {
            let before = chart_sups_formed();
            let sups = chart_sups(chart).expect("covered");
            (chart_sups_formed() - before, sups)
        };
        let (first, held) = formed(&chart(1.23, 0.8, 0.41));
        assert_eq!(first, 1, "the first ask forms it");
        let (again, same) = formed(&chart(1.23, 0.8, 0.41));
        assert_eq!(again, 0, "another value of the same bits");
        assert!(Arc::ptr_eq(&held, &same));
        let (there, same) = std::thread::spawn(move || formed(&chart(1.23, 0.8, 0.41)))
            .join()
            .expect("the thread ends");
        assert_eq!(there, 0, "another thread");
        assert!(Arc::ptr_eq(&held, &same));
        for (what, other) in [
            ("a control point", chart(1.24, 0.8, 0.41)),
            ("a weight", chart(1.23, 0.81, 0.41)),
            ("a knot", chart(1.23, 0.8, 0.42)),
        ] {
            assert_eq!(formed(&other).0, 1, "{what} moved");
        }
    }

    /// **The area floor reads each cell's own normal.** Each cell's
    /// [`PatchCell::m_inf`] is checked against `‖S_u × S_v‖` on a 5×5
    /// grid over the cell: never above the least certified upper end
    /// of the samples (soundness: the true inf is at most any sampled
    /// value), and at least a measured share of the least sampled
    /// value (the floor follows the normal as it turns). The quarter
    /// cylinder's normal turns through a right angle, so a floor read
    /// along one fixed direction collapses to zero on the cells where
    /// the normal is across it; the other fixtures are the meter row's.
    #[test]
    fn the_area_floor_reads_each_cells_own_normal() {
        // Measured worst share: `0.937` (the degree-1 fixture; `0.996`
        // the rational twin, `0.999` the integral arm and the cylinder),
        // with about a tenth to spare.
        const FLOOR_SHARE: f64 = 0.85;
        for (name, n, splits, share) in [
            ("integral", biquadratic(false), 4, true),
            ("rational", biquadratic(true), 4, true),
            ("rational degree-1 v", ruled(), 4, true),
            (
                "quarter cylinder",
                quarter_cylinder(),
                RATIONAL_CERT_SPLITS,
                true,
            ),
            // Soundness only: near the corner `(0.31, 0.13)` the area
            // falls to `0.036` of its scale and the normal turns inside a
            // piece, so the cell there reads the conservative zero.
            ("rational strong v", strong_v(), RATIONAL_CERT_SPLITS, false),
        ] {
            let lifted = n.included::<geom_core::Interval>();
            let cells = patch_cells_refined(&n, splits).expect("covered");
            let mut worst = f64::INFINITY;
            for c in &cells {
                let (mut least_hi, mut least) = (f64::INFINITY, f64::INFINITY);
                for a in 0..5u32 {
                    for b in 0..5u32 {
                        let u = c.u.0 + (c.u.1 - c.u.0) * f64::from(a) / 4.0;
                        let v = c.v.0 + (c.v.1 - c.v.0) * f64::from(b) / 4.0;
                        let jet = lifted.ders(
                            <Interval as geom_core::Real>::from_f64(u),
                            <Interval as geom_core::Real>::from_f64(v),
                        );
                        let m = geom_core::interval::norm_sq(&cross(
                            &jet.du.to_array(),
                            &jet.dv.to_array(),
                        ))
                        .sqrt();
                        least_hi = least_hi.min(m.hi());
                        let f = n.ders(u, v);
                        least = least.min(f.du.cross(f.dv).norm());
                    }
                }
                assert!(
                    c.m_inf <= least_hi,
                    "{name}: m_inf {:e} above a sampled ‖S_u × S_v‖ {least_hi:e} on {:?} × {:?}",
                    c.m_inf,
                    c.u,
                    c.v
                );
                worst = worst.min(c.m_inf / least);
            }
            assert!(
                !share || worst >= FLOOR_SHARE,
                "{name}: a cell's floor reads {worst} of its least sampled ‖S_u × S_v‖"
            );
        }
    }

    /// **A rational cell reads only its own points.** On a rational
    /// biquadratic with two nonempty `u` spans, the last `u` row of
    /// control points and weights is active on the second span alone:
    /// moving it a hundredfold leaves every first-span cell bit-identical
    /// (its extents, its five signed boxes and its four meters).
    #[test]
    fn a_rational_cell_reads_only_its_own_points() {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0], 2).expect("valid");
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("valid");
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let patch = |far: f64| {
            let mut control = Vec::new();
            let mut weights = Vec::new();
            for i in 0..nu {
                for j in 0..nv {
                    #[allow(clippy::cast_precision_loss)]
                    let (x, y) = (i as f64, j as f64);
                    let last = i + 1 == nu;
                    control.push(geom_core::Point3::new(
                        x * if last { far } else { 1.0 },
                        y,
                        0.3 * x * y,
                    ));
                    weights.push(if last { far } else { 1.0 + 0.2 * (x + y) });
                }
            }
            NurbsSurface::new(ku.clone(), kv.clone(), control, weights).expect("valid")
        };
        let first_span = |far: f64| -> Vec<Vec<u64>> {
            patch_cells_refined(&patch(far), 4)
                .expect("covered")
                .iter()
                .filter(|c| c.u.1 <= 1.0)
                .map(|c| {
                    let boxes = [c.s_u, c.s_v, c.s_uu, c.s_uv, c.s_vv];
                    [c.u.0, c.u.1, c.v.0, c.v.1]
                        .into_iter()
                        .chain(boxes.iter().flatten().flat_map(|i| [i.lo(), i.hi()]))
                        .chain([c.s_u_sup, c.s_v_sup, c.m_sup, c.m_inf])
                        .map(f64::to_bits)
                        .collect()
                })
                .collect()
        };
        let (near, far) = (first_span(1.0), first_span(100.0));
        assert_eq!(near.len(), 16, "the first span's cells at four splits");
        assert_eq!(near, far, "a first-span cell read the last u row");
    }

    /// **The cells are the second order's pieces, at the schedule's
    /// count at any degree.** The rational arm halves each cell's
    /// quotients, so a biquintic, whose second order sits at degree
    /// `15`, reads all `16` pieces per span direction at `16` splits.
    /// The row pins the count and that the cells tile the domain, each
    /// extent meeting the next end to end, so extents counted otherwise
    /// than the pieces leave a gap or an overlap.
    #[test]
    fn the_rational_cells_tile_each_span_at_the_second_orders_count() {
        let kv = KnotVector::clamped([vec![0.0; 6], vec![1.0; 6]].concat(), 5).expect("valid");
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for i in 0..6u32 {
            for j in 0..6u32 {
                let (u, v) = (f64::from(i) * 0.2, f64::from(j) * 0.2);
                control.push(geom_core::Point3::new(u, v, 0.4 * u * v - 0.2 * u * u));
                weights.push(1.0 + 0.3 * f64::from((i + 2 * j) % 3));
            }
        }
        let n = NurbsSurface::new(kv.clone(), kv, control, weights).expect("valid");
        let cells = patch_cells_refined(&n, RATIONAL_CERT_SPLITS).expect("covered");
        assert_eq!(cells.len(), 16 * 16, "a biquintic's pieces at 16 splits");
        let ends = |axis: fn(&PatchCell) -> (f64, f64)| {
            let mut e: Vec<(f64, f64)> = cells.iter().map(axis).collect();
            e.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            e.dedup();
            e
        };
        for (what, e) in [("u", ends(|c| c.u)), ("v", ends(|c| c.v))] {
            assert_eq!(e.len(), 16, "{what}: {e:?}");
            assert_eq!(e.first().map(|x| x.0), Some(0.0), "{what}: {e:?}");
            assert_eq!(e.last().map(|x| x.1), Some(1.0), "{what}: {e:?}");
            assert!(
                e.windows(2).all(|w| w[0].1 == w[1].0),
                "{what}: the extents do not meet end to end: {e:?}"
            );
        }
    }

    /// **The meters' vector sups bound every sampled magnitude, and sit
    /// within a measured factor of the box readings they replace**, on
    /// both arms and through a degree-1 direction. Each cell's
    /// `s_u_sup`, `s_v_sup` and `m_sup` is checked against `‖S_u‖`,
    /// `‖S_v‖` and `‖S_u × S_v‖` evaluated on a 5×5 grid over the cell,
    /// and against the cell's box readings in the fixture's own frame
    /// (`norm_sup` of the componentwise enclosures, and for `m` the
    /// smaller of the box cross product's and the Gram determinant's upper
    /// end).
    ///
    /// The fixtures: an integral biquadratic with interior knots, its
    /// rational twin with weights varying along both directions, a
    /// rational biquadratic whose weights vary strongly along `v` and
    /// whose `S − c` is not collinear with `Ã_u`, and a rational patch of
    /// bidegree `(2, 1)` whose weights vary along the degree-1 direction,
    /// which a Möbius reparameterization makes genuinely curve in
    /// parameter. Dropping any of the integral arm's centred cross
    /// bound's three spread terms reads under a sampled magnitude; a
    /// speed loosened by `1e-9` of itself reads over its box ceiling
    /// (one far below the ceiling's `1e-12`, `1e-13` say, does not), and
    /// `m_sup` loosened by a fifth.
    /// The rational arm's terms are the quotient statement's, whose own
    /// rows drop them (`geom_core::spline::derivative`).
    ///
    /// The samples are `f64` evaluations, so the soundness comparison
    /// allows `1e-12` of the sampled value for their rounding, decades
    /// under what a dropped term costs.
    #[test]
    fn the_meter_sups_bound_every_sampled_magnitude() {
        use geom_core::interval::{dot, norm_sq};
        // The speeds are never above the box in ℝ, on either arm: each
        // coefficient vector (the integral arm's derived control vectors,
        // the rational arm's ratios `ã_k/b_k`) lies in the box, whose
        // norm sup is the box reading. So the speed ceiling is the claim
        // itself, `1` plus rounding: measured at most `1 + 4.5e-16`.
        // `m_sup` has no such claim on the integral arm — the cross of two
        // hulls is not the box of the cross — and measures `1.024`× there
        // (at most `1.0`× on the rational fixtures, `0.90`× strong-`v`,
        // where the box cross product loses the correlation the area
        // quotient keeps); its ceiling is that worst with about a tenth to
        // spare.
        const SPEED_CEILING: f64 = 1.0 + 1e-12;
        const M_CEILING: f64 = 1.13;
        let names = ["‖S_u‖", "‖S_v‖", "‖S_u × S_v‖"];
        for (name, n) in [
            ("integral", biquadratic(false)),
            ("rational", biquadratic(true)),
            ("rational strong v", strong_v()),
            ("rational degree-1 v", ruled()),
        ] {
            let cells = patch_cells_refined(&n, 4).expect("covered");
            assert!(cells.len() >= 16, "{name}: {} cells", cells.len());
            for c in &cells {
                let sups = [c.s_u_sup, c.s_v_sup, c.m_sup];
                for a in 0..5u32 {
                    for b in 0..5u32 {
                        let u = c.u.0 + (c.u.1 - c.u.0) * f64::from(a) / 4.0;
                        let v = c.v.0 + (c.v.1 - c.v.0) * f64::from(b) / 4.0;
                        let jet = n.window_at(u, v).expect("in domain").ders_in_span(u, v);
                        let got = [jet.du.norm(), jet.dv.norm(), jet.du.cross(jet.dv).norm()];
                        for (q, g) in got.iter().enumerate() {
                            assert!(
                                *g <= sups[q] + 1e-12 * g,
                                "{name}: {} = {g:e} at ({u}, {v}) above the cell's sup {:e}",
                                names[q],
                                sups[q]
                            );
                        }
                    }
                }
                let gram = (norm_sq(&c.s_u) * norm_sq(&c.s_v) - dot(&c.s_u, &c.s_v).sqr())
                    .clamped_to(0.0, f64::INFINITY)
                    .sqrt()
                    .hi();
                let boxed = [
                    norm_sup(&c.s_u),
                    norm_sup(&c.s_v),
                    norm_sup(&cross(&c.s_u, &c.s_v)).min(gram),
                ];
                for q in 0..3 {
                    let ceiling = if q == 2 { M_CEILING } else { SPEED_CEILING };
                    assert!(
                        sups[q] <= ceiling * boxed[q],
                        "{name}: sup {} = {:e} is {}× the box reading {:e} on {:?} × {:?}",
                        names[q],
                        sups[q],
                        sups[q] / boxed[q],
                        boxed[q],
                        c.u,
                        c.v
                    );
                }
            }
        }
    }

    /// A deterministic draw in `[-1, 1)` (an LCG, so the row is replayable).
    fn draw(state: &mut u64) -> f64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        #[allow(clippy::cast_precision_loss)]
        let unit = (*state >> 11) as f64 / (1u64 << 53) as f64;
        2.0 * unit - 1.0
    }

    /// **A ball and its algebra hold every value they claim to**, over
    /// 300 drawn pairs of coefficient-vector lists (4 to 25 vectors, a
    /// cluster a drawn distance off the origin, tight to wider than that
    /// distance): every sampled hull point of each list lies within the
    /// ball's reach of its centre, and every sampled pair's dot product,
    /// squared norm and cross product lie in [`Ball::dot`],
    /// [`Ball::norm_sq`] and [`Ball::cross`]. The form a meter reads lies
    /// in the hull, so the sampled hull is the stronger oracle.
    #[test]
    fn a_ball_and_its_algebra_hold_every_sampled_value() {
        let mut state = 0xba11_u64;
        let list = |state: &mut u64| -> Vec<[f64; 3]> {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let n = 4 + (draw(state).abs() * 21.0) as usize;
            let off = 2.0 * draw(state);
            let spread = [1e-3, 0.1, 1.0, 3.0][(draw(state).abs() * 3.99) as usize];
            let dir = [draw(state), draw(state), draw(state)];
            (0..n)
                .map(|_| core::array::from_fn(|i| off * dir[i] + spread * draw(state)))
                .collect()
        };
        let sample = |vs: &[[f64; 3]], state: &mut u64| -> [f64; 3] {
            let w: Vec<f64> = vs.iter().map(|_| draw(state).abs().powi(3)).collect();
            let total: f64 = w.iter().sum();
            core::array::from_fn(|i| w.iter().zip(vs).map(|(a, v)| a * v[i]).sum::<f64>() / total)
        };
        let iv = |vs: &[[f64; 3]]| -> Vec<[Interval; 3]> {
            vs.iter().map(|v| v.map(Interval::point)).collect()
        };
        let holds = |x: Interval, v: f64| {
            x.lo() <= v * (1.0 + 1e-12) + 1e-12 && v <= x.hi() * (1.0 + 1e-12) + 1e-12
        };
        for case in 0..300 {
            let (a, b) = (list(&mut state), list(&mut state));
            let (ba, bb) = (Ball::of_vectors(&iv(&a)), Ball::of_vectors(&iv(&b)));
            assert!(ba.is_certified() && bb.is_certified(), "case {case}");
            let ab = ba.cross(&bb);
            for _ in 0..200 {
                let (x, y) = (sample(&a, &mut state), sample(&b, &mut state));
                let off_centre = (0..3)
                    .map(|i| (x[i] - ba.centre[i].lo()).powi(2))
                    .sum::<f64>()
                    .sqrt();
                assert!(
                    off_centre <= ba.reach * (1.0 + 1e-12) + 1e-12,
                    "case {case}: a hull point {off_centre:e} from the centre, reach {:e}",
                    ba.reach
                );
                let d = x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
                assert!(
                    holds(ba.dot(&bb), d),
                    "case {case}: dot {d:e} outside {:?}",
                    ba.dot(&bb)
                );
                let n2 = x[0] * x[0] + x[1] * x[1] + x[2] * x[2];
                assert!(
                    holds(ba.norm_sq(), n2),
                    "case {case}: ‖x‖² {n2:e} outside {:?}",
                    ba.norm_sq()
                );
                let c = [
                    x[1] * y[2] - x[2] * y[1],
                    x[2] * y[0] - x[0] * y[2],
                    x[0] * y[1] - x[1] * y[0],
                ];
                let from = (0..3)
                    .map(|i| {
                        (c[i] - geom_core::mid_param(ab.centre[i].lo(), ab.centre[i].hi())).powi(2)
                    })
                    .sum::<f64>()
                    .sqrt();
                let slack = (0..3)
                    .map(|i| ab.centre[i].hi() - ab.centre[i].lo())
                    .sum::<f64>();
                assert!(
                    from <= ab.reach * (1.0 + 1e-12) + slack + 1e-12,
                    "case {case}: a cross product {from:e} from the centre, reach {:e}",
                    ab.reach
                );
            }
        }
        // Refused in, refused out.
        assert!(!Ball::refused().dot(&Ball::zero()).is_certified());
        assert!(!Ball::refused().norm_sq().is_certified());
        assert!(!Ball::zero().cross(&Ball::refused()).is_certified());
    }
}
