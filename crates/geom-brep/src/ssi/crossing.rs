//! **A tangency of two analytic surfaces read by the Krawczyk operator**
//! (C5's crossing tangency, C2's node end): where the section crosses
//! itself off a cone's apex, the node is a zero of the pair's tangency
//! system, and its box is claimed by the zero that the operator proves
//! alone in it. The cone pairs' crossing is listed at a closed form
//! (`RuledCone::crossing`), which does not say that no other tangency is
//! near: the zero alone in its box says so, and is a certified point for
//! the arcs to end at.
//!
//! Each surface is the zero set of one polynomial `F`, read off its stored
//! data as every enclosure here reads it ([`super::enclose`]), with its
//! half gradient `b = ½∇F` and its half Hessian `M = ½∇²F`. Of
//! `q = p − o` and `h = â·q`:
//!
//! - a **quadric** `F = c|q|² − s·(h + e)² + k`, `b = cq − s(h + e)·â`,
//!   `M = cI − sââᵀ`: a cone `cos²α·|q|² − (h + r sin α cos α)² − (r cos²α)²`
//!   about its held point, `r` its radius there and `â` its axis taken as
//!   the unit it is ([`HeldCone`]), which is `cos²α·|w|² − (h sin α + r cos α)²`
//!   of the radial vector `w = q − âh`; a cylinder
//!   `|q|² − (2 − |â|²)h² − r²` about its axis point; a sphere
//!   `|q|² − r²` about its centre;
//! - a **torus** `F = A² − 4R²·w` about its centre, `A = |q|² + R² − r²`
//!   and `w = |q|² − s·h²` the squared distance from its axis,
//!   `s = 2 − |â|²`: `b = 2A·q − 4R²(q − s·h·â)` and
//!   `M = 2A·I + 4qqᵀ − 4R²(I − s·ââᵀ)`, which varies over a box. On a
//!   ring `A > 0`, so `F = 0` holds exactly on the torus, and `b` does not
//!   vanish there.
//!
//! The pair is tangent at a point of both surfaces where their gradients
//! are parallel, so every tangency in a box is a critical point of one
//! form `G` on the other's zero set `F = 0`: a zero of
//!
//! `Φ(p, λ) = (b_G − λ·b_F, F(p))`,
//!
//! whose Jacobian is `[[M_G − λM_F, −b_F], [2b_Fᵀ, 0]]`. With `m` the
//! box's middle, `J(X)` an enclosure of the Jacobian at every point of the
//! box `X` and `Y` the inverse of its midpoint,
//! `K = m − Y·Φ(m) + (I − Y·J(X))·(X − m)` holds every zero of `Φ` in
//! `X`, and where `K` lies strictly inside `X` it holds one (as
//! [`super::node`]'s operator does for `∇φ` on a chart). `λ` ranges over
//! the ratio `b_G·b_F/|b_F|²` over the cube, which every
//! critical point in the cube takes, so the zero alone in `X` is the
//! cube's one critical point of `G` on `F = 0`, and so its one tangency.
//! `F` is the surface whose gradient the cube keeps off zero, the first
//! operand where both are. A cube holding a cone's apex reads no node of
//! it: the cone is then `G`, its apex a zero of `Φ` with `λ = 0` where
//! the partner holds it, and the cone's value there, read in metres, is
//! refused (`super::enclose::apex_alone` reads that node).
//!
//! At the zero, `G` on `F = 0` has the Hessian `M_G − λM_F` on the tangent
//! plane `b_F⊥`, whose determinant has the sign of
//! `b_Fᵀ·adj(M_G − λM_F)·b_F` (the Jacobian's determinant is
//! twice it): negative, the section's two arcs cross there, a node;
//! positive, the surfaces touch at an isolated point.

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::interval::{certified_hi, certified_lo, dot, norm_sq};
use geom_core::k_stats::Magnitude;
use geom_core::{Band, Bounds, CertifiedBounds, Interval, Margin, Point3};

use super::enclose::{Box3, HeldCone, constv, implicit_enclosure};
use super::node::{KRAWCZYK_ROUNDS, range};
use crate::krawczyk::{inverse, midpoint, midpoints};

geom_core::decisions! {
    /// Whether a tangency's partner value is zero, read by its bounds.
    pub enum PartnerZeroRead {
        /// Its greatest magnitude is within the band.
        On,
        /// Its least magnitude is past the band.
        Off,
    }
}

/// **A surface's polynomial** (module docs): its value, half gradient and
/// half Hessian, each enclosed over a box.
#[derive(Clone, Copy, Debug)]
struct Form {
    o: [Interval; 3],
    a: [Interval; 3],
    /// The axial square's coefficient: `2 − |â|²`, and one on a cone.
    s: Interval,
    /// `e`, what the height is read from below `o`: zero but on a cone
    /// held at a circle.
    e: Interval,
    kind: Kind,
}

/// The polynomial's own terms (module docs).
#[derive(Clone, Copy, Debug)]
enum Kind {
    /// `c|q|² − s·(h + e)² + k`.
    Quadric { c: Interval, k: Interval },
    /// `(|q|² + apart)² − four_big_sq·(|q|² − s·h²)`: `apart = R² − r²`
    /// and `four_big_sq = 4R²`.
    Torus {
        apart: Interval,
        four_big_sq: Interval,
    },
}

/// A symmetric 3×3 matrix, enclosed.
type Matrix = [[Interval; 3]; 3];

fn at<T: CertifiedBounds>(p: Point3<T>) -> [Interval; 3] {
    [p.x, p.y, p.z].map(Interval::from_certified)
}

impl Form {
    /// The polynomial of `surface`, `None` for any surface but a cone, a
    /// cylinder, a sphere or a ring torus.
    fn of<T: CertifiedBounds>(surface: &Surface<T>) -> Option<Self> {
        let (zero, one, two) = (
            Interval::point(0.0),
            Interval::point(1.0),
            Interval::point(2.0),
        );
        match *surface {
            Surface::Cone(cone) => {
                let HeldCone {
                    at, axis, shape, ..
                } = HeldCone::of(&cone);
                let c = shape.cos.sqr();
                Some(Self {
                    o: at,
                    a: axis,
                    s: one,
                    e: shape.radius * shape.sin * shape.cos,
                    kind: Kind::Quadric {
                        c,
                        k: zero - (shape.radius * c).sqr(),
                    },
                })
            }
            Surface::Cylinder { frame, radius, .. } => {
                let a = constv(frame.axis());
                let r = Interval::from_certified(radius.get());
                Some(Self {
                    o: at(frame.origin()),
                    a,
                    s: two - norm_sq(&a),
                    e: zero,
                    kind: Kind::Quadric {
                        c: one,
                        k: zero - r.sqr(),
                    },
                })
            }
            Surface::Sphere { frame, radius, .. } => {
                let r = Interval::from_certified(radius.get());
                Some(Self {
                    o: at(frame.origin()),
                    a: [zero; 3],
                    s: zero,
                    e: zero,
                    kind: Kind::Quadric {
                        c: one,
                        k: zero - r.sqr(),
                    },
                })
            }
            Surface::Torus { frame, ring, .. } => {
                let a = constv(frame.axis());
                let big_sq = Interval::from_certified(ring.major_radius()).sqr();
                let small_sq = Interval::from_certified(ring.minor_radius()).sqr();
                Some(Self {
                    o: at(frame.origin()),
                    a,
                    s: two - norm_sq(&a),
                    e: zero,
                    kind: Kind::Torus {
                        apart: big_sq - small_sq,
                        four_big_sq: Interval::point(4.0) * big_sq,
                    },
                })
            }
            _ => None,
        }
    }

    /// `q = p − o`.
    fn offset(&self, p: &[Interval; 3]) -> [Interval; 3] {
        core::array::from_fn(|i| p[i] - self.o[i])
    }

    /// `h + e`, the height of `q = p − o`.
    fn height(&self, q: &[Interval; 3]) -> Interval {
        dot(&self.a, q) + self.e
    }

    /// `½∇F` over `p`.
    fn half_gradient(&self, p: &[Interval; 3]) -> [Interval; 3] {
        let q = self.offset(p);
        let h = self.height(&q);
        match self.kind {
            Kind::Quadric { c, .. } => core::array::from_fn(|i| c * q[i] - self.s * self.a[i] * h),
            // `(2A − 4R²)·q + 4R²·s·h·â`: each term one scalar times one
            // vector.
            Kind::Torus { apart, four_big_sq } => {
                let radial = Interval::point(2.0) * (norm_sq(&q) + apart) - four_big_sq;
                let along = four_big_sq * self.s * h;
                core::array::from_fn(|i| radial * q[i] + along * self.a[i])
            }
        }
    }

    /// `F` over `p`.
    fn value(&self, p: &[Interval; 3]) -> Interval {
        let q = self.offset(p);
        let axial = self.s * self.height(&q).sqr();
        match self.kind {
            Kind::Quadric { c, k } => c * norm_sq(&q) - axial + k,
            Kind::Torus { apart, four_big_sq } => {
                (norm_sq(&q) + apart).sqr() - four_big_sq * (norm_sq(&q) - axial)
            }
        }
    }

    /// `½∇²F` over `p`.
    fn half_hessian(&self, p: &[Interval; 3]) -> Matrix {
        let zero = Interval::point(0.0);
        let (diagonal, axial, q) = match self.kind {
            Kind::Quadric { c, .. } => (c, zero - self.s, None),
            Kind::Torus { apart, four_big_sq } => {
                let q = self.offset(p);
                (
                    Interval::point(2.0) * (norm_sq(&q) + apart) - four_big_sq,
                    four_big_sq * self.s,
                    Some(q),
                )
            }
        };
        core::array::from_fn(|i| {
            core::array::from_fn(|j| {
                let on = if i == j { diagonal } else { zero };
                let along = on + axial * self.a[i] * self.a[j];
                match q {
                    None => along,
                    Some(q) => {
                        let square = if i == j { q[i].sqr() } else { q[i] * q[j] };
                        along + Interval::point(4.0) * square
                    }
                }
            })
        })
    }
}

/// **The tangency system** (module docs): `G` critical on `F = 0`.
struct System {
    f: Form,
    g: Form,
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

    /// `M_G − λM_F` over `z`.
    fn pencil(&self, z: &[Interval; 4]) -> Matrix {
        let (p, lambda) = Self::split(z);
        let (g, f) = (self.g.half_hessian(&p), self.f.half_hessian(&p));
        core::array::from_fn(|i| core::array::from_fn(|j| g[i][j] - lambda * f[i][j]))
    }

    /// `Φ`'s Jacobian, enclosed at every point of `z`.
    fn jacobian(&self, z: &[Interval; 4]) -> [[Interval; 4]; 4] {
        let (p, _) = Self::split(z);
        let h = self.pencil(z);
        let b = self.f.half_gradient(&p);
        let two = Interval::point(2.0);
        core::array::from_fn(|i| {
            core::array::from_fn(|j| match (i, j) {
                (3, 3) => Interval::point(0.0),
                (3, j) => two * b[j],
                (i, 3) => Interval::point(0.0) - b[i],
                (i, j) => h[i][j],
            })
        })
    }

    /// `bᵀ·adj(M_G − λM_F)·b` over `z`, `b = b_F`: the sign of `G`'s
    /// Hessian's determinant on `F = 0`'s tangent plane (module docs).
    fn tangent_determinant(&self, z: &[Interval; 4]) -> Interval {
        let (p, _) = Self::split(z);
        let b = self.f.half_gradient(&p);
        let h = self.pencil(z);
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

/// **What the Krawczyk operator reads over a box `z`.**
enum Step {
    /// `K ∩ z` is empty: `Φ` has no zero in `z`.
    Empty,
    /// `K ∩ z`, and whether `K` lies strictly inside `z`.
    Meet([Interval; 4], bool),
}

/// **The Krawczyk box of `z`** ([`Step`]); `None` where a reading does not
/// certify or the Jacobian's midpoint is singular. The operator of
/// [`crate::krawczyk`] in ℝ⁴: that module's image is of a square system
/// in ℝ³, and this one also reads an empty meet and whether `K` lies
/// strictly inside `z`, which [`isolate`] needs and its callers do not;
/// the midpoint and the inverse are its.
fn krawczyk(sys: &System, z: [Interval; 4]) -> Option<Step> {
    let mp = midpoint(&z).map(Interval::point);
    let r = sys.residual(&mp);
    let j = sys.jacobian(&z);
    let certified = |i: &Interval| i.is_certified();
    if !(r.iter().all(certified) && j.iter().flatten().all(certified)) {
        return None;
    }
    let y = inverse(midpoints(&j))?;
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
    let (mut inside, mut meet) = (true, [(0.0, 0.0); 4]);
    for (m, (z, k)) in meet.iter_mut().zip(z.iter().zip(&k)) {
        let (z, k) = (z.ends()?, k.ends()?);
        inside &= z.lo() < k.lo() && k.hi() < z.hi();
        *m = (z.lo().max(k.lo()), z.hi().min(k.hi()));
    }
    if meet.iter().any(|m| m.0 > m.1) {
        return Some(Step::Empty);
    }
    let next = [
        range(meet[0])?,
        range(meet[1])?,
        range(meet[2])?,
        range(meet[3])?,
    ];
    Some(Step::Meet(next, inside))
}

/// **What the operator proves of `Φ`'s zeros in a box.**
enum Isolated {
    /// None: `Φ` off zero over the box, or `K ∩ X` empty.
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
///
/// **A component of `Φ` off zero over the box is no zero in it**, whatever
/// the Jacobian does, so that is read first. Two surfaces that cross at an
/// angle over the whole box are read there, and the Jacobian of coaxial ones
/// is singular along their circle, so the operator says nothing of them.
fn isolate(sys: &System, mut z: [Interval; 4]) -> Isolated {
    let off = |i: &Interval| certified_lo(*i) > 0.0 || certified_hi(*i) < 0.0;
    let mut proved = false;
    for _ in 0..KRAWCZYK_ROUNDS {
        if sys.residual(&z).iter().any(off) {
            return Isolated::NoZero;
        }
        let (next, inside) = match krawczyk(sys, z) {
            None => break,
            Some(Step::Empty) => return Isolated::NoZero,
            Some(Step::Meet(next, inside)) => (next, inside),
        };
        let width = |b: &[Interval; 4]| b.map(|i| i.ends().map_or(f64::NAN, |i| i.hi() - i.lo()));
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
fn multiplier(f: &Form, g: &Form, p: &[Interval; 3]) -> Option<Interval> {
    let (bf, bg) = (f.half_gradient(p), g.half_gradient(p));
    let n = norm_sq(&bf);
    if !n.ends().is_some_and(|x| x.lo() > 0.0) {
        return None;
    }
    let lambda = dot(&bg, &bf) / n;
    lambda.is_certified().then_some(lambda)
}

/// **Why a cube reads no tangency of the pair a node or a touch**
/// ([`tangency_in`]), named in the march's refusal
/// ([`super::SsiError::NodeUnisolated`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossingRefusal {
    /// A surface is no cone, cylinder, sphere or torus.
    NoForm,
    /// Neither surface's gradient is kept off zero over the cube: it
    /// holds a point where both may vanish.
    NoGradient,
    /// The operator proved neither one zero alone nor none.
    NotIsolated,
    /// The operator proved the cube holds no tangency.
    NoTangency,
    /// The cube's one critical point, its partner value decided off zero
    /// by its sign: no point of the section.
    OffPartner,
    /// The cube's one critical point, its partner value neither decided
    /// zero nor decided off it.
    PartnerUndecided,
    /// The cube's one tangency, on the partner, its kind not decided.
    KindUndecided,
}

impl CrossingRefusal {
    /// The refusal in a sentence's words.
    pub(crate) const fn words(self) -> &'static str {
        match self {
            Self::NoForm => "a surface is no cone, cylinder, sphere or torus",
            Self::NoGradient => "neither surface's gradient stays off zero over it",
            Self::NotIsolated => "the Krawczyk operator isolated no zero there",
            Self::NoTangency => "it holds no tangency of the pair",
            Self::OffPartner => "its one critical point is decided off the partner",
            Self::PartnerUndecided => "its one critical point's partner value is not decided",
            Self::KindUndecided => "its one tangency is not decided a node or a touch",
        }
    }
}

/// **What a cube reads of the pair's tangencies** ([`tangency_in`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Reading {
    /// No tangency read a node or a touch, and why.
    Refused(CrossingRefusal),
    /// The cube's one tangency, a touch.
    Touch,
    /// The cube's one tangency, a crossing of the section's arcs, a node:
    /// the box that holds it.
    Node(Box3),
}

/// **The pair's tangencies in `cube`, read** (module docs): the one zero
/// of the tangency system the Krawczyk operator proves alone there, its
/// partner value in metres decided zero (`PartnerZeroRead::On`) on its greatest
/// magnitude over the box the operator contracted to, or decided off zero
/// (`PartnerZeroRead::Off`) on its least, and its kind by the sign of the tangent
/// determinant over that box. `s1` and `s2` are each a cone, a cylinder,
/// a sphere or a torus.
pub(crate) fn tangency_in<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    cube: Box3,
    band: Band,
) -> Reading {
    use CrossingRefusal as R;
    let (Some(q1), Some(q2)) = (Form::of(s1), Form::of(s2)) else {
        return Reading::Refused(R::NoForm);
    };
    let p = [cube.x, cube.y, cube.z];
    let (sys, partner, lambda) = if let Some(l) = multiplier(&q1, &q2, &p) {
        (System { f: q1, g: q2 }, s2, l)
    } else if let Some(l) = multiplier(&q2, &q1, &p) {
        (System { f: q2, g: q1 }, s1, l)
    } else {
        return Reading::Refused(R::NoGradient);
    };
    let z = match isolate(&sys, [p[0], p[1], p[2], lambda]) {
        Isolated::NoZero => return Reading::Refused(R::NoTangency),
        Isolated::Unproved => return Reading::Refused(R::NotIsolated),
        Isolated::Alone(z) => z,
    };
    let held = Box3 {
        x: z[0],
        y: z[1],
        z: z[2],
    };
    let value = implicit_enclosure(partner, held);
    let Some(value) = value.ends() else {
        return Reading::Refused(R::PartnerUndecided);
    };
    let (least, most) = (value.mig(), value.mag());
    let decide = |site, margin| crate::dihedral::decide_magnitude(site, Margin::of(margin), band);
    match decide(PartnerZeroRead::On, most) {
        Ok(Magnitude::Zero) => {}
        _ => {
            return Reading::Refused(match decide(PartnerZeroRead::Off, least) {
                Ok(Magnitude::Positive) => R::OffPartner,
                _ => R::PartnerUndecided,
            });
        }
    }
    let det = sys.tangent_determinant(&z);
    if certified_hi(det) < 0.0 {
        Reading::Node(held)
    } else if certified_lo(det) > 0.0 {
        Reading::Touch
    } else {
        Reading::Refused(R::KindUndecided)
    }
}

/// Whether the tangency system reads `surface`: a cone, a cylinder, a
/// sphere or a torus.
pub(crate) fn has_form<T: CertifiedBounds>(surface: &Surface<T>) -> bool {
    Form::of(surface).is_some()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};

    use geom::Surface;
    use geom_core::{Band, Point3, Vec3};

    use super::{
        Box3, CrossingRefusal, Form, Isolated, Reading, System, isolate, multiplier, tangency_in,
    };

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// The 45° cone about `z` at the origin.
    fn cone() -> Surface<f64> {
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(FRAC_PI_4),
        ))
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
    /// constraint and whether the cone is held at its apex or a circle; the rod moved `1e-4` off the graze reads its critical
    /// point off the partner; and a cube on the section clear of the
    /// crossings reads no tangency. Red under the determinant's sign read
    /// the other way (a touch), or under the partner's value unread (the
    /// moved rod's node).
    #[test]
    fn a_crossing_is_the_cubes_one_tangency_a_node() {
        let k = cone();
        let graze = rod(Point3::new(0.0, 0.0, 1.0), Vec3::unit_x(), FRAC_1_SQRT_2);
        let held = crate::curve_face::conic_oracle::held_up(&k, 2.3, geom_core::Tol::witness());
        for (y, k) in [(0.5, &k), (-0.5, &k), (0.5, &held), (-0.5, &held)] {
            let at = Point3::new(0.0, y, 0.5);
            for half in [1e-6, 1e-3, 0.07] {
                for (a, b) in [(k, &graze), (&graze, k)] {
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
        assert!(
            matches!(read, Reading::Refused(CrossingRefusal::OffPartner)),
            "{read:?}"
        );
        // A point of the section: on the rod at `x = 0.3` and on the cone.
        let (x, s) = (0.3_f64, FRAC_1_SQRT_2);
        // `y² + (z − 1)² = ½` and `x² + y² = z²`: `z = ½ ± x/√2`.
        let z = 0.5 + x * s;
        let y = (z * z - x * x).sqrt();
        assert!(((y * y + (z - 1.0).powi(2)).sqrt() - s).abs() < 1e-12);
        let read = tangency_in(&k, &graze, cube(Point3::new(x, y, z), 1e-3), band());
        assert!(
            matches!(read, Reading::Refused(CrossingRefusal::NoTangency)),
            "{read:?}"
        );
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
        let (f, g) = (Form::of(&k).unwrap(), Form::of(&graze).unwrap());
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

    /// The rod of radius `r` tangent to the 45° cone from inside at
    /// height `h` on its meridian at azimuth `φ`, its axis at `θ` from the
    /// tangent plane's horizontal toward the generator: a crossing for
    /// every `θ` short of a right angle.
    fn inside_rod(phi: f64, h: f64, theta: f64, r: f64) -> (Point3<f64>, Surface<f64>) {
        let at = Point3::new(h * phi.cos(), h * phi.sin(), h);
        let g = Vec3::new(phi.cos(), phi.sin(), 1.0).normalize();
        let n = Vec3::new(-phi.cos(), -phi.sin(), 1.0).normalize();
        let x = g.cross(n).normalize();
        (at, rod(at + n * r, x * theta.cos() + g * theta.sin(), r))
    }

    /// **A critical point whose partner value straddles zero is not read
    /// off the partner** ([`tangency_in`], `PartnerZeroRead::Off`):
    /// a crossing of the cone and a rod of radius `1.7` tangent to it
    /// from inside, read over a cube `0.05` across half about it, where
    /// the operator proves the zero alone in a box `1.5·10⁻³` wide and
    /// the partner's value there encloses `±10⁻³`. The crossing is on the
    /// partner, so no order reads it off it, and one reads its partner
    /// value undecided. Red under the partner read off zero on its
    /// greatest magnitude (`OffPartner` for a tangency on the partner).
    #[test]
    fn a_partner_value_straddling_zero_is_not_read_off_the_partner() {
        let k = cone();
        let (at, wide) = inside_rod(
            2.231_949_332_699_181,
            0.616_544_285_612_710_6,
            1.024_085_246_171_264_2,
            1.698_601_990_778_681_3,
        );
        let reads =
            [(&k, &wide), (&wide, &k)].map(|(a, b)| tangency_in(a, b, cube(at, 0.05), band()));
        assert!(
            reads
                .iter()
                .all(|r| !matches!(r, Reading::Refused(CrossingRefusal::OffPartner))),
            "{reads:?}"
        );
        assert!(
            reads
                .iter()
                .any(|r| matches!(r, Reading::Refused(CrossingRefusal::PartnerUndecided))),
            "FIXTURE: an order proves the zero alone in a box whose partner value is undecided: \
             {reads:?}"
        );
        assert!(
            matches!(
                tangency_in(&k, &wide, cube(at, 1e-3), band()),
                Reading::Node(_)
            ),
            "FIXTURE: the pose is a crossing"
        );
    }

    /// **The constraint falls to the other surface where the first's
    /// gradient is not kept off zero** ([`tangency_in`]): a rod of radius
    /// `0.01` tangent to the cone from inside at `(0, ½, ½)` along `x`,
    /// read over a cube `0.01` across half that holds the rod's axis,
    /// where its gradient vanishes, reads a node with the rod first, the
    /// cone then the constraint. Red under no fallback (no gradient).
    #[test]
    fn the_constraint_falls_to_the_surface_whose_gradient_stands_off_zero() {
        let k = cone();
        let (at, thin) = inside_rod(core::f64::consts::FRAC_PI_2, 0.5, 0.0, 0.01);
        let c = cube(at, 0.01);
        let (f, g) = (Form::of(&thin).unwrap(), Form::of(&k).unwrap());
        assert!(
            multiplier(&f, &g, &[c.x, c.y, c.z]).is_none(),
            "FIXTURE: the cube holds the rod's axis"
        );
        let read = tangency_in(&thin, &k, c, band());
        assert!(matches!(read, Reading::Node(_)), "{read:?}");
    }

    /// **The tangency system's form and the partner's enclosure are one
    /// surface's two spellings** (`Form::of`, `super::implicit_enclosure`):
    /// the constraint is read as its polynomial, the
    /// partner's value in metres off [`super::super::enclose`]'s own forms,
    /// and the two agree in sign wherever the enclosure decides one, on a
    /// cone, a cylinder, a sphere and a torus set obliquely, at points off each
    /// surface on both sides. Red where either spelling drifts: a sign
    /// read across the surface the other does not.
    #[test]
    fn the_form_and_the_enclosure_agree_in_sign() {
        let axis = Vec3::new(1.0, -2.0, 0.5).normalize();
        let origin = Point3::new(0.3, -0.2, 0.7);
        let surfaces = [
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(origin, axis, axis.orthonormal_basis().0),
                geom::ConeSlope::fixture_half_angle(0.4),
            )),
            rod(origin, axis, 0.6),
            Surface::Sphere {
                frame: geom::Frame::new(origin, axis, axis.orthonormal_basis().0),
                radius: geom::Radius::fixture(0.8, geom_core::Tol::witness()),
            },
            donut(origin, axis, 0.9, 0.35),
        ];
        let mut read = 0;
        for s in &surfaces {
            let q = Form::of(s).unwrap();
            for i in 0..64_u32 {
                let t = f64::from(i);
                let p = origin
                    + Vec3::new((1.3 * t).sin(), (0.7 * t + 1.0).cos(), (2.1 * t).sin())
                        * (0.2 + 1.5 * f64::from(i % 7) / 7.0);
                let b = Box3::between(p, p);
                let (form, metres) = (q.value(&[b.x, b.y, b.z]), super::implicit_enclosure(s, b));
                let sign = |v: geom_core::Interval| {
                    use geom_core::test_support::RawEnds as _;
                    if v.lo() > 0.0 {
                        Some(1)
                    } else if v.hi() < 0.0 {
                        Some(-1)
                    } else {
                        None
                    }
                };
                if let (Some(a), Some(b)) = (sign(form), sign(metres)) {
                    read += 1;
                    assert_eq!(a, b, "{s:?} at {p:?}: {form:?} against {metres:?}");
                }
            }
        }
        assert!(read >= 200, "FIXTURE: {read} points read a sign both ways");
    }

    fn donut(center: Point3<f64>, axis: Vec3<f64>, big: f64, small: f64) -> Surface<f64> {
        Surface::Torus {
            frame: geom::Frame::new(center, axis, axis.orthonormal_basis().0),
            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        }
    }

    /// **A cone's polynomial at a point holds the exact one of the cone
    /// along its unit axis, wherever the cone is held** ([`Form::value`]),
    /// beside each of [`super::super::enclose`]'s drawn walls. Red where
    /// the apex of a cone held at a circle is derived at `f64` and read as
    /// exact, and under a term of the radius dropped.
    #[test]
    fn a_cones_form_holds_the_exact_one_wherever_it_is_held() {
        use super::super::enclose::tests::{drawn_cones, exact_quadric};
        use geom_core::Interval;
        use geom_core::interval::certification::Certification as _;
        use geom_core::test_support::RawEnds as _;
        for (cone, p) in drawn_cones(2000) {
            let form = Form::of(&Surface::Cone(cone)).unwrap();
            let got = form.value(&[p.x, p.y, p.z].map(Interval::point));
            assert!(
                exact_quadric(&cone, p).within(got.lo(), got.hi()),
                "{got:?} misses the exact quadric of {cone:?} at {p:?} — {}",
                test_utils::fuzz::replay()
            );
        }
    }

    /// **The half gradient and the half Hessian are the value's own
    /// derivatives, and over a box they hold them at every point of it**
    /// ([`Form::half_gradient`], [`Form::half_hessian`]): each form set
    /// obliquely, read over a box a tenth across half and at points of the
    /// box, against central differences of the value and of the gradient.
    /// The differences are exact up to the forms' fourth order (`h²` times
    /// a bounded third or fourth derivative) and rounding. Red under any
    /// term dropped or of the wrong sign, and under the torus's Hessian
    /// read at one point for the whole box.
    #[test]
    fn a_forms_derivatives_over_a_box_hold_its_values_at_every_point() {
        use geom_core::Interval;
        use geom_core::interval::certification::Certification as _;
        use geom_core::test_support::RawEnds as _;
        let axis = Vec3::new(1.0, -2.0, 0.5).normalize();
        let origin = Point3::new(0.3, -0.2, 0.7);
        let frame = geom::Frame::new(origin, axis, axis.orthonormal_basis().0);
        let surfaces = [
            Surface::Cone(geom::Cone::at_apex(frame, geom::ConeSlope::fixture(0.4))),
            rod(origin, axis, 0.6),
            Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(0.8, geom_core::Tol::witness()),
            },
            donut(origin, axis, 0.9, 0.35),
        ];
        const HALF: f64 = 0.1;
        const STEP: f64 = 1e-3;
        const SLACK: f64 = 1e-4;
        let mid = |i: Interval| 0.5 * (i.lo() + i.hi());
        // A place of its own for each, and for the ring its inner equator and
        // its top circle too, where a term of its derivatives vanishes.
        let anywhere = origin + Vec3::new(0.7, 0.6, -0.4);
        let out = axis.orthonormal_basis().0;
        let mut places: Vec<(&Surface<f64>, Point3<f64>)> =
            surfaces.iter().map(|s| (s, anywhere)).collect();
        // The cone again, held at a circle.
        let held =
            crate::curve_face::conic_oracle::held_up(&surfaces[0], 1.7, geom_core::Tol::witness());
        places.push((&held, anywhere));
        places.push((&surfaces[3], origin + out * (0.9 - 0.35)));
        places.push((&surfaces[3], origin + out * 0.9 + axis * 0.35));
        for (s, center) in places {
            let form = Form::of(s).unwrap();
            let whole = cube(center, HALF);
            let whole = [whole.x, whole.y, whole.z];
            let (gradient, hessian) = (form.half_gradient(&whole), form.half_hessian(&whole));
            for corner in 0..27_i32 {
                let place = |k: i32| f64::from(corner / 3_i32.pow(k as u32) % 3 - 1) * 0.95 * HALF;
                let p = [
                    center.x + place(0),
                    center.y + place(1),
                    center.z + place(2),
                ];
                let moved = |i: usize, by: f64| {
                    let mut q = p;
                    q[i] += by;
                    q.map(Interval::point)
                };
                for i in 0..3 {
                    let (up, down) = (moved(i, STEP), moved(i, -STEP));
                    let half_slope = (mid(form.value(&up)) - mid(form.value(&down))) / (4.0 * STEP);
                    assert!(
                        gradient[i].lo() - SLACK <= half_slope
                            && half_slope <= gradient[i].hi() + SLACK,
                        "{s:?} at {p:?}: ½∂F/∂{i} is {half_slope}, enclosed {:?}",
                        gradient[i]
                    );
                    let (up, down) = (form.half_gradient(&up), form.half_gradient(&down));
                    for j in 0..3 {
                        let bend = (mid(up[j]) - mid(down[j])) / (2.0 * STEP);
                        assert!(
                            hessian[i][j].lo() - SLACK <= bend
                                && bend <= hessian[i][j].hi() + SLACK,
                            "{s:?} at {p:?}: ½∂²F/∂{i}∂{j} is {bend}, enclosed {:?}",
                            hessian[i][j]
                        );
                    }
                }
            }
        }
    }

    /// **A torus's crossing tangency reads a node and its touch a touch**
    /// ([`tangency_in`]). Two bands of one radius `r` rolled along the rims
    /// of one plane face touch where their trims cross, and the section
    /// crosses itself there: a rod against a torus, and two tori, turned
    /// obliquely and near and far in scale, in either order. The rod a
    /// little lower reads its critical point off the partner, and a rod
    /// lying outside on the ring's outer equator reads a touch. Red under
    /// the torus's Hessian without its `4qqᵀ`, or under the determinant's
    /// sign read the other way.
    #[test]
    fn a_torus_crossing_reads_a_node_and_its_touch_a_touch() {
        for (scale, r) in [(1.0_f64, 0.1_f64), (1.0, 0.4), (40.0, 0.5), (0.01, 0.001)] {
            let n = Vec3::new(1.0, -2.0, 0.5).normalize();
            let (u, v) = n.orthonormal_basis();
            let c = Point3::new(0.3, -0.2, 0.7);
            let place = |x: f64, y: f64, z: f64| c + u * x + v * y + n * z;
            // The spines: the circle of radius `ρ` about `c` and the line
            // `y = r`, in the plane `z = 0`; the rims' face is `z = r`.
            let rho = scale - r;
            let x = (rho * rho - r * r).sqrt();
            let ring = donut(c, n, rho, r);
            let band_rod = rod(place(0.0, r, 0.0), u, r);
            let node = place(x, r, r);
            // A second ring of the same tube, its spine through the same
            // point of the plane.
            let other = donut(place(x + 0.8 * rho, r + 0.6 * rho, 0.0), n, rho, r);
            for (what, partner) in [("rod", &band_rod), ("ring", &other)] {
                for (a, b) in [(&ring, partner), (partner, &ring)] {
                    for half in [1e-6 * scale, 1e-3 * r] {
                        let read = tangency_in(a, b, cube(node, half), band());
                        let Reading::Node(held) = read else {
                            panic!("{what}, scale {scale}, r {r}, half {half:e}: {read:?}");
                        };
                        assert!(
                            held.contained_in(cube(node, 1e-9)),
                            "{what}, scale {scale}, r {r}: {held:?}"
                        );
                    }
                }
            }
            let lower = rod(place(0.0, r, -1e-3 * r), u, r);
            let read = tangency_in(&ring, &lower, cube(node, 2e-2 * r), band());
            assert!(
                matches!(read, Reading::Refused(CrossingRefusal::OffPartner)),
                "scale {scale}, r {r}: {read:?}"
            );
            let outside = rod(place(0.0, rho + 2.0 * r, 0.0), u, r);
            let at = place(0.0, rho + r, 0.0);
            for (a, b) in [(&ring, &outside), (&outside, &ring)] {
                let read = tangency_in(a, b, cube(at, 1e-3 * r), band());
                assert!(
                    matches!(read, Reading::Touch),
                    "scale {scale}, r {r}: {read:?}"
                );
            }
        }
    }

    /// **The torus's gradient here is the one the tube reads**
    /// ([`super::super::enclose::implicit_gradient_enclosure`], of
    /// `g = F/(4rA)`): `½∇F = 2rA·∇g + (F/A)·q`, at points on the ring, in
    /// its tube and outside it.
    #[test]
    fn a_torus_gradient_is_the_tubes_own() {
        use geom_core::Interval;
        use geom_core::interval::certification::Certification as _;
        use geom_core::test_support::RawEnds as _;
        let (big, small) = (0.9, 0.35);
        let axis = Vec3::new(1.0, -2.0, 0.5).normalize();
        let origin = Point3::new(0.3, -0.2, 0.7);
        let ring = donut(origin, axis, big, small);
        let form = Form::of(&ring).unwrap();
        let (u, v) = axis.orthonormal_basis();
        for (azimuth, tube, share) in [
            (0.3, 0.4, 1.0),
            (2.0, 3.0, 1.0),
            (4.0, 1.6, 0.5),
            (5.5, 5.0, 1.7),
        ] {
            let (s, c) = f64::sin_cos(azimuth);
            let (st, ct) = f64::sin_cos(tube);
            let r = share * small;
            let q = (u * c + v * s) * (big + r * ct) + axis * (r * st);
            let p = origin + q;
            let a = q.dot(q) + big * big - small * small;
            let w = q.dot(q) - q.dot(axis).powi(2);
            let f = a * a - 4.0 * big * big * w;
            let here = form.half_gradient(&[p.x, p.y, p.z].map(Interval::point));
            let theirs =
                super::super::enclose::implicit_gradient_enclosure(&ring, Box3::between(p, p));
            for ((here, theirs), q) in here.iter().zip(&theirs).zip([q.x, q.y, q.z]) {
                let there = 2.0 * small * a * 0.5 * (theirs.lo() + theirs.hi()) + f / a * q;
                let here = 0.5 * (here.lo() + here.hi());
                assert!(
                    (here - there).abs() < 1e-12,
                    "at {p:?}: {here} against {there}"
                );
            }
        }
    }

    /// **Coaxial surfaces that cross at an angle hold no tangency**, though
    /// the system's Jacobian is singular along their circle, so the operator
    /// itself says nothing there. Red where the system's own value over the
    /// box is not read first.
    #[test]
    fn a_coaxial_crossing_at_an_angle_holds_no_tangency() {
        for (r, rho, z) in [
            (
                0.375_857_713_341_469_2,
                0.670_832_723_638_363_4,
                -0.181_432_976_194_902_4,
            ),
            (0.2, 1.0, 0.2),
            (0.6, 1.4, 0.6 * (1.0_f64 - 4.0 / 9.0).sqrt()),
        ] {
            let ring = donut(Point3::origin(), Vec3::unit_z(), 1.0, r);
            let through = rod(Point3::origin(), Vec3::unit_z(), rho);
            for azimuth in [0.0_f64, 1.1] {
                let at = Point3::new(rho * azimuth.cos(), rho * azimuth.sin(), z);
                for half in [1e-11, 1e-7, 1e-3] {
                    for (a, b) in [(&ring, &through), (&through, &ring)] {
                        let read = tangency_in(a, b, cube(at, half), band());
                        assert!(
                            matches!(read, Reading::Refused(CrossingRefusal::NoTangency)),
                            "r {r}, rod {rho}, half {half:e}: {read:?}"
                        );
                    }
                }
            }
        }
    }

    /// **A cube that holds two of a torus pair's nodes claims neither**: a
    /// rod and a ring, their tops in one plane, that cross at `x = ±s`, and
    /// two rings alike. Red under the torus's second derivatives read at the
    /// cube's middle alone, which certifies a carrier that runs through both.
    #[test]
    fn a_cube_of_two_torus_nodes_claims_neither() {
        let mut held = 0;
        for r in [0.1, 0.3] {
            for s in [8.31e-3_f64, 1e-3, 3e-2] {
                let y = -(1.0 - s * s).sqrt();
                let ring = donut(Point3::origin(), Vec3::unit_z(), 1.0, r);
                let band_rod = rod(Point3::new(0.0, y, 0.0), Vec3::unit_x(), r);
                let other = donut(Point3::new(0.0, 2.0 * y, 0.0), Vec3::unit_z(), 1.0, r);
                for partner in [&band_rod, &other] {
                    for share in [2.01, 2.5, 3.33, 5.0] {
                        let both = cube(Point3::new(s, y, r), share * s);
                        for (a, b) in [(&ring, partner), (partner, &ring)] {
                            let read = tangency_in(a, b, both, band());
                            assert!(
                                !matches!(read, Reading::Node(_) | Reading::Touch),
                                "r {r}, s {s:e}, {share} s across half: {read:?}"
                            );
                            held += 1;
                        }
                    }
                    // The pose is what it says: each node alone is a node.
                    for x in [s, -s] {
                        let read = tangency_in(
                            &ring,
                            partner,
                            cube(Point3::new(x, y, r), 1e-3 * s),
                            band(),
                        );
                        assert!(matches!(read, Reading::Node(_)), "FIXTURE: {read:?}");
                    }
                }
            }
        }
        assert_eq!(held, 96);
    }

    /// **A tangency along a curve is claimed neither a node nor a touch**
    /// ([`tangency_in`]): the rod through a ring's hole touching its inner
    /// equator all round has no tangency alone in any cube. Red under a
    /// zero claimed alone where the Jacobian over the cube holds a
    /// singular matrix.
    #[test]
    fn a_ring_touched_all_round_claims_no_tangency_alone() {
        let ring = donut(Point3::origin(), Vec3::unit_z(), 1.0, 0.3);
        let through = rod(Point3::origin(), Vec3::unit_z(), 0.7);
        for half in [1e-7, 1e-4, 1e-2] {
            for (a, b) in [(&ring, &through), (&through, &ring)] {
                let read = tangency_in(a, b, cube(Point3::new(0.7, 0.0, 0.0), half), band());
                assert!(
                    matches!(
                        read,
                        Reading::Refused(
                            CrossingRefusal::NotIsolated
                                | CrossingRefusal::KindUndecided
                                | CrossingRefusal::PartnerUndecided
                        )
                    ),
                    "half {half:e}: {read:?}"
                );
            }
        }
    }
}
