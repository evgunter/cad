//! **A strip of a chart read along `u` once**: `∫∫ f` over a part of a `u`
//! span and a column in `v`, where the weights stand still along `v`. The
//! trimmed lane reads the flux under a rim with it, and the rectangle lane
//! the flux of a cell.
//!
//! With `f = N/w³` and `w` a function of `u` alone, the inner integral
//! `∫ N ds` over the column is a polynomial of `u` on each span. Its
//! Bernstein row is formed by products of the chart's own rows
//! ([`strip_rows`]) and integrated over `w³` by its series
//! ([`series::integral`]). So the reading is the same at every round, and
//! what it is wide by is the rows' rounding.

use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;
use geom_core::spline::blossom::restrict_segment;
use geom_core::spline::derivative::row_product;

use super::net::{Collapse, PatchGrid};
use super::series;
use crate::props::bracket::pt;

/// **The grids a strip is read off**: a polynomial chart's own, or a
/// quotient's homogeneous ones and its weights.
pub(super) struct Strip<'g> {
    /// `S`, or `A = w·P`.
    pub(super) position: &'g PatchGrid,
    /// Its `v` partial, `None` where it is zero.
    pub(super) slope_v: Option<&'g PatchGrid>,
    /// The weight net, constant along `v`, and a `v` to read it at; `None`
    /// on a polynomial chart.
    pub(super) weight: Option<(&'g PatchGrid, f64)>,
}

impl Strip<'_> {
    /// `∫∫ N/w³` over each of `parts`, which are the `u` spans of `whole` cut
    /// to what is asked, and the `legs` of a column in `v`, each `(lo, hi,
    /// locator)` inside one `v` span. `nc` is a closed rule that is exact on
    /// `N` along `v`. `None` where the rows do not certify or a series does
    /// not settle; the panels it reads are counted in `panels` either way.
    pub(super) fn integrals(
        &self,
        (whole, parts): ((f64, f64), &[SpanPart]),
        nc: &[Interval],
        legs: impl Iterator<Item = (Interval, Interval, f64)>,
        panels: &mut usize,
    ) -> Option<Vec<Interval>> {
        let g = strip_rows((self.position, self.slope_v), (whole, parts), nc, legs)?;
        let w = match self.weight {
            None => vec![vec![Interval::one()]; parts.len()],
            Some((w, v)) => {
                let [w, ..] = w.rows_along_u(Collapse::At(v), whole)?;
                w.iter().zip(parts).map(|(w, s)| s.cut(w)).collect()
            }
        };
        if g.len() != parts.len() || w.len() != parts.len() {
            return None;
        }
        g.iter()
            .zip(&w)
            .map(|(g, w)| series::integral(g, w, panels))
            .collect()
    }
}

/// The `[lo, hi]` cell of a breakpoint list containing `t` (clamped to
/// the ends): the cell whose polynomial the rules evaluate.
pub(super) fn cell_of(breaks: &[f64], t: f64) -> (f64, f64) {
    for w in breaks.windows(2) {
        if w[1] > w[0] && t < w[1] {
            return (w[0], w[1]);
        }
    }
    let n = breaks.len();
    (breaks[n - 2], breaks[n - 1])
}

/// A part of one `u` span of the chart, and that span.
pub(super) struct SpanPart {
    pub(super) span: (f64, f64),
    pub(super) part: (f64, f64),
}

impl SpanPart {
    /// A Bernstein row on the span, cut to the part; the row itself where
    /// the part is the whole.
    fn cut(&self, row: &[Interval]) -> Vec<Interval> {
        restrict_segment(row, self.span, self.part)
    }

    /// The part's share of the span.
    fn share(&self) -> Interval {
        (pt(self.part.1) - pt(self.part.0)) / (pt(self.span.1) - pt(self.span.0))
    }
}

/// **`∫ N ds` over the `legs` of a column in `v`, along `u`, as Bernstein
/// rows**: on each of `parts`,
/// the row over `ξ ∈ [0, 1]` of `∫ ⟨A, A_ξ×A_v⟩ ds`, which is the integral of
/// `⟨A, A_u×A_v⟩` once more in `u`'s own measure (`A_ξ dξ = A_u du`).
/// `[A, A_v]` are read at the exact inner rule's nodes, each as rows along
/// the `u` spans of `whole`; and a product of rows is a row of positive
/// weights, so a high degree loses no digits to cancellation here.
///
/// `A_ξ`'s row is `A`'s differences **over the whole span, and only then cut
/// to the part**, times the part's share of the span: so what a short chord
/// reads is as small as it is short, its rounding with it.
fn strip_rows(
    (s, sv): (&PatchGrid, Option<&PatchGrid>),
    (whole, parts): ((f64, f64), &[SpanPart]),
    wv: &[Interval],
    legs: impl Iterator<Item = (Interval, Interval, f64)>,
) -> Option<Vec<Vec<Interval>>> {
    let mv = wv.len() - 1;
    let mut out: Vec<Vec<Interval>> = Vec::new();
    for (lo, hi, locator) in legs {
        let sc = hi - lo;
        for (k, wv_k) in wv.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let v_k = lo + sc * (pt(k as f64) / pt(mv as f64));
            let at = Collapse::AtSpan {
                mid: locator,
                t: &v_k,
            };
            let a = s.rows_along_u(at, whole)?;
            if a[0].len() != parts.len() {
                return None;
            }
            if out.is_empty() {
                let p = a[0].first()?.len() - 1;
                out = vec![vec![Interval::zero(); 3 * p]; parts.len()];
            }
            // A chart with no `A_v` has no area, and its rows stay zero.
            let Some(sv) = sv else { continue };
            let av = sv.rows_along_u(at, whole)?;
            for ((j, sum), part) in out.iter_mut().enumerate().zip(parts) {
                let slope = [0, 1, 2].map(|c: usize| part.cut(&differences(&a[c][j])));
                let of = |rows: &[Vec<Vec<Interval>>; 3]| [0, 1, 2].map(|c| part.cut(&rows[c][j]));
                let row = triple(&of(&a), &slope, &of(&av))?;
                let scale = sc * *wv_k * part.share();
                for (x, r) in sum.iter_mut().zip(row) {
                    *x = *x + scale * r;
                }
            }
        }
    }
    Some(out)
}

/// The Bernstein row of the derivative on `[0, 1]` of `row`'s polynomial.
pub(super) fn differences(row: &[Interval]) -> Vec<Interval> {
    #[allow(clippy::cast_precision_loss)]
    let degree = pt((row.len() - 1) as f64);
    row.windows(2).map(|w| (w[1] - w[0]) * degree).collect()
}

/// The Bernstein row of `⟨a, d×b⟩`, three channels of rows each.
fn triple(
    a: &[Vec<Interval>; 3],
    d: &[Vec<Interval>; 3],
    b: &[Vec<Interval>; 3],
) -> Option<Vec<Interval>> {
    let mut out: Option<Vec<Interval>> = None;
    for (k, along) in a.iter().enumerate() {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let (x, y) = (row_product(&d[i], &b[j])?, row_product(&d[j], &b[i])?);
        let cross: Vec<Interval> = x.into_iter().zip(y).map(|(x, y)| x - y).collect();
        let term = row_product(along, &cross)?;
        out = Some(match out {
            None => term,
            Some(sum) => sum.into_iter().zip(term).map(|(s, t)| s + t).collect(),
        });
    }
    out
}
