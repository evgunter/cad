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
//! multiplicities and weights compare exactly; *not yet* weights that
//! differ by one common factor, which are the same basis
//! (`work/sectarms/two-faces-on-one-spline-surface-are-not-read-as-one.md`).
//! So do knots that are the same
//! numbers; knots that agree only once each domain is mapped onto `[0, 1]`
//! are charged for what the map's rounding leaves between them
//! (`knot_charge`).

use core::ops::{Add, Mul};

use geom::NurbsSurface;
use geom_core::k_stats::{Pick, steer};
use geom_core::spline::Knots;
use geom_core::spline::pieces::{channel_row, span_row};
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
        /// Whether two faces are on one spline surface (zero), or each has
        /// a point off the other's patch (positive).
        Pair,
        /// Whether two faces decided on one surface face one way.
        Facing,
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

/// Every [`Fit`] between `a` and `b`, the same whichever is named first.
/// Reversing a parameter and mapping its domain round the knots, so each map
/// is read twice, once turning each net, and the larger part is kept: either
/// bounds how far the two stand apart.
fn fits<T: Decide>(a: &NurbsSurface<T>, b: &NurbsSurface<T>) -> Vec<Fit<T>> {
    let mut out = Vec::new();
    for swapped in [false, true] {
        for back_u in [false, true] {
            for back_v in [false, true] {
                // `b` swapped and then reversed is `a` where `a` reversed and
                // then swapped is `b`.
                let turned_b = reversed(turned(b, swapped), back_u, back_v);
                let turned_a = turned(&reversed(a.clone(), back_u, back_v), swapped);
                let parts = [
                    part_on_one_basis(a, &turned_b),
                    part_on_one_basis(b, &turned_a),
                ];
                if let [Some(one), Some(other)] = parts {
                    out.push(Fit {
                        part: one.max(other),
                        charts_agree: !(swapped ^ back_u ^ back_v),
                    });
                }
            }
        }
    }
    out
}

/// `net`, its parameters swapped where `swapped`.
fn turned<T: Decide>(net: &NurbsSurface<T>, swapped: bool) -> NurbsSurface<T> {
    if swapped {
        net.transposed()
    } else {
        net.clone()
    }
}

/// `net`, each parameter reversed as named.
fn reversed<T: Decide>(net: NurbsSurface<T>, back_u: bool, back_v: bool) -> NurbsSurface<T> {
    let net = if back_u { net.reversed_u() } else { net };
    if back_v { net.reversed_v() } else { net }
}

/// How far `a` and `b` part at equal parameters, each domain mapped onto
/// `[0, 1]`: [`farthest_pair`] and the knots' charge. `None` where the
/// degrees, multiplicities or weights differ.
fn part_on_one_basis<T: Decide>(a: &NurbsSurface<T>, b: &NurbsSurface<T>) -> Option<T> {
    let weights = a.held_weights().iter().zip(b.held_weights());
    if a.control_counts() != b.control_counts()
        || a.held_weights().len() != b.held_weights().len()
        || !weights.into_iter().all(|(&w, &x)| same(w, x))
    {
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
    let (lightest, heaviest) = ends(a.held_weights());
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
/// least the lesser of its two ends. The proof takes that lesser end; no
/// pair is known where the greater would fail.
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
/// surfaces part by a distance decided zero. Where several maps that turn
/// the normal one way fit, the reading is of the closest. Which map it was
/// is not returned, since nothing is restated by one: a face that moves
/// onto the other's record has its boundary described on it again.
///
/// # Errors
///
/// [`NetsUndecided`]: never that the two are apart.
pub fn one_surface<T: Decide>(
    a: &NurbsSurface<T>,
    b: &NurbsSurface<T>,
    band: Band,
) -> Result<OneSurface, NetsUndecided> {
    let read = [true, false].map(|charts_agree| {
        surfaces_part(a, b, charts_agree).map(|part| {
            geom_core::k_stats::decide_reported(OneNetRead::Surface, Margin::of(part), band)
        })
    });
    let zero = |r: &Option<Result<Decided, _>>| match r {
        Some(Ok(d)) if d.sign == Sign::Zero => Some(d.margin),
        _ => None,
    };
    let [agree, against] = &read;
    match (zero(agree), zero(against)) {
        (Some(margin), Some(_)) => Err(NetsUndecided::Folded(margin)),
        (Some(margin), None) => sided(margin, true, against.as_ref()),
        (None, Some(margin)) => sided(margin, false, agree.as_ref()),
        (None, None) => {
            let mut read = read.iter().flatten();
            Err(match read.clone().find_map(|r| r.as_ref().err()) {
                Some(open) => NetsUndecided::InBand(open.erased()),
                None => match read.next() {
                    Some(Ok(past)) => NetsUndecided::Past(*past),
                    _ => NetsUndecided::NoBasis,
                },
            })
        }
    }
}

/// One surface at `margin`, unless the maps that turn the normal the other
/// way left theirs open: then the patch may be folded.
fn sided(
    margin: MarginDiag,
    charts_agree: bool,
    other: Option<&Result<Decided, geom_core::Escalation<OneNetRead>>>,
) -> Result<OneSurface, NetsUndecided> {
    match other {
        Some(Err(_)) => Err(NetsUndecided::Folded(margin)),
        Some(Ok(_)) | None => Ok(OneSurface {
            margin,
            charts_agree,
        }),
    }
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

/// The most directions [`parted`] tries. It ends by itself in a few; this
/// bounds a cycle that rounding makes.
// work-bound: cap — the best floor by then stands, lower than more would leave it, and two nets can end `NetsUndecided`, which is no answer that they are one
const TURNS: usize = 32;

/// How often [`hull_clearance`] halves a span both ways. A quarter turn's
/// eighth stands off its chord by half a hundredth of its radius.
// work-bound: cap — the pieces' floors stand, lower than halved ones, and two nets can end `NetsUndecided`, which is no answer that they are one
const HALVINGS: usize = 3;

/// The share of a piece's size its clearance is good enough at.
///
/// This, [`LESS`] and [`ENOUGH`] are no short binary fractions. Nets are
/// halved, so their points stand at halves and eighths of one another by
/// construction, and a threshold there would be met exactly and read by its
/// rounding.
const GOOD: f64 = 0.13;

/// The share of a direction's length that one control point must stand
/// nearer along it than another by to be named before it.
const LESS: f64 = 0.03;

/// The share of its direction's length at which a bound is close enough.
/// Under one less [`LESS`], so that a direction which is not close enough
/// names a point that does not bear it already.
const ENOUGH: f64 = 0.9;

/// **The share a choice must gain by**, of the size it is read against.
/// Candidates here tie by construction: every point that bears a foot lies
/// equally far along it, a foot can fall on a triangle's own edge, and the
/// quarters of a flat piece stand as far off as the whole. Which is taken is
/// open, so the difference is not asked for its sign, which rounding would
/// give it, but whether it gains more than this share, which a tie does not.
/// Far above a double's rounding, and far below what a clearance is read to.
const GAIN: f64 = 1.0 / (1u64 << 44) as f64;

/// **How far `p` stands off `patch`, from below**: the least, over the
/// patch's spans, of how far `p` stands off the hull of the span's own
/// Bézier net ([`parted`]), the weights being positive. A span is halved
/// both ways, up to [`HALVINGS`] times, where its hull puts `p` nearer than
/// [`GOOD`] of the hull's size: so a wall that curls round `p` parts from it
/// piece by piece. Not positive where some piece's hull is not parted
/// from `p`.
///
/// # Panics
///
/// Where the patch's net does not match its knots, or it has no span: no
/// patch built has either.
pub fn hull_clearance<T: Decide>(patch: &NurbsSurface<T>, p: Point3<T>) -> T {
    let read = spans_from(patch, p).and_then(|spans| {
        spans
            .into_iter()
            .map(|span| span.clearance(HALVINGS))
            .reduce(T::min)
    });
    match read {
        Some(clearance) => clearance,
        None => unreachable!("a patch built has a net that matches its knots, and a span"),
    }
}

/// A Bézier piece of a patch seen from a point `p`: its homogeneous net
/// `(wᵢ·(p − Pᵢ), wᵢ)`, `rows` rows along `u`.
struct Piece<T: Decide> {
    from: Vec<Vec3<T>>,
    weights: Vec<T>,
    rows: usize,
}

/// Each span of `patch` as a [`Piece`]; `None` where its net and its knots
/// do not match, which no patch built does.
fn spans_from<T: Decide>(patch: &NurbsSurface<T>, p: Point3<T>) -> Option<Vec<Piece<T>>> {
    let (ku, kv) = (patch.knot_values_u(), patch.knot_values_v());
    let ((pu, tu), (pv, tv)) = ((ku.degree(), ku.values()), (kv.degree(), kv.values()));
    let across = patch.control_counts().1;
    let whole = |k: &Knots<T>| {
        let s = k.structure();
        (s.first_span()..=s.last_span())
            .filter(|&i| s.span_is_nonempty(i))
            .collect::<Vec<_>>()
    };
    let mut out = Vec::new();
    for &i in &whole(ku) {
        for &j in &whole(kv) {
            let mut piece = Piece {
                from: Vec::new(),
                weights: Vec::new(),
                rows: pu + 1,
            };
            for row in i - pu..=i {
                let at = row * across + j - pv..row * across + j + 1;
                let weights = patch.held_weights().get(at.clone())?;
                let from: Vec<_> = (patch.control().get(at)?.iter().zip(weights))
                    .map(|(&q, &w)| (p - q) * w)
                    .collect();
                let ends = (*tv.get(j)?, *tv.get(j + 1)?);
                piece.from.extend(span_row(&from, tv, j - pv, ends)?);
                piece
                    .weights
                    .extend(channel_row(weights, tv, j - pv, ends)?);
            }
            let ends = (*tu.get(i)?, *tu.get(i + 1)?);
            piece.from = along_u(&piece.from, pv + 1, |c| span_row(c, tu, i - pu, ends))?;
            piece.weights = along_u(&piece.weights, pv + 1, |c| channel_row(c, tu, i - pu, ends))?;
            out.push(piece);
        }
    }
    Some(out)
}

/// `of` on each column of a row-major net `across` wide.
fn along_u<V: Copy>(
    net: &[V],
    across: usize,
    of: impl Fn(&[V]) -> Option<Vec<V>>,
) -> Option<Vec<V>> {
    let columns: Vec<Vec<V>> = (0..across)
        .map(|c| {
            of(&net
                .iter()
                .skip(c)
                .step_by(across)
                .copied()
                .collect::<Vec<_>>())
        })
        .collect::<Option<_>>()?;
    let rows = columns.first()?.len();
    (0..rows)
        .flat_map(|r| columns.iter().map(move |c| c.get(r).copied()))
        .collect()
}

/// A Bézier row's two halves, by de Casteljau.
fn halves<T: Decide, V: Copy + Add<Output = V> + Mul<T, Output = V>>(row: &[V]) -> [Vec<V>; 2] {
    let half = T::from_f64(0.5);
    let mut row = row.to_vec();
    let (mut left, mut right) = (Vec::new(), Vec::new());
    while let (Some(&first), Some(&last)) = (row.first(), row.last()) {
        left.push(first);
        right.push(last);
        row = row.windows(2).map(|w| (w[0] + w[1]) * half).collect();
    }
    right.reverse();
    [left, right]
}

impl<T: Decide> Piece<T> {
    /// How far zero stands off the piece, from below.
    fn clearance(&self, halvings: usize) -> T {
        let points: Vec<_> = (self.from.iter().zip(&self.weights))
            .map(|(&v, &w)| v * (T::one() / w))
            .collect();
        let whole = parted(&points);
        let zero = Point3::new(T::zero(), T::zero(), T::zero());
        let size = diagonal(&points.iter().map(|&v| zero + v).collect::<Vec<_>>());
        if halvings == 0 || !positive(size * T::from_f64(GOOD) - whole) {
            return whole;
        }
        let mut least: Option<T> = None;
        for quarter in self.quarters() {
            let read = quarter.clearance(halvings - 1);
            let so_far = least.map_or(read, |m| m.min(read));
            // No better than the whole's: the rest can only lower it.
            if !positive(so_far - whole - size * T::from_f64(GAIN)) {
                return whole;
            }
            least = Some(so_far);
        }
        least.unwrap_or(whole)
    }

    /// The piece halved both ways.
    fn quarters(&self) -> Vec<Self> {
        let across = self.from.len() / self.rows;
        let split_v = |side: usize| Self {
            from: rows_half::<T, _>(&self.from, across, side),
            weights: rows_half::<T, _>(&self.weights, across, side),
            rows: self.rows,
        };
        let split_u = |of: &Self, side: usize| {
            let half = |c: &[Vec3<T>]| Some(take(halves::<T, _>(c), side));
            let half_w = |c: &[T]| Some(take(halves::<T, _>(c), side));
            Some(Self {
                from: along_u(&of.from, across, half)?,
                weights: along_u(&of.weights, across, half_w)?,
                rows: of.rows,
            })
        };
        [0, 1]
            .into_iter()
            .flat_map(|v| {
                let strip = split_v(v);
                [split_u(&strip, 0), split_u(&strip, 1)]
            })
            .flatten()
            .collect()
    }
}

/// One of the two.
fn take<V>([left, right]: [V; 2], side: usize) -> V {
    if side == 0 { left } else { right }
}

/// Half `side` of every row of a net `across` wide.
fn rows_half<T: Decide, V: Copy + Add<Output = V> + Mul<T, Output = V>>(
    net: &[V],
    across: usize,
    side: usize,
) -> Vec<V> {
    net.chunks(across)
        .flat_map(|row| take(halves::<T, _>(row), side))
        .collect()
}

/// **How far zero stands off the hull of `from`, from below**: a unit `d`
/// with `d·v ≥ m` at every point `v` puts the whole hull at least `m` from
/// zero. The largest such `m` over the directions tried, or not positive
/// where none parts them.
///
/// Every direction gives a true bound, so which are tried decides only how
/// often a point off the patch is read as such. They are found at the
/// caller's own scalar, where `geom_core::linalg::min_norm` finds them at
/// `f64` and [`Decide`] gives no value to hand it. Each is the nearest point to
/// zero of a few points' hull ([`nearest`]), to which the point that bounded
/// the last direction is added (Gilbert, Johnson and Keerthi). At most three
/// bear the hull's nearest point, so the directions close on it in a few
/// turns, however near zero stands, down to where rounding turns the
/// direction: a foot `h` long is known to some 1e-16 of the points' `reach`,
/// which moves the bound by 1e-16·`reach²`/`h`, all of `h` at 1e-8 of the
/// reach. So a point nearer than some 1e-7 of it can read as not parted. They
/// end where the bound is [`ENOUGH`] of that distance, past which it can gain
/// no more than the rest.
fn parted<T: Decide>(from: &[Vec3<T>]) -> T {
    let mut best = -T::one();
    let Some(&start) = from.first() else {
        return best;
    };
    let (mut x, mut held) = (start, vec![start]);
    let reach = from.iter().map(|v| v.norm()).fold(T::zero(), T::max);
    let speck = reach * T::from_f64(GAIN);
    for _ in 0..TURNS {
        let length = x.norm();
        if !positive(length - speck) {
            break;
        }
        let share = length.powi(2) * T::from_f64(LESS);
        // The bound is the least over every control point, whichever the
        // choice names: only the next direction reads that. The choice is
        // within [`LESS`] of the least, so where the bound is under [`ENOUGH`]
        // of the length it is none of the points that bear `x`, which all stand the
        // whole length off.
        let (mut least, mut at) = (x.dot(start), start);
        let mut named = least;
        for &v in from {
            let along = x.dot(v);
            least = least.min(along);
            if positive(named - along - share) {
                (named, at) = (along, v);
            }
        }
        let bound = least / length;
        best = best.max(bound);
        if positive(bound - length * T::from_f64(ENOUGH)) {
            break;
        }
        held.push(at);
        (x, held) = nearest(&held, speck);
    }
    best
}

/// Which side of zero `x` reads, for a clearance's next direction or piece.
fn positive<T: Decide>(x: T) -> bool {
    steer(OneNetRead::Support, Margin::of(x), "F64") == Pick::Positive
}

/// **The point nearest zero of the hull of up to four points**, with the
/// points that bear it: the least over each point, each edge and each
/// triangle whose own nearest point lies in it. Zero inside four points'
/// hull is read on its triangles, so what comes back then parts nothing.
///
/// A foot on an end or an edge, to within [`GAIN`] of the edge or the
/// triangle, counts as in it. Of two as near, to within that share and
/// `speck`, the one that more points bear is taken: a triangle's foot lies
/// along its normal, and keeps its direction where zero is nearly on it,
/// while an edge's is a difference of two long steps, and does not.
fn nearest<T: Decide>(points: &[Vec3<T>], speck: T) -> (Vec3<T>, Vec<Vec3<T>>) {
    let n = points.len();
    let gain = T::from_f64(GAIN);
    let mut found: Vec<(Vec3<T>, Vec<Vec3<T>>)> = points.iter().map(|&a| (a, vec![a])).collect();
    let mut on_triangles = Vec::new();
    // Indexing justified: every index below is less than `n`.
    for i in 0..n {
        for j in i + 1..n {
            let (a, b) = (points[i], points[j]);
            let e = b - a;
            let run = e.dot(e);
            let t = -a.dot(e);
            let rim = run * gain;
            if positive(t + rim) && positive(run - t + rim) {
                found.push((a + e * (t / run), vec![a, b]));
            }
            for &c in &points[j + 1..] {
                let f = c - a;
                let normal = e.cross(f);
                let area = normal.dot(normal);
                if !positive(area) {
                    continue;
                }
                let foot = normal * (a.dot(normal) / area);
                let (of_b, of_c) = (
                    (foot - a).cross(f).dot(normal),
                    e.cross(foot - a).dot(normal),
                );
                let rim = area * gain;
                let of_a = area - of_b - of_c;
                if [of_a, of_b, of_c].into_iter().all(|of| positive(of + rim)) {
                    on_triangles.push((foot, vec![a, b, c]));
                }
            }
        }
    }
    let mut found = found.into_iter().chain(on_triangles);
    let zero = Vec3::new(T::zero(), T::zero(), T::zero());
    let first = found.next().unwrap_or((zero, Vec::new()));
    found.fold(first, |m, next| {
        let (had, now) = (m.0.norm_squared(), next.0.norm_squared());
        if positive(had - now + had * gain + speck.powi(2)) {
            next
        } else {
            m
        }
    })
}

#[cfg(test)]
#[path = "one_net_rows.rs"]
mod rows;
