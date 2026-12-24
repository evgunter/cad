//! **Two walls that leave what they share to opposite sides of a plane**:
//! the pair pass's reading beside a shared row or corner that holds where
//! the walls run on smoothly into one another, which a crossing angle does
//! not ([`super::four::row_cover`]).
//!
//! # The reading
//!
//! Let `F = S₁ − S₂` over a box `X` of the product of the two charts, and
//! let each held coordinate be measured inward from the end it is held at,
//! in metres by the greatest speed it has over `X`: `d ≥ 0` bounds how far
//! the wall's point stands from where that coordinate is held. `J` is
//! `F`'s Jacobian over `X` in those metres, an enclosure, and `cₖ` its
//! column at an inward coordinate.
//!
//! **At a corner** all four coordinates are held. If a direction `n` has
//! `n·cₖ ≥ q > 0` over `X` for each `k`, then a solution `d` in `X` has
//! `0 = n·F(0) + Σ dₖ (n·cₖ)`, by the mean value along the segment from
//! the corner, so `Σ dₖ ≤ |F(0)| / q`.
//!
//! **Beside a row** two coordinates are held, and the other two run along
//! it. Take the row's state at the solution's own coordinate along the
//! first chart. The solution stands from it by `d₁`, `d₂` and a step `τ`
//! along the second chart, whose column is `T`. With `m` a unit direction
//! near `T`, `t = inf m·T > 0` and `g` the gap of the row's two images,
//!
//! - `m`'s part of `F = 0` gives `|τ| ≤ (d₁|m·c₁| + d₂|m·c₂| + g) / t`,
//! - `n`'s part gives `Σ dₖ (n·cₖ) ≤ |n·T| |τ| + g`,
//!
//! so with `qₖ = inf n·cₖ − (|n·T|/t) sup|m·cₖ|` and `q` the lesser, where
//! that is positive, `d₁ + d₂ ≤ g (1 + |n·T|/t) / q`.
//!
//! Either way every solution in `X` lies within that **reach** of what the
//! walls share. Where the reach is decided zero in the band the section in
//! `X` is the shared row or corner: a closed loop there is on the edge that
//! runs along it, whose own reading answers for it.
//!
//! # Where it is well posed
//!
//! `q` is the sine of half the angle the walls open by, less the box's
//! variation: one where they run on smoothly, `√½` at a square crease, and
//! zero only where they fold back on one another. There the walls do lie
//! on each other beside the row, and nothing reads the pair clear.
//!
//! `n` and `m` are proposals, taken off the box's middle Jacobian. Any
//! choice is sound: the bounds are read over the enclosure.

use geom_core::Interval;
use geom_core::interval::certification::Certification;
use geom_core::interval::{certified_hi, certified_lo, middle_of};

/// `J`'s column `k`.
fn column(j: &[[Interval; 4]; 3], k: usize) -> [Interval; 3] {
    core::array::from_fn(|r| j[r][k])
}

/// The column's middle.
fn middle(c: [Interval; 3]) -> [f64; 3] {
    c.map(middle_of)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `a + s·b`.
fn plus(a: [f64; 3], s: f64, b: [f64; 3]) -> [f64; 3] {
    core::array::from_fn(|i| a[i] + s * b[i])
}

/// `v` at unit length, `None` where it has none.
fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let n = dot(v, v).sqrt();
    (n.is_finite() && n > 0.0).then(|| v.map(|x| x / n))
}

/// `n·c`, enclosed.
fn along(n: [f64; 3], c: [Interval; 3]) -> Interval {
    (0..3).fold(Interval::point(0.0), |sum, i| {
        sum + Interval::point(n[i]) * c[i]
    })
}

/// The greatest `|x|`; `NaN` where `x` is no enclosure.
fn most(x: Interval) -> f64 {
    let (lo, hi) = (certified_lo(x), certified_hi(x));
    if lo.is_nan() || hi.is_nan() {
        f64::NAN
    } else {
        lo.abs().max(hi.abs())
    }
}

/// **The unit direction whose least product with the unit vectors `cs` is
/// greatest**, as a proposal: at the optimum two or three of the products
/// are equal, so the candidates are each pair's bisector and each triple's
/// equal-product direction, either way round.
fn proposal(cs: &[[f64; 3]]) -> Option<[f64; 3]> {
    let mut best: Option<(f64, [f64; 3])> = None;
    let mut offer = |v: [f64; 3]| {
        for v in [v, v.map(|x| -x)] {
            let Some(n) = unit(v) else { continue };
            let least = cs.iter().map(|&c| dot(n, c)).fold(f64::INFINITY, f64::min);
            if best.is_none_or(|(b, _)| least > b) {
                best = Some((least, n));
            }
        }
    };
    for (i, &a) in cs.iter().enumerate() {
        for (j, &b) in cs.iter().enumerate().skip(i + 1) {
            offer(plus(a, 1.0, b));
            for &c in cs.iter().skip(j + 1) {
                offer(plus(plus(cross(a, b), 1.0, cross(b, c)), 1.0, cross(c, a)));
            }
        }
    }
    best.map(|(_, n)| n)
}

/// `J` with each coordinate in metres, by the greatest length of its own
/// column over the box, and each column in `inward` turned to point into
/// the domain. `None` where a column has no length or no bound.
fn metres(mut j: [[Interval; 4]; 3], inward: &[(usize, bool)]) -> Option<[[Interval; 4]; 3]> {
    for k in 0..4 {
        let length = certified_hi(
            column(&j, k)
                .into_iter()
                .map(|x| Interval::point(most(x)))
                .fold(Interval::point(0.0), |sum, x| sum + x * x)
                .sqrt(),
        );
        if !(length > 0.0 && length.is_finite()) {
            return None;
        }
        let per = if inward.contains(&(k, false)) {
            -length
        } else {
            length
        };
        for row in &mut j {
            row[k] = row[k] / Interval::point(per);
        }
    }
    Some(j)
}

/// **How far a solution in the box can stand from the corner both charts
/// share**, in metres (module docs): `j` the Jacobian over the box, which
/// holds the corner, `low[k]` whether coordinate `k` is held at its low
/// end, `gap` a bound on `|F|` at the corner. `None` where no direction
/// parts the walls.
pub(super) fn corner_reach(j: [[Interval; 4]; 3], low: [bool; 4], gap: f64) -> Option<f64> {
    let held: [(usize, bool); 4] = core::array::from_fn(|k| (k, low[k]));
    let j = metres(j, &held)?;
    let cs: [[Interval; 3]; 4] = core::array::from_fn(|k| column(&j, k));
    let mids = cs
        .iter()
        .map(|&c| unit(middle(c)))
        .collect::<Option<Vec<_>>>()?;
    let n = proposal(&mids)?;
    let q = cs
        .iter()
        .map(|&c| certified_lo(along(n, c)))
        .fold(f64::INFINITY, |a, b| if b.is_nan() { b } else { a.min(b) });
    reach(gap, 0.0, q)
}

/// **How far a solution in the box can stand from the row both charts
/// share**, in metres (module docs): `held` the two coordinates held, each
/// with whether it is held at its low end, `beside` the second chart's
/// coordinate along the row, `gap` a bound on the distance between the
/// row's two images. The caller's box holds the row's state at each of its
/// coordinates along the first chart. `None` where no direction parts the
/// walls.
pub(super) fn row_reach(
    j: [[Interval; 4]; 3],
    held: [(usize, bool); 2],
    beside: usize,
    gap: f64,
) -> Option<f64> {
    let j = metres(j, &held)?;
    let t = column(&j, beside);
    let m = unit(middle(t))?;
    let cs = held.map(|(k, _)| column(&j, k));
    // Each inward column less its part along the row.
    let across = |c: [Interval; 3]| {
        let c = middle(c);
        unit(plus(c, -dot(c, m), m))
    };
    let n = proposal(&[across(cs[0])?, across(cs[1])?])?;
    let t_least = certified_lo(along(m, t));
    if t_least.is_nan() || t_least <= 0.0 {
        return None;
    }
    let slope = certified_hi(Interval::point(most(along(n, t))) / Interval::point(t_least));
    let q = cs
        .iter()
        .map(|&c| {
            certified_lo(
                Interval::point(certified_lo(along(n, c)))
                    - Interval::point(slope) * Interval::point(most(along(m, c))),
            )
        })
        .fold(f64::INFINITY, |a, b| if b.is_nan() { b } else { a.min(b) });
    reach(gap, slope, q)
}

/// `gap (1 + slope) / q`, rounded up; `None` unless `q` is positive.
fn reach(gap: f64, slope: f64, q: f64) -> Option<f64> {
    if !(q > 0.0 && gap >= 0.0 && slope >= 0.0) {
        return None;
    }
    let out = certified_hi(
        Interval::point(gap) * (Interval::point(1.0) + Interval::point(slope)) / Interval::point(q),
    );
    out.is_finite().then_some(out)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_precision_loss
)]
mod rows;
