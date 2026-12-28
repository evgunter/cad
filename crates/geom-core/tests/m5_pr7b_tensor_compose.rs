//! **M5 PR 7b acceptance — tensor-product Bernstein composition**
//! (spec §5's tensor-compose unit rows):
//!
//! 1. The hull bound is a **true sup bound**: dense-scan falsification
//!    probe, ≥1e5 samples against an independent `f64` rational
//!    oracle, ratio ≥ 1.0 — on an aligned pair, on a knot-mismatched
//!    pair (the merged-break path), and on a cell-straddling pcurve.
//!    Three of those rows also state a CEILING, each measured on its
//!    own geometry against the enclosure the composition exists to
//!    beat; the bicubic budget row states in place why it can carry
//!    no honest one. The remaining `falsify` callers — refinement and
//!    the far-origin shift — bound their result against ANOTHER BOUND
//!    rather than against the truth, which is a different claim.
//! 2. The cancellation row: a constructed `S`, `P`, `C` with
//!    `S(P(t)) ≡ C(t)` exactly — the composite bound lands at ring
//!    rounding (~1e-15), where any hull-then-difference enclosure is
//!    O(1) (the review M2 finding, pinned as behavior).
//! 3. Refusal-on-zero-denominator: a weight extension that changes sign
//!    inside the reachable window refuses the bound (NaN), never
//!    panics, never understates.
//! 4. Degree: the largest SSI-realistic composition (bicubic × bicubic
//!    against cubic curves, composite degree 21) completes finite, and so
//!    does one whose composite passes the last binomials an `f64` holds.
//! 5. Ring-lane bit-replay: the whole pipeline is deterministic to the
//!    bit (D9).
//! 6. Typed refusals at the entry points (closed `ComposeError`).
//!
//! These rows are ε-independent (pure certification arithmetic; no `Tolerance`
//! read), so the battery's ε sweep changes nothing here by design —
//! and every ratio below was confirmed BIT-IDENTICAL across the
//! battery's three ε legs (`ci-filter.py`'s `EPS_ROWS`: default,
//! 1e-6, 1e-12, where default is the compiled `DEFAULT_EPS = 1e-9`).
//! A multi-ε measurement of these ceilings is therefore degenerate:
//! the legs are the same run. What varies them is the geometry and
//! the mechanism, which is why each ceiling below is measured per row
//! against a DEGRADED reading of its own fixture.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Interval;
use geom_core::interval::certification::Certification;
use geom_core::spline::compose::tensor::{SurfaceCertData, surface_curve_residual};
use geom_core::spline::compose::{ComposeError, CurveCertData};
use geom_core::spline::{KnotVector, basis};
use test_utils::tightness::{Anchor, Sup, control_net_box_diagonal};

// ---------------------------------------------------------------------
// Independent f64 rational oracles (basis functions only — no ring, no
// decomposition, no compose code path)
// ---------------------------------------------------------------------

fn curve_eval(kv: &KnotVector, w: &[f64], coords: &[Vec<f64>], t: f64) -> Vec<f64> {
    let span = kv.span_at(t).expect("a numeric parameter");
    let n = basis::basis_funs(span, t);
    let mut den = 0.0;
    let mut num = vec![0.0; coords.len()];
    for (j, nj) in n.iter().enumerate() {
        let i = span.first_control() + j;
        let cw = nj * w[i];
        den += cw;
        for (d, ch) in coords.iter().enumerate() {
            num[d] += cw * ch[i];
        }
    }
    num.iter().map(|v| v / den).collect()
}

/// Row-major `iu·nv + iv` control layout, like the kernel's surfaces.
fn surf_eval(
    ku: &KnotVector,
    kv: &KnotVector,
    w: &[f64],
    coords: &[Vec<f64>],
    u: f64,
    v: f64,
) -> [f64; 3] {
    let nv = kv.control_count();
    let (Some(su), Some(sv)) = (ku.span_at(u), kv.span_at(v)) else {
        panic!("a numeric parameter pair");
    };
    let nu_b = basis::basis_funs(su, u);
    let nv_b = basis::basis_funs(sv, v);
    let mut den = 0.0;
    let mut num = [0.0f64; 3];
    for (a, na) in nu_b.iter().enumerate() {
        let iu = su.first_control() + a;
        for (b, nb) in nv_b.iter().enumerate() {
            let iv = sv.first_control() + b;
            let idx = iu * nv + iv;
            let cw = na * nb * w[idx];
            den += cw;
            for (d, ch) in coords.iter().enumerate() {
                num[d] += cw * ch[idx];
            }
        }
    }
    [num[0] / den, num[1] / den, num[2] / den]
}

fn lift(coords: &[Vec<f64>]) -> Vec<Vec<Interval>> {
    coords
        .iter()
        .map(|ch| ch.iter().map(|x| Interval::point(*x)).collect())
        .collect()
}

// ---------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------

/// A curved bicubic × linear wall with non-unit weights (the rational
/// path must be exercised, not just the polynomial one). Row-major
/// `iu·nv + iv`, `nv = 2`.
fn wall() -> (KnotVector, KnotVector, Vec<f64>, Vec<Vec<f64>>) {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let cols = [(0.0, 0.0), (0.35, 0.18), (0.70, -0.12), (1.05, 0.04)];
    let mut x = Vec::new();
    let mut y = Vec::new();
    let mut z = Vec::new();
    for (cx, cy) in cols {
        x.extend([cx, cx]);
        y.extend([cy, cy]);
        z.extend([0.0, 0.8]);
    }
    let weights = vec![1.0, 1.2, 0.9, 1.0, 1.1, 1.0, 1.0, 0.8];
    (ku, kv, weights, vec![x, y, z])
}

/// A cubic parameter curve crossing the wall's chart diagonally, and a
/// deliberately imperfect cubic carrier near (not on) the composite —
/// the residual is genuinely nonzero, so the falsification ratio is a
/// statement about a real function, not about zero.
fn pcurve_data() -> (KnotVector, Vec<f64>, Vec<Vec<f64>>) {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let u = vec![0.05, 0.3, 0.5, 0.75, 0.95];
    let v = vec![0.1, 0.35, 0.6, 0.7, 0.9];
    let w = vec![1.0, 1.1, 1.0, 0.9, 1.0];
    (kv, w, vec![u, v])
}

fn carrier_data() -> (KnotVector, Vec<f64>, Vec<Vec<f64>>) {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    // Roughly along the wall's image of the pcurve, off by ~1e-2.
    let x = vec![0.05, 0.3, 0.52, 0.76, 0.99];
    let y = vec![0.02, 0.1, 0.05, -0.02, 0.03];
    let z = vec![0.08, 0.3, 0.47, 0.56, 0.72];
    let w = vec![1.0, 1.0, 1.05, 1.0, 1.0];
    (kv, w, vec![x, y, z])
}

/// `|S(P(t)) − C(t)|` at `t`, entirely through the f64 oracles.
fn oracle_residual(
    wall: &(KnotVector, KnotVector, Vec<f64>, Vec<Vec<f64>>),
    pc: &(KnotVector, Vec<f64>, Vec<Vec<f64>>),
    ca: &(KnotVector, Vec<f64>, Vec<Vec<f64>>),
    t: f64,
) -> f64 {
    let p = curve_eval(&pc.0, &pc.1, &pc.2, t);
    let c = curve_eval(&ca.0, &ca.1, &ca.2, t);
    let s = surf_eval(&wall.0, &wall.1, &wall.2, &wall.3, p[0], p[1]);
    ((s[0] - c[0]).powi(2) + (s[1] - c[1]).powi(2) + (s[2] - c[2]).powi(2)).sqrt()
}

/// The composite sup bound for a (wall, pcurve, carrier) triple.
fn sup_of(
    wall: &(KnotVector, KnotVector, Vec<f64>, Vec<Vec<f64>>),
    pc: &(KnotVector, Vec<f64>, Vec<Vec<f64>>),
    ca: &(KnotVector, Vec<f64>, Vec<Vec<f64>>),
    extra: &[f64],
) -> f64 {
    let (sx, px, cx) = (lift(&wall.3), lift(&pc.2), lift(&ca.2));
    let s = SurfaceCertData::new(&wall.0, &wall.1, &wall.2, &sx).unwrap();
    let p = CurveCertData::new(&pc.0, &pc.1, &px).unwrap();
    let c = CurveCertData::new(&ca.0, &ca.1, &cx).unwrap();
    surface_curve_residual(&s, &p, &c, extra)
        .unwrap()
        .sup_bound()
}

/// The dense-scan falsification probe: `samples` oracle evaluations,
/// the observed max, and the bound it must dominate.
fn falsify(
    wall: &(KnotVector, KnotVector, Vec<f64>, Vec<Vec<f64>>),
    pc: &(KnotVector, Vec<f64>, Vec<Vec<f64>>),
    ca: &(KnotVector, Vec<f64>, Vec<Vec<f64>>),
    extra: &[f64],
    samples: usize,
) -> (f64, f64) {
    let sup = sup_of(wall, pc, ca, extra);
    let (t0, t1) = pc.0.domain();
    let mut max = 0.0f64;
    for i in 0..=samples {
        #[allow(clippy::cast_precision_loss)]
        let t = t0 + (t1 - t0) * (i as f64 / samples as f64);
        let r = oracle_residual(wall, pc, ca, t);
        if r > max {
            max = r;
        }
    }
    (sup, max)
}

// ---------------------------------------------------------------------
// Row 1: the hull bound is a true sup bound (dense-scan falsification)
// ---------------------------------------------------------------------

#[test]
fn the_bound_dominates_a_dense_scan_on_the_aligned_pair() {
    let (w, p, c) = (wall(), pcurve_data(), carrier_data());
    let (sup, max) = falsify(&w, &p, &c, &[], 100_000);
    assert!(sup.is_finite(), "bound must be finite here, got {sup}");
    // And the bound is TIGHT — the whole point of the composition. The
    // ceiling is set against the enclosure the composition exists to
    // beat: replacing `cell_residual`'s coefficient subtraction with a
    // hull-then-difference of the two hulls — still sound, a pure
    // tightness loss — takes this row from 1.043x the sampled truth to
    // 20.842x. A second degradation is the one the norm reading
    // replaced: folding each coordinate's coefficient maximum Euclidean
    // per cell reads 1.485x (the whole-domain fold read 1.491x). 1.2
    // is 15% over the healthy ratio and under both. The whole-object box would admit 45.707x, which is
    // a necessary check on the ceiling and NOT what makes it a guard —
    // the degraded reading is what does, and it sits well under the
    // box (`test_utils::tightness`).
    Sup::new("aligned pair", sup, max)
        .truth_at_least(
            1e-3,
            "`carrier_data` is authored ~1e-2 m off the wall's image of the pcurve, \
             so a residual under this means the two curves have converged and the \
             falsification probe is scanning zero",
        )
        .dominates()
        .within(
            1.2,
            0.0,
            Anchor::ObjectBox(control_net_box_diagonal(&[&w.3, &c.2])),
            "the composite bound lost the cancellation — the degraded reading here \
             is 20.842x",
        );
}

#[test]
fn the_bound_dominates_when_the_two_curves_disagree_on_knots() {
    // The merged-break path: carrier on a DIFFERENT interior knot set
    // than the pcurve (0.25/0.75 vs 0.5). Exact insertion, still sound.
    let (w, p, _) = (wall(), pcurve_data(), ());
    let kv =
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.25, 0.75, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let x = vec![0.05, 0.25, 0.5, 0.7, 0.9, 0.99];
    let y = vec![0.02, 0.12, 0.06, -0.01, 0.0, 0.03];
    let z = vec![0.08, 0.25, 0.45, 0.5, 0.6, 0.72];
    let ca = (kv, vec![1.0; 6], vec![x, y, z]);
    let (sup, max) = falsify(&w, &p, &ca, &[], 100_000);
    assert!(sup.is_finite(), "bound must be finite here, got {sup}");
    // Exact insertion costs no tightness: the merged-break bound tracks
    // the residual's own scale (1.012x) as closely as the aligned
    // pair's does (1.043x). Under the hull-then-difference enclosure
    // this row reads 6.730x, and a per-cell componentwise fold reads
    // 1.309x, so 1.2 sits under both and 19% over the healthy one. The whole-object box would admit
    // 16.000x — a ceiling anywhere under that passes the anchor while
    // saying nothing, which is why the degraded reading is the
    // evidence and the box is only a floor under the argument.
    Sup::new("merged-break carrier", sup, max)
        .truth_at_least(
            1e-2,
            "this row's own six-point carrier sits ~1e-2 m off the composite on a \
             DIFFERENT interior knot set; a residual under this means the exact \
             insertion collapsed it onto the pcurve's breaks and the merged-break \
             path is no longer being exercised",
        )
        .dominates()
        .within(
            1.2,
            0.0,
            Anchor::ObjectBox(control_net_box_diagonal(&[&w.3, &ca.2])),
            "the merged-break path lost the cancellation — the degraded reading \
             here is 6.730x",
        );
}

#[test]
fn the_bound_dominates_when_the_pcurve_straddles_surface_cells() {
    // A wall with an interior knot line in u: spans of the pcurve
    // whose window straddles it are hulled across BOTH cells.
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let kvv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let xs = [0.0, 0.3, 0.7, 1.0];
    let ys = [0.0, 0.2, -0.1, 0.05];
    let mut x = Vec::new();
    let mut y = Vec::new();
    let mut z = Vec::new();
    for i in 0..4 {
        x.extend([xs[i], xs[i]]);
        y.extend([ys[i], ys[i]]);
        z.extend([0.0, 1.0]);
    }
    let w = (ku, kvv, vec![1.0; 8], vec![x, y, z]);
    let (p, c) = (pcurve_data(), carrier_data());
    let (sup, max) = falsify(&w, &p, &c, &[], 100_000);
    assert!(sup.is_finite(), "bound must be finite here, got {sup}");
    // The fixture must actually straddle. A pcurve confined to one cell
    // measures the same residual, so the floor below cannot detect this
    // and nothing else in the row would: assert the crossing itself.
    let (u_lo, u_hi) = p.2[0]
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| {
            (l.min(*v), h.max(*v))
        });
    assert!(
        u_lo < 0.5 && u_hi > 0.5,
        "this row is about the CROSS-CELL hull, but the pcurve's u range \
         [{u_lo}, {u_hi}] does not cross the wall's interior knot at 0.5"
    );
    // Straddling costs tightness and this states how much: the window is
    // bounded on BOTH cells, the neighbour through its polynomial
    // extension — 3.051x the true residual against the aligned pair's
    // 1.043x. Under the hull-then-difference enclosure it reads 4.622x,
    // so 3.7 is the value that separates the two, with 21% over the
    // healthy ratio and 20% under the degraded one. It does NOT
    // separate the norm reading from a componentwise fold (3.264x); the
    // aligned and merged-break rows and the rotation row do. That narrowness is
    // the finding: on this fixture the cross-cell union and a lost
    // cancellation are nearly the same size, and the file's actual
    // cancellation witness is
    // `an_exact_composite_bounds_at_ring_rounding_not_at_the_variation`,
    // which dies outright under that enclosure.
    Sup::new("cell-straddling pcurve", sup, max)
        .truth_at_least(
            1e-2,
            "the residual across the two-cell wall is an order larger than the \
             single-cell one; a value under this means the cross-cell image and \
             the carrier have converged and the union hull below has nothing to \
             enclose",
        )
        .dominates()
        .within(
            3.7,
            0.0,
            Anchor::ObjectBox(control_net_box_diagonal(&[&w.3, &c.2])),
            "the cross-cell bound is no longer residual-scaled — the degraded \
             reading here is 4.622x, and the whole-object box would admit 7.744x",
        );
}

#[test]
fn refinement_breaks_tighten_without_ever_undercutting() {
    let (w, p, c) = (wall(), pcurve_data(), carrier_data());
    let coarse = sup_of(&w, &p, &c, &[]);
    #[allow(clippy::cast_precision_loss)]
    let fine_breaks: Vec<f64> = (1..64).map(|i| i as f64 / 64.0).collect();
    let (fine, max) = falsify(&w, &p, &c, &fine_breaks, 100_000);
    assert!(fine >= max, "refined bound undercuts: {fine:e} < {max:e}");
    assert!(
        fine <= coarse,
        "refinement must not loosen: {fine:e} > {coarse:e}"
    );
}

#[test]
fn a_far_from_origin_wall_bounds_at_the_representation_floor() {
    // The center-shift row (fix pass, review MINOR 2): the same
    // realistic wall/pcurve/carrier triple translated 1e6 m from the
    // origin. The +1e6 rounds each control coordinate (half-ulp(1e6)
    // ≈ 5.8e-11), so the translated TRUTH is the near-origin truth
    // plus ~1e-10 of representation noise — and the composite bound
    // must stay at that floor, not at the unshifted pipeline's
    // magnitude-scaled ~1e-6 failure mode. Still a bound (dense-scan
    // dominated) and still tight (tracks the translated truth).
    //
    // The full plane×NURBS operation does NOT run at 1e6 m today —
    // foot-point projection and the exhaustiveness sweep hit their own
    // representation floors first (typed refusals, pre-existing
    // machinery) — so the certification-grade far-origin pin lives
    // here, on the limb-2 composite itself.
    let (mut w, p, mut c) = (wall(), pcurve_data(), carrier_data());
    let near = sup_of(&w, &p, &c, &[]);
    for ch in 0..3 {
        for v in w.3[ch].iter_mut() {
            *v += 1.0e6;
        }
        for v in c.2[ch].iter_mut() {
            *v += 1.0e6;
        }
    }
    let (far, max) = falsify(&w, &p, &c, &[], 100_000);
    assert!(far.is_finite() && far >= max, "far {far:e}, max {max:e}");
    // Band-relative sameness: the residual here is O(1e-2), so the
    // translation's ~1e-10 noise must be invisible at the bound's own
    // scale — far and near agree to well under a percent.
    assert!(
        (far - near).abs() <= 1e-2 * near,
        "far-origin bound left the near-origin bound: {far:e} vs {near:e}"
    );
}

// ---------------------------------------------------------------------
// Row 2: the cancellation survives composition-then-hull
// ---------------------------------------------------------------------

#[test]
fn an_exact_composite_bounds_at_ring_rounding_not_at_the_variation() {
    // S(u,v) = (u, v, u+v) as a bilinear patch; P(t) = (t, t²) as a
    // quadratic Bézier; C(t) = S(P(t)) = (t, t², t+t²) authored EXACTLY
    // as a quadratic Bézier. The residual is identically zero, but both
    // S∘P and C individually sweep O(1) across the single span — any
    // hull-then-difference enclosure (midpoint + two variation radii)
    // reports that O(1) motion. The composite must report ~1e-15:
    // the cancellation happens between coefficients that are the same
    // ring numbers, before any hull is taken.
    let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    // Row-major iu·nv+iv with nv = 2: corners (u,v) = 00, 01, 10, 11.
    let w = (
        ku,
        kv,
        vec![1.0; 4],
        vec![
            vec![0.0, 0.0, 1.0, 1.0],
            vec![0.0, 1.0, 0.0, 1.0],
            vec![0.0, 1.0, 1.0, 2.0],
        ],
    );
    let kq = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let p = (
        kq.clone(),
        vec![1.0; 3],
        vec![vec![0.0, 0.5, 1.0], vec![0.0, 0.0, 1.0]],
    );
    let c = (
        kq,
        vec![1.0; 3],
        vec![
            vec![0.0, 0.5, 1.0],
            vec![0.0, 0.0, 1.0],
            vec![0.0, 0.5, 2.0],
        ],
    );
    let sup = sup_of(&w, &p, &c, &[]);
    assert!(
        sup <= 1e-12,
        "the cancellation was lost in the coefficients: sup = {sup:e}"
    );
    // The same identity holds through the falsification harness.
    let (sup2, max) = falsify(&w, &p, &c, &[], 100_000);
    assert!(sup2 >= max && max <= 1e-12, "sup {sup2:e}, max {max:e}");
}

// ---------------------------------------------------------------------
// Row 3: zero-touching denominator is refused loudly
// ---------------------------------------------------------------------

#[test]
fn a_sign_changing_weight_extension_refuses_the_bound() {
    // Bilinear patch on [0,1]² whose weight function along v is
    // w(u,·) = 1 + 99u; the pcurve runs u from −0.5 to 1, so the
    // boundary cell's polynomial extension (the documented domain
    // posture) sees the weight change sign inside the reachable
    // window. Interval arithmetic refuses the zero-touching divisor: the bound is
    // NaN — refused, not panicked, and it fails any ≤ ε comparison.
    let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let w = (
        ku,
        kv,
        vec![1.0, 1.0, 100.0, 100.0],
        vec![
            vec![0.0, 0.0, 1.0, 1.0],
            vec![0.0, 1.0, 0.0, 1.0],
            vec![0.0, 0.0, 0.0, 0.0],
        ],
    );
    let kl = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let p = (
        kl.clone(),
        vec![1.0; 2],
        vec![vec![-0.5, 1.0], vec![0.5, 0.5]],
    );
    let c = (
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![1.0; 2],
        vec![vec![0.0, 1.0], vec![0.0, 0.0], vec![0.0, 0.0]],
    );
    let sup = sup_of(&w, &p, &c, &[]);
    assert!(sup.is_nan(), "expected a refusal, got {sup:e}");
}

// ---------------------------------------------------------------------
// Row 4: the degree
// ---------------------------------------------------------------------

/// A degree (du, dv) single-patch surface with `S(u,v) ≈ paraboloid`.
fn elevated_patch(du: usize, dv: usize) -> (KnotVector, KnotVector, Vec<f64>, Vec<Vec<f64>>) {
    let clamp = |d: usize| {
        let mut k = vec![0.0; d + 1];
        k.extend(vec![1.0; d + 1]);
        KnotVector::clamped(k, d).unwrap()
    };
    let (ku, kv) = (clamp(du), clamp(dv));
    let (nu, nv) = (du + 1, dv + 1);
    let mut x = Vec::new();
    let mut y = Vec::new();
    let mut z = Vec::new();
    #[allow(clippy::cast_precision_loss)]
    for iu in 0..nu {
        for iv in 0..nv {
            let (gu, gv) = (iu as f64 / du as f64, iv as f64 / dv as f64);
            x.push(gu);
            y.push(gv);
            z.push(0.3 * gu * gu + 0.2 * gv);
        }
    }
    (ku, kv, vec![1.0; nu * nv], vec![x, y, z])
}

#[test]
fn a_bicubic_bicubic_composition_completes() {
    // The largest SSI-realistic shape: bicubic × bicubic wall, cubic
    // pcurve and carrier — composite degree 3·(3+3)+3 = 21.
    // It must complete with a finite, sound bound.
    //
    //
    // **The tightest ceiling in this file, and it is tight because the
    // fixture leaves little room.** The healthy ratio is 1.000x the
    // sampled truth; a TOTAL loss of the cancellation — `cell_residual`
    // hulling each product and then subtracting — reads 1.809x. That is
    // under a factor of two of separation, against the aligned row's
    // twenty-fold. The cause is the fixture: the paraboloid patch and
    // the carrier are nearly as far apart as the object is big (a
    // residual of 0.910 m inside a box of 1.600 m), so the enclosure
    // has almost nothing to be tight about and the whole-object box
    // admits only 1.757x. 1.3 sits 30% over the healthy reading and 28%
    // under the degraded one — narrow, but the whole computation is
    // pure certification arithmetic and bit-identical across the battery, so the
    // margin is real rather than noise budget. If a legitimate change
    // moves it, this row reds with both numbers in the message and the
    // literal is re-measured rather than widened.
    let w = elevated_patch(3, 3);
    let (p, c) = (pcurve_data(), carrier_data());
    let (sup, max) = falsify(&w, &p, &c, &[], 100_000);
    assert!(sup.is_finite(), "the composition refused: {sup:e}");
    Sup::new("bicubic x bicubic at degree 21", sup, max)
        .truth_at_least(
            1e-1,
            "the paraboloid patch and the carrier are genuinely apart, so the \
             domination is a statement about a real function",
        )
        .dominates()
        .within(
            1.3,
            0.0,
            Anchor::ObjectBox(control_net_box_diagonal(&[&w.3, &c.2])),
            "the composition lost the cancellation — the degraded \
             reading here is 1.809x, the narrowest separation in this file",
        );
}

/// **Past the binomials an `f64` holds the composition still certifies.**
/// Bidegree (9, 9) against cubic curves composes to degree
/// 3·(9+9)+3 = 57 and (13, 9) to 69, whose weights enter as enclosures:
/// the bound is finite and dominates the residual sampled off the
/// surface and the curves, and stays near it.
#[test]
fn a_composition_past_the_exact_binomials_certifies() {
    for (du, dv) in [(9, 9), (13, 9)] {
        let w = elevated_patch(du, dv);
        let (p, c) = (pcurve_data(), carrier_data());
        let (sup, max) = falsify(&w, &p, &c, &[], 2_000);
        assert!(sup.is_finite(), "({du}, {dv}) refused: {sup:e}");
        Sup::new("a composite past degree 56", sup, max)
            .truth_at_least(1e-1, "the paraboloid patch and the carrier are apart")
            .dominates()
            .within(
                1.3,
                0.0,
                Anchor::ObjectBox(control_net_box_diagonal(&[&w.3, &c.2])),
                "the composition lost the cancellation",
            );
    }
}

// ---------------------------------------------------------------------
// Row 5: ring-lane bit-replay (D9)
// ---------------------------------------------------------------------

#[test]
fn the_pipeline_is_deterministic_to_the_bit() {
    let (w, p, c) = (wall(), pcurve_data(), carrier_data());
    let (sx, px, cx) = (lift(&w.3), lift(&p.2), lift(&c.2));
    let run = || {
        let s = SurfaceCertData::new(&w.0, &w.1, &w.2, &sx).unwrap();
        let pd = CurveCertData::new(&p.0, &p.1, &px).unwrap();
        let cd = CurveCertData::new(&c.0, &c.1, &cx).unwrap();
        surface_curve_residual(&s, &pd, &cd, &[0.1, 0.9]).unwrap()
    };
    let (a, b) = (run(), run());
    assert_eq!(a.breaks(), b.breaks());
    assert_eq!(a.span_bounds().len(), b.span_bounds().len());
    for (ra, rb) in a.span_bounds().iter().zip(b.span_bounds().iter()) {
        assert_eq!(ra.to_bits(), rb.to_bits());
    }
    assert_eq!(a.sup_bound().to_bits(), b.sup_bound().to_bits());
}

// ---------------------------------------------------------------------
// Row 6: typed refusals at the entry points
// ---------------------------------------------------------------------

#[test]
fn the_domain_mismatch_message_carries_the_recourse_exactly_once() {
    // S6/S9 acceptance style for the arm PR 7b added: one situation,
    // one recourse sentence appearing EXACTLY once, both domains
    // riding the payload as data.
    let e = ComposeError::DomainMismatch {
        a: (0.0, 1.0),
        b: (0.0, 2.5),
    };
    let msg = format!("{e}");
    assert_eq!(
        msg.matches("refit the pair on one parameterization")
            .count(),
        1,
        "the recourse fragment must appear exactly once: {msg}"
    );
    assert_eq!(
        msg.matches("the shared-parameter identity").count(),
        1,
        "the identity is named exactly once: {msg}"
    );
    assert!(
        msg.contains("[0, 1]") && msg.contains("[0, 2.5]"),
        "both domains as payload data: {msg}"
    );
}

#[test]
fn the_entry_points_refuse_typed() {
    let (w, p, c) = (wall(), pcurve_data(), carrier_data());
    let (sx, px, cx) = (lift(&w.3), lift(&p.2), lift(&c.2));

    // Surface: weight count, weight sign, channel count.
    match SurfaceCertData::new(&w.0, &w.1, &w.2[..4], &sx) {
        Err(ComposeError::Structure(_)) => {}
        other => panic!("weight count: {other:?}"),
    }
    let bad_w: Vec<f64> =
        w.2.iter()
            .enumerate()
            .map(|(i, x)| if i == 3 { -1.0 } else { *x })
            .collect();
    match SurfaceCertData::new(&w.0, &w.1, &bad_w, &sx) {
        Err(ComposeError::Structure(_)) => {}
        other => panic!("weight sign: {other:?}"),
    }
    match SurfaceCertData::new(&w.0, &w.1, &w.2, &sx[..2]) {
        Err(ComposeError::DimensionMismatch {
            dims: 2,
            expected: 3,
        }) => {}
        other => panic!("channel count: {other:?}"),
    }

    let s = SurfaceCertData::new(&w.0, &w.1, &w.2, &sx).unwrap();
    let pd = CurveCertData::new(&p.0, &p.1, &px).unwrap();
    let cd = CurveCertData::new(&c.0, &c.1, &cx).unwrap();

    // A 3-channel "pcurve" and a 2-channel "carrier" both refuse.
    match surface_curve_residual(&s, &cd, &cd, &[]) {
        Err(ComposeError::DimensionMismatch {
            dims: 3,
            expected: 2,
        }) => {}
        other => panic!("pcurve dims: {other:?}"),
    }
    match surface_curve_residual(&s, &pd, &pd, &[]) {
        Err(ComposeError::DimensionMismatch {
            dims: 2,
            expected: 3,
        }) => {}
        other => panic!("carrier dims: {other:?}"),
    }

    // A carrier on a different knot domain refuses (the OQ4 identity).
    let kv2 = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0], 3).unwrap();
    let cx4: Vec<Vec<Interval>> = cx.iter().map(|ch| ch[..4].to_vec()).collect();
    let cd2 = CurveCertData::new(&kv2, &c.1[..4], &cx4).unwrap();
    match surface_curve_residual(&s, &pd, &cd2, &[]) {
        Err(ComposeError::DomainMismatch { .. }) => {}
        other => panic!("domain mismatch: {other:?}"),
    }
}

// ---------------------------------------------------------------------
// Row 7: the bound is a function of the geometry, not of the frame
// ---------------------------------------------------------------------

/// A 3×3 linear map applied to every control point of a channel-major
/// net (`coords[d][i]`).
fn rotate(m: &[[f64; 3]; 3], coords: &[Vec<f64>]) -> Vec<Vec<f64>> {
    (0..3)
        .map(|r| {
            (0..coords[0].len())
                .map(|i| m[r][0] * coords[0][i] + m[r][1] * coords[1][i] + m[r][2] * coords[2][i])
                .collect()
        })
        .collect()
}

/// The rotation by `angle` about `axis` (Rodrigues).
fn rodrigues(axis: [f64; 3], angle: f64) -> [[f64; 3]; 3] {
    let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let [x, y, z] = axis.map(|a| a / n);
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

#[test]
fn a_rotation_moves_the_bound_only_by_rounding() {
    // The rational quarter-cylinder of radius 1 against the rational
    // arc of radius 1 + δ on the same parameter: the residual is δ
    // along the outward radius at every t, so its sup norm is δ in every
    // frame, while the per-coordinate sups of the same field fold to
    // √2·δ seated and to other values in other frames. A bound read
    // off a per-coordinate box moves with that fold; this one must not.
    const W: f64 = core::f64::consts::FRAC_1_SQRT_2;
    const DELTA: f64 = 1e-3;
    let kq = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kl = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let wall_net = vec![
        vec![1.0, 1.0, 1.0, 1.0, 0.0, 0.0],
        vec![0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 1.0, 0.0, 1.0, 0.0, 1.0],
    ];
    let r = 1.0 + DELTA;
    let arc_net = vec![vec![r, r, 0.0], vec![0.0, r, r], vec![0.5; 3]];
    let p = (kq(), vec![1.0; 3], vec![vec![0.0, 0.5, 1.0], vec![0.5; 3]]);
    let bound_in = |m: &[[f64; 3]; 3]| {
        let w = (
            kq(),
            kl.clone(),
            vec![1.0, 1.0, W, W, 1.0, 1.0],
            rotate(m, &wall_net),
        );
        let c = (kq(), vec![1.0, W, 1.0], rotate(m, &arc_net));
        let (sup, max) = falsify(&w, &p, &c, &[], 4_000);
        assert!(
            sup >= max && (max - DELTA).abs() <= 1e-12,
            "the field is δ = {DELTA:e} in every frame and the bound covers it: \
             bound {sup:e}, sampled {max:e}"
        );
        // The per-coordinate sups of the sampled field, folded: a LOWER
        // bound on any reading that folds per-coordinate enclosures of it.
        let mut sups = [0.0f64; 3];
        for i in 0..=4_000 {
            let t = f64::from(i) / 4_000.0;
            let uv = curve_eval(&p.0, &p.1, &p.2, t);
            let s = surf_eval(&w.0, &w.1, &w.2, &w.3, uv[0], uv[1]);
            let cc = curve_eval(&c.0, &c.1, &c.2, t);
            for d in 0..3 {
                sups[d] = sups[d].max((s[d] - cc[d]).abs());
            }
        }
        let fold = sups.iter().map(|s| s * s).sum::<f64>().sqrt();
        (sup, fold)
    };
    let id = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let (seated, seated_fold) = bound_in(&id);
    // Quarter turns permute and negate coordinates exactly, so every
    // composite coefficient is the seated one permuted: only the order
    // of the norm's three-term sum differs.
    let quarter_turns = [
        ("x", [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]]),
        ("y", [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]]),
        ("z", [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]),
    ];
    for (axis, m) in quarter_turns {
        let (b, fold) = bound_in(&m);
        assert!(
            (b - seated).abs() <= 4.0 * f64::EPSILON * seated,
            "a quarter turn about {axis} moved the bound past rounding: {b:e} vs {seated:e}"
        );
        assert!(
            b <= fold,
            "about {axis}: {b:e} is above the folded box {fold:e}"
        );
    }
    // An oblique map rounds every control point (~1e-16 m), which the
    // composite carries into the residual's coefficients at their own
    // O(1) magnitude: the bound may move by that (6.8e-16 m measured;
    // the ceiling is fifteen times it), and by nothing that scales with
    // δ, which a per-coordinate fold moves by 1.6e-4 m here.
    let (oblique, oblique_fold) = bound_in(&rodrigues([0.3, -0.4, 0.8], 0.81));
    assert!(
        (oblique - seated).abs() <= 1e-14,
        "an oblique rotation moved the bound past its rounding width: \
         {oblique:e} vs {seated:e}"
    );
    // The fixture is one a per-coordinate fold reads differently in the
    // two frames, so the row above is not passing for want of a move.
    assert!(
        (oblique_fold - seated_fold).abs() >= 0.05 * seated_fold,
        "the field's folded box must move between the frames: \
         {oblique_fold:e} vs {seated_fold:e}"
    );
    assert!(
        seated <= seated_fold && oblique <= oblique_fold,
        "the norm bound is above the folded box: seated {seated:e} / {seated_fold:e}, \
         oblique {oblique:e} / {oblique_fold:e}"
    );
    println!(
        "δ = {DELTA:e}: bound/δ seated {:.6}, oblique {:.6} (moved {:e} m); folded box/δ \
         seated {:.4}, oblique {:.4}",
        seated / DELTA,
        oblique / DELTA,
        (oblique - seated).abs(),
        seated_fold / DELTA,
        oblique_fold / DELTA
    );
}

// ---------------------------------------------------------------------
// Cell selection on a C0 wall: windows ending on, beside and at a knot
// ---------------------------------------------------------------------

/// A wall linear in `u` and C0 quadratic in `v` (interior multiplicity
/// equal to the degree) over four cells of `v`, `x = u`, `y = v`, and `z`
/// a bump of a different height on each cell: `0.5`, `1`, `0` (the third
/// cell is flat) and `−0.7`. A bound read on the wrong cell misses the
/// bump the right one holds.
fn c0_wall() -> (KnotVector, KnotVector, Vec<f64>, Vec<Vec<f64>>) {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let kv = KnotVector::clamped(
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        2,
    )
    .unwrap();
    let bumps = [0.0, 0.5, 0.0, 1.0, 0.0, 0.0, 0.0, -0.7, 0.0];
    let (mut x, mut y, mut z) = (Vec::new(), Vec::new(), Vec::new());
    for u in [0.0, 1.0] {
        for (j, b) in bumps.iter().enumerate() {
            x.push(u);
            y.push(f64::from(u8::try_from(j).unwrap()) / 8.0);
            z.push(*b);
        }
    }
    (ku, kv, vec![1.0; 18], vec![x, y, z])
}

/// A degree-1 curve on `[0, 1]` from `a` to `b`.
fn segment<const D: usize>(a: [f64; D], b: [f64; D]) -> (KnotVector, Vec<f64>, Vec<Vec<f64>>) {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    (kv, vec![1.0; 2], (0..D).map(|d| vec![a[d], b[d]]).collect())
}

/// Every span's bound holds the oracle's residual at 257 points across
/// that span, its ends included; `at` names the row.
fn every_span_holds_its_samples(
    at: &str,
    wall: &(KnotVector, KnotVector, Vec<f64>, Vec<Vec<f64>>),
    pc: &(KnotVector, Vec<f64>, Vec<Vec<f64>>),
    ca: &(KnotVector, Vec<f64>, Vec<Vec<f64>>),
    extra: &[f64],
) {
    let (sx, px, cx) = (lift(&wall.3), lift(&pc.2), lift(&ca.2));
    let s = SurfaceCertData::new(&wall.0, &wall.1, &wall.2, &sx).unwrap();
    let p = CurveCertData::new(&pc.0, &pc.1, &px).unwrap();
    let c = CurveCertData::new(&ca.0, &ca.1, &cx).unwrap();
    let residual = surface_curve_residual(&s, &p, &c, extra).unwrap();
    for (w, &bound) in residual.breaks().windows(2).zip(residual.span_bounds()) {
        for i in 0..=256u16 {
            let t = w[0] + (w[1] - w[0]) * (f64::from(i) / 256.0);
            let r = oracle_residual(wall, pc, ca, t);
            assert!(
                r <= bound + 1e-14,
                "{at}: the span [{:e}, {:e}] bounds {bound:e}, but the residual at {t:e} is {r:e}",
                w[0],
                w[1]
            );
        }
    }
}

/// **A window is bounded on every cell whose interior it meets.** The
/// pcurve runs up the wall's `v` axis at `u = 0.3`, the carrier along
/// `z = 0` beside it, so the residual is the wall's bump. The composite
/// is cut on the knots, a few ulps above them, a few below, and on both
/// sides of one, and every span's bound holds the residual sampled
/// across it. A pcurve along the knot line `v = ½` (a window that is one
/// point on a knot) is bounded too. Red under the cell selection
/// skipping the first cell a window's interior meets: the span from just
/// above `¼` to just above `½` then reads only the flat third cell, and
/// bounds the second's bump of height 1 by 0.
#[test]
fn a_window_on_or_beside_a_c0_knot_is_bounded_on_every_cell_it_enters() {
    let wall = c0_wall();
    let up = |k: f64, n: usize| (0..n).fold(k, |x, _| x.next_up());
    let down = |k: f64, n: usize| (0..n).fold(k, |x, _| x.next_down());
    let knots = [0.25, 0.5, 0.75];
    let rows: [(&str, Vec<f64>); 5] = [
        ("on the knots", knots.to_vec()),
        ("3 ulps above", knots.iter().map(|&k| up(k, 3)).collect()),
        ("3 ulps below", knots.iter().map(|&k| down(k, 3)).collect()),
        ("1 ulp above", knots.iter().map(|&k| up(k, 1)).collect()),
        (
            "either side of ½",
            vec![0.25, down(0.5, 2), up(0.5, 2), 0.75],
        ),
    ];
    let pc = segment([0.3, 0.0], [0.3, 1.0]);
    let ca = segment([0.3, 0.0, 0.0], [0.3, 1.0, 0.0]);
    for (at, extra) in &rows {
        every_span_holds_its_samples(at, &wall, &pc, &ca, extra);
    }
    let pc = segment([0.0, 0.5], [1.0, 0.5]);
    let ca = segment([0.0, 0.5, 0.0], [1.0, 0.5, 0.1]);
    every_span_holds_its_samples("a point window on ½", &wall, &pc, &ca, &[0.5]);
}

// ---------------------------------------------------------------------
// The chart read in its cover (`SurfaceCertData::closed_in`)
// ---------------------------------------------------------------------

type Wall = (KnotVector, KnotVector, Vec<f64>, Vec<Vec<f64>>);
type Curve = (KnotVector, Vec<f64>, Vec<Vec<f64>>);

/// A quadratic net closed in both channels, over `domain` in `u` and
/// `[0, 1]` in `v`: a rational ring swept round a ring, its last `u` row
/// `gap` off its first along `z`.
fn closed_wall(domain: (f64, f64), gap: f64) -> Wall {
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let knots = |lo: f64, hi: f64| {
        let k = [
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ]
        .map(|x| if x == 1.0 { hi } else { lo + x * (hi - lo) });
        KnotVector::clamped(k.to_vec(), 2).unwrap()
    };
    let (mut weights, mut coords) = (Vec::new(), vec![Vec::new(); 3]);
    for (i, a) in ring.iter().enumerate() {
        for (j, b) in ring.iter().enumerate() {
            let apart = if i == 8 { gap } else { 0.0 };
            weights.push(if i % 2 == 1 { 0.8 } else { 1.0 } * if j % 2 == 1 { 1.1 } else { 1.0 });
            coords[0].push(a.0 * (3.0 + b.0));
            coords[1].push(a.1 * (3.0 + b.0));
            coords[2].push(b.1 + apart);
        }
    }
    (knots(domain.0, domain.1), knots(0.0, 1.0), weights, coords)
}

/// The greatest `|S(P(t)) − C(t)|` over a dense scan, the chart read at
/// the image's coordinates taken back into its domain by whole lengths.
fn scan_in_cover(wall: &Wall, pc: &Curve, ca: &Curve) -> f64 {
    let back = |x: f64, (lo, hi): (f64, f64)| lo + (x - lo).rem_euclid(hi - lo);
    (0..=4_000)
        .map(|i| {
            let t = f64::from(i) / 4_000.0;
            let (p, c) = (
                curve_eval(&pc.0, &pc.1, &pc.2, t),
                curve_eval(&ca.0, &ca.1, &ca.2, t),
            );
            let (u, v) = (back(p[0], wall.0.domain()), back(p[1], wall.1.domain()));
            let s = surf_eval(&wall.0, &wall.1, &wall.2, &wall.3, u, v);
            (0..3).map(|d| (s[d] - c[d]).powi(2)).sum::<f64>().sqrt()
        })
        .fold(0.0, f64::max)
}

fn sup_in_cover(wall: &Wall, pc: &Curve, ca: &Curve, closed: [bool; 2], cuts: usize) -> f64 {
    let (sx, px, cx) = (lift(&wall.3), lift(&pc.2), lift(&ca.2));
    let s = SurfaceCertData::new(&wall.0, &wall.1, &wall.2, &sx)
        .unwrap()
        .closed_in(closed);
    let p = CurveCertData::new(&pc.0, &pc.1, &px).unwrap();
    let c = CurveCertData::new(&ca.0, &ca.1, &cx).unwrap();
    #[allow(clippy::cast_precision_loss)]
    let cuts: Vec<f64> = (1..cuts).map(|k| k as f64 / cuts as f64).collect();
    surface_curve_residual(&s, &p, &c, &cuts)
        .unwrap()
        .sup_bound()
}

/// A cubic image through the four control points `at`.
fn cubic(at: [(f64, f64); 4]) -> Curve {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    (
        KnotVector::clamped(knots, 3).unwrap(),
        vec![1.0; 4],
        vec![at.map(|p| p.0).to_vec(), at.map(|p| p.1).to_vec()],
    )
}

/// A carrier near the wall's rim, so the residual is of the wall's size.
fn chord() -> Curve {
    (
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![1.0; 2],
        vec![vec![3.5, 3.9], vec![-0.8, 0.9], vec![0.1, -0.2]],
    )
}

/// **The bound dominates the chart's own points past its seams**, and
/// closely: images over `u`'s seam, `v`'s, both, and several periods of
/// each, from either side, on a domain whose length no shift is exact by.
/// The boundary cell's extension, which the same
/// composite reads with no channel closed, is a different surface there.
#[test]
fn the_bound_dominates_a_dense_scan_in_the_cover() {
    let wall = closed_wall((0.1, 0.8), 0.0);
    for (name, at) in [
        ("u", [(0.7, 0.3), (0.8, 0.4), (0.9, 0.4), (1.0, 0.45)]),
        (
            "u, down",
            [(0.2, 0.3), (0.1, 0.4), (0.0, 0.4), (-0.1, 0.45)],
        ),
        ("v", [(0.3, 0.9), (0.4, 1.0), (0.4, 1.1), (0.45, 1.2)]),
        ("both", [(0.7, 0.9), (0.8, 1.0), (0.85, 1.05), (0.95, 1.2)]),
        (
            "periods",
            [(-1.2, -2.3), (0.0, -1.0), (1.5, 0.5), (2.9, 1.9)],
        ),
    ] {
        let (image, carrier) = (cubic(at), chord());
        let truth = scan_in_cover(&wall, &image, &carrier);
        let sup = sup_in_cover(&wall, &image, &carrier, [true; 2], 64);
        assert!(truth > 0.1, "{name}: the scan reads {truth}");
        assert!(sup >= truth, "{name}: {sup} under {truth}");
        assert!(sup <= 1.05 * truth, "{name}: {sup} against {truth}");
        let extended = sup_in_cover(&wall, &image, &carrier, [false; 2], 64);
        assert!(
            extended.is_nan() || (extended - truth).abs() > 1e-3 * truth,
            "{name}: the extension reads {extended} against {truth}"
        );
    }
}

/// **Inside the domain the two readings are one**, to the bit: a closed
/// channel changes nothing until a window touches its seam.
#[test]
fn a_closed_channel_reads_as_an_open_one_inside_its_domain() {
    let wall = closed_wall((0.1, 0.8), 0.0);
    let image = cubic([(0.2, 0.1), (0.4, 0.3), (0.5, 0.8), (0.7, 0.9)]);
    let [closed, open] =
        [[true; 2], [false; 2]].map(|c| sup_in_cover(&wall, &image, &chord(), c, 8));
    assert_eq!(closed.to_bits(), open.to_bits());
}

/// The curve of `wall`'s last `u` cell on its row `v = 0`, from `u = 0.75`
/// to `hi`: the wall's own to its seam at 1, and past it the cell's
/// polynomials run on. Read at the span's ends and middle and rebuilt as a
/// rational arc.
fn last_row(wall: &Wall, hi: f64) -> Curve {
    let at = |u: f64| {
        let s = (u - 0.75) / 0.25;
        let b = [(1.0 - s) * (1.0 - s), 2.0 * s * (1.0 - s), s * s];
        let h = |d: usize| -> f64 {
            (0..3)
                .map(|k| {
                    let i = (6 + k) * 9;
                    let x = if d == 3 { 1.0 } else { wall.3[d][i] };
                    b[k] * wall.2[i] * x
                })
                .sum()
        };
        [h(0), h(1), h(2), h(3)]
    };
    let (p, m, q) = (at(0.75), at(0.5 * (0.75 + hi)), at(hi));
    let mid: [f64; 4] = core::array::from_fn(|d| 2.0 * m[d] - 0.5 * (p[d] + q[d]));
    let points = [p, mid, q];
    (
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        points.map(|h| h[3]).to_vec(),
        (0..3)
            .map(|d| points.map(|h| h[d] / h[3]).to_vec())
            .collect(),
    )
}

/// [`last_row`]'s image.
fn row_image(hi: f64) -> Curve {
    (
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![1.0; 2],
        vec![vec![0.75, hi], vec![0.0, 0.0]],
    )
}

/// **A window across a seam is bounded on both sides of it.** The carrier
/// runs on along one end cell's extension, so that side alone reads no
/// residual at all, while past the seam the wall is elsewhere. *Breaks if*
/// a window reads one side's cells only: the bound is then rounding, for
/// the pair on that side's extension.
#[test]
fn a_window_across_a_seam_is_bounded_on_both_sides() {
    let wall = closed_wall((0.0, 1.0), 0.0);
    for hi in [1.05, 1.2] {
        let (image, carrier) = (row_image(hi), last_row(&wall, hi));
        // The wall is its own mirror in `y` with `u` run backwards, so the
        // mirrored pair runs on along the first cell's extension.
        let (mut back, mut mirrored) = (image.clone(), carrier.clone());
        back.2[0].iter_mut().for_each(|u| *u = 1.0 - *u);
        mirrored.2[1].iter_mut().for_each(|y| *y = -*y);
        for (side, image, carrier) in [("up", &image, &carrier), ("down", &back, &mirrored)] {
            let truth = scan_in_cover(&wall, image, carrier);
            assert!(
                truth > 1e-3,
                "{side} to {hi}: the wall leaves its extension"
            );
            for cuts in [1, 7] {
                let sup = sup_in_cover(&wall, image, carrier, [true, false], cuts);
                assert!(
                    sup >= truth,
                    "{side} to {hi}, {cuts}: {sup:e} under {truth:e}"
                );
            }
        }
    }
}

/// **A seam's gap is charged where the image meets the seam and nowhere
/// else**: the carrier is the wall's own row `v = 0` run up to the last
/// column, `gap` off the first. The image that ends on the seam is bounded
/// by the gap; the one that stops short of it by rounding.
#[test]
fn a_seams_gap_is_charged_at_the_seam() {
    let gap = 1e-7;
    let wall = closed_wall((0.0, 1.0), gap);
    let read = |hi: f64| {
        sup_in_cover(
            &wall,
            &row_image(hi),
            &last_row(&wall, hi),
            [true, false],
            1,
        )
    };
    let (short, onto) = (read(0.99), read(1.0));
    assert!(short < 1e-3 * gap, "short of the seam: {short:e}");
    assert!(onto >= gap && onto < 1.01 * gap, "onto the seam: {onto:e}");
}

/// **A span that lies along a seam owes both sides' rows over its whole
/// length, and not only at its ends**: the two boundary rows agree at
/// their ends and stand apart between, and the carrier is the first. On a
/// domain whose moved seam is no exact number, the cells of one side alone
/// are met inside the window, so the other side's row is read at the span's
/// ends, where it is zero off.
#[test]
fn a_span_along_a_seam_is_bounded_on_both_sides_rows() {
    let (gap, line) = (
        1e-3,
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
    );
    for (lo, hi) in [(0.0, 1.0), (0.1, 0.8), (0.1, 0.75)] {
        let mid = 0.5 * (lo + hi);
        let ku = KnotVector::clamped(vec![lo, lo, lo, mid, hi, hi, hi], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let mut coords = vec![Vec::new(); 3];
        for (i, (x, y)) in [(1.0, 0.0), (0.0, 2.0), (-1.0, -2.0), (1.0, 0.0)]
            .into_iter()
            .enumerate()
        {
            for (j, z) in [0.0, 0.9, 1.0].into_iter().enumerate() {
                coords[0].push(x);
                coords[1].push(if i == 3 && j == 1 { y + gap } else { y });
                coords[2].push(z);
            }
        }
        let wall: Wall = (ku, kv.clone(), vec![1.0; 12], coords);
        for (row, u) in [(0, hi), (3, lo)] {
            let carrier: Curve = (
                kv.clone(),
                vec![1.0; 3],
                wall.3
                    .iter()
                    .map(|c| c[3 * row..3 * row + 3].to_vec())
                    .collect(),
            );
            let image: Curve = (line.clone(), vec![1.0; 2], vec![vec![u; 2], vec![0.0, 1.0]]);
            for cuts in [1, 8] {
                let sup = sup_in_cover(&wall, &image, &carrier, [true, false], cuts);
                assert!(
                    sup >= 0.5 * gap,
                    "[{lo}, {hi}] at {u}, {cuts} cuts: {sup:e} under {:e}",
                    0.5 * gap
                );
            }
        }
    }
}

/// **A span that ends where two seams meet is charged the row across
/// both**: the wall is one point but for the control point at the low end
/// of both channels, so the copy past both seams alone is off the carrier.
/// *Breaks if* the cells a span's end touches in both channels at once are
/// not read.
#[test]
fn a_span_ending_on_both_seams_owes_the_cell_past_both() {
    let gap = 1e-3;
    for (lo, hi) in [(0.0, 1.0), (0.1, 0.8), (0.1, 0.75)] {
        let mid = 0.5 * (lo + hi);
        let k = KnotVector::clamped(vec![lo, lo, lo, mid, hi, hi, hi], 2).unwrap();
        let mut coords = vec![vec![0.0; 16]; 3];
        coords[2][0] = gap;
        let wall: Wall = (k.clone(), k, vec![1.0; 16], coords);
        let line = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let run = vec![mid + 0.25 * (hi - lo), hi];
        let image: Curve = (line(), vec![1.0; 2], vec![run; 2]);
        let point: Curve = (line(), vec![1.0; 2], vec![vec![0.0; 2]; 3]);
        let sup = sup_in_cover(&wall, &image, &point, [true, true], 1);
        assert!(
            sup >= gap && sup < 1.01 * gap,
            "[{lo}, {hi}]: {sup:e} of {gap:e}"
        );
    }
}

/// A small seeded generator (SplitMix64), each draw in `[0, 1)`.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        #[allow(clippy::cast_precision_loss)]
        let unit = ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64;
        unit
    }

    fn within(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }

    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )]
        let at = (self.next() * of.len() as f64) as usize;
        of[at]
    }
}

/// **The bound holds both sides of a seam wherever the image is on it**,
/// over drawn images that lie on, end on, touch and cross the seams of
/// drawn copies, in either channel, on domains whose length no shift is
/// exact by, the wall's two boundary rows apart in their control points or
/// in one weight alone. Read a span at a time against a scan, which on a
/// seam reads both rows, and at each break against the break's own values.
/// *Breaks if* a span on a seam is held to one side's row, or to the other
/// side's at its ends only.
#[test]
fn the_bound_holds_both_sides_of_a_seam_an_image_is_on() {
    use geom_core::test_support::RawEnds as _;
    let mut draw = Draw(0x1002_6000);
    let (mut on_seams, mut spans, mut refused) = (0, 0, 0);
    for round in 0..240 {
        let domain = draw.pick(&[
            (0.0, 1.0),
            (0.1, 0.8),
            (0.1, 0.75),
            (-0.7, 0.4),
            (1e3, 1e3 + 0.7),
        ]);
        let (d0, d1) = domain;
        let length = d1 - d0;
        let mut wall = closed_wall(domain, 0.0);
        for j in 0..9 {
            match round % 3 {
                0 => wall.3[2][8 * 9 + j] += if j % 2 == 1 { 0.3 } else { 0.0 },
                1 => wall.3[2][8 * 9 + j] += 0.2,
                _ => wall.2[8 * 9 + j] *= if j == 3 { 3.0 } else { 1.0 },
            }
        }
        // The seam above copy `turn`, as the numbers sum to it.
        let turn = draw.pick(&[-2.0, -1.0, 0.0, 0.0, 0.0, 1.0, 2.0]);
        let seam = if turn < 0.0 {
            d0 + (turn + 1.0) * length
        } else {
            d1 + turn * length
        };
        let side = draw.pick(&[-1.0, 1.0]);
        let off = side * draw.within(0.05, 0.4) * length;
        let us = match draw.pick(&[0, 1, 2, 3]) {
            // Along it, then away.
            0 => [seam, seam, seam, seam + off],
            // Onto it at the middle break, and back.
            1 => [seam + off, seam + 0.5 * off, seam, seam + off],
            // Touching it inside the last span.
            2 => [seam + off, seam + off, seam - off, seam + off],
            // Across it at the middle break.
            _ => [seam + off, seam + off, seam, seam - off],
        };
        let vs: [f64; 4] = core::array::from_fn(|_| draw.within(0.02, 0.98));
        let ws: [f64; 4] = core::array::from_fn(|_| draw.within(0.5, 2.0));
        // Two linear spans and a quadratic one's worth of points: degree 1
        // on [0, ½], degree raised over the rest.
        let knots = vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0];
        let blend = |x: [f64; 4]| vec![x[0], 0.5 * (x[0] + x[1]), x[1], x[2], x[3]];
        let us = match us {
            [a, b, c, d] if a == b && b == c => vec![a, b, c, 0.5 * (c + d), d],
            _ => blend(us),
        };
        let mut image: Curve = (
            KnotVector::clamped(knots, 2).unwrap(),
            blend(ws),
            vec![us, blend(vs)],
        );
        let mut closed = [true, false];
        if round % 2 == 1 {
            // The same pair with the channels swapped.
            let at = |i: usize| (i % 9) * 9 + i / 9;
            let swap = |x: &[f64]| (0..81).map(|i| x[at(i)]).collect::<Vec<f64>>();
            wall = (
                wall.1.clone(),
                wall.0.clone(),
                swap(&wall.2),
                wall.3.iter().map(|c| swap(c)).collect(),
            );
            image.2.swap(0, 1);
            closed = [false, true];
        }
        let carrier = chord();
        let (sx, px, cx) = (lift(&wall.3), lift(&image.2), lift(&carrier.2));
        let s = SurfaceCertData::new(&wall.0, &wall.1, &wall.2, &sx)
            .unwrap()
            .closed_in(closed);
        let p = CurveCertData::new(&image.0, &image.1, &px).unwrap();
        let c = CurveCertData::new(&carrier.0, &carrier.1, &cx).unwrap();
        let read = surface_curve_residual(&s, &p, &c, &[0.3, 0.8]).unwrap();
        // The chart's points at `t`: both rows' where the image is on the
        // seam, one a whole number of lengths back elsewhere.
        let mut residuals = |t: f64| -> Vec<f64> {
            let at = curve_eval(&image.0, &image.1, &image.2, t);
            let own = curve_eval(&carrier.0, &carrier.1, &carrier.2, t);
            let (x, y) = if closed[0] {
                (at[0], at[1])
            } else {
                (at[1], at[0])
            };
            let copies = if x == seam {
                on_seams += 1;
                vec![d0, d1]
            } else {
                vec![(d0 + (x - d0).rem_euclid(length)).clamp(d0, d1)]
            };
            copies
                .into_iter()
                .map(|x| {
                    let (u, v) = if closed[0] { (x, y) } else { (y, x) };
                    let s = surf_eval(&wall.0, &wall.1, &wall.2, &wall.3, u, v);
                    (0..3).map(|d| (s[d] - own[d]).powi(2)).sum::<f64>().sqrt()
                })
                .collect()
        };
        for (n, w) in read.breaks().windows(2).enumerate() {
            let bound = read.span_bounds()[n];
            spans += 1;
            if !bound.is_finite() {
                // An extension whose weight changes sign over the span.
                refused += 1;
                continue;
            }
            for k in 0..=12 {
                let t = w[0] + (w[1] - w[0]) * f64::from(k) / 12.0;
                for r in residuals(t) {
                    assert!(
                        bound >= r * (1.0 - 1e-9),
                        "round {round}, {domain:?}, t = {t}: {bound:e} under {r:e} of {:?}",
                        image.2
                    );
                }
            }
        }
        for (&t, value) in read.breaks().iter().zip(read.break_values()) {
            if !value.is_certified() {
                continue;
            }
            for r in residuals(t) {
                assert!(
                    value.lo() <= r * (1.0 + 1e-9) && r * (1.0 - 1e-9) <= value.hi(),
                    "round {round}, {domain:?}, break {t}: {value:?} misses {r:e}"
                );
            }
        }
    }
    assert!(on_seams > 500, "the draw puts samples on seams: {on_seams}");
    assert!(4 * refused < spans, "{refused} of {spans} spans refused");
}

/// **An image farther than the cover is read refuses, and one short of
/// that is read.**
#[test]
fn an_image_too_many_periods_off_is_refused() {
    let wall = closed_wall((0.1, 0.8), 0.0);
    let read = |turns: f64| {
        let x = 0.3 + turns * 0.7;
        let image = cubic([(x, 0.1), (x, 0.12), (x, 0.13), (x, 0.15)]);
        sup_in_cover(&wall, &image, &chord(), [true, false], 1)
    };
    assert!(read(1_048_000.0).is_finite());
    assert!(read(-1_048_000.0).is_finite());
    assert!(read(1_049_000.0).is_nan());
    assert!(read(-1_049_000.0).is_nan());
}
