//! **Two splines on one basis, and how far they part** ([`farthest_pair`],
//! [`one_surface`], [`surfaces_part`]).
//!
//! **Why the net decides it.** On one basis with one set of weights
//! `wᵢ > 0`, `C(t) − D(t) = Σ Rᵢ(t)·(Pᵢ − Qᵢ)` with the rational basis
//! `Rᵢ(t) = Nᵢ(t)·wᵢ / Σ Nⱼ(t)·wⱼ`, which is non-negative and sums to one.
//! So `|C(t) − D(t)| ≤ maxᵢ |Pᵢ − Qᵢ|` ([`farthest_pair`]), and a surface's
//! tensor basis gives the same bound at every `(u, v)`. The curve walk
//! reads two spans by it (`curve_pair::walk`), and the face-pair door two
//! spline faces.
//!
//! **The converse does not hold**: one curve or surface has many nets, so
//! two nets apart say nothing of the two loci. That two spline faces are on
//! no one record is read off the faces' points instead
//! ([`hull_clearance`]).
//!
//! **One basis, for surfaces**, is read up to reversing either parameter,
//! swapping the two, and an affine map of each (`Fit`). Degrees,
//! multiplicities and weights compare exactly. So do knots that are the same
//! numbers; knots that agree only once each domain is mapped onto `[0, 1]`
//! are charged for what the map's rounding leaves between them
//! (`knot_charge`).

use geom::NurbsSurface;
use geom_core::k_stats::{Pick, choose};
use geom_core::spline::Knots;
use geom_core::{Band, Decide, Decided, Indeterminate, Margin, MarginDiag, Point3, Sign, Vec3};

geom_core::decisions! {
    /// What two spline surfaces' nets read.
    pub enum OneNetRead {
        /// Two nets on one basis are one surface.
        Surface,
        /// A point stands off a whole patch.
        OffPatch,
        /// Which control point bounds a direction.
        Support,
    }
}

/// **The farthest a pair of `pairs` parts**: two splines on one basis stay
/// within it of each other at every parameter whose basis functions are
/// those of the pairs (module docs).
pub fn farthest_pair<T: Decide>(pairs: impl IntoIterator<Item = (Point3<T>, Point3<T>)>) -> T {
    pairs
        .into_iter()
        .fold(T::zero(), |m, (p, q)| m.max((p - q).norm()))
}

/// **Two spline surfaces decided one**: every point of each within the
/// band's zero of its partner on the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OneSurface {
    /// The margin that decided it: the farthest pair of control points,
    /// with what the knots' rounding is charged.
    pub margin: MarginDiag,
    /// Whether the two charts' normals agree: each reversal turns the
    /// normal over, and so does swapping the parameters.
    pub charts_agree: bool,
}

/// **Why two nets decide nothing of their surfaces.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NetsUndecided {
    /// The two are on no one basis up to a reversal, a swap and an affine
    /// map of each parameter: nets that a knot inserted or a degree raised
    /// would compare are here.
    NoBasis,
    /// On one basis, the farthest pair of control points does not decide:
    /// in band, or unreadable.
    InBand(Indeterminate),
    /// On one basis, the farthest pair is decided past the band, which one
    /// surface on two nets does too.
    Past(Decided),
    /// Two maps between the nets both fit within the band's far edge, and
    /// turn the normal two ways: the patch lies within the band of itself
    /// folded, and has no side.
    Folded(MarginDiag),
}

/// One map between two nets' parameters, with how far the surfaces part
/// under it.
struct Fit<T> {
    /// The farthest pair of control points and the knots' charge.
    part: T,
    /// As [`OneSurface::charts_agree`].
    charts_agree: bool,
}

/// Every [`Fit`] of `b` onto `a`.
fn fits<T: Decide>(a: &NurbsSurface<T>, b: &NurbsSurface<T>) -> Vec<Fit<T>> {
    let mut out = Vec::new();
    for swapped in [false, true] {
        let turned = swapped.then(|| b.transposed());
        let b = turned.as_ref().unwrap_or(b);
        if a.control_counts() != b.control_counts() {
            continue;
        }
        for back_u in [false, true] {
            let turned = back_u.then(|| b.reversed_u());
            let b = turned.as_ref().unwrap_or(b);
            for back_v in [false, true] {
                let turned = back_v.then(|| b.reversed_v());
                let b = turned.as_ref().unwrap_or(b);
                if let Some(part) = part_on_one_basis(a, b) {
                    out.push(Fit {
                        part,
                        charts_agree: !(swapped ^ back_u ^ back_v),
                    });
                }
            }
        }
    }
    out
}

/// How far `a` and `b` part at equal parameters, each domain mapped onto
/// `[0, 1]`: [`farthest_pair`] and the knots' charge. `None` where the
/// degrees, multiplicities or weights differ.
fn part_on_one_basis<T: Decide>(a: &NurbsSurface<T>, b: &NurbsSurface<T>) -> Option<T> {
    let weights = a.weights().iter().zip(b.weights());
    if a.weights().len() != b.weights().len() || !weights.into_iter().all(|(&w, &x)| same(w, x)) {
        return None;
    }
    let charges = [
        knot_charge(a.knot_values_u(), b.knot_values_u())?,
        knot_charge(a.knot_values_v(), b.knot_values_v())?,
    ];
    let far = farthest_pair(a.control().iter().copied().zip(b.control().iter().copied()));
    let Some([cu, cv]) = both(charges) else {
        return Some(far);
    };
    let ends = |x: &[T]| {
        x.iter()
            .fold(None, |m: Option<(T, T)>, &w| {
                Some(m.map_or((w, w), |(lo, hi)| (lo.min(w), hi.max(w))))
            })
            .unwrap_or((T::one(), T::one()))
    };
    let (lightest, heaviest) = ends(a.weights());
    Some(far + (cu + cv) * diagonal(a.control()) * (heaviest / lightest))
}

/// The two charges, `None` where neither direction owes one.
fn both<T: Decide>([u, v]: [Option<T>; 2]) -> Option<[T; 2]> {
    (u.is_some() || v.is_some()).then(|| [u, v].map(|c| c.unwrap_or(T::zero())))
}

/// The diagonal of the points' box: no two points of their hull are
/// farther apart.
fn diagonal<T: Decide>(points: &[Point3<T>]) -> T {
    let Some(&first) = points.first() else {
        return T::zero();
    };
    let (lo, hi) = points.iter().fold((first, first), |(lo, hi), p| {
        (
            Point3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z)),
            Point3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z)),
        )
    });
    (hi - lo).norm()
}

/// Two numbers one, read exactly.
fn same<T: Decide>(s: T, t: T) -> bool {
    crate::curve_pair::compare(OneNetRead::Support, s, t) == Some(Sign::Zero)
}

/// **What two knot vectors' difference moves a spline by, per unit of its
/// net's diagonal and weight ratio**, each domain mapped onto `[0, 1]`.
/// `None` where the degrees or multiplicities differ, and `Some(None)`
/// where the knots are the same numbers, which owe nothing.
///
/// Moving one knot `ξ_l` of `Σ cᵢ·Nᵢ` changes it at the rate
/// `−Σ N̂ᵢ·(cᵢ − cᵢ₋₁)/(ξᵢ₊ₚ − ξᵢ)`, `N̂` the basis with `ξ_l` doubled
/// (Piegl and Tiller), which is non-negative and sums to at most one. Take
/// `cᵢ = wᵢ·(Pᵢ − x)` with `x` the point the first vector's spline stands at:
/// the numerator is zero there, each `|cᵢ − cᵢ₋₁|` is at most twice the
/// heaviest weight times the diagonal, and the point moves by the numerator
/// over a weight sum no less than the lightest. So the spline moves by at
/// most `2·Σ|Δξ| / min(ξᵢ₊ₚ − ξᵢ)` diagonals times the weights' ratio. On
/// the straight path from one vector to the other each `ξᵢ₊ₚ − ξᵢ` stays at
/// least the lesser of its two ends.
#[allow(clippy::option_option)]
fn knot_charge<T: Decide>(a: &Knots<T>, b: &Knots<T>) -> Option<Option<T>> {
    if a.structure() != b.structure() {
        return None;
    }
    let (a, b, degree) = (a.values(), b.values(), a.degree());
    if a.iter().zip(b).all(|(&s, &t)| same(s, t)) {
        return Some(None);
    }
    let unit = |k: &[T]| -> Vec<T> {
        // Indexing justified: a clamped vector is never empty.
        let (lo, hi) = (k[0], k[k.len() - 1]);
        k.iter().map(|&x| (x - lo) / (hi - lo)).collect()
    };
    let (a, b) = (unit(a), unit(b));
    let interior = degree + 1..a.len() - degree - 1;
    let moved = interior.fold(T::zero(), |m, i| m + (a[i] - b[i]).abs());
    // The runs `ξᵢ₊ₚ − ξᵢ` of the differenced net, `i` from 1 to its last.
    let least =
        |k: &[T]| (1..k.len() - degree - 1).fold(T::one(), |m, i| m.min(k[i + degree] - k[i]));
    Some(Some(T::from_f64(2.0) * moved / least(&a).min(least(&b))))
}

/// **Whether two spline surfaces are one, read on their nets** (module
/// docs): one map between the two parametrisations under which the
/// surfaces part by a distance decided zero.
///
/// # Errors
///
/// [`NetsUndecided`]: never that the two are apart.
pub fn one_surface<T: Decide>(
    a: &NurbsSurface<T>,
    b: &NurbsSurface<T>,
    band: Band,
) -> Result<OneSurface, NetsUndecided> {
    let read: Vec<_> = fits(a, b)
        .into_iter()
        .map(|fit| {
            let read = geom_core::k_stats::decide_reported(
                OneNetRead::Surface,
                Margin::of(fit.part),
                band,
            );
            (read, fit.charts_agree)
        })
        .collect();
    let zero = read.iter().find_map(|(r, agree)| match r {
        Ok(d) if d.sign == Sign::Zero => Some((d.margin, *agree)),
        _ => None,
    });
    let Some((margin, charts_agree)) = zero else {
        let open = read.iter().find_map(|(r, _)| r.as_ref().err());
        return Err(match (open, read.first()) {
            (Some(open), _) => NetsUndecided::InBand(open.clone().erased()),
            (None, Some((Ok(past), _))) => NetsUndecided::Past(*past),
            (None, _) => NetsUndecided::NoBasis,
        });
    };
    let folded = read
        .iter()
        .any(|(r, agree)| *agree != charts_agree && !matches!(r, Ok(d) if d.sign != Sign::Zero));
    if folded {
        return Err(NetsUndecided::Folded(margin));
    }
    Ok(OneSurface {
        margin,
        charts_agree,
    })
}

/// **How far `a` and `b` part at most, their normals agreeing where
/// `charts_agree`**: the least over the maps between their parametrisations.
/// `None` where no map fits. A bound to add another to, so it decides
/// nothing itself.
pub fn surfaces_part<T: Decide>(
    a: &NurbsSurface<T>,
    b: &NurbsSurface<T>,
    charts_agree: bool,
) -> Option<T> {
    fits(a, b)
        .into_iter()
        .filter(|fit| fit.charts_agree == charts_agree)
        .map(|fit| fit.part)
        .reduce(T::min)
}

/// The steps [`hull_clearance`] turns its direction in.
const TURNS: usize = 16;

/// **How far `p` stands off `patch`, from below**: the patch lies in the
/// hull of its control points, the weights being positive, so a unit `d`
/// with `d·(p − Pᵢ) ≥ m` at every control point puts the whole patch at
/// least `m` from `p`. The largest such `m` over the directions tried, or
/// not positive where none parts them.
///
/// Every direction gives a true bound, so which are tried decides only how
/// often a point off the patch is read as such. They are Gilbert's: from the
/// net's middle toward `p`, then each turned toward the control point that
/// bounded the last.
pub fn hull_clearance<T: Decide>(patch: &NurbsSurface<T>, p: Point3<T>) -> T {
    let from: Vec<Vec3<T>> = patch.control().iter().map(|&q| p - q).collect();
    let positive = |x: T| choose(OneNetRead::Support, Margin::of(x), "F63") == Pick::Positive;
    #[allow(clippy::cast_precision_loss)]
    let share = T::one() / T::from_f64(from.len() as f64);
    let mut x = from
        .iter()
        .fold(Vec3::new(T::zero(), T::zero(), T::zero()), |m, &v| {
            m + v * share
        });
    let mut best = -T::one();
    for _ in 0..TURNS {
        let length = x.norm();
        if !positive(length) {
            break;
        }
        let Some((least, at)) = from
            .iter()
            .map(|&v| (x.dot(v), v))
            .reduce(|m, n| if positive(m.0 - n.0) { n } else { m })
        else {
            break;
        };
        // The bound is the least over every control point, whichever the
        // choice above named.
        let bound = from.iter().fold(least, |m, &v| m.min(x.dot(v)));
        best = best.max(bound / length);
        let step = at - x;
        let run = step.dot(step);
        if !positive(run) {
            break;
        }
        let t = (-(x.dot(step)) / run).max(T::zero()).min(T::one());
        x = x + step * t;
    }
    best
}
