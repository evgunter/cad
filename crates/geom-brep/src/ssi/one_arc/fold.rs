//! **A box's boundary folded across an edge or a corner**: the chart
//! that puts a solution on an edge of a box `R`, or at a corner, strictly
//! inside a piece, where each face's own walk holds it on a piece's side.
//!
//! Near an edge or a corner `c`, `∂R` is the cone of the faces meeting
//! there, and each edge of the cone runs along an axis, `dₖ` pointing
//! into `R`. The fold charts the cone over a plane: each edge's ray is
//! `ωₖ = G·dₖ`, `G` the midpoints of the pair's two gradient enclosures
//! over the piece the fold is built about, and on the sector between two
//! rays in turn `p(a·ωₖ + b·ωₖ₊₁) = c + a·dₖ + b·dₖ₊₁` (`a, b ≥ 0`). Any
//! fixed `G` makes a chart; this one is near the pair's gradients there.
//! Where the rays turn one way round the plane, `p` is a piecewise-linear
//! homeomorphism onto the cone, linear on each sector, with
//! `G·(p(w) − c) = w`. They turn one way exactly where `t = g₁ × g₂`, of
//! `G`'s rows, meets the outward normal of every face of the cone with
//! one sign. Where they do not, `p` is not one-to-one and no fold is
//! built.
//!
//! **The test** is Krawczyk's for `F∘p` over a box `W` of the plane:
//! `K = m − Y·F(p(m)) + hull over sectors of (I − Y·Jₖ)·(W − m)`, `Jₖ` the
//! pair's gradients over the sector's image composed with the sector's
//! map. Along a segment of `W`, `F∘p` is continuous and its mean
//! derivative a convex combination of the sectors' `Jₖ`, so that term
//! lies in the hull. `K` strictly inside `W` proves exactly one solution
//! in `p(W)` and every such combination regular; `K` missing `W` proves
//! none. A regular combination at the solution makes `∇f₁ × ∇f₂` there
//! meet the normal of every face there with one sign, so the solution is
//! a simple crossing of `∂R`, wherever on the cone it lies.

use geom::Surface;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Bounds, CertifiedBounds, Ends, Interval, SpanLocate as _};

use super::super::enclose::{Box3, implicit_enclosure, implicit_gradient_enclosure};
use super::super::section::sign;
use super::{end_of, inside, meet_sides, misses, narrow, pt, side, stalled, with_side};

/// How far the box of the plane a fold is read over reaches past the
/// piece's image there ([`Fold::over`]) on each side, as a fraction of
/// that image's width: every point of the piece, its sides and corners
/// included, then maps strictly inside the box. A choice.
const REACH: f64 = 0.125;

/// A unit step along one axis: the axis, and `±1`.
type Step = (usize, f64);

/// **The fold of a box's boundary about an edge or a corner** (module
/// docs).
#[derive(Debug)]
pub(crate) struct Fold {
    /// The edge's or corner's point.
    c: [f64; 3],
    /// The midpoints of the pair's gradient enclosures over the piece,
    /// a row each.
    g: [[f64; 3]; 2],
    /// The cone's edges in turn round the plane: each ray `ω` and the
    /// step `d` along the edge it maps onto.
    rays: Vec<([f64; 2], Step)>,
    /// The faces of the cone: each held axis, and whether at its high
    /// side.
    faces: Vec<(usize, bool)>,
}

/// What [`Fold::read`] proved over a box of the plane.
pub(crate) enum Read {
    /// Exactly one solution in the fold's image of the box: its
    /// enclosures in the plane and in ℝ³.
    One([Interval; 2], Box3),
    /// No solution there.
    None,
}

/// The step into `r` along axis `axis` from its side `hi`.
fn inward((axis, hi): (usize, bool)) -> Step {
    (axis, if hi { -1.0 } else { 1.0 })
}

/// The interval hull of two certified intervals; `None` where either is
/// refused.
fn join(a: Interval, b: Interval) -> Option<Interval> {
    let (a, b) = (a.ends()?, b.ends()?);
    Some(Interval::from_bounds(
        a.lo().min(b.lo()),
        a.hi().max(b.hi()),
    ))
}

/// The middle of a certified interval.
fn mid(i: Interval) -> f64 {
    i.middle().unwrap_or(f64::NAN)
}

impl Fold {
    /// **The fold of `r`'s boundary where its faces `held` meet**, two
    /// (an edge) or three (a corner), each an axis and whether at its
    /// high side, built about `piece`, a piece of one of those faces,
    /// over which `grads` encloses the pair's gradients. `None` where
    /// those are not certified, or the rays do not turn one way: the
    /// section at the piece's middle is no simple crossing of the edge or
    /// corner.
    pub(crate) fn about(
        r: Box3,
        held: &[(usize, bool)],
        piece: Box3,
        grads: [[Interval; 3]; 2],
    ) -> Option<Self> {
        if !(r.is_certified() && piece.is_certified()) {
            return None;
        }
        let mut c = [0.0; 3];
        for (a, ca) in c.iter_mut().enumerate() {
            *ca = match held.iter().find(|h| h.0 == a) {
                Some(&(_, hi)) => end_of(side(r, a), hi),
                None => mid(side(piece, a)),
            };
        }
        let middle = |grad: [Interval; 3]| {
            grad.iter()
                .all(|i| i.is_certified())
                .then(|| grad.map(mid))
                .filter(|m| m.iter().all(|x| x.is_finite()))
        };
        let g = [middle(grads[0])?, middle(grads[1])?];
        // An edge's cone is two half-planes, each split by the normal to
        // the edge within it, so every sector turns less than half way.
        let steps: Vec<Step> = match *held {
            [a, b] => {
                let e = 3 - a.0 - b.0;
                vec![(e, 1.0), inward(b), (e, -1.0), inward(a)]
            }
            [a, b, c] => vec![inward(a), inward(b), inward(c)],
            _ => return None,
        };
        let rays: Vec<([f64; 2], Step)> = steps
            .into_iter()
            .map(|(axis, s)| ([s * g[0][axis], s * g[1][axis]], (axis, s)))
            .collect();
        let turn = |k: usize| {
            let (a, b) = (rays[k].0, rays[(k + 1) % rays.len()].0);
            sign(pt(a[0]) * pt(b[1]) - pt(a[1]) * pt(b[0]))
        };
        let first = turn(0)?;
        (1..rays.len())
            .all(|k| turn(k) == Some(first))
            .then(|| Self {
                c,
                g,
                rays,
                faces: held.to_vec(),
            })
    }

    /// `G·(q − c)` over the box `q`: the plane's box whose fold holds
    /// every point of `q` on the cone.
    pub(crate) fn over(&self, q: Box3) -> [Interval; 2] {
        self.g.map(|row| {
            (0..3).fold(pt(0.0), |acc, a| {
                acc + pt(row[a]) * (side(q, a) - pt(self.c[a]))
            })
        })
    }

    /// The box of the plane a piece's fold is read over: the piece's
    /// image, reaching [`REACH`] of its width past each side.
    pub(crate) fn about_piece(&self, piece: Box3) -> Option<[Interval; 2]> {
        let w = self.over(piece);
        let grow = |i: Interval| {
            let i = i.ends()?;
            let h = REACH * (i.hi() - i.lo());
            (h > 0.0 && h.is_finite()).then(|| Interval::from_bounds(i.lo() - h, i.hi() + h))
        };
        Some([grow(w[0])?, grow(w[1])?])
    }

    /// The ℝ³ box holding the fold's image of `w`'s part in sector `k`,
    /// with the sector's `(a, b)`: `Ok(None)` where that part is
    /// certified empty, `Err(())` where a reading is refused.
    fn sector(&self, k: usize, w: [Interval; 2]) -> Result<Option<Box3>, ()> {
        let (o0, (a0, s0)) = self.rays[k];
        let (o1, (a1, s1)) = self.rays[(k + 1) % self.rays.len()];
        let det = pt(o0[0]) * pt(o1[1]) - pt(o0[1]) * pt(o1[0]);
        let a = (pt(o1[1]) * w[0] - pt(o1[0]) * w[1]) / det;
        let b = (pt(o0[0]) * w[1] - pt(o0[1]) * w[0]) / det;
        let (Some(a), Some(b)) = (a.ends(), b.ends()) else {
            return Err(());
        };
        if a.hi() < 0.0 || b.hi() < 0.0 {
            return Ok(None);
        }
        let clip = |i: Ends| Interval::from_bounds(i.lo().max(0.0), i.hi());
        let mut x = Box3 {
            x: pt(self.c[0]),
            y: pt(self.c[1]),
            z: pt(self.c[2]),
        };
        x = with_side(x, a0, side(x, a0) + pt(s0) * clip(a));
        x = with_side(x, a1, side(x, a1) + pt(s1) * clip(b));
        Ok(Some(x))
    }

    /// The nonempty sectors of `w`, each with its image's box; `None`
    /// where a reading is refused or no sector is nonempty.
    fn sectors(&self, w: [Interval; 2]) -> Option<Vec<(usize, Box3)>> {
        let mut out = Vec::new();
        for k in 0..self.rays.len() {
            if let Some(x) = self.sector(k, w).ok()? {
                out.push((k, x));
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// The ℝ³ box holding the fold's image of `w`.
    pub(crate) fn image(&self, w: [Interval; 2]) -> Option<Box3> {
        let parts = self.sectors(w)?;
        parts.iter().skip(1).try_fold(parts[0].1, |acc, (_, x)| {
            (acc.is_certified() && x.is_certified()).then(|| acc.hull(*x))
        })
    }

    /// `F∘p`'s derivative over sector `k`, given the pair's gradients
    /// over its image: `G(X)·[dₖ dₖ₊₁]·[ωₖ ωₖ₊₁]⁻¹`.
    fn jacobian(&self, k: usize, grads: [[Interval; 3]; 2]) -> [[Interval; 2]; 2] {
        let (o0, (a0, s0)) = self.rays[k];
        let (o1, (a1, s1)) = self.rays[(k + 1) % self.rays.len()];
        let det = pt(o0[0]) * pt(o1[1]) - pt(o0[1]) * pt(o1[0]);
        let inv = [
            [pt(o1[1]) / det, pt(-o1[0]) / det],
            [pt(-o0[1]) / det, pt(o0[0]) / det],
        ];
        grads.map(|g| {
            let gd = [pt(s0) * g[a0], pt(s1) * g[a1]];
            [
                gd[0] * inv[0][0] + gd[1] * inv[1][0],
                gd[0] * inv[0][1] + gd[1] * inv[1][1],
            ]
        })
    }

    /// The Krawczyk image of `w` (module docs), with the nonempty
    /// sectors' boxes; `None` where a reading is refused or the
    /// preconditioner is singular.
    fn krawczyk<T: CertifiedBounds>(
        &self,
        (s1, s2): (&Surface<T>, &Surface<T>),
        w: [Interval; 2],
        parts: &[(usize, Box3)],
    ) -> Option<[Interval; 2]> {
        let m = [mid(w[0]), mid(w[1])];
        let at = self.image([pt(m[0]), pt(m[1])])?;
        let f = [implicit_enclosure(s1, at), implicit_enclosure(s2, at)];
        // A sector's face is the axis neither of its rays runs along;
        // the pair's gradients are read once per face, over the hull of
        // its sectors' images.
        let face = |k: usize| {
            let (a0, a1) = (self.rays[k].1.0, self.rays[(k + 1) % self.rays.len()].1.0);
            3 - a0 - a1
        };
        let mut over: Vec<(usize, Box3)> = Vec::new();
        for &(k, x) in parts {
            match over.iter_mut().find(|(a, _)| *a == face(k)) {
                Some((_, b)) => *b = b.hull(x),
                None => over.push((face(k), x)),
            }
        }
        let grads: Vec<(usize, [[Interval; 3]; 2])> = over
            .into_iter()
            .map(|(a, b)| {
                (
                    a,
                    [
                        implicit_gradient_enclosure(s1, b),
                        implicit_gradient_enclosure(s2, b),
                    ],
                )
            })
            .collect();
        let jacs: Vec<[[Interval; 2]; 2]> = parts
            .iter()
            .filter_map(|&(k, _)| {
                let (_, g) = grads.iter().find(|(a, _)| *a == face(k))?;
                Some(self.jacobian(k, *g))
            })
            .collect();
        if !jacs.iter().flatten().flatten().all(|i| i.is_certified()) {
            return None;
        }
        #[allow(clippy::cast_precision_loss)]
        let n = jacs.len() as f64;
        let centre = |r: usize, c: usize| jacs.iter().map(|j| mid(j[r][c])).sum::<f64>() / n;
        let (a, b, cc, d) = (centre(0, 0), centre(0, 1), centre(1, 0), centre(1, 1));
        let det = a * d - b * cc;
        if !det.is_finite() || det == 0.0 {
            return None;
        }
        let y = [[d / det, -b / det], [-cc / det, a / det]];
        let dw = [w[0] - pt(m[0]), w[1] - pt(m[1])];
        let mut out = [pt(0.0); 2];
        for (r, o) in out.iter_mut().enumerate() {
            let yf = pt(y[r][0]) * f[0] + pt(y[r][1]) * f[1];
            let mut spread: Option<Interval> = None;
            for j in &jacs {
                let col = |c: usize| {
                    let unit = pt(if r == c { 1.0 } else { 0.0 });
                    unit - (pt(y[r][0]) * j[0][c] + pt(y[r][1]) * j[1][c])
                };
                let v = col(0) * dw[0] + col(1) * dw[1];
                spread = Some(match spread {
                    None => v,
                    Some(s) => join(s, v)?,
                });
            }
            *o = pt(m[r]) - yf + spread?;
        }
        out.iter().all(|i| i.is_certified()).then_some(out)
    }

    /// **What the fold proves over `w`, cut to `r`**: exactly one
    /// solution in `p(w)`, enclosed; none; or `None` where it proves
    /// neither, or the fold's image of `w` leaves `r`'s faces.
    ///
    /// - One where the Krawczyk image lies strictly inside `w`, which
    ///   encloses it.
    /// - None where the image misses `w`.
    pub(crate) fn read<T: CertifiedBounds>(
        &self,
        s: (&Surface<T>, &Surface<T>),
        r: Box3,
        w: [Interval; 2],
    ) -> Option<Read> {
        let parts = self.sectors(w)?;
        if !parts.iter().all(|(_, x)| x.contained_in(r)) {
            return None;
        }
        let k = self.krawczyk(s, w, &parts)?;
        if misses(k[0], w[0]) || misses(k[1], w[1]) {
            return Some(Read::None);
        }
        if !(inside(k[0], w[0]) && inside(k[1], w[1])) {
            return None;
        }
        Some(Read::One(k, self.image(k)?))
    }

    /// The enclosure of the solution that `at` encloses in the plane, `at`
    /// narrowed by its Krawczyk image ([`narrow`]).
    pub(crate) fn narrowed<T: CertifiedBounds>(
        &self,
        s: (&Surface<T>, &Surface<T>),
        at: [Interval; 2],
    ) -> Box3 {
        let held = narrow(
            at,
            |q| meet_sides(q, self.krawczyk(s, q, &self.sectors(q)?)?),
            stalled,
        );
        // `held` lies in `at`, whose image was read, and holds the solution.
        self.image(held)
            .unwrap_or_else(|| unreachable!("a held solution has an image"))
    }

    /// Whether the face held at `face` (an axis, and whether at its high
    /// side) is one the fold lies across.
    pub(crate) fn across(&self, face: (usize, bool)) -> bool {
        self.faces.contains(&face)
    }

    /// **Whether the solution on `r`'s boundary enclosed by `q` lies in
    /// `p(w)`**, certified: `q` meets no face of `r` off the cone, so the
    /// solution lies on the cone, where `p` inverts to `G·(q − c)`, and
    /// that lies in `w`.
    pub(crate) fn holds(&self, r: Box3, w: [Interval; 2], q: Box3) -> bool {
        if !(q.is_certified() && r.is_certified()) {
            return false;
        }
        let off_cone = (0..3).any(|a| {
            [false, true].into_iter().any(|hi| {
                let bound = end_of(side(r, a), hi);
                let s = side(q, a);
                !self.faces.contains(&(a, hi))
                    && certified_lo(s) <= bound
                    && bound <= certified_hi(s)
            })
        });
        if off_cone {
            return false;
        }
        let at = self.over(q);
        (0..2).all(|i| {
            at[i]
                .ends()
                .zip(w[i].ends())
                .is_some_and(|(at, w)| w.lo() <= at.lo() && at.hi() <= w.hi())
        })
    }
}
