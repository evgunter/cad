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
];

use geom_core::{Bounds, Dual, Interval};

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
/// root is rounding's: its least forfeits its tangent or reads one of a
/// unit's size ([`Link::lowest_on`]'s derivative). Red if a vertex's
/// derivative is not finite or not of a unit's size, or a vertex at
/// exact contact reads a derivative no face's normal gives (a ray's norm
/// at zero), or a segment's is finite and not of a unit's size (a
/// root's square root at a double root).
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
                    Ok(v) if !v.deriv.is_finite() || v.deriv.abs() < 10.0 => {}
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
    value_off: usize,
    ival_miss: usize,
    ival_refused: usize,
    ival_width: f64,
    notes: Vec<String>,
}

impl Tally {
    fn line(&self) -> String {
        format!(
            "n {} refused {} dual_refused {} rough {} interior {} wrong {} wrong_interior {} huge {} forfeit {} value_off {} ival_miss {} ival_refused {} ival_width {:e}",
            self.n,
            self.refused,
            self.dual_refused,
            self.rough,
            self.interior,
            self.wrong,
            self.wrong_interior,
            self.huge,
            self.forfeit,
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
/// derivative against differences of the f64 reading.
fn differentiate(t: &mut Tally, what: &str, l: &Links, q: (V, V), d: (V, V), b: Band) {
    let (q0, q1) = q;
    let (d0, d1) = d;
    t.n += 1;
    let f = |h: f64| l.0.lowest_on((pt(q0 + d0 * h), pt(q1 + d1 * h)), b);
    let h = 1e-6;
    let (Ok(v0), Ok(vp), Ok(vm), Ok(vp2), Ok(vm2)) = (f(0.0), f(h), f(-h), f(2.0 * h), f(-2.0 * h))
    else {
        t.refused += 1;
        return;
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
            return;
        }
    };
    if (g.value - v0).abs() > 1e-12 {
        t.value_off += 1;
    }
    // A forfeited tangent (non-finite) is the reading saying it has no
    // derivative; a finite one is held to the differences.
    let forfeit = !g.deriv.is_finite();
    let huge = !forfeit && g.deriv.abs() > 1e3;
    let wrong = !forfeit && smooth && (g.deriv - cen).abs() > 1e-4;
    if forfeit {
        t.forfeit += 1;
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
    if (huge || wrong) && t.notes.len() < 40 {
        t.notes.push(format!(
            "{what} interior {interior} smooth {smooth} v {v0:e}: dual {:e}, central {cen:e} (fwd {fwd:e} bwd {bwd:e}); q0 {q0:?} q1 {q1:?} d0 {d0:?} d1 {d1:?}",
            g.deriv
        ));
    }
}

/// **The least's derivative is its differences'**, on the ninety cones
/// and on knives of 37°, 71° and 123° turned three ways, ten random
/// segments each, each end moved its own way (a fixed draw, a witness
/// set): where the f64 least is smooth in the move, a finite Dual
/// derivative meets its central difference, none is huge, the Dual value
/// is the f64 one, and the Interval reading encloses it. Red if a kink's
/// tie motion is dropped at an interior least (the frozen derivative),
/// as it was before ties moved; forfeits are counted, not judged.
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
        if t.wrong > 0 || t.huge > 0 || t.ival_miss > 0 || t.value_off > 0 {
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
/// three pieces share); a forfeit is counted, not judged.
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
/// if that root lends its tangent: a finite derivative past `10` on the
/// knives (read at the run's band: nothing there differences), or one
/// off its differences on the block; a forfeit is counted, not judged.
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
                                Ok(v) if !v.deriv.is_finite() || v.deriv.abs() < 10.0 => {}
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
    assert!(
        knives_bad == 0 && t.wrong == 0 && t.huge == 0 && t.ival_miss == 0,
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
/// the kink's closed form; where the band holds them it is forfeited.
/// Red if a finite derivative is off the closed form (a kink read frozen,
/// or by a face at contact).
#[test]
fn a_ridge_tie_reads_its_closed_form() {
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_ridge_kink",
        0x2222_3333_4444_5555,
    ));
    let (mut n, mut forfeit, mut bad) = (0, 0, Vec::new());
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
                        match l.lowest_on((dp(m(q0), m(d0)), dp(m(q1), m(d1))), b) {
                            Ok(g) if !g.deriv.is_finite() => forfeit += 1,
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
        "n {n} forfeit {forfeit} bad {}:\n{}",
        bad.len(),
        bad[..bad.len().min(30)].join("\n")
    );
}

/// **A plateau into a tie reads its closed form**: a block's corner, as
/// laid and turned, a segment parallel to its `z` face at depth `0.2` or
/// `0.25` (or tilted off it by `τ`) running to the `x` face's tie, moved
/// rigidly, read at the run's band. Tilted toward the face (`τ < 0`) the
/// least is the kink at the tie; otherwise it is on the plateau, whose
/// derivative is the `z` face's. Red if a finite derivative is off its
/// closed form (the other face's read on the plateau).
#[test]
fn a_plateau_into_a_tie_reads_its_closed_form() {
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_plateau",
        0x3333_4444_5555_6666,
    ));
    let (mut n, mut forfeit, mut bad) = (0, 0, Vec::new());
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
                    n += 1;
                    match l.lowest_on((dp(m(q0), m(v)), dp(m(q1), m(v))), b) {
                        Ok(g) if !g.deriv.is_finite() => forfeit += 1,
                        Ok(g) if (g.deriv - want).abs() <= 1e-6 => {}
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
        "n {n} forfeit {forfeit} bad {}:\n{}",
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
/// lend it. Red if a finite derivative passes `2` (the tie's motion read
/// against the steep third face).
#[test]
fn a_grazing_pair_at_a_near_triple_point_reads_no_steep_tangent() {
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_grazing",
        0x6666_7777_8888_9999,
    ));
    let (mut n, mut forfeit, mut bad) = (0, 0, Vec::new());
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
                        Ok(g) if !g.deriv.is_finite() => forfeit += 1,
                        Ok(g) if g.deriv.abs() <= 2.0 => {}
                        got => bad.push(format!("off {off:e} a {a:e} order {pi} #{i}: {got:?}")),
                    }
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "n {n} forfeit {forfeit} bad {}:\n{}",
        bad.len(),
        bad[..bad.len().min(30)].join("\n")
    );
}

/// **A near-triple point reads alike in every face order**: a block's
/// corner with its faces in each of the six orders, a segment through a
/// point at or within `off` (to `1e-4`) of its diagonal, read at the
/// run's band. Red if the orders' derivatives differ, or some forfeit
/// and some do not (a pair chosen by list order).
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
    let (mut n, mut forfeit, mut bad) = (0, 0, Vec::new());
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
            let alike = match ds[..] {
                [Some(first), ..] if !first.is_finite() => {
                    forfeit += 1;
                    ds.iter().all(|d| d.is_some_and(|d| !d.is_finite()))
                }
                [Some(first), ..] => ds
                    .iter()
                    .all(|d| d.is_some_and(|d| (d - first).abs() <= 1e-6)),
                _ => false,
            };
            if !alike {
                bad.push(format!("off {off:e} #{i}: by order {ds:?}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "n {n} forfeit {forfeit} bad {}:\n{}",
        bad.len(),
        bad[..bad.len().min(30)].join("\n")
    );
}

/// **Beside a bisector plane a finite derivative is a unit's**: knives of
/// 90°, 4°, 150° and 60° and their complements, as laid and turned, a
/// segment in or within `off` (from `1e-13` to `1e-3`) of either
/// bisector plane of the two faces, across the edge at a point of it or
/// at the apex, read at `ε = 1e-12`, where `1e-11` is outside the band
/// and the two faces' tie grazes. Red if a finite derivative passes `4`
/// (a grazing tie's motion read against the wrong face), or one is off
/// its differences where they are smooth.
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
                    for ctr in [y() * 0.3, y() * 0.0] {
                        for f1 in [1.0, 0.5, 2.0] {
                            for off in [0.0f64, 1e-13, 1e-11, 3e-10, 3e-9, 1e-7, 1e-5, 1e-3] {
                                let sd = y() * 0.1 + across * 0.7 + nrm * (off * 0.37);
                                let a = ctr - sd + nrm * off;
                                let q = (m(a), m(a + sd * (1.0 + f1)));
                                let d = (r.v(), r.v());
                                differentiate(&mut t, &c.name, &l, q, d, b);
                                if let Ok(g) = l.1.lowest_on((dp(q.0, d.0), dp(q.1, d.1)), b)
                                    && g.deriv.is_finite()
                                    && g.deriv.abs() > 4.0
                                {
                                    big.push(format!(
                                        "{} turn {k} off {off:e}: {:e}",
                                        c.name, g.deriv
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        big.is_empty() && t.wrong == 0 && t.ival_miss == 0 && t.dual_refused == 0,
        "{}\nbig {}:\n{}\nnotes:\n{}",
        t.line(),
        big.len(),
        big[..big.len().min(30)].join("\n"),
        t.notes.join("\n")
    );
}
static R2_FORFEIT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

// ---- R2 review probes (review/atrest-linktie-R2): each row panics with
// its tallies, so a run's log carries them. ----

type R2Links = (Link<f64>, Link<Dual<f64>>, Link<Interval>);

fn r2_links(c: &Cone) -> R2Links {
    (c.link(), c.link(), c.link())
}

fn r2_pinned() -> Band {
    Band::linear_at(geom_core::Tol::witness(), 1e-9).expect("a band")
}

fn r2_gp<T: Decide>(v: V) -> Point3<T> {
    Point3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}

fn r2_dp(q: V, d: V) -> Point3<Dual<f64>> {
    Point3::new(
        Dual::new(q.x, d.x),
        Dual::new(q.y, d.y),
        Dual::new(q.z, d.z),
    )
}

fn r2_mix(h: &mut u64, bits: u64) {
    *h = (h.rotate_left(5) ^ bits).wrapping_mul(0x9e37_79b9_7f4a_7c15);
}

/// (hash, refusals at f64 / Dual / Interval, n, Dual value bits off f64's)
type R2Sum = (u64, [usize; 3], usize, usize);

fn r2_read(g: &mut R2Sum, l: &R2Links, q: (V, V), d: (V, V), b: Band) {
    g.2 += 1;
    let f = l.0.lowest_on((pt(q.0), pt(q.1)), b);
    match &f {
        Ok(v) => r2_mix(&mut g.0, v.to_bits()),
        Err(_) => {
            g.1[0] += 1;
            r2_mix(&mut g.0, 1);
        }
    }
    match l.1.lowest_on((r2_dp(q.0, d.0), r2_dp(q.1, d.1)), b) {
        Ok(v) => {
            r2_mix(&mut g.0, v.value.to_bits());
            if let Ok(f) = &f {
                if f.to_bits() != v.value.to_bits() {
                    g.3 += 1;
                }
            }
        }
        Err(_) => {
            g.1[1] += 1;
            r2_mix(&mut g.0, 2);
        }
    }
    match l
        .2
        .lowest_on((r2_gp::<Interval>(q.0), r2_gp::<Interval>(q.1)), b)
    {
        Ok(v) => {
            r2_mix(&mut g.0, v.lo().to_bits());
            r2_mix(&mut g.0, v.hi().to_bits());
        }
        Err(_) => {
            g.1[2] += 1;
            r2_mix(&mut g.0, 3);
        }
    }
}

/// The ridge fixtures: a cone, two of its faces' outward normals whose
/// edge runs along `y`, and the `y` the tie point is laid at.
fn r2_ridges() -> Vec<(Cone, V, V, f64)> {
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
fn r2_kink_segment(n1: V, n2: V, yl: f64, d: f64, a: f64) -> (V, V) {
    let c12 = n1.dot(n2);
    let p = (n1 + n2) * (-d / (1.0 + c12)) + y() * yl;
    let den = 1.0 - c12 * c12;
    let w = n1 * ((3.0 * a + a * c12) / den) + n2 * ((-a - 3.0 * a * c12) / den);
    let e = w + y() * 0.4;
    (p - e * 0.5, p + e * 0.5)
}

/// The least offset and its derivative through the tie of two planes,
/// in closed form: `(value, derivative)`.
fn r2_kink_truth(n1: V, n2: V, q: (V, V), d: (V, V)) -> (f64, f64) {
    let (a0, a1) = (-n1.dot(q.0), -n1.dot(q.1));
    let (b0, b1) = (-n2.dot(q.0), -n2.dot(q.1));
    let (ga0, ga1) = (-n1.dot(d.0), -n1.dot(d.1));
    let (gb0, gb1) = (-n2.dot(d.0), -n2.dot(d.1));
    let num = b0 - a0;
    let den = (a1 - a0) - (b1 - b0);
    let ts = num / den;
    let gts = ((gb0 - ga0) - ts * ((ga1 - ga0) - (gb1 - gb0))) / den;
    let value = -(a0 + (a1 - a0) * ts);
    let deriv = -(ga0 + (ga1 - ga0) * ts + (a1 - a0) * gts);
    (value, deriv)
}

/// Claim 3: the value channel's bits, to compare across trees.
#[test]
fn r2_checksum() {
    let mut lines = Vec::new();
    for (bn, b) in [("run", band()), ("pinned", r2_pinned())] {
        let mut r = Rng(test_utils::fuzz::pinned(
            "link_cone_oracle_r2_checksum",
            0x1111_2222_3333_4444,
        ));
        let mut groups = std::collections::BTreeMap::<String, R2Sum>::new();
        let cs = cones(&mut r);
        for c in &cs {
            let l = r2_links(c);
            let g = groups.entry(format!("cone {}", c.name)).or_default();
            for _ in 0..40 {
                let s = r.log(-1.5, 0.0);
                let (q0, q1) = (r.v() * s, r.v() * s);
                r2_read(g, &l, (q0, q1), (r.v(), r.v()), b);
            }
        }
        // Segments in and beside a knife's bisector planes.
        for th in [90.0f64, 4.0, 150.0, 60.0] {
            for k in 0..6 {
                let base = knife(th.to_radians());
                let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
                let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
                for c in [base.turned(rr), base.complement().turned(rr)] {
                    let l = r2_links(&c);
                    for (across, nrm) in [(z(), x()), (x(), z())] {
                        for ctr in [y() * 0.3, y() * 0.0] {
                            for f1 in [1.0, 0.5, 2.0] {
                                for off in [0.0f64, 1e-12, 1e-9, 1e-6, 1e-3] {
                                    let sd = y() * 0.1 + across * 0.7 + nrm * (off * 0.37);
                                    let a = ctr - sd + nrm * off;
                                    let g =
                                        groups.entry(format!("bisector off {off:e}")).or_default();
                                    r2_read(
                                        g,
                                        &l,
                                        (m(a), m(a + sd * (1.0 + f1))),
                                        (r.v(), r.v()),
                                        b,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        // A block's corner about its diagonal.
        for off in [0.0f64, 1e-12, 1e-9, 1e-7, 1e-5, 1e-3] {
            for k in 0..4 {
                let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
                let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
                let l = r2_links(&corner(1.0).turned(rr));
                for _ in 0..20 {
                    let p = Vec3::new(
                        -0.3 + off * r.r(-1.0, 1.0),
                        -0.3 + off * r.r(-1.0, 1.0),
                        -0.3,
                    );
                    let e = r.v() * 0.2;
                    let g = groups.entry(format!("triple off {off:e}")).or_default();
                    r2_read(g, &l, (m(p - e * 0.5), m(p + e * 0.5)), (r.v(), r.v()), b);
                }
            }
        }
        // Ridge ties at a depth and a slope.
        for (c, n1, n2, yl) in r2_ridges() {
            for k in 0..3 {
                let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
                let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
                let l = r2_links(&c.turned(rr));
                for d in [1e-1f64, 1e-3, 1e-5, 1e-7, 1e-8, 2e-9, 5e-10, 1e-10] {
                    for ar in [0.3f64, 1e-2, 1e-4, 1e-6] {
                        let (q0, q1) = r2_kink_segment(n1, n2, yl, d, ar * d);
                        let g = groups.entry(format!("ridge {}", c.name)).or_default();
                        r2_read(g, &l, (m(q0), m(q1)), (r.v(), r.v()), b);
                    }
                }
            }
        }
        for (name, g) in &groups {
            lines.push(format!(
                "SUM {bn} | {name} | n {} | refused {:?} | dual_value_off_f64 {} | {:016x}",
                g.2, g.1, g.3, g.0
            ));
        }
    }
    panic!(
        "R2 checksum forfeits {}\n{}",
        R2_FORFEIT.load(std::sync::atomic::Ordering::SeqCst),
        lines.join("\n")
    );
}

/// Claim 1: a ridge tie at a depth `d` and a slope `a`, against its
/// closed form.
#[test]
fn r2_kink() {
    let mut lines = Vec::new();
    for (bn, b) in [("run", band()), ("pinned", r2_pinned())] {
        let mut r = Rng(test_utils::fuzz::pinned(
            "link_cone_oracle_r2_kink",
            0x2222_3333_4444_5555,
        ));
        for (c, n1, n2, yl) in r2_ridges() {
            for d in [1e-1f64, 1e-3, 1e-5, 1e-7, 1e-8, 2e-9, 5e-10, 1e-10] {
                for ar in [0.3f64, 1e-2, 1e-4, 1e-6] {
                    let (mut n, mut refused, mut vmis, mut bad) = (0, 0, 0, 0);
                    let (mut maxerr, mut maxabs) = (0.0f64, 0.0f64);
                    let mut note = String::new();
                    for k in 0..4 {
                        let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
                        let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
                        let l: Link<Dual<f64>> = c.turned(rr).link();
                        let (q0, q1) = r2_kink_segment(n1, n2, yl, d, ar * d);
                        for _ in 0..6 {
                            let (d0, d1) = (r.v(), r.v());
                            let (tv, td) = r2_kink_truth(n1, n2, (q0, q1), (d0, d1));
                            n += 1;
                            match l.lowest_on((r2_dp(m(q0), m(d0)), r2_dp(m(q1), m(d1))), b) {
                                Ok(g) => {
                                    if (g.value - tv).abs() > 1e-9 * d.max(1e-3) {
                                        vmis += 1;
                                    }
                                    if !g.deriv.is_finite() {
                                        R2_FORFEIT
                                            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                        continue;
                                    }
                                    let err = (g.deriv - td).abs();
                                    if err > 1e-4 {
                                        bad += 1;
                                        if note.is_empty() {
                                            note = format!(
                                                " first: turn {k} dual {:e} truth {td:e}",
                                                g.deriv
                                            );
                                        }
                                    }
                                    maxerr = maxerr.max(err);
                                    if g.deriv.is_finite() {
                                        maxabs = maxabs.max(g.deriv.abs());
                                    } else {
                                        R2_FORFEIT
                                            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                    }
                                }
                                Err(_) => refused += 1,
                            }
                        }
                    }
                    lines.push(format!(
                        "KINK {bn} | {} | d {d:e} | a/d {ar:e} | n {n} refused {refused} vmis {vmis} bad {bad} maxerr {maxerr:.3e} maxabs {maxabs:.3e}{note}",
                        c.name
                    ));
                }
            }
        }
    }
    panic!(
        "R2 kink forfeits {}\n{}",
        R2_FORFEIT.load(std::sync::atomic::Ordering::SeqCst),
        lines.join("\n")
    );
}

/// Claim 2: a segment parallel to a face (or tilted off it by `tau`),
/// running to another face's tie, moved rigidly.
#[test]
fn r2_plateau() {
    let mut lines = Vec::new();
    for (bn, b) in [("run", band()), ("pinned", r2_pinned())] {
        let mut r = Rng(test_utils::fuzz::pinned(
            "link_cone_oracle_r2_plateau",
            0x3333_4444_5555_6666,
        ));
        for h in [0.2f64, 0.25] {
            for tau in [
                0.0f64, 1e-12, -1e-12, 1e-10, -1e-10, 3e-9, -3e-9, 1e-7, -1e-7, 1e-5, -1e-5, 1e-3,
                -1e-3,
            ] {
                let (mut n, mut refused, mut vmis, mut bad) = (0, 0, 0, 0);
                let mut maxerr = 0.0f64;
                let mut note = String::new();
                for k in 0..8 {
                    let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
                    let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
                    let l: Link<Dual<f64>> = corner(1.0).turned(rr).link();
                    let q0 = Vec3::new(-0.6, -0.5, -h);
                    let q1 = Vec3::new(-0.05, -0.5, -h + tau);
                    for _ in 0..6 {
                        let v = r.v();
                        // `tau < 0`: the face's distance rises to the tie, a kink.
                        let (tv, td) = if tau < 0.0 {
                            r2_kink_truth(x(), z(), (q0, q1), (v, v))
                        } else {
                            (-h, v.z)
                        };
                        n += 1;
                        match l.lowest_on((r2_dp(m(q0), m(v)), r2_dp(m(q1), m(v))), b) {
                            Ok(g) => {
                                if (g.value - tv).abs() > 1e-9 {
                                    vmis += 1;
                                }
                                if !g.deriv.is_finite() {
                                    R2_FORFEIT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                    continue;
                                }
                                let err = (g.deriv - td).abs();
                                if err > 1e-6 {
                                    bad += 1;
                                    if note.is_empty() {
                                        note = format!(
                                            " first: turn {k} v {v:?} dual {:e} truth {td:e}",
                                            g.deriv
                                        );
                                    }
                                }
                                maxerr = maxerr.max(err);
                            }
                            Err(_) => refused += 1,
                        }
                    }
                }
                lines.push(format!(
                    "PLATEAU {bn} | h {h} | tau {tau:e} | n {n} refused {refused} vmis {vmis} bad {bad} maxerr {maxerr:.3e}{note}"
                ));
            }
        }
    }
    panic!(
        "R2 plateau forfeits {}\n{}",
        R2_FORFEIT.load(std::sync::atomic::Ordering::SeqCst),
        lines.join("\n")
    );
}

/// Claim 4: a block's corner with its faces listed in each order, a
/// segment through (or within `off` of) its diagonal.
#[test]
fn r2_triple_order() {
    let mut lines = Vec::new();
    let perms = [
        [0usize, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for (bn, b) in [("run", band()), ("pinned", r2_pinned())] {
        let mut r = Rng(test_utils::fuzz::pinned(
            "link_cone_oracle_r2_order",
            0x4444_5555_6666_7777,
        ));
        for off in [0.0f64, 1e-10, 1e-7, 1e-4] {
            for i in 0..6 {
                let p = Vec3::new(
                    -0.3 + off * r.r(-1.0, 1.0),
                    -0.3 + off * r.r(-1.0, 1.0),
                    -0.3,
                );
                let e = r.v() * 0.2;
                let (q0, q1) = (p - e * 0.5, p + e * 0.5);
                let (d0, d1) = (r.v(), r.v());
                let base = corner(1.0);
                let mut ds = Vec::new();
                for pm in perms {
                    let c = Cone {
                        name: base.name.clone(),
                        fans: pm.iter().map(|&j| base.fans[j].clone()).collect(),
                        refd: base.refd,
                        ref_in: base.ref_in,
                    };
                    let l: Link<Dual<f64>> = c.link();
                    ds.push(match l.lowest_on((r2_dp(q0, d0), r2_dp(q1, d1)), b) {
                        Ok(g) => format!("{:.6}", g.deriv),
                        Err(_) => "refused".to_owned(),
                    });
                }
                let lf: Link<f64> = base.link();
                let f = |s: f64| {
                    lf.lowest_on((pt(q0 + d0 * s), pt(q1 + d1 * s)), b)
                        .unwrap_or(f64::NAN)
                };
                let hs = if off == 0.0 {
                    1e-6
                } else {
                    (off * 1e-2).max(1e-12)
                };
                lines.push(format!(
                    "ORDER {bn} | off {off:e} #{i} | duals by face order {ds:?} | fd step {hs:e}: fwd {:.6} bwd {:.6} cen {:.6} | step 1e-6: fwd {:.6} bwd {:.6}",
                    (f(hs) - f(0.0)) / hs,
                    (f(0.0) - f(-hs)) / hs,
                    (f(hs) - f(-hs)) / (2.0 * hs),
                    (f(1e-6) - f(0.0)) / 1e-6,
                    (f(0.0) - f(-1e-6)) / 1e-6,
                ));
            }
        }
    }
    panic!(
        "R2 order forfeits {}\n{}",
        R2_FORFEIT.load(std::sync::atomic::Ordering::SeqCst),
        lines.join("\n")
    );
}

/// What one differenced reading tells.
#[derive(Default, Clone, Copy)]
struct R2Diff {
    refused: bool,
    smooth: bool,
    interior: bool,
    wrong: bool,
    huge: bool,
    deriv: f64,
    cen: f64,
}

fn r2_diff(l: &R2Links, q: (V, V), d: (V, V), b: Band) -> R2Diff {
    let mut out = R2Diff::default();
    let f = |h: f64| l.0.lowest_on((pt(q.0 + d.0 * h), pt(q.1 + d.1 * h)), b);
    let h = 1e-6;
    let (Ok(v0), Ok(vp), Ok(vm), Ok(vp2), Ok(vm2)) = (f(0.0), f(h), f(-h), f(2.0 * h), f(-2.0 * h))
    else {
        out.refused = true;
        return out;
    };
    let (fwd, bwd) = ((vp - v0) / h, (v0 - vm) / h);
    let (cen, cen2) = ((vp - vm) / (2.0 * h), (vp2 - vm2) / (4.0 * h));
    out.smooth = (fwd - bwd).abs() < 1e-4 && (cen - cen2).abs() < 1e-4;
    out.cen = cen;
    let ends = match (l.0.offset(pt(q.0), b), l.0.offset(pt(q.1), b)) {
        (Ok(a), Ok(c)) => Some(a.min(c)),
        _ => None,
    };
    out.interior = v0 < -1e-6 && ends.is_some_and(|e| v0 < e - 1e-6);
    let Ok(g) = l.1.lowest_on((r2_dp(q.0, d.0), r2_dp(q.1, d.1)), b) else {
        out.refused = true;
        return out;
    };
    out.deriv = g.deriv;
    out.huge = !g.deriv.is_finite() || g.deriv.abs() > 1e3;
    out.wrong = out.smooth && (g.deriv - cen).abs() > 1e-4;
    out
}

/// Claim 6: the differences row's own draws, tallied at each prefix of a
/// cone's 120, with the time each cone family takes.
#[test]
fn r2_power() {
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_differences",
        0x0f0f_1234_5678_9abc,
    ));
    let b = r2_pinned();
    let mut cs = cones(&mut r);
    for th in [37.0f64, 71.0, 123.0] {
        let k = knife(th.to_radians());
        for _ in 0..3 {
            let t = k.turned(rot(&mut r));
            cs.push(t.complement());
            cs.push(t);
        }
    }
    let prefixes = [5usize, 10, 20, 40, 80, 120];
    // Per prefix: n, interior, smooth interior, wrong, wrong interior, huge.
    let mut tally = [[0usize; 6]; 6];
    let mut cones_hit = [0usize; 6];
    let mut time = std::collections::BTreeMap::<String, (f64, usize, usize, usize)>::new();
    let mut notes = Vec::new();
    for c in &cs {
        let l = r2_links(c);
        let t0 = std::time::Instant::now();
        let mut hit = [false; 6];
        for i in 0..120 {
            let s = r.log(-1.5, 0.0);
            let (q0, q1) = (r.v() * s, r.v() * s);
            let (d0, d1) = (r.v(), r.v());
            let g = r2_diff(&l, (q0, q1), (d0, d1), b);
            for (j, &p) in prefixes.iter().enumerate() {
                if i < p {
                    tally[j][0] += 1;
                    tally[j][1] += usize::from(g.interior);
                    tally[j][2] += usize::from(g.interior && g.smooth);
                    tally[j][3] += usize::from(g.wrong);
                    tally[j][4] += usize::from(g.wrong && g.interior);
                    tally[j][5] += usize::from(g.huge);
                    hit[j] |= g.wrong || g.huge;
                }
            }
            if (g.wrong || g.huge) && notes.len() < 12 {
                notes.push(format!(
                    "{} #{i} interior {} dual {:e} cen {:e}",
                    c.name, g.interior, g.deriv, g.cen
                ));
            }
            let e = time.entry(c.name.clone()).or_default();
            e.1 += usize::from(g.wrong);
            e.2 += usize::from(g.huge);
            e.3 += usize::from(g.interior);
        }
        for j in 0..6 {
            cones_hit[j] += usize::from(hit[j]);
        }
        time.entry(c.name.clone()).or_default().0 += t0.elapsed().as_secs_f64();
    }
    let mut lines = Vec::new();
    for (j, p) in prefixes.iter().enumerate() {
        lines.push(format!(
            "POWER first {p} of each cone's 120 | n {} interior {} smooth_interior {} wrong {} wrong_interior {} huge {} | cones with a wrong or huge {} of {}",
            tally[j][0], tally[j][1], tally[j][2], tally[j][3], tally[j][4], tally[j][5], cones_hit[j], cs.len()
        ));
    }
    for (name, (secs, wrong, huge, interior)) in &time {
        lines.push(format!(
            "TIME {name} | {secs:.2} s | wrong {wrong} huge {huge} interior {interior}"
        ));
    }
    panic!("R2 power\n{}\n{}", lines.join("\n"), notes.join("\n"));
}

/// Claim 1: segments beside a knife's bisector planes, by `off`.
#[test]
fn r2_near_bisector() {
    let mut lines = Vec::new();
    for (bn, b) in [("run", band()), ("pinned", r2_pinned())] {
        let mut r = Rng(test_utils::fuzz::pinned(
            "link_cone_oracle_r2_bisector",
            0x5555_6666_7777_8888,
        ));
        let offs = [0.0f64, 1e-13, 1e-11, 3e-10, 3e-9, 1e-7, 1e-5, 1e-3];
        // Per off: n, refused, smooth, wrong, big, max |deriv|.
        let mut tally = [(0usize, 0usize, 0usize, 0usize, 0usize, 0.0f64); 8];
        let mut notes = Vec::new();
        for th in [90.0f64, 4.0, 150.0, 60.0] {
            for k in 0..10 {
                let base = knife(th.to_radians());
                let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
                let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
                for (comp, c) in [
                    (false, base.turned(rr)),
                    (true, base.complement().turned(rr)),
                ] {
                    let l = r2_links(&c);
                    for (plane, across, nrm) in [("ext", z(), x()), ("int", x(), z())] {
                        for (cn, ctr) in [("edge", y() * 0.3), ("apex", y() * 0.0)] {
                            for f1 in [1.0, 0.5, 2.0] {
                                for (j, &off) in offs.iter().enumerate() {
                                    let sd = y() * 0.1 + across * 0.7 + nrm * (off * 0.37);
                                    let a = ctr - sd + nrm * off;
                                    let (d0, d1) = (r.v(), r.v());
                                    let g =
                                        r2_diff(&l, (m(a), m(a + sd * (1.0 + f1))), (d0, d1), b);
                                    let t = &mut tally[j];
                                    t.0 += 1;
                                    if g.refused {
                                        t.1 += 1;
                                        continue;
                                    }
                                    let big = g.deriv.is_finite() && g.deriv.abs() > 4.0;
                                    t.2 += usize::from(g.smooth);
                                    t.3 += usize::from(g.wrong);
                                    t.4 += usize::from(big);
                                    if g.deriv.is_finite() {
                                        t.5 = t.5.max(g.deriv.abs());
                                    } else {
                                        R2_FORFEIT
                                            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                    }
                                    if (g.wrong || big) && notes.len() < 30 {
                                        notes.push(format!(
                                            "NB {bn} knife{th} turn {k} comp {comp} {plane} {cn} f1 {f1} off {off:e}: dual {:e} cen {:e} smooth {}",
                                            g.deriv, g.cen, g.smooth
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        for (j, off) in offs.iter().enumerate() {
            let t = tally[j];
            lines.push(format!(
                "NEARBIS {bn} | off {off:e} | n {} refused {} smooth {} wrong {} big {} max|deriv| {:.3e}",
                t.0, t.1, t.2, t.3, t.4, t.5
            ));
        }
        lines.extend(notes);
    }
    panic!(
        "R2 near bisector forfeits {}\n{}",
        R2_FORFEIT.load(std::sync::atomic::Ordering::SeqCst),
        lines.join("\n")
    );
}

/// Claim 1: a block's corner, a segment through (or within `off` of) its
/// diagonal running along one edge's direction, two faces' distances
/// running opposite ways by `a` and the third's steeply.
#[test]
fn r2_triple_grazing() {
    let mut lines = Vec::new();
    let perms = [
        [0usize, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for (bn, b) in [("run", band()), ("pinned", r2_pinned())] {
        let mut r = Rng(test_utils::fuzz::pinned(
            "link_cone_oracle_r2_tg",
            0x6666_7777_8888_9999,
        ));
        for off in [0.0f64, 1e-12, 1e-10, 1e-8, 1e-6] {
            for a in [1e-8f64, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3] {
                let (mut n, mut refused, mut huge, mut big) = (0, 0, 0, 0);
                let mut maxabs = 0.0f64;
                let mut note = String::new();
                for (pi, pm) in perms.iter().enumerate() {
                    let base = corner(1.0);
                    let c = Cone {
                        name: base.name.clone(),
                        fans: pm.iter().map(|&j| base.fans[j].clone()).collect(),
                        refd: base.refd,
                        ref_in: base.ref_in,
                    };
                    let l: Link<Dual<f64>> = c.link();
                    for i in 0..24 {
                        let p = Vec3::new(
                            -0.3 + off * r.r(-1.0, 1.0),
                            -0.3 + off * r.r(-1.0, 1.0),
                            -0.3 + off * r.r(-1.0, 1.0),
                        );
                        // The steep axis by turns, the other two tilted by `a`.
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
                        match l.lowest_on((r2_dp(q0, d0), r2_dp(q1, d1)), b) {
                            Ok(g) => {
                                let m = if g.deriv.is_finite() {
                                    g.deriv.abs()
                                } else {
                                    R2_FORFEIT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                    0.0
                                };
                                if m > 1e3 {
                                    huge += 1;
                                }
                                if m > 2.0 {
                                    big += 1;
                                    if note.is_empty() {
                                        note = format!(
                                            " first: order {pi} #{i} dual {:e} value {:e}",
                                            g.deriv, g.value
                                        );
                                    }
                                }
                                maxabs = maxabs.max(m);
                            }
                            Err(_) => refused += 1,
                        }
                    }
                }
                lines.push(format!(
                    "TG {bn} | off {off:e} | a {a:e} | n {n} refused {refused} big {big} huge {huge} maxabs {maxabs:.3e}{note}"
                ));
            }
        }
    }
    panic!(
        "R2 triple grazing forfeits {}\n{}",
        R2_FORFEIT.load(std::sync::atomic::Ordering::SeqCst),
        lines.join("\n")
    );
}

/// Claim 3, in detail: each reading's bits on the ridge and bisector
/// fixtures, at the run's band.
#[test]
fn r2_checksum_detail() {
    let b = band();
    let mut lines = Vec::new();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_r2_detail",
        0x7777_8888_9999_aaaa,
    ));
    let mut one = |what: String, l: &R2Links, q: (V, V), d: (V, V)| {
        let f = match l.0.lowest_on((pt(q.0), pt(q.1)), b) {
            Ok(v) => format!("{:016x}", v.to_bits()),
            Err(e) => format!("{e:?}"),
        };
        let g = match l.1.lowest_on((r2_dp(q.0, d.0), r2_dp(q.1, d.1)), b) {
            Ok(v) => format!("{:016x}", v.value.to_bits()),
            Err(e) => format!("{e:?}"),
        };
        let i = match l
            .2
            .lowest_on((r2_gp::<Interval>(q.0), r2_gp::<Interval>(q.1)), b)
        {
            Ok(v) => format!("{:016x} {:016x}", v.lo().to_bits(), v.hi().to_bits()),
            Err(e) => format!("{e:?}"),
        };
        lines.push(format!("DET {what} | f64 {f} | dual {g} | ival {i}"));
    };
    for (c, n1, n2, yl) in r2_ridges() {
        for k in 0..2 {
            let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
            let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
            let l = r2_links(&c.turned(rr));
            for d in [1e-1f64, 1e-3, 1e-5, 1e-7, 1e-8, 2e-9, 5e-10, 1e-10] {
                for ar in [0.3f64, 1e-2, 1e-4, 1e-6] {
                    let (q0, q1) = r2_kink_segment(n1, n2, yl, d, ar * d);
                    one(
                        format!("ridge {} turn {k} d {d:e} a/d {ar:e}", c.name),
                        &l,
                        (m(q0), m(q1)),
                        (r.v(), r.v()),
                    );
                }
            }
        }
    }
    for th in [90.0f64, 4.0] {
        for k in 0..2 {
            let base = knife(th.to_radians());
            let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
            let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
            for (comp, c) in [
                (false, base.turned(rr)),
                (true, base.complement().turned(rr)),
            ] {
                let l = r2_links(&c);
                for (pn, across, nrm) in [("ext", z(), x()), ("int", x(), z())] {
                    for (cn, ctr) in [("edge", y() * 0.3), ("apex", y() * 0.0)] {
                        for f1 in [1.0, 0.5] {
                            for off in [0.0f64, 1e-9] {
                                let sd = y() * 0.1 + across * 0.7 + nrm * (off * 0.37);
                                let a = ctr - sd + nrm * off;
                                one(
                                    format!(
                                        "bis knife{th} turn {k} comp {comp} {pn} {cn} f1 {f1} off {off:e}"
                                    ),
                                    &l,
                                    (m(a), m(a + sd * (1.0 + f1))),
                                    (r.v(), r.v()),
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    panic!(
        "R2 detail forfeits {}\n{}",
        R2_FORFEIT.load(std::sync::atomic::Ordering::SeqCst),
        lines.join("\n")
    );
}

// ---- R3 review probes (review/atrest-linktie-R3): each row panics with
// its tallies. Not for merge. ----

/// (dual deriv, fwd, bwd, v0) at step `h`; `None` where a read refuses.
fn r3_fd(l: &R2Links, q: (V, V), d: (V, V), b: Band, h: f64) -> Option<(f64, f64, f64, f64)> {
    let f = |s: f64| l.0.lowest_on((pt(q.0 + d.0 * s), pt(q.1 + d.1 * s)), b).ok();
    let (v0, vp, vm) = (f(0.0)?, f(h)?, f(-h)?);
    let g = l.1.lowest_on((r2_dp(q.0, d.0), r2_dp(q.1, d.1)), b).ok()?;
    Some((g.deriv, (vp - v0) / h, (v0 - vm) / h, v0))
}

/// Claim 2: the kink fixture's forfeits per row, against its closed form
/// and one-sided differences at a step a hundredth of the depth.
#[test]
fn r3_kink() {
    let mut lines = Vec::new();
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_r2_kink",
        0x2222_3333_4444_5555,
    ));
    for (c, n1, n2, yl) in r2_ridges() {
        for d in [1e-1f64, 1e-3, 1e-5, 1e-7, 1e-8, 2e-9, 5e-10, 1e-10] {
            for ar in [0.3f64, 1e-2, 1e-4, 1e-6] {
                let (mut n, mut refused, mut forfeit, mut fsmooth, mut ftruth, mut bad) =
                    (0, 0, 0, 0, 0, 0);
                for k in 0..2 {
                    let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
                    let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
                    let l = r2_links(&c.turned(rr));
                    let (q0, q1) = r2_kink_segment(n1, n2, yl, d, ar * d);
                    for _ in 0..6 {
                        let (d0, d1) = (r.v(), r.v());
                        let (_, td) = r2_kink_truth(n1, n2, (q0, q1), (d0, d1));
                        n += 1;
                        let h = 1e-2 * ar * d.min(1e-4);
                        match r3_fd(&l, (m(q0), m(q1)), (m(d0), m(d1)), b, h) {
                            None => refused += 1,
                            Some((g, fwd, bwd, _)) => {
                                if g.is_finite() {
                                    if (g - td).abs() > 1e-4 {
                                        bad += 1;
                                    }
                                } else {
                                    forfeit += 1;
                                    if (fwd - bwd).abs() < 1e-3 {
                                        fsmooth += 1;
                                    }
                                    if (0.5 * (fwd + bwd) - td).abs() < 1e-3 {
                                        ftruth += 1;
                                    }
                                }
                            }
                        }
                    }
                }
                lines.push(format!(
                    "R3KINK {} | d {d:e} | a/d {ar:e} | n {n} refused {refused} forfeit {forfeit} forfeit_smooth {fsmooth} forfeit_fd_is_truth {ftruth} finite_bad {bad}",
                    c.name
                ));
            }
        }
    }
    panic!("R3 kink\n{}", lines.join("\n"));
}

/// Claim 2: the plateau fixture's forfeits per row.
#[test]
fn r3_plateau() {
    let mut lines = Vec::new();
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_r2_plateau",
        0x3333_4444_5555_6666,
    ));
    let h = 0.2;
    for tau in [
        0.0f64, 1e-12, -1e-12, 1e-10, -1e-10, 3e-9, -3e-9, 1e-7, -1e-7, 1e-5, -1e-5, 1e-3, -1e-3,
    ] {
        let (mut n, mut refused, mut forfeit, mut fsmooth, mut bad) = (0, 0, 0, 0, 0);
        let mut note = String::new();
        for k in 0..4 {
            let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
            let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
            let l = r2_links(&corner(1.0).turned(rr));
            let q0 = Vec3::new(-0.6, -0.5, -h);
            let q1 = Vec3::new(-0.05, -0.5, -h + tau);
            for _ in 0..6 {
                let v = r.v();
                let (_, td) = if tau < 0.0 {
                    r2_kink_truth(x(), z(), (q0, q1), (v, v))
                } else {
                    (-h, v.z)
                };
                n += 1;
                match r3_fd(&l, (m(q0), m(q1)), (m(v), m(v)), b, 1e-7) {
                    None => refused += 1,
                    Some((g, fwd, bwd, _)) => {
                        if g.is_finite() {
                            if (g - td).abs() > 1e-6 {
                                bad += 1;
                            }
                        } else {
                            forfeit += 1;
                            if (fwd - bwd).abs() < 1e-3 {
                                fsmooth += 1;
                            }
                            if note.is_empty() {
                                note = format!(" first forfeit: turn {k} fwd {fwd:e} bwd {bwd:e} truth {td:e}");
                            }
                        }
                    }
                }
            }
        }
        lines.push(format!(
            "R3PLATEAU tau {tau:e} | n {n} refused {refused} forfeit {forfeit} forfeit_smooth {fsmooth} finite_bad {bad}{note}"
        ));
    }
    panic!("R3 plateau\n{}", lines.join("\n"));
}

/// Claim 2: the differences row's own cones, random segments: how many
/// forfeit, and how many of those where the differences are smooth.
#[test]
fn r3_cones() {
    let mut r = Rng(test_utils::fuzz::pinned(
        "link_cone_oracle_differences",
        0x0f0f_1234_5678_9abc,
    ));
    let b = band();
    let mut cs = cones(&mut r);
    for th in [37.0f64, 71.0, 123.0] {
        let k = knife(th.to_radians());
        for _ in 0..3 {
            let t = k.turned(rot(&mut r));
            cs.push(t.complement());
            cs.push(t);
        }
    }
    let (mut n, mut refused, mut forfeit, mut fsmooth, mut wrong) = (0, 0, 0, 0, 0);
    let mut notes = Vec::new();
    for c in &cs {
        let l = r2_links(c);
        for _ in 0..6 {
            let s = r.log(-1.5, 0.0);
            let (q0, q1) = (r.v() * s, r.v() * s);
            let (d0, d1) = (r.v(), r.v());
            let g = r2_diff(&l, (q0, q1), (d0, d1), b);
            n += 1;
            if g.refused {
                refused += 1;
                continue;
            }
            if !g.deriv.is_finite() {
                forfeit += 1;
                if g.smooth {
                    fsmooth += 1;
                    if notes.len() < 12 {
                        notes.push(format!(
                            "R3CONES smooth forfeit {}: cen {:e} q0 {q0:?} q1 {q1:?} d0 {d0:?} d1 {d1:?}",
                            c.name, g.cen
                        ));
                    }
                }
            } else if g.wrong {
                wrong += 1;
            }
        }
    }
    panic!(
        "R3 cones\nR3CONES n {n} refused {refused} forfeit {forfeit} forfeit_smooth {fsmooth} finite_wrong {wrong}\n{}",
        notes.join("\n")
    );
}

/// Claims 1, 5: an edge's link (a knife) read as production reads it,
/// along segments an assembly makes: crossing its ridge or beside it,
/// centred on the link's point or not, clear by `h`.
#[test]
fn r3_edge() {
    let mut lines = Vec::new();
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned("link_cone_oracle_r3_edge", 0x7777_1111_2222_3333));
    let h = 0.05;
    for th in [90.0f64, 33.4, 150.0] {
        for k in 0..3 {
            let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
            let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
            let l = r2_links(&knife(th.to_radians()).turned(rr));
            let mut cases: Vec<(String, V, V, V, V)> = Vec::new();
            for yc in [0.0f64, 1e-12, 1e-10, 1e-8, 1e-6, 1e-3, 0.3] {
                cases.push((
                    format!("cross y {yc:e}"),
                    Vec3::new(h, yc, -0.4 * h),
                    Vec3::new(h, yc, 0.6 * h),
                    x(),
                    x(),
                ));
            }
            cases.push((
                "skew through apex".into(),
                Vec3::new(h, -0.2, -0.4 * h),
                Vec3::new(h, 0.3, 0.6 * h),
                x(),
                x(),
            ));
            cases.push((
                "skew off apex".into(),
                Vec3::new(h, 0.1, -0.4 * h),
                Vec3::new(h, 0.6, 0.6 * h),
                x(),
                x(),
            ));
            for (nm, ya, yb) in [
                ("parallel spanning", -0.3, 0.7),
                ("parallel centred", -0.5, 0.5),
                ("parallel beside", 0.2, 0.9),
            ] {
                for zc in [0.0, 0.2 * h] {
                    cases.push((
                        format!("{nm} z {zc:e}"),
                        Vec3::new(h, ya, zc),
                        Vec3::new(h, yb, zc),
                        x(),
                        x(),
                    ));
                }
            }
            // At contact: crossing the ridge and lying along it.
            cases.push((
                "contact cross".into(),
                Vec3::new(0.0, 0.2, -0.3),
                Vec3::new(0.0, 0.2, 0.4),
                x(),
                x(),
            ));
            cases.push((
                "contact along".into(),
                Vec3::new(0.0, -0.3, 0.0),
                Vec3::new(0.0, 0.7, 0.0),
                x(),
                x(),
            ));
            for (nm, q0, q1, d0, d1) in cases {
                let out = match r3_fd(&l, (m(q0), m(q1)), (m(d0), m(d1)), b, 1e-7) {
                    None => "refused".to_string(),
                    Some((g, fwd, bwd, v0)) => {
                        format!("v {v0:e} dual {g:e} fwd {fwd:.6} bwd {bwd:.6}")
                    }
                };
                lines.push(format!("R3EDGE knife{th} turn {k} | {nm} | {out}"));
            }
        }
    }
    panic!("R3 edge\n{}", lines.join("\n"));
}

/// Claims 3, 6: configurations whose least has two one-sided
/// derivatives and no pair of pieces to say so: a plateau whose ends
/// move apart (two least candidates tied in value), and an end standing
/// on a tie.
#[test]
fn r3_valuetie() {
    let mut lines = Vec::new();
    let b = band();
    let mut r = Rng(test_utils::fuzz::pinned("link_cone_oracle_r3_tie", 0x1212_3434_5656_7878));
    for k in 0..3 {
        let rr = if k == 0 { [x(), y(), z()] } else { rot(&mut r) };
        let m = |v: V| rr[0] * v.x + rr[1] * v.y + rr[2] * v.z;
        let lc = r2_links(&corner(1.0).turned(rr));
        let lk = r2_links(&knife(90f64.to_radians()).turned(rr));
        let mut cases: Vec<(&str, &R2Links, V, V, V, V)> = Vec::new();
        let (a, c) = (Vec3::new(-0.5, -0.3, 0.2), Vec3::new(-0.2, -0.6, 0.2));
        cases.push(("plateau out, ends apart", &lc, a, c, z(), z() * -0.5));
        cases.push(("plateau out, ends apart, swapped", &lc, c, a, z() * -0.5, z()));
        let (a, c) = (Vec3::new(-0.5, -0.6, -0.1), Vec3::new(-0.3, -0.7, -0.1));
        cases.push(("plateau in, ends apart", &lc, a, c, z(), z() * -0.5));
        cases.push(("plateau in, ends apart, swapped", &lc, c, a, z() * -0.5, z()));
        cases.push(("plateau in, rigid", &lc, a, c, z(), z()));
        // The knife's bisector plane is z = 0, its material about -x.
        let (a, c) = (Vec3::new(-0.3, 0.0, 0.0), Vec3::new(-0.25, 0.4, 0.2));
        let (d0, d1) = (Vec3::new(0.3, 0.2, 1.0), Vec3::new(-0.4, 0.1, 0.5));
        cases.push(("end on a tie", &lk, a, c, d0, d1));
        cases.push(("end on a tie, swapped", &lk, c, a, d1, d0));
        cases.push(("end on a tie, lowered", &lk, a, c, -d0, -d1));
        for (nm, l, q0, q1, d0, d1) in cases {
            let out = match r3_fd(l, (m(q0), m(q1)), (m(d0), m(d1)), b, 1e-7) {
                None => "refused".to_string(),
                Some((g, fwd, bwd, v0)) => {
                    format!("v {v0:e} dual {g:e} fwd {fwd:.6} bwd {bwd:.6}")
                }
            };
            lines.push(format!("R3TIE turn {k} | {nm} | {out}"));
        }
    }
    panic!("R3 valuetie\n{}", lines.join("\n"));
}
