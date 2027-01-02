//! **The high-order rule of the rational patch** ([`Rule`]): each knot-span
//! cell read by one tensor Newton–Cotes rule, or by a few where the cell
//! is wide, its remainder bounded over a complex ellipse.
//!
//! # The integrands
//!
//! A piece of a cell is one polynomial patch `(A, w)` over `[−1, 1]²`,
//! read about a frame `c`, so that `S = c + A/w`. Write
//!
//! ```text
//! M = w·(A_u×A_v) − w_v·(A_u×A) − w_u·(A×A_v),   S_u×S_v = M/w³
//! N = A·(A_u×A_v) + c·M,                         S·(S_u×S_v) = N/w³
//! ```
//!
//! Both are polynomials of degree at most `3p − 1` by `3q − 1`. The flux is
//! `∬ N/w³` and the area `∬ |M|/w³`.
//!
//! **The area without its root.** For any positive `σ`,
//!
//! ```text
//! |M| = (|M|²/σ + σ)/2 − (|M| − σ)²/(2σ)
//! ```
//!
//! With `σ` a polynomial near `|M|`, the first term over `w³` is as smooth
//! as the flux, and the second is a defect in `[0, D]`, of second order in
//! how near `σ` is. Any positive `σ` is sound, so nothing is asked of the
//! normal, which may vanish (a pole).
//!
//! # The rule and its remainder
//!
//! `Q` is the closed Newton–Cotes rule of `m` intervals, `m` even: exact to
//! degree `d = m + 1`, its weights `ω` summing to one as a mean's do, and
//! `λ = Σ|ω|`. Let `f` be analytic in the ellipse `E_ρ` with foci `±1` whose
//! semi-axes sum to `ρ > 1`, and `|f| ≤ F` there. Its Chebyshev coefficients
//! are at most `2F·ρ^{−k}`, so the truncation at degree `d` is a polynomial
//! within `2F·ρ^{−d}/(ρ − 1)` of `f` on all of `[−1, 1]`. The mean `I` and
//! `Q` agree on that polynomial, and neither stretches a sup norm by more
//! than `1` and `λ`. So
//!
//! ```text
//! |I f − Q f| ≤ (1 + λ)·2F·ρ^{−d}/(ρ − 1)
//! ```
//!
//! for every `ρ` that qualifies, and the least over a ladder of them is
//! taken. Along two axes `I_u I_v − Q_u Q_v = (I_u − Q_u)I_v + Q_u(I_v − Q_v)`,
//! so the remainder is `R_u + λ_u·R_v`, `R_u` bounded with `u` complex over
//! every real `v`, and `R_v` the other way round. It is a statement about
//! the whole piece, and the pieces tile the cell.
//!
//! **The bounds over the ellipse** come from Chebyshev coefficients. On
//! `E_ρ`, `|T_k| ≤ τ_k = (ρ^k + ρ^{−k})/2`, and on `[−1, 1]` `|T_l| ≤ 1`, so
//! a polynomial `Σ c_kl T_k T_l` is at most `Σ |c_kl| τ_k`, and is at least
//! `c_00 − Σ' |c_kl| τ_k` in modulus. The first bounds `N` and `|M|` (a sum
//! of vectors' norms bounds `|M·M|` too), and the second bounds `w` and `σ`
//! below. Where it is not positive, no `ρ` of the ladder qualifies there,
//! and the piece is cut.
//!
//! **The coefficients are read off the nodes.** `m ≥ 3p − 1`, so `N` and
//! `M` are the interpolants of their own values at the nodes, and their
//! coefficients are a fixed rational matrix times those values.

use std::collections::VecDeque;

use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo, cross, dot};

use super::net::{PatchNet, RVec3, lagrange_numerator, newton_cotes_weights, norm};
use crate::props::bracket::pt;

/// The ellipses tried: the sum of the semi-axes of each.
const ELLIPSES: [f64; 15] = [
    1.25, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 12.0, 16.0, 32.0, 64.0, 256.0, 1024.0,
];

/// The Chebyshev terms of `σ` along each axis.
// work-bound: unspendable — every term is summed, and what they leave of `|M|` is bounded beside them
const SIGMA: usize = 5;

/// The share of a piece's mean `|f|` that its flux's remainder is cut to
/// at round 0: a few times the readings of a looser one, and the grid
/// rules' sixth round or so for a quarter turn.
const FLUX_SHARE: f64 = 1.0 / 1_048_576.0;

/// Weight of one reading at 81 nodes, the bounds beside them included, in
/// the walk's unit (ten to a cell of the grid's composite arm), by its time
/// in a release build. A reading at more nodes weighs in proportion.
// work-bound: unspendable — no loop: what a reading is charged
const W_READING: usize = 215;

/// **The readings of a cell of degrees `p × q` that cost what the grid rules
/// do**, for its flux at round 0 and for its area: past them the rule
/// declines it. So a cell that the rule serves costs little more than the
/// grid's at most, and one that it declines at most about twice that, and mostly half as
/// much again ([`Pieces::tile`]).
///
/// Fitted to both rules' times in a release build, at every degree from 1
/// to 4. The grid's flux is mostly its sixteen hull blocks, whose statements
/// grow as `p·q`: 7 readings' time at 1 × 1, 26 at 2 × 2 and 58 at 3 × 3,
/// and fewer where a reading has more nodes. Its area is mostly 1,024
/// midpoints, each read along `v`: about 32 readings' time at `q = 1`, 52 at
/// `q = 2`, and 60 to 80 past that. (The walk's work prices the grid's cells
/// and not its hulls, so it is no measure of this.)
///
/// The flux's stands a fifth over that price: a quarter turn of a quarter
/// turn, which a torus and a sphere are made of, takes 31 readings at 2 × 2,
/// and no round of the grid that comes near them costs as little as round 0.
fn budget((p, q): (usize, usize), nodes: usize) -> (usize, usize) {
    (630 * p * q / nodes, (15 + 18 * q).min(68))
}

/// One axis of the rule for a patch of one degree.
struct Axis {
    /// The rule's intervals, `m`.
    m: usize,
    /// The patch's degree, `p`.
    degree: usize,
    /// The weights of the mean over the axis.
    weights: Vec<Interval>,
    /// `λ`, the weights' absolute sum.
    lambda: Interval,
    /// The Bernstein basis at node `j` (row), and its derivative on `[0, 1]`.
    basis: Vec<Interval>,
    slope: Vec<Interval>,
    /// Row `k`: the weights of the node values in the coefficient of `T_k`.
    chebyshev: Vec<Interval>,
    /// Row `j`: `T_k` at node `j`, for the terms that `σ` has.
    at_nodes: Vec<Vec<Interval>>,
    /// `τ_k` at each ellipse, and the remainder's factor
    /// `(1 + λ)·2ρ^{−d}/(ρ − 1)` there.
    ellipses: Vec<(Vec<Interval>, Interval)>,
}

/// `n/d` enclosed, `|n|, |d| < 2¹⁰³`.
fn ratio(n: i128, d: i128) -> Interval {
    // work-bound: unspendable — no loop: where an integer's bits are split
    const HALF: i128 = 1 << 50;
    #[allow(clippy::cast_precision_loss)]
    let whole = |x: i128| pt((x / HALF) as f64) * pt(HALF as f64) + pt((x % HALF) as f64);
    whole(n) / whole(d)
}

/// A bound held as the point of it, or refused where there is none.
fn bound(x: f64) -> Interval {
    if x.is_finite() {
        pt(x)
    } else {
        Interval::refused()
    }
}

/// The binomial coefficient, in the integers that the matrices below are
/// exact in.
fn choose(n: usize, k: usize) -> i128 {
    (0..k).fold(1, |c, i| c * (n - i) as i128 / (i + 1) as i128)
}

impl Axis {
    /// The axis of a patch of degree `degree`, `None` past the degrees
    /// whose `N` the Newton–Cotes window interpolates.
    fn of(degree: usize) -> Option<Self> {
        let m = match degree {
            1..=3 => 8,
            4 => 12,
            _ => return None,
        };
        let weights = newton_cotes_weights(m)?;
        let lambda = weights
            .iter()
            .fold(Interval::zero(), |sum, w| sum + pt(w.mag()));
        let bernstein = |p: usize| -> Vec<Interval> {
            let den = (m as i128).pow(p as u32);
            (0..=m)
                .flat_map(|j| {
                    (0..=p).map(move |i| {
                        let num = choose(p, i)
                            * (j as i128).pow(i as u32)
                            * ((m - j) as i128).pow((p - i) as u32);
                        ratio(num, den)
                    })
                })
                .collect()
        };
        let below = bernstein(degree - 1);
        #[allow(clippy::cast_precision_loss)]
        let p = pt(degree as f64);
        let slope = (0..=m)
            .flat_map(|j| {
                let row = &below[j * degree..(j + 1) * degree];
                (0..=degree).map(move |i| {
                    let lower = if i > 0 { row[i - 1] } else { Interval::zero() };
                    let upper = if i < degree { row[i] } else { Interval::zero() };
                    p * (lower - upper)
                })
            })
            .collect();
        let terms = 3 * degree;
        let ellipses = ELLIPSES
            .iter()
            .map(|&rho| {
                let rho = pt(rho);
                let tau = (0..terms.max(SIGMA))
                    .map(|k| {
                        let r = rho.powi(k as i32);
                        (r + pt(1.0) / r) * pt(0.5)
                    })
                    .collect();
                let factor =
                    (pt(1.0) + lambda) * pt(2.0) / (rho.powi(m as i32 + 1) * (rho - pt(1.0)));
                (tau, factor)
            })
            .collect();
        Some(Self {
            m,
            degree,
            weights,
            lambda,
            basis: bernstein(degree),
            slope,
            chebyshev: chebyshev_rows(m, terms.max(SIGMA)),
            at_nodes: (0..=m).map(|j| chebyshev_values(m, j)).collect(),
            ellipses,
        })
    }

    fn nodes(&self) -> usize {
        self.m + 1
    }

    /// The Chebyshev terms of `N` and `M` along the axis.
    fn terms(&self) -> usize {
        3 * self.degree
    }
}

/// Rows `0..terms` of the matrix from a polynomial's values at the nodes
/// `x_j = 2j/m − 1` to its Chebyshev coefficients, `m` even: the
/// coefficients of the Lagrange polynomials, exact in integers up to one
/// division each.
fn chebyshev_rows(m: usize, terms: usize) -> Vec<Interval> {
    let mut out = vec![Interval::zero(); terms * (m + 1)];
    for j in 0..=m {
        // In powers of `t = (m/2)(x + 1)`.
        let Some((in_t, den)) = lagrange_numerator(m, j) else {
            unreachable!("a rule's order is in the window whose integers fit")
        };
        let den = den << m;
        // `2^m` times the coefficients, through the powers of `x`.
        let mut coefficients = vec![0_i128; m + 1];
        for power in 0..=m {
            let of_x: i128 = (power..=m)
                .map(|i| in_t[i] * (m as i128 / 2).pow(i as u32) * choose(i, power))
                .sum();
            for i in 0..=power / 2 {
                let k = power - 2 * i;
                let scale = 1_i128 << (m - power + usize::from(k > 0));
                coefficients[k] += of_x * choose(power, i) * scale;
            }
        }
        for k in 0..terms {
            out[k * (m + 1) + j] = ratio(coefficients[k], den);
        }
    }
    out
}

/// `T_0 … T_{SIGMA−1}` at the node `x_j = 2j/m − 1`.
fn chebyshev_values(m: usize, j: usize) -> Vec<Interval> {
    let x = ratio(2 * j as i128 - m as i128, m as i128);
    let mut t = vec![pt(1.0), x];
    while t.len() < SIGMA {
        t.push(pt(2.0) * x * t[t.len() - 1] - t[t.len() - 2]);
    }
    t
}

/// One polynomial piece of a cell: its Bernstein coefficients
/// `(w·(P − c), w)`, `u`-major.
#[derive(Clone)]
struct Piece {
    rows: Vec<[Interval; 4]>,
}

/// An integrand's sup over an ellipse, `None` where it is not bounded
/// there: of the axis that is complex, the ellipse's `τ_k`, and `w`'s least
/// modulus on it.
type Sup<'a> = dyn Fn(usize, &[Interval], Interval) -> Option<Interval> + 'a;

/// **A piece read at the nodes**: the polynomials that both integrands are
/// made of, `u`-major. The work of a reading is mostly this, and the flux
/// and the area of a piece share it.
struct Nodes {
    n: Vec<Interval>,
    m: Vec<RVec3>,
    cubed: Vec<Interval>,
    /// `w`'s constant term, and the marginal of the rest, about each axis.
    about_w: [(Interval, Vec<Interval>); 2],
}

/// The flux of a [`Piece`] by the rule, over the piece as the unit square.
struct FluxReading {
    flux: Interval,
    /// Its remainder along `u` and along `v`.
    rest: [Interval; 2],
    /// The mean of `|f|` over the nodes, a size and no bound.
    size: f64,
}

/// The area of a [`Piece`] by the rule, over the piece as the unit square.
struct AreaReading {
    /// The mean of the first term, whose integral is over the area by the
    /// defect at most.
    first: Interval,
    /// Its remainder along `u` and along `v`.
    rest: [Interval; 2],
    /// `D`, the area's defect.
    defect: f64,
    /// How far `M` departs from constant along each axis.
    turn: [f64; 2],
}

impl AreaReading {
    /// **The area held**: the first term's mean, within its remainder of the
    /// term's integral, which stands over the area by the defect at most.
    fn held(&self) -> Interval {
        let rest = self.rest[0] + self.rest[1];
        self.first
            + Interval::from_bounds(-certified_hi(rest + bound(self.defect)), certified_hi(rest))
    }
}

/// The axis (`0` for `u`) of the greater remainder, `v` where neither has a
/// bound: a side with none is the one to cut.
fn greater(rest: [Interval; 2]) -> usize {
    let [u, v] = rest.map(certified_hi);
    usize::from(v.is_nan() || v >= u)
}

/// **The rule for one patch**: its two axes.
pub(super) struct Rule {
    u: Axis,
    v: Axis,
    /// The readings after which a cell's flux, and its area, is declined.
    budget: (usize, usize),
}

/// **A knot-span cell read at round 0** ([`Rule::cell`]).
pub(super) struct Cell {
    /// What its pieces are read about.
    frame: RVec3,
    /// Its flux, `None` where the rule declines it or was not asked.
    pub(super) flux: Option<Flux>,
    /// The readings that its flux took, served or declined.
    pub(super) flux_reads: usize,
    /// Its area, `None` where the rule declines it or was not asked.
    pub(super) area: Option<Interval>,
    /// The readings that its area took past those of its flux, served or
    /// declined.
    pub(super) area_reads: usize,
}

impl Cell {
    /// The reading of a cell that the rule answers nothing of.
    pub(super) fn declined() -> Self {
        Self {
            frame: [Interval::zero(); 3],
            flux: None,
            flux_reads: 0,
            area: None,
            area_reads: 0,
        }
    }
}

/// Which of a cell's two quantities a reading asks ([`Rule::cell`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Asked {
    pub(super) flux: bool,
    pub(super) area: bool,
}

/// A cell's flux at round 0: the pieces it was read on, which its later
/// rounds halve ([`Rule::flux_at`]).
pub(super) struct Flux {
    pieces: Vec<(Piece, [f64; 2])>,
    sum: Interval,
    rest: Interval,
    reads: usize,
}

impl Flux {
    /// The readings that the flux takes at `round`.
    pub(super) fn reads_at(&self, round: usize) -> usize {
        let halved = u32::try_from(round)
            .ok()
            .and_then(|r| 2_usize.checked_pow(r))
            .map_or(usize::MAX, |k| self.pieces.len().saturating_mul(k));
        self.reads
            .saturating_add(if round > 0 { halved } else { 0 })
    }
}

/// **A cell's pieces, halved as its quantities ask**: a tree whose root is
/// the cell, each piece read at the nodes once and cut across an axis once,
/// whichever of the flux and the area asks it.
struct Pieces<'r> {
    rule: &'r Rule,
    frame: RVec3,
    held: Vec<HeldPiece>,
}

struct HeldPiece {
    piece: Piece,
    nodes: Option<Nodes>,
    halves: [Option<[usize; 2]>; 2],
}

impl HeldPiece {
    fn of(piece: Piece) -> Self {
        Self {
            piece,
            nodes: None,
            halves: [None, None],
        }
    }
}

impl<'r> Pieces<'r> {
    fn nodes(&mut self, at: usize) -> &Nodes {
        let Self { rule, frame, held } = self;
        let HeldPiece { piece, nodes, .. } = &mut held[at];
        nodes.get_or_insert_with(|| rule.nodes(frame, piece))
    }

    /// The readings taken so far, by whichever quantity.
    fn reads(&self) -> usize {
        self.held.iter().filter(|p| p.nodes.is_some()).count()
    }

    fn halves(&mut self, at: usize, axis: usize) -> [usize; 2] {
        if let Some(halves) = self.held[at].halves[axis] {
            return halves;
        }
        let first = self.held.len();
        let cut = self.rule.halves(&self.held[at].piece, axis);
        self.held.extend(cut.map(HeldPiece::of));
        *self.held[at].halves[axis].insert([first, first + 1])
    }

    /// **The cell tiled by the pieces that `keep` takes**, with what it
    /// makes of each, and the readings taken: a piece that it does not take
    /// is cut across the axis it names. `None` for the tiling where it would
    /// pass `budget` readings. `keep` is handed the piece's share of the cell.
    ///
    /// The pieces are taken a level of the tree at a time, and each one still
    /// to be read counts as its one reading at least. So a cell none of whose
    /// pieces serves is given up at about half the budget.
    fn tile<R>(
        &mut self,
        budget: usize,
        mut keep: impl FnMut(&Rule, &Nodes, f64) -> Result<R, usize>,
    ) -> (Option<Vec<(usize, R)>>, usize) {
        let (rule, mut kept, mut reads) = (self.rule, Vec::new(), 0);
        let mut left = VecDeque::from([(0, 1.0)]);
        while let Some((at, share)) = left.pop_front() {
            reads += 1;
            match keep(rule, self.nodes(at), share) {
                Ok(read) => kept.push((at, read)),
                Err(axis) => {
                    left.extend(self.halves(at, axis).map(|half| (half, 0.5 * share)));
                    if reads + left.len() > budget {
                        return (None, reads);
                    }
                }
            }
        }
        (Some(kept), reads)
    }
}

/// `Σ a_kl τ_k` along `axis` (`0` for `u`): the marginal of the magnitudes
/// against one ellipse's `τ`.
fn above(marginal: &[Interval], tau: &[Interval]) -> Interval {
    marginal
        .iter()
        .zip(tau)
        .fold(Interval::zero(), |sum, (a, t)| sum + *a * *t)
}

/// A tensor of Chebyshev coefficients, `nu × nv`, `u`-major.
#[derive(Clone)]
struct Tensor<C> {
    nu: usize,
    nv: usize,
    c: Vec<C>,
}

impl<C: Copy> Tensor<C> {
    fn at(&self, k: usize, l: usize) -> C {
        self.c[k * self.nv + l]
    }

    /// The sums of `size` of the coefficients over the other axis.
    fn marginal(&self, axis: usize, size: impl Fn(C) -> Interval) -> Vec<Interval> {
        let (n, across) = if axis == 0 {
            (self.nu, self.nv)
        } else {
            (self.nv, self.nu)
        };
        (0..n)
            .map(|k| {
                (0..across).fold(Interval::zero(), |sum, l| {
                    sum + size(if axis == 0 {
                        self.at(k, l)
                    } else {
                        self.at(l, k)
                    })
                })
            })
            .collect()
    }
}

impl Tensor<Interval> {
    /// The marginal of the magnitudes, the constant term left out of its
    /// first entry and answered beside it.
    fn about_constant(&self, axis: usize) -> (Interval, Vec<Interval>) {
        let mut rest = self.clone();
        rest.c[0] = Interval::zero();
        (self.c[0], rest.marginal(axis, |c| pt(c.mag())))
    }
}

/// Twice the product of two Chebyshev series, `2 T_i T_j = T_{i+j} + T_{|i−j|}`
/// along each axis, times `mul` of their coefficients, added into `out`.
fn add_square<C: Copy>(
    out: &mut Tensor<Interval>,
    c: &Tensor<C>,
    (nu, nv): (usize, usize),
    sign: f64,
    mul: impl Fn(C, C) -> Interval,
) {
    for a in 0..nu * nv {
        for b in a..nu * nv {
            let ((i, j), (k, l)) = ((a / nv, a % nv), (b / nv, b % nv));
            let twice = if a == b { 1.0 } else { 2.0 };
            let quarter = mul(c.at(i, j), c.at(k, l)) * pt(sign * twice * 0.25);
            for u in [i + k, i.abs_diff(k)] {
                for v in [j + l, j.abs_diff(l)] {
                    let at = u * out.nv + v;
                    out.c[at] = out.c[at] + quarter;
                }
            }
        }
    }
}

/// `|v|` rounded up, as a point.
fn size(v: RVec3) -> Interval {
    pt(certified_hi(norm(v)))
}

/// **A width that the grid rule's area is at least as wide as**, over the
/// piece, from the normals `n` and their lengths `g` at the nodes.
///
/// The grid rule reads `g = |n|` at the middle of each of 32 × 32 cells a
/// knot span, padded by `(h/2)(G_u + G_v)` with `G` a bound on `|∂n|` over
/// a quarter of the span, and met with the hull of `g` there. `|∂n|` is
/// somewhere at least the variation along a line of nodes over that line's
/// length, and the hull at least as wide as `g`'s range on the nodes. A
/// padded middle that the hull clips on one side keeps the other. So a
/// cell is as wide as the lesser of the pad and that range.
///
/// The nodes are of the whole span: a smaller piece is held to its share of
/// the span's width.
fn grid_width(n: &[RVec3], g: &[Interval], (mu, mv): (usize, usize)) -> f64 {
    let nv = mv + 1;
    let (su, sv) = (mu / 4, mv / 4);
    let step = |a: usize, b: usize| {
        let (a, b) = (n[a], n[b]);
        norm([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
    };
    let most = |x: Vec<Interval>| x.into_iter().map(certified_lo).fold(0.0, f64::max);
    let mut sum = pt(0.0);
    for bu in 0..4 {
        for bv in 0..4 {
            let (us, vs) = (bu * su..=(bu + 1) * su, bv * sv..=(bv + 1) * sv);
            let along_u = most(
                vs.clone()
                    .map(|j| {
                        (bu * su..(bu + 1) * su).fold(Interval::zero(), |t, i| {
                            t + step(i * nv + j, (i + 1) * nv + j)
                        })
                    })
                    .collect(),
            );
            let along_v = most(
                us.clone()
                    .map(|i| {
                        (bv * sv..(bv + 1) * sv).fold(Interval::zero(), |t, j| {
                            t + step(i * nv + j, i * nv + j + 1)
                        })
                    })
                    .collect(),
            );
            let nodes = || us.clone().flat_map(|i| vs.clone().map(move |j| i * nv + j));
            let top = nodes().map(|k| certified_lo(g[k])).fold(0.0, f64::max);
            let low = nodes()
                .map(|k| certified_hi(g[k]))
                .fold(f64::INFINITY, f64::min);
            // A quarter span's slope is four times its variation, and half a
            // cell is a sixty-fourth of the span.
            let pad = (pt(along_u) + pt(along_v)) * pt(4.0 / 64.0);
            sum = sum + pt(certified_lo(pad).min((top - low).max(0.0)));
        }
    }
    certified_lo(sum * pt(1.0 / 16.0))
}

/// An upper bound on `||M|² − σ²|` over the piece: the absolute sum of
/// the difference's coefficients. The products are taken of `M`'s
/// leading block, and what is outside it, of size `r` beside the
/// block's `s`, adds at most `2sr + r²`.
fn square_gap(m: &Tensor<RVec3>, sigma: &Tensor<Interval>) -> f64 {
    const TAIL: f64 = 1.0 / 1024.0;
    let sizes = Tensor {
        nu: m.nu,
        nv: m.nv,
        c: m.c
            .iter()
            .map(|c| certified_hi(norm(*c)))
            .collect::<Vec<f64>>(),
    };
    let all: f64 = sizes.c.iter().sum();
    let lead = |axis: usize, n: usize| {
        (1..=n)
            .find(|&kept| {
                let outside: f64 = (0..m.c.len())
                    .filter(|k| if axis == 0 { k / m.nv } else { k % m.nv } >= kept)
                    .map(|k| sizes.c[k])
                    .sum();
                outside <= TAIL * all
            })
            .unwrap_or(n)
    };
    let (nu, nv) = (lead(0, m.nu), lead(1, m.nv));
    let block = Tensor {
        nu,
        nv,
        c: (0..nu * nv).map(|k| m.at(k / nv, k % nv)).collect(),
    };
    let sum = |inside: bool| {
        (0..m.c.len())
            .filter(|k| (k / m.nv < nu && k % m.nv < nv) == inside)
            .fold(Interval::zero(), |s, k| s + pt(sizes.c[k]))
    };
    let (s, r) = (sum(true), sum(false));
    let extent = (2 * nu.max(sigma.nu) - 1, 2 * nv.max(sigma.nv) - 1);
    let mut gap = Tensor {
        nu: extent.0,
        nv: extent.1,
        c: vec![Interval::zero(); extent.0 * extent.1],
    };
    add_square(&mut gap, &block, (nu, nv), 1.0, |a, b| dot(&a, &b));
    add_square(&mut gap, sigma, (sigma.nu, sigma.nv), -1.0, |a, b| a * b);
    certified_hi(
        gap.c
            .iter()
            .fold(Interval::zero(), |sum, c| sum + pt(c.mag()))
            + pt(2.0) * s * r
            + r.sqr(),
    )
}

impl Rule {
    /// The rule for `net`, `None` where a degree is past its window.
    pub(super) fn of(net: &PatchNet<'_>) -> Option<Self> {
        let (u, v) = (
            Axis::of(net.knots_u().degree())?,
            Axis::of(net.knots_v().degree())?,
        );
        let budget = budget((u.degree, v.degree), u.nodes() * v.nodes());
        Some(Self { u, v, budget })
    }

    /// The part of `net` over the knot-span cell `su × sv`, and the frame it
    /// is read about. `None` where a restriction does not certify.
    fn piece(net: &PatchNet<'_>, su: (f64, f64), sv: (f64, f64)) -> Option<(RVec3, Piece)> {
        let (ku, kv) = (net.knots_u().span_at(su.0)?, net.knots_v().span_at(sv.0)?);
        let frame = net
            .at(*ku.window().start(), *kv.window().start())
            .0
            .map(|x| pt(certified_lo(x)));
        let ends = |(a, b): (f64, f64)| (pt(a), pt(b));
        let (nu, nv) = (ku.degree() + 1, kv.degree() + 1);
        let mut rows = vec![[Interval::zero(); 4]; nu * nv];
        for k in 0..4 {
            let mut along_v = Vec::with_capacity(nu * nv);
            for i in ku.window() {
                let row: Vec<Interval> = kv
                    .window()
                    .map(|j| {
                        let (p, w) = net.at(i, j);
                        if k < 3 { w * (p[k] - frame[k]) } else { w }
                    })
                    .collect();
                along_v.extend(kv.with_window(&row)?.restrict(ends(sv)).ok()?);
            }
            for j in 0..nv {
                let column: Vec<Interval> = (0..nu).map(|i| along_v[i * nv + j]).collect();
                let column = ku.with_window(&column)?.restrict(ends(su)).ok()?;
                for (i, x) in column.into_iter().enumerate() {
                    rows[i * nv + j][k] = x;
                }
            }
        }
        Some((frame, Piece { rows }))
    }

    /// `piece` cut in two at the middle of `axis`, by de Casteljau.
    fn halves(&self, piece: &Piece, axis: usize) -> [Piece; 2] {
        let nv = self.v.degree + 1;
        let (degree, lines) = if axis == 0 {
            (self.u.degree, nv)
        } else {
            (self.v.degree, self.u.degree + 1)
        };
        let at = |line: usize, i: usize| {
            if axis == 0 {
                i * nv + line
            } else {
                line * nv + i
            }
        };
        let (mut low, mut high) = (piece.clone(), piece.clone());
        let half = pt(0.5);
        for line in 0..lines {
            let mut d: Vec<[Interval; 4]> = (0..=degree).map(|i| piece.rows[at(line, i)]).collect();
            for r in 0..=degree {
                low.rows[at(line, r)] = d[0];
                high.rows[at(line, degree - r)] = d[degree - r];
                for i in 0..degree - r {
                    d[i] = core::array::from_fn(|k| (d[i][k] + d[i + 1][k]) * half);
                }
            }
        }
        [low, high]
    }

    /// The coefficients of the polynomial whose values at the nodes are
    /// `values`, to `terms` along each axis.
    fn coefficients(&self, values: &[Interval], terms: (usize, usize)) -> Vec<Interval> {
        let (mu, mv) = (self.u.nodes(), self.v.nodes());
        let mut across = vec![Interval::zero(); mu * terms.1];
        for i in 0..mu {
            for l in 0..terms.1 {
                across[i * terms.1 + l] = (0..mv).fold(Interval::zero(), |s, j| {
                    s + self.v.chebyshev[l * mv + j] * values[i * mv + j]
                });
            }
        }
        let mut out = Vec::with_capacity(terms.0 * terms.1);
        for k in 0..terms.0 {
            for l in 0..terms.1 {
                out.push((0..mu).fold(Interval::zero(), |s, i| {
                    s + self.u.chebyshev[k * mu + i] * across[i * terms.1 + l]
                }));
            }
        }
        out
    }

    /// `σ`: `|M|`'s interpolant to a low degree, or its mean where that is
    /// not positive over the piece. A choice of number, from the nodes'
    /// values, and no claim about `|M|`.
    fn sigma(&self, lengths: &[Interval]) -> Tensor<f64> {
        let (mu, mv) = (self.u.nodes(), self.v.nodes());
        let length = |i: usize, j: usize| certified_lo(lengths[i * mv + j]).max(0.0);
        // The transform's rows as numbers, `v` first.
        let row =
            |axis: &Axis, k: usize, j: usize| certified_lo(axis.chebyshev[k * axis.nodes() + j]);
        let mut across = vec![0.0; mu * SIGMA];
        for i in 0..mu {
            for l in 0..SIGMA {
                across[i * SIGMA + l] = (0..mv).map(|j| row(&self.v, l, j) * length(i, j)).sum();
            }
        }
        let mut c: Vec<f64> = (0..SIGMA * SIGMA)
            .map(|k| {
                (0..mu)
                    .map(|i| row(&self.u, k / SIGMA, i) * across[i * SIGMA + k % SIGMA])
                    .sum()
            })
            .collect();
        let rest: f64 = c[1..].iter().map(|x| x.abs()).sum();
        if c[0] <= rest {
            let mean = (0..mu * mv).map(|k| length(k / mv, k % mv)).sum::<f64>();
            c = vec![0.0; SIGMA * SIGMA];
            #[allow(clippy::cast_precision_loss)]
            let nodes = (mu * mv) as f64;
            c[0] = mean / nodes;
        }
        Tensor {
            nu: SIGMA,
            nv: SIGMA,
            c,
        }
    }

    /// `piece` read at the nodes, about `frame`.
    fn nodes(&self, frame: &RVec3, piece: &Piece) -> Nodes {
        #[cfg(test)]
        READINGS.with(|n| n.set(n.get() + 1));
        let (mu, mv) = (self.u.nodes(), self.v.nodes());
        let (nu, nv) = (self.u.degree + 1, self.v.degree + 1);
        let zero = [Interval::zero(); 4];
        let add = |s: [Interval; 4], a: Interval, x: &[Interval; 4]| {
            core::array::from_fn::<_, 4, _>(|k| s[k] + a * x[k])
        };
        let total = mu * mv;
        let (mut n, mut m, mut w) = (
            Vec::with_capacity(total),
            Vec::with_capacity(total),
            Vec::with_capacity(total),
        );
        for i in 0..mu {
            let along = |b: &[Interval]| -> Vec<[Interval; 4]> {
                (0..nv)
                    .map(|j| {
                        (0..nu).fold(zero, |s, k| add(s, b[i * nu + k], &piece.rows[k * nv + j]))
                    })
                    .collect()
            };
            let (row, row_u) = (along(&self.u.basis), along(&self.u.slope));
            for j in 0..mv {
                let at = |b: &[Interval], row: &[[Interval; 4]]| {
                    (0..nv).fold(zero, |s, k| add(s, b[j * nv + k], &row[k]))
                };
                let split = |x: [Interval; 4]| ([x[0], x[1], x[2]], x[3]);
                let (a, wt) = split(at(&self.v.basis, &row));
                let (au, wu) = split(at(&self.v.basis, &row_u));
                let (av, wv) = split(at(&self.v.slope, &row));
                let base = cross(&au, &av);
                let (ta, tb) = (cross(&au, &a), cross(&a, &av));
                let normal: RVec3 =
                    core::array::from_fn(|k| wt * base[k] - wv * ta[k] - wu * tb[k]);
                n.push(dot(&a, &base) + dot(frame, &normal));
                m.push(normal);
                w.push(wt);
            }
        }
        let w_hat = self.tensor(&w, (nu, nv));
        Nodes {
            n,
            m,
            cubed: w.iter().map(|w| w.powi(3)).collect(),
            about_w: [w_hat.about_constant(0), w_hat.about_constant(1)],
        }
    }

    /// The polynomial whose values at the nodes are `values`, to `terms`
    /// along each axis.
    fn tensor(&self, values: &[Interval], terms: (usize, usize)) -> Tensor<Interval> {
        Tensor {
            nu: terms.0,
            nv: terms.1,
            c: self.coefficients(values, terms),
        }
    }

    /// The rule's mean of the values `f` at the nodes.
    fn mean(&self, f: impl Fn(usize) -> Interval) -> Interval {
        let (mu, mv) = (self.u.nodes(), self.v.nodes());
        (0..mu).fold(Interval::zero(), |sum, i| {
            let row = (0..mv).fold(Interval::zero(), |s, j| {
                s + self.v.weights[j] * f(i * mv + j)
            });
            sum + self.u.weights[i] * row
        })
    }

    /// The remainder along each axis of an integrand over `w³` whose sup
    /// over an ellipse is `sup`, the least over the ladder.
    fn rest(&self, nodes: &Nodes, sup: &Sup<'_>) -> [Interval; 2] {
        let along = |axis: &Axis, k: usize| {
            axis.ellipses
                .iter()
                .filter_map(|(tau, factor)| {
                    let (c, others) = &nodes.about_w[k];
                    let low = *c - above(others, tau);
                    (certified_lo(low) > 0.0)
                        .then(|| sup(k, tau, low))
                        .flatten()
                        .map(|sup| certified_hi(*factor * sup))
                        .filter(|r| r.is_finite())
                })
                .fold(f64::INFINITY, f64::min)
        };
        [
            bound(along(&self.u, 0)),
            self.u.lambda * bound(along(&self.v, 1)),
        ]
    }

    /// The Chebyshev terms of `N` and `M` along each axis.
    fn terms(&self) -> (usize, usize) {
        (self.u.terms(), self.v.terms())
    }

    /// The flux of the piece read at `nodes`.
    fn flux(&self, nodes: &Nodes) -> FluxReading {
        let Nodes { n, cubed, .. } = nodes;
        let n_hat = self.tensor(n, self.terms());
        let sums = [0, 1].map(|axis| n_hat.marginal(axis, |c| pt(c.mag())));
        #[allow(clippy::cast_precision_loss)]
        let size = n
            .iter()
            .zip(cubed)
            .map(|(n, w)| (certified_lo(*n) / certified_lo(*w)).abs())
            .sum::<f64>()
            / n.len() as f64;
        FluxReading {
            flux: self.mean(|k| n[k] / cubed[k]),
            rest: self.rest(nodes, &|axis, tau, low| {
                Some(above(&sums[axis], tau) / low.powi(3))
            }),
            size,
        }
    }

    /// The area of the piece read at `nodes`.
    fn area(&self, nodes: &Nodes) -> AreaReading {
        let Nodes {
            m, cubed, about_w, ..
        } = nodes;
        let sigma = self.sigma(&m.iter().map(|m| norm(*m)).collect::<Vec<_>>());
        let m_hat = {
            let terms = self.terms();
            let channel =
                |k: usize| self.coefficients(&m.iter().map(|m| m[k]).collect::<Vec<_>>(), terms);
            let [x, y, z] = [channel(0), channel(1), channel(2)];
            Tensor {
                nu: terms.0,
                nv: terms.1,
                c: (0..x.len())
                    .map(|k| [x[k], y[k], z[k]])
                    .collect::<Vec<RVec3>>(),
            }
        };
        let m_sums = [0, 1].map(|axis| m_hat.marginal(axis, size));
        let sigma_hat = Tensor {
            nu: sigma.nu,
            nv: sigma.nv,
            c: sigma.c.iter().map(|&x| pt(x)).collect::<Vec<_>>(),
        };
        let about_sigma = [sigma_hat.about_constant(0), sigma_hat.about_constant(1)];
        let sigma_sums = [0, 1].map(|axis| sigma_hat.marginal(axis, |c| pt(c.mag())));
        let rest = self.rest(nodes, &|axis, tau, low| {
            let (c, others) = &about_sigma[axis];
            let least = *c - above(others, tau);
            (certified_lo(least) > 0.0).then(|| {
                (above(&m_sums[axis], tau).sqr() / least + above(&sigma_sums[axis], tau))
                    / (pt(2.0) * low.powi(3))
            })
        });
        let sigma_at = self.at_nodes(&sigma_hat);
        let least = |about: &(Interval, Vec<Interval>)| {
            certified_lo(about.1.iter().fold(about.0, |low, a| low - *a))
        };
        let (w_low, sigma_low) = (least(&about_w[0]), least(&about_sigma[0]));
        AreaReading {
            first: self.mean(|k| {
                let square = m[k][0].sqr() + m[k][1].sqr() + m[k][2].sqr();
                (square / sigma_at[k] + sigma_at[k]) / (pt(2.0) * cubed[k])
            }),
            rest,
            defect: if w_low > 0.0 && sigma_low > 0.0 {
                // `||M| − σ| = ||M|² − σ²|/(|M| + σ) ≤ sup||M|² − σ²|/σ`.
                let gap = pt(square_gap(&m_hat, &sigma_hat)) / pt(sigma_low);
                certified_hi(gap.sqr() / (pt(2.0) * pt(sigma_low) * pt(w_low).powi(3)))
            } else {
                f64::INFINITY
            },
            turn: m_sums
                .each_ref()
                .map(|s| s[1..].iter().map(|x| certified_hi(*x)).sum()),
        }
    }

    /// `σ` at the nodes, `u`-major.
    fn at_nodes(&self, sigma: &Tensor<Interval>) -> Vec<Interval> {
        let sum = |x: &[Interval], t: &[Interval]| {
            x.iter()
                .zip(t)
                .fold(Interval::zero(), |s, (x, t)| s + *x * *t)
        };
        self.u
            .at_nodes
            .iter()
            .flat_map(|t| {
                let row: Vec<Interval> = (0..sigma.nv)
                    .map(|l| (0..sigma.nu).fold(Interval::zero(), |s, k| s + t[k] * sigma.at(k, l)))
                    .collect();
                self.v
                    .at_nodes
                    .iter()
                    .map(|t| sum(&row, t))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// [`grid_width`] of the whole cell read at `nodes`.
    fn width_of_grid(&self, nodes: &Nodes) -> f64 {
        let Nodes { m, cubed, .. } = nodes;
        let normals: Vec<RVec3> = m
            .iter()
            .zip(cubed)
            .map(|(m, w)| m.map(|x| x / *w))
            .collect();
        let g: Vec<Interval> = m.iter().zip(cubed).map(|(m, w)| norm(*m) / *w).collect();
        grid_width(&normals, &g, (self.u.m, self.v.m))
    }

    /// The work of `reads` readings ([`W_READING`]).
    pub(super) fn work(&self, reads: usize) -> usize {
        let nodes = self.u.nodes() * self.v.nodes();
        reads.saturating_mul(W_READING * nodes / 81)
    }

    /// **The knot-span cell `su × sv` of `net` at round 0**: for each quantity
    /// asked the cell, halved until every piece
    /// serves. A piece serves the flux where its remainder is
    /// [`FLUX_SHARE`] of its size, and the area where it is no wider than
    /// its share of the grid rule's ([`grid_width`]). Each quantity is
    /// declined past its own budget of readings ([`Self::budget`]).
    pub(super) fn cell(
        &self,
        net: &PatchNet<'_>,
        su: (f64, f64),
        sv: (f64, f64),
        asked: Asked,
    ) -> Cell {
        if !(asked.flux || asked.area) {
            return Cell::declined();
        }
        let Some((frame, piece)) = Self::piece(net, su, sv) else {
            return Cell::declined();
        };
        let mut pieces = Pieces {
            rule: self,
            frame,
            held: vec![HeldPiece::of(piece)],
        };
        let (for_flux, for_area) = self.budget;
        let (tiles, flux_reads) = if asked.flux {
            pieces.tile(for_flux, |rule, nodes, _| {
                let read = rule.flux(nodes);
                let rest = read.rest[0] + read.rest[1];
                if certified_hi(rest) <= FLUX_SHARE * read.size || rest.mag() == 0.0 {
                    Ok(read)
                } else {
                    Err(greater(read.rest))
                }
            })
        } else {
            (None, 0)
        };
        let flux = tiles.map(|tiles| {
            let sum = |of: &dyn Fn(&FluxReading) -> Interval| {
                tiles
                    .iter()
                    .fold(Interval::zero(), |sum, (_, read)| sum + of(read))
            };
            Flux {
                sum: sum(&|read| read.flux),
                rest: sum(&|read| read.rest[0] + read.rest[1]),
                reads: flux_reads,
                pieces: tiles
                    .iter()
                    .map(|(at, read)| (pieces.held[*at].piece.clone(), read.rest.map(certified_hi)))
                    .collect(),
            }
        });
        let (area, area_reads) = if asked.area {
            let before = pieces.reads();
            let width = self.width_of_grid(pieces.nodes(0));
            let (tiles, _) = pieces.tile(for_area, |rule, nodes, share| {
                let read = rule.area(nodes);
                let rest = read.rest[0] + read.rest[1];
                if certified_hi(rest * pt(2.0) + bound(read.defect)) <= share * width {
                    Ok(read.held())
                } else if certified_hi(rest) <= read.defect {
                    Err(usize::from(read.turn[1] >= read.turn[0]))
                } else {
                    Err(greater(read.rest))
                }
            });
            let area = tiles.map(|tiles| {
                tiles
                    .into_iter()
                    .fold(Interval::zero(), |sum, (_, held)| sum + held)
            });
            (area, pieces.reads() - before)
        } else {
            (None, 0)
        };
        Cell {
            frame,
            flux: flux.filter(|f| f.sum.is_certified() && f.rest.is_certified()),
            flux_reads,
            area: area.filter(|a| a.is_certified()),
            area_reads,
        }
    }

    /// `cell`'s flux at `round`, and the width of its remainder: round 0's
    /// pieces, each halved `round` times, every time across the axis whose
    /// remainder is the greater when a halving takes `2^{−d}` of it.
    pub(super) fn flux_at(&self, cell: &Cell, held: &Flux, round: usize) -> (Interval, f64) {
        let (mut sum, mut rest) = (held.sum, held.rest);
        if round > 0 {
            (sum, rest) = (Interval::zero(), Interval::zero());
            for (piece, along) in &held.pieces {
                let [mut ru, mut rv] = *along;
                let mut pieces = vec![piece.clone()];
                for _ in 0..round {
                    let axis = usize::from(rv >= ru);
                    let taken = |m: usize| 0.5_f64.powi(m as i32 + 1);
                    if axis == 0 {
                        ru *= taken(self.u.m);
                    } else {
                        rv *= taken(self.v.m);
                    }
                    pieces = pieces.iter().flat_map(|p| self.halves(p, axis)).collect();
                }
                for piece in &pieces {
                    let read = self.flux(&self.nodes(&cell.frame, piece));
                    sum = sum + read.flux;
                    rest = rest + read.rest[0] + read.rest[1];
                }
            }
        }
        let rest = certified_hi(rest);
        (sum + Interval::from_bounds(-rest, rest), 2.0 * rest)
    }
}

#[cfg(test)]
std::thread_local! {
    /// The readings this thread has taken ([`rows::readings_by`]).
    static READINGS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

#[cfg(test)]
mod rows;
