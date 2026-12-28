//! **The link against an independent oracle, on ninety cones**: three
//! blocks' corners (one with a millimetre edge), a saddle, four knife
//! edges (90°, 4°, 0.3°, 150°) and eight random convex cones (four with
//! a near-duplicate ray), each turned twice at random, and every one of
//! them complemented, so a reflex cone is read as often as a convex one.
//! The oracle reads the distance as the least over wedges of the
//! distance from the closed planar wedge, and membership by a ray cast
//! to a far point of known membership, in plain `f64`: nothing of the
//! link's own reading. (From the dual review of the link's fix pass,
//! `review/atrest-link-delta`.)

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

// Gated to the reader it checks and the band it decides with.
test_utils::gated_to![
    "crates/topo/src/link.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/tolerance.rs",
    "crates/geom/src/surfaces/cone_slope.rs",
    "crates/geom-core/src/exact.rs",
];

use geom_core::test_support::RawEnds as _;
use geom_core::{Dual, Interval};

use super::*;

fn band() -> Band {
    Band::linear(geom_core::Tol::witness()).expect("a band")
}

/// The band the rows that difference read at: the compiled default ε,
/// whatever the run's. Their central differences step `1e-6`, and a step
/// inside the link's band measures the band's decisions, not the least's
/// motion, so the scale they are about is pinned below the step. The
/// closed-form rows (`a_ridge_tie_reads_its_closed_form`,
/// `a_plateau_into_a_tie_reads_its_closed_form`) read at the run's band,
/// and hold its window.
fn differences_band() -> Band {
    Band::linear_at(geom_core::Tol::witness(), geom_core::tolerance::DEFAULT_EPS).expect("a band")
}

/// The fuzz stream, in the shapes the draws take.
struct Rng(test_utils::fuzz::Rng);

impl Rng {
    fn u(&mut self) -> f64 {
        self.0.unit()
    }
    fn r(&mut self, lo: f64, hi: f64) -> f64 {
        self.0.range(lo, hi)
    }
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        10f64.powf(self.r(lo, hi))
    }
    fn sgn(&mut self) -> f64 {
        if self.u() < 0.5 { -1.0 } else { 1.0 }
    }
    fn v(&mut self) -> Vec3<f64> {
        Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0))
    }
}

type V = Vec3<f64>;
type P = Point3<f64>;

/// A cone as fans of (outward normal, real points), with a reference
/// direction whose membership is known.
#[derive(Clone)]
struct Cone {
    name: String,
    fans: Vec<(V, Vec<V>)>,
    refd: V,
    ref_in: bool,
}

fn o() -> P {
    P::new(0.0, 0.0, 0.0)
}

/// Orient a fan counterclockwise about its normal.
fn orient(n: V, mut pts: Vec<V>) -> Vec<V> {
    if n.dot(pts[0].cross(pts[1])) < 0.0 {
        pts.reverse();
    }
    pts
}

impl Cone {
    fn complement(&self) -> Self {
        Self {
            name: format!("{}~", self.name),
            fans: self
                .fans
                .iter()
                .map(|(n, p)| (-*n, orient(-*n, p.clone())))
                .collect(),
            refd: self.refd,
            ref_in: !self.ref_in,
        }
    }
    fn turned(&self, r: [V; 3]) -> Self {
        let m = |v: V| r[0] * v.x + r[1] * v.y + r[2] * v.z;
        Self {
            name: self.name.clone(),
            fans: self
                .fans
                .iter()
                .map(|(n, p)| (m(*n), p.iter().map(|&v| m(v)).collect()))
                .collect(),
            refd: m(self.refd),
            ref_in: self.ref_in,
        }
    }
    fn link<T: Decide>(&self) -> Link<T> {
        let c = |v: V| Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z));
        let p0 = Point3::new(T::zero(), T::zero(), T::zero());
        let sectors = self
            .fans
            .iter()
            .map(|(m, pts)| {
                FaceSector::planar(Sector {
                    outward: c(*m),
                    apex: p0,
                    wedges: pts
                        .windows(2)
                        .map(|w| (p0 + c(w[0]), p0 + c(w[1])))
                        .collect(),
                    closed: false,
                })
            })
            .collect();
        Link::of(p0, sectors).unwrap_or_else(|_| panic!("a link"))
    }
    fn wedges(&self) -> Vec<(V, V, V)> {
        self.fans
            .iter()
            .flat_map(|(n, p)| p.windows(2).map(|w| (*n, w[0], w[1])).collect::<Vec<_>>())
            .collect()
    }
    /// Unsigned distance from the cone's boundary.
    fn dist(&self, q: V) -> f64 {
        let ray = |u: V| {
            let u = u.normalize();
            (q - u * u.dot(q).max(0.0)).norm()
        };
        self.wedges()
            .iter()
            .map(|&(n, a, b)| {
                let qp = q - n * n.dot(q);
                let over = n.dot(a.cross(qp)) >= 0.0 && n.dot(qp.cross(b)) >= 0.0;
                if over {
                    n.dot(q).abs().min(ray(a)).min(ray(b))
                } else {
                    ray(a).min(ray(b))
                }
            })
            .fold(f64::INFINITY, f64::min)
    }
    /// Membership by a ray cast to a far point of known membership; `None`
    /// where two casts disagree.
    fn inside(&self, q: V) -> Option<bool> {
        let cast = |d: V| {
            let far = d.normalize() * (1e4 * q.norm().max(1.0));
            let mut odd = false;
            for (n, a, b) in self.wedges() {
                let (oq, of) = (n.dot(q), n.dot(far));
                if (oq > 0.0) == (of > 0.0) || oq == 0.0 {
                    continue;
                }
                let x = q + (far - q) * (oq / (oq - of));
                if n.dot(a.cross(x)) > 0.0 && n.dot(x.cross(b)) > 0.0 {
                    odd = !odd;
                }
            }
            odd != self.ref_in
        };
        let a = cast(self.refd);
        let b = cast(self.refd + Vec3::new(1e-3, -2e-3, 1.5e-3));
        (a == b).then_some(a)
    }
    fn sd(&self, q: V) -> Option<f64> {
        let d = self.dist(q);
        Some(if self.inside(q)? { -d } else { d })
    }
}

fn rot(r: &mut Rng) -> [V; 3] {
    let a = r.v().normalize();
    let b = r.v();
    let b = (b - a * a.dot(b)).normalize();
    [a, b, a.cross(b)]
}

fn x() -> V {
    Vec3::new(1.0, 0.0, 0.0)
}
fn y() -> V {
    Vec3::new(0.0, 1.0, 0.0)
}
fn z() -> V {
    Vec3::new(0.0, 0.0, 1.0)
}

/// A dihedral edge along y: material within `th` of `−x` in the xz-plane.
fn knife(th: f64) -> Cone {
    let (c, s) = ((th / 2.0).cos(), (th / 2.0).sin());
    let (u1, u2) = (Vec3::new(-c, 0.0, s), Vec3::new(-c, 0.0, -s));
    let (n1, n2) = (Vec3::new(s, 0.0, c), Vec3::new(s, 0.0, -c));
    Cone {
        name: format!("knife{:.0}", th.to_degrees()),
        fans: vec![
            (n1, orient(n1, vec![y(), u1, -y()])),
            (n2, orient(n2, vec![y(), u2, -y()])),
        ],
        refd: -x(),
        ref_in: true,
    }
}

fn corner(s: f64) -> Cone {
    Cone {
        name: format!("block{s:e}"),
        fans: vec![
            (x(), orient(x(), vec![-y(), -z()])),
            (y(), orient(y(), vec![-z(), -x() * s])),
            (z(), orient(z(), vec![-x() * s, -y()])),
        ],
        refd: -(x() + y() + z()),
        ref_in: true,
    }
}

fn saddle() -> Cone {
    Cone {
        name: "saddle".into(),
        fans: vec![
            (z(), orient(z(), vec![y(), -x(), -y(), x()])),
            (y(), orient(y(), vec![x(), -z()])),
            (x(), orient(x(), vec![-z(), y()])),
        ],
        refd: -(x() + y() + z()),
        ref_in: true,
    }
}

/// A random convex cone about −z, `thin` adding a near-duplicate ray.
fn convex(r: &mut Rng, thin: bool) -> Cone {
    let mut pts: Vec<(f64, f64)> = (0..r.r(3.0, 6.99) as usize)
        .map(|_| (r.r(-1.5, 1.5), r.r(-1.5, 1.5)))
        .collect();
    if thin {
        let (a, b) = pts[0];
        let ang = r.r(0.0, std::f64::consts::TAU);
        pts.push((a + 1e-3 * ang.cos(), b + 1e-3 * ang.sin()));
    }
    // Hull (monotone chain), counterclockwise in xy.
    pts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let cr = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut h: Vec<(f64, f64)> = Vec::new();
    for pass in 0..2 {
        let start = h.len();
        let it: Vec<_> = if pass == 0 {
            pts.clone()
        } else {
            pts.iter().rev().copied().collect()
        };
        for p in it {
            while h.len() >= start + 2 && cr(h[h.len() - 2], h[h.len() - 1], p) <= 0.0 {
                h.pop();
            }
            h.push(p);
        }
        h.pop();
    }
    if h.len() < 3 {
        return convex(r, thin);
    }
    let (cx, cy) = (
        h.iter().map(|p| p.0).sum::<f64>() / h.len() as f64,
        h.iter().map(|p| p.1).sum::<f64>() / h.len() as f64,
    );
    let refd = Vec3::new(cx, cy, -1.0);
    let rays: Vec<V> = h.iter().map(|&(a, b)| Vec3::new(a, b, -1.0)).collect();
    let fans = (0..rays.len())
        .map(|i| {
            let (a, b) = (rays[i], rays[(i + 1) % rays.len()]);
            let mut n = a.cross(b).normalize();
            if n.dot(refd) > 0.0 {
                n = -n;
            }
            (n, orient(n, vec![a, b]))
        })
        .collect();
    Cone {
        name: format!("convex{}{}", rays.len(), if thin { "t" } else { "" }),
        fans,
        refd,
        ref_in: true,
    }
}

fn cones(r: &mut Rng) -> Vec<Cone> {
    let mut base = vec![
        corner(1.0),
        corner(1e-3),
        saddle(),
        knife(90f64.to_radians()),
        knife(4f64.to_radians()),
        knife(0.3f64.to_radians()),
        knife(150f64.to_radians()),
    ];
    for _ in 0..4 {
        base.push(convex(r, false));
        base.push(convex(r, true));
    }
    let mut out = Vec::new();
    for c in base {
        for k in 0..3 {
            let t = if k == 0 { c.clone() } else { c.turned(rot(r)) };
            out.push(t.complement());
            out.push(t);
        }
    }
    out
}

/// A point within a decade range of a plane, anywhere in it.
fn near_plane(r: &mut Rng, c: &Cone) -> V {
    let (n, pts) = &c.fans[(r.u() * c.fans.len() as f64) as usize % c.fans.len()];
    let u = pts[0].normalize();
    let w = n.cross(u);
    let ang = r.r(0.0, std::f64::consts::TAU);
    let rad = r.log(-3.0, 0.0);
    let inplane = (u * ang.cos() + w * ang.sin()) * rad;
    inplane + *n * (r.sgn() * r.log(-13.0, -3.0))
}

fn near_ray(r: &mut Rng, c: &Cone) -> V {
    let ws = c.wedges();
    let (_, a, _) = ws[(r.u() * ws.len() as f64) as usize % ws.len()];
    let u = a.normalize();
    let off = r.v();
    let off = (off - u * u.dot(off)).normalize();
    u * r.log(-3.0, 0.3) + off * r.log(-13.0, -3.0)
}

fn pt(v: V) -> P {
    o() + v
}

/// The least of the oracle's signed distance along `a`–`a + e`: a dense
/// sample, refined about its least by a ternary search; `None` where a
/// cast disagrees.
fn least(c: &Cone, a: V, e: V) -> Option<f64> {
    let at = |t: f64| c.sd(a + e * t);
    let n = 1500;
    let (mut best, mut bt) = (f64::INFINITY, 0.0);
    for i in 0..=n {
        let t = f64::from(i) / f64::from(n);
        let v = at(t)?;
        if v < best {
            (best, bt) = (v, t);
        }
    }
    let step = 1.0 / f64::from(n);
    let (mut lo, mut hi) = ((bt - step).max(0.0), (bt + step).min(1.0));
    for _ in 0..100 {
        let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if at(m1)? < at(m2)? {
            hi = m2;
        } else {
            lo = m1;
        }
    }
    Some(best.min(at(0.5 * (lo + hi))?))
}

fn fail(label: &str, bad: &[String]) {
    assert!(
        bad.is_empty(),
        "{label}: {} wrong; {}:\n{}",
        bad.len(),
        test_utils::fuzz::replay(),
        bad[..bad.len().min(6)].join("\n")
    );
}

/// **`offset`'s sign agrees with the oracle wherever the point stands
/// out of the band**, on all ninety cones, at points near a face's plane,
/// near a ray, and anywhere, at scales from a micrometre to a metre. A
/// refusal is never wrong here. Red if a point more than ten escalations
/// from the boundary reads the wrong sign (a reflex cone's short ray read
/// drawn in did), or its magnitude reads more than two escalations off
/// the distance. Within ten escalations of the boundary the sign may
/// flip: the parity reading decides there through the band.
#[test]
fn offset_agrees_with_the_oracle_on_ninety_cones() {
    let label = "link_cone_oracle_offset";
    let mut r = Rng(test_utils::fuzz::start(label));
    let b = band();
    let mut bad = Vec::new();
    for c in &cones(&mut r) {
        let link = c.link::<f64>();
        for i in 0..test_utils::fuzz::scaled(60) {
            let q = match i % 3 {
                0 => near_plane(&mut r, c),
                1 => near_ray(&mut r, c),
                _ => r.v() * r.log(-6.0, 0.0),
            };
            let (Some(want), Ok(got)) = (c.sd(q), link.offset(pt(q), b)) else {
                continue;
            };
            let wrong_sign = want.abs() > 10.0 * b.escalate() && got.signum() != want.signum();
            if wrong_sign || (got.abs() - want.abs()).abs() > 2.0 * b.escalate() {
                bad.push(format!("{} q {q:?}: {got:e}, not {want:e}", c.name));
            }
        }
    }
    fail(label, &bad);
}

/// **`lowest_on` agrees with the oracle's least along a segment**, on
/// all ninety cones: segments anywhere, through a point near a ray or a
/// face's plane, and nearly in a face's plane. Red if a segment's least
/// reads the wrong sign ten escalations out of the band, or its magnitude
/// off the oracle's by more than two escalations (a candidate read within
/// the band of another, and the in-band branch; with the sample's own
/// resolution).
#[test]
fn lowest_on_agrees_with_the_oracle_on_ninety_cones() {
    let label = "link_cone_oracle_lowest";
    let mut r = Rng(test_utils::fuzz::start(label));
    let b = band();
    let mut bad = Vec::new();
    for c in &cones(&mut r) {
        let link = c.link::<f64>();
        for i in 0..test_utils::fuzz::scaled(4) {
            let s = r.log(-4.0, 0.0);
            let (a, e) = match i % 4 {
                0 => (r.v() * s, r.v() * s * 2.0),
                1 => {
                    let (m, d) = (near_ray(&mut r, c), r.v() * s);
                    (m - d * r.r(0.1, 1.0), d * 2.0)
                }
                2 => {
                    let (m, d) = (near_plane(&mut r, c), r.v() * s);
                    (m - d * r.r(0.1, 1.0), d * 2.0)
                }
                _ => {
                    let m = near_plane(&mut r, c);
                    let (nrm, _) = c.fans[(r.u() * c.fans.len() as f64) as usize % c.fans.len()];
                    let d = r.v();
                    let d = (d - nrm * nrm.dot(d)) * s + nrm * r.sgn() * r.log(-13.0, -6.0);
                    (m - d * 0.5, d)
                }
            };
            let (Some(want), Ok(got)) = (least(c, a, e), link.lowest_on((pt(a), pt(a + e)), b))
            else {
                continue;
            };
            let wrong_sign = want.abs() > 10.0 * b.escalate() && got.signum() != want.signum();
            if wrong_sign || (got.abs() - want.abs()).abs() > 1e-6 * e.norm() + 2.0 * b.escalate() {
                bad.push(format!("{} {a:?} + {e:?}: {got:e}, not {want:e}", c.name));
            }
        }
    }
    fail(label, &bad);
}

/// **An Interval reading over a box encloses the f64 reading at every
/// sampled point of it, and is never of the wrong sign**, for `offset`
/// and for `lowest_on` over a segment of boxes, on all ninety cones,
/// with boxes from a picometre to a centimetre, some thin in one
/// coordinate. Red if an enclosure misses a point's value, or reads one
/// sign where a point stands ten escalations to the other side.
#[test]
fn interval_readings_enclose_their_boxes_on_ninety_cones() {
    let label = "link_cone_oracle_interval";
    let mut r = Rng(test_utils::fuzz::start(label));
    let b = band();
    let mut bad = Vec::new();
    let ib = |c: V, w: V| {
        Point3::new(
            Interval::from_bounds(c.x - w.x, c.x + w.x),
            Interval::from_bounds(c.y - w.y, c.y + w.y),
            Interval::from_bounds(c.z - w.z, c.z + w.z),
        )
    };
    let sample = |r: &mut Rng, c: V, w: V| {
        Vec3::new(
            c.x + w.x * r.r(-1.0, 1.0),
            c.y + w.y * r.r(-1.0, 1.0),
            c.z + w.z * r.r(-1.0, 1.0),
        )
    };
    for c in &cones(&mut r) {
        let (li, lf) = (c.link::<Interval>(), c.link::<f64>());
        for i in 0..test_utils::fuzz::scaled(4) {
            let ctr = match i % 3 {
                0 => near_plane(&mut r, c),
                1 => near_ray(&mut r, c),
                _ => r.v() * r.log(-4.0, 0.0),
            };
            let s = r.log(-12.0, -2.0);
            let mut w = Vec3::new(s, s, s);
            if i % 2 == 0 {
                w.y *= 1e-4;
            }
            if let Ok(got) = li.offset(ib(ctr, w), b) {
                for k in 0..12 {
                    let q = if k == 0 { ctr } else { sample(&mut r, ctr, w) };
                    if let Ok(v) = lf.offset(pt(q), b)
                        && !(got.lo() <= v && v <= got.hi())
                    {
                        bad.push(format!(
                            "{} box {ctr:?}±{w:?}: [{:e}, {:e}] misses {v:e}",
                            c.name,
                            got.lo(),
                            got.hi()
                        ));
                    }
                    if let Some(sd) = c.sd(q)
                        && sd.abs() > 10.0 * b.escalate()
                        && ((got.lo() > 0.0 && sd < 0.0) || (got.hi() < 0.0 && sd > 0.0))
                    {
                        bad.push(format!(
                            "{} box {ctr:?}±{w:?}: [{:e}, {:e}] vs {sd:e}",
                            c.name,
                            got.lo(),
                            got.hi()
                        ));
                    }
                }
            }
            let d = r.v() * r.log(-4.0, 0.0);
            let (c0, c1) = (ctr - d * 0.5, ctr + d * 0.5);
            if let Ok(got) = li.lowest_on((ib(c0, w), ib(c1, w)), b) {
                for _ in 0..4 {
                    let (a, e) = (sample(&mut r, c0, w), sample(&mut r, c1, w));
                    if let Ok(v) = lf.lowest_on((pt(a), pt(e)), b)
                        && !(got.lo() <= v && v <= got.hi())
                    {
                        bad.push(format!(
                            "{} segment {c0:?}->{c1:?}±{w:?}: [{:e}, {:e}] misses {v:e}",
                            c.name,
                            got.lo(),
                            got.hi()
                        ));
                    }
                }
            }
        }
    }
    fail(label, &bad);
}

/// A link about `apex`, its faces' rays given, each face's in turn about its
/// outward normal.
fn boxed_link<T: Decide>(apex: [T; 3], fans: &[Vec<[T; 3]>]) -> Link<T> {
    let v = |[x, y, z]: [T; 3]| Vec3::new(x, y, z);
    let p0 = Point3::from_array(apex);
    let sectors = fans
        .iter()
        .map(|f| {
            FaceSector::planar(Sector {
                outward: v(f[0]).cross(v(f[1])).normalize(),
                apex: p0,
                wedges: f.windows(2).map(|w| (p0 + v(w[0]), p0 + v(w[1]))).collect(),
                closed: false,
            })
        })
        .collect();
    Link::of(p0, sectors).unwrap_or_else(|_| panic!("a link"))
}

/// The least over a boxed link of the exact segment, and at a member of it.
fn least_and_a_members(
    fans: impl Fn(
        &dyn Fn([f64; 3], [f64; 3]) -> [Interval; 3],
    ) -> ([Interval; 3], Vec<Vec<[Interval; 3]>>),
    (a, b): ([f64; 3], [f64; 3]),
) -> [Interval; 2] {
    let hull = |p: [f64; 3], q: [f64; 3]| {
        core::array::from_fn(|i| Interval::from_bounds(p[i].min(q[i]), p[i].max(q[i])))
    };
    let at = |of: &dyn Fn([f64; 3], [f64; 3]) -> [Interval; 3]| {
        let (apex, fans) = fans(of);
        let p = |q: [f64; 3]| Point3::from_array(hull(q, q));
        boxed_link(apex, &fans)
            .lowest_on((p(a), p(b)), band())
            .expect("the segment reads")
    };
    // The member is at the first corner of each box.
    [at(&hull), at(&|p, _| hull(p, p))]
}

fn opposite(v: [Interval; 3]) -> [Interval; 3] {
    v.map(|c| -c)
}

/// **A lost tie of a ray is counted as a plane's is**: a right notch leaning
/// on two edges with a box each, and an exact segment inside whose member's
/// least is where a ray and another piece stand equally far. Red without the
/// `drop` of a tie that has a ray.
#[test]
fn a_rays_lost_tie_is_in_the_least_over_a_boxed_notch() {
    let segment = (
        [
            0.1645850926073625,
            -0.5508232802027337,
            -0.07940928618742751,
        ],
        [
            -0.20927521187502404,
            -0.8733684434008198,
            0.4299047884636891,
        ],
    );
    let [over, member] = least_and_a_members(
        |of| {
            let b0 = [-0.3622612084238123, 0.4739653432475839, 0.8025731557132467];
            let b0 = of(b0, b0);
            let b1 = of(
                [-0.8851123639150327, 0.08330020949684745, -0.455588852123967],
                [
                    -0.8843788120010093,
                    0.09494683283347952,
                    -0.4659712849037656,
                ],
            );
            let b2 = of(
                [
                    -0.2921351059288525,
                    -0.8754095911829451,
                    0.39063725967827106,
                ],
                [
                    -0.28822923531166716,
                    -0.8754095911829451,
                    0.37472130341959276,
                ],
            );
            let zero = Interval::from_bounds(0.0, 0.0);
            (
                [zero; 3],
                vec![
                    vec![b0, opposite(b1), opposite(b0), b1],
                    vec![b1, b2],
                    vec![b2, b0],
                ],
            )
        },
        segment,
    );
    assert!((member.lo() + 0.413_116).abs() < 1e-5, "{:e}", member.lo());
    assert!(
        over.lo() <= member.lo() && member.hi() <= over.hi(),
        "[{:e}, {:e}] misses [{:e}, {:e}]",
        over.lo(),
        over.hi(),
        member.lo(),
        member.hi()
    );
}

/// **An offset over a boxed wedge keeps its plane where the side of a ray is
/// open**: an edge along `(2.5, 0, 1)` whose wall turns about it by a tenth on
/// four metres, the wall's corners all to one side of the point the link is
/// read at, and a point square off the edge a little to the other. Where the
/// wall turns under the point its plane is nearer than the edge. Red where an
/// open side behind the apex puts an enclosure off the wedge, and where the
/// derivative over the box is the edge's alone.
#[test]
fn a_boxed_wedge_keeps_its_plane_where_the_side_is_open() {
    let of = |v: [f64; 3], y: (f64, f64)| {
        let e = |x| Interval::from_bounds(x, x);
        [
            e(v[0]),
            Interval::from_bounds(v[1] + y.0, v[1] + y.1),
            e(v[2]),
        ]
    };
    let still = (0.0, 0.0);
    // The edge up and down from its middle, the wall's far corners, and the
    // other wall's.
    let rays = |y: (f64, f64)| {
        let (up, down) = (of([1.25, 0.0, 0.5], still), of([-1.25, 0.0, -0.5], still));
        let (near, far) = (of([-2.75, 0.0, 0.5], y), of([-5.25, 0.0, -0.5], y));
        let other = |z: f64| of([z * 2.5, -1.0, z], still);
        let walls = [
            vec![down, far, near, up],
            vec![up, other(0.5), other(-0.5), down],
        ];
        (of([0.0; 3], still), walls)
    };
    // The point moved along the wall, where the edge and the wall differ.
    let at = |y: (f64, f64)| {
        let dual = |v: [Interval; 3], d: [f64; 3]| -> [Dual<Interval>; 3] {
            core::array::from_fn(|i| Dual::new(v[i], Interval::from_bounds(d[i], d[i])))
        };
        let q = dual(of([0.02, 0.25, 0.008], still), [0.3, 0.1, 1.0]);
        let (apex, fans) = rays(y);
        let fans: Vec<Vec<_>> = fans
            .iter()
            .map(|f| f.iter().map(|&v| dual(v, [0.0; 3])).collect())
            .collect();
        boxed_link(dual(apex, [0.0; 3]), &fans)
            .offset(Point3::from_array(q), band())
            .expect("the point reads")
    };
    let over = at((-0.1, 0.1));
    for y in [-0.1, -0.05, 0.0, 0.05, 0.1] {
        let member = at((y, y));
        assert!(
            member.value.lo() > 0.0,
            "outside the slab: {:e}",
            member.value.lo()
        );
        for (what, box_, one) in [
            ("offset", over.value, member.value),
            ("derivative", over.deriv, member.deriv),
        ] {
            assert!(
                box_.lo() <= one.lo() && one.hi() <= box_.hi(),
                "the {what} at {y}: [{:e}, {:e}] misses [{:e}, {:e}]",
                box_.lo(),
                box_.hi(),
                one.lo(),
                one.hi()
            );
        }
    }
}

/// **Beside a hole's short ray the offset reads its sign**: an octant
/// hole's corner whose `−x` edge is 1 mm or 1 µm long, read at points
/// past the edge's real point, in band of its face's plane, a decided
/// distance inside the material. Read against the edge's point, the
/// side of the edge shrank into the band, the place in the face went
/// undecided, and the touch read `+5e-3` where the truth is `−5e-3`. Red
/// if one reads the wrong sign or off its distance by an escalation.
#[test]
fn beside_a_holes_short_ray_the_offset_reads_its_sign() {
    let b = band();
    for (s, q) in [
        (1e-3, Vec3::new(-0.39, 9.4e-9, 5.0e-7)),
        (1e-3, Vec3::new(-1.0, 5e-9, 5e-6)),
        (1e-6, Vec3::new(-1.0, 5e-9, 5e-3)),
    ] {
        let c = corner(s).complement();
        let want = c.sd(q).expect("the oracle reads");
        let link = c.link::<f64>();
        let got = link.offset(pt(q), b).expect("the offset reads");
        assert!(
            (got - want).abs() <= b.escalate(),
            "edge {s:e}, {q:?}: {got:e}, not {want:e}"
        );
        let e = Vec3::new(0.0, 0.0, 1e-9);
        let low = link
            .lowest_on((pt(q), pt(q + e)), b)
            .expect("the segment reads");
        let least = least(&c, q, e).expect("the oracle reads");
        assert!(
            (low - least).abs() <= b.escalate(),
            "edge {s:e}, segment at {q:?}: {low:e}, not {least:e}"
        );
    }
}

/// **At contact a derivative is a face's, on knives turned about any
/// axis**: a vertex on a 90°, 4° or 150° knife edge moved in a direction,
/// and a segment across the edge moved with it, at `Dual`, for each knife
/// and its complement, as laid and turned 159 ways. The turns are a
/// fixed table (this seed's draws): a witness set, not a search. A tie
/// at contact takes a face's plane, whose derivative is the face's
/// normal along the move. The segment lies in the bisector plane of the
/// two faces, so they stand equally far along all of it and their tie's
/// root is rounding's ([`Link::lowest_on`]'s derivative). Red if a
/// derivative is not finite or not of a unit's size, or a vertex at
/// exact contact reads a derivative no face's normal gives (a ray's norm
/// at zero, or a root's square root at a double root).
#[test]
fn at_contact_a_derivative_is_a_faces_on_turned_knives() {
    type D = Dual<f64>;
    let b = band();
    // A fixture identifier: the turns and moves these draws give.
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_dual",
        0xabcd_ef01_2345_6789,
    ));
    let mut bad = Vec::new();
    for th in [90.0f64, 4.0, 150.0] {
        for k in 0..160 {
            let base = knife(th.to_radians());
            let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
            for c in [base.turned(rr), base.complement().turned(rr)] {
                let link = c.link::<D>();
                let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
                let dv = |v: V| Vec3::new(D::from_f64(v.x), D::from_f64(v.y), D::from_f64(v.z));
                let origin = Point3::new(D::zero(), D::zero(), D::zero());
                let h = D::variable(0.0);
                let dir = r.v();
                let q = origin + dv(m(y() * 0.3)) + dv(dir) * h;
                let normals: Vec<f64> = c.fans.iter().map(|(n, _)| n.dot(dir)).collect();
                match link.offset(q, b) {
                    Ok(v) if v.deriv.is_finite() && v.deriv.abs() < 10.0 => {
                        if v.value == 0.0 && !normals.iter().any(|n| (n - v.deriv).abs() < 1e-12) {
                            bad.push(format!(
                                "{} turn {k} vertex: derivative {} is no face's {normals:?}",
                                c.name, v.deriv
                            ));
                        }
                    }
                    got => bad.push(format!("{} turn {k} vertex: {got:?}", c.name)),
                }
                let seg_d = m(y() * 0.1 + z() * 0.7);
                let a = origin + dv(m(y() * 0.3) - seg_d) + dv(dir) * h;
                match link.lowest_on((a, a + dv(seg_d * 2.0)), b) {
                    Ok(v) if v.deriv.is_finite() && v.deriv.abs() < 10.0 => {}
                    got => bad.push(format!("{} turn {k} segment: {got:?}", c.name)),
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} derivatives:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

// The Dual lane's derivative of `lowest_on` against differences of the
// f64 reading: each row tallies what it read and asserts no wrong, huge
// or missed reading, so a red names its counts.

fn gp<T: Real>(v: V) -> Point3<T> {
    Point3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}

fn dp(q: V, d: V) -> Point3<Dual<f64>> {
    Point3::new(
        Dual::new(q.x, d.x),
        Dual::new(q.y, d.y),
        Dual::new(q.z, d.z),
    )
}

#[derive(Default)]
struct Tally {
    n: usize,
    refused: usize,
    dual_refused: usize,
    rough: usize,
    interior: usize,
    wrong: usize,
    wrong_interior: usize,
    huge: usize,
    forfeit: usize,
    hull: usize,
    value_off: usize,
    ival_miss: usize,
    ival_refused: usize,
    ival_width: f64,
    notes: Vec<String>,
}

impl Tally {
    fn line(&self) -> String {
        format!(
            "n {} refused {} dual_refused {} rough {} interior {} wrong {} wrong_interior {} huge {} forfeit {} hull {} value_off {} ival_miss {} ival_refused {} ival_width {:e}",
            self.n,
            self.refused,
            self.dual_refused,
            self.rough,
            self.interior,
            self.wrong,
            self.wrong_interior,
            self.huge,
            self.forfeit,
            self.hull,
            self.value_off,
            self.ival_miss,
            self.ival_refused,
            self.ival_width
        )
    }
}

type Links = (Link<f64>, Link<Dual<f64>>, Link<Interval>);

fn links(c: &Cone) -> Links {
    (c.link(), c.link(), c.link())
}

/// One segment `q0`–`q1`, its ends moved along `d0`, `d1`: the Dual
/// derivative against differences of the f64 reading, and the Dual
/// derivative, where every reading read.
///
/// A finite derivative is held to the one-sided quotients' hull
/// (`hull`), and counts outside it only if it is outside at step `1e-6`
/// to first and to second order, and at step `1e-4` to both. A
/// derivative is a one-sided one, the step's quotient that side's plus
/// two biases the reading cannot remove. A reading near a ray bends
/// within the step: its quotient is off by about `h·|f''|/2`, which is
/// `5e-4` for a ray `1e-3` away, and the second-order quotient
/// `(4f(h) − f(2h) − 3f(0))/2h` cancels it. Pieces tied within the band
/// stand up to its zero apart (`1e-9`), a fraction `1e-3` of a `1e-6`
/// step, so the next kink sits inside the step and biases its quotient
/// by that fraction of the slope jump. The three-piece row measured
/// `1e-4` to `3.5e-4` there, unmoved by the second order. At step `1e-4`
/// the fraction is `1e-5`, and no other piece of these cones lies
/// within it. A derivative outside every one of them is no side's.
fn differentiate(
    t: &mut Tally,
    what: &str,
    l: &Links,
    q: (V, V),
    d: (V, V),
    b: Band,
) -> Option<f64> {
    let (q0, q1) = q;
    let (d0, d1) = d;
    t.n += 1;
    let f = |h: f64| l.0.lowest_on((pt(q0 + d0 * h), pt(q1 + d1 * h)), b);
    let h = 1e-6;
    let (Ok(v0), Ok(vp), Ok(vm), Ok(vp2), Ok(vm2)) = (f(0.0), f(h), f(-h), f(2.0 * h), f(-2.0 * h))
    else {
        t.refused += 1;
        return None;
    };
    let (fwd, bwd) = ((vp - v0) / h, (v0 - vm) / h);
    let (cen, cen2) = ((vp - vm) / (2.0 * h), (vp2 - vm2) / (4.0 * h));
    let smooth = (fwd - bwd).abs() < 1e-4 && (cen - cen2).abs() < 1e-4;
    if !smooth {
        t.rough += 1;
    }
    let ends = match (l.0.offset(pt(q0), b), l.0.offset(pt(q1), b)) {
        (Ok(a), Ok(c)) => Some(a.min(c)),
        _ => None,
    };
    let interior = v0 < -1e-6 && ends.is_some_and(|e| v0 < e - 1e-6);
    if interior {
        t.interior += 1;
    }
    match l.2.lowest_on((gp::<Interval>(q0), gp::<Interval>(q1)), b) {
        Ok(iv) => {
            if !(iv.lo() <= v0 && v0 <= iv.hi()) {
                t.ival_miss += 1;
                if t.notes.len() < 40 {
                    t.notes.push(format!(
                        "IVAL {what} {q0:?}->{q1:?}: [{:e}, {:e}] misses {v0:e}",
                        iv.lo(),
                        iv.hi()
                    ));
                }
            }
            t.ival_width = t.ival_width.max(iv.hi() - iv.lo());
        }
        Err(_) => t.ival_refused += 1,
    }
    let g = match l.1.lowest_on((dp(q0, d0), dp(q1, d1)), b) {
        Ok(g) => g,
        Err(_) => {
            t.dual_refused += 1;
            return None;
        }
    };
    if (g.value - v0).abs() > 1e-12 {
        t.value_off += 1;
    }
    // A non-finite tangent under a finite value is a lost derivative;
    // a finite one lies between the one-sided quotients, and where they
    // agree it is theirs.
    let forfeit = !g.deriv.is_finite();
    let huge = !forfeit && g.deriv.abs() > 1e3;
    let wrong = !forfeit && smooth && (g.deriv - cen).abs() > 1e-4;
    // Between the one-sided quotients, to first or second order (a
    // reading near a ray bends within the step), at the step or at a
    // hundred of them: pieces tied within the band stand apart by a
    // fraction of the step, which biases its quotients.
    let off = |a: f64, c: f64| g.deriv < a.min(c) - 1e-4 || g.deriv > a.max(c) + 1e-4;
    let sides = |h: f64, vp: f64, vm: f64, vp2: f64, vm2: f64| {
        let (fwd2, bwd2) = (
            (4.0 * vp - vp2 - 3.0 * v0) / (2.0 * h),
            (3.0 * v0 - 4.0 * vm + vm2) / (2.0 * h),
        );
        off((vp - v0) / h, (v0 - vm) / h) && off(fwd2, bwd2)
    };
    let outside = !forfeit
        && ((sides(h, vp, vm, vp2, vm2)
            && match (f(1e2 * h), f(-1e2 * h), f(2e2 * h), f(-2e2 * h)) {
                (Ok(vp), Ok(vm), Ok(vp2), Ok(vm2)) => sides(1e2 * h, vp, vm, vp2, vm2),
                _ => true,
            })
            || g.deriv.abs() > d0.norm().max(d1.norm()) + 1e-9);
    if forfeit {
        t.forfeit += 1;
    }
    if outside {
        t.hull += 1;
    }
    if huge {
        t.huge += 1;
    }
    if wrong {
        t.wrong += 1;
        if interior {
            t.wrong_interior += 1;
        }
    }
    if (huge || wrong || forfeit || outside) && t.notes.len() < 40 {
        t.notes.push(format!(
            "{what} interior {interior} smooth {smooth} v {v0:e}: dual {:e}, central {cen:e} (fwd {fwd:e} bwd {bwd:e}); q0 {q0:?} q1 {q1:?} d0 {d0:?} d1 {d1:?}",
            g.deriv
        ));
    }
    Some(g.deriv)
}

/// **The least's derivative is its differences'**, on the ninety cones
/// and on knives of 37°, 71° and 123° turned three ways, ten random
/// segments each, each end moved its own way (a fixed draw, a witness
/// set): where the f64 least is smooth in the move, a finite Dual
/// derivative meets its central difference, none is huge, the Dual value
/// is the f64 one, and the Interval reading encloses it. Red if a kink's
/// tie motion is dropped at an interior least (the frozen derivative),
/// as it was before ties moved, or one is not finite or lies outside its
/// one-sided quotients.
#[test]
fn the_least_derivative_meets_its_differences_on_the_cones() {
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_differences",
        0x0f0f_1234_5678_9abc,
    ));
    let b = differences_band();
    let mut cs = cones(&mut r);
    for th in [37.0f64, 71.0, 123.0] {
        let k = knife(th.to_radians());
        for _ in 0..3 {
            let t = k.turned(rot(&mut r));
            cs.push(t.complement());
            cs.push(t);
        }
    }
    let mut all = Tally::default();
    let mut per = Vec::new();
    for c in &cs {
        let l = links(c);
        let mut t = Tally::default();
        for _ in 0..10 {
            let s = r.log(-1.5, 0.0);
            let (q0, q1) = (r.v() * s, r.v() * s);
            let (d0, d1) = (r.v(), r.v());
            differentiate(&mut t, &c.name, &l, (q0, q1), (d0, d1), b);
        }
        if t.wrong > 0 || t.huge > 0 || t.ival_miss > 0 || t.value_off > 0 || t.hull > 0 {
            per.push(format!("{}: {}", c.name, t.line()));
        }
        all.n += t.n;
        all.refused += t.refused;
        all.dual_refused += t.dual_refused;
        all.rough += t.rough;
        all.interior += t.interior;
        all.wrong += t.wrong;
        all.wrong_interior += t.wrong_interior;
        all.huge += t.huge;
        all.forfeit += t.forfeit;
        all.hull += t.hull;
        all.value_off += t.value_off;
        all.ival_miss += t.ival_miss;
        all.ival_refused += t.ival_refused;
        all.ival_width = all.ival_width.max(t.ival_width);
        if all.notes.len() < 40 {
            all.notes.extend(t.notes);
        }
    }
    assert!(
        all.wrong == 0
            && all.forfeit == 0
            && all.hull == 0
            && all.huge == 0
            && all.ival_miss == 0
            && all.dual_refused == 0
            && all.value_off == 0
            && all.interior >= 40,
        "{}\nper cone:\n{}\nnotes:\n{}",
        all.line(),
        per.join("\n"),
        all.notes.join("\n")
    );
}

/// **Three pieces near-tied read their differences' derivative**: a
/// block's corner, as laid and turned, a short segment through a point
/// at or within `3e-2` of its diagonal, where its three faces stand
/// equally far. Red if a finite derivative there is huge or off its
/// differences where they are smooth (a pair's tangent lent at a point
/// three pieces share), or one is not finite or lies outside its
/// one-sided quotients.
#[test]
fn three_pieces_near_tied_read_their_differences_derivative() {
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_three",
        0x7777_1234_5678_9abc,
    ));
    let b = differences_band();
    let mut out = Vec::new();
    for off in [0.0f64, 1e-12, 1e-9, 1e-7, 1e-5, 1e-3, 3e-2] {
        let mut t = Tally::default();
        for k in 0..6 {
            let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
            let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
            let c = corner(1.0).turned(rr);
            let l = links(&c);
            for _ in 0..40 {
                let p = Vec3::new(
                    -0.3 + off * r.r(-1.0, 1.0),
                    -0.3 + off * r.r(-1.0, 1.0),
                    -0.3,
                );
                let e = r.v() * 0.2;
                let (q0, q1) = (m(p - e * 0.5), m(p + e * 0.5));
                differentiate(
                    &mut t,
                    &format!("off {off:e} turn {k}"),
                    &l,
                    (q0, q1),
                    (r.v(), r.v()),
                    b,
                );
            }
        }
        if t.wrong > 0
            || t.forfeit > 0
            || t.hull > 0
            || t.huge > 0
            || t.ival_miss > 0
            || t.dual_refused > 0
            || t.value_off > 0
            || t.interior < 100
        {
            out.push(format!(
                "off {off:e}: {}\n{}",
                t.line(),
                t.notes[..t.notes.len().min(6)].join("\n")
            ));
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// **An inactive tie on the least lends it nothing**: a block's corner,
/// the least at the `x = z` tie at a point where the far plane `y` and
/// the edge along `y` also stand equally far (`y² = x² + z²`), a tie of
/// two pieces that are not the nearest, beside controls off that locus.
/// Red if the inactive pair's tie moves the least.
#[test]
fn an_inactive_tie_on_the_least_lends_it_nothing() {
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_inactive",
        0x5555_1234_5678_9abc,
    ));
    let b = differences_band();
    let mut out = Vec::new();
    for (name, on, anti) in [
        ("coincident", true, false),
        ("coincident, e_x = -e_z", true, true),
        ("control (y off the locus)", false, false),
        ("control, e_x = -e_z", false, true),
    ] {
        let mut t = Tally::default();
        for k in 0..5 {
            let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
            let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
            let c = corner(1.0).turned(rr);
            let l = links(&c);
            for i in 0..60 {
                let s = 0.1 + 0.005 * f64::from(i);
                let yy = if on { -s * 2f64.sqrt() } else { -s * 1.7 };
                let p = Vec3::new(-s, yy, -s);
                let ex = r.r(0.05, 0.15);
                let ez = if anti { -ex } else { -r.r(0.05, 0.15) };
                let e = Vec3::new(ex, r.r(-0.05, 0.05), ez);
                let f = [0.5, 0.25][i as usize % 2];
                let (q0, q1) = (m(p - e * f), m(p + e * (1.0 - f)));
                differentiate(
                    &mut t,
                    &format!("{name} turn {k}"),
                    &l,
                    (q0, q1),
                    (r.v(), r.v()),
                    b,
                );
            }
        }
        if t.wrong > 0
            || t.forfeit > 0
            || t.hull > 0
            || t.huge > 0
            || t.ival_miss > 0
            || t.dual_refused > 0
            || t.value_off > 0
            || t.interior < 200
        {
            out.push(format!(
                "{name}: {}\n{}",
                t.line(),
                t.notes[..t.notes.len().min(6)].join("\n")
            ));
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// **A segment in a bisector plane reads a unit derivative**: knives of
/// 90°, 4°, 150° and 60° and their complements, each turned 120 ways,
/// the segment laid in each bisector plane of the two faces, across the
/// edge at a point of it or at the apex, symmetric about the crossing or
/// not; and a block's corner, the segment in the bisector plane of two
/// faces, its least where the third ties. The two faces stand equally
/// far along the whole segment, so their tie's root is rounding's. Red
/// if that root lends its tangent: a derivative not finite or past `10`
/// on the knives (read at the run's band: nothing there differences), or
/// one off its differences on the block or outside their one-sided
/// quotients.
#[test]
fn a_segment_in_a_bisector_plane_reads_a_unit_derivative() {
    type D = Dual<f64>;
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_bisector",
        0x1234_5678_9abc_def0,
    ));
    let mut tally = std::collections::BTreeMap::<String, (usize, usize, usize)>::new();
    let mut bad = Vec::new();
    for th in [90.0f64, 4.0, 150.0, 60.0] {
        for k in 0..120 {
            let base = knife(th.to_radians());
            let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
            let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
            let dir = r.v();
            for (comp, c) in [
                (false, base.turned(rr)),
                (true, base.complement().turned(rr)),
            ] {
                let (ld, lf) = (c.link::<D>(), c.link::<f64>());
                for (plane, across) in [("ext", z()), ("int", x())] {
                    for (ctr_name, ctr) in [("edge", y() * 0.3), ("apex", y() * 0.0)] {
                        for (sym, f0, f1) in
                            [("sym", 1.0, 1.0), ("half", 1.0, 0.5), ("third", 1.0, 2.0)]
                        {
                            let seg_d = m(y() * 0.1 + across * 0.7);
                            let a = m(ctr) - seg_d * f0;
                            let e = seg_d * (f0 + f1);
                            let key = format!("comp {comp} {plane} {ctr_name} {sym}");
                            let slot = tally.entry(key.clone()).or_default();
                            slot.0 += 1;
                            let da = dp(a, dir);
                            let de =
                                Vec3::new(D::from_f64(e.x), D::from_f64(e.y), D::from_f64(e.z));
                            match ld.lowest_on((da, da + de), b) {
                                Ok(v) if v.deriv.is_finite() && v.deriv.abs() < 10.0 => {}
                                Ok(v) => {
                                    slot.2 += 1;
                                    if bad.len() < 40 {
                                        let f = |h: f64| {
                                            lf.lowest_on((pt(a + dir * h), pt(a + dir * h + e)), b)
                                                .unwrap_or(f64::NAN)
                                        };
                                        let h = 1e-6;
                                        bad.push(format!(
                                            "knife{th} turn {k} {key}: value {:e} deriv {:e}; fwd {:e} bwd {:e}",
                                            v.value,
                                            v.deriv,
                                            (f(h) - f(0.0)) / h,
                                            (f(0.0) - f(-h)) / h
                                        ));
                                    }
                                }
                                Err(_) => slot.1 += 1,
                            }
                        }
                    }
                }
            }
        }
    }
    // A block's corner: the segment in the bisector plane of `x` and `y`,
    // along `(1, 1, −1)`, through the diagonal, moved within that plane.
    let b = differences_band();
    let mut t = Tally::default();
    for k in 0..200 {
        let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
        let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
        let c = corner(1.0).turned(rr);
        let l = links(&c);
        for (f0, f1) in [(1.0, 1.0), (1.0, 0.5), (0.5, 1.5)] {
            let p = Vec3::new(-0.3, -0.3, -0.3);
            let e = Vec3::new(0.1, 0.1, -0.1);
            let (q0, q1) = (m(p - e * f0), m(p + e * f1));
            // Moves within the bisector plane, and a generic one.
            let inplane = m(Vec3::new(0.3, 0.3, 0.9));
            differentiate(
                &mut t,
                &format!("block turn {k} in-plane"),
                &l,
                (q0, q1),
                (inplane, inplane),
                b,
            );
            differentiate(
                &mut t,
                &format!("block turn {k} generic"),
                &l,
                (q0, q1),
                (r.v(), r.v()),
                b,
            );
        }
    }
    let rows: Vec<String> = tally
        .iter()
        .map(|(k, (n, refused, bad))| format!("{k}: n {n} refused {refused} bad {bad}"))
        .collect();
    let knives_bad: usize = tally.values().map(|&(_, _, bad)| bad).sum();
    let knives_n: usize = tally.values().map(|&(n, _, _)| n).sum();
    let knives_refused: usize = tally.values().map(|&(_, refused, _)| refused).sum();
    // Floors on what was read, so a refusal cannot pass for a reading:
    // nine in ten of each half.
    assert!(
        10 * knives_refused <= knives_n && 10 * (t.refused + t.dual_refused) <= t.n,
        "reads: knives {knives_refused} of {knives_n} refused; block {}",
        t.line()
    );
    assert!(
        knives_bad == 0
            && t.wrong == 0
            && t.forfeit == 0
            && t.hull == 0
            && t.huge == 0
            && t.ival_miss == 0,
        "knives:\n{}\n{}\nblock: {}\n{}",
        rows.join("\n"),
        bad.join("\n"),
        t.line(),
        t.notes.join("\n")
    );
}

/// The ridge fixtures: a cone, two of its faces' outward normals whose
/// edge runs along `y`, and the `y` the tie point is laid at.
fn ridges() -> Vec<(Cone, V, V, f64)> {
    let mut out = vec![(corner(1.0), x(), z(), -0.7)];
    for th in [90.0f64, 4.0, 150.0] {
        let t = th.to_radians();
        let (c, s) = ((t / 2.0).cos(), (t / 2.0).sin());
        out.push((knife(t), Vec3::new(s, 0.0, c), Vec3::new(s, 0.0, -c), 0.3));
    }
    out
}

/// A segment through the tie of the faces `n1`, `n2` at depth `d`, the
/// first's distance falling by `3a` along it and the second's rising by
/// `a`, running `0.4` along the edge.
fn kink_segment(n1: V, n2: V, yl: f64, d: f64, a: f64) -> (V, V) {
    let c12 = n1.dot(n2);
    let p = (n1 + n2) * (-d / (1.0 + c12)) + y() * yl;
    let den = 1.0 - c12 * c12;
    let w = n1 * ((3.0 * a + a * c12) / den) + n2 * ((-a - 3.0 * a * c12) / den);
    let e = w + y() * 0.4;
    (p - e * 0.5, p + e * 0.5)
}

/// The least offset's derivative through the tie of two planes, in
/// closed form, the segment `q` its ends moved along `d`.
fn kink_truth(n1: V, n2: V, q: (V, V), d: (V, V)) -> f64 {
    let (a0, a1) = (-n1.dot(q.0), -n1.dot(q.1));
    let (b0, b1) = (-n2.dot(q.0), -n2.dot(q.1));
    let (ga0, ga1) = (-n1.dot(d.0), -n1.dot(d.1));
    let (gb0, gb1) = (-n2.dot(d.0), -n2.dot(d.1));
    let den = (a1 - a0) - (b1 - b0);
    let ts = (b0 - a0) / den;
    let gts = ((gb0 - ga0) - ts * ((ga1 - ga0) - (gb1 - gb0))) / den;
    -(ga0 + (ga1 - ga0) * ts + (a1 - a0) * gts)
}

/// A block's corner with its faces listed in the order `pm`.
fn corner_in_order(pm: [usize; 3]) -> Cone {
    let base = corner(1.0);
    Cone {
        name: base.name.clone(),
        fans: pm.iter().map(|&j| base.fans[j].clone()).collect(),
        refd: base.refd,
        ref_in: base.ref_in,
    }
}

const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

/// **A ridge tie reads its closed form**: on a block's corner and on
/// knives of 90°, 4° and 150°, as laid and turned, a segment through the
/// tie of two faces at a depth from `1e-1` down to `1e-10`, one face's
/// distance falling by `3a` along it and the other's rising by `a`
/// (`a/d` from `0.3` down to `1e-6`), each end moved its own way, read at
/// the run's band. Where the tie's runs are decided its derivative is
/// the kink's closed form; where the band holds them it is one the
/// pieces' own bound. Red if a derivative is not finite, or a kink clear
/// of the band (depth past `1000` escalation widths, run past `10`) is
/// off its closed form (a kink read frozen), or one inside the band
/// passes the moves' size.
#[test]
fn a_ridge_tie_reads_its_closed_form() {
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_ridge_kink",
        0x2222_3333_4444_5555,
    ));
    let (mut n, mut undecided, mut bad) = (0, 0, Vec::new());
    for (c, n1, n2, yl) in ridges() {
        for d in [1e-1f64, 1e-3, 1e-5, 1e-7, 1e-8, 2e-9, 5e-10, 1e-10] {
            for ar in [0.3f64, 1e-2, 1e-4, 1e-6] {
                for k in 0..4 {
                    let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
                    let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
                    let l: Link<Dual<f64>> = c.turned(rr).link();
                    let (q0, q1) = kink_segment(n1, n2, yl, d, ar * d);
                    for _ in 0..6 {
                        let (d0, d1) = (r.v(), r.v());
                        let want = kink_truth(n1, n2, (q0, q1), (d0, d1));
                        n += 1;
                        // Clear of the band in depth and run, the kink is
                        // decided, and reads finite.
                        let decided = d >= 1e3 * b.escalate() && ar * d >= 10.0 * b.escalate();
                        let bound = d0.norm().max(d1.norm()) + 1e-9;
                        match l.lowest_on((dp(m(q0), m(d0)), dp(m(q1), m(d1))), b) {
                            Ok(g) if g.deriv.is_finite() && !decided && g.deriv.abs() <= bound => {
                                undecided += 1
                            }
                            Ok(g) if (g.deriv - want).abs() <= 1e-4 => {}
                            got => bad.push(format!(
                                "{} d {d:e} a/d {ar:e} turn {k}: {got:?}, the kink's {want:e}",
                                c.name
                            )),
                        }
                    }
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "n {n} in band {undecided} bad {}:\n{}",
        bad.len(),
        bad[..bad.len().min(30)].join("\n")
    );
}

/// **A plateau into a tie reads its closed form**: a block's corner, as
/// laid and turned, a segment parallel to its `z` face at depth `0.2` or
/// `0.25` (or tilted off it by `τ`) running to the `x` face's tie, moved
/// rigidly, read at the run's band. Tilted toward the face (`τ < 0`) the
/// least is the kink at the tie; otherwise it is on the plateau, whose
/// derivative is the `z` face's. Red if a derivative is not finite or is
/// off its closed form (the other face's read on the plateau) by more
/// than a run the band cannot sign moves it.
#[test]
fn a_plateau_into_a_tie_reads_its_closed_form() {
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_plateau",
        0x3333_4444_5555_6666,
    ));
    let (mut n, mut bad) = (0, Vec::new());
    for h in [0.2f64, 0.25] {
        for tau in [
            0.0f64, 1e-12, -1e-12, 1e-10, -1e-10, 3e-9, -3e-9, 1e-7, -1e-7, 1e-5, -1e-5, 1e-3,
            -1e-3,
        ] {
            for k in 0..8 {
                let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
                let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
                let l: Link<Dual<f64>> = corner(1.0).turned(rr).link();
                let (q0, q1) = (Vec3::new(-0.6, -0.5, -h), Vec3::new(-0.05, -0.5, -h + tau));
                for _ in 0..6 {
                    let v = r.v();
                    let want = if tau < 0.0 {
                        kink_truth(x(), z(), (q0, q1), (v, v))
                    } else {
                        v.z
                    };
                    // The faces' runs along the segment are `a_x = e.x` and
                    // `a_z = e.z = τ`, their own derivatives under the
                    // move `b_x = v.x` and `b_z = v.z`. Where the band
                    // cannot sign `a_z` (`|τ|` within its escalation
                    // width) the `z` face reads alone as a flat run, `b_z`,
                    // and the kink's closed form `(a_x·b_z − a_z·b_x) /
                    // (a_x − a_z)` differs from it by
                    // `|a_z|·|b_z − b_x| / |a_x − a_z|`: at most the
                    // escalation width times `|b_z − b_x| / |a_x − a_z|`,
                    // with `1e-9` over it for rounding.
                    let e = q1 - q0;
                    let tol = 1e-9 + b.escalate() * (v.z - v.x).abs() / (e.x - e.z).abs();
                    n += 1;
                    match l.lowest_on((dp(m(q0), m(v)), dp(m(q1), m(v))), b) {
                        Ok(g) if (g.deriv - want).abs() <= tol => {}
                        got => bad.push(format!(
                            "h {h} tau {tau:e} turn {k}: {got:?}, the closed form's {want:e}"
                        )),
                    }
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "n {n} bad {}:\n{}",
        bad.len(),
        bad[..bad.len().min(30)].join("\n")
    );
}

/// **A grazing pair at a near-triple point reads no steep tangent**: a
/// block's corner with its faces in each order, a segment through a
/// point at or within `off` of its diagonal running along one edge's
/// direction, two faces' distances running opposite ways by `a` (from
/// `1e-8` to `1e-3`) and the third's steeply, read at the run's band.
/// The two grazing faces' tie moves by about `1/a`, and only they may
/// lend it. Red if a derivative is not finite or passes `2` (the tie's
/// motion read against the steep third face).
#[test]
fn a_grazing_pair_at_a_near_triple_point_reads_no_steep_tangent() {
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_grazing",
        0x6666_7777_8888_9999,
    ));
    let (mut n, mut bad) = (0, Vec::new());
    for off in [0.0f64, 1e-12, 1e-10, 1e-8, 1e-6] {
        for a in [1e-8f64, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3] {
            for (pi, &pm) in ORDERS.iter().enumerate() {
                let l: Link<Dual<f64>> = corner_in_order(pm).link();
                for i in 0..24 {
                    let p = Vec3::new(
                        -0.3 + off * r.r(-1.0, 1.0),
                        -0.3 + off * r.r(-1.0, 1.0),
                        -0.3 + off * r.r(-1.0, 1.0),
                    );
                    let s = r.sgn();
                    let e = match i % 3 {
                        0 => Vec3::new(a, 0.2 * s, -a),
                        1 => Vec3::new(0.2 * s, a, -a),
                        _ => Vec3::new(a, -a, 0.2 * s),
                    };
                    let f = [0.5, 0.3, 0.7][(i / 3) % 3];
                    let (q0, q1) = (p - e * f, p + e * (1.0 - f));
                    let (d0, d1) = (r.v(), r.v());
                    n += 1;
                    match l.lowest_on((dp(q0, d0), dp(q1, d1)), b) {
                        Ok(g) if g.deriv.is_finite() && g.deriv.abs() <= 2.0 => {}
                        got => bad.push(format!("off {off:e} a {a:e} order {pi} #{i}: {got:?}")),
                    }
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "n {n} bad {}:\n{}",
        bad.len(),
        bad[..bad.len().min(30)].join("\n")
    );
}

/// **A near-triple point reads alike in every face order**: a block's
/// corner with its faces in each of the six orders, a segment through a
/// point at or within `off` (to `1e-4`) of its diagonal, read at the
/// run's band. Red if a derivative is not finite or passes the moves'
/// size, or, off the diagonal clear of the band (`1000` escalation
/// widths), the orders' derivatives differ (a pair chosen by list
/// order). On the diagonal, and within the band of it, the least has
/// one-sided derivatives and the order picks among them.
#[test]
fn a_near_triple_point_reads_alike_in_every_face_order() {
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_order",
        0x4444_5555_6666_7777,
    ));
    let links: Vec<Link<Dual<f64>>> = ORDERS
        .iter()
        .map(|&pm| corner_in_order(pm).link())
        .collect();
    let (mut n, mut bad) = (0, Vec::new());
    for off in [0.0f64, 1e-10, 1e-7, 1e-4] {
        for i in 0..24 {
            let p = Vec3::new(
                -0.3 + off * r.r(-1.0, 1.0),
                -0.3 + off * r.r(-1.0, 1.0),
                -0.3,
            );
            let e = r.v() * 0.2;
            let (q0, q1) = (p - e * 0.5, p + e * 0.5);
            let (d0, d1) = (r.v(), r.v());
            let ds: Vec<Option<f64>> = links
                .iter()
                .map(|l| {
                    l.lowest_on((dp(q0, d0), dp(q1, d1)), b)
                        .ok()
                        .map(|g| g.deriv)
                })
                .collect();
            n += 1;
            let bound = d0.norm().max(d1.norm()) + 1e-9;
            let finite = ds
                .iter()
                .all(|d| d.is_some_and(|d| d.is_finite() && d.abs() <= bound));
            let alike = match ds[..] {
                [Some(first), ..] if off >= 1e3 * b.escalate() => ds
                    .iter()
                    .all(|d| d.is_some_and(|d| (d - first).abs() <= 1e-6)),
                _ => true,
            };
            let alike = finite && alike;
            if !alike {
                bad.push(format!("off {off:e} #{i}: by order {ds:?}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "n {n} bad {}:\n{}",
        bad.len(),
        bad[..bad.len().min(30)].join("\n")
    );
}

/// **Beside a bisector plane a finite derivative is a unit's**: knives of
/// 90°, 4°, 150° and 60° and their complements, as laid and turned, a
/// segment in or within `off` (from `1e-13` to `1e-3`) of either
/// bisector plane of the two faces, across the edge at a point of it
/// clear of the apex, read at `ε = 1e-12`, where `1e-11` is outside the
/// band and the two faces' tie grazes. Red if a finite derivative passes
/// `4` (a grazing tie's motion read against the wrong face), or one is
/// off its differences where they are smooth, or outside their
/// one-sided quotients, or not finite.
#[test]
fn beside_a_bisector_plane_a_finite_derivative_is_a_units() {
    let b = Band::linear_at(geom_core::Tol::witness(), 1e-12).expect("a band");
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_near_bisector",
        0x5555_6666_7777_8888,
    ));
    let mut t = Tally::default();
    let mut big = Vec::new();
    for th in [90.0f64, 4.0, 150.0, 60.0] {
        for k in 0..10 {
            let base = knife(th.to_radians());
            let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
            let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
            for c in [base.turned(rr), base.complement().turned(rr)] {
                let l = links(&c);
                for (across, nrm) in [(z(), x()), (x(), z())] {
                    let ctr = y() * 0.3;
                    for f1 in [1.0, 0.5, 2.0] {
                        for off in [0.0f64, 1e-13, 1e-11, 3e-10, 3e-9, 1e-7, 1e-5, 1e-3] {
                            let sd = y() * 0.1 + across * 0.7 + nrm * (off * 0.37);
                            let a = ctr - sd + nrm * off;
                            let q = (m(a), m(a + sd * (1.0 + f1)));
                            let d = (r.v(), r.v());
                            if let Some(g) = differentiate(&mut t, &c.name, &l, q, d, b)
                                && g.abs() > 4.0
                            {
                                big.push(format!("{} turn {k} off {off:e}: {g:e}", c.name));
                            }
                        }
                    }
                }
            }
        }
    }
    // A floor on what was read, so a refusal cannot pass for a reading:
    // nine in ten.
    assert!(
        10 * t.refused <= t.n,
        "reads: {} of {} refused",
        t.refused,
        t.n
    );
    assert!(
        big.is_empty()
            && t.wrong == 0
            && t.ival_miss == 0
            && t.dual_refused == 0
            && t.forfeit == 0
            && t.hull == 0,
        "{}\nbig {}:\n{}\nnotes:\n{}",
        t.line(),
        big.len(),
        big[..big.len().min(30)].join("\n"),
        t.notes.join("\n")
    );
}

/// **A segment across a knife's edge, beside it, reads the edge's
/// derivative**: knives of 90°, 33.4° and 150°, as laid and turned, a
/// segment `0.05` off the edge on its outside crossing the edge's
/// line at its apex or within `1e-6` of it, or skew through the apex,
/// moved along the offset. Its least is its distance from the edge's
/// line, smooth, whose derivative along the offset is `1`. The edge is
/// two rays from the apex, one line: red if they read as two pieces
/// tied along the segment and the tangent is lost.
#[test]
fn a_segment_across_an_edge_reads_the_edges_derivative() {
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_edge_line",
        0x7777_1111_2222_3333,
    ));
    let h = 0.05;
    let mut bad = Vec::new();
    for th in [90.0f64, 33.4, 150.0] {
        for k in 0..3 {
            let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
            let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
            let l: Link<Dual<f64>> = knife(th.to_radians()).turned(rr).link();
            let mut cases: Vec<(String, V, V)> = [0.0f64, 1e-12, 1e-10, 1e-8, 1e-6]
                .iter()
                .map(|&yc| {
                    (
                        format!("cross y {yc:e}"),
                        Vec3::new(h, yc, -0.4 * h),
                        Vec3::new(h, yc, 0.6 * h),
                    )
                })
                .collect();
            cases.push((
                "skew through apex".into(),
                Vec3::new(h, -0.2, -0.4 * h),
                Vec3::new(h, 0.3, 0.6 * h),
            ));
            for (name, q0, q1) in cases {
                let d = m(x());
                match l.lowest_on((dp(m(q0), d), dp(m(q1), d)), b) {
                    Ok(g) if g.deriv.is_finite() && (g.deriv - 1.0).abs() < 1e-9 => {}
                    got => bad.push(format!("knife{th} turn {k} {name}: {got:?}")),
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **Where the least has two one-sided derivatives, it reads one of
/// them**: on a block's corner, a plateau whose two ends stand equally
/// far from a face and move apart (two candidates of equal value), out
/// of the material and in it, either end listed first, and moved
/// rigidly; on a 90° knife, a segment whose end stands in the bisector
/// plane (a tie at an end), either end first and moved either way. Each
/// as laid and turned twice, at the run's band. The `Dual` derivative is
/// the forward or the backward difference quotient: which one is the
/// `min`/`max` tie convention's choice by order. A turned plateau's
/// points tie only to rounding, and one inside it may read an ulp below
/// its ends and carry its own motion, between the two: there the
/// derivative lies between the quotients. Red if it is neither, or
/// outside them, or not finite.
#[test]
fn where_the_least_has_two_sides_it_reads_one() {
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_two_sides",
        0x1212_3434_5656_7878,
    ));
    let mut bad = Vec::new();
    for k in 0..3 {
        let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
        let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
        let lc = links(&corner(1.0).turned(rr));
        let lk = links(&knife(90f64.to_radians()).turned(rr));
        let mut cases: Vec<(&str, &Links, V, V, V, V)> = Vec::new();
        let (a, c) = (Vec3::new(-0.5, -0.3, 0.2), Vec3::new(-0.2, -0.6, 0.2));
        cases.push(("plateau out, ends apart", &lc, a, c, z(), z() * -0.5));
        cases.push(("plateau out, swapped", &lc, c, a, z() * -0.5, z()));
        let (a, c) = (Vec3::new(-0.5, -0.6, -0.1), Vec3::new(-0.3, -0.7, -0.1));
        cases.push(("plateau in, ends apart", &lc, a, c, z(), z() * -0.5));
        cases.push(("plateau in, swapped", &lc, c, a, z() * -0.5, z()));
        cases.push(("plateau in, rigid", &lc, a, c, z(), z()));
        // The knife's bisector plane is z = 0, its material about −x.
        let (a, c) = (Vec3::new(-0.3, 0.0, 0.0), Vec3::new(-0.25, 0.4, 0.2));
        let (d0, d1) = (Vec3::new(0.3, 0.2, 1.0), Vec3::new(-0.4, 0.1, 0.5));
        cases.push(("end on a tie", &lk, a, c, d0, d1));
        cases.push(("end on a tie, swapped", &lk, c, a, d1, d0));
        cases.push(("end on a tie, lowered", &lk, a, c, -d0, -d1));
        for (name, l, q0, q1, d0, d1) in cases {
            let (q0, q1, d0, d1) = (m(q0), m(q1), m(d0), m(d1));
            let f = |h: f64| l.0.lowest_on((pt(q0 + d0 * h), pt(q1 + d1 * h)), b);
            let h = 1e-7;
            let (Ok(v0), Ok(vp), Ok(vm)) = (f(0.0), f(h), f(-h)) else {
                bad.push(format!("turn {k} {name}: refused"));
                continue;
            };
            let (fwd, bwd) = ((vp - v0) / h, (v0 - vm) / h);
            let between = |g: f64| g >= fwd.min(bwd) - 1e-6 && g <= fwd.max(bwd) + 1e-6;
            let rounded = k > 0 && name.starts_with("plateau");
            match l.1.lowest_on((dp(q0, d0), dp(q1, d1)), b) {
                Ok(g)
                    if g.deriv.is_finite()
                        && ((g.deriv - fwd).abs() <= 1e-6
                            || (g.deriv - bwd).abs() <= 1e-6
                            || (rounded && between(g.deriv))) => {}
                got => bad.push(format!("turn {k} {name}: {got:?}, fwd {fwd:e} bwd {bwd:e}")),
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A square pyramid's cone: four faces through the apex, its axis `−z`.
fn pyramid() -> Cone {
    let rays: Vec<V> = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .iter()
        .map(|&(a, c)| Vec3::new(a, c, -1.0))
        .collect();
    let refd = -z();
    let fans = (0..4)
        .map(|i| {
            let (a, c) = (rays[i], rays[(i + 1) % 4]);
            let mut n = a.cross(c).normalize();
            if n.dot(refd) > 0.0 {
                n = -n;
            }
            (n, orient(n, vec![a, c]))
        })
        .collect();
    Cone {
        name: "pyramid4".into(),
        fans,
        refd,
        ref_in: true,
    }
}

/// **Where four or more tangents are admissible, the one read lies
/// between the sides**: a square pyramid's axis crossed inside it (four
/// faces tied, four opposite pairs), square and skew, and a block's
/// corner with the segment starting on its diagonal, its three faces'
/// runs `(−, +, +)` (two pairs and two pieces alone at the end) and
/// `(+, +, +)`, beside a crossing clear of the diagonal, each end moved
/// its own way. One tangent cannot be both sides' there: it is the
/// admissible ones' `max` (`pick_admissible`). Red if a derivative is
/// not finite, or lies outside the one-sided quotients
/// ([`differentiate`]'s hull), or passes the moves' size.
#[test]
fn four_admissible_tangents_read_one_between_the_sides() {
    let b = differences_band();
    let mut t = Tally::default();
    let (d0, d1) = (Vec3::new(0.3, -0.7, 0.2), Vec3::new(-0.5, 0.4, 0.6));
    let cases: [(&str, Cone, V, V); 5] = [
        (
            "pyramid axis crossing",
            pyramid(),
            Vec3::new(-0.1, -0.05, -0.3),
            Vec3::new(0.1, 0.05, -0.3),
        ),
        (
            "pyramid axis crossing, skew",
            pyramid(),
            Vec3::new(-0.1, -0.05, -0.31),
            Vec3::new(0.1, 0.05, -0.29),
        ),
        (
            "corner diagonal at start (-,+,+)",
            corner(1.0),
            Vec3::new(-0.3, -0.3, -0.3),
            Vec3::new(-0.4, -0.2, -0.1),
        ),
        (
            "corner diagonal at start (+,+,+)",
            corner(1.0),
            Vec3::new(-0.3, -0.3, -0.3),
            Vec3::new(-0.2, -0.2, -0.1),
        ),
        (
            "corner diagonal interior",
            corner(1.0),
            Vec3::new(-0.25, -0.35, -0.4),
            Vec3::new(-0.35, -0.25, -0.2),
        ),
    ];
    for (name, c, q0, q1) in cases {
        differentiate(&mut t, name, &links(&c), (q0, q1), (d0, d1), b);
    }
    assert!(
        t.n == 5
            && t.refused == 0
            && t.dual_refused == 0
            && t.forfeit == 0
            && t.hull == 0
            && t.huge == 0,
        "{}\nnotes:\n{}",
        t.line(),
        t.notes.join("\n")
    );
}

/// **A least at an end moves as its end does, whichever root reads it**: a
/// turned block's corner, a segment falling by some `1e-4` toward its top
/// face and ending on the plane of a side one, whose crossing is a root
/// within rounding of that end and reads the lower of the two on some
/// turns. The derivative
/// is the end's own motion off the top face. Red if a root's own tangent
/// reaches the least: the crossing slides along the segment, which falls.
#[test]
fn a_least_at_an_end_moves_as_the_end_does() {
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_end",
        0x2468_ace0_1357_9bdf,
    ));
    let mut bad = Vec::new();
    for i in 0..400 {
        let turn = rot(&mut r);
        let m = |v: V| turn[0] * v.x + turn[1] * v.y + turn[2] * v.z;
        let link: Link<Dual<f64>> = corner(1.0).turned(turn).link();
        let (yl, low) = (r.r(-0.8, -0.2), r.r(0.1, 0.3));
        let high = low + 1e-4 * r.r(0.5, 2.0);
        let q0 = m(Vec3::new(r.r(-0.9, -0.2), yl, high));
        let q1 = m(Vec3::new(0.0, yl, low));
        let (d0, d1) = (r.v(), r.v());
        let want = d1.dot(m(z()));
        match link.lowest_on((dp(q0, d0), dp(q1, d1)), b) {
            Ok(g) if (g.value - low).abs() <= 1e-12 && (g.deriv - want).abs() <= 1e-9 => {}
            got => bad.push(format!("#{i}: {got:?}, the end moves {want}")),
        }
    }
    assert!(bad.is_empty(), "{} of 400:\n{}", bad.len(), bad.join("\n"));
}

/// **A tie's share does not move with the pieces it weighs**: a block's
/// corner with its faces in the order `x, z, y`, a segment short beside the
/// band's inverse where `x` and `y` tie and `z` stands a quarter of the
/// band's zero off them, falling as `y` does. The tangent read is the first
/// pair's, `x` and `z` at their share of a half. Red if the share's own
/// tangent reaches the least: it is the moves over the run, and what the
/// two offsets differ by, which the band alone bounds, does not cancel it.
#[test]
fn a_ties_share_is_held_as_its_root_is() {
    let b = differences_band();
    let eps = geom_core::tolerance::DEFAULT_EPS;
    let link: Link<Dual<f64>> = corner_in_order([0, 2, 1]).link();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_share",
        0x0f1e_2d3c_4b5a_6978,
    ));
    let mut bad = Vec::new();
    for i in 0..64 {
        let run = eps * r.r(2e2, 2e3);
        let mid = Vec3::new(-0.5, -0.5, -0.5 - 0.25 * eps);
        let half = Vec3::new(run, -run, -run) * 0.5;
        let (d0, d1) = (r.v(), r.v());
        let moved = (d0 + d1) * 0.5;
        let want = (moved.x + moved.z) * 0.5;
        match link.lowest_on((dp(mid - half, d0), dp(mid + half, d1)), b) {
            Ok(g) if (g.value + 0.5).abs() <= 1e-12 && (g.deriv - want).abs() <= 1e-6 => {}
            got => bad.push(format!("#{i}, run {run:e}: {got:?}, the tie moves {want}")),
        }
    }
    assert!(bad.is_empty(), "{} of 64:\n{}", bad.len(), bad.join("\n"));
}

// What a least carries at an enclosure, and what `f64` asks for it.

/// `q` at a dual over an enclosure of no width, moving along `d`.
fn di(q: V, d: V) -> Point3<Dual<Interval>> {
    let i = |x: f64, d: f64| Dual::new(Interval::from_f64(x), Interval::from_f64(d));
    Point3::new(i(q.x, d.x), i(q.y, d.y), i(q.z, d.z))
}

/// **At an enclosure a least with two sides holds both** (DESIGN
/// `[scalars]`: at an `Interval` the tangent encloses the
/// subdifferential): a block's corner and a segment level with its top
/// face, one end rising as the other falls. The least falls at the same
/// rate whichever way the ends are moved, so its subdifferential is
/// `[−1, 1]`, in the face, off it and in the material. Red if one end's
/// motion is handed out for the pair's.
#[test]
fn at_an_enclosure_a_plateau_holds_both_its_ends_motions() {
    let link: Link<Dual<Interval>> = corner(1.0).link();
    let mut bad = Vec::new();
    for h in [0.0, 0.25, -0.125] {
        for s in [z(), -z()] {
            let (q0, q1) = (Vec3::new(-0.5, -0.25, h), Vec3::new(-0.25, -0.75, h));
            let got = link
                .lowest_on((di(q0, s), di(q1, -s)), differences_band())
                .expect("reads");
            let (lo, hi) = (got.deriv.lo(), got.deriv.hi());
            if !(lo <= -1.0 && 1.0 <= hi) {
                bad.push(format!(
                    "height {h}, ends moved {s:?} and back: [{lo}, {hi}]"
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **At an enclosure a tie's root carries its own tangent to the least**:
/// a block's corner and a segment whose least is where `x` and `z` tie,
/// its ends of no width. The root rounds to an enclosure of some ulps, so
/// no point of it is held fixed, and the least moves as its closed form
/// does: what `Dual<f64>` reads is in it and neither face's own motion
/// is. Red if such a root is held fixed, which reads one face's own.
#[test]
fn at_an_enclosure_a_tie_moves_as_its_root_does() {
    let b = differences_band();
    let at_f64: Link<Dual<f64>> = corner(1.0).link();
    let at_box: Link<Dual<Interval>> = corner(1.0).link();
    let (q0, q1) = (
        Vec3::new(-0.31, -0.83, -0.12),
        Vec3::new(-0.13, -0.77, -0.41),
    );
    let (d0, d1) = (Vec3::new(0.7, 0.1, -0.3), Vec3::new(-0.2, 0.3, 0.9));
    let point = at_f64
        .lowest_on((dp(q0, d0), dp(q1, d1)), b)
        .expect("reads");
    let held = at_box
        .lowest_on((di(q0, d0), di(q1, d1)), b)
        .expect("reads");
    let t = (q0.z - q0.x) / ((q1.x - q0.x) - (q1.z - q0.z));
    let moved = d0 + (d1 - d0) * t;
    let (lo, hi) = (held.deriv.lo(), held.deriv.hi());
    assert!(hi - lo < 1e-9, "[{lo}, {hi}] is wide");
    assert!(
        lo - 1e-12 <= point.deriv && point.deriv <= hi + 1e-12,
        "[{lo}, {hi}] misses {}",
        point.deriv
    );
    for alone in [moved.x, moved.z] {
        assert!(
            alone < lo - 1e-3 || hi + 1e-3 < alone,
            "[{lo}, {hi}] is one face's own motion, {alone}"
        );
    }
}

/// **`f64` decides nothing for a tangent it does not carry, and a dual
/// only for a candidate that can be the least**: the decisions a least
/// makes at `f64` are the first ones it makes at a dual, in order, and the
/// dual's are 48 more. Red if `f64` is asked which pieces are nearest the
/// least, or a dual which are nearest a candidate past it (510 more). Asked of
/// `least_along`, since the door leaves nothing on the record.
#[test]
fn at_f64_no_decision_is_asked_for_a_tangent() {
    use geom_core::k_stats::Bracket;
    let b = differences_band();
    let (q0, q1) = (
        Vec3::new(-0.31, -0.83, -0.12),
        Vec3::new(-0.13, -0.77, -0.41),
    );
    let still = Vec3::new(0.0, 0.0, 0.0);
    let at_f64: Link<f64> = corner(1.0).link();
    let at_dual: Link<Dual<f64>> = corner(1.0).link();
    let names = |log: Bracket| {
        log.finish()
            .verdicts
            .iter()
            .map(|v| (v.predicate, v.sign))
            .collect::<Vec<_>>()
    };
    let log = Bracket::open();
    at_f64.least_along((pt(q0), pt(q1)), b).expect("reads");
    let value = names(log);
    let log = Bracket::open();
    at_dual
        .least_along((dp(q0, still), dp(q1, still)), b)
        .expect("reads");
    let dual = names(log);
    let more = dual.len().saturating_sub(value.len());
    assert!(
        (1..=100).contains(&more),
        "a dual asks {} and f64 {}",
        dual.len(),
        value.len()
    );
    assert_eq!(dual[..value.len()], value[..]);
}
