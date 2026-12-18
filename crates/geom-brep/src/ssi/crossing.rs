//! **A tangency of two quadrics read by the Krawczyk operator** (C5's
//! crossing tangency, C2's node end): the cone pairs' crossing, where the
//! partner's form along the cone's rulings has a saddle of value zero, is
//! no closed form, so its box is claimed by the zero of the pair's
//! tangency system that the operator proves alone in it.
//!
//! Each surface is a quadric `F(p) = c|q|² − s(â·q)² + k` of
//! `q = p − o`, read off its stored data as every enclosure here reads it
//! ([`super::enclose`]): a cone `cos²α|q|² − κ(â·q)²` about its apex,
//! `κ = cos²α·(2 − |â|²) + sin²α`; a cylinder `|q|² − (2 − |â|²)(â·q)² − r²`
//! about its axis point; a sphere `|q|² − r²` about its centre. The
//! gradient is `2Mq`, `M = cI − sââᵀ`, and the Hessian `2M`.
//!
//! The pair is tangent at a point of both surfaces where their gradients
//! are parallel, so every tangency in a box is a critical point of one
//! form `G` on the other's zero set `F = 0`: a zero of
//!
//! `Φ(p, λ) = (M_G·q_G − λ·M_F·q_F, F(p))`,
//!
//! whose Jacobian is `[[M_G − λM_F, −M_F·q_F], [2(M_F·q_F)ᵀ, 0]]`. With `m`
//! the box's middle and `Y` the inverse of the Jacobian's midpoint,
//! `K = m − Y·Φ(m) + (I − Y·J(X))·(X − m)` holds every zero of `Φ` in
//! `X`, and where `K` lies strictly inside `X` it holds one (as
//! [`super::node`]'s operator does for `∇φ` on a chart). `λ` ranges over
//! the ratio `(M_G·q_G)·(M_F·q_F)/|M_F·q_F|²` over the cube, which every
//! critical point in the cube takes, so the zero alone in `X` is the
//! cube's one critical point of `G` on `F = 0`, and so its one tangency.
//! `F` is the surface whose gradient the cube keeps off zero: a cube
//! holding a cone's apex, where the cone has no tangent plane, reads none
//! (`super::enclose::apex_alone` reads that node).
//!
//! At the zero, `G` on `F = 0` has the Hessian `M_G − λM_F` on the tangent
//! plane `(M_F·q_F)⊥`, whose determinant has the sign of
//! `bᵀ·adj(M_G − λM_F)·b`, `b = M_F·q_F` (the Jacobian's determinant is
//! twice it): negative, the section's two arcs cross there, a node;
//! positive, the surfaces touch at an isolated point.

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::interval::{dot, norm_sq};
use geom_core::k_stats::Magnitude;
use geom_core::{Band, Bounds, CertifiedBounds, Interval, Margin, Point3};

use super::enclose::{Box3, cone_angle, constv, implicit_enclosure};
use super::node::{KRAWCZYK_ROUNDS, mid, range};

/// The decision a tangency's partner value is read on ([`tangency_in`]).
pub(crate) const ON_PARTNER: &str = "ssi_crossing_on_partner";

/// **A cone, cylinder or sphere as a quadric** (module docs):
/// `c|q|² − s(a·q)² + k`, `q = p − o`.
#[derive(Clone, Copy, Debug)]
struct Quadric {
    o: [Interval; 3],
    a: [Interval; 3],
    c: Interval,
    s: Interval,
    k: Interval,
}

fn at<T: CertifiedBounds>(p: Point3<T>) -> [Interval; 3] {
    [p.x, p.y, p.z].map(Interval::from_certified)
}

impl Quadric {
    /// The quadric of `surface`, `None` for any surface but a cone, a
    /// cylinder or a sphere.
    fn of<T: CertifiedBounds>(surface: &Surface<T>) -> Option<Self> {
        let (zero, one, two) = (
            Interval::point(0.0),
            Interval::point(1.0),
            Interval::point(2.0),
        );
        match *surface {
            Surface::Cone {
                frame, half_angle, ..
            } => {
                let (sin, cos) = cone_angle(half_angle.get());
                let a = constv(frame.axis());
                let c = cos.sqr();
                Some(Self {
                    o: at(frame.origin()),
                    a,
                    c,
                    s: c * (two - norm_sq(&a)) + sin.sqr(),
                    k: zero,
                })
            }
            Surface::Cylinder { frame, radius, .. } => {
                let a = constv(frame.axis());
                let r = Interval::from_certified(radius.get());
                Some(Self {
                    o: at(frame.origin()),
                    a,
                    c: one,
                    s: two - norm_sq(&a),
                    k: zero - r.sqr(),
                })
            }
            Surface::Sphere { frame, radius, .. } => {
                let r = Interval::from_certified(radius.get());
                Some(Self {
                    o: at(frame.origin()),
                    a: [zero; 3],
                    c: one,
                    s: zero,
                    k: zero - r.sqr(),
                })
            }
            _ => None,
        }
    }

    /// `q = p − o`.
    fn offset(&self, p: &[Interval; 3]) -> [Interval; 3] {
        core::array::from_fn(|i| p[i] - self.o[i])
    }

    /// `M·v`.
    fn apply(&self, v: &[Interval; 3]) -> [Interval; 3] {
        let h = dot(&self.a, v);
        core::array::from_fn(|i| self.c * v[i] - self.s * self.a[i] * h)
    }

    /// Half the gradient, `M·q`.
    fn half_gradient(&self, p: &[Interval; 3]) -> [Interval; 3] {
        self.apply(&self.offset(p))
    }

    /// `F(p)`.
    fn value(&self, p: &[Interval; 3]) -> Interval {
        let q = self.offset(p);
        self.c * norm_sq(&q) - self.s * dot(&self.a, &q).sqr() + self.k
    }

    /// `M`'s entry `(i, j)`.
    fn entry(&self, i: usize, j: usize) -> Interval {
        let diagonal = if i == j { self.c } else { Interval::point(0.0) };
        diagonal - self.s * self.a[i] * self.a[j]
    }
}

/// **The tangency system** (module docs): `G` critical on `F = 0`.
struct System {
    f: Quadric,
    g: Quadric,
}

impl System {
    fn split(z: &[Interval; 4]) -> ([Interval; 3], Interval) {
        ([z[0], z[1], z[2]], z[3])
    }

    /// `Φ(z)`.
    fn residual(&self, z: &[Interval; 4]) -> [Interval; 4] {
        let (p, lambda) = Self::split(z);
        let (bf, bg) = (self.f.half_gradient(&p), self.g.half_gradient(&p));
        [
            bg[0] - lambda * bf[0],
            bg[1] - lambda * bf[1],
            bg[2] - lambda * bf[2],
            self.f.value(&p),
        ]
    }

    /// `Φ`'s Jacobian over `z`.
    fn jacobian(&self, z: &[Interval; 4]) -> [[Interval; 4]; 4] {
        let (p, lambda) = Self::split(z);
        let b = self.f.half_gradient(&p);
        let two = Interval::point(2.0);
        core::array::from_fn(|i| {
            core::array::from_fn(|j| match (i, j) {
                (3, 3) => Interval::point(0.0),
                (3, j) => two * b[j],
                (i, 3) => Interval::point(0.0) - b[i],
                (i, j) => self.g.entry(i, j) - lambda * self.f.entry(i, j),
            })
        })
    }

    /// `bᵀ·adj(M_G − λM_F)·b` over `z`, `b = M_F·q_F`: the sign of `G`'s
    /// Hessian's determinant on `F = 0`'s tangent plane (module docs).
    fn tangent_determinant(&self, z: &[Interval; 4]) -> Interval {
        let (p, lambda) = Self::split(z);
        let b = self.f.half_gradient(&p);
        let h: [[Interval; 3]; 3] = core::array::from_fn(|i| {
            core::array::from_fn(|j| self.g.entry(i, j) - lambda * self.f.entry(i, j))
        });
        // The cofactor of entry `(i, j)`, its sign carried by the cyclic
        // order of the other rows and columns.
        let cofactor = |i: usize, j: usize| {
            let (i1, i2, j1, j2) = ((i + 1) % 3, (i + 2) % 3, (j + 1) % 3, (j + 2) % 3);
            h[i1][j1] * h[i2][j2] - h[i1][j2] * h[i2][j1]
        };
        let mut acc = Interval::point(0.0);
        for i in 0..3 {
            for j in 0..3 {
                acc = acc + b[i] * cofactor(i, j) * b[j];
            }
        }
        acc
    }
}

/// The inverse of a 4×4 matrix by Gauss–Jordan elimination with partial
/// pivoting, `None` where it is singular or not finite. A selection: the
/// operator's `Y` need only be some matrix, its soundness coming from
/// the enclosures it multiplies.
fn inverse4(mut m: [[f64; 4]; 4]) -> Option<[[f64; 4]; 4]> {
    let mut inv: [[f64; 4]; 4] =
        core::array::from_fn(|i| core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }));
    for col in 0..4 {
        let pivot = (col..4).max_by(|&a, &b| m[a][col].abs().total_cmp(&m[b][col].abs()))?;
        let p = m[pivot][col];
        if !p.is_finite() || p == 0.0 {
            return None;
        }
        m.swap(col, pivot);
        inv.swap(col, pivot);
        for j in 0..4 {
            m[col][j] /= p;
            inv[col][j] /= p;
        }
        for row in 0..4 {
            if row == col {
                continue;
            }
            let factor = m[row][col];
            for j in 0..4 {
                m[row][j] -= factor * m[col][j];
                inv[row][j] -= factor * inv[col][j];
            }
        }
    }
    inv.iter().flatten().all(|x| x.is_finite()).then_some(inv)
}

/// **What the Krawczyk operator reads over a box `z`.**
enum Step {
    /// `K ∩ z` is empty: `Φ` has no zero in `z`.
    Empty,
    /// `K ∩ z`, and whether `K` lies strictly inside `z`.
    Meet([Interval; 4], bool),
}

/// **The Krawczyk box of `z`** ([`Step`]); `None` where a reading does not
/// certify or the Jacobian's midpoint is singular.
fn krawczyk(sys: &System, z: [Interval; 4]) -> Option<Step> {
    let m = z.map(mid);
    let mp = m.map(Interval::point);
    let r = sys.residual(&mp);
    let j = sys.jacobian(&z);
    let certified = |i: &Interval| i.is_certified();
    if !(r.iter().all(certified) && j.iter().flatten().all(certified)) {
        return None;
    }
    let y = inverse4(j.map(|row| row.map(mid)))?;
    let mut k = [Interval::point(0.0); 4];
    for (i, ki) in k.iter_mut().enumerate() {
        let mut acc = mp[i];
        for c in 0..4 {
            acc = acc - Interval::point(y[i][c]) * r[c];
            let mut e = Interval::point(if i == c { 1.0 } else { 0.0 });
            for (l, row) in j.iter().enumerate() {
                e = e - Interval::point(y[i][l]) * row[c];
            }
            acc = acc + e * (z[c] - mp[c]);
        }
        *ki = acc;
    }
    if !k.iter().all(certified) {
        return None;
    }
    let dims = if super::mutant(12) { 3 } else { 4 };
    let inside = (0..dims).all(|i| z[i].lo() < k[i].lo() && k[i].hi() < z[i].hi());
    let meet = |i: usize| (z[i].lo().max(k[i].lo()), z[i].hi().min(k[i].hi()));
    if (0..4).any(|i| meet(i).0 > meet(i).1) {
        return Some(Step::Empty);
    }
    let next = [
        range(meet(0))?,
        range(meet(1))?,
        range(meet(2))?,
        range(meet(3))?,
    ];
    Some(Step::Meet(next, inside))
}

/// **What the operator proves of `Φ`'s zeros in a box.**
enum Isolated {
    /// None: `K ∩ X` empty.
    NoZero,
    /// No zero proved alone.
    Unproved,
    /// The box's one zero, in the box the operator contracted to.
    Alone([Interval; 4]),
}

/// **The one zero of `Φ` in `z`** (as [`super::node::isolate`] reads
/// `∇φ`'s): `K` is cut to `K ∩ z` and read again, at most
/// [`KRAWCZYK_ROUNDS`] times, each cut keeping every zero of `z`, so a
/// zero proved alone in a cut box is `z`'s only one.
fn isolate(sys: &System, mut z: [Interval; 4]) -> Isolated {
    let mut proved = super::mutant(3);
    for _ in 0..KRAWCZYK_ROUNDS {
        let (next, inside) = match krawczyk(sys, z) {
            None => break,
            Some(Step::Empty) => return Isolated::NoZero,
            Some(Step::Meet(next, inside)) => (next, inside),
        };
        let width = |b: &[Interval; 4]| b.map(|i| i.hi() - i.lo());
        let narrower = width(&next).iter().zip(width(&z)).any(|(n, w)| *n < w);
        proved |= inside;
        z = next;
        if !narrower {
            break;
        }
    }
    if proved {
        Isolated::Alone(z)
    } else {
        Isolated::Unproved
    }
}

/// The multiplier's range over the box `p`, where `F`'s gradient stands
/// off zero over it: every critical point of `G` on `F = 0` in `p` takes
/// it.
fn multiplier(f: &Quadric, g: &Quadric, p: &[Interval; 3]) -> Option<Interval> {
    let (bf, bg) = (f.half_gradient(p), g.half_gradient(p));
    let n = norm_sq(&bf);
    if !(n.is_certified() && n.lo() > 0.0) {
        return None;
    }
    let lambda = dot(&bg, &bf) / n;
    lambda.is_certified().then_some(lambda)
}

/// **What a cube reads of the pair's tangencies** ([`tangency_in`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Reading {
    /// The operator proves the cube holds no tangency.
    NoTangency,
    /// Nothing proved: the operator did not isolate one zero, the cube
    /// holds a point where neither surface's gradient is kept off zero (a
    /// cone's apex), or a surface is no quadric.
    Unproved,
    /// The cube's one critical point, its partner value decided past the
    /// band: no point of the section.
    OffPartner,
    /// The cube's one critical point, its partner value or its kind not
    /// decided.
    Undecided,
    /// The cube's one tangency, a touch.
    Touch,
    /// The cube's one tangency, a crossing of the section's arcs, a node:
    /// the box that holds it.
    Node(Box3),
}

/// **The pair's tangencies in `cube`, read** (module docs): the one zero
/// of the tangency system the Krawczyk operator proves alone there, its
/// partner value in metres decided zero ([`ON_PARTNER`]) and its kind by
/// the sign of the tangent determinant, over the box the operator
/// contracted to. `s1` and `s2` are each a cone, a cylinder or a sphere.
pub(crate) fn tangency_in<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    cube: Box3,
    band: Band,
) -> Reading {
    let (Some(q1), Some(q2)) = (Quadric::of(s1), Quadric::of(s2)) else {
        return Reading::Unproved;
    };
    let p = [cube.x, cube.y, cube.z];
    let (sys, partner, lambda) = if let Some(l) = multiplier(&q1, &q2, &p) {
        (System { f: q1, g: q2 }, s2, l)
    } else if let Some(l) = multiplier(&q2, &q1, &p) {
        (System { f: q2, g: q1 }, s1, l)
    } else {
        return Reading::Unproved;
    };
    let z = match isolate(&sys, [p[0], p[1], p[2], lambda]) {
        Isolated::NoZero => return Reading::NoTangency,
        Isolated::Unproved => return Reading::Unproved,
        Isolated::Alone(z) => z,
    };
    let held = Box3 {
        x: z[0],
        y: z[1],
        z: z[2],
    };
    let value = implicit_enclosure(partner, held);
    if !value.is_certified() {
        return Reading::Undecided;
    }
    match crate::dihedral::decide_magnitude(
        ON_PARTNER,
        Margin::of(value.lo().abs().max(value.hi().abs())),
        band,
    ) {
        Ok(Magnitude::Zero) => {}
        Ok(Magnitude::Positive) if super::mutant(2) => {}
        Ok(Magnitude::Positive) => return Reading::OffPartner,
        Err(_) if super::mutant(14) => {}
        Err(_) => return Reading::Undecided,
    }
    let det = sys.tangent_determinant(&z);
    let det = if super::mutant(1) {
        Interval::point(0.0) - det
    } else {
        det
    };
    if !det.is_certified() {
        Reading::Undecided
    } else if det.hi() < 0.0 {
        Reading::Node(held)
    } else if det.lo() > 0.0 {
        Reading::Touch
    } else {
        Reading::Undecided
    }
}

/// Whether `surface` is a quadric the tangency system reads: a cone, a
/// cylinder or a sphere.
pub(crate) fn is_quadric<T: CertifiedBounds>(surface: &Surface<T>) -> bool {
    Quadric::of(surface).is_some()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};

    use geom::Surface;
    use geom_core::{Band, Bounds as _, Point3, Vec3};

    use super::{Box3, Isolated, Quadric, Reading, System, isolate, multiplier, tangency_in};

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// The 45° cone about `z` at the origin.
    fn cone() -> Surface<f64> {
        Surface::Cone {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(FRAC_PI_4),
        }
    }

    fn rod(origin: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
        let side = axis.orthonormal_basis().0;
        Surface::Cylinder {
            frame: geom::Frame::new(origin, axis, side),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        }
    }

    fn cube(c: Point3<f64>, half: f64) -> Box3 {
        Box3::between(c, c).pad(half)
    }

    /// **A crossing reads as the cube's one tangency, a node, in either
    /// order** ([`tangency_in`]): the rod along `x` about `(0, 0, 1)` of
    /// radius `1/√2` grazes the 45° cone at `(0, ±½, ½)`, where the section's
    /// arcs cross. A cube about either point, small or as wide as a tenth
    /// of the rod, reads a node there, whichever surface is the
    /// constraint; the rod moved `1e-4` off the graze reads its critical
    /// point off the partner; and a cube on the section clear of the
    /// crossings reads no tangency. Red under the determinant's sign read
    /// the other way (a touch), or under the partner's value unread (the
    /// moved rod's node).
    #[test]
    fn a_crossing_is_the_cubes_one_tangency_a_node() {
        let k = cone();
        let graze = rod(Point3::new(0.0, 0.0, 1.0), Vec3::unit_x(), FRAC_1_SQRT_2);
        for y in [0.5, -0.5] {
            let at = Point3::new(0.0, y, 0.5);
            for half in [1e-6, 1e-3, 0.07] {
                for (a, b) in [(&k, &graze), (&graze, &k)] {
                    let read = tangency_in(a, b, cube(at, half), band());
                    let Reading::Node(held) = read else {
                        panic!("about {at:?}, {half:e} across half: {read:?}");
                    };
                    assert!(held.contained_in(cube(at, 1e-12)), "{held:?}");
                }
            }
        }
        let moved = rod(
            Point3::new(0.0, 0.0, 1.0),
            Vec3::unit_x(),
            FRAC_1_SQRT_2 + 1e-4,
        );
        let read = tangency_in(&k, &moved, cube(Point3::new(0.0, 0.5, 0.5), 1e-3), band());
        assert!(matches!(read, Reading::OffPartner), "{read:?}");
        // A point of the section: on the rod at `x = 0.3` and on the cone.
        let (x, s) = (0.3_f64, FRAC_1_SQRT_2);
        // `y² + (z − 1)² = ½` and `x² + y² = z²`: `z = ½ ± x/√2`.
        let z = 0.5 + x * s;
        let y = (z * z - x * x).sqrt();
        assert!(((y * y + (z - 1.0).powi(2)).sqrt() - s).abs() < 1e-12);
        let read = tangency_in(&k, &graze, cube(Point3::new(x, y, z), 1e-3), band());
        assert!(matches!(read, Reading::NoTangency), "{read:?}");
    }

    /// **A touch reads as a touch, a box holding two tangencies proves
    /// none alone, and a cube about the apex reads nothing**: the rod
    /// along `x` touching the cone from outside at `(0, 1, 1)`, its axis
    /// `0.3` out along the cone's normal there, is a touch; a box holding
    /// both of the graze's crossings is not proved to hold one; and a
    /// cube about the cone's apex, where the cone has no tangent plane,
    /// claims no tangency of the rod's, which passes clear of it. Red under a zero claimed
    /// alone where `K` never fitted inside its box (the two crossings'
    /// box), or under the kinds read the other way.
    #[test]
    fn a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node() {
        let k = cone();
        let at = Point3::new(0.0, 1.0, 1.0);
        let normal = Vec3::new(0.0, 1.0, -1.0).normalize();
        let touching = rod(at + normal * 0.3, Vec3::unit_x(), 0.3);
        let read = tangency_in(&k, &touching, cube(at, 1e-3), band());
        assert!(matches!(read, Reading::Touch), "{read:?}");
        let graze = rod(Point3::new(0.0, 0.0, 1.0), Vec3::unit_x(), FRAC_1_SQRT_2);
        // Both crossings, and neither the apex nor the rod's axis, where
        // a gradient vanishes.
        let both = Box3::between(Point3::new(-0.05, -0.6, 0.4), Point3::new(0.05, 0.6, 0.6));
        for (a, b) in [(&k, &graze), (&graze, &k)] {
            let read = tangency_in(a, b, both, band());
            assert!(
                !matches!(read, Reading::Node(_) | Reading::Touch),
                "{read:?}"
            );
        }
        // The operator itself proves no zero alone there: the partner's
        // value, undecided over so wide a box, would hide one claimed.
        let (f, g) = (Quadric::of(&k).unwrap(), Quadric::of(&graze).unwrap());
        let p = [both.x, both.y, both.z];
        let lambda = multiplier(&f, &g, &p).unwrap();
        let sys = System { f, g };
        assert!(
            !matches!(
                isolate(&sys, [p[0], p[1], p[2], lambda]),
                Isolated::Alone(_)
            ),
            "two crossings' cube is proved to hold one zero"
        );
        let read = tangency_in(&k, &graze, cube(Point3::origin(), 1e-3), band());
        assert!(
            !matches!(read, Reading::Node(_) | Reading::Touch),
            "{read:?}"
        );
    }

    #[test]
    fn review_m01_u1() {
        crate::ssi::REVIEW_MUTANT.store(1, core::sync::atomic::Ordering::Relaxed);
        a_crossing_is_the_cubes_one_tangency_a_node();
    }
    #[test]
    fn review_m01_u2() {
        crate::ssi::REVIEW_MUTANT.store(1, core::sync::atomic::Ordering::Relaxed);
        a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node();
    }
    #[test]
    fn review_m02_u1() {
        crate::ssi::REVIEW_MUTANT.store(2, core::sync::atomic::Ordering::Relaxed);
        a_crossing_is_the_cubes_one_tangency_a_node();
    }
    #[test]
    fn review_m02_u2() {
        crate::ssi::REVIEW_MUTANT.store(2, core::sync::atomic::Ordering::Relaxed);
        a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node();
    }
    #[test]
    fn review_m03_u1() {
        crate::ssi::REVIEW_MUTANT.store(3, core::sync::atomic::Ordering::Relaxed);
        a_crossing_is_the_cubes_one_tangency_a_node();
    }
    #[test]
    fn review_m03_u2() {
        crate::ssi::REVIEW_MUTANT.store(3, core::sync::atomic::Ordering::Relaxed);
        a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node();
    }
    #[test]
    fn review_m04_u1() {
        crate::ssi::REVIEW_MUTANT.store(4, core::sync::atomic::Ordering::Relaxed);
        a_crossing_is_the_cubes_one_tangency_a_node();
    }
    #[test]
    fn review_m04_u2() {
        crate::ssi::REVIEW_MUTANT.store(4, core::sync::atomic::Ordering::Relaxed);
        a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node();
    }
    #[test]
    fn review_m05_u1() {
        crate::ssi::REVIEW_MUTANT.store(5, core::sync::atomic::Ordering::Relaxed);
        a_crossing_is_the_cubes_one_tangency_a_node();
    }
    #[test]
    fn review_m05_u2() {
        crate::ssi::REVIEW_MUTANT.store(5, core::sync::atomic::Ordering::Relaxed);
        a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node();
    }
    #[test]
    fn review_m06_u1() {
        crate::ssi::REVIEW_MUTANT.store(6, core::sync::atomic::Ordering::Relaxed);
        a_crossing_is_the_cubes_one_tangency_a_node();
    }
    #[test]
    fn review_m06_u2() {
        crate::ssi::REVIEW_MUTANT.store(6, core::sync::atomic::Ordering::Relaxed);
        a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node();
    }
    #[test]
    fn review_m11_u1() {
        crate::ssi::REVIEW_MUTANT.store(11, core::sync::atomic::Ordering::Relaxed);
        a_crossing_is_the_cubes_one_tangency_a_node();
    }
    #[test]
    fn review_m11_u2() {
        crate::ssi::REVIEW_MUTANT.store(11, core::sync::atomic::Ordering::Relaxed);
        a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node();
    }
    #[test]
    fn review_m12_u1() {
        crate::ssi::REVIEW_MUTANT.store(12, core::sync::atomic::Ordering::Relaxed);
        a_crossing_is_the_cubes_one_tangency_a_node();
    }
    #[test]
    fn review_m12_u2() {
        crate::ssi::REVIEW_MUTANT.store(12, core::sync::atomic::Ordering::Relaxed);
        a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node();
    }
    #[test]
    fn review_m14_u1() {
        crate::ssi::REVIEW_MUTANT.store(14, core::sync::atomic::Ordering::Relaxed);
        a_crossing_is_the_cubes_one_tangency_a_node();
    }
    #[test]
    fn review_m14_u2() {
        crate::ssi::REVIEW_MUTANT.store(14, core::sync::atomic::Ordering::Relaxed);
        a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node();
    }
    #[test]
    fn review_m15_u1() {
        crate::ssi::REVIEW_MUTANT.store(15, core::sync::atomic::Ordering::Relaxed);
        a_crossing_is_the_cubes_one_tangency_a_node();
    }
    #[test]
    fn review_m15_u2() {
        crate::ssi::REVIEW_MUTANT.store(15, core::sync::atomic::Ordering::Relaxed);
        a_touch_reads_a_touch_and_two_tangencies_or_the_apex_no_node();
    }

    fn review_lcg(state: &mut u64) -> f64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((*state >> 11) as f64) / ((1u64 << 53) as f64)
    }

    fn review_kind(r: &Reading) -> usize {
        match r {
            Reading::NoTangency => 0,
            Reading::Unproved => 1,
            Reading::OffPartner => 2,
            Reading::Undecided => 3,
            Reading::Touch => 4,
            Reading::Node(_) => 5,
        }
    }

    /// Review probe: random generic cone x rod tangencies, crossing (rod
    /// inside) and touch (rod outside), read at four cube widths in both
    /// orders. Always red: the panic carries the tallies.
    #[test]
    fn review_measure_random_poses() {
        let mut s = 0x9559_u64;
        let halves = [4e-8, 1e-5, 1.6e-3, 0.05];
        // [crossing/touch][half][reading]
        let mut tally = [[[0usize; 6]; 4]; 2];
        let mut wrong: Vec<String> = Vec::new();
        for i in 0..400 {
            let mut u = |lo: f64, hi: f64| lo + (hi - lo) * review_lcg(&mut s);
            let e3 = Vec3::new(u(-1.0, 1.0), u(-1.0, 1.0), u(-1.0, 1.0) + 1e-3).normalize();
            let (e1, e2) = e3.orthonormal_basis();
            let turn = |v: Vec3<f64>| e1 * v.x + e2 * v.y + e3 * v.z;
            let apex = Point3::new(u(-1.0, 1.0), u(-1.0, 1.0), u(-1.0, 1.0));
            let alpha = u(0.15, 1.2);
            let rho = u(0.2, 1.5);
            let theta = u(-1.3, 1.3);
            let r = u(0.05, 1.5);
            let phi = u(0.0, 6.28);
            let off = [u(-0.3, 0.3), u(-0.3, 0.3), u(-0.3, 0.3)];
            let radial = Vec3::new(phi.cos(), phi.sin(), 0.0);
            let tang = Vec3::new(-phi.sin(), phi.cos(), 0.0);
            let at_local = radial * rho + Vec3::unit_z() * (rho / alpha.tan());
            let n = radial * (-alpha.cos()) + Vec3::unit_z() * alpha.sin();
            let g = radial * alpha.sin() + Vec3::unit_z() * alpha.cos();
            let axis = tang * theta.cos() + g * theta.sin();
            let k = Surface::Cone {
                frame: geom::Frame::new(apex, e3, e1),
                half_angle: geom::HalfAngle::fixture(alpha),
            };
            let at = apex + turn(at_local);
            for (kind, sign) in [(0usize, 1.0), (1usize, -1.0)] {
                let partner = rod(apex + turn(at_local + n * (r * sign)), turn(axis), r);
                for (h, half) in halves.into_iter().enumerate() {
                    let centre = at + Vec3::new(off[0], off[1], off[2]) * half;
                    for (order, (a, b)) in [(&k, &partner), (&partner, &k)].into_iter().enumerate()
                    {
                        let read = tangency_in(a, b, cube(centre, half), band());
                        let j = review_kind(&read);
                        tally[kind][h][j] += 1;
                        let bad = match (kind, &read) {
                            (0, Reading::Node(held)) => !held.contained_in(cube(at, 1e-8)),
                            (0, Reading::NoTangency | Reading::OffPartner | Reading::Touch) => true,
                            (1, Reading::NoTangency | Reading::OffPartner | Reading::Node(_)) => {
                                true
                            }
                            _ => false,
                        };
                        if bad && wrong.len() < 16 {
                            // What the operator held, and the partner's value over it.
                            let (qa, qb) = (Quadric::of(a).unwrap(), Quadric::of(b).unwrap());
                            let c = cube(centre, half);
                            let p = [c.x, c.y, c.z];
                            let (sys, partner_s, lambda) = match multiplier(&qa, &qb, &p) {
                                Some(l) => (System { f: qa, g: qb }, b, l),
                                None => (
                                    System { f: qb, g: qa },
                                    a,
                                    multiplier(&qb, &qa, &p).unwrap(),
                                ),
                            };
                            if let Isolated::Alone(z) = isolate(&sys, [p[0], p[1], p[2], lambda]) {
                                let held = Box3 {
                                    x: z[0],
                                    y: z[1],
                                    z: z[2],
                                };
                                let v = super::implicit_enclosure(partner_s, held);
                                wrong.push(format!(
                                    "  held widths {:e} {:e} {:e} lambda {:e}; partner value [{:e}, {:e}]",
                                    z[0].hi() - z[0].lo(),
                                    z[1].hi() - z[1].lo(),
                                    z[2].hi() - z[2].lo(),
                                    z[3].hi() - z[3].lo(),
                                    v.lo(),
                                    v.hi()
                                ));
                            }
                            wrong.push(format!(
                                "pose {i} kind {kind} half {half:e} order {order}: {read:?} \
                                 (alpha {alpha:.3} rho {rho:.3} theta {theta:.3} r {r:.3})"
                            ));
                        }
                    }
                }
            }
        }
        panic!(
            "MEASURE readings [NoTangency, Unproved, OffPartner, Undecided, Touch, Node] per half \
             {halves:?}: crossing {:?}; touch {:?}; wrong: {wrong:#?}",
            tally[0], tally[1]
        );
    }
}
