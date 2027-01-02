//! Rows of a crossing tangency's closed form
//! ([`RuledCone::crossing`]) on pairs built from the tangent plane they
//! share: each surface stands on its own ruling through one point of the
//! plane, so the crossing is known before anything is read.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Decide, Dual64, Point3, Vec3};

use super::{Form, FormKind, RuledCone, RulingRead};
use crate::{ExtentBall, SectionError};

/// The ruled cone's partner.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Partner {
    Cylinder,
    Cone,
}

/// A tangent pair: the angle between the two rulings in the plane, and
/// which side of it the partner stands on (`+1` the ruled cone's own).
#[derive(Clone, Copy, Debug)]
struct Pair {
    partner: Partner,
    between: f64,
    side: f64,
    /// How far the partner is moved off the plane along its normal.
    gap: f64,
}

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The pair at `p`, on which every length and angle of it depends: the
/// ruled cone against its partner, the point their rulings share, and the
/// ruling angle there.
fn pair<T: Decide>(pair: Pair, p: T) -> (RuledCone<T>, Point3<T>, f64) {
    let of = T::from_f64;
    // The plane's frame, turned by `p` about two axes.
    let (s1, c1) = (of(0.4) + p).sin_cos();
    let (s2, c2) = (of(1.1) - p * of(0.7)).sin_cos();
    let n = Vec3::new(s1 * c2, s1 * s2, c1);
    let h = Vec3::new(c1 * c2, c1 * s2, T::zero() - s1);
    let k = n.cross(h);
    let x = Point3::new(of(0.3) + p, of(-0.2), of(0.5) - p * of(2.0));
    let (sin, cos) = (of(0.6) + p * of(0.3)).sin_cos();
    let slope = geom::ConeSlope::fixture_half_angle(of(0.5) - p * of(0.2));
    let (sin2, cos2) = slope.sin_cos();
    let (sw, cw) = (of(pair.between) + p * of(0.1 * pair.between)).sin_cos();
    let across = h * cw + k * sw;
    let axis = h * cos - n * sin;
    let apex = x - h * (of(1.3) + p);
    let onto = x + n * of(pair.gap);
    let side = of(pair.side);
    let partner = match pair.partner {
        Partner::Cylinder => {
            let r = of(0.45) + p * of(0.4);
            Form {
                at: onto - n * (side * r) + across * of(0.8),
                d: across,
                kappa: T::one(),
                beta: T::zero() - T::one(),
                lambda: T::zero(),
                kind: FormKind::Cylinder(r),
            }
        }
        Partner::Cone => {
            let apex = onto - across * (of(0.9) - p);
            let d = across * cos2 - n * (side * sin2);
            // About a circle of its own, half its apex's distance on.
            let h = of(0.4);
            let rho = h * slope.get();
            Form {
                at: apex + d * h,
                d,
                kappa: T::zero() - slope.squares().1,
                beta: T::one(),
                lambda: of(2.0) * rho * sin2 * cos2,
                kind: FormKind::Cone { slope, rho, apex },
            }
        }
    };
    // The seam a turn of 0.8 off the shared ruling, held to the cone.
    let e = n * cos + h * sin;
    let (st, ct) = of(0.8).sin_cos();
    let seam = e * ct + axis.cross(e) * st;
    let ruled = RuledCone {
        apex,
        axis,
        n: seam,
        m: axis.cross(seam),
        sc: (sin, cos),
        // A circle beside the shared point, its apex 1.3 off.
        circle: (apex + axis * (of(1.1) * cos), of(1.1) * sin),
        partner,
        lever: ExtentBall::fixture(x, of(3.0)).lever_from(apex),
    };
    (ruled, x, core::f64::consts::TAU - 0.8)
}

/// Every partner, on both sides of the plane, its ruling to either hand.
fn pairs() -> Vec<Pair> {
    let mut out = Vec::new();
    for partner in [Partner::Cylinder, Partner::Cone] {
        for side in [1.0, -1.0] {
            for between in [0.9, -0.9, 2.2, -2.2] {
                out.push(Pair {
                    partner,
                    between,
                    side,
                    gap: 0.0,
                });
            }
        }
    }
    out
}

fn crossing<T: Decide>(at: Pair, p: T) -> [T; 6] {
    let (ruled, _, phi) = pair(at, p);
    // The sweep's angle, a little off: it picks and is not read.
    let x = ruled.crossing(phi + 1e-6, band()).unwrap();
    let (q, n) = (x.point, x.normal);
    [q.x, q.y, q.z, n.x, n.y, n.z]
}

/// The point is the one the pair was built on, whatever the found angle's
/// last digits.
#[test]
fn a_crossing_stands_at_the_point_its_surfaces_share() {
    for at in pairs() {
        let (_, x, _) = pair(at, 0.0);
        let q = crossing(at, 0.0);
        let off = (Point3::new(q[0], q[1], q[2]) - x).norm();
        assert!(off < 1e-14, "{at:?}: {off:e}");
    }
}

/// **A dual's crossing moves with both surfaces**: its tangent is the
/// moved pair's difference at two steps, and the shared point's own.
#[test]
fn a_crossings_tangent_is_its_surfaces_motion() {
    for at in pairs() {
        let read = crossing(at, Dual64::variable(0.0));
        let (_, x, _) = pair(at, Dual64::variable(0.0));
        for (got, built) in read.iter().zip([x.x, x.y, x.z]) {
            assert!((got.deriv - built.deriv).abs() < 1e-12, "{at:?}: {got:?}");
        }
        for (h, within) in [(1e-3, 3e-4), (1e-4, 3e-6)] {
            let (up, down) = (crossing(at, h), crossing(at, -h));
            for i in 0..read.len() {
                let slope = (up[i] - down[i]) / (2.0 * h);
                assert!(
                    (read[i].deriv - slope).abs() < within,
                    "{at:?} at h = {h:e}, coordinate {i}: {} against {slope}",
                    read[i].deriv
                );
            }
        }
    }
}

/// **Two cones whose rulings meet at a small angle have a crossing whose
/// error runs along the two surfaces**, growing as the inverse square of
/// that angle, and not off either.
#[test]
fn near_parallel_axes_slide_the_crossing_along_both_cones() {
    for between in [1e-1, 1e-2, 1e-3, 1e-4] {
        for side in [1.0, -1.0] {
            let at = Pair {
                partner: Partner::Cone,
                between,
                side,
                gap: 0.0,
            };
            let (ruled, x, phi) = pair(at, 0.0);
            let q = ruled.crossing(phi, band()).unwrap().point;
            let off = (q - x).norm();
            assert!(off < 2e-15 / between.powi(2), "{at:?}: {off:e}");
            let (own, partner) = misses(&ruled, q);
            assert!(
                own.abs().max(partner.abs()) < 1e-14,
                "{at:?}: {own:e} off the ruled cone and {partner:e} off its partner"
            );
        }
    }
}

/// How far `q` stands off the ruled cone and off its partner.
fn misses(ruled: &RuledCone<f64>, q: Point3<f64>) -> (f64, f64) {
    let split = |w: Vec3<f64>, d: Vec3<f64>| {
        let up = w.dot(d);
        (up.abs(), (w - d * up).norm())
    };
    let (up, out) = split(q - ruled.apex, ruled.axis);
    let own = out * ruled.sc.1 - up * ruled.sc.0;
    let (up, out) = split(q - ruled.partner.centre(), ruled.partner.d);
    let partner = match ruled.partner.kind {
        FormKind::Cylinder(r) => out - r,
        FormKind::Cone { slope, .. } => {
            let (sin, cos) = slope.sin_cos();
            out * cos - up * sin
        }
        FormKind::Sphere(_) => panic!("no sphere is swept to a crossing"),
        FormKind::Elliptic(_) => panic!("no elliptic wall is among these pairs"),
    };
    (own, partner)
}

/// A pair tangent only within the band: the crossing stands on the ruled
/// cone and misses the partner by the gap between them.
#[test]
fn a_pair_tangent_within_the_band_misses_by_its_gap() {
    for at in pairs() {
        let gap = 5e-10;
        let (ruled, _, phi) = pair(Pair { gap, ..at }, 0.0);
        let q = ruled.crossing(phi, band()).unwrap().point;
        let (own, miss) = misses(&ruled, q);
        assert!(own.abs() < 1e-14, "{at:?}: {own:e} off the ruled cone");
        assert!(
            miss.abs() < gap * (1.0 + 1e-6),
            "{at:?}: misses by {miss:e}"
        );
    }
}

/// A found angle on the plane between the two rulings tells neither from
/// the other, and refuses.
#[test]
fn a_found_angle_between_the_two_rulings_refuses() {
    let at = pairs()[0];
    let (ruled, _, _) = pair(at, 0.0);
    let w = ruled.partner.d;
    let phi = w.dot(ruled.m).atan2(w.dot(ruled.n));
    let refused = ruled.crossing(phi, band()).map(|x| x.point);
    assert!(
        matches!(
            refused,
            Err(SectionError::Unordered { predicate }) if predicate == RulingRead::TangencyRuling.erased()
        ),
        "{refused:?}"
    );
    let refused = ruled.crossing(phi + 1e-9, band()).map(|x| x.point);
    assert!(
        matches!(
            &refused,
            Err(SectionError::Escalated(why)) if why.predicate == RulingRead::TangencyRuling.erased()
        ),
        "{refused:?}"
    );
}
