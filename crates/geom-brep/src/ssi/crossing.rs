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
//! `F` is the surface whose gradient the cube keeps off zero, the first
//! operand where both are. A cube holding a cone's apex reads no node of
//! it: the cone is then `G`, its apex a zero of `Φ` with `λ = 0` where
//! the partner holds it, and the cone's value there, read in metres, is
//! refused (`super::enclose::apex_alone` reads that node).
//!
//! At the zero, `G` on `F = 0` has the Hessian `M_G − λM_F` on the tangent
//! plane `(M_F·q_F)⊥`, whose determinant has the sign of
//! `bᵀ·adj(M_G − λM_F)·b`, `b = M_F·q_F` (the Jacobian's determinant is
//! twice it): negative, the section's two arcs cross there, a node;
//! positive, the surfaces touch at an isolated point.

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::interval::{certified_hi, certified_lo, dot, norm_sq};
use geom_core::k_stats::Magnitude;
use geom_core::{Band, Bounds, CertifiedBounds, Interval, Margin, Point3};

use super::enclose::{Box3, cone_angle, constv, implicit_enclosure};
use super::node::{KRAWCZYK_ROUNDS, range};
use crate::krawczyk::{inverse, midpoint, midpoints};

/// The decision a tangency's partner value is read on Zero on
/// ([`tangency_in`]): its greatest magnitude over the zero's box.
pub(crate) const ON_PARTNER: &str = "ssi_crossing_on_partner";

/// The decision a tangency's partner value is read off zero on
/// ([`tangency_in`]): its least magnitude over the zero's box, which is
/// zero where the enclosure straddles zero.
pub(crate) const OFF_PARTNER: &str = "ssi_crossing_off_partner";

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
    let mut proved = false;
    for _ in 0..KRAWCZYK_ROUNDS {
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
fn multiplier(f: &Quadric, g: &Quadric, p: &[Interval; 3]) -> Option<Interval> {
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
    /// A surface is no cone, cylinder or sphere.
    NotQuadric,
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
            Self::NotQuadric => "a surface is no cone, cylinder or sphere",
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
/// partner value in metres decided zero ([`ON_PARTNER`]) on its greatest
/// magnitude over the box the operator contracted to, or decided off zero
/// ([`OFF_PARTNER`]) on its least, and its kind by the sign of the tangent
/// determinant over that box. `s1` and `s2` are each a cone, a cylinder
/// or a sphere.
pub(crate) fn tangency_in<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    cube: Box3,
    band: Band,
) -> Reading {
    use CrossingRefusal as R;
    let (Some(q1), Some(q2)) = (Quadric::of(s1), Quadric::of(s2)) else {
        return Reading::Refused(R::NotQuadric);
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
    match decide(ON_PARTNER, most) {
        Ok(Magnitude::Zero) => {}
        _ => {
            return Reading::Refused(match decide(OFF_PARTNER, least) {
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
    use geom_core::{Band, Point3, Vec3};

    use super::{
        Box3, CrossingRefusal, Isolated, Quadric, Reading, System, isolate, multiplier, tangency_in,
    };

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
    /// off the partner** ([`tangency_in`], `ssi_crossing_off_partner`):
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
        let (f, g) = (Quadric::of(&thin).unwrap(), Quadric::of(&k).unwrap());
        assert!(
            multiplier(&f, &g, &[c.x, c.y, c.z]).is_none(),
            "FIXTURE: the cube holds the rod's axis"
        );
        let read = tangency_in(&thin, &k, c, band());
        assert!(matches!(read, Reading::Node(_)), "{read:?}");
    }

    /// **The tangency system's form and the partner's enclosure are one
    /// surface's two spellings** (`Quadric::of`, `super::implicit_enclosure`):
    /// the constraint is read as a quadric `c|q|² − s(â·q)² + k`, the
    /// partner's value in metres off [`super::super::enclose`]'s own forms,
    /// and the two agree in sign wherever the enclosure decides one, on a
    /// cone, a cylinder and a sphere set obliquely, at points off each
    /// surface on both sides. Red where either spelling drifts: a sign
    /// read across the surface the other does not.
    #[test]
    fn the_quadric_and_the_enclosure_agree_in_sign() {
        let axis = Vec3::new(1.0, -2.0, 0.5).normalize();
        let origin = Point3::new(0.3, -0.2, 0.7);
        let surfaces = [
            Surface::Cone {
                frame: geom::Frame::new(origin, axis, axis.orthonormal_basis().0),
                half_angle: geom::HalfAngle::fixture(0.4),
            },
            rod(origin, axis, 0.6),
            Surface::Sphere {
                frame: geom::Frame::new(origin, axis, axis.orthonormal_basis().0),
                radius: geom::Radius::fixture(0.8, geom_core::Tol::witness()),
            },
        ];
        let mut read = 0;
        for s in &surfaces {
            let q = Quadric::of(s).unwrap();
            for i in 0..64_u32 {
                let t = f64::from(i);
                let p = origin
                    + Vec3::new((1.3 * t).sin(), (0.7 * t + 1.0).cos(), (2.1 * t).sin())
                        * (0.2 + 1.5 * f64::from(i % 7) / 7.0);
                let b = Box3::between(p, p);
                let (form, metres) = (q.value(&[b.x, b.y, b.z]), super::implicit_enclosure(s, b));
                let sign = |v: geom_core::Interval| {
                    use geom_core::Bounds as _;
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
        assert!(read >= 150, "FIXTURE: {read} points read a sign both ways");
    }
}
