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
//! **A parabola** (`K = 0`) is `X = L·μ²/cos²α`, `η = L·μ/cos²α` in the
//! slope `μ = X/η` of the line from its vertex, and the parameter of a
//! window end `P` is `μ = η·cos²α/L` at its height `η = (P − V)·v̂`. Over
//! `[μ₀, μ₁]` that is one polynomial quadratic, `w = 1`, whose middle
//! control point is the numerator's blossom, where the end tangents meet:
//! one span on `[0, 1]` at any length. ([`ConicBranch::point`] and
//! [`ConicBranch::slope_of`] read the same family
//! `X = L·μ²/(K·μ² + cos²α)` on either conic.)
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

//! # The window
//!
//! Each minted end is metered against the end it was given
//! (`ConicArcRead::WindowOn`), and the window refuses where they stand
//! apart. The meter reads an absolute gap in metres, so a window so far
//! down a branch that the closed form's rounding there exceeds the band
//! refuses too, although its ends are on the section.
//!
//! **A parabola decided Zero is a hyperbola or an ellipse whose `D` lies
//! in the zero band**, minted with `K` taken as zero. At a given height
//! the minted point and the section's stand apart by an amount that
//! grows with `|η|` (the dropped `K·X²` term, `X` growing with `|η|`),
//! so over a window it is greatest at the end of greatest `|η|`, one of
//! the two ends, and the ends are metered: a window whose ends pass the
//! meter has every point within it.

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
    /// The tilt's closed form, its `K` zero exactly on a parabola.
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
    /// The hyperbolic window's span weight was not read at or under
    /// [`SPAN_WEIGHT_MAX`] within the halvings any finite window needs
    /// (an infinite or unreadable `cosh` of its half span).
    SpansUnsettled,
    /// The NURBS constructor refused the minted net.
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
                "the open conic's window is too long for its spans' weight to be read: its \
                 half span's cosh is not finite"
            ),
            // The net is minted from a window whose weights were read
            // finite and bounded, so its structure refusing is the kernel's.
            Self::Carrier(e) => write!(
                f,
                "the open conic's arc refused as a NURBS curve: {e}. {}",
                geom_core::KERNEL_DEFECT_ENDING
            ),
        }
    }
}

impl std::error::Error for ConicArcError {}

impl<T: Real> OpenConicSection<T> {
    /// The section of the plane of unit normal `n` that stands `delta`
    /// off the apex `apex` of a cone at `tilt` (`δ`, the module docs'),
    /// whose conic-type discriminant has been decided zero
    /// (`conic` the parabola, `K` taken as zero) or positive (the
    /// hyperbola). `u` is the plane's in-plane axis direction
    /// ([`super::tilted_section_major`]).
    pub(super) fn new(
        conic: OpenConic,
        (n, delta): (Vec3<T>, T),
        apex: Point3<T>,
        tilt: ConeTilt<T>,
        u: Vec3<T>,
    ) -> Self {
        let tilt = match conic {
            OpenConic::Parabola => ConeTilt {
                k: T::zero(),
                ..tilt
            },
            OpenConic::Hyperbola => tilt,
        };
        Self {
            conic,
            // `u` is the section's major direction, unit and square to
            // `n` by its construction ([`super::tilted_section_major`]):
            // squared about the normal, nothing decided.
            frame: {
                // The plane's normal as it is held, a frame's axis in a
                // bare vector ([`super::SectionPlane`]), not squared again.
                let normal = geom_core::UnitVec3::checked(n);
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
        let eta = self.frame.in_plane(p).1;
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
            OpenConic::Parabola => self.point(eta * self.cos2 / self.l),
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

    /// The hyperbola's arc from `E₀ = e^{t₀/2}` to `E₁ = e^{t₁/2}` in
    /// `spans` spans (module docs). `ρ` and each knot's `s` are read
    /// ascending or descending by the sign of `(E₁/E₀)² − 1`, whose two
    /// arms agree at zero.
    fn hyperbolic_net(&self, e0: T, e1: T, spans: usize) -> ArcNet<T> {
        let (one, two) = (T::one(), T::from_f64(2.0));
        let (start, ratio) = (e0.powi(2), (e1 / e0).powi(2));
        let rise = ratio - one;
        let growth = rise.select_le_zero(one / ratio, ratio) - one;
        let mut knots = vec![T::zero()];
        let mut at = T::zero();
        for _ in 0..spans {
            at = at * T::from_f64(SPAN_RATIO) + one;
            knots.push(at);
        }
        // Each knot's `s`: over the start's, and its own.
        let read: Vec<(T, T)> = knots
            .iter()
            .map(|k| {
                let grown = one + growth * (*k / at);
                (grown, rise.select_le_zero(start / grown, start * grown))
            })
            .collect();
        let mut control = vec![self.hyperbolic_point(e0)];
        let mut weights = vec![one];
        for w in read.windows(2) {
            let ((g0, s0), (g1, s1)) = (w[0], w[1]);
            let sum = s0 + s1;
            let x = T::zero() - self.l * (s0 - one) * (s1 - one) / (two * self.k * sum);
            let eta = self.conjugate() * (s0 * s1 - one) / sum;
            control.push(self.frame.origin() + self.frame.u_ref() * x + self.frame.v_ref() * eta);
            weights.push((g0 + g1) / two);
        }
        control.push(self.hyperbolic_point(e1));
        weights.push(one + growth);
        ArcNet {
            knots,
            control,
            weights,
        }
    }

    /// The parabola's arc over `[μ₀, μ₁]`, one span: the numerator's
    /// blossom over the denominator's, `cos²α`, at unit weight.
    fn parabolic_net(&self, m0: T, m1: T) -> ArcNet<T> {
        let shoulder = self.frame.origin()
            + self.frame.u_ref() * (self.l * m0 * m1 / self.cos2)
            + self.frame.v_ref() * (self.l * (m0 + m1) * T::from_f64(0.5) / self.cos2);
        ArcNet {
            knots: vec![T::zero(), T::one()],
            control: vec![self.point(m0), shoulder, self.point(m1)],
            weights: vec![T::one(); 3],
        }
    }
}

impl<T: Decide> ConicBranch<T> {
    /// **The window of the branch over `region`**: the branch's points at
    /// the least and the greatest height below, every point of the branch
    /// in the region strictly between them. `None` where the region holds
    /// none of the branch.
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
    /// a branch is dropped only where the padded depth or window is
    /// decided under two of them, so a branch dropped stands clear of the
    /// region at every scalar, and one kept at `f64` has a window past the
    /// band.
    pub fn window_over(
        &self,
        region: crate::ExtentBall<T>,
        band: Band,
    ) -> Option<(Point3<T>, Point3<T>)> {
        let pad: T = band.escalate_width().at();
        let clear = |x: T| {
            matches!(
                // NO-DECISION: which branches to list, a listed one clear of the region sound.
                (x - (pad + pad)).sign_within(band),
                Ok(Decided {
                    sign: Sign::Negative,
                    ..
                })
            )
        };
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
        Some((self.at_height(lo), self.at_height(hi)))
    }

    /// The branch's arc over `region` ([`Self::arc`] between
    /// [`Self::window_over`]'s ends), rising in the height; `None` where
    /// the region holds none of the branch.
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
        self.window_over(region, band)
            .map(|(from, to)| self.arc(from, to, band))
    }

    /// **The arc of the branch from `from` to `to`** (module docs): a
    /// degree-2 rational `Curve3::Nurbs` on simple inner knots, from the
    /// branch's point at `from`'s height to its point at `to`'s, its
    /// domain `[0, 1]` where it is one span.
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
        let net = match self.conic {
            OpenConic::Parabola => {
                let (m0, m1) = (self.slope_of(from), self.slope_of(to));
                window_on((from, to), (self.point(m0), self.point(m1)), band)?;
                self.parabolic_net(m0, m1)
            }
            OpenConic::Hyperbola => {
                let (e0, e1) = (self.half_exp(from), self.half_exp(to));
                if !(e0.is_bounded() && e1.is_bounded()) {
                    return Err(ConicArcError::NotFinite);
                }
                window_on(
                    (from, to),
                    (self.hyperbolic_point(e0), self.hyperbolic_point(e1)),
                    band,
                )?;
                let ratio = (e1 / e0).powi(2);
                let spans = spans_to_settle(ratio.max(T::one() / ratio))?;
                self.hyperbolic_net(e0, e1, spans)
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
        let curve = NurbsCurve3::new(knots, control, weights)
            .map_err(|e| ConicArcError::Carrier(Built::new(e)))?;
        Ok(Curve3::Nurbs(std::sync::Arc::new(curve)))
    }
}

/// The most spans a hyperbolic arc is cut into: `4⁵⁰⁰` is about
/// `10³⁰¹`, near the last ratio of `s` whose square root times a length is
/// a finite height. A ratio still not read under `4ⁿ` at it is not a
/// finite window's ([`ConicArcError::SpansUnsettled`]).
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
        match geom_core::k_stats::choose(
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
