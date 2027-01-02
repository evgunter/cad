//! **A trim image's pieces read along themselves** and not along their
//! chords: `∫ G_f du` over a polynomial arc `(u(t), v(t))` in a chart whose
//! weights stand still along `v`, where `G_f(u, v) = ∫_{v₀}^{v} f(u, s) ds` is
//! the column that Green's theorem integrates. A straight rim is read by
//! [`super::strip`]; this is for the curve that a cut leaves in a wall.
//!
//! # The arc of a piece
//!
//! A round cuts an image in a count of pieces that is its own, whatever knots
//! the image is stored on. So a piece can span many of them and be no one
//! polynomial, and what is integrated is a polynomial beside it, of the
//! image's own degree, through points of it ([`Arc::beside`]). Any polynomial
//! would do. What lies between the two is bounded and paid for, as the lune
//! between a piece and its chord is: with `e` the piece less the arc, the
//! straight-line homotopy between them sweeps at most
//!
//! ```text
//! sup|e_v|·Var(u) + sup|e_u|·Var(v) + ½(sup|e_v|·Var(e_u) + sup|e_u|·Var(e_v))
//! ```
//!
//! of the chart, the ends' connectors on its boundary, and each term is read
//! off control points on the piece's own knots. On a smooth curve of degree
//! `d` it falls as the piece's length to the `d + 1`, where a chord's falls as
//! its square; and a piece of one span is its arc, but for rounding.
//!
//! # The integral along an arc
//!
//! On a cell of the chart, a span of `u` by one of `v`, let `x` and `y` run
//! over `[0, 1]`. There `f = N/w³` with `w` a function of `u` alone, so
//!
//! ```text
//! ∫ G_f du = ∫ H(x, y)/w(x)³ dx,   H(x, y) = H₀(x) + ∫₀^y N ds,
//! N = ⟨A, A_x × A_y⟩,              H₀(x) = the whole spans of v below,
//! ```
//!
//! and `H` is one polynomial in `x` and `y`, whose Bernstein coefficients are
//! products and sums of the chart's own ([`Cell`]). Along the arc the
//! integrand is a smooth function whose Taylor coefficients the jets carry,
//! and it is integrated by them ([`crate::props::taylor`]): on a panel about
//! `c`, the terms at `c` exactly, and the last coefficient, enclosed over the
//! whole panel, as the remainder.
//!
//! **A panel lies in one cell of the chart**, where `H` is one polynomial. One
//! that meets a line `v = k` by a hair is read on the line, and what lies
//! between is charged ([`Columns::panel`]); any other that meets a knot line is
//! halved. The last of them, where the arc crosses the line, is so short that
//! `sup|G_f|` times how far `u` runs over it is a rounding of the whole, and
//! that bounds it.
//!
//! **What ends the halving is a count of panels** ([`PANELS`]). An arc across
//! many of the chart's lines does not settle within it, nor one over weights so
//! far apart that the panels crowd to one end. Such an arc has no answer, and
//! its piece is read as a piece of a chart with no arcs is: along its chord,
//! with the lune between them charged, and the panels it spent charged too. So
//! the bracket holds, wider, and says so: the lune is of the width that a round
//! narrows, and the pieces of the next round, half as long, are tried in their
//! turn. The walk goes on until it meets what was asked or its budget ends,
//! with the stop that the measurement reports.

use core::cell::OnceCell;

use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo, max_bound};
use geom_core::linalg::lsq::solve_square;
use geom_core::spline::KnotVector;
use geom_core::spline::basis::basis_funs;
use geom_core::spline::derivative::grid_product;
use geom_core::spline::pieces::binomials;

use super::net::{PatchNet, widen};
use super::strip::{cell_of, differences};
use crate::props::bernstein::{Place, TaylorRows};
use crate::props::bracket::{mid, pt};
use crate::props::taylor::{Jet, SETTLED, moments, on_a_piece, settled};

/// The Taylor coefficients carried, the remainder's last.
// work-bound: unspendable — no loop: the coefficients of a jet, and how many panels a span takes turns on how many
const CARRIED: usize = 9;

/// The panels that one arc reads at most, the halved ones among them.
// work-bound: construction — an arc that they do not settle has no answer here, and its piece takes its chord
const PANELS: usize = 256;

/// Weight of one panel on a chart of bidegree `(p, q)`, in the unit where ten
/// are 9.1 µs: its two readings sum the `3p·(3q + 1)` terms of `H`.
const fn w_panel(p: usize, q: usize) -> usize {
    60 + 4 * (3 * p * (3 * q + 1))
}

/// What reading along an arc is bounded by, wherever the arc and its piece
/// run: `|G_f|`, and `|f|` over the columns under them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sups {
    pub(super) reach: f64,
    pub(super) f: f64,
}

type Series = Jet<CARRIED>;

/// **`H` on one cell of the chart, and `w³`'s root** (module docs): the
/// Bernstein coefficients, each times its basis's binomials.
///
/// `H₀`, the whole spans of `v` below the cell, stands still along `y`, and is
/// held apart from what the cell adds. Summed through the basis in `y` it would
/// be as wide as `y` is, which between two knots a hair apart is a rounding of
/// `v` over the hair.
struct Cell {
    /// Row by row in `x`, `along_y` to a row: `H₀`'s, and then what the cell
    /// adds to it from `y¹` up, which at `y⁰` is nothing.
    h: Vec<Interval>,
    along_y: usize,
    /// In `x`; the one weight of a polynomial chart is one.
    w: Vec<Interval>,
}

/// `x⁰ ..= xⁿ` and `(1 − x)⁰ ..= (1 − x)ⁿ`.
struct Powers {
    up: Vec<Series>,
    down: Vec<Series>,
}

impl Powers {
    fn of(x: Series, n: usize) -> Self {
        let powers = |x: Series| {
            core::iter::successors(Some(Jet::cst(Interval::one())), |&y| Some(y.mul(x)))
                .take(n + 1)
                .collect()
        };
        Self {
            up: powers(x),
            down: powers(Jet::cst(Interval::one()).sub(x)),
        }
    }

    /// `xⁱ·(1 − x)ⁿ⁻ⁱ`.
    fn basis(&self, n: usize, i: usize) -> Series {
        self.up[i].mul(self.down[n - i])
    }
}

impl Cell {
    /// `H/w³` along `(x, y)`; `None` where `w` is not certified positive.
    fn along(&self, x: Series, y: Series) -> Option<Series> {
        let (n, m) = (self.h.len() / self.along_y - 1, self.along_y - 1);
        let (in_x, in_y) = (Powers::of(x, n), Powers::of(y, m));
        let by: Vec<Series> = (0..=m).map(|j| in_y.basis(m, j)).collect();
        let none = Jet::cst(Interval::zero());
        let mut h = none;
        for (i, row) in self.h.chunks_exact(self.along_y).enumerate() {
            let inner = (row.iter().zip(&by).skip(1))
                .fold(Jet::cst(row[0]), |sum, (&c, b)| sum.add(b.scale(c)));
            h = h.add(inner.mul(in_x.basis(n, i)));
        }
        if let [w] = self.w[..] {
            let v = Interval::one() / w.powi(3);
            return Some(h.scale(v));
        }
        let p = self.w.len() - 1;
        let w = (self.w.iter().enumerate())
            .fold(none, |sum, (i, &c)| sum.add(in_x.basis(p, i).scale(c)));
        (w.0[0].is_certified() && certified_lo(w.0[0]) > 0.0).then(|| {
            let v = w.recip();
            h.mul(v.sqr().mul(v))
        })
    }
}

/// **A chart whose weights stand still along `v`, as an image is read over
/// it**: its cells, each formed when an image first enters its `u` span.
pub(super) struct Columns<'n> {
    knots: (&'n KnotVector, &'n KnotVector),
    breaks: (Vec<f64>, Vec<f64>),
    /// Each channel of `A` by `u` index and then `v` span, its Bernstein row
    /// along `v`.
    rows: [Vec<Vec<Vec<Interval>>>; 3],
    /// The weights along `u`; `None` on a polynomial chart.
    weights: Option<Vec<Interval>>,
    /// By `u` span and then `v` span.
    cells: Vec<OnceCell<Option<Vec<Cell>>>>,
}

impl<'n> Columns<'n> {
    /// `None` where the weights move along `v`, or a direction has no degree.
    pub(super) fn of(net: &'n PatchNet<'_>) -> Option<Self> {
        let (kv_u, kv_v) = (net.knots_u(), net.knots_v());
        if !net.weights_constant_along_v() || kv_u.degree() == 0 || kv_v.degree() == 0 {
            return None;
        }
        let a = if net.is_rational() {
            net.homogeneous()
        } else {
            net.positions()
        };
        let (nu, nv) = (kv_u.control_count(), kv_v.control_count());
        let row = |k: usize, i: usize| -> Option<Vec<Vec<Interval>>> {
            let channels = a.channels();
            let line: Vec<Interval> = (0..nv).map(|j| channels[k].net().get(i, j)).collect();
            Some(
                kv_v.with_coeffs(&line)?
                    .bernstein_spans(&[])
                    .spans()
                    .to_vec(),
            )
        };
        let channel = |k: usize| (0..nu).map(|i| row(k, i)).collect::<Option<Vec<_>>>();
        let weights = net.is_rational().then(|| {
            let w = net.weight_net();
            let [w, ..] = w.channels();
            (0..nu).map(|i| w.net().get(i, 0)).collect()
        });
        let breaks: (Vec<f64>, Vec<f64>) =
            (kv_u.breakpoints().collect(), kv_v.breakpoints().collect());
        Some(Self {
            knots: (kv_u, kv_v),
            cells: (1..breaks.0.len()).map(|_| OnceCell::new()).collect(),
            breaks,
            rows: [channel(0)?, channel(1)?, channel(2)?],
            weights,
        })
    }

    /// The cells over the `u` span `i`, by `v` span.
    fn column(&self, i: usize) -> Option<&Vec<Cell>> {
        self.cells[i].get_or_init(|| self.formed(i)).as_ref()
    }

    fn formed(&self, i: usize) -> Option<Vec<Cell>> {
        let (kv_u, kv_v) = self.knots;
        let (p, q) = (kv_u.degree(), kv_v.degree());
        let (lo, hi) = (self.breaks.0[i], self.breaks.0[i + 1]);
        let along_u = |line: &[Interval]| -> Option<Vec<Interval>> {
            let spans = kv_u.with_coeffs(line)?.bernstein_spans_between(lo, hi);
            spans.spans().first().cloned()
        };
        let scaled = |row: Vec<Interval>| -> Vec<Interval> {
            let by = binomials::<Interval>(row.len() - 1);
            row.into_iter().zip(by).map(|(c, n)| c * n).collect()
        };
        let w = match &self.weights {
            None => vec![Interval::one()],
            Some(w) => scaled(along_u(w)?),
        };
        // `H₀`'s row along `x`, of `N`'s degree there.
        let mut below = vec![Interval::zero(); 3 * p];
        let mut out = Vec::with_capacity(self.breaks.1.len() - 1);
        for j in 0..self.breaks.1.len() - 1 {
            // Each channel's grid on the cell, `y` innermost.
            let grid = |k: usize| -> Option<Vec<Interval>> {
                let columns = (0..=q)
                    .map(|b| {
                        let line: Vec<Interval> =
                            self.rows[k].iter().map(|rows| rows[j][b]).collect();
                        along_u(&line)
                    })
                    .collect::<Option<Vec<_>>>()?;
                Some(
                    (0..=p)
                        .flat_map(|a| columns.iter().map(move |c| c[a]))
                        .collect(),
                )
            };
            let a = [grid(0)?, grid(1)?, grid(2)?];
            let n = triple(&a, (p, q))?;
            #[allow(clippy::cast_precision_loss)]
            let share = pt((3 * q) as f64);
            let mut h = Vec::with_capacity(3 * p * (3 * q + 1));
            for (row, under) in n.chunks_exact(3 * q).zip(&mut below) {
                h.push(*under);
                let mut added = Interval::zero();
                for &c in row {
                    added = added + c / share;
                    h.push(added);
                }
                *under = *under + added;
            }
            let (in_x, in_y) = (
                binomials::<Interval>(3 * p - 1),
                binomials::<Interval>(3 * q),
            );
            for (row, nx) in h.chunks_exact_mut(3 * q + 1).zip(in_x) {
                for (c, ny) in row.iter_mut().zip(&in_y) {
                    *c = *c * (nx * *ny);
                }
            }
            out.push(Cell {
                h,
                along_y: 3 * q + 1,
                w: w.clone(),
            });
        }
        Some(out)
    }

    /// **`∫ G_f du` along the polynomial arc of Bernstein rows `u` and `v`**.
    /// `None` where it does not settle in [`PANELS`], and where a reading does
    /// not certify. Beside the answer, the work that it took, answered or not.
    pub(super) fn along(&self, arc: &Arc, sups: Sups) -> (Option<Interval>, usize) {
        let mut panels = 0;
        let read = self.read(arc, sups, &mut panels);
        (read, panels * self.w_panel())
    }

    /// [`w_panel`] on this chart.
    fn w_panel(&self) -> usize {
        w_panel(self.knots.0.degree(), self.knots.1.degree())
    }

    /// The weight of an arc before it is read: two panels, which is what a
    /// piece of a cut's image takes on a lofted wall.
    pub(super) fn w_arc(&self) -> usize {
        2 * self.w_panel()
    }

    fn read(&self, arc: &Arc, sups: Sups, panels: &mut usize) -> Option<Interval> {
        let (lo, hi) = self.knots.0.domain();
        let reach = sups.reach;
        let unit = SETTLED * reach * (hi - lo);
        let row = |row: &[f64]| -> Vec<Interval> { row.iter().map(|&x| pt(x)).collect() };
        let span = Span::of(&row(&arc.u), &row(&arc.v));
        let piece = |at| match self.panel(&span, at, (sups.f, unit))? {
            Panel::Read(value, remainder) => Some((value, remainder)),
            // So short that what the arc could add there is settled.
            Panel::Across { run } if run * reach <= unit => {
                let none = Interval::zero();
                Some((widen(none, run * reach), none))
            }
            Panel::Across { .. } => None,
        };
        let halves = |(c, r): (f64, f64)| [(c + 0.5 * r, 0.5 * r), (c - 0.5 * r, 0.5 * r)];
        let whole = vec![(0.5, 0.5)];
        settled(
            whole,
            (PANELS, panels),
            unit,
            piece,
            |(_, r)| 2.0 * r,
            halves,
        )
    }

    /// The panel about `c`, `r` to each side, of an image's span; `None` where
    /// it reads nothing, which a shorter one may: the weight's enclosure over
    /// a long one can reach zero.
    ///
    /// **One that meets a line `v = k` by a hair is read on it**, as if `v`
    /// were `k` all along it: what lies between the two is at most how far `v`
    /// goes from `k` by how far `u` runs, times `sup_f`, and that is charged
    /// where it is no more than `least`. So a cut along the line, which a
    /// rounding puts now on one side and now on the other, is read as any other.
    fn panel(&self, span: &Span, (c, r): (f64, f64), (sup_f, least): (f64, f64)) -> Option<Panel> {
        let whole = span.at(Interval::from_bounds(c - r, c + r));
        let cell = |breaks: &[f64], x: Interval| {
            let (lo, hi) = cell_of(breaks, mid(x));
            let inside = lo <= certified_lo(x) && certified_hi(x) <= hi;
            (inside, lo, hi)
        };
        let (u_in, u_lo, u_hi) = cell(&self.breaks.0, whole.u.0[0]);
        let (v_in, v_lo, v_hi) = cell(&self.breaks.1, whole.v.0[0]);
        let run = certified_hi(pt(whole.du.0[0].mag()) * pt(2.0 * r));
        let line = if v_in {
            None
        } else {
            let v = whole.v.0[0];
            let line = nearest(&self.breaks.1, mid(v));
            let off = certified_hi(pt((v - pt(line)).mag()) * pt(run) * pt(sup_f));
            (off <= least).then_some((line, off))
        };
        if !u_in || !v_in && line.is_none() {
            return Some(Panel::Across { run });
        }
        let (v_lo, v_hi) = line.map_or((v_lo, v_hi), |(line, _)| cell_of(&self.breaks.1, line));
        let i = self.breaks.0.partition_point(|b| *b <= u_lo) - 1;
        let j = self.breaks.1.partition_point(|b| *b <= v_lo) - 1;
        let cell = self.column(i)?.get(j)?;
        let (by_u, by_v) = (
            Interval::one() / (pt(u_hi) - pt(u_lo)),
            Interval::one() / (pt(v_hi) - pt(v_lo)),
        );
        let integrand = |at: &Along| {
            let x = at.u.sub(Jet::cst(pt(u_lo))).scale(by_u);
            let v = line.map_or(at.v, |(line, _)| Jet::cst(pt(line)));
            let y = v.sub(Jet::cst(pt(v_lo))).scale(by_v);
            Some(cell.along(x, y)?.mul(at.du.scale(by_u)))
        };
        let (at, over) = (integrand(&span.at(pt(c)))?, integrand(&whole)?);
        let (value, remainder) = on_a_piece(&at, &over, &moments(pt(r), pt(-r)));
        let off = line.map_or(0.0, |(_, off)| off);
        Some(Panel::Read(widen(value, off), remainder))
    }
}

/// The one of `breaks` nearest to `x`.
fn nearest(breaks: &[f64], x: f64) -> f64 {
    let (lo, hi) = cell_of(breaks, x);
    if x - lo <= hi - x { lo } else { hi }
}

/// What a panel reads.
enum Panel {
    /// In one cell of the chart: the terms, and the remainder.
    Read(Interval, Interval),
    /// Not in one cell, `u` running at most `run` over it.
    Across { run: f64 },
}

/// One span of an image: `u`, `v` and `u′` over `[0, 1]`.
struct Span {
    u: TaylorRows<CARRIED>,
    v: TaylorRows<CARRIED>,
    du: TaylorRows<CARRIED>,
}

/// The three of them at a place, or over a piece.
struct Along {
    u: Series,
    v: Series,
    du: Series,
}

impl Span {
    fn of(u: &[Interval], v: &[Interval]) -> Self {
        let slope = differences(u);
        let still = [Interval::zero()];
        Self {
            u: TaylorRows::of(u),
            v: TaylorRows::of(v),
            du: TaylorRows::of(if slope.is_empty() { &still } else { &slope }),
        }
    }

    fn at(&self, s: Interval) -> Along {
        let place = Place::of(s, self.u.degree());
        Along {
            u: Jet(self.u.over(&place)),
            v: Jet(self.v.over(&place)),
            du: Jet(self.du.over(&place)),
        }
    }
}

/// The grid of `⟨a, a_x × a_y⟩`, `a` three grids of bidegree `(p, q)`: of
/// bidegree `(3p − 1, 3q − 1)`.
fn triple(a: &[Vec<Interval>; 3], (p, q): (usize, usize)) -> Option<Vec<Interval>> {
    let nv = q + 1;
    #[allow(clippy::cast_precision_loss)]
    let (by_p, by_q) = (pt(p as f64), pt(q as f64));
    let a_x = a.each_ref().map(|g| -> Vec<Interval> {
        (g.iter().zip(&g[nv..]))
            .map(|(&x, &y)| (y - x) * by_p)
            .collect()
    });
    let a_y = a.each_ref().map(|g| -> Vec<Interval> {
        (g.chunks_exact(nv))
            .flat_map(|row| row.windows(2).map(|w| (w[1] - w[0]) * by_q))
            .collect()
    });
    let mut out: Option<Vec<Interval>> = None;
    for (k, own) in a.iter().enumerate() {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let x = grid_product((&a_x[i], nv), (&a_y[j], q))?;
        let y = grid_product((&a_x[j], nv), (&a_y[i], q))?;
        let cross: Vec<Interval> = x.into_iter().zip(y).map(|(x, y)| x - y).collect();
        let term = grid_product((own, nv), (&cross, 2 * q))?;
        out = Some(match out {
            None => term,
            Some(sum) => sum.into_iter().zip(term).map(|(s, t)| s + t).collect(),
        });
    }
    out
}

/// **The arc that is read for a piece of an image** (module docs).
#[derive(Clone, Debug)]
pub(super) struct Arc {
    /// Its Bernstein rows.
    pub(super) u: Vec<f64>,
    pub(super) v: Vec<f64>,
    /// The chart area between it and the piece.
    pub(super) beside: f64,
    /// Whether that area is the rounding of the numbers that state the two,
    /// as where the piece is one polynomial: finer pieces take none of it off.
    pub(super) rounding: bool,
}

impl Arc {
    /// The polynomial of the piece's degree through the middles of its ends
    /// and of points of it spread evenly between. The piece is its control
    /// points on `knots`, clamped. `None` where its degree is past
    /// [`MOST_POINTS`], or where the knots are no such vector.
    pub(super) fn beside(knots: &[f64], control: &[(Interval, Interval)]) -> Option<Self> {
        let d = knots.len().checked_sub(control.len() + 1)?;
        if !Self::serves(d) || control.len() <= d {
            return None;
        }
        let (lo, hi) = (knots[0], knots[knots.len() - 1]);
        let kv = KnotVector::clamped(knots.to_vec(), d).ok()?;
        let axis = |of: fn(&(Interval, Interval)) -> Interval| {
            let own: Vec<Interval> = control.iter().map(of).collect();
            let middles: Vec<f64> = own.iter().map(|&x| mid(x)).collect();
            let (from, to) = (middles[0], middles[middles.len() - 1]);
            #[allow(clippy::cast_precision_loss)]
            let through: Vec<f64> = (0..=d)
                .map(|k| match k {
                    0 => Some(from),
                    k if k == d => Some(to),
                    k => value(&kv, &middles, lo + (hi - lo) * (k as f64 / d as f64)),
                })
                .collect::<Option<_>>()?;
            let row = bernstein_through(&through)?;
            // The arc's control points on the piece's knots: its blossom at
            // each run of `d` of them.
            let at = |t: f64| (pt(t) - pt(lo)) / (pt(hi) - pt(lo));
            let off: Vec<Interval> = (own.iter().enumerate())
                .map(|(i, &x)| {
                    let mut c: Vec<Interval> = row.iter().map(|&x| pt(x)).collect();
                    for &t in &knots[i + 1..=i + d] {
                        let s = at(t);
                        c = c.windows(2).map(|w| w[0] + (w[1] - w[0]) * s).collect();
                    }
                    x - c[0]
                })
                .collect();
            let most = off
                .iter()
                .fold(pt(0.0), |m, x| Interval::hull(m, pt(x.mag())));
            let own: Vec<Interval> = row.iter().map(|&x| pt(x)).collect();
            let size = row.iter().fold(0.0, |m, x| max_bound(m, x.abs()));
            Some((row, most, variation(&own), variation(&off), size))
        };
        let (u, e_u, var_u, var_e_u, size_u) = axis(|p| p.0)?;
        let (v, e_v, var_v, var_e_v, size_v) = axis(|p| p.1)?;
        let half = pt(0.5);
        let beside =
            certified_hi(e_v * var_u + e_u * var_v + (e_v * var_e_u + e_u * var_e_v) * half);
        let all = certified_hi(pt(size_v) * var_u + pt(size_u) * var_v);
        beside.is_finite().then_some(Self {
            u,
            v,
            beside,
            rounding: beside <= SETTLED * all,
        })
    }

    /// Whether an arc is put beside a piece of an image of degree `d`.
    pub(super) fn serves(d: usize) -> bool {
        (1..=MOST_POINTS).contains(&d)
    }

    /// The arc run the other way.
    pub(super) fn reversed(mut self) -> Self {
        self.u.reverse();
        self.v.reverse();
        self
    }

    /// The arc with its ends moved to `a` and `b`, where the walk holds them:
    /// each end's Bernstein polynomial of the move is added to it, which
    /// sweeps what the homotopy's bound says (module docs), the move being as
    /// far as that polynomial goes and as it runs.
    pub(super) fn between(&self, a: (f64, f64), b: (f64, f64)) -> Self {
        let mut arc = self.clone();
        let last = arc.u.len() - 1;
        for (at, to) in [(0, a), (last, b)] {
            let gap = |from: f64, to: f64| pt((pt(to) - pt(from)).mag());
            let (e_u, e_v) = (gap(arc.u[at], to.0), gap(arc.v[at], to.1));
            let runs = |row: &[f64]| variation(&row.iter().map(|&x| pt(x)).collect::<Vec<_>>());
            let swept = e_v * runs(&arc.u) + e_u * runs(&arc.v) + e_u * e_v;
            arc.beside = certified_hi(pt(arc.beside) + swept);
            (arc.u[at], arc.v[at]) = to;
        }
        arc
    }
}

/// The highest degree of an image that an arc is put beside: past it the
/// points it goes through, evenly spread, say its middle ill.
// work-bound: construction — a piece of a higher degree takes its chord
const MOST_POINTS: usize = 8;

/// `Σ|Δ|`, an upper bound on how far the curve of these coefficients runs.
fn variation(row: &[Interval]) -> Interval {
    row.windows(2)
        .fold(Interval::zero(), |sum, w| sum + pt((w[1] - w[0]).mag()))
}

/// The spline of coefficients `row` on `kv` at `t`, as a number: it says where
/// the arc is put, and proves nothing.
fn value(kv: &KnotVector, row: &[f64], t: f64) -> Option<f64> {
    let span = kv.span_at(t)?;
    let on = &row[span.first_control()..];
    Some(basis_funs(span, t).iter().zip(on).map(|(b, x)| b * x).sum())
}

/// The Bernstein row of the polynomial with the values `through` at even
/// steps of `[0, 1]`, as numbers; the first and the last are kept.
fn bernstein_through(through: &[f64]) -> Option<Vec<f64>> {
    let d = through.len() - 1;
    if d < 2 {
        return Some(through.to_vec());
    }
    let binomials: Vec<f64> = binomials(d);
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    #[allow(clippy::cast_possible_wrap)]
    let basis = |k: usize, i: usize| {
        let s = k as f64 / d as f64;
        binomials[i] * s.powi(i as i32) * (1.0 - s).powi((d - i) as i32)
    };
    // The inner points. Their matrix is totally positive, so its solve needs
    // no pivot.
    let rows: Vec<Vec<f64>> = (1..d)
        .map(|k| (1..d).map(|i| basis(k, i)).collect())
        .collect();
    let less_ends: Vec<Vec<f64>> = (1..d)
        .map(|k| vec![through[k] - (basis(k, 0) * through[0] + basis(k, d) * through[d])])
        .collect();
    let inner = solve_square(&rows, &less_ends).ok()?;
    let mut out = through.to_vec();
    for (x, solved) in out[1..].iter_mut().zip(inner) {
        *x = solved[0];
    }
    Some(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::props::quad::test_target::patch;
    use geom::ConstantAlong;
    use geom_core::test_support::RawEnds as _;

    /// `|G_f|` and `|f|` both under `x`.
    fn sups(x: f64) -> Sups {
        Sups { reach: x, f: x }
    }

    /// The line from `a` to `b` in a chart, as an arc.
    fn line(a: (f64, f64), b: (f64, f64)) -> Arc {
        let knots = [0.0, 0.0, 1.0, 1.0];
        let ends = [a, b].map(|(u, v)| (pt(u), pt(v)));
        Arc::beside(&knots, &ends).unwrap()
    }

    /// A patch of degree 1 each way, `weights` along `u`, bent out of its
    /// plane, over `v` knots `inner` between the ends.
    fn bent(
        weights: [f64; 2],
        inner: &[f64],
    ) -> (KnotVector, KnotVector, Vec<[Interval; 3]>, Vec<f64>) {
        let kv = |inner: &[f64]| {
            let knots = [&[0.0, 0.0], inner, &[1.0, 1.0]].concat();
            KnotVector::clamped(knots, 1).unwrap()
        };
        let mut control = Vec::new();
        let mut all = Vec::new();
        for (x, w) in [0.0, 1.0].into_iter().zip(weights) {
            for (j, y) in (0u32..).zip([&[0.0], inner, &[1.0]].concat()) {
                control.push([x, y, 1.0 + 0.3 * x * f64::from(j)].map(pt));
                all.push(w);
            }
        }
        (kv(&[]), kv(inner), control, all)
    }

    /// **A piece that comes back to where it starts is bounded by what it goes
    /// round**, where its arc is a point: a square of side a tenth, walked by
    /// straight spans that the arc's points all miss. Its arc runs nowhere, so
    /// only the terms of second order hold it. Red where they are dropped.
    #[test]
    fn a_loop_beside_an_arc_that_stands_still_is_bounded() {
        let at = |u: f64, v: f64| (pt(0.5 + 0.1 * u), pt(0.5 + 0.1 * v));
        let walk = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
        let knots = [0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0];
        let arc = Arc::beside(&knots, &walk.map(|(u, v)| at(u, v))).unwrap();
        let still = |row: &[f64]| row.iter().all(|x| (x - 0.5).abs() <= 1e-15);
        assert!(still(&arc.u) && still(&arc.v), "FIXTURE: {arc:?}");
        assert!(arc.beside >= 0.01, "{:e}", arc.beside);
    }

    /// **How wide the piece's points are is in the bound**: a line whose ends
    /// are a thousandth wide each way. Red where their middles are read.
    #[test]
    fn a_wide_pieces_brackets_are_in_its_bound() {
        let wide = |x: f64| Interval::from_bounds(x - 1e-3, x + 1e-3);
        let ends = [(wide(0.1), wide(0.2)), (wide(0.9), wide(0.6))];
        let arc = Arc::beside(&[0.0, 0.0, 1.0, 1.0], &ends).unwrap();
        // Any line between two of their points sweeps this much from it.
        assert!(arc.beside >= 1e-3 * (0.8 + 0.4), "{:e}", arc.beside);
    }

    /// **An arc moved to other ends is charged for what it swept**: a cubic
    /// whose ends go off by a hundredth each way. Red where the move is not
    /// charged.
    #[test]
    fn an_arc_moved_to_other_ends_is_charged() {
        let control = [(0.0, 0.2), (0.3, 0.6), (0.7, 0.1), (1.0, 0.5)];
        let held = control.map(|(u, v)| (pt(u), pt(v)));
        let knots = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let arc = Arc::beside(&knots, &held).unwrap();
        let (a, b) = ((0.01, 0.21), (1.01, 0.49));
        let moved = arc.between(a, b);
        assert_eq!(
            (moved.u[0], moved.v[0], moved.u[3], moved.v[3]),
            (a.0, a.1, b.0, b.1)
        );
        // Less the ends' connectors, each a segment's `∫ v du`.
        let ends = 0.5 * 0.01 * (0.2 + 0.21) - 0.5 * 0.01 * (0.5 + 0.49);
        let off = (under(&arc.u, &arc.v) - under(&moved.u, &moved.v) - ends).abs();
        assert!(off > 1e-3, "FIXTURE: {off:e}");
        assert!(
            off <= moved.beside && moved.beside < 0.1,
            "{off:e} in {:e}",
            moved.beside
        );
    }

    /// **A panel's remainder is carried into the answer**: along a line over
    /// weights 1 to 3, asked no more than its one panel leaves. Red where the
    /// terms are added alone.
    #[test]
    fn an_arcs_reading_carries_what_its_panels_leave() {
        let (ku, kv, control, weights) = bent([1.0, 3.0], &[]);
        let net = patch(&ku, &kv, &control, &weights);
        let columns = Columns::of(&net).unwrap();
        // Over the whole of the span the weight's enclosure reaches zero, and
        // the halves are read.
        let whole = line((0.0, 0.2), (1.0, 0.7));
        assert!(columns.along(&whole, sups(1.0)).0.is_some());
        let arc = line((0.1, 0.2), (0.9, 0.7));
        let own = |row: &[f64]| row.iter().map(|&x| pt(x)).collect::<Vec<_>>();
        let span = Span::of(&own(&arc.u), &own(&arc.v));
        let Some(Panel::Read(terms, rest)) = columns.panel(&span, (0.5, 0.5), (1.0, 0.0)) else {
            panic!("the line lies in one cell");
        };
        let what = format!("{terms:?} and {rest:?}");
        assert!(rest.width() > 1e3 * terms.width(), "FIXTURE: {what}");
        let mut panels = 0;
        let got = columns.read(&arc, sups(1.01 * rest.width() / SETTLED), &mut panels);
        assert_eq!(panels, 1, "FIXTURE: {what}");
        assert!(got.unwrap().width() >= rest.width(), "{got:?} of {what}");
    }

    /// **A wall over a box of weights is read for all of them**: weights a
    /// thousandth wide, each one value along `v` as the carrier says, against
    /// walls of numbers from the box, on a slanted line and on one along a
    /// knot. The wide reading holds each, and settles. Red where a weight's
    /// middle is read.
    #[test]
    fn a_wall_over_wide_weights_is_read_for_every_member() {
        let (ku, kv, control, _) = bent([1.0, 1.0], &[0.4]);
        let row = kv.control_count();
        let column = |w: [Interval; 2]| w.map(|w| vec![w; row]).concat();
        let wide = [1.0, 1.4].map(|w| Interval::from_bounds(w - 5e-4, w + 5e-4));
        let read = |w: [Interval; 2], arc: &Arc| {
            let along_v = ConstantAlong { u: false, v: true };
            let net = PatchNet::enclosed(&ku, &kv, &control, &column(w))
                .unwrap()
                .with_constant_weights(along_v);
            let columns = Columns::of(&net).unwrap();
            columns.along(arc, sups(3.0)).0.unwrap()
        };
        for arc in [line((0.0, 0.2), (1.0, 0.7)), line((0.0, 0.4), (1.0, 0.4))] {
            let all = read(wide, &arc);
            let mut widest = 0.0f64;
            for (a, b) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0), (0.3, 0.6)] {
                let at = |w: Interval, s: f64| pt((w.lo() + s * w.width()).min(w.hi()));
                let one = read([at(wide[0], a), at(wide[1], b)], &arc);
                assert!(
                    all.lo() <= one.lo() && one.hi() <= all.hi(),
                    "{one:?} outside {all:?}"
                );
                widest = widest.max((mid(one) - mid(all)).abs());
            }
            assert!(widest > 1e-6, "FIXTURE: the members are one, {widest:e}");
        }
    }

    /// **An arc that does not settle has no answer, and says what it spent**:
    /// a line over weights a million million to one. Red where the count of
    /// panels does not end it, and where what it read by then is given for the
    /// whole.
    #[test]
    fn an_arc_that_does_not_settle_has_no_answer() {
        let (ku, kv, control, weights) = bent([1.0, 1e12], &[]);
        let net = patch(&ku, &kv, &control, &weights);
        let columns = Columns::of(&net).unwrap();
        let (read, work) = columns.along(&line((0.0, 0.2), (1.0, 0.7)), sups(1.0));
        assert!(
            read.is_none() && work == PANELS * columns.w_panel(),
            "{read:?} for {work}"
        );
    }

    /// **An arc that meets a line `v = k` by a hair is read on it**: along the
    /// knot `v = 0.4` from a rounding under it to one over it, and across it by
    /// 1e-7 at either end. Each is one with the line itself to what it is
    /// charged, in a few panels more, and is charged how far it goes from it. Red
    /// where such a panel is halved, where it is read on the cell below by the
    /// place in the one above, and where the strip is not charged.
    #[test]
    fn an_arc_along_a_knot_line_is_read_on_it() {
        let (ku, kv, control, weights) = bent([1.0, 3.0], &[0.4]);
        let net = patch(&ku, &kv, &control, &weights);
        let columns = Columns::of(&net).unwrap();
        // `|f|` is under 3 on this patch.
        let read = |from: f64, to: f64| columns.along(&line((0.0, from), (1.0, to)), sups(3.0));
        let (level, on_it) = read(0.4, 0.4);
        let level = mid(level.unwrap());
        for off in [0.4 - 0.4f64.next_down(), 1e-7] {
            for sign in [1.0, -1.0] {
                let (got, work) = read(0.4 - sign * off, 0.4 + sign * off);
                let got = got.unwrap_or_else(|| panic!("{off:e}: no answer"));
                assert!(work <= on_it + 40 * columns.w_panel(), "{off:e}: {work}");
                assert!(
                    (mid(got) - level).abs() <= 3.0 * off + 1e-12,
                    "{off:e}: {got:?}"
                );
            }
        }
        // By a hair of 1e-9, charged on the one panel it is asked in.
        let arc = line((0.1, 0.4 - 1e-9), (0.9, 0.4 + 1e-9));
        let own = |row: &[f64]| row.iter().map(|&x| pt(x)).collect::<Vec<_>>();
        let span = Span::of(&own(&arc.u), &own(&arc.v));
        let width = |sup_f| match columns.panel(&span, (0.5, 0.5), (sup_f, 1.0)) {
            Some(Panel::Read(value, _)) => value.width(),
            _ => panic!("the line is read on the knot"),
        };
        assert!(
            width(3.0) - width(0.0) >= 2.0 * 0.8 * 1e-9 * 3.0,
            "the strip"
        );
    }

    /// **An arc between two knots a hair apart is read as one off them**: it
    /// leans from `v = 0.4` and a third of 5e-14 to two thirds, so that where it
    /// is in the cell is known to a hundredth of it; and another goes from under
    /// both knots to over both. What lies below the cell stands still over the
    /// hair. Red where it is summed through the basis in `y`.
    #[test]
    fn an_arc_between_two_knots_a_hair_apart_is_read_as_one_off_them() {
        let hair = 5e-14;
        let (ku, kv, mut control, weights) = bent([1.0, 3.0], &[0.4, 0.4 + hair]);
        // Smooth over the hair, where `bent` takes a step for each knot.
        for p in &mut control {
            p[2] = pt(1.0) + pt(0.3) * p[0] * p[1];
        }
        let net = patch(&ku, &kv, &control, &weights);
        let columns = Columns::of(&net).unwrap();
        let mut panels = 0;
        let between = line((0.0, 0.4 + hair / 3.0), (1.0, 0.4 + hair / 1.5));
        // In the cell between them, and not on a line beside it.
        let strip = Sups {
            reach: 3.0,
            f: f64::INFINITY,
        };
        let got = columns.read(&between, strip, &mut panels).unwrap();
        assert!(got.width() <= 1e-12, "between: {got:?}");
        let over = line((0.0, 0.2), (1.0, 0.7));
        let got = columns.along(&over, sups(3.0)).0.unwrap();
        assert!(got.width() <= 1e-11, "over both: {got:?}");
    }

    /// **The stretch across a line of the chart is charged**: a line that
    /// crosses the knot `v = 0.4` at three sevenths of its length, which no
    /// halving reaches, on a patch of one weight, whose panels leave next to
    /// nothing. The stretch is as long as `reach` lets it be, so at a `reach`
    /// of 10¹⁰ its charge is most of the width. Red where it is not charged.
    #[test]
    fn a_stretch_across_a_knot_line_is_charged() {
        let (ku, kv, control, weights) = bent([1.0, 1.0], &[0.4]);
        let net = patch(&ku, &kv, &control, &weights);
        let columns = Columns::of(&net).unwrap();
        let width = |v: (f64, f64)| {
            let arc = line((0.0, v.0), (1.0, v.1));
            columns.along(&arc, sups(1e10)).0.unwrap().width()
        };
        let (across, beside) = (width((0.1, 0.8)), width((0.1, 0.3)));
        assert!(across > 1e-6 && beside < 1e-9, "{across:e} and {beside:e}");
    }

    /// `∫ v du` along the curve of Bernstein rows, exactly but for rounding.
    fn under(u: &[f64], v: &[f64]) -> f64 {
        let n = 4000;
        let value = |row: &[f64], s: f64| {
            let mut c = row.to_vec();
            while c.len() > 1 {
                c = c.windows(2).map(|w| w[0] + (w[1] - w[0]) * s).collect();
            }
            c[0]
        };
        // Simpson's rule on `v` by `u`'s steps.
        (0..n)
            .map(|k| {
                let at = |x: f64| (f64::from(k) + x) / f64::from(n);
                let (a, m, b) = (at(0.0), at(0.5), at(1.0));
                let [ua, um, ub] = [a, m, b].map(|s| value(u, s));
                let [va, vm, vb] = [a, m, b].map(|s| value(v, s));
                let (d0, d1) = (4.0 * um - 3.0 * ua - ub, 3.0 * ub - 4.0 * um + ua);
                (va * d0 + 2.0 * vm * (ub - ua) + vb * d1) / 6.0
            })
            .sum()
    }

    /// **What lies between a piece and its arc is bounded**: the difference of
    /// their `∫ v du`, less the ends' connectors, on cubics of three and four
    /// spans, bent by down to 1e-9; and a piece of one span is its arc, and no
    /// other is said to be. Red where a term of the bound is dropped, where the
    /// arc's control points are read at other knots, and where what a finer
    /// piece would narrow is called rounding.
    #[test]
    fn an_arcs_bound_holds_what_lies_beside_it() {
        for spans in [1usize, 3, 4] {
            #[allow(clippy::cast_precision_loss)]
            let inner: Vec<f64> = (1..spans)
                .map(|i| (i as f64 / spans as f64).powf(1.3))
                .collect();
            let mut knots = vec![0.0; 4];
            knots.extend(&inner);
            knots.extend([1.0; 4]);
            let kv = KnotVector::clamped(knots.clone(), 3).unwrap();
            for bend in [1e-9, 1e-6, 0.02, 0.3] {
                #[allow(clippy::cast_precision_loss)]
                let control: Vec<(f64, f64)> = (0..spans + 3)
                    .map(|i| {
                        let x = i as f64 / (spans + 2) as f64;
                        (x + bend * (5.0 * x).sin(), 0.4 + bend * (9.0 * x).cos())
                    })
                    .collect();
                let held: Vec<_> = control.iter().map(|&(u, v)| (pt(u), pt(v))).collect();
                let arc = Arc::beside(&knots, &held).unwrap();
                let axis = |of: fn(&(f64, f64)) -> f64| {
                    let row: Vec<Interval> = control.iter().map(|p| pt(of(p))).collect();
                    let spans = kv.with_coeffs(&row).unwrap().bernstein_spans(&[]);
                    let rows = spans.spans().iter();
                    rows.map(|r| r.iter().map(|&x| mid(x)).collect::<Vec<_>>())
                        .collect::<Vec<_>>()
                };
                let own: f64 = (axis(|p| p.0).iter().zip(&axis(|p| p.1)))
                    .map(|(u, v)| under(u, v))
                    .sum();
                let off = (own - under(&arc.u, &arc.v)).abs();
                let what = format!("{spans} spans, bend {bend}: {off:e} in {:e}", arc.beside);
                assert!(off <= arc.beside + 1e-14, "{what}");
                assert!(spans > 1 || arc.beside <= 1e-14, "{what}");
                assert_eq!(arc.rounding, spans == 1, "{what}");
            }
        }
    }
}
