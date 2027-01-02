//! **Closed-form volumes the blend, chamfer, shell and sphere suites
//! meter against** — derived here from the geometry, never from the kernel,
//! so a carve and its expectation cannot be wrong together.
//!
//! **The rule for what belongs here, and it is checkable by reading:**
//! a per-suite spelling comes here when it could not disagree with the
//! form below — it is the same formula in the same association, so one
//! of the two can only ever be a place for the other to drift. A
//! spelling that COULD disagree stays where it is and says so at the
//! copy: it is a second derivation, and a second derivation is the
//! whole detection value of a review probe.
//!
//! **Deliberately not absorbed**, and the whole of it:
//!
//! - `review_chamfer_r1_probes.rs` — the general `a×b×c` box form
//!   (`abc − 2d²(a+b+c) + (16/3)d³`, random dimensions each run) and
//!   the dimpled-spacer row that builds on it. It is `verbs_chamfer`'s
//!   reviewer pair and this is its own derivation: at `a = b = c` it
//!   must agree with [`chamfered_cube_volume`], and that it can fail to
//!   is the point;
//! - `blend4_r1_probes.rs::rounded_void_volume` — the Steiner sum
//!   computed term by term from an arbitrary polygon (`V + S·r +
//!   r²·Σ L_e θ_e/2 + (4π/3)r³`), which specialises to
//!   [`rounded_box_volume`] only on a rectangle;
//! - the die and surgery suites' Steiner spelling (`m5_pr12_die.rs`,
//!   `m5_pr12_die_body.rs`, `m6_surgery.rs`, `m6_surgery_interval.rs`,
//!   `review_m6_surgery_probes.rs`): `core³ + 6R·core² +
//!   12(πR²/4)·core + (4/3)πR³` sums twelve quarter-cylinders where
//!   [`rounded_box_volume`] sums one `3πlr²` term.
//!
//!   **What that difference is, measured rather than asserted.** The
//!   two are the same number in a different association, so they are
//!   not the same computation — but at the constants those rows
//!   actually use they very nearly are. Evaluated in Rust's operation
//!   order at `(1.0, 0.12)`, `(1.0, 0.15)`, `(2.0, 0.25)` and
//!   `(4.0, 0.25)` the two spellings are BIT-IDENTICAL; at
//!   `(2.0, 0.4)` (`m5_pr12_die_body.rs`'s second radius) they differ
//!   by one ulp, `8.9e-16`, against that row's `1e-9 · volume`
//!   tolerance. So keeping the copies is CONSERVATISM, not a bit-level
//!   necessity: the die family's rows were written and pinned against
//!   their own spelling, re-associating an expectation is not a
//!   test-support change, and those suites are a different family from
//!   this one. Nothing here claims a row would redden if they moved.
//!
//! - the same two forms OUTSIDE this crate, found by a sweep over the
//!   CONSTANTS rather than the names (the name-based census that cut
//!   this unit found none of them — every one is an inline expression
//!   or a differently-named helper). `chamfered_cube_volume`'s exact
//!   association appears at `crates/editor-core/tests/lib_g16_chamfer_node.rs`
//!   and, in Python, at `crates/pncad-py/tests/test_north_star.py`;
//!   `chamfered_cube_removed`'s at `demos/tour/src/diechamfer.rs`; the
//!   die family's Steiner association at
//!   `crates/editor-core/tests/m5_pr12_fillet_node.rs` — a sixth member
//!   of the five-file class above — and at
//!   `demos/tour/src/diefillet.rs`. None comes here, for the reason
//!   `super::cavity`'s own list gives its builders: a cross-crate home
//!   is LIB-U6's territory and this tree's routing rule says it is
//!   deliberately not built here, and `demos/` reaches the kernel from
//!   an outside consumer's seat, which is the point of a demo. Tracked
//!   as `work/fixture/chamfered-cube-and-steiner-oracles-outside-sweep.md`.
//!
//! For the same reason [`chamfered_cube_removed`] is not spelled as
//! `a³ − chamfered_cube_volume(a, d)` and vice versa. Same measurement:
//! at `a ∈ {2.0, 4.0}, d = 0.25` — every input the suites presently
//! use — the two associations are bit-identical; they are still two
//! computations, and each family's rows are pinned at the spelling
//! they were written against.

use core::f64::consts::PI;

/// **What a full twelve-edge chamfer at setback `d` LEAVES of a cube
/// of side `a`**: `a³ − 6ad² + (16/3)d³`.
///
/// The solid is the cube intersected with the twelve strip planes and
/// the eight corner planes, so the removed material is the union of
/// twelve triangular prisms (leg `d`, cross-section `d²/2`, the full
/// edge length) and eight corner tetrahedra `{x + y + z < 2d}`
/// (volume `4d³/3`), and inclusion–exclusion over the four sets that
/// meet at each corner over-counts by exactly `2d³` there.
///
/// At `d = a/2` it gives `a³/6` — the octahedron on the cube's face
/// centres, the degenerate end of the family.
pub fn chamfered_cube_volume(a: f64, d: f64) -> f64 {
    a.powi(3) - 6.0 * a * d * d + (16.0 / 3.0) * d.powi(3)
}

/// **What that same chamfer REMOVES**: `6ad² − (16/3)d³`, the
/// complement of [`chamfered_cube_volume`] in the cube.
///
/// A chamfer of a CONCAVE edge adds material, and what it adds is
/// congruent to what the same chamfer removes from a convex block —
/// a cavity's twelve edges and eight corners are the mirror of a
/// cube's, and neither the strip nor the corner patch has a side to
/// pick. So this is also the volume a fully chamfered cavity of side
/// `a` GAINS.
pub fn chamfered_cube_removed(a: f64, d: f64) -> f64 {
    6.0 * a * d * d - (16.0 / 3.0) * d.powi(3)
}

/// **The Steiner (Minkowski) volume of a cube of side `l` grown by a
/// ball of radius `r`**: `l³ + 6l²r + 3πlr² + (4/3)πr³` — the core,
/// six slabs, twelve quarter-cylinders and eight octants that sum to
/// one ball.
///
/// A full twelve-edge fillet at radius `r` leaves exactly this body
/// where the void was: the void of a filleted cavity of side `a` is
/// the shrunk box (`l = a − 2r`) swept by the ball, and the material
/// a filleted CUBE of side `a` keeps is `a³` less the same form at
/// that side's own scale.
pub fn rounded_box_volume(l: f64, r: f64) -> f64 {
    l.powi(3) + 6.0 * l * l * r + 3.0 * PI * l * r * r + (4.0 / 3.0) * PI * r.powi(3)
}

/// **The volume of a `w × d × h` box**, `w·d·h` — the term every
/// closed form of a shelled box is a difference of: a wall of
/// thickness `t` on the `2 × 3 × 4` block is
/// `box_volume(2, 3, 4) − box_volume(2 − 2t, 3 − 2t, 4 − 2t)`.
pub fn box_volume(w: f64, d: f64, h: f64) -> f64 {
    w * d * h
}

/// **The oracle's `σ` for a ball side**: `+1` where the ball rests
/// behind the chart normal (`SupportTrace`'s `side` is `Inner`), `−1`
/// where it rests in front — the sign the rolling-ball closed forms
/// the blend suites re-derive are written in. A test-side scalar by
/// design: the kernel spells the same selection as a conditional
/// negation and never mints this number, so a suite that wants the
/// textbook `R ∓ σr` form derives `σ` here and nowhere else.
pub fn sigma(side: geom_brep::SurfaceSide) -> f64 {
    match side {
        geom_brep::SurfaceSide::Inner => 1.0,
        geom_brep::SurfaceSide::Outer => -1.0,
    }
}

/// The area of a closed CCW loop of `(x, y, bulge)` vertices, each
/// bulge the edge leaving its vertex (`tan(θ/4)`, positive bowing out
/// of a CCW loop): the chord polygon's shoelace plus each arc's
/// circular segment `R²(θ − sin θ)/2`.
pub fn bulge_loop_area(verts: &[(f64, f64, f64)]) -> f64 {
    let n = verts.len();
    (0..n)
        .map(|i| {
            let ((x0, y0, b), (x1, y1, _)) = (verts[i], verts[(i + 1) % n]);
            let shoelace = (x0 * y1 - x1 * y0) / 2.0;
            if b == 0.0 {
                return shoelace;
            }
            let theta = 4.0 * b.atan();
            let chord = (x1 - x0).hypot(y1 - y0);
            let r = chord / (2.0 * (theta / 2.0).sin());
            shoelace + r * r * (theta - theta.sin()) / 2.0
        })
        .sum()
}

/// A CONVEX CCW loop of lines and outward arcs (each under a half
/// turn), eroded inward by `t`: every line moves `t` along its inward
/// normal, every arc keeps its centre and loses `t` of radius, and
/// each vertex is the meeting of its two moved edges nearest the old
/// vertex. The erosion of an extruded convex profile is the cavity a
/// hollow cuts in it, so with [`bulge_loop_area`] it gives a shelled
/// prism's closed form.
pub fn eroded_bulge_loop(verts: &[(f64, f64, f64)], t: f64) -> Vec<(f64, f64, f64)> {
    #[derive(Clone, Copy)]
    enum Moved {
        Line { p: (f64, f64), d: (f64, f64) },
        Arc { c: (f64, f64), r: f64 },
    }
    let n = verts.len();
    let moved: Vec<Moved> = (0..n)
        .map(|i| {
            let ((x0, y0, b), (x1, y1, _)) = (verts[i], verts[(i + 1) % n]);
            let len = (x1 - x0).hypot(y1 - y0);
            let (dx, dy) = ((x1 - x0) / len, (y1 - y0) / len);
            let inward = (-dy, dx);
            if b == 0.0 {
                Moved::Line {
                    p: (x0 + inward.0 * t, y0 + inward.1 * t),
                    d: (dx, dy),
                }
            } else {
                let theta = 4.0 * b.atan();
                let r = len / (2.0 * (theta / 2.0).sin());
                let back = r * (theta / 2.0).cos();
                let mid = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                Moved::Arc {
                    c: (mid.0 + inward.0 * back, mid.1 + inward.1 * back),
                    r: r - t,
                }
            }
        })
        .collect();
    let meet = |a: Moved, b: Moved, near: (f64, f64)| -> (f64, f64) {
        let line_circle = |p: (f64, f64), d: (f64, f64), c: (f64, f64), r: f64| {
            let w = (p.0 - c.0, p.1 - c.1);
            let bq = w.0 * d.0 + w.1 * d.1;
            let disc = (bq * bq - (w.0 * w.0 + w.1 * w.1 - r * r)).sqrt();
            let pts = [-bq + disc, -bq - disc].map(|s| (p.0 + d.0 * s, p.1 + d.1 * s));
            let far = |q: (f64, f64)| (q.0 - near.0).hypot(q.1 - near.1);
            if far(pts[0]) <= far(pts[1]) {
                pts[0]
            } else {
                pts[1]
            }
        };
        match (a, b) {
            (Moved::Line { p: p0, d: d0 }, Moved::Line { p: p1, d: d1 }) => {
                let det = d0.0 * d1.1 - d0.1 * d1.0;
                let s = ((p1.0 - p0.0) * d1.1 - (p1.1 - p0.1) * d1.0) / det;
                (p0.0 + d0.0 * s, p0.1 + d0.1 * s)
            }
            (Moved::Line { p, d }, Moved::Arc { c, r })
            | (Moved::Arc { c, r }, Moved::Line { p, d }) => line_circle(p, d, c, r),
            (Moved::Arc { .. }, Moved::Arc { .. }) => {
                panic!("two adjacent arcs are not in this oracle")
            }
        }
    };
    let pts: Vec<(f64, f64)> = (0..n)
        .map(|i| meet(moved[(i + n - 1) % n], moved[i], (verts[i].0, verts[i].1)))
        .collect();
    (0..n)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            let bulge = match moved[i] {
                Moved::Line { .. } => 0.0,
                Moved::Arc { r, .. } => {
                    let theta = 2.0 * ((a.0 - b.0).hypot(a.1 - b.1) / (2.0 * r)).asin();
                    (theta / 4.0).tan()
                }
            };
            (a.0, a.1, bulge)
        })
        .collect()
}

/// The volume of a spherical cap of height `h` on a sphere of radius
/// `r`.
pub fn cap_volume(r: f64, h: f64) -> f64 {
    PI * h.powi(2) * (3.0 * r - h) / 3.0
}

/// The volume balls of radii `big` and `small` share at centre distance
/// `d`, in the closed form that never forms the radical plane (so it
/// does not share a formula with the kernel's section circle): all of
/// the smaller ball when one holds the other, nothing when they stand
/// apart.
pub fn ball_lens(big: f64, small: f64, d: f64) -> f64 {
    if d >= big + small {
        return 0.0;
    }
    if d <= (big - small).abs() {
        return ball_volume(big.min(small));
    }
    PI * (big + small - d).powi(2)
        * (d.powi(2) + 2.0 * d * small - 3.0 * small.powi(2) + 2.0 * d * big + 6.0 * small * big
            - 3.0 * big.powi(2))
        / (12.0 * d)
}

/// The lens two balls `r1`, `r2` at centre distance `d` share.
pub fn lens_volume(r1: f64, r2: f64, d: f64) -> f64 {
    let x = (d.powi(2) + r1.powi(2) - r2.powi(2)) / (2.0 * d);
    cap_volume(r1, r1 - x) + cap_volume(r2, r2 - (d - x))
}

/// The area of the disc of radius `rho` at the origin left of `x` and
/// below `y`: `∫ (clamp(y, −s, s) + s) dX` over `X < x`, `s = √(ρ² − X²)`,
/// in closed form on the pieces where the clamp is fixed.
fn quadrant(rho: f64, x: f64, y: f64) -> f64 {
    let s = |t: f64| (rho * rho - t * t).max(0.0).sqrt();
    // `∫_{−ρ}^{t} s`.
    let arc = |t: f64| {
        let t = t.clamp(-rho, rho);
        0.5 * (t * s(t) + rho * rho * (t / rho).asin()) + 0.25 * PI * rho * rho
    };
    let x = x.clamp(-rho, rho);
    let a = s(y);
    // Inside `|X| < a` the clamp is `y`; outside it is `s` (above the
    // chord) or `−s` (below it).
    let inner = |lo: f64, hi: f64| {
        let (lo, hi) = (lo.max(-a), hi.min(a));
        if hi > lo {
            y * (hi - lo) + arc(hi) - arc(lo)
        } else {
            0.0
        }
    };
    let outer = |lo: f64, hi: f64| {
        if y < 0.0 {
            return 0.0;
        }
        let mut total = 0.0;
        for (p, q) in [(-rho, -a), (a, rho)] {
            let (p, q) = (p.max(lo), q.min(hi));
            if q > p {
                total += 2.0 * (arc(q) - arc(p));
            }
        }
        total
    };
    inner(-rho, x) + outer(-rho, x)
}

/// The area of the disc of radius `rho` centred `(cx, cy)` inside the
/// rectangle `[x0, x1] × [y0, y1]`.
fn disc_in_rect(rho: f64, (cx, cy): (f64, f64), (x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> f64 {
    let f = |x: f64, y: f64| quadrant(rho, x - cx, y - cy);
    f(x1, y1) - f(x0, y1) - f(x1, y0) + f(x0, y0)
}

/// Adaptive Simpson on `[a, b]`.
pub fn simpson(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    /// One panel `(a, b)`, its end and middle values, and its estimate.
    fn step(
        f: &dyn Fn(f64) -> f64,
        (a, b): (f64, f64),
        (fa, fm, fb): (f64, f64, f64),
        whole: f64,
        depth: u32,
    ) -> f64 {
        let (m, h) = (0.5 * (a + b), b - a);
        let (flm, frm) = (f(0.5 * (a + m)), f(0.5 * (m + b)));
        let left = h / 12.0 * (fa + 4.0 * flm + fm);
        let right = h / 12.0 * (fm + 4.0 * frm + fb);
        if depth == 0 || (left + right - whole).abs() <= 1e-15 {
            return left + right + (left + right - whole) / 15.0;
        }
        step(f, (a, m), (fa, flm, fm), left, depth - 1)
            + step(f, (m, b), (fm, frm, fb), right, depth - 1)
    }
    let (fa, fm, fb) = (f(a), f(0.5 * (a + b)), f(b));
    step(
        f,
        (a, b),
        (fa, fm, fb),
        (b - a) / 6.0 * (fa + 4.0 * fm + fb),
        40,
    )
}

/// The volume the ball `(r, c)` shares with the box `b`: the stack of
/// its slices' disc-in-rectangle areas over height.
pub fn ball_in_box(r: f64, c: (f64, f64, f64), b: [(f64, f64); 3]) -> f64 {
    let (lo, hi) = ((c.2 - r).max(b[2].0), (c.2 + r).min(b[2].1));
    if hi <= lo {
        return 0.0;
    }
    let area = |z: f64| {
        let rho = (r * r - (z - c.2).powi(2)).max(0.0).sqrt();
        disc_in_rect(rho, (c.0, c.1), b[0], b[1])
    };
    simpson(&area, lo, hi)
}

/// **The cavity a shell of thickness `t` cuts in a frustum wedge**: the
/// frustum of radii `r0` at `z = 0` and `r1` at `z = h` about `z`, turned
/// `turn` about its axis between two meridian caps. At height `z` the
/// cavity's section is the disc of the moved cone's radius
/// `R(z) = r0 + k·z − t·√(1 + k²)` (`k = (r1 − r0)/h`) met by the moved
/// caps, whose crossing line stands `a = t/sin γ` out along the
/// bisector, `γ = turn/2`. The rays from it within `γ` of the bisector
/// meet the disc at `√(R² − a² sin² ψ) − a cos ψ`, so the area is
/// `½∫(√(R² − a² sin² ψ) − a cos ψ)² dψ`
/// `= R²(γ − asin(t/R)) + t²·cot γ − t·√(R² − t²)` (the substitution
/// `u = a sin ψ` takes the cross term to `∫√(R² − u²) du` over `|u| ≤ t`).
/// A reflex turn's cavity is the disc less the complement's wedge, of
/// half-angle `γ' = π − γ`, moved out by `t`: rays from its apex
/// `t/sin γ'` behind the axis meet the disc at
/// `√(R² − a'² sin² ψ) + a' cos ψ`, so the cavity's area is
/// `πR² − (R²(γ' + asin(t/R)) + t²·cot γ' + t·√(R² − t²))`, which is the
/// expression above in `γ` since `π − γ' = γ` and `cot γ' = −cot γ`.
/// Stacked over `[t, h − t]`.
///
/// **A whole cone's wedge** (`r1 = 0`, no top disc) ends where the section
/// does. Under a half turn that is at `R = a`, the crossing line's meeting
/// with the moved cone. A reflex one goes on past it, in the two segments
/// that the caps cut from the disc apart, each of area
/// `R²·acos(t/R) − t·√(R² − t²)`, to `R = t`.
pub fn frustum_wedge_cavity(r0: f64, r1: f64, h: f64, turn: f64, t: f64) -> f64 {
    let k = (r1 - r0) / h;
    let gamma = 0.5 * turn;
    let radius = |z: f64| r0 + k * z - t * k.hypot(1.0);
    let height = |r: f64| (r - r0 + t * k.hypot(1.0)) / k;
    let area = |z: f64| {
        let r = radius(z);
        r * r * (gamma - (t / r).asin()) + t * t / gamma.tan() - t * (r * r - t * t).sqrt()
    };
    if r1 > 0.0 {
        return simpson(&area, t, h - t);
    }
    let parted = height(t / gamma.sin());
    let whole = simpson(&area, t, parted);
    if gamma < 0.5 * PI {
        return whole;
    }
    let segments = |z: f64| {
        let r = radius(z).max(t);
        2.0 * (r * r * (t / r).acos() - t * (r * r - t * t).sqrt())
    };
    whole + simpson(&segments, parted, height(t))
}

/// **A cone with a quarter bitten out past its axis, eroded by `t`** (at
/// `t = 0`, the body itself): the cone of base radius `r0` and height `h`
/// less every point past both `x = −a` and `z = −b`, `a, b > 0`. Its section
/// at a height is the moved cone's disc, of radius `R`, less the moved
/// quarter plane past `−p` and `−q`, `p = a + t`, `q = b + t`.
///
/// While the quarter's corner is in the disc, with
/// `F(x) = ½(x·√(R² − x²) + R²·asin(x/R))` and `X = √(R² − q²)` the quarter
/// takes `F(X) − F(−p) + q·(X + p) + 2(F(R) − F(X))`. Above that the disc
/// keeps the two segments past `p` and past `q`, which do not meet, each
/// `R²·acos(d/R) − d·√(R² − d²)` until `R = d`.
pub fn bitten_cone(r0: f64, h: f64, (a, b): (f64, f64), t: f64) -> f64 {
    let k = r0 / h;
    let radius = |y: f64| r0 - k * y - t * k.hypot(1.0);
    let height = |r: f64| (r0 - t * k.hypot(1.0) - r) / k;
    let (p, q) = (a + t, b + t);
    let whole = |y: f64| {
        let r = radius(y);
        let f = |x: f64| {
            0.5 * (x * (r * r - x * x).max(0.0).sqrt() + r * r * (x / r).clamp(-1.0, 1.0).asin())
        };
        let x = (r * r - q * q).sqrt();
        PI * r * r - (f(x) - f(-p) + q * (x + p) + 2.0 * (f(r) - f(x)))
    };
    let segment = |d: f64| {
        move |y: f64| {
            let r = radius(y).max(d);
            r * r * (d / r).acos() - d * (r * r - d * d).sqrt()
        }
    };
    let parted = height(p.hypot(q));
    simpson(&whole, t, parted)
        + simpson(&segment(p), parted, height(p))
        + simpson(&segment(q), parted, height(q))
}

/// **The boundary area of [`frustum_wedge_cavity`]'s cavity** (at `t = 0`,
/// the operand's own): with `A(z)` that oracle's section area,
///
/// - the cone face projects along the axis onto `A(t) − A(h − t)` (the
///   sections are nested as the radius falls or rises), and its normal
///   makes `π/2 − α` with the axis, so its area is that over `sin α`,
///   `tan α = |r1 − r0|/h`;
/// - the moved discs are `A(t)` and `A(h − t)`;
/// - each moved cap is the strip from the caps' crossing line, `t·cot γ`
///   along it from the axis's foot, out to the moved cone,
///   `∫(√(R² − t²) − t·cot γ) dz` (a reflex turn's crossing line stands
///   behind the axis, `−t·cot γ` along it, and `cot γ < 0` there).
pub fn frustum_wedge_cavity_area(r0: f64, r1: f64, h: f64, turn: f64, t: f64) -> f64 {
    let k = (r1 - r0) / h;
    let gamma = 0.5 * turn;
    let radius = |z: f64| r0 + k * z - t * k.hypot(1.0);
    let section = |z: f64| {
        let r = radius(z);
        r * r * (gamma - (t / r).asin()) + t * t / gamma.tan() - t * (r * r - t * t).sqrt()
    };
    let strip = |z: f64| {
        let r = radius(z);
        (r * r - t * t).sqrt() - t / gamma.tan()
    };
    let sin_a = k.abs() / k.hypot(1.0);
    let (bottom, top) = (section(t), section(h - t));
    (bottom - top).abs() / sin_a + bottom + top + 2.0 * simpson(&strip, t, h - t)
}

/// The volume of a ball of radius `r`.
pub fn ball_volume(r: f64) -> f64 {
    4.0 / 3.0 * PI * r.powi(3)
}

/// **How far a body's integrated volume may stand from its closed
/// form**: the quadrature's certified pad, the run's ε over the body's
/// surface (every edge and vertex the kernel places stands within ε of
/// its carriers, so the boundary between them moves by no more), and the
/// rounding of the sums.
pub fn volume_slack(m: &topo::MassProperties<f64>, want: f64) -> f64 {
    m.volume_pad + m.surface_area * geom_core::Tol::witness().eps() + 1e-12 * want.abs().max(1.0)
}

/// **`body` weighs `want`**: its volume read at the pinned resolution, met
/// there, so the pad has a ceiling ([`widest_met_pad`]), and within
/// [`volume_slack`] of the closed form.
pub fn weighs(what: &str, body: &topo::AtRestBody<f64>, want: f64) {
    let m = topo::test_support::pinned_volume(what, body, geom_core::Tol::witness());
    println!(
        "[measured] {what}: {} ± {:e} against {want}",
        m.volume, m.volume_pad
    );
    assert!(
        (m.volume - want).abs() <= volume_slack(&m, want),
        "{what}: {} ± {:e} against {want}",
        m.volume,
        m.volume_pad
    );
}

/// **The widest half-width a volume read to `len` may have** (m³), where the
/// reading stopped at `Stop::Met`: `len·A/2`, on the least area the reading
/// leaves. A resolution is met where the summed flux width over `3A`, the
/// mean displacement of the boundary, is at most `len`
/// (`geom_brep::props::quad::mean_boundary_displacement`), and the flux is
/// three volumes, `6·pad` wide.
pub fn widest_met_pad(m: &topo::MassProperties<f64>, len: f64) -> f64 {
    0.5 * len * (m.surface_area - m.area_pad)
}
