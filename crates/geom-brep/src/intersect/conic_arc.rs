//! **The plane×cone parabola and hyperbola** (C1): no curve kind holds
//! either, so the section is kept in closed form and each arc of it is
//! minted per window as an exact rational-quadratic `Curve3::Nurbs`,
//! never marched.
//!
//! # The section in the plane
//!
//! Write the plane's unit normal `n`, the cone's unit axis `a`, apex `A`
//! and half-angle `α`; `c = a·n`, `s = ‖a × n‖`, `δ` the apex's
//! signed stand-off from the plane, `D = sin α·s − cos α·|c|` and `M = sin α·s + cos α·|c|` the
//! conic-type discriminant and its partner, and `K = c² − sin²α = −D·M`
//! ([`ConeTilt`], which the ellipse arm reads too). In the plane's frame
//! `û = (a × n)/s × n`, `v̂ = n × û`, about the apex's foot
//! `F = A − δ·n`, a point `F + ξ·û + η·v̂` is on the cone (both nappes)
//! exactly where
//!
//! ```text
//! −K·ξ² + 2δcs·ξ + δ²(c² − cos²α) − cos²α·η² = 0,
//! ```
//!
//! since `a = c·n − s·û`. Its roots at `η = 0` are the vertices, and the
//! discriminant of that quadratic is `(2|δ|·sin α·cos α)²` exactly, so
//! both are read without cancellation. With `σ = copysign(1, c)` (`−1`
//! at `c = −0`; at `c = ±0` the vertices are mirror images about `F` and
//! either sign names them consistently) and the centre at `ξ_C = cδs/K`,
//!
//! ```text
//! near vertex  ξₙ = δσ·(s·cos α − |c|·sin α) / M      (finite at K = 0)
//! far vertex   ξ_f = ξ_C + δσ·sin α·cos α / K         (hyperbola only)
//! ```
//!
//! About a vertex `V`, with `X = ξ − ξ_V`, the curve is
//! `−K·X² + L·X = cos²α·η²`, `L = ±2δσ·sin α·cos α` (`+` at the near
//! vertex): the slope `L` of the quadratic at its root.
//!
//! # The arc
//!
//! **A parabola** is read in the slope `μ = X/η` of the line from its
//! vertex, in which either conic is `X = L·μ²/d`, `η = L·μ/d` with
//! `d = K·μ² + cos²α` ([`ConicBranch::point`]); a window end's `μ` is read
//! at its height ([`ConicBranch::slope_of`]). Over `[μ₀, μ₁]` that is one
//! rational quadratic on `[0, 1]`, whose middle control point is the
//! numerator's blossom over the denominator's, where the end tangents
//! meet. At `K = 0` its weights are all 1.
//!
//! **A hyperbola** is read in its hyperbolic parameter `t`:
//! `X = −L·sinh²(t/2)/K`, `η = b·sinh t` (`b = |L|/(2·√|K|·cos α)`),
//! carried as `E = e^{t/2}`, so every quantity below is algebraic and
//! the arc is minted at any scalar: a window end at height `η` has
//! `e^t = S + √(1 + S²)` at `S = η/b ≥ 0` and `1/(√(1 + S²) − S)` below.
//! In `s = e^t` the branch is one homogeneous quadratic,
//!
//! ```text
//! (X, η, 1)·s = (−L·(s − 1)²/(4K), b·(s² − 1)/2, s),
//! ```
//!
//! so its control point on `[s₀, s₁]` is that quadratic's blossom, where
//! the end tangents meet:
//!
//! ```text
//! X = −L·(s₀ − 1)(s₁ − 1)/(2K·(s₀ + s₁)),  η = b·(s₀·s₁ − 1)/(s₀ + s₁),
//! weight (s₀ + s₁)/2.
//! ```
//!
//! **The arc is that one quadratic with simple knots put into it**, which
//! moves no point of it: a degree-2 spline whose inner controls are the
//! blossom at neighbouring knots. A simple knot of a quadratic is `C¹`
//! by structure, which is what an edge's carrier owes
//! (`docs/DESIGN.md` `[topology]`), so an arc of any length is one edge.
//!
//! The knots are the integers `0, 1, 5, 21, …`, each four of the last
//! and one: structure, holding neither the pose's derivative nor its
//! width, which the controls and the weights carry. Over `n` spans with
//! last knot `N` the knot `k` stands at `ŝ = 1 + k·(ρ − 1)/N` times the
//! arc's start, `ρ = e^{|t₁ − t₀|}`, `s` read as `1/s` where the arc
//! descends. `n` is the least with `ρ < 4ⁿ`, so no span's ends stand
//! more than 4 apart in `s`, and a span whose ends stand `q` apart has
//! the weight `(1 + q)/(2√q)` once its own end weights are 1: at most
//! [`SPAN_WEIGHT_MAX`]. The controls' weights run to `ρ` over the whole
//! arc, each span's to 4, so **a reader reads the weights a span at a
//! time**.
//!
//! **No span of either turns through more than a right angle**
//! ([`cut_to_turn`]): one whose end tangents stand past it is halved at
//! the middle of its knots, so the knots stay structure. A span's middle
//! control stands where its end tangents meet, past the arc by an amount
//! that grows with the turn, and what bounds a span by its controls (its
//! box, the height it reaches, its pcurve's envelope) reads them there.
//! At a right angle about the vertex of a plane along the axis the
//! control stands `tan²α/2` of the vertex's own height nearer the apex's
//! height, and of a parabola `sin²α`: short of the apex on any cone the
//! arc turns so far on. The turn is the curve's own, so the cuts are the
//! same wherever the body stands.
//!
//! # The window
//!
//! Each minted end is metered against the end it was given
//! (`ConicArcRead::WindowOn`), and the window refuses where they stand
//! apart. The meter reads an absolute gap in metres, so a window so far
//! down a branch that the closed form's rounding there exceeds the band
//! refuses too, although its ends are on the section.
//!
//! **A parabola decided Zero is a hyperbola or an ellipse whose `D` lies
//! in the zero band, and it is minted as that conic**: `K` is kept as it
//! is computed, and taken as zero only where it is no more than its own
//! rounding, or an enclosure that holds zero ([`ConeTilt::parabolic`]). So
//! the arc is on the cone to rounding at any length, as a hyperbola's is.
//! What the verdict drops is the rest of the section, the hyperbola's
//! other branch or the ellipse's far end, and no region reaches it. It
//! stands `|L/K| = |δ/D|` off the vertex. `D` levered by the reach from
//! the apex across the region was decided within the band's zero, and `δ`
//! past the band (a plane at the apex is a line's or a point's pose), so
//! it is off by that reach as many times over as the band is wide.

use core::num::NonZeroUsize;

use geom::{Curve3, NurbsCurve3};

use geom_core::spline::Built;
use geom_core::{
    Band, Decided, Indeterminate, Margin, MarginDiag, Point3, Real, Sign, SplineError, Vec3,
};

use crate::dihedral::{decide, decide_reported};
use geom_core::Decide;

geom_core::decisions! {
    /// Where a plane section of a cone runs.
    pub enum ConicArcRead {
        /// Which branch a seed is on.
        Branch,
        /// A window's ends stand within the ratio its spans hold.
        SpanRatio,
        /// A span turns through no more than a right angle.
        SpanTurn,
        /// A window's end is on the conic.
        WindowOn,
        /// A window has a length.
        WindowSpan,
    }
}

/// The most a hyperbolic span's middle weight comes to over the
/// geometric mean of its end weights (module docs): `(1 + 4)/(2·√4)`,
/// its ends [`SPAN_RATIO`] apart in `s = e^t`.
pub const SPAN_WEIGHT_MAX: f64 = 1.25;

/// The most a hyperbolic span's ends stand apart in `s = e^t`, as a
/// ratio, and the ratio its knot steps grow by (module docs).
const SPAN_RATIO: f64 = 4.0;

/// Which open conic a plane×cone section is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenConic {
    /// The plane lies parallel to a generator.
    Parabola,
    /// The plane meets both nappes.
    Hyperbola,
}

impl OpenConic {
    /// The conic's name, with its article.
    #[must_use]
    pub const fn named(self) -> &'static str {
        match self {
            Self::Parabola => "a parabola",
            Self::Hyperbola => "a hyperbola",
        }
    }
}

/// **A plane×cone parabola or hyperbola, in closed form** (module docs).
/// [`OpenConicSection::branch_at`] picks a branch by a seed, and
/// [`ConicBranch::arc`] mints the arc over a window of it.
#[derive(Clone, Debug)]
pub struct OpenConicSection<T: Real> {
    conic: OpenConic,
    /// The plane's frame at the apex's foot on it: its normal `n` the
    /// axis, the in-plane axis direction `û` its `u_ref`, so `v_ref` is
    /// `n × û`.
    frame: geom::Frame<T>,
    /// The apex gap `δ`, and `δ` times the sign `σ` of `a·n`.
    delta: T,
    delta_sigma: T,
    /// The tilt's closed form, its `K` a parabola's own
    /// ([`ConeTilt::parabolic`]).
    tilt: ConeTilt<T>,
}

/// **The closed form of a plane×cone section off its tilt** (module
/// docs): `c = a·n`, `s = ‖a × n‖`, the half-angle's sine and cosine,
/// `M = sin α·s + cos α·|c|` and `K = −D·M`. The ellipse arm and the
/// open conic both read their axes and centre here.
#[derive(Clone, Copy, Debug)]
pub(super) struct ConeTilt<T: Real> {
    pub(super) c: T,
    pub(super) s: T,
    pub(super) sin_a: T,
    pub(super) cos_a: T,
    pub(super) m: T,
    /// `K = c² − sin²α`, read as `−D·M`: where the plane is near square
    /// to the axis or the cone near flat, `c` and `sin α` sit near 1 and
    /// carry the tilt and the aperture's complement only to `u` over
    /// those small angles, which the difference of squares hands to `K`
    /// whole.
    pub(super) k: T,
}

impl<T: Real> ConeTilt<T> {
    /// The tilt of `c`, `s` and the half-angle, whose conic-type
    /// discriminant is `discr = sin α·s − cos α·|c|`.
    pub(super) fn new(c: T, s: T, (sin_a, cos_a): (T, T), discr: T) -> Self {
        let m = sin_a * s + cos_a * c.abs();
        Self {
            c,
            s,
            sin_a,
            cos_a,
            m,
            k: (T::zero() - discr) * m,
        }
    }

    /// The centre's offset `c·δ·s/K` along `û` from the apex's foot.
    pub(super) fn centre(&self, delta: T) -> T {
        self.c * delta * self.s / self.k
    }

    /// The centre-to-vertex distance `δ·sin α·cos α/K` along `û` (the
    /// ellipse's semi-major axis at `δ = |δ|`).
    pub(super) fn half_axis(&self, delta: T) -> T {
        delta * self.sin_a * self.cos_a / self.k
    }

    /// The near vertex `δσ·(s·cos α − |c|·sin α)/M` along `û`, the
    /// centre less the half axis read without their cancellation, finite
    /// at `K = 0`.
    pub(super) fn near_vertex(&self, delta_sigma: T) -> T {
        delta_sigma * (self.s * self.cos_a - self.c.abs() * self.sin_a) / self.m
    }
}

/// One branch of an [`OpenConicSection`] about its vertex: the curve
/// `−K·X² + L·X = cos²α·η²` in the frame `(û, v̂)` at `vertex`.
#[derive(Clone, Debug)]
pub struct ConicBranch<T: Real> {
    conic: OpenConic,
    /// The section's frame moved to the vertex.
    frame: geom::Frame<T>,
    l: T,
    k: T,
    cos2: T,
}

/// Which end of a window a refusal is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowEnd {
    /// The window's first point.
    From,
    /// The window's last point.
    To,
}

/// A refusal of the open-conic arc doors.
#[derive(Clone, Debug, PartialEq)]
pub enum ConicArcError {
    /// A decision landed in the ambiguity band (F6).
    Escalated(Indeterminate),
    /// The seed stands on the hyperbola's conjugate axis, between its two
    /// branches, so it names neither.
    SeedBetweenBranches,
    /// A window end does not stand on the branch: the branch's point at
    /// that end's height is `gap` metres from it.
    WindowOffSection {
        /// Which end.
        end: WindowEnd,
        /// The distance, in metres, as the classifier saw it.
        gap: MarginDiag,
    },
    /// The window's two ends are one point of the branch.
    EmptyWindow,
    /// The closed form read a value that is not finite.
    NotFinite,
    /// The ratio of `s = e^t` between the hyperbolic window's ends was
    /// not read under what [`MAX_SPANS`] spans hold: infinite, or an
    /// enclosure reaching that far.
    SpansUnsettled,
    /// The NURBS constructor refused the minted net: a fault of the closed
    /// form, or, at an enclosure, a weight not shown positive for every
    /// member ([`SplineError::WeightSignUndecided`]).
    Carrier(Built<SplineError>),
}

impl core::fmt::Display for ConicArcError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Escalated(diag) => write!(
                f,
                "the open conic's arc is ill-conditioned at this tolerance: {diag}"
            ),
            Self::SeedBetweenBranches => write!(
                f,
                "the seed stands between the hyperbola's two branches, so it names neither"
            ),
            Self::WindowOffSection { end, gap } => write!(
                f,
                "the window's {} end stands {gap} m off the section's branch",
                match end {
                    WindowEnd::From => "first",
                    WindowEnd::To => "last",
                }
            ),
            Self::EmptyWindow => write!(f, "the window's two ends are one point of the section"),
            Self::NotFinite => write!(f, "the open conic's closed form read a non-finite value"),
            Self::SpansUnsettled => write!(
                f,
                "the open conic's window is too long for its spans to be counted: how far \
                 apart its ends stand on the branch did not read as a finite ratio"
            ),
            Self::Carrier(e) => match e.refusal() {
                SplineError::WeightSignUndecided { margin, .. } => write!(
                    f,
                    "a weight of its arc is {margin}, not shown positive for every value it \
                     stands for"
                ),
                _ => write!(f, "its arc refused as a NURBS curve: {e}"),
            },
        }
    }
}

impl ConicArcError {
    /// **The recourse a door that ends this refusal writes.** The arc is
    /// minted from a plane, a cone and a region, so its caller can move
    /// them or change the tolerance, and nothing about the arc itself.
    #[must_use]
    pub const fn recourse(&self) -> &'static str {
        match self {
            Self::Escalated(_) => geom_core::COINCIDENCE_RECOURSE,
            Self::SeedBetweenBranches
            | Self::WindowOffSection { .. }
            | Self::EmptyWindow
            | Self::NotFinite
            | Self::SpansUnsettled => geom_core::KERNEL_LIMIT_RECOURSE,
            Self::Carrier(e) => match e.refusal() {
                SplineError::WeightSignUndecided { .. } => geom_core::KERNEL_LIMIT_RECOURSE,
                _ => geom_core::KERNEL_DEFECT_ENDING,
            },
        }
    }

    /// **What this refusal is to a ladder** ([`geom_core::ladder::Refusal`]),
    /// per cause, as [`Self::recourse`] ends it.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a net the constructor refused as
    /// a fault of the closed form.
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        match self {
            Self::Escalated(diag) => Ok(Refusal::Margin(*diag)),
            Self::SeedBetweenBranches
            | Self::WindowOffSection { .. }
            | Self::EmptyWindow
            | Self::NotFinite
            | Self::SpansUnsettled => Ok(Refusal::Limit),
            Self::Carrier(e) => match e.refusal() {
                SplineError::WeightSignUndecided { .. } => Ok(Refusal::Limit),
                _ => Err(Aborts),
            },
        }
    }
}

impl std::error::Error for ConicArcError {}

impl<T: Decide> ConeTilt<T> {
    /// The tilt of a section decided a parabola: its own `K`, or zero
    /// where that is no more than the rounding of the two products `D`
    /// is the difference of (module docs).
    fn parabolic(self) -> Self {
        // bare-rounding: pose — whether `K` is the zero of an exact parabola, read off its own
        // rounding, owed a decision at the band.
        let rounding = T::from_f64(8.0 * f64::EPSILON) * self.m.powi(2);
        let past = |x: T| x.structure_ends().is_some_and(|x| x.lo() > 0.0);
        if past(self.k - rounding) || past(T::zero() - self.k - rounding) {
            self
        } else {
            Self {
                k: T::zero(),
                ..self
            }
        }
    }
}

impl<T: Decide> OpenConicSection<T> {
    /// The section of the plane of unit normal `n` that stands `delta`
    /// off the apex `apex` of a cone at `tilt` (`δ`, the module docs'),
    /// whose conic-type discriminant has been decided zero
    /// (`conic` the parabola) or positive (the hyperbola). `u` is the plane's in-plane axis direction
    /// ([`super::tilted_section_major`]).
    pub(super) fn new(
        conic: OpenConic,
        (n, delta): (Vec3<T>, T),
        apex: Point3<T>,
        tilt: ConeTilt<T>,
        u: Vec3<T>,
    ) -> Self {
        let tilt = match conic {
            OpenConic::Parabola => tilt.parabolic(),
            OpenConic::Hyperbola => tilt,
        };
        Self {
            conic,
            // `u` is the section's major direction, unit and square to
            // `n` by its construction ([`super::tilted_section_major`]):
            // squared about the normal, nothing decided.
            frame: {
                // The plane's normal as it is held, a frame's axis in a
                // bare vector ([`super::SectionPlane`]).
                let normal = geom_core::UnitVec3::along(n);
                debug_assert!(
                    geom_core::RigidMotion::square_to_rounding(normal, u),
                    "the section's major direction lies in its plane"
                );
                geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                    apex - n * delta,
                    normal,
                    u,
                ))
            },
            delta,
            // copysign-mint: asked — the apex gap signed by c (δσ), which only names the near
            // vertex: the two are mirror images about the apex's foot at c = ±0, so either sign of
            // a zero c serves the same pair of branches
            delta_sigma: delta * tilt.c.unit_sign(),
            tilt,
        }
    }
}

impl<T: Real> OpenConicSection<T> {
    /// Which conic the section is.
    #[must_use]
    pub fn conic(&self) -> OpenConic {
        self.conic
    }

    /// The section's in-plane axis direction `û`, unit, along which its
    /// vertices lie.
    #[must_use]
    pub fn in_plane(&self) -> Vec3<T> {
        self.frame.u_ref()
    }

    /// **Each branch's vertex**, a point of the section on it: the near
    /// branch's, then, on a hyperbola, the far one's. Each is the
    /// branch's frame origin ([`ConicBranch`]), on the plane by its
    /// construction and on the cone to the closed form's rounding.
    #[must_use]
    pub fn vertices(&self) -> Vec<Point3<T>> {
        self.branches().iter().map(ConicBranch::vertex).collect()
    }

    /// The branches, in [`Self::vertices`]' order.
    fn branches(&self) -> Vec<ConicBranch<T>> {
        let mut out = vec![self.near()];
        if self.conic == OpenConic::Hyperbola {
            out.push(self.far());
        }
        out
    }

    /// The branch about the near vertex: the parabola's only one, and
    /// the hyperbola's branch that stays finite as the plane tilts to
    /// a generator.
    fn near(&self) -> ConicBranch<T> {
        self.branch(self.tilt.near_vertex(self.delta_sigma), T::one())
    }

    /// The hyperbola's other branch, a half axis past the centre on the
    /// side away from the near vertex.
    fn far(&self) -> ConicBranch<T> {
        let xi = self.tilt.centre(self.delta) + self.tilt.half_axis(self.delta_sigma);
        self.branch(xi, T::zero() - T::one())
    }

    /// The branch about the vertex at `xi` along `û`, with
    /// `L = side·2δσ·sin α·cos α`.
    fn branch(&self, xi: T, side: T) -> ConicBranch<T> {
        let ConeTilt {
            sin_a, cos_a, k, ..
        } = self.tilt;
        ConicBranch {
            conic: self.conic,
            // The section's frame moved along its own `û`, its axes kept.
            frame: self.frame.translated(self.frame.u_ref() * xi),
            l: side * self.delta_sigma * sin_a * cos_a * T::from_f64(2.0),
            k,
            cos2: cos_a.powi(2),
        }
    }
}

/// A branch's vertex, and its arc or the refusal its mint took
/// ([`OpenConicSection::arcs_over`]).
pub(crate) type BranchArc<T> = (Point3<T>, Result<Curve3<T>, ConicArcError>);

impl<T: Decide> OpenConicSection<T> {
    /// **The section's arcs over `region`** ([`ConicBranch::arc_over`]),
    /// one per branch the region holds a part of, each beside its
    /// branch's vertex, or the refusal its mint took.
    pub(crate) fn arcs_over(&self, region: crate::ExtentBall<T>, band: Band) -> Vec<BranchArc<T>> {
        self.branches()
            .into_iter()
            .filter_map(|b| Some((b.vertex(), b.arc_over(region, band)?)))
            .collect()
    }

    /// **The branch `seed` stands beside**: the parabola's one branch,
    /// or the hyperbola's on `seed`'s side of its conjugate axis, read
    /// as `seed`'s signed distance from that axis in the plane, in
    /// metres. The seed need not be on the section.
    ///
    /// # Errors
    ///
    /// [`ConicArcError::Escalated`] where that distance is in the band,
    /// and [`ConicArcError::SeedBetweenBranches`] where it is zero.
    pub fn branch_at(&self, seed: Point3<T>, band: Band) -> Result<ConicBranch<T>, ConicArcError> {
        if self.conic == OpenConic::Parabola {
            return Ok(self.near());
        }
        // The near vertex lies on the side `sign(δσ)` of the centre.
        let centre = self.tilt.centre(self.delta);
        // Read on `û` as the section's own frame builds every point on
        // it (`vertex = foot + û·ξ`, [`geom::Frame::in_plane`]), not
        // through `Line::height`'s `/|û|`: one frame, one convention,
        // until the axis is a typed unit
        // (`an-axis-reads-its-direction-as-unit-by-convention-not-type`).
        // copysign-mint: asked — the seed's side of the centre, signed by δσ and decided after the
        // transfer: a δσ that straddles zero hulls the side and refuses rather than naming a branch
        let side = (self.frame.in_plane(seed).0 - centre) * self.delta_sigma.unit_sign();
        match decide(ConicArcRead::Branch, Margin::of(side), band)
            .map_err(|e| ConicArcError::Escalated(e.erased()))?
        {
            Sign::Positive => Ok(self.near()),
            Sign::Negative => Ok(self.far()),
            Sign::Zero => Err(ConicArcError::SeedBetweenBranches),
        }
    }

    /// **The section's arc from `from` to `to`, on the branch `seed`
    /// stands beside** ([`Self::branch_at`], [`ConicBranch::arc`]), and the
    /// parameters it runs over. An open curve has one arc between two of
    /// its points, so the seed names a branch and nothing else.
    ///
    /// # Errors
    ///
    /// [`Self::branch_at`]'s and [`ConicBranch::arc`]'s.
    pub fn arc_beside(
        &self,
        seed: Point3<T>,
        (from, to): (Point3<T>, Point3<T>),
        band: Band,
    ) -> Result<(Curve3<T>, (T, T)), ConicArcError> {
        let arc = self.branch_at(seed, band)?.arc_spline(from, to, band)?;
        let ends = arc.knot_values().domain();
        Ok((Curve3::Nurbs(std::sync::Arc::new(arc)), ends))
    }
}

impl<T: Real> ConicBranch<T> {
    /// Which conic the branch is of.
    #[must_use]
    pub fn conic(&self) -> OpenConic {
        self.conic
    }

    /// The branch's vertex.
    #[must_use]
    pub fn vertex(&self) -> Point3<T> {
        self.frame.origin()
    }

    /// The branch's point at slope `μ` from its vertex (module docs).
    #[must_use]
    pub fn point(&self, mu: T) -> Point3<T> {
        let d = self.k * mu.powi(2) + self.cos2;
        self.frame.origin()
            + self.frame.u_ref() * (self.l * mu.powi(2) / d)
            + self.frame.v_ref() * (self.l * mu / d)
    }

    /// The slope `μ` of the branch's point at `p`'s height
    /// `η = (p − V)·v̂`: the root of `η·K·μ² − L·μ + η·cos²α = 0` finite
    /// at `η = 0`, `μ = 2η·cos²α / (L + sign(L)·√(L² − 4K·η²·cos²α))`, a
    /// sum of like signs for `K ≤ 0`.
    #[must_use]
    pub fn slope_of(&self, p: Point3<T>) -> T {
        self.slope_at(self.frame.in_plane(p).1)
    }

    /// [`Self::slope_of`] at the height `eta`.
    fn slope_at(&self, eta: T) -> T {
        let root = (self.l.powi(2) - T::from_f64(4.0) * self.k * eta.powi(2) * self.cos2).sqrt();
        // copysign-mint: asked — the slope quadratic's stable root, signed by the branch's L, whose
        // own vertex and frame were placed by the same δσ
        T::from_f64(2.0) * eta * self.cos2 / (self.l + root.copysign(self.l))
    }
}

/// A degree-2 rational spline's data on simple inner knots: the knots
/// from `0`, each once, the control points and their weights.
struct ArcNet<T: Real> {
    knots: Vec<T>,
    control: Vec<Point3<T>>,
    weights: Vec<T>,
}

impl<T: Real> ConicBranch<T> {
    /// The hyperbola's semi-conjugate axis `b = |L|/(2·√|K|·cos α)`.
    fn conjugate(&self) -> T {
        self.l.abs() / (T::from_f64(2.0) * (T::zero() - self.k).sqrt() * self.cos2.sqrt())
    }

    /// `E = e^{t/2}` of the hyperbola's point at `p`'s height
    /// `η = (p − V)·v̂ = b·sinh t`: `e^t = S + √(1 + S²)` at `S = η/b ≥ 0`
    /// and `1/(√(1 + S²) − S)` below, each a sum of like signs.
    fn half_exp(&self, p: Point3<T>) -> T {
        self.half_exp_at(self.frame.in_plane(p).1)
    }

    /// [`Self::half_exp`] at the height `eta`.
    fn half_exp_at(&self, eta: T) -> T {
        let s = eta / self.conjugate();
        let c = (T::one() + s.powi(2)).sqrt();
        s.select_le_zero(T::one() / (c - s), s + c).sqrt()
    }

    /// `p`'s height `η = (p − V)·v̂` from the vertex, in metres: the
    /// branch's own coordinate, each of its points at one height.
    #[must_use]
    pub fn height(&self, p: Point3<T>) -> T {
        self.frame.in_plane(p).1
    }

    /// The branch's derivative in the height, at the height `eta`:
    /// `X′·û + v̂`, never shorter than one metre a metre. By the curve's
    /// equation `X′ = 2cos²α·η/(L − 2K·X)`, whose divisor is
    /// `L·cosh t = L·√(1 + (η/b)²)` on a hyperbola and `L` on a parabola.
    #[must_use]
    pub fn tangent(&self, eta: T) -> Vec3<T> {
        let fall = match self.conic {
            OpenConic::Parabola => self.l,
            OpenConic::Hyperbola => self.l * (T::one() + (eta / self.conjugate()).powi(2)).sqrt(),
        };
        self.frame.u_ref() * (self.cos2 * eta * T::from_f64(2.0) / fall) + self.frame.v_ref()
    }

    /// The branch's point at the height `eta` from its vertex.
    fn at_height(&self, eta: T) -> Point3<T> {
        match self.conic {
            OpenConic::Parabola => self.point(self.slope_at(eta)),
            OpenConic::Hyperbola => self.hyperbolic_point(self.half_exp_at(eta)),
        }
    }

    /// The hyperbola's point at `E = e^{t/2}`:
    /// `X = −L·sinh²(t/2)/K`, `η = b·sinh t`.
    fn hyperbolic_point(&self, e: T) -> Point3<T> {
        let two = T::from_f64(2.0);
        let sh = (e - T::one() / e) / two;
        self.frame.origin()
            + self.frame.u_ref() * (T::zero() - self.l * sh.powi(2) / self.k)
            + self.frame.v_ref() * (self.conjugate() * (e.powi(2) - T::one() / e.powi(2)) / two)
    }

    /// The hyperbola's arc from `E₀ = e^{t₀/2}` to `E₁ = e^{t₁/2}` as its
    /// blossom over the knots `0..=last` (module docs): at two knots, the
    /// control point between them and its weight. `ρ` and each knot's `s`
    /// are read ascending or descending by the sign of `(E₁/E₀)² − 1`,
    /// whose two arms agree at zero.
    fn hyperbolic_blossom(&self, e0: T, e1: T, last: T) -> impl Fn(T, T) -> (Point3<T>, T) + '_ {
        let (one, two) = (T::one(), T::from_f64(2.0));
        let (start, ratio) = (e0.powi(2), (e1 / e0).powi(2));
        let rise = ratio - one;
        let growth = rise.select_le_zero(one / ratio, ratio) - one;
        // A knot's `s`: over the start's, and its own.
        let read = move |k: T| {
            let grown = one + growth * (k / last);
            (grown, rise.select_le_zero(start / grown, start * grown))
        };
        move |k0, k1| {
            let ((g0, s0), (g1, s1)) = (read(k0), read(k1));
            let sum = s0 + s1;
            let x = T::zero() - self.l * (s0 - one) * (s1 - one) / (two * self.k * sum);
            let eta = self.conjugate() * (s0 * s1 - one) / sum;
            (self.in_plane(x, eta), (g0 + g1) / two)
        }
    }

    /// The parabola's arc over the slopes `[μ₀, μ₁]` as its blossom over
    /// the knots `[0, 1]`, linear in the slope: the numerator's over the
    /// denominator's, `K·μμ′ + cos²α`, whose weight is that over `cos²α`,
    /// one exactly where `K` is zero.
    fn parabolic_blossom(&self, m0: T, m1: T) -> impl Fn(T, T) -> (Point3<T>, T) + '_ {
        let slope = move |k: T| m0 + (m1 - m0) * k;
        move |k0, k1| {
            let (a, b) = (slope(k0), slope(k1));
            let d = self.k * a * b + self.cos2;
            let eta = self.l * (a + b) * T::from_f64(0.5) / d;
            (
                self.in_plane(self.l * a * b / d, eta),
                T::one() + self.k * a * b / self.cos2,
            )
        }
    }

    /// The section plane's point at `X` and `η` from the vertex.
    fn in_plane(&self, x: T, eta: T) -> Point3<T> {
        self.frame.origin() + self.frame.u_ref() * x + self.frame.v_ref() * eta
    }
}

/// The net over `knots`, each once, of the quadratic whose blossom is
/// `blossom`: a control at each pair of neighbouring knots, between the
/// arc's own two ends.
fn net_over<T: Real>(
    knots: Vec<T>,
    ends: (Point3<T>, Point3<T>),
    blossom: impl Fn(T, T) -> (Point3<T>, T),
) -> ArcNet<T> {
    let (first, last) = (knots[0], knots[knots.len() - 1]);
    let (mut control, mut weights) = (vec![ends.0], vec![blossom(first, first).1]);
    for k in knots.windows(2) {
        let (p, w) = blossom(k[0], k[1]);
        control.push(p);
        weights.push(w);
    }
    control.push(ends.1);
    weights.push(blossom(last, last).1);
    ArcNet {
        knots,
        control,
        weights,
    }
}

impl<T: Decide> ConicBranch<T> {
    /// **The arc of the branch over `region`**: from the branch's point
    /// at the least height of the window below to the one at its
    /// greatest, every point of the branch in the region strictly inside
    /// it. `None` where the region holds none of the branch.
    ///
    /// The region meets the plane in a disc about its centre's foot
    /// `(x, y)` in the frame `(û, v̂)` at the vertex. A point of the branch
    /// stands `|X|` deep on the side `sign(L)`, `|X|` growing with `|η|`,
    /// so with `r` the disc's radius a point in it has `|η − y| ≤ r` and
    /// `|X| ≤ q = sign(L)·x + r`, that is
    /// `|η| ≤ √(|L|·q − K·q²)/cos α`, both terms nonnegative at `K ≤ 0`.
    /// The window is where both hold.
    ///
    /// The region is padded by three of the band's escalation widths, and
    /// a branch is dropped only where every member's padded depth or window
    /// is under one of them (ledger row F72), so a branch dropped stands clear of the
    /// region at every scalar, and one kept at `f64` has a window past the
    /// band.
    ///
    /// # Errors
    ///
    /// [`Self::arc`]'s: at `f64` a window whose ends the closed form does
    /// not read to the band, at an enclosure one too wide to decide.
    pub fn arc_over(
        &self,
        region: crate::ExtentBall<T>,
        band: Band,
    ) -> Option<Result<Curve3<T>, ConicArcError>> {
        let pad: T = band.escalate_width().at();
        let clear = |x: T| !crate::pair_section::SectionChoice::OpenArc.held_past(x, band);
        let centre = region.center();
        let (x, y) = self.frame.in_plane(centre);
        let off = (centre - self.frame.origin()).dot(self.frame.axis());
        let reach = region.radius() + (pad + pad + pad);
        let disc = reach.powi(2) - off.powi(2);
        let r = disc.max(T::zero()).sqrt();
        // copysign-mint: asked — which way the branch opens along û, signed by its own L as its
        // points are ([`Self::point`])
        let depth = x * self.l.unit_sign() + r;
        if clear(depth) {
            return None;
        }
        let depth = depth.max(T::zero());
        let half = (self.l.abs() * depth - self.k * depth.powi(2)).sqrt() / self.cos2.sqrt();
        let (lo, hi) = ((y - r).max(T::zero() - half), (y + r).min(half));
        if clear(hi - lo) {
            return None;
        }
        Some(self.arc(self.at_height(lo), self.at_height(hi), band))
    }

    /// **The arc of the branch from `from` to `to`** (module docs): a
    /// degree-2 rational `Curve3::Nurbs` on simple inner knots, from the
    /// branch's point at `from`'s height to its point at `to`'s.
    ///
    /// # Errors
    ///
    /// [`ConicArcError::WindowOffSection`] where an end stands off the
    /// branch, [`ConicArcError::EmptyWindow`] where the ends are one
    /// point, [`ConicArcError::Escalated`] where either is in the band,
    /// [`ConicArcError::NotFinite`], [`ConicArcError::SpansUnsettled`]
    /// and [`ConicArcError::Carrier`].
    pub fn arc(
        &self,
        from: Point3<T>,
        to: Point3<T>,
        band: Band,
    ) -> Result<Curve3<T>, ConicArcError> {
        let curve = self.arc_spline(from, to, band)?;
        Ok(Curve3::Nurbs(std::sync::Arc::new(curve)))
    }

    /// [`Self::arc`] as the spline it is.
    fn arc_spline(
        &self,
        from: Point3<T>,
        to: Point3<T>,
        band: Band,
    ) -> Result<NurbsCurve3<T>, ConicArcError> {
        let net = match self.conic {
            OpenConic::Parabola => {
                let (m0, m1) = (self.slope_of(from), self.slope_of(to));
                let ends = (self.point(m0), self.point(m1));
                window_on((from, to), ends, band)?;
                let blossom = self.parabolic_blossom(m0, m1);
                let knots = cut_to_turn(vec![T::zero(), T::one()], &blossom);
                net_over(knots, ends, blossom)
            }
            OpenConic::Hyperbola => {
                let (e0, e1) = (self.half_exp(from), self.half_exp(to));
                if !(e0.is_bounded() && e1.is_bounded()) {
                    return Err(ConicArcError::NotFinite);
                }
                let ends = (self.hyperbolic_point(e0), self.hyperbolic_point(e1));
                window_on((from, to), ends, band)?;
                let ratio = (e1 / e0).powi(2);
                let mut knots = vec![T::zero()];
                let mut last = T::zero();
                for _ in 0..spans_to_settle(ratio.max(T::one() / ratio))? {
                    last = last * T::from_f64(SPAN_RATIO) + T::one();
                    knots.push(last);
                }
                let blossom = self.hyperbolic_blossom(e0, e1, last);
                let knots = cut_to_turn(knots, &blossom);
                net_over(knots, ends, blossom)
            }
        };
        let ArcNet {
            knots,
            control,
            weights,
        } = net;
        if control
            .iter()
            .any(|p| !(p.x.is_bounded() && p.y.is_bounded() && p.z.is_bounded()))
            || weights.iter().any(|w| !w.is_bounded())
        {
            return Err(ConicArcError::NotFinite);
        }
        let three = NonZeroUsize::MIN.saturating_add(2);
        let last = knots.len() - 1;
        let runs = knots
            .into_iter()
            .enumerate()
            .map(|(i, at)| {
                let end = i == 0 || i == last;
                (at, if end { three } else { NonZeroUsize::MIN })
            })
            .collect();
        let knots = geom_core::spline::Knots::new(runs, 2)
            .map_err(|e| ConicArcError::Carrier(Built::new(e)))?;
        NurbsCurve3::new(knots, control, weights).map_err(|e| ConicArcError::Carrier(Built::new(e)))
    }
}

/// The most spans a hyperbolic arc is cut into: `4⁵⁰⁰` is about
/// `10³⁰¹`, near the last ratio of `s` whose square root times a length is
/// a finite height. A ratio still not read under `4ⁿ` at it is not a
/// finite window's ([`ConicArcError::SpansUnsettled`]).
// work-bound: construction — a span is left whole past it (`cut_to_turn`); the count refuses there, as `ConicArcError::SpansUnsettled`
const MAX_SPANS: usize = 500;

/// **The least `n` with `ratio < 4ⁿ`**, `ratio = e^{|t₁ − t₀|} ≥ 1` the
/// whole window's: the spans that keep each one's weight at or under
/// [`SPAN_WEIGHT_MAX`]. A count is structure, a heuristic's choice on the
/// sign alone (ledger row F36). **At a tie the arc takes one more span**,
/// an exact zero included: sound, since a knot put into the arc moves no
/// point of it.
fn spans_to_settle<T: Decide>(mut ratio: T) -> Result<usize, ConicArcError> {
    let settled = |ratio: T| {
        use geom_core::k_stats::Pick;
        match geom_core::k_stats::respell(
            ConicArcRead::SpanRatio,
            Margin::of(ratio - T::from_f64(SPAN_RATIO)),
            "F36",
        ) {
            Pick::Negative => true,
            Pick::Positive | Pick::Tie => false,
        }
    };
    let mut spans = 1;
    while !settled(ratio) {
        if spans == MAX_SPANS {
            return Err(ConicArcError::SpansUnsettled);
        }
        ratio = ratio / T::from_f64(SPAN_RATIO);
        spans += 1;
    }
    Ok(spans)
}

/// **`knots` with every span halved until it turns through no more than a
/// right angle** (module docs), read between the span's two end tangents,
/// which its middle control point carries. No span is halved past
/// [`MAX_SPANS`] of them.
///
/// The halving is a heuristic's choice on the sign alone (ledger row F36),
/// and the knots it puts in are dyadic parts of the ones it is given:
/// structure, as they are. **At a tie, and where an enclosure does not
/// settle the turn, the span is left whole**: sound, since a knot put into
/// the arc moves no point of it.
fn cut_to_turn<T: Decide>(knots: Vec<T>, blossom: &impl Fn(T, T) -> (Point3<T>, T)) -> Vec<T> {
    let turns_past = |a: T, b: T| {
        use geom_core::k_stats::Pick;
        let (p, middle, q) = (blossom(a, a).0, blossom(a, b).0, blossom(b, b).0);
        let (leave, arrive) = ((middle - p).normalize(), (q - middle).normalize());
        matches!(
            geom_core::k_stats::respell(
                ConicArcRead::SpanTurn,
                Margin::of(T::zero() - leave.dot(arrive)),
                "F36",
            ),
            Pick::Positive
        )
    };
    let mut due: Vec<T> = knots.into_iter().rev().collect();
    let mut cut = Vec::with_capacity(due.len());
    let Some(mut from) = due.pop() else {
        return cut;
    };
    cut.push(from);
    while let Some(&to) = due.last() {
        if cut.len() + due.len() <= MAX_SPANS && turns_past(from, to) {
            due.push(geom::mid_param(from, to));
        } else {
            cut.push(to);
            due.pop();
            from = to;
        }
    }
    cut
}

/// The window's ends `given` against the branch's points `read` at their
/// heights: each within the band of its own, and the two apart.
fn window_on<T: Decide>(
    given: (Point3<T>, Point3<T>),
    read: (Point3<T>, Point3<T>),
    band: Band,
) -> Result<(), ConicArcError> {
    for (end, p, q) in [
        (WindowEnd::From, given.0, read.0),
        (WindowEnd::To, given.1, read.1),
    ] {
        match decide_reported(ConicArcRead::WindowOn, Margin::of(q.distance(p)), band)
            .map_err(|e| ConicArcError::Escalated(e.erased()))?
        {
            Decided {
                sign: Sign::Zero, ..
            } => {}
            Decided { margin, .. } => {
                return Err(ConicArcError::WindowOffSection { end, gap: margin });
            }
        }
    }
    match decide(
        ConicArcRead::WindowSpan,
        Margin::of(read.0.distance(read.1)),
        band,
    )
    .map_err(|e| ConicArcError::Escalated(e.erased()))?
    {
        Sign::Positive => Ok(()),
        Sign::Zero | Sign::Negative => Err(ConicArcError::EmptyWindow),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use geom_core::Interval;
    use geom_core::k_stats::Bracket;

    use super::{SPAN_RATIO, SPAN_WEIGHT_MAX, spans_to_settle};

    /// **F36's tie takes one more span.** A window whose ends stand
    /// exactly [`SPAN_RATIO`] apart at `f64` is a decided zero, and an
    /// enclosure astride it is undecided: each is cut in two, where the
    /// float below it is one span. None of it reaches the verdict log.
    /// Red where the tie reads settled.
    #[test]
    fn a_window_at_the_span_ratio_or_astride_it_takes_one_more_span() {
        let bracket = Bracket::open();
        let below = f64::from_bits(SPAN_RATIO.to_bits() - 1);
        assert_eq!(spans_to_settle(below).unwrap(), 1);
        assert_eq!(spans_to_settle(SPAN_RATIO).unwrap(), 2, "exact");
        let astride = Interval::from_bounds(below, f64::from_bits(SPAN_RATIO.to_bits() + 1));
        assert_eq!(spans_to_settle(astride).unwrap(), 2, "astride");
        assert_eq!(
            spans_to_settle(Interval::from_bounds(below, below)).unwrap(),
            1
        );
        let recorded = bracket.finish();
        assert!(recorded.verdicts.is_empty() && recorded.escalations.is_empty());
    }

    /// [`SPAN_WEIGHT_MAX`] is the weight of a span whose ends stand
    /// [`SPAN_RATIO`] apart.
    #[test]
    fn the_greatest_weight_is_the_span_ratios() {
        let weight = (1.0 + SPAN_RATIO) / (2.0 * SPAN_RATIO.sqrt());
        assert_eq!(weight.to_bits(), SPAN_WEIGHT_MAX.to_bits());
    }
}
