//! Certified [`Aabb`] constructors for curve carriers (C10, M5 PR 8):
//! a box is a cache with a **containment contract** — the carrier's
//! true locus over the stated span lies inside it — and each box is an
//! enclosure by the [`Interval`] arithmetic the conic doors run in, or,
//! for the spiric, by its scalar's own arithmetic on its period's
//! corners.
//! Nothing is charged beyond it (`[simple.conditioned]`).
//!
//! **No kernel door reads these boxes now.** An edge's region is its
//! cover (`crate::cover`, read through `Curve3::cover_over`), and every
//! box, reach and extent a consumer takes is a method on the cover.
//! These doors remain as the closed-form references the cover's rows
//! check against; [`ArcWindow`], the extremum of
//! a harmonic over a span, is the one body both read.
//!
//! **A wider box is a weaker answer, not a cheaper one**: a consumer
//! that reads non-overlap as its ANSWER loses that answer to width.
//!
//! They live HERE, not in the `bvh` crate, so the tree stays below the
//! geometry crate and each constructor sits next to the invariant it
//! cites. A conic arc's extent along an ARBITRARY direction is
//! [`conic_arc_extent_along`] (at the carrier's scalar) and
//! [`conic_arc_extent_along_bracketed`] (certified); the box doors are
//! the same closed form read along the world axes, so the extremum has
//! one body ([`ArcWindow`]).
//!
//! This is certified-box driver code, a **sole**-bound [`Bounds`] seam
//! under the 2026-07-29 amendment (geom-core `real.rs`, Bounds scope
//! rule): every scalar enters as the [`Interval`] of its
//! `[lo(), hi()]` bracket — save the spiric's, which
//! [`spiric_arc_aabb`] runs in its scalar's own arithmetic and
//! brackets once done — and poison (NaN) flows to the poison box,
//! which overlaps everything — the honest answer when no cheap
//! superset is known.
//!
//! **Not "allowlisted", which is what this said before.** The amendment
//! ratifies the box constructors to write the COMPOUND `Decide + Bounds`
//! form; these write the sole form, which needs no ratification, so
//! `scripts/gates/bounds-allowlist.sh` neither asks a marker here nor is
//! able to see it — a sole bracket bound is its planted must-not-fire
//! case. The rule covers this module; the gate does not.

use bvh::Aabb;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Bounds, Ends, Interval, Point3, Real, Vec3};

use crate::cover::{CoverSpan, ParamWindow};
use crate::curves::nurbs::NurbsCurve3;
use crate::curves::{Conic, Curve3};

/// A bracket as the certified scalar's enclosure of it. A value that
/// does not certify, poison among them, enters as NaI and leaves as NaN
/// bounds.
// sole-bounds: payload — a bracket entered as the Interval whose bounds alone the doors above read
// back; a dual's bracket is its value channel's
fn lift<T: Bounds>(x: T) -> Interval {
    let (lo, hi) = x.ends().map_or((f64::NAN, f64::NAN), Ends::pair);
    Interval::from_bounds(lo, hi)
}

/// **The extremum of an arc along one direction — the one home of it.**
///
/// Along any direction a conic arc's coordinate is a harmonic of its
/// parameter, `c + p·cos t + q·sin t`, with `p = semi_u·(û·n)` and
/// `q = semi_v·(v̂·n)`. Its crests `c ± A`, `A = √(p² + q²)`, stand
/// where `cos(t − t*) = ±1`. The whole turn ([`CoverSpan::Whole`]) holds
/// every crest, and asks nothing. A span given by its ends holds every
/// crest at half-width `h ≥ π`, which the window decides from `h`
/// alone, and a shorter one holds a crest iff its cosine against the
/// span's middle `m` is at least `cos h`. So each extreme is a
/// crest where the span holds it, and an end's reading where it does
/// not — between its two crests the harmonic is monotone.
///
/// **No comparison is written**: the in-span question is read by
/// [`Real::select_le_zero`], so the body runs at every scalar. At `f64`
/// it is the exact extremum to rounding. The cosine test runs only for
/// `h < π`, where, with `d ∈ [0, π]` the crest's angle from `m`,
/// `1 − cos(h − d) ≤ |cos h − cos d|`: a test misjudged by `δ` leaves
/// the end nearest the crest within `A·δ` of it. The turn test,
/// misjudged by `δ` of angle at `h ≈ π`, puts an end within `δ` of the
/// crest, which reads within `A·δ²/2` of it. At [`Interval`] an
/// undecided reading selects the hull of both candidates, so an
/// enclosure of the inputs yields an enclosure of the extent: the
/// certified reading the box doors take. Poison propagates through
/// every operation.
#[derive(Clone, Copy, Debug)]
pub struct ArcWindow<T: Real> {
    /// What asks whether a crest is in the span; `None` for the whole
    /// turn, which holds each.
    crests: Option<CrestTest<T>>,
    ends: [(T, T); 2],
    span: (T, T),
}

/// A span's middle `m` and half-width `h`, as its crest test reads them.
#[derive(Clone, Copy, Debug)]
struct CrestTest<T: Real> {
    cos_m: T,
    sin_m: T,
    cos_h: T,
    /// `π − h`: at most zero iff the span covers a full turn.
    turn_left: T,
}

impl<T: Real> CrestTest<T> {
    fn of(t0: T, t1: T) -> Self {
        let half = T::from_f64(0.5);
        let (sin_m, cos_m) = ((t0 + t1) * half).sin_cos();
        let h = ((t1 - t0) * half).abs();
        Self {
            cos_m,
            sin_m,
            cos_h: h.min(T::pi()).cos(),
            turn_left: T::pi() - h,
        }
    }
}

impl<T: Real> ArcWindow<T> {
    /// The window of the span `[t0, t1]`, in either orientation.
    pub fn new(t0: T, t1: T) -> Self {
        Self::of(ParamWindow::new(t0, t1).into())
    }

    /// **The window `span` states**: the whole turn holds every crest by
    /// being the whole turn, so no angle is compared with `π`.
    pub fn of(span: CoverSpan<T>) -> Self {
        let (t0, t1) = span.ends();
        Self {
            crests: match span {
                CoverSpan::Whole => None,
                CoverSpan::Window(_) => Some(CrestTest::of(t0, t1)),
            },
            ends: [t0.sin_cos(), t1.sin_cos()],
            span: (t0, t1),
        }
    }

    /// The span's two ends, as given; the whole turn's are
    /// [`CoverSpan::ends`]'.
    pub fn span(&self) -> (T, T) {
        self.span
    }

    /// `(sin, cos)` at each of the span's two ends.
    pub(crate) fn ends_sin_cos(&self) -> [(T, T); 2] {
        self.ends
    }

    /// **`held` where the span holds the crest of `p·cos t + q·sin t`,
    /// `beside` where it does not**: `held` on the whole turn, and
    /// elsewhere by a reading at most zero iff the crest is in the span,
    /// the lesser of `π − h`, at most
    /// zero where the span covers a full turn, and
    /// `A·cos h − (p·cos m + q·sin m)`, at most zero where a span short of
    /// a turn holds the crest. Short of a turn the first is positive, so
    /// the second decides. The lesser asks no question of the scalar, so
    /// a span given by its ends a turn apart, whose `π − h` an enclosure
    /// straddles, still reads its crest as held wherever the crest stands
    /// clear of its seam. The trough is the crest of `(−p, −q)`. An
    /// enclosure that cannot tell takes both ([`Real::select_le_zero`]).
    pub fn at_crest(&self, p: T, q: T, held: T, beside: T) -> T {
        let Some(test) = &self.crests else {
            return held;
        };
        let tilt = (p.powi(2) + q.powi(2)).sqrt() * test.cos_h - (p * test.cos_m + q * test.sin_m);
        test.turn_left.min(tilt).select_le_zero(held, beside)
    }

    /// The `(lo, hi)` of `c + p·cos t + q·sin t` over the span.
    pub fn extent(&self, c: T, p: T, q: T) -> (T, T) {
        let crest = (p.powi(2) + q.powi(2)).sqrt();
        let [(s0, c0), (s1, c1)] = self.ends;
        let (r0, r1) = (p * c0 + q * s0, p * c1 + q * s1);
        let (end_lo, end_hi) = (r0.min(r1), r0.max(r1));
        let hi = self.at_crest(p, q, crest, end_hi);
        let lo = self.at_crest(-p, -q, -crest, end_lo);
        (c + end_lo.min(lo), c + end_hi.max(hi))
    }

    /// **Where [`Self::extent`]'s greatest is**: `(cos t, sin t)` at the span's
    /// highest place of `p·cos t + q·sin t`, its crest where the span holds it
    /// and the higher end where it does not. A harmonic of no height is as high
    /// everywhere: a part turn then answers its start, and the whole turn
    /// `(0, 0)`, the conic's centre, which its hull holds.
    pub(crate) fn crest(&self, p: T, q: T) -> (T, T) {
        let flat = (p.powi(2) + q.powi(2)).sqrt();
        let swing = flat.max(T::from_f64(f64::MIN_POSITIVE));
        let [(s0, c0), (s1, c1)] = self.ends;
        let rise = (p * c1 + q * s1) - (p * c0 + q * s0);
        let at = |crest: T, start: T, stop: T| {
            let higher = rise.select_le_zero(start, stop);
            let at = self.at_crest(p, q, crest, higher);
            match self.crests {
                None => at,
                Some(_) => flat.select_le_zero(start, at),
            }
        };
        (at(p / swing, c0, c1), at(q / swing, s0, s1))
    }
}

/// The extent of `conic`'s arc over `window` along `n`, about `origin`.
fn extent_along<T: Real>(
    conic: &dyn Conic<T>,
    window: &ArcWindow<T>,
    origin: Point3<T>,
    n: Vec3<T>,
) -> (T, T) {
    conic.extent_along(window, origin, n)
}

/// The conic carrier read as the [`Interval`] of each value's bracket:
/// projected first ([`geom_core::scalar_map::MapScalar::projected`]), so
/// at a dual the brackets read are its value part's, then each number's
/// bracket ([`geom_core::scalar_map::Reads::read_brackets`]); `None` for
/// another kind. A conic's second reference direction is crossed after
/// the read, so its rounding is the interval's and not `T`'s.
// sole-bounds: payload — a conic carrier projected, then read as its value part's brackets
fn lifted<T: Bounds>(carrier: &Curve3<T>) -> Option<Curve3<Interval>>
where
    T::Value: geom_core::CertifiedEnclosure,
{
    use geom_core::scalar_map::{MapScalar, Reads};
    match carrier {
        Curve3::Circle(_) | Curve3::Ellipse(_) => Some(carrier.projected().read_brackets()),
        _ => None,
    }
}

/// **A circle or ellipse arc's extent along a direction**: the
/// `(lo, hi)` of `(P(t) − origin)·n` over the certified span
/// `[theta0, theta1]` (either orientation), at the carrier's own
/// scalar — the exact extremum where it lies in the span and the
/// end's value where it does not ([`ArcWindow`] carries the closed
/// form). `n` need not be unit: the extent is linear in it.
///
/// Comparison-free, so it serves a lane whose scalar has no ordering.
/// At [`Interval`] it is an enclosure of the extent; at `f64` it is
/// the extent to rounding, and a lane that must contain the locus
/// reads [`conic_arc_extent_along_bracketed`] instead.
///
/// `None` when `carrier` is not a `Circle` or an `Ellipse` (refuse
/// rather than guess).
pub fn conic_arc_extent_along<T: Real>(
    carrier: &Curve3<T>,
    theta0: T,
    theta1: T,
    origin: Point3<T>,
    n: Vec3<T>,
) -> Option<(T, T)> {
    Some(extent_along(
        carrier.conic()?,
        &ArcWindow::new(theta0, theta1),
        origin,
        n,
    ))
}

/// [`conic_arc_extent_along`] as a certified `f64` bracket: every
/// scalar enters as the [`Interval`] of its bracket and the extent is
/// read off that enclosure, so it contains the extent of every
/// realization of a bracketed description. Poison yields NaN ends.
// sole-bounds: payload — an arc's extent along a direction as an f64 bracket, as the arc
// constructors
pub fn conic_arc_extent_along_bracketed<T: Bounds>(
    carrier: &Curve3<T>,
    theta0: T,
    theta1: T,
    origin: Point3<T>,
    n: Vec3<T>,
) -> Option<(f64, f64)>
where
    T::Value: geom_core::CertifiedEnclosure,
{
    let lifted = lifted(carrier)?;
    let conic = lifted.conic()?;
    let origin = Point3::new(lift(origin.x), lift(origin.y), lift(origin.z));
    let n = Vec3::new(lift(n.x), lift(n.y), lift(n.z));
    let (lo, hi) = extent_along(
        conic,
        &ArcWindow::new(lift(theta0), lift(theta1)),
        origin,
        n,
    );
    Some((certified_lo(lo), certified_hi(hi)))
}

/// The box of a circle or ellipse arc: per world axis the
/// [`ArcWindow`] extent of that coordinate — the directional extremum
/// read along `x̂`, `ŷ`, `ẑ` — at the certified scalar, hulled with the
/// endpoint seeds.
// sole-bounds: payload — the body the circle and ellipse constructors above share
fn conic_frame_aabb<T: Bounds>(
    conic: &dyn Conic<Interval>,
    theta0: T,
    theta1: T,
    end0: Point3<T>,
    end1: Point3<T>,
) -> Aabb {
    // Endpoint hull: always inside the box (2 points — never empty).
    let mut b = Aabb::from_points([end0, end1]).unwrap_or_else(Aabb::poison);
    let window = ArcWindow::new(lift(theta0), lift(theta1));
    for (n, min, max) in [
        (Vec3::unit_x(), &mut b.min_x, &mut b.max_x),
        (Vec3::unit_y(), &mut b.min_y, &mut b.max_y),
        (Vec3::unit_z(), &mut b.min_z, &mut b.max_z),
    ] {
        let (lo, hi) = extent_along(conic, &window, Point3::origin(), n);
        *min = pfold(*min, certified_lo(lo), f64::min);
        *max = pfold(*max, certified_hi(hi), f64::max);
    }
    b.whole_poison()
}

/// NaN-propagating fold: `f64::min`/`max` ignore NaN, which would
/// silently narrow poison away (D4 ¶2).
fn pfold(a: f64, b: f64, f: fn(f64, f64) -> f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        f(a, b)
    }
}

/// The certified-conservative box of a **circular arc**: the carrier's
/// `Circle` frame over the certified span `[theta0, theta1]`, seeded
/// with the arc's (certified) endpoint points `end0`/`end1`.
///
/// Per world axis the coordinate is `cᵢ + r·uᵢ·cos t + r·vᵢ·sin t`
/// (`v = axis × u_ref`), whose extent over the span is the
/// [`ArcWindow`] closed form: `cᵢ ± r·√(uᵢ² + vᵢ²)` where that
/// extremum lies in the span, an end's value where it does not. It is
/// evaluated at [`Interval`] over every scalar's bracket, so a
/// bracketed radius, frame or span yields a box containing every
/// realization. The endpoints enter as brackets; residual padding
/// (vertices sit on carriers only up to certification) is the
/// CALLER's `Aabb::padded` obligation, exactly as for vertex-extent
/// boxes.
///
/// `None` when `carrier` is not a `Circle` (the caller named the wrong
/// lane — refuse loudly rather than guess). Poison anywhere yields
/// poison bounds, which overlap everything.
// sole-bounds: payload — an f64 box of an arc; D9 makes a dual's box the value channel's
pub fn circle_arc_aabb<T: Bounds>(
    carrier: &Curve3<T>,
    theta0: T,
    theta1: T,
    end0: Point3<T>,
    end1: Point3<T>,
) -> Option<Aabb>
where
    T::Value: geom_core::CertifiedEnclosure,
{
    let Curve3::Circle(_) = carrier else {
        return None;
    };
    let lifted = lifted(carrier)?;
    let Curve3::Circle(conic) = &lifted else {
        return None;
    };
    Some(conic_frame_aabb(conic, theta0, theta1, end0, end1))
}

/// The certified-conservative box of an **ellipse arc**: the carrier's
/// `Ellipse` frame over the certified span `[theta0, theta1]`, seeded
/// with the arc's certified endpoints — [`circle_arc_aabb`] with the
/// frame components scaled by their semi-axes, per world axis
/// `cᵢ + major·uᵢ·cos t + minor·vᵢ·sin t`.
///
/// `None` when `carrier` is not an `Ellipse` (wrong lane — refuse
/// loudly rather than guess). Residual padding stays the caller's
/// `Aabb::padded` obligation, as for every certified box.
// sole-bounds: payload — as the arc constructor above
pub fn ellipse_arc_aabb<T: Bounds>(
    carrier: &Curve3<T>,
    theta0: T,
    theta1: T,
    end0: Point3<T>,
    end1: Point3<T>,
) -> Option<Aabb>
where
    T::Value: geom_core::CertifiedEnclosure,
{
    let Curve3::Ellipse(_) = carrier else {
        return None;
    };
    let lifted = lifted(carrier)?;
    let Curve3::Ellipse(conic) = &lifted else {
        return None;
    };
    Some(conic_frame_aabb(conic, theta0, theta1, end0, end1))
}

/// The box of a SPIRIC carrier's whole period, in closed form and
/// **independent of the cover's construction**: the world box of the
/// oval's four period corners `c + n·d + m·f ± a·r`, `f` at the two
/// ends of its range ([`crate::curves::spiric_f_range`]),
/// `n = u_ref`, `m = axis × u_ref`, `a = axis`, in `T`'s own
/// arithmetic, and hulled with the endpoints exactly as
/// [`ellipse_arc_aabb`] is. It reads no tube, no window and no
/// [`ArcWindow`], so the cover's rows hold the cover against it as a
/// second spelling of the period's box, not as a copy of the cover's
/// arm. A C10 superset: the exact per-axis extremes need a
/// transcendental root and are not owed. Off-regime data
/// (`ρ_min² < d²`) roots at poison, and gives the poison box.
///
/// `None` when `carrier` is not a `Spiric` (wrong lane — refuse loudly
/// rather than guess). Residual padding stays the caller's
/// `Aabb::padded` obligation, as for every certified box.
// sole-bounds: payload — as the arc constructors above — the whole-period amplitude box
pub fn spiric_arc_aabb<T: Bounds>(
    carrier: &Curve3<T>,
    end0: Point3<T>,
    end1: Point3<T>,
) -> Option<Aabb> {
    let Curve3::Spiric {
        frame,
        ring,
        offset,
    } = *carrier
    else {
        return None;
    };
    let major_radius = ring.major_radius();
    let minor_radius = ring.minor_radius();
    let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
    let (f_lo, f_hi) = crate::curves::spiric_f_range(major_radius, minor_radius, offset);
    let (m, base, tip) = (
        axis.cross(u_ref),
        center + u_ref * offset,
        axis * minor_radius,
    );
    let corners = [
        base + m * f_lo + tip,
        base + m * f_lo - tip,
        base + m * f_hi + tip,
        base + m * f_hi - tip,
        end0,
        end1,
    ];
    Some(Aabb::from_points(corners).unwrap_or_else(Aabb::poison))
}

/// The certified-conservative box of a conic ARC, whichever conic the
/// carrier is: [`circle_arc_aabb`] for a `Circle`, [`ellipse_arc_aabb`]
/// for an `Ellipse`, [`spiric_arc_aabb`] for a `Spiric` (a quartic, not
/// a conic, but the same closed-form-kind lane) — one match on the
/// kind, so a consumer that has already decided "this edge is a
/// closed-form kind" reads one door. `None` for a
/// `Line` or `Nurbs` carrier: those kinds have their own rule (the
/// chord; the control hull, [`nurbs_curve_aabb`]) and this door refuses
/// rather than guesses. Everything else — span restriction, outward
/// rounding, poison — is
/// the kind door's contract, verbatim.
// sole-bounds: payload — the one-match dispatcher over the three arc constructors above
pub fn conic_arc_aabb<T: Bounds>(
    carrier: &Curve3<T>,
    theta0: T,
    theta1: T,
    end0: Point3<T>,
    end1: Point3<T>,
) -> Option<Aabb>
where
    T::Value: geom_core::CertifiedEnclosure,
{
    match carrier {
        Curve3::Circle(..) => circle_arc_aabb(carrier, theta0, theta1, end0, end1),
        Curve3::Ellipse(..) => ellipse_arc_aabb(carrier, theta0, theta1, end0, end1),
        Curve3::Spiric { .. } => spiric_arc_aabb(carrier, end0, end1),
        Curve3::Line(_) | Curve3::Nurbs(_) | Curve3::Periodic(_) => None,
    }
}

/// The certified-conservative box of a NURBS curve: the AABB of its
/// control-point brackets. Sound by the convex-hull property — every
/// curve point is a convex combination of control points because the
/// basis functions are nonnegative and the weights are **strictly
/// positive by construction** (the PR 3 positive-weights invariant,
/// enforced by [`NurbsCurve3::new`]; negative weights would void
/// convexity, Book p. 293). Valid over the whole domain, a fortiori
/// over any certified span (span-tight hulls via knot refinement are a
/// later sharpening; a wider box still contains the locus). No
/// arithmetic — brackets only — so no rounding to pad.
///
/// **A net that is not finite yields the poison box**, which overlaps
/// everything ([`NurbsCurve3::is_finite`]). A NaN coordinate would
/// poison the fold's box whole anyway ([`Aabb::from_points`]); the
/// screen is what catches a `±∞` coordinate, which folds to a box with
/// an infinite end rather than one that bounds nothing.
// sole-bounds: payload — bracket reads only, no arithmetic on the bracket
pub fn nurbs_curve_aabb<T: Bounds>(curve: &NurbsCurve3<T>) -> Aabb {
    if !curve.is_finite() {
        return Aabb::poison();
    }
    Aabb::from_points(curve.control().iter().copied()).unwrap_or_else(Aabb::poison)
}
