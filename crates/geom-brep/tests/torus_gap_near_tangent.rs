//! **The critical gap beside its tangencies** (`geom_brep::pair_section`'s
//! `gap`): a cylinder, a torus or a cone laid so that one critical value
//! of its spine distance stands a drawn distance from tangency, from well
//! inside the zero band to a few times past the band, at three tolerances
//! and as far as 100 m from the world origin. The pipe laid nearly along
//! the core's tangent is among them: there the slope of the squared
//! distance is smallest beside the lengths it is read from.
//!
//! The truth is each pose's own, worked on the numbers it stores in
//! double-double arithmetic (`crate::shared::spine_gap`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/pair_section/gap.rs",
    "crates/geom-brep/src/pair_section/torus.rs",
    "crates/geom-brep/src/pair_section/cone_torus.rs",
    "crates/geom-brep/tests/shared/"
];

use crate::shared::spine_gap::Truth;
use core::f64::consts::TAU;
use geom::Surface;
use geom_brep::{
    ConeTorusPose, ConeTorusRefusal, CylinderTorusPose, KtStance, TorusGap, TorusPoseRefusal,
    TorusQuestion, TorusTorusPose,
};
use geom_core::{Band, Point3, Tol, Vec3};
use test_utils::fuzz;

/// How far past the band's outer edge every gap is decided, as a multiple
/// of it.
const DECIDED_PAST: f64 = 1.01;

// ---------------------------------------------------------------------
// The poses
// ---------------------------------------------------------------------

fn unit_vector(g: &mut fuzz::Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0));
        let n = v.norm();
        if n > 0.1 && n < 1.0 {
            break v * (1.0 / n);
        }
    }
}

/// A unit vector square to `n`, otherwise random.
fn square_to(g: &mut fuzz::Rng, n: Vec3<f64>) -> Vec3<f64> {
    loop {
        let v = unit_vector(g);
        let w = v - n * v.dot(n);
        if w.norm() > 0.3 {
            break w.normalize();
        }
    }
}

/// `x` turned about the unit `axis` it is square to.
fn turned(x: Vec3<f64>, axis: Vec3<f64>, angle: f64) -> Vec3<f64> {
    x * angle.cos() + axis.cross(x) * angle.sin()
}

struct Pose {
    torus: Surface<f64>,
    partner: Surface<f64>,
    /// The core angle the pose is laid about.
    near: f64,
    what: String,
}

/// **A pose whose spine distance has a critical value `off` from a
/// level**, before its numbers round. At a drawn core point the offset to
/// the partner's spine is laid square to both spines, which makes it
/// critical, and the partner's radius (the torus's own, against a cone) is
/// set `off` from the level it would be tangent at. `None` where the drawn
/// sizes leave no radius.
fn pose(g: &mut fuzz::Rng, kind: usize, far: f64, off: f64) -> Option<Pose> {
    let tol = Tol::witness();
    let big = g.log_uniform(0.1, 30.0);
    let r = big * g.log_uniform(0.02, 0.6);
    let axis = unit_vector(g);
    let u_ref = square_to(g, axis);
    let center = Point3::new(0.0, 0.0, 0.0) + unit_vector(g) * far;
    let near = g.range(0.0, TAU);
    let v = axis.cross(u_ref);
    let radial = u_ref * near.cos() + v * near.sin();
    let tangent = v * near.cos() - u_ref * near.sin();
    let q = center + radial * big;
    let offset = turned(radial, tangent, g.range(0.0, TAU));
    // A partner nearly along the core's tangent, as often as any other.
    let tilt = if g.unit() < 0.5 {
        g.log_uniform(1e-7, 0.1)
    } else {
        g.range(0.1, 1.5)
    };
    let along = turned(tangent, offset, if g.unit() < 0.5 { tilt } else { -tilt });
    // The offset's length: as a tube on a tube leaves it, or any.
    let d = if g.unit() < 0.5 {
        r * g.log_uniform(1e-4, 1.0)
    } else {
        big * g.log_uniform(0.02, 1.5)
    };
    let foot = q + offset * d;
    let level = d + off;
    let ring = |big: f64, r: f64| geom::RingTorus::fixture(big, r, tol);
    let seat = |g: &mut fuzz::Rng, o, a| geom::Frame::new(o, a, square_to(g, a));
    // The partner's radius that puts one level there.
    let outer = |g: &mut fuzz::Rng| [level - r, r - level, r + level][g.below(3)];
    let (minor, partner) = match kind {
        0 => {
            let rc = outer(g);
            if rc < 1e-3 * big {
                return None;
            }
            let o = foot + along * g.range(-1.0, 1.0) * big;
            let partner = Surface::Cylinder {
                frame: seat(g, o, along),
                radius: geom::Radius::fixture(rc, tol),
            };
            (r, partner)
        }
        1 => {
            let rc = outer(g);
            let big2 = big * g.log_uniform(0.2, 5.0);
            if rc < 1e-3 * big || rc > 0.9 * big2 {
                return None;
            }
            let inward = turned(offset, along, g.range(0.0, TAU));
            let partner = Surface::Torus {
                frame: seat(g, foot + inward * big2, inward.cross(along)),
                ring: ring(big2, rc),
            };
            (r, partner)
        }
        _ => {
            if level < 1e-3 * big || level > 0.9 * big {
                return None;
            }
            let half_angle = g.range(0.15, 1.4);
            let (s, c) = half_angle.sin_cos();
            let slant = big * g.log_uniform(0.05, 3.0);
            // The offset is the cone's normal at the foot, out of either
            // side of the wall.
            let out = if g.unit() < 0.5 { offset } else { -offset };
            let partner = Surface::Cone {
                frame: seat(g, foot - along * slant, along * c - out * s),
                half_angle: geom::HalfAngle::fixture(half_angle),
            };
            (level, partner)
        }
    };
    let torus = Surface::Torus {
        frame: geom::Frame::new(center, axis, u_ref),
        ring: ring(big, minor),
    };
    let what = format!("kind {kind}, {far} m out, tilt {tilt:e}: {torus:?}, {partner:?}");
    Some(Pose {
        torus,
        partner,
        near,
        what,
    })
}

/// `Some(true)` tangent, `Some(false)` transverse, `None` undecided or
/// not a sweep's to read.
fn read(pose: &Pose, band: Band) -> Option<Option<bool>> {
    let of = |gap: TorusGap<f64>| Some(Some(matches!(gap, TorusGap::Tangent { .. })));
    let refused = |e: TorusPoseRefusal| match e {
        TorusPoseRefusal::Undecided {
            question: TorusQuestion::Gap,
            ..
        } => Some(None),
        // Refused before the gap is asked.
        _ => None,
    };
    let (t, p) = (&pose.torus, &pose.partner);
    match p {
        Surface::Cylinder { .. } => CylinderTorusPose::decide(p, t, band)
            .unwrap()
            .map_or_else(refused, |x| of(x.gap())),
        Surface::Torus { .. } => TorusTorusPose::decide(t, p, band)
            .unwrap()
            .map_or_else(refused, |x| of(x.gap())),
        _ => ConeTorusPose::decide(p, t, band).unwrap().map_or_else(
            |e| match e {
                ConeTorusRefusal::Undecided { diag, .. }
                    if diag
                        .predicate
                        .is_some_and(|p| p.starts_with("kt_critical_gap")) =>
                {
                    Some(None)
                }
                _ => None,
            },
            |x| match x.stance() {
                KtStance::Apart(gap) => of(gap),
                _ => None,
            },
        ),
    }
}

/// **No pose is decided on a side its true gap contradicts, and none is
/// left undecided clear of the band.** A tangent reading's gap is within
/// the zero band, and a transverse one's past the band's outer edge, each
/// to the last digit: the sweep reads enclosures, so rounding buys it no
/// allowance. A gap past [`DECIDED_PAST`] of the outer edge is decided. One
/// inside the zero band may be undecided: a turn is read only where the
/// slope clears the band on both sides of it.
///
/// Mutants: a slope's sign read off the middle of its enclosure (a wrong
/// side), the partner's offset taken from the world origin (undecided 100 m
/// out at ε 1e-12).
#[test]
fn no_pose_beside_a_tangency_reads_a_side_its_gap_contradicts() {
    let mut g = fuzz::start("torus_gap_near_tangent");
    let mut tally = [[0usize; 3]; 3];
    let mut worst = 0.0f64;
    for k in 0..fuzz::scaled(90) {
        let kind = k % 3;
        let eps = [1e-6, 1e-9, 1e-12][(k / 3) % 3];
        let band = Band::linear_at(Tol::witness(), eps).unwrap();
        let far = if g.unit() < 0.5 { 0.0 } else { 100.0 };
        let off = g.log_uniform(1e-2 * band.zero(), 30.0 * band.escalate())
            * if g.unit() < 0.5 { 1.0 } else { -1.0 };
        let Some(pose) = pose(&mut g, kind, far, off) else {
            continue;
        };
        let Some(got) = read(&pose, band) else {
            continue;
        };
        let gap = Truth::of(&pose.torus, &pose.partner).gap(pose.near);
        let said = || {
            format!(
                "pose {k} at ε {eps:e}, laid {off:e} off, its true gap {gap:e}, read {got:?}: {}; {}",
                pose.what,
                fuzz::replay()
            )
        };
        match got {
            Some(true) => assert!(gap <= band.zero(), "{}", said()),
            Some(false) => assert!(gap >= band.escalate(), "{}", said()),
            None => {
                worst = worst.max(gap / band.escalate());
                assert!(gap < DECIDED_PAST * band.escalate(), "{}", said());
            }
        }
        tally[kind][match got {
            Some(true) => 0,
            Some(false) => 1,
            None => 2,
        }] += 1;
    }
    println!(
        "[beside a tangency] tangent, transverse, undecided, by kind: {tally:?}; the farthest \
         undecided gap {worst:.4} of the band's outer edge"
    );
}
