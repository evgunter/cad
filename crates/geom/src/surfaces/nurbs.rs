//! The tensor-product NURBS surface — the [`crate::surfaces::Surface::Nurbs`]
//! payload (M5 PR 3).
//!
//! Data model, evaluation contract and fixed-association rules are
//! stated once, in [`crate::curves::nurbs`], and hold here **per
//! direction** — that lifting is the whole of what this module
//! inherits, and re-spelling any of it here is the second copy the
//! two halves' merge existed to remove. What follows is the surface's
//! own: the grid layout, the direction-mapped knot algebra, and the
//! window. A [`SurfaceWindow`] borrows the surface and pairs two of
//! its validated spans with the layout that flattens them, so the
//! three `*_in_span` cores live on the window, read that one surface,
//! and index in range by construction — no pairing check, no refusal.
//!
//! # The one door that does not belong here
//!
//! Iso-curve extraction — turning a row of this control net into a
//! curve for an **edge** to carry — is the EdgeDescription layer's,
//! under a placement rule stated and argued in `geom-brep`'s
//! `nurbs_iso` module docs. Read it before adding such a door here.
//!
//! # Grid layout (binding)
//!
//! Control points and weights are **row-major over `u` then `v`**:
//! `index = iu · nv + iv` with `nu = knots_u.control_count()`,
//! `nv = knots_v.control_count()`. Combination is a double ascending
//! pass — outer `iu`, inner `iv`, exactly as written in the evaluator
//! bodies. Inside a span window that layout is [`SurfaceWindow`]'s
//! `base`/`stride` rather than prose: the evaluators walk
//! `row(i) + j`.
//!
//! # Direction-mapped knot algebra
//!
//! The u-direction operations apply the shared curve plans
//! (`geom_core::spline::algebra`) **per v-column** (each column has
//! its own weights, hence its own projective λs; the knot schedule is
//! shared). The v-direction operations are the u-direction ones
//! conjugated by [`NurbsSurface::transposed`] — one implementation,
//! both directions, deterministic.

use geom_core::spline::ProjectiveScalar;
use geom_core::spline::algebra::certainly_positive;
use geom_core::spline::{
    self, KnotAlgebraError, KnotSpan, KnotVector, Knots, Span, SpanLocate, SplineError, Weights,
};
use geom_core::{Bounds, Interval, Point3, Real, Vec3};
use std::sync::{Arc, OnceLock};

use crate::memo::{Table, kept, session_memo};
use crate::net;

mod pieces;

pub use pieces::{Pieces, Reach};

/// The surface bounds' piece schedule per direction (D9: structure,
/// never a decision): [`NurbsSurface::stretch_sup`],
/// [`NurbsSurface::stretch_floor`] and [`NurbsSurface::area_floor`] read
/// each nonempty cell as this many equal pieces along each axis, halved
/// from the cell's quotients ([`geom_core::spline::cell_quotients`]).
///
/// Measured on the written chart nets of `sweep/tests/r2_probe_cert8.rs`
/// (the flat, bowed and sheared rational biquadratic cells, weights
/// steepened to `1.6×`, `4×`, `8×` and `16×`), as the share of the
/// sampled least `‖S_u‖`, `‖S_v‖` and area element each floor reads: one
/// piece per direction reads as little as `0.49` (`‖S_v‖` on the
/// sheared cell at `16×`), two read at least `0.88` on every row, and
/// four gain at most `0.04` more, and less on some rows, at three to
/// four times the cost (in release, about `1 ms` a surface at `f64` and
/// `9 ms` at `Interval`, against `0.3` and `2.2`). The two-piece share
/// is held at `0.85` or more at `4×` and `8×` by `sweep`'s
/// `r2_probe_cert8::probe_rational_charts_enter_at_wide_spreads`, and a
/// single piece's loss on a wide arc by `geom`'s
/// `surfaces/stretch_floor.rs::the_piece_schedule_reaches_a_wide_arc`;
/// the four-piece numbers are this measurement's alone.
// work-bound: unspendable — every piece is read, and the bounds turn on how many: more can read less
const STRETCH_PIECE_SPLITS: usize = 2;

/// The least of `read` over the pieces, poison when the statement
/// refused (`None`) or there is no piece.
fn least_of<T: Real>(
    pieces: Option<&[geom_core::spline::CellQuotients<T>]>,
    read: impl Fn(&geom_core::spline::CellQuotients<T>) -> T,
) -> T {
    pieces
        .and_then(|ps| ps.iter().map(read).reduce(T::min))
        .unwrap_or_else(|| T::from_f64(f64::NAN))
}

/// The point and every partial with `k + l ≤ 2` at one parameter pair.
///
/// This is [`crate::surfaces::Surface::jet`]'s return type for **all
/// six** variants, so read it as a surface jet, not as a NURBS
/// evaluation artifact: the analytic arms fill it directly, with no
/// span and no basis pass involved. It lives in this module because
/// [`NurbsSurface::ders`] — which does fill it from a single
/// span-restricted pass — is where it was born and is still its only
/// producer here.
#[derive(Clone, Copy, Debug)]
pub struct SurfaceJet<T: Real> {
    /// The surface point `S(u, v)`.
    pub point: Point3<T>,
    /// `∂S/∂u`.
    pub du: Vec3<T>,
    /// `∂S/∂v`.
    pub dv: Vec3<T>,
    /// `∂²S/∂u²`.
    pub duu: Vec3<T>,
    /// `∂²S/∂u∂v`.
    pub duv: Vec3<T>,
    /// `∂²S/∂v²`.
    pub dvv: Vec3<T>,
}

/// [`SurfaceJet`] extended to **third** order — the ten partials with
/// `k + l ≤ 3` (M5 PR 7).
///
/// # Why third order exists
///
/// Hoffmann's SSI stepper (§6.2, §6.3.2) is a **third-order** Taylor
/// approximant of the local parameterization, so the ℝ⁴
/// parametric×parametric trace needs `d³/ds³ G(u(s), v(s))`, whose
/// chain rule reaches `∂³S`. Nothing else in the kernel does: this jet
/// is the marcher's substrate, computed once per step.
///
/// The `k + l ≤ 2` entries are computed by **exactly the expressions
/// [`SurfaceWindow::ders_in_span`] uses**, in the same order, so
/// [`SurfaceWindow::ders3_in_span`] and [`SurfaceWindow::ders_in_span`]
/// agree **bit for bit** on their common fields (pinned by test) — a
/// second implementation of the same quantity would otherwise be a
/// silent D9 fork.
#[derive(Clone, Copy, Debug)]
pub struct SurfaceJet3<T: Real> {
    /// The second-order jet: point and all partials with `k + l ≤ 2`.
    pub jet: SurfaceJet<T>,
    /// `∂³S/∂u³`.
    pub duuu: Vec3<T>,
    /// `∂³S/∂u²∂v`.
    pub duuv: Vec3<T>,
    /// `∂³S/∂u∂v²`.
    pub duvv: Vec3<T>,
    /// `∂³S/∂v³`.
    pub dvvv: Vec3<T>,
}

/// The tensor-product control window a span PAIR selects on **one
/// surface**, together with the row-major layout that flattens it —
/// `geom_core`'s [`Span`] one dimension up, and a borrow of the
/// surface exactly as a `Span` is a borrow of its knot vector.
///
/// It carries the surface plus the three quantities the inner loop of
/// evaluation would otherwise re-derive per basis term:
///
/// - the two [`Span`]s, whose `first_control` (`span − p`) was
///   subtracted once at construction — no use site can underflow them;
/// - `base = (span_u − pu)·nv + (span_v − pv)`, the flat index of the
///   window's corner;
/// - `stride = nv`, so a row step is one addition.
///
/// Evaluation then reads `base + i·stride + j` for
/// `(i, j) ∈ [0, pu] × [0, pv]` — the `(pu + 1)·(pv + 1)` sub-block the
/// span pair selects, flattened row-major. Its highest index is
/// `span_u.index()·nv + span_v.index()`, at most `nu·nv − 1`, because
/// both spans are proofs about this surface's own knot vectors and
/// `new` pins `control.len() == nu·nv`. So the reads are in range by
/// construction and the per-basis-term arithmetic carries no guard.
///
/// `Copy`, one reference and four `usize`s wide, allocation-free,
/// built once per evaluation. That is deliberate: PR #447 measured a
/// 2.4–2.8× regression from a window abstraction that allocated per
/// basis term, and this one is shaped so it cannot.
///
/// **Branded to its surface by the borrow, and that closes both
/// pairings at once**: the u-vector, the v-vector and the row-major
/// stride all come from the one `&NurbsSurface`, so a window cannot
/// name spans of one surface's knot vectors beside another's control
/// net. Evaluation lives *here*, on the window
/// ([`SurfaceWindow::eval_in_span`] and its two siblings), rather than
/// on [`NurbsSurface`]: a door taking `(&surface, window)` would have
/// a second surface for the window to disagree with, and a borrow
/// cannot make two live references to different surfaces a type
/// error. With no such parameter there is nothing to disagree.
///
/// **The count relation, stated rather than implied away**: a
/// `NurbsSurface` relates its control net to its two knot vectors by
/// *count* (`control.len() == nu·nv`), checked once at construction —
/// the same relation [`geom_core::spline::KnotVector::with_coeffs`] checks
/// once at its mint. It is what makes every window's `row(i) + j` a
/// construction fact; the pairing itself is closed by the borrow, here
/// as there.
#[derive(Clone, Copy)]
pub struct SurfaceWindow<'a, T: Real> {
    surface: &'a NurbsSurface<T>,
    span_u: KnotSpan<'a, T>,
    span_v: KnotSpan<'a, T>,
    base: usize,
    stride: usize,
}

/// Equality is address equality on the surface, plus the two spans
/// (themselves address-equal on their vectors): a window is a proof
/// about *that* net, and `NurbsSurface` is not [`Eq`] — its data is
/// held in a scalar that has no equality — so a by-value derive is not
/// available either.
/// The borrow is printed as an ADDRESS, never followed. A derived
/// `Debug` would dump the whole control net, both knot vectors and the
/// weights through the reference at every `{:?}`.
///
/// **Both walks destructure `Self` exhaustively**, so a field added to
/// the declaration is an E0027 unbound-pattern error rather than a
/// value silently outside equality and outside the dump. `base` and
/// `stride` are fixed at the mint by the surface and the two spans,
/// and both walks carry them anyway: they are what every `row(i) + j`
/// reads, so a window that disagreed on either is a different proof
/// and says so.
impl<T: Real> core::fmt::Debug for SurfaceWindow<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            surface,
            span_u,
            span_v,
            base,
            stride,
        } = self;
        f.debug_struct("SurfaceWindow")
            .field("surface", &core::ptr::from_ref(*surface))
            .field("span_u", &span_u.span())
            .field("span_v", &span_v.span())
            .field("base", base)
            .field("stride", stride)
            .finish()
    }
}

impl<T: Real> PartialEq for SurfaceWindow<'_, T> {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            surface,
            span_u,
            span_v,
            base,
            stride,
        } = self;
        let Self {
            surface: other_surface,
            span_u: other_span_u,
            span_v: other_span_v,
            base: other_base,
            stride: other_stride,
        } = other;
        core::ptr::eq(*surface, *other_surface)
            && span_u.span() == other_span_u.span()
            && span_v.span() == other_span_v.span()
            && base == other_base
            && stride == other_stride
    }
}

impl<T: Real> Eq for SurfaceWindow<'_, T> {}

impl<'a, T: Real> SurfaceWindow<'a, T> {
    /// The surface this window names — the one every door here reads
    /// its knots, control points and weights from.
    pub fn surface(self) -> &'a NurbsSurface<T> {
        self.surface
    }

    /// The u-direction span.
    pub fn span_u(self) -> Span<'a> {
        self.span_u.span()
    }

    /// The v-direction span.
    pub fn span_v(self) -> Span<'a> {
        self.span_v.span()
    }

    /// The row-major stride — the v control count of this window's
    /// surface.
    pub fn stride(self) -> usize {
        self.stride
    }

    /// The flat index of the window's corner control point,
    /// `(span_u − pu)·stride + (span_v − pv)`.
    pub fn base(self) -> usize {
        self.base
    }

    /// The flat index at which window row `i` starts —
    /// `base + i·stride`. Evaluation hoists this out of its inner
    /// loop, so the inner loop is `row(i) + j`: one addition, no
    /// multiply, and no subtraction anywhere.
    pub fn row(self, i: usize) -> usize {
        self.base + i * self.stride
    }

    /// Whether control point `(iu, iv)` (grid coordinates) is one of
    /// the `(pu + 1)·(pv + 1)` the window names.
    pub fn contains(self, iu: usize, iv: usize) -> bool {
        self.span_u().window().contains(&iu) && self.span_v().window().contains(&iv)
    }
}

impl<T: Real> SurfaceWindow<'_, T> {
    /// The point at `(u, v)` in the given control window — the generic
    /// core (span contract and garbage-out as the curve core). Double
    /// ascending pass (outer `iu`, inner `iv`), then one division per
    /// coordinate.
    ///
    /// **Total, with no refusal.** The basis rows come from this
    /// window's own two spans and the net from the surface those spans
    /// index, so `row(i) + j` is inside the net by construction and
    /// there is no foreign window for a guard to catch. Garbage-in on
    /// the PARAMETERS still gives garbage-out (the polynomial
    /// extension of the window's patch), unchanged.
    pub fn eval_in_span(self, u: T, v: T) -> Point3<T> {
        let bu = spline::basis::basis_funs_in(self.span_u, u);
        let bv = spline::basis::basis_funs_in(self.span_v, v);
        let (mut x, mut y, mut z, mut w) = (T::zero(), T::zero(), T::zero(), T::zero());
        for (i, bui) in bu.iter().enumerate() {
            // Indexed off the window base, deliberately: the basis row
            // length and the window length are two derivations of the
            // same degree — the window's spans and the surface's
            // knot vectors are one structure — and if they ever
            // disagree indexing PANICS where a `zip` would
            // silently drop control points and return a plausible wrong
            // point (D4; PR #447's reverted revision).
            let row = self.row(i);
            for (j, bvj) in bv.iter().enumerate() {
                let idx = row + j;
                let cw = (*bui * *bvj) * self.surface.weights.values()[idx];
                let pt = self.surface.control[idx];
                x = x + cw * pt.x;
                y = y + cw * pt.y;
                z = z + cw * pt.z;
                w = w + cw;
            }
        }
        Point3::new(x / w, y / w, z / w)
    }

    /// Point plus first and second partials at `(u, v)` in the given
    /// control window — one homogeneous tensor pass (basis orders 0..=2
    /// in each direction), then the rational corrections exactly as
    /// written: `S = A₀₀/w₀₀`, `S_u = (A₁₀ − S·w₁₀)/w₀₀` (v symmetric),
    /// `S_uu = (A₂₀ − S·w₂₀ − S_u·w₁₀·2)/w₀₀` (v symmetric),
    /// `S_uv = (A₁₁ − S·w₁₁ − S_u·w₀₁ − S_v·w₁₀)/w₀₀`.
    ///
    /// Same totality contract as [`Self::eval_in_span`]: no refusal,
    /// garbage-out on the parameters only.
    pub fn ders_in_span(self, u: T, v: T) -> SurfaceJet<T> {
        let du = spline::basis::ders_basis_funs_in(self.span_u, u, 2);
        let dv = spline::basis::ders_basis_funs_in(self.span_v, v, 2);
        // Homogeneous partials A_kl for the six (k, l) with k + l ≤ 2,
        // indexed [k][l]; each lane accumulated in the double
        // ascending pass.
        let mut ax = [[T::zero(); 3]; 3];
        let mut ay = [[T::zero(); 3]; 3];
        let mut az = [[T::zero(); 3]; 3];
        let mut aw = [[T::zero(); 3]; 3];
        for (i, _) in du[0].iter().enumerate() {
            // Indexed off the window base — see `eval_in_span`'s note
            // on why this loop is not a `zip`.
            let row = self.row(i);
            for (j, _) in dv[0].iter().enumerate() {
                let idx = row + j;
                let wf = self.surface.weights.values()[idx];
                let pt = self.surface.control[idx];
                for k in 0..3usize {
                    for l in 0..3usize {
                        if k + l > 2 {
                            continue;
                        }
                        let cw = (du[k][i] * dv[l][j]) * wf;
                        ax[k][l] = ax[k][l] + cw * pt.x;
                        ay[k][l] = ay[k][l] + cw * pt.y;
                        az[k][l] = az[k][l] + cw * pt.z;
                        aw[k][l] = aw[k][l] + cw;
                    }
                }
            }
        }
        let two = T::from_f64(2.0);
        let w00 = aw[0][0];
        let s = Point3::new(ax[0][0] / w00, ay[0][0] / w00, az[0][0] / w00);
        let sv3 = Vec3::new(s.x, s.y, s.z);
        let s_u = (Vec3::new(ax[1][0], ay[1][0], az[1][0]) - sv3 * aw[1][0]) / w00;
        let s_v = (Vec3::new(ax[0][1], ay[0][1], az[0][1]) - sv3 * aw[0][1]) / w00;
        let s_uu =
            (Vec3::new(ax[2][0], ay[2][0], az[2][0]) - sv3 * aw[2][0] - s_u * (aw[1][0] * two))
                / w00;
        let s_vv =
            (Vec3::new(ax[0][2], ay[0][2], az[0][2]) - sv3 * aw[0][2] - s_v * (aw[0][1] * two))
                / w00;
        let s_uv = (Vec3::new(ax[1][1], ay[1][1], az[1][1])
            - sv3 * aw[1][1]
            - s_u * aw[0][1]
            - s_v * aw[1][0])
            / w00;
        SurfaceJet {
            point: s,
            du: s_u,
            dv: s_v,
            duu: s_uu,
            duv: s_uv,
            dvv: s_vv,
        }
    }

    /// Point plus **all partials with `k + l ≤ 3`** at `(u, v)` in the
    /// given control window — one homogeneous tensor pass (basis orders
    /// `0..=3` in each direction), then the rational corrections.
    ///
    /// The `k + l ≤ 2` block is written **character for character** as
    /// in [`Self::ders_in_span`] so the two agree bit for bit
    /// (D9; pinned by test). The four third-order corrections are the
    /// Book's general rational-derivative recursion (Eq. 4.20 /
    /// A4.4) specialized and written out — each subtraction in a fixed
    /// ascending order:
    ///
    /// ```text
    /// S30 = (A30 − 3·w10·S20 − 3·w20·S10 −   w30·S00) / w00
    /// S21 = (A21 − 2·w10·S11 −   w20·S01 −   w01·S20 − 2·w11·S10 − w21·S00) / w00
    /// S12 = (A12 − 2·w01·S11 −   w02·S10 −   w10·S02 − 2·w11·S01 − w12·S00) / w00
    /// S03 = (A03 − 3·w01·S02 − 3·w02·S01 −   w03·S00) / w00
    /// ```
    pub fn ders3_in_span(self, u: T, v: T) -> SurfaceJet3<T> {
        let du = spline::basis::ders_basis_funs_in(self.span_u, u, 3);
        let dv = spline::basis::ders_basis_funs_in(self.span_v, v, 3);
        // Homogeneous partials A_kl for the ten (k, l) with k + l ≤ 3,
        // indexed [k][l]; each lane accumulated in the double
        // ascending pass (the second-order pass's shape, one order up).
        let mut ax = [[T::zero(); 4]; 4];
        let mut ay = [[T::zero(); 4]; 4];
        let mut az = [[T::zero(); 4]; 4];
        let mut aw = [[T::zero(); 4]; 4];
        for (i, _) in du[0].iter().enumerate() {
            // Indexed off the window base — see `eval_in_span`'s note
            // on why this loop is not a `zip`.
            let row = self.row(i);
            for (j, _) in dv[0].iter().enumerate() {
                let idx = row + j;
                let wf = self.surface.weights.values()[idx];
                let pt = self.surface.control[idx];
                for k in 0..4usize {
                    for l in 0..4usize {
                        if k + l > 3 {
                            continue;
                        }
                        let cw = (du[k][i] * dv[l][j]) * wf;
                        ax[k][l] = ax[k][l] + cw * pt.x;
                        ay[k][l] = ay[k][l] + cw * pt.y;
                        az[k][l] = az[k][l] + cw * pt.z;
                        aw[k][l] = aw[k][l] + cw;
                    }
                }
            }
        }
        let two = T::from_f64(2.0);
        let three = T::from_f64(3.0);
        let w00 = aw[0][0];
        // ---- k + l ≤ 2: verbatim `ders_in_span`, for bit-identity ----
        let s = Point3::new(ax[0][0] / w00, ay[0][0] / w00, az[0][0] / w00);
        let sv3 = Vec3::new(s.x, s.y, s.z);
        let s_u = (Vec3::new(ax[1][0], ay[1][0], az[1][0]) - sv3 * aw[1][0]) / w00;
        let s_v = (Vec3::new(ax[0][1], ay[0][1], az[0][1]) - sv3 * aw[0][1]) / w00;
        let s_uu =
            (Vec3::new(ax[2][0], ay[2][0], az[2][0]) - sv3 * aw[2][0] - s_u * (aw[1][0] * two))
                / w00;
        let s_vv =
            (Vec3::new(ax[0][2], ay[0][2], az[0][2]) - sv3 * aw[0][2] - s_v * (aw[0][1] * two))
                / w00;
        let s_uv = (Vec3::new(ax[1][1], ay[1][1], az[1][1])
            - sv3 * aw[1][1]
            - s_u * aw[0][1]
            - s_v * aw[1][0])
            / w00;
        // ---- k + l = 3 ----
        let s_uuu = (Vec3::new(ax[3][0], ay[3][0], az[3][0])
            - s_uu * (aw[1][0] * three)
            - s_u * (aw[2][0] * three)
            - sv3 * aw[3][0])
            / w00;
        let s_uuv = (Vec3::new(ax[2][1], ay[2][1], az[2][1])
            - s_uv * (aw[1][0] * two)
            - s_v * aw[2][0]
            - s_uu * aw[0][1]
            - s_u * (aw[1][1] * two)
            - sv3 * aw[2][1])
            / w00;
        let s_uvv = (Vec3::new(ax[1][2], ay[1][2], az[1][2])
            - s_uv * (aw[0][1] * two)
            - s_u * aw[0][2]
            - s_vv * aw[1][0]
            - s_v * (aw[1][1] * two)
            - sv3 * aw[1][2])
            / w00;
        let s_vvv = (Vec3::new(ax[0][3], ay[0][3], az[0][3])
            - s_vv * (aw[0][1] * three)
            - s_v * (aw[0][2] * three)
            - sv3 * aw[0][3])
            / w00;
        SurfaceJet3 {
            jet: SurfaceJet {
                point: s,
                du: s_u,
                dv: s_v,
                duu: s_uu,
                duv: s_uv,
                dvv: s_vv,
            },
            duuu: s_uuu,
            duuv: s_uuv,
            duvv: s_uvv,
            dvvv: s_vvv,
        }
    }
}

/// A validated tensor-product NURBS surface (module docs; immutable
/// after construction — every knot-algebra operation returns a new
/// surface).
#[derive(Clone)]
pub struct NurbsSurface<T: Real> {
    knots_u: Knots<T>,
    knots_v: Knots<T>,
    control: Vec<Point3<T>>,
    /// The weights, held in `T` with their value channel
    /// ([`Weights`]; the curve's field of the same name says more).
    weights: Weights<T>,
    /// The directions the net was written with one row of weights along
    /// ([`NurbsSurface::over_one_column`]).
    written: ConstantAlong,
    /// [`NurbsSurface::stretch_sup`], filled on first read outside a
    /// symbolic session; on the same terms as the curve's speed memos
    /// (nothing mutates the fields above after construction).
    stretch: OnceLock<(geom_core::SupSpeed<T>, geom_core::SupSpeed<T>)>,
    /// [`NurbsSurface::stretch_floor`] along `u` and `v`, memoised as
    /// `stretch` is.
    axis_floors: OnceLock<(T, T)>,
    /// [`NurbsSurface::area_floor`], memoised apart: its pieces cost
    /// more than the per-axis floors', which most readers stop at.
    area_floor: OnceLock<T>,
    /// What [`NurbsSurface::with_rect_memo`] keeps; `None` keeps
    /// nothing.
    rects: Option<Arc<RectMemo>>,
}

/// **Along which directions a net's weights are known not to change**: one
/// column was copied to every place along the direction, or each weight is
/// one value with the first in every channel, so a member of the surface
/// takes one weight there. Two equal
/// brackets do not say this, since a member may take two values in them.
/// `false` says nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConstantAlong {
    /// Every row of weights along `u` is one value.
    pub u: bool,
    /// Every row of weights along `v` is one value.
    pub v: bool,
}

impl ConstantAlong {
    /// What a net of `nv` columns shows of its own weights: along a
    /// direction each is one value in every channel, one symbol for one
    /// ([`SpanLocate::same_in_every_channel`]). Weights that are numbers are
    /// compared where they are asked about, and say nothing here.
    fn seen_in<T: SpanLocate>(weights: &Weights<T>, nv: usize) -> Self {
        if weights.is_point() || nv == 0 {
            return Self::default();
        }
        // Indexing justified: the count is `nv` columns' by the caller's
        // check, and `i % nv` and `i - i % nv` are at most `i`.
        let w = weights.values();
        let same = |to: fn(usize, usize) -> usize| {
            (0..w.len()).all(|i| w[i].same_in_every_channel(w[to(i, nv)]))
        };
        Self {
            u: same(|i, nv| i % nv),
            v: same(|i, nv| i - i % nv),
        }
    }

    /// What it says of the same net with `u` and `v` exchanged.
    #[must_use]
    pub const fn transposed(self) -> Self {
        Self {
            u: self.v,
            v: self.u,
        }
    }
}

/// A rectangle's bits, `[u.0, u.1, v.0, v.1]`: a key that two
/// rectangles share only when every bound is the same `f64`.
type RectKey = [u64; 4];

type Jet = (Vec3<Interval>, Vec3<Interval>, Vec3<Interval>);

/// What a memoised chart has read, rectangle by rectangle
/// ([`NurbsSurface::with_rect_memo`]).
#[derive(Default)]
struct RectMemo {
    nets: Table<RectKey, Option<Vec<Point3<Interval>>>>,
    jets: Table<RectKey, Option<Jet>>,
    ders: Table<[u64; 2], SurfaceJet<Interval>>,
    evals: Table<[u64; 2], Point3<Interval>>,
}

fn rect_key(u: (f64, f64), v: (f64, f64)) -> RectKey {
    [u.0.to_bits(), u.1.to_bits(), v.0.to_bits(), v.1.to_bits()]
}

/// The surface's value, without the stretch memo.
impl<T: Real> core::fmt::Debug for NurbsSurface<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            knots_u,
            knots_v,
            control,
            weights,
            written: _,
            stretch: _,
            axis_floors: _,
            area_floor: _,
            rects: _,
        } = self;
        f.debug_struct("NurbsSurface")
            .field("knots_u", knots_u)
            .field("knots_v", knots_v)
            .field("control", control)
            .field("weights", weights)
            .finish()
    }
}

impl<T: SpanLocate> NurbsSurface<T> {
    /// Validated construction: `control.len()` must equal
    /// `knots_u.control_count() · knots_v.control_count()` (row-major
    /// layout, module docs), every breakpoint is one point
    /// ([`SplineError::CarrierKnotNotAPoint`]), weights match, and each is
    /// strictly positive and finite for every value it stands for
    /// ([`Weights::new`]). Knots
    /// and weights are held in `T` (at `f64` a [`KnotVector`]
    /// converts), as [`crate::curves::NurbsCurve3::new`] holds them.
    ///
    /// # Errors
    ///
    /// [`SplineError`] naming the exact violation.
    pub fn new(
        knots_u: impl Into<Knots<T>>,
        knots_v: impl Into<Knots<T>>,
        control: Vec<Point3<T>>,
        weights: Vec<T>,
    ) -> Result<Self, SplineError> {
        let (knots_u, knots_v) = (knots_u.into(), knots_v.into());
        net::carrier_knots(&knots_u)?;
        net::carrier_knots(&knots_v)?;
        let nv = knots_v.structure().control_count();
        let expected = knots_u.structure().control_count() * nv;
        let weights = net::certified_net_weights(expected, control.len(), weights)?;
        Ok(Self {
            knots_u,
            knots_v,
            control,
            written: ConstantAlong::seen_in(&weights, nv),
            weights,
            stretch: OnceLock::new(),
            axis_floors: OnceLock::new(),
            area_floor: OnceLock::new(),
            rects: None,
        })
    }

    /// **A surface over one column of weights**: `column[iu]` is the weight
    /// of every control of row `iu`, whatever `iv`, and is written there
    /// once for all, so the weights do not change along `v` for any member,
    /// also where they are intervals
    /// ([`Self::weights_constant`]). The rest is [`Self::new`]'s.
    ///
    /// # Errors
    ///
    /// [`Self::new`]'s.
    pub fn over_one_column(
        knots_u: impl Into<Knots<T>>,
        knots_v: impl Into<Knots<T>>,
        control: Vec<Point3<T>>,
        column: &[T],
    ) -> Result<Self, SplineError> {
        let knots_v = knots_v.into();
        let nv = knots_v.structure().control_count();
        let weights = column
            .iter()
            .flat_map(|&w| core::iter::repeat_n(w, nv))
            .collect();
        let mut made = Self::new(knots_u, knots_v, control, weights)?;
        made.written.v = true;
        Ok(made)
    }

    /// **Whether this patch is polynomial**: the one plain constant
    /// every weight is, or `None` ([`Weights::constant`];
    /// [`geom_core::spline::constant_weight`] says why `Some(c)` is the
    /// tensor polynomial on [`Self::control`] for every `c`).
    pub fn constant_weight(&self) -> Option<f64> {
        self.weights.constant()
    }
}

impl NurbsSurface<f64> {
    /// The weights, same layout as [`NurbsSurface::control`]. At any other
    /// scalar they are [`Self::held_weights`].
    pub fn weights(&self) -> &[f64] {
        self.weights.values()
    }
}

impl<T: Real> NurbsSurface<T> {
    /// Certified **upper** bounds on `‖S_u‖` and `‖S_v‖` over the whole
    /// domain, in m/param: the max over the [`STRETCH_PIECE_SPLITS`]²
    /// pieces of each nonempty cell of
    /// [`geom_core::spline::QuotientPiece::sup_norm`] on `S_u = N_u/W²`
    /// and `S_v` (the `geom_core::spline::derivative` module docs hold
    /// the derivation). At `Interval` certified, at `f64` the same
    /// expression in round-to-nearest; poison where the statement
    /// refuses. Memoised outside a
    /// symbolic session only, as
    /// [`crate::curves::NurbsCurve3::speed_upper_bound`] is.
    pub fn stretch_sup(&self) -> (geom_core::SupSpeed<T>, geom_core::SupSpeed<T>) {
        session_memo(&self.stretch, || {
            let pieces = self.pieces(false);
            let side = |read: fn(&geom_core::spline::CellQuotients<T>) -> T| {
                geom_core::SupSpeed::new(
                    pieces
                        .as_ref()
                        .and_then(|ps| ps.iter().map(read).reduce(T::max))
                        .unwrap_or_else(|| T::from_f64(f64::NAN)),
                )
            };
            (side(|c| c.u.sup_norm()), side(|c| c.v.sup_norm()))
        })
    }

    /// **Upper bounds on `‖S_u‖` and `‖S_v‖` over the whole domain, read off
    /// the control net alone**, at one pass over it, where
    /// [`Self::stretch_sup`] forms a product a cell. It is the looser, by a
    /// factor with no bound that grows with the weights' spread and with the
    /// net's extent over its own steps. For a reader that multiplies it by a
    /// rounding, and by no more: every other reads the one quotient bound
    /// ([`geom_core::spline::derivative`]). At `Interval`
    /// certified, at `f64` the same expression in round-to-nearest. Not
    /// kept: a second reading passes over the net again.
    ///
    /// About a point `c`, `S − c = A/W` with `A = Σ N·w(P − c)`, so
    /// `S_u = (A_u − (S − c)·W_u)/W`. `S` is in the hull of the control
    /// points, `W` is at least the least weight, and `A_u` and `W_u` are
    /// combinations of their derivative nets' entries, none past the
    /// greatest: hence
    ///
    /// ```text
    /// ‖S_u‖ ≤ (max ‖ΔA_i‖ + max ‖P − c‖ · max |ΔW_i|) / min w
    /// ```
    ///
    /// over the pairs `i` along `u`. `c` is the first control point.
    #[must_use]
    pub fn stretch_sup_of_net(&self) -> (geom_core::SupSpeed<T>, geom_core::SupSpeed<T>) {
        let (nu, nv) = self.control_counts();
        let (w, c) = (self.weights.values(), self.control[0]);
        let from = |k: usize| self.control[k] - c;
        let reach = (0..nu * nv).fold(T::zero(), |far, k| far.max(from(k).norm()));
        let least = (w.iter().copied().reduce(T::min)).unwrap_or_else(|| T::from_f64(f64::NAN));
        // `across` lines of controls along the axis, `line_step` apart, each
        // of controls `step` apart.
        let side = |knots: &Knots<T>, step: usize, across: usize, line_step: usize| {
            let (of, held) = (knots.structure(), knots.values());
            let p = of.degree();
            let (mut slope, mut weight) = (T::zero(), T::zero());
            for i in 0..of.control_count() - 1 {
                let scale =
                    geom_core::spline::span_derivative_scale(p, held[i + 1], held[i + p + 1]);
                for line in 0..across {
                    let k = i * step + line * line_step;
                    let (a, b) = (k, k + step);
                    slope = slope.max((from(b) * w[b] - from(a) * w[a]).norm() * scale);
                    weight = weight.max((w[b] - w[a]).abs() * scale);
                }
            }
            (slope + reach * weight) / least
        };
        (
            geom_core::SupSpeed::new(side(&self.knots_u, nv, nv, 1)),
            geom_core::SupSpeed::new(side(&self.knots_v, 1, nu, nv)),
        )
    }

    /// A lower bound on `‖S_u‖` (`along_u`) or `‖S_v‖` over the whole
    /// domain, signed: the min over the pieces of
    /// [`geom_core::spline::QuotientPiece::inf_norm`], each piece's
    /// coefficient ratios projected on their own numerator's sum, so
    /// every piece reads along its own direction. Clamped at zero it
    /// floors the norm; poison where a piece's numerator sums to zero
    /// or the statement refuses. Memoised as [`Self::stretch_sup`] is.
    pub fn stretch_floor(&self, along_u: bool) -> T {
        let (u, v) = session_memo(&self.axis_floors, || {
            let pieces = self.pieces(false);
            let least = |read: fn(&geom_core::spline::CellQuotients<T>) -> T| {
                least_of(pieces.as_deref(), read)
            };
            (least(|c| c.u.inf_norm()), least(|c| c.v.inf_norm()))
        });
        if along_u { u } else { v }
    }

    /// A lower bound on the area element `‖S_u × S_v‖` over the whole
    /// domain, signed: [`Self::stretch_floor`]'s reading of
    /// `S_u × S_v = M̃/W³`; poison as there. Memoised as
    /// [`Self::stretch_sup`] is.
    pub fn area_floor(&self) -> T {
        session_memo(&self.area_floor, || {
            least_of(self.pieces(true).as_deref(), |c| {
                c.area
                    .as_ref()
                    .map_or_else(|| T::from_f64(f64::NAN), |a| a.inf_norm())
            })
        })
    }

    /// The first-order quotients on every piece
    /// ([`geom_core::spline::stretch_pieces`]), with the area element
    /// when `area`.
    fn pieces(&self, area: bool) -> Option<Vec<geom_core::spline::CellQuotients<T>>> {
        geom_core::spline::stretch_pieces(
            (&self.knots_u, &self.knots_v),
            &self.point_rows(),
            self.weights.values(),
            (STRETCH_PIECE_SPLITS, STRETCH_PIECE_SPLITS),
            area,
        )
    }

    fn point_rows(&self) -> Vec<[T; 3]> {
        self.control.iter().map(|p| [p.x, p.y, p.z]).collect()
    }

    /// **C6's interim**: the u-direction `f64` knot vector, where
    /// every held knot is a point ([`Knots::structure_f64_interim`]).
    /// Counted by `scripts/gates/knots-f64-interim.sh`; it goes in C6's
    /// S5.
    #[track_caller]
    pub fn knots_u_f64_interim(&self) -> &KnotVector {
        self.knots_u.structure_f64_interim()
    }

    /// **C6's interim**: the v-direction `f64` knot vector, where
    /// every held knot is a point ([`Knots::structure_f64_interim`]).
    /// Counted by `scripts/gates/knots-f64-interim.sh`; it goes in C6's
    /// S5.
    #[track_caller]
    pub fn knots_v_f64_interim(&self) -> &KnotVector {
        self.knots_v.structure_f64_interim()
    }

    /// The u-direction knots held in `T`.
    pub fn knot_values_u(&self) -> &Knots<T> {
        &self.knots_u
    }

    /// The v-direction knots held in `T`.
    pub fn knot_values_v(&self) -> &Knots<T> {
        &self.knots_v
    }

    /// The control net, row-major (`iu · nv + iv` — module docs).
    pub fn control(&self) -> &[Point3<T>] {
        &self.control
    }

    /// Is every control point a finite number, at the scalar's own
    /// finiteness? A net that is not describes nothing: it is corrupt.
    pub fn is_finite(&self) -> bool {
        net::is_finite(&self.control)
    }

    /// **Whether `other` is this surface by value**: one knot structure
    /// per direction, and every knot value, control coordinate and
    /// weight one value by `same`; the memos are not part of it. The
    /// surface form of [`crate::NurbsCurve3::same_values`]'s compare,
    /// one direction more. (`Surface::shares_content_by` answers a net by
    /// its address instead.)
    pub fn same_values(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        let all =
            |a: &[T], b: &[T]| a.len() == b.len() && a.iter().zip(b).all(|(&x, &y)| same(x, y));
        let point =
            |p: &Point3<T>, q: &Point3<T>| same(p.x, q.x) && same(p.y, q.y) && same(p.z, q.z);
        self.knots_u.structure() == other.knots_u.structure()
            && self.knots_v.structure() == other.knots_v.structure()
            && all(self.knots_u.values(), other.knots_u.values())
            && all(self.knots_v.values(), other.knots_v.values())
            && self.control.len() == other.control.len()
            && self
                .control
                .iter()
                .zip(&other.control)
                .all(|(p, q)| point(p, q))
            && all(self.weights.values(), other.weights.values())
    }

    /// The weights held in `T`, same layout as [`NurbsSurface::control`]
    /// ([`crate::NurbsCurve3::held_weights`] says what a reader owes that
    /// compares two of them).
    pub fn held_weights(&self) -> &[T] {
        self.weights.values()
    }

    /// The weights as numbers, where every one is
    /// ([`crate::NurbsCurve3::point_weights`]).
    pub fn point_weights(&self) -> Option<&[f64]> {
        self.weights.as_points()
    }

    /// **Along which of `u` and `v` the weights do not change**, for every
    /// member of the surface: the net was written with one column
    /// ([`Self::over_one_column`]), or every weight is a number and they
    /// compare equal along the direction. `false` where that is not shown,
    /// two equal brackets included.
    pub fn weights_constant(&self) -> ConstantAlong {
        let Some(w) = self.point_weights() else {
            return self.written;
        };
        let (nu, nv) = self.control_counts();
        // Indexing justified: iu < nu, iv < nv (construction).
        let same = |to: fn(usize, usize) -> usize| {
            (0..nu).all(|iu| (0..nv).all(|iv| w[iu * nv + iv] == w[to(iu * nv, iv)]))
        };
        ConstantAlong {
            u: self.written.u || same(|_, iv| iv),
            v: self.written.v || same(|row, _| row),
        }
    }

    /// `(nu, nv)` — control counts per direction.
    pub fn control_counts(&self) -> (usize, usize) {
        (
            self.knots_u.structure().control_count(),
            self.knots_v.structure().control_count(),
        )
    }

    /// Construction from parts whose invariants are ALREADY
    /// established — the door a structural map takes instead of
    /// [`Self::new`]. Both knot vectors are a validated surface's own,
    /// carried verbatim, and `control`/`weights` are that surface's net
    /// and weight vector under one structural map.
    ///
    /// Why that lets `new`'s check be skipped — what a structural map
    /// is (pointwise, a grid permutation, or both), why no shape of it
    /// changes a count or a weight value, and which part of it the
    /// `debug_assert` below cannot check — has ONE home for the whole
    /// crate: `crate::scalar_lift`'s module docs.
    fn from_validated_parts(
        knots_u: Knots<T>,
        knots_v: Knots<T>,
        control: Vec<Point3<T>>,
        (weights, written): (Weights<T>, ConstantAlong),
    ) -> Self {
        let expected = knots_u.structure().control_count() * knots_v.structure().control_count();
        debug_assert!(
            control.len() == expected && weights.len() == control.len(),
            "from_validated_parts: a structural map changed a count \
             (control {}, knots want {}, weights {})",
            control.len(),
            expected,
            weights.len()
        );
        Self {
            knots_u,
            knots_v,
            control,
            weights,
            written,
            stretch: OnceLock::new(),
            axis_floors: OnceLock::new(),
            area_floor: OnceLock::new(),
            rects: None,
        }
    }

    /// **A test's fixture built at `U`**, every number through `f`, by
    /// the walk its record map takes: test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> NurbsSurface<U> {
        self.walk_by(&geom_core::lift::Stated(f))
    }

    /// The same surface read at another scalar by a record walk: every
    /// control coordinate through `walk`, both knot vectors and the
    /// weights by their own record walks, their structure and value
    /// channel carried over. Construction goes through
    /// [`Self::from_validated_parts`], which states why no
    /// re-validation is run. The contract is `NurbsCurve3`'s walk's one
    /// dimension up: the walk keeps every value's point, so a net that
    /// is not finite lifts to one that is not finite
    /// (`crate::scalar_lift`'s module docs).
    ///
    /// `NurbsCurve3`'s walk: crate::curves::NurbsCurve3::the walk
    #[must_use]
    pub(crate) fn walk_by<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> NurbsSurface<W::To> {
        use geom_core::scalar_map::MapScalar;
        NurbsSurface::from_validated_parts(
            self.knots_u.walked(walk),
            self.knots_v.walked(walk),
            self.control.iter().map(|p| p.map(|x| walk.of(x))).collect(),
            (self.weights.walked(walk), self.written),
        )
    }

    /// The same surface with every control point carried through `f`,
    /// the knot vectors and the weights verbatim. Construction goes
    /// through [`Self::from_validated_parts`], which states why no
    /// re-validation is run.
    ///
    /// # What the caller owes
    ///
    /// The result is the POINTWISE IMAGE of this surface — `f(S(u, v))`
    /// at every `(u, v)` — exactly when `f` is **affine**, and nothing
    /// here checks that. Why an affine `f` suffices, and why the
    /// weights are therefore untouched, is the Euclidean-storage
    /// section of [`crate::curves::nurbs`]'s data model, which is the
    /// one home for that rule.
    ///
    /// The consequence worth repeating at the call site: were the net
    /// stored WEIGHTED (`wᵢⱼPᵢⱼ`, homogeneous), this call would be
    /// wrong — an affine map's translation limb has to be scaled by
    /// `wᵢⱼ` there, and applying it unscaled bends the surface. Read
    /// the storage before reaching for this door.
    ///
    /// A non-affine `f` is not refused and not meaningless — it is a
    /// map of the CONTROL NET, whose surface is some other surface —
    /// but it is not this surface's image, and calling it one is the
    /// error this paragraph exists to name.
    #[must_use]
    pub fn map_points(&self, f: impl Fn(Point3<T>) -> Point3<T>) -> Self {
        Self::from_validated_parts(
            self.knots_u.clone(),
            self.knots_v.clone(),
            self.control.iter().map(|p| f(*p)).collect(),
            (self.weights.clone(), self.written),
        )
    }

    /// **This net with its control points rewritten by index**: point
    /// `i` (in the net's `iu · nv + iv` order) becomes `f(i, point)`, the
    /// knots and weights kept. A net of the counts it was read from needs
    /// no validation, as [`Self::map_points`] argues.
    #[must_use]
    pub fn map_points_indexed(&self, f: impl Fn(usize, Point3<T>) -> Point3<T>) -> Self {
        Self::from_validated_parts(
            self.knots_u.clone(),
            self.knots_v.clone(),
            self.control
                .iter()
                .enumerate()
                .map(|(i, p)| f(i, *p))
                .collect(),
            (self.weights.clone(), self.written),
        )
    }

    /// The [`SurfaceWindow`] for a span pair already validated against
    /// THIS surface's own knot vectors — the one primitive
    /// constructor, behind [`Self::window`] and [`Self::window_at`].
    ///
    /// The stride and the surface reference are taken from THIS
    /// surface, never from the caller, so a window can never disagree
    /// with the net it indexes — and since the three doors live on the
    /// window and read it, there is no second surface anywhere for one
    /// to disagree with.
    ///
    /// The **argument order is load-bearing** and nothing checks it: a
    /// `Span` carries no direction, so the two arguments are
    /// interchangeable to the type system and a swap builds a window
    /// that is wrong rather than refused. That obligation is not one a
    /// caller can be handed, which is why this is private: it is
    /// discharged here, at each mint, against the vector each span was
    /// drawn from.
    fn window_of<'a>(
        &'a self,
        span_u: KnotSpan<'a, T>,
        span_v: KnotSpan<'a, T>,
    ) -> SurfaceWindow<'a, T> {
        let stride = self.knots_v_f64_interim().control_count();
        SurfaceWindow {
            surface: self,
            span_u,
            span_v,
            base: span_u.span().first_control() * stride + span_v.span().first_control(),
            stride,
        }
    }

    /// The window at span indices `(span_u, span_v)`, or `None` when
    /// either index is out of range or names an EMPTY span (interior
    /// knot multiplicity). This is the direct replacement for the
    /// `span_is_nonempty` guard followed by an unvalidated index: the
    /// emptiness check and the window construction are one operation.
    pub fn window(&self, span_u: usize, span_v: usize) -> Option<SurfaceWindow<'_, T>> {
        Some(self.window_of(self.knots_u.span(span_u)?, self.knots_v.span(span_v)?))
    }

    /// The window containing parameters `(u, v)`, or `None` when either
    /// is NaN, exactly as [`KnotVector::span_at`] locates each
    /// (out-of-domain clamps to an end span).
    pub fn window_at(&self, u: f64, v: f64) -> Option<SurfaceWindow<'_, T>> {
        self.window(
            self.knots_u_f64_interim().span_at(u)?.index(),
            self.knots_v_f64_interim().span_at(v)?.index(),
        )
    }

    /// **The surface over some of this one's rows**, in the order given, on
    /// knots of their own in `u`: a piece between two knots held at the
    /// degree. What this surface says of its weights along `v`, or along
    /// `u`, holds of any rows of it, and goes with them.
    ///
    /// # Errors
    ///
    /// [`SplineError::ControlCountMismatch`] where a row is past the net or
    /// there are not as many as `knots_u` holds.
    pub fn over_rows(
        &self,
        knots_u: Knots<T>,
        rows: impl IntoIterator<Item = usize>,
    ) -> Result<Self, SplineError>
    where
        T: SpanLocate,
    {
        net::carrier_knots(&knots_u)?;
        let (nu, nv) = self.control_counts();
        let rows: Vec<usize> = rows.into_iter().filter(|&iu| iu < nu).collect();
        let (expected, control) = (knots_u.structure().control_count() * nv, rows.len() * nv);
        if control != expected {
            return Err(SplineError::ControlCountMismatch { control, expected });
        }
        // Indexing justified: iu < nu, iv < nv.
        let order: Vec<usize> = (rows.iter())
            .flat_map(|&iu| (0..nv).map(move |iv| iu * nv + iv))
            .collect();
        Ok(Self::from_validated_parts(
            knots_u,
            self.knots_v.clone(),
            order.iter().map(|&i| self.control[i]).collect(),
            (
                self.weights
                    .selected(order)
                    .unwrap_or_else(|| unreachable!("rows of the net's own")),
                self.written,
            ),
        ))
    }

    /// The transposed surface: `u` and `v` swapped (knot vectors
    /// swapped, grid re-indexed). Involutive; the conjugation that
    /// gives every v-direction knot-algebra op from its u-direction
    /// implementation.
    ///
    /// The re-indexing is a grid permutation and the weights ride it,
    /// so construction goes through [`Self::from_validated_parts`] like
    /// every other structural map here rather than assembling the
    /// fields directly.
    pub fn transposed(&self) -> Self {
        let (nu, nv) = self.control_counts();
        // Indexing justified: iu < nu, iv < nv (construction).
        let order: Vec<usize> = (0..nv)
            .flat_map(|iv| (0..nu).map(move |iu| iu * nv + iv))
            .collect();
        Self::from_validated_parts(
            self.knots_v.clone(),
            self.knots_u.clone(),
            order.iter().map(|&i| self.control[i]).collect(),
            (
                self.weights
                    .selected(order)
                    .unwrap_or_else(|| unreachable!("a grid permutation of the net's own indices")),
                self.written.transposed(),
            ),
        )
    }

    /// The same surface run backwards in `u`, reflected through 0:
    /// `S′(u, v) = S(−u, v)` on `[−hi, −lo]` — the same point set,
    /// walked the other way.
    ///
    /// The net's rows are reversed (`iu ↦ nu − 1 − iu`), the weights go
    /// by the same permutation, and `knots_u` becomes its
    /// [`negated`](Knots::negated) self; `knots_v` is carried verbatim.
    /// Negation does not round, so the map is total and exact at every
    /// scalar: reflection carries each basis function to its mirror
    /// partner, `N^{−K}_{j,p}(u) = N^{K}_{nu−1−j,p}(−u)`, and the two
    /// evaluations are the same rational combination of the same
    /// points. Applied twice it gives a surface equal to the source
    /// under `==`, and bit-identical to it but for a `-0.0` knot of
    /// `knots_u`, which comes back `+0.0` (`0 − (0 − k)`). This is the
    /// policy of [`crate::NurbsCurve3::reversed`], on a surface.
    ///
    /// The chart's domain moves. A reflection that kept it,
    /// `u ↦ lo + hi − u`, would need every `lo + hi − k` exact, which
    /// it is not for most knots (`1 − fl(1/3)`).
    ///
    /// This is the direction the reversal is IMPLEMENTED in, per the
    /// module docs' conjugation rule; [`Self::reversed_v`] is this door
    /// between two transposes, and says what a reversed chart does to
    /// parameters recorded against the old one.
    #[must_use]
    pub fn reversed_u(&self) -> Self {
        let (nu, nv) = self.control_counts();
        // Indexing justified: iu < nu, iv < nv (construction).
        let order: Vec<usize> = (0..nu)
            .rev()
            .flat_map(|iu| (0..nv).map(move |iv| iu * nv + iv))
            .collect();
        Self::from_validated_parts(
            self.knots_u.negated(),
            self.knots_v.clone(),
            order.iter().map(|&i| self.control[i]).collect(),
            (
                self.weights
                    .selected(order)
                    .unwrap_or_else(|| unreachable!("a grid permutation of the net's own indices")),
                self.written,
            ),
        )
    }

    /// The same surface run backwards in `v`, reflected through 0:
    /// `S′(u, v) = S(u, −v)` on `[−hi, −lo]` — the same point set,
    /// walked the other way. Total and exact at every scalar, as
    /// [`Self::reversed_u`] is.
    ///
    /// By the module docs' conjugation: [`Self::transposed`] swaps the
    /// two directions, so a v-reversal is [`Self::reversed_u`] between
    /// two transposes and the reversal has one implementation. The
    /// price is the two extra full-net copies the transposes make,
    /// which is the trade the module states for every v-direction
    /// operation. The net's columns come out reversed
    /// (`iv ↦ nv − 1 − iv`) with the weights under the same
    /// permutation, `knots_v` is negated and `knots_u` is carried
    /// verbatim.
    ///
    /// # What this does not do
    ///
    /// It preserves the POINT SET, not the parameterization: the
    /// reversed chart lives on `[−hi, −lo]` and answers at `v` what the
    /// source answers at `−v`. So no parameter recorded against the old
    /// chart means anything on the new one until it is negated.
    /// Re-attaching a reversed chart drops the face's pcurve rows (they
    /// are stated in the chart, and the chart changed), so the face
    /// arrives rowless and wants re-deriving. An edge described against
    /// the old chart is the re-chart's to answer for: `topo`'s
    /// keys-only `set_face_surface` refuses a swap that would strand
    /// it, and the describing `set_face_surfaces_describing` takes its
    /// re-description and certifies it on the reversed chart. What a
    /// body that strands it anyway looks like at rest — structural
    /// validation green, the geometric-structural tier reporting every
    /// such edge — is pinned by
    /// `crates/sweep/tests/vrev_reversed_chart_hazard.rs`.
    #[must_use]
    pub fn reversed_v(&self) -> Self {
        self.transposed().reversed_u().transposed()
    }

    /// Extracts v-column `iv` — a curve in the u direction — as its
    /// points, weights and the weights as numbers. The surface's knot
    /// algebra runs at the projective scalars alone, where every weight is
    /// a number.
    fn u_column(&self, iv: usize) -> Column<T>
    where
        T: ProjectiveScalar,
    {
        let (nu, nv) = self.control_counts();
        let points = self
            .weights
            .as_points()
            .unwrap_or_else(|| unreachable!("a projective scalar's weights are numbers"));
        let mut col = Column {
            points: Vec::with_capacity(nu),
            weights: Vec::with_capacity(nu),
            channel: Vec::with_capacity(nu),
        };
        for iu in 0..nu {
            col.points.push(self.control[iu * nv + iv]);
            col.weights.push(self.weights.values()[iu * nv + iv]);
            col.channel.push(points[iu * nv + iv]);
        }
        col
    }

    /// Rebuilds a surface from per-column nets with a new u knot vector
    /// (columns share it by construction).
    ///
    /// # Panics
    ///
    /// Where a column's weight is not a positive point: every column is a
    /// carrier's own or a plan's at a projective scalar, whose weights are
    /// points and whose every written weight the plan admitted, so a
    /// refusal here is a defect.
    fn from_u_columns(knots_u: Knots<T>, knots_v: Knots<T>, cols: Vec<Column<T>>) -> Self
    where
        T: SpanLocate,
    {
        let nu = knots_u.structure().control_count();
        let nv = knots_v.structure().control_count();
        let mut control = Vec::with_capacity(nu * nv);
        let mut weights = Vec::with_capacity(nu * nv);
        for iu in 0..nu {
            for col in &cols {
                // Indexing justified: every column has nu entries (the
                // shared plan chain fixes the length).
                control.push(col.points[iu]);
                weights.push(col.weights[iu]);
            }
        }
        Self::from_validated_parts(
            knots_u,
            knots_v,
            control,
            (
                Weights::new(weights).unwrap_or_else(|e| {
                    unreachable!("a column's weights are points the plan admitted: {e}")
                }),
                // Weights here are numbers, which are compared.
                ConstantAlong::default(),
            ),
        )
    }
}

/// One v-column of a surface's net: a curve in the u direction, held as
/// the surface holds it.
struct Column<T: Real> {
    points: Vec<Point3<T>>,
    weights: Vec<T>,
    channel: Vec<f64>,
}

impl<T: ProjectiveScalar> Column<T> {
    /// This column through a plan chain made on its value channel
    /// ([`spline::CurvePlan::apply_rational`], over the u knots held in
    /// `T` and carried plan to plan), with the knots the chain ends on.
    /// Every new point is a blend of two, and a blend of one stored point
    /// with itself is kept as that point, so a column whose points are
    /// all one stored point stays so.
    /// A value a plan brings in is `fresh(v)` (the curve's
    /// `apply_plans` says which entry each caller makes).
    fn through(
        self,
        knots: &Knots<T>,
        plans: &[spline::CurvePlan],
        fresh: &dyn Fn(f64) -> T,
    ) -> (Self, Knots<T>) {
        let Some(last) = plans.last() else {
            return (self, knots.clone());
        };
        let mut held = knots.clone();
        let (mut points, mut weights) = (self.points, self.weights);
        for plan in plans {
            (points, weights) = plan.apply_rational(
                held.values(),
                &points,
                &weights,
                (net::poison_point::<T, Point3<T>>(), fresh),
                // A blend of one stored point with itself is that point,
                // so a side collapsed to one point stays one through the
                // algebra (DESIGN `[extensibility]`).
                |x, y, l: T| {
                    if geom_core::bit_identity::one_stored_point(&x, &y) {
                        x
                    } else {
                        x.lerp(y, l)
                    }
                },
            );
            held = held.restructure(plan.knots().clone(), fresh);
        }
        let channel = last.weights().to_vec();
        (
            Self {
                points,
                weights,
                channel,
            },
            held,
        )
    }
}

/// The surface's knot algebra: at the evaluation scalars only
/// ([`ProjectiveScalar`]'s docs say why not at `Interval`). A curve's
/// runs at every scalar, homogeneous at an enclosure scalar (C6 S4); a
/// surface's has no caller at an enclosure scalar yet, so at the
/// certification scalar its refinement does not typecheck while the
/// curve's does:
///
/// ```compile_fail,E0599
/// use geom::NurbsSurface;
/// use geom_core::Interval;
/// fn refine(s: &NurbsSurface<Interval>) {
///     let _ = s.refine_knots_u(&[0.5]);
/// }
/// ```
///
/// Its twin differs in the scalar alone:
///
/// ```
/// use geom::{NurbsCurve3, NurbsSurface};
/// use geom_core::Interval;
/// fn refine(s: &NurbsSurface<f64>, c: &NurbsCurve3<Interval>) {
///     let _ = s.refine_knots_u(&[0.5]);
///     let _ = c.refine_knots(&[0.5]);
/// }
/// ```
impl<T: ProjectiveScalar> NurbsSurface<T> {
    /// Applies one shared-schedule plan chain builder per v-column
    /// (module docs: per-column weights ⇒ per-column λs, shared knot
    /// schedule) and reassembles the grid.
    fn map_u_columns(
        &self,
        build: impl Fn(&KnotVector, &[f64]) -> Result<Vec<spline::CurvePlan>, KnotAlgebraError>,
    ) -> Result<Self, KnotAlgebraError> {
        let (_, nv) = self.control_counts();
        let mut cols = Vec::with_capacity(nv);
        let mut new_knots_u = self.knots_u.clone();
        let kv = spline::plan_inputs::point_knots(&self.knots_u)?;
        for iv in 0..nv {
            let col = self.u_column(iv);
            let plans = build(kv, &col.channel)?;
            // from_f64: owed(an-edges-parameter-ends-enter-a-carrier-piece-as-constants) — a knot
            //   at a caller's f64 parameter: the placeholder's unit knots, and a knot a column's
            //   plan inserts at the caller's f64 parameter (Column::through's fresh entry, twice)
            let (col, knots) = col.through(&self.knots_u, &plans, &T::from_f64);
            new_knots_u = knots;
            cols.push(col);
        }
        Ok(Self::from_u_columns(
            new_knots_u,
            self.knots_v.clone(),
            cols,
        ))
    }

    /// u-direction knot insertion (§5.2, per v-column). Evaluation-
    /// invariant in ℝ.
    ///
    /// # Errors
    ///
    /// As the curve op ([`geom_core::spline::algebra::insert_knot_plan`]),
    /// [`KnotAlgebraError::WeightCollapse`] included: an inserted weight
    /// rounding out of the positive regime in any column, at its index
    /// along `u`.
    pub fn insert_knot_u(&self, u: f64, times: usize) -> Result<Self, KnotAlgebraError> {
        self.map_u_columns(|kv, w| spline::algebra::insert_knot_plan(kv, w, u, times))
    }

    /// v-direction knot insertion — the u op conjugated by transpose.
    ///
    /// # Errors
    ///
    /// As [`NurbsSurface::insert_knot_u`], `WeightCollapse`'s index
    /// along `v`.
    pub fn insert_knot_v(&self, v: f64, times: usize) -> Result<Self, KnotAlgebraError> {
        Ok(self.transposed().insert_knot_u(v, times)?.transposed())
    }

    /// u-direction refinement (§5.3, ascending fold of insertions).
    ///
    /// # Errors
    ///
    /// As [`NurbsSurface::insert_knot_u`], against cumulative structure,
    /// [`KnotAlgebraError::WeightCollapse`] included.
    pub fn refine_knots_u(&self, add: &[f64]) -> Result<Self, KnotAlgebraError> {
        self.map_u_columns(|kv, w| spline::algebra::refine_plan(kv, w, add))
    }

    /// v-direction refinement.
    ///
    /// # Errors
    ///
    /// As [`NurbsSurface::refine_knots_u`], `WeightCollapse`'s index
    /// along `v`.
    pub fn refine_knots_v(&self, add: &[f64]) -> Result<Self, KnotAlgebraError> {
        Ok(self.transposed().refine_knots_u(add)?.transposed())
    }

    /// u-direction degree elevation (§5.5, Bézier route per column).
    ///
    /// # Errors
    ///
    /// As the curve op ([`geom_core::spline::algebra::elevate_plan`]),
    /// [`KnotAlgebraError::WeightCollapse`] from any of its stages
    /// included.
    pub fn elevate_degree_u(&self, raise: usize) -> Result<Self, KnotAlgebraError> {
        let mut cur = self.clone();
        for _ in 0..raise {
            cur = cur.map_u_columns(spline::algebra::elevate_plan)?;
        }
        Ok(cur)
    }

    /// v-direction degree elevation.
    ///
    /// # Errors
    ///
    /// As [`NurbsSurface::elevate_degree_u`].
    pub fn elevate_degree_v(&self, raise: usize) -> Result<Self, KnotAlgebraError> {
        Ok(self.transposed().elevate_degree_u(raise)?.transposed())
    }

    /// u-direction bounded knot removal (§5.4): removes `times` copies
    /// of the interior u-knot and returns the surface **with a
    /// sup-norm bound** on `|S − Ŝ|` over the whole domain — the
    /// curve bound's mechanism lifted to the grid (partition of unity
    /// holds in both directions, so the per-pass projected bound uses
    /// grid-wide maxima; passes add). See
    /// [`crate::curves::nurbs::NurbsCurve3::remove_knot`] for the
    /// projective derivation.
    ///
    /// # Errors
    ///
    /// As the curve op (`KnotNotPresent`, multiplicity,
    /// [`KnotAlgebraError::WeightCollapse`] from the chain or its
    /// reinsertion, structure).
    pub fn remove_knot_u(&self, u: f64, times: usize) -> Result<(Self, T), KnotAlgebraError> {
        let mut cur = self.clone();
        let mut bound = T::zero();
        for _ in 0..times {
            // One pass per iteration: per-column removal plan plus its
            // exact reinsertion for the perturbation measurement.
            let (_, nv) = cur.control_counts();
            let mut removed_cols = Vec::with_capacity(nv);
            let mut reinserted_cols = Vec::with_capacity(nv);
            let mut new_knots_u = cur.knots_u.clone();
            for iv in 0..nv {
                let col = cur.u_column(iv);
                let steps = spline::algebra::remove_knot_plan(
                    spline::plan_inputs::point_knots(&cur.knots_u)?,
                    &col.channel,
                    u,
                    1,
                )?;
                // remove_knot_plan(times = 1) yields exactly one step;
                // the refusal arm is unreachable but keeps this step
                // total without an unwrap. The pass's one panic path is
                // `from_u_columns`' `unreachable!`, which a column's
                // weights cannot reach: points the plan admitted.
                let step = steps
                    .into_iter()
                    .next()
                    .ok_or(KnotAlgebraError::KnotNotPresent { u })?;
                // from_f64: owed(an-edges-parameter-ends-enter-a-carrier-piece-as-constants) — a
                //   knot at a caller's f64 parameter: the placeholder's unit knots, and a knot a
                //   column's plan inserts at the caller's f64 parameter (Column::through's fresh
                //   entry, twice)
                let (removed, knots) = col.through(
                    &cur.knots_u,
                    core::slice::from_ref(&step.plan),
                    &T::from_f64,
                );
                // The reinsertion puts back the knot the removal took out:
                // its held value (the curve's `remove_knot` says why).
                // The reinsertion brings in `u` alone.
                // from_f64: owed(an-edges-parameter-ends-enter-a-carrier-piece-as-constants) — a
                //   knot at a caller's f64 parameter: a removal's reinsertion of the removed knot
                //   where the surface does not hold it: the caller's f64 parameter (unreachable:
                //   the removal took it from the surface)
                let held_u = cur
                    .knots_u
                    .value_at(u)
                    .map_err(KnotAlgebraError::Structure)?
                    .unwrap_or_else(|| T::from_f64(u));
                let held = |v: f64| {
                    if v.to_bits() == u.to_bits() {
                        held_u
                    } else {
                        // from_f64: owed(an-edges-parameter-ends-enter-a-carrier-piece-as-constants) — a
                        //   knot at a caller's f64 parameter: a removal's reinsertion of a value
                        //   other than the removed knot: the caller's f64 parameter (unreachable: a
                        //   reinsertion brings in the removed knot alone)
                        T::from_f64(v)
                    }
                };
                let (reinserted, _) = Column {
                    points: removed.points.clone(),
                    weights: removed.weights.clone(),
                    channel: removed.channel.clone(),
                }
                .through(&knots, core::slice::from_ref(&step.reinsert), &held);
                new_knots_u = knots;
                removed_cols.push(removed);
                reinserted_cols.push(reinserted);
            }
            let reinserted =
                Self::from_u_columns(cur.knots_u.clone(), cur.knots_v.clone(), reinserted_cols);
            bound = bound
                + net::removal_pass_bound(
                    (&cur.control, cur.weights.values()),
                    (&reinserted.control, reinserted.weights.values()),
                );
            cur = Self::from_u_columns(new_knots_u, cur.knots_v.clone(), removed_cols);
        }
        Ok((cur, bound))
    }

    /// v-direction bounded knot removal.
    ///
    /// # Errors
    ///
    /// As [`NurbsSurface::remove_knot_u`].
    pub fn remove_knot_v(&self, v: f64, times: usize) -> Result<(Self, T), KnotAlgebraError> {
        let (s, b) = self.transposed().remove_knot_u(v, times)?;
        Ok((s.transposed(), b))
    }
}

impl<T: SpanLocate> NurbsSurface<T> {
    /// The full jet at `(u, v)`: span selection per direction through
    /// the sealed [`SpanLocate`] seam, the core per overlapped span
    /// cell, channel-independent hulls across cells for
    /// interval-natured scalars (rectangle iteration: ascending u
    /// spans outer, v spans inner). A poison parameter locates no span,
    /// and its jet is poison in every channel.
    pub fn ders(&self, u: T, v: T) -> SurfaceJet<T> {
        self.ders_beside(u, v, (None, None))
    }

    /// **The jet at `(u, v)` read beside a breakpoint**: in a direction
    /// given `Some((run, side))`, on the nonempty span on `side` of
    /// breakpoint run `run` of that direction's knots, whatever span
    /// `(u, v)` lies in; in a direction given `None`, located as
    /// [`Self::ders`] locates it, its cells hulled. Across an interior run
    /// of multiplicity at least the degree the surface is only continuous,
    /// so its partials there have a value on each side; this is the one on
    /// the named side. Run `0` above is the domain's first span and the
    /// last run below its last, the two sides of a closed chart's seam.
    /// Poison where a run names no span on that side, or a parameter
    /// locates none.
    ///
    /// The side is the caller's, named. `geom_brep`'s
    /// `ssi::enclose::NurbsBoxes::deriv_box_closed` reads the nearest
    /// question for a box: a parameter rectangle ending on a knot read
    /// through the span inside it, found by a float overlap test rather
    /// than named.
    pub fn ders_beside(
        &self,
        u: T,
        v: T,
        (beside_u, beside_v): (SpanBeside, SpanBeside),
    ) -> SurfaceJet<T> {
        let spans = |knots: &Knots<T>, t: T, beside: SpanBeside| match beside {
            Some((run, side)) => span_beside_run(knots.structure(), run, side).map(|i| (i, i)),
            None => knots
                .locate(t)
                .map(|(a, b)| (a.span().index(), b.span().index())),
        };
        let (Some((u0, u1)), Some((v0, v1))) = (
            spans(&self.knots_u, u, beside_u),
            spans(&self.knots_v, v, beside_v),
        ) else {
            return poison_jet(u + v);
        };
        let mut acc: Option<SurfaceJet<T>> = None;
        for cu in u0..=u1 {
            for cv in v0..=v1 {
                // Empty spans (interior multiplicity) have no window,
                // so the skip and the validation are one operation:
                // span_at assigns every parameter — a repeated knot
                // value included — to the nonempty span starting at
                // it, which the rectangle always covers, so nothing
                // is discarded (containment preserved); an empty span
                // would only contribute poison (zero denominators).
                let Some(win) = self.window(cu, cv) else {
                    continue;
                };
                let jet = win.ders_in_span(u, v);
                acc = Some(match acc {
                    None => jet,
                    Some(acc) => SurfaceJet {
                        point: hull_point(acc.point, jet.point),
                        du: hull_vec(acc.du, jet.du),
                        dv: hull_vec(acc.dv, jet.dv),
                        duu: hull_vec(acc.duu, jet.duu),
                        duv: hull_vec(acc.duv, jet.duv),
                        dvv: hull_vec(acc.dvv, jet.dvv),
                    },
                });
            }
        }
        acc.unwrap_or_else(|| poison_jet(u + v))
    }

    /// The third-order jet at `(u, v)` — [`NurbsSurface::ders`]'s span
    /// selection and channel-independent cell hulling, one order up
    /// (M5 PR 7's ℝ⁴ trace).
    pub fn ders3(&self, u: T, v: T) -> SurfaceJet3<T> {
        let (Some(su), Some(sv)) = (self.knots_u.locate(u), self.knots_v.locate(v)) else {
            return poison_jet3(u + v);
        };
        // Seed window and empty-span skip: see [`NurbsSurface::ders`].
        let (su_first, su_last) = (su.0.span().index(), su.1.span().index());
        let (sv_first, sv_last) = (sv.0.span().index(), sv.1.span().index());
        let mut acc = self.window_of(su.0, sv.0).ders3_in_span(u, v);
        for cu in su_first..=su_last {
            for cv in sv_first..=sv_last {
                if cu == su_first && cv == sv_first {
                    continue;
                }
                let Some(win) = self.window(cu, cv) else {
                    continue;
                };
                let j = win.ders3_in_span(u, v);
                acc = SurfaceJet3 {
                    jet: SurfaceJet {
                        point: hull_point(acc.jet.point, j.jet.point),
                        du: hull_vec(acc.jet.du, j.jet.du),
                        dv: hull_vec(acc.jet.dv, j.jet.dv),
                        duu: hull_vec(acc.jet.duu, j.jet.duu),
                        duv: hull_vec(acc.jet.duv, j.jet.duv),
                        dvv: hull_vec(acc.jet.dvv, j.jet.dvv),
                    },
                    duuu: hull_vec(acc.duuu, j.duuu),
                    duuv: hull_vec(acc.duuv, j.duuv),
                    duvv: hull_vec(acc.duvv, j.duvv),
                    dvvv: hull_vec(acc.dvvv, j.dvvv),
                };
            }
        }
        acc
    }

    /// The point at `(u, v)` (span selection as [`NurbsSurface::ders`];
    /// point-only pass).
    pub fn eval(&self, u: T, v: T) -> Point3<T> {
        let (Some(su), Some(sv)) = (self.knots_u.locate(u), self.knots_v.locate(v)) else {
            return poison_point(u + v);
        };
        // Seed window and empty-span skip: see [`NurbsSurface::ders`].
        let (su_first, su_last) = (su.0.span().index(), su.1.span().index());
        let (sv_first, sv_last) = (sv.0.span().index(), sv.1.span().index());
        let mut acc = self.window_of(su.0, sv.0).eval_in_span(u, v);
        for cu in su_first..=su_last {
            for cv in sv_first..=sv_last {
                if cu == su_first && cv == sv_first {
                    continue;
                }
                let Some(win) = self.window(cu, cv) else {
                    continue;
                };
                acc = hull_point(acc, win.eval_in_span(u, v));
            }
        }
        acc
    }
}

impl<T: geom_core::CertifiedBounds> NurbsSurface<T> {
    /// The control net lifted to enclosure points — the data-in shape of
    /// `geom_core::spline::compose::tensor`: channel `d`, control
    /// index `i` in the row-major `iu·nv + iv` layout, as `[x, y, z]`
    /// channels of certification enclosures. Pair with
    /// [`Self::knots_u_f64_interim`]/[`Self::knots_v_f64_interim`]/[`Self::certified_weights`] to build a
    /// `SurfaceCertData` for composite residual bounds. The rank does
    /// not enter the lift, so this is the same body the curves use
    /// (`net::certified_coords`).
    pub fn certified_coords(&self) -> Vec<Vec<geom_core::Interval>> {
        net::certified_coords(&self.control)
    }

    /// The weights as certification enclosures, beside
    /// [`Self::certified_coords`].
    pub fn certified_weights(&self) -> Vec<geom_core::Interval> {
        net::certified_weights(self.weights.values())
    }
}

impl NurbsSurface<Interval> {
    /// **The same chart, remembering what it reads**: each rectangle's
    /// [`Self::rect_net`] and [`Self::rect_jet`], and each point's
    /// [`Self::point_ders`] and [`Self::point_eval`], is computed on its
    /// first read and served from then on, to this value and its clones,
    /// keyed by the rectangle's or the point's exact bits. A walk that
    /// reads one cell from many pairs restricts the net once.
    ///
    /// **What the caller owes.** The memo is never trimmed: it grows by
    /// one entry for every distinct rectangle or point read, for as long
    /// as this value or a clone of it lives. Call this on a chart owned
    /// by one question and dropped with it (the clearance walk's window
    /// charts are), never on a surface a body or a document stores.
    /// Nothing here enforces that. A surface not made by this door keeps
    /// no memo.
    #[must_use]
    pub fn with_rect_memo(&self) -> Self {
        Self {
            rects: Some(Arc::default()),
            ..self.clone()
        }
    }

    /// **The same chart, remembering nothing**: [`Self::with_rect_memo`]
    /// undone, for a caller whose rectangles are read once each and would
    /// only grow the memo it shares.
    #[must_use]
    pub fn without_rect_memo(&self) -> Self {
        Self {
            rects: None,
            ..self.clone()
        }
    }

    /// How many readings the memo holds, or `None` where this chart
    /// keeps none ([`Self::with_rect_memo`]).
    pub fn memo_entries(&self) -> Option<usize> {
        self.rects
            .as_deref()
            .map(|m| m.nets.len() + m.jets.len() + m.ders.len() + m.evals.len())
    }

    /// [`Self::ders`] at the point `(u, v)`, served from the memo where
    /// [`Self::with_rect_memo`] keeps one.
    pub fn point_ders(&self, u: f64, v: f64) -> SurfaceJet<Interval> {
        kept(
            self.rects.as_deref(),
            |m| &m.ders,
            [u.to_bits(), v.to_bits()],
            || self.ders(Interval::from_bounds(u, u), Interval::from_bounds(v, v)),
        )
    }

    /// [`Self::eval`] at the point `(u, v)`, served from the memo where
    /// [`Self::with_rect_memo`] keeps one.
    pub fn point_eval(&self, u: f64, v: f64) -> Point3<Interval> {
        kept(
            self.rects.as_deref(),
            |m| &m.evals,
            [u.to_bits(), v.to_bits()],
            || self.eval(Interval::from_bounds(u, u), Interval::from_bounds(v, v)),
        )
    }

    /// **The patch's enclosure over the parameter rectangle `u × v`**,
    /// one that narrows with the rectangle: the hull of
    /// [`Self::rect_net`]'s points. The restricted net converges to the
    /// patch as the rectangle shrinks, so the enclosure narrows with it.
    ///
    /// [`Self::eval`] at a wide interval does not: its basis recurrence
    /// carries every dependency between the interval arguments, and the
    /// weight sum it divides by can straddle zero, which encloses a
    /// whole knot cell by the whole line.
    ///
    /// Where `rect_net` refuses, the answer is poison: an unclaimable
    /// extent, never a smaller one. Past the domain the patch has no
    /// points, and `eval` there reads the end pieces' polynomial
    /// extension, so a clipped answer would be smaller than `eval`'s.
    pub fn rect_enclosure(&self, u: (f64, f64), v: (f64, f64)) -> Point3<Interval> {
        let seed = Interval::from_bounds(u.0, u.1) + Interval::from_bounds(v.0, v.1);
        self.rect_net(u, v)
            .and_then(|points| points.into_iter().reduce(hull_point))
            .unwrap_or_else(|| poison_point(seed))
    }

    /// **The control points of the patch restricted to `u × v`**,
    /// dehomogenized, cell by cell.
    ///
    /// On each knot cell the rectangle meets, the window's homogeneous
    /// net `(w·P, w)` is restricted to the meet, along `u` and then
    /// along `v` ([`spline::SpanRow::restrict`]): the Bernstein net of
    /// exactly that piece of the patch. With every restricted weight
    /// certified positive ([`certainly_positive`]) the piece is a convex
    /// combination of its dehomogenized control points, so an affine
    /// function of the point is enclosed by the hull of its values at
    /// them, and the point itself by their hull. A rectangle with no
    /// extent on an axis restricts that axis to its one parameter: the
    /// points are an iso's restricted net, repeated.
    ///
    /// `None` for a rectangle past the knot domain, one that meets no
    /// cell, a restriction the blossom door refuses, and a restricted
    /// weight not certified positive.
    pub fn rect_net(&self, u: (f64, f64), v: (f64, f64)) -> Option<Vec<Point3<Interval>>> {
        kept(
            self.rects.as_deref(),
            |m| &m.nets,
            rect_key(u, v),
            || self.read_rect_net(u, v),
        )
    }

    fn read_rect_net(&self, u: (f64, f64), v: (f64, f64)) -> Option<Vec<Point3<Interval>>> {
        let mut net = Vec::new();
        for RectCell { win, u, v } in self.rect_cells(u, v)? {
            net.extend(restricted_points(win, points(u), points(v))?);
        }
        (!net.is_empty()).then_some(net)
    }

    /// The knot cells that `u × v` meets, a touch included; `None` for a
    /// rectangle past the knot domain.
    ///
    /// The knot reads here only select cells and clip ends: the restriction
    /// re-admits each end to the span's own knots (`blossom`'s `admit`) and
    /// refuses one outside it.
    fn rect_cells(&self, u: (f64, f64), v: (f64, f64)) -> Option<Vec<RectCell<'_>>> {
        let inside = |knots: &Knots<Interval>, (lo, hi): (f64, f64)| {
            let (start, end) = knots.domain();
            start
                .ends()
                .zip(end.ends())
                .is_some_and(|(start, end)| start.hi() <= lo && lo <= hi && hi <= end.lo())
        };
        if !(inside(&self.knots_u, u) && inside(&self.knots_v, v)) {
            return None;
        }
        let located = |knots: &Knots<Interval>, (lo, hi): (f64, f64)| {
            let (from, to) = knots.locate(Interval::from_bounds(lo, hi))?;
            Some(from.span().index()..=to.span().index())
        };
        let (su, sv) = (located(&self.knots_u, u)?, located(&self.knots_v, v)?);
        let clip_to_span = |knots: &Knots<Interval>, span: Span<'_>, (lo, hi): (f64, f64)| {
            let values = knots.values();
            let a = lo.max(values.get(span.index())?.ends()?.lo());
            let b = hi.min(values.get(span.index() + 1)?.ends()?.hi());
            (a <= b).then_some((a, b))
        };
        let mut cells = Vec::new();
        for cu in su {
            for cv in sv.clone() {
                let Some(win) = self.window(cu, cv) else {
                    continue;
                };
                let (Some(u), Some(v)) = (
                    clip_to_span(&self.knots_u, win.span_u(), u),
                    clip_to_span(&self.knots_v, win.span_v(), v),
                ) else {
                    continue;
                };
                cells.push(RectCell { win, u, v });
            }
        }
        Some(cells)
    }
}

/// A knot cell that a rectangle meets, and their meet
/// ([`NurbsSurface::rect_cells`]).
struct RectCell<'a> {
    win: SurfaceWindow<'a, Interval>,
    u: (f64, f64),
    v: (f64, f64),
}

/// Two chart ends as points.
fn points((a, b): (f64, f64)) -> (Interval, Interval) {
    (Interval::from_bounds(a, a), Interval::from_bounds(b, b))
}

impl NurbsSurface<Interval> {
    /// **Which ways `S_u` and `S_v` run over a rectangle**: vectors of which
    /// each partial is, at every point of `u × v`, a combination with weights
    /// that are not negative and do not all vanish. So a half space, or a cone
    /// about an axis, that holds every vector of a list holds that partial all
    /// over the rectangle, however its length runs. The rows turn with the net.
    ///
    /// With one weight throughout they are the Bernstein coefficients of the
    /// control net's own partial. Else they are the coefficient ratios that
    /// [`Self::rect_jet`]'s quotient bound takes the hull of.
    ///
    /// `None` as [`Self::rect_jet`] is, and where a ratio is not certified.
    pub fn rect_slopes(&self, u: (f64, f64), v: (f64, f64)) -> Option<[Vec<Vec3<Interval>>; 2]> {
        let mut out = [Vec::new(), Vec::new()];
        let one_weight = self.constant_weight().is_some();
        for (win, eu, ev) in self.cells_met(u, v)? {
            let mid = |(a, b): (Interval, Interval)| {
                let m = a.enclosure_hull(b).middle()?;
                Some(Interval::from_bounds(m, m))
            };
            let c = net::cell_origin(win.eval_in_span(mid(eu)?, mid(ev)?))?;
            if one_weight {
                let partials = [(Along::Slope, Along::Value), (Along::Value, Along::Slope)];
                for (list, (along_u, along_v)) in out.iter_mut().zip(partials) {
                    let slopes = read_net(win, c, (eu, along_u), (ev, along_v))?;
                    list.extend((slopes.iter().flatten()).map(|d| Vec3::new(d[0], d[1], d[2])));
                }
                continue;
            }
            let (along_u, along_v) = quotient_pieces(win, c, eu, ev)?;
            for (list, pieces) in out.iter_mut().zip([along_u?, along_v?]) {
                for piece in &pieces {
                    if !certainly_positive(piece.denom()) {
                        return None;
                    }
                    list.extend(
                        piece
                            .ratio_vectors()
                            .into_iter()
                            .map(|[x, y, z]| Vec3::new(x, y, z)),
                    );
                }
            }
        }
        out.iter().all(|list| !list.is_empty()).then_some(out)
    }

    /// Each knot cell that `u × v` meets over some extent, with the meet's
    /// ends on each axis; `None` for a rectangle with no extent on an axis or
    /// past the knot domain.
    #[allow(clippy::type_complexity)]
    fn cells_met(
        &self,
        u: (f64, f64),
        v: (f64, f64),
    ) -> Option<
        Vec<(
            SurfaceWindow<'_, Interval>,
            (Interval, Interval),
            (Interval, Interval),
        )>,
    > {
        let inside = |knots: &Knots<Interval>, (lo, hi): (f64, f64)| {
            let (start, end) = knots.domain();
            (start.ends().zip(end.ends()))
                .is_some_and(|(start, end)| start.hi() <= lo && lo < hi && hi <= end.lo())
        };
        if !(inside(&self.knots_u, u) && inside(&self.knots_v, v)) {
            return None;
        }
        let (su, sv) = (
            self.knots_u.locate(Interval::from_bounds(u.0, u.1))?,
            self.knots_v.locate(Interval::from_bounds(v.0, v.1))?,
        );
        let clip = |knots: &Knots<Interval>, span: Span<'_>, (lo, hi): (f64, f64)| {
            let values = knots.values();
            let a = lo.max(values.get(span.index())?.ends()?.lo());
            let b = hi.min(values.get(span.index() + 1)?.ends()?.hi());
            (a < b).then(|| (Interval::from_bounds(a, a), Interval::from_bounds(b, b)))
        };
        let mut cells = Vec::new();
        for cu in su.0.span().index()..=su.1.span().index() {
            for cv in sv.0.span().index()..=sv.1.span().index() {
                let Some(win) = self.window(cu, cv) else {
                    continue;
                };
                if let (Some(eu), Some(ev)) = (
                    clip(&self.knots_u, win.span_u(), u),
                    clip(&self.knots_v, win.span_v(), v),
                ) {
                    cells.push((win, eu, ev));
                }
            }
        }
        Some(cells)
    }

    /// **The first partials and the mixed partial over a rectangle**,
    /// enclosed: `(S_u, S_v, S_uv)` at every point of `u × v`.
    ///
    /// [`NurbsSurface::rect_enclosure`]'s restriction, one order up. On
    /// each knot cell the rectangle meets, the homogeneous net is read
    /// about a point `c` of that piece, `(w·(P − c), w)`, and restricted
    /// to the meet — the Bernstein net of exactly that piece of `S − c` —
    /// and so are its partials, each axis's derivative read off the
    /// blossom across that knot cell's own span
    /// ([`geom_core::spline::SpanRow::restrict_derivative`]), so a meet a
    /// few ulps wide is enclosed as tightly as a wide one. Their hulls
    /// enclose the homogeneous partials, and the partials of the point
    /// follow by the quotient rule over them ([`net::rational_slope`],
    /// [`net::rational_mixed`]), with every restricted weight certified
    /// positive. `S − c` has `S`'s partials for any constant `c`, and
    /// about a point of the piece the width shrinks with the cell and
    /// does not move with the patch. `S_u` and `S_v` are met with a
    /// second enclosure, the hull of `N_d/W²`'s coefficient ratios over
    /// the meet (`quotient_slopes`), which pairs each numerator
    /// coefficient with its own weight-power coefficient where the
    /// quotient rule hulls the four factors apart. The hull over the
    /// cells encloses the rectangle.
    ///
    /// `None` for a rectangle with no extent on an axis, one past the knot
    /// domain, a restriction the blossom door refuses, a weight not
    /// certified positive, and a piece whose middle evaluates to poison:
    /// no partial is claimed there.
    #[allow(clippy::type_complexity)]
    pub fn rect_jet(
        &self,
        u: (f64, f64),
        v: (f64, f64),
    ) -> Option<(Vec3<Interval>, Vec3<Interval>, Vec3<Interval>)> {
        kept(
            self.rects.as_deref(),
            |m| &m.jets,
            rect_key(u, v),
            || self.read_rect_jet(u, v),
        )
    }

    fn read_rect_jet(&self, u: (f64, f64), v: (f64, f64)) -> Option<Jet> {
        if !(u.0 < u.1 && v.0 < v.1) {
            return None;
        }
        let mut acc: Option<(Vec3<Interval>, Vec3<Interval>, Vec3<Interval>)> = None;
        for RectCell { win, u, v } in self.rect_cells(u, v)? {
            // A cell the rectangle only touches has no partials of its own
            // there: its neighbour within it encloses the line between them.
            if !(u.0 < u.1 && v.0 < v.1) {
                continue;
            }
            let piece = restricted_jet(win, points(u), points(v))?;
            acc = Some(match acc {
                None => piece,
                Some(a) => (
                    hull_vec(a.0, piece.0),
                    hull_vec(a.1, piece.1),
                    hull_vec(a.2, piece.2),
                ),
            });
        }
        acc
    }
}

impl<T: SpanLocate> NurbsSurface<T> {
    /// **Upper bounds on `‖S_u‖` and `‖S_v‖` over the rectangle `u × v`
    /// alone**, for every member of the net: [`NurbsSurface::rect_jet`] on
    /// the net's own ends ([`SpanLocate::structure_ends`]), so one reader at
    /// every scalar, and outward at each. The partials are formed on the
    /// knot cells and then restricted, so a rectangle a few ulps wide reads
    /// as well as a wide one; a side with no width is read a few ulps wide,
    /// inside the domain.
    ///
    /// `None` for a rectangle past the knot domain or one that holds no
    /// number, a net with a value that has no ends, and whatever `rect_jet`
    /// refuses.
    #[must_use]
    pub fn stretch_sup_over(
        &self,
        u: (f64, f64),
        v: (f64, f64),
    ) -> Option<(geom_core::SupSpeedEnds, geom_core::SupSpeedEnds)> {
        let held = |x: T| {
            x.structure_ends()
                .map(|e| Interval::from_bounds(e.lo(), e.hi()))
        };
        let knots = |of: &Knots<T>| {
            of.values()
                .iter()
                .all(|&k| held(k).is_some())
                .then_some(())?;
            of.map(|k| held(k).unwrap_or(Interval::from_bounds(f64::NAN, f64::NAN)))
                .ok()
        };
        let control = self.control.iter().map(|p| {
            let (x, y, z) = (held(p.x)?, held(p.y)?, held(p.z)?);
            Some(Point3::new(x, y, z))
        });
        let weights = self.weights.values().iter().map(|&w| held(w));
        let net = NurbsSurface::new(
            knots(&self.knots_u)?,
            knots(&self.knots_v)?,
            control.collect::<Option<_>>()?,
            weights.collect::<Option<_>>()?,
        )
        .ok()?;
        let wide = |(a, b): (f64, f64), of: &Knots<Interval>| {
            if a < b {
                return Some((a, b));
            }
            let top = of.domain().1.ends()?.lo();
            Some(if a < top {
                (a, a.next_up())
            } else {
                (a.next_down(), a)
            })
        };
        let (du, dv, _) = net.rect_jet(wide(u, &net.knots_u)?, wide(v, &net.knots_v)?)?;
        let most = |d: Vec3<Interval>| {
            let greatest = d.norm().ends()?.hi();
            Some(geom_core::SupSpeed::new(greatest).into())
        };
        Some((most(du)?, most(dv)?))
    }
}

/// What a restriction reads along one axis of a piece: its values, or
/// its first derivative ([`geom_core::spline::SpanRow::restrict_derivative`]).
#[derive(Clone, Copy)]
enum Along {
    Value,
    Slope,
}

/// The restricted homogeneous net of `win`'s piece over `eu × ev`:
/// `net[k][l]`, Bernstein in both, each `[w·x, w·y, w·z, w]`.
fn restricted_net(
    win: SurfaceWindow<'_, Interval>,
    eu: (Interval, Interval),
    ev: (Interval, Interval),
) -> Option<Vec<Vec<[Interval; 4]>>> {
    read_net(
        win,
        Point3::origin(),
        (eu, Along::Value),
        (ev, Along::Value),
    )
}

/// The Bernstein net over `eu × ev` of `win`'s homogeneous piece about
/// `origin`, `(w·(P − origin), w)`, read along each axis as `Along`
/// says: the values on both, or a partial.
fn read_net(
    win: SurfaceWindow<'_, Interval>,
    origin: Point3<f64>,
    (eu, read_u): ((Interval, Interval), Along),
    (ev, read_v): ((Interval, Interval), Along),
) -> Option<Vec<Vec<[Interval; 4]>>> {
    let surface = win.surface();
    let (pu, pv) = (win.span_u().degree(), win.span_v().degree());
    let homogeneous = |idx: usize| {
        let (w, p) = (surface.weights.values()[idx], surface.control[idx]);
        net::homogeneous_about(w, p, origin)
    };
    // A column's four channels are cut together, on one table of ratios.
    let channels = |span: Span<'_>, cells: &[[Interval; 4]], ends, along| {
        let rows: [Vec<Interval>; 4] =
            core::array::from_fn(|c| cells.iter().map(|h| h[c]).collect());
        let rows = span.with_channels(rows.each_ref().map(Vec::as_slice))?;
        let [x, y, z, w] = match along {
            Along::Value => rows.restrict(ends),
            Along::Slope => rows.restrict_derivative(ends),
        }
        .ok()?;
        let xyz = x.into_iter().zip(y).zip(z);
        Some(
            xyz.zip(w)
                .map(|(((x, y), z), w)| [x, y, z, w])
                .collect::<Vec<_>>(),
        )
    };
    let along_u = (0..=pv)
        .map(|j| {
            let column: Vec<[Interval; 4]> =
                (0..=pu).map(|i| homogeneous(win.row(i) + j)).collect();
            channels(win.span_u(), &column, eu, read_u)
        })
        .collect::<Option<Vec<_>>>()?;
    (0..along_u.first()?.len())
        .map(|k| {
            let row: Vec<[Interval; 4]> = along_u.iter().map(|column| column[k]).collect();
            channels(win.span_v(), &row, ev, read_v)
        })
        .collect()
}

/// `(S_u, S_v, S_uv)` over `win`'s piece restricted to `eu × ev`
/// ([`NurbsSurface::rect_jet`]), read about a point of the piece
/// ([`net::rational_slope`]); the mixed partial is the same quotient
/// rule one order up, over the same hulls.
#[allow(clippy::type_complexity)]
fn restricted_jet(
    win: SurfaceWindow<'_, Interval>,
    eu: (Interval, Interval),
    ev: (Interval, Interval),
) -> Option<(Vec3<Interval>, Vec3<Interval>, Vec3<Interval>)> {
    let mid = |(a, b): (Interval, Interval)| {
        let m = a.enclosure_hull(b).middle()?;
        Some(Interval::from_bounds(m, m))
    };
    let c = net::cell_origin(win.eval_in_span(mid(eu)?, mid(ev)?))?;
    let hull = |u: Along, v: Along| -> Option<[Interval; 4]> {
        read_net(win, c, (eu, u), (ev, v))?
            .into_iter()
            .flatten()
            .reduce(|a, b| [0, 1, 2, 3].map(|c| a[c].enclosure_hull(b[c])))
    };
    let h = hull(Along::Value, Along::Value)?;
    let hu = hull(Along::Slope, Along::Value)?;
    let hv = hull(Along::Value, Along::Slope)?;
    let huv = hull(Along::Slope, Along::Slope)?;
    let (su, sv) = (net::rational_slope(h, hu)?, net::rational_slope(h, hv)?);
    let [qu, qv] = quotient_slopes(win, c, eu, ev);
    Some((
        meet_vec(su, qu),
        meet_vec(sv, qv),
        net::rational_mixed(h, hu, hv, huv)?,
    ))
}

/// `S_u` and `S_v` over `win`'s piece restricted to `eu × ev`, each the
/// hull of its coefficient ratios `a_k/b_k`: `S_d = N_d/W²` with both
/// raised to one bidegree is a convex combination of them on each piece
/// (`geom_core::spline::derivative`'s module docs, "The quotient
/// bound"), so the hull encloses `S_d` there. On each call `N_d` and
/// `W²` are formed over the whole knot cell, the derivative taken there,
/// and restricted to the meet
/// ([`geom_core::spline::CellFirstQuotients::cut_pieces`]) as one piece.
/// Unlike the quotient of separately hulled `B_d`, `B`, `w` and `w_d`,
/// each ratio pairs a numerator coefficient with its own weight-power
/// coefficient, so the width converges on `S_d`'s range as the meet
/// shrinks.
///
/// `[S_u, S_v]`, each `None` where the statement refuses, a span's knots are not points, or one of that axis's
/// ratios is not a certified finite enclosure over a certainly positive
/// weight-power coefficient: the caller keeps its own enclosure there.
/// The two axes stand or fall apart.
fn quotient_slopes(
    win: SurfaceWindow<'_, Interval>,
    origin: Point3<f64>,
    eu: (Interval, Interval),
    ev: (Interval, Interval),
) -> [Option<Vec3<Interval>>; 2] {
    let Some((pu, pv)) = quotient_pieces(win, origin, eu, ev) else {
        return [None, None];
    };
    let hull_of = |pieces: Option<Vec<geom_core::spline::QuotientPiece<Interval, 3>>>| {
        let mut ratios = Vec::new();
        for q in &pieces? {
            if !certainly_positive(q.denom()) {
                return None;
            }
            ratios.extend(q.ratio_vectors());
        }
        let [x, y, z] = ratios
            .into_iter()
            .reduce(|a, b| [0, 1, 2].map(|c| a[c].enclosure_hull(b[c])))?;
        [x, y, z]
            .iter()
            .all(|c| certified_finite(*c))
            .then(|| Vec3::new(x, y, z))
    };
    [hull_of(pu), hull_of(pv)]
}

/// Whether `x` is certified with finite ends.
fn certified_finite(x: Interval) -> bool {
    x.ends().is_some_and(|x| x.mag().is_finite())
}

/// [`quotient_slopes`]' pieces of `S_u` and `S_v` on the meet, each
/// `None` where its cut refuses; `None` where the statement refuses or a
/// span's knots are not points.
#[allow(clippy::type_complexity)]
fn quotient_pieces(
    win: SurfaceWindow<'_, Interval>,
    origin: Point3<f64>,
    eu: (Interval, Interval),
    ev: (Interval, Interval),
) -> Option<(
    Option<geom_core::spline::IntervalPieces>,
    Option<geom_core::spline::IntervalPieces>,
)> {
    use geom_core::spline::{AxisCut, CellAxis, CellBlock, cell_first_quotients};
    let surface = win.surface();
    let (span_u, span_v) = (win.span_u(), win.span_v());
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for i in 0..=span_u.degree() {
        for j in 0..=span_v.degree() {
            let k = win.row(i) + j;
            let p = *surface.control.get(k)?;
            points.push([p.x, p.y, p.z]);
            weights.push(*surface.weights.values().get(k)?);
        }
    }
    let whole = cell_first_quotients(
        (
            CellAxis::Span(span_u, surface.knots_u.values()),
            CellAxis::Span(span_v, surface.knots_v.values()),
        ),
        CellBlock::points_about(&points, &weights, [origin.x, origin.y, origin.z]),
    )?;
    // The part of the span the meet keeps, `None` when it keeps the
    // whole span.
    let cut = |knots: &Knots<Interval>, span: Span<'_>, (a, b): (Interval, Interval)| {
        let values = knots.values();
        let (s0, s1) = (values.get(span.index())?, values.get(span.index() + 1)?);
        let (s0, s1) = (s0.ends()?.point()?, s1.ends()?.point()?);
        let (a, b) = (a.ends()?.lo(), b.ends()?.hi());
        let kept: Option<AxisCut> = (a > s0 || b < s1).then_some(((s0, s1), (a, b)));
        Some(kept)
    };
    let cuts = (
        cut(&surface.knots_u, span_u, eu)?,
        cut(&surface.knots_v, span_v, ev)?,
    );
    // One piece: halving the meet into 2×2 pieces tightened nothing the
    // tour spring's walls read and cost its gate a quarter more time.
    Some(whole.cut_pieces(cuts, (true, true), (1, 1)))
}

/// Two enclosures `a` and `b` of one vector met coordinate by coordinate
/// ([`Real::meet_readings`]): their intersection, decorated as the weaker
/// of the two. Two sound enclosures of one value cannot be disjoint, so a
/// disjoint coordinate is a kernel defect, loud: a debug assertion, and
/// NaI in a release build. A coordinate of `b` that is absent, not
/// certified or not finite meets nothing, and so does one of `a` that is
/// not certified: `a`'s stands there.
fn meet_vec(a: Vec3<Interval>, b: Option<Vec3<Interval>>) -> Vec3<Interval> {
    let Some(b) = b else {
        return a;
    };
    let meet = |a: Interval, b: Interval| {
        if a.is_certified() && certified_finite(b) {
            <Interval as Real>::meet_readings(a, || b)
        } else {
            a
        }
    };
    Vec3::new(meet(a.x, b.x), meet(a.y, b.y), meet(a.z, b.z))
}

/// The dehomogenized control points of `win`'s piece restricted to
/// `eu × ev` ([`NurbsSurface::rect_net`]), or `None` where a
/// restriction refuses or a restricted weight is not certified positive.
fn restricted_points(
    win: SurfaceWindow<'_, Interval>,
    eu: (Interval, Interval),
    ev: (Interval, Interval),
) -> Option<Vec<Point3<Interval>>> {
    restricted_net(win, eu, ev)?
        .into_iter()
        .flatten()
        .map(|[x, y, z, w]| certainly_positive(&[w]).then(|| Point3::new(x / w, y / w, z / w)))
        .collect()
}

/// The point a poison parameter pair evaluates to:
/// [`spline::poison_from`] of `seed = u + v`, which carries both
/// parameters' channels, in every coordinate.
fn poison_point<T: Real>(seed: T) -> Point3<T> {
    Point3::<T>::origin().map(|_| spline::poison_from(seed))
}

/// A vector of poison.
fn poison_vec<T: Real>(seed: T) -> Vec3<T> {
    Vec3::<T>::zero().map(|_| spline::poison_from(seed))
}

/// The jet a poison parameter pair evaluates to.
fn poison_jet<T: Real>(seed: T) -> SurfaceJet<T> {
    SurfaceJet {
        point: poison_point(seed),
        du: poison_vec(seed),
        dv: poison_vec(seed),
        duu: poison_vec(seed),
        duv: poison_vec(seed),
        dvv: poison_vec(seed),
    }
}

/// The third-order jet a poison parameter pair evaluates to.
fn poison_jet3<T: Real>(seed: T) -> SurfaceJet3<T> {
    SurfaceJet3 {
        jet: poison_jet(seed),
        duuu: poison_vec(seed),
        duuv: poison_vec(seed),
        duvv: poison_vec(seed),
        dvvv: poison_vec(seed),
    }
}

/// Channel-independent point hull (the seam's multi-span combination).
fn hull_point<T: SpanLocate>(a: Point3<T>, b: Point3<T>) -> Point3<T> {
    Point3::new(
        a.x.enclosure_hull(b.x),
        a.y.enclosure_hull(b.y),
        a.z.enclosure_hull(b.z),
    )
}

/// Channel-independent vector hull.
fn hull_vec<T: SpanLocate>(a: Vec3<T>, b: Vec3<T>) -> Vec3<T> {
    Vec3::new(
        a.x.enclosure_hull(b.x),
        a.y.enclosure_hull(b.y),
        a.z.enclosure_hull(b.z),
    )
}

/// Which side of a breakpoint run a span lies on: the nonempty span
/// just above it in parameter, or just below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunSide {
    /// The span starting at the run.
    Above,
    /// The span ending at it.
    Below,
}

/// Which span to read a jet on in one parameter direction
/// ([`NurbsSurface::ders_beside`]): `Some((run, side))` the nonempty span
/// on `side` of breakpoint run `run`, `None` the span the parameter
/// locates, its cells hulled at a breakpoint.
pub type SpanBeside = Option<(usize, RunSide)>;

/// The knot index of the nonempty span just above (`above`) or just below
/// breakpoint run `run` of `structure`: the run's last knot, or the knot
/// before its first. `None` past either end of the knots.
fn span_beside_run(structure: &spline::KnotStructure, run: usize, side: RunSide) -> Option<usize> {
    let mult = structure.multiplicities();
    let first: usize = mult.get(..run)?.iter().sum();
    match side {
        RunSide::Above => Some(first + mult.get(run)? - 1),
        RunSide::Below => first.checked_sub(1),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod reversal_tests {
    use super::reversal_contract::assert_reversal_contract;
    use super::*;

    /// A 3×5 net whose rows and columns share no symmetry of their own,
    /// so a reversal that silently did nothing would fail every row
    /// below.
    const NET: [(f64, f64, f64); 15] = [
        (0.0, 0.0, 0.0),
        (1.0, 2.0, -1.0),
        (2.0, -1.0, 3.0),
        (3.0, 1.0, -2.0),
        (4.0, 0.5, 1.0),
        (0.5, 3.0, 1.0),
        (1.5, -2.0, 2.0),
        (2.5, 2.0, 0.0),
        (3.5, 0.0, 3.0),
        (4.5, 1.0, -1.0),
        (1.0, -1.5, 2.5),
        (2.0, 0.0, -3.0),
        (3.0, 2.5, 1.5),
        (4.0, -1.0, 0.0),
        (5.0, 1.5, 2.0),
    ];
    const WEIGHTS: [f64; 15] = [
        1.0, 2.0, 0.5, 4.0, 1.5, 0.25, 3.0, 1.0, 2.5, 0.75, 1.25, 0.5, 2.0, 1.0, 3.5,
    ];

    fn net() -> Vec<Point3<f64>> {
        NET.iter()
            .map(|(x, y, z)| Point3::new(*x, *y, *z))
            .collect()
    }

    /// `knots_u = {0,0,½,1,1}` (degree 1, `nu = 3`) and
    /// `knots_v = {0,0,0,¼,¾,1,1,1}` (degree 2, `nv = 5`): both
    /// NON-UNIFORM, each with an interior knot the clamp runs do not
    /// cover.
    fn symmetric() -> NurbsSurface<f64> {
        NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.75, 1.0, 1.0, 1.0], 2).unwrap(),
            net(),
            WEIGHTS.to_vec(),
        )
        .unwrap()
    }

    /// The first twelve points of the same net on
    /// `knots_v = {0.5,0.5,0.5,fl(0.7),3,3,3}` (degree 2, `nv = 4`): a
    /// domain off the origin whose lone interior knot is neither on the
    /// midline nor a value `lo + hi − k` reproduces in `f64`.
    fn asymmetric_v() -> NurbsSurface<f64> {
        NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            KnotVector::clamped(vec![0.5, 0.5, 0.5, 0.7, 3.0, 3.0, 3.0], 2).unwrap(),
            net()[..12].to_vec(),
            WEIGHTS[..12].to_vec(),
        )
        .unwrap()
    }

    /// Both doors on both fixtures and on a transpose, held to the one
    /// statement of the contract
    /// (`assert_reversal_contract`, `tests/reversal_contract`):
    /// `reversed_u` is the NATIVE door and `reversed_v` the derived one
    /// (the module's conjugation rule), so the contract's direct index
    /// reversal is what says the conjugation composes to the map it
    /// claims.
    #[test]
    fn both_doors_hold_the_reversal_contract_on_every_fixture() {
        for (s, name) in [
            (symmetric(), "symmetric"),
            (asymmetric_v(), "asymmetric in v"),
            (asymmetric_v().transposed(), "asymmetric in u"),
        ] {
            assert_reversal_contract(&s, name);
            let (ru, rv) = (s.reversed_u(), s.reversed_v());
            assert!(
                ru.control()[0].x != s.control()[0].x && rv.control()[0].x != s.control()[0].x,
                "{name}: the fixture's net is symmetric in neither direction, so each \
                 reversal moved it"
            );
            let ((ulo, uhi), (vlo, vhi)) = (s.knot_values_u().domain(), s.knot_values_v().domain());
            assert_eq!(
                (ru.knot_values_u().domain(), rv.knot_values_v().domain()),
                ((-uhi, -ulo), (-vhi, -vlo)),
                "{name}: the reversed chart lives on [−hi, −lo]"
            );
        }
    }

    /// A `-0.0` knot is reflected to `+0.0`: the reflection is
    /// `0 − k`, so the reversed chart's zero end carries no sign bit.
    #[test]
    fn a_signed_zero_knot_reflects_to_positive_zero() {
        let kv = KnotVector::clamped(vec![-0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let s = NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            kv,
            net()[..12].to_vec(),
            WEIGHTS[..12].to_vec(),
        )
        .unwrap();
        let r = s.reversed_v();
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(
            bits(r.knot_values_v().values()),
            bits(&[-1.0, -1.0, -1.0, -0.5, 0.0, 0.0, 0.0]),
            "every zero of the reflected vector is +0.0"
        );
        assert_eq!(
            bits(r.reversed_v().knot_values_v().values()),
            bits(&[0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0]),
            "and twice, the source's `-0.0` knot is `+0.0`"
        );
        assert_reversal_contract(&s, "a signed-zero knot");
    }
}

/// The reversal's contract, the source `sweep`'s loft rows include too.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[path = "../../tests/reversal_contract/mod.rs"]
mod reversal_contract;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod memo_tests {
    use super::*;
    use geom_core::Sym;

    /// A read inside a symbolic session leaves the floor memos empty, as
    /// the curve's speed memo is left (`curves::nurbs`'s
    /// `a_session_never_fills_the_speed_memo`); a read outside one fills
    /// it.
    #[test]
    fn a_session_never_fills_the_floor_memos() {
        use geom_core::SymBudget;
        use geom_core::sym::with_session;
        let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let s = NurbsSurface::new(
            k(),
            k(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 3.0, 0.0),
                Point3::new(2.0, 0.0, 0.0),
                Point3::new(2.0, 3.0, 0.5),
            ],
            vec![1.0, 2.0, 1.5, 1.0],
        )
        .unwrap()
        .fixture_at(Sym::<f64>::from_f64);
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let _ = with_session(budget, || (s.stretch_floor(true), s.area_floor()));
        assert!(
            s.axis_floors.get().is_none() && s.area_floor.get().is_none(),
            "a session's read filled a memo"
        );
        let _ = (s.stretch_floor(false), s.area_floor());
        assert!(
            s.axis_floors.get().is_some() && s.area_floor.get().is_some(),
            "a read outside a session left a memo empty"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod beside_tests {
    use super::*;

    /// A degree-1 fold in `u` at the knot `½`: `z` rises to `1` at the
    /// middle column and falls back, flat (quadratic) along `v`.
    fn roof() -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let mut control = Vec::new();
        for (x, z) in [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)] {
            for y in [0.0, 0.5, 1.0] {
                control.push(Point3::new(x, y, z));
            }
        }
        NurbsSurface::new(ku, kv, control, vec![1.0; 9]).unwrap()
    }

    /// **The jet beside a run reads that span's derivatives**: on the
    /// roof's crease the span below rises (`S_u = (1, 0, 2)`) and the one
    /// above falls (`(1, 0, −2)`), at the same point; `None` reads as
    /// [`NurbsSurface::ders`] does; and off the run each side reads its
    /// own span's derivative continued, the point that span's
    /// polynomial's.
    #[test]
    fn the_jet_beside_a_run_reads_that_spans_derivatives() {
        let s = roof();
        let below = s.ders_beside(0.5, 0.3, (Some((1, RunSide::Below)), None));
        let above = s.ders_beside(0.5, 0.3, (Some((1, RunSide::Above)), None));
        assert!(
            (below.du - Vec3::new(1.0, 0.0, 2.0)).norm() < 1e-12,
            "{:?}",
            below.du
        );
        assert!(
            (above.du - Vec3::new(1.0, 0.0, -2.0)).norm() < 1e-12,
            "{:?}",
            above.du
        );
        assert!((below.point - above.point).norm() < 1e-12);
        let plain = s.ders_beside(0.25, 0.3, (None, None));
        assert!(plain.du.equals_exactly(s.ders(0.25, 0.3).du));
        assert!(plain.point.equals_exactly(s.ders(0.25, 0.3).point));
        // The first run's span above is the first span; the last run has
        // none above and the first none below: poison, not a jet.
        let first = s.ders_beside(0.0, 0.3, (Some((0, RunSide::Above)), None));
        assert!(
            (first.du - Vec3::new(1.0, 0.0, 2.0)).norm() < 1e-12,
            "{:?}",
            first.du
        );
        assert!(
            s.ders_beside(0.0, 0.3, (Some((0, RunSide::Below)), None))
                .du
                .x
                .is_nan()
        );
        assert!(
            s.ders_beside(1.0, 0.3, (Some((2, RunSide::Above)), None))
                .du
                .x
                .is_nan()
        );
    }
}

/// **The knot algebra keeps a collapsed side one stored point**: a net
/// whose side `v = 0` is one point (a `−0` coordinate in it), through
/// `u` insertion, refinement and elevation, at `f64` and at the symbolic
/// scalar, whose blend of a node with itself is another node unless it
/// is kept (`Column::through`).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod a_collapsed_side_through_the_knot_algebra {
    use super::*;
    use geom_core::spline::KnotVector;

    fn net() -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let p = Point3::new(0.1, -0.0, 0.3);
        let mut control = Vec::new();
        for iu in 0..3_u32 {
            for iv in 0..3_u32 {
                control.push(if iv == 0 {
                    p
                } else {
                    Point3::new(
                        f64::from(iu) + 0.37,
                        f64::from(iv) * 1.3,
                        0.7 * f64::from(iu),
                    )
                });
            }
        }
        let w = vec![1.0, 1.3, 0.8, 0.9, 1.1, 1.2, 1.0, 0.7, 1.4];
        NurbsSurface::new(ku, kv, control, w).unwrap()
    }

    fn v_low_one<T: Real>(s: &NurbsSurface<T>) -> bool {
        let (nu, nv) = s.control_counts();
        let c = s.control();
        (0..nu).all(|iu| geom_core::bit_identity::one_stored_point(&c[iu * nv], &c[0]))
    }

    #[test]
    fn a_collapsed_side_stays_one_point_through_insertion_refinement_and_elevation() {
        let s = net();
        assert!(v_low_one(&s), "as built");
        for (what, t) in [
            ("insert", s.insert_knot_u(0.37, 1).unwrap()),
            ("refine", s.refine_knots_u(&[0.2, 0.61]).unwrap()),
            ("elevate", s.elevate_degree_u(2).unwrap()),
        ] {
            assert!(v_low_one(&t), "f64 {what}");
        }
        let sym = s.fixture_at(geom_core::Sym::<f64>::from_f64);
        for (what, t) in [
            ("insert", sym.insert_knot_u(0.37, 1).unwrap()),
            ("refine", sym.refine_knots_u(&[0.2, 0.61]).unwrap()),
            ("elevate", sym.elevate_degree_u(2).unwrap()),
        ] {
            assert!(v_low_one(&t), "symbolic {what}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod one_column {
    use super::*;
    use geom_core::test_support::RawEnds as _;

    /// **A surface over one column of weights says that they do not change
    /// along `v`, and one over the same brackets handed in place by place
    /// does not**: two equal brackets may hold two weights. What it says goes
    /// with it through every map of the net. Numbers are compared, so there
    /// the two doors say the same. *Breaks if* equal brackets are taken for
    /// one weight, or a map drops the mark or leaves it on the old axis.
    #[test]
    fn a_surface_says_its_weights_are_one_column_only_where_it_wrote_them_so() {
        let segment = || KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let knots = || Knots::from(segment()).map(Interval::from_f64).unwrap();
        let net = || -> Vec<Point3<Interval>> {
            [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
                .map(|(x, y)| Point3::new(x, y, x * y).map(Interval::from_f64))
                .to_vec()
        };
        let says = |s: &NurbsSurface<Interval>| {
            let along = s.weights_constant();
            [along.u, along.v]
        };
        let (a, b) = (
            Interval::from_bounds(0.7, 0.8),
            Interval::from_bounds(0.9, 1.0),
        );
        let written = NurbsSurface::over_one_column(knots(), knots(), net(), &[a, b]).unwrap();
        let handed = NurbsSurface::new(knots(), knots(), net(), vec![a, a, b, b]).unwrap();
        assert_eq!((says(&written), says(&handed)), ([false, true], [false; 2]));
        assert_eq!(says(&written.transposed()), [true, false]);
        for kept in [
            written.reversed_u(),
            written.reversed_v(),
            written.map_points(|p| p),
            written.map_points_indexed(|_, p| p),
            written.with_rect_memo(),
        ] {
            assert_eq!(says(&kept), [false, true]);
        }
        let piece = written.over_rows(knots(), [1, 0]).unwrap();
        assert_eq!(says(&piece), [false, true]);
        let held = piece.held_weights();
        assert_eq!(
            [held[0].hi(), held[2].hi()],
            [1.0, 0.8],
            "its rows, in order"
        );
        assert!(written.over_rows(knots(), [0]).is_err(), "a row short");
        assert!(written.over_rows(knots(), [0, 2]).is_err(), "a row past it");
        let numbers = [0.7, 0.7, 0.9, 0.9].map(Interval::from_f64).to_vec();
        let handed = NurbsSurface::new(knots(), knots(), net(), numbers).unwrap();
        assert_eq!(says(&handed), [false, true]);
    }

    /// **A net whose weights are one symbol along a direction says so with
    /// no word from its maker**, over a box too, where each weight is a
    /// bracket: `w` and `√w` a row each. Another symbol over the same box is
    /// another weight. *Breaks if* `new` reads the brackets and not the
    /// symbols, or sees one direction for the other.
    #[test]
    fn a_net_of_one_symbol_a_row_says_its_weights_are_one_column() {
        use geom_core::{ParamSymbol, Sym, SymBudget};
        type S = Sym<Interval>;
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (says, _) = geom_core::sym::with_session(budget, || {
            let segment = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
            let knots = Knots::from(segment).map(S::from_f64).unwrap();
            let net: Vec<Point3<S>> = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
                .map(|(x, y)| Point3::new(x, y, 0.0).map(S::from_f64))
                .to_vec();
            let boxed = |k| {
                let over = Interval::from_bounds(0.7, 0.8);
                S::param_over(ParamSymbol::new(k), over, 0.7, 0.8)
            };
            let (a, b) = (boxed(1), boxed(2));
            [
                vec![a, a, a.sqrt(), a.sqrt()],
                vec![a, a.sqrt(), a, a.sqrt()],
                vec![a, b, a, a],
            ]
            .map(|w| {
                let s = NurbsSurface::new(knots.clone(), knots.clone(), net.clone(), w).unwrap();
                let along = s.weights_constant();
                [along.u, along.v]
            })
        });
        assert_eq!(says, [[false, true], [true, false], [false; 2]]);
    }

    /// **A half space that holds every vector of
    /// [`NurbsSurface::rect_slopes`] holds the partial all over the
    /// rectangle**, on a net of one weight and on a rational one, inside a knot
    /// cell and across a knot. *Breaks if* a cell the rectangle meets is left
    /// out, or a coefficient is read without the weights' own slope.
    #[test]
    fn a_half_space_of_the_slopes_holds_the_partial() {
        use geom_core::scalar_map::Included as _;
        let quadratic = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
        let points: Vec<Point3<f64>> = (0..16)
            .map(|k| {
                let (i, j) = (f64::from(k / 4), f64::from(k % 4));
                Point3::new(i + 0.3 * j * j, j - 0.2 * i * j, (i * 1.3 + j * 0.7).sin())
            })
            .collect();
        let varied = (0..16).map(|k| 1.0 + 0.4 * f64::from(k * 7 % 5)).collect();
        let mut held = 0;
        for weights in [vec![2.0; 16], varied] {
            let net = NurbsSurface::new(
                quadratic.clone(),
                quadratic.clone(),
                points.clone(),
                weights,
            )
            .unwrap()
            .included::<Interval>();
            for (u, v) in [((0.05, 0.15), (0.6, 0.7)), ((0.35, 0.45), (0.3, 0.5))] {
                let lists = net.rect_slopes(u, v).unwrap();
                for turn in 0..60 {
                    let (a, b) = (f64::from(turn) * 0.1047, f64::from(turn) * 0.2718);
                    let way = Vec3::new(a.cos() * b.cos(), a.sin() * b.cos(), b.sin())
                        .map(Interval::from_f64);
                    for (axis, list) in lists.iter().enumerate() {
                        if !list.iter().all(|d| d.dot(way).lo() > 0.0) {
                            continue;
                        }
                        held += 1;
                        for place in 0..25 {
                            let at = |(lo, hi): (f64, f64), k: i32| {
                                lo + (hi - lo) * (0.1 + 0.2 * f64::from(k))
                            };
                            let jet = net.point_ders(at(u, place / 5), at(v, place % 5));
                            let partial = [jet.du, jet.dv][axis];
                            assert!(partial.dot(way).hi() > 0.0, "{axis}, {turn}: {partial:?}");
                        }
                    }
                }
            }
        }
        assert!(held > 100, "the lists lie in half spaces: {held}");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod meet_tests {
    use super::*;
    use geom_core::test_support::RawEnds as _;

    fn v(lo: f64, hi: f64) -> Vec3<Interval> {
        let x = Interval::from_bounds(lo, hi);
        Vec3::new(x, x, x)
    }

    /// **Two readings of a partial that are disjoint refuse, loud**
    /// ([`meet_vec`]): no sound pair can be, so a debug build fails its
    /// assertion and a release build answers NaI, never the first reading.
    #[test]
    #[cfg_attr(
        debug_assertions,
        should_panic(expected = "two readings of one real are disjoint")
    )]
    fn a_disjoint_pair_of_readings_is_refused() {
        let got = meet_vec(v(1.0, 2.0), Some(v(3.0, 4.0)));
        assert!(
            [got.x, got.y, got.z].iter().all(|c| Real::is_poison(*c)),
            "a disjoint meet poisons: {got:?}"
        );
    }

    /// Overlapping readings meet at their intersection; an absent,
    /// unbounded or uncertified second reading leaves the first.
    #[test]
    fn a_meet_narrows_to_the_overlap_and_skips_what_it_cannot_read() {
        let got = meet_vec(v(1.0, 3.0), Some(v(2.0, 4.0)));
        assert_eq!((got.x.lo(), got.x.hi()), (2.0, 3.0), "the overlap");
        assert!(got.x.is_certified(), "both certified: {got:?}");
        let unbounded = Interval::from_bounds(f64::NEG_INFINITY, 4.0);
        let uncertified = Interval::from_bounds(-1.0, 1.0).sqrt() * Interval::from_f64(0.0);
        for (what, b) in [
            ("absent", None),
            (
                "unbounded",
                Some(Vec3::new(unbounded, unbounded, unbounded)),
            ),
            (
                "uncertified",
                Some(Vec3::new(uncertified, uncertified, uncertified)),
            ),
        ] {
            let got = meet_vec(v(1.0, 3.0), b);
            assert_eq!((got.x.lo(), got.x.hi()), (1.0, 3.0), "{what}: {got:?}");
        }
    }
}
