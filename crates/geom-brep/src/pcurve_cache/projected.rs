//! **The projected image** ([`Pcurve::Projected`], C4): on an analytic
//! chart, the image of a carrier with no closed-form image (a spline
//! carrier; a circle or an ellipse on a sphere, cylinder of either kind, cone
//! or torus not shown one of the chart's own classes; a line on a cylinder of
//! either kind or a cone not shown a ruling)
//! is the chart's own
//! inverse applied to the carrier, `P(t) = ψ(C(t))`. It is exact, not a
//! fit. Two cases read one channel off another exact function: a conic
//! edge with an end on a sphere's pole reads its azimuth off the reduced
//! radial, which names the same direction away from the pole and has a
//! value at it (An end on the pole, below), and a net with an end on a
//! cone's apex or a sphere's pole reads its azimuth off its end span's
//! reduced radial the same way (An end on the apex, below).
//!
//! # What the row stores
//!
//! The carrier written in the chart's frame (`FramedCarrier`: its
//! control net, a conic's centre and two semi-axis vectors, or a line's
//! point and direction), the
//! chart's own scalars the inverse reads, the end on a sphere's pole whose
//! reduced radial the azimuth reads where it has one ([`PoleEnd`]), a
//! partition of the parameter
//! into pieces that each stay in one `atan2` sector (a per-piece branch
//! centre `θ_k = m_k·π/2`, a whole number of quarter turns, and on a
//! torus a second one `φ_k` for the tube angle),
//! and the deck map `(u, v) ↦ (u_off + u, v_off + v_sign·v)` that
//! places the image on the branch its loop walk chose.
//!
//! # The channels
//!
//! The channels are the chart's one reading of a point's coordinates
//! (D3): [`geom::ChartChannels`], the table [`geom::ChartInverse::point`]
//! reads, on the stored chart scalars. Where the point reading names each
//! angle in its window at a band, the image names it on its piece's
//! branch ([`geom::Azimuth::about`]), the branch the sector condition
//! decided at derivation, so the image decides nothing when it is
//! evaluated, reads at every scalar, and is one continuous branch across
//! each piece. On chart-frame coordinates `(x, y, z)` (origin at the
//! chart's origin, held point or centre; `z` along the axis), with
//! `ρ = √(x² + y²)` and the azimuth `α(x, y) = θ_k + atan2(R(−θ_k)·(x, y))`
//! read on the branch nearest the piece's centre:
//!
//! | chart | `u` | `v` |
//! |---|---|---|
//! | plane | `x` | `y` |
//! | cylinder | `α(x, y)` | `z` |
//! | cone | `α(σx, σy)` | `z·cos α + (σ·ρ − r)·sin α` |
//! | sphere | `α(x, y)` | `atan2(z, ρ)` |
//! | spheroid | `α(x, y)` | `atan2(z·a/c, ρ)` |
//! | torus | `α(x, y)` | `φ_k + atan2(R(−φ_k)·(ρ − R, z))` |
//!
//! `r` is the cone's radius at the held point, zero on one held at its
//! apex, and `σ = ±1` its nappe, the image's own (its carrier's middle,
//! `chart_of`), where the point reading decides it on each point's height.
//! The cone's `v` is the slant from the held circle of the perpendicular
//! foot of the point on the generator through its azimuth, not its height
//! (which is off by `1/cos α`).
//!
//! **A cone is read by its axial part** `w = z·sin α + r·cos α`
//! ([`cone_axial`]), wherever `z·sin α` would stand for one held at its
//! apex: it is formed with no quotient by the slope, so a slender wall
//! whose apex stands kilometres off is read at its own size. Only an end on
//! the apex, and a nappe's points behind it, are read from the apex
//! (`axis_run`).
//!
//! **`S(ψ(ξ))` is the chart's nearest point to `ξ`** on the plane, the
//! cylinder, the sphere and the torus, on the spheroid the point of the ray
//! from the centre through `ξ`, and on the cone the foot on the
//! generator line through the point's azimuth — the nearest point of
//! the nappe `σ` names wherever `σ·w ≥ 0`. Per chart, in the canonical
//! frame (`N = S∘ψ`):
//!
//! - plane: `N(ξ) = (x, y, 0)`, the orthogonal projection;
//! - cylinder: `N(ξ) = (R·(x, y)/ρ, z)`; `|ξ − N(ξ)| = |ρ − R|`;
//! - cone: `N(ξ) = σr·r̂ + v·(σ·sin α·r̂, cos α)` with
//!   `v = (σρ − r)·sin α + z·cos α` the foot's slant from the held circle
//!   on the generator in direction `(σ sin α r̂, cos α)`;
//!   `|ξ − N(ξ)| = |ρ·cos α − σw|`;
//! - sphere: `N(ξ) = r·ξ/|ξ|`; `|ξ − N(ξ)| = ||ξ| − r|`;
//! - spheroid: `N(ξ) = ξ/g`, `g = |Dξ|/a` with `D` scaling heights by
//!   `a/c`: the point of the ray from the centre, and not the nearest one;
//!   `|ξ − N(ξ)| = ||Dξ| − a|·|ξ|/|Dξ| ≤ max(1, c/a)·||Dξ| − a|`;
//! - torus: `N(ξ) = R·r̂ + r·unit(ρ − R, z)` in the meridian half-plane;
//!   `|ξ − N(ξ)| = |√((ρ − R)² + z²) − r|`.
//!
//! **An elliptic cylinder is read as the round one its section stretches
//! to** ([`form_frame`]): the carrier is written in that image's frame, and
//! the channels, the sectors, the form and the foot are the round cylinder's.
//! The stretch keeps the chart, `u` being the eccentric anomaly, and which
//! points lie on the wall. It keeps no distance: no length on the wall is
//! longer than its image, so every term below read on the image holds of the
//! wall, and the incidence, the one term that a carrier's own stray enters,
//! is taken back part by part ([`Meters::own_share`]). The foot on the wall is
//! then the point on the ray from the axis, which may be up to `(a/b + b/a)/2`
//! times as far as the nearest.
//!
//! The rows `the_projection_is_the_nearest_point_on_every_chart` (unit
//! tests below) measure each identity on random points.
//!
//! # The certificate (the envelope alone certifies)
//!
//! With `S` the chart read as the rotation its frame holds (the
//! closed-form lemma's frame paragraph,
//! `EnvelopeStatement::MapResidualClosedForm`) and `ξ̂` the carrier
//! re-derived in its frame (so `C = S`'s origin `+ F·ξ̂` exactly),
//!
//! ```text
//! |S(P) − C| ≤ |S(P) − N(ξ)| + |N(ξ) − N(ξ̂)| + |N(ξ̂) − ξ̂|
//!                  pole          fidelity        incidence
//! ```
//!
//! plus the deck map's distance from a deck transformation of the chart
//! (whole periods, the sphere's twin) and the stored chart scalars'
//! distance from the chart's, both fidelity. The **pole** term is zero
//! wherever `P = ψ(ξ)`; on an image with a pole end it bounds how far
//! reading the azimuth off the reduced radial moves the point, and is
//! charged as fidelity ([`pole_term`]). **Incidence** is the
//! carrier's distance from the chart: the chart's implicit form `f`
//! composed along `ξ̂` (`geom_core::spline::compose::canonical_composite`
//! for a net, `implicit::conic_form_sup` for a conic, its coefficients'
//! rounding charged,
//! [`line_off_cylinder_sup`] and [`line_off_cone_form`] for a line over
//! the edge's interval), converted to
//! metres per part of the twin net's knot spans, each cut into equal
//! parts in the composite's own ring (`ComposedCurve::cut`; the
//! net itself is never refined through an `f64` plan, which would
//! re-round it): first the parts its own turn needs
//! (`pcurve_cache::Parts::ByTurn`), and `INCIDENCE_CUTS` parts where
//! that envelope does not pass (`run_projected_checks`), halved further
//! on a cone where one passes the axis closer than its own ends stand off
//! it (`axis_cuts`). The edge
//! certificate's limb 2 (`limb2_offset_sup`) reads the same parts and
//! halves them further, and takes each part's metres in certification
//! arithmetic (`SpanHull::meters`), a lever dividing where it is
//! certified positive and nothing decided on it. Check 4 decides its
//! levers at the scalar, as below. The conversion
//! divides `|f|` by a lower bound on `|∇f|` along the segment from the
//! point to its nearest point on the chart, so each is tight to first
//! order: `|f|` on the plane;
//! `D = |f| / (R + max(ρ_min, R − |f|/R))` on the cylinder and the same
//! with `r` on the sphere; `|f| / lever` on the cone, with
//! `lever = ρ_min·cos α + (σw)_min` (the twin's radius and slope),
//! which must decide positive or the span refuses
//! (`SectorRefused { channel: Lever }`); and on the torus
//! `|f| / ((r + max(0, r − D₁))·((ρ_min + R)² − r²))` with
//! `D₁ = |f| / (r·((ρ_min + R)² − r²))`, whose lever `(ρ_min + R)² − r²`
//! must decide positive the same way (a spindle torus's inner sheet
//! drives it negative). `ρ_min` and the ends of `z` are read off each part's
//! own controls (`ComposedSpans::controls`, ratios in the scalar;
//! `part_floors`: the box's nearest point maxed with the chord-support
//! bound where its divisor certifies). The composite takes no root;
//! `ρ_min` takes one square root of a scalar bound, in the scalar's
//! outward-rounded arithmetic. **Fidelity** is the
//! stored net's distance from `ξ̂` (`max |qᵢ − q̂ᵢ|`, the partition of
//! unity) through `N`'s Lipschitz bound on the segment between them:
//! `max(1, R/ρ)` on the cylinder, `r/|ξ|` on the sphere,
//! `((a² + c²)/2ac)/g` on the spheroid ([`spheroid_lipschitz`]),
//! `1 + |r + v·sin α|/ρ` on the cone, `(R + r)/ρ + r/m` on the torus (`m`
//! the distance to the tube's core), each with its lower bound read off
//! the incidence term (`|ξ̂| ≥ r − incidence`, and so on) less the
//! fidelity itself.
//!
//! **The distance floor** is the lower bound the other way, read at a
//! part's break (`distance_floor`), where the composite's value `f(p)`
//! is enclosed and `p` is the part's end control: `|f(p)|`'s lower end
//! over an upper bound on `Meters::divisor` at `p`, a factor with
//! `|f| ≤ distance · divisor`, the distance being from the form's zero
//! set: equal on the plane, cylinder and sphere, and on the torus where
//! the divisor's larger term is the one matching the nearer tube circle;
//! in general below it on the cone. Every surface lies in its form's
//! zero set, so the floor is a certified lower bound on the carrier's
//! distance from it there. Limb 2 reads it
//! as a measured miss.
//!
//! **The sector condition**, decided per piece: the piece's radial hull
//! (its Bézier controls rotated by `−θ_k`, or a conic's or a line's
//! harmonic box, or on an image with a pole end or an apex end the
//! reduced radial's box)
//! lies in the open half-plane `x′ > 0`, and on a torus the same for
//! `(ρ − R, z)` rotated by `−φ_k`; consecutive branch centres are at most
//! a quarter turn apart, so the image is one continuous branch. The
//! centres are quarter turns so the rotation is exact: a bracketed
//! scalar's image carries no width from them. A
//! piece at or within the band of the singular set (a sphere's pole, the
//! cone's axis, the torus's core) refuses typed
//! ([`PcurveCertifyError::SectorRefused`]), unless the image reads that
//! piece's azimuth off a pole end or an apex end, whose reduced radial
//! does not reach the axis. Sector, branch and incidence
//! are decided over the pieces and spans the edge's interval `[t0, t1]`
//! overlaps; a piece wholly outside it is not the edge's. The azimuth
//! period gate reads the image's sweep on a cover finer than its pieces,
//! so a whole turn certifies and a sweep past one refuses: `SWEEP_CUTS`
//! parts a piece, graded toward both ends by `SWEEP_GRADE` halvings, of
//! the pieces whose own box does not already lie in the sweep.
//!
//! **The rate** (`ProjectedImage::rate_box`) is read per piece the asked
//! span overlaps. At `f64` a break is the start of the piece after it,
//! so a span ending exactly on an interior break reads that piece at the
//! one point too. A span is read with no side, so that point's box holds
//! the derivative there from both sides; only a point read from a side
//! (`Pcurve::rate_from`) reads one.
//!
//! # An end on the pole
//!
//! A sphere's pole is a vertex of every face whose closure holds it, so a
//! section circle through it reaches it as an edge's end, and the piece
//! holding that end has a radial hull on the axis: no sector holds it. A
//! conic edge whose producer states an end on the pole
//! ([`SingularEnds`], decided where its joint is) reads its azimuth off the
//! reduced radial `g` instead ([`PoleEnd`]), which is `r(t) − r(t_p)`
//! divided by the scalar `2·sin((t − t_p)/2)`: the same direction, and
//! nonzero at the pole, where it is the carrier's radial direction. Every
//! azimuth reading of the image reads `g` — the point
//! (`ProjectedImage::eval`), each piece's box, so its sector, branch and
//! window (`frame_box_on`: `g`'s harmonic box in `t/2`), and the sweep —
//! while the latitude, `ρ` and `z` stay the carrier's. At the pole the
//! image's point is the end's limit along the edge, `(α(g(t_p)), π/2)`.
//! Check 4 charges what the reduction misses, the stored conic's radial
//! part at the pole (zero at a true pole end, rounding there), through the
//! sphere's Lipschitz bound ([`pole_term`]).
//!
//! A **net** edge with an end on the pole at its own domain end reads its
//! azimuth on that end's knot span off the span's reduced radial `G`
//! ([`NetEnds::of`]): the span's radial numerator with the pole control's
//! term dropped and divided by `s` (`1 − s` arriving), a Bézier polynomial
//! one degree down, nonzero at the pole wherever the edge leaves it at a
//! rate, and pointing there along the edge's tangent. So the image's
//! point at the pole is its limit along the edge, and every azimuth
//! reading of the span reads `G`; the latitude, `ρ` and `z` stay the
//! carrier's, and so do the other spans' azimuths. Check 4 needs none of
//! the apex's parts: the sphere's incidence `||ξ| − r|` and its Lipschitz
//! bound `L = r/(r − incidence − d)` divide by no distance from the axis,
//! so both hold through the pole. What it adds is what reading `G` costs.
//! The image's point and `N(ξ)` share a latitude circle of radius
//! `r·|R|/|ξ| ≤ L·|R|`, `R` the carrier's radial, so they are at most
//! `L·|R|·|R̂ − Ĝ|` apart. On the end span `R = q + (s/W)·G`, `q` the
//! dropped term, so `|R̂ − Ĝ| ≤ 2·|q|/|R|` and the distance is at most
//! `2·L·|q|` ([`dropped_miss`]), whatever `|R|` is; where `R = 0` the
//! circle is a point and the distance is zero.
//!
//! # An end on the apex
//!
//! A cone's apex is a vertex of every face whose closure holds it, so a
//! section arc through it (a node's arc, C5) reaches it as an edge's end,
//! and the march's fitted net there ends on the apex: its end control is
//! the apex. The piece holding that end has a radial hull on the axis.
//! A net whose producer states an end on the apex ([`SingularEnds`],
//! decided where its joint is), at the net's own domain end, reads its
//! azimuth on that end's knot span off the span's reduced radial `G`
//! ([`NetEnds::of`]): the span's radial numerator with the apex control's
//! term dropped and divided by `s` (`1 − s` arriving), a Bézier
//! polynomial one degree down, nonzero at the apex, where it points along
//! the carrier's tangent's radial part. Every azimuth reading of the
//! image reads `G` on that span — the point ([`ProjectedImage::eval`]),
//! each piece's box and so its sector, branch and window, and the sweep —
//! while `ρ` and `z`, and so the slant `v`, stay the carrier's, and the
//! other spans read the carrier's own radial. At the far end of the span
//! `G` points along the carrier's radial exactly (the dropped term's
//! Bernstein polynomial vanishes there), so the image is one branch
//! across the break.
//!
//! **The image's end reads the chart's degenerate edge.** At the apex the
//! image's point is `(α(G(t_p)), v₀)`: `v` is the carrier's, the apex's
//! own `v₀` at a true apex end, and the azimuth the end's limit along the
//! edge, the node ray's. `S(u, v₀)` is the apex for every `u`, so the end's point is
//! the apex whatever the azimuth reads, and reading it off `G` only
//! makes the image continuous up to its end.
//!
//! **The certificate** reads the apex part apart (`apex_reading`). Check
//! 4 grades each end span toward the apex (`apex_cuts`, a schedule), so
//! the part ending at the apex has a reach under a share of the band, and
//! bounds that part whole by its distance from the apex and the image's
//! (`apex_reading`), which reads no azimuth. Every other part reads its incidence, its Lipschitz bound and
//! the pole term (the dropped apex control's radial part, zero at a true
//! apex end) on its own floors. The pieces and parts by the apex lie
//! within the band of the axis by construction, so on such an image each
//! sector, lever and radial floor is decided positive by its sign alone
//! ([`Positivity::Sign`]): what each guards holds exactly where it is
//! positive, and the envelope reads its size after.
//!
//! A net with no apex end stated, a line, or any other chart reads
//! `ψ(C(t))` throughout, and its piece on the singular set refuses its
//! sector.
//!
//! A net's hull terms are certification arithmetic (C9), so they run
//! through the fitted door ([`crate::FittedLane`]); a conic's and a
//! line's are closed forms of their coefficients and certify at every
//! `Decide` scalar.

use crate::pcurve_cache::PcurveInterval;
use geom_core::UnitVec3;
use geom_core::canonical_form::{CanonicalSurface, ConeShape, cone_axial};
use geom_core::decision::Escalation;
use std::sync::Arc;

use geom::{ChartAngle, ChartChannels, Curve3, NurbsCurve2, NurbsCurve3, Quarter, Surface};
use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::period::{Bounded, Exact, Extent, Period, TurnRows, TurnUndecided};
use geom_core::predicate::Band;
use geom_core::spline::{KnotVector, ParamRange, SpanLocate, poison_from};
use geom_core::{
    Decide, Held, Indeterminate, Interval, Margin, Point2, Point3, Real, Sign, Vec2, Vec3,
};

use crate::harmonic::{harmonic_sup, harmonic_sup_scalar};
use crate::offset::Nappe;

use super::rate::{add, scale};
use super::speed::NoSpeedBound;

use super::{
    ChartWindow, EnvelopeTerm, EnvelopeTerms, PcurveCertifyError, PcurveCheck, PcurveKind, decide,
    harmonic_span_box,
};

geom_core::decisions! {
    /// What a projected image reads of its carrier against the chart it
    /// is projected onto.
    pub enum ProjectedRead {
        /// A piece keeps inside its half-plane of the azimuth.
        Sector,
        /// Which nappe of the cone the carrier lies on.
        Nappe,
        /// A piece lies wholly outside the edge's interval.
        Outside,
        /// The carrier keeps off the cone's apex.
        ApexFloor,
        /// The carrier keeps off the chart's axis.
        Lever,
        /// Which of two floors is the larger.
        FloorPick,
        /// The lever's ceiling is positive.
        LeverCeiling,
        /// The lever's ceiling and floor lie within the spread.
        LeverSpreadRatio,
        /// The carrier reaches some way from the axis.
        Reach,
        /// Which of a cone's two deck maps the image takes.
        VSign,
        /// The azimuth's extent stays short of a full turn.
        AzimuthPeriod,
        /// The azimuth's two bounds decide its turn apart.
        AzimuthPeriodStraddle,
    }
}

/// `σ = ±1` of a cone's nappe (module docs).
pub(super) fn nappe_sign(nappe: Nappe) -> i32 {
    match nappe {
        Nappe::Opening => 1,
        Nappe::Mirror => -1,
    }
}

/// The chart a projected image's inverse is written for, with the
/// chart scalars the inverse reads (copied, so the image evaluates from
/// `t` alone; check 4 meters their distance from the chart's).
#[derive(Clone, Copy, Debug)]
pub enum ProjectedChart<T: Real> {
    /// `u = x`, `v = y`.
    Plane,
    /// `u = α`, `v = z`.
    Cylinder,
    /// `u = α(σx, σy)`, `v = z·cos α + (σ·ρ − r)·sin α`.
    Cone {
        /// `sin α` of the chart's half-angle.
        sin: T,
        /// `cos α` of the chart's half-angle.
        cos: T,
        /// The radius `r` at the held point, where the chart frame
        /// stands and `v` is measured from.
        radius: T,
        /// The nappe `σ`.
        nappe: Nappe,
    },
    /// `u = α`, `v = atan2(z, ρ)`.
    Sphere,
    /// `u = α`, `v = atan2(z·a/c, ρ)`.
    Spheroid {
        /// `a/c`, which takes a height on the spheroid to the height on the
        /// sphere of radius `a` at the same latitude.
        unstretch: T,
    },
    /// `u = α`, `v = φ + atan2(R(−φ)·(ρ − R, z))`.
    Torus {
        /// The major radius `R`.
        major: T,
    },
}

impl<T: Real> ProjectedChart<T> {
    /// Whether the inverse is one of a surface of `kind`'s chart. An elliptic
    /// cylinder's is its round image's.
    fn inverts(&self, kind: geom::SurfaceKind) -> bool {
        use geom::SurfaceKind as K;
        match self {
            Self::Plane => kind == K::Plane,
            Self::Cylinder => matches!(kind, K::Cylinder | K::EllipticCylinder),
            Self::Cone { .. } => kind == K::Cone,
            Self::Sphere => kind == K::Sphere,
            Self::Spheroid { .. } => kind == K::Spheroid,
            Self::Torus { .. } => kind == K::Torus,
        }
    }

    fn sigma(&self) -> T {
        match self {
            Self::Cone { nappe, .. } => T::integer(nappe_sign(*nappe)),
            _ => T::one(),
        }
    }

    /// The chart's channel table ([`geom::ChartChannels`]) on the
    /// stored scalars.
    fn channels(&self) -> ChartChannels<T> {
        match *self {
            Self::Plane => ChartChannels::Plane,
            Self::Cylinder => ChartChannels::Cylinder,
            Self::Cone {
                radius,
                sin,
                cos,
                nappe,
            } => ChartChannels::Cone {
                radius,
                sin,
                cos,
                mirror: matches!(nappe, Nappe::Mirror),
            },
            Self::Sphere => ChartChannels::Sphere,
            Self::Spheroid { unstretch } => ChartChannels::Spheroid { unstretch },
            Self::Torus { major } => ChartChannels::Torus { major },
        }
    }

    /// Whether the chart closes over poles, where an image may read its
    /// azimuth off a pole end ([`PoleEnd`]).
    pub(super) fn has_poles(&self) -> bool {
        matches!(self, Self::Sphere | Self::Spheroid { .. })
    }

    /// A range of heights as the latitude reads them: on a spheroid the
    /// sphere's that it is stretched from, elsewhere as they are.
    fn latitude_heights(&self, z: (T, T)) -> (T, T) {
        match *self {
            Self::Spheroid { unstretch } => scale(z, unstretch),
            _ => z,
        }
    }

    /// The locus a part is read against: a cone chart's stored nappe,
    /// and every other chart's whole carrier.
    pub(crate) fn locus(&self) -> Locus {
        match self {
            Self::Cone { nappe, .. } => Locus::Nappe(*nappe),
            _ => Locus::Carrier,
        }
    }
}

/// The carrier written in the chart's frame (module docs): chart-frame
/// coordinates, origin at the chart's origin, held point or centre.
#[derive(Clone, Debug)]
pub enum FramedCarrier<T: Real> {
    /// A spline carrier's net, with the carrier's own knots and weights.
    /// Its pieces are read on the carrier's own parameter.
    Net(Arc<NurbsCurve3<T>>),
    /// A harmonic conic `centre + a·cos t + b·sin t`, a circle's or an
    /// ellipse's. Its pieces are read on `s = (t − origin)/span`, the
    /// uniform partition of the interval it was derived over.
    Conic {
        /// The centre.
        centre: Vec3<T>,
        /// The `cos t` coefficient.
        a: Vec3<T>,
        /// The `sin t` coefficient.
        b: Vec3<T>,
        /// The carrier parameter at `s = 0`.
        origin: T,
        /// The parameter length at `s = 1`.
        span: T,
    },
    /// A line `point + dir·t`. Its pieces are read on
    /// `s = (t − origin)/span`, as a conic's.
    Line {
        /// The point at `t = 0`.
        point: Vec3<T>,
        /// The direction, per unit of the carrier's parameter.
        dir: Vec3<T>,
        /// The carrier parameter at `s = 0`.
        origin: T,
        /// The parameter length at `s = 1`.
        span: T,
    },
}

impl<T: SpanLocate> FramedCarrier<T> {
    /// The chart-frame point at the carrier parameter `t`.
    #[must_use]
    pub fn eval(&self, t: T) -> Vec3<T> {
        match self {
            Self::Net(net) => net.eval(t) - Point3::origin(),
            Self::Conic { centre, a, b, .. } => {
                let (s, c) = t.sin_cos();
                *centre + *a * c + *b * s
            }
            Self::Line { point, dir, .. } => *point + *dir * t,
        }
    }
}

impl<T: SpanLocate> FramedCarrier<T> {
    /// The carrier parameters of the piece parameters `a`, `b`. On a
    /// net a piece end that is one of its breakpoints is that
    /// breakpoint's held value; any other is a break the partition
    /// chose (a schedule point), entered as the constant it is.
    fn piece_span(&self, a: f64, b: f64) -> (T, T) {
        match self {
            Self::Net(net) => (net_param(net, a), net_param(net, b)),
            // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
            //   place: a circle image's partition break on its unit piece parameter, a point the
            //   partition chose
            Self::Conic { origin, span, .. } | Self::Line { origin, span, .. } => (
                *origin + *span * T::from_f64(a),
                *origin + *span * T::from_f64(b),
            ),
        }
    }

    /// The piece parameter of `t`.
    fn piece_param(&self, t: T) -> T {
        match self {
            Self::Net(_) => t,
            Self::Conic { origin, span, .. } | Self::Line { origin, span, .. } => {
                (t - *origin) / *span
            }
        }
    }
}

/// A projected chart image (module docs). Built by [`super::chart_pcurve`]
/// and its interval-aware sibling [`super::chart_pcurve_over`]; carried
/// across a chart translation or reflection by [`Pcurve::map_affine`].
#[derive(Clone, Debug)]
pub struct ProjectedImage<T: Real> {
    pub(super) chart: ProjectedChart<T>,
    pub(super) carrier: FramedCarrier<T>,
    /// The piece breaks on the piece parameter: a clamped degree-1 knot
    /// vector, one span per piece.
    pub(super) breaks: KnotVector,
    /// `θ_k = m_k·π/2`, one quarter turn per piece.
    pub(super) azimuth: Vec<Quarter>,
    /// `φ_k = n_k·π/2`, one per piece on a torus chart; empty elsewhere.
    pub(super) tube: Vec<Quarter>,
    pub(super) u_off: T,
    pub(super) v_off: T,
    pub(super) v_sign: T,
    /// The edge's end on the chart's pole, where a conic image reads its
    /// azimuth off the reduced radial ([`PoleEnd`]); `None` elsewhere.
    pub(super) pole: Option<PoleEnd<T>>,
    /// The ends of a net on a cone's apex or a sphere's pole, where the
    /// image reads its azimuth off the end span's reduced radial (module
    /// docs, "An end on the apex"), with those spans; neither elsewhere.
    pub(super) ends: NetEnds<T>,
}

/// **An end of a conic edge on a sphere chart's pole** (module docs, "An
/// end on the pole"). At the pole the radial part `r(t)` of the carrier
/// vanishes and names no azimuth, so the image reads its azimuth off the
/// reduced radial instead: for a conic `c + a·cos t + b·sin t`,
///
/// ```text
/// r(t) − r(t_p) = 2·sin((t − t_p)/2) · (b_r·cos m − a_r·sin m),  m = (t + t_p)/2,
/// ```
///
/// exactly, so `g(t) = ±(b_r·cos m − a_r·sin m)` points along `r(t) −
/// r(t_p)` wherever the sine keeps its sign: `+` for an edge that leaves
/// the pole (`t ≥ t_p`), `−` for one that arrives (`t ≤ t_p`). `g` is a
/// harmonic in `t/2` with no constant, nonzero at the pole (the carrier's
/// radial direction there) unless the conic's radial part is a segment, a
/// meridian's, which the closed form takes first.
///
/// Which end is on the pole is not read here: the producer states it
/// ([`SingularEnds`]), deciding it where the loop walk decides that end's
/// joint — at the edge's vertex, or, for an edge an Euler operator has
/// yet to mint, at the carrier's end, the point the site walk's joint is
/// read at. Either way the image never reads the direction of the rounded
/// `r(t_p)`. The certificate charges what the reduction misses, `r(t_p)`,
/// which a true pole end has at rounding scale ([`pole_term`]).
#[derive(Clone, Copy, Debug)]
pub struct PoleEnd<T> {
    /// The carrier parameter of the end on the pole.
    pub(super) at: T,
    /// Whether the edge leaves the pole there (its start) rather than
    /// arriving (its end).
    pub(super) leaves: bool,
}

impl<T: Real> PoleEnd<T> {
    /// The pole end a conic edge over `(t0, t1)` takes from its stated
    /// `ends`: its start where the start is on the pole (a closed circle
    /// from the pole round to it reads its start), else its end.
    #[must_use]
    pub fn stated(ends: SingularEnds, (t0, t1): (T, T)) -> Option<Self> {
        match (ends.start, ends.end) {
            (true, _) => Some(Self {
                at: t0,
                leaves: true,
            }),
            (false, true) => Some(Self {
                at: t1,
                leaves: false,
            }),
            (false, false) => None,
        }
    }

    /// `σ = +1` for an edge that leaves the pole, `−1` for one that
    /// arrives: the sign `2·sin((t − t_p)/2)` takes along the edge, and so
    /// the sign `g` takes against `(r(t) − r(t_p))/(2·sin((t − t_p)/2))`.
    fn sign(self) -> T {
        if self.leaves { T::one() } else { -T::one() }
    }

    /// How far `[t0, t1]` reaches past the turn on which the sine keeps
    /// [`Self::sign`]: `[t_p, t_p + 2π]` leaving, `[t_p − 2π, t_p]`
    /// arriving.
    fn reach_past(self, (t0, t1): (T, T)) -> T
    where
        T: Decide,
    {
        let turn = super::Period::<T>::angle().length();
        let (lo, hi) = if self.leaves {
            (self.at, self.at + turn)
        } else {
            (self.at - turn, self.at)
        };
        super::escape(lo - t0) + super::escape(t1 - hi)
    }

    /// The pole's parameter.
    #[must_use]
    pub fn at(&self) -> T {
        self.at
    }

    /// Whether the edge leaves the pole (the end is its start).
    #[must_use]
    pub fn leaves(&self) -> bool {
        self.leaves
    }

    /// `g` as `A·cos τ + B·sin τ` in `τ = t/2`, from the conic's radial
    /// coefficients `a_r`, `b_r`: `A = σ(b_r·cos h − a_r·sin h)`, `B =
    /// −σ(b_r·sin h + a_r·cos h)`, `h = t_p/2`, `σ = ±1` by [`Self::leaves`].
    pub(crate) fn half_angle_pair(self, a: Vec2<T>, b: Vec2<T>) -> (Vec2<T>, Vec2<T>) {
        let (sh, ch) = (self.at * T::from_f64(0.5)).sin_cos();
        let sign = self.sign();
        ((b * ch - a * sh) * sign, -(b * sh + a * ch) * sign)
    }

    /// The reduced radial `g(t)` of the conic with radial coefficients
    /// `a_r`, `b_r`.
    pub(crate) fn reduced(self, a: Vec2<T>, b: Vec2<T>, t: T) -> Vec2<T> {
        let (big_a, big_b) = self.half_angle_pair(a, b);
        let (s, c) = (t * T::from_f64(0.5)).sin_cos();
        big_a * c + big_b * s
    }
}

/// Which ends of an edge lie on its chart's singular set, as its
/// producer decided them at the edge's vertices
/// ([`super::chart_pcurve_over_ends`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SingularEnds {
    /// The edge's start (`t0`).
    pub start: bool,
    /// The edge's end (`t1`).
    pub end: bool,
}

/// **What an image is derived off at its ends on the chart's singular
/// set**: the ends its producer states, or a stored row's own reading of
/// them ([`ProjectedImage::ends_read`]), which re-derives the row's image
/// exactly whatever window it is placed over.
#[derive(Clone, Copy, Debug)]
pub(crate) enum EndsRead<T> {
    /// As a producer states them, at the edge's vertices: a conic's pole
    /// end at the edge's own end ([`PoleEnd::stated`]), and a net's end
    /// where it is the net's own domain end ([`net_ends_at_domain`]).
    Stated(SingularEnds),
    /// As a stored row holds them: its pole end at the parameter the row
    /// stores, and its net's ends as the row reads them.
    Row {
        /// The row's pole end.
        pole: Option<PoleEnd<T>>,
        /// The ends of a net the row reads on the singular set.
        net: SingularEnds,
    },
}

/// **The stated ends of an edge over `(t0, t1)` on `net` that are the
/// net's own domain ends**: the one home of where a net's end is read
/// (module docs, "An end on the pole", "An end on the apex"), since
/// there the end span's end control is the end's point. An end whose parameter, or the net's knot
/// domain, reads as no point is none.
pub(super) fn net_ends_at_domain<T: SpanLocate>(
    net: &NurbsCurve3<T>,
    (t0, t1): (T, T),
    stated: SingularEnds,
) -> SingularEnds {
    let domain = held_domain(net);
    let at = |t: T, d: Option<f64>| d.is_some() && held_point(t) == d;
    SingularEnds {
        start: stated.start && at(t0, domain.map(|d| d.0)),
        end: stated.end && at(t1, domain.map(|d| d.1)),
    }
}

/// The radial part `(x, y)` of a chart-frame vector.
pub(super) fn radial_of<T: Real>(v: Vec3<T>) -> Vec2<T> {
    Vec2::new(v.x, v.y)
}

/// A radial vector `(x, y)` in the chart frame: on the plane `z = 0`.
pub(super) fn in_frame<T: Real>(v: Vec2<T>) -> Vec3<T> {
    Vec3::new(v.x, v.y, T::zero())
}

/// Whether `carrier`'s projected image on `surface` reads a stated end on
/// the singular set: a conic's on a sphere ([`PoleEnd`]), and a spline's
/// on a sphere or a cone ([`ProjectedImage::net_singular_ends`]). A producer asks before it
/// decides its ends, so no other pair decides any.
pub fn reads_singular_ends<T: Real>(carrier: &Curve3<T>, surface: &Surface<T>) -> bool {
    match surface {
        Surface::Sphere { .. } => matches!(
            carrier,
            Curve3::Circle(..) | Curve3::Ellipse(..) | Curve3::Nurbs(_)
        ),
        Surface::Cone(_) => matches!(carrier, Curve3::Nurbs(_)),
        _ => false,
    }
}

/// **A net image's ends on its chart's singular set**, a sphere's pole or
/// a cone's apex (module docs, "An end on the pole", "An end on the
/// apex"): the ends the image reads there, as stated
/// ([`Self::stated`]), and each one's end span with the controls of its
/// reduced numerator `G` ([`EndSpan`]), built once off the net
/// ([`Self::of`]) and read by every azimuth reading of the image
/// ([`Self::holding`]).
#[derive(Clone, Debug)]
pub(super) struct NetEnds<T: Real> {
    /// The ends the image reads on the singular set.
    pub(super) stated: SingularEnds,
    /// Slot 0: the first end span, where the net leaves the set, or on a
    /// net of one span that span, whichever of its ends are stated (both,
    /// or only its start, or only its end). Slot 1: the last end span,
    /// where a net of more than one span arrives at it.
    spans: [Option<EndSpan<T>>; 2],
}

impl<T: Real> Default for NetEnds<T> {
    fn default() -> Self {
        Self {
            stated: SingularEnds::default(),
            spans: [None, None],
        }
    }
}

/// Which end controls' terms an end span's reduced numerator drops: those
/// on the singular set.
#[derive(Clone, Copy)]
enum Dropped {
    /// The first control's: the net leaves the singular set.
    First,
    /// The last control's: the net arrives at it.
    Last,
    /// Both: the net's one span leaves it and arrives at it.
    Both,
}

impl<T: SpanLocate> NetEnds<T> {
    /// **The end spans of `net` at its `stated` ends**: the first knot
    /// span where the net leaves the singular set there (`stated.start`), the
    /// last where it arrives (`stated.end`), and on a net of one span that
    /// span, with both ends' terms dropped where both ends are stated. On a
    /// span, with `s = (t − a)/(b − a)`, the carrier's homogeneous radial
    /// numerator is `N(s) = Σ wᵢ·Rᵢ·Bᵢⁿ(s)` (`Rᵢ` the span's Bézier
    /// controls' radial parts, `wᵢ` their weights), and the image's
    /// azimuth reads the direction of `N` less its stated end controls' terms,
    ///
    /// ```text
    /// N − w₀R₀B₀ⁿ        = s·G,         Gⱼ = n·wⱼ₊₁Rⱼ₊₁ / (j + 1)               (leaving),
    /// N − wₙRₙBₙⁿ        = (1 − s)·G,   Gⱼ = n·wⱼRⱼ / (n − j)                    (arriving),
    /// N − w₀R₀B₀ⁿ − wₙRₙBₙⁿ = s(1 − s)·G, Gⱼ = n(n − 1)·wⱼ₊₁Rⱼ₊₁ / ((j + 1)(n − 1 − j)) (both),
    /// ```
    ///
    /// `G` a Bézier polynomial in `s` of degree `n − 1` (`n − 2` on a span
    /// that is both), from `Bᵢⁿ = s·(n/i)·Bᵢ₋₁ⁿ⁻¹`, `Bᵢⁿ = (1 − s)·(n/(n − i))·Bᵢⁿ⁻¹`
    /// and their product. A span of a net with more than one is never
    /// both, whichever ends are stated: on a net of two spans with both
    /// ends on the singular set, the first span leaves it and the second
    /// arrives, and their shared knot is the far end of each. No span
    /// where the net's knots name no domain or no break, and none on a
    /// span too low in degree to drop its ends.
    pub(super) fn of(net: &NurbsCurve3<T>, stated: SingularEnds) -> Self {
        let spans = (|| {
            let (d0, d1) = held_domain(net)?;
            let values = net.knot_values().values();
            let k1 = values
                .iter()
                .find_map(|&k| held_point(k).filter(|&k| k > d0))?;
            let kl = values
                .iter()
                .rev()
                .find_map(|&k| held_point(k).filter(|&k| k < d1))?;
            let on = |yes: bool, span: (f64, f64), dropped: Dropped| {
                yes.then(|| EndSpan::of(net, span, dropped)).flatten()
            };
            Some(if k1 >= d1 {
                let dropped = match (stated.start, stated.end) {
                    (true, true) => Dropped::Both,
                    (true, false) => Dropped::First,
                    (false, _) => Dropped::Last,
                };
                [on(stated.start || stated.end, (d0, d1), dropped), None]
            } else {
                [
                    on(stated.start, (d0, k1), Dropped::First),
                    on(stated.end, (kl, d1), Dropped::Last),
                ]
            })
        })()
        .unwrap_or([None, None]);
        Self { stated, spans }
    }
}

impl<T: Real> NetEnds<T> {
    /// The end span whose closure holds `[lo, hi]`, the first before the
    /// last (at the shared knot of a two-span net both hold it, and both
    /// read the carrier's own radial direction there); `None` off the end
    /// spans, where the azimuth reads the carrier's own radial.
    pub(super) fn holding(&self, (lo, hi): (f64, f64)) -> Option<&EndSpan<T>> {
        let [first, last] = &self.spans;
        first
            .as_ref()
            .filter(|end| hi <= end.span.1)
            .or_else(|| last.as_ref().filter(|end| lo >= end.span.0))
    }

    /// Every number through `w` ([`ProjectedImage`]'s row walk).
    pub(super) fn map<U: Real>(&self, w: impl Fn(T) -> U) -> NetEnds<U> {
        let span = |end: &EndSpan<T>| EndSpan {
            span: end.span,
            held: (w(end.held.0), w(end.held.1)),
            g: end.g.iter().map(|g| Vec2::new(w(g.x), w(g.y))).collect(),
        };
        NetEnds {
            stated: self.stated,
            spans: [
                self.spans[0].as_ref().map(span),
                self.spans[1].as_ref().map(span),
            ],
        }
    }
}

/// A held knot as the point it is: a carrier's knots are points
/// (`CarrierKnotNotAPoint`), and a knot that reads as none names no break.
fn held_point<T: SpanLocate>(k: T) -> Option<f64> {
    k.point_value()
}

/// A net's knot domain off its held knots ([`held_point`]).
fn held_domain<T: SpanLocate>(net: &NurbsCurve3<T>) -> Option<(f64, f64)> {
    let (d0, d1) = net.knot_values().domain();
    Some((held_point(d0)?, held_point(d1)?))
}

/// One end span of a net with an end on its chart's singular set
/// ([`NetEnds::of`]).
#[derive(Clone, Debug)]
pub(super) struct EndSpan<T: Real> {
    /// The span's breaks, as the net's `f64` knots.
    pub(super) span: (f64, f64),
    /// The same breaks' held values.
    pub(super) held: (T, T),
    /// `G`'s radial controls, unrotated, in the chart frame.
    pub(super) g: Vec<Vec2<T>>,
}

impl<T: SpanLocate> EndSpan<T> {
    /// The end span `(a, b)` of `net` with the end terms `dropped`
    /// ([`NetEnds::of`]).
    fn of(net: &NurbsCurve3<T>, (a, b): (f64, f64), dropped: Dropped) -> Option<Self> {
        let q = piece_controls(net, ParamRange::new(a, b)?);
        let n = q.len().checked_sub(1)?;
        let int = |k: usize| u32::try_from(k).map(T::integer);
        let radial = |i: usize| radial_of(q[i].0) * q[i].1;
        let g = match dropped {
            Dropped::Both if n >= 2 => (0..n - 1)
                .map(
                    |j| Ok(radial(j + 1) * int(n)? * int(n - 1)? / (int(j + 1)? * int(n - 1 - j)?)),
                )
                .collect::<Result<Vec<_>, core::num::TryFromIntError>>()
                .ok()?,
            Dropped::First if n >= 1 => (0..n)
                .map(|j| Ok(radial(j + 1) * int(n)? / int(j + 1)?))
                .collect::<Result<Vec<_>, core::num::TryFromIntError>>()
                .ok()?,
            Dropped::Last if n >= 1 => (0..n)
                .map(|j| Ok(radial(j) * int(n)? / int(n - j)?))
                .collect::<Result<Vec<_>, core::num::TryFromIntError>>()
                .ok()?,
            _ => return None,
        };
        let held = net.knot_values();
        Some(Self {
            span: (a, b),
            held: (held_param(held, a), held_param(held, b)),
            g,
        })
    }
}

impl<T: Real> EndSpan<T> {
    /// `s` of the net parameter `t` on the span.
    fn share(&self, t: T) -> T {
        (t - self.held.0) / (self.held.1 - self.held.0)
    }

    /// `G` at the net parameter `t`, by de Casteljau.
    pub(super) fn at(&self, t: T) -> Vec2<T> {
        let s = self.share(t);
        blossom(&self.g, &vec![s; self.g.len() - 1])
    }

    /// `G′` in the net's parameter, over the same span: a Bézier
    /// polynomial one degree down, `None` where `G` is constant.
    pub(super) fn derivative(&self) -> Option<Self> {
        let degree = T::integer(u32::try_from(self.g.len().checked_sub(1)?).ok()?);
        let scale = degree / (self.held.1 - self.held.0);
        (self.g.len() > 1).then(|| Self {
            span: self.span,
            held: self.held,
            g: self.g.windows(2).map(|w| (w[1] - w[0]) * scale).collect(),
        })
    }

    /// `G`'s Bézier controls over the net parameters `[p, q]`, a part of
    /// the span: its blossom at `(s_p^{n−1−m}, s_q^m)`, `m = 0…n − 1`, so
    /// they enclose `G` over the part.
    pub(super) fn controls_over(&self, (p, q): (T, T)) -> Vec<Vec2<T>> {
        let (sp, sq) = (self.share(p), self.share(q));
        let degree = self.g.len() - 1;
        (0..=degree)
            .map(|m| {
                let mut at = vec![sp; degree - m];
                at.extend(core::iter::repeat_n(sq, m));
                blossom(&self.g, &at)
            })
            .collect()
    }
}

/// The blossom of the Bézier polynomial with controls `c` at `at`
/// (`at.len() == c.len() − 1`): de Casteljau's steps, the `k`-th at
/// `at[k]`.
fn blossom<T: Real>(c: &[Vec2<T>], at: &[T]) -> Vec2<T> {
    let mut b = c.to_vec();
    for (k, &u) in at.iter().enumerate() {
        let r = T::one() - u;
        for i in 0..b.len() - 1 - k {
            b[i] = b[i] * r + b[i + 1] * u;
        }
    }
    b[0]
}

use super::Pcurve;

impl<T: Real> ProjectedImage<T> {
    /// The chart the inverse is written for.
    #[must_use]
    pub fn chart(&self) -> &ProjectedChart<T> {
        &self.chart
    }

    /// The carrier in the chart's frame.
    #[must_use]
    pub fn carrier(&self) -> &FramedCarrier<T> {
        &self.carrier
    }

    /// The piece breaks.
    #[must_use]
    pub fn breaks(&self) -> &KnotVector {
        &self.breaks
    }

    /// The per-piece branch centres `θ_k`, as quarter turns.
    #[must_use]
    pub fn azimuth(&self) -> &[Quarter] {
        &self.azimuth
    }

    /// The per-piece tube branch centres `φ_k` (torus only), as quarter
    /// turns.
    #[must_use]
    pub fn tube(&self) -> &[Quarter] {
        &self.tube
    }

    /// Piece `k`'s azimuth centre `θ_k`. Every curved image carries one
    /// per piece (the derivation writes them; `certify` refuses a row
    /// that does not), so a missing one is a kernel bug.
    fn theta(&self, k: usize) -> Quarter {
        self.azimuth.get(k).copied().unwrap_or_else(|| {
            unreachable!("piece {k} of {} has no azimuth centre", self.azimuth.len())
        })
    }

    /// Piece `k`'s tube centre `φ_k`, on a torus chart (as [`Self::theta`]).
    fn phi(&self, k: usize) -> Quarter {
        self.tube
            .get(k)
            .copied()
            .unwrap_or_else(|| unreachable!("piece {k} of {} has no tube centre", self.tube.len()))
    }

    /// The deck map `(u_off, v_off, v_sign)`.
    #[must_use]
    pub fn deck(&self) -> (T, T, T) {
        (self.u_off, self.v_off, self.v_sign)
    }

    /// The edge's end on the chart's pole, if the image reads one
    /// ([`PoleEnd`]).
    #[must_use]
    pub fn pole(&self) -> Option<PoleEnd<T>> {
        self.pole
    }

    /// The ends of a net the image reads on a cone's apex or a sphere's
    /// pole (module docs, "An end on the apex"); neither on any other
    /// image.
    #[must_use]
    pub fn net_singular_ends(&self) -> SingularEnds {
        self.ends.stated
    }

    /// The end spans the azimuth reads a reduced radial on.
    pub(super) fn net_ends(&self) -> &NetEnds<T> {
        &self.ends
    }

    /// The reduced radials the image's azimuth reads, each number crossed
    /// by `iv`: over a part `[a, b]` of an end span, `G`'s Bernstein rows
    /// over it, and `None` elsewhere, where it reads the carrier's own
    /// radial.
    pub(crate) fn reduced_radials(
        &self,
        iv: impl Fn(T) -> Interval,
    ) -> impl Fn((f64, f64)) -> Option<[Vec<Interval>; 2]> {
        let ends = self.ends.map(iv);
        move |(a, b)| {
            // from_f64: concrete — the part's ends are the `f64`s the volume
            // rule cuts the edge at, each a point of its parameter.
            let part = (Interval::from_f64(a), Interval::from_f64(b));
            let g = ends.holding((a, b))?.controls_over(part);
            Some([
                g.iter().map(|g| g.x).collect(),
                g.iter().map(|g| g.y).collect(),
            ])
        }
    }

    /// Whether the image is a net's that reads an end on the singular set.
    pub(super) fn has_net_end(&self) -> bool {
        self.ends.stated != SingularEnds::default()
    }

    /// The ends the image reads on its chart's singular set, as it holds
    /// them: its pole end at the parameter it stores, and its net's ends.
    /// What a stored row is re-derived from ([`EndsRead::Row`]).
    pub(super) fn ends_read(&self) -> EndsRead<T> {
        EndsRead::Row {
            pole: self.pole,
            net: self.ends.stated,
        }
    }

    pub(crate) fn pieces(&self) -> usize {
        self.breaks.control_count().saturating_sub(1)
    }

    /// The image under the affine chart map `point`/`vector`, whose
    /// linear part is `diag(1, ±1)` (every map a chart row takes: the
    /// branch translations, the sphere's twin and the plane's `v`
    /// reflection) — [`Pcurve::map_affine`]'s arm.
    pub(super) fn map_affine(
        &self,
        point: impl Fn(Point2<T>) -> Point2<T>,
        vector: impl Fn(Vec2<T>) -> Vec2<T>,
    ) -> Self {
        let p = point(Point2::new(self.u_off, self.v_off));
        Self {
            u_off: p.x,
            v_off: p.y,
            v_sign: vector(Vec2::new(T::zero(), self.v_sign)).y,
            ..self.clone()
        }
    }

    /// The image's channels at a chart-frame point on piece `k`, before
    /// the deck map: the chart's one channel table
    /// ([`geom::ChartChannels::read`], the arithmetic
    /// [`geom::ChartInverse::point`] reads), each angle named on the
    /// piece's branch ([`geom::Azimuth::about`]) — the azimuth about
    /// `θ_k`, a torus's tube angle about `φ_k`, a sphere's latitude about
    /// zero (a piece clear of the poles has `ρ > 0`) — where the point
    /// reading names it in its window at a band. The sector condition
    /// decided the branch at derivation, so the image decides nothing
    /// here and evaluates at every scalar.
    fn raw(&self, p: Vec3<T>, k: usize) -> Point2<T> {
        self.chart
            .channels()
            .read((p.x, p.y, p.z), |angle, direction| match angle {
                ChartAngle::Azimuth => direction.about(self.theta(k)),
                ChartAngle::Tube => direction.about(self.phi(k)),
                ChartAngle::Latitude => direction.about(Quarter(0)),
                ChartAngle::SheetTube => {
                    unreachable!("a spindle sheet has no projected chart (`chart_at` refuses it)")
                }
            })
            .uv
    }

    /// [`Self::raw`] with the azimuth read at `at` (the reduced radial's
    /// point, [`Self::azimuth_point`]) and every other channel at `p`.
    fn raw_at(&self, p: Vec3<T>, at: Vec3<T>, k: usize) -> Point2<T> {
        if self.pole.is_none() && !self.has_net_end() {
            return self.raw(p, k);
        }
        Point2::new(self.raw(at, k).x, self.raw(p, k).y)
    }

    fn place(&self, raw: Point2<T>) -> Point2<T> {
        Point2::new(self.u_off + raw.x, self.v_off + self.v_sign * raw.y)
    }

    fn place_box(&self, w: ChartWindow<T>) -> ChartWindow<T> {
        let (a, b) = (self.v_sign * w.v_min, self.v_sign * w.v_max);
        ChartWindow {
            u_min: self.u_off + w.u_min,
            u_max: self.u_off + w.u_max,
            v_min: self.v_off + a.min(b),
            v_max: self.v_off + a.max(b),
        }
    }
}

impl<T: Real> ProjectedImage<T> {
    /// A row walk's arm: every number through `w`, the breaks, branch
    /// centres and nappe kept.
    pub(super) fn walk<W: geom_core::lift::Walk<T>>(&self, w: &W) -> ProjectedImage<W::To> {
        let f = |x: T| w.of(x);
        let v3 = |v: Vec3<T>| Vec3::new(f(v.x), f(v.y), f(v.z));
        ProjectedImage {
            chart: match self.chart {
                ProjectedChart::Plane => ProjectedChart::Plane,
                ProjectedChart::Cylinder => ProjectedChart::Cylinder,
                ProjectedChart::Cone {
                    sin,
                    cos,
                    radius,
                    nappe,
                } => ProjectedChart::Cone {
                    sin: f(sin),
                    cos: f(cos),
                    radius: f(radius),
                    nappe,
                },
                ProjectedChart::Sphere => ProjectedChart::Sphere,
                ProjectedChart::Spheroid { unstretch } => ProjectedChart::Spheroid {
                    unstretch: f(unstretch),
                },
                ProjectedChart::Torus { major } => ProjectedChart::Torus { major: f(major) },
            },
            carrier: match &self.carrier {
                FramedCarrier::Net(n) => {
                    FramedCarrier::Net(Arc::new(geom_core::scalar_map::MapScalar::walked(&**n, w)))
                }
                FramedCarrier::Conic {
                    centre,
                    a,
                    b,
                    origin,
                    span,
                } => FramedCarrier::Conic {
                    centre: v3(*centre),
                    a: v3(*a),
                    b: v3(*b),
                    origin: f(*origin),
                    span: f(*span),
                },
                FramedCarrier::Line {
                    point,
                    dir,
                    origin,
                    span,
                } => FramedCarrier::Line {
                    point: v3(*point),
                    dir: v3(*dir),
                    origin: f(*origin),
                    span: f(*span),
                },
            },
            breaks: self.breaks.clone(),
            azimuth: self.azimuth.clone(),
            tube: self.tube.clone(),
            u_off: f(self.u_off),
            v_off: f(self.v_off),
            v_sign: f(self.v_sign),
            pole: self.pole.map(|p| PoleEnd {
                at: f(p.at),
                leaves: p.leaves,
            }),
            ends: self.ends.map(f),
        }
    }
}

/// A chart-frame box of one piece: `x′`, `y′` the radial part rotated by
/// `−θ_k` (and flipped through the cone's nappe), `z` the axial part.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameBox<T> {
    pub(crate) x: (T, T),
    pub(crate) y: (T, T),
    pub(crate) z: (T, T),
    /// `ρ`'s range where `x′`, `y′` are not the radial part's box: on an
    /// image with a pole end they box the reduced radial the azimuth
    /// reads ([`PoleEnd`]), and `ρ` is the carrier's own.
    pub(crate) rho: Option<(T, T)>,
}

/// The range of `atan2(y, x)` over a box: its corners' extremes, which
/// are exact for a box clear of the cut; a box reaching `x ≤ 0` answers
/// the whole period, through the selection rather than a branch.
fn atan2_range<T: Real>(x: (T, T), y: (T, T)) -> (T, T) {
    // atan2: chart — the chart's own closed form
    let corners = [
        y.0.atan2(x.0),
        y.0.atan2(x.1),
        y.1.atan2(x.0),
        y.1.atan2(x.1),
    ];
    let lo = corners[1..].iter().fold(corners[0], |m, &c| m.min(c));
    let hi = corners[1..].iter().fold(corners[0], |m, &c| m.max(c));
    (
        x.0.select_le_zero(T::zero() - T::pi(), lo),
        x.0.select_le_zero(T::pi(), hi),
    )
}

/// A box rotated by `−m·π/2`, exactly.
///
/// [`Quarter::rotate`]'s range form: the rotation is a swap and sign
/// flips, so each output range is one input range, or its negation with
/// its ends swapped. Written on the ranges rather than as the min and max
/// of the rotated corners, which at `Interval` (an elementwise envelope)
/// would read the same box only where each range's two ends are ordered
/// elementwise; `the_box_rotation_is_the_quarters_on_its_corners` ties
/// the two.
fn rotate_box<T: Real>(q: Quarter, x: (T, T), y: (T, T)) -> ((T, T), (T, T)) {
    let neg = |(lo, hi): (T, T)| (T::zero() - hi, T::zero() - lo);
    match q.0.rem_euclid(4) {
        0 => (x, y),
        1 => (y, neg(x)),
        2 => (neg(x), neg(y)),
        _ => (neg(y), x),
    }
}

/// `range` cut at every knot of `kv` strictly inside it: the stretches
/// each of which lies in one knot span's closure, in order — the pieces
/// [`piece_controls`] takes. `None` when a cut is not ordered (a NaN end,
/// or `range` running backwards), which a range a knot vector's breaks
/// built cannot be, so the caller refuses rather than drops a stretch.
pub(crate) fn span_stretches(kv: &KnotVector, range: ParamRange) -> Option<Vec<ParamRange>> {
    let (a, b) = (range.start(), range.end());
    // The knots strictly inside `range` are one run of the sorted list,
    // found by bisection: a part of a many-span net reads the knots it
    // crosses, not every knot (`sweep_box` boxes sixteen parts a span).
    let knots = kv.knots();
    let first = knots.partition_point(|&k| k <= a);
    let inside = &knots[first..knots.partition_point(|&k| k < b).max(first)];
    let mut breaks = vec![a];
    breaks.extend(inside.chunk_by(|x, y| x == y).map(|run| run[0]));
    breaks.push(b);
    breaks
        .windows(2)
        .map(|w| ParamRange::new(w[0], w[1]))
        .collect()
}

/// The net parameter `v` in the scalar: one of the net's breakpoints is
/// that breakpoint's held value; any other is a point the caller
/// chose (a partition or halving break, or the `f64` end of an edge's
/// certified parameter enclosure), entered as the constant it is.
fn net_param<T: SpanLocate>(net: &NurbsCurve3<T>, v: f64) -> T {
    held_param(net.knot_values(), v)
}

/// [`net_param`] over a net's held knots, whichever its dimension.
pub(super) fn held_param<T: SpanLocate>(knots: &geom_core::spline::Knots<T>, v: f64) -> T {
    match knots.value_at(v) {
        // from_f64: owed(an-edges-parameter-ends-enter-a-carrier-piece-as-constants) — an edge end:
        //   held_param (net_param over a net's held knots): a parameter that is no net breakpoint:
        //   an edge enclosure's f64 end (a computed value, laundered), or a partition or halving
        //   break (a genuine constant)
        Ok(k) => k.unwrap_or_else(|| T::from_f64(v)),
        Err(e) => {
            unreachable!("a carrier's door admits only point knots (`CarrierKnotNotAPoint`): {e}")
        }
    }
}

/// The control points and weights of a net's restriction to `piece`
/// `= [a, b]`, a sub-interval of one of its knot spans: the blossom
/// `B(a^{p−m}, b^m)`, `m = 0…p`, of each homogeneous channel
/// `(w·P, w)`, by the scalar's own restriction
/// ([`SpanLocate::restrict_window`]) over the net's held knots — at the
/// certification scalar the window's certified restriction, so the
/// controls enclose the true restriction's; every control is a
/// combination of the span's with ratios in `[0, 1]`, so the weights
/// stay positive. A piece end that is one of the net's breakpoints is
/// that breakpoint's held value, and any other end is entered as the
/// caller's `f64` parameter.
///
/// The span is the one `a` locates in. Inside one knot span's closure
/// with `a < b` that is the span holding the piece; at `a == b` on a
/// knot it is the span starting there, whose closure holds the point.
pub fn piece_controls<T: SpanLocate>(net: &NurbsCurve3<T>, piece: ParamRange) -> Vec<(Vec3<T>, T)> {
    let homogeneous = |i: usize| {
        let (c, w) = (net.control()[i], net.held_weights()[i]);
        [c.x * w, c.y * w, c.z * w, w]
    };
    net_controls_over(net.knot_values(), piece, homogeneous)
        .unwrap_or_default()
        .into_iter()
        .map(|[x, y, z, w]| (Vec3::new(x, y, z) / w, w))
        .collect()
}

/// A chart image's restriction to `range`: the control points of each
/// Bézier stretch of `image` over the knot spans `range` crosses, in
/// order, by the same restriction as [`piece_controls`]. `None` where
/// the range has no stretches ([`span_stretches`]).
pub(crate) fn image_controls_over<T: SpanLocate>(
    image: &NurbsCurve2<T>,
    range: ParamRange,
) -> Option<Vec<Point2<T>>> {
    let homogeneous = |i: usize| {
        let (c, w) = (image.control()[i], image.held_weights()[i]);
        [c.x * w, c.y * w, w]
    };
    Some(
        net_controls_over(image.knot_values(), range, homogeneous)?
            .into_iter()
            .map(|[x, y, w]| Point2::new(x / w, y / w))
            .collect(),
    )
}

/// The one body of [`piece_controls`] and [`image_controls_over`]: a
/// net's `N` homogeneous channels (`homogeneous(i)` at control `i`)
/// restricted to each stretch of `range` over one knot span
/// ([`span_stretches`]), by the scalar's own restriction over the net's
/// held knots ([`SpanLocate::restrict_window`]), the restrictions'
/// controls in order. A stretch end that is one of the net's breakpoints
/// is that breakpoint's held value, any other end the caller's `f64`
/// parameter. The net's `f64` knots are read here once, for the spans.
fn net_controls_over<T: SpanLocate, const N: usize>(
    knots: &geom_core::spline::Knots<T>,
    range: ParamRange,
    homogeneous: impl Fn(usize) -> [T; N],
) -> Option<Vec<[T; N]>> {
    Some(
        stretches_over(knots, range, homogeneous, false)?
            .into_iter()
            .flat_map(|stretch| stretch.controls)
            .collect(),
    )
}

/// One Bézier stretch of a net ([`net_stretches_over`]).
pub(super) struct Stretch<T, const N: usize> {
    /// Its homogeneous controls.
    pub(super) controls: Vec<[T; N]>,
    /// Its two ends.
    pub(super) ends: (T, T),
    /// The homogeneous controls of the whole knot span it lies in. `None`
    /// where the stretch is that span, whose controls are its own, and `None`
    /// too where they were not asked for ([`stretches_over`]): a stretch says
    /// it is a part by its `ends` being other than its `span`'s, and a rate is
    /// only taken of stretches that were.
    pub(super) whole: Option<Vec<[T; N]>>,
    /// That span's two ends.
    pub(super) span: (T, T),
}

/// [`net_controls_over`] stretch by stretch: each Bézier stretch's
/// homogeneous controls with its two ends in the scalar (a breakpoint's
/// held value, any other end the caller's `f64` parameter), and its knot
/// span's, which a reader of the stretch's derivative differences
/// ([`super::rate`]'s net arm).
pub(super) fn net_stretches_over<T: SpanLocate, const N: usize>(
    knots: &geom_core::spline::Knots<T>,
    range: ParamRange,
    homogeneous: impl Fn(usize) -> [T; N],
) -> Option<Vec<Stretch<T, N>>> {
    stretches_over(knots, range, homogeneous, true)
}

/// [`net_stretches_over`], each stretch's whole span read only where `rates`
/// asks: a reader of the controls alone pays for one restriction.
fn stretches_over<T: SpanLocate, const N: usize>(
    knots: &geom_core::spline::Knots<T>,
    range: ParamRange,
    homogeneous: impl Fn(usize) -> [T; N],
    rates: bool,
) -> Option<Vec<Stretch<T, N>>> {
    let kv = knots.structure_f64_interim();
    let held = knots.values();
    let mut out = Vec::new();
    for stretch in span_stretches(kv, range)? {
        let ends = (stretch.start(), stretch.end());
        let (span, _) = kv.span_range(stretch);
        let held_ends = (held_param(knots, ends.0), held_param(knots, ends.1));
        let window: Vec<[T; N]> = span.window().map(&homogeneous).collect();
        let lines: [Vec<T>; N] = core::array::from_fn(|k| window.iter().map(|c| c[k]).collect());
        let controls_over = |ends: (f64, f64), held_ends: (T, T)| -> Vec<[T; N]> {
            let channels: [Vec<T>; N] = T::restrict_windows(
                lines.each_ref().map(Vec::as_slice),
                span,
                held,
                ends,
                held_ends,
            );
            (0..channels[0].len())
                .map(|j| core::array::from_fn(|k| channels[k][j]))
                .collect()
        };
        let of = (kv.knots()[span.index()], kv.knots()[span.index() + 1]);
        let held_of = (held_param(knots, of.0), held_param(knots, of.1));
        out.push(Stretch {
            controls: controls_over(ends, held_ends),
            ends: held_ends,
            whole: (rates && ends != of).then(|| controls_over(of, held_of)),
            span: held_of,
        });
    }
    Some(out)
}

impl<T: SpanLocate> ProjectedImage<T> {
    /// [`Pcurve::eval`]'s arm.
    pub(super) fn eval(&self, t: T) -> Point2<T> {
        let p = self.carrier.eval(t);
        let at = self.azimuth_point(p, t);
        let s = self.carrier.piece_param(t);
        // A poison parameter locates no piece: the point is poison in
        // every channel `s` carries.
        let Some(set) = s.locate_spans(&self.breaks) else {
            return Point2::<T>::origin().map(|_| poison_from(s));
        };
        let mut acc = self.raw_at(p, at, set.first.index() - 1);
        for span in set.first.index() + 1..=set.last.index() {
            let raw = self.raw_at(p, at, span - 1);
            acc = Point2::new(acc.x.enclosure_hull(raw.x), acc.y.enclosure_hull(raw.y));
        }
        self.place(acc)
    }

    /// The chart-frame point the azimuth is read at, for the carrier's
    /// point `p` at `t`: `p` itself, or on an image with a pole end the
    /// reduced radial `g(t)` beside `p`'s axial part ([`PoleEnd`]).
    fn azimuth_point(&self, p: Vec3<T>, t: T) -> Vec3<T> {
        match (&self.pole, &self.carrier) {
            (Some(pole), FramedCarrier::Conic { a, b, .. }) => {
                let g = pole.reduced(radial_of(*a), radial_of(*b), t);
                Vec3::new(g.x, g.y, p.z)
            }
            (None, FramedCarrier::Net(_)) => match self.end_span_holding(t) {
                Some(end) => {
                    let g = end.at(t);
                    Vec3::new(g.x, g.y, p.z)
                }
                None => p,
            },
            _ => p,
        }
    }

    /// The end span ([`NetEnds::holding`]) whose closure holds every value
    /// `t` stands for, on an image that reads that end on the singular set;
    /// `None` elsewhere, where the azimuth reads the carrier's own radial.
    fn end_span_holding(&self, t: T) -> Option<&EndSpan<T>> {
        if !self.has_net_end() {
            return None;
        }
        self.ends
            .holding(t.structure_ends().map(geom_core::Ends::pair)?)
    }

    /// The pieces `[t0, t1]` overlaps, `lo ≤ hi`, or `None` when an
    /// end is poison and so locates no piece.
    pub(crate) fn overlapped(&self, t0: T, t1: T) -> Option<(usize, usize)> {
        let a = self.carrier.piece_param(t0).locate_spans(&self.breaks)?;
        let b = self.carrier.piece_param(t1).locate_spans(&self.breaks)?;
        let lo = a.first.index().min(b.first.index()) - 1;
        let hi = a.last.index().max(b.last.index()) - 1;
        Some((lo, hi))
    }

    /// Piece `k`'s chart-frame box, its end pieces stretched to `t0`
    /// and `t1` (a conic's or a line's), so the box covers what `[t0, t1]` reads of
    /// the piece.
    pub(crate) fn frame_box(&self, k: usize, t0: T, t1: T) -> FrameBox<T> {
        let knots = self.breaks.knots();
        // The breaks are a knot vector's, so a piece's ends are ordered
        // numbers; a pair that is not names no piece, and its box is
        // poison.
        let Some(piece) = ParamRange::new(knots[k + 1], knots[k + 2]) else {
            let poison = poison_from(t0 + t1);
            return FrameBox {
                x: (poison, poison),
                y: (poison, poison),
                z: (poison, poison),
                rho: None,
            };
        };
        self.frame_box_on(k, piece, t0, t1)
    }

    /// The chart-frame box of `[s0, s1]`, a sub-interval of piece `k`
    /// on the piece parameter, read on that piece's branch. A conic's or
    /// a line's sub-interval at the partition's first or last break is stretched
    /// to `t0` or `t1`, as [`Self::frame_box`] stretches an end piece.
    fn frame_box_on(&self, k: usize, part: ParamRange, t0: T, t1: T) -> FrameBox<T> {
        let (s0, s1) = (part.start(), part.end());
        let theta = self.theta(k);
        let sigma = self.chart.sigma();
        let knots = self.breaks.knots();
        match &self.carrier {
            FramedCarrier::Net(net) => {
                // A part may cross the net's knots (a plane chart's one
                // piece is the whole net): each span it crosses is
                // restricted on its own, never extended past its knots.
                let Some(stretches) = span_stretches(net.knots_f64_interim(), part) else {
                    let poison = poison_from(t0 + t1);
                    return FrameBox {
                        x: (poison, poison),
                        y: (poison, poison),
                        z: (poison, poison),
                        rho: None,
                    };
                };
                // The hull here is of the frame's three coordinates,
                // before the chart's rotation and its window
                // ([`Self::window`]): not the chart box's point fold
                // (`pcurve_cache`'s `point_hull`), which boxes a chart
                // image's controls already in chart coordinates.
                // On an image with an apex end, a stretch of an end span
                // reads its azimuth off `G` there ([`NetEnds::holding`]),
                // and every other stretch off the carrier's own radial; its
                // points' `ρ` and `z` stay the carrier's.
                let apex = self.has_net_end();
                let mut radial: Vec<Vec2<T>> = Vec::new();
                let mut controls: Vec<(Vec3<T>, T)> = Vec::new();
                for stretch in stretches {
                    let own = piece_controls(net, stretch);
                    if apex {
                        match self.ends.holding((stretch.start(), stretch.end())) {
                            Some(end) => radial.extend(end.controls_over((
                                net_param(net, stretch.start()),
                                net_param(net, stretch.end()),
                            ))),
                            None => radial.extend(own.iter().map(|(c, _)| radial_of(*c))),
                        }
                    }
                    controls.extend(own);
                }
                let first = controls[0].0;
                let mut x = (first.x, first.x);
                let mut y = (first.y, first.y);
                let mut z = (first.z, first.z);
                for (c, _) in &controls[1..] {
                    x = (x.0.min(c.x), x.1.max(c.x));
                    y = (y.0.min(c.y), y.1.max(c.y));
                    z = (z.0.min(c.z), z.1.max(c.z));
                }
                let rho = apex.then(|| Self::rho_range(&FrameBox { x, y, z, rho: None }));
                if apex {
                    let g0 = radial[0];
                    (x, y) = radial[1..]
                        .iter()
                        .fold(((g0.x, g0.x), (g0.y, g0.y)), |(x, y), g| {
                            ((x.0.min(g.x), x.1.max(g.x)), (y.0.min(g.y), y.1.max(g.y)))
                        });
                }
                let (x, y) = if matches!(self.chart, ProjectedChart::Plane) {
                    (x, y)
                } else {
                    rotate_box(theta, scale(x, sigma), scale(y, sigma))
                };
                FrameBox { x, y, z, rho }
            }
            FramedCarrier::Conic { .. } | FramedCarrier::Line { .. } => {
                let zero = Vec3::zero();
                let (centre, a, b, l, origin, span) = match &self.carrier {
                    FramedCarrier::Conic {
                        centre,
                        a,
                        b,
                        origin,
                        span,
                    } => (centre, a, b, &zero, origin, span),
                    FramedCarrier::Line {
                        point,
                        dir,
                        origin,
                        span,
                    } => (point, &zero, &zero, dir, origin, span),
                    FramedCarrier::Net(_) => unreachable!("matched above"),
                };
                // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
                //   place: a circle image's partition break on its unit piece parameter, a point
                //   the partition chose
                let mut ta = *origin + *span * T::from_f64(s0);
                // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
                //   place: a circle image's partition break on its unit piece parameter, a point
                //   the partition chose
                let mut tb = *origin + *span * T::from_f64(s1);
                if s0 <= knots[0] {
                    ta = ta.min(t0);
                }
                if s1 >= knots[knots.len() - 1] {
                    tb = tb.max(t1);
                }
                self.conic_box(k, centre, a, b, l, ta, tb)
            }
        }
    }

    /// The chart-frame box of a conic's or a line's carrier over
    /// `[ta, tb]` on piece `k`'s branch, `centre + a·cos t + b·sin t +
    /// l·t` in the frame ([`Self::frame_box_on`]'s arm).
    #[allow(clippy::too_many_arguments)]
    fn conic_box(
        &self,
        k: usize,
        centre: &Vec3<T>,
        a: &Vec3<T>,
        b: &Vec3<T>,
        l: &Vec3<T>,
        ta: T,
        tb: T,
    ) -> FrameBox<T> {
        let theta = self.theta(k);
        let sigma = self.chart.sigma();
        let rot2 = |v: Vec2<T>| {
            let (x, y) = theta.rotate(v.x * sigma, v.y * sigma);
            Vec2::new(x, y)
        };
        let rot = |v: Vec3<T>| rot2(radial_of(v));
        let radial = harmonic_span_box(
            Point2::origin() + rot(*centre),
            rot(*a),
            rot(*b),
            rot(*l),
            ta,
            tb,
        );
        let axial = harmonic_span_box(
            Point2::new(centre.z, T::zero()),
            Vec2::new(a.z, T::zero()),
            Vec2::new(b.z, T::zero()),
            Vec2::new(l.z, T::zero()),
            ta,
            tb,
        );
        let radial_box = FrameBox {
            x: (radial.u_min, radial.u_max),
            y: (radial.v_min, radial.v_max),
            z: (axial.u_min, axial.u_max),
            rho: None,
        };
        match (&self.pole, &self.carrier) {
            // The azimuth reads the reduced radial, a harmonic in
            // `t/2` with no constant ([`PoleEnd`]); `ρ` and `z` stay
            // the carrier's.
            (Some(pole), FramedCarrier::Conic { .. }) => {
                let (big_a, big_b) = pole.half_angle_pair(radial_of(*a), radial_of(*b));
                let half = T::from_f64(0.5);
                let reduced = harmonic_span_box(
                    Point2::origin(),
                    rot2(big_a),
                    rot2(big_b),
                    Vec2::zero(),
                    ta * half,
                    tb * half,
                );
                FrameBox {
                    x: (reduced.u_min, reduced.u_max),
                    y: (reduced.v_min, reduced.v_max),
                    z: radial_box.z,
                    rho: Some(Self::rho_range(&radial_box)),
                }
            }
            _ => radial_box,
        }
    }

    /// `ρ`'s range over a box: its nearest point's distance from the
    /// axis below, its farthest corner's above.
    pub(crate) fn rho_range(b: &FrameBox<T>) -> (T, T) {
        if let Some(rho) = b.rho {
            return rho;
        }
        let sq = |(lo, hi): (T, T)| lo.powi(2).max(hi.powi(2));
        let gap = |(lo, hi): (T, T)| lo.max(T::zero() - hi).max(T::zero());
        let (gx, gy) = (gap(b.x), gap(b.y));
        ((gx.powi(2) + gy.powi(2)).sqrt(), (sq(b.x) + sq(b.y)).sqrt())
    }

    /// How the image decides its sectors and its parts' levers and floors
    /// positive ([`Positivity`]): by their sign alone on an image with an
    /// apex end, in metres against the band on every other.
    pub(crate) fn positivity(&self) -> Positivity {
        if self.has_net_end() {
            Positivity::Sign
        } else {
            Positivity::Metres
        }
    }

    /// The tube channel's rotated box `(ρ − R, z)` by `−φ_k`.
    pub(crate) fn tube_box(&self, k: usize, b: &FrameBox<T>, major: T) -> ((T, T), (T, T)) {
        let rho = Self::rho_range(b);
        rotate_box(self.phi(k), (rho.0 - major, rho.1 - major), b.z)
    }

    /// The channel ranges over one box of piece `k`, before the deck
    /// map.
    fn window(&self, k: usize, b: &FrameBox<T>) -> ChartWindow<T> {
        let theta = self.theta(k).angle::<T>();
        let (u, v) = match self.chart {
            ProjectedChart::Plane => (b.x, b.y),
            ref chart => {
                let u = atan2_range(b.x, b.y);
                let u = (theta + u.0, theta + u.1);
                let rho = Self::rho_range(b);
                let v = match *chart {
                    ProjectedChart::Plane => unreachable!("answered above"),
                    ProjectedChart::Cylinder => b.z,
                    ProjectedChart::Cone {
                        radius, sin, cos, ..
                    } => {
                        let (least, most) = scale(rho, self.chart.sigma());
                        add(scale(b.z, cos), scale((least - radius, most - radius), sin))
                    }
                    ProjectedChart::Sphere | ProjectedChart::Spheroid { .. } => {
                        let z = chart.latitude_heights(b.z);
                        // atan2: chart — the chart's own closed form
                        let c = [
                            z.0.atan2(rho.0),
                            z.0.atan2(rho.1),
                            z.1.atan2(rho.0),
                            z.1.atan2(rho.1),
                        ];
                        (
                            c[1..].iter().fold(c[0], |m, &x| m.min(x)),
                            c[1..].iter().fold(c[0], |m, &x| m.max(x)),
                        )
                    }
                    ProjectedChart::Torus { major } => {
                        let phi = self.phi(k).angle::<T>();
                        let (tx, ty) = self.tube_box(k, b, major);
                        let r = atan2_range(tx, ty);
                        (phi + r.0, phi + r.1)
                    }
                };
                (u, v)
            }
        };
        ChartWindow {
            u_min: u.0,
            u_max: u.1,
            v_min: v.0,
            v_max: v.1,
        }
    }

    /// The hull of `first` and `rest`, placed by the deck map.
    fn placed_hull(
        &self,
        first: ChartWindow<T>,
        rest: impl Iterator<Item = ChartWindow<T>>,
    ) -> ChartWindow<T> {
        self.place_box(rest.fold(first, Self::hull_of))
    }

    /// The hull of two windows.
    fn hull_of(o: ChartWindow<T>, w: ChartWindow<T>) -> ChartWindow<T> {
        ChartWindow {
            u_min: o.u_min.min(w.u_min),
            u_max: o.u_max.max(w.u_max),
            v_min: o.v_min.min(w.v_min),
            v_max: o.v_max.max(w.v_max),
        }
    }

    /// The window a poison read answers: [`poison_from`] of `seed` in
    /// every bound.
    fn poison_window(seed: T) -> ChartWindow<T> {
        let poison = poison_from(seed);
        ChartWindow {
            u_min: poison,
            u_max: poison,
            v_min: poison,
            v_max: poison,
        }
    }

    /// [`Pcurve::chart_box`]'s arm: per overlapped piece, the channel
    /// ranges over that piece clipped to `[t0, t1]`
    /// ([`Self::frame_box_clipped`]), hulled. Restriction-monotone and
    /// restriction-tight: a sub-span overlaps a subset of the pieces, and
    /// each is boxed over only what the sub-span reads of it, so the box
    /// shrinks with the span (the ring reader halves a span to clear a
    /// point, `topo`'s `pcurves_rings`). A poison end locates no piece,
    /// and the box is poison.
    pub(super) fn chart_box(&self, t0: T, t1: T) -> ChartWindow<T> {
        let Some((lo, hi)) = self.overlapped(t0, t1) else {
            return Self::poison_window(t0 + t1);
        };
        let piece = |k| self.window(k, &self.frame_box_clipped(k, t0, t1));
        self.placed_hull(piece(lo), (lo + 1..=hi).map(piece))
    }

    /// Piece `k`'s chart-frame box over what `[t0, t1]` reads of it: the
    /// piece clipped to the span, so a sub-span inside one piece is
    /// boxed over itself and the box shrinks with it (a reader halving
    /// a span to clear a point needs that). An end piece is stretched
    /// to `t0` or `t1` past the partition's end, as [`Self::frame_box`]
    /// stretches it. A conic's or a line's piece is clipped in the
    /// carrier's own parameter; a net's in its knots' numbers, at `t0`'s
    /// lower and `t1`'s upper bracket, so the part holds every parameter
    /// either end may be.
    pub(crate) fn frame_box_clipped(&self, k: usize, t0: T, t1: T) -> FrameBox<T> {
        let knots = self.breaks.knots();
        let (k_lo, k_hi) = (knots[k + 1], knots[k + 2]);
        let first = k_lo <= knots[0];
        let last = k_hi >= knots[knots.len() - 1];
        match &self.carrier {
            FramedCarrier::Net(_) => {
                let (Some((a, _)), Some((_, b))) = (
                    t0.structure_ends().map(geom_core::Ends::pair),
                    t1.structure_ends().map(geom_core::Ends::pair),
                ) else {
                    return self.frame_box(k, t0, t1);
                };
                match ParamRange::new(k_lo.max(a), k_hi.min(b)) {
                    Some(part) => self.frame_box_on(k, part, t0, t1),
                    None => self.frame_box(k, t0, t1),
                }
            }
            FramedCarrier::Conic {
                centre,
                a,
                b,
                origin,
                span,
            } => {
                let (ta, tb) = self.clip(*origin, *span, (k_lo, k_hi), (first, last), (t0, t1));
                self.conic_box(k, centre, a, b, &Vec3::zero(), ta, tb)
            }
            FramedCarrier::Line {
                point,
                dir,
                origin,
                span,
            } => {
                let (ta, tb) = self.clip(*origin, *span, (k_lo, k_hi), (first, last), (t0, t1));
                let zero = Vec3::zero();
                self.conic_box(k, point, &zero, &zero, dir, ta, tb)
            }
        }
    }

    /// The carrier parameters `[ta, tb]` of piece `[k_lo, k_hi]` (piece
    /// parameters) that `[t0, t1]` reads: each end the later (earlier)
    /// of the piece's and the span's, and the span's own past the
    /// partition's first (last) break.
    fn clip(
        &self,
        origin: T,
        span: T,
        (k_lo, k_hi): (f64, f64),
        (first, last): (bool, bool),
        (t0, t1): (T, T),
    ) -> (T, T) {
        let ta = if first {
            t0
        } else {
            // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
            //   place: a projected image's piece break on its unit piece parameter, the clip of a
            //   span to its piece, a point the partition chose
            (origin + span * T::from_f64(k_lo)).max(t0)
        };
        let tb = if last {
            t1
        } else {
            // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
            //   place: a projected image's piece break on its unit piece parameter, the clip of a
            //   span to its piece, a point the partition chose
            (origin + span * T::from_f64(k_hi)).min(t1)
        };
        (ta, tb)
    }

    /// The channel ranges over `[t0, t1]` read on a cover finer than the
    /// pieces: each piece cut into parts ([`Self::sweep_cuts`]), and the
    /// parts `[t0, t1]` overlaps boxed on their piece's branch. The
    /// period gate's reading (check 2): a piece's box is as wide as its
    /// sector allows, so the hull of piece boxes over-reads a long sweep
    /// by up to a sector at each end, while a short part's box is tight
    /// to the part's own sweep.
    ///
    /// The two end pieces are read in parts, and of the pieces between
    /// them those that [`Self::hull_past`] asks for, by their own boxes.
    /// The answer is a hull of some of the parts' boxes, never wider than
    /// the hull of all of them, and holds every piece.
    ///
    /// **It is a bound in its values alone.** A derivative channel is the
    /// tangent of the parts that were read: a piece that ties the hull is
    /// not, and its tangent is not hulled in. The period gate decides on
    /// the values.
    pub(super) fn sweep_box(&self, t0: T, t1: T) -> ChartWindow<T> {
        let knots = self.breaks.knots();
        let pieces = self.pieces();
        let fine = breaks_vector(&self.sweep_cuts());
        let (Some(lo), Some(hi)) = (
            self.carrier.piece_param(t0).locate_spans(&fine),
            self.carrier.piece_param(t1).locate_spans(&fine),
        ) else {
            return Self::poison_window(t0 + t1);
        };
        let first = lo.first.index().min(hi.first.index()) - 1;
        let last = lo.last.index().max(hi.last.index()) - 1;
        // The cuts without the clamped vector's first repeat: part `j` is
        // `[cuts[j], cuts[j + 1]]`.
        let cuts = &fine.knots()[1..];
        let part = |k: usize, j: usize| {
            // The cuts are a knot vector's, so a part's ends are ordered
            // numbers; a pair that is not names no part, and reads as
            // poison.
            ParamRange::new(cuts[j], cuts[j + 1]).map_or_else(
                || Self::poison_window(t0 + t1),
                |part| self.window(k, &self.frame_box_on(k, part, t0, t1)),
            )
        };
        // The piece holding a part is the one its start locates in: the
        // start is inside it and the part does not cross a break.
        let piece_of = |j: usize| knots[1..=pieces].partition_point(|&b| b <= cuts[j]) - 1;
        // `hull` and piece `k`'s parts, `first` being in every hull.
        let with_parts = |hull: ChartWindow<T>, k: usize| {
            let starts_before = |b: f64| cuts.partition_point(|&c| c < b);
            let (from, to) = (starts_before(knots[k + 1]), starts_before(knots[k + 2]));
            (from.max(first + 1)..to.min(last + 1))
                .map(|j| part(k, j))
                .fold(hull, Self::hull_of)
        };
        let (start, end) = (piece_of(first), piece_of(last));
        let mut hull = with_parts(part(start, first), start);
        if end > start {
            hull = with_parts(hull, end);
        }
        let between = (start + 1..end)
            .map(|k| (k, self.window(k, &self.frame_box_clipped(k, t0, t1))))
            .collect();
        self.place_box(Self::hull_past(hull, between, with_parts))
    }

    /// The parameters [`Self::sweep_box`] cuts the partition at: every
    /// piece into [`SWEEP_CUTS`] equal parts, and the partition's two end
    /// parts graded geometrically ([`SWEEP_GRADE`]), short enough that
    /// their boxes read the sweep's ends tightly.
    fn sweep_cuts(&self) -> Vec<f64> {
        let knots = self.breaks.knots();
        let pieces = self.pieces();
        let mut cuts = Vec::with_capacity(pieces * SWEEP_CUTS + 2 * usize::from(SWEEP_GRADE) + 1);
        cuts.push(knots[1]);
        for k in 0..pieces {
            let (a, b) = (knots[k + 1], knots[k + 2]);
            #[allow(clippy::cast_precision_loss)]
            let step = (b - a) / SWEEP_CUTS as f64;
            let halved = |j: u8| step * 0.5f64.powi(i32::from(j));
            if k == 0 {
                cuts.extend((1..=SWEEP_GRADE).rev().map(|j| a + halved(j)));
            }
            #[allow(clippy::cast_precision_loss)]
            cuts.extend((1..SWEEP_CUTS).map(|c| a + step * c as f64));
            if k + 1 == pieces {
                cuts.extend((1..=SWEEP_GRADE).map(|j| b - halved(j)));
            }
            cuts.push(b);
        }
        cuts.dedup();
        cuts
    }

    /// **`hull` grown to hold every piece of `coarse`, reading few of them
    /// finely.** Each comes with its own box, which holds all that
    /// `with_parts` would add for it. A piece whose box does not certify on
    /// some side is read. Then, side by side, the furthest-reaching piece
    /// left is read while its box may reach past the hull: at its most,
    /// past the least that the hull certainly reaches.
    fn hull_past(
        mut hull: ChartWindow<T>,
        coarse: Vec<(usize, ChartWindow<T>)>,
        with_parts: impl Fn(ChartWindow<T>, usize) -> ChartWindow<T>,
    ) -> ChartWindow<T> {
        let mut left = Vec::with_capacity(coarse.len());
        for (k, own) in coarse {
            let reach = Side::ALL.map(|side| side.reach(&own));
            if reach.iter().all(Option::is_some) {
                left.push((k, own));
            } else {
                hull = with_parts(hull, k);
            }
        }
        for side in Side::ALL {
            let most = |(_, own): &(usize, ChartWindow<T>)| side.reach(own).map(|(_, most)| most);
            while let Some((at, most)) = left
                .iter()
                .enumerate()
                .filter_map(|(at, piece)| Some((at, most(piece)?)))
                .max_by(|a, b| a.1.total_cmp(&b.1))
            {
                // A side the hull has lost to poison stays lost.
                if side.reach(&hull).is_none_or(|(least, _)| most <= least) {
                    break;
                }
                hull = with_parts(hull, left.swap_remove(at).0);
            }
        }
        hull
    }
}

impl<T: SpanLocate> ProjectedImage<T> {
    /// [`Pcurve::rate_box`]'s arm (`rate`'s module docs): per overlapped
    /// piece, the chart's channel gradients applied to the carrier's
    /// rate, both read over what `[t0, t1]` reads of the piece in the
    /// piece's frame (the frame box [`Self::chart_box`] reads, and its
    /// twin for the rate), hulled and placed by the deck map's linear
    /// part. With `ρ = √(x² + y²)`, `ρ′ = (x·x′ + y·y′)/ρ`:
    ///
    /// | chart | `u′` | `v′` |
    /// |---|---|---|
    /// | plane | `x′` | `y′` |
    /// | cylinder | `(x·y′ − y·x′)/ρ²` | `z′` |
    /// | cone | the same | `z′·cos α + σ·ρ′·sin α` |
    /// | sphere | the same | `(ρ·z′ − z·ρ′)/(ρ² + z²)` |
    /// | torus | the same | `(m·z′ − z·ρ′)/(m² + z²)`, `m = ρ − R` |
    ///
    /// Each angle's rate is its gradient's, whatever branch the piece
    /// names it on. A divisor (`ρ`, `|p|`, the tube's `√(m² + z²)`) that
    /// does not decide positive over the piece refuses
    /// ([`NoSpeedBound::ThroughSingularSet`]), as does an image with a
    /// pole end or an apex end, whose azimuth is a reduced radial's. A net's image
    /// asked past the net's knot domain refuses
    /// ([`NoSpeedBound::OutsideDomain`]), as a general image's does:
    /// there the image is the end span's polynomial extended, and each
    /// piece's box reads only what of `[t0, t1]` lies on its own knots.
    /// A net read at a point is read from `side`, or from both sides with
    /// none (`rate::point_rate`); a span with an end exactly on an
    /// interior break can read the neighbouring piece at that one point,
    /// from both sides where no side is given (a span is always read with
    /// none).
    pub(super) fn rate_box(
        &self,
        t0: T,
        t1: T,
        side: Option<geom::ParamSide>,
    ) -> Result<ChartWindow<T>, NoSpeedBound> {
        use super::rate::{div_pos, mul, positive, sqr, sub, window};
        if self.pole.is_some() || self.has_net_end() {
            return Err(NoSpeedBound::ThroughSingularSet);
        }
        // The asked span against the domain, before any piece clips it
        // to its own knots (`frame_rate_clipped`, `frame_box_clipped`).
        if let FramedCarrier::Net(net) = &self.carrier {
            let (Some((a, _)), Some((_, b))) = (
                t0.structure_ends().map(geom_core::Ends::pair),
                t1.structure_ends().map(geom_core::Ends::pair),
            ) else {
                return Err(NoSpeedBound::NotASpan);
            };
            let (d0, d1) = net.domain();
            if !(a >= d0 && b <= d1) {
                return Err(NoSpeedBound::OutsideDomain);
            }
        }
        let (lo, hi) = self.overlapped(t0, t1).ok_or(NoSpeedBound::NotASpan)?;
        let mut acc: Option<ChartWindow<T>> = None;
        for k in lo..=hi {
            let b = self.frame_box_clipped(k, t0, t1);
            let d = self.frame_rate_clipped(k, t0, t1, side)?;
            let (u, v) = match self.chart {
                ProjectedChart::Plane => (d.x, d.y),
                ref chart => {
                    let rho = Self::rho_range(&b);
                    if !positive(rho.0) {
                        return Err(NoSpeedBound::ThroughSingularSet);
                    }
                    let rho_sq = sqr(rho);
                    let u = div_pos(sub(mul(b.x, d.y), mul(b.y, d.x)), rho_sq);
                    let rho_rate = div_pos(add(mul(b.x, d.x), mul(b.y, d.y)), rho);
                    let v = match *chart {
                        ProjectedChart::Plane => unreachable!("answered above"),
                        ProjectedChart::Cylinder => d.z,
                        ProjectedChart::Cone { sin, cos, .. } => {
                            add(scale(d.z, cos), scale(rho_rate, self.chart.sigma() * sin))
                        }
                        ProjectedChart::Sphere | ProjectedChart::Spheroid { .. } => {
                            let (z, dz) =
                                (chart.latitude_heights(b.z), chart.latitude_heights(d.z));
                            let n = add(rho_sq, sqr(z));
                            if !positive(n.0) {
                                return Err(NoSpeedBound::ThroughSingularSet);
                            }
                            div_pos(sub(mul(rho, dz), mul(z, rho_rate)), n)
                        }
                        ProjectedChart::Torus { major } => {
                            let m = (rho.0 - major, rho.1 - major);
                            let n = add(sqr(m), sqr(b.z));
                            if !positive(n.0) {
                                return Err(NoSpeedBound::ThroughSingularSet);
                            }
                            div_pos(sub(mul(m, d.z), mul(b.z, rho_rate)), n)
                        }
                    };
                    (u, v)
                }
            };
            let w = window(u, scale(v, self.v_sign));
            acc = Some(acc.map_or(w, |o| o.hull(w)));
        }
        acc.ok_or(NoSpeedBound::NotASpan)
    }

    /// Piece `k`'s chart-frame RATE box over what `[t0, t1]` reads of
    /// it, in the frame [`Self::frame_box_clipped`] reads the point in:
    /// a conic's `−a·sin t + b·cos t` and a line's direction rotated as
    /// [`Self::conic_box`] rotates the point, a net's stretches' quotient
    /// rate (`rate::net_rate`), or at a point its derivative from `side`
    /// or both (`rate::point_rate`), rotated as the net's box is. A
    /// point is a part whose two ends are one number; a part one ulp
    /// wide is a stretch, as wide as `net_rate`'s quotient makes it.
    fn frame_rate_clipped(
        &self,
        k: usize,
        t0: T,
        t1: T,
        side: Option<geom::ParamSide>,
    ) -> Result<FrameBox<T>, NoSpeedBound> {
        let knots = self.breaks.knots();
        let (k_lo, k_hi) = (knots[k + 1], knots[k + 2]);
        let first = k_lo <= knots[0];
        let last = k_hi >= knots[knots.len() - 1];
        let theta = self.theta(k);
        let sigma = self.chart.sigma();
        match &self.carrier {
            FramedCarrier::Net(net) => {
                let whole = ParamRange::new(k_lo, k_hi).ok_or(NoSpeedBound::NotASpan)?;
                let part = match (
                    t0.structure_ends().map(geom_core::Ends::pair),
                    t1.structure_ends().map(geom_core::Ends::pair),
                ) {
                    (Some((a, _)), Some((_, b))) => {
                        ParamRange::new(k_lo.max(a), k_hi.min(b)).unwrap_or(whole)
                    }
                    _ => whole,
                };
                // `part` lies in the piece, and a net image's pieces cut
                // its knot domain, so no domain test is owed here: the
                // asked span's is `rate_box`'s, before any piece clips it.
                let [x, y, z] = if part.start() == part.end() {
                    super::rate::point_rate(net.knot_values(), part.start(), side, |t, side| {
                        let d = net.ders1_from(t, side).1;
                        [d.x, d.y, d.z]
                    })
                } else {
                    let homogeneous = |i: usize| {
                        let (c, w) = (net.control()[i], net.held_weights()[i]);
                        [c.x * w, c.y * w, c.z * w, w]
                    };
                    let stretches = net_stretches_over(net.knot_values(), part, homogeneous)
                        .ok_or(NoSpeedBound::NotASpan)?;
                    let mut acc: Option<[(T, T); 3]> = None;
                    for stretch in stretches {
                        let r = super::rate::net_rate(&stretch)?;
                        let r = [r[0], r[1], r[2]];
                        acc = Some(acc.map_or(r, |o| {
                            core::array::from_fn(|i| (o[i].0.min(r[i].0), o[i].1.max(r[i].1)))
                        }));
                    }
                    acc.ok_or(NoSpeedBound::NotASpan)?
                };
                let (x, y) = if matches!(self.chart, ProjectedChart::Plane) {
                    (x, y)
                } else {
                    rotate_box(theta, scale(x, sigma), scale(y, sigma))
                };
                Ok(FrameBox { x, y, z, rho: None })
            }
            FramedCarrier::Conic {
                a, b, origin, span, ..
            } => {
                let (ta, tb) = self.clip(*origin, *span, (k_lo, k_hi), (first, last), (t0, t1));
                let rot = |v: Vec3<T>| {
                    let (x, y) = theta.rotate(v.x * sigma, v.y * sigma);
                    Vec2::new(x, y)
                };
                let zero = T::zero();
                let neg_a = Vec3::new(zero - a.x, zero - a.y, zero - a.z);
                let radial =
                    harmonic_span_box(Point2::origin(), rot(*b), rot(neg_a), Vec2::zero(), ta, tb);
                let axial = harmonic_span_box(
                    Point2::origin(),
                    Vec2::new(b.z, zero),
                    Vec2::new(neg_a.z, zero),
                    Vec2::zero(),
                    ta,
                    tb,
                );
                Ok(FrameBox {
                    x: (radial.u_min, radial.u_max),
                    y: (radial.v_min, radial.v_max),
                    z: (axial.u_min, axial.u_max),
                    rho: None,
                })
            }
            FramedCarrier::Line { dir, .. } => {
                let (x, y) = theta.rotate(dir.x * sigma, dir.y * sigma);
                Ok(FrameBox {
                    x: (x, x),
                    y: (y, y),
                    z: (dir.z, dir.z),
                    rho: None,
                })
            }
        }
    }
}

/// How many equal parts check 4 cuts each knot span of a net into, in
/// the composite's ring, when composing the chart's implicit form along
/// it (`pcurve_cache::projected_hull_lane`) for an envelope its first
/// reading, in the parts each span's turn needs
/// (`pcurve_cache::Parts::ByTurn`, at most as many), did not pass: the
/// incidence is read per part, and every refusal of check 4 is read on
/// these parts. Not halved further: over the five crates' suites' rows
/// (fuzz searches aside) eight parts read within 1.0% of a 64-cut read
/// at p99, and at most 17.5% over it (the census on
/// `work/pcert/projected-check4-incidence-can-falsely-refuse-in-the-sliver-below-the-band.md`).
/// Limb 2's rounds start at as many.
// work-bound: unspendable — every part is read, and how wide the envelope is turns on how many
pub(crate) const INCIDENCE_CUTS: usize = 8;

/// A side of a [`ChartWindow`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    UMin,
    UMax,
    VMin,
    VMax,
}

impl Side {
    const ALL: [Self; 4] = [Self::UMin, Self::UMax, Self::VMin, Self::VMax];

    /// How far `w` reaches outward on this side (`−u_min`, `u_max`,
    /// `−v_min`, `v_max`), at its least and its most; `None` where the
    /// value does not certify.
    fn reach<T: SpanLocate>(self, w: &ChartWindow<T>) -> Option<(f64, f64)> {
        let above = |x: T| x.structure_ends().map(|x| (x.lo(), x.hi()));
        let below = |x: T| above(x).map(|(lo, hi)| (-hi, -lo));
        match self {
            Self::UMin => below(w.u_min),
            Self::UMax => above(w.u_max),
            Self::VMin => below(w.v_min),
            Self::VMax => above(w.v_max),
        }
    }
}

/// How many equal parts [`ProjectedImage::sweep_box`] cuts a piece into.
// work-bound: unspendable — every part is read, and how wide the box is turns on how many
const SWEEP_CUTS: usize = 16;

/// How many halvings [`ProjectedImage::sweep_box`] grades the
/// partition's first and last part by.
// work-bound: unspendable — every halving is made, and how wide the box is at the ends turns on how many
const SWEEP_GRADE: u8 = 40;

// ---------------------------------------------------------------------
// Derivation
// ---------------------------------------------------------------------

/// The deepest halving of a top-level piece the derivation tries before
/// refusing: a piece `2⁻²⁰` of its span long. A carrier that clears the
/// singular set by less than about that length can reach it, however many
/// ε it clears it by: its last piece's hull meets the set where the carrier
/// does not
/// (`work/scalar/a-carrier-near-a-pole-spends-the-sector-refinement-and-reads-as-meeting-it.md`).
// work-bound: cap — the image's certificate refuses, and a face's rows that ask it are left unminted
const MAX_REFINE: u32 = 20;

/// The chart's frame: origin and `(e₁, e₂, e₃)` (`u_ref`, `axis × u_ref`,
/// `axis`; a plane's `normal` for the axis). A cone's origin is the point
/// that it is held at. `None` off an analytic chart.
pub(crate) fn chart_frame<T: Real>(surface: &Surface<T>) -> Option<(Point3<T>, [Vec3<T>; 3])> {
    let frame = surface.frame()?;
    let (axis, u_ref) = (frame.axis(), frame.u_ref());
    Some((frame.origin(), [u_ref, axis.cross(u_ref), axis]))
}

/// **The frame a net is written in to read it against `surface`'s form**:
/// the chart's own ([`chart_frame`]), but for an elliptic cylinder the one
/// its round image is read in ([`crate::RoundWall::of`]), whose first two
/// vectors are as long as the section is stretched along them. There the
/// chart, the form and the sectors are the round cylinder's. A length is
/// longer there than on the wall, so a bound on one holds of the wall.
pub(crate) fn form_frame<T: Real>(surface: &Surface<T>) -> Option<(Point3<T>, [Vec3<T>; 3])> {
    match surface {
        Surface::EllipticCylinder { .. } => crate::RoundWall::of(surface)?.axes(),
        _ => chart_frame(surface),
    }
}

fn to_frame<T: Real>(v: Vec3<T>, e: &[Vec3<T>; 3]) -> Vec3<T> {
    Vec3::new(v.dot(e[0]), v.dot(e[1]), v.dot(e[2]))
}

/// A circle or an ellipse over `(t0, t1)` written in the frame `(origin, e)`;
/// `None` for any other carrier.
pub(crate) fn framed_conic<T: Real>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    (origin, e): (Point3<T>, &[Vec3<T>; 3]),
) -> Option<FramedCarrier<T>> {
    carrier.conic()?;
    let form = super::carrier_harmonic(carrier)?;
    Some(FramedCarrier::Conic {
        centre: to_frame(form.c - origin, e),
        a: to_frame(form.a, e),
        b: to_frame(form.b, e),
        origin: t0,
        span: t1 - t0,
    })
}

/// A net's control points written in a chart frame.
pub(crate) fn framed_net<T: Real>(
    net: &NurbsCurve3<T>,
    origin: Point3<T>,
    e: &[Vec3<T>; 3],
) -> NurbsCurve3<T> {
    net.map_points(|p| Point3::origin() + to_frame(p - origin, e))
}

fn sector_refused(piece: usize, channel: SectorChannel) -> PcurveCertifyError {
    PcurveCertifyError::SectorRefused {
        piece: u32::try_from(piece).unwrap_or(u32::MAX),
        channel,
    }
}

/// Which `atan2` channel a sector refusal names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectorChannel {
    /// The azimuth: the radial hull reaches the axis, or leaves the
    /// half-plane its branch centre names.
    Azimuth,
    /// A torus's tube angle: the hull reaches the tube's core.
    Tube,
    /// Two consecutive branch centres half a period apart or more.
    Branch,
    /// The metre lever a carrier span's incidence divides by
    /// ([`Meters::over_at`]) is not positive: a cone's `ρ·cos α + σw`, `w`
    /// the axial part ([`cone_axial`]) (the span reaches the apex or the other nappe), or a torus's
    /// `ρ + R − r` (the span reaches a spindle torus's inner sheet).
    Lever,
}

impl SectorChannel {
    /// What failed, in a clause.
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            Self::Azimuth => {
                "its radial hull reaches the chart's axis (a sphere's pole, the cone's apex) or \
                 leaves the half-plane of its branch"
            }
            Self::Tube => "its hull reaches the torus's tube core",
            Self::Branch => "two consecutive branch centres are half a period apart or more",
            Self::Lever => {
                "its metre lever is not positive: it reaches the cone's apex or other nappe, \
                 or a spindle torus's inner sheet"
            }
        }
    }
}

/// Whether piece `k`'s sector holds, decided at `T` on its box.
fn piece_sector<T: Decide>(
    image: &ProjectedImage<T>,
    k: usize,
    t0: T,
    t1: T,
    band: Band,
) -> Result<Option<SectorChannel>, Indeterminate> {
    if matches!(image.chart, ProjectedChart::Plane) {
        return Ok(None);
    }
    let b = image.frame_box(k, t0, t1);
    if !image
        .positivity()
        .positive(ProjectedRead::Sector, Held::read(b.x.0), band)
        .map_err(Escalation::erased)?
    {
        return Ok(Some(SectorChannel::Azimuth));
    }
    if let ProjectedChart::Torus { major } = image.chart {
        let (tx, _) = image.tube_box(k, &b, major);
        if !positive_as(ProjectedRead::Sector, Margin::of(tx.0), band)
            .map_err(Escalation::erased)?
        {
            return Ok(Some(SectorChannel::Tube));
        }
    }
    Ok(None)
}

/// Chooses piece `k`'s branch centres: the first quarter turn whose
/// open half-plane holds the piece's hull, and on a torus the same for
/// the tube channel. A SELECTION of structure, read off the candidates
/// with nothing recorded; the chosen pair is then decided as a verdict
/// ([`piece_sector`]).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the quarter that a piece is centred on, decided afterwards as its sector (ledger row F89)"
)]
fn choose_quarters<T: Decide>(image: &mut ProjectedImage<T>, k: usize, t0: T, t1: T, band: Band) {
    let reading = image.positivity();
    let read = move |x: T| {
        geom_core::k_stats::sealed(|| reading.positive(ProjectedRead::Sector, Held::read(x), band))
            .dropped_under("F89")
            .unwrap_or(false)
    };
    let clear = |x: T| {
        geom_core::k_stats::sealed(|| positive_as(ProjectedRead::Sector, Margin::of(x), band))
            .dropped_under("F89")
            .unwrap_or(false)
    };
    for m in 0..4 {
        image.azimuth[k] = Quarter(m);
        let b = image.frame_box(k, t0, t1);
        if read(b.x.0) {
            break;
        }
    }
    if let ProjectedChart::Torus { major } = image.chart {
        let b = image.frame_box(k, t0, t1);
        for n in 0..4 {
            image.tube[k] = Quarter(n);
            if clear(image.tube_box(k, &b, major).0.0) {
                break;
            }
        }
    }
}

/// Unwraps quarter-turn indices onto one branch: each within a quarter
/// turn of the one before where the two pieces' sectors allow it.
fn unwrap_quarters(q: &mut [i32]) {
    for k in 1..q.len() {
        let d = (q[k] - q[k - 1]).rem_euclid(4);
        q[k] = q[k - 1] + if d > 2 { d - 4 } else { d };
    }
}

fn breaks_vector(breaks: &[f64]) -> KnotVector {
    let mut knots = Vec::with_capacity(breaks.len() + 2);
    knots.push(breaks[0]);
    knots.extend_from_slice(breaks);
    knots.push(breaks[breaks.len() - 1]);
    KnotVector::clamped(knots, 1)
        .unwrap_or_else(|e| unreachable!("projected breaks are increasing by construction: {e}"))
}

/// The chart a projected image of `framed` on `surface` is written
/// for: the chart's own scalars, and on a cone the nappe the carrier's
/// middle sits on (a carrier on the cone stays on one nappe, and the
/// lever reads every span of it).
///
/// # Errors
///
/// [`PcurveCertifyError::SectorRefused`] ([`SectorChannel::Lever`]) for a
/// cone carrier whose middle is at the apex's height;
/// [`PcurveCertifyError::Escalated`] when that is undecided.
fn chart_of<T: Decide>(
    surface: &Surface<T>,
    framed: &FramedCarrier<T>,
    band: Band,
) -> Result<ProjectedChart<T>, PcurveCertifyError> {
    chart_at(
        surface,
        || match framed {
            FramedCarrier::Net(net) => {
                let (d0, d1) = net.knot_values().domain();
                net.eval(geom::mid_param(d0, d1)).z
            }
            FramedCarrier::Conic { origin, span, .. }
            | FramedCarrier::Line { origin, span, .. } => {
                framed.eval(*origin + *span * T::from_f64(0.5)).z
            }
        },
        band,
    )
}

/// [`chart_of`] for a carrier whose middle sits at height `mid` in the
/// surface's chart frame, read only on a cone.
pub(crate) fn chart_at<T: Decide>(
    surface: &Surface<T>,
    mid: impl FnOnce() -> T,
    band: Band,
) -> Result<ProjectedChart<T>, PcurveCertifyError> {
    Ok(match *surface {
        Surface::Plane { .. } => ProjectedChart::Plane,
        // An elliptic cylinder's image is its round one's.
        Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } => ProjectedChart::Cylinder,
        Surface::Sphere { .. } => ProjectedChart::Sphere,
        Surface::Spheroid { radii, .. } => ProjectedChart::Spheroid {
            unstretch: radii.equatorial_radius() / radii.polar_radius(),
        },
        Surface::Torus { ring, .. } => {
            let major_radius = ring.major_radius();
            ProjectedChart::Torus {
                major: major_radius,
            }
        }
        Surface::Cone(cone) => {
            let (sin, cos) = cone.slope().sin_cos();
            let nappe = nappe_of(cone, mid(), band)?;
            ProjectedChart::Cone {
                radius: cone.radius(),
                sin,
                cos,
                nappe,
            }
        }
        Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => {
            return Err(PcurveCertifyError::UnsupportedChart {
                chart: surface.kind(),
            });
        }
    })
}

/// The nappe of a cone a carrier whose middle sits at height `mid` in
/// the cone's chart frame lies on, by its height above the apex.
fn nappe_of<T: Decide>(
    cone: geom::Cone<T>,
    mid: T,
    band: Band,
) -> Result<Nappe, PcurveCertifyError> {
    let above = cone.above_apex(mid);
    match decide(ProjectedRead::Nappe, Margin::of(above), band).map_err(|cause| {
        PcurveCertifyError::Escalated {
            check: PcurveCheck::Sector,
            sample: 0,
            cause: cause.erased(),
        }
    })? {
        Sign::Positive => Ok(Nappe::Opening),
        Sign::Negative => Ok(Nappe::Mirror),
        Sign::Zero => Err(sector_refused(0, SectorChannel::Lever)),
    }
}

/// **What a part's metres are read against** ([`Meters`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Locus {
    /// The surface's whole carrier: on a cone the double cone (a section
    /// of carriers, C5), on every other chart the surface itself.
    Carrier,
    /// One nappe of a cone: a cone face's locus.
    Nappe(Nappe),
}

impl Locus {
    /// Limb 2's memo keys' word for the locus.
    pub(super) fn key(self) -> u64 {
        match self {
            Self::Carrier => 0,
            Self::Nappe(Nappe::Opening) => 1,
            Self::Nappe(Nappe::Mirror) => 2,
        }
    }
}

/// A face's locus on its chart: on a cone the nappe a carrier whose
/// middle sits at height `mid` in the chart frame lies on
/// ([`chart_at`]'s), on every other analytic chart its carrier.
///
/// # Errors
///
/// [`chart_at`]'s on a cone; [`PcurveCertifyError::UnsupportedChart`]
/// off an analytic chart.
pub(crate) fn face_locus<T: Decide>(
    surface: &Surface<T>,
    mid: impl FnOnce() -> T,
    band: Band,
) -> Result<Locus, PcurveCertifyError> {
    match surface {
        &Surface::Cone(cone) => Ok(Locus::Nappe(nappe_of(cone, mid(), band)?)),
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Sphere { .. }
        | Surface::Spheroid { .. }
        | Surface::Torus { .. }
        | Surface::Spindle { .. } => Ok(Locus::Carrier),
        Surface::Nurbs(_) | Surface::Approx(_) => Err(PcurveCertifyError::UnsupportedChart {
            chart: surface.kind(),
        }),
    }
}

/// **Which projected lane `carrier` has on `surface`**, if any: the one
/// home of the (carrier, chart) pairs the general lane is written for,
/// read by the mint's lane choice (`chart_image`, through [`has_lane`])
/// and by check 4's gates here. A spline net on any analytic chart but a
/// spheroid's; a circle or an ellipse on a sphere, spheroid, cylinder, cone or torus, whose
/// incidence term is the chart's form along the conic, the polynomial
/// along it, bounded by its range over the turn
/// (`implicit::conic_form_sup`); and a line on a
/// cylinder or a cone, whose incidence term is the chart's form along
/// the line, a quadratic, bounded by its Bernstein coefficients over the
/// edge. An elliptic cylinder is asked as the round one it is the stretch of
/// ([`stretched_image`]), by both.
pub(crate) fn lane_of<T: Real>(carrier: &Curve3<T>, surface: &Surface<T>) -> Option<Lane<T>> {
    match (carrier, surface) {
        (Curve3::Nurbs(_), Surface::Spheroid { .. }) => None,
        (Curve3::Nurbs(_), _) if crate::edge_nurbs::is_analytic(surface) => Some(Lane::Net),
        (
            Curve3::Circle(..) | Curve3::Ellipse(..),
            Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone(_)
            | Surface::Torus { .. },
        ) => Some(Lane::Conic),
        (Curve3::Line(_), &Surface::Cylinder { radius, .. }) => {
            Some(Lane::Line(LineChart::Cylinder {
                radius: radius.get(),
            }))
        }
        (Curve3::Line(_), &Surface::Cone(cone)) => {
            let (sin, cos) = cone.slope().sin_cos();
            Some(Lane::Line(LineChart::Cone {
                radius: cone.radius(),
                sin,
                cos,
            }))
        }
        _ => None,
    }
}

/// A projected lane ([`lane_of`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Lane<T> {
    /// A spline carrier's net.
    Net,
    /// A circle or an ellipse.
    Conic,
    /// A line, on the chart it names.
    Line(LineChart<T>),
}

/// The chart of a line's projected lane, with the scalars its incidence
/// term reads.
#[derive(Clone, Copy, Debug)]
pub(crate) enum LineChart<T> {
    /// A cylinder of radius `radius`.
    Cylinder { radius: T },
    /// A cone of half-angle `α`, by its radius where it is held, `sin α`
    /// and `cos α`.
    Cone { radius: T, sin: T, cos: T },
}

/// **Whether `carrier` has a projected image on `surface`** ([`lane_of`]), an
/// elliptic cylinder's being its round image's.
pub(crate) fn has_lane<T: Real>(carrier: &Curve3<T>, surface: &Surface<T>) -> bool {
    stretched_image(surface)
        .map_or_else(
            || lane_of(carrier, surface),
            |(round, _)| lane_of(carrier, &round),
        )
        .is_some()
}

/// The period gate's row, and the straddle of a bounded channel's two
/// readings.
const PERIOD_ROWS: TurnRows<ProjectedRead, ProjectedRead> = TurnRows::straddling(
    ProjectedRead::AzimuthPeriod,
    ProjectedRead::AzimuthPeriodStraddle,
);

/// The period gate's row at an exact channel.
const PERIOD_EXACT: TurnRows<(), ProjectedRead> = TurnRows::exact(PERIOD_ROWS.turn());

/// Check 2's disposition of one channel's "not over": a sweep over a
/// turn refuses as `exceeded`, an undecided one escalates under `check`.
fn period_gate(
    not_over: Result<bool, TurnUndecided<Escalation<ProjectedRead>>>,
    check: PcurveCheck,
    exceeded: PcurveCertifyError,
) -> Result<(), PcurveCertifyError> {
    match not_over {
        Ok(true) => Ok(()),
        Ok(false) => Err(exceeded),
        Err(undecided) => Err(PcurveCertifyError::Escalated {
            check: super::general(check),
            sample: 0,
            cause: undecided.diag.erased(),
        }),
    }
}

/// [`project_ending`] with no end stated on the singular set.
#[cfg(test)]
pub(crate) fn project<T: Decide>(
    carrier: &Curve3<T>,
    span: Option<(T, T)>,
    surface: &Surface<T>,
    band: Band,
) -> Result<ProjectedImage<T>, PcurveCertifyError> {
    project_ending(
        carrier,
        span,
        EndsRead::Stated(SingularEnds::default()),
        surface,
        band,
    )
}

/// The projected image of `carrier` on `surface` (module docs), over the
/// carrier's knot domain for a net and over `span` (or the carrier's own
/// interval, `own_interval`) for a conic or a line, with the edge's ends
/// on the chart's singular set as its producer stated them or as a stored
/// row holds them (`ends`, [`EndsRead`]): a conic edge on a sphere reads
/// its azimuth at its pole end off the reduced radial ([`PoleEnd`]), and a
/// net on a cone or a sphere at each end on the apex or the pole off its
/// end span's reduced radial, where a producer's end is the net's domain end
/// ([`net_ends_at_domain`], [`NetEnds::of`]). Any other carrier, chart
/// or end, or a carrier with no interval, reads `ψ(C(t))` throughout.
///
/// # Errors
///
/// [`PcurveCertifyError::SectorRefused`] when no partition within the
/// refinement cap puts every piece in one sector (a carrier through or
/// within the band of a pole, the cone's apex or the torus's core);
/// [`PcurveCertifyError::Escalated`] ([`PcurveCheck::Sector`]) when the
/// nappe or a sector stays in the band at the cap.
///
/// # Panics
///
/// On a pair with no projected lane ([`has_lane`]): every caller reads
/// that list before the call, so such a pair here is a kernel bug, not a
/// refusal.
pub(crate) fn project_ending<T: Decide>(
    carrier: &Curve3<T>,
    span: Option<(T, T)>,
    ends: EndsRead<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<ProjectedImage<T>, PcurveCertifyError> {
    assert!(
        has_lane(carrier, surface),
        "project: a {} on a {} chart has no projected lane (`has_lane`), and every caller \
         reads that list first",
        carrier.kind().name(),
        surface.kind().name()
    );
    let Some((origin, e)) = form_frame(surface) else {
        unreachable!("project: `has_lane` admits only analytic charts, which have a frame")
    };
    let framed = match carrier {
        Curve3::Nurbs(net) => FramedCarrier::Net(Arc::new(framed_net(net, origin, &e))),
        Curve3::Periodic(_) => unreachable!(
            "project: `has_lane` admits no periodic spline, whose span is read on its clamped view"
        ),
        Curve3::Circle(..) | Curve3::Ellipse(..) => {
            let span = span.unwrap_or_else(|| super::own_interval(carrier));
            framed_conic(carrier, span, (origin, &e))
                .unwrap_or_else(|| unreachable!("a conic has a harmonic form"))
        }
        &Curve3::Line(geom::Line { origin: point, dir }) => {
            let (t0, t1) = span.unwrap_or_else(|| super::own_interval(carrier));
            FramedCarrier::Line {
                point: to_frame(point - origin, &e),
                dir: to_frame(dir.get(), &e),
                origin: t0,
                span: t1 - t0,
            }
        }
        Curve3::Spiric { .. } => {
            unreachable!("project: `has_lane` admits no spiric")
        }
    };
    let escalated = |cause| PcurveCertifyError::Escalated {
        check: PcurveCheck::Sector,
        sample: 0,
        cause,
    };
    let chart = chart_of(surface, &framed, band)?;
    // A row read off a pole end is derived off that same end, at the
    // parameter the row stores; a producer's pole end is the edge's own.
    let pole = match (&framed, &chart, span, ends) {
        (FramedCarrier::Conic { .. }, chart, Some(span), EndsRead::Stated(e))
            if chart.has_poles() =>
        {
            PoleEnd::stated(e, span)
        }
        (FramedCarrier::Conic { .. }, chart, Some(_), EndsRead::Row { pole, .. })
            if chart.has_poles() =>
        {
            pole
        }
        _ => None,
    };
    // A producer's apex end is read where it is the net's own end
    // ([`net_ends_at_domain`]); a row's as the row reads it.
    let ends = match (&framed, &chart, span) {
        (
            FramedCarrier::Net(net),
            ProjectedChart::Cone { .. } | ProjectedChart::Sphere,
            Some(span),
        ) => {
            let stated = match ends {
                EndsRead::Stated(e) => net_ends_at_domain(net, span, e),
                EndsRead::Row { net, .. } => net,
            };
            NetEnds::of(net, stated)
        }
        _ => NetEnds::default(),
    };
    let mut image = ProjectedImage {
        chart,
        carrier: framed,
        breaks: breaks_vector(&[0.0, 1.0]),
        azimuth: vec![Quarter(0)],
        tube: Vec::new(),
        u_off: T::zero(),
        v_off: T::zero(),
        v_sign: T::one(),
        pole,
        ends,
    };
    // The top-level pieces: a net's knot spans (a piece's hull is one
    // span's Bézier restriction), a conic's or a line's one interval.
    let tops: Vec<f64> = match &image.carrier {
        FramedCarrier::Net(net) => net.knots_f64_interim().breakpoints().collect(),
        FramedCarrier::Conic { .. } | FramedCarrier::Line { .. } => vec![0.0, 1.0],
    };
    if matches!(image.chart, ProjectedChart::Plane) {
        image.breaks = breaks_vector(&[tops[0], tops[tops.len() - 1]]);
        return Ok(image);
    }
    // A net's edge reads only `[t0, t1]` of it: a piece wholly outside
    // is kept for the partition and needs no sector (check 4 decides
    // the pieces the edge overlaps).
    let edge = match image.carrier {
        FramedCarrier::Net(_) => span,
        FramedCarrier::Conic { .. } | FramedCarrier::Line { .. } => None,
    };
    let mut breaks = vec![tops[0]];
    let mut azimuth = Vec::new();
    let mut tube = Vec::new();
    for w in tops.windows(2) {
        refine(
            &mut image,
            (w[0], w[1]),
            edge,
            band,
            &mut breaks,
            &mut azimuth,
            &mut tube,
        )
        .map_err(|e| match e {
            Refine::Refused(channel) => sector_refused(azimuth.len(), channel),
            Refine::Escalated(cause) => escalated(cause),
        })?;
    }
    unwrap_quarters(&mut azimuth);
    unwrap_quarters(&mut tube);
    image.breaks = breaks_vector(&breaks);
    image.azimuth = azimuth.into_iter().map(Quarter).collect();
    image.tube = tube.into_iter().map(Quarter).collect();
    // C4's placement: the deck origin names the image's azimuth, and on
    // a torus its tube angle, in the principal window at the span's
    // midpoint, so where the carrier's parameter starts moves no image;
    // each levered by `Placement`'s one rule.
    let place = span.map_or_else(
        || super::Placement::own(carrier, surface),
        |span| super::Placement::over(span, carrier, surface),
    );
    let at = image.eval(place.mid());
    let deck = |along, angle: T| {
        Ok::<_, PcurveCertifyError>(match place.turns(along, angle, band)? {
            0 => T::zero(),
            k => super::Period::angle().times(-k),
        })
    };
    image.u_off = deck(super::Along::Azimuth, at.x)?;
    if matches!(image.chart, ProjectedChart::Torus { .. }) {
        image.v_off = deck(super::Along::Tube, at.y)?;
    }
    Ok(image)
}

enum Refine {
    Refused(SectorChannel),
    Escalated(Indeterminate),
}

/// Whether the piece `[a, b]` (on the carrier parameter,
/// [`FramedCarrier::piece_span`]'s) lies wholly outside the edge
/// interval `edge`, by more than the band: a SELECTION of the
/// partition, read with nothing recorded, an undecided answer reading
/// as inside.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a piece that is not proved outside the edge is read as inside it (ledger row F89)"
)]
fn outside<T: Decide>((a, b): (T, T), edge: Option<(T, T)>, band: Band) -> bool {
    let Some((t0, t1)) = edge else {
        return false;
    };
    let clear = |x: T| {
        geom_core::k_stats::sealed(|| positive_as(ProjectedRead::Outside, Margin::of(x), band))
            .dropped_under("F89")
            .unwrap_or(false)
    };
    clear(t0 - b) || clear(a - t1)
}

/// Halves `[a, b]` (on the piece parameter) until its piece holds its
/// sector, appending the pieces in order ([`geom_core::bisect`], earlier
/// half first). A piece wholly outside the edge interval `edge` is
/// appended as found, its sector unread and its centre the last one's.
#[allow(clippy::too_many_arguments)]
fn refine<T: Decide>(
    image: &mut ProjectedImage<T>,
    (a, b): (f64, f64),
    edge: Option<(T, T)>,
    band: Band,
    breaks: &mut Vec<f64>,
    azimuth: &mut Vec<i32>,
    tube: &mut Vec<i32>,
) -> Result<(), Refine> {
    let mut reads = Budget::implied_by_depth(1, MAX_REFINE);
    let walked = bisect_within([(a, b, 0u32)], &mut reads, |(a, b, depth)| {
        let (ta, tb) = image.carrier.piece_span(a, b);
        // Asked before the piece is boxed: a short edge of a long net has
        // most of its pieces outside.
        if outside((ta, tb), edge, band) {
            breaks.push(b);
            azimuth.push(azimuth.last().copied().unwrap_or(0));
            if matches!(image.chart, ProjectedChart::Torus { .. }) {
                tube.push(tube.last().copied().unwrap_or(0));
            }
            return Step::Settled;
        }
        image.breaks = breaks_vector(&[a, b]);
        image.azimuth = vec![Quarter(0)];
        image.tube = if matches!(image.chart, ProjectedChart::Torus { .. }) {
            vec![Quarter(0)]
        } else {
            Vec::new()
        };
        choose_quarters(image, 0, ta, tb, band);
        match piece_sector(image, 0, ta, tb, band) {
            Ok(None) => {
                breaks.push(b);
                azimuth.push(image.azimuth[0].0);
                if let Some(&phi) = image.tube.first() {
                    tube.push(phi.0);
                }
                Step::Settled
            }
            Ok(Some(channel)) if depth >= MAX_REFINE => Step::Stop(Refine::Refused(channel)),
            Err(cause) if depth >= MAX_REFINE => Step::Stop(Refine::Escalated(cause)),
            verdict => {
                let m = geom::mid_param(a, b);
                // A span graded toward an end is short enough beside its
                // parameters that the halvings run out of values first.
                if !(a < m && m < b) {
                    return Step::Stop(match verdict {
                        Ok(channel) => Refine::Refused(channel.unwrap_or(SectorChannel::Azimuth)),
                        Err(cause) => Refine::Escalated(cause),
                    });
                }
                Step::Halve([(a, m, depth + 1), (m, b, depth + 1)])
            }
        }
    });
    match walked {
        Ok(None) => Ok(()),
        Ok(Some(refused)) => Err(refused),
        Err(Exhausted) => unreachable!("a sector refinement spends its depth before its reads"),
    }
}

impl<T: Real> Pcurve<T> {
    /// The projected image, if this is one.
    #[must_use]
    pub fn projected(&self) -> Option<&ProjectedImage<T>> {
        match self {
            Pcurve::Projected(image) => Some(image),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------
// The certificate
// ---------------------------------------------------------------------

/// What the fitted door derives for a net's projected row, in
/// certification arithmetic: every piece's sector hull and every knot
/// span's composite bound.
#[derive(Clone, Debug)]
pub(crate) struct ProjectedHull {
    /// Per piece of the stored image, in order: the lower bound of
    /// `x′`, and of the tube's `X′` (`+∞` off a torus). NaN, which passes no
    /// check, at a piece that the edge does not meet.
    pub(crate) pieces: Vec<PieceHull>,
    /// Per part of the re-derived twin net (each knot span cut into
    /// equal parts, and at the caller's cuts): its parameter
    /// range, the bound of `|f|`, the floors its metre conversion reads,
    /// and its metre readings.
    pub(crate) spans: Vec<SpanHull>,
}

/// One piece of a [`ProjectedHull`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct PieceHull {
    pub(crate) x_lo: f64,
    pub(crate) tube_lo: f64,
}

/// Whether two hulls read one partition: the same parts, part for part
/// over the same parameter ranges, the touch's premise for pairing two
/// operands' parts ([`super::touch_enclosure`]).
pub(crate) fn share_parts(a: &ProjectedHull, b: &ProjectedHull) -> bool {
    a.spans.len() == b.spans.len()
        && a.spans
            .iter()
            .zip(&b.spans)
            .all(|(x, y)| x.range == y.range)
}

/// One part of a [`ProjectedHull`]'s twin net.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SpanHull {
    pub(crate) range: (f64, f64),
    /// The upper bound of `|f|` over the part (NaN where the composite
    /// refuses it).
    pub(crate) f_sup: f64,
    /// The lower bound of `ρ` over the part's points.
    pub(crate) rho_lo: f64,
    /// The upper bound of `ρ` over the part's points.
    pub(crate) rho_hi: f64,
    /// The range of `z` over the part's points.
    pub(crate) z: (f64, f64),
    /// On an elliptic cylinder the most that a unit of a miss read on its
    /// round image over the part is on the wall ([`Meters::own_share`]);
    /// `1` on every other chart.
    pub(crate) share: f64,
    /// A certified upper bound in metres on the part's distance from
    /// the chart ([`Meters::certified`]): `+∞` where it does not read,
    /// NaN where a bound above is not certified.
    pub(crate) meters: f64,
    /// Certified lower bounds in metres on the distance from the chart
    /// at the part's two ends ([`Meters::divisor`]), `0` where none is.
    pub(crate) floors: (f64, f64),
    /// A certified enclosure in metres of the part's SIGNED distance from
    /// the chart, positive where `f` is ([`Meters::signed_divisor`]): the
    /// enclosure of `f` over the part divided by its signed divisor's.
    /// NaN where `f` or the divisor is not certified, or the divisor not
    /// positive over the part.
    pub(crate) signed: (f64, f64),
}

/// The floors of a Bézier part's points, read off its controls `q`:
/// two lower bounds of `ρ` — the box's nearest point to the axis (at
/// least zero), and the controls' support along their chord, `ρ ≥ p·n̂`,
/// whose divisor `|first + last|` the caller must see certified before
/// it reads the support — the range of `z`, and the box's farthest
/// point from the axis.
pub(crate) fn part_floors<T: SpanLocate>(q: &[(Vec3<T>, T)]) -> (T, T, (T, T), T) {
    let first = q[0].0;
    let mut b = FrameBox {
        x: (first.x, first.x),
        y: (first.y, first.y),
        z: (first.z, first.z),
        rho: None,
    };
    for (c, _) in &q[1..] {
        b.x = (b.x.0.min(c.x), b.x.1.max(c.x));
        b.y = (b.y.0.min(c.y), b.y.1.max(c.y));
        b.z = (b.z.0.min(c.z), b.z.1.max(c.z));
    }
    let last = q[q.len() - 1].0;
    let (mx, my) = (first.x + last.x, first.y + last.y);
    let norm = (mx.powi(2) + my.powi(2)).sqrt();
    let support = q
        .iter()
        .map(|(c, _)| (c.x * mx + c.y * my) / norm)
        .reduce(|m, x| m.min(x))
        .unwrap_or_else(T::zero);
    let (boxed, far) = ProjectedImage::<T>::rho_range(&b);
    (boxed.max(T::zero()), support, b.z, far)
}

/// A part's axial reach off its controls `q` ([`part_floors`]): the
/// least `ρ` (the box's floor, raised to the chord support where that
/// support's divisor certifies), the greatest `ρ`, and the range of `z`.
/// The one reading of a part's floors that its metres conversion
/// ([`Meters::part_bound`]) divides by.
pub(crate) fn part_reach(
    q: &[(Vec3<geom_core::Interval>, geom_core::Interval)],
) -> (
    geom_core::Interval,
    geom_core::Interval,
    (geom_core::Interval, geom_core::Interval),
) {
    let (boxed, support, z, far) = part_floors(q);
    // The support's divisor may not certify (a chord through the axis):
    // the box's floor stands alone then.
    let rho = if support.is_certified() {
        boxed.max(support)
    } else {
        boxed
    };
    (rho, far, z)
}

/// The `f64` `x` as the interval it is, exactly.
fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

impl Meters<geom_core::Interval> {
    /// **A nappe's reading**, on a cone's own metres: a bound on the
    /// distance from its nappe of a part whose `|f|` is at most `f`. With
    /// `w` the axial part ([`cone_axial`]), `σ` the nappe's sign and `a`
    /// the signed distance from the nappe's generator line and `s` the foot along it
    /// ([`foot_along`]), a point is exactly `√(a² + min(0, s)²)` away: off
    /// the line where its foot is on the nappe, and as far as the apex
    /// where it is behind it. So the reading is a bound on `|a|` and the
    /// deepest `−s` of the part's box, together. `|a|` is at most each of:
    ///
    /// - [`Self::over`] (`over`), the form over the other line's distance
    ///   `b`: tight to the ratio of `b`'s ends over the part.
    /// - `|a|` at the box's corners, `a` being linear in `ρ` and `z`: loose
    ///   by the box's size.
    /// - `h + √(h² + |f|)`, `h` the part's greatest `max(0, −σw)`:
    ///   from `f = a·b` and `b = a + 2σw`, so `√|f|` ahead of the
    ///   apex's plane, and exact at a point behind it with `b ≥ 0`. It
    ///   needs neither a lever nor a small box.
    ///
    /// `√|f|` alone is the double cone's distance, zero on the other nappe.
    fn nappe_reading(
        cone @ ConeShape { sin, cos, .. }: ConeShape<Interval>,
        nappe: Nappe,
        (f, over): (Interval, Option<Interval>),
        rho: (Interval, Interval),
        z: (f64, f64),
    ) -> Interval {
        let zero = point(0.0);
        let z = (point(z.0), point(z.1));
        let axial = |z| cone_axial(cone, z);
        let (low, high) = upright((axial(z.0), axial(z.1)), nappe);
        let corners = (rho.1 * cos - low).max(high - rho.0 * cos);
        let depth = (-low).max(zero);
        let form = depth + (depth.powi(2) + f).sqrt();
        let line = over.map_or(form, |over| over.min(form)).min(corners);
        let above = |z| z + axis_run(cone);
        let (lowest, _) = upright((above(z.0), above(z.1)), nappe);
        let behind = (-foot_along((sin, cos), rho.0, lowest)).max(zero);
        (line.powi(2) + behind.powi(2)).sqrt()
    }

    /// **A part's reading in certification arithmetic**
    /// ([`SpanHull::meters`]), for a part whose `|f|` is at most `f`,
    /// whose `ρ` ranges over `rho` and whose `z` over `z`, each lever
    /// taken where `positive` certifies it:
    /// - on a sheet, the least of [`Self::over`], [`Self::sheet_at_height`]
    ///   and [`Self::sheet_apex_reach`] that read, each a bound on the
    ///   part's distance from this sheet; the apex reach always reads;
    /// - on the double cone the lesser of [`Self::over`] and `√|f|`:
    ///   `f = a·b` with `|a|` and `|b|` the distances from the meridian
    ///   half-plane's two generator lines, both on the cone, so the
    ///   distance is at most `min(|a|, |b|) ≤ √|f|`;
    /// - on a nappe [`Self::nappe_reading`], which always reads, and is over
    ///   the distance by at most `√2` times the diagonal of the part's box;
    /// - elsewhere [`Self::over`]; `None` where it does not read.
    pub(crate) fn certified(
        self,
        f: Interval,
        rho: (Interval, Interval),
        z: (f64, f64),
        positive: impl Fn(Interval) -> bool,
    ) -> Option<Interval> {
        let over = self.over(
            f,
            rho,
            z,
            |lever, _| if positive(lever) { Ok(lever) } else { Err(()) },
        );
        match self {
            Self::Spindle { major, minor } => Some(
                [
                    over.ok(),
                    Self::sheet_at_height(major, minor, rho, z, &positive),
                ]
                .into_iter()
                .flatten()
                .fold(
                    Self::sheet_apex_reach(major, minor, rho.1, z),
                    |least, d| least.min(d),
                ),
            ),
            Self::Cone {
                locus: Locus::Carrier,
                ..
            } => {
                let root = f.sqrt();
                Some(over.map_or(root, |over| over.min(root)))
            }
            Self::Cone {
                radius,
                sin,
                cos,
                locus: Locus::Nappe(nappe),
            } => Some(Self::nappe_reading(
                ConeShape { radius, sin, cos },
                nappe,
                (f, over.ok()),
                rho,
                z,
            )),
            _ => over.ok(),
        }
    }

    /// **A sheet's apex reading**: the distance of a part whose `ρ` is at
    /// most `rho_hi` and whose `z` ranges over `z` from the nearer apex
    /// `(0, ±h)`, a point of the sheet. `|f|` cannot stand in for it,
    /// since it vanishes on the other sheet too, which meets this one at
    /// the apexes.
    fn sheet_apex_reach(
        major: Interval,
        minor: Interval,
        rho_hi: Interval,
        z: (f64, f64),
    ) -> Interval {
        let height = geom::sheet_apex(major, minor).height;
        let (z0, z1) = (point(z.0), point(z.1));
        let reach = |apex: Interval| {
            let along = (z0 - apex).abs().max((z1 - apex).abs());
            (rho_hi.powi(2) + along.powi(2)).sqrt()
        };
        reach(height).min(reach(-height))
    }

    /// **A sheet's reading at the part's own height.** On an apple or a
    /// horn (`R > 0`), every height `h ≤ |z| < r` meets the sheet's branch
    /// nearer the axis at `ρ_s(z) = R − √(r² − z²) = (z² − h²)/(R + √(r² − z²))`,
    /// which is `≥ 0`, so `(ρ_s(z), z)` is a point of the sheet and a part
    /// is within `|ρ − ρ_s(z)|` of it. `ρ_s` grows with `|z|`, so over the
    /// box that is at most `max(ρ_hi − ρ_s(|z|_min), ρ_s(|z|_max) − ρ_lo)`.
    /// `None` where `positive` does not certify `R > 0` and the box's `|z|`
    /// inside `(h, r)`.
    fn sheet_at_height(
        major: Interval,
        minor: Interval,
        (rho_lo, rho_hi): (Interval, Interval),
        z: (f64, f64),
        positive: impl Fn(Interval) -> bool,
    ) -> Option<Interval> {
        let (near, far) = abs_z(z);
        let (near, far) = (point(near), point(far));
        let h = geom::sheet_apex(major, minor).height;
        let inside = positive(major) && positive(near - h) && positive(minor - far);
        let level =
            |w: Interval| (w.powi(2) - h.powi(2)) / (major + ((minor - w) * (minor + w)).sqrt());
        inside.then(|| (rho_hi - level(near)).max(level(far) - rho_lo))
    }

    /// An upper bound in metres on the distance of a part whose `|f|` is
    /// at most `f`, whose `ρ` ranges over `rho` and whose `z` over `z`:
    /// [`Self::over_at`]'s at the part's floors, each lever `positive`'s
    /// answer first, and on a spindle sheet its own.
    ///
    /// On a spindle sheet `f = (m² − r²)(M² − r²)` vanishes on both of
    /// the torus's sheets: `m` is the distance from the sheet's tube
    /// circle (centre `R`) and `M` from the other's (centre `−R`), with
    /// `M² − m² = 4Rρ`. Two decisions make the bound this sheet's, and
    /// each does a different job:
    ///
    /// - **The lever** `σ·(M² − r²)`, `σ = sgn R`, decided positive over
    ///   the box, is what `|f|` is divided by to leave `|m − r|`, the
    ///   distance from the sheet's whole meridian circle. On the sheet it
    ///   is `4|R|ρ`. `σ` only picks which end of the box certifies it:
    ///   the least `(ρ + R)² + z² − r²` on an apple (`R > 0`), and
    ///   `r² − (ρ + R)² − z²` at the box's greatest on a lemon. It does
    ///   not select the sheet: a part on the OTHER sheet's circle, or
    ///   past the apexes, can still clear it.
    /// - **The side check** selects it. `|m − r|` is the distance from
    ///   the whole circle, which is the sheet's own distance only where
    ///   the circle's nearest point is on the sheet's side of the axis,
    ///   and that is `|m − r|·|R| ≤ r·ρ`, decided positive. Without it
    ///   the bound under-reads parts near the other sheet or the apexes
    ///   (`a_spindle_bound_is_this_sheets_distance`).
    pub(crate) fn over<E>(
        self,
        f: Interval,
        rho: (Interval, Interval),
        z: (f64, f64),
        positive: impl Fn(Interval, Lever) -> Result<Interval, E>,
    ) -> Result<Interval, E> {
        let (major, minor) = match self {
            Self::Spindle { major, minor } => (major, minor),
            _ => {
                let axial = self.axial_floor((point(z.0), point(z.1)));
                return self.over_at(f, rho.0, axial, |lever| positive(lever, Lever::Divisor));
            }
        };
        // `M² − r²` over the box: its least value where `ρ + R` keeps one
        // sign (every apple), its greatest everywhere, weighted by the
        // sheet's sign `σ = sgn R` (±1, exact).
        let (near, far) = abs_z(z);
        let z2 = |at: f64| point(at).powi(2);
        let (lo, hi) = ((rho.0 + major).powi(2), (rho.1 + major).powi(2));
        let least = lo.min(hi) + z2(near) - minor.powi(2);
        let most = lo.max(hi) + z2(far) - minor.powi(2);
        // `σ = sgn R`, decided at rest (`geom::meridian_side`).
        let sigma = geom::meridian_side(major);
        let (one, half) = (point(1.0), point(0.5));
        let outer = ((one + sigma) * least - (one - sigma) * most) * half;
        let d = tube_miss(f, positive(outer, Lever::Divisor)?, minor);
        positive(minor * rho.0 - d * major.abs(), Lever::Side)?;
        Ok(d)
    }

    /// **The metres a residual within `m` allows** (`crate::implicit`'s
    /// table, not the form `f`): how far a point whose residual is at most
    /// `m` in magnitude may lie from the chart. On a plane and a cone the
    /// residual is the distance. On a cylinder or a sphere of radius `r`
    /// it is `|q² − r²|/2r`, `q` the distance from the axis or the centre,
    /// and on a torus the same of the distance from the core circle at the
    /// tube radius: [`Self::over`]'s circle at `|q² − r²| ≤ 2r·m`, which is
    /// `m·r/(r − m)`, read at the radius's low end, where it is greatest. On
    /// a spheroid the residual is the image's on the sphere of its lesser
    /// radius, and `m` bounds it over the least that the map draws a length
    /// by, so the same at that radius is no less.
    ///
    /// A sheet's residual is of its whole meridian circle, both sheets', so
    /// `m` there is only a bound its reader already holds as metres. An
    /// elliptic cylinder's reader takes distances, and asks this of none.
    pub(crate) fn of_residual(self, m: geom_core::Interval) -> geom_core::Interval {
        use geom_core::{CertifiedEnclosure, Interval};
        let r = match self {
            Self::Plane | Self::Cone { .. } | Self::Spindle { .. } | Self::Elliptic { .. } => {
                return m;
            }
            Self::Spheroid { equatorial, polar } => geom_core::Real::min(equatorial, polar),
            Self::Cylinder { radius } | Self::Sphere { radius } => radius,
            Self::Torus { minor, .. } => minor,
        };
        let radius = r
            .certified_bracket()
            .map_or(r, |r| Interval::from_bounds(r.lo(), r.lo()));
        let none = Interval::from_f64(0.0);
        let Ok(metres) = Self::Cylinder { radius }.over(
            Interval::from_f64(2.0) * radius * m,
            (none, none),
            (0.0, 0.0),
            |x, _| Ok::<_, core::convert::Infallible>(x),
        );
        metres
    }

    /// **The factor `D` with `f = d·D`** over a part whose `ρ` lies in
    /// `rho` and whose `z` in `z`, `d` the signed distance from the
    /// chart's surface (positive on the side `f` is): `1` on the plane
    /// (`f = z`); `ρ + R` on the cylinder and `|p| + r` on the sphere
    /// (`f = (ρ − R)(ρ + R)`, `(|p| − r)(|p| + r)`); on the torus
    /// `(m + r)·((ρ + R)² + z² − r²)`, with `m` the distance from the
    /// tube's core circle and `d = m − r` the ring torus's distance; on a
    /// cone's nappe the other generator line's `ρ cos α + σw`, `w` the
    /// axial part ([`cone_axial`]) and `σ` the nappe's sign, with
    /// `d = ρ cos α − σw` the distance from
    /// the nappe's generator, which is the nappe's own where the foot
    /// ([`foot_along`]) is past the apex; on an elliptic cylinder the
    /// image's, times a factor from `1` to the most its section is stretched,
    /// by one of which a distance on the image is the wall's. `None` where the factor (or
    /// that foot) does not certify positive over the part, and on the
    /// double cone and the sheet, whose distances are not one factor's.
    pub(crate) fn signed_divisor(
        self,
        rho: geom_core::Interval,
        z: geom_core::Interval,
    ) -> Option<geom_core::Interval> {
        use geom_core::{Bounds, Interval};
        let positive = |x: Interval| x.ends().is_some_and(|x| x.lo() > 0.0);
        let d = match self {
            Self::Plane => Interval::from_f64(1.0),
            Self::Cylinder { radius } => rho + radius,
            Self::Elliptic {
                round,
                semi: [a, b],
            } => (rho + round) * Interval::one().enclosure_hull(round / a.min(b)),
            Self::Sphere { radius } => (rho.powi(2) + z.powi(2)).sqrt() + radius,
            // `f = (s − a)(s + a)` (`divisor`'s), and scaling heights by
            // `c/a` takes `|s − a|` to the distance times a factor between
            // the least and the greatest stretch, `1` and `c/a`.
            Self::Spheroid { equatorial, polar } => {
                let one = Interval::from_f64(1.0);
                let s = (rho.powi(2) + (z * (equatorial / polar)).powi(2)).sqrt();
                (s + equatorial) / one.enclosure_hull(polar / equatorial)
            }
            Self::Torus { major, minor } => {
                let core = ((rho - major).powi(2) + z.powi(2)).sqrt();
                (core + minor) * ((rho + major).powi(2) + z.powi(2) - minor.powi(2))
            }
            Self::Cone {
                radius,
                sin,
                cos,
                locus: Locus::Nappe(nappe),
            } => {
                let cone = ConeShape { radius, sin, cos };
                let on = |x: Interval| upright((x, x), nappe).0;
                if !positive(foot_along((sin, cos), rho, on(z + axis_run(cone)))) {
                    return None;
                }
                rho * cos + on(cone_axial(cone, z))
            }
            Self::Cone {
                locus: Locus::Carrier,
                ..
            }
            | Self::Spindle { .. } => return None,
        };
        positive(d).then_some(d)
    }

    /// **The most that a unit of a miss on the round image is on an elliptic
    /// cylinder's own wall** over a part of the controls `q`
    /// ([`crate::RoundWall::own_share`]); `None` on every other chart, whose
    /// miss is its own.
    pub(crate) fn own_share(self, q: &[(Vec3<Interval>, Interval)]) -> Option<Interval> {
        let Self::Elliptic {
            round,
            semi: [a, b],
        } = self
        else {
            return None;
        };
        let along = (round / a, round / b);
        Some(crate::elliptic_wall::share_of(
            along,
            q.iter().map(|(c, _)| *c),
        ))
    }

    /// **A part's metres bound** — the one cell-to-metres step: a part
    /// whose `|f|` is at most `f_sup`, whose `ρ` ranges over
    /// `(rho_lo, rho_hi)` and whose `z` over `z`, read through
    /// [`Self::certified`] with each lever decided positive where its
    /// `lower` end is, and its reading's `upper` end taken. `NaN` where an
    /// input is not finite, `+∞` where no reading reads (a torus or sheet
    /// lever not decided positive).
    pub(crate) fn part_bound(
        self,
        f_sup: f64,
        (rho_lo, rho_hi): (f64, f64),
        z: (f64, f64),
        lower: impl Fn(geom_core::Interval) -> f64,
        upper: impl Fn(geom_core::Interval) -> f64,
    ) -> f64 {
        if !(f_sup.is_finite()
            && rho_lo.is_finite()
            && rho_hi.is_finite()
            && z.0.is_finite()
            && z.1.is_finite())
        {
            return f64::NAN;
        }
        self.certified(point(f_sup), (point(rho_lo), point(rho_hi)), z, |lever| {
            lower(lever) > 0.0
        })
        // `+∞` off the cone and the sheet only: on them the reach from an
        // apex always reads.
        .map_or(f64::INFINITY, upper)
    }
}

/// **How a quantity an image needs positive is decided** (module docs,
/// "An end on the apex"): a piece's sector (`x′`'s lower end over its
/// box), a part's metre lever, and a part's radial floor off the apex,
/// each a length whose positivity is what the reading it guards rests on
/// (the `atan2` branch is cut-free over the box exactly where `x′` is
/// positive; a conversion's divisor and a Lipschitz bound's denominator
/// bound what they bound exactly where they are positive), and whose size
/// the envelope reads after. One rule for the three, read in one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Positivity {
    /// In metres against the run's band ([`Margin::of`]): every image
    /// without an apex end.
    Metres,
    /// By its sign alone ([`Margin::sign_of`] against
    /// [`Band::enclosure_sign`]), as the focal section's `1 − |β|` is: an
    /// image with an apex end, whose pieces and parts by the apex lie
    /// within the band of the axis by construction (the march's spans
    /// there are `1e-7` long), so a metre reading refuses them at every ε
    /// whatever their direction. At an enclosure the sign is a proof; at
    /// `f64`, the lane's estimate, it is the computed value's.
    Sign,
}

impl Positivity {
    /// Whether `value` decides positive under this reading (`band` the
    /// run's, read by [`Self::Metres`] alone). `value` is a reading, or a
    /// number that every bound in it pulls down ([`Margin::lower_bound`]):
    /// a reading answers either way, and a bound that is not positive
    /// leaves the question open, since it does not show that what it
    /// bounds is not.
    fn positive<N: geom_core::decision::Names, T: Decide>(
        self,
        name: N,
        value: Held<T>,
        band: Band,
    ) -> Result<bool, N::Escalation> {
        let against = match self {
            Self::Metres => band,
            Self::Sign => Band::enclosure_sign(),
        };
        positive_as(name, Margin::held(value).lower_bound(), against)
    }
}

/// The one decision every condition of this module reads: whether
/// `value` decides positive. Not positive (zero or negative) is
/// `Ok(false)`; the band's undecided answer escalates.
fn positive_as<N: geom_core::decision::Names, T: Decide, A: geom_core::MarginTerms>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<bool, N::Escalation> {
    Ok(decide(name, margin, band)? == Sign::Positive)
}

/// A [`positive_as`] verdict as check 4's: `ok` when it decided positive,
/// `refused` when it did not, an escalation at `check` (its sample the
/// piece or span `at`) when the band could not tell.
fn checked<R>(
    verdict: Result<bool, Indeterminate>,
    check: PcurveCheck,
    at: usize,
    refused: PcurveCertifyError,
    ok: R,
) -> Result<R, PcurveCertifyError> {
    match verdict {
        Ok(true) => Ok(ok),
        Ok(false) => Err(refused),
        Err(cause) => Err(PcurveCertifyError::Escalated {
            check: super::general(check),
            sample: u32::try_from(at).unwrap_or(u32::MAX),
            cause,
        }),
    }
}

/// [`Positivity::positive`] of `value` as a check-4 verdict ([`checked`]):
/// `value` when it decides positive. Only a reading comes to `refused`: a
/// number that a bound went into is undecided there.
fn require_positive_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    value: Held<T>,
    band: Band,
    check: PcurveCheck,
    at: usize,
    refused: PcurveCertifyError,
) -> Result<Held<T>, PcurveCertifyError> {
    require_positive_read(Positivity::Metres, name, value, band, check, at, refused)
}

/// [`require_positive_as`] under the reading `reading` ([`Positivity`]).
fn require_positive_read<N: geom_core::decision::Names, T: Decide>(
    reading: Positivity,
    name: N,
    value: Held<T>,
    band: Band,
    check: PcurveCheck,
    at: usize,
    refused: PcurveCertifyError,
) -> Result<Held<T>, PcurveCertifyError> {
    checked(
        reading.positive(name, value, band).map_err(N::erase),
        check,
        at,
        refused,
        value,
    )
}

/// A piece's sector condition on `channel`: `margin` (the lower bound
/// of `x′`, or of the tube's `X′`) decides positive.
fn holds<T: Decide, A: geom_core::MarginTerms>(
    margin: Margin<T, A>,
    band: Band,
    piece: usize,
    channel: SectorChannel,
) -> Result<(), PcurveCertifyError> {
    checked(
        positive_as(ProjectedRead::Sector, margin, band).map_err(Escalation::erased),
        PcurveCheck::Sector,
        piece,
        sector_refused(piece, channel),
        (),
    )
}

/// Piece `k`'s sector condition off the hull: its azimuth channel,
/// decided positive under the image's reading (`reading`,
/// [`ProjectedImage::positivity`], through [`Positivity::positive`]),
/// and on a torus its tube channel, in metres. A bound that is not
/// positive leaves the sector undecided, and so does one that the hull
/// could not certify, which is NaN.
pub(super) fn hull_sector<T: Decide>(
    piece: &PieceHull,
    k: usize,
    chart: &ProjectedChart<T>,
    reading: Positivity,
    band: Band,
) -> Result<(), PcurveCertifyError> {
    let shown = |reading: Positivity, x_lo, channel| {
        checked(
            reading
                .positive(ProjectedRead::Sector, Held::<T>::bound(x_lo), band)
                .map_err(Escalation::erased),
            PcurveCheck::Sector,
            k,
            sector_refused(k, channel),
            (),
        )
    };
    shown(reading, piece.x_lo, SectorChannel::Azimuth)?;
    if matches!(chart, ProjectedChart::Torus { .. }) {
        shown(Positivity::Metres, piece.tube_lo, SectorChannel::Tube)?;
    }
    Ok(())
}

/// The range of `σx` over a part whose `x` ranges over `(x0, x1)`, `σ` the
/// sign of `nappe`: the mirror nappe's part turned over.
fn upright<S: Copy + core::ops::Neg<Output = S>>((x0, x1): (S, S), nappe: Nappe) -> (S, S) {
    match nappe {
        Nappe::Opening => (x0, x1),
        Nappe::Mirror => (-x1, -x0),
    }
}

/// How far a cone's held point stands above its apex, `r·cos α/sin α`. For
/// a reading of the apex itself: a reading of the wall takes the axial
/// part ([`cone_axial`]), which is formed with no quotient.
fn axis_run<S: geom_core::Arithmetic>(ConeShape { radius, sin, cos }: ConeShape<S>) -> S {
    radius * cos / sin
}

/// The foot on its nappe's generator line of the point at `ρ`, `above` its
/// apex's plane on the nappe's side, along the line from the apex: `ρ sin α + above·cos α`, behind the apex where negative.
fn foot_along((sin, cos): (Interval, Interval), rho: Interval, above: Interval) -> Interval {
    rho * sin + above * cos
}

/// The torus's distance `|m − r|` of a part whose `|f|` is at most `f`
/// from the tube of radius `minor`, `outer` the least of the form's other
/// factor over the part. The core's distance is at least `r` less the
/// first bound on the miss, and at least zero.
fn tube_miss<S: geom_core::Arithmetic>(f: S, outer: S, minor: S) -> S {
    let first = f / (minor * outer);
    f / ((minor + (minor - first).max(S::integer(0))) * outer)
}

/// The distance of an angle from the nearest point of `shift + pℤ`, `p`
/// the channel's own period ([`Surface::angle_periods`](geom::Surface::angle_periods)).
///
/// Sound at every scalar on its own terms: a lattice distance is
/// continuous in the angle and the same on either branch at a tie, so
/// the floor's pick never shows in it, and an `Interval` straddle widens
/// it but still encloses. Its readers (`projected_envelope`'s fidelity
/// terms) pass a deck offset (a whole number of turns, or a reflection's
/// zero) against a shift of 0 or π (the sphere's twin), all form-definite
/// constants at `Sym`, and add the distance to an envelope bound: no
/// identity reads it.
fn off_period<T: Real>(angle: T, shift: T, period: super::Period<T>) -> T {
    (angle - shift)
        .reduce_periodic_centred(period.length())
        .abs()
}

/// A `z` box's least and greatest `|z|`, the least zero where the box
/// straddles `z = 0`.
fn abs_z((z0, z1): (f64, f64)) -> (f64, f64) {
    let far = z0.abs().max(z1.abs());
    if z0 <= 0.0 && 0.0 <= z1 {
        (0.0, far)
    } else {
        (z0.abs().min(z1.abs()), far)
    }
}

/// Which of [`Meters::over`]'s conditions a positivity is asked of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lever {
    /// A divisor: the cone's or a torus's lever, or a sheet's `σ(M² − r²)`.
    Divisor,
    /// A sheet's side check, `r·ρ − |m − r|·|R|`.
    Side,
}

/// A chart's conversion between its canonical form's magnitude `|f|`
/// and the distance from it in metres ([`net_incidence`]'s list), at
/// scalar `S`: the twin's own scalars, and on a cone the [`Locus`] read
/// against.
///
/// `Sheet` is a spindle sheet's radius and an elliptic cylinder's, `S` where
/// one of the two may be held. At an uninhabited `Sheet` neither can be
/// ([`WholeMeters`]), and a match on one has no arm for them.
///
/// `Elliptic` is an elliptic cylinder read on its round image
/// ([`form_frame`]): `round` the image's radius, the longer semi-axis, and
/// `semi` the section's two. Its form is the image's, and so are the metres
/// [`Meters::over_at`] gives, which no length on the wall is longer than; a
/// part's come back to the wall by [`Meters::own_share`].
#[derive(Clone, Copy, Debug)]
pub(crate) enum Meters<S, Sheet = S> {
    Plane,
    Cylinder {
        radius: S,
    },
    Sphere {
        radius: S,
    },
    Spheroid {
        equatorial: S,
        polar: S,
    },
    Cone {
        radius: S,
        sin: S,
        cos: S,
        locus: Locus,
    },
    Torus {
        major: S,
        minor: S,
    },
    Spindle {
        major: Sheet,
        minor: Sheet,
    },
    Elliptic {
        round: Sheet,
        semi: [Sheet; 2],
    },
}

/// [`Meters`] of a surface whose form is its own: a plane, cylinder, sphere,
/// spheroid, cone or torus, and never a spindle's sheet or an elliptic
/// cylinder.
pub(crate) type WholeMeters<S> = Meters<S, core::convert::Infallible>;

impl<S, Sheet> Meters<S, Sheet> {
    /// These with a sheet's radii, or an elliptic cylinder's, read by
    /// `radius`: refused as `radius` refuses, and every other kind as it is.
    fn with_sheet<To, E>(
        self,
        radius: impl Fn(Sheet) -> Result<To, E>,
    ) -> Result<Meters<S, To>, E> {
        Ok(match self {
            Self::Plane => Meters::Plane,
            Self::Cylinder { radius } => Meters::Cylinder { radius },
            Self::Sphere { radius } => Meters::Sphere { radius },
            Self::Spheroid { equatorial, polar } => Meters::Spheroid { equatorial, polar },
            Self::Cone {
                radius,
                sin,
                cos,
                locus,
            } => Meters::Cone {
                radius,
                sin,
                cos,
                locus,
            },
            Self::Torus { major, minor } => Meters::Torus { major, minor },
            Self::Spindle { major, minor } => Meters::Spindle {
                major: radius(major)?,
                minor: radius(minor)?,
            },
            Self::Elliptic {
                round,
                semi: [a, b],
            } => Meters::Elliptic {
                round: radius(round)?,
                semi: [radius(a)?, radius(b)?],
            },
        })
    }
}

impl<S> WholeMeters<S> {
    /// These, where a sheet's or an elliptic cylinder's could be held too.
    pub(crate) fn meters(self) -> Meters<S> {
        let Ok::<_, core::convert::Infallible>(meters) = self.with_sheet(|never| match never {});
        meters
    }
}

impl<S: geom_core::Arithmetic> Meters<S> {
    /// **The axial floor of a part of a cone** whose `z` ranges over
    /// `(z0, z1)`, the least of `σw` on a nappe of sign `σ` and of `|w|` on
    /// the double cone, `w` the axial part ([`cone_axial`]); `0` off a
    /// cone, where nothing reads it.
    pub(crate) fn axial_floor(self, z: (S, S)) -> S {
        let zero = S::integer(0);
        let Self::Cone { locus, .. } = self else {
            return zero;
        };
        match locus {
            Locus::Nappe(nappe) => upright(self.axial(z), nappe).0,
            Locus::Carrier => {
                let (low, high) = self.axial(z);
                low.max(-high).max(zero)
            }
        }
    }

    /// The axial parts at a part's two heights, in their order; `0` off a
    /// cone.
    fn axial(self, (z0, z1): (S, S)) -> (S, S) {
        match self {
            Self::Cone {
                radius, sin, cos, ..
            } => {
                let at = |z| cone_axial(ConeShape { radius, sin, cos }, z);
                (at(z0), at(z1))
            }
            _ => (S::integer(0), S::integer(0)),
        }
    }

    /// The height above a cone's apex of the height `z` in its frame;
    /// `None` off a cone. For a reading of the apex itself ([`axis_run`]);
    /// [`geom::Cone::above_apex`] is a stored cone's.
    pub(crate) fn above_apex(self, z: S) -> Option<S> {
        match self {
            Self::Cone {
                radius, sin, cos, ..
            } => Some(z + axis_run(ConeShape { radius, sin, cos })),
            _ => None,
        }
    }

    /// An upper bound in metres on the distance of a part whose `|f|` is
    /// at most `f`, whose `ρ` is at least `rho` and, on a cone, whose axial
    /// floor is at least `axial` ([`Self::axial_floor`], read there alone).
    /// Each lever it divides by is
    /// `positive`'s answer on it first, since the division needs it
    /// positive: on a cone `ρ cos α + axial`, on a torus
    /// `(ρ + R)² − r²` through the length `ρ + R − r` that carries its
    /// sign. A sheet's reading needs both ends of its part's `ρ` and
    /// `|z|`, and is [`Self::over`]'s, in certification arithmetic: no
    /// other reader is handed a sheet.
    pub(crate) fn over_at<E>(
        self,
        f: S,
        rho: S,
        axial: S,
        positive: impl Fn(S) -> Result<S, E>,
    ) -> Result<S, E> {
        Ok(match self {
            Self::Plane => f,
            Self::Cylinder { radius }
            | Self::Sphere { radius }
            | Self::Elliptic { round: radius, .. } => f / (radius + rho.max(radius - f / radius)),
            // `|f|` is the sphere's of radius `a` at the point with its
            // height scaled by `a/c`, whose `|ξ|` is no less than `ρ`
            // either. Scaling heights back by `c/a` takes that sphere to
            // the spheroid, and no length to more than `max(1, c/a)` of it.
            Self::Spheroid { equatorial, polar } => {
                f / (equatorial + rho.max(equatorial - f / equatorial))
                    * (equatorial.max(polar) / equatorial)
            }
            Self::Cone { cos, .. } => f / positive(rho * cos + axial)?,
            // The divisor is the area `(ρ + R)² − r²`; its sign is the
            // length `ρ + R − r`'s (`ρ + R + r > 0`), which is what is
            // decided, so a positive lever reads positive at every scale.
            Self::Torus { major, minor } => {
                positive(rho + major - minor)?;
                tube_miss(f, (rho + major).powi(2) - minor.powi(2), minor)
            }
            Self::Spindle { .. } => {
                unreachable!("a sheet is read in certification arithmetic alone")
            }
        })
    }
}

impl<S: Copy> Meters<S> {
    /// These with every scalar read by `read`.
    fn map<To>(self, read: impl Fn(S) -> To) -> Meters<To> {
        match self {
            Self::Plane => Meters::Plane,
            Self::Cylinder { radius } => Meters::Cylinder {
                radius: read(radius),
            },
            Self::Sphere { radius } => Meters::Sphere {
                radius: read(radius),
            },
            Self::Spheroid { equatorial, polar } => Meters::Spheroid {
                equatorial: read(equatorial),
                polar: read(polar),
            },
            Self::Cone {
                radius,
                sin,
                cos,
                locus,
            } => Meters::Cone {
                radius: read(radius),
                sin: read(sin),
                cos: read(cos),
                locus,
            },
            Self::Torus { major, minor } => Meters::Torus {
                major: read(major),
                minor: read(minor),
            },
            Self::Spindle { major, minor } => Meters::Spindle {
                major: read(major),
                minor: read(minor),
            },
            Self::Elliptic { round, semi } => Meters::Elliptic {
                round: read(round),
                semi: semi.map(read),
            },
        }
    }
}

impl<S: Real> Meters<S> {
    /// These as a whole surface's; `None` for a sheet's and an elliptic
    /// cylinder's.
    pub(crate) fn whole(self) -> Option<WholeMeters<S>> {
        self.with_sheet(|_| Err(())).ok()
    }

    /// The conversion for `twin`, its scalars crossed into `S` by
    /// `cross`, on a cone against `locus`; `None` off an analytic chart. The
    /// cone's slope is crossed before its sine and cosine are taken, so at an
    /// enclosure `S` they enclose the stored slope's, never a lane scalar's
    /// rounding of them.
    pub(crate) fn of<U: Real>(
        twin: &Surface<U>,
        locus: Locus,
        cross: impl Fn(U) -> S,
    ) -> Option<Self> {
        Some(match *twin {
            Surface::Plane { .. } => Self::Plane,
            Surface::Cylinder { radius, .. } => Self::Cylinder {
                radius: cross(radius.get()),
            },
            Surface::Sphere { radius, .. } => Self::Sphere {
                radius: cross(radius.get()),
            },
            Surface::Cone(cone) => {
                let slope = cone.slope();
                let radius = cross(cone.radius());
                let (sin, cos) = crate::implicit::cone_sin_cos(slope, cross);
                Self::Cone {
                    radius,
                    sin,
                    cos,
                    locus,
                }
            }
            Surface::Torus { ring, .. } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                Self::Torus {
                    major: cross(major_radius),
                    minor: cross(minor_radius),
                }
            }
            Surface::Spindle { sheet, .. } => {
                let (major_radius, minor_radius) = sheet.radii();
                Self::Spindle {
                    major: cross(major_radius),
                    minor: cross(minor_radius),
                }
            }
            Surface::Spheroid { radii, .. } => Self::Spheroid {
                equatorial: cross(radii.equatorial_radius()),
                polar: cross(radii.polar_radius()),
            },
            Surface::EllipticCylinder { section, .. } => {
                let semi = [cross(section.semi_u()), cross(section.semi_v())];
                Self::Elliptic {
                    round: semi[0].max(semi[1]),
                    semi,
                }
            }
            Surface::Nurbs(_) | Surface::Approx(_) => return None,
        })
    }

    /// **The canonical form this converts**, its scalars this one's own:
    /// the one door from a [`Surface`] to a [`CanonicalSurface`]. A sheet's
    /// is its whole torus's, a wider zero set than the sheet, and an elliptic
    /// cylinder's is its round image's, read in [`form_frame`], so each
    /// caller that is handed one says what it does with it.
    pub(crate) fn form(self) -> CanonicalSurface<S> {
        match self {
            Self::Plane => CanonicalSurface::Plane,
            Self::Cylinder { radius } | Self::Elliptic { round: radius, .. } => {
                CanonicalSurface::Cylinder { radius }
            }
            Self::Sphere { radius } => CanonicalSurface::Sphere { radius },
            Self::Spheroid { equatorial, polar } => {
                CanonicalSurface::Spheroid { equatorial, polar }
            }
            Self::Cone {
                radius, sin, cos, ..
            } => CanonicalSurface::Cone { radius, sin, cos },
            Self::Torus { major, minor } | Self::Spindle { major, minor } => {
                CanonicalSurface::Torus { major, minor }
            }
        }
    }

    /// At a point `p` of the chart's frame, a factor with
    /// `|f(p)| ≤ d(p) · divisor(p)`, `d(p)` the point's distance from the
    /// form's zero set, so that `|f(p)|` over an upper bound on the
    /// divisor bounds that distance from below. It is a factor at `p`
    /// itself, not a bound along a path to the zero set. On the cylinder
    /// and the sphere it is exact: `|f|` is `|ρ − R|·(ρ + R)` and
    /// `||p| − r|·(|p| + r)`. On the torus `f = (m² − r²)(M² − r²)`, with
    /// `m = √((ρ − R)² + z²)` and `M = √((ρ + R)² + z²)` the distances
    /// from the meridian plane's two tube circles, and the zero set's
    /// distance is `min(|m − r|, |M − r|)`. Since
    /// `|f| = |m − r|·(m + r)·|M² − r²| = |M − r|·(M + r)·|m² − r²|`, `|f|`
    /// is at most that distance times
    /// `max((m + r)·|M² − r²|, (M + r)·|m² − r²|)`, with equality where
    /// the larger term is the one matching the nearer circle. On the cone
    /// `|f|` is `|ρ cos α − w|·|ρ cos α + w|`, `w` the axial part
    /// ([`cone_axial`]): the distances
    /// from the two generator lines of the meridian plane, the nearer of
    /// which is the double cone's distance, and the other is at most
    /// `ρ cos α + |w|`. An elliptic cylinder's is its image's times the
    /// most that its section is stretched, which a distance on the image is
    /// at most of the wall's. Each surface lies in its form's zero set, so
    /// it is no nearer than that set.
    ///
    /// On the spheroid `|f| = |s − a|·(s + a)`, `s` the distance from the
    /// centre once heights are scaled by `a/c`, and `|s − a|` is the
    /// distance from the sphere that scaling takes the spheroid to, at most
    /// `max(1, a/c)` times the distance from the spheroid.
    pub(crate) fn divisor(self, p: Vec3<S>) -> S {
        let rho = (p.x.powi(2) + p.y.powi(2)).sqrt();
        match self {
            Self::Plane => S::one(),
            Self::Cylinder { radius } => rho + radius,
            Self::Elliptic {
                round,
                semi: [a, b],
            } => (rho + round) * (round / a.min(b)),
            Self::Sphere { radius } => (p.x.powi(2) + p.y.powi(2) + p.z.powi(2)).sqrt() + radius,
            Self::Spheroid { equatorial, polar } => {
                let squash = equatorial / polar;
                let s = (p.x.powi(2) + p.y.powi(2) + (p.z * squash).powi(2)).sqrt();
                (s + equatorial) * S::one().max(squash)
            }
            Self::Cone {
                radius, sin, cos, ..
            } => rho * cos + cone_axial(ConeShape { radius, sin, cos }, p.z).abs(),
            Self::Torus { major, minor } | Self::Spindle { major, minor, .. } => {
                let (near, far) = (
                    (rho - major).powi(2) + p.z.powi(2),
                    (rho + major).powi(2) + p.z.powi(2),
                );
                let by_far = (near.sqrt() + minor) * (far - minor.powi(2)).abs();
                let by_near = (far.sqrt() + minor) * (near - minor.powi(2)).abs();
                by_far.max(by_near)
            }
        }
    }
}

/// A certified lower bound in metres on the distance from the chart at
/// a point `at` of its frame where the form's value is enclosed by
/// `value`: `|f|`'s lower end over the upper end of
/// [`Meters::divisor`] there, rounded down; `0` where either end is not
/// certified or not positive. An elliptic cylinder's is read by the wall's
/// own gradient there ([`crate::implicit::elliptic_reach`]), the distance to
/// first order wherever round the section `at` is.
pub(crate) fn distance_floor(
    meters: Meters<geom_core::Interval>,
    value: geom_core::Interval,
    at: Vec3<geom_core::Interval>,
) -> f64 {
    use geom_core::{Bounds, Interval};
    let f = crate::ssi::enclose::zero_free_lower_bound(value);
    if let Meters::Elliptic {
        round,
        semi: [a, b],
    } = meters
    {
        // `G = f/2R²` of the wall's own point, whose gradient has the
        // components `X/(R·a)` and `Y/(R·b)`.
        let slope2 = (at.x / (round * a)).powi(2) + (at.y / (round * b)).powi(2);
        let twice = point(f) / round.powi(2);
        return crate::implicit::elliptic_reach(twice, slope2, a.min(b))
            .ends()
            .filter(|_| f > 0.0)
            .map_or(0.0, |floor| floor.lo().max(0.0));
    }
    let Some(divisor) = meters.divisor(at).abs().ends() else {
        return 0.0;
    };
    let divisor = divisor.hi();
    if f > 0.0 && divisor.is_finite() && divisor > 0.0 {
        let floor = Interval::from_bounds(f, f) / Interval::from_bounds(divisor, divisor);
        floor.ends().map_or(0.0, |floor| floor.lo().max(0.0))
    } else {
        0.0
    }
}

/// The parts of a hull a window `[t0, t1]` reads, and the breaks
/// certainly inside it.
pub(crate) struct Window {
    /// The parts it overlaps, located on the parts' own breaks: the
    /// lower end as a point locates (a break it sits on reads as the
    /// part starting there), the upper end on the mirrored breaks (a
    /// break it sits on reads as the part ending there), so a part that
    /// meets the interval at one end point alone is not read.
    pub(crate) parts: core::ops::RangeInclusive<usize>,
    /// The breaks, by index, past every part the lower end may lie in
    /// and before every part the upper end may: each lies in `[t0, t1]`
    /// at every value the window's brackets stand for.
    pub(crate) inside: core::ops::RangeInclusive<usize>,
}

/// The [`Window`] of `[t0, t1]` on `hull`'s parts.
///
/// # Errors
///
/// [`PcurveCertifyError::ImageMismatch`] for a hull with no part or a
/// poison end.
pub(crate) fn window_of<T: Decide>(
    hull: &ProjectedHull,
    (t0, t1): (T, T),
) -> Result<Window, PcurveCertifyError> {
    let refuse = |why| PcurveCertifyError::ImageMismatch {
        image: PcurveKind::Projected,
        why,
    };
    let Some(last) = hull.spans.last() else {
        return Err(refuse("the net has no knot span"));
    };
    let bounds: Vec<f64> = hull
        .spans
        .iter()
        .map(|s| s.range.0)
        .chain([last.range.1])
        .collect();
    let mirrored: Vec<f64> = bounds.iter().rev().map(|&x| -x).collect();
    let n = hull.spans.len();
    let (parts, mirrored) = (breaks_vector(&bounds), breaks_vector(&mirrored));
    let (Some(lower), Some(upper)) = (
        t0.locate_spans(&parts),
        (T::zero() - t1).locate_spans(&mirrored),
    ) else {
        return Err(refuse("an end of the window is poison and meets no part"));
    };
    Ok(Window {
        parts: (lower.first.index() - 1).min(n - upper.last.index())
            ..=(lower.last.index() - 1).max(n - upper.first.index()),
        inside: lower.last.index()..=n - upper.last.index(),
    })
}

/// The halvings of an apex end span [`apex_cuts`] spends at most.
// work-bound: cap — the envelope at the apex is wider than more would leave it, and one past the band refuses
const APEX_GRADE: u32 = 60;

/// The share of the band's zero an apex part's reach is cut down to by
/// [`apex_cuts`]' schedule: the part is then bounded whole
/// ([`apex_reading`]).
///
/// **The share is the envelope of every apex edge, not a schedule
/// alone.** The apex part's whole bound is about `2.4·R` (`|v_P| + R`,
/// `R` its reach, under the share of the zero), which a true apex end's
/// carrier stands nowhere near (its miss there is rounding, about
/// `1e-16`), and every other term of these edges' envelopes reads far
/// less, so each such edge reports an envelope set by the share and the
/// part's reach whatever its true error. Measured: `0.14` to `0.29` band
/// zeros on `apex_end_rows`' 108 carriers at ε 1e-9 and 1e-12 (`1.4e-10`
/// to `2.9e-10` at 1e-9); up to `0.50·ε` at 1e-9 and `0.86·ε` at 1e-12 on
/// nets of one to four spans, and `0.93·ε` to `0.998·ε` on weights `100ⁱ`
/// at a scale of `300` (the PR 9745 confirming review's probe), so on
/// those an apex edge's envelope stands near the band's edge. The share
/// is not derived. A smaller one reports a
/// smaller envelope, linearly (measured by the PR 9745 review on those
/// carriers under the earlier speed-bound schedule, which graded past
/// the share: `3.8e-13` to `5.7e-13` at `1/1024`, `4.8e-11` to `7.3e-11`
/// at `1/8`, `3.8e-10` to `5.9e-10` at `1`, and `1e-22` to `3e-15` with
/// the apex bound zeroed, every share from `1/1024` to `1` certifying
/// all of them at ε 1e-9 and 1e-12), at the cost of more halvings
/// ([`APEX_GRADE`]) and of the knots' float resolution ([`apex_cuts`]);
/// `1/8` leaves the rest of the band about three quarters of the zero.
const APEX_SHARE: f64 = 1.0 / 8.0;

/// **The cuts that grade a net's apex end spans toward the apex**, for
/// check 4 of an image with an apex end (module docs, "An end on the
/// apex"): each end span `[a, b]` is cut at `a + (b − a)·2⁻ʲ`
/// (leaving; `b − (b − a)·2⁻ʲ` arriving), `j = 1…J`, `J` the first
/// halving at which the apex part's reach off its own controls (their
/// farthest from the apex control `Q_e`, which bounds the part's points'
/// by the convex hull, its weights positive) reads under
/// [`APEX_SHARE`] of the band's zero, and at most [`APEX_GRADE`]. (A
/// Bernstein speed bound times the length share, `n·max|Qᵢ − Q_e|` times
/// the weight ratio, over-reads the reach by that ratio on a rational
/// span: on weights `3ⁱ` of degree 4 it graded the apex part `81` times
/// past its share, so at ε 1e-12 on the turned cone the part after it
/// stood within its coordinates' rounding of the axis and its floor
/// escalated, the fix pass's two-span row.) The
/// graded parts each keep their `|v|`-over-`ρ` ratio near the ruling's,
/// so the parts past the apex part read their levers and Lipschitz
/// bounds as any part off the axis does. A schedule: the bounds are
/// read in certification arithmetic on whatever parts it gives, and an
/// estimate that falls short only makes the envelope refuse. Empty off
/// an image with an apex end.
///
/// **On a knot domain far from zero the halvings reach the knots' float
/// resolution first**: a cut that would not fall strictly inside the
/// span ends the grading there, so the cuts stay distinct, and the apex
/// part keeps the reach it has. Where that reach's whole bound is past
/// the band, check 4 refuses at its incidence term at the apex part
/// ([`PcurveCheck::EnvelopeTerm`], [`EnvelopeTerm::Incidence`]), which
/// the mint reads as the envelope's gap: the ordinary incidence refusal,
/// naming no reason of its own, since no arm of the refusal vocabulary
/// says "the knots ran out of resolution" (measured: a net leaving the apex
/// on the domain `[10⁹, 10⁹ + 1]`, `apex_end_rows`); a reading of the
/// parts relative to the span's start is filed
/// (`work/sectcone/an-apex-end-span-on-a-knot-domain-far-from-zero-cannot-be-graded-under-the-band.md`).
fn apex_cuts<T: Decide>(
    image: &ProjectedImage<T>,
    twin_net: &NurbsCurve3<T>,
    band: Band,
) -> Vec<f64> {
    let mut cuts = Vec::new();
    let stated = image.ends.stated;
    // The end spans the image cached off its stored net, whose knots the
    // twin's net shares (it is the same net read in the twin's frame).
    let Some((d0, d1)) = held_domain(twin_net) else {
        return cuts;
    };
    for (on, leaves) in [(stated.start, true), (stated.end, false)] {
        if !on {
            continue;
        }
        let at = if leaves { d0 } else { d1 };
        let Some(end) = image.ends.holding((at, at)) else {
            continue;
        };
        let (a, b) = end.span;
        // The part's reach off its own controls: their farthest from the
        // apex control (the convex hull's, the weights positive), read at
        // its bracket's upper end; `None` where it reads none.
        let reach = |part: (f64, f64)| {
            let q = piece_controls(twin_net, ParamRange::new(part.0, part.1)?);
            let e = if leaves { q.first()? } else { q.last()? }.0;
            q.iter().try_fold(0.0_f64, |far, (c, _)| {
                (*c - e)
                    .norm()
                    .structure_ends()
                    .map(geom_core::Ends::pair)
                    .map(|(_, hi)| far.max(hi.abs()))
            })
        };
        let target = band.zero() * APEX_SHARE;
        for j in 1..=APEX_GRADE {
            let share = 0.5_f64.powi(i32::try_from(j).unwrap_or(i32::MAX));
            let cut = if leaves {
                a + (b - a) * share
            } else {
                b - (b - a) * share
            };
            if !(a < cut && cut < b) {
                break;
            }
            cuts.push(cut);
            let part = if leaves { (a, cut) } else { (cut, b) };
            if reach(part).is_some_and(|r| r <= target) {
                break;
            }
        }
    }
    cuts
}

/// The halvings [`axis_cuts`] spends at most on a part: it stops there
/// and the envelope refuses, as it does with no cuts.
// work-bound: cap — the part is left uncut and the envelope refuses over it, as it does with no cuts
const AXIS_GRADE: u32 = 12;

/// **The cuts that keep a cone net's parts off the axis**, for check 4 of
/// an image with no apex end: each knot span is read in the `each` parts
/// the envelope reads it in, and one whose floor on `ρ`
/// ([`part_floors`]) is under half of what its nearer end stands off the
/// axis is cut in half, and so on, at most [`AXIS_GRADE`] times. A
/// section that passes the apex close by is as narrow there as it stands
/// off, while its parts are as long as its far end asks: a box on one
/// then holds the axis though the curve does not, and neither the lever
/// nor the Lipschitz bound can be read on it. A schedule, as
/// [`apex_cuts`] is: it changes no bound.
fn axis_cuts<T: Decide>(twin_net: &NurbsCurve3<T>, each: usize) -> Vec<f64> {
    let mut cuts = Vec::new();
    let Some(breaks) = (twin_net.knot_values().breakpoints())
        .map(held_point)
        .collect::<Option<Vec<f64>>>()
    else {
        return cuts;
    };
    let near_axis = |(a, b): (f64, f64)| {
        ParamRange::new(a, b).is_some_and(|part| {
            let q = piece_controls(twin_net, part);
            let (boxed, support, ..) = part_floors(&q);
            let off = |c: Vec3<T>| (c.x.powi(2) + c.y.powi(2)).sqrt();
            let ends = off(q[0].0).min(off(q[q.len() - 1].0));
            let short = |x: T| ((x + x - ends).structure_ends()).is_none_or(|e| e.pair().0 < 0.0);
            short(boxed) && short(support)
        })
    };
    let share = |(a, b): (f64, f64), i: usize| {
        #[allow(clippy::cast_precision_loss)]
        let f = i as f64 / each as f64;
        a + (b - a) * f
    };
    for w in breaks.windows(2) {
        let span = (w[0], w[1]);
        for i in 0..each {
            let mut held = vec![((share(span, i), share(span, i + 1)), 0)];
            while let Some((part, depth)) = held.pop() {
                let mid = geom::bracket_mid(part);
                if depth == AXIS_GRADE || !(part.0 < mid && mid < part.1) || !near_axis(part) {
                    continue;
                }
                cuts.extend(
                    [part.0, mid, part.1]
                        .into_iter()
                        .filter(|&t| w[0] < t && t < w[1]),
                );
                held.extend([((part.0, mid), depth + 1), ((mid, part.1), depth + 1)]);
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    cuts
}

/// A part's reach from the apex of the cone `(r, sin α, cos α)`,
/// `√(ρ_max² + h_max²)`, `h` its points' distance from the apex's plane:
/// the farthest its points are from the apex.
fn part_reach_of<T: Real>(span: &SpanHull, cone: ConeShape<Held<T>>) -> Held<T> {
    // Not at file level, where its names are ambiguous with `Real`'s at `Interval`.
    use geom_core::Arithmetic as _;
    let run = axis_run(cone);
    let above = |z: f64| (Held::bound(z) + run).abs();
    let (rho_hi, far) = (
        Held::bound(span.rho_hi),
        above(span.z.0).max(above(span.z.1)),
    );
    (rho_hi.powi(2) + far.powi(2)).sqrt()
}

/// [`apex_cuts`], for the rows.
#[cfg(test)]
pub(super) fn apex_cuts_for_rows<T: Decide>(
    image: &ProjectedImage<T>,
    twin_net: &NurbsCurve3<T>,
    band: Band,
) -> Vec<f64> {
    apex_cuts(image, twin_net, band)
}

/// [`apex_reading`] over a stored net equal to its twin, for the rows.
#[cfg(test)]
pub(super) fn apex_read_for_rows<T: Decide>(
    image: &ProjectedImage<T>,
    net: &NurbsCurve3<T>,
    hull: &ProjectedHull,
    window: (T, T),
    twin: &Surface<T>,
    band: Band,
) -> Result<ApexRead<T>, PcurveCertifyError> {
    apex_reading(image, (net, net), hull, window, twin, band)
}

/// What [`apex_reading`] reads of an image with an apex end.
pub(super) struct ApexRead<T: Real> {
    /// The apex parts' whole bound.
    pub(super) apex_part: Held<T>,
    /// The incidence of the parts off the apex.
    rest: Held<T>,
    /// The least radial floor of the stored carrier over the parts off
    /// the apex.
    rho_floor: Held<T>,
    /// The raw fidelity through the cone's Lipschitz bound, part by part
    /// off the apex: the largest `(1 + sin α·(|s| + d)/(ρ − d))·d`, `s` the
    /// slant from the apex, each
    /// part's `d` its own controls' gap from the twin's.
    fidelity: Held<T>,
    /// The pole term: how far reading the azimuth off `G` moves the
    /// image's point off `N(ξ)` on the parts off the apex.
    pub(super) pole: Held<T>,
}

impl<T: Real> ApexRead<T> {
    /// The parts' incidence, the apex parts' whole bound among them.
    fn incidence(&self) -> Held<T> {
        // Not at file level, where its names are ambiguous with `Real`'s at `Interval`.
        use geom_core::Arithmetic as _;
        self.apex_part.max(self.rest)
    }
}

/// The reason of a refusal where [`dropped_miss`] reads none.
const NOT_THE_NETS_END: &str =
    "an end of the image on the singular set is not the edge's end at the net's domain end";

/// **The most the radial terms a net image's azimuths drop come to**, `|q|`
/// of the module docs' "An end on the pole" and "An end on the apex": the
/// larger of the stated end controls' radial parts, zero at a true end on
/// the singular set. On an end span `q = Σ wₑ·Rₑ·Bₑ/W` over the ends it
/// drops, `W = Σ wᵢ·Bᵢ`, and every weight is positive (a net's
/// constructors ask it, `SplineError::NonPositiveWeight`), so the shares
/// `wₑ·Bₑ/W` are none negative and sum to at most one. `None` where a
/// stated end is not the end of `[t0, t1]` at the net's domain end, where
/// alone the end span's reduction is read.
fn dropped_miss<T: SpanLocate>(
    image: &ProjectedImage<T>,
    net: &NurbsCurve3<T>,
    span: (T, T),
) -> Option<T> {
    let stated = image.ends.stated;
    if net_ends_at_domain(net, span, stated) != stated {
        return None;
    }
    let controls = net.control();
    let ends = [
        (stated.start, controls[0]),
        (stated.end, controls[controls.len() - 1]),
    ];
    let miss = ends
        .into_iter()
        .filter(|&(on, _)| on)
        .fold(T::zero(), |m, (_, c)| {
            m.max(radial_of(c - Point3::origin()).norm())
        });
    Some(miss)
}

/// **Check 4's reading of a net image with an apex end** (module docs,
/// "An end on the apex"). The window's parts are read in two kinds.
///
/// - **An apex part**, the one ending (leaving: starting) at the apex
///   end, is bounded whole. On the orthonormal twin `Ŝ(u, v)` is at
///   distance `|s|` from the apex `ô` whatever `u` is, `s = v + r/sin α` its
///   slant from there, and the carrier
///   is at `|ξ̂ − ô|` from it, so `|Ŝ(P) − C| ≤ |s_P| + |ξ̂ − ô|`, with
///   `|s_P| ≤ |v_off| + |v_sign|·(R + d)·(|sin α| + |cos α|)` (`s = h cos α
///   + σρ sin α` at the stored point, `h` above the apex, within `d` of the
///   twin's) and `R`
///   the part's reach from the apex ([`part_reach_of`]) off its controls. The bound
///   reads no azimuth, so it holds for whichever `u` the image names
///   there. It is the Incidence term's share, beside the frame term the
///   envelope adds for `S` against `Ŝ`.
/// - **Every other part** reads its incidence as any net's does
///   ([`net_incidence_past`]), and its fidelity through the cone's
///   Lipschitz bound `1 + sin α·(|s|_max + d)/(ρ_min − d)`
///   (`sin α·|s|_max = ρ_max sin²α + |w|_max cos α`, `w` the axial part,
///   [`cone_axial`]), `ρ_min − d` decided positive, `d` the stored
///   net's distance from the twin's over the part's own controls. The image's azimuth there is `G`'s direction on an end
///   span and the carrier's radial elsewhere. On an end span `s·G/W =
///   r − q` with `q = w_e·R_e·B_e(s)/W(s)`, so `|q| ≤ |R_e|` ([`dropped_miss`]),
///   `R_e` the stored net's apex control's radial part (zero at a true
///   apex end, rounding there), and the image's point is within
///   `|s|·sin α·2|q|/ρ ≤ 2|q|·ratio` of `N(ξ)` (`ratio` the largest
///   `sin α·(|s|_max + d)/(ρ_min − d)`): the pole term, charged as fidelity.
///
/// # Errors
///
/// [`PcurveCertifyError::ImageMismatch`] where a stated apex end is not
/// the edge's end at the net's domain end, or an apex part's reach is
/// not certified; a part's floor not shown positive is undecided at the
/// fidelity term; and [`net_incidence_past`]'s.
#[allow(clippy::too_many_arguments)]
fn apex_reading<T: Decide>(
    image: &ProjectedImage<T>,
    (net, twin_net): (&NurbsCurve3<T>, &NurbsCurve3<T>),
    hull: &ProjectedHull,
    (t0, t1): (T, T),
    twin: &Surface<T>,
    band: Band,
) -> Result<ApexRead<T>, PcurveCertifyError> {
    // Not at file level, where its names are ambiguous with `Real`'s at `Interval`.
    use geom_core::Arithmetic as _;
    let refuse = |why| PcurveCertifyError::ImageMismatch {
        image: PcurveKind::Projected,
        why,
    };
    // The twin's own sine and cosine, as its metre conversion reads them.
    let (
        ProjectedChart::Cone { sin, cos, .. },
        Some(
            metres @ Meters::Cone {
                radius: twin_radius,
                sin: twin_sin,
                cos: twin_cos,
                ..
            },
        ),
    ) = (image.chart, Meters::of(twin, image.chart.locus(), |x| x))
    else {
        return Err(refuse(
            "an image with an apex end is a net's on a cone chart",
        ));
    };
    let Some((d0, d1)) = held_domain(net) else {
        return Err(refuse("the net's knot domain is not two points"));
    };
    let stated = image.ends.stated;
    let miss = dropped_miss(image, net, (t0, t1)).ok_or_else(|| refuse(NOT_THE_NETS_END))?;
    // The stored net's distance from the twin's over each part: the
    // largest gap of a control whose support meets the part (the
    // partition of unity), so a part by the apex reads its own controls'
    // rounding, not the far controls' ([`net_fidelity`]'s, part by part).
    let gaps: Vec<T> = net
        .control()
        .iter()
        .zip(twin_net.control())
        .map(|(q, p)| q.distance(*p))
        .collect();
    let knots: Vec<f64> = net
        .knot_values()
        .values()
        .iter()
        .map(|&k| held_point(k).unwrap_or(f64::NAN))
        .collect();
    let degree = net.knot_values().degree();
    // A NaN knot fails both comparisons, so its control is read wherever
    // its other end reaches; a support missing an end is read everywhere.
    let gap_over = |(a, b): (f64, f64)| {
        gaps.iter()
            .enumerate()
            .filter(|&(i, _)| !(knots[i] >= b || knots[i + degree + 1] <= a))
            .fold(T::zero(), |m, (_, &g)| m.max(g))
    };
    let window = window_of(hull, (t0, t1))?.parts;
    let apex: Vec<usize> = window
        .clone()
        .filter(|&j| {
            let (a, b) = hull.spans[j].range;
            (stated.start && a <= d0) || (stated.end && b >= d1)
        })
        .collect();
    // ---- The apex parts, bounded whole. ----
    let zero = Held::read(T::zero());
    let cone = ConeShape {
        radius: Held::read(twin_radius),
        sin: Held::read(twin_sin),
        cos: Held::read(twin_cos),
    };
    let mut apex_part = zero;
    for &j in &apex {
        let span = &hull.spans[j];
        if !(span.rho_hi.is_finite() && span.z.0.is_finite() && span.z.1.is_finite()) {
            return Err(refuse("an apex part's reach is not certified"));
        }
        let reach = part_reach_of::<T>(span, cone);
        let d = gap_over(span.range);
        let v = Held::read(image.v_off.abs())
            + Held::read(image.v_sign.abs())
                * (reach + Held::read(d))
                * Held::read(sin.abs() + cos.abs());
        apex_part = apex_part.max(v + reach);
    }
    // ---- The parts off the apex. ----
    let (rest, rho_floor) = net_incidence_past(
        hull,
        (t0, t1),
        image.chart.locus(),
        twin,
        gap_over((d0, d1)),
        band,
        &apex,
        Positivity::Sign,
    )?;
    let (s, c) = (Held::read(twin_sin.abs()), Held::read(twin_cos.abs()));
    let (mut ratio, mut fidelity) = (zero, zero);
    for j in window.filter(|j| !apex.contains(j)) {
        let span = &hull.spans[j];
        let d = Held::read(gap_over(span.range));
        let (rho_lo, rho_hi) = (Held::bound(span.rho_lo), Held::bound(span.rho_hi));
        let (low, high) = metres
            .map(Held::read)
            .axial((Held::bound(span.z.0), Held::bound(span.z.1)));
        let axial = low.abs().max(high.abs());
        // Decided by its sign alone, as the part's lever is.
        let floor = rho_lo - d;
        require_positive_read(
            Positivity::Sign,
            ProjectedRead::ApexFloor,
            floor,
            band,
            PcurveCheck::EnvelopeTerm(EnvelopeTerm::Fidelity),
            j,
            PcurveCertifyError::ResidualExceeded {
                check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::Fidelity),
                sample: u32::try_from(j).unwrap_or(u32::MAX),
            },
        )?;
        let part = (rho_hi * s.powi(2) + axial * c + d * s) / floor;
        ratio = ratio.max(part);
        fidelity = fidelity.max((Held::read(T::one()) + part) * d);
    }
    Ok(ApexRead {
        apex_part,
        rest,
        rho_floor,
        fidelity,
        pole: Held::read(T::from_f64(2.0) * miss) * ratio,
    })
}

/// Check 4's incidence of a net's re-derived twin over the parts of it the
/// window `[t0, t1]` overlaps (the edge's interval; a part past its ends
/// is not the edge's): per part, the canonical composite's bound `|f|`
/// converted to metres (module docs) on the floors of the twin's own
/// points, and the smallest radial floor of the stored carrier, `ρ_min`
/// of the twin less `d`, the stored net's distance from it (what the
/// Lipschitz bounds on the segment between the two read).
///
/// The conversions, with `D` the first bound below and the factor each
/// divides by a lower bound on the exact denominator of the distance:
///
/// - plane: `|f|` (metres already);
/// - cylinder: `|ρ − R| = |f| / (ρ + R)`, with `ρ ≥ max(ρ_min, R − D)`,
///   `D = |f|/R`;
/// - elliptic cylinder: the cylinder's on the round image, times the most
///   that a unit of it is on the wall over the part ([`Meters::own_share`]);
/// - sphere: `||ξ| − r| = |f| / (|ξ| + r)`, with
///   `|ξ| ≥ max(ρ_min, r − D)`, `D = |f|/r`;
/// - cone: `|ρ cos α − σw| = |f| / (ρ cos α + σw)`, `w` the axial part
///   ([`cone_axial`]), the
///   lever `ρ_min cos α + (σw)_min` (the twin's angle, the stored
///   nappe) decided positive;
/// - torus: `|m − r| = |f| / ((m + r)·((ρ + R)² + z² − r²))`, `m` the
///   distance to the tube's core, with `m ≥ max(0, r − D)` and the
///   second factor `≥ (ρ_min + R)² − r²`, `D = |f| / (r·((ρ_min + R)² − r²))`,
///   that lever decided positive (`|m − r|` bounds the distance on every
///   torus, ring, horn or spindle).
///
/// # Errors
///
/// [`PcurveCertifyError::ImageMismatch`] when no part meets the window,
/// or one that does has no certified composite bound or floor;
/// [`PcurveCertifyError::Escalated`] at the part for a cone's or a torus's
/// lever not shown positive.
pub(super) fn net_incidence<T: Decide>(
    hull: &ProjectedHull,
    window: (T, T),
    locus: Locus,
    twin: &Surface<T>,
    d: T,
    band: Band,
) -> Result<(Held<T>, Held<T>), PcurveCertifyError> {
    net_incidence_past(hull, window, locus, twin, d, band, &[], Positivity::Metres)
}

/// [`net_incidence`] over every part the window reads but those in
/// `skip`: the apex parts of an image with an apex end, which
/// [`apex_reading`] bounds whole. Each lever is decided positive under
/// `reading`, the image's ([`ProjectedImage::positivity`]): by its sign
/// alone on an image with an apex end, as its sectors are.
#[allow(clippy::too_many_arguments)]
fn net_incidence_past<T: Decide>(
    hull: &ProjectedHull,
    (t0, t1): (T, T),
    locus: Locus,
    twin: &Surface<T>,
    d: T,
    band: Band,
    skip: &[usize],
    reading: Positivity,
) -> Result<(Held<T>, Held<T>), PcurveCertifyError> {
    // Not at file level, where its names are ambiguous with `Real`'s at `Interval`.
    use geom_core::Arithmetic as _;
    let refuse = |why| PcurveCertifyError::ImageMismatch {
        image: PcurveKind::Projected,
        why,
    };
    let (zero, d) = (Held::read(T::zero()), Held::read(d));
    let mut incidence = zero;
    let mut rho_floor: Option<Held<T>> = None;
    let window = window_of(hull, (t0, t1))?.parts;
    let Some(meters) = Meters::of(twin, locus, |x| x) else {
        unreachable!("a projected chart is analytic")
    };
    let meters = meters.map(Held::read);
    for (j, span) in hull.spans.iter().enumerate() {
        if !window.contains(&j) || skip.contains(&j) {
            continue;
        }
        if !span.f_sup.is_finite() {
            return Err(refuse(
                "a knot span's canonical composite bound is not certified",
            ));
        }
        if !(span.rho_lo.is_finite()
            && span.rho_hi.is_finite()
            && span.z.0.is_finite()
            && span.z.1.is_finite())
        {
            return Err(refuse(
                "a knot span's radial or axial floor is not certified",
            ));
        }
        let rho = Held::bound(span.rho_lo);
        let floor = (rho - d).max(zero);
        rho_floor = Some(rho_floor.map_or(floor, |m| m.min(floor)));
        let f = Held::bound(span.f_sup);
        // Not [`Meters::part_bound`]: this reading is at the lane scalar
        // ([`Held`]), and decides each lever at the band, escalating where the
        // band cannot tell, where `part_bound` reads interval enclosures
        // and takes a lever positive only where its lower end is.
        let axial = meters.axial_floor((Held::bound(span.z.0), Held::bound(span.z.1)));
        let disp = meters.over_at(f, rho, axial, |lever| {
            require_positive_read(
                reading,
                ProjectedRead::Lever,
                lever,
                band,
                PcurveCheck::Sector,
                j,
                sector_refused(j, SectorChannel::Lever),
            )
        })?;
        let disp = match meters {
            Meters::Elliptic { .. } => disp * Held::bound(span.share),
            _ => disp,
        };
        incidence = incidence.max(disp);
    }
    let Some(rho_floor) = rho_floor else {
        return Err(refuse("no knot span of the net meets the edge's interval"));
    };
    Ok((incidence, rho_floor))
}

/// **How near a cylinder's axis a carrier comes that strays from the wall by
/// at most `missed`**, less a fidelity `d`: `radius − missed − d`. An elliptic
/// cylinder is read on its round image, `stretch` times across at the most, and
/// a miss on the wall is up to that much longer there.
pub(super) fn least_radial<T: Real>(
    (radius, stretch): (Held<T>, Option<Held<T>>),
    missed: Held<T>,
    d: Held<T>,
) -> Held<T> {
    let missed = stretch.map_or(missed, |stretch| missed * stretch);
    radius - missed - d
}

/// An elliptic cylinder's round image and the most that its section is
/// stretched to it; `None` for any other surface.
fn stretched_image<T: Real>(surface: &Surface<T>) -> Option<(Surface<T>, T)> {
    let Surface::EllipticCylinder { section, .. } = surface else {
        return None;
    };
    let wall = crate::RoundWall::of(surface)?;
    Some((wall.cylinder(), wall.radius / section.least()))
}

/// The stored net's distance from the twin's, control point for control
/// point: a bound on their distance at every parameter (the partition
/// of unity over one knot vector and one weight vector).
fn net_fidelity<T: Real>(net: &NurbsCurve3<T>, twin_net: &NurbsCurve3<T>) -> T {
    net.control()
        .iter()
        .zip(twin_net.control())
        .fold(T::zero(), |m, (q, p)| m.max(q.distance(*p)))
}

/// What limb 2's reader ([`crate::pcurve_cache::limb2_offset_sup`]) read
/// of a carrier's distance from a surface: bounds in metres, to decide
/// against and never to compute with at a scalar (`geom-core` README,
/// DL5.2).
#[derive(Debug)]
pub(crate) enum Offset {
    /// A certified upper bound on it over the edge's interval, and the
    /// stop that ended limb 2's rounds there.
    Bound(f64, crate::BoundStop),
    /// A certified lower bound on it at a break of the composite inside
    /// the edge's interval, past the band's zero, and the upper bound
    /// over the interval read on the same parts.
    Miss {
        floor: f64,
        bound: Result<f64, PcurveCertifyError>,
    },
}

/// The carrier's own size in the frame a round's composite read it in
/// ([`crate::carrier_net::CarrierNet::width`] and `extent`), in metres.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NetSize {
    /// The widest enclosure among the net's controls.
    pub(crate) width: f64,
    /// The diagonal of the net's control box.
    pub(crate) extent: f64,
}

/// [`Offset`] and the size of the net the rounds stopped on.
#[derive(Debug)]
pub(crate) struct OffsetRead {
    /// The reading.
    pub(crate) offset: Offset,
    /// The net it was read on.
    pub(crate) size: NetSize,
    /// Where the reading did not clear the band, on the carrier's
    /// parameter: on an [`Offset::Miss`] the break it stopped on, as a
    /// point, always the first entry; then every part whose bound does
    /// not clear. A selection of where a search refines, never a
    /// decision.
    pub(crate) uncleared: Vec<crate::ssi::certify::RefusedSpan>,
}

impl OffsetRead {
    /// The upper bound in metres; NaN where none was read, so a limb that
    /// decides it stalls.
    pub(crate) fn upper(&self) -> f64 {
        match self.offset {
            Offset::Bound(b, _) | Offset::Miss { bound: Ok(b), .. } => b,
            Offset::Miss { bound: Err(_), .. } => f64::NAN,
        }
    }

    /// The certified lower bound at the break the rounds stopped on, in
    /// metres; `0` where they stopped on the bound.
    pub(crate) fn floor(&self) -> f64 {
        match self.offset {
            Offset::Miss { floor, .. } => floor,
            Offset::Bound(..) => 0.0,
        }
    }
}

/// Limb 2's rounds over a carrier's composite, read on the parts the
/// edge's `window` overlaps: `hull` composes the carrier's twin with
/// its parts cut at a round's breaks and says the size of the net it
/// read, and the rounds halve as
/// [`crate::pcurve_cache::limb2_offset_sup`]'s docs say, until the
/// bound clears, a break's value lies past the band, or the crate's
/// stop rule ends them ([`crate::ssi::certify::subdivide`]); the read
/// says which ([`Offset::Bound`]). The bound is the parts' own reading
/// ([`round_bound`]) on the round they stopped on.
pub(crate) fn offset_rounds<T: Decide>(
    hull: impl Fn(&[f64]) -> Result<(ProjectedHull, NetSize), PcurveCertifyError>,
    window: (T, T),
    band: Band,
) -> Result<OffsetRead, PcurveCertifyError> {
    use crate::ssi::certify::{Subdivided, subdivide};
    let round = |cuts: &[f64]| {
        let (hull, size) = hull(cuts)?;
        read_round(hull, size, window)
    };
    let (hull, at, offset) = match subdivide(round, band)? {
        Subdivided::Bound(hull, stop) => {
            let bound = round_bound(&hull)?;
            (hull, None, Offset::Bound(bound, stop))
        }
        Subdivided::Value { hull, at, floor } => {
            let bound = round_bound(&hull);
            (hull, Some(at), Offset::Miss { floor, bound })
        }
    };
    let mut uncleared: Vec<_> = at
        .map(|at| crate::ssi::certify::RefusedSpan { lo: at, hi: at })
        .into_iter()
        .collect();
    hull.uncleared(band, &mut uncleared);
    Ok(OffsetRead {
        offset,
        size: hull.data.1,
        uncleared,
    })
}

/// **Limb 2 on one composite, where it clears** — the first round of
/// [`offset_rounds`] alone: `Some` with the reading [`offset_rounds`]
/// gives a round that clears the band; `None` where the bound does not
/// clear, so the caller's full rounds decide.
///
/// # Errors
///
/// As [`read_round`].
pub(crate) fn offset_cleared<T: Decide>(
    hull: ProjectedHull,
    size: NetSize,
    window: (T, T),
    band: Band,
) -> Result<Option<OffsetRead>, PcurveCertifyError> {
    let round = read_round(hull, size, window)?;
    if !crate::ssi::certify::clears(round.sup, band) {
        return Ok(None);
    }
    Ok(Some(OffsetRead {
        offset: Offset::Bound(round.sup, crate::BoundStop::Cleared),
        size,
        uncleared: Vec::new(),
    }))
}

/// A round's bound, the greatest of its parts' ([`SpanHull::meters`]).
///
/// Inside the session box no lever refuses here. A cone's part and a
/// sheet's always read ([`Meters::certified`]), and a torus's lever is
/// `ρ + R − r` with `ρ ≥ 0` and `R − r` decided positive where the ring
/// was minted ([`geom::RingTorus`]).
///
/// # Errors
///
/// [`PcurveCertifyError::ImageMismatch`] where a part has no finite
/// bound: its composite did not certify (a control that is no certified
/// enclosure, NaN), or its reading overflowed. Beyond the session box a
/// torus's lever ends here too, where the hole is an ulp or two of the
/// tube's radius wide: the mint decides the rounded `R − r`, and the
/// lever's outward-rounded enclosure is not certified positive. The
/// refusal's words name the composite there, and the cause is the lever.
fn round_bound(
    round: &crate::ssi::certify::Hull<(ProjectedHull, NetSize)>,
) -> Result<f64, PcurveCertifyError> {
    if round.sup.is_finite() {
        return Ok(round.sup);
    }
    Err(PcurveCertifyError::ImageMismatch {
        image: PcurveKind::Projected,
        why: "a knot span's canonical composite bound is not certified",
    })
}

/// One round of limb 2 read on the parts `window` overlaps: its bound,
/// its breaks and floors there, and its work over the whole composite.
fn read_round<T: Decide>(
    hull: ProjectedHull,
    size: NetSize,
    window: (T, T),
) -> Result<crate::ssi::certify::Hull<(ProjectedHull, NetSize)>, PcurveCertifyError> {
    use crate::ssi::certify::Hull;
    let Window { parts, inside } = window_of(&hull, window)?;
    let read = &hull.spans[parts.clone()];
    let spans: Vec<f64> = read.iter().map(|s| s.meters).collect();
    let floor = |k: usize| {
        if !inside.contains(&k) {
            return 0.0;
        }
        let before = k.checked_sub(1).and_then(|i| hull.spans.get(i));
        let after = hull.spans.get(k);
        before
            .map_or(0.0, |s| s.floors.1)
            .max(after.map_or(0.0, |s| s.floors.0))
    };
    Ok(Hull {
        // A refused part refuses the bound.
        sup: spans.iter().copied().fold(0.0, crate::carrier_net::widest),
        breaks: read
            .iter()
            .map(|s| s.range.0)
            .chain(read.last().map(|s| s.range.1))
            .collect(),
        floors: (*parts.start()..=*parts.end() + 1).map(floor).collect(),
        spans,
        // The composite reads the whole carrier, whatever the
        // window reads.
        work: hull.spans.len(),
        data: (hull, size),
    })
}

/// **The sup of `|f|` along a segment for a chart's quadratic form**
/// `f = Q(q) − c`, `Q` a quadratic form, from `f0 = f(q0)`, `f1 = f(q1)`
/// and `chord = Q(q1 − q0)`: along the segment `f` is a quadratic in the
/// segment's parameter whose Bernstein coefficients are `f0`, `f1` and
/// the middle one `B(q0, q1) − c = (f0 + f1 − chord)/2` (`B` the form's
/// polar), so `|f|` is at most their largest magnitude, plus the
/// rounding the three carry ([`geom_core::rounding_charge`] of `terms`,
/// a bound on every magnitude they are built from). Every operation is
/// outward-rounded at `Interval`.
fn segment_form_sup<T: Real>(f0: T, f1: T, chord: T, terms: T) -> T {
    let middle = (f0 + f1 - chord) * T::from_f64(0.5);
    let big = f0.abs().max(f1.abs()).max(middle.abs());
    #[cfg(test)]
    let big = super::mutants::segment_form_ends(f0, f1, middle).unwrap_or(big);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    big + geom_core::rounding_charge(terms)
}

/// **The sup of the distance from a cylinder of radius `r` (in its own
/// canonical frame, axis `z`) of the segment from `q0` to `q1`**: the
/// line's incidence term. The cylinder's form `f = ρ² − r²`, written
/// `(ρ − r)(ρ + r)` at the ends, with `Q` the `x`, `y` square, is bounded
/// by [`segment_form_sup`] at `F`. Then `|ρ − r| = |f|/(ρ + r)` with
/// `ρ ≥ r − F/r`, the cylinder's metre conversion ([`Meters::over_at`]) with
/// no floor on `ρ`. The bound holds for every segment whose ends lie in
/// the enclosures `q0`, `q1`.
pub(crate) fn line_off_cylinder_sup<T: Real>(q0: Vec3<T>, q1: Vec3<T>, r: T) -> T {
    let radial_sq = |q: Vec3<T>| q.x.powi(2) + q.y.powi(2);
    let form = |q: Vec3<T>| {
        let rho = radial_sq(q).sqrt();
        (rho - r) * (rho + r)
    };
    let chord = (q1.x - q0.x).powi(2) + (q1.y - q0.y).powi(2);
    let terms = radial_sq(q0) + radial_sq(q1) + r.powi(2) + chord;
    let big = segment_form_sup(form(q0), form(q1), chord, terms);
    let Ok(sup) = Meters::Cylinder { radius: r }.over_at(big, T::zero(), T::zero(), |x| {
        Ok::<T, core::convert::Infallible>(x)
    });
    sup
}

/// **A bound on the cone's form `|f|` along the segment from `q0` to
/// `q1`** (in its canonical frame, held point at the origin, axis `z`),
/// its radius there and the
/// half-angle's `sin α` and `cos α` given: `f = ρ²·cos²α − w²`, `w` the
/// axial part ([`cone_axial`]),
/// written `(ρ cos α − w)(ρ cos α + w)` at the ends, bounded
/// by [`segment_form_sup`]. The projected row converts it to metres on
/// its own floors ([`Meters::over_at`]).
pub(crate) fn line_off_cone_form<T: Real>(
    q0: Vec3<T>,
    q1: Vec3<T>,
    cone @ ConeShape { radius, sin, cos }: ConeShape<T>,
) -> T {
    let form = |q: Vec3<T>| {
        let rho = (q.x.powi(2) + q.y.powi(2)).sqrt();
        let axial = cone_axial(cone, q.z);
        (rho * cos - axial) * (rho * cos + axial)
    };
    let dq = q1 - q0;
    let chord = (dq.x.powi(2) + dq.y.powi(2)) * cos.powi(2) - dq.z.powi(2) * sin.powi(2);
    let terms = q0.norm_squared() + q1.norm_squared() + dq.norm_squared() + radius.powi(2);
    segment_form_sup(form(q0), form(q1), chord, terms)
}

/// The stored carrier's radial floor and axial range over the pieces
/// `met` of `[t0, t1]`, read off each piece's box, each piece's sector
/// (its azimuth, and on a torus its tube channel) decided first; with
/// the piece the floor is read at.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: which piece a refusal names, the floor itself taken over all of them (ledger row F89)"
)]
fn met_floors<T: Decide>(
    image: &ProjectedImage<T>,
    met: &[usize],
    (t0, t1): (T, T),
    band: Band,
) -> Result<(T, (T, T), usize), PcurveCertifyError> {
    let mut floors: Option<(T, (T, T), usize)> = None;
    for &k in met {
        let b = image.frame_box(k, t0, t1);
        holds(Margin::of(b.x.0), band, k, SectorChannel::Azimuth)?;
        if let ProjectedChart::Torus { major } = image.chart {
            holds(
                Margin::of(image.tube_box(k, &b, major).0.0),
                band,
                k,
                SectorChannel::Tube,
            )?;
        }
        let rho = ProjectedImage::rho_range(&b).0;
        floors = Some(match floors {
            None => (rho, b.z, k),
            Some((r, (lo, hi), at)) => {
                let lower = geom_core::k_stats::sealed(|| {
                    positive_as(ProjectedRead::FloorPick, Margin::of(r - rho), band)
                })
                .dropped_under("F89")
                .unwrap_or(false);
                (
                    r.min(rho),
                    (lo.min(b.z.0), hi.max(b.z.1)),
                    if lower { k } else { at },
                )
            }
        });
    }
    let Some(floors) = floors else {
        unreachable!("`overlapped` names at least one piece")
    };
    Ok(floors)
}

/// [`Meters::over_at`] of a closed-form carrier's `|f|` bound `f`, its
/// lever decided positive (check 4's sector refusal at `part`
/// otherwise).
fn closed_form_meters<T: Decide>(
    meters: Meters<T>,
    f: T,
    (rho, axial): (T, T),
    part: usize,
    band: Band,
) -> Result<T, PcurveCertifyError> {
    meters.over_at(f, rho, axial, |lever| {
        require_positive_as(
            ProjectedRead::Lever,
            Held::read(lever),
            band,
            PcurveCheck::Sector,
            part,
            sector_refused(part, SectorChannel::Lever),
        )
        .map(|_| lever)
    })
}

/// **A line's incidence on a cone**, part by part of the twin's segment
/// from `q0` to `q1`: [`line_off_cone_form`] converted on each part's own
/// floors (its ends bound its box). The cone's lever `ρ cos α + σw`, `w`
/// the axial part ([`cone_axial`]),
/// grows along a ruling from the apex, and one conversion over a part
/// over-reads its miss by the lever's spread over it, so the segment
/// starts as [`INCIDENCE_CUTS`] parts and a part whose lever's ceiling is
/// past [`LEVER_SPREAD`] times its floor is halved, a selection read off
/// the lever's ends with nothing recorded. A part still spread after
/// [`LEVER_DEPTH`] halvings reaches toward the apex: the pose's lever
/// refusal ([`SectorChannel::Lever`]), at the image's piece that holds
/// the part (`piece_of`, read off the part's fractions `(s_a, s_b)` of the
/// segment, which is affine in `t`; a part is the conversion's, not the
/// image's), and so is a lever not shown positive on a part.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: whether a part is halved again, its lever bounded either way (ledger row F89)"
)]
fn line_off_cone_sup<T: Decide>(
    (cone, nappe): (ConeShape<T>, Nappe),
    (q0, q1): (Vec3<T>, Vec3<T>),
    piece_of: impl Fn(T, T) -> usize,
    band: Band,
) -> Result<T, PcurveCertifyError> {
    let ConeShape { radius, sin, cos } = cone;
    let meters = Meters::Cone {
        radius,
        sin,
        cos,
        locus: Locus::Nappe(nappe),
    };
    let floors = |qa: Vec3<T>, qb: Vec3<T>| {
        let b = FrameBox {
            x: (qa.x.min(qb.x), qa.x.max(qb.x)),
            y: (qa.y.min(qb.y), qa.y.max(qb.y)),
            z: (qa.z.min(qb.z), qa.z.max(qb.z)),
            rho: None,
        };
        let (rho_lo, rho_hi) = ProjectedImage::rho_range(&b);
        // The axial part's floor and ceiling over the part, on the nappe.
        let axial = |z| cone_axial(cone, z);
        let (lo, hi) = upright((axial(b.z.0), axial(b.z.1)), nappe);
        ((rho_lo, lo), rho_hi * cos + hi)
    };
    // The spread read as a ratio, `(ceiling − SPREAD·floor)/ceiling`,
    // whose size (an eighth where it matters) the band decides at any
    // scale of lever; a ceiling not shown positive, or a ratio in band,
    // reads as spread (a halving only tightens the conversion).
    let spread = |(rho, axial): (T, T), ceiling: T| {
        let floor = rho * cos + axial;
        geom_core::k_stats::sealed(|| {
            Ok::<bool, Indeterminate>(
                !positive_as(ProjectedRead::LeverCeiling, Margin::of(ceiling), band)
                    .map_err(Escalation::erased)?
                    || positive_as(
                        ProjectedRead::LeverSpreadRatio,
                        Margin::of((ceiling - floor * T::from_f64(LEVER_SPREAD)) / ceiling),
                        band,
                    )
                    .map_err(Escalation::erased)?,
            )
        })
        .dropped_under("F89")
        .unwrap_or(true)
    };
    let cuts = u32::try_from(INCIDENCE_CUTS).unwrap_or(u32::MAX);
    // The walk's pieces are named and halved in the segment's own
    // parameter, so a cut is that parameter: the share `k/cuts` formed
    // at `T`, which `at` carries onto the segment.
    let cut = |k: u32| T::integer(k) / T::integer(cuts);
    let at = |s: T| q0 + (q1 - q0) * s;
    let parts = (0..cuts).map(|k| (cut(k), cut(k + 1), 0u32));
    let mut sup = T::zero();
    let mut reads = Budget::implied_by_depth(cuts as usize, LEVER_DEPTH);
    let walked = bisect_within(parts, &mut reads, |(sa, sb, depth)| {
        let (qa, qb) = (at(sa), at(sb));
        let (lo, ceiling) = floors(qa, qb);
        if spread(lo, ceiling) {
            if depth == LEVER_DEPTH {
                return Step::Stop(sector_refused(piece_of(sa, sb), SectorChannel::Lever));
            }
            let mid = geom::bracket_mid((sa, sb));
            return Step::Halve([(sa, mid, depth + 1), (mid, sb, depth + 1)]);
        }
        match closed_form_meters(
            meters,
            line_off_cone_form(qa, qb, cone),
            lo,
            piece_of(sa, sb),
            band,
        ) {
            Ok(part) => {
                sup = sup.max(part);
                Step::Settled
            }
            Err(e) => Step::Stop(e),
        }
    });
    match walked {
        Ok(None) => Ok(sup),
        Ok(Some(e)) => Err(e),
        Err(Exhausted) => unreachable!("a lever walk spends its depth before its reads"),
    }
}

/// The spread of the cone's lever over a part past which
/// [`line_off_cone_sup`] halves it: the conversion over-reads a part's
/// miss by at most this factor.
const LEVER_SPREAD: f64 = 1.125;

/// The halvings [`line_off_cone_sup`] spends on a part before the part
/// is read as reaching the apex: `2⁻²⁴` of an [`INCIDENCE_CUTS`] part.
// work-bound: cap — the part is read as reaching the apex, and the image's certificate refuses as `SectorChannel::Lever`
const LEVER_DEPTH: u32 = 24;

/// Check 4 of a projected row (module docs): the envelope's terms, with
/// the sector condition decided first, each over the pieces `[t0, t1]`
/// overlaps. `boxed` is the row's chart box over `[t0, t1]`. A curved
/// chart's net reads its incidence with each knot span in the parts
/// `parts` reads it in; every other row reads no parts.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn projected_envelope<T: Decide>(
    image: &ProjectedImage<T>,
    t0: T,
    t1: T,
    boxed: &ChartWindow<T>,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
    lane: Option<impl crate::FittedLaneOf<T>>,
    parts: super::Parts,
) -> Result<(EnvelopeTerms<T>, super::ImageName), PcurveCertifyError> {
    // Not at file level, where its names are ambiguous with `Real`'s at `Interval`.
    use geom_core::Arithmetic as _;
    let mut terms = EnvelopeTerms::new();
    let refuse = |why| PcurveCertifyError::ImageMismatch {
        image: PcurveKind::Projected,
        why,
    };
    // ---- The plane: the mapped net's difference, exactly. ----
    if let Surface::Plane { frame } = *surface {
        let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
        let (FramedCarrier::Net(net), Curve3::Nurbs(c)) = (&image.carrier, carrier) else {
            return Err(refuse(
                "a plane's projected image is a spline carrier's net",
            ));
        };
        // `S(P(t)) − C(t)` is affine in the image's net and linear in
        // the carrier's, over one knot vector and one weight vector, so
        // it is `Σ Rᵢ(t)·Δᵢ` and its sup is at most `max |Δᵢ|`.
        let v_ref = normal.cross(u_ref);
        let sup = net
            .control()
            .iter()
            .zip(c.control())
            .fold(T::zero(), |m, (q, p)| {
                let mapped = origin
                    + u_ref * (image.u_off + q.x)
                    + v_ref * (image.v_off + image.v_sign * q.y);
                m.max(mapped.distance(*p))
            });
        terms.add(EnvelopeTerm::Incidence, sup);
        return Ok((terms, super::ImageName::Derived));
    }
    if let Surface::Spindle { .. } = surface {
        return Err(PcurveCertifyError::UnsupportedChart {
            chart: surface.kind(),
        });
    }
    let Some((o, e)) = form_frame(surface) else {
        unreachable!("an analytic chart has a frame")
    };
    // An elliptic cylinder's terms are its round image's, which no length on
    // the wall is longer than; its incidence comes back to the wall part by
    // part.
    let (own, image_wall) = (surface, stretched_image(surface));
    let (surface, stretch) = match &image_wall {
        Some((wall, stretch)) => (wall, Held::read(*stretch)),
        None => (surface, Held::read(T::one())),
    };
    let reach = |x: Held<T>| {
        require_positive_as(
            ProjectedRead::Reach,
            x,
            band,
            PcurveCheck::EnvelopeTerm(EnvelopeTerm::Fidelity),
            0,
            PcurveCertifyError::ResidualExceeded {
                check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::Fidelity),
                sample: 0,
            },
        )
    };
    let Some((lo, hi)) = image.overlapped(t0, t1) else {
        return Err(refuse(
            "an end of the interval is poison and meets no piece",
        ));
    };
    let met: Vec<usize> = (lo..=hi).collect();
    // An image with an apex end: its fidelity through the Lipschitz bound
    // over the parts off the apex, and its pole term ([`apex_reading`]).
    let mut apex_ratio: Option<(Held<T>, Held<T>)> = None;
    // A net with a pole end on a sphere: what its azimuths drop
    // ([`dropped_miss`]).
    let mut net_miss: Option<T> = None;
    // ---- Incidence, raw fidelity and the radial floor. ----
    let (incidence, d, rho_floor) = match (&image.carrier, carrier) {
        (FramedCarrier::Net(net), Curve3::Nurbs(c)) => {
            let twin_net = framed_net(c, o, &e);
            let d = net_fidelity(net, &twin_net);
            let lane = lane.ok_or(PcurveCertifyError::FittedLaneUnsupported { scalar: T::NAME })?;
            // The parts by a sphere's pole read as any others do (module
            // docs, "An end on the pole"), so only a cone's are cut.
            let cone = matches!(image.chart, ProjectedChart::Cone { .. });
            let cuts = match parts {
                _ if !cone => Vec::new(),
                super::Parts::Each(each) if !image.has_net_end() => axis_cuts(&twin_net, each),
                _ => apex_cuts(image, &twin_net, band),
            };
            let hull = lane.projected_hull((image, (lo, hi)), &twin_net, own, parts, &cuts)?;
            for &k in &met {
                hull_sector::<T>(&hull.pieces[k], k, &image.chart, image.positivity(), band)?;
            }
            if !image.has_net_end() {
                let (incidence, rho_floor) =
                    net_incidence(&hull, (t0, t1), image.chart.locus(), own, d, band)?;
                (incidence, d, rho_floor)
            } else if !cone {
                net_miss = Some(
                    dropped_miss(image, net, (t0, t1)).ok_or_else(|| refuse(NOT_THE_NETS_END))?,
                );
                let (incidence, rho_floor) = net_incidence_past(
                    &hull,
                    (t0, t1),
                    image.chart.locus(),
                    surface,
                    d,
                    band,
                    &[],
                    image.positivity(),
                )?;
                (incidence, d, rho_floor)
            } else {
                let read = apex_reading(image, (net, &twin_net), &hull, (t0, t1), surface, band)?;
                apex_ratio = Some((read.fidelity, read.pole));
                (read.incidence(), d, read.rho_floor)
            }
        }
        (FramedCarrier::Conic { centre, a, b, .. }, Curve3::Circle(..) | Curve3::Ellipse(..)) => {
            let Some(form) = super::carrier_harmonic(carrier) else {
                unreachable!("a conic has a harmonic form")
            };
            let (Some(Lane::Conic), Some(conic), Some(meters)) = (
                lane_of(carrier, surface),
                carrier.conic(),
                Meters::of(surface, image.chart.locus(), |x| x),
            ) else {
                return Err(refuse(
                    "a conic's projected image is written for a sphere, spheroid, cylinder, cone or \
                     torus",
                ));
            };
            let (tc, ta, tb) = (
                to_frame(form.c - o, &e),
                to_frame(form.a, &e),
                to_frame(form.b, &e),
            );
            // `Δc + Δa·cos t + Δb·sin t`: the centre's gap and the pair's
            // exact sup.
            let d = (*centre - tc).norm() + harmonic_sup(*a - ta, *b - tb);
            // The twin's radial floor: the stored pieces' boxes' less
            // `d`, or the whole conic's (a quarter piece's box may hold
            // the axis). Every point of the segment between the stored
            // conic and its twin is within `d` of either.
            let (rho_box, z, floor_at) = met_floors(image, &met, (t0, t1), band)?;
            let rho_twin = (rho_box - d).max(match own {
                Surface::EllipticCylinder { frame, section } => {
                    let (least, _) = crate::elliptic_wall::conic_form(conic, frame, *section);
                    section.greatest() * (T::one() + least).max(T::zero()).sqrt()
                }
                _ => crate::implicit::conic_axis_distance_floor(
                    conic,
                    geom::Line {
                        origin: o,
                        // `e[2]`, the chart's frame axis, as the witness it is.
                        dir: surface
                            .frame()
                            .map_or_else(|| UnitVec3::along(e[2]), |f| f.axis_unit()),
                    },
                ),
            });
            let rho_floor = (rho_twin - d).max(T::zero());
            let Some(f) = crate::implicit::conic_form_sup(own, conic) else {
                return Err(refuse("the conic's chart has no form along it"));
            };
            // The sphere's and the spheroid's conversion reads the distance
            // from the centre, which the axis floor
            // also bounds; it is read at `0`, its whole-turn form.
            let rho = match meters {
                Meters::Sphere { .. } | Meters::Spheroid { .. } => T::zero(),
                _ => rho_twin,
            };
            let incidence = closed_form_meters(
                meters,
                f,
                (rho, meters.axial_floor((z.0 - d, z.1 + d))),
                floor_at,
                band,
            )?;
            #[cfg(test)]
            let incidence = super::mutants::circle_incidence(surface).unwrap_or(incidence);
            (Held::bound_read(incidence), d, Held::bound_read(rho_floor))
        }
        (
            &FramedCarrier::Line { point, dir, .. },
            &Curve3::Line(geom::Line {
                origin: at0,
                dir: along,
            }),
        ) => {
            let Some(Lane::Line(chart)) = lane_of(carrier, surface) else {
                return Err(refuse(
                    "a line's projected image is written for a cylinder or a cone",
                ));
            };
            let (rho_lo, _, _) = met_floors(image, &met, (t0, t1), band)?;
            let (p, l) = (to_frame(at0 - o, &e), to_frame(along.get(), &e));
            // The stored line's gap from the re-derived one is affine in
            // `t`, so its sup over the edge is at an end.
            let gap = |t: T| (point - p + (dir - l) * t).norm();
            let d = gap(t0).max(gap(t1));
            let rho_floor = (rho_lo - d).max(T::zero());
            let incidence = match chart {
                LineChart::Cylinder { radius } => {
                    line_off_cylinder_sup(p + l * t0, p + l * t1, radius)
                }
                // The cone's lever grows along a ruling from the apex, so
                // `|f|` is converted per part of the edge, on the part's
                // own floors: the twin's segment there, whose ends bound
                // its box.
                LineChart::Cone { radius, sin, cos } => {
                    let ProjectedChart::Cone { nappe, .. } = image.chart else {
                        return Err(refuse(
                            "the image's inverse is written for another chart kind",
                        ));
                    };
                    line_off_cone_sup(
                        (ConeShape { radius, sin, cos }, nappe),
                        (p + l * t0, p + l * t1),
                        |sa, sb| {
                            let t = |s: T| t0 + (t1 - t0) * s;
                            image
                                .overlapped(t(sa), t(sb))
                                .map_or(lo, |(first, _)| first)
                        },
                        band,
                    )?
                }
            };
            (Held::bound_read(incidence), d, Held::bound_read(rho_floor))
        }
        _ => return Err(refuse("the stored carrier is not the edge's carrier kind")),
    };
    // From here a term is a net's, computed from the hull's `f64` bounds, or
    // a closed form's, whose incidence, radial floor and `d` are bounds
    // formed at `T`: a sup over a whole turn or a part's box. A floor less
    // one of them is decided on the side that it bounds either way, and a
    // zero that an identity proves of one is kept.
    let d = Held::bound_read(d);
    let (zero, one) = (Held::read(T::zero()), Held::read(T::one()));
    let (u_arm, v_arm) = match *surface {
        Surface::Plane { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => {
            unreachable!(
                "the plane and the spindle return before the arms, and check 1 refuses a spline \
                 chart"
            )
        }
        Surface::Cylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::Spheroid { .. }
        | Surface::Torus { .. } => super::chart_sup_arms_at(surface, boxed),
    };
    // Consecutive branch centres on one branch: each piece holds its
    // sector at the break it shares with the next, so their centres are
    // at most a quarter turn apart on one branch, and a whole period or
    // more apart on two.
    for w in met.windows(2) {
        let (i, j) = (w[0], w[1]);
        for angles in [&image.azimuth, &image.tube] {
            if let (Some(&x), Some(&y)) = (angles.get(i), angles.get(j))
                && (y.0 - x.0).abs() > 1
            {
                return Err(sector_refused(j, SectorChannel::Branch));
            }
        }
    }
    terms.add_held(EnvelopeTerm::Incidence, incidence);
    // The image's `v` is `v_sign·v + v_off` of the `v` that its chart
    // scalars write, and the box holds the first: how far the second
    // reaches.
    let v_reach = (boxed.v_reach() + image.v_off.abs()) / image.v_sign.abs();
    let slant_off = match (image.chart, surface) {
        (
            ProjectedChart::Cone {
                radius, sin, cos, ..
            },
            Surface::Cone(cone),
        ) => {
            // At `P = (z, σρ − r)`, `r` the chart's, the image writes
            // `P·(cᵢ, sᵢ) − (rᵢ − r)·sᵢ` where the chart reads `P·(c, s)`:
            // the radius moves it at the image's own sine, and the slant
            // direction's drift moves it by at most `drift·|P|`. `P` stands
            // `|P·(c, s)|` along the chart's generator line and at most
            // `incidence + d` off it, and `P·(c, s)` is itself off what the
            // image writes by those two, so
            // `|P| ≤ (|v| + |rᵢ − r|·|sᵢ| + incidence + d)/(1 − drift)`.
            let (s, c) = cone.slope().sin_cos();
            let radius_off = Held::read((radius - cone.radius()).abs() * sin.abs());
            let drift = harmonic_sup_scalar(sin - s, cos - c);
            #[cfg(test)]
            let drift = super::mutants::cone_drift(sin - s, cos - c).unwrap_or(drift);
            let drift = Held::read(drift);
            let stands = (Held::read(v_reach) + radius_off + incidence + d) / reach(one - drift)?;
            Some(radius_off + drift * stands)
        }
        _ => None,
    };
    // ---- Fidelity: the stored carrier through N's Lipschitz bound. ----
    // And, on a chart with poles, what `N` scales a point's distance from
    // the axis by at most, which the pole term reads: on a sphere the same
    // number.
    let mut radially = None;
    let lipschitz = match *surface {
        Surface::Cylinder { radius, .. } => {
            let radius = Held::read(radius.get());
            let stretch = image_wall.as_ref().map(|_| stretch);
            (radius / reach(least_radial((radius, stretch), incidence, d))?).max(one)
        }
        Surface::Sphere { radius, .. } => {
            let radius = Held::read(radius.get());
            radius / reach(radius - incidence - d)?
        }
        Surface::Spheroid { radii, .. } => {
            let least = Held::read(radii.equatorial_radius().min(radii.polar_radius()));
            let per = least / reach(least - incidence - d)?;
            radially = Some(per);
            Held::read(spheroid_lipschitz(radii)) * per
        }
        // An image with an apex end reads its fidelity part by part
        // ([`apex_reading`]).
        Surface::Cone(_) if apex_ratio.is_some() => zero,
        // `sin α·|s|`, `s` the slant from the apex, is the parallel's own
        // radius. The box is the image's, so its slant is off the chart's by
        // the deck map's miss and the chart scalars'.
        Surface::Cone(cone) => {
            let widest = cone
                .radius_along(boxed.v_min)
                .abs()
                .max(cone.radius_along(boxed.v_max).abs());
            let deck_off = image.v_off.abs() + (image.v_sign - T::one()).abs() * v_reach;
            let off = Held::read(deck_off) + slant_off.unwrap_or(zero);
            one + (Held::read(widest) + (d + off) * Held::read(cone.slope().sin().abs()))
                / reach(rho_floor)?
        }
        Surface::Torus { ring, .. } => {
            let major_radius = Held::read(ring.major_radius());
            let minor_radius = Held::read(ring.minor_radius());
            (major_radius + minor_radius) / reach(major_radius - minor_radius - incidence - d)?
                + minor_radius / reach(minor_radius - incidence - d)?
        }
        Surface::Plane { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => {
            unreachable!(
                "the plane and the spindle return before the arms, and check 1 refuses a spline \
                 chart"
            )
        }
    };
    terms.add_held(EnvelopeTerm::Fidelity, lipschitz * d);
    if let Some((fidelity, pole)) = apex_ratio {
        terms.add_held(EnvelopeTerm::Fidelity, fidelity + pole);
    }
    if let Some(miss) = net_miss {
        // The sphere's pole term of a net (module docs, "An end on the
        // pole"): the image's point and `N(ξ)` share a latitude circle of
        // radius at most `L·|R|`, and their azimuths part by at most
        // `2·|q|/|R|`.
        terms.add_held(
            EnvelopeTerm::Fidelity,
            lipschitz * Held::read(T::from_f64(2.0) * miss),
        );
    }
    if let Some(pole) = image.pole {
        terms.add_held(
            EnvelopeTerm::Fidelity,
            pole_term(image, pole, (t0, t1), radially.unwrap_or(lipschitz)).ok_or_else(|| {
                refuse("an image with a pole end is a conic's on a chart with poles")
            })?,
        );
    }
    // ---- The deck map and the chart scalars. ----
    let twin_deck = match decide(ProjectedRead::VSign, Margin::of(image.v_sign), band) {
        Ok(Sign::Positive) => false,
        Ok(Sign::Negative) if surface.closes_over_poles() => true,
        Ok(_) => {
            return Err(refuse(
                "a reflected image on a curved chart is no deck map of it (only a chart's that closes over poles is)",
            ));
        }
        Err(cause) => {
            return Err(PcurveCertifyError::Escalated {
                check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::FidelityV),
                sample: 0,
                cause: cause.erased(),
            });
        }
    };
    let name = if twin_deck {
        super::ImageName::Twin
    } else {
        super::ImageName::Derived
    };
    // The chart's angle channels and their periods, from their one home;
    // the plane was answered above, so the first channel is an angle.
    let Some((Some(period_u), period_v)) = surface.angle_periods() else {
        unreachable!("a curved analytic chart's first channel is an angle")
    };
    let (shift, sign) = if twin_deck {
        (T::pi(), T::zero() - T::one())
    } else {
        (T::zero(), T::one())
    };
    terms.add_bound(
        EnvelopeTerm::FidelityU,
        u_arm.to_meters(off_period(image.u_off, shift, period_u)),
    );
    let v_off = match period_v {
        Some(period) => off_period(image.v_off, shift, period),
        None => image.v_off.abs(),
    };
    terms.add_bound(
        EnvelopeTerm::FidelityV,
        v_arm.to_meters(v_off + (image.v_sign - sign).abs() * v_reach),
    );
    if let Some(off) = slant_off {
        terms.add_held(EnvelopeTerm::FidelityV, off);
    }
    // `|dv/dk| = |sin 2v|/2k` of `v = atan2(k·z, ρ)`, `k = a/c`.
    if let (ProjectedChart::Spheroid { unstretch }, Surface::Spheroid { radii, .. }) =
        (image.chart, surface)
    {
        let own = radii.equatorial_radius() / radii.polar_radius();
        let turned = (unstretch - own).abs() / (T::from_f64(2.0) * unstretch.min(own));
        terms.add_bound(EnvelopeTerm::FidelityV, v_arm.to_meters(turned));
    }
    if let (ProjectedChart::Torus { major }, Surface::Torus { ring, .. }) = (image.chart, surface) {
        // The tube angle turns by at most the move over the least distance
        // from the core along it, which is the start's less the move.
        let minor_radius = ring.minor_radius();
        let moved = (major - ring.major_radius()).abs();
        let core = reach(Held::read(minor_radius) - incidence - d - Held::read(moved))?;
        terms.add_held(
            EnvelopeTerm::FidelityV,
            Held::read(minor_radius * moved) / core,
        );
    }
    Ok((terms, name))
}

/// **What a displacement at a spheroid's surface is lengthened by at
/// most, taken along the rays from the centre** (`N`, module docs):
/// `(a² + c²)/2ac`.
///
/// `N(ξ) = ξ/g`, and `g` is of degree one, so `DN(ξ) = (I − p∇gᵀ)/g` at
/// the surface point `p = N(ξ)`, where `∇g·p = 1`. That is `1/g` times the
/// projection along `p` onto the tangent plane, whose norm is the secant of
/// the angle between `p` and the normal. At the latitude `v` its cosine is
/// `1/√(1 + (a/c − c/a)²·sin²2v/4)`, least at `sin 2v = 1`, where its
/// inverse is `(a² + c²)/2ac`. The caller divides by a floor on `g`, which
/// moves from `1` by at most a displacement over the least radius.
fn spheroid_lipschitz<T: Real>(radii: geom::SpheroidRadii<T>) -> T {
    let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
    (a / c + c / a) * T::from_f64(0.5)
}

/// **The pole term** (module docs, "An end on the pole"): the most the
/// image's point moves off `N(ξ)` because its azimuth reads the reduced
/// radial, `2·L·(|r(t_p)| + e·sup|g|)` with `L` the most that `N` scales a
/// distance from the axis by (`radially`): `r/(r − incidence − d)` on a
/// sphere, and on a spheroid the same with its least radius for `r`, a
/// bound on `N`'s `1/g`; `r(t_p)` the stored
/// conic's radial part at the pole parameter and `e` how far `[t0, t1]`
/// reaches past the parameters where `2·sin((t − t_p)/2)` keeps the sign
/// the end gives it (`PoleEnd::reach_past`). `None` on any other carrier
/// or chart.
///
/// At `t` the image's point and `N(ξ(t))` share their latitude, so they lie
/// on one circle of radius `ρ_N = |r(t)|/g ≤ L·|r(t)|` (`g = |ξ|/r` on a
/// sphere), and their
/// distance is `ρ_N·|r̂ − ĝ|`. Write `r = r(t_p) + q`, `q = 2·sin((t −
/// t_p)/2)·g`. Where the sine has its sign `q` points along `ĝ`, and
/// `|r̂ − q̂| ≤ 2·|r − q|/|r| = 2·|r(t_p)|/|r|`, so the distance is at
/// most `2·L·|r(t_p)|`. Elsewhere `|r̂ − ĝ| ≤ 2` and `|r| ≤ |r(t_p)| +
/// |q|` with `|q| ≤ |t − t_p|_out·sup|g|`, the parameter's excess past the
/// range, so it is at most `2·L·(|r(t_p)| + e·sup|g|)`. Both cases are
/// under that one bound.
fn pole_term<T: Decide>(
    image: &ProjectedImage<T>,
    pole: PoleEnd<T>,
    (t0, t1): (T, T),
    radially: Held<T>,
) -> Option<Held<T>> {
    let FramedCarrier::Conic { centre, a, b, .. } = &image.carrier else {
        return None;
    };
    if !image.chart.has_poles() {
        return None;
    }
    let (s, c) = pole.at.sin_cos();
    let miss = radial_of(*centre + *a * c + *b * s).norm();
    let (big_a, big_b) = pole.half_angle_pair(radial_of(*a), radial_of(*b));
    let sup_g = harmonic_sup(in_frame(big_a), in_frame(big_b));
    let excess = pole.reach_past((t0, t1));
    Some(Held::read(T::from_f64(2.0)) * radially * Held::read(miss + excess * sup_g))
}

/// Check 4's terms of a projected `pcurve` over `[t0, t1]`
/// ([`projected_envelope`], its spans read in `parts`), with the row's
/// placement pair
/// (`super::placement_terms`): the projected envelope reads the image
/// through the chart's periodic map, so it cannot see a whole period of
/// either channel. The terms' total is what check 4 decides.
#[allow(clippy::too_many_arguments)]
pub(super) fn check_4_terms<T: Decide>(
    pcurve: &super::Pcurve<T>,
    (t0, t1): (T, T),
    boxed: &ChartWindow<T>,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
    lane: Option<impl crate::FittedLaneOf<T>>,
    parts: super::Parts,
) -> Result<EnvelopeTerms<T>, PcurveCertifyError> {
    let super::Pcurve::Projected(image) = pcurve else {
        unreachable!("check_4_terms: every caller holds a projected image")
    };
    let (mut terms, name) =
        projected_envelope(image, t0, t1, boxed, carrier, surface, band, lane, parts)?;
    let (fu, fv) = super::placement_terms(pcurve, name, (t0, t1), carrier, surface, band)?;
    terms.add_bound(EnvelopeTerm::FidelityU, fu);
    terms.add_bound(EnvelopeTerm::FidelityV, fv);
    terms.2 = (fu, fv);
    Ok(terms)
}

/// The four checks of a projected row, in the fixed order every lane
/// keeps: the lane and its structure; the interval and the period
/// headroom; the schedule, as the envelope's cross-check on the witness
/// lane; and the envelope, which is the whole certified statement.
///
/// `lane` is read by a net's row only, at check 4: its hull terms are
/// certification arithmetic.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: check 4's first reading is spliced whole where it passes and dropped with its Sym logs where it does not"
)]
pub(super) fn run_projected_checks<T: Decide>(
    pcurve: &Pcurve<T>,
    t0: T,
    t1: T,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
    lane: Option<impl crate::FittedLaneOf<T>>,
) -> Result<super::PcurveVerdict<T>, PcurveCertifyError> {
    use super::{EnvelopeStatement, Record};
    let Pcurve::Projected(image) = pcurve else {
        unreachable!("run_projected_checks: every caller matches `Pcurve::Projected` to reach it")
    };
    let curved = !matches!(image.chart, ProjectedChart::Plane);
    let boxed = structure_and_interval(image, (t0, t1), carrier, surface, band)?;

    // ---- Check 3: the schedule, the envelope's cross-check. ----
    let mut max_residual = T::zero();
    let samples = match T::WITNESS {
        geom_core::Witness::Inexact => {
            super::schedule_residuals(
                Record::CrossCheck,
                pcurve,
                super::Stations::Computed(t0, t1),
                carrier,
                surface,
                band,
                &mut max_residual,
            )?;
            crate::certify::CERT_SAMPLES
        }
        geom_core::Witness::Exact => 0,
    };

    // ---- Check 4: the envelope, the whole certified statement. ----
    let envelope = |parts| {
        let terms = check_4_terms(
            pcurve,
            (t0, t1),
            &boxed,
            carrier,
            surface,
            band,
            lane,
            parts,
        )?;
        let envelope = terms.total();
        let sampled = || super::largest_sampled_miss(pcurve, (t0, t1), carrier, surface, band);
        super::envelope_verdict(envelope, (terms.2, sampled), band, || terms.named(band))
    };
    // A curved chart's net, with a fitted door to read it through, is
    // read first with each knot span in the parts its own turn needs
    // (`Parts::ByTurn`), its decisions set aside: the k_stats channels
    // (`k_stats::sealed`) and the `Sym` decision logs (`sym::aside`).
    // Each part's hull bounds `|f|` over the part at any count, so a
    // first reading whose envelope passes is the check's, and its
    // decisions are kept. Anything else (a refusal, an escalation, a
    // sector or lever not shown at its coarser parts) is discarded with
    // its decisions, and the envelope is read whole again at
    // `INCIDENCE_CUTS` parts a span, which takes every decision a refusal
    // rests on.
    let first = (matches!(image.carrier, FramedCarrier::Net(_)) && curved && lane.is_some())
        .then(|| {
            geom_core::sym::aside(|| geom_core::k_stats::sealed(|| envelope(super::Parts::ByTurn)))
        })
        .and_then(|(read, sym)| {
            let kept = read.look().is_ok();
            #[cfg(test)]
            let kept = super::mutants::first_reading_kept(kept).unwrap_or(kept);
            if kept {
                let read = read.splice();
                #[cfg(test)]
                if super::mutants::first_reading_sym_discarded_on_pass() {
                    sym.discard();
                    return read.ok();
                }
                sym.keep();
                read.ok()
            } else {
                sym.discard();
                read.dropped_under("F89").ok()
            }
        });
    let envelope = match first {
        Some(read) => read,
        None => envelope(super::Parts::Each(INCIDENCE_CUTS))?,
    };
    Ok(super::PcurveVerdict::closed(
        samples,
        max_residual,
        envelope,
        EnvelopeStatement::MapResidualProjected,
    ))
}

/// **How far a projected row's image lies from its carrier over
/// `[t0, t1]`**, in space: the terms of its envelope
/// ([`projected_envelope`]), with the structure and the interval that they are
/// read over checked. Two of [`run_projected_checks`]' reads are left out, since
/// neither bounds a distance: the schedule, which reads a few points of
/// what the envelope bounds, and the placement terms, which name the
/// whole-period copy that the row is stored on, where its point is the same.
/// Both evaluate the carrier at points, and at an enclosure scalar a point's
/// own rounding can straddle a small band that the envelope is far inside.
///
/// # Errors
///
/// As the checks it runs, in their order.
pub(crate) fn image_distance<T: Decide>(
    image: &ProjectedImage<T>,
    (t0, t1): (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
    lane: Option<impl crate::FittedLaneOf<T>>,
) -> Result<geom_core::Held<T>, PcurveCertifyError> {
    let boxed = structure_and_interval(image, (t0, t1), carrier, surface, band)?;
    let read =
        |parts| projected_envelope(image, t0, t1, &boxed, carrier, surface, band, lane, parts);
    // Each bounds the distance; the finer is read where the coarser's
    // sectors are not shown.
    let (terms, _) =
        read(super::Parts::ByTurn).or_else(|_| read(super::Parts::Each(INCIDENCE_CUTS)))?;
    Ok(terms.total())
}

/// Checks 1 and 2 of a projected row ([`run_projected_checks`]), with its
/// chart box over the interval.
#[allow(clippy::too_many_lines)]
fn structure_and_interval<T: Decide>(
    image: &ProjectedImage<T>,
    (t0, t1): (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<ChartWindow<T>, PcurveCertifyError> {
    let refuse = |why| PcurveCertifyError::ImageMismatch {
        image: PcurveKind::Projected,
        why,
    };
    // ---- Check 1: the lane and the stored structure. ----
    if !crate::edge_nurbs::is_analytic(surface) {
        return Err(PcurveCertifyError::UnsupportedChart {
            chart: surface.kind(),
        });
    }
    if !image.chart.inverts(surface.kind()) {
        return Err(refuse(
            "the image's inverse is written for another chart kind",
        ));
    }
    let pieces = image.pieces();
    let curved = !matches!(image.chart, ProjectedChart::Plane);
    if curved
        && (image.azimuth.len() != pieces
            || image.tube.len()
                != if matches!(image.chart, ProjectedChart::Torus { .. }) {
                    pieces
                } else {
                    0
                })
    {
        return Err(refuse("the image's branch centres are not one per piece"));
    }
    match (&image.carrier, carrier) {
        (FramedCarrier::Net(net), Curve3::Nurbs(c)) => {
            // The structure is the carrier's, exactly (C6): one knot
            // vector and one weight vector, so the stored net and the
            // carrier's differ control point for control point.
            // Weights that are not numbers are not shown to be one vector.
            let one_vector = match (net.point_weights(), c.point_weights()) {
                (Some(net), Some(c)) => net == c,
                _ => false,
            };
            if net.knots_f64_interim() != c.knots_f64_interim() || !one_vector {
                return Err(refuse(
                    "the stored net's knots or weights are not the carrier's",
                ));
            }
            let (d0, d1) = net.domain();
            let b = image.breaks.knots();
            if b[0] > d0 || b[b.len() - 1] < d1 {
                return Err(refuse(
                    "the image's pieces do not cover the carrier's domain",
                ));
            }
            if curved {
                let kv = net.knots_f64_interim();
                for k in 0..pieces {
                    let (a, z) = (b[k + 1], b[k + 2]);
                    let Some(span) = kv.span_at(geom::mid_param(a, z)) else {
                        return Err(refuse("a piece of the image has a NaN break"));
                    };
                    let j = span.index();
                    if a < kv.knots()[j] || z > kv.knots()[j + 1] {
                        return Err(refuse("a piece of the image straddles a knot of the net"));
                    }
                }
            }
        }
        (FramedCarrier::Conic { .. }, Curve3::Circle(..) | Curve3::Ellipse(..))
        | (FramedCarrier::Line { .. }, Curve3::Line(_))
            if has_lane(carrier, surface) => {}
        _ => {
            return Err(refuse(
                "the stored carrier is not the edge's carrier kind (a spline's net, a circle or \
                 an ellipse on a curved analytic chart, or a line on a cylinder or a cone)",
            ));
        }
    }

    // ---- Check 2: the parameter interval, and the period headroom. ----
    let span_escalated = |cause| PcurveCertifyError::Escalated {
        check: PcurveCheck::ParamSpan,
        sample: 0,
        cause,
    };
    let rate = super::param_rate_gate(carrier, band).map_err(span_escalated)?;
    match decide(
        PcurveInterval::Forward,
        Margin::metered(t1 - t0, rate),
        band,
    )
    .map_err(|e| span_escalated(e.erased()))?
    {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Err(PcurveCertifyError::IntervalNotForward),
    }
    let boxed = image.chart_box(t0, t1);
    if curved {
        // The period gate reads the sweep on a cover finer than the
        // pieces (`ProjectedImage::sweep_box`); the arms read the box.
        // This lane keeps the gate the closed-form lanes dropped: their
        // span past a period is bounded by the edge certificate's
        // `IntervalSpan::Winding`, which counts a carrier's turns, and a
        // spline carrier's parameter is no angle, so it has no turns to
        // count (`work/pcert/projected-period-gate-stands-in-for-a-winding-bound-a-spline-carrier-has-none.md`).
        //
        // Each channel's sweep is asked "not over" by the turn rule
        // ([`Period::not_over`]) at that channel's chart rate: exact where
        // the chart's stretch in it is constant (a cylinder's azimuth, a
        // torus's tube), bounded where it varies over the box (the
        // sphere's, torus's and cone's azimuth: `azimuth_lever_inf` to
        // the sup arm).
        let (u_arm, _) = super::chart_sup_arms_at(surface, &boxed);
        let swept = image.sweep_box(t0, t1);
        let one_turn = Period::angle();
        let azimuth = Extent::between(swept.u_min, swept.u_max);
        let not_over = match *surface {
            Surface::Cylinder { radius, .. } => {
                one_turn.not_over(PERIOD_EXACT, azimuth, Exact::new(radius.get()), band)
            }
            _ => {
                let inf = super::azimuth_lever_inf(surface, boxed.v_min, boxed.v_max);
                one_turn.not_over(PERIOD_ROWS, azimuth, Bounded::new(inf, u_arm), band)
            }
        };
        period_gate(
            not_over,
            PcurveCheck::AzimuthPeriod,
            PcurveCertifyError::AzimuthPeriodExceeded,
        )?;
        if let Surface::Torus { ring, .. } = *surface {
            let tube = Extent::between(swept.v_min, swept.v_max);
            period_gate(
                one_turn.not_over(PERIOD_EXACT, tube, Exact::new(ring.minor_radius()), band),
                PcurveCheck::TubePeriod,
                PcurveCertifyError::TubePeriodExceeded,
            )?;
        }
    }
    Ok(boxed)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::sym::revalue::{record, revalue};
    use geom_core::sym::with_session;
    use geom_core::{Sym, SymBudget};

    use super::*;

    type S = Sym<f64>;

    /// **A span too short to halve to the cap is refused as one halved to
    /// it is.** A cone's generator run into its apex and out of it, the apex
    /// stated at neither end, its knot beside the apex `1e-14` from it, as a
    /// carrier graded toward a node has: that span holds no sector however it
    /// is halved, and its parameters run out of values between them after some
    /// seven halvings, of the [`MAX_REFINE`] there are. Red if the halving
    /// goes on: the piece it cuts has one parameter for both ends, and its
    /// breaks are no knot vector.
    #[test]
    fn a_short_span_on_the_apex_is_refused_before_its_halvings_run_out() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        // Of two neighbouring values the middle rounds to the even one, here
        // the apex: the later of the two at 2, and the earlier at 1.
        for (apex, beside) in [
            (2.0, 1.5),
            (2.0, 2.0 - 1e-14),
            (1.0, 1.5),
            (1.0, 1.0 + 1e-14),
        ] {
            let at = |t: f64| Point3::new((t - apex).abs(), 0.0, (t - apex).abs());
            let knots = KnotVector::clamped(vec![1.0, 1.0, beside, 2.0, 2.0], 1).unwrap();
            let net =
                NurbsCurve3::new(knots, vec![at(1.0), at(beside), at(2.0)], vec![1.0; 3]).unwrap();
            let read = project(&Curve3::Nurbs(Arc::new(net)), Some((1.0, 2.0)), &cone, band);
            assert!(
                matches!(
                    read,
                    Err(PcurveCertifyError::SectorRefused { .. }
                        | PcurveCertifyError::Escalated {
                            check: PcurveCheck::Sector,
                            ..
                        })
                ),
                "the apex at {apex}, the knot beside it at {beside:?}: {read:?}"
            );
        }
    }

    /// The hull's bounds are the `f64` hull walk's, so at `Sym` each
    /// enters as an unknown and what reads it re-values to nothing; a
    /// constant would re-value to its own bits. Per site: the sector's
    /// azimuth and tube channels (`x_lo`, `tube_lo`, decided in that
    /// order), the plane's incidence (`f_sup`) and Lipschitz floor
    /// (`rho_lo`), and the cone's axial floor on each nappe (`z`).
    #[test]
    fn the_hulls_bounds_enter_as_computed_values() {
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let band = Band::new(1e-9, 1e-8).unwrap();
        let hull = ProjectedHull {
            pieces: vec![PieceHull {
                x_lo: 1.0,
                tube_lo: 2.0,
            }],
            spans: vec![SpanHull {
                range: (0.0, 1.0),
                f_sup: 1e-3,
                rho_lo: 1.0,
                rho_hi: 2.0,
                z: (0.5, 2.0),
                share: 1.0,
                meters: f64::NAN,
                floors: (0.0, 0.0),
                signed: (f64::NAN, f64::NAN),
            }],
        };
        let none = |_| None;
        let ((sector, incidence, floor, z), _) = with_session(budget, || {
            let torus = ProjectedChart::Torus {
                major: S::from_f64(1.2),
            };
            let ((), decisions) = record(|| {
                hull_sector::<S>(&hull.pieces[0], 0, &torus, Positivity::Metres, band)
                    .expect("both channels hold")
            });
            let sector: Vec<_> = decisions
                .iter()
                .filter(|d| d.predicate == ProjectedRead::Sector.erased())
                .map(|d| revalue(d.node, &none))
                .collect();
            let plane = Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
            }
            .fixture_at(geom_core::lift::Embed);
            let (incidence, floor) = net_incidence(
                &hull,
                (S::zero(), S::one()),
                Locus::Carrier,
                &plane,
                S::from_f64(0.25),
                band,
            )
            .expect("the plane's part is certified");
            // What a decision reads of a held number, off its record.
            let node = |x: Held<S>| {
                let (_, decisions) = record(|| {
                    decide(
                        crate::pcurve_cache::EnvelopeRead::Term,
                        Margin::held(x),
                        band,
                    )
                });
                let [read] = decisions.as_slice() else {
                    panic!("one decision: {decisions:?}")
                };
                revalue(read.node, &none)
            };
            let z = [Nappe::Opening, Nappe::Mirror].map(|nappe| {
                let cone: Meters<Held<S>> = Meters::Cone {
                    radius: Held::read(S::zero()),
                    sin: Held::read(S::from_f64(0.6)),
                    cos: Held::read(S::from_f64(0.8)),
                    locus: Locus::Nappe(nappe),
                };
                node(cone.axial_floor((Held::bound(0.5), Held::bound(2.0))))
            });
            (sector, node(incidence), node(floor), z)
        });
        assert_eq!(
            sector,
            [None, None],
            "x_lo (1.0), tube_lo (2.0): the sector's channels"
        );
        assert_eq!(incidence, None, "f_sup: the plane's incidence");
        assert_eq!(floor, None, "rho_lo: the Lipschitz floor");
        assert_eq!(z, [None, None], "z.0, z.1: the axial floor on each nappe");
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod turn_rows;

#[cfg(test)]
#[allow(clippy::panic)]
mod one_reading_rows;

#[cfg(test)]
#[allow(clippy::panic)]
mod old_formula_rows;

#[cfg(test)]
#[allow(clippy::expect_used)]
mod sweep_rows;
