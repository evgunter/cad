//! Reviewer probes for PR 9144 (not part of the PR).
use super::*;
use geom::Conic as _;
use geom_core::exact::Expansion;

fn off_plane(o: Point3<f64>, s: Point3<f64>, n: Vec3<f64>) -> f64 {
    Expansion::difference_dot([o.x, o.y, o.z], [s.x, s.y, s.z], [n.x, n.y, n.z])
        .estimate()
        .abs()
}

/// Claim 1: the plane's origin vs the true plane, anchored ellipses,
/// spans beyond the PR's fixture.
#[test]
fn probe1_plane_off_anchored() {
    let anchor = Point3::new(40.3, -7.1, 3.7);
    let axis = Vec3::new(0.3, -0.7, 0.648_074_069_840_786);
    let toward = Vec3::new(0.7, 0.3, 0.0);
    let pi = core::f64::consts::PI;
    for ratio in [0.6, 1.0 - 1e-9, 1e-3] {
        for a in [1e2, 1e3, 1.7e3, 1e4, 1e5, 1e6, 1.7e6] {
            let carrier = geom::Curve3::ellipse_anchored(
                anchor,
                axis,
                toward,
                (geom_core::Size::fixture(a), geom_core::Size::fixture(ratio * a)),
            )
            .expect("an ellipse");
            let conic = carrier.conic().expect("conic");
            let n = conic.axis();
            let centre = conic.frame().origin();
            let spans: [(&str, (f64, f64)); 8] = [
                ("pr", (-3.0 / a, 2.0 / a)),
                ("tiny", (1e-3 / a, 2e-3 / a)),
                ("off10m", (10.0 / a, 12.0 / a)),
                ("off1e-3rad", (1e-3, 1e-3 + 1.0 / a)),
                ("quarter", (0.0, pi / 2.0)),
                ("half", (-pi / 2.0, pi / 2.0)),
                ("antipode", (pi - 1.0 / a, pi + 1.0 / a)),
                ("far", (1.0, 1.0 + 1.0 / a)),
            ];
            for (name, span) in spans {
                let arc = LoopArc::of(&carrier, span).expect("arc");
                let o = arc.plane().unwrap().plane.origin();
                println!(
                    "P1 ratio={ratio:e} a={a:e} span={name:10} new={:.3e} centre={:.3e}",
                    off_plane(o, anchor, n),
                    off_plane(centre, anchor, n)
                );
            }
        }
    }
}

/// Claim 1: a centre-held conic's plane, which stood at the exact centre.
#[test]
fn probe1_plane_off_centred() {
    let c = Point3::new(40.3, -7.1, 3.7);
    let axis = Vec3::new(0.3, -0.7, 0.648_074_069_840_786);
    let toward = Vec3::new(0.7, 0.3, 0.0);
    for far in [0.0, 1e3, 1e6] {
        let c = c + Vec3::new(far, far * 0.3, -far * 0.7);
        for r in [1.0, 1e2, 1e4, 1.7e6] {
            let circle = geom::Curve3::circle(c, axis, geom_core::Size::fixture(r), toward);
            let conic = circle.conic().unwrap();
            let n = conic.axis();
            let mut worst = 0.0_f64;
            for k in 0..200 {
                let t0 = 0.0317 * f64::from(k);
                let arc = LoopArc::of(&circle, (t0, t0 + 0.4)).unwrap();
                let o = arc.plane().unwrap().plane.origin();
                worst = worst.max(off_plane(o, conic.frame().origin(), n));
            }
            println!("P1c far={far:e} r={r:e} new_worst={worst:.3e} old=0 (exact centre)");
        }
    }
}

/// Claim 2: the split's direction against the old `(c1 centre − centre)`.
#[test]
fn probe2_plane_torus_dir() {
    let band = Band::linear(geom_core::Tol::witness()).unwrap();
    let mut n_cases = 0;
    for far in [0.0, 1e3, 1e6] {
        for (big, small) in [(2.0, 0.5), (1.0, 0.999), (1e3, 1.0), (5.0, 4.9)] {
            for k in 0..40 {
                let phi = 0.1 + 0.157 * f64::from(k);
                let a = Vec3::new(0.3, -0.7, 0.648_074_069_840_786);
                let centre = Point3::new(0.1 + far, 0.2 - far, -0.3 + 0.5 * far);
                let tf = geom::Frame::new(centre, a, Vec3::new(0.7, 0.3, 0.0));
                let (ax, u) = (tf.axis(), tf.u_ref());
                let v = ax.cross(u);
                // a plane normal square to the axis: contains the axis.
                let nrm = u * phi.cos() + v * phi.sin();
                let torus = geom::Surface::Torus {
                    frame: tf,
                    ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
                };
                let cut = geom::Surface::Plane {
                    frame: geom::Frame::new(centre, nrm, ax),
                };
                let arm = geom_core::test_support::fixture_lever(3.0 * big);
                let Ok(section) = geom_brep::plane_torus_section(&cut, &torus, arm, band) else {
                    println!("P2 refused far={far:e} R={big} r={small} k={k}");
                    continue;
                };
                let geom_brep::PlaneTorusSection::MeridianCircles { c1, .. } = &section else {
                    println!("P2 other section far={far:e} R={big} r={small} k={k}");
                    continue;
                };
                let n_stored = match &cut {
                    geom::Surface::Plane { frame } => frame.axis(),
                    _ => unreachable!(),
                };
                let split =
                    LoopSplit::plane_torus(&section, (centre, ax, big), n_stored).expect("split");
                let LoopSplit::Side { dir, .. } = split else { panic!() };
                #[allow(clippy::disallowed_methods)]
                let old = (c1.conic().unwrap().frame().origin() - centre).normalize();
                let diff = (dir - old).norm();
                assert!(dir.dot(old) > 0.0, "sign flipped: far={far} R={big} r={small} k={k}");
                assert!(diff < 1e-9, "dir moved {diff:e}");
                // also the other normal sense
                let split2 = LoopSplit::plane_torus(&section, (centre, ax, big), -n_stored).unwrap();
                let LoopSplit::Side { dir: d2, .. } = split2 else { panic!() };
                assert!(d2.dot(old) > 0.0, "sign depends on n's sense");
                if k == 3 {
                    println!("P2 far={far:e} R={big} r={small} |new-old|={diff:.2e} ax.dot(new)={:.2e} ax.dot(old)={:.2e}", ax.dot(dir), ax.dot(old));
                }
                n_cases += 1;
            }
        }
    }
    println!("P2 cases {n_cases}");
    assert!(n_cases > 300);
}

/// Claim 3: roots of the height near an extreme: dumps for the oracle.
#[test]
fn probe3_roots_dump() {
    let axis = Vec3::new(0.3, -0.7, 0.648_074_069_840_786);
    let toward = Vec3::new(0.7, 0.3, 0.0);
    let m0 = Vec3::new(0.41, 0.53, -0.2).normalize();
    for held in ["centre", "arc", "circle"] {
        for a in [1.0, 37.0, 1e3] {
            let at = Point3::new(40.3, -7.1, 3.7);
            let sizes = (geom_core::Size::fixture(a), geom_core::Size::fixture(0.6 * a));
            let carrier = match held {
                "centre" => geom::Curve3::ellipse(at, axis, sizes.0, sizes.1, toward).unwrap(),
                "arc" => geom::Curve3::ellipse_anchored(at, axis, toward, sizes).unwrap(),
                _ => geom::Curve3::circle(at, axis, geom_core::Size::fixture(a), toward),
            };
            let conic = carrier.conic().unwrap();
            let (u, v) = (conic.u_ref(), conic.v_ref());
            let (sa, sb) = conic.semi_axes();
            // the crest point along m0, then lines `d` short of it.
            let h0 = conic.height_along(at, m0);
            let crest = h0.crest();
            let top = conic.point_at(crest);
            for psi in [3.0, 3.14159, 2.0, 1.0, 0.3, 1e-2, 1e-4, 1e-6, 1e-8, 3e-9] {
                // the height falls swing*(1-cos psi) short of the crest.
                let drop = h0.swing() * 2.0 * (psi / 2.0_f64).sin().powi(2);
                let o = top - m0 * drop;
                let height = conic.height_along(o, m0);
                let phi = height.crest();
                let [falling, rising] = height.roots(0.0);
                // the old form
                #[allow(clippy::disallowed_methods)]
                let (oa, ob) = conic.along(m0);
                #[allow(clippy::disallowed_methods)]
                let sc = (conic.frame().origin() - o).dot(m0);
                let ophi = ob.atan2(oa);
                let root = (-sc / (oa.powi(2) + ob.powi(2)).sqrt()).max(-1.0).min(1.0).acos();
                println!(
                    "P3 {held} {psi:e} S {:?} {:?} {:?} U {:?} {:?} {:?} V {:?} {:?} {:?} AB {:?} {:?} O {:?} {:?} {:?} M {:?} {:?} {:?} NEW {:?} {:?} {:?} OLD {:?} {:?} {:?}",
                    at.x, at.y, at.z, u.x, u.y, u.z, v.x, v.y, v.z, sa, sb, o.x, o.y, o.z,
                    m0.x, m0.y, m0.z, phi, falling, rising, ophi, ophi + root, ophi - root
                );
            }
        }
    }
}

/// Claim 4: the germ site's parameter, near the seam's antipode and off
/// the conic.
#[test]
fn probe4_site_param() {
    let anchor = Point3::new(40.3, -7.1, 3.7);
    let axis = Vec3::new(0.3, -0.7, 0.648_074_069_840_786);
    let toward = Vec3::new(0.7, 0.3, 0.0);
    let pi = core::f64::consts::PI;
    for held in ["centre", "arc", "circle"] {
        for a in [1.0, 1e3, 1.7e6] {
            let sizes = (geom_core::Size::fixture(a), geom_core::Size::fixture(0.6 * a));
            let carrier = match held {
                "centre" => geom::Curve3::ellipse(anchor, axis, sizes.0, sizes.1, toward).unwrap(),
                "arc" => geom::Curve3::ellipse_anchored(anchor, axis, toward, sizes).unwrap(),
                _ => geom::Curve3::circle(anchor, axis, geom_core::Size::fixture(a), toward),
            };
            let conic = carrier.conic().unwrap();
            let n = conic.axis();
            #[allow(clippy::disallowed_methods)]
            let stored = if held == "arc" { anchor } else { conic.frame().origin() };
            let mut worst_back = 0.0_f64;
            let mut worst_off = 0.0_f64;
            let mut worst_off_site = 0.0_f64;
            for theta in [0.0, 1e-9, -1e-9, 1.0, pi - 1e-12, -pi + 1e-12, pi, -pi, 3.0, -3.0, pi / 2.0] {
                for lift in [0.0, 1e-9, 1e-3, 0.5 * a] {
                    let on = conic.point_at(theta);
                    let site = on + n * lift + conic.u_ref() * (lift * 0.3);
                    let t = conic.azimuth(site).near(0.0);
                    let origin = conic.point_at(t);
                    assert!(t.is_finite());
                    if lift == 0.0 {
                        worst_back = worst_back.max((origin - site).norm() / a);
                    }
                    worst_off = worst_off.max(off_plane(origin, stored, n));
                    if lift == 0.0 {
                        worst_off_site = worst_off_site.max(off_plane(site, stored, n));
                    }
                }
            }
            #[allow(clippy::disallowed_methods)]
            let centre_off = off_plane(conic.frame().origin(), stored, n);
            println!("P4 {held} a={a:e} back/a={worst_back:.2e} origin_off_plane={worst_off:.2e} site_off_plane={worst_off_site:.2e} centre_off_plane={centre_off:.2e}");
        }
    }
    // site at the centre of a centre-held conic: every angle.
    let circle = geom::Curve3::circle(anchor, axis, geom_core::Size::fixture(2.0), toward);
    let t = circle.conic().unwrap().azimuth(anchor).near(0.0);
    println!("P4 site at centre: t={t}");
}
