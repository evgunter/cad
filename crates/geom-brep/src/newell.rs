//! Newell face equations: certified planes from loop vertex data
//! (Mäntylä ch. 13.1, with the Problem 13.1 translate-to-origin
//! accuracy fix as the **default**, not an exercise).
//!
//! [`newell_plane`] turns an ordered loop of vertex positions into a
//! certified [`Surface::Plane`]. No production door calls it: a door
//! that builds a planar face states the plane its construction holds
//! (a sweep's cap is its station's frame, a wall's normal the frame
//! turning its segment's direction), and fitting a plane to the
//! vertices it placed would give the plane width the face does not
//! have over a parameter box. It is the test fixtures' plane mint —
//! a body laid down from corner lists needs a certified plane through
//! them — and lives behind `test-support` for that reason. The tier-3
//! validator re-checks a stored plane against the vertices at rest.
//!
//! # The method, and why translate-to-origin
//!
//! Newell's normal is the cross-product sum `Σ pᵢ × pᵢ₊₁` (cyclic).
//! Evaluated raw, each term has magnitude ~|p|² and the sum cancels to
//! ~(loop area): for a feature of extent 1 m at offset 1e8 m, the
//! terms are ~1e16 and f64 keeps ~none of the ~1e0 result — the normal
//! is noise. Subtracting a point of the loop first makes each term
//! ~extent², eliminating the cancellation entirely. The sum is the same
//! real about any point; the module reads it two ways and keeps the
//! better:
//!
//! - **The fan about the first vertex `p₀`**: `N = Σ (pᵢ − p₀) × (pᵢ₊₁ − p₀)`,
//!   each term the fan triangle `(p₀, pᵢ, pᵢ₊₁)`'s vector area crossed at
//!   that triangle's vertex opposite its longest edge, the cross of its two
//!   shortest sides ([`vector_area`]). The three crosses of a triangle are
//!   one real, so the choice moves only the rounding: crossed at `p₀`, a
//!   thin quad's far triangle, or a needle's from its apex, crosses two
//!   long sides nearly parallel and rounds about their product against an
//!   area about one of them times the width. A difference `pᵢ − p₀` is
//!   exact only where the two points are close (Sterbenz) or dyadic, which
//!   fixture data often is and a turned or far-placed loop is not.
//! - **The cyclic sum about the centroid**: `Σ (pᵢ − c) × (pᵢ₊₁ − c)`,
//!   carrying the centroid's rounding into every term. Where `N` is small
//!   against its terms, a component zero in the reals keeps that rounding,
//!   widened by normalizing: about `1e-6` of the normal at the interval
//!   lane on the slotted pyramid's needle, twenty bands wide at ε = `1e-12`
//!   (`work/embedgate/the-slotted-pyramid-floors-at-eps-1e-12.md`), where
//!   the fan reads it zero.
//!
//! Neither bounds the other: the fan is tighter on needles and thin strips
//! in general, the centroid form on some strips with vertices along their
//! long sides. So at an enclosure the two are met, component by component
//! ([`geom_core::Real::meet_readings`]: their intersection, never looser
//! than either; a disjoint meet is a defect and fails loud). **The centroid
//! form is met first**: a symbolic meet keeps the first reading's
//! expression, and the centroid form's is a plain sum, off which a zero is
//! proved, where the fan's is a tree of selects. At a point scalar the meet
//! is the centroid form alone, so where its plane is refused the fan's is
//! certified instead: each certification measures the plane it returns, so
//! either is sound.
//!
//! **What certifies still depends on the loop's start vertex** at fine ε
//! on thin strips, since the fan's triangles are its start's. Over random
//! planar strips `10.5ε` to `100ε` across with up to two extra vertices on
//! the long sides, turned, at `f64` from every start (18,172 loops), the
//! fan alone refuses 226 at ε = `1e-9` and the two in turn 108, none at `1e-6`; at `1e-12` nearly every such strip is past what
//! `f64` holds by either form (measured 2026-12-22).
//!
//! The plane's origin is the centroid `c = (Σ pᵢ)/n` (on the plane
//! whenever the vertices are — the mean of points within ε of a plane is
//! within ε of it); `u_ref` is the caller's reference direction with its
//! component along the normal removed, normalized.
//!
//! **This module picks no reference.** The caller holds an in-plane
//! direction from its own construction (a fixture's first edge) and
//! passes it, so the
//! plane's `u_ref` is a function of the inputs and moves with them under
//! a rigid motion of the computing frame (D10 `[placement.frame]`). The
//! certification below measures vertex distances to `(origin, normal)`
//! and reads none of `u_ref`'s properties; a reference along the normal
//! has no in-plane component and poisons `u_ref`, which is the honest
//! answer for a caller that holds no in-plane direction.
//!
//! The far-from-origin accuracy is pinned by the 1e8-offset rectangle
//! test at ε = 1e-9.
//!
//! # Orientation contract
//!
//! The returned normal is the **right-hand normal of the vertex order**:
//! walk the loop in the given order and the normal points toward the
//! viewer who sees that walk counterclockwise. Callers feeding a face's
//! outer loop in `next` order therefore get the *outward* normal (the
//! ratified interior-left convention) — orientation is the caller's
//! loop order, never a hidden choice here.
//!
//! # Certification
//!
//! Every vertex's signed distance to the constructed plane is
//! classified against the run's linear band: |dᵢ| ≤ ε required
//! (`NewellRead::PlaneResidual`). A definite excess is
//! [`NewellError::NotPlanar`]; an in-band or poisoned residual (e.g. a
//! degenerate loop whose normal normalizes to poison) escalates
//! (D4 ¶3) — total, never a panic.
//!
//! # What certification does NOT pin: the normal's direction on
//! near-collinear input
//!
//! The residual contract is *positional*: every vertex within ε of the
//! returned plane. For a **near-collinear** loop — all vertices within
//! ε of a line — infinitely many planes satisfy that contract, and the
//! returned normal's *direction* is determined by the sub-ε lateral
//! noise: two inputs differing by a fraction of ε can receive
//! near-opposite certified normals. This is inherent to
//! under-determined data, not a defect of the method (exact
//! collinearity escalates via the poison normal; the near-collinear
//! band cannot, because the residuals honestly certify). Consumers
//! reading the normal as an *orientation* (outward-normal contracts)
//! must not feed near-collinear loops expecting a stable direction,
//! and anything that might should treat the direction as data-quality-
//! limited. (M2 PR 3 review, N3 — pinned by the promoted
//! `fixed_n3_*` test.)

use geom::Surface;
use geom_core::{Band, COINCIDENCE_RECOURSE, Decide, Indeterminate, Margin, Point3, Sign, Vec3};

use crate::dihedral::decide;

geom_core::decisions! {
    /// Whether a loop's points lie on one plane.
    pub enum NewellRead {
        /// Every vertex lies on the loop's plane.
        PlaneResidual,
    }
}

/// Typed failure of [`newell_plane`] (closed enum, D4 ¶3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NewellError {
    /// Fewer than three vertices: no plane is determined.
    TooFewVertices {
        /// The vertex count given.
        got: usize,
    },
    /// A vertex is definitely off the constructed plane (its residual
    /// exceeds the escalation threshold): the loop is not planar at
    /// tolerance.
    NotPlanar {
        /// The index (in the given order) of the offending vertex.
        vertex: usize,
    },
    /// A residual classification escalated: in the sliver band, or
    /// poisoned (degenerate loops — collinear or coincident vertices —
    /// surface here through the poison normal).
    Escalated {
        /// The index of the vertex whose residual escalated.
        vertex: usize,
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
}

impl core::fmt::Display for NewellError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TooFewVertices { got } => {
                write!(
                    f,
                    "{got} vertices cannot determine a plane (a loop needs 3)"
                )
            }
            Self::NotPlanar { vertex } => write!(
                f,
                "vertex {vertex} lies definitely off the loop's plane, so the loop is not \
                 planar at tolerance"
            ),
            Self::Escalated { vertex, cause } => cause
                .undecided(
                    format_args!("whether vertex {vertex} lies on the loop's plane"),
                    cause.ending(COINCIDENCE_RECOURSE),
                )
                .fmt(f),
        }
    }
}

impl std::error::Error for NewellError {}

/// **Twice the vector area of the triangle `(a, b, c)`**, crossed at its
/// vertex opposite its longest edge (Kahan's choice): there the two edges
/// crossed are its two shortest, so the products' rounding is about their
/// lengths' product, where at another vertex a long side crossed with a
/// long side nearly parallel to it (a thin quad's far triangle, a needle
/// crossed at its tip) rounds about the long sides' product, against an
/// area about one of them times the width. The three crosses are one real;
/// the choice is the well-conditioned member's ([`geom_core::Real::select_le_zero`]),
/// and where a comparison is undecided the hull of both, which encloses
/// that real as each does.
fn vector_area<T: Decide>(a: Point3<T>, b: Point3<T>, c: Point3<T>) -> Vec3<T> {
    let (ab, bc, ca) = (b - a, c - b, a - c);
    let (lab, lbc, lca) = (ab.dot(ab), bc.dot(bc), ca.dot(ca));
    let pick = |x: T, le: Vec3<T>, gt: Vec3<T>| {
        Vec3::new(
            x.select_le_zero(le.x, gt.x),
            x.select_le_zero(le.y, gt.y),
            x.select_le_zero(le.z, gt.z),
        )
    };
    // `ab` against `ca`: the longer's opposite corner, `b` (at `ca`) or
    // `c` (at `ab`).
    let at_b = (c - b).cross(a - b);
    let at_c = (a - c).cross(b - c);
    let longer = (lab - lca).select_le_zero(lca, lab);
    let candidate = pick(lab - lca, at_b, at_c);
    // Then `bc` against the longer: at `a` where `bc` is longest.
    let at_a = ab.cross(c - a);
    pick(lbc - longer, candidate, at_a)
}

/// Computes the certified [`Surface::Plane`] of an ordered planar loop
/// by translate-to-origin Newell (module docs: method, orientation
/// contract, certification), charted with `u_ref`'s in-plane component
/// (module docs: the caller's reference). `band` is the run's linear
/// band.
///
/// Evaluation order (fixed, D9): centroid as the left-to-right sum of
/// the points' coordinates divided by n; the cyclic cross-sum about it,
/// left-to-right; the cross-sum about the first vertex, left-to-right over
/// the consecutive pairs of the rest (the terms holding the first vertex
/// are zero), each term the fan triangle's vector area crossed at its
/// vertex opposite its longest edge ([`vector_area`]); their meet;
/// normalize; residuals in vertex order.
///
/// # Errors
///
/// [`NewellError`] — arity, definite non-planarity, or escalation (the
/// first failing vertex, in order).
pub fn newell_plane<T: Decide>(
    points: &[Point3<T>],
    u_ref: Vec3<T>,
    band: Band,
) -> Result<Surface<T>, NewellError> {
    if points.len() < 3 {
        return Err(NewellError::TooFewVertices { got: points.len() });
    }
    // The centroid: the plane's origin, and the centroid form's anchor.
    let n = T::integer(points.len());
    let mut sum = Vec3::zero();
    for p in points {
        sum = sum + (*p - Point3::origin());
    }
    let centroid = Point3::origin() + sum / n;
    let (fan, cyclic) = (fan_sum(points), cyclic_sum(points, centroid));
    // The two readings met, component by component: at an enclosure their
    // intersection, never looser than either; at a point the centroid form
    // alone. The centroid form is first because a symbolic meet keeps the
    // first reading's expression, and no zero is proved off the fan's selects.
    let met = Vec3::new(
        T::meet_readings(cyclic.x, || fan.x),
        T::meet_readings(cyclic.y, || fan.y),
        T::meet_readings(cyclic.z, || fan.z),
    );
    // Certify the met plane; where it is refused, the fan's (at a point,
    // the other spelling's rounding). Each certification
    // measures the plane it returns, so either is sound; the met plane's
    // refusal is the one answered when both are refused.
    certified(points, centroid, met, u_ref, band)
        .or_else(|refusal| certified(points, centroid, fan, u_ref, band).map_err(|_| refusal))
}

/// **The fan sum about the first vertex** (module docs): twice the loop's
/// vector area, each triangle `(p₀, pᵢ, pᵢ₊₁)` crossed at its vertex
/// opposite its longest edge ([`vector_area`]).
fn fan_sum<T: Decide>(points: &[Point3<T>]) -> Vec3<T> {
    let mut fan = Vec3::zero();
    for pair in points[1..].windows(2) {
        fan = fan + vector_area(points[0], pair[0], pair[1]);
    }
    fan
}

/// **The cyclic sum about the centroid** (module docs): the same real
/// vector as [`fan_sum`], `Σ (pᵢ − c) × (pᵢ₊₁ − c)`.
fn cyclic_sum<T: Decide>(points: &[Point3<T>], centroid: Point3<T>) -> Vec3<T> {
    let mut cyclic = Vec3::zero();
    for (k, p) in points.iter().enumerate() {
        let next = points[(k + 1) % points.len()];
        cyclic = cyclic + (*p - centroid).cross(next - centroid);
    }
    cyclic
}

/// **The plane through `centroid` along the normal sum `normal_sum`**,
/// charted with `u_ref`'s in-plane component, certified: every one of
/// `points` within the band of it ([`NewellRead::PlaneResidual`]), checked in
/// vertex order.
#[expect(
    clippy::disallowed_methods,
    reason = "the Newell normal and seam squared with no decision: owed a decided mint (work/onehome/newell-plane-squares-its-normal-and-reference-undecided.md)"
)]
fn certified<T: Decide>(
    points: &[Point3<T>],
    centroid: Point3<T>,
    normal_sum: Vec3<T>,
    u_ref: Vec3<T>,
    band: Band,
) -> Result<Surface<T>, NewellError> {
    let normal = normal_sum.normalize();
    let along = normal.dot(u_ref);
    let u_ref = (u_ref - normal * along).normalize();
    let plane = Surface::Plane {
        frame: geom::Frame::new(centroid, normal, u_ref),
    };
    for (i, p) in points.iter().enumerate() {
        let residual = (*p - centroid).dot(normal);
        match decide(NewellRead::PlaneResidual, Margin::of(residual), band) {
            Ok(Sign::Zero) => {}
            Ok(Sign::Positive | Sign::Negative) => {
                return Err(NewellError::NotPlanar { vertex: i });
            }
            Err(cause) => {
                return Err(NewellError::Escalated {
                    vertex: i,
                    cause: cause.erased(),
                });
            }
        }
    }
    Ok(plane)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Tol;

    use super::*;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **A needle's normal is read tight at the interval lane, in either
    /// vertex order**: the triangle `(½, −s, 0)`, `(½, s, 0)`, `(0, 0, 1)`
    /// with `s = 1e-10`, twenty bands wide at ε = `1e-12`, charted along its
    /// short base, its loop started at a base vertex and at the apex. Its
    /// normal is `(2, 0, 1)/√5`; its `y` reads zero within `1e-15`, and its
    /// chart's first axis is the base's direction as tightly. About the
    /// centroid alone the `y` kept the centroid's rounding, normalized by
    /// the needle's `|N| ≈ 2s`, about `±1.3e-6`; crossed at the apex (the
    /// fan from the apex crossed at `p₀`) about `±1.5e-7`. Red if the
    /// normal is the centroid form alone, or the fan crossed at `p₀`.
    #[test]
    fn a_needles_normal_is_read_tight_at_the_interval_lane() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Real as _};
        let s = 1e-10;
        let at = |x: f64, y: f64, z: f64| {
            Point3::new(
                Interval::from_f64(x),
                Interval::from_f64(y),
                Interval::from_f64(z),
            )
        };
        let (b0, b1, apex) = (at(0.5, -s, 0.0), at(0.5, s, 0.0), at(0.0, 0.0, 1.0));
        for (order, pts) in [
            ("base first", [b0, b1, apex]),
            ("apex first", [apex, b0, b1]),
        ] {
            let Surface::Plane { frame } = newell_plane(&pts, b1 - b0, band()).unwrap() else {
                panic!("a plane")
            };
            let width = |x: Interval| x.hi() - x.lo();
            let (n, u) = (frame.axis(), frame.u_ref());
            assert!(
                width(n.y) <= 1e-15 && n.y.lo() <= 0.0 && 0.0 <= n.y.hi(),
                "{order}: the normal's y: {n:?}"
            );
            let r5 = 5.0_f64.sqrt();
            assert!(
                (n.x.lo() - 2.0 / r5).abs() < 1e-12 && (n.z.lo() - 1.0 / r5).abs() < 1e-12,
                "{n:?}"
            );
            assert!(
                width(u.x) <= 1e-15 && width(u.z) <= 1e-15 && (u.y.lo() - 1.0).abs() < 1e-12,
                "{order}: the chart's axis: {u:?}"
            );
        }
        // Turned (as the thin-strip rows are), the needle's differences
        // are no longer exact: every component of its normal stays tight
        // in either order.
        let width = |x: Interval| x.hi() - x.lo();
        let iv = |p: Point3<f64>| at(p.x, p.y, p.z);
        let (b0, b1, apex) = (
            iv(turned([0.5, -s, 0.0])),
            iv(turned([0.5, s, 0.0])),
            iv(turned([0.0, 0.0, 1.0])),
        );
        for (order, pts) in [
            ("base first", [b0, b1, apex]),
            ("apex first", [apex, b0, b1]),
        ] {
            let Surface::Plane { frame } = newell_plane(&pts, b1 - b0, band()).unwrap() else {
                panic!("a plane")
            };
            let n = frame.axis();
            assert!(
                width(n.x).max(width(n.y)).max(width(n.z)) <= 1e-12,
                "turned, {order}: the normal {n:?}"
            );
        }
    }

    /// **A thin quad's plane is certified whichever corner its loop starts
    /// at**: the four long faces of a needle `1` long and `10.5ε` across,
    /// turned `2.4` about `(0.3, −0.7, 0.2)` (a pose
    /// `topo`'s `exact_enclosure_rows` builds), each loop started at each
    /// of its corners, read at `f64`. A fan from any corner holds a triangle
    /// of the far short side and the corner, whose two long sides cross
    /// nearly parallel; crossed there it rounds past the band, and crossed
    /// at its vertex opposite its longest edge it does not
    /// ([`vector_area`]): the fan's own plane is certified, and so the met
    /// one. Read at ε = `1e-9` whatever the run's. Red if a fan triangle
    /// is crossed at `p₀`.
    #[test]
    fn a_thin_quads_plane_is_certified_from_every_corner() {
        let w = 10.5e-9;
        let turn = turned;
        let h = 0.5 * w;
        for face in 0..4 {
            let side = |t: f64| match face {
                0 => [h, t],
                1 => [-h, t],
                2 => [t, h],
                _ => [t, -h],
            };
            let corners = [(0.0, -h), (0.0, h), (1.0, h), (1.0, -h)].map(|(x, t)| {
                let [y, z] = side(t);
                turn([x, y, z])
            });
            for start in 0..4 {
                let pts: Vec<Point3<f64>> = (0..4).map(|i| corners[(start + i) % 4]).collect();
                let u = pts[1] - pts[0];
                assert!(
                    certified(&pts, centroid_of(&pts), fan_sum(&pts), u, band_at_1e9()).is_ok(),
                    "face {face}, from corner {start}: the fan's plane"
                );
                assert!(
                    newell_plane(&pts, u, band_at_1e9()).is_ok(),
                    "face {face}, from corner {start}"
                );
            }
        }
    }

    /// [`a_thin_quads_plane_is_certified_from_every_corner`]'s turn,
    /// `2.4` about `(0.3, −0.7, 0.2)` (Rodrigues).
    fn turned(p: [f64; 3]) -> Point3<f64> {
        let (k, ang) = ([0.3_f64, -0.7, 0.2], 2.4_f64);
        let l = (k[0] * k[0] + k[1] * k[1] + k[2] * k[2]).sqrt();
        let k = k.map(|x| x / l);
        let (sn, cs) = ang.sin_cos();
        let kp = [
            k[1] * p[2] - k[2] * p[1],
            k[2] * p[0] - k[0] * p[2],
            k[0] * p[1] - k[1] * p[0],
        ];
        let d = k[0] * p[0] + k[1] * p[1] + k[2] * p[2];
        let q: [f64; 3] = core::array::from_fn(|i| p[i] * cs + kp[i] * sn + k[i] * d * (1.0 - cs));
        Point3::new(q[0], q[1], q[2])
    }

    /// The centroid of `pts`, as [`newell_plane`] reads it.
    fn centroid_of(pts: &[Point3<f64>]) -> Point3<f64> {
        let mut sum = Vec3::zero();
        for p in pts {
            sum = sum + (*p - Point3::origin());
        }
        Point3::origin() + sum / (pts.len() as f64)
    }

    /// The band at ε = `1e-9`, whatever the run's: the thin-strip rows'
    /// widths are measured there.
    fn band_at_1e9() -> Band {
        Band::linear_at(Tol::witness(), 1e-9).unwrap()
    }

    /// **A strip the Kahan fan refuses is certified on the centroid form**
    /// ([`newell_plane`]'s first reading at a point): two planar strips at `f64` whose
    /// Kahan fan, from the start given, rounds a vertex past the band at
    /// ε = `1e-9`, where the centroid form's plane holds every vertex. One
    /// is a hexagon `3` long and `10.5ε` across, turned as
    /// [`a_thin_quads_plane_is_certified_from_every_corner`]'s quads are,
    /// from its vertex 3 (the fan's residual `1.33ε`, the centroid form's
    /// `0.43ε`, measured); the other a heptagon `3.73` long and `18.6ε`
    /// across, from its vertex 3, found by a random search over such strips.
    /// The row asserts the fan alone refuses each. Red if the fan is the only
    /// reading asked at a point.
    #[test]
    fn a_strip_the_kahan_fan_refuses_is_certified_on_the_centroid_form() {
        let w = 10.5e-9;
        let w2 = 1.859_557_885_732_077_6e-8;
        for (what, corners, start) in [
            (
                "the hexagon",
                vec![
                    [0.0, 0.0, 0.0],
                    [1.2, 0.0, 0.0],
                    [3.0, 0.0, 0.0],
                    [3.0, w, 0.0],
                    [1.5, w, 0.0],
                    [0.0, w, 0.0],
                ],
                3,
            ),
            (
                "the heptagon",
                vec![
                    [0.0, 0.0, 0.0],
                    [0.278_788_117_333_301_3, 0.0, 0.0],
                    [2.801_763_785_645_118_5, 0.0, 0.0],
                    [3.733_446_832_300_104, 0.0, 0.0],
                    [3.733_446_832_300_104, w2, 0.0],
                    [1.868_985_008_396_024_4, w2, 0.0],
                    [0.0, w2, 0.0],
                ],
                3,
            ),
        ] {
            let turned: Vec<Point3<f64>> = corners.iter().map(|&p| turned(p)).collect();
            let pts: Vec<Point3<f64>> = (0..turned.len())
                .map(|i| turned[(start + i) % turned.len()])
                .collect();
            let centroid = centroid_of(&pts);
            let u = pts[1] - pts[0];
            assert!(
                certified(&pts, centroid, fan_sum(&pts), u, band_at_1e9()).is_err(),
                "{what}: the Kahan fan alone refuses it"
            );
            assert!(
                newell_plane(&pts, u, band_at_1e9()).is_ok(),
                "{what}: certified on the centroid form"
            );
        }
    }

    /// **A needle the centroid form refuses is certified on the fan**
    /// ([`newell_plane`]'s second reading at a point): the needle of
    /// [`a_needles_normal_is_read_tight_at_the_interval_lane`], turned, at
    /// `f64` and ε = `1e-12`, from a base vertex and from the apex. The
    /// centroid form's plane is refused, which the row asserts, and the fan's
    /// normal stands `9.0e-8` rad off the exact one (measured). Red if a
    /// refused centroid plane is the answer, the fan not asked.
    #[test]
    fn a_needle_the_centroid_form_refuses_is_certified_on_the_fan() {
        let s = 1e-10;
        let band = Band::linear_at(Tol::witness(), 1e-12).unwrap();
        let [b0, b1, apex] = [[0.5, -s, 0.0], [0.5, s, 0.0], [0.0, 0.0, 1.0]].map(turned);
        let exact = turned([2.0, 0.0, 1.0]) - Point3::origin();
        for (order, pts) in [
            ("base first", [b0, b1, apex]),
            ("apex first", [apex, b0, b1]),
        ] {
            let centroid = centroid_of(&pts);
            assert!(
                certified(&pts, centroid, cyclic_sum(&pts, centroid), b1 - b0, band).is_err(),
                "{order}: the centroid form alone refuses it"
            );
            let Surface::Plane { frame } = newell_plane(&pts, b1 - b0, band).unwrap() else {
                panic!("a plane")
            };
            let off = frame.axis().cross(exact).norm() / exact.norm();
            assert!(off < 1e-7, "{order}: the normal stands {off:e} rad off");
        }
    }

    /// **At the symbolic scalar a chart is read off the centroid form's
    /// expression**: a flat quadrilateral, one corner's `x` a parameter over
    /// `±1e-3`, its loop started at each corner and charted along its first
    /// side. A point half an `ε` off a line of the plane is read within ε of
    /// it in that chart, from every start, though the chart moves with the
    /// parameter and the enclosure alone is far wider. Red if the fan is met
    /// first: a symbolic meet keeps the first reading's expression, and no
    /// zero is proved off the fan's selects.
    #[test]
    fn a_symbolic_chart_is_read_off_the_centroid_form() {
        use geom_core::sym::{ParamSymbol, SymBudget, with_session};
        use geom_core::{Interval, Real as _, Sym};
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let ((), _) = with_session(budget, || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("newell_centroid_first"));
            let g = Sym::param_over(symbol, Interval::from_bounds(-1e-3, 1e-3), -1e-3, 1e-3);
            let at = |(x, y): (f64, f64)| {
                Point3::new(Sym::from_f64(x), Sym::from_f64(y), Sym::from_f64(0.0))
            };
            let y = 1.0 + 0.5 * band().zero();
            let mut corners = [(0.5, y), (5.0, 1.0045), (5.0, 2.0), (-4.0, 1.0045)].map(at);
            corners[2].x = corners[2].x + g;
            for start in 0..4 {
                let pts: Vec<_> = (0..4).map(|i| corners[(start + i) % 4]).collect();
                let plane = newell_plane(&pts, pts[1] - pts[0], band()).unwrap();
                let Surface::Plane { frame } = plane else {
                    panic!("a plane")
                };
                let (u, v) = (frame.u_ref(), frame.axis().cross(frame.u_ref()));
                let chart = |p: Point3<Sym<Interval>>| {
                    let w = p - frame.origin();
                    (w.dot(u), w.dot(v))
                };
                let [a, b, p] = [(1.0, 1.0), (0.0, 1.0), (0.5, y)].map(|p| chart(at(p)));
                let off = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
                let read = decide(NewellRead::PlaneResidual, Margin::of(off), band());
                assert_eq!(read.ok(), Some(Sign::Zero), "from corner {start}: {off:?}");
            }
        });
    }

    #[test]
    fn unit_square_ccw_gives_plus_z() {
        // CCW in the xy-plane viewed from +z ⇒ normal = +z (the
        // orientation contract).
        let pts = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ];
        let plane = newell_plane(&pts, pts[1] - pts[0], band()).unwrap();
        let Surface::Plane {
            frame: carrier_frame,
        } = plane
        else {
            panic!("newell returns a plane");
        };
        let (origin, normal, u_ref) = (
            carrier_frame.origin(),
            carrier_frame.axis(),
            carrier_frame.u_ref(),
        );
        assert_eq!((normal.x, normal.y, normal.z), (0.0, 0.0, 1.0));
        assert_eq!((origin.x, origin.y), (0.5, 0.5));
        // u_ref is the given reference, which lies in the plane.
        assert_eq!((u_ref.x, u_ref.y, u_ref.z), (1.0, 0.0, 0.0));
        // A reference leaning out of the plane keeps its in-plane part.
        let Surface::Plane {
            frame: carrier_frame,
            ..
        } = newell_plane(&pts, Vec3::new(0.0, 2.0, 5.0), band()).unwrap()
        else {
            panic!("newell returns a plane");
        };
        let leaning = carrier_frame.u_ref();
        assert_eq!((leaning.x, leaning.y, leaning.z), (0.0, 1.0, 0.0));
        // Reversed order flips the normal.
        let rev: Vec<_> = pts.iter().rev().copied().collect();
        let Surface::Plane {
            frame: carrier_frame,
            ..
        } = newell_plane(&rev, rev[1] - rev[0], band()).unwrap()
        else {
            panic!("plane");
        };
        let n2 = carrier_frame.axis();
        assert_eq!((n2.x, n2.y, n2.z), (0.0, 0.0, -1.0));
    }

    /// The translate-to-origin pin (Problem 13.1 as default): a 1 m × 2 m
    /// rectangle offset 1e8 m from the origin, certified at ε = 1e-9
    /// and below (all CI ε rows). The corner coordinates are exact
    /// dyadics — 1e8 + small integers/halves are exactly representable
    /// — so the *data* is exactly planar and the certification residual
    /// isolates the **method's** error: translated Newell is exact
    /// here; the naive cross-sum's normal is garbage (demonstrated
    /// inline — its terms are ~1e16, past 2⁵³, and the cancellation
    /// leaves rounding noise of the same order as the true area
    /// vector).
    #[test]
    fn far_from_origin_rectangle_is_accurate() {
        // A tilted 1 × 2 rectangle: spanned by dyadic (non-unit) frame
        // vectors, so the corner coordinates are exact dyadics — the
        // data is *exactly* planar in ℝ, and the certification residual
        // isolates the method's own error.
        let off = Point3::new(1.0e8 + 0.25, 1.0e8 + 0.5, 1.0e8 + 0.125);
        let u = Vec3::new(1.0, 0.0, 0.5);
        let v = Vec3::new(0.0, 1.0, -0.25);
        let true_n = u.cross(v).normalize();
        let corner = |a: f64, b: f64| off + u * a + v * b;
        let pts = [
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 2.0),
            corner(0.0, 2.0),
        ];
        let plane = newell_plane(&pts, pts[1] - pts[0], band()).unwrap();
        let Surface::Plane {
            frame: carrier_frame,
            ..
        } = plane
        else {
            panic!("plane");
        };
        let normal = carrier_frame.axis();
        // Translated Newell is exact on this data (the centroid, and
        // both forms' differences and cross products, are all exact
        // dyadics): the
        // normal matches the frame's true normal to rounding and every
        // residual certified ≤ ε at ε = 1e-9 and below.
        assert!(normal.cross(true_n).norm() < 1e-15);
        assert!(normal.dot(true_n) > 0.0);

        // The naive (untranslated) cross-sum, for contrast: at 1e8
        // offsets its ~1e16 products round (past 2⁵³) and the
        // cancellation leaves a normal ~0.3 radians off — the
        // justification for the translate-to-origin default.
        let mut naive = Vec3::zero();
        for (i, p) in pts.iter().enumerate() {
            let q = pts[(i + 1) % pts.len()];
            naive = naive + (*p - Point3::origin()).cross(q - Point3::origin());
        }
        let naive_n = naive.normalize();
        let err = naive_n.cross(true_n).norm();
        assert!(
            err > 1e-2,
            "naive Newell unexpectedly accurate: {naive_n:?} (err {err:e})"
        );
    }

    #[test]
    fn non_planar_loop_is_rejected() {
        let lift = 1000.0 * Tol::witness().get().eps; // ≥ K·ε at every CI row
        let pts = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, lift),
            Point3::new(0.0, 1.0, 0.0),
        ];
        let err = newell_plane(&pts, pts[1] - pts[0], band()).unwrap_err();
        assert!(matches!(err, NewellError::NotPlanar { .. }), "{err:?}");
        // An in-band lift escalates instead. The fitted plane absorbs
        // 3/4 of a single-vertex lift (the Newell normal tilts toward
        // the best fit), so the worst residual is lift/4 — put THAT in
        // the band: lift = 12ε ⇒ residual ≈ 3ε ∈ (ε, 10ε).
        let lift = 12.0 * Tol::witness().get().eps;
        let pts = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, lift),
            Point3::new(0.0, 1.0, 0.0),
        ];
        let err = newell_plane(&pts, pts[1] - pts[0], band()).unwrap_err();
        assert!(matches!(err, NewellError::Escalated { .. }), "{err:?}");
    }

    #[test]
    fn degenerate_loops_escalate_not_panic() {
        // Collinear: zero normal ⇒ poison residuals ⇒ escalation.
        let pts = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
        ];
        let err = newell_plane(&pts, pts[1] - pts[0], band()).unwrap_err();
        assert!(matches!(err, NewellError::Escalated { .. }), "{err:?}");
        // Arity floor.
        assert_eq!(
            newell_plane(
                &[Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
                Vec3::new(1.0, 0.0, 0.0),
                band()
            )
            .unwrap_err(),
            NewellError::TooFewVertices { got: 2 }
        );
    }
}
