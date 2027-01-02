//! **A cone body's side crossing-tangent to a rod, a narrow cone or a
//! ball, in every operation and order.** The cone `K` of base radius `1`
//! at `y = 0` and apex `(0, 2, 0)` (half-angle `atan ½`), its one seam
//! meridian on `−z`, against a partner tangent to `K`'s side from inside
//! at `(0.5, 1, 0)` (or, for the seam row, at `(0, 1, −0.5)` on the seam),
//! where the cone's form is indefinite on the partner's
//! tangent plane: the two sides cross there, a crossing tangency, and
//! their section is node-joined through it (C5). The section value lists
//! the node, with its four rays and which surface lies on its normal's
//! side in each sector, decided (`geom_brep::RulingRead::CrossingTurn`,
//! `geom_brep::RulingRead::CrossingSide`); the march carries its arcs to it
//! (`geom_brep::ssi::crossing`); and the join's node pass mints it in
//! both faces as it mints an equal cylinder pair's node
//! (`topo::boolean::node::mint_nodes`, `NodePair::Cone`). Before that
//! pass read cone faces, every run of the first row refused
//! `NodeUnbuilt { why: ConeCrossing }`.
//!
//! **The oracle reads no kernel code.** Each operand is a convex solid
//! with closed-form membership and volume ([`Convex`]); `|K ∩ B|` is the
//! integral of the chord each line along the partner's axis cuts in both
//! ([`meet_volume`], the midpoint rule over the partner's shadow, its
//! error read as the gap to the same rule at half the rings), and the
//! ops' volumes follow by inclusion–exclusion. A body that builds passes
//! tier 3, measures within its pad and four times that error of the
//! oracle, and answers `point_in_solid` as the operands' depths do. The
//! points are off the common tangent plane about the node, in each of the
//! four parts round it (in `K` alone, the partner alone, both, neither),
//! each operand's depth `10⁻³` or more clear of zero ([`about_node`]);
//! spread through each operand ([`Convex::inside`], which reaches a
//! partner's parts outside `K`); and over a `5³` grid. Every point is
//! answered, and each of the four parts holds an answered point about the
//! node. A run reads both the volume and the points before it fails, and
//! names each it misses.
//!
//! The partners, each in ∪, ∩ and ∖ with `K` first and second:
//!
//! - a rod of radius `0.2` along `z`, turned `0.6` and `π/3` toward `K`'s
//!   generator in its tangent plane (the last a crossing whose lines close
//!   on the generator), and the first two with `K`, both moved off every
//!   frame (turned `0.9` about `(1, 0.4, −0.7)`, moved by
//!   `(0.3, −0.2, 0.5)`): every run builds;
//! - the rod along `x` tangent on `K`'s seam at `(0, 1, −0.5)`: the seam
//!   touches the rod's wall at the node, and every run refuses that
//!   pierce, `CurvedPierceUnsupported`, a limit
//!   (`work/sectcone/a-cone-seam-through-a-crossing-tangency-touches-the-partner-unsettled.md`);
//! - a narrow cone of half-angle `0.2`, its apex two metres back along
//!   `−z` and its axis tilted toward `K`'s axis by its half-angle, its
//!   base past `K` (a cone × cone crossing): every run builds, but at ε
//!   `1e-6`, where every run escalates the ruling tangency;
//! - the rod along `z` tangent `10⁻³` inside `K`'s base rim, or `2·10⁻³`
//!   past it: every run builds at the default ε, and refuses at `1e-6` at
//!   the rim's pierce and at the least ε at the ruling tangency
//!   (`work/sectcone/a-crossing-near-a-cone-faces-rim-refuses-at-the-minted-edges-description.md`);
//! - a ball of radius `0.8` tangent inside (a cone × sphere crossing):
//!   the section refuses at the pose, `Pinched { kc_sphere_tangency }`,
//!   in every run
//!   (`work/sectcone/a-cone-sphere-tangency-beside-a-crossing-refuses-at-the-pose.md`);
//! - a ball on `K`'s axis, which the value reads elsewhere (coaxial) and
//!   whose door lists its circles on the value: the node pass reads no
//!   node of the pair and no desync, and every run builds.
//!
//! At the least ε the narrow cone's runs are pinned as at the default. The
//! rod at `π/3` escalates a ruling's cut in band before any march, in every
//! run, and is pinned to that ([`escalates_at_the_finest`]). The two moved
//! rods stand down there ([`stands_down_at_the_least_eps`]). The narrow
//! cone's two orders are two rows, so that each reads within a probe's
//! limit there.
//!
//! A refusal that names a broken kernel (`op_census::kernel_invariant`)
//! is red whatever the pin says.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{ball_poled_z, finished};
use sweep::{Revolution, revolve};
use topo::{AtRestBody, BooleanError};

use crate::common::op_census::{kernel_invariant, measure};
use crate::revolve_common::{axis_y, validated};

/// A convex solid with closed-form membership.
#[derive(Clone, Copy, Debug)]
enum Convex {
    Cone {
        apex: Point3<f64>,
        axis: Vec3<f64>,
        h: f64,
        alpha: f64,
    },
    Rod {
        centre: Point3<f64>,
        axis: Vec3<f64>,
        half: f64,
        r: f64,
    },
    Ball {
        centre: Point3<f64>,
        r: f64,
    },
}

impl Convex {
    fn depth(&self, p: Point3<f64>) -> f64 {
        match *self {
            Self::Cone {
                apex,
                axis,
                h,
                alpha,
            } => {
                let w = p - apex;
                let s = w.dot(axis);
                let rho = (w - axis * s).norm();
                ((s * alpha.tan() - rho) * alpha.cos()).min(h - s)
            }
            Self::Rod {
                centre,
                axis,
                half,
                r,
            } => {
                let w = p - centre;
                let s = w.dot(axis);
                (r - (w - axis * s).norm()).min(half - s.abs())
            }
            Self::Ball { centre, r } => r - (p - centre).norm(),
        }
    }

    fn volume(&self) -> f64 {
        match *self {
            Self::Cone { h, alpha, .. } => PI * (h * alpha.tan()).powi(2) * h / 3.0,
            Self::Rod { half, r, .. } => PI * r * r * 2.0 * half,
            Self::Ball { r, .. } => 4.0 * PI * r.powi(3) / 3.0,
        }
    }

    fn bound(&self) -> (Point3<f64>, f64) {
        match *self {
            Self::Cone {
                apex,
                axis,
                h,
                alpha,
            } => {
                let r = h * alpha.tan();
                (apex + axis * (0.5 * h), (0.5 * h).hypot(r))
            }
            Self::Rod {
                centre, half, r, ..
            } => (centre, half.hypot(r)),
            Self::Ball { centre, r } => (centre, r),
        }
    }

    /// A disk about a point, square to `d`, that the solid's shadow
    /// along `d` lies in: its own section where `d` is its axis.
    fn shadow(&self, d: Vec3<f64>) -> (Point3<f64>, f64) {
        match *self {
            Self::Rod {
                centre, axis, r, ..
            } if axis.cross(d).norm() < 1e-12 => (centre, r),
            Self::Cone {
                apex,
                axis,
                h,
                alpha,
            } if axis.cross(d).norm() < 1e-12 => (apex, h * alpha.tan()),
            _ => self.bound(),
        }
    }

    fn moved(self, m: &Affine3<f64>) -> Self {
        match self {
            Self::Cone {
                apex,
                axis,
                h,
                alpha,
            } => Self::Cone {
                apex: m.transform_point(apex),
                axis: m.transform_vec(axis),
                h,
                alpha,
            },
            Self::Rod {
                centre,
                axis,
                half,
                r,
            } => Self::Rod {
                centre: m.transform_point(centre),
                axis: m.transform_vec(axis),
                half,
                r,
            },
            Self::Ball { centre, r } => Self::Ball {
                centre: m.transform_point(centre),
                r,
            },
        }
    }

    /// Points inside the solid, spread through it: along its axis (a
    /// ball's three), each with four more `0.6` of the way out to its
    /// side. They put points in every part of a partner that `K` leaves
    /// out (a rod's two ends, a narrow cone's apex and base), which a
    /// coarse grid misses.
    fn inside(&self) -> Vec<Point3<f64>> {
        let spread = |c: Point3<f64>, axis: Vec3<f64>, out: f64| {
            let (e1, e2) = axis.orthonormal_basis();
            [c, c + e1 * out, c - e1 * out, c + e2 * out, c - e2 * out]
        };
        let steps = |lo: f64, hi: f64| (0..7).map(move |i| lo + (hi - lo) * f64::from(i) / 6.0);
        match *self {
            Self::Cone {
                apex,
                axis,
                h,
                alpha,
            } => steps(0.15 * h, 0.95 * h)
                .flat_map(|s| spread(apex + axis * s, axis, 0.6 * s * alpha.tan()))
                .collect(),
            Self::Rod {
                centre,
                axis,
                half,
                r,
            } => steps(-0.9 * half, 0.9 * half)
                .flat_map(|s| spread(centre + axis * s, axis, 0.6 * r))
                .collect(),
            Self::Ball { centre, r } => [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
                .into_iter()
                .flat_map(|axis| spread(centre, axis, 0.6 * r))
                .collect(),
        }
    }
}

/// How clear of zero both operands' depths stand at a point read as in
/// one of the four parts about the node ([`Among`]): ten times the
/// margin `point_in_solid`'s truth is held to.
const CLEAR: f64 = 10.0 * crate::common::solid_truth::MARGIN;

/// **Where a point stands among the two operands**: in `K` alone, the
/// partner alone, both or neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Among {
    KAlone,
    PartnerAlone,
    Both,
    Neither,
}

impl Among {
    const ALL: [Self; 4] = [Self::KAlone, Self::PartnerAlone, Self::Both, Self::Neither];

    /// `p`'s part, where both depths stand [`CLEAR`] of zero.
    fn of(k: &Convex, partner: &Convex, p: Point3<f64>) -> Option<Self> {
        let (dk, dp) = (k.depth(p), partner.depth(p));
        if dk.abs() < CLEAR || dp.abs() < CLEAR {
            return None;
        }
        Some(match (dk > 0.0, dp > 0.0) {
            (true, false) => Self::KAlone,
            (false, true) => Self::PartnerAlone,
            (true, true) => Self::Both,
            (false, false) => Self::Neither,
        })
    }
}

/// **Points about the node, off the common tangent plane, in each of
/// the four parts round it**: along each of `16` directions of the
/// tangent plane, `0.05` and `0.1` out, the depth below the plane at
/// which each operand's side lies there (bisected on its own depth), and
/// three points on that normal: short of both sides by half their gap
/// (in neither), between them (in the less curved alone: `K` in the
/// sectors where the partner bends away faster, the partner in the
/// others), and past both by half the gap (in both). Only points whose
/// two depths stand [`CLEAR`] of zero are kept ([`Among::of`]), so
/// those near a sector's bound, where the gap closes, give none.
fn about_node(
    k: &Convex,
    partner: &Convex,
    at: Point3<f64>,
    normal: Vec3<f64>,
) -> Vec<Point3<f64>> {
    let (t1, t2) = normal.orthonormal_basis();
    let mut out = Vec::new();
    for i in 0..24 {
        let phi = f64::from(i) * PI / 12.0 + 0.1;
        for t in [0.05, 0.1] {
            let foot = at + (t1 * phi.cos() + t2 * phi.sin()) * t;
            let below = |d: f64| foot - normal * d;
            // The depth below the plane at which `c`'s side lies over
            // `foot`: its depth is concave along the normal, at most zero
            // on the plane it is tangent to and positive at `t` below.
            let side = |c: &Convex| {
                let (mut lo, mut hi) = (0.0, t);
                if c.depth(below(hi)) <= 0.0 {
                    return None;
                }
                for _ in 0..80 {
                    let m = 0.5 * (lo + hi);
                    if c.depth(below(m)) > 0.0 {
                        hi = m;
                    } else {
                        lo = m;
                    }
                }
                Some(0.5 * (lo + hi))
            };
            let (Some(sk), Some(sp)) = (side(k), side(partner)) else {
                continue;
            };
            let (near, far) = (sk.min(sp), sk.max(sp));
            let half = 0.5 * (far - near);
            out.extend(
                [near - half, near + half, far + half]
                    .map(below)
                    .into_iter()
                    .filter(|&p| Among::of(k, partner, p).is_some()),
            );
        }
    }
    out
}

/// The length of the line `o + s·d` inside `{f > 0}` over `s ∈ [lo, hi]`,
/// `f` concave along it.
fn chord(f: &dyn Fn(f64) -> f64, lo: f64, hi: f64) -> f64 {
    let g = 0.5 * (5f64.sqrt() - 1.0);
    let (mut a, mut b) = (lo, hi);
    let (mut x1, mut x2) = (b - g * (b - a), a + g * (b - a));
    let (mut f1, mut f2) = (f(x1), f(x2));
    while b - a > 1e-12 {
        if f1 < f2 {
            a = x1;
            x1 = x2;
            f1 = f2;
            x2 = a + g * (b - a);
            f2 = f(x2);
        } else {
            b = x2;
            x2 = x1;
            f2 = f1;
            x1 = b - g * (b - a);
            f1 = f(x1);
        }
    }
    let top = 0.5 * (a + b);
    if f(top) <= 0.0 {
        return 0.0;
    }
    let root = |mut inside: f64, mut outside: f64| {
        if f(outside) > 0.0 {
            return outside;
        }
        while (outside - inside).abs() > 1e-13 {
            let m = 0.5 * (inside + outside);
            if f(m) > 0.0 {
                inside = m;
            } else {
                outside = m;
            }
        }
        0.5 * (inside + outside)
    };
    root(top, hi) - root(top, lo)
}

/// `|a ∩ b|` by lines along `d` over the disk about `b`'s bound, `n`
/// rings.
fn meet_volume(a: &Convex, b: &Convex, d: Vec3<f64>, n: usize) -> f64 {
    let (c, rad) = b.shadow(d);
    let reach = b.bound().1 + (b.bound().0 - c).norm();
    let (e1, e2) = d.orthonormal_basis();
    let (nr, nt) = (n, 2 * n);
    let (dr, dt) = (rad / nr as f64, 2.0 * PI / nt as f64);
    let mut v = 0.0;
    for i in 0..nr {
        let rho = (i as f64 + 0.5) * dr;
        for j in 0..nt {
            let t = (j as f64 + 0.5) * dt;
            let o = c + e1 * (rho * t.cos()) + e2 * (rho * t.sin());
            let f = |s: f64| {
                let p = o + d * s;
                a.depth(p).min(b.depth(p))
            };
            v += chord(&f, -reach, reach) * rho * dr * dt;
        }
    }
    v
}

fn align(from: Vec3<f64>, to: Vec3<f64>) -> Affine3<f64> {
    let (from, to) = (from.normalize(), to.normalize());
    let axis = from.cross(to);
    if axis.norm() < 1e-12 {
        if from.dot(to) > 0.0 {
            return Affine3::identity();
        }
        return Affine3::rotation_about_axis(Point3::origin(), from.orthonormal_basis().0, PI);
    }
    Affine3::rotation_about_axis(Point3::origin(), axis, from.dot(to).clamp(-1.0, 1.0).acos())
}

fn place(body: &AtRestBody<f64>, m: &Affine3<f64>, what: &str, tol: Tol) -> AtRestBody<f64> {
    finished(
        what,
        topo::transform_rigid(body, &geom_core::test_support::rigid(m, tol)).unwrap(),
        tol,
    )
}

/// A cone of apex `apex`, opening along `axis`, height `h`, half-angle
/// `alpha`, its seam turned by `spin` about its axis.
fn cone(
    apex: Point3<f64>,
    axis: Vec3<f64>,
    h: f64,
    alpha: f64,
    spin: f64,
    tol: Tol,
) -> (AtRestBody<f64>, Convex) {
    let tri = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(h * alpha.tan(), 0.0),
        Point2::new(0.0, h),
    ]);
    let body = revolve(&validated(vec![tri]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let m = Affine3::translation(apex - Point3::origin())
        * align(-Vec3::unit_y(), axis)
        * Affine3::translation(Vec3::new(0.0, -h, 0.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), spin);
    (
        place(&body, &m, "a cone", tol),
        Convex::Cone {
            apex,
            axis: axis.normalize(),
            h,
            alpha,
        },
    )
}

fn rod(
    centre: Point3<f64>,
    axis: Vec3<f64>,
    half: f64,
    r: f64,
    spin: f64,
    tol: Tol,
) -> (AtRestBody<f64>, Convex) {
    let rect = ProfileLoop::polygon([
        Point2::new(0.0, -half),
        Point2::new(r, -half),
        Point2::new(r, half),
        Point2::new(0.0, half),
    ]);
    let body = revolve(&validated(vec![rect]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let m = Affine3::translation(centre - Point3::origin())
        * align(Vec3::unit_y(), axis)
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), spin);
    (
        place(&body, &m, "a rod", tol),
        Convex::Rod {
            centre,
            axis: axis.normalize(),
            half,
            r,
        },
    )
}

/// `K`: apex `(0, 2, 0)`, base radius `1` at `y = 0` (half-angle
/// `atan ½`), its seam meridian turned onto `−z`.
fn k(tol: Tol) -> (AtRestBody<f64>, Convex) {
    cone(
        Point3::new(0.0, 2.0, 0.0),
        -Vec3::unit_y(),
        2.0,
        0.5f64.atan(),
        FRAC_PI_2,
        tol,
    )
}

/// The point of `K`'s side the partners are tangent at, its outward
/// normal, and the side's generator there (away from the apex).
fn tangency() -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    (
        Point3::new(0.5, 1.0, 0.0),
        Vec3::new(1.0, 0.5, 0.0).normalize(),
        Vec3::new(1.0, -2.0, 0.0).normalize(),
    )
}

/// A pose: `K` and its partner, each with its oracle solid, the line the
/// oracle integrates along, and the tangency with its normal.
struct Pose {
    k: (AtRestBody<f64>, Convex),
    other: (AtRestBody<f64>, Convex),
    along: Vec3<f64>,
    at: Point3<f64>,
    normal: Vec3<f64>,
    /// Whether the tangency is within [`CLEAR`]'s reach of a rim, or past
    /// it: a part round the node then holds no point that stands clear of
    /// both solids, and a build is held to the tiers, the volume and the
    /// other points.
    by_a_rim: bool,
}

/// A solid's depth, positive inside.
type Depth = dyn Fn(Point3<f64>) -> f64;

/// What each of a pose's six runs must do.
enum Want {
    /// Build the oracle's body.
    Builds,
    /// Refuse as the predicate reads, named.
    Refuses(&'static str, fn(&BooleanError) -> bool),
}

/// **The pin of the rod at `π/3` at the least ε**: the ruling sweep reads
/// a cut's sign in band (`[-3.9e-11, 3.3e-11]`), so every run refuses there
/// before any march
/// (`work/sectcone/a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band.md`).
/// At the default ε and `1e-6` the row builds.
fn escalates_at_the_finest(tol: Tol) -> Want {
    if tol.eps() <= test_utils::least_eps() {
        Want::Refuses("the ruling's cut escalated", |e| {
            e.escalated().is_some_and(|(_, diag)| {
                diag.predicate == geom_brep::RulingRead::CutStraddle.erased()
            })
        })
    } else {
        Want::Builds
    }
}

/// **Whether a moved rod's row stands down**: at the least ε its section
/// builds, and its first two runs of six take over 2,000 s there, the ∩
/// refusing `point_in_solid` at every point inside it
/// (`work/sectcone/the-moved-rods-meets-answer-no-point-within-them-at-the-least-eps.md`).
fn stands_down_at_the_least_eps(row: &str, tol: Tol) -> bool {
    let down = tol.eps() <= 1e-11;
    if down {
        test_utils::vacuity::stood_down(row, "every run's body, volume and points, at the least ε");
    }
    down
}

/// What `point_in_solid` answered at a run's points.
#[derive(Default)]
struct Answers {
    /// The points the truth reads clear of the boundary.
    asked: usize,
    /// The answered points in each part ([`Among::ALL`]): of all points,
    /// and of the first `near`, those about the node.
    among: [usize; 4],
    among_near: [usize; 4],
    /// Each answer the truth disagrees with, and each refusal.
    wrong: Vec<String>,
}

/// **`point_in_solid` of `body` at `points`, against `truth`** (the op's
/// depth), each answer counted by its part ([`Among::of`]); the first
/// `near` points are those about the node.
fn answers(
    body: &AtRestBody<f64>,
    truth: &dyn Fn(Point3<f64>) -> f64,
    (k, partner): (&Convex, &Convex),
    (points, near): (&[Point3<f64>], usize),
    tol: Tol,
) -> Answers {
    let band = geom_core::Band::linear(tol).unwrap();
    let mut out = Answers::default();
    for (i, &p) in points.iter().enumerate() {
        let d = truth(p);
        if d.abs() <= crate::common::solid_truth::MARGIN {
            continue;
        }
        out.asked += 1;
        match topo::point_in_solid(body, p, band, tol) {
            Ok(topo::SolidContainment::In) if d > 0.0 => {}
            Ok(topo::SolidContainment::Out) if d < 0.0 => {}
            got => {
                out.wrong.push(format!("at {p:?} (depth {d:e}) {got:?}"));
                continue;
            }
        }
        if let Some(part) = Among::of(k, partner, p) {
            let at = Among::ALL.iter().position(|&a| a == part).unwrap();
            out.among[at] += 1;
            if i < near {
                out.among_near[at] += 1;
            }
        }
    }
    out
}

/// **Every op in both orders of `pose`, each run as `want` says**: a
/// build held to the oracle (module docs), or the refusal named.
fn every_order(what: &str, pose: &Pose, want: &dyn Fn(&str, &str) -> Want, tol: Tol) {
    in_orders(what, pose, &["K first", "K second"], want, tol);
}

/// [`every_order`] over the orders `orders` names alone (`"K first"`,
/// `"K second"`).
fn in_orders(
    what: &str,
    pose: &Pose,
    orders: &[&str],
    want: &dyn Fn(&str, &str) -> Want,
    tol: Tol,
) {
    let (kc, oc) = (pose.k.1, pose.other.1);
    let fine = meet_volume(&kc, &oc, pose.along, 400);
    let error = (fine - meet_volume(&kc, &oc, pose.along, 200)).abs();
    let mut points = about_node(&kc, &oc, pose.at, pose.normal);
    // The points about the node in each part, which a build's check
    // holds to at least two: the point check tells the node's sectors
    // apart only where each part holds some.
    let about = points.len();
    let near = Among::ALL.map(|part| {
        points
            .iter()
            .filter(|&&p| Among::of(&kc, &oc, p) == Some(part))
            .count()
    });
    points.extend(kc.inside());
    points.extend(oc.inside());
    let ((ca, ra), (cb, rb)) = (kc.bound(), oc.bound());
    let r = ra.max(rb);
    let (lo, hi) = (
        Point3::new(ca.x.min(cb.x), ca.y.min(cb.y), ca.z.min(cb.z)) - Vec3::new(r, r, r),
        Point3::new(ca.x.max(cb.x), ca.y.max(cb.y), ca.z.max(cb.z)) + Vec3::new(r, r, r),
    );
    points.extend(crate::common::solid_truth::grid(lo, hi, 5));
    for (name, (a, ac), (b, bc)) in [
        ("K first", (&pose.k.0, kc), (&pose.other.0, oc)),
        ("K second", (&pose.other.0, oc), (&pose.k.0, kc)),
    ] {
        if !orders.contains(&name) {
            continue;
        }
        for (op, run) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
        ] {
            let label = format!("{what}, {name}, {op}");
            let (v_want, truth): (f64, Box<Depth>) = match op {
                "∪" => (
                    ac.volume() + bc.volume() - fine,
                    Box::new(move |p| ac.depth(p).max(bc.depth(p))),
                ),
                "∩" => (fine, Box::new(move |p| ac.depth(p).min(bc.depth(p)))),
                _ => (
                    ac.volume() - fine,
                    Box::new(move |p| ac.depth(p).min(-bc.depth(p))),
                ),
            };
            match (want(name, op), run) {
                (_, Err(e)) if kernel_invariant(&e) => panic!("{label}: a defect: {e:?}"),
                (Want::Builds, Ok(res)) => {
                    let body = &res
                        .body()
                        .unwrap_or_else(|| panic!("{label}: no material"))
                        .body;
                    topo::validate_geometric(body, tol)
                        .unwrap_or_else(|e| panic!("{label}: tier 3: {e:?}"));
                    let (v, pad) = measure(&label, body);
                    println!(
                        "[oracle] {label}: V = {v} ± {pad:e}, the chords give {v_want} ± \
                         {error:e}"
                    );
                    assert!(
                        pose.by_a_rim || near.iter().all(|&n| n >= 2),
                        "{label}: the points about the node by part {near:?}"
                    );
                    // Both checks are read before either fails the run,
                    // so a wrong body says which of them it meets.
                    let volume_off = (v - v_want).abs() > pad + 4.0 * error;
                    let got = answers(body, &*truth, (&kc, &oc), (&points, about), tol);
                    println!(
                        "[oracle] {label}: {} points asked, answered by part (K alone, the \
                         partner alone, both, neither) {:?}, about the node {:?} of {near:?}; \
                         {} wrong",
                        got.asked,
                        got.among,
                        got.among_near,
                        got.wrong.len()
                    );
                    assert!(
                        !volume_off && got.wrong.is_empty(),
                        "{label}: V = {v} ± {pad:e}, the chords give {v_want} ± {error:e} \
                         (off: {volume_off}); {} of {} points wrong: {:?}",
                        got.wrong.len(),
                        got.asked,
                        &got.wrong[..got.wrong.len().min(6)]
                    );
                    assert!(
                        pose.by_a_rim || got.among_near.iter().all(|&n| n > 0),
                        "{label}: a part about the node holds no answered point: {:?}",
                        got.among_near
                    );
                }
                (Want::Builds, Err(e)) => panic!("{label}: refused {e:?}"),
                (Want::Refuses(named, _), Ok(_)) => panic!("{label}: built, not {named}"),
                (Want::Refuses(named, is), Err(e)) => {
                    assert!(is(&e), "{label}: {e:?}, not {named}");
                }
            }
        }
    }
}

/// The tangency, `K`'s outward normal there, and the generator.
fn rod_pose(theta: f64, motion: Option<Affine3<f64>>, tol: Tol) -> Pose {
    let (q, n, g) = tangency();
    let axis = Vec3::unit_z() * theta.cos() + g * theta.sin();
    let r = 0.2;
    let (kb, kc) = k(tol);
    let (rb, rc) = rod(q - n * r, axis, 1.0, r, 2.5, tol);
    let m = motion.unwrap_or_else(Affine3::identity);
    Pose {
        k: (place(&kb, &m, "K moved", tol), kc.moved(&m)),
        other: (place(&rb, &m, "the rod moved", tol), rc.moved(&m)),
        along: m.transform_vec(axis),
        at: m.transform_point(q),
        normal: m.transform_vec(n),
        by_a_rim: false,
    }
}

/// **The rod along `z` tangent to `K`'s side `10⁻³` inside its base
/// rim** (`past = −10⁻³`), or `past` beyond it on the side produced: the
/// tangency at axial distance `2 + past` from the apex, the rod of radius
/// `0.2` from inside, which runs past the base plane.
fn rim_pose(past: f64, tol: Tol) -> Pose {
    let (_, n, _) = tangency();
    let s = 2.0 + past;
    let q = Point3::new(0.0, 2.0, 0.0) - Vec3::unit_y() * s + Vec3::unit_x() * (0.5 * s);
    let r = 0.2;
    Pose {
        k: k(tol),
        other: rod(q - n * r, Vec3::unit_z(), 1.0, r, 2.5, tol),
        along: Vec3::unit_z(),
        at: q,
        normal: n,
        by_a_rim: true,
    }
}

/// The motion off every frame: turned `0.9` about `(1, 0.4, −0.7)`, then
/// moved by `(0.3, −0.2, 0.5)`.
fn off_frame() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.4, -0.7), 0.9)
}

/// **A thin rod thirty `ε` off the tangency, turned in the tangent plane,
/// builds every op**, each body past tier 3 and of the oracle's volume.
#[test]
fn a_thin_rod_beside_the_tangency_builds() {
    // Pinned red at the least ε, where the union's cone and cylinder section runs
    // out of its ruling's cells, as since LATHE PR 10976 landed it
    // (`work/lathe/a-thin-rod-beside-a-cones-tangency-runs-out-of-ruling-cells-at-the-least-eps.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a thin rod beside the tangency",
        &["GermSectionUnbuilt", "ruling_cells"],
        a_thin_rod_beside_the_tangency_builds_row,
    );
}

/// The row [`a_thin_rod_beside_the_tangency_builds`] runs, under its pin.
fn a_thin_rod_beside_the_tangency_builds_row() {
    let tol = Tol::witness();
    let (q, n, g) = tangency();
    let (theta, r) = (0.6_f64, 0.05);
    let axis = Vec3::unit_z() * theta.cos() + g * theta.sin();
    let (kb, kc) = k(tol);
    let (rb, rc) = rod(q - n * (r + 30.0 * tol.eps()), axis, 1.0, r, 2.5, tol);
    let fine = meet_volume(&kc, &rc, axis, 400);
    let error = (fine - meet_volume(&kc, &rc, axis, 200)).abs();
    for (op, run, want) in [
        (
            "∪",
            topo::union(&kb, &rb, tol),
            kc.volume() + rc.volume() - fine,
        ),
        ("∩", topo::intersect(&kb, &rb, tol), fine),
        ("∖", topo::subtract(&kb, &rb, tol), kc.volume() - fine),
    ] {
        let made = run.unwrap_or_else(|e| panic!("{op}: {e:?}"));
        let body = &made.body().unwrap_or_else(|| panic!("{op}: empty")).body;
        topo::validate_geometric(body, tol).unwrap_or_else(|e| panic!("{op}: tier 3: {e:?}"));
        let (v, pad) = measure(op, body);
        assert!(
            (v - want).abs() <= pad + 4.0 * error,
            "{op}: {v} ± {pad:e} against {want} ± {error:e}"
        );
    }
}

/// **A rod crossing `K`'s side along `z` builds every op in either
/// order**, held to the oracle. Was `NodeUnbuilt { ConeCrossing }` in
/// every run.
#[test]
fn a_rod_crossing_a_cones_side_builds_in_every_order() {
    let tol = Tol::witness();
    every_order(
        "the rod along z",
        &rod_pose(0.0, None, tol),
        &|_, _| Want::Builds,
        tol,
    );
}

/// **The rod turned `0.6` toward the generator in `K`'s tangent plane
/// builds every op in either order**: the crossing's lines no longer
/// square to the cone's frame, at every ε.
#[test]
fn a_rod_turned_in_the_tangent_plane_builds_in_every_order() {
    let tol = Tol::witness();
    every_order(
        "the rod at 0.6",
        &rod_pose(0.6, None, tol),
        &|_, _| Want::Builds,
        tol,
    );
}

/// **The rod at `π/3` to `z`, its crossing's lines closing on the
/// generator, builds every op in either order**; at the least ε its section
/// escalates a ruling's cut ([`escalates_at_the_finest`]).
#[test]
fn a_rod_near_the_generator_builds_in_every_order() {
    // Pinned red at the least ε since LATHE PR 10976 (a leaned extrusion's wall
    // combines with round holes and the rest): the union's join finds a marched
    // arc ending on another ray than its tube's last box
    // (`work/lathe/the-rod-near-a-cones-generator-desyncs-its-join-at-the-least-eps-since-the-leaned-wall.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "the rod near the generator",
        &[
            "JoinDesync",
            "a marched arc's end names another ray than its tube's last box's sector",
        ],
        a_rod_near_the_generator_builds_in_every_order_row,
    );
}

/// The row [`a_rod_near_the_generator_builds_in_every_order`] runs, under its pin.
fn a_rod_near_the_generator_builds_in_every_order_row() {
    let tol = Tol::witness();
    every_order(
        "the rod at 60°",
        &rod_pose(FRAC_PI_3, None, tol),
        &|_, _| escalates_at_the_finest(tol),
        tol,
    );
}

/// **The rod along `z` and `K`, both moved off every frame (an oblique
/// axis, the apex moved), build every op in either order**; not asked at
/// the least ε ([`stands_down_at_the_least_eps`]).
#[test]
fn a_moved_rod_crossing_a_moved_cones_side_builds_in_every_order() {
    let tol = Tol::witness();
    if stands_down_at_the_least_eps(
        "a_moved_rod_crossing_a_moved_cones_side_builds_in_every_order",
        tol,
    ) {
        return;
    }
    every_order(
        "the moved rod along z",
        &rod_pose(0.0, Some(off_frame()), tol),
        &|_, _| Want::Builds,
        tol,
    );
}

/// **The rod turned `0.6`, both moved off every frame, builds every op
/// in either order**; not asked at the least ε
/// ([`stands_down_at_the_least_eps`]).
#[test]
fn a_moved_turned_rod_crossing_a_moved_cones_side_builds_in_every_order() {
    let tol = Tol::witness();
    if stands_down_at_the_least_eps(
        "a_moved_turned_rod_crossing_a_moved_cones_side_builds_in_every_order",
        tol,
    ) {
        return;
    }
    every_order(
        "the moved rod at 0.6",
        &rod_pose(0.6, Some(off_frame()), tol),
        &|_, _| Want::Builds,
        tol,
    );
}

/// **The rod along `x` tangent on `K`'s seam at `(0, 1, −0.5)` refuses
/// at the seam's pierce in every run**: the crossing lies on `K`'s seam
/// edge, a generator in the rod's tangent plane there, so the seam
/// touches the rod's wall at the node and the pierce of a curved face
/// refuses it, `CurvedPierceUnsupported` naming `K`'s operand and the
/// seam, a limit, before the node pass
/// (`work/sectcone/a-cone-seam-through-a-crossing-tangency-touches-the-partner-unsettled.md`).
#[test]
fn a_rod_crossing_the_cones_side_on_its_seam_refuses_its_seams_touch_in_every_order() {
    let tol = Tol::witness();
    let (q, n) = (
        Point3::new(0.0, 1.0, -0.5),
        Vec3::new(0.0, 0.5, -1.0).normalize(),
    );
    let pose = Pose {
        k: k(tol),
        other: rod(q - n * 0.2, Vec3::unit_x(), 1.0, 0.2, 2.5, tol),
        along: Vec3::unit_x(),
        at: q,
        normal: n,
        by_a_rim: false,
    };
    every_order(
        "the rod on the seam",
        &pose,
        &|name, _| {
            if name == "K first" {
                Want::Refuses("the seam's pierce, K as A", |e| {
                    matches!(
                        e,
                        BooleanError::CurvedPierceUnsupported {
                            operand: topo::Operand::A,
                            ..
                        }
                    )
                })
            } else {
                Want::Refuses("the seam's pierce, K as B", |e| {
                    matches!(
                        e,
                        BooleanError::CurvedPierceUnsupported {
                            operand: topo::Operand::B,
                            ..
                        }
                    )
                })
            }
        },
        tol,
    );
}

/// **The rod along `z` tangent to `K`'s side by its base rim builds in every
/// run at the default ε** ([`rim_pose`]), `10⁻³` inside the rim and `2·10⁻³`
/// past it. The walls cross at a sine of `6·10⁻³` where a chord of the marched
/// section meets the rim, so a curve near both walls can stand far from where
/// they meet. Red as a refusal at the chord's end where the march's samples are
/// not halved until the fit's cubic follows the section between them.
///
/// At `1e-6` it refuses at the base rim's pierce of the rod's wall
/// (`CurvedPierceEscalated { conic_quadric_sub_side }`, naming `K`'s
/// operand), or past the rim at the side it leaves the wall on; at the least ε
/// at the ruling sweep's tangency
/// (`work/sectcone/a-crossing-near-a-cone-faces-rim-refuses-at-the-minted-edges-description.md`).
#[test]
fn a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
    // Pinned red at the least ε, as since SECT PR 11224 landed it: the union's join
    // finds a marched arc ending on another ray than its tube's last box, a defect,
    // where the doc above expects a refusal at the ruling sweep's tangency
    // (`work/sect/the-rod-by-a-cones-base-rim-desyncs-its-join-at-the-least-eps-since-fitted-spans.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "the rod by the cone's base rim",
        &[
            "the rod inside the base rim",
            "JoinDesync",
            "a marched arc's end names another ray than its tube's last box's sector",
        ],
        a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band_row,
    );
}

/// The row [`a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band`] runs, under its pin.
fn a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band_row() {
    let tol = Tol::witness();
    for (what, past) in [
        ("the rod inside the base rim", -1e-3),
        ("the rod past the base rim", 2e-3),
    ] {
        every_order(
            what,
            &rim_pose(past, tol),
            &|name, _| rim_runs(name, past, tol),
            tol,
        );
    }
}

/// What each of the rim pose's runs refuses ([`rim_pose`]).
fn rim_runs(name: &str, past: f64, tol: Tol) -> Want {
    if tol.eps() >= 1e-6 && past > 0.0 {
        Want::Refuses("which side the base rim leaves the rod's wall on", |e| {
            e.escalated().is_some_and(|(_, diag)| {
                diag.predicate == topo::BoundSideRead::SectorSideCurved.erased()
            })
        })
    } else if tol.eps() >= 1e-6 {
        if name == "K first" {
            Want::Refuses("the base rim's pierce, K as A", |e| {
                matches!(
                    e,
                    BooleanError::CurvedPierceEscalated { operand: topo::Operand::A, asked: diag, .. } if diag.predicate == geom_brep::ConicQuadricRead::SubSide.erased()
                )
            })
        } else {
            Want::Refuses("the base rim's pierce, K as B", |e| {
                matches!(
                    e,
                    BooleanError::CurvedPierceEscalated { operand: topo::Operand::B, asked: diag, .. } if diag.predicate == geom_brep::ConicQuadricRead::SubSide.erased()
                )
            })
        }
    } else if tol.eps() <= test_utils::least_eps() {
        Want::Refuses("the ruling tangency escalated", |e| {
            e.escalated()
                .is_some_and(|(_, diag)| diag.predicate == geom_brep::RulingRead::Tangency.erased())
        })
    } else {
        Want::Builds
    }
}

/// **A narrow cone crossing `K`'s side, a cone × cone crossing**:
/// half-angle `0.2`, apex `(0.5, 1, −2)`, its axis
/// `cos 0.2·ẑ − sin 0.2·n̂` (`n̂` `K`'s outward normal at the tangency),
/// so its generator through the tangency runs along `z`, and height
/// `3.3`, its base plane past `K` (at `z ≥ 1.1`) so no flat face cuts
/// either cone along an open conic. Its runs in `orders`, each as
/// [`narrow_cone_runs`] says.
fn narrow_cone(orders: &[&str]) {
    let tol = Tol::witness();
    let (q, n, _) = tangency();
    let beta = 0.2_f64;
    let axis = Vec3::unit_z() * beta.cos() - n * beta.sin();
    let pose = Pose {
        k: k(tol),
        other: cone(q - Vec3::unit_z() * 2.0, axis, 3.3, beta, 2.5, tol),
        along: axis,
        at: q,
        normal: n,
        by_a_rim: false,
    };
    in_orders(
        "the narrow cone",
        &pose,
        orders,
        &|_, _| narrow_cone_runs(tol),
        tol,
    );
}

/// **What the narrow cone's runs do**: every run builds, but at ε `1e-6`
/// the section escalates its ruling tangency before any march, in every
/// run
/// (`work/sectcone/a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band.md`).
fn narrow_cone_runs(tol: Tol) -> Want {
    if tol.eps() >= 1e-6 {
        Want::Refuses("the ruling tangency escalated", |e| {
            e.escalated()
                .is_some_and(|(_, diag)| diag.predicate == geom_brep::RulingRead::Tangency.erased())
        })
    } else {
        Want::Builds
    }
}

/// **The narrow cone with `K` first builds every op** ([`narrow_cone`]);
/// at ε `1e-6` every run escalates its ruling tangency.
#[test]
fn a_narrow_cone_crossing_the_cones_side_builds_with_k_first() {
    narrow_cone(&["K first"]);
}

/// **The narrow cone with `K` second builds every op** ([`narrow_cone`]);
/// at ε `1e-6` every run escalates its ruling tangency.
#[test]
fn a_narrow_cone_crossing_the_cones_side_builds_with_k_second() {
    narrow_cone(&["K second"]);
}

/// **A ball crossing `K`'s side, a cone × sphere crossing, refuses at
/// the pose in every run**: radius `0.8` (past the side's curvature radius
/// across, `0.56` there), tangent inside. The pose reads the foot
/// tangency decided `Zero` beside the other line and refuses `Pinched`
/// before any crossing is listed
/// (`work/sectcone/a-cone-sphere-tangency-beside-a-crossing-refuses-at-the-pose.md`).
#[test]
fn a_ball_crossing_the_cones_side_refuses_at_its_pose_in_every_order() {
    let tol = Tol::witness();
    let (q, n, _) = tangency();
    let (centre, r) = (q - n * 0.8, 0.8);
    let pose = Pose {
        k: k(tol),
        other: (
            finished(
                "the ball",
                ball_poled_z(r, centre - Point3::origin(), tol),
                tol,
            ),
            Convex::Ball { centre, r },
        ),
        along: Vec3::unit_z(),
        at: q,
        normal: n,
        by_a_rim: false,
    };
    every_order(
        "the crossing ball",
        &pose,
        &|_, _| {
            Want::Refuses("Pinched at the pose", |e| {
                matches!(
                    e,
                    BooleanError::GermSectionUnbuilt {
                        why: topo::SectionUnbuilt::Refused(geom_brep::SectionError::Pinched {
                            predicate
                        }),
                        ..
                    } if *predicate == geom_brep::ConeDecision::SphereTangency.erased())
            })
        },
        tol,
    );
}

/// **A ball on `K`'s axis, whose pair the value reads elsewhere, is no
/// node pair's desync, and builds**: radius `0.7` about `(0, 0.8, 0)`,
/// cutting `K`'s side in two circles, clear of its apex and base. The
/// pair's door lists the circles on the value
/// (`geom_brep::ClosedDoor::on_the_value`), the section table holds them,
/// the node pass reads no node of theirs and goes on, and every run builds,
/// held to the oracle about a point of the lower circle, its normal the
/// bisector of the two walls' there. Was `GermFrameUnsupported` in every
/// run while the table held nothing for the pair
/// (`work/sectcone/the-cone-poses-read-elsewhere-have-no-germ-frame.md`).
#[test]
fn a_ball_on_the_cones_axis_builds_in_every_order() {
    let tol = Tol::witness();
    let (centre, r) = (Point3::new(0.0, 0.8, 0.0), 0.7);
    // `K`'s lower circle: the station `h` from the apex down the axis
    // where `(h − 1.2)² + (h/2)² = r²`, its radius `h/2`.
    let (s, c) = (5.0_f64.sqrt().recip(), 2.0 / 5.0_f64.sqrt());
    let h = 1.2 * c * c + c * (r * r - 1.44 * s * s).sqrt();
    let at = Point3::new(0.0, 2.0 - h, 0.5 * h);
    let on_k = Vec3::new(0.0, s, c);
    let on_ball = (at - centre) / r;
    let pose = Pose {
        k: k(tol),
        other: (
            finished(
                "the ball",
                ball_poled_z(r, centre - Point3::origin(), tol),
                tol,
            ),
            Convex::Ball { centre, r },
        ),
        along: Vec3::unit_z(),
        at,
        normal: (on_k + on_ball).normalize(),
        by_a_rim: false,
    };
    every_order("the coaxial ball", &pose, &|_, _| Want::Builds, tol);
}

#[cfg(test)]
#[allow(non_snake_case)]
mod lane_mut {
    #[test]
    fn mut__none__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__cone_ruled_operation__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band()
    {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__cone_sphere_ball__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__cover_as_ball__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__apex_regardless__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__no_window_sweep__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__march_no_window__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__coverage_no_window__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__node_keeps_window__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__window_both_ends__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__stance_by_nearest__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__near_halved__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__hi_dropped__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn mut__lo_dropped__a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
}
