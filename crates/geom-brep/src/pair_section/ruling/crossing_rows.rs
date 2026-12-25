//! Rows of a crossing tangency's closed form
//! ([`RuledCone::crossing`]) on pairs built from the tangent plane they
//! share: each surface stands on its own ruling through one point of the
//! plane, so the crossing is known before anything is read.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Decide, Dual64, Point3, Vec3};

use super::{Form, RuledCone, RulingRead};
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
    let ((sin, cos), (sin2, cos2)) = (
        (of(0.6) + p * of(0.3)).sin_cos(),
        (of(0.5) - p * of(0.2)).sin_cos(),
    );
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
                gamma: T::zero() - r.powi(2),
                radius: Some(r),
                cos: None,
                sphere: None,
                slack: T::zero(),
            }
        }
        Partner::Cone => Form {
            at: onto - across * (of(0.9) - p),
            d: across * cos2 - n * (side * sin2),
            kappa: T::zero() - cos2.powi(2),
            beta: T::one(),
            gamma: T::zero(),
            radius: None,
            cos: Some(cos2),
            sphere: None,
            slack: T::zero(),
        },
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

/// **Two cones on nearly parallel axes lose digits as the reciprocal of
/// the angle between their rulings**, and not as its square.
#[test]
fn near_parallel_axes_lose_digits_as_the_angle_and_not_its_square() {
    for between in [1e-1, 1e-2, 1e-3, 1e-4, 1e-5] {
        for side in [1.0, -1.0] {
            let at = Pair {
                partner: Partner::Cone,
                between,
                side,
                gap: 0.0,
            };
            let (_, x, _) = pair(at, 0.0);
            let q = crossing(at, 0.0);
            let off = (Point3::new(q[0], q[1], q[2]) - x).norm();
            assert!(off < 1e-14 / between, "{at:?}: {off:e}");
        }
    }
}

/// A pair tangent only within the band: the crossing stands on the ruled
/// cone and misses the partner by the gap between them.
#[test]
fn a_pair_tangent_within_the_band_misses_by_its_gap() {
    for at in pairs() {
        let gap = 5e-10;
        let (ruled, _, phi) = pair(Pair { gap, ..at }, 0.0);
        let q = ruled.crossing(phi, band()).unwrap().point;
        let w = q - ruled.apex;
        let own = w.dot(ruled.axis).abs() * ruled.sc.0
            - (w - ruled.axis * w.dot(ruled.axis)).norm() * ruled.sc.1;
        assert!(own.abs() < 1e-14, "{at:?}: {own:e} off the ruled cone");
        let w = q - ruled.partner.at;
        let (up, d) = (w.dot(ruled.partner.d), ruled.partner.d);
        let out = (w - d * up).norm();
        let miss = ruled.partner.cos.map_or_else(
            || out - ruled.partner.radius.unwrap(),
            |cos| out * cos - up.abs() * (1.0 - cos * cos).sqrt(),
        );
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
            Err(SectionError::Unordered { predicate }) if predicate == RulingRead::CrossingRuling.erased()
        ),
        "{refused:?}"
    );
    let refused = ruled.crossing(phi + 1e-9, band()).map(|x| x.point);
    assert!(
        matches!(
            &refused,
            Err(SectionError::Escalated(why)) if why.predicate == Some(RulingRead::CrossingRuling.erased())
        ),
        "{refused:?}"
    );
}

#[test]
fn zz_temp_measure() {
    for partner in [Partner::Cylinder, Partner::Cone] {
        for between in [0.9, 1e-1, 3e-2, 1e-2, 3e-3, 1e-3, 1e-4] {
            for side in [1.0, -1.0] {
                for gap in [0.0, 3e-10] {
                    let (ruled, x, phi) = pair(
                        Pair {
                            partner,
                            between,
                            side,
                            gap,
                        },
                        0.0,
                    );
                    let out = super::sweep_about(&ruled, ExtentBall::fixture(x, 3.0), band(), None);
                    match out {
                        Ok(out) => {
                            for t in &out.touches {
                                let new = ruled.crossing(t.phi, band());
                                println!(
                                    "ZZ {partner:?} w={between:e} side={side} gap={gap:e} crossing={} dphi={:.1e} old={:.1e} new={}",
                                    t.crossing,
                                    t.phi - phi,
                                    (t.at - x).norm(),
                                    new.map_or_else(
                                        |e| format!("{e:?}"),
                                        |n| format!("{:.1e}", (n.point - x).norm())
                                    )
                                );
                            }
                        }
                        Err(e) => println!(
                            "ZZ {partner:?} w={between:e} side={side} gap={gap:e} REFUSED {}",
                            format!("{e:?}").chars().take(160).collect::<String>()
                        ),
                    }
                }
            }
        }
    }
}
