//! **How far two faces part off a shared edge**: the one meter an edge's
//! class is read by, a crease or a tangency (`crates/topo/README.md`,
//! the material wedge-angle predicate).
//!
//! At a station the faces leave the edge at the angle `θ` between their
//! tangent planes, taken off the nearest of `0`, `π` and `2π`, and bend
//! toward or from each other by their relative normal curvature across
//! the edge, `κ_rel`. The greatest parting the first two orders give
//! over the narrower face's run `R` off the station is
//!
//! `m = max over 0 ≤ s ≤ R of (sin θ·s − ½|κ_rel|·s²)`,
//!
//! which is `sin θ·R − ½|κ_rel|R²` where the run ends first
//! (`q = |κ_rel|·R / sin θ ≤ 1`) and `sin²θ / 2|κ_rel|` where the bend
//! turns the faces back first: `sin θ · R·g(q)`,
//! `g(q) = (1 − ½·min(q, 1)) / max(q, 1)`. The curvature is read
//! unsigned, so whichever way the bend goes it takes parting off.
//!
//! **`s` is the distance off the station along the plane across the
//! edge.** A run read as a straight distance from the station to a point
//! of the face ([`crate::ReadAcross`]) is no longer than the face's
//! section to that point, so it is a run from below.
//!
//! A crease is read from below, the run from below and the curvature
//! from above, and a tangency from above, the other way round; a parting
//! that is neither is in band. `m` grows with `sin θ` and `R` and
//! shrinks with `|κ_rel|`, so the two readings hold the parting between
//! them.
//!
//! # The relative curvature's two bounds
//!
//! The plane across the edge holds both faces' normals, so each face's
//! section by it is a normal section, of the curvature `kᵢ` the face has
//! along its own direction square to the edge, `n̂ᵢ × τ̂`, read against its
//! own normal. Take `k₂` with the sign of `n̂₁·n̂₂`, so the two are read
//! against normals on one side. In the frame of the first face's tangent
//! plane the first section is `½k₁s²` and the second the line at `θ` with
//! its own bend, whose second-order coefficient, along the second face's
//! direction, is `k₂·cos θ − k₁·cos²θ` twice over: that is
//! `cos θ·[(k₂ − k₁) + k₁(1 − cos θ)]`. As `θ ∈ [0, π/2]`,
//! `1 − cos θ ≤ sin²θ`, and the frame may be either face's, so
//!
//! `|κ_rel| ≤ min(|k₁ − k₂| + sin²θ·K, |k₁| + |k₂|)` and
//! `|κ_rel| ≥ (1 − sin²θ)·(|k₁ − k₂| − sin²θ·K)`, `K = max(|k₁|, |k₂|)`,
//!
//! the lower one's factor for `cos θ ≥ 1 − sin²θ`. `|k₁ − k₂|` alone is
//! no bound from above: two faces of one large curvature at a shallow
//! angle read zero by it, and are off by `sin²θ·K`.
//!
//! **`θ` past `π/2` does not arise.** Two tangent planes meet at an angle
//! and its supplement; the parting is off the nearest coincidence of the
//! planes, so `θ` is the acute one, and `sin θ` is one value for both.
//! A wedge near `0` or `2π`, whose outward normals are opposed, is read
//! the same way: `n̂₁·n̂₂ < 0` there, and turning the second normal over
//! turns `k₂`'s sign with it, so the difference is still the two
//! sections' own.

use geom_core::k_stats::{decide_reported, detached, gate_rejection, splice, splice_superseded};
use geom_core::{Band, Decide, Decided, Indeterminate, Lever, Margin, Point3, Real, Sign, SizedPass, Vec3};

use crate::dihedral::{DIHEDRAL_WEDGE_ROWS, FaceJet, Station};
use crate::reach::ReachBounds;

/// **What is known of the edge at the point a class is read at**.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Aim<T: Real> {
    /// The point alone.
    Point,
    /// The edge's direction there.
    Along(Vec3<T>),
    /// The station of the edge itself.
    At(Station<T>),
}

impl<T: Real> Aim<T> {
    /// The edge's direction, where it is known.
    pub(crate) fn tangent(&self) -> Option<Vec3<T>> {
        match self {
            Self::Point => None,
            Self::Along(tangent) => Some(*tangent),
            Self::At(station) => Some(station.tangent()),
        }
    }

    /// The station, where the point is one.
    pub(crate) fn station(&self) -> Option<&Station<T>> {
        match self {
            Self::At(station) => Some(station),
            Self::Point | Self::Along(_) => None,
        }
    }
}

/// **Two faces' relative curvature across an edge at a station**, held
/// between two bounds, unsigned (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) struct AcrossBend<T> {
    below: T,
    above: T,
}

impl<T: Decide> AcrossBend<T> {
    /// The bounds at `p` off the faces' own curvatures along the
    /// directions square to `tangent`, their normals at the sine `sin`.
    pub(crate) fn along(
        [f1, f2]: [FaceJet<'_, T>; 2],
        p: Point3<T>,
        tangent: Vec3<T>,
        sin: T,
    ) -> Self {
        let tau = tangent.normalize();
        let own = |f: FaceJet<'_, T>| {
            let (n, length) = f.normal(p).direction_and_length();
            (f.bend(p, n.cross(tau).normalize(), length), n)
        };
        let ((k1, n1), (k2, n2)) = (own(f1), own(f2));
        // copysign-mint: asked — the second face's curvature is read against the normal on the first's side
        Self::of(k1, k2 * n1.dot(n2).unit_sign(), sin)
    }

    /// The bounds of two sections' curvatures `k1` and `k2`, read against
    /// normals on one side.
    fn of(k1: T, k2: T, sin: T) -> Self {
        let turn = sin.powi(2) * k1.abs().max(k2.abs());
        let apart = (k1 - k2).abs();
        Self {
            below: ((T::one() - sin.powi(2)) * (apart - turn)).max(T::zero()),
            above: (apart + turn).min(k1.abs() + k2.abs()),
        }
    }

    /// The bounds where the edge's direction is not in hand: nothing from
    /// below, and from above the two faces' greatest curvatures.
    pub(crate) fn any_way(faces: [FaceJet<'_, T>; 2], p: Point3<T>) -> Self {
        Self::within(faces.map(|f| f.tightest_radius(p)))
    }

    /// [`Self::any_way`] of two faces bending at no less than the radii
    /// `tightest`.
    pub(crate) fn within([a, b]: [T; 2]) -> Self {
        Self {
            below: T::zero(),
            above: T::one() / a + T::one() / b,
        }
    }
}

/// The lever the sine is metered over at the run `run`: `R·g(q)`
/// (module docs).
fn lever_over<T: Real>(sin: T, bend: T, run: Lever<T>) -> Lever<T> {
    let q = bend * run.length() / sin;
    let kept = (T::one() - q.min(T::one()) / T::integer(2)) / q.max(T::one());
    Lever::of_consumed_extent(run.length() * kept)
}

/// The parting at `run`, decided. Where the sine and the bend are both
/// zero the bend's turning point is `0/0`, and the first order alone,
/// which the parting is never past, answers a Zero.
fn at_run<T: Decide>(
    sin: T,
    bend: T,
    run: Lever<T>,
    band: Band,
) -> Result<(Decided, Lever<T>), Indeterminate> {
    let name = DIHEDRAL_WEDGE_ROWS.name;
    let lever = lever_over(sin, bend, run);
    let (read, log) = detached(|| decide_reported(name, Margin::levered(sin, lever), band));
    if matches!(&read, Err(diag) if diag.margin.is_invalid()) {
        let (first, first_log) =
            detached(|| decide_reported(name, Margin::levered(sin, run), band));
        if let Ok(
            decided @ Decided {
                sign: Sign::Zero, ..
            },
        ) = first
        {
            splice(first_log);
            return Ok((decided, run));
        }
    }
    splice(log);
    read.map(|decided| (decided, lever))
}

/// **The parting at a station, decided** (module docs): Positive a
/// crease, Zero a tangency, with the lever the crease's sine was metered
/// over. The run at the station itself is read only where the run every
/// station has does not settle a crease
/// ([`crate::ReadAcross::run_at`]).
///
/// # Errors
///
/// The parting in band from below, or from above where it is Zero from
/// below; the straddle, where the two read apart; a Zero nothing bounds
/// from above.
pub(crate) fn decide_parting<T: Decide>(
    sin: T,
    bend: AcrossBend<T>,
    reach: ReachBounds<'_, T>,
    station: Option<&Station<T>>,
    band: Band,
) -> Result<(Decided, Lever<T>), Indeterminate> {
    let (mut lower, mut log) = detached(|| at_run(sin, bend.above, reach.run(), band));
    let settled = matches!(&lower, Ok((d, _)) if d.sign != Sign::Zero);
    if !settled
        && let Some(run) = station.and_then(|station| reach.run_at(station))
    {
        splice_superseded(log);
        (lower, log) = detached(|| at_run(sin, bend.above, run, band));
    }
    splice(log);
    let (lower, lever) = lower?;
    if lower.sign != Sign::Zero {
        return Ok((lower, lever));
    }
    let name = DIHEDRAL_WEDGE_ROWS.name;
    let above = reach.run_above();
    // The first order, which the parting is never past.
    let mut upper = None;
    if let Some(run) = above {
        let (first, log) = detached(|| decide_reported(name, Margin::levered(sin, run), band));
        if matches!(&first, Ok(d) if d.sign == Sign::Zero) {
            splice(log);
            return Ok((lower, lever));
        }
        splice_superseded(log);
        upper = Some(first);
    }
    let lever_above = above.map_or_else(
        || Lever::of_consumed_extent(sin / (T::integer(2) * bend.below)),
        |run| lever_over(sin, bend.below, run),
    );
    let (second, log) =
        detached(|| decide_reported(name, Margin::levered(sin, lever_above), band));
    let second = match (second, upper) {
        // A bend read as nothing from below bounds nothing: the first
        // order's reading stands.
        (Err(diag), first) if diag.margin.is_invalid() => {
            splice_superseded(log);
            match first {
                Some(first) => first?,
                None => return Err(gate_rejection(name, lower, band, SizedPass::NonZero)),
            }
        }
        (second, _) => {
            splice(log);
            second?
        }
    };
    if second.sign == Sign::Zero {
        return Ok((lower, lever));
    }
    Err(geom_core::k_stats::straddle(
        DIHEDRAL_WEDGE_ROWS.straddle,
        lower,
        second,
        band,
    ))
}
